use serde::{Deserialize, Serialize};

/// User-selected interface language preference.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguagePref {
    #[default]
    System,
    Ko,
    En,
}

/// Concrete resolved UI language used throughout Rust backend and WebView UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolvedLang {
    #[default]
    Ko,
    En,
}

#[cfg(windows)]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
    fn GetSystemDefaultUILanguage() -> u16;
}

/// Detects the current Windows display language (Korean or English fallback).
pub fn detect_windows_language() -> ResolvedLang {
    #[cfg(windows)]
    {
        // SAFETY: Win32 language query functions take no pointers and have no preconditions.
        let user_lang = unsafe { GetUserDefaultUILanguage() } & 0x03FF;
        if user_lang == 0x12 {
            return ResolvedLang::Ko;
        }
        if user_lang == 0x09 {
            return ResolvedLang::En;
        }
        let sys_lang = unsafe { GetSystemDefaultUILanguage() } & 0x03FF;
        if sys_lang == 0x12 {
            ResolvedLang::Ko
        } else {
            ResolvedLang::En
        }
    }
    #[cfg(not(windows))]
    {
        ResolvedLang::En
    }
}

/// Resolves a user preference against the detected Windows system language.
pub fn resolve_language(pref: LanguagePref, system_lang: ResolvedLang) -> ResolvedLang {
    match pref {
        LanguagePref::System => system_lang,
        LanguagePref::Ko => ResolvedLang::Ko,
        LanguagePref::En => ResolvedLang::En,
    }
}

/// Built-in Korean welcome guide.
pub const WELCOME_MARKDOWN_KO: &str = r#"# Graphite에 오신 것을 환영합니다

**Graphite**는 **모더니즘 마크다운 뷰어 · 인쇄 스튜디오**입니다.  
왼쪽 상단에서 `.md` 파일을 열거나, 탐색기에서 창 위로 파일을 끌어다 놓아 바로 열람할 수 있습니다.

---

## 1. 두 가지 열람 모드

| 모드 | 특징 | 배율(`Ctrl + Shift + +/-, 휠`) 동작 |
| :--- | :--- | :--- |
| **메모장 모드** | 페이지 구분 없이 창 너비에 맞춰 연속 리플로우 | 글꼴 크기가 커져 **한 줄당 글자 수가 감소** |
| **레이아웃 모드** | 기본 **A4**(`210×297 mm`) 및 규격/커스텀 용지 단위 자동 분할 | 줄바꿈·페이지 분할 고정, **종이 자체가 확대/축소** |

