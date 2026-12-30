//! The notification area icon of the resident Arke (Windows: `platform/src/windows/tray.rs`): what
//! it can ask of Arke ([`TrayCommand`]) and the calls that show it and keep its menu current.

pub(crate) use arke_platform::tray::TrayCommand;

// Showing or hiding the icon, its menu, and taking it away before Arke quits.
#[cfg(test)]
pub(crate) use super::windows::tray::set_takeover;
#[cfg(windows)]
pub(crate) use super::windows::tray::{remove, set_update, set_visible};

#[cfg(windows)]
pub(crate) use super::windows::tray::notify;

/// Hands GPUI the activation token that came with the icon click; Windows has none.
pub(crate) fn apply_activation_token(_cx: &mut gpui::App) {}

/// Whether the system has a place for the notification area icon.
pub(crate) const fn available() -> bool {
    true
}

/// Sets up the command receiver (once); the icon is shown separately with [`set_visible`]. UI
/// thread.
#[cfg(windows)]
pub(crate) fn install() -> Option<flume::Receiver<TrayCommand>> {
    super::windows::tray::install(labels, !crate::update::installed_by_setup())
}

/// The menu's words in the current language; `update` is the version of an update found.
#[cfg(windows)]
fn labels(update: Option<&str>) -> super::windows::tray::Labels {
    use rust_i18n::t;
    super::windows::tray::Labels {
        open: t!("tray.open").into_owned(),
        takeover: t!("tray.takeover").into_owned(),
        quit: t!("tray.quit").into_owned(),
        update: update.map(|version| t!("tray.update", version = version).into_owned()),
    }
}
