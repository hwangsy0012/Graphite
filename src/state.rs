use crate::error::AppError;
use crate::file_io::{LineEnding, read_markdown_file, read_mtime, write_markdown_file};
use crate::markdown::{RenderedMarkdown, TocEntry, render_markdown};
use crate::theme::{ThemePreset, ThemeRegistry};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

pub const ZOOM_MIN: u16 = 40;
pub const ZOOM_MAX: u16 = 300;
pub const ZOOM_STEP: i16 = 10;
pub const ZOOM_DEFAULT: u16 = 100;

/// Built-in welcome guide shown when Graphite launches without CLI file arguments.
pub const WELCOME_MARKDOWN: &str = r#"# Graphite에 오신 것을 환영합니다

**Graphite**는 Windows 11을 위해 설계된 **모더니즘 Markdown 열람 · A4 인쇄 스튜디오**입니다.  
왼쪽 상단에서 `.md` 파일을 열거나, 탐색기에서 창 위로 파일을 끌어다 놓아 바로 열람할 수 있습니다.

---

## 1. 두 가지 열람 모드

| 모드 | 특징 | 배율(`Ctrl + Shift + +/-, 휠`) 동작 |
| :--- | :--- | :--- |
| **메모장 모드** | 페이지 구분 없이 창 너비에 맞춰 연속 리플로우 | 글꼴 크기가 커져 **한 줄당 글자 수가 감소** |
| **레이아웃 모드 (A4)** | `210mm × 297mm` A4 용지 시트 단위 자동 분할 | 줄바꿈·페이지 분할 고정, **종이 자체가 확대/축소** |

- 두 모드는 **동일한 6종 타이포그래피 테마**(글꼴 종류·크기·문단 너비·문장 너비)를 공유합니다.
- **그래파이트 다크** 테마를 선택해도 실제 A4 프린터 출력 시에는 자동으로 **백색 용지** 배색으로 전환되어 잉크를 아낍니다.

## 2. 안전한 읽기 전용 · 편집 모델

- 파일은 항상 **읽기 전용(Read-Only)** 상태로 열립니다.
- 상단 **`[편집 모드]`** 버튼을 누르면 **`[저장]`** 과 **`[편집]`** 버튼이 나타납니다.
- **`[저장]`** 을 누를 때만 디스크에 기록되며, 둘 중 어느 버튼을 눌러도 다시 읽기 전용으로 돌아옵니다.
- **자동 저장 없음**: 저장하지 않고 창을 닫으면 원본 `.md` 파일은 바이트 단위로 100% 보존됩니다.

## 3. 자주 쓰는 단축키

- `Ctrl + O`: `.md` 파일 열기 (다중 선택 가능)
- `Ctrl + Shift + (+ / - / 0 / 마우스 휠)` 또는 `Ctrl + (+ / - / 0 / 마우스 휠)`: 배율 조절
- `Ctrl + F`: 문서 내 검색
- `Ctrl + Shift + O`: 목차(Outline) 드로어 토글
- `F5`: 디스크 파일 새로고침 (외부 수정 시 상단 알림 배너 자동 표시)
- `F11`: 전체화면 전환
- `Ctrl + P`: Windows 11 A4 인쇄

> [!TIP]  
> Markdown 문서 안에 `<!-- pagebreak -->` 한 줄을 넣으면 A4 레이아웃 모드와 인쇄 시 해당 위치에서 즉시 다음 용지로 넘어갑니다.

<!-- pagebreak -->

## 4. A4 페이지 분할 미리보기

이 섹션은 `<!-- pagebreak -->` 지시어로 **두 번째 A4 용지 시트**에 배치되었습니다.  
상단 모드 토글에서 **`레이아웃 모드 (A4)`** 를 선택하면 실제 A4 용지 비율(`210 × 297 mm`)과 여백을 바로 확인할 수 있습니다.

### 체크리스트 테스트

- [x] 파일별 다중 탭 인터페이스 및 중복 열기 방지
- [x] 메모장 모드 vs A4 레이아웃 모드 실시간 전환
- [x] 6종 공유 타이포그래피 테마
- [x] 읽기 전용 기본 동작 및 미저장 원본 보호
- [x] 로컬 상대 경로 이미지, 제목 고립 방지, `<!-- pagebreak -->`
- [x] `Ctrl + F` 검색, 목차 점프, `F5` 외부 변경 감지

