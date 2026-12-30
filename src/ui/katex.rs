/// Offline bundled KaTeX v0.19.5 assets (MIT License) served via Graphite's custom protocol.
pub const KATEX_JS: &str = include_str!("../../assets/vendor/katex/katex.min.js");
pub const KATEX_CSS: &str = include_str!("../../assets/vendor/katex/katex.min.css");

/// Resolves an embedded KaTeX `.woff2` font file by exact filename.
pub fn katex_font(filename: &str) -> Option<&'static [u8]> {
    let bytes: &'static [u8] = match filename {
        "KaTeX_AMS-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_AMS-Regular.woff2")
        }
        "KaTeX_Caligraphic-Bold.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Caligraphic-Bold.woff2")
        }
        "KaTeX_Caligraphic-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Caligraphic-Regular.woff2")
        }
        "KaTeX_Fraktur-Bold.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Fraktur-Bold.woff2")
        }
        "KaTeX_Fraktur-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Fraktur-Regular.woff2")
        }
        "KaTeX_Main-Bold.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Main-Bold.woff2")
        }
        "KaTeX_Main-BoldItalic.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Main-BoldItalic.woff2")
        }
        "KaTeX_Main-Italic.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Main-Italic.woff2")
        }
        "KaTeX_Main-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Main-Regular.woff2")
        }
        "KaTeX_Math-BoldItalic.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Math-BoldItalic.woff2")
        }
        "KaTeX_Math-Italic.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Math-Italic.woff2")
        }
        "KaTeX_SansSerif-Bold.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_SansSerif-Bold.woff2")
        }
        "KaTeX_SansSerif-Italic.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_SansSerif-Italic.woff2")
        }
        "KaTeX_SansSerif-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_SansSerif-Regular.woff2")
        }
        "KaTeX_Script-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Script-Regular.woff2")
        }
        "KaTeX_Size1-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Size1-Regular.woff2")
        }
        "KaTeX_Size2-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Size2-Regular.woff2")
        }
        "KaTeX_Size3-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Size3-Regular.woff2")
        }
        "KaTeX_Size4-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Size4-Regular.woff2")
        }
        "KaTeX_Typewriter-Regular.woff2" => {
            include_bytes!("../../assets/vendor/katex/fonts/KaTeX_Typewriter-Regular.woff2")
        }
        _ => return None,
    };
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn katex_bundle_is_self_contained_woff2_only() {
        assert!(KATEX_JS.len() > 100_000);
        assert!(KATEX_CSS.len() > 10_000);
        assert!(!KATEX_CSS.contains(".ttf"));
        assert!(!KATEX_CSS.contains("format(\"woff\")"));
        assert!(katex_font("../evil.woff2").is_none());

        let mut count = 0usize;
        let marker = "url(fonts/";
        let mut cursor = 0usize;
        while let Some(rel) = KATEX_CSS[cursor..].find(marker) {
            let start = cursor + rel + marker.len();
            let end = KATEX_CSS[start..].find(')').expect("closing paren") + start;
            let fname = &KATEX_CSS[start..end];
            assert!(
                katex_font(fname).is_some(),
                "CSS referenced unembedded font: {fname}"
            );
            count += 1;
            cursor = end + 1;
        }
        assert_eq!(count, 20, "expected all 20 KaTeX woff2 fonts");
    }
}
