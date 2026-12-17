use std::path::Path;

use ed25519_dalek::VerifyingKey;

pub(crate) mod fetch;
mod store;
mod verify;

use store::stored_serial;
pub(super) use store::{store_manifest, stored_pins};
use verify::verify;

pub(crate) use verify::embedded_key;

#[cfg(test)]
use store::{MANIFEST_FILE, SIGNATURE_FILE};
use verify::MAX_MANIFEST;
#[cfg(test)]
use verify::parse_key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rejection {
    TooLarge,
    BadSignature,
    Malformed,
    NotNewer,
    AppTooOld,
    UntrustedUrl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Accepted {
    Stored,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CheckError {
    Unavailable,
    Rejected(Rejection),
}

pub(crate) fn accept(
    dir: &Path,
    manifest: &[u8],
    signature: &[u8],
    key: &VerifyingKey,
) -> Result<Accepted, CheckError> {
    let embedded = super::embedded_pins().map_err(|_| CheckError::Unavailable)?;
    let stored = stored_serial(dir, key).unwrap_or_else(|error| {
        tracing::warn!(%error, "Ignoring stored component manifest");
        0
    });
    let floor = embedded.serial.max(stored);
    match verify(manifest, signature, key, floor) {
        Ok(_) => store_manifest(dir, manifest, signature)
            .map_err(|_| CheckError::Unavailable)
            .map(|()| Accepted::Stored),
        Err(Rejection::NotNewer) => Ok(Accepted::Current),
        Err(rejection) => Err(CheckError::Rejected(rejection)),
    }
}

#[cfg(test)]
mod tests;
