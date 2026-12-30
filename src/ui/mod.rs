pub mod katex;

pub use katex::{KATEX_CSS, KATEX_JS, katex_font};

/// Compile-time embedded UI assets served via Graphite's custom protocol.
pub const INDEX_HTML: &str = include_str!("index.html");
pub const STYLES_CSS: &str = include_str!("styles.css");
pub const APP_JS: &str = include_str!("app.js");
pub const BRAND_SVG: &str = include_str!("../../assets/icons/graphite.svg");
