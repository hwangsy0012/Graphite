#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use flate2::read::GzDecoder;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fs;
use std::io::{Cursor, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::http::{Response, StatusCode, header};
use wry::{WebContext, WebViewBuilder};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const SETUP_HTML: &str = include_str!("setup.html");
const BRAND_SVG: &str = include_str!("../../assets/icons/graphite.svg");
const ICON_ICO: &[u8] = include_bytes!("../../assets/icons/graphite.ico");
const ICON_PNG: &[u8] = include_bytes!("../../assets/icons/graphite-256.png");
const PAYLOAD_GZ: &[u8] = include_bytes!(env!("GRAPHITE_PAYLOAD_PATH"));

#[cfg(windows)]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
    fn GetSystemDefaultUILanguage() -> u16;
}

fn detect_system_lang() -> &'static str {
    // SAFETY: Win32 language query functions accept no parameters and have no preconditions.
    let user_lang = unsafe { GetUserDefaultUILanguage() } & 0x03FF;
    if user_lang == 0x12 {
        return "ko";
    }
    if user_lang == 0x09 {
        return "en";
    }
    let sys_lang = unsafe { GetSystemDefaultUILanguage() } & 0x03FF;
    if sys_lang == 0x12 { "ko" } else { "en" }
}

fn default_install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join("Graphite")
}

fn load_window_icon() -> Option<Icon> {
    let decoder = png::Decoder::new(Cursor::new(ICON_PNG));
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

fn run_hidden(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn create_shortcut(lnk_path: &Path, target: &Path, icon: &Path, work_dir: &Path) {
    let ps_escape = |p: &Path| p.display().to_string().replace('\'', "''");
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $sc = $ws.CreateShortcut('{}'); \
         $sc.TargetPath = '{}'; \
         $sc.WorkingDirectory = '{}'; \
         $sc.IconLocation = '{},0'; \
         $sc.Description = 'Graphite — Modernist Markdown Viewer & Print Studio'; \
         $sc.Save()",
        ps_escape(lnk_path),
        ps_escape(target),
        ps_escape(work_dir),
        ps_escape(icon),
    );
    let _ = run_hidden(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ],
    );
}

fn start_menu_shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Graphite.lnk"),
    )
}

fn desktop_shortcut_path() -> Option<PathBuf> {
    let profile = std::env::var_os("USERPROFILE")?;
    Some(PathBuf::from(profile).join("Desktop").join("Graphite.lnk"))
}

fn register_file_assoc(exe_path: &Path, ico_path: &Path) {
    let icon_loc = format!("{},0", ico_path.display());
    let open_cmd = format!("\"{}\" \"%1\"", exe_path.display());

    let _ = run_hidden(
        "reg",
        &[
            "add",
            r"HKCU\Software\Classes\Graphite.Markdown",
            "/ve",
            "/d",
            "Markdown Document",
            "/f",
        ],
    );
    let _ = run_hidden(
        "reg",
        &[
            "add",
            r"HKCU\Software\Classes\Graphite.Markdown\DefaultIcon",
            "/ve",
            "/d",
            &icon_loc,
            "/f",
        ],
    );
    let _ = run_hidden(
        "reg",
        &[
            "add",
            r"HKCU\Software\Classes\Graphite.Markdown\shell\open\command",
            "/ve",
            "/d",
            &open_cmd,
            "/f",
        ],
    );
    for ext in [".md", ".markdown"] {
        let key = format!(r"HKCU\Software\Classes\{ext}\OpenWithProgids");
        let _ = run_hidden(
            "reg",
            &[
                "add",
                &key,
                "/v",
                "Graphite.Markdown",
                "/t",
                "REG_NONE",
                "/f",
            ],
        );
    }
}

fn register_uninstall_entry(install_dir: &Path, ico_path: &Path, uninst_path: &Path, kb_size: u64) {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Graphite";
    let uninst_cmd = format!("\"{}\" --uninstall", uninst_path.display());
    let kb_str = kb_size.to_string();
    let ico_str = ico_path.display().to_string();
    let dir_str = install_dir.display().to_string();

    let entries: &[(&str, &str, &str)] = &[
        ("DisplayName", "REG_SZ", "Graphite"),
        ("DisplayVersion", "REG_SZ", env!("CARGO_PKG_VERSION")),
        ("Publisher", "REG_SZ", "Graphite"),
        ("DisplayIcon", "REG_SZ", &ico_str),
        ("InstallLocation", "REG_SZ", &dir_str),
        ("UninstallString", "REG_SZ", &uninst_cmd),
        ("EstimatedSize", "REG_DWORD", &kb_str),
        ("NoModify", "REG_DWORD", "1"),
        ("NoRepair", "REG_DWORD", "1"),
    ];
    for (name, ty, val) in entries {
        let _ = run_hidden("reg", &["add", key, "/v", name, "/t", ty, "/d", val, "/f"]);
    }
}

