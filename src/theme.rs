use crate::i18n::ResolvedLang;
use serde::{Deserialize, Serialize};

/// Shared typography and color preset applied identically to both Notepad Mode and A4 Layout Mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemePreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub is_dark: bool,
    pub font_family: String,
    pub code_font_family: String,
    pub base_font_size_pt: f32,
    pub notepad_width_pct: u8,
    pub a4_margin_top_mm: f32,
    pub a4_margin_bottom_mm: f32,
    pub a4_margin_x_mm: f32,
    pub sentence_max_ch: Option<u16>,
    pub line_height: f32,
    pub letter_spacing_em: f32,
    pub paragraph_gap_em: f32,
    pub surface_bg: String,
    pub paper_bg: String,
    pub text_color: String,
    pub heading_color: String,
    pub muted_color: String,
    pub accent_color: String,
    pub border_color: String,
    pub code_bg: String,
    pub quote_bg: String,
}

impl ThemePreset {
    /// Returns the physical printable width in millimeters inside an A4 portrait sheet (210mm).
    pub fn a4_content_width_mm(&self) -> f32 {
        210.0 - (self.a4_margin_x_mm * 2.0)
    }

    /// Returns the physical printable height in millimeters inside an A4 portrait sheet (297mm).
    pub fn a4_content_height_mm(&self) -> f32 {
        297.0 - self.a4_margin_top_mm - self.a4_margin_bottom_mm
    }

    /// Returns a copy of this preset with localized display name and description.
    pub fn localized(&self, lang: ResolvedLang) -> Self {
        let mut copy = self.clone();
        if lang == ResolvedLang::En {
            let (name, desc) = match self.id.as_str() {
                "standard" => (
                    "Standard Document (Default)",
                    "Balanced modern readability with standard A4 print margins",
                ),
                "wide-notepad" => (
                    "Wide Notepad",
                    "Higher information density with wider canvas and tighter A4 margins",
                ),
                "report-serif" => (
                    "Report Serif",
                    "Formal serif typography with generous margins for reports and papers",
                ),
                "focused-reading" => (
                    "Focused Reading",
                    "Larger type and shorter measure tailored for long-form reading",
                ),
                "tech-mono" => (
                    "Tech Mono",
                    "Crisp monospace structure ideal for specs, RFCs, and code docs",
                ),
                "graphite-dark" => (
                    "Graphite Dark",
                    "Dark on-screen theme (converts to white paper when printing)",
                ),
                _ => return copy,
            };
            copy.name = name.into();
            copy.description = desc.into();
        }
        copy
    }
}

/// Registry providing the 6 built-in Graphite shared typography presets.
pub struct ThemeRegistry;

impl ThemeRegistry {
    pub const DEFAULT_ID: &'static str = "standard";