- 두 모드는 **동일한 6종 타이포그래피 테마**(글꼴 종류·크기·문단 너비·문장 너비)를 공유합니다.
- 메모장 모드 상단 **`[읽기 좋은 폭]`** 버튼을 끄면 창 좌우 폭 전체에 맞춰 내용이 넓게 나열됩니다(레이아웃 모드에서는 숨겨집니다).
- **오프라인 TeX 수식(KaTeX v0.19.5 내장)**: 인라인 `$E = mc^2$`, 블록 `$$...$$`, ```` ```math ```` 펜스 블록을 인터넷 없이 선명하게 조판합니다. (옵션에서 끄기 가능)
- **옵션(`Ctrl + ,`)** 메뉴에서 **용지 크기 프리셋**(A4, A3, A5, B5, Letter, Legal, Executive), **사용자 지정 가로 × 세로(mm)**, **상·하·좌·우 4면 여백(mm)**을 자유롭게 조정할 수 있습니다.
- 레이아웃 모드 상단 **글꼴 배율(`50%–200%`)** 컨트롤로 용지 배율과 별도로 본문 글꼴 크기를 조절할 수 있으며, **실제 인쇄에도 동일하게 반영**됩니다.
- **그래파이트 다크** 테마를 선택해도 실제 프린터 출력 시에는 자동으로 **백색 용지** 배색으로 전환되어 잉크를 아낍니다.

## 2. 안전한 읽기 전용 · 편집 모델

- 파일은 항상 **읽기 전용(Read-Only)** 상태로 열립니다.
- 상단 **`[편집 모드]`** 버튼을 누르면 **`[저장]`** 과 **`[편집]`** 버튼이 나타납니다.
- **`[저장]`** 을 누를 때만 디스크에 기록되며, 둘 중 어느 버튼을 눌러도 다시 읽기 전용으로 돌아옵니다.
- **자동 저장 없음**: 저장하지 않고 창을 닫으면 원본 `.md` 파일은 바이트 단위로 100% 보존됩니다.

## 3. 자주 쓰는 단축키

- `Ctrl + O`: `.md` 파일 열기 (다중 선택 가능)
- `Alt + ← / →` 또는 상단 **`<<` / `>>`** 버튼: 같은 폴더의 `.md` 파일 자연순(`1 → 2 → … → 9 → 10`) 이동
- **하이퍼링크**: 로컬 `.md` 파일 링크는 **새 탭**으로 열리고, 웹 URL은 **`연결할까요?`** 확인 팝업 후 기본 브라우저로 열립니다.
- `Ctrl + ,`: **옵션 메뉴** 열기 (언어, 기본 모드, 테마, 인쇄 및 안전 설정)
- `Ctrl + Shift + (+ / - / 0 / 마우스 휠)` 또는 `Ctrl + (+ / - / 0 / 마우스 휠)`: 배율 조절
- `Ctrl + F`: 문서 내 검색
- `Ctrl + Shift + O`: 목차(Outline) 드로어 토글
- `F5`: 디스크 파일 새로고침 (외부 수정 시 상단 알림 배너 자동 표시)
- `F11`: 전체화면 전환
- `Ctrl + P`: Windows 네이티브 인쇄

> Markdown 문서 안에 `<!-- pagebreak -->` 한 줄을 넣으면 레이아웃 모드와 인쇄 시 해당 위치에서 즉시 다음 용지로 넘어갑니다.

<!-- pagebreak -->

## 4. 용지 레이아웃 페이지 분할 미리보기

이 섹션은 `<!-- pagebreak -->` 지시어로 **두 번째 용지 시트**에 배치되었습니다.  
상단 모드 토글에서 **`레이아웃 (A4)`** 를 선택하면 기본 A4 용지 비율(`210 × 297 mm`)과 여백을 확인할 수 있으며, **옵션(`Ctrl + ,`)**에서 용지 규격과 상·하·좌·우 여백을 변경할 수 있습니다.

### 체크리스트 테스트

- [x] 파일별 다중 탭 인터페이스 및 중복 열기 방지
- [x] 메모장 모드 vs A4 레이아웃 모드 실시간 전환
- [x] 6종 공유 타이포그래피 테마
- [x] 읽기 전용 기본 동작 및 미저장 원본 보호
- [x] 옵션 메뉴 및 언어 선택 (Windows 기본 / 한국어 / English)
- [x] `Ctrl + F` 검색, 목차 점프, `F5` 외부 변경 감지

### 코드 블록 예시

```rust
fn main() {
    println!("Graphite — Modernist Markdown Viewer & Print Studio");
}
```
"#;

/// Built-in English welcome guide.
pub const WELCOME_MARKDOWN_EN: &str = r#"# Welcome to Graphite

**Graphite** is a **Modernist Markdown Viewer & Print Studio**.  
Open `.md` files from the top toolbar, or drag and drop them directly onto the window.

---

## 1. Dual Viewing Modes

| Mode | Behavior | Zoom (`Ctrl + Shift + +/-, Wheel`) |
| :--- | :--- | :--- |
| **Notepad Mode** | Continuous rendered Markdown flow inside a fixed reading measure | Font grows larger, **characters per line decrease** |
| **Layout Mode** | Automatic sheet pagination (**A4** default + presets & custom size) | Line & page breaks stay fixed, **paper sheets scale** |

- Both modes share the exact same **6 typography themes** (font family, size, paragraph width, sentence measure, line height).
- Toggle **`[Reading Width]`** in Notepad Mode to switch between the comfortable reading measure and full window width (hidden in Layout Mode).
- **Offline TeX Math (bundled KaTeX v0.19.5)**: Typesets inline `$E = mc^2$`, display `$$...$$`, and fenced ```` ```math ```` blocks offline with crisp print quality (toggleable in Options).
- Open **Options (`Ctrl + ,`)** to switch paper presets (**A4, A3, A5, B5, Letter, Legal, Executive**), enter custom **Width × Height (mm)**, and fine-tune **Top / Bottom / Left / Right margins (mm)**.
- In Layout Mode, use the **Font Scale (`50%–200%`)** control right beside paper zoom to resize document typography independently — applied 1:1 on printed output.
- When printing with **Graphite Dark** active, pages automatically convert to crisp **white paper** to save ink (configurable in Options).

