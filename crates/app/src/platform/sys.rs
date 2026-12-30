//! Windows system queries and operations used by the app.

pub(crate) use crate::phone_host::PhoneHost as SystemPortable;
pub(crate) use arke_indexd::client::{
    ServiceJournal as SearchServiceJournal, installed as search_service_installed,
    installed_version as search_service_version, profiles as search_service_profiles,
};
pub(crate) use arke_indexd::sec::current_user_sid;
pub(crate) use arke_remote::creds::CredentialManager as SystemSecrets;

pub(crate) const fn search_service_from_config() -> bool {
    false
}

pub(crate) use super::windows::disk_seeks::{
    seek_penalty_at as drive_seek_penalty, seeks as drive_seeks,
};
pub(crate) use super::windows::menu::keyboard_cues_always;
pub(crate) use super::windows::net::WinNetProbe as SystemNetProbe;
pub(crate) use super::windows::process::owns_foreground;
pub(crate) use super::windows::taskbar_progress::set as set_taskbar_progress;
pub(crate) use super::windows::text::{
    decode as decode_code_page, encode as encode_code_page,
    resolve_indirect as resolve_indirect_string,
};
pub(crate) use super::windows::tree_watch_is_free;
pub(crate) use super::windows::virtual_desktop::on_current_desktop;
pub(crate) use super::windows::{
    background_work_ok, bring_to_front, clock, connection_metered, dos_device, double_click_time,
    fixed_drive_roots, is_network_path, label_app_window, lower_io_priority, mouse_hover_time,
    move_cursor_to, move_window, network_drive_roots, open_in_explorer, pointer_is_touch_or_pen,
    refresh_ui_settings, restore_window, set_dark_frame, shutting_down, snap_to_default_button,
    stack_windows, supports_mica, sync_ui_settings, system_accent, system_display_locale,
    take_taskbar_identity, text_locale, ui_locale, user_locale_name, wheel_lines_per_notch,
    windows_front_to_back, windows_version,
};
pub(crate) use super::windows::{note_ui_thread, ui_activity, wait_ui_busy, when_devices_ready};
pub(crate) use gpui_windows::set_copydata_handler as serve_window_requests;

pub(crate) use super::windows::devnotify::start as watch_drives;
pub(crate) use super::windows::dragimage::{
    has_thumbnail_handler, registered_default_icon, registered_type_name,
};
pub(crate) use super::windows::elevation::{
    Plan as ElevationPlan, desktop_user_light_theme, plan as elevation_plan, start_unelevated,
};
pub(crate) use super::windows::fast_copy::set_enabled as set_fast_copy;
pub(crate) use super::windows::fast_recycle::{
    set_enabled as set_fast_recycle, warm_up as warm_up_recycle_bin,
};
pub(crate) use super::windows::fileops::run_on_sta as run_on_file_op_thread;
pub(crate) use super::windows::pipe::{
    Listener, ask, listen, quit_resident_of, resident_exists, send, serve,
};
pub(crate) use super::windows::placeholders::copy_placeholders;
pub(crate) use super::windows::process::{
    Crash, allow_foreground, as_background_helper, attach_parent_console, cap_working_set,
    end_with_arke, gpu_memory, has_visible_window, keep_stdio_private, lift_working_set_cap,
    memory_use, on_crash, private_working_set, process_running, resource_counts,
    set_background_priority, set_memory_priority_low, set_thread_background_priority,
    trim_working_set, wait_for_process, without_any_console, without_console,
};
pub(crate) use super::windows::redirection_guard::{
    FROM_SETUP_ARG, RELAUNCHED_ARG, remembered_policy as remembered_redirection_policy,
    restart_outside_setup, restart_unguarded,
};
pub(crate) use super::windows::{
    ask_for_clipboard_files, before_background, before_quit, bring_over_files, cancel_source_calls,
    clipboard_thread, drop_allows, drop_for_shell, drop_thread, dropped_with_right_button,
    file_in_use, free_space, is_minimized, is_shell_drop, is_virtual_drop, on_user_presence,
    os_str_to_wide, os_string_from_wide, paste_clipboard_object, prepare_gpu, raw_command_line,
    release_gpu, release_minimized_surface, run_helper, show_drop_effect, take_virtual_drop,
    too_old_for_windows, update_jump_list, webdav_transport,
};
pub(crate) use arke_platform::windows::diagnostics::{
    drive_type_of as drive_type, drives as report_drives, security as report_security,
};
pub(crate) use arke_platform::windows::eject::run_shell_verb;
pub(crate) use arke_platform::windows::shell_drop::{
    bring_over_clipboard, drop_on_folder as drop_marshaled_on_folder,
};
pub(crate) use arke_platform::windows::system_report::{
    display as report_display, edition as report_edition, foreign_modules as report_modules,
};

pub(crate) const fn replaced_program() -> Option<std::path::PathBuf> {
    None
}

#[cfg(all(windows, not(test)))]
pub(crate) use super::windows::icons::{
    cloud_thumbnail as make_cloud_thumbnail, video_thumbnail_why as make_video_thumbnail,
};
#[cfg(all(windows, not(test)))]
pub(crate) use super::windows::pdf::render_page as render_pdf_page;
#[cfg(all(windows, test))]
pub(crate) use super::windows::placeholders::{record_placeholder_copies, take_placeholder_copies};
#[cfg(all(windows, test))]
pub(crate) use super::windows::process::{in_helper_job, process_alive};
#[cfg(all(windows, test))]
pub(crate) use super::windows::{
    long_tempdir, profile_label, set_drop_allowed, set_file_times, set_right_button_drop,
    take_shown_drop_effect,
};
pub(crate) use arke_platform::windows::cloud::available as cloud_files_available;
#[cfg(all(windows, not(test)))]
pub(crate) use arke_platform::windows::media_info::media_details as read_media_details;
#[cfg(all(windows, not(test)))]
pub(crate) use arke_platform::windows::video::Player as VideoPlayer;
#[cfg(all(windows, not(test)))]
pub(crate) use arke_platform::windows::video::{
    OpenRequest as VideoOpenRequest, PlayerEvent as VideoEvent,
};
pub(crate) use arke_platform::windows::video::{
    close_shared_handle, precise_timer as precise_video_timer,
};