    pub fn all() -> Vec<ThemePreset> {
        vec![
            ThemePreset {
                id: "standard".into(),
                name: "표준 문서 (기본)".into(),
                description: "균형 잡힌 현대적 문서 가독성과 A4 인쇄 표준 여백".into(),
                is_dark: false,
                font_family: "'Malgun Gothic', 'Segoe UI', system-ui, sans-serif".into(),
                code_font_family: "'Cascadia Mono', 'Consolas', 'Malgun Gothic', monospace".into(),
                base_font_size_pt: 11.0,
                notepad_width_pct: 86,
                a4_margin_top_mm: 20.0,
                a4_margin_bottom_mm: 20.0,
                a4_margin_x_mm: 20.0,
                sentence_max_ch: Some(72),
                line_height: 1.68,
                letter_spacing_em: 0.0,
                paragraph_gap_em: 0.85,
                surface_bg: "#F4F5F7".into(),
                paper_bg: "#FFFFFF".into(),
                text_color: "#1F2937".into(),
                heading_color: "#0F172A".into(),
                muted_color: "#64748B".into(),
                accent_color: "#EA580C".into(),
                border_color: "#CBD5E1".into(),
                code_bg: "#F1F5F9".into(),
                quote_bg: "#F8FAFC".into(),
            },
            ThemePreset {
                id: "wide-notepad".into(),
                name: "메모장 와이드".into(),
                description: "넓은 화면과 좁은 A4 여백으로 정보 밀도를 높인 실무형".into(),
                is_dark: false,
                font_family: "'Malgun Gothic', 'Segoe UI', sans-serif".into(),
                code_font_family: "'Cascadia Mono', 'Consolas', monospace".into(),
                base_font_size_pt: 10.5,
                notepad_width_pct: 96,
                a4_margin_top_mm: 14.0,
                a4_margin_bottom_mm: 14.0,
                a4_margin_x_mm: 12.0,
                sentence_max_ch: None,
                line_height: 1.52,
                letter_spacing_em: -0.01,
                paragraph_gap_em: 0.65,
                surface_bg: "#F3F4F6".into(),
                paper_bg: "#FFFFFF".into(),
                text_color: "#18181B".into(),
                heading_color: "#09090B".into(),
                muted_color: "#52525B".into(),
                accent_color: "#D97706".into(),
                border_color: "#D4D4D8".into(),
                code_bg: "#F4F4F5".into(),
                quote_bg: "#FAFAFA".into(),
            },
            ThemePreset {
                id: "report-serif".into(),
                name: "보고서·학술 명조".into(),
                description: "명조/세리프 서체와 넉넉한 여백을 갖춘 격식 보고서 스타일".into(),
                is_dark: false,
                font_family: "'Batang', 'Noto Serif KR', 'Georgia', serif".into(),
                code_font_family: "'Cascadia Mono', 'Consolas', 'Malgun Gothic', monospace".into(),
                base_font_size_pt: 11.0,
                notepad_width_pct: 80,
                a4_margin_top_mm: 24.0,
                a4_margin_bottom_mm: 24.0,
                a4_margin_x_mm: 25.0,
                sentence_max_ch: Some(66),
                line_height: 1.80,
                letter_spacing_em: 0.01,
                paragraph_gap_em: 0.95,
                surface_bg: "#F2EFE9".into(),
                paper_bg: "#FFFDF9".into(),
                text_color: "#22201C".into(),
                heading_color: "#11100D".into(),
                muted_color: "#6B655B".into(),
                accent_color: "#9A3412".into(),
                border_color: "#D6CFC2".into(),
                code_bg: "#F5F1E8".into(),
                quote_bg: "#FAF7F2".into(),
            },
            ThemePreset {
                id: "focused-reading".into(),
                name: "집중 독서".into(),
                description: "큰 글꼴과 짧은 문장 호흡으로 장문 독서에 최적화된 테마".into(),
                is_dark: false,
                font_family: "'Malgun Gothic', 'Segoe UI', sans-serif".into(),
                code_font_family: "'Cascadia Mono', 'Consolas', monospace".into(),
                base_font_size_pt: 12.5,
                notepad_width_pct: 70,
                a4_margin_top_mm: 26.0,
                a4_margin_bottom_mm: 26.0,
                a4_margin_x_mm: 28.0,
                sentence_max_ch: Some(56),
                line_height: 1.90,
                letter_spacing_em: 0.015,
                paragraph_gap_em: 1.10,
                surface_bg: "#EEF1F4".into(),
                paper_bg: "#FCFCFA".into(),
                text_color: "#262B33".into(),
                heading_color: "#10141A".into(),
                muted_color: "#647080".into(),
                accent_color: "#C2410C".into(),
                border_color: "#CBD2DA".into(),
                code_bg: "#F1F3F6".into(),
                quote_bg: "#F6F8FA".into(),
            },
            ThemePreset {
                id: "tech-mono".into(),
                name: "기술 명세·코딩".into(),
                description: "고정폭 폰트와 선명한 구조로 API 문서·설계서에 적합".into(),
                is_dark: false,
                font_family: "'Cascadia Mono', 'Consolas', 'Malgun Gothic', monospace".into(),
                code_font_family: "'Cascadia Mono', 'Consolas', monospace".into(),
                base_font_size_pt: 10.0,
                notepad_width_pct: 92,
                a4_margin_top_mm: 16.0,
                a4_margin_bottom_mm: 16.0,
                a4_margin_x_mm: 15.0,
                sentence_max_ch: Some(88),
                line_height: 1.60,
                letter_spacing_em: 0.0,
                paragraph_gap_em: 0.78,
                surface_bg: "#ECEFF4".into(),
                paper_bg: "#FFFFFF".into(),
                text_color: "#1E293B".into(),
                heading_color: "#0F172A".into(),
                muted_color: "#475569".into(),
                accent_color: "#0284C7".into(),
                border_color: "#CBD5E1".into(),
                code_bg: "#E2E8F0".into(),
                quote_bg: "#F1F5F9".into(),
            },
            ThemePreset {
                id: "graphite-dark".into(),
                name: "그래파이트 다크".into(),
                description: "화면 열람 전용 다크 테마 (인쇄 시 자동으로 백색 용지 전환)".into(),
                is_dark: true,
                font_family: "'Malgun Gothic', 'Segoe UI', system-ui, sans-serif".into(),
                code_font_family: "'Cascadia Mono', 'Consolas', 'Malgun Gothic', monospace".into(),
                base_font_size_pt: 11.0,
                notepad_width_pct: 86,
                a4_margin_top_mm: 20.0,
                a4_margin_bottom_mm: 20.0,
                a4_margin_x_mm: 20.0,
                sentence_max_ch: Some(72),
                line_height: 1.70,
                letter_spacing_em: 0.005,
                paragraph_gap_em: 0.85,
                surface_bg: "#0F1218".into(),
                paper_bg: "#191D26".into(),
                text_color: "#E2E8F0".into(),
                heading_color: "#F8FAFC".into(),
                muted_color: "#94A3B8".into(),
                accent_color: "#FB923C".into(),
                border_color: "#334155".into(),
                code_bg: "#11151D".into(),
                quote_bg: "#1E2430".into(),
            },
        ]
    }