## 2. Safe Read-Only & Explicit Editing Model

- Every file always opens in **Read-Only** mode.
- Click **`[Edit Mode]`** to reveal **`[Save]`** and **`[Edit]`** buttons.
- Only clicking **`[Save]`** writes to disk; either button immediately returns you to Read-Only mode.
- **No Auto-Save**: Closing Graphite without saving leaves the original `.md` file 100% untouched byte-for-byte.

## 3. Useful Shortcuts

- `Ctrl + O`: Open `.md` file(s) (multi-select)
- `Alt + ← / →` or toolbar **`<<` / `>>`** buttons: Browse sibling `.md` files in natural numeric order (`1 → 2 → … → 9 → 10`)
- **Hyperlinks**: Local `.md` links open in a **new tab**; web URLs ask **`Open external link?`** before launching your default browser.
- `Ctrl + ,`: Open **Options** menu (language, default mode, theme, print & safety settings)
- `Ctrl + Shift + (+ / - / 0 / Wheel)` or `Ctrl + (+ / - / 0 / Wheel)`: Mode-aware zoom
- `Ctrl + F`: Search in document
- `Ctrl + Shift + O`: Toggle collapsible outline (`TOC`)
- `F5`: Reload from disk (automatic banner when modified externally)
- `F11`: Toggle fullscreen
- `Ctrl + P`: Native Windows Print

> Insert `<!-- pagebreak -->` on its own line to force a clean page break in Layout Mode and printed output.

<!-- pagebreak -->

## 4. Page Layout & Pagination Preview

This section is placed on the **second sheet** using the `<!-- pagebreak -->` directive.  
Switch to **`Layout (A4)`** above to inspect the default A4 ratio (`210 × 297 mm`), or open **Options (`Ctrl + ,`)** to change paper size and 4-side margins.

### Checklist

- [x] Multi-tab interface with duplicate path prevention
- [x] Live Notepad Mode vs A4 Layout Mode switching
- [x] 6 shared typography presets
- [x] Read-only default & unsaved-change protection
- [x] Options menu with Windows auto-detected language / Korean / English
- [x] `Ctrl + F` search, TOC outline jump & `F5` external file watcher

### Code Example

```rust
fn main() {
    println!("Graphite — Modernist Markdown Viewer & A4 Print Studio");
}
```
"#;

pub fn welcome_markdown(lang: ResolvedLang) -> &'static str {
    match lang {
        ResolvedLang::Ko => WELCOME_MARKDOWN_KO,
        ResolvedLang::En => WELCOME_MARKDOWN_EN,
    }
}

pub fn welcome_title(lang: ResolvedLang) -> &'static str {
    match lang {
        ResolvedLang::Ko => "시작 가이드.md",
        ResolvedLang::En => "Welcome Guide.md",
    }
}

