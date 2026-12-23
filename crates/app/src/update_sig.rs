//! Update checksums (#249): every file Arke downloads is checked against the
//! `.sha256` sidecar the release workflow publishes (`cargo xtask publish`). Updates are not
//! cryptographically signed; the checksum catches truncated or corrupted downloads only.

use sha2::{Digest, Sha256};

/// Why a download wasn't accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SigError {
    /// The checksum doesn't match these bytes (or isn't a checksum at all).
    #[error("bad checksum")]
    Invalid,
    /// A checksum line that names another file.
    #[error("checksum for another file")]
    Mismatch,
}

/// Whether `sha256_line` (a `.sha256` file's text) matches `data` for release asset `asset`.
pub(crate) fn verify(
    data: &[u8],
    sha256_line: &str,
    asset: &str,
    _version: &str,
) -> Result<(), SigError> {
    verify_with(data, sha256_line, asset)
}

/// [`verify`] with explicit asset name (tests).
pub(crate) fn verify_with(data: &[u8], sha256_line: &str, asset: &str) -> Result<(), SigError> {
    let (hash, name) = parse_sha256_line(sha256_line).ok_or(SigError::Invalid)?;
    if !name.eq_ignore_ascii_case(asset) {
        return Err(SigError::Mismatch);
    }
    let got = Sha256::digest(data)
        .iter()
        .fold(String::new(), |mut s, b| {
            use std::fmt::Write as _;
            let _ = write!(s, "{b:02x}");
            s
        });
    if got == hash {
        Ok(())
    } else {
        Err(SigError::Invalid)
    }
}

fn parse_sha256_line(line: &str) -> Option<(String, String)> {
    let mut parts = line.split_whitespace();
    let hash = parts.next()?.to_lowercase();
    if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let name = parts.next()?.to_owned();
    Some((hash, name))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

  pub(crate) fn sha256_line(data: &[u8], asset: &str) -> String {
        let hash = Sha256::digest(data)
            .iter()
            .fold(String::new(), |mut s, b| {
                use std::fmt::Write as _;
                let _ = write!(s, "{b:02x}");
                s
            });
        format!("{hash}  {asset}\n")
    }

    #[test]
    fn a_matching_checksum_passes() {
        let data = b"new arke";
        let line = sha256_line(data, "arke-0.9.0.exe");
        assert_eq!(verify(data, &line, "arke-0.9.0.exe", "0.9.0"), Ok(()));
    }

    #[test]
    fn wrong_bytes_fail() {
        let line = sha256_line(b"a", "arke-0.9.0.exe");
        assert_eq!(verify(b"b", &line, "arke-0.9.0.exe", "0.9.0"), Err(SigError::Invalid));
    }

    #[test]
    fn wrong_asset_name_fails() {
        let line = sha256_line(b"x", "arke-0.9.0.exe");
        assert_eq!(verify(b"x", &line, "other.exe", "0.9.0"), Err(SigError::Mismatch));
    }
}
