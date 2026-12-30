# Changelog

All notable changes to **Graphite** are documented in this file.

## [1.0.5] — 2026-12-30

**레이아웃 모드 · 인쇄용 독립 글꼴 배율(`50%–200%`) 컨트롤 추가**

### Added
- **Layout & Print Font Scale (`글꼴` 배율)**: Added a compact **`글꼴` (`Font`)** scale control (`50%–200%`, 5% step, click readout to reset `100%`) directly beside the **`용지` (`Paper`)** zoom control in Layout Mode (also mirrored in Options `Ctrl + ,` and persisted in `settings.json`). Hidden in Notepad Mode and Edit Mode.
- **1:1 Pagination & Print Parity**: `--layout-font-scale` applies identically to `#a4-measure-content`, `#a4-split-probe`, live sheets, and `@media print` (never reset on print), guaranteeing printed/PDF pages match the on-screen scaled typography and page breaks 1:1.
- **Tests & Visual Verification**: Added Rust unit/IPC tests for `layout_font_scale_percent` clamping and legacy JSON defaults, plus Headless Edge scenario `a4_font_scale_140` verifying computed font ratio (~1.4×), zero overflow, single-row Layout Mode toolbar at `1320px`, and exact PDF page-count parity.

## [1.0.4] — 2026-12-30

**전체화면 레이아웃·창 복원 버그 수정 및 메모장 모드 `읽기 좋은 폭` 토글 추가**

### Fixed
- **Windows Fullscreen Layout & Restore-to-Windowed Bug**: Fixed the root cause in `tao 0.38.1` (zeroed `WINDOWPLACEMENT.length` breaking `SetWindowPlacement` on exit) and `SWP_ASYNCWINDOWPOS` WebView2 bounds desync. Entering fullscreen from a maximized window now cleanly unmaximizes first; exiting fullscreen (`F11`, button, or `Esc`) explicitly restores title bar decorations, resizability, and normal window dimensions clamped strictly smaller than monitor size while synchronizing WebView2 child bounds immediately and after transition frames.

### Added
- **Notepad-Only `읽기 좋은 폭` (`Reading Width`) Toolbar Toggle**: Added a toggle button (default ON, synced with Options `Ctrl + ,` and persisted in `settings.json`). Disabling it expands Notepad Mode content across the full window width left-to-right. The button is strictly hidden in Layout Mode and Edit Mode.

## [1.0.3] — 2026-12-30

**동일 폴더 자연순 순회 (`<<` / `>>`) 및 로컬/외부 하이퍼링크 처리**

### Added
- **Same-Folder Natural-Order Traversal (`<<` / `>>` & `Alt + ← / →`)**: Added compact toolbar navigation controls displaying current position (`N/M`) and stepping to previous/next sibling `.md` files in the same folder using overflow-free natural numeric ascending order (`1_시작.md → 2_대기.md → … → 9_단원정리.md → 10_마무리.md → … → 99 → 100`). Unsaved changes are guarded before replacing the active tab.
- **Local Markdown Links Open in New Tab**: Clicking relative (`./`, `../`, backslash), Windows absolute (`C:\.../*.md`), or `file:///.../*.md` hyperlinks resolves and opens the target `.md` document in a **new tab** (focusing existing tabs when already open, and blocking non-Markdown files).
- **External URL Confirmation Popup (`연결할까요?` / `Open external link?`)**: Clicking any `http://`, `https://`, or `mailto:` URL displays a modal showing the exact destination address with **`연결` (`Open`)** (launches the Windows default web browser via native `ShellExecuteW`) and **`취소` (`Cancel`)** buttons.
- **Sample & Verification**: Added `samples/05_links_and_navigation.md`, unit tests for natural sort / sibling inspection / local link resolution / folder navigation dirty guard, integration tests, and automated Headless Edge UI verification (`tools/verify_ui.py`) asserting IPC payloads and modal flows.

## [1.0.2] — 2026-12-30

**오프라인 TeX 수식 지원 (KaTeX v0.19.5 내장) / Offline TeX Math Support (Bundled KaTeX v0.19.5)**

