use percent_encoding::{AsciiSet, CONTROLS, percent_decode_str, utf8_percent_encode};
use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Sentinel HTML emitted for explicit page break directives outside fenced code blocks.
pub const PAGEBREAK_HTML: &str = r#"<div class="graphite-pagebreak" data-pagebreak="true"></div>"#;

/// Characters percent-encoded within each relative image path segment.
const PATH_SEGMENT_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'^')
    .add(b'\\')
    .add(b'[')
    .add(b']')
    .add(b'|');

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TocEntry {
    pub id: String,
    pub level: u8,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderedMarkdown {
    pub html: String,
    pub toc: Vec<TocEntry>,
}

/// Renders Markdown source into sanitized HTML (with TeX math enabled) and extracts an H1-H4 TOC.
pub fn render_markdown(source: &str, tab_id: u64) -> RenderedMarkdown {
    render_markdown_with_options(source, tab_id, true)
}

/// Renders Markdown source into sanitized HTML with configurable TeX math parsing.
pub fn render_markdown_with_options(
    source: &str,
    tab_id: u64,
    enable_math: bool,
) -> RenderedMarkdown {
    let preprocessed = preprocess_pagebreaks(source);

    let mut options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES;
    if enable_math {
        options |= Options::ENABLE_MATH;
    }

    let parser = Parser::new_ext(&preprocessed, options);
    let mut toc = Vec::new();
    let mut events: Vec<Event<'_>> = Vec::new();

    let mut in_heading_level: Option<u8> = None;
    let mut heading_text = String::new();
    let mut heading_start_idx: Option<usize> = None;
    let mut heading_counter: usize = 0;

    let mut in_math_fence = false;
    let mut math_fence_buf = String::new();

    for event in parser {
        if in_math_fence {
            match event {
                Event::Text(t) => math_fence_buf.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    in_math_fence = false;
                    let escaped = escape_html_text(&math_fence_buf);
                    math_fence_buf.clear();
                    events.push(Event::Html(CowStr::Boxed(
                        format!(r#"<div class="math math-display">{escaped}</div>"#)
                            .into_boxed_str(),
                    )));
                }
                _ => {}
            }
            continue;
        }

        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(ref lang)))
                if enable_math && lang.trim().eq_ignore_ascii_case("math") =>
            {
                in_math_fence = true;
                math_fence_buf.clear();
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let lvl = heading_level_num(level);
                in_heading_level = Some(lvl);
                heading_text.clear();
                heading_start_idx = Some(events.len());
                events.push(Event::Start(Tag::Heading {
                    level,
                    id: None,
                    classes: Vec::new(),
                    attrs: Vec::new(),
                }));
            }
            Event::End(TagEnd::Heading(level)) => {
                let lvl = heading_level_num(level);
                let mut assigned_id: Option<String> = None;
                if lvl <= 4 {
                    let id = format!("toc-sec-{heading_counter}");
                    heading_counter += 1;
                    let trimmed = heading_text.trim().to_string();
                    if !trimmed.is_empty() {
                        toc.push(TocEntry {
                            id: id.clone(),
                            level: lvl,
                            text: trimmed,
                        });
                        assigned_id = Some(id);
                    }
                }

                if let (Some(start_idx), Some(id)) = (heading_start_idx.take(), assigned_id)
                    && let Some(Event::Start(Tag::Heading { id: heading_id, .. })) =
                        events.get_mut(start_idx)
                {
                    *heading_id = Some(CowStr::Boxed(id.into_boxed_str()));
                }

                in_heading_level = None;
                heading_text.clear();
                events.push(Event::End(TagEnd::Heading(level)));
            }
            Event::Text(ref t)
            | Event::Code(ref t)
            | Event::InlineMath(ref t)
            | Event::DisplayMath(ref t) => {
                if in_heading_level.is_some() {
                    heading_text.push_str(t);
                }
                events.push(event);
            }
            Event::SoftBreak | Event::HardBreak => {
                if in_heading_level.is_some() {
                    heading_text.push(' ');
                }
                events.push(event);
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let rewritten = rewrite_link_url(&dest_url);
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: CowStr::Boxed(rewritten.into_boxed_str()),
                    title,
                    id,
                }));
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let rewritten = rewrite_image_url(&dest_url, tab_id);
                events.push(Event::Start(Tag::Image {
                    link_type,
                    dest_url: CowStr::Boxed(rewritten.into_boxed_str()),
                    title,
                    id,
                }));
            }
            Event::Html(raw) => {
                let trimmed = raw.trim();
                if is_pagebreak_directive(trimmed) {
                    events.push(Event::Html(CowStr::Borrowed(PAGEBREAK_HTML)));
                } else {
                    let rewritten = rewrite_raw_html_img_srcs(&raw, tab_id);
                    events.push(Event::Html(CowStr::Boxed(rewritten.into_boxed_str())));
                }
            }
            Event::InlineHtml(raw) => {
                let rewritten = rewrite_raw_html_img_srcs(&raw, tab_id);
                events.push(Event::InlineHtml(CowStr::Boxed(rewritten.into_boxed_str())));
            }
            other => events.push(other),
        }
    }

    let mut raw_html = String::with_capacity(preprocessed.len().saturating_mul(2));
    html::push_html(&mut raw_html, events.into_iter());

    let sanitized = sanitize_html(&raw_html);
    RenderedMarkdown {
        html: sanitized,
        toc,
    }
}

