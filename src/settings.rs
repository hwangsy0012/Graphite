use crate::error::AppError;
use crate::i18n::LanguagePref;
use crate::state::{ViewMode, ZOOM_DEFAULT, ZOOM_MAX, ZOOM_MIN};
use crate::theme::ThemeRegistry;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const PAPER_MIN_MM: f32 = 80.0;
pub const PAPER_MAX_MM: f32 = 600.0;
pub const MARGIN_MIN_MM: f32 = 0.0;
pub const MARGIN_MAX_MM: f32 = 80.0;
pub const MIN_PRINTABLE_MM: f32 = 40.0;
pub const LAYOUT_FONT_SCALE_MIN: u16 = 50;
pub const LAYOUT_FONT_SCALE_MAX: u16 = 200;
pub const LAYOUT_FONT_SCALE_DEFAULT: u16 = 100;

/// Built-in paper size presets for Layout Mode pagination and native printing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperPreset {
    #[default]
    A4,
    A3,
    A5,
    B5,
    Letter,
    Legal,
    Executive,
    Custom,
}

impl PaperPreset {
    /// Returns `(width_mm, height_mm)` for standard presets, or `None` for `Custom`.
    pub fn dimensions_mm(self) -> Option<(f32, f32)> {
        match self {
            Self::A4 => Some((210.0, 297.0)),
            Self::A3 => Some((297.0, 420.0)),
            Self::A5 => Some((148.0, 210.0)),
            Self::B5 => Some((182.0, 257.0)),
            Self::Letter => Some((215.9, 279.4)),
            Self::Legal => Some((215.9, 355.6)),
            Self::Executive => Some((184.2, 266.7)),
            Self::Custom => None,
        }
    }
}

fn clean_mm(v: f32, fallback: f32, min: f32, max: f32) -> f32 {
    if !v.is_finite() {
        return fallback;
    }
    let clamped = v.clamp(min, max);
    (clamped * 10.0).round() / 10.0
}

fn clamp_margin_pair(a: f32, b: f32, total_mm: f32) -> (f32, f32) {
    let max_sum = (total_mm - MIN_PRINTABLE_MM).max(0.0);
    let a = a.max(0.0);
    let b = b.max(0.0);
    let sum = a + b;
    if sum <= max_sum || sum <= f32::EPSILON {
        return (a, b);
    }
    let scale = max_sum / sum;
    let na = (a * scale * 10.0).floor() / 10.0;
    let nb = (b * scale * 10.0).floor() / 10.0;
    (na, nb)
}

