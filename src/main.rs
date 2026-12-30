#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use graphite::error::AppError;
use graphite::file_io::{is_supported_markdown_path, resolve_tab_asset};
use graphite::i18n::{detect_windows_language, dialog_copy};
use graphite::ipc::{IpcCommand, is_safe_external_url, push_state_script, push_toast_script};
use graphite::settings::{load_settings_from, resolve_settings_location, save_settings_to};
use graphite::state::{AppState, GuardOutcome};
use graphite::ui;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Fullscreen, Icon, Window, WindowBuilder};
use wry::http::{Response, StatusCode, header};
use wry::{DragDropEvent, WebContext, WebView, WebViewBuilder};

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icons/graphite-256.png");

#[cfg(windows)]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_cmd: i32,
    ) -> isize;
}

fn open_url_in_default_browser(url: &str) -> bool {
    if !is_safe_external_url(url) || url.contains('\0') {
        return false;
    }
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();
        // SAFETY: Both strings are NUL-terminated UTF-16 buffers valid for the call duration.
        let result = unsafe {
            ShellExecuteW(
                0,
                op.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1, // SW_SHOWNORMAL
            )
        };
        result > 32
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        false
    }
}

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    DroppedFiles(Vec<PathBuf>),
    SyncBounds,
}

/// Tracks normal (non-fullscreen, non-maximized) window geometry so exiting fullscreen
/// always restores a resizable windowed frame on Windows 10/11 (working around tao 0.38.1's
/// zeroed `WINDOWPLACEMENT.length` bug).
struct WindowBoundsTracker {
    last_normal_pos: Option<PhysicalPosition<i32>>,
    last_normal_size: PhysicalSize<u32>,
    pre_fullscreen_maximized: bool,
}

impl WindowBoundsTracker {
    fn new(window: &Window) -> Self {
        let scale = window.scale_factor();
        let fallback = LogicalSize::new(1320.0, 880.0).to_physical::<u32>(scale);
        let init_size = window.inner_size();
        let size = if init_size.width >= 760 && init_size.height >= 500 {
            init_size
        } else {
            fallback
        };
        let pos = window.outer_position().ok();
        Self {
            last_normal_pos: pos,
            last_normal_size: size,
            pre_fullscreen_maximized: false,
        }
    }

    fn record_normal(&mut self, window: &Window) {
        if window.fullscreen().is_some() || window.is_maximized() {
            return;
        }
        let scale = window.scale_factor();
        let min_w = (760.0 * scale) as u32;
        let min_h = (500.0 * scale) as u32;
        let size = window.inner_size();
        if size.width < min_w || size.height < min_h {
            return;
        }
        if let Some(mon) = window.current_monitor() {
            let ms = mon.size();
            if size.width >= ms.width && size.height >= ms.height {
                return;
            }
        }
        self.last_normal_size = size;
        if let Ok(pos) = window.outer_position() {
            self.last_normal_pos = Some(pos);
        }
    }

    fn safe_restore_size(&self, window: &Window) -> PhysicalSize<u32> {
        let scale = window.scale_factor();
        let min_w = (760.0 * scale).round() as u32;
        let min_h = (500.0 * scale).round() as u32;
        let fallback = LogicalSize::new(1320.0, 880.0).to_physical::<u32>(scale);

        let mut w = self.last_normal_size.width;
        let mut h = self.last_normal_size.height;

        if let Some(mon) = window.current_monitor() {
            let ms = mon.size();
            let max_w = ms.width.saturating_sub(80).max(min_w);
            let max_h = ms.height.saturating_sub(100).max(min_h);
            if w >= ms.width || h >= ms.height {
                w = fallback.width.min(max_w);
                h = fallback.height.min(max_h);
            } else {
                w = w.min(max_w);
                h = h.min(max_h);
            }
        }
        PhysicalSize::new(w.max(min_w), h.max(min_h))
    }

    fn safe_restore_pos(&self, window: &Window, size: PhysicalSize<u32>) -> PhysicalPosition<i32> {
        if let Some(mon) = window.current_monitor() {
            let mp = mon.position();
            let ms = mon.size();
            if let Some(pos) = self.last_normal_pos {
                let inside_x = pos.x >= mp.x - 20 && pos.x < mp.x + ms.width as i32 - 120;
                let inside_y = pos.y >= mp.y - 20 && pos.y < mp.y + ms.height as i32 - 100;
                if inside_x && inside_y {
                    return pos;
                }
            }
            let cx = mp.x + ((ms.width as i32 - size.width as i32) / 2).max(0);
            let cy = mp.y + ((ms.height as i32 - size.height as i32) / 2).max(0);
            return PhysicalPosition::new(cx, cy);
        }
        self.last_normal_pos
            .unwrap_or_else(|| PhysicalPosition::new(80, 60))
    }
}

