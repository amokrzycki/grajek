use super::{CheckError, Rejection, check, fetch_pair, fetch_pair_within};
use crate::test_support::{Scratch, server};
use std::time::Duration;

#[tokio::test]
async fn fetch_returns_manifest_and_signature() -> anyhow::Result<()> {
    let manifest = b"{\"serial\":2}".to_vec();
    let signature = vec![7u8; 64];
    let server = server(vec![
        ("/components.json", 200, manifest.clone()),
        ("/components.json.sig", 200, signature.clone()),
    ])
    .await?;
    let client = reqwest::Client::new();
    let (got_manifest, got_signature) = match fetch_pair(&client, &server.base).await {
        Ok(parts) => parts,
        Err(error) => anyhow::bail!("fetch failed: {error:?}"),
    };
    assert_eq!(got_manifest, manifest);
    assert_eq!(got_signature, signature);
    Ok(())
}

#[tokio::test]
async fn missing_manifest_is_unavailable() -> anyhow::Result<()> {
    let server = server(vec![]).await?;
    let client = reqwest::Client::new();
    assert!(matches!(
        fetch_pair(&client, &server.base).await,
        Err(CheckError::Unavailable)
    ));
    Ok(())
}

#[tokio::test]
async fn oversized_manifest_is_rejected_while_streaming() -> anyhow::Result<()> {
    let server = server(vec![
        ("/components.json", 200, vec![b'x'; 70_000]),
        ("/components.json.sig", 200, vec![7u8; 64]),
    ])
    .await?;
    let client = reqwest::Client::new();
    assert!(matches!(
        fetch_pair(&client, &server.base).await,
        Err(CheckError::Rejected(Rejection::TooLarge))
    ));
    Ok(())
}

#[tokio::test]
async fn long_signature_is_rejected() -> anyhow::Result<()> {
    let server = server(vec![
        ("/components.json", 200, b"{}".to_vec()),
        ("/components.json.sig", 200, vec![7u8; 65]),
    ])
    .await?;
    let client = reqwest::Client::new();
    assert!(matches!(
        fetch_pair(&client, &server.base).await,
        Err(CheckError::Rejected(Rejection::TooLarge))
    ));
    Ok(())
}

#[tokio::test]
async fn check_reports_unavailable_when_release_is_missing() -> anyhow::Result<()> {
    let server = server(vec![]).await?;
    let dir = Scratch::new()?;
    let client = reqwest::Client::new();
    assert_eq!(
        check(&client, &server.base, dir.path()).await,
        Err(CheckError::Unavailable)
    );
    assert_eq!(std::fs::read_dir(dir.path())?.count(), 0);
    Ok(())
}

async fn delayed_server(delay: Duration) -> anyhow::Result<(String, tokio::task::JoinHandle<()>)> {
    use tokio::{
        io::{AsyncReadExt as _, AsyncWriteExt as _},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let task = tokio::spawn(async move {
        let signature = [7u8; 64];
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut request = Vec::new();
            let mut buf = [0u8; 1024];
            while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
                match socket.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => request.extend_from_slice(&buf[..n]),
                }
            }
            tokio::time::sleep(delay).await;
            let path = String::from_utf8_lossy(&request)
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("")
                .to_string();
            let body: &[u8] = if path == "/components.json" {
                b"{}"
            } else {
                &signature
            };
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = socket.write_all(header.as_bytes()).await;
            let _ = socket.write_all(body).await;
        }
    });
    Ok((base, task))
}

#[tokio::test]
async fn fetch_pair_shares_one_total_timeout_budget() -> anyhow::Result<()> {
    let (base, task) = delayed_server(Duration::from_millis(60)).await?;
    let client = reqwest::Client::new();
    let result = fetch_pair_within(&client, &base, Duration::from_millis(100)).await;
    task.abort();
    assert!(matches!(result, Err(CheckError::Unavailable)));
    Ok(())
}
