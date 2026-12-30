use crate::error::AppError;
use crate::file_io::{
    LineEnding, inspect_folder_siblings, read_markdown_file, read_mtime,
    resolve_local_markdown_link, write_markdown_file,
};
use crate::i18n::{
    ResolvedLang, resolve_language, untitled_title, welcome_markdown, welcome_title,
};
use crate::markdown::{RenderedMarkdown, TocEntry, render_markdown_with_options};
use crate::settings::{
    AppSettings, LAYOUT_FONT_SCALE_DEFAULT, LAYOUT_FONT_SCALE_MAX, LAYOUT_FONT_SCALE_MIN,
};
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

/// Built-in Korean welcome guide (retained for backward compatibility).
pub const WELCOME_MARKDOWN: &str = crate::i18n::WELCOME_MARKDOWN_KO;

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

    pub fn rerender(&mut self, enable_math: bool) {
        self.rendered = render_markdown_with_options(&self.disk_content, self.id, enable_math);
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

/// Serializable sibling folder navigation info for the toolbar `<<` / `>>` controls.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FolderNavDto {
    pub has_prev: bool,
    pub has_next: bool,
    pub prev_name: Option<String>,
    pub next_name: Option<String>,
    pub position: usize,
    pub total: usize,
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
    pub folder_nav: FolderNavDto,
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
    pub settings: AppSettings,
    pub resolved_lang: ResolvedLang,
    pub system_lang: ResolvedLang,
    pub is_portable: bool,
    pub settings_path: String,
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
    pub settings: AppSettings,
    pub settings_path: PathBuf,
    pub is_portable: bool,
    pub system_lang: ResolvedLang,
    pub tab_base_dirs: Arc<RwLock<HashMap<u64, PathBuf>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new_with_welcome()
    }
}

impl AppState {
    pub fn new_with_welcome() -> Self {
        Self::from_settings(
            AppSettings::default(),
            PathBuf::from("settings.json"),
            false,
            ResolvedLang::Ko,
        )
    }

    pub fn from_settings(
        mut settings: AppSettings,
        settings_path: PathBuf,
        is_portable: bool,
        system_lang: ResolvedLang,
    ) -> Self {
        settings.sanitize();
        let resolved_lang = resolve_language(settings.language, system_lang);
        let tab_base_dirs = Arc::new(RwLock::new(HashMap::new()));
        let mut state = Self {
            tabs: Vec::new(),
            active_tab_id: None,
            next_tab_id: 1,
            view_mode: settings.default_view_mode,
            theme_id: settings.theme_id.clone(),
            toc_open: settings.open_toc_on_startup,
            fullscreen: false,
            settings,
            settings_path,
            is_portable,
            system_lang,
            tab_base_dirs,
        };
        let welcome_id = state.next_tab_id;
        state.next_tab_id += 1;
        let welcome_md = welcome_markdown(resolved_lang);
        let rendered =
            render_markdown_with_options(welcome_md, welcome_id, state.settings.enable_tex_math);
        state.tabs.push(TabState {
            id: welcome_id,
            file_path: None,
            title: welcome_title(resolved_lang).into(),
            is_welcome: true,
            disk_content: welcome_md.to_string(),
            draft_content: welcome_md.to_string(),
            has_bom: false,
            line_ending: LineEnding::Lf,
            edit_mode: EditMode::ReadOnly,
            zoom_percent: state.settings.default_zoom_percent,
            scroll_ratio: 0.0,
            last_mtime: None,
            externally_modified: false,
            rendered,
        });
        state.active_tab_id = Some(welcome_id);
        state
    }

    pub fn resolved_lang(&self) -> ResolvedLang {
        resolve_language(self.settings.language, self.system_lang)
    }