fn heading_level_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn is_pagebreak_directive(trimmed: &str) -> bool {
    let lower = trimmed.to_ascii_lowercase();
    lower == "<!-- pagebreak -->"
        || lower == "<!--pagebreak-->"
        || lower == "<!-- page-break -->"
        || lower == "<!--page-break-->"
        || lower == r#"<div class="page-break"></div>"#
        || lower == r#"<div class='page-break'></div>"#
        || lower == r#"<div class="graphite-pagebreak" data-pagebreak="true"></div>"#
}

/// Converts standalone pagebreak directives outside fenced code blocks into safe HTML blocks.
fn preprocess_pagebreaks(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + 64);
    let mut in_fence: Option<(char, usize)> = None;

    for segment in source.split_inclusive('\n') {
        let line = segment.trim_end_matches(['\r', '\n']);
        let trimmed = line.trim();

        if let Some((fence_char, fence_len)) = in_fence {
            if is_closing_fence(trimmed, fence_char, fence_len) {
                in_fence = None;
            }
            out.push_str(segment);
            continue;
        }

        if let Some(opening) = detect_opening_fence(trimmed) {
            in_fence = Some(opening);
            out.push_str(segment);
            continue;
        }

        if is_pagebreak_directive(trimmed) {
            out.push('\n');
            out.push_str(PAGEBREAK_HTML);
            out.push_str("\n\n");
        } else {
            out.push_str(segment);
        }
    }

    out
}

fn detect_opening_fence(trimmed: &str) -> Option<(char, usize)> {
    let mut chars = trimmed.chars();
    let first = chars.next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let mut count = 1usize;
    for ch in chars {
        if ch == first {
            count += 1;
        } else {
            break;
        }
    }
    if count >= 3 {
        Some((first, count))
    } else {
        None
    }
}

fn is_closing_fence(trimmed: &str, fence_char: char, min_len: usize) -> bool {
    let mut count = 0usize;
    for ch in trimmed.chars() {
        if ch == fence_char {
            count += 1;
        } else if ch.is_whitespace() {
            continue;
        } else {
            return false;
        }
    }
    count >= min_len
}