### 코드 블록 예시

```rust
fn main() {
    println!("Graphite — Modernist Markdown Viewer & A4 Print Studio");
}
```
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewMode {
    Notepad,
    LayoutA4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditMode {
    ReadOnly,
    Editing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardOutcome {
    Completed,
    NeedsConfirmation,
}

#[derive(Debug, Clone)]
pub struct TabState {
    pub id: u64,
    pub file_path: Option<PathBuf>,
    pub title: String,
    pub is_welcome: bool,
    pub disk_content: String,
    pub draft_content: String,
    pub has_bom: bool,
    pub line_ending: LineEnding,
    pub edit_mode: EditMode,
    pub zoom_percent: u16,
    pub scroll_ratio: f64,
    pub last_mtime: Option<SystemTime>,
    pub externally_modified: bool,
    pub rendered: RenderedMarkdown,
}

impl TabState {
    pub fn is_dirty(&self) -> bool {
        self.draft_content != self.disk_content
    }

    pub fn active_markdown(&self) -> &str {
        match self.edit_mode {
            EditMode::ReadOnly => &self.disk_content,
            EditMode::Editing => &self.draft_content,
        }
    }

    pub fn rerender(&mut self) {
        self.rendered = render_markdown(&self.disk_content, self.id);
    }
}

/// Serializable tab metadata for the WebView UI tab strip.
#[derive(Debug, Clone, Serialize)]
pub struct TabSummaryDto {
    pub id: u64,
    pub title: String,
    pub file_path: Option<String>,
    pub is_dirty: bool,
    pub edit_mode: EditMode,
    pub externally_modified: bool,
}

/// Serializable full payload for the currently active tab.
#[derive(Debug, Clone, Serialize)]
pub struct ActiveTabDto {
    pub id: u64,
    pub title: String,
    pub file_path: Option<String>,
    pub is_dirty: bool,
    pub edit_mode: EditMode,
    pub zoom_percent: u16,
    pub scroll_ratio: f64,
    pub externally_modified: bool,
    pub rendered_html: String,
    pub toc: Vec<TocEntry>,
    pub disk_content: String,
    pub draft_content: String,
    pub disk_content_len: usize,
}

/// Strips Windows verbatim extended-length prefix (`\\?\`) for clean user-facing path display.
fn display_path(path: &Path) -> String {
    let raw = path.display().to_string();
    if let Some(stripped) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{stripped}")
    } else if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        raw
    }
}

/// Complete state snapshot pushed from Rust to the embedded WebView UI.
#[derive(Debug, Clone, Serialize)]
pub struct UiSnapshot {
    pub app_version: String,
    pub view_mode: ViewMode,
    pub theme_id: String,
    pub active_theme: ThemePreset,
    pub themes: Vec<ThemePreset>,
    pub toc_open: bool,
    pub fullscreen: bool,
    pub tabs: Vec<TabSummaryDto>,
    pub active_tab: Option<ActiveTabDto>,
}

/// Single Source of Truth application state managed strictly on the main Rust thread.
pub struct AppState {
    pub tabs: Vec<TabState>,
    pub active_tab_id: Option<u64>,
    next_tab_id: u64,
    pub view_mode: ViewMode,
    pub theme_id: String,
    pub toc_open: bool,
    pub fullscreen: bool,
    pub tab_base_dirs: Arc<RwLock<HashMap<u64, PathBuf>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new_with_welcome()
    }
}

impl AppState {
    pub fn new_with_welcome() -> Self {
        let tab_base_dirs = Arc::new(RwLock::new(HashMap::new()));
        let mut state = Self {
            tabs: Vec::new(),
            active_tab_id: None,
            next_tab_id: 1,
            view_mode: ViewMode::Notepad,
            theme_id: ThemeRegistry::DEFAULT_ID.to_string(),
            toc_open: false,
            fullscreen: false,
            tab_base_dirs,
        };
        let welcome_id = state.next_tab_id;
        state.next_tab_id += 1;
        let rendered = render_markdown(WELCOME_MARKDOWN, welcome_id);
        state.tabs.push(TabState {
            id: welcome_id,
            file_path: None,
            title: "시작 가이드.md".into(),
            is_welcome: true,
            disk_content: WELCOME_MARKDOWN.to_string(),
            draft_content: WELCOME_MARKDOWN.to_string(),
            has_bom: false,
            line_ending: LineEnding::Lf,
            edit_mode: EditMode::ReadOnly,
            zoom_percent: ZOOM_DEFAULT,
            scroll_ratio: 0.0,
            last_mtime: None,
            externally_modified: false,
            rendered,
        });
        state.active_tab_id = Some(welcome_id);
        state
    }