fn unregister_registry() {
    let _ = run_hidden(
        "reg",
        &[
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Graphite",
            "/f",
        ],
    );
    let _ = run_hidden(
        "reg",
        &["delete", r"HKCU\Software\Classes\Graphite.Markdown", "/f"],
    );
    for ext in [".md", ".markdown"] {
        let key = format!(r"HKCU\Software\Classes\{ext}\OpenWithProgids");
        let _ = run_hidden("reg", &["delete", &key, "/v", "Graphite.Markdown", "/f"]);
    }
}

struct InstallOptions {
    dir: PathBuf,
    create_start_menu: bool,
    create_desktop: bool,
    register_md_assoc: bool,
    register_uninstall: bool,
}

fn perform_install(opts: &InstallOptions) -> Result<(), String> {
    fs::create_dir_all(&opts.dir).map_err(|e| format!("Failed to create folder: {e}"))?;

    let mut decoder = GzDecoder::new(PAYLOAD_GZ);
    let mut exe_bytes = Vec::new();
    decoder
        .read_to_end(&mut exe_bytes)
        .map_err(|e| format!("Failed to decompress Graphite payload: {e}"))?;

    let exe_path = opts.dir.join("graphite.exe");
    fs::write(&exe_path, &exe_bytes).map_err(|e| format!("Failed to write graphite.exe: {e}"))?;

    let ico_path = opts.dir.join("graphite.ico");
    fs::write(&ico_path, ICON_ICO).map_err(|e| format!("Failed to write graphite.ico: {e}"))?;

    let uninst_path = opts.dir.join("uninstall.exe");
    if let Ok(self_exe) = std::env::current_exe() {
        let same = fs::canonicalize(&self_exe).ok() == fs::canonicalize(&uninst_path).ok();
        if !same {
            fs::copy(&self_exe, &uninst_path)
                .map_err(|e| format!("Failed to write uninstall.exe: {e}"))?;
        }
    }

    if opts.create_start_menu
        && let Some(lnk) = start_menu_shortcut_path()
    {
        create_shortcut(&lnk, &exe_path, &ico_path, &opts.dir);
    }
    if opts.create_desktop
        && let Some(lnk) = desktop_shortcut_path()
    {
        create_shortcut(&lnk, &exe_path, &ico_path, &opts.dir);
    }
    if opts.register_md_assoc {
        register_file_assoc(&exe_path, &ico_path);
    }
    if opts.register_uninstall {
        let kb = (exe_bytes.len() as u64).div_ceil(1024);
        register_uninstall_entry(&opts.dir, &ico_path, &uninst_path, kb);
    }

    Ok(())
}

fn perform_uninstall(
    dir: &Path,
    remove_shortcuts: bool,
    remove_registry: bool,
    schedule_self_delete: bool,
) -> Result<(), String> {
    if remove_shortcuts {
        if let Some(lnk) = start_menu_shortcut_path() {
            let _ = fs::remove_file(lnk);
        }
        if let Some(lnk) = desktop_shortcut_path() {
            let _ = fs::remove_file(lnk);
        }
    }
    if remove_registry {
        unregister_registry();
    }

    let _ = fs::remove_file(dir.join("graphite.exe"));
    let _ = fs::remove_file(dir.join("graphite.ico"));

    let uninst = dir.join("uninstall.exe");
    if schedule_self_delete {
        let cmd_str = format!(
            "ping 127.0.0.1 -n 2 > nul & del /F /Q \"{}\" & rmdir /Q \"{}\"",
            uninst.display(),
            dir.display()
        );
        let _ = Command::new("cmd")
            .args(["/C", &cmd_str])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    } else {
        let _ = fs::remove_file(&uninst);
        let _ = fs::remove_dir(dir);
    }

    Ok(())
}

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum SetupCmd {
    Ready,
    Browse {
        current: String,
    },
    Install {
        dir: String,
        create_start_menu: bool,
        create_desktop: bool,
        register_md_assoc: bool,
    },
    Uninstall {
        dir: String,
    },
    Finish {
        launch: bool,
        dir: String,
    },
    Close,
}