/// Preserves safe local Markdown links (`C:\...`, `file:///.../*.md`, and relative paths)
/// while letting `ammonia` strip dangerous schemes (`javascript:`, `data:`, non-md `file:`).
fn rewrite_link_url(raw_url: &str) -> String {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return trimmed.to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        return trimmed.to_string();
    }
    if lower.starts_with("javascript:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("data:")
    {
        return trimmed.to_string();
    }

    if let Some(local_part) = crate::file_io::strip_file_url(trimmed) {
        let before_hash = local_part.split(['#', '?']).next().unwrap_or(local_part);
        let decoded = percent_decode_str(before_hash).decode_utf8_lossy();
        if crate::file_io::is_supported_markdown_path(std::path::Path::new(decoded.as_ref())) {
            let encoded = utf8_percent_encode(local_part, PATH_SEGMENT_ENCODE_SET);
            return format!("/open-local/{encoded}");
        }
        return trimmed.to_string();
    }

    if crate::file_io::is_windows_abs_path(trimmed) {
        let normalized = trimmed.replace('\\', "/");
        let before_hash = normalized.split(['#', '?']).next().unwrap_or(&normalized);
        let decoded = percent_decode_str(before_hash).decode_utf8_lossy();
        if crate::file_io::is_supported_markdown_path(std::path::Path::new(decoded.as_ref())) {
            let encoded = utf8_percent_encode(&normalized, PATH_SEGMENT_ENCODE_SET);
            return format!("/open-local/{encoded}");
        }
        return trimmed.to_string();
    }

    trimmed.replace('\\', "/")
}

/// Rewrites relative image paths to Graphite's tab-scoped `/asset/<tab_id>/...` route.
pub fn rewrite_image_url(raw_url: &str, tab_id: u64) -> String {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return String::new();
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("data:text/")
        || lower.starts_with("data:application/")
        || lower.starts_with("file:")
    {
        return String::new();
    }

    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("data:image/")
    {
        return trimmed.to_string();
    }

    if trimmed.starts_with("/asset/") {
        return trimmed.to_string();
    }

    // Strip optional query/fragment when encoding local path segments.
    let path_only = trimmed
        .split(['?', '#'])
        .next()
        .unwrap_or(trimmed)
        .replace('\\', "/");

    let mut encoded_segments = Vec::new();
    for seg in path_only.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        // Decode once first so pre-encoded Markdown URLs (e.g. `%20`) are never double-encoded.
        let decoded = percent_decode_str(seg).decode_utf8_lossy();
        encoded_segments.push(utf8_percent_encode(&decoded, PATH_SEGMENT_ENCODE_SET).to_string());
    }

    if encoded_segments.is_empty() {
        return String::new();
    }

    format!("/asset/{tab_id}/{}", encoded_segments.join("/"))
}

/// Rewrites `src="..."` or `src='...'` inside raw HTML `<img>` fragments without pulling regex.
fn rewrite_raw_html_img_srcs(html: &str, tab_id: u64) -> String {
    let lower = html.to_ascii_lowercase();
    if !lower.contains("<img") {
        return html.to_string();
    }

    let mut result = String::with_capacity(html.len() + 32);
    let mut cursor = 0usize;

    while let Some(rel_pos) = lower[cursor..].find("<img") {
        let img_start = cursor + rel_pos;
        result.push_str(&html[cursor..img_start]);

        let Some(rel_end) = html[img_start..].find('>') else {
            result.push_str(&html[img_start..]);
            return result;
        };
        let img_end = img_start + rel_end + 1;
        let tag = &html[img_start..img_end];
        result.push_str(&rewrite_img_tag_src(tag, tab_id));
        cursor = img_end;
    }

    result.push_str(&html[cursor..]);
    result
}

