use crate::settings::AppSettings;
use crate::state::{UiSnapshot, ViewMode};
use serde::Deserialize;

/// Commands sent from the embedded WebView UI to the Rust main event loop.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcCommand {
    Ready,
    OpenFilesDialog,
    NewTab,
    SelectTab { id: u64 },
    CloseTab { id: u64 },
    SetViewMode { mode: ViewMode },
    SetTheme { theme_id: String },
    ZoomStep { delta: i16 },
    SetZoom { percent: u16 },
    ResetZoom,
    SetLayoutFontScale { percent: u16 },
    ResetLayoutFontScale,
    EnterEditMode,
    UpdateDraft { content: String },
    SaveTab,
    ExitEditMode,
    ReloadTab,
    ToggleToc,
    ToggleFullscreen,
    ToggleComfortableWidth,
    UpdateScrollRatio { ratio: f64 },
    PrintDocument,
    PollExternalChanges,
    OpenExternalUrl { url: String },
    OpenLocalLink { href: String },
    NavigateFolder { delta: i8 },
    UpdateSettings { settings: AppSettings },
    ResetSettings,
}

/// Validates that an external link uses an allow-listed safe scheme with no control characters.
pub fn is_safe_external_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}

/// Serializes an `UiSnapshot` into a safe JS invocation that updates the WebView UI.
pub fn push_state_script(snapshot: &UiSnapshot) -> String {
    let json = serde_json::to_string(snapshot).unwrap_or_else(|_| "{}".to_string());
    let safe_json = escape_js_line_separators(&json);
    format!("window.__graphiteReceiveState && window.__graphiteReceiveState({safe_json});")
}

/// Serializes a transient toast notification to the embedded WebView UI.
pub fn push_toast_script(level: &str, message: &str) -> String {
    let lvl = serde_json::to_string(level).unwrap_or_else(|_| "\"info\"".to_string());
    let msg = escape_js_line_separators(
        &serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string()),
    );
    format!("window.__graphiteToast && window.__graphiteToast({lvl}, {msg});")
}

/// Triggers the floating Ctrl+F search bar or layout actions from Rust if needed.
fn escape_js_line_separators(input: &str) -> String {
    input
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_all_core_ipc_commands() {
        let cases = [
            r#"{"type":"ready"}"#,
            r#"{"type":"open_files_dialog"}"#,
            r#"{"type":"select_tab","id":3}"#,
            r#"{"type":"close_tab","id":2}"#,
            r#"{"type":"set_view_mode","mode":"layout_a4"}"#,
            r#"{"type":"set_theme","theme_id":"report-serif"}"#,
            r#"{"type":"zoom_step","delta":10}"#,
            r#"{"type":"set_layout_font_scale","percent":130}"#,
            r#"{"type":"reset_layout_font_scale"}"#,
            r#"{"type":"update_draft","content":"hello\nworld"}"#,
            r#"{"type":"save_tab"}"#,
            r#"{"type":"exit_edit_mode"}"#,
            r#"{"type":"reload_tab"}"#,
            r#"{"type":"toggle_toc"}"#,
            r#"{"type":"toggle_fullscreen"}"#,
            r#"{"type":"toggle_comfortable_width"}"#,
            r#"{"type":"print_document"}"#,
            r#"{"type":"poll_external_changes"}"#,
            r#"{"type":"open_external_url","url":"https://github.com/hwangsy0012/Graphite"}"#,
            r#"{"type":"open_local_link","href":"./02_next.md"}"#,
            r#"{"type":"navigate_folder","delta":1}"#,
            r#"{"type":"navigate_folder","delta":-1}"#,
            r#"{"type":"update_settings","settings":{"language":"en","default_view_mode":"layout_a4"}}"#,
            r#"{"type":"update_settings","settings":{"paper_preset":"letter","use_custom_margins":true,"margin_top_mm":18.5,"margin_bottom_mm":22.0,"margin_left_mm":15.0,"margin_right_mm":15.0,"enable_tex_math":false}}"#,
            r#"{"type":"reset_settings"}"#,
        ];

        for raw in cases {
            serde_json::from_str::<IpcCommand>(raw)
                .unwrap_or_else(|e| panic!("failed to parse {raw}: {e}"));
        }
    }

    #[test]
    fn escapes_unicode_line_separators_in_pushed_script() {
        let script = push_toast_script("info", "a\u{2028}b\u{2029}c");
        assert!(!script.contains('\u{2028}'));
        assert!(!script.contains('\u{2029}'));
        assert!(script.contains("\\u2028"));
        assert!(script.contains("\\u2029"));
    }

    #[test]
    fn validates_external_url_schemes_strictly() {
        assert!(is_safe_external_url(
            "https://github.com/hwangsy0012/Graphite"
        ));
        assert!(is_safe_external_url("http://example.com"));
        assert!(is_safe_external_url("mailto:user@example.com"));
        assert!(!is_safe_external_url("javascript:alert(1)"));
        assert!(!is_safe_external_url("file:///C:/Windows/win.ini"));
        assert!(!is_safe_external_url("cmd.exe /c whoami"));
        assert!(!is_safe_external_url("https://evil.com\nnewline"));
    }
}