    pub fn active_tab(&self) -> Option<&TabState> {
        let id = self.active_tab_id?;
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut TabState> {
        let id = self.active_tab_id?;
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn tab_by_id(&self, id: u64) -> Option<&TabState> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn tab_by_id_mut(&mut self, id: u64) -> Option<&mut TabState> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    /// Opens a Markdown file, deduplicating already-open canonical paths.
    pub fn open_file(&mut self, path: &Path) -> Result<u64, AppError> {
        let canonical = fs::canonicalize(path).map_err(|_| AppError::FileNotFound {
            path: path.to_path_buf(),
        })?;

        if let Some(existing) = self
            .tabs
            .iter()
            .find(|t| t.file_path.as_deref() == Some(canonical.as_path()))
        {
            let existing_id = existing.id;
            self.active_tab_id = Some(existing_id);
            return Ok(existing_id);
        }

        let loaded = read_markdown_file(&canonical)?;
        let title = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("문서.md")
            .to_string();

        // Replace untouched built-in welcome tab on first real file open.
        if self.tabs.len() == 1 && self.tabs[0].is_welcome && !self.tabs[0].is_dirty() {
            let old_id = self.tabs.remove(0).id;
            self.remove_base_dir(old_id);
        }

        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let rendered = render_markdown(&loaded.content, id);

        if let Some(parent) = loaded.canonical_path.parent() {
            self.set_base_dir(id, parent.to_path_buf());
        }

        self.tabs.push(TabState {
            id,
            file_path: Some(loaded.canonical_path),
            title,
            is_welcome: false,
            disk_content: loaded.content.clone(),
            draft_content: loaded.content,
            has_bom: loaded.has_bom,
            line_ending: loaded.line_ending,
            edit_mode: EditMode::ReadOnly,
            zoom_percent: ZOOM_DEFAULT,
            scroll_ratio: 0.0,
            last_mtime: loaded.mtime,
            externally_modified: false,
            rendered,
        });
        self.active_tab_id = Some(id);
        Ok(id)
    }

    pub fn new_untitled_tab(&mut self) -> u64 {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let initial = "# 새 문서\n\n";
        let rendered = render_markdown(initial, id);
        self.tabs.push(TabState {
            id,
            file_path: None,
            title: format!("제목 없음-{id}.md"),
            is_welcome: false,
            disk_content: initial.to_string(),
            draft_content: initial.to_string(),
            has_bom: false,
            line_ending: LineEnding::Lf,
            edit_mode: EditMode::ReadOnly,
            zoom_percent: ZOOM_DEFAULT,
            scroll_ratio: 0.0,
            last_mtime: None,
            externally_modified: false,
            rendered,
        });
        self.active_tab_id = Some(id);
        id
    }

    pub fn select_tab(&mut self, id: u64) -> Result<(), AppError> {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_tab_id = Some(id);
            Ok(())
        } else {
            Err(AppError::InvalidTab { tab_id: id })
        }
    }

    pub fn close_tab(&mut self, id: u64, force: bool) -> GuardOutcome {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return GuardOutcome::Completed;
        };

        if self.tabs[pos].is_dirty() && !force {
            return GuardOutcome::NeedsConfirmation;
        }

        let removed = self.tabs.remove(pos);
        self.remove_base_dir(removed.id);

        if self.tabs.is_empty() {
            let fresh = self.new_untitled_tab();
            self.active_tab_id = Some(fresh);
        } else if self.active_tab_id == Some(id) {
            let next_idx = pos.min(self.tabs.len() - 1);
            self.active_tab_id = Some(self.tabs[next_idx].id);
        }
        GuardOutcome::Completed
    }