### Added
- **Bundled Offline KaTeX v0.19.5 Engine**: Embedded trimmed `woff2`-only KaTeX assets (`katex.min.js`, `katex.min.css`, and 20 `.woff2` math fonts, ~556 KB total) directly into the single executable via `src/ui/katex.rs` and served over Graphite's `graphite://` custom protocol (`/katex/...`).
- **Inline, Display & Fenced TeX Math**: Enabled `pulldown-cmark::Options::ENABLE_MATH` plus fenced ```` ```math ```` block parsing in `src/markdown.rs` while keeping ```` ```latex ````, code spans (`` `$100` ``), and fenced source blocks literal. Headings retain math text in the TOC outline.
- **Options Toggle (`enable_tex_math`)**: Added `TeX 수식 렌더링 (KaTeX)` / `Render TeX math (KaTeX)` toggle (default `true`) inside Options (`Ctrl + ,`) for users who prefer disabling `$...$` math parsing on currency-heavy documents.
- **Pagination-Aware & Print-Safe Math Layout**: KaTeX renders inside `#a4-measure-content` **before** sheet height measurement (and re-paginates once `document.fonts.ready` settles), with full dark-theme contrast and clean `@media print` output.
- **Security Hardening**: Configured KaTeX with `trust: false`, `throwOnError: false`, `output: 'html'` and restricted `ammonia` classes to `math` / `math-display`, neutralizing `\href{javascript:...}` and `<script>` inside math expressions.
- **New Sample & Tests**: Added `samples/04_tex_math_showcase.md`, Rust unit/integration tests covering math parsing, XSS safety, and embedded woff2 font integrity, plus 3 new Headless Edge scenarios & real math PDF check in `tools/verify_ui.py`.

## [1.0.1] — 2026-12-30

**모더니즘 마크다운 뷰어 · 인쇄 스튜디오 / Modernist Markdown Viewer & Print Studio**

### Added
- **Flexible Paper Size Presets**: Layout Mode and native printing now default to **A4 (`210 × 297 mm`)** and support **A3**, **A5**, **B5 (JIS)**, **US Letter**, **US Legal**, and **Executive** presets inside Options (`Ctrl + ,`).
- **Custom Paper Dimensions & Orientation Swap**: Specify custom **Width × Height (`80–600 mm`)** directly in Options, with a one-click **`⇄`** button to swap width and height for landscape layouts.
- **Custom 4-Side Margins**: Toggle between theme default margins and custom **Top / Bottom / Left / Right margins (`0–80 mm`)** with proportional safety clamping so the printable area stays at least `40 mm` on both axes.
- **Dynamic `@page` & `@media print` Pipeline**: Switching paper presets, custom dimensions, or margins dynamically updates Layout Mode pagination, live preview sheet captions, CSS print variables, and the injected `@page { size: Wmm Hmm; margin: 0; }` rule.
- **Windows Compatibility Documentation**: Inferred and documented minimum supported Windows version (**Windows 10 64-bit 1803+** with Edge WebView2 Runtime; **Windows 11 64-bit** recommended) in both Korean and English README sections based on PE/import inspection.

### Changed
- Updated program headline and metadata across `README.md`, `Cargo.toml`, `build.rs`, `installer/`, and built-in welcome guides to **모더니즘 마크다운 뷰어 · 인쇄 스튜디오** / **Modernist Markdown Viewer & Print Studio**.
- Installer window title and uninstall registry `DisplayVersion` now derive directly from `CARGO_PKG_VERSION`.
- Added unit tests for paper presets, custom/theme margin clamping, and `v1.0.0` → `v1.0.1` `settings.json` backward compatibility.
- Extended `tools/verify_ui.py` with fresh Edge temp profiles, `Letter` preset verification, custom `160 × 220 mm` asymmetric margin geometry checks, and custom PDF `/MediaBox` dimension verification.

## [1.0.0] — 2026-12-30

First production release of **Graphite — Modernist Markdown Viewer & A4 Print Studio** for Windows 11.

### Highlights
- **Options Menu (`Ctrl + ,`)**: Full modernist settings dialog controlling language, default view mode, theme, default zoom (`40%–300%`), startup outline drawer, `Ctrl`-without-`Shift` zoom toggle, A4 page numbers, dark-to-white ink-saving print toggle, Notepad pagebreak dividers, unsaved-change confirmation guard, external file watcher, editor tab width (2/4), and editor word wrap.
- **Auto-Detected Korean & English i18n**: Defaults to the Windows display language (`GetUserDefaultUILanguage`), with live switching between Korean (`한국어`) and English across the toolbar, Options dialog, theme names, welcome guide, toasts, and native Windows dialogs.
- **Windows 11 Setup Installer & Portable Edition**:
  - `Graphite_Setup_v1.0.0.exe` — Native Rust per-user installer & uninstaller with Start Menu/Desktop shortcuts, `.md`/`.markdown` "Open with" registration, and bilingual Korean/English wizard.
  - `Graphite_v1.0.0.exe` — Zero-install single-file portable edition storing preferences in `graphite.settings.json` beside the executable.