fn sync_webview_bounds(window: &Window, webview: &WebView) {
    let size = window.inner_size();
    if size.width > 0 && size.height > 0 {
        let _ = webview.set_bounds(wry::Rect {
            position: wry::dpi::PhysicalPosition::new(0, 0).into(),
            size: wry::dpi::PhysicalSize::new(size.width, size.height).into(),
        });
        let _ = webview.evaluate_script(
            "window.__graphiteOnWindowResize && window.__graphiteOnWindowResize();",
        );
    }
}

fn schedule_sync_bounds(proxy: &EventLoopProxy<UserEvent>) {
    let p = proxy.clone();
    std::thread::spawn(move || {
        for delay_ms in [60u64, 180u64] {
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            if p.send_event(UserEvent::SyncBounds).is_err() {
                break;
            }
        }
    });
}

fn load_window_icon() -> Option<Icon> {
    let decoder = png::Decoder::new(Cursor::new(ICON_PNG_BYTES));
    let mut reader = decoder.read_info().ok()?;
    let buf_size = reader.output_buffer_size()?;
    let mut buf = vec![0u8; buf_size];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());

    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in buf.as_chunks::<3>().0 {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        _ => return None,
    };

    Icon::from_rgba(rgba, info.width, info.height).ok()
}

fn webview_data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let dir = PathBuf::from(base).join("Graphite").join("WebView2");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn build_response(
    status: StatusCode,
    content_type: &str,
    body: Cow<'static, [u8]>,
) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .unwrap_or_else(|_| Response::new(Cow::Borrowed(b"" as &[u8])))
}

fn handle_custom_protocol(
    path: &str,
    tab_base_dirs: &Arc<RwLock<HashMap<u64, PathBuf>>>,
) -> Response<Cow<'static, [u8]>> {
    match path {
        "/" | "/index.html" => build_response(
            StatusCode::OK,
            "text/html; charset=utf-8",
            Cow::Borrowed(ui::INDEX_HTML.as_bytes()),
        ),
        "/styles.css" => build_response(
            StatusCode::OK,
            "text/css; charset=utf-8",
            Cow::Borrowed(ui::STYLES_CSS.as_bytes()),
        ),
        "/app.js" => build_response(
            StatusCode::OK,
            "application/javascript; charset=utf-8",
            Cow::Borrowed(ui::APP_JS.as_bytes()),
        ),
        "/graphite.svg" => build_response(
            StatusCode::OK,
            "image/svg+xml",
            Cow::Borrowed(ui::BRAND_SVG.as_bytes()),
        ),
        "/katex/katex.min.js" => build_response(
            StatusCode::OK,
            "application/javascript; charset=utf-8",
            Cow::Borrowed(ui::KATEX_JS.as_bytes()),
        ),
        "/katex/katex.min.css" => build_response(
            StatusCode::OK,
            "text/css; charset=utf-8",
            Cow::Borrowed(ui::KATEX_CSS.as_bytes()),
        ),
        _ if path.starts_with("/katex/fonts/") => {
            let fname = &path["/katex/fonts/".len()..];
            if let Some(bytes) = ui::katex_font(fname) {
                build_response(StatusCode::OK, "font/woff2", Cow::Borrowed(bytes))
            } else {
                build_response(
                    StatusCode::NOT_FOUND,
                    "text/plain; charset=utf-8",
                    Cow::Borrowed(b"Font not found" as &[u8]),
                )
            }
        }
        _ if path.starts_with("/asset/") => {
            let remainder = &path["/asset/".len()..];
            let Some((tab_str, rel_path)) = remainder.split_once('/') else {
                return build_response(
                    StatusCode::BAD_REQUEST,
                    "text/plain; charset=utf-8",
                    Cow::Borrowed(b"Invalid asset path" as &[u8]),
                );
            };
            let Ok(tab_id) = tab_str.parse::<u64>() else {
                return build_response(
                    StatusCode::BAD_REQUEST,
                    "text/plain; charset=utf-8",
                    Cow::Borrowed(b"Invalid tab id" as &[u8]),
                );
            };

            let base_dir = tab_base_dirs
                .read()
                .ok()
                .and_then(|map| map.get(&tab_id).cloned());
            let Some(dir) = base_dir else {
                return build_response(
                    StatusCode::NOT_FOUND,
                    "text/plain; charset=utf-8",
                    Cow::Borrowed(b"Tab has no base directory" as &[u8]),
                );
            };

            match resolve_tab_asset(&dir, rel_path) {
                Ok((bytes, mime)) => build_response(StatusCode::OK, mime, Cow::Owned(bytes)),
                Err(AppError::AssetForbidden { reason }) => build_response(
                    StatusCode::FORBIDDEN,
                    "text/plain; charset=utf-8",
                    Cow::Owned(reason.into_bytes()),
                ),
                Err(err) => build_response(
                    StatusCode::NOT_FOUND,
                    "text/plain; charset=utf-8",
                    Cow::Owned(err.user_message().into_bytes()),
                ),
            }
        }
        _ => build_response(
            StatusCode::NOT_FOUND,
            "text/plain; charset=utf-8",
            Cow::Borrowed(b"Not found" as &[u8]),
        ),
    }
}