fn rewrite_img_tag_src(tag: &str, tab_id: u64) -> String {
    let lower = tag.to_ascii_lowercase();
    let mut search_from = 0usize;

    while let Some(rel_src) = lower[search_from..].find("src") {
        let pos = search_from + rel_src;
        let prev_is_ws = pos > 0 && tag.as_bytes()[pos - 1].is_ascii_whitespace();
        if !prev_is_ws {
            search_from = pos + 3;
            continue;
        }
        let after_src = pos + 3;
        let ws_skip = tag[after_src..]
            .bytes()
            .take_while(|b| b.is_ascii_whitespace())
            .count();
        let eq_pos = after_src + ws_skip;
        if tag.as_bytes().get(eq_pos) != Some(&b'=') {
            search_from = eq_pos;
            continue;
        }
        let after_eq = eq_pos + 1;
        let ws2 = tag[after_eq..]
            .bytes()
            .take_while(|b| b.is_ascii_whitespace())
            .count();
        let val_start = after_eq + ws2;
        let Some(&quote_byte) = tag.as_bytes().get(val_start) else {
            break;
        };

        if quote_byte == b'"' || quote_byte == b'\'' {
            let inner_start = val_start + 1;
            if let Some(rel_close) = tag[inner_start..].find(quote_byte as char) {
                let inner_end = inner_start + rel_close;
                let orig = &tag[inner_start..inner_end];
                let rewritten = rewrite_image_url(orig, tab_id);
                let mut out = String::with_capacity(tag.len() + 24);
                out.push_str(&tag[..inner_start]);
                out.push_str(&rewritten);
                out.push_str(&tag[inner_end..]);
                return out;
            }
        }
        break;
    }

    tag.to_string()
}

