//! "Open folders in Arke" shell integration is disabled in portable builds.

pub(crate) use arke_platform::takeover::OpenRequest;

pub(crate) fn icon_skips_handler(_cx: &gpui::App) -> bool {
    false
}

#[cfg(test)]
pub(crate) struct DirectLaunchForTest(pub(crate) bool);
#[cfg(test)]
impl gpui::Global for DirectLaunchForTest {}

pub(crate) use super::unported::takeover::{
    DirectLaunchWatch, KeyHook, ShowInFolder, Watcher, admin_programs_status,
    catch_show_in_folder, describe_registration, fix_admin_programs, follow_registration,
    forward_until_idle, is_server_start_arg, key_skips_handler, key_skips_handler_details,
    registration_allowed, restore_cli, serve, set_key_wanted,
};

pub(crate) const fn give_back_on_quit(
    _reason: Option<crate::update_quiet::QuitReason>,
    _cx: &gpui::App,
) {
}

pub(crate) const fn give_back_for_missing(_exe: &std::path::Path) {}

#[cfg(windows)]
pub(crate) fn observe_admin_programs<V: 'static>(_cx: &mut gpui::Context<V>) -> gpui::Subscription {
    _cx.observe(|_| {})
}