fn confirm_unsaved_dialog(
    window: &Window,
    title: &str,
    message: &str,
    confirm_label: &str,
    cancel_label: &str,
) -> bool {
    let result = MessageDialog::new()
        .set_parent(window)
        .set_level(MessageLevel::Warning)
        .set_title(title)
        .set_description(message)
        .set_buttons(MessageButtons::OkCancelCustom(
            confirm_label.to_string(),
            cancel_label.to_string(),
        ))
        .show();
    matches!(result, MessageDialogResult::Ok | MessageDialogResult::Yes)
        || matches!(result, MessageDialogResult::Custom(ref s) if s == confirm_label)
}

fn push_state(webview: &WebView, window: &Window, state: &AppState) {
    window.set_title(&state.window_title());
    let script = push_state_script(&state.snapshot());
    let _ = webview.evaluate_script(&script);
}

fn push_toast(webview: &WebView, level: &str, message: &str) {
    let script = push_toast_script(level, message);
    let _ = webview.evaluate_script(&script);
}

fn open_paths(paths: Vec<PathBuf>, state: &mut AppState, webview: &WebView, window: &Window) {
    let lang = state.resolved_lang();
    let mut opened = 0usize;
    for path in paths {
        match state.open_file(&path) {
            Ok(_) => opened += 1,
            Err(err) => push_toast(webview, "error", &err.localized_message(lang)),
        }
    }
    if opened > 0 {
        push_state(webview, window, state);
    }
}

fn handle_save_active_tab(state: &mut AppState, webview: &WebView, window: &Window) {
    let Some(active) = state.active_tab() else {
        return;
    };
    let lang = state.resolved_lang();
    let copy = dialog_copy(lang);
    let tab_id = active.id;
    let existing_path = active.file_path.clone();
    let default_name = active.title.clone();

    let target_path: Option<PathBuf> = if let Some(path) = existing_path {
        Some(path)
    } else {
        FileDialog::new()
            .set_parent(window)
            .set_title(copy.save_title)
            .set_file_name(&default_name)
            .add_filter(copy.filter_md, &["md", "markdown"])
            .add_filter(copy.filter_all, &["*"])
            .save_file()
    };

    let Some(save_path) = target_path else {
        return;
    };

    match state.save_tab(tab_id, Some(save_path)) {
        Ok(()) => {
            push_state(webview, window, state);
            push_toast(webview, "success", copy.toast_saved);
        }
        Err(err) => {
            push_toast(webview, "error", &err.localized_message(lang));
        }
    }
}

fn persist_settings_best_effort(state: &AppState) {
    let _ = save_settings_to(&state.settings_path, &state.settings);
}

