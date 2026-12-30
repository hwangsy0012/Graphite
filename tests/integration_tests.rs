use graphite::error::AppError;
use graphite::file_io::resolve_tab_asset;
use graphite::markdown::render_markdown;
use graphite::state::{AppState, EditMode, GuardOutcome};
use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

fn sample_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(name)
}

#[test]
fn all_sample_documents_render_cleanly_with_expected_tocs() {
    let guide = fs::read_to_string(sample_path("01_graphite_guide.md")).expect("read guide");
    let r1 = render_markdown(&guide, 1);
    assert!(r1.toc.len() >= 5, "guide toc too small: {:?}", r1.toc);
    assert!(r1.html.contains(r#"data-pagebreak="true""#));
    assert!(r1.html.contains("/asset/1/assets/sample_diagram.svg"));

    let stress = fs::read_to_string(sample_path("02_pagination_stress.md")).expect("read stress");
    let r2 = render_markdown(&stress, 2);
    assert!(r2.toc.len() >= 4);
    assert_eq!(r2.html.matches(r#"data-pagebreak="true""#).count(), 2);
    assert!(r2.html.contains("<table>"));
    assert!(r2.html.contains("<pre><code"));

    let sec = fs::read_to_string(sample_path("03_security_and_edge_cases.md")).expect("read sec");
    let r3 = render_markdown(&sec, 3);
    assert!(r3.toc.len() >= 4);

    let math = fs::read_to_string(sample_path("04_tex_math_showcase.md")).expect("read math");
    let r4 = render_markdown(&math, 4);
    assert!(r4.toc.len() >= 4);
    assert!(r4.html.contains("math-inline"));
    assert!(r4.html.contains("math-display"));
    assert!(r4.html.contains("<code>$100</code>"));
    assert!(r4.html.contains(r#"<code class="language-latex">"#));
    assert!(!r4.html.to_ascii_lowercase().contains("<script"));
}

#[test]
fn security_sample_neutralizes_all_xss_vectors_and_preserves_code_literal() {
    let sec = fs::read_to_string(sample_path("03_security_and_edge_cases.md")).expect("read sec");
    let rendered = render_markdown(&sec, 9);
    let lower = rendered.html.to_ascii_lowercase();

    assert!(
        !lower.contains("<script"),
        "script leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains("onerror="),
        "onerror leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains("onclick="),
        "onclick leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains("javascript:"),
        "javascript: leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains("<iframe"),
        "iframe leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains("data:text/html"),
        "data:text/html leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains(r#"type="text""#),
        "text input leaked: {}",
        rendered.html
    );
    assert!(
        !lower.contains("value=\"spoofed\""),
        "spoofed value leaked: {}",
        rendered.html
    );
    // Code-fenced literal pagebreak stays escaped text and does NOT become a real pagebreak div.
    assert_eq!(rendered.html.matches(r#"data-pagebreak="true""#).count(), 0);
    assert!(rendered.html.contains("&lt;!-- pagebreak --&gt;"));
}

#[test]
fn unsaved_edit_cycle_preserves_guide_file_byte_for_byte() {
    let dir = TempDir::new().expect("tempdir");
    let src_bytes = fs::read(sample_path("01_graphite_guide.md")).expect("read guide bytes");
    let target = dir.path().join("guide_copy.md");
    fs::write(&target, &src_bytes).expect("write copy");

    let mut state = AppState::new_with_welcome();
    let id = state.open_file(&target).expect("open copy");
    assert_eq!(state.tab_by_id(id).unwrap().edit_mode, EditMode::ReadOnly);

    state.enter_edit_mode(id).expect("enter edit");
    for i in 0..10 {
        state
            .update_draft(id, format!("# 변조 시도 {i}\n\n임시 내용 {i}"))
            .expect("update draft");
        assert!(state.tab_by_id(id).unwrap().is_dirty());
        assert_eq!(fs::read(&target).unwrap(), src_bytes);
    }

    assert_eq!(
        state.exit_edit_without_save(id, false),
        GuardOutcome::NeedsConfirmation
    );
    assert_eq!(
        state.exit_edit_without_save(id, true),
        GuardOutcome::Completed
    );
    assert_eq!(fs::read(&target).unwrap(), src_bytes);

    state.enter_edit_mode(id).expect("re-enter edit");
    state
        .update_draft(id, "다시 수정 후 강제 닫기".into())
        .unwrap();
    assert_eq!(state.close_tab(id, false), GuardOutcome::NeedsConfirmation);
    assert_eq!(state.close_tab(id, true), GuardOutcome::Completed);
    assert_eq!(fs::read(&target).unwrap(), src_bytes);
}

#[test]
fn explicit_save_updates_file_with_bom_and_crlf_and_rebuilds_toc() {
    let dir = TempDir::new().expect("tempdir");
    let target = dir.path().join("report.md");
    fs::write(&target, "\u{FEFF}# 초안\r\n\r\n첫 줄\r\n").expect("write");

    let mut state = AppState::new_with_welcome();
    let id = state.open_file(&target).expect("open");
    state.enter_edit_mode(id).expect("edit");
    state
        .update_draft(id, "# 최종 보고서\n\n## 요약\n본문\n".into())
        .expect("draft");
    state.save_tab(id, None).expect("save");

    let tab = state.tab_by_id(id).unwrap();
    assert_eq!(tab.edit_mode, EditMode::ReadOnly);
    assert!(!tab.is_dirty());
    assert_eq!(tab.rendered.toc.len(), 2);
    assert_eq!(tab.rendered.toc[0].text, "최종 보고서");
    assert_eq!(tab.rendered.toc[1].text, "요약");

    let raw = fs::read(&target).expect("read saved");
    assert!(raw.starts_with(&[0xEF, 0xBB, 0xBF]));
    assert_eq!(
        String::from_utf8(raw[3..].to_vec()).unwrap(),
        "# 최종 보고서\r\n\r\n## 요약\r\n본문\r\n"
    );
}

#[test]
fn external_disk_edit_triggers_flag_and_reload_preserves_scroll_ratio() {
    let dir = TempDir::new().expect("tempdir");
    let target = dir.path().join("live.md");
    fs::write(&target, "# Version 1\n").expect("write v1");

    let mut state = AppState::new_with_welcome();
    let id = state.open_file(&target).expect("open");
    state.set_scroll_ratio(0.47);

    thread::sleep(Duration::from_millis(30));
    fs::write(&target, "# Version 2\n\n## New Section\n").expect("write v2");

    assert!(state.check_external_changes());
    assert!(state.tab_by_id(id).unwrap().externally_modified);

    let outcome = state.reload_tab(id, false).expect("reload");
    assert_eq!(outcome, GuardOutcome::Completed);
    let tab = state.tab_by_id(id).unwrap();
    assert!(!tab.externally_modified);
    assert_eq!(tab.rendered.toc.len(), 2);
    assert!((tab.scroll_ratio - 0.47).abs() < 1e-6);
}

#[test]
fn asset_protocol_allows_sample_svg_and_blocks_non_images() {
    let samples_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples");
    let (bytes, mime) =
        resolve_tab_asset(&samples_dir, "assets/sample_diagram.svg").expect("svg allowed");
    assert_eq!(mime, "image/svg+xml");
    assert!(String::from_utf8_lossy(&bytes).contains("<svg"));

    let md_err = resolve_tab_asset(&samples_dir, "01_graphite_guide.md").expect_err("md blocked");
    assert!(matches!(md_err, AppError::AssetForbidden { .. }));

    let toml_err = resolve_tab_asset(&samples_dir, "../Cargo.toml").expect_err("toml blocked");
    assert!(matches!(toml_err, AppError::AssetForbidden { .. }));
}

#[test]
fn repeated_stress_renders_stay_fast() {
    let stress = fs::read_to_string(sample_path("02_pagination_stress.md")).expect("read stress");
    let start = Instant::now();
    for i in 0..10 {
        let rendered = render_markdown(&stress, i);
        assert!(rendered.html.contains("GR-45"));
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs_f32() < 1.5,
        "10x stress render took {elapsed:?}"
    );
}

#[test]
fn folder_traversal_uses_natural_numeric_order_across_hundreds() {
    let dir = TempDir::new().expect("tempdir");
    for name in [
        "100_부록.md",
        "10_마무리.md",
        "9_단원정리.md",
        "2_대기.md",
        "1_시작.md",
    ] {
        fs::write(dir.path().join(name), format!("# {name}\n")).expect("write");
    }

    let mut state = AppState::new_with_welcome();
    state
        .open_file(&dir.path().join("1_시작.md"))
        .expect("open first");

    let mut visited = vec![state.active_tab().unwrap().title.clone()];
    for _ in 0..4 {
        assert_eq!(
            state.navigate_folder_sibling(1, false).unwrap(),
            GuardOutcome::Completed
        );
        visited.push(state.active_tab().unwrap().title.clone());
    }
    assert_eq!(
        visited,
        vec![
            "1_시작.md",
            "2_대기.md",
            "9_단원정리.md",
            "10_마무리.md",
            "100_부록.md",
        ]
    );
}

#[test]
fn local_link_from_sample_opens_target_markdown_in_new_tab() {
    let mut state = AppState::new_with_welcome();
    state
        .open_file(&sample_path("05_links_and_navigation.md"))
        .expect("open sample 05");
    assert_eq!(state.tabs.len(), 1);

    let (target_id, _) = state
        .open_local_link("./04_tex_math_showcase.md")
        .expect("open math link");
    assert_eq!(state.tabs.len(), 2);
    assert_eq!(state.active_tab_id, Some(target_id));
    assert_eq!(state.active_tab().unwrap().title, "04_tex_math_showcase.md");
}