    pub fn enter_edit_mode(&mut self, id: u64) -> Result<(), AppError> {
        let tab = self
            .tab_by_id_mut(id)
            .ok_or(AppError::InvalidTab { tab_id: id })?;
        if tab.edit_mode == EditMode::ReadOnly {
            tab.draft_content = tab.disk_content.clone();
            tab.edit_mode = EditMode::Editing;
        }
        Ok(())
    }

    /// Updates ONLY the in-memory draft buffer. Never writes to disk.
    pub fn update_draft(&mut self, id: u64, content: String) -> Result<(), AppError> {
        let tab = self
            .tab_by_id_mut(id)
            .ok_or(AppError::InvalidTab { tab_id: id })?;
        if tab.edit_mode == EditMode::Editing {
            tab.draft_content = content;
        }
        Ok(())
    }

    /// Explicitly persists the tab's draft to disk and transitions back to Read-Only mode.
    pub fn save_tab(&mut self, id: u64, target_path: Option<PathBuf>) -> Result<(), AppError> {
        let tab = self
            .tab_by_id(id)
            .ok_or(AppError::InvalidTab { tab_id: id })?;
        let path = target_path
            .or_else(|| tab.file_path.clone())
            .ok_or_else(|| AppError::FileNotFound {
                path: PathBuf::from("<저장 경로 미지정>"),
            })?;

        let content = tab.draft_content.clone();
        let has_bom = tab.has_bom;
        let line_ending = tab.line_ending;
        let new_mtime = write_markdown_file(&path, &content, has_bom, line_ending)?;
        let canonical = fs::canonicalize(&path).unwrap_or(path);
        let new_title = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("문서.md")
            .to_string();
        let new_parent = canonical.parent().map(Path::to_path_buf);

        let tab_mut = self
            .tab_by_id_mut(id)
            .ok_or(AppError::InvalidTab { tab_id: id })?;
        tab_mut.file_path = Some(canonical);
        tab_mut.title = new_title;
        tab_mut.is_welcome = false;
        tab_mut.disk_content = content;
        tab_mut.last_mtime = new_mtime;
        tab_mut.externally_modified = false;
        tab_mut.edit_mode = EditMode::ReadOnly;
        tab_mut.rerender();

        if let Some(parent) = new_parent {
            self.set_base_dir(id, parent);
        }
        Ok(())
    }

    /// Leaves Editing mode without writing to disk. Protects dirty buffers unless `force` is true.
    pub fn exit_edit_without_save(&mut self, id: u64, force: bool) -> GuardOutcome {
        let Some(tab) = self.tab_by_id_mut(id) else {
            return GuardOutcome::Completed;
        };
        if tab.edit_mode == EditMode::ReadOnly {
            return GuardOutcome::Completed;
        }
        if tab.is_dirty() && !force {
            return GuardOutcome::NeedsConfirmation;
        }
        tab.draft_content = tab.disk_content.clone();
        tab.edit_mode = EditMode::ReadOnly;
        GuardOutcome::Completed
    }

    /// Reloads the active tab from disk while preserving `scroll_ratio`.
    pub fn reload_tab(&mut self, id: u64, force: bool) -> Result<GuardOutcome, AppError> {
        let (path, is_editing_dirty) = {
            let tab = self
                .tab_by_id(id)
                .ok_or(AppError::InvalidTab { tab_id: id })?;
            let Some(ref p) = tab.file_path else {
                return Ok(GuardOutcome::Completed);
            };
            (
                p.clone(),
                tab.edit_mode == EditMode::Editing && tab.is_dirty(),
            )
        };

        if is_editing_dirty && !force {
            return Ok(GuardOutcome::NeedsConfirmation);
        }

        let loaded = read_markdown_file(&path)?;
        let tab = self
            .tab_by_id_mut(id)
            .ok_or(AppError::InvalidTab { tab_id: id })?;
        tab.disk_content = loaded.content.clone();
        tab.draft_content = loaded.content;
        tab.has_bom = loaded.has_bom;
        tab.line_ending = loaded.line_ending;
        tab.last_mtime = loaded.mtime;
        tab.externally_modified = false;
        tab.edit_mode = EditMode::ReadOnly;
        tab.rerender();
        Ok(GuardOutcome::Completed)
    }