fn handle_ipc_command(
    raw: &str,
    state: &mut AppState,
    webview: &WebView,
    window: &Window,
    bounds_tracker: &mut WindowBoundsTracker,
    sync_proxy: &EventLoopProxy<UserEvent>,
) {
    let lang = state.resolved_lang();
    let copy = dialog_copy(lang);
    let cmd: IpcCommand = match serde_json::from_str(raw) {
        Ok(c) => c,
        Err(err) => {
            push_toast(
                webview,
                "error",
                &format!("{}: {err}", copy.toast_internal_cmd_prefix),
            );
            return;
        }
    };

    match cmd {
        IpcCommand::Ready => {
            push_state(webview, window, state);
        }
        IpcCommand::OpenFilesDialog => {
            if let Some(files) = FileDialog::new()
                .set_parent(window)
                .set_title(copy.open_title)
                .add_filter(copy.filter_md, &["md", "markdown", "mdown", "mkd", "txt"])
                .add_filter(copy.filter_all, &["*"])
                .pick_files()
            {
                open_paths(files, state, webview, window);
            }
        }
        IpcCommand::NewTab => {
            state.new_untitled_tab();
            push_state(webview, window, state);
        }
        IpcCommand::SelectTab { id } => {
            if state.select_tab(id).is_ok() {
                push_state(webview, window, state);
            }
        }
        IpcCommand::CloseTab { id } => {
            let force_immediately = !state.settings.confirm_unsaved_discard;
            if state.close_tab(id, force_immediately) == GuardOutcome::NeedsConfirmation {
                let name = state
                    .tab_by_id(id)
                    .map(|t| t.title.clone())
                    .unwrap_or_else(|| "document".into());
                let confirmed = confirm_unsaved_dialog(
                    window,
                    copy.unsaved_title,
                    &copy.close_tab_msg(lang, &name),
                    copy.close_tab_btn,
                    copy.cancel_btn,
                );
                if confirmed {
                    state.close_tab(id, true);
                    push_state(webview, window, state);
                }
            } else {
                push_state(webview, window, state);
            }
        }
        IpcCommand::SetViewMode { mode } => {
            state.set_view_mode(mode);
            persist_settings_best_effort(state);
            push_state(webview, window, state);
        }
        IpcCommand::SetTheme { theme_id } => {
            state.set_theme(&theme_id);
            persist_settings_best_effort(state);
            push_state(webview, window, state);
        }
        IpcCommand::ZoomStep { delta } => {
            state.adjust_zoom(delta);
            window.set_title(&state.window_title());
        }
        IpcCommand::SetZoom { percent } => {
            state.set_zoom(percent);
        }
        IpcCommand::ResetZoom => {
            state.reset_zoom();
        }
        IpcCommand::SetLayoutFontScale { percent } => {
            state.set_layout_font_scale(percent);
            persist_settings_best_effort(state);
            push_state(webview, window, state);
        }
        IpcCommand::ResetLayoutFontScale => {
            state.reset_layout_font_scale();
            persist_settings_best_effort(state);
            push_state(webview, window, state);
        }
        IpcCommand::EnterEditMode => {
            if let Some(id) = state.active_tab_id
                && state.enter_edit_mode(id).is_ok()
            {
                push_state(webview, window, state);
            }
        }
        IpcCommand::UpdateDraft { content } => {
            if let Some(id) = state.active_tab_id {
                let _ = state.update_draft(id, content);
                window.set_title(&state.window_title());
            }
        }
        IpcCommand::SaveTab => {
            handle_save_active_tab(state, webview, window);
        }
        IpcCommand::ExitEditMode => {
            let Some(id) = state.active_tab_id else {
                return;
            };
            let force_immediately = !state.settings.confirm_unsaved_discard;
            if state.exit_edit_without_save(id, force_immediately)
                == GuardOutcome::NeedsConfirmation
            {
                let confirmed = confirm_unsaved_dialog(
                    window,
                    copy.unsaved_title,
                    copy.discard_edit_msg,
                    copy.discard_edit_btn,
                    copy.cancel_btn,
                );
                if confirmed {
                    state.exit_edit_without_save(id, true);
                    push_state(webview, window, state);
                    push_toast(webview, "info", copy.toast_discarded);
                }
            } else {
                push_state(webview, window, state);
                if force_immediately {
                    push_toast(webview, "info", copy.toast_discarded);
                }
            }
        }
        IpcCommand::ReloadTab => {
            let Some(id) = state.active_tab_id else {
                return;
            };
            let force_immediately = !state.settings.confirm_unsaved_discard;
            match state.reload_tab(id, force_immediately) {
                Ok(GuardOutcome::NeedsConfirmation) => {
                    let confirmed = confirm_unsaved_dialog(
                        window,
                        copy.reload_title,
                        copy.reload_msg,
                        copy.reload_btn,
                        copy.cancel_btn,
                    );
                    if confirmed {
                        match state.reload_tab(id, true) {
                            Ok(_) => {
                                push_state(webview, window, state);
                                push_toast(webview, "info", copy.toast_reloaded);
                            }
                            Err(err) => push_toast(webview, "error", &err.localized_message(lang)),
                        }
                    }
                }
                Ok(GuardOutcome::Completed) => {
                    push_state(webview, window, state);
                    if state
                        .active_tab()
                        .and_then(|t| t.file_path.as_ref())
                        .is_some()
                    {
                        push_toast(webview, "info", copy.toast_reloaded);
                    }
                }
                Err(err) => push_toast(webview, "error", &err.localized_message(lang)),
            }
        }
        IpcCommand::ToggleToc => {
            state.toggle_toc();
            push_state(webview, window, state);
        }
        IpcCommand::ToggleFullscreen => {
            let entering = !state.fullscreen;
            if entering {
                bounds_tracker.pre_fullscreen_maximized = window.is_maximized();
                if !bounds_tracker.pre_fullscreen_maximized {
                    bounds_tracker.record_normal(window);
                } else {
                    window.set_maximized(false);
                }
                let target_mon = window.current_monitor();
                window.set_fullscreen(Some(Fullscreen::Borderless(target_mon)));
                state.set_fullscreen(true);
            } else {
                window.set_fullscreen(None);
                window.set_decorations(true);
                window.set_resizable(true);
                window.set_maximized(false);
                let restore_size = bounds_tracker.safe_restore_size(window);
                let restore_pos = bounds_tracker.safe_restore_pos(window, restore_size);
                window.set_inner_size(restore_size);
                window.set_outer_position(restore_pos);
                state.set_fullscreen(false);
            }
            sync_webview_bounds(window, webview);
            schedule_sync_bounds(sync_proxy);
            push_state(webview, window, state);
        }
        IpcCommand::ToggleComfortableWidth => {
            state.toggle_comfortable_width();
            persist_settings_best_effort(state);
            push_state(webview, window, state);
        }
        IpcCommand::UpdateScrollRatio { ratio } => {
            state.set_scroll_ratio(ratio);
        }
        IpcCommand::PrintDocument => {
            if let Err(err) = webview.print() {
                push_toast(
                    webview,
                    "error",
                    &format!("{}: {err}", copy.toast_print_error_prefix),
                );
            }
        }
        IpcCommand::PollExternalChanges => {
            if state.settings.watch_external_changes && state.check_external_changes() {
                push_state(webview, window, state);
            }
        }
        IpcCommand::OpenExternalUrl { url } => {
            if is_safe_external_url(&url) {
                if !open_url_in_default_browser(&url) {
                    push_toast(webview, "error", copy.toast_open_browser_err);
                }
            } else {
                push_toast(webview, "error", copy.toast_invalid_url);
            }
        }
        IpcCommand::OpenLocalLink { href } => match state.open_local_link(&href) {
            Ok((_tab_id, fragment)) => {
                push_state(webview, window, state);
                if let Some(frag) = fragment
                    && let Ok(frag_json) = serde_json::to_string(&frag)
                {
                    let _ = webview.evaluate_script(&format!(
                        "setTimeout(() => window.__graphiteJumpToHeading && window.__graphiteJumpToHeading({frag_json}), 80);"
                    ));
                }
            }
            Err(err) => {
                push_toast(
                    webview,
                    "error",
                    &format!(
                        "{}: {}",
                        copy.toast_local_link_err_prefix,
                        err.localized_message(lang)
                    ),
                );
            }
        },
        IpcCommand::NavigateFolder { delta } => {
            let force_immediately = !state.settings.confirm_unsaved_discard;
            match state.navigate_folder_sibling(delta, force_immediately) {
                Ok(GuardOutcome::NeedsConfirmation) => {
                    let confirmed = confirm_unsaved_dialog(
                        window,
                        copy.unsaved_title,
                        copy.navigate_discard_msg,
                        copy.navigate_discard_btn,
                        copy.cancel_btn,
                    );
                    if confirmed {
                        match state.navigate_folder_sibling(delta, true) {
                            Ok(_) => push_state(webview, window, state),
                            Err(err) => push_toast(webview, "error", &err.localized_message(lang)),
                        }
                    }
                }
                Ok(GuardOutcome::Completed) => {
                    push_state(webview, window, state);
                }
                Err(err) => push_toast(webview, "error", &err.localized_message(lang)),
            }
        }
        IpcCommand::UpdateSettings { settings } => {
            state.apply_settings(settings);
            let new_lang = state.resolved_lang();
            let new_copy = dialog_copy(new_lang);
            if let Err(err) = save_settings_to(&state.settings_path, &state.settings) {
                push_toast(webview, "error", &err.localized_message(new_lang));
            } else {
                push_toast(webview, "info", new_copy.toast_settings_saved);
            }
            push_state(webview, window, state);
        }
        IpcCommand::ResetSettings => {
            state.reset_settings();
            let new_lang = state.resolved_lang();
            let new_copy = dialog_copy(new_lang);
            if let Err(err) = save_settings_to(&state.settings_path, &state.settings) {
                push_toast(webview, "error", &err.localized_message(new_lang));
            } else {
                push_toast(webview, "info", new_copy.toast_settings_reset);
            }
            push_state(webview, window, state);
        }
    }
}

