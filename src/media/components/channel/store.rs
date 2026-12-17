use std::{fs, path::Path};

use anyhow::Context as _;
use ed25519_dalek::VerifyingKey;

use super::super::Pins;
use super::verify::verify;

pub(super) const MANIFEST_FILE: &str = "component-manifest.json";
pub(super) const SIGNATURE_FILE: &str = "component-manifest.json.sig";

pub(in crate::media::components) fn store_manifest(
    dir: &Path,
    manifest: &[u8],
    signature: &[u8],
) -> anyhow::Result<()> {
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

pub(in crate::media::components) fn stored_pins(
    dir: &Path,
    key: &VerifyingKey,
    floor: u64,
) -> anyhow::Result<Option<Pins>> {
    let read = |name: &str| match fs::read(dir.join(name)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("Couldn't read {name}")),
    };
    let Some(manifest) = read(MANIFEST_FILE)? else {
        return Ok(None);
    };
    let Some(signature) = read(SIGNATURE_FILE)? else {
        return Ok(None);
    };
    match verify(&manifest, &signature, key, floor) {
        Ok(pins) => Ok(Some(pins)),
        Err(super::Rejection::NotNewer) => Ok(None),
        Err(rejection) => anyhow::bail!("Verification rejected the stored manifest: {rejection:?}"),
    }
}

pub(in crate::media::components) fn stored_serial(
    dir: &Path,
    key: &VerifyingKey,
) -> anyhow::Result<u64> {
    Ok(stored_pins(dir, key, 0)?.map_or(0, |pins| pins.serial))
}