#[derive(Debug, Serialize)]
struct SetupInit {
    lang: String,
    mode: String,
    default_dir: String,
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

fn run_cli_mode() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return None;
    }
    let no_shortcuts = args.iter().any(|a| a == "--no-shortcuts");
    let no_registry = args.iter().any(|a| a == "--no-registry");

    if args[1] == "--silent-install" {
        let opts = InstallOptions {
            dir: PathBuf::from(&args[2]),
            create_start_menu: !no_shortcuts,
            create_desktop: !no_shortcuts,
            register_md_assoc: !no_registry,
            register_uninstall: !no_registry,
        };
        return Some(if perform_install(&opts).is_ok() { 0 } else { 1 });
    }
    if args[1] == "--silent-uninstall" {
        let dir = PathBuf::from(&args[2]);
        return Some(
            if perform_uninstall(&dir, !no_shortcuts, !no_registry, false).is_ok() {
                0
            } else {
                1
            },
        );
    }
    None
}

fn main() {
    if let Some(code) = run_cli_mode() {
        std::process::exit(code);
    }

    let is_uninstall = std::env::args().any(|a| a == "--uninstall");
    let initial_dir = if is_uninstall {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(default_install_dir)
    } else {
        default_install_dir()
    };

    let lang = detect_system_lang().to_string();
    let mode = if is_uninstall { "uninstall" } else { "install" }.to_string();
    let title = if is_uninstall {
        format!("Graphite v{} — Uninstall", env!("CARGO_PKG_VERSION"))
    } else {
        format!("Graphite v{} — Setup", env!("CARGO_PKG_VERSION"))
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title(&title)
        .with_inner_size(LogicalSize::new(560.0, 440.0))
        .with_resizable(false)
        .with_window_icon(load_window_icon())
        .build(&event_loop)
        .expect("create setup window");

    let data_dir = std::env::var_os("LOCALAPPDATA")
        .map(|b| PathBuf::from(b).join("Graphite").join("SetupWebView2"));
    let mut web_context = WebContext::new(data_dir);

    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_hotkeys_zoom(false)
        .with_custom_protocol("gsetup".into(), move |_id, req| match req.uri().path() {
            "/" | "/index.html" => build_response(
                StatusCode::OK,
                "text/html; charset=utf-8",
                Cow::Borrowed(SETUP_HTML.as_bytes()),
            ),
            "/graphite.svg" => build_response(
                StatusCode::OK,
                "image/svg+xml",
                Cow::Borrowed(BRAND_SVG.as_bytes()),
            ),
            _ => build_response(
                StatusCode::NOT_FOUND,
                "text/plain",
                Cow::Borrowed(b"Not found" as &[u8]),
            ),
        })
        .with_url("http://gsetup.localhost/index.html")
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(UserEvent::Ipc(req.body().clone()));
        })
        .build(&window)
        .expect("create setup webview");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                let Ok(cmd) = serde_json::from_str::<SetupCmd>(&raw) else {
                    return;
                };
                match cmd {
                    SetupCmd::Ready => {
                        let init = SetupInit {
                            lang: lang.clone(),
                            mode: mode.clone(),
                            default_dir: initial_dir.display().to_string(),
                        };
                        let json = serde_json::to_string(&init).unwrap_or_default();
                        let _ = webview.evaluate_script(&format!("window.__setupInit({json});"));
                    }
                    SetupCmd::Browse { current } => {
                        if let Some(dir) = FileDialog::new()
                            .set_parent(&window)
                            .set_directory(Path::new(&current))
                            .pick_folder()
                        {
                            let json = serde_json::to_string(&dir.display().to_string())
                                .unwrap_or_default();
                            let _ =
                                webview.evaluate_script(&format!("window.__setupSetDir({json});"));
                        }
                    }
                    SetupCmd::Install {
                        dir,
                        create_start_menu,
                        create_desktop,
                        register_md_assoc,
                    } => {
                        let opts = InstallOptions {
                            dir: PathBuf::from(dir),
                            create_start_menu,
                            create_desktop,
                            register_md_assoc,
                            register_uninstall: true,
                        };
                        let res = match perform_install(&opts) {
                            Ok(()) => serde_json::json!({ "ok": true }),
                            Err(msg) => serde_json::json!({ "ok": false, "message": msg }),
                        };
                        let _ = webview.evaluate_script(&format!("window.__setupResult({res});"));
                    }
                    SetupCmd::Uninstall { dir } => {
                        let target = PathBuf::from(dir);
                        let res = match perform_uninstall(&target, true, true, true) {
                            Ok(()) => serde_json::json!({ "ok": true }),
                            Err(msg) => serde_json::json!({ "ok": false, "message": msg }),
                        };
                        let _ = webview.evaluate_script(&format!("window.__setupResult({res});"));
                    }
                    SetupCmd::Finish { launch, dir } => {
                        if launch {
                            let exe = PathBuf::from(dir).join("graphite.exe");
                            if exe.exists() {
                                let _ = Command::new(exe).spawn();
                            }
                        }
                        *control_flow = ControlFlow::Exit;
                    }
                    SetupCmd::Close => {
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
