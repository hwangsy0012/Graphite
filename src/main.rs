#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use graphite::error::AppError;
use graphite::file_io::{is_supported_markdown_path, resolve_tab_asset};
use graphite::ipc::{IpcCommand, is_safe_external_url, push_state_script, push_toast_script};
use graphite::state::{AppState, GuardOutcome};
use graphite::ui;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, Icon, Window, WindowBuilder};
use wry::http::{Response, StatusCode, header};
use wry::{DragDropEvent, WebContext, WebView, WebViewBuilder};

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icons/graphite-256.png");

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    DroppedFiles(Vec<PathBuf>),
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
) -> bool {
    let result = MessageDialog::new()
        .set_parent(window)
        .set_level(MessageLevel::Warning)
        .set_title(title)
        .set_description(message)
        .set_buttons(MessageButtons::OkCancelCustom(
            confirm_label.to_string(),
            "취소".to_string(),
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
    let mut opened = 0usize;
    for path in paths {
        match state.open_file(&path) {
            Ok(_) => opened += 1,
            Err(err) => push_toast(webview, "error", &err.user_message()),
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
    let tab_id = active.id;
    let existing_path = active.file_path.clone();
    let default_name = active.title.clone();

    let target_path: Option<PathBuf> = if let Some(path) = existing_path {
        Some(path)
    } else {
        FileDialog::new()
            .set_parent(window)
            .set_title("Markdown 파일 저장")
            .set_file_name(&default_name)
            .add_filter("Markdown", &["md", "markdown"])
            .add_filter("모든 파일", &["*"])
            .save_file()
    };

    let Some(save_path) = target_path else {
        return;
    };

    match state.save_tab(tab_id, Some(save_path)) {
        Ok(()) => {
            push_state(webview, window, state);
            push_toast(
                webview,
                "success",
                "파일을 저장하고 읽기 전용 모드로 전환했습니다.",
            );
        }
        Err(err) => {
            push_toast(webview, "error", &err.user_message());
        }
    }
}

fn handle_ipc_command(raw: &str, state: &mut AppState, webview: &WebView, window: &Window) {
    let cmd: IpcCommand = match serde_json::from_str(raw) {
        Ok(c) => c,
        Err(err) => {
            push_toast(webview, "error", &format!("내부 명령 오류: {err}"));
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
                .set_title("Markdown 파일 열기")
                .add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"])
                .add_filter("모든 파일", &["*"])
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
            if state.close_tab(id, false) == GuardOutcome::NeedsConfirmation {
                let name = state
                    .tab_by_id(id)
                    .map(|t| t.title.clone())
                    .unwrap_or_else(|| "문서".into());
                let confirmed = confirm_unsaved_dialog(
                    window,
                    "저장하지 않은 변경 사항",
                    &format!(
                        "'{name}'에 저장하지 않은 변경 사항이 있습니다.\n저장하지 않고 탭을 닫으시겠습니까?\n(원본 파일은 변경되지 않습니다.)"
                    ),
                    "저장하지 않고 닫기",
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
            push_state(webview, window, state);
        }
        IpcCommand::SetTheme { theme_id } => {
            state.set_theme(&theme_id);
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
            if state.exit_edit_without_save(id, false) == GuardOutcome::NeedsConfirmation {
                let confirmed = confirm_unsaved_dialog(
                    window,
                    "저장하지 않은 변경 사항",
                    "저장하지 않은 변경 사항이 있습니다.\n변경 사항을 버리고 읽기 전용 모드로 돌아가시겠습니까?\n(디스크 원본 파일은 변경되지 않습니다.)",
                    "버리고 돌아가기",
                );
                if confirmed {
                    state.exit_edit_without_save(id, true);
                    push_state(webview, window, state);
                    push_toast(
                        webview,
                        "info",
                        "변경 사항을 저장하지 않고 읽기 전용으로 돌아왔습니다.",
                    );
                }
            } else {
                push_state(webview, window, state);
            }
        }
        IpcCommand::ReloadTab => {
            let Some(id) = state.active_tab_id else {
                return;
            };
            match state.reload_tab(id, false) {
                Ok(GuardOutcome::NeedsConfirmation) => {
                    let confirmed = confirm_unsaved_dialog(
                        window,
                        "외부 파일 다시 불러오기",
                        "편집 중인 미저장 변경 사항이 있습니다.\n변경 사항을 버리고 디스크의 최신 파일로 새로고침하시겠습니까?",
                        "버리고 새로고침",
                    );
                    if confirmed {
                        match state.reload_tab(id, true) {
                            Ok(_) => {
                                push_state(webview, window, state);
                                push_toast(webview, "info", "파일을 다시 불러왔습니다.");
                            }
                            Err(err) => push_toast(webview, "error", &err.user_message()),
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
                        push_toast(webview, "info", "파일을 최신 상태로 새로고침했습니다.");
                    }
                }
                Err(err) => push_toast(webview, "error", &err.user_message()),
            }
        }
        IpcCommand::ToggleToc => {
            state.toggle_toc();
            push_state(webview, window, state);
        }
        IpcCommand::ToggleFullscreen => {
            state.toggle_fullscreen();
            if state.fullscreen {
                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
            } else {
                window.set_fullscreen(None);
            }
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
                    &format!("인쇄 대화상자를 열 수 없습니다: {err}"),
                );
            }
        }
        IpcCommand::PollExternalChanges => {
            if state.check_external_changes() {
                push_state(webview, window, state);
            }
        }
        IpcCommand::OpenExternalUrl { url } => {
            if is_safe_external_url(&url) {
                let _ = std::process::Command::new("explorer.exe").arg(&url).spawn();
            } else {
                push_toast(webview, "error", "허용되지 않은 외부 링크 형식입니다.");
            }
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

fn run() -> Result<(), AppError> {
    let mut state = AppState::new_with_welcome();
    for path in collect_cli_files() {
        let _ = state.open_file(&path);
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let ipc_proxy = event_loop.create_proxy();
    let drop_proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title(state.window_title())
        .with_inner_size(LogicalSize::new(1320.0, 880.0))
        .with_min_inner_size(LogicalSize::new(760.0, 500.0))
        .with_window_icon(load_window_icon())
        .build(&event_loop)
        .map_err(|e| AppError::Window(e.to_string()))?;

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
        .map_err(|e| AppError::WebView(e.to_string()))?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(UserEvent::Ipc(payload)) => {
                handle_ipc_command(&payload, &mut state, &webview, &window);
            }
            Event::UserEvent(UserEvent::DroppedFiles(paths)) => {
                open_paths(paths, &mut state, &webview, &window);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if state.has_any_dirty_tabs() {
                    let names = state.dirty_tab_titles().join(", ");
                    let confirmed = confirm_unsaved_dialog(
                        &window,
                        "저장하지 않은 변경 사항",
                        &format!(
                            "저장하지 않은 문서가 있습니다: {names}\n\n저장하지 않고 Graphite를 종료하시겠습니까?\n(디스크 원본 파일에는 변경 사항이 반영되지 않습니다.)"
                        ),
                        "저장하지 않고 종료",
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
    if let Err(err) = run() {
        MessageDialog::new()
            .set_level(MessageLevel::Error)
            .set_title("Graphite 오류")
            .set_description(err.user_message())
            .set_buttons(MessageButtons::Ok)
            .show();
        std::process::exit(1);
    }
}