    pub fn apply_settings(&mut self, mut next: AppSettings) {
        next.sanitize();
        let prev_mode = self.settings.default_view_mode;
        let prev_zoom = self.settings.default_zoom_percent;
        let prev_math = self.settings.enable_tex_math;
        self.theme_id = next.theme_id.clone();
        if next.default_view_mode != prev_mode {
            self.view_mode = next.default_view_mode;
        }
        let zoom_changed = next.default_zoom_percent != prev_zoom;
        let math_changed = next.enable_tex_math != prev_math;
        self.settings = next;

        let next_zoom = self.settings.default_zoom_percent;
        if zoom_changed && let Some(tab) = self.active_tab_mut() {
            tab.zoom_percent = next_zoom;
        }

        let enable_math = self.settings.enable_tex_math;
        let lang = self.resolved_lang();
        let welcome_md = welcome_markdown(lang);
        let welcome_name = welcome_title(lang);
        for tab in &mut self.tabs {
            if tab.is_welcome && tab.edit_mode == EditMode::ReadOnly && !tab.is_dirty() {
                tab.title = welcome_name.into();
                tab.disk_content = welcome_md.to_string();
                tab.draft_content = welcome_md.to_string();
                tab.rerender(enable_math);
            } else if math_changed {
                tab.rerender(enable_math);
            }
        }
    }

