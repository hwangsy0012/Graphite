<p align="center">
  <img src="assets/icons/graphite-256.png" alt="Graphite icon" width="112" />
</p>

<h1 align="center">Graphite</h1>

<p align="center">
  <strong>Modernist Markdown Viewer &amp; A4 Print Studio for Windows 11</strong><br />
  Built with Rust, <code>tao</code>, <code>wry</code> (WebView2), and <code>pulldown-cmark</code>.
</p>

---

## Key Features

- **Multi-Tab Windows 11 Interface**: Open multiple `.md` / `.markdown` files via dialog, drag-and-drop, or CLI arguments (`graphite.exe path/to/file.md`), with duplicate-tab prevention and instant reflow on resize or `F11` fullscreen.
- **Dual Viewing Modes**:
  - **Notepad Mode (`메모장 모드`)**: Continuous rendered Markdown flow that dynamically wraps to the window width.
  - **A4 Print Layout Mode (`레이아웃 모드`)**: Exact **210mm × 297mm** A4 sheet pagination with orphan-heading protection, large table/code splitting, explicit `<!-- pagebreak -->` breaks, local relative image rendering, and 1:1 native Windows A4 printing.
- **6 Shared Typography Themes**: Both modes share the exact same font family, font size, paragraph width, sentence max-width (`ch`), line-height, and letter-spacing tokens (`표준 문서`, `메모장 와이드`, `보고서·학술 명조`, `집중 독서`, `기술 명세·코딩`, `그래파이트 다크` with automatic white-paper ink-saving print conversion).
- **Read-Only First & Explicit Save Safety**:
  - Always opens files in **Read-Only** mode (`[편집 모드]` button only).
  - Entering Edit mode reveals **`[저장]`** and **`[편집]`** buttons. Either button returns to Read-Only mode.
  - **No auto-save**: Closing without clicking `[저장]` never modifies the original file on disk. Unsaved-change confirmation guards prevent accidental misclick data loss.
- **Mode-Aware Dual-Shortcut Zoom (`40% – 300%`)**:
  - Supports both **`Ctrl + Shift + (+, -, 0, Wheel)`** and **`Ctrl + (+, -, 0, Wheel)`**.
  - **Notepad Mode**: Scales font size so characters per line decrease as you zoom in (reflow).
  - **A4 Layout Mode**: Scales the physical A4 paper sheets while keeping line breaks and pagination fixed.
- **Long-Document Reading Utilities**:
  - **`Ctrl + F`**: Floating document search with highlight & match counter (`n / total`).
  - **`Ctrl + Shift + O`**: Collapsible heading outline (`TOC`) drawer with instant section jump.
  - **`F5`**: Reload from disk preserving scroll ratio, plus non-intrusive external file modification banner.

## Project-Local Isolated Rust Environment

Graphite keeps its Cargo home, Rustup home, and build target directory strictly inside `.rust-env/`:

```powershell
# Initialize (first time on a new machine)
.\.rust-env\Scripts\setup-rust-env.ps1

# Build, test, and run through the isolated wrapper
.\cargo-local.ps1 check
.\cargo-local.ps1 test
.\cargo-local.ps1 clippy --all-targets -- -D warnings
.\cargo-local.ps1 build --release
```

Or activate interactively in PowerShell:

```powershell
. .\activate-rust.ps1
cargo test
```

## Documentation

- [WORK_GUIDELINES.md](WORK_GUIDELINES.md) — Architecture invariants & engineering rules
- [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) — Detailed technical design & roadmap