- Native Windows 11 single-binary Rust desktop app (`graphite.exe`) with embedded Bauhaus/Swiss modernist icon (`graphite.ico` & `graphite-256.png`).
- File-by-file multi-tab interface with duplicate path prevention, drag-and-drop, CLI arguments, `Ctrl+Tab` cycling, and instant reflow on window resize or `F11` fullscreen.
- Dual viewing modes sharing 6 typography presets (`표준 문서`, `메모장 와이드`, `보고서·학술 명조`, `집중 독서`, `기술 명세·코딩`, `그래파이트 다크` with automatic white-paper print conversion).
- Precision `210mm × 297mm` A4 pagination engine with orphan-heading protection, `thead`-cloning table splits, code-block line splits, explicit `<!-- pagebreak -->` directives, and local relative image serving (`graphite://localhost/asset/...`).
- Read-only-first safety model with explicit `[편집 모드]` → `[저장]` / `[편집]` transitions, zero auto-save, `is_dirty` confirmation guards on misclick/close, and byte-for-byte disk immutability when closing unsaved.
- Mode-aware dual-shortcut zoom (`40%–300%`): both `Ctrl+Shift+(+/-/0/Wheel)` and `Ctrl+(+/-/0/Wheel)`. Notepad mode scales font size while fixing column measure so characters per line strictly decrease; A4 layout mode scales physical sheets with invariant line/page breaks.
- Long-document reading utilities: `Ctrl+F` floating document search, `Ctrl+Shift+O` collapsible heading outline (`TOC`), and `F5` reload with external `mtime` change detection banner.
- Verified with 31 Rust unit/integration tests, Headless Microsoft Edge DOM geometry & screenshot audits, and real A4 Print-to-PDF inspection.

## [0.5.1] — 2026-12-30
- **Fix**: Removed stale `.hidden` class on `#editor-view` so the Edit Mode markdown textarea displays cleanly (caught via Headless Edge screenshot audit).
- **Fix**: Computed fixed base-scale `--theme-sentence-max-px` so Notepad Mode zoom (`160%`) strictly decreases characters per line (`54 → 33`) instead of scaling `ch` width along with font size.
- **Polish**: Stripped Windows verbatim `\\?\` prefix when displaying file paths in tab tooltips and bottom status bar; added unit test.
- **Polish**: Added subtle light backing frame for embedded diagrams under `그래파이트 다크` theme and refined CommonMark bold boundary in `samples/01_graphite_guide.md`.

## [0.5.0] — 2026-12-30
- Added `tests/integration_tests.rs` covering all stress samples, XSS audit, byte-for-byte disk immutability, explicit save BOM/CRLF roundtrip, external modification reload, asset security, and repeated stress-render latency.
- Added `examples/render_snapshot.rs` and `tools/verify_ui.py` Headless Microsoft Edge DOM geometry, screenshot, and A4 PDF verification harness.

## [0.4.0] — 2026-12-30
- Added real-time unsaved dirty dot (`●`) and status pill updates while typing in Edit Mode.
- Added `Ctrl+Tab` / `Ctrl+Shift+Tab` tab cycling across open documents.
- Added non-intrusive toast notice when invoking print during unsaved editing (prints saved original while preserving strict explicit-save rules).

## [0.3.0] — 2026-12-30
- Fixed A4 table/code splitting probe isolation (`#a4-split-probe`) so splitting never detaches measurement siblings.
- Trimmed trailing empty pages after `<!-- pagebreak -->` and expanded footer clearance.
- Enforced shared `sentence_max_ch` measure parity across Notepad Mode and A4 Layout Mode.
- Blocked WebView navigation hijacking via `with_navigation_handler` and added safe `OpenExternalUrl` allow-list handling.

## [0.2.0] — 2026-12-30
- Built complete Windows 11 native shell (`tao 0.38.1`, `wry 0.58.3`, `rfd 0.18.0`, `png 0.18.1`) with embedded `graphite://` custom protocol, drag-and-drop, CLI file opening, `F11` fullscreen, and native `rfd` unsaved-change confirmation dialogs.
- Built Bauhaus/Swiss modernist UI (`src/ui/{index.html,styles.css,app.js}`), dual modes, `Ctrl+F` search, collapsible TOC drawer, `F5` external modification polling, and A4 `@media print` pipeline.
- Added `samples/` corpus (`sample_diagram.svg`, `01_graphite_guide.md`, `02_pagination_stress.md`, `03_security_and_edge_cases.md`).

## [0.1.3] — 2026-12-30
- Implemented `src/file_io.rs` (UTF-8/BOM, CRLF/LF preservation, explicit-save writer, `mtime` reader, secure image-only asset resolver) and `src/state.rs` (multi-tab state machine, `is_dirty` guard outcomes, external change detector, zoom clamp `40%–300%`).

## [0.1.2] — 2026-12-30
- Implemented `src/markdown.rs` (`pulldown-cmark` GFM parser, H1–H4 TOC extractor, fenced-code-aware `<!-- pagebreak -->` directive, double-encoding-safe relative image rewriting, strict `ammonia` XSS sanitization with `data:` filtering).

## [0.1.1] — 2026-12-30
- Implemented `src/theme.rs` with 6 curated shared typography presets.

## [0.1.0] — 2026-12-30
- Initialized Graphite repository, isolated project-local Rust virtual environment (`.rust-env/`), `build.rs` Win32 icon resource embedding, `src/error.rs`, brand icon assets, and documentation.