fn escape_html_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn sanitize_html(raw_html: &str) -> String {
    let mut builder = ammonia::Builder::default();

    builder.add_tags(["input"]);
    builder.add_tag_attributes("input", ["checked", "disabled"]);

    for heading in ["h1", "h2", "h3", "h4", "h5", "h6"] {
        builder.add_tag_attributes(heading, ["id"]);
    }

    builder.add_tag_attributes("div", ["id", "data-pagebreak"]);
    builder.add_allowed_classes("div", ["graphite-pagebreak", "math", "math-display"]);
    builder.add_tag_attributes("code", ["class"]);
    builder.add_tag_attributes("span", ["class"]);
    builder.add_tag_attributes("img", ["src", "alt", "title", "loading", "width", "height"]);
    builder.add_tag_attributes("a", ["href", "title", "target"]);
    builder.add_tag_attributes("th", ["align", "colspan", "rowspan"]);
    builder.add_tag_attributes("td", ["align", "colspan", "rowspan"]);
    builder.add_tag_attributes("ol", ["start"]);
    builder.add_allowed_classes("li", ["footnote-definition"]);
    builder.add_allowed_classes("sup", ["footnote-reference"]);

    // Enforce safe URL schemes while keeping Graphite's relative `/asset/{tab_id}/...` route.
    builder.url_relative(ammonia::UrlRelative::PassThrough);
    let schemes: HashSet<&str> = ["http", "https", "mailto", "data"].into_iter().collect();
    builder.url_schemes(schemes);

    // Explicitly strip dangerous attribute values via clean_content_tags and link rel.
    let clean_tags: HashSet<&str> = ["script", "style", "iframe", "object", "embed", "form"]
        .into_iter()
        .collect();
    builder.clean_content_tags(clean_tags);

    let mut fixed_attr_values: HashMap<&str, HashMap<&str, &str>> = HashMap::new();
    let mut input_rules = HashMap::new();
    input_rules.insert("type", "checkbox");
    fixed_attr_values.insert("input", input_rules);
    builder.set_tag_attribute_values(fixed_attr_values);

    builder.link_rel(Some("noopener noreferrer"));
    builder.attribute_filter(|element, attribute, value| {
        let lower_val = value.trim().to_ascii_lowercase();
        if element == "a" && attribute == "href" && lower_val.starts_with("data:") {
            return None;
        }
        if element == "img"
            && attribute == "src"
            && lower_val.starts_with("data:")
            && !lower_val.starts_with("data:image/")
        {
            return None;
        }
        Some(value.into())
    });
    builder.clean(raw_html).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_korean_and_english_toc_and_preserves_ids() {
        let md = "\
# 1. 개요 Overview
본문입니다.
## 1.1 핵심 목표
### 1.1.1 세부 전략
#### 1.1.1.1 체크 항목
##### 무시되는 다섯 번째 제목
";
        let rendered = render_markdown(md, 1);
        assert_eq!(rendered.toc.len(), 4);
        assert_eq!(rendered.toc[0].id, "toc-sec-0");
        assert_eq!(rendered.toc[0].level, 1);
        assert_eq!(rendered.toc[0].text, "1. 개요 Overview");
        assert_eq!(rendered.toc[3].level, 4);
        assert!(rendered.html.contains(r#"id="toc-sec-0""#));
        assert!(rendered.html.contains(r#"id="toc-sec-3""#));
    }

    #[test]
    fn renders_gfm_tables_tasklists_and_strikethrough() {
        let md = "\
| 항목 | 상태 |
| :--- | :---: |
| A4 레이아웃 | ~~보류~~ 완료 |

- [x] 읽기 전용 잠금
- [ ] A4 인쇄 검증
";
        let rendered = render_markdown(md, 3);
        assert!(rendered.html.contains("<table>"));
        assert!(rendered.html.contains("<del>보류</del>"));
        assert!(rendered.html.contains(r#"type="checkbox""#));
        assert!(rendered.html.contains("checked="));
    }

    #[test]
    fn pagebreak_converts_outside_fence_only() {
        let md = "\
첫 번째 페이지

<!-- pagebreak -->

두 번째 페이지

```markdown
<!-- pagebreak -->
```

<!-- page-break -->

세 번째 페이지
";
        let rendered = render_markdown(md, 1);
        let count = rendered.html.matches(r#"data-pagebreak="true""#).count();
        assert_eq!(
            count, 2,
            "code-fenced pagebreak must stay literal: {}",
            rendered.html
        );
        assert!(rendered.html.contains("&lt;!-- pagebreak --&gt;"));
    }

    #[test]
    fn rewrites_relative_images_and_preserves_external_urls() {
        let md = "\
![한글 도표](<./img/한글 도표.png>)

![인코딩](./img/도표%20v2.png)

![외부](https://example.com/pic.png)

![데이터](data:image/png;base64,AAAA)

<img src=\"assets/arch diagram.svg\" alt=\"arch\">
";
        let rendered = render_markdown(md, 7);
        assert!(
            rendered
                .html
                .contains("/asset/7/img/%ED%95%9C%EA%B8%80%20%EB%8F%84%ED%91%9C.png"),
            "html was: {}",
            rendered.html
        );
        assert!(
            rendered
                .html
                .contains("/asset/7/img/%EB%8F%84%ED%91%9C%20v2.png"),
            "double-encoding detected! html was: {}",
            rendered.html
        );
        assert!(rendered.html.contains("https://example.com/pic.png"));
        assert!(rendered.html.contains("data:image/png;base64,AAAA"));
        assert!(
            rendered.html.contains("/asset/7/assets/arch%20diagram.svg"),
            "html was: {}",
            rendered.html
        );
    }

    #[test]
    fn neutralizes_xss_payloads_strictly() {
        let md = "\
<script>alert('xss')</script>

<img src=\"x\" onerror=\"alert(1)\">

[악성 링크](javascript:alert(1))

<a href=\"javascript:alert(9)\">raw js link</a>

<a href=\"data:text/html,<script>alert(1)</script>\">data link</a>

<iframe src=\"https://evil.example\"></iframe>

<div onclick=\"alert(2)\">본문</div>

<input type=\"text\" value=\"spoof\">
";
        let rendered = render_markdown(md, 1);
        let lower = rendered.html.to_ascii_lowercase();
        assert!(!lower.contains("<script"), "{}", rendered.html);
        assert!(!lower.contains("onerror="), "{}", rendered.html);
        assert!(!lower.contains("onclick="), "{}", rendered.html);
        assert!(!lower.contains("javascript:"), "{}", rendered.html);
        assert!(!lower.contains("data:text/html"), "{}", rendered.html);
        assert!(!lower.contains("<iframe"), "{}", rendered.html);
        assert!(!lower.contains(r#"type="text""#), "{}", rendered.html);
        assert!(!lower.contains("value="), "{}", rendered.html);
    }

    #[test]
    fn blocks_unsafe_image_schemes() {
        assert_eq!(rewrite_image_url("javascript:alert(1)", 1), "");
        assert_eq!(rewrite_image_url("file:///C:/Windows/win.ini", 1), "");
        assert_eq!(rewrite_image_url("data:text/html,<script>", 1), "");
    }

    #[test]
    fn renders_inline_display_and_fenced_math_safely() {
        let md = "\
# 오일러 공식 $e^{i\\pi} + 1 = 0$

인라인 수식 $E = mc^2$ 및 `$literal$` 코드 보존.

$$a^2 + b^2 = c^2$$

$$
\\begin{aligned}
a &= b \\\\
c &= d
\\end{aligned}
$$

```math
\\int_0^1 x^2 \\, dx = \\frac{1}{3}
```

```latex
\\frac{1}{2}
```

```rust
let price = \"$100\";
```
";
        let rendered = render_markdown(md, 1);
        assert!(
            rendered
                .html
                .contains(r#"<span class="math math-inline">E = mc^2</span>"#),
            "{}",
            rendered.html
        );
        assert!(
            rendered
                .html
                .contains(r#"<span class="math math-display">a^2 + b^2 = c^2</span>"#),
            "{}",
            rendered.html
        );
        assert!(
            rendered.html.contains(r"\begin{aligned}") && rendered.html.contains(r"\\"),
            "aligned display math broken: {}",
            rendered.html
        );
        assert!(
            rendered
                .html
                .contains(r#"<div class="math math-display">\int_0^1 x^2 \, dx = \frac{1}{3}"#),
            "fenced math block missing: {}",
            rendered.html
        );
        assert!(
            rendered.html.contains(r#"<code class="language-latex">"#),
            "latex fence should remain code block: {}",
            rendered.html
        );
        assert!(
            rendered.html.contains("<code>$literal$</code>"),
            "inline code literal $ should be preserved: {}",
            rendered.html
        );
        assert!(
            rendered.toc[0].text.contains(r"e^{i\pi} + 1 = 0"),
            "TOC should retain heading math text: {:?}",
            rendered.toc
        );

        let disabled = render_markdown_with_options(md, 1, false);
        assert!(
            !disabled.html.contains("math-inline") && !disabled.html.contains("math-display"),
            "math should be disabled when enable_math=false: {}",
            disabled.html
        );
        assert!(disabled.html.contains(r#"<code class="language-math">"#));
    }

    #[test]
    fn neutralizes_xss_inside_math_expressions() {
        let md = "\
$<script>alert(1)</script>$

$$<img src=x onerror=alert(1)>$$

```math
<script>alert(2)</script>
```
";
        let rendered = render_markdown(md, 1);
        let lower = rendered.html.to_ascii_lowercase();
        assert!(!lower.contains("<script"), "{}", rendered.html);
        assert!(!lower.contains("<img"), "{}", rendered.html);
        assert!(lower.contains("&lt;script&gt;"), "{}", rendered.html);
        assert!(
            lower.contains("&lt;img src=x onerror=alert(1)&gt;"),
            "{}",
            rendered.html
        );
    }

    #[test]
    fn rewrites_local_markdown_links_safely_and_strips_non_md_file_urls() {
        let md = "\
[상대](./02_next.md)
[역슬래시](.\\sub\\guide.md)
[절대경로](<C:\\docs\\chapter 1.md>)
[fileURL](file:///C:/docs/part.md)
[차단](file:///C:/Windows/win.ini)
[JS차단](javascript:alert(1))
";
        let rendered = render_markdown(md, 1);
        assert!(
            rendered.html.contains(r#"href="./02_next.md""#),
            "{}",
            rendered.html
        );
        assert!(
            rendered.html.contains(r#"href="./sub/guide.md""#),
            "{}",
            rendered.html
        );
        assert!(
            rendered.html.contains(r#"href="/open-local/"#),
            "{}",
            rendered.html
        );
        assert!(!rendered.html.contains("win.ini"), "{}", rendered.html);
        assert!(!rendered.html.contains("javascript:"), "{}", rendered.html);
    }
}