pub fn untitled_title(lang: ResolvedLang, id: u64) -> String {
    match lang {
        ResolvedLang::Ko => format!("제목 없음-{id}.md"),
        ResolvedLang::En => format!("Untitled-{id}.md"),
    }
}

/// Localized copy for native Windows dialogs and toast notifications.
#[derive(Debug, Clone)]
pub struct DialogCopy {
    pub open_title: &'static str,
    pub save_title: &'static str,
    pub filter_md: &'static str,
    pub filter_all: &'static str,
    pub unsaved_title: &'static str,
    pub cancel_btn: &'static str,
    pub discard_edit_msg: &'static str,
    pub discard_edit_btn: &'static str,
    pub close_tab_btn: &'static str,
    pub reload_title: &'static str,
    pub reload_msg: &'static str,
    pub reload_btn: &'static str,
    pub navigate_discard_msg: &'static str,
    pub navigate_discard_btn: &'static str,
    pub close_window_btn: &'static str,
    pub error_title: &'static str,
    pub toast_saved: &'static str,
    pub toast_discarded: &'static str,
    pub toast_reloaded: &'static str,
    pub toast_invalid_url: &'static str,
    pub toast_open_browser_err: &'static str,
    pub toast_local_link_err_prefix: &'static str,
    pub toast_print_error_prefix: &'static str,
    pub toast_internal_cmd_prefix: &'static str,
    pub toast_settings_saved: &'static str,
    pub toast_settings_reset: &'static str,
}

impl DialogCopy {
    pub fn close_tab_msg(&self, lang: ResolvedLang, name: &str) -> String {
        match lang {
            ResolvedLang::Ko => format!(
                "'{name}'에 저장하지 않은 변경 사항이 있습니다.\n저장하지 않고 탭을 닫으시겠습니까?\n(원본 파일은 변경되지 않습니다.)"
            ),
            ResolvedLang::En => format!(
                "'{name}' has unsaved changes.\nClose this tab without saving?\n(The original file on disk will remain unchanged.)"
            ),
        }
    }

    pub fn close_window_msg(&self, lang: ResolvedLang, names: &str) -> String {
        match lang {
            ResolvedLang::Ko => format!(
                "저장하지 않은 문서가 있습니다: {names}\n\n저장하지 않고 Graphite를 종료하시겠습니까?\n(디스크 원본 파일에는 변경 사항이 반영되지 않습니다.)"
            ),
            ResolvedLang::En => format!(
                "The following document(s) have unsaved changes: {names}\n\nExit Graphite without saving?\n(Original files on disk will not be modified.)"
            ),
        }
    }
}