fn collect_cli_files() -> Vec<PathBuf> {
    std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.exists() && p.is_file() && is_supported_markdown_path(Path::new(p)))
        .collect()
}

fn run() -> Result<(), (AppError, graphite::i18n::ResolvedLang)> {
    let system_lang = detect_windows_language();
    let (settings_path, is_portable) = resolve_settings_location();
    let settings = load_settings_from(&settings_path);
    let mut state = AppState::from_settings(settings, settings_path, is_portable, system_lang);
    let initial_lang = state.resolved_lang();

    for path in collect_cli_files() {
        let _ = state.open_file(&path);
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let ipc_proxy = event_loop.create_proxy();
    let drop_proxy = event_loop.create_proxy();
    let sync_proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title(state.window_title())
        .with_inner_size(LogicalSize::new(1320.0, 880.0))
        .with_min_inner_size(LogicalSize::new(760.0, 500.0))
        .with_window_icon(load_window_icon())
        .build(&event_loop)
        .map_err(|e| (AppError::Window(e.to_string()), initial_lang))?;

    let mut web_context = WebContext::new(webview_data_dir());
    let protocol_dirs = Arc::clone(&state.tab_base_dirs);

    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_hotkeys_zoom(false)
        .with_custom_protocol("graphite".into(), move |_webview_id, request| {
            handle_custom_protocol(request.uri().path(), &protocol_dirs)
        })
        .with_url("http://graphite.localhost/index.html")
        .with_navigation_handler(|uri| uri.starts_with("http://graphite.localhost/"))
        .with_ipc_handler(move |request| {
            let body = request.body().clone();
            let _ = ipc_proxy.send_event(UserEvent::Ipc(body));
        })
        .with_drag_drop_handler(move |event| match event {
            DragDropEvent::Drop { paths, .. } => {
                let valid: Vec<PathBuf> = paths
                    .into_iter()
                    .filter(|p| p.is_file() && is_supported_markdown_path(p))
                    .collect();
                if !valid.is_empty() {
                    let _ = drop_proxy.send_event(UserEvent::DroppedFiles(valid));
                }
                true
            }
            DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => true,
            _ => false,
        })
        .build(&window)
        .map_err(|e| (AppError::WebView(e.to_string()), initial_lang))?;

    let mut bounds_tracker = WindowBoundsTracker::new(&window);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(UserEvent::Ipc(payload)) => {
                handle_ipc_command(
                    &payload,
                    &mut state,
                    &webview,
                    &window,
                    &mut bounds_tracker,
                    &sync_proxy,
                );
            }
            Event::UserEvent(UserEvent::DroppedFiles(paths)) => {
                open_paths(paths, &mut state, &webview, &window);
            }
            Event::UserEvent(UserEvent::SyncBounds) => {
                sync_webview_bounds(&window, &webview);
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                if new_size.width > 0 && new_size.height > 0 {
                    sync_webview_bounds(&window, &webview);
                }
                if !state.fullscreen {
                    bounds_tracker.record_normal(&window);
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Moved(_),
                ..
            } => {
                if !state.fullscreen {
                    bounds_tracker.record_normal(&window);
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if state.has_any_dirty_tabs() && state.settings.confirm_unsaved_discard {
                    let lang = state.resolved_lang();
                    let copy = dialog_copy(lang);
                    let names = state.dirty_tab_titles().join(", ");
                    let confirmed = confirm_unsaved_dialog(
                        &window,
                        copy.unsaved_title,
                        &copy.close_window_msg(lang, &names),
                        copy.close_window_btn,
                        copy.cancel_btn,
                    );
                    if confirmed {
                        *control_flow = ControlFlow::Exit;
                    }
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}

fn main() {
    if let Err((err, lang)) = run() {
        let copy = dialog_copy(lang);
        MessageDialog::new()
            .set_level(MessageLevel::Error)
            .set_title(copy.error_title)
            .set_description(err.localized_message(lang))
            .set_buttons(MessageButtons::Ok)
            .show();
        std::process::exit(1);
    }
}
