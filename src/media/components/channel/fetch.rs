use std::{path::Path, time::Duration};

use super::{Accepted, CheckError, MAX_MANIFEST, Rejection, accept, embedded_key};

pub(crate) const MANIFEST_BASE: &str =
    "https://github.com/amokrzycki/grajek/releases/download/components";

const MAX_SIGNATURE: usize = 64;
const FETCH_BUDGET: Duration = Duration::from_secs(20);

pub(crate) fn client() -> reqwest::Result<reqwest::Client> {
    super::super::download::http_builder()
        .https_only(true)
        .build()
}

pub(crate) async fn fetch_pair(
    client: &reqwest::Client,
    base: &str,
) -> Result<(Vec<u8>, Vec<u8>), CheckError> {
    fetch_pair_within(client, base, FETCH_BUDGET).await
}

async fn fetch_pair_within(
    client: &reqwest::Client,
    base: &str,
    budget: Duration,
) -> Result<(Vec<u8>, Vec<u8>), CheckError> {
    tokio::time::timeout(budget, async {
        let manifest = body(client, &format!("{base}/components.json"), MAX_MANIFEST).await?;
        let signature = body(
            client,
            &format!("{base}/components.json.sig"),
            MAX_SIGNATURE,
        )
        .await?;
        Ok::<_, CheckError>((manifest, signature))
    })
    .await
    .map_err(|_| CheckError::Unavailable)?
}

async fn body(client: &reqwest::Client, url: &str, limit: usize) -> Result<Vec<u8>, CheckError> {
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| CheckError::Unavailable)?
        .error_for_status()
        .map_err(|_| CheckError::Unavailable)?;
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| CheckError::Unavailable)?
    {
        body.extend_from_slice(&chunk);
        if body.len() > limit {
            return Err(CheckError::Rejected(Rejection::TooLarge));
        }
    }
    Ok(body)
}

pub(crate) async fn check(
    client: &reqwest::Client,
    base: &str,
    dir: &Path,
) -> Result<Accepted, CheckError> {
    let (manifest, signature) = fetch_pair(client, base).await?;
    let key = embedded_key().map_err(|_| CheckError::Unavailable)?;
    accept(dir, &manifest, &signature, &key)
}

#[cfg(test)]
mod tests;
