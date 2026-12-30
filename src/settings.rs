use crate::error::AppError;
use crate::i18n::LanguagePref;
use crate::state::{ViewMode, ZOOM_DEFAULT, ZOOM_MAX, ZOOM_MIN};
use crate::theme::ThemeRegistry;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Persistent user preferences configurable through Graphite's Options menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: LanguagePref,
    pub default_view_mode: ViewMode,
    pub theme_id: String,
    pub default_zoom_percent: u16,
    pub open_toc_on_startup: bool,
    pub allow_ctrl_zoom_without_shift: bool,
    pub show_a4_page_numbers: bool,
    pub force_white_paper_on_print: bool,
    pub show_pagebreak_hint_in_notepad: bool,
    pub confirm_unsaved_discard: bool,
    pub watch_external_changes: bool,
    pub editor_tab_size: u8,
    pub editor_word_wrap: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: LanguagePref::System,
            default_view_mode: ViewMode::Notepad,
            theme_id: ThemeRegistry::DEFAULT_ID.to_string(),
            default_zoom_percent: ZOOM_DEFAULT,
            open_toc_on_startup: false,
            allow_ctrl_zoom_without_shift: true,
            show_a4_page_numbers: true,
            force_white_paper_on_print: true,
            show_pagebreak_hint_in_notepad: true,
            confirm_unsaved_discard: true,
            watch_external_changes: true,
            editor_tab_size: 4,
            editor_word_wrap: true,
        }
    }
}

impl AppSettings {
    /// Clamps numeric fields and falls back invalid identifiers to safe defaults.
    pub fn sanitize(&mut self) {
        self.default_zoom_percent = self.default_zoom_percent.clamp(ZOOM_MIN, ZOOM_MAX);
        self.editor_tab_size = if self.editor_tab_size == 2 { 2 } else { 4 };
        self.theme_id = ThemeRegistry::find(&self.theme_id).id;
    }
}

/// Detects whether an executable path is running in portable mode.
/// Portable mode triggers when the filename begins with `graphite_v` or contains `portable`,
/// or when `graphite.portable` / `graphite.settings.json` sits beside the executable.
pub fn is_portable_executable(exe_path: &Path) -> bool {
    if let Some(stem) = exe_path.file_stem().and_then(|s| s.to_str()) {
        let lower = stem.to_ascii_lowercase();
        if lower.starts_with("graphite_v") || lower.contains("portable") {
            return true;
        }
    }
    if let Some(dir) = exe_path.parent()
        && (dir.join("graphite.portable").exists() || dir.join("graphite.settings.json").exists())
    {
        return true;
    }
    false
}

/// Resolves the settings JSON path and whether Graphite is operating in portable mode.
pub fn resolve_settings_location() -> (PathBuf, bool) {
    let exe_path = std::env::current_exe().ok();
    if let Some(ref exe) = exe_path
        && is_portable_executable(exe)
        && let Some(dir) = exe.parent()
    {
        let portable_path = dir.join("graphite.settings.json");
        if dir_looks_writable(dir) {
            return (portable_path, true);
        }
    }

    let appdata = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    (appdata.join("Graphite").join("settings.json"), false)
}

fn dir_looks_writable(dir: &Path) -> bool {
    let probe = dir.join(".graphite_write_probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Loads settings from disk, gracefully returning sanitized defaults on missing or invalid JSON.
pub fn load_settings_from(path: &Path) -> AppSettings {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    let mut parsed: AppSettings = serde_json::from_str(&raw).unwrap_or_default();
    parsed.sanitize();
    parsed
}

/// Saves settings as formatted JSON, creating parent directories if required.
pub fn save_settings_to(path: &Path, settings: &AppSettings) -> Result<(), AppError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
    {
        fs::create_dir_all(parent).map_err(|e| {
            AppError::io(
                format!("설정 폴더를 생성할 수 없습니다 ({})", parent.display()),
                e,
            )
        })?;
    }
    let mut clean = settings.clone();
    clean.sanitize();
    let json = serde_json::to_string_pretty(&clean)?;
    fs::write(path, json)
        .map_err(|e| AppError::io(format!("설정을 저장할 수 없습니다 ({})", path.display()), e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn detects_portable_executables_by_name_and_marker() {
        let dir = TempDir::new().expect("tempdir");
        assert!(is_portable_executable(
            &dir.path().join("Graphite_v1.0.0.exe")
        ));
        assert!(is_portable_executable(
            &dir.path().join("Graphite-Portable.exe")
        ));
        assert!(!is_portable_executable(&dir.path().join("graphite.exe")));

        fs::write(dir.path().join("graphite.portable"), b"").expect("marker");
        assert!(is_portable_executable(&dir.path().join("graphite.exe")));
    }

    #[test]
    fn sanitizes_out_of_range_settings() {
        let mut s = AppSettings {
            default_zoom_percent: 999,
            editor_tab_size: 7,
            theme_id: "unknown-id".into(),
            ..AppSettings::default()
        };
        s.sanitize();
        assert_eq!(s.default_zoom_percent, ZOOM_MAX);
        assert_eq!(s.editor_tab_size, 4);
        assert_eq!(s.theme_id, ThemeRegistry::DEFAULT_ID);

        s.default_zoom_percent = 1;
        s.editor_tab_size = 2;
        s.sanitize();
        assert_eq!(s.default_zoom_percent, ZOOM_MIN);
        assert_eq!(s.editor_tab_size, 2);
    }

    #[test]
    fn saves_loads_and_recovers_corrupt_settings() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("settings.json");

        let custom = AppSettings {
            language: LanguagePref::En,
            default_view_mode: ViewMode::LayoutA4,
            theme_id: "report-serif".into(),
            default_zoom_percent: 120,
            open_toc_on_startup: true,
            allow_ctrl_zoom_without_shift: false,
            show_a4_page_numbers: false,
            force_white_paper_on_print: false,
            show_pagebreak_hint_in_notepad: false,
            confirm_unsaved_discard: false,
            watch_external_changes: false,
            editor_tab_size: 2,
            editor_word_wrap: false,
        };
        save_settings_to(&path, &custom).expect("save");
        assert_eq!(load_settings_from(&path), custom);

        fs::write(&path, "{broken json").expect("corrupt");
        assert_eq!(load_settings_from(&path), AppSettings::default());
    }
}
