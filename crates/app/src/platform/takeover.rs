//! The non-Windows folder-handler integration is not part of this Windows-only app.

use std::path::PathBuf;

#[cfg(test)]
pub(crate) use arke_platform::takeover::OpenRequest;

#[cfg(test)]
pub(crate) fn icon_skips_handler(_cx: &gpui::App) -> bool {
    false
}

#[cfg(test)]
pub(crate) struct DirectLaunchForTest(pub(crate) bool);
#[cfg(test)]
impl gpui::Global for DirectLaunchForTest {}

#[cfg(test)]
pub(crate) struct Watcher;
#[cfg(test)]
impl Watcher {
    pub(crate) fn start(_tx: flume::Sender<OpenRequest>) -> Option<Self> {
        None
    }
}

#[cfg(test)]
pub(crate) struct DirectLaunchWatch;
#[cfg(test)]
impl DirectLaunchWatch {
    pub(crate) fn start(_tx: flume::Sender<()>) -> Option<Self> {
        None
    }
}

#[cfg(test)]
pub(crate) struct KeyHook;
#[cfg(test)]
impl KeyHook {
    pub(crate) fn start(_tx: flume::Sender<()>) -> Option<Self> {
        None
    }
}

pub(crate) struct ShowInFolder;

impl ShowInFolder {
    pub(crate) fn wait(self) {}
}

pub(crate) fn catch_show_in_folder(
    _folder: PathBuf,
    _on_show: impl FnOnce(PathBuf, Vec<PathBuf>),
) -> Option<ShowInFolder> {
    None
}

#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct AdminProgramsStatus {
    pub(crate) missing: bool,
    pub(crate) busy: bool,
}

#[cfg(test)]
impl AdminProgramsStatus {
    pub(crate) fn shows_line(&self, _on: bool) -> bool {
        false
    }
}

#[cfg(test)]
impl Default for AdminProgramsStatus {
    fn default() -> Self {
        Self {
            missing: false,
            busy: false,
        }
    }
}

#[cfg(test)]
pub(crate) fn admin_programs_status(_cx: &gpui::App) -> AdminProgramsStatus {
    AdminProgramsStatus {
        missing: false,
        busy: false,
    }
}

#[cfg(test)]
pub(crate) fn fix_admin_programs(_cx: &mut gpui::App) {}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AdminProgramsJob {
    Register,
}

#[cfg(test)]
pub(crate) fn set_admin_programs_for_test(
    _status: AdminProgramsStatus,
    _cx: &mut gpui::App,
) -> flume::Receiver<AdminProgramsJob> {
    let (_tx, rx) = flume::bounded(1);
    rx
}

pub(crate) fn describe_registration() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
pub(crate) fn registration_allowed() -> bool {
    true
}

#[cfg(test)]
pub(crate) fn key_skips_handler() -> bool {
    false
}

#[cfg(test)]
pub(crate) fn key_skips_handler_details() -> String {
    String::new()
}

#[cfg(test)]
pub(crate) fn set_key_wanted(_wanted: bool) {}

pub(crate) fn is_server_start_arg(_arg: &str) -> bool {
    false
}

pub(crate) fn forward_until_idle() {}

#[cfg(test)]
pub(crate) const fn give_back_on_quit(
    _reason: Option<crate::update_quiet::QuitReason>,
    _cx: &gpui::App,
) {
}

pub(crate) const fn give_back_for_missing(_exe: &std::path::Path) {}
