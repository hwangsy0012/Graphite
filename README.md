<p align="center">
  <img src="assets/icons/graphite-256.png" alt="Graphite icon" width="112" />
</p>

<h1 align="center">Graphite <small>v1.0.0</small></h1>

<p align="center">
  <strong>Modernist Markdown Viewer &amp; A4 Print Studio for Windows 11</strong><br />
  Built with Rust, <code>tao</code>, <code>wry</code> (WebView2), and <code>pulldown-cmark</code>.<br />
  <a href="https://github.com/hwangsy0012/Graphite">GitHub Repository</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

---

## Key Features

- **Multi-Tab Windows 11 Interface**: Open multiple `.md` / `.markdown` files via dialog, drag-and-drop, or CLI arguments (`graphite.exe path/to/file.md`), with duplicate-path prevention, `Ctrl+Tab` cycling, and instant reflow on resize or `F11` fullscreen.
- **Dual Viewing Modes**:
  - **Notepad Mode (`메모장 모드`)**: Continuous rendered Markdown flow that dynamically wraps inside a fixed reading measure so zooming strictly decreases characters per line.
  - **A4 Print Layout Mode (`레이아웃 모드`)**: Exact **210mm × 297mm** A4 sheet pagination with orphan-heading protection, `thead`-cloning table splits, code-block line splits, explicit `<!-- pagebreak -->` breaks, local relative image rendering (`graphite://localhost/asset/...`), and 1:1 native Windows A4 printing.
- **6 Shared Typography Themes**: Both modes share the exact same font family, font size, paragraph width, sentence max-width, line-height, and letter-spacing tokens (`표준 문서`, `메모장 와이드`, `보고서·학술 명조`, `집중 독서`, `기술 명세·코딩`, `그래파이트 다크` with automatic white-paper ink-saving print conversion).
- **Read-Only First & Explicit Save Safety**:
  - Always opens files in **Read-Only** mode (`[편집 모드]` button only).
  - Entering Edit mode reveals physically separated **`[저장]`** and **`[편집]`** buttons. Either button returns to Read-Only mode.
  - **No auto-save**: Closing without clicking `[저장]` never modifies the original file on disk. Unsaved-change confirmation guards protect against accidental misclick loss.
- **Mode-Aware Dual-Shortcut Zoom (`40% – 300%`)**:
  - Supports both **`Ctrl + Shift + (+, -, 0, Wheel)`** and **`Ctrl + (+, -, 0, Wheel)`**.
  - **Notepad Mode**: Scales font size while holding column width fixed so characters per line decrease as you zoom in.
  - **A4 Layout Mode**: Scales the physical A4 paper sheets while keeping line breaks and pagination fixed.
- **Long-Document Reading Utilities**:
  - **`Ctrl + F`**: Floating document search with highlight & match counter (`n / total`).
  - **`Ctrl + Shift + O`**: Collapsible heading outline (`TOC`) drawer with instant section jump.
  - **`F5`**: Reload from disk preserving scroll ratio, plus non-intrusive external file modification banner.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + O` | Open `.md` file(s) |
| `Ctrl + N` | New untitled tab |
| `Ctrl + W` | Close active tab (with unsaved guard) |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Cycle open tabs |
| `Ctrl + Shift + (+ / - / 0 / Wheel)` | Mode-aware zoom (`40%–300%`, reset `100%`) |
| `Ctrl + (+ / - / 0 / Wheel)` | Same mode-aware zoom (Windows standard) |
| `Ctrl + F` | Floating document search (`Enter` / `Shift+Enter` / `Esc`) |
| `Ctrl + Shift + O` | Toggle collapsible heading outline (`TOC`) |
| `Ctrl + S` | Explicit save (while in Edit Mode, returns to Read-Only) |
| `Ctrl + P` | Native Windows 11 A4 Print |
| `F5` / `Ctrl + R` | Reload active file from disk (keeps scroll ratio) |
| `F11` | Toggle fullscreen |

## Project-Local Isolated Rust Environment

Graphite keeps its Cargo home, Rustup home, and build target directory strictly inside `.rust-env/`:

```powershell
# Initialize (first time on a new machine)
.\.rust-env\Scripts\setup-rust-env.ps1

# Format, lint, test, and build release binary
.\cargo-local.ps1 fmt --check
.\cargo-local.ps1 clippy --all-targets -- -D warnings
.\cargo-local.ps1 test
.\cargo-local.ps1 build --release
```

The release executable is written to `.rust-env\target\x86_64-pc-windows-msvc\release\graphite.exe`.

## Verification

- **Rust Unit & Integration Tests**: `.\cargo-local.ps1 test` (31 tests across `error`, `theme`, `markdown`, `file_io`, `state`, `ipc`, and `tests/integration_tests.rs`).
- **Headless Edge Visual, DOM Geometry & A4 PDF Audit**: `python tools\verify_ui.py` renders `samples/01_graphite_guide.md` and `samples/02_pagination_stress.md` in Microsoft Edge headless mode to verify Notepad zoom reflow, A4 sheet scaling/pagination, dark-to-white A4 PDF printing, Edit Mode toolbar invariants, TOC outline, and `Ctrl+F` search.

## Documentation & Samples

- [CHANGELOG.md](CHANGELOG.md) — Version history (`v0.1.0` → `v1.0.0`)
- [WORK_GUIDELINES.md](WORK_GUIDELINES.md) — Architecture invariants & engineering rules
- [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) — Detailed technical design
- [samples/](samples/) — Guide, pagination stress test, security/XSS test, and local SVG diagram