    pub fn find(id: &str) -> ThemePreset {
        let all = Self::all();
        all.iter()
            .find(|t| t.id == id)
            .cloned()
            .unwrap_or_else(|| all[0].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn contains_six_unique_themes() {
        let themes = ThemeRegistry::all();
        assert_eq!(themes.len(), 6);
        let ids: HashSet<&str> = themes.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.len(), themes.len());
    }

    #[test]
    fn unknown_theme_falls_back_to_default() {
        let fallback = ThemeRegistry::find("nonexistent-theme");
        assert_eq!(fallback.id, ThemeRegistry::DEFAULT_ID);
    }

    #[test]
    fn all_themes_have_valid_a4_geometry_and_typography() {
        for theme in ThemeRegistry::all() {
            assert!(theme.base_font_size_pt >= 8.0 && theme.base_font_size_pt <= 18.0);
            assert!(theme.notepad_width_pct >= 50 && theme.notepad_width_pct <= 100);
            assert!(theme.a4_margin_x_mm * 2.0 < 120.0);
            assert!(theme.a4_content_width_mm() >= 140.0);
            assert!(theme.a4_content_height_mm() >= 200.0);
            assert!(theme.line_height >= 1.2 && theme.line_height <= 2.4);
        }
    }

    #[test]
    fn only_graphite_dark_is_flagged_dark_and_serializes() {
        let themes = ThemeRegistry::all();
        let dark_count = themes.iter().filter(|t| t.is_dark).count();
        assert_eq!(dark_count, 1);
        assert!(ThemeRegistry::find("graphite-dark").is_dark);

        let json = serde_json::to_string(&themes).expect("themes serialize");
        let parsed: Vec<ThemePreset> = serde_json::from_str(&json).expect("themes deserialize");
        assert_eq!(parsed, themes);
    }
}