/// Persistent user preferences configurable through Graphite's Options menu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: LanguagePref,
    pub default_view_mode: ViewMode,
    pub theme_id: String,
    pub default_zoom_percent: u16,
    pub open_toc_on_startup: bool,
    pub allow_ctrl_zoom_without_shift: bool,
    pub use_comfortable_width: bool,
    pub paper_preset: PaperPreset,
    pub paper_width_mm: f32,
    pub paper_height_mm: f32,
    pub use_custom_margins: bool,
    pub margin_top_mm: f32,
    pub margin_bottom_mm: f32,
    pub margin_left_mm: f32,
    pub margin_right_mm: f32,
    pub layout_font_scale_percent: u16,
    pub show_a4_page_numbers: bool,
    pub force_white_paper_on_print: bool,
    pub show_pagebreak_hint_in_notepad: bool,
    pub enable_tex_math: bool,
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
            use_comfortable_width: true,
            paper_preset: PaperPreset::A4,
            paper_width_mm: 210.0,
            paper_height_mm: 297.0,
            use_custom_margins: false,
            margin_top_mm: 20.0,
            margin_bottom_mm: 20.0,
            margin_left_mm: 20.0,
            margin_right_mm: 20.0,
            layout_font_scale_percent: LAYOUT_FONT_SCALE_DEFAULT,
            show_a4_page_numbers: true,
            force_white_paper_on_print: true,
            show_pagebreak_hint_in_notepad: true,
            enable_tex_math: true,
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
        self.layout_font_scale_percent = self
            .layout_font_scale_percent
            .clamp(LAYOUT_FONT_SCALE_MIN, LAYOUT_FONT_SCALE_MAX);
        self.editor_tab_size = if self.editor_tab_size == 2 { 2 } else { 4 };
        self.theme_id = ThemeRegistry::find(&self.theme_id).id;

        if let Some((w, h)) = self.paper_preset.dimensions_mm() {
            self.paper_width_mm = w;
            self.paper_height_mm = h;
        } else {
            self.paper_width_mm = clean_mm(self.paper_width_mm, 210.0, PAPER_MIN_MM, PAPER_MAX_MM);
            self.paper_height_mm =
                clean_mm(self.paper_height_mm, 297.0, PAPER_MIN_MM, PAPER_MAX_MM);
        }

        self.margin_top_mm = clean_mm(self.margin_top_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM);
        self.margin_bottom_mm = clean_mm(self.margin_bottom_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM);
        self.margin_left_mm = clean_mm(self.margin_left_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM);
        self.margin_right_mm = clean_mm(self.margin_right_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM);

        let (ml, mr) = clamp_margin_pair(
            self.margin_left_mm,
            self.margin_right_mm,
            self.paper_width_mm,
        );
        self.margin_left_mm = ml;
        self.margin_right_mm = mr;

        let (mt, mb) = clamp_margin_pair(
            self.margin_top_mm,
            self.margin_bottom_mm,
            self.paper_height_mm,
        );
        self.margin_top_mm = mt;
        self.margin_bottom_mm = mb;
    }

    /// Returns resolved paper dimensions `(width_mm, height_mm)` for Layout Mode and print.
    pub fn resolved_paper_mm(&self) -> (f32, f32) {
        if let Some(dims) = self.paper_preset.dimensions_mm() {
            dims
        } else {
            (
                clean_mm(self.paper_width_mm, 210.0, PAPER_MIN_MM, PAPER_MAX_MM),
                clean_mm(self.paper_height_mm, 297.0, PAPER_MIN_MM, PAPER_MAX_MM),
            )
        }
    }

    /// Returns effective margins `(top, right, bottom, left)` in mm, clamped to keep the
    /// printable area at least `MIN_PRINTABLE_MM` on both axes.
    pub fn resolved_margins_mm(&self, theme: &crate::theme::ThemePreset) -> (f32, f32, f32, f32) {
        let (pw, ph) = self.resolved_paper_mm();
        let (raw_t, raw_r, raw_b, raw_l) = if self.use_custom_margins {
            (
                clean_mm(self.margin_top_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM),
                clean_mm(self.margin_right_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM),
                clean_mm(self.margin_bottom_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM),
                clean_mm(self.margin_left_mm, 20.0, MARGIN_MIN_MM, MARGIN_MAX_MM),
            )
        } else {
            (
                theme.a4_margin_top_mm,
                theme.a4_margin_x_mm,
                theme.a4_margin_bottom_mm,
                theme.a4_margin_x_mm,
            )
        };
        let (l, r) = clamp_margin_pair(raw_l, raw_r, pw);
        let (t, b) = clamp_margin_pair(raw_t, raw_b, ph);
        (t, r, b, l)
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
            &dir.path().join("Graphite_v1.0.1.exe")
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
            layout_font_scale_percent: 500,
            editor_tab_size: 7,
            theme_id: "unknown-id".into(),
            ..AppSettings::default()
        };
        s.sanitize();
        assert_eq!(s.default_zoom_percent, ZOOM_MAX);
        assert_eq!(s.layout_font_scale_percent, LAYOUT_FONT_SCALE_MAX);
        assert_eq!(s.editor_tab_size, 4);
        assert_eq!(s.theme_id, ThemeRegistry::DEFAULT_ID);

        s.default_zoom_percent = 1;
        s.layout_font_scale_percent = 10;
        s.editor_tab_size = 2;
        s.sanitize();
        assert_eq!(s.default_zoom_percent, ZOOM_MIN);
        assert_eq!(s.layout_font_scale_percent, LAYOUT_FONT_SCALE_MIN);
        assert_eq!(s.editor_tab_size, 2);
    }

    #[test]
    fn paper_presets_default_to_a4_and_return_expected_mm() {
        let defaults = AppSettings::default();
        assert_eq!(defaults.paper_preset, PaperPreset::A4);
        assert_eq!(defaults.resolved_paper_mm(), (210.0, 297.0));
        assert!(!defaults.use_custom_margins);

        let expected = [
            (PaperPreset::A4, Some((210.0, 297.0))),
            (PaperPreset::A3, Some((297.0, 420.0))),
            (PaperPreset::A5, Some((148.0, 210.0))),
            (PaperPreset::B5, Some((182.0, 257.0))),
            (PaperPreset::Letter, Some((215.9, 279.4))),
            (PaperPreset::Legal, Some((215.9, 355.6))),
            (PaperPreset::Executive, Some((184.2, 266.7))),
            (PaperPreset::Custom, None),
        ];
        for (preset, dims) in expected {
            assert_eq!(preset.dimensions_mm(), dims);
        }
    }

    #[test]
    fn clamps_custom_paper_and_four_side_margins_safely() {
        let mut s = AppSettings {
            paper_preset: PaperPreset::Custom,
            paper_width_mm: f32::NAN,
            paper_height_mm: 999.0,
            use_custom_margins: true,
            margin_top_mm: -5.0,
            margin_bottom_mm: 99.0,
            margin_left_mm: 75.0,
            margin_right_mm: 75.0,
            ..AppSettings::default()
        };
        s.sanitize();
        assert_eq!(s.paper_width_mm, 210.0);
        assert_eq!(s.paper_height_mm, PAPER_MAX_MM);
        assert_eq!(s.margin_top_mm, 0.0);
        assert_eq!(s.margin_bottom_mm, MARGIN_MAX_MM);
        assert!(s.margin_left_mm + s.margin_right_mm <= s.paper_width_mm - MIN_PRINTABLE_MM);

        // Small custom paper with overflowing left/right margins scales proportionally
        let mut small = AppSettings {
            paper_preset: PaperPreset::Custom,
            paper_width_mm: 10.0,
            paper_height_mm: 80.0,
            use_custom_margins: true,
            margin_left_mm: 60.0,
            margin_right_mm: 20.0,
            margin_top_mm: 50.0,
            margin_bottom_mm: 50.0,
            ..AppSettings::default()
        };
        small.sanitize();
        assert_eq!(small.paper_width_mm, PAPER_MIN_MM);
        assert_eq!(small.paper_height_mm, PAPER_MIN_MM);
        assert!(small.margin_left_mm + small.margin_right_mm <= 40.0 + f32::EPSILON);
        assert!(small.margin_top_mm + small.margin_bottom_mm <= 40.0 + f32::EPSILON);
        assert!(small.margin_left_mm > small.margin_right_mm);

        // Theme margins are also clamped on tiny custom paper when use_custom_margins is false
        let focused = ThemeRegistry::find("focused-reading");
        let theme_mode = AppSettings {
            paper_preset: PaperPreset::Custom,
            paper_width_mm: 80.0,
            paper_height_mm: 80.0,
            use_custom_margins: false,
            ..AppSettings::default()
        };
        let (t, r, b, l) = theme_mode.resolved_margins_mm(&focused);
        assert!(l + r <= 40.0 + f32::EPSILON);
        assert!(t + b <= 40.0 + f32::EPSILON);

        // Custom margins override theme when enabled
        let custom_mode = AppSettings {
            paper_preset: PaperPreset::Letter,
            use_custom_margins: true,
            margin_top_mm: 30.0,
            margin_right_mm: 10.0,
            margin_bottom_mm: 15.0,
            margin_left_mm: 25.0,
            ..AppSettings::default()
        };
        assert_eq!(
            custom_mode.resolved_margins_mm(&focused),
            (30.0, 10.0, 15.0, 25.0)
        );
    }

    #[test]
    fn deserializes_v100_settings_json_with_a4_defaults() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("legacy_v100.json");
        let legacy = r#"{
            "language": "en",
            "default_view_mode": "layout_a4",
            "theme_id": "report-serif",
            "default_zoom_percent": 110
        }"#;
        fs::write(&path, legacy).expect("write legacy");
        let loaded = load_settings_from(&path);
        assert_eq!(loaded.language, LanguagePref::En);
        assert_eq!(loaded.default_view_mode, ViewMode::LayoutA4);
        assert_eq!(loaded.theme_id, "report-serif");
        assert_eq!(loaded.default_zoom_percent, 110);
        assert_eq!(loaded.paper_preset, PaperPreset::A4);
        assert_eq!(loaded.resolved_paper_mm(), (210.0, 297.0));
        assert!(!loaded.use_custom_margins);
        assert!(loaded.enable_tex_math);
        assert!(loaded.use_comfortable_width);
        assert_eq!(loaded.layout_font_scale_percent, LAYOUT_FONT_SCALE_DEFAULT);
        assert_eq!(loaded.margin_top_mm, 20.0);
        assert_eq!(loaded.margin_bottom_mm, 20.0);
        assert_eq!(loaded.margin_left_mm, 20.0);
        assert_eq!(loaded.margin_right_mm, 20.0);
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
            use_comfortable_width: false,
            paper_preset: PaperPreset::Custom,
            paper_width_mm: 160.0,
            paper_height_mm: 220.0,
            use_custom_margins: true,
            margin_top_mm: 30.0,
            margin_bottom_mm: 15.0,
            margin_left_mm: 25.0,
            margin_right_mm: 10.0,
            layout_font_scale_percent: 135,
            show_a4_page_numbers: false,
            force_white_paper_on_print: false,
            show_pagebreak_hint_in_notepad: false,
            enable_tex_math: false,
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