    pub fn reset_settings(&mut self) {
        self.apply_settings(AppSettings::default());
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
        let rendered =
            render_markdown_with_options(&loaded.content, id, self.settings.enable_tex_math);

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
            zoom_percent: self.settings.default_zoom_percent,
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
        let lang = self.resolved_lang();
        let initial = match lang {
            ResolvedLang::Ko => "# 새 문서\n\n",
            ResolvedLang::En => "# New Document\n\n",
        };
        let rendered = render_markdown_with_options(initial, id, self.settings.enable_tex_math);
        self.tabs.push(TabState {
            id,
            file_path: None,
            title: untitled_title(lang, id),
            is_welcome: false,
            disk_content: initial.to_string(),
            draft_content: initial.to_string(),
            has_bom: false,
            line_ending: LineEnding::Lf,
            edit_mode: EditMode::ReadOnly,
            zoom_percent: self.settings.default_zoom_percent,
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

        let enable_math = self.settings.enable_tex_math;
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
        tab_mut.rerender(enable_math);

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

    /// Opens a sibling Markdown file in the same folder sorted in natural ascending order.
    /// Switches tabs if the sibling is already open; otherwise replaces the active tab in place
    /// after confirming unsaved edits when `force` is false.
    pub fn navigate_folder_sibling(
        &mut self,
        delta: i8,
        force: bool,
    ) -> Result<GuardOutcome, AppError> {
        let Some((tab_id, curr_path, is_dirty)) = self
            .active_tab()
            .and_then(|t| t.file_path.clone().map(|p| (t.id, p, t.is_dirty())))
        else {
            return Ok(GuardOutcome::Completed);
        };

        let nav = inspect_folder_siblings(&curr_path);
        let target = if delta < 0 {
            nav.prev_path
        } else if delta > 0 {
            nav.next_path
        } else {
            None
        };
        let Some(target_path) = target else {
            return Ok(GuardOutcome::Completed);
        };

        let canonical_target =
            fs::canonicalize(&target_path).map_err(|_| AppError::FileNotFound {
                path: target_path.clone(),
            })?;

        if let Some(existing) = self
            .tabs
            .iter()
            .find(|t| t.file_path.as_deref() == Some(canonical_target.as_path()))
        {
            let existing_id = existing.id;
            self.active_tab_id = Some(existing_id);
            return Ok(GuardOutcome::Completed);
        }

        if is_dirty && !force {
            return Ok(GuardOutcome::NeedsConfirmation);
        }

        let loaded = read_markdown_file(&canonical_target)?;
        let title = loaded
            .canonical_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("문서.md")
            .to_string();
        let new_parent = loaded.canonical_path.parent().map(Path::to_path_buf);
        let enable_math = self.settings.enable_tex_math;
        let rendered = render_markdown_with_options(&loaded.content, tab_id, enable_math);

        let tab_mut = self
            .tab_by_id_mut(tab_id)
            .ok_or(AppError::InvalidTab { tab_id })?;
        tab_mut.file_path = Some(loaded.canonical_path);
        tab_mut.title = title;
        tab_mut.is_welcome = false;
        tab_mut.disk_content = loaded.content.clone();
        tab_mut.draft_content = loaded.content;
        tab_mut.has_bom = loaded.has_bom;
        tab_mut.line_ending = loaded.line_ending;
        tab_mut.edit_mode = EditMode::ReadOnly;
        tab_mut.scroll_ratio = 0.0;
        tab_mut.last_mtime = loaded.mtime;
        tab_mut.externally_modified = false;
        tab_mut.rendered = rendered;

        if let Some(parent) = new_parent {
            self.set_base_dir(tab_id, parent);
        }
        Ok(GuardOutcome::Completed)
    }

    /// Resolves and opens a local Markdown link in a new tab (or focuses existing tab).
    pub fn open_local_link(&mut self, raw_href: &str) -> Result<(u64, Option<String>), AppError> {
        let active_path = self.active_tab().and_then(|t| t.file_path.clone());
        let (target_path, fragment) =
            resolve_local_markdown_link(active_path.as_deref(), raw_href)?;
        let tab_id = self.open_file(&target_path)?;
        Ok((tab_id, fragment))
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

        let enable_math = self.settings.enable_tex_math;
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
        tab.rerender(enable_math);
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
        self.settings.default_view_mode = mode;
    }

    pub fn set_theme(&mut self, theme_id: &str) {
        let valid = ThemeRegistry::find(theme_id);
        self.theme_id = valid.id.clone();
        self.settings.theme_id = valid.id;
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

    pub fn set_fullscreen(&mut self, value: bool) {
        self.fullscreen = value;
    }

    pub fn toggle_comfortable_width(&mut self) {
        self.settings.use_comfortable_width = !self.settings.use_comfortable_width;
    }

    pub fn set_layout_font_scale(&mut self, percent: u16) {
        self.settings.layout_font_scale_percent =
            percent.clamp(LAYOUT_FONT_SCALE_MIN, LAYOUT_FONT_SCALE_MAX);
    }

    pub fn reset_layout_font_scale(&mut self) {
        self.settings.layout_font_scale_percent = LAYOUT_FONT_SCALE_DEFAULT;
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
        let lang = self.resolved_lang();
        let active_theme = ThemeRegistry::find(&self.theme_id).localized(lang);
        let themes = ThemeRegistry::all()
            .into_iter()
            .map(|t| t.localized(lang))
            .collect();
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

        let active_tab = self.active_tab().map(|t| {
            let folder_nav = t
                .file_path
                .as_deref()
                .map(|p| {
                    let info = inspect_folder_siblings(p);
                    FolderNavDto {
                        has_prev: info.has_prev,
                        has_next: info.has_next,
                        prev_name: info.prev_name,
                        next_name: info.next_name,
                        position: info.position,
                        total: info.total,
                    }
                })
                .unwrap_or_default();

            ActiveTabDto {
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
                folder_nav,
            }
        });

        UiSnapshot {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            view_mode: self.view_mode,
            theme_id: active_theme.id.clone(),
            active_theme,
            themes,
            toc_open: self.toc_open,
            fullscreen: self.fullscreen,
            settings: self.settings.clone(),
            resolved_lang: lang,
            system_lang: self.system_lang,
            is_portable: self.is_portable,
            settings_path: display_path(&self.settings_path),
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
    use crate::markdown::render_markdown;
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
    fn navigates_folder_siblings_in_natural_order_with_dirty_guard() {
        let dir = TempDir::new().expect("tempdir");
        for f in ["1_시작.md", "2_대기.md", "9_단원정리.md", "10_마무리.md"] {
            fs::write(dir.path().join(f), format!("# {f}\n")).expect("write");
        }

        let mut state = AppState::new_with_welcome();
        state
            .open_file(&dir.path().join("1_시작.md"))
            .expect("open 1");
        assert_eq!(state.active_tab().unwrap().title, "1_시작.md");

        assert_eq!(
            state.navigate_folder_sibling(1, false).unwrap(),
            GuardOutcome::Completed
        );
        assert_eq!(state.active_tab().unwrap().title, "2_대기.md");

        assert_eq!(
            state.navigate_folder_sibling(1, false).unwrap(),
            GuardOutcome::Completed
        );
        assert_eq!(state.active_tab().unwrap().title, "9_단원정리.md");

        assert_eq!(
            state.navigate_folder_sibling(1, false).unwrap(),
            GuardOutcome::Completed
        );
        assert_eq!(state.active_tab().unwrap().title, "10_마무리.md");

        let id = state.active_tab_id.unwrap();
        state.enter_edit_mode(id).unwrap();
        state.update_draft(id, "unsaved".into()).unwrap();
        assert_eq!(
            state.navigate_folder_sibling(-1, false).unwrap(),
            GuardOutcome::NeedsConfirmation
        );
        assert_eq!(state.active_tab().unwrap().title, "10_마무리.md");

        assert_eq!(
            state.navigate_folder_sibling(-1, true).unwrap(),
            GuardOutcome::Completed
        );
        assert_eq!(state.active_tab().unwrap().title, "9_단원정리.md");
        assert_eq!(state.active_tab().unwrap().edit_mode, EditMode::ReadOnly);
    }

    #[test]
    fn open_local_link_opens_target_in_new_tab() {
        let dir = TempDir::new().expect("tempdir");
        let a = dir.path().join("a.md");
        let b = dir.path().join("b.md");
        fs::write(&a, "# A\n\n[go](./b.md)").expect("write a");
        fs::write(&b, "# B\n").expect("write b");

        let mut state = AppState::new_with_welcome();
        state.open_file(&a).expect("open a");
        assert_eq!(state.tabs.len(), 1);

        let (new_id, frag) = state.open_local_link("./b.md#top").expect("open link");
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.active_tab_id, Some(new_id));
        assert_eq!(state.active_tab().unwrap().title, "b.md");
        assert_eq!(frag.as_deref(), Some("top"));
    }

    #[test]
    fn toggle_comfortable_width_updates_settings_and_snapshot() {
        let mut state = AppState::new_with_welcome();
        assert!(state.settings.use_comfortable_width);
        assert!(state.snapshot().settings.use_comfortable_width);
        state.toggle_comfortable_width();
        assert!(!state.settings.use_comfortable_width);
        assert!(!state.snapshot().settings.use_comfortable_width);
        state.toggle_comfortable_width();
        assert!(state.settings.use_comfortable_width);
    }

    #[test]
    fn layout_font_scale_clamps_and_propagates_to_snapshot() {
        let mut state = AppState::new_with_welcome();
        assert_eq!(
            state.snapshot().settings.layout_font_scale_percent,
            LAYOUT_FONT_SCALE_DEFAULT
        );
        state.set_layout_font_scale(10);
        assert_eq!(
            state.snapshot().settings.layout_font_scale_percent,
            LAYOUT_FONT_SCALE_MIN
        );
        state.set_layout_font_scale(999);
        assert_eq!(
            state.snapshot().settings.layout_font_scale_percent,
            LAYOUT_FONT_SCALE_MAX
        );
        state.set_layout_font_scale(140);
        assert_eq!(state.snapshot().settings.layout_font_scale_percent, 140);
        state.reset_layout_font_scale();
        assert_eq!(
            state.snapshot().settings.layout_font_scale_percent,
            LAYOUT_FONT_SCALE_DEFAULT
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
