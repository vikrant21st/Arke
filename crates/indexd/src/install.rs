//! Windows service installation is disabled.

use std::path::PathBuf;

/// This crate never installs or removes an OS service.
pub(crate) fn install_path() -> Option<PathBuf> {
    None
}