pub fn dialog_copy(lang: ResolvedLang) -> DialogCopy {
    match lang {
        ResolvedLang::Ko => DialogCopy {
            open_title: "Markdown 파일 열기",
            save_title: "Markdown 파일 저장",
            filter_md: "Markdown 문서",
            filter_all: "모든 파일",
            unsaved_title: "저장하지 않은 변경 사항",
            cancel_btn: "취소",
            discard_edit_msg: "저장하지 않은 변경 사항이 있습니다.\n변경 사항을 버리고 읽기 전용 모드로 돌아가시겠습니까?\n(디스크 원본 파일은 변경되지 않습니다.)",
            discard_edit_btn: "버리고 돌아가기",
            close_tab_btn: "저장하지 않고 닫기",
            reload_title: "외부 파일 다시 불러오기",
            reload_msg: "편집 중인 미저장 변경 사항이 있습니다.\n변경 사항을 버리고 디스크의 최신 파일로 새로고침하시겠습니까?",
            reload_btn: "버리고 새로고침",
            navigate_discard_msg: "저장하지 않은 변경 사항이 있습니다.\n변경 사항을 버리고 다른 파일로 이동하시겠습니까?\n(원본 파일은 변경되지 않습니다.)",
            navigate_discard_btn: "버리고 이동",
            close_window_btn: "저장하지 않고 종료",
            error_title: "Graphite 오류",
            toast_saved: "파일을 저장하고 읽기 전용 모드로 전환했습니다.",
            toast_discarded: "변경 사항을 저장하지 않고 읽기 전용으로 돌아왔습니다.",
            toast_reloaded: "파일을 최신 상태로 새로고침했습니다.",
            toast_invalid_url: "허용되지 않은 외부 링크 형식입니다.",
            toast_open_browser_err: "기본 웹 브라우저를 열 수 없습니다.",
            toast_local_link_err_prefix: "로컬 링크를 열 수 없습니다",
            toast_print_error_prefix: "인쇄 대화상자를 열 수 없습니다",
            toast_internal_cmd_prefix: "내부 명령 오류",
            toast_settings_saved: "옵션이 적용되었습니다.",
            toast_settings_reset: "모든 옵션을 기본값으로 복원했습니다.",
        },
        ResolvedLang::En => DialogCopy {
            open_title: "Open Markdown File",
            save_title: "Save Markdown File",
            filter_md: "Markdown Documents",
            filter_all: "All Files",
            unsaved_title: "Unsaved Changes",
            cancel_btn: "Cancel",
            discard_edit_msg: "You have unsaved changes.\nDiscard them and return to Read-Only mode?\n(The original file on disk will remain unchanged.)",
            discard_edit_btn: "Discard & Return",
            close_tab_btn: "Close Without Saving",
            reload_title: "Reload External File",
            reload_msg: "You have unsaved edits in this tab.\nDiscard them and reload the latest file from disk?",
            reload_btn: "Discard & Reload",
            navigate_discard_msg: "You have unsaved changes.\nDiscard them and move to the adjacent file?\n(The original file on disk will remain unchanged.)",
            navigate_discard_btn: "Discard & Move",
            close_window_btn: "Exit Without Saving",
            error_title: "Graphite Error",
            toast_saved: "File saved and returned to Read-Only mode.",
            toast_discarded: "Returned to Read-Only mode without saving changes.",
            toast_reloaded: "Reloaded the latest version from disk.",
            toast_invalid_url: "Blocked an unsupported external link scheme.",
            toast_open_browser_err: "Unable to open the default web browser.",
            toast_local_link_err_prefix: "Unable to open local link",
            toast_print_error_prefix: "Unable to open the print dialog",
            toast_internal_cmd_prefix: "Internal command error",
            toast_settings_saved: "Options applied.",
            toast_settings_reset: "All options reset to defaults.",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_language_preferences_accurately() {
        assert_eq!(
            resolve_language(LanguagePref::System, ResolvedLang::Ko),
            ResolvedLang::Ko
        );
        assert_eq!(
            resolve_language(LanguagePref::System, ResolvedLang::En),
            ResolvedLang::En
        );
        assert_eq!(
            resolve_language(LanguagePref::Ko, ResolvedLang::En),
            ResolvedLang::Ko
        );
        assert_eq!(
            resolve_language(LanguagePref::En, ResolvedLang::Ko),
            ResolvedLang::En
        );
    }

    #[test]
    fn provides_complete_localized_welcome_and_dialogs() {
        assert!(welcome_markdown(ResolvedLang::Ko).contains("환영합니다"));
        assert!(welcome_markdown(ResolvedLang::En).contains("Welcome to Graphite"));
        assert_eq!(welcome_title(ResolvedLang::En), "Welcome Guide.md");
        assert_eq!(untitled_title(ResolvedLang::En, 4), "Untitled-4.md");

        let ko = dialog_copy(ResolvedLang::Ko);
        let en = dialog_copy(ResolvedLang::En);
        assert!(ko.close_tab_msg(ResolvedLang::Ko, "a.md").contains("a.md"));
        assert!(
            en.close_window_msg(ResolvedLang::En, "a.md")
                .contains("a.md")
        );
        assert_ne!(ko.save_title, en.save_title);
    }
}
