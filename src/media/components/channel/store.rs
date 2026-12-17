use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use ed25519_dalek::VerifyingKey;

use super::super::Pins;
use super::verify::verify;

pub(super) const MANIFEST_FILE: &str = "component-manifest.json";
pub(super) const SIGNATURE_FILE: &str = "component-manifest.json.sig";

pub(in crate::media::components) fn store_manifest(dir: &Path, manifest: &[u8], signature: &[u8]) -> anyhow::Result<()> {
    fs::create_dir_all(dir)?;
    write_atomic(&dir.join(MANIFEST_FILE), manifest)?;
    write_atomic(&dir.join(SIGNATURE_FILE), signature)?;
    Ok(())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let result = (|| -> anyhow::Result<()> {
        let mut file = fs::File::create(&temp)?;
        std::io::Write::write_all(&mut file, bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub(in crate::media::components) fn stored_pins(dir: &Path, key: &VerifyingKey, floor: u64) -> Option<Pins> {
    static WARNED: AtomicBool = AtomicBool::new(false);
    let warn_once = |what: &str| {
        if !WARNED.swap(true, Ordering::Relaxed) {
            tracing::warn!("Ignoring stored component manifest: {what}");
        }
    };
    let read = |name: &str| match fs::read(dir.join(name)) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            warn_once(&format!("unreadable {name} ({error})"));
            None
        }
    };
    let manifest = read(MANIFEST_FILE)?;
    let signature = read(SIGNATURE_FILE)?;
    match verify(&manifest, &signature, key, floor) {
        Ok(pins) => Some(pins),
        Err(rejection) => {
            warn_once(&format!("verification rejected it ({rejection:?})"));
            None
        }
    }
}