    /// Checks all file-backed tabs for external disk modifications via `mtime`.
    pub fn check_external_changes(&mut self) -> bool {
        let mut changed = false;
        for tab in &mut self.tabs {
            let Some(ref path) = tab.file_path else {
                continue;
            };
            let current_mtime = read_mtime(path);
            let is_modified = match (tab.last_mtime, current_mtime) {
                (Some(prev), Some(curr)) => curr != prev,
                (None, Some(_)) => true,
                _ => false,
            };
            if is_modified && !tab.externally_modified {
                tab.externally_modified = true;
                changed = true;
            }
        }
        changed
    }

    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.view_mode = mode;
    }

    pub fn set_theme(&mut self, theme_id: &str) {
        let valid = ThemeRegistry::find(theme_id);
        self.theme_id = valid.id;
    }

    pub fn set_zoom(&mut self, percent: u16) {
        if let Some(tab) = self.active_tab_mut() {
            tab.zoom_percent = percent.clamp(ZOOM_MIN, ZOOM_MAX);
        }
    }

    pub fn adjust_zoom(&mut self, delta: i16) {
        if let Some(tab) = self.active_tab_mut() {
            let next = (tab.zoom_percent as i16 + delta).clamp(ZOOM_MIN as i16, ZOOM_MAX as i16);
            tab.zoom_percent = next as u16;
        }
    }

    pub fn reset_zoom(&mut self) {
        self.set_zoom(ZOOM_DEFAULT);
    }

    pub fn set_scroll_ratio(&mut self, ratio: f64) {
        if let Some(tab) = self.active_tab_mut() {
            tab.scroll_ratio = ratio.clamp(0.0, 1.0);
        }
    }

    pub fn toggle_toc(&mut self) {
        self.toc_open = !self.toc_open;
    }

    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
    }

    pub fn has_any_dirty_tabs(&self) -> bool {
        self.tabs.iter().any(TabState::is_dirty)
    }

    pub fn dirty_tab_titles(&self) -> Vec<String> {
        self.tabs
            .iter()
            .filter(|t| t.is_dirty())
            .map(|t| t.title.clone())
            .collect()
    }

    pub fn window_title(&self) -> String {
        match self.active_tab() {
            Some(tab) => {
                let prefix = if tab.is_dirty() { "● " } else { "" };
                format!("{prefix}{} — Graphite", tab.title)
            }
            None => "Graphite".to_string(),
        }
    }

    pub fn snapshot(&self) -> UiSnapshot {
        let active_theme = ThemeRegistry::find(&self.theme_id);
        let themes = ThemeRegistry::all();
        let tabs = self
            .tabs
            .iter()
            .map(|t| TabSummaryDto {
                id: t.id,
                title: t.title.clone(),
                file_path: t.file_path.as_deref().map(display_path),
                is_dirty: t.is_dirty(),
                edit_mode: t.edit_mode,
                externally_modified: t.externally_modified,
            })
            .collect();

        let active_tab = self.active_tab().map(|t| ActiveTabDto {
            id: t.id,
            title: t.title.clone(),
            file_path: t.file_path.as_deref().map(display_path),
            is_dirty: t.is_dirty(),
            edit_mode: t.edit_mode,
            zoom_percent: t.zoom_percent,
            scroll_ratio: t.scroll_ratio,
            externally_modified: t.externally_modified,
            rendered_html: t.rendered.html.clone(),
            toc: t.rendered.toc.clone(),
            disk_content: t.disk_content.clone(),
            draft_content: t.draft_content.clone(),
            disk_content_len: t.disk_content.chars().count(),
        });

        UiSnapshot {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            view_mode: self.view_mode,
            theme_id: active_theme.id.clone(),
            active_theme,
            themes,
            toc_open: self.toc_open,
            fullscreen: self.fullscreen,
            tabs,
            active_tab,
        }
    }

    fn set_base_dir(&self, tab_id: u64, dir: PathBuf) {
        if let Ok(mut guard) = self.tab_base_dirs.write() {
            guard.insert(tab_id, dir);
        }
    }

    fn remove_base_dir(&self, tab_id: u64) {
        if let Ok(mut guard) = self.tab_base_dirs.write() {
            guard.remove(&tab_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_io::resolve_tab_asset;
    use std::thread;
    use std::time::{Duration, Instant};
    use tempfile::TempDir;

    fn create_sample_file(dir: &TempDir, name: &str, contents: &str) -> PathBuf {
        let path = dir.path().join(name);
        fs::write(&path, contents).expect("write temp file");
        path
    }

    #[test]
    fn open_defaults_to_readonly_and_deduplicates_tabs() {
        let dir = TempDir::new().expect("tempdir");
        let path = create_sample_file(&dir, "note.md", "# 제목\n\n내용");

        let mut state = AppState::new_with_welcome();
        let id1 = state.open_file(&path).expect("open first");
        assert_eq!(state.tabs.len(), 1);
        assert_eq!(state.tab_by_id(id1).unwrap().edit_mode, EditMode::ReadOnly);
        assert!(!state.tab_by_id(id1).unwrap().is_dirty());

        let id2 = state.open_file(&path).expect("open duplicate");
        assert_eq!(id1, id2);
        assert_eq!(state.tabs.len(), 1);
    }

    #[test]
    fn edit_and_discard_never_mutates_disk_file() {
        let dir = TempDir::new().expect("tempdir");
        let original = "# 원본 문서\r\n\r\n보존되어야 할 내용\r\n";
        let path = create_sample_file(&dir, "protected.md", original);

        let mut state = AppState::new_with_welcome();
        let id = state.open_file(&path).expect("open");

        state.enter_edit_mode(id).expect("enter edit");
        state
            .update_draft(id, "# 변조된 내용\n\n절대 저장되면 안됨".into())
            .expect("update draft");

        assert!(state.tab_by_id(id).unwrap().is_dirty());
        assert_eq!(fs::read_to_string(&path).unwrap(), original);

        // First exit without force must ask confirmation and preserve draft.
        assert_eq!(
            state.exit_edit_without_save(id, false),
            GuardOutcome::NeedsConfirmation
        );
        assert_eq!(state.tab_by_id(id).unwrap().edit_mode, EditMode::Editing);

        // Confirmed discard returns to ReadOnly and keeps disk file byte-for-byte intact.
        assert_eq!(
            state.exit_edit_without_save(id, true),
            GuardOutcome::Completed
        );
        let tab = state.tab_by_id(id).unwrap();
        assert_eq!(tab.edit_mode, EditMode::ReadOnly);
        assert!(!tab.is_dirty());
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn clean_exit_edit_needs_no_confirmation() {
        let dir = TempDir::new().expect("tempdir");
        let path = create_sample_file(&dir, "clean.md", "# 깨끗한 문서\n");
        let mut state = AppState::new_with_welcome();
        let id = state.open_file(&path).expect("open");
        state.enter_edit_mode(id).expect("enter edit");
        assert_eq!(
            state.exit_edit_without_save(id, false),
            GuardOutcome::Completed
        );
        assert_eq!(state.tab_by_id(id).unwrap().edit_mode, EditMode::ReadOnly);
    }

    #[test]
    fn close_dirty_tab_guards_and_never_saves_to_disk() {
        let dir = TempDir::new().expect("tempdir");
        let original = "Original bytes";
        let path = create_sample_file(&dir, "closing.md", original);
        let mut state = AppState::new_with_welcome();
        let id = state.open_file(&path).expect("open");
        state.enter_edit_mode(id).expect("edit");
        state.update_draft(id, "Unsaved".into()).expect("draft");

        assert!(state.has_any_dirty_tabs());
        assert_eq!(state.close_tab(id, false), GuardOutcome::NeedsConfirmation);
        assert_eq!(state.close_tab(id, true), GuardOutcome::Completed);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn explicit_save_writes_file_preserves_crlf_and_returns_readonly() {
        let dir = TempDir::new().expect("tempdir");
        let path = create_sample_file(&dir, "save.md", "\u{FEFF}# Old\r\nLine 2\r\n");
        let mut state = AppState::new_with_welcome();
        let id = state.open_file(&path).expect("open");
        state.enter_edit_mode(id).expect("edit");
        state
            .update_draft(id, "# New Title\nLine B\n".into())
            .expect("draft");

        state.save_tab(id, None).expect("save");
        let tab = state.tab_by_id(id).unwrap();
        assert_eq!(tab.edit_mode, EditMode::ReadOnly);
        assert!(!tab.is_dirty());
        assert!(tab.rendered.html.contains("New Title"));
        assert_eq!(tab.rendered.toc[0].text, "New Title");

        let saved_bytes = fs::read(&path).expect("read saved");
        assert!(saved_bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
        let saved_str = String::from_utf8(saved_bytes[3..].to_vec()).unwrap();
        assert_eq!(saved_str, "# New Title\r\nLine B\r\n");
    }

    #[test]
    fn detects_external_change_and_reloads_preserving_scroll_ratio() {
        let dir = TempDir::new().expect("tempdir");
        let path = create_sample_file(&dir, "watch.md", "# v1\n");
        let mut state = AppState::new_with_welcome();
        let id = state.open_file(&path).expect("open");
        state.set_scroll_ratio(0.62);

        thread::sleep(Duration::from_millis(25));
        fs::write(&path, "# v2 updated externally\n").expect("external write");

        assert!(state.check_external_changes());
        assert!(state.tab_by_id(id).unwrap().externally_modified);

        let outcome = state.reload_tab(id, false).expect("reload");
        assert_eq!(outcome, GuardOutcome::Completed);
        let tab = state.tab_by_id(id).unwrap();
        assert!(!tab.externally_modified);
        assert!(tab.disk_content.contains("v2 updated externally"));
        assert!((tab.scroll_ratio - 0.62).abs() < 1e-6);
    }

    #[test]
    fn asset_resolver_allows_images_and_blocks_non_images() {
        let dir = TempDir::new().expect("tempdir");
        let img_dir = dir.path().join("img");
        fs::create_dir_all(&img_dir).expect("mkdir");
        fs::write(img_dir.join("chart.svg"), "<svg></svg>").expect("write svg");
        fs::write(dir.path().join("secret.txt"), "nope").expect("write txt");

        let (bytes, mime) = resolve_tab_asset(dir.path(), "img/chart.svg").expect("svg ok");
        assert_eq!(mime, "image/svg+xml");
        assert_eq!(bytes, b"<svg></svg>");

        let err = resolve_tab_asset(dir.path(), "secret.txt").expect_err("txt blocked");
        assert!(matches!(err, AppError::AssetForbidden { .. }));

        let abs_err =
            resolve_tab_asset(dir.path(), "C:/Windows/win.ini").expect_err("abs path blocked");
        assert!(matches!(abs_err, AppError::AssetForbidden { .. }));
    }

    #[test]
    fn zoom_clamps_strictly_between_40_and_300() {
        let mut state = AppState::new_with_welcome();
        state.set_zoom(10);
        assert_eq!(state.active_tab().unwrap().zoom_percent, ZOOM_MIN);
        state.set_zoom(999);
        assert_eq!(state.active_tab().unwrap().zoom_percent, ZOOM_MAX);
        state.adjust_zoom(-10);
        assert_eq!(state.active_tab().unwrap().zoom_percent, 290);
        state.reset_zoom();
        assert_eq!(state.active_tab().unwrap().zoom_percent, ZOOM_DEFAULT);
    }

    #[test]
    fn display_path_strips_windows_verbatim_prefix() {
        assert_eq!(
            display_path(Path::new(r"\\?\C:\Users\demo\doc.md")),
            r"C:\Users\demo\doc.md"
        );
        assert_eq!(
            display_path(Path::new(r"\\?\UNC\server\share\doc.md")),
            r"\\server\share\doc.md"
        );
        assert_eq!(
            display_path(Path::new(r"C:\normal\doc.md")),
            r"C:\normal\doc.md"
        );
    }

    #[test]
    fn renders_large_500kb_markdown_quickly() {
        let chunk = "## 섹션 제목\n\n한글과 English 문장이 섞여 있는 **테스트** 문단입니다. `code()` 예시와 함께 [링크](https://example.com)도 포함합니다.\n\n| A | B | C |\n|---|---|---|\n| 1 | 2 | 3 |\n\n";
        let mut big = String::with_capacity(550_000);
        while big.len() < 500_000 {
            big.push_str(chunk);
        }
        let start = Instant::now();
        let rendered = render_markdown(&big, 1);
        let elapsed = start.elapsed();
        assert!(!rendered.html.is_empty());
        assert!(!rendered.toc.is_empty());
        assert!(elapsed.as_secs_f32() < 3.0, "took {elapsed:?}");
    }
}
