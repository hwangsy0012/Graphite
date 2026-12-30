<p align="center">
  <img src="assets/icons/graphite-256.png" alt="Graphite icon" width="112" />
</p>

<h1 align="center">Graphite <small>v1.0.0</small></h1>

<p align="center">
  <strong>Windows 11용 Rust 모더니즘 Markdown 뷰어 · A4 인쇄 스튜디오</strong><br />
  <strong>Modernist Markdown Viewer &amp; A4 Print Studio for Windows 11 (Rust)</strong><br />
  <a href="#한국어">한국어</a> · <a href="#english">English</a> · <a href="https://github.com/hwangsy0012/Graphite/releases/tag/v1.0.0">Releases</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

---

## 한국어

**Graphite**는 Rust(`tao`, `wry`/WebView2, `pulldown-cmark`, `ammonia`, `rfd`)로 제작된 가볍고 정밀한 Windows 11 전용 Markdown(`.md`, `.markdown`) 뷰어 및 A4 인쇄 스튜디오입니다.

### 다운로드 (`v1.0.0`)

| 구분 | 파일명 | 설명 |
| :--- | :--- | :--- |
| **설치 버전 (Setup)** | [Graphite_Setup_v1.0.0.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.0/Graphite_Setup_v1.0.0.exe) | 시작 메뉴·바탕화면 바로가기, `.md` 연결 프로그램 등록, 제거 프로그램 포함 (관리자 권한 불필요) |
| **포터블 버전 (Portable)** | [Graphite_v1.0.0.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.0/Graphite_v1.0.0.exe) | 설치 없이 즉시 실행 가능한 단일 파일 (설정은 실행 파일 옆 `graphite.settings.json`에 저장) |

### 주요 기능

- **다중 탭 Windows 11 인터페이스**: 파일 열기 대화상자, 드래그 앤 드롭, CLI 인자 실행, 중복 탭 방지, `Ctrl+Tab` 순환, 창 리사이즈 및 `F11` 전체화면 실시간 재정렬
- **듀얼 열람 모드**:
  - **메모장 모드**: 페이지 경계 없이 연속 출력되며, 확대 시 고정된 문장 너비 안에서 글꼴이 커지고 **한 줄당 글자 수가 줄어듭니다**.
  - **레이아웃 모드 (A4)**: `210mm × 297mm` 물리 A4 용지 시트 단위로 자동 분할(제목 고립 방지, 표 `thead` 복제 분할, 코드 블록 분할, `<!-- pagebreak -->`, 로컬 상대경로 이미지 지원)하며, 확대 시 **종이 시트 자체가 커집니다**.
- **6종 공유 타이포그래피 테마**: 메모장 모드와 레이아웃 모드가 동일한 글꼴, 크기, 문단 너비, 문장 너비, 줄간격을 공유하며, *그래파이트 다크* 테마는 인쇄 시 자동으로 백색 용지로 전환됩니다.
- **읽기 전용 우선 & 안전한 편집**: 항상 읽기 전용으로 열리며 **`[편집 모드]`** 클릭 시 **`[저장]`** 과 **`[편집]`** 버튼이 나타납니다. 자동 저장은 절대 수행하지 않으며, 미저장 확인 가드로 오클릭 및 종료 시 원본 파일을 100% 보존합니다.
- **옵션 메뉴 (`Ctrl + ,`) & 언어 설정**:
  - **언어**: 기본값 **Windows 언어 자동 감지** (`GetUserDefaultUILanguage`), **한국어**, **English** 실시간 전환 지원
  - **설정 항목**: 기본 열람 모드, 기본 테마, 기본 배율(`40%~300%`), 시작 시 목차 열기, `Shift` 없는 `Ctrl+±/휠` 허용, A4 페이지 번호 표시, 다크 테마 백색 인쇄 변환, 메모장 `pagebreak` 구분선 표시, 미저장 확인 가드, 외부 변경 자동 감지, 탭 들여쓰기 크기(2/4), 편집기 자동 줄바꿈
- **장문 열람 유틸리티**: `Ctrl+F` 문서 내 검색, `Ctrl+Shift+O` 접이식 목차(`TOC`), `F5` 외부 변경 새로고침

### 주요 단축키

| 단축키 | 동작 |
| :--- | :--- |
| `Ctrl + ,` | 옵션 메뉴 열기 / 닫기 |
| `Ctrl + O` / `Ctrl + N` / `Ctrl + W` | 파일 열기 / 새 탭 / 탭 닫기 |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | 열린 탭 전환 |
| `Ctrl + Shift + (+ / - / 0 / 마우스 휠)` | 모드별 배율 조절 (`40%–300%`, `100%` 초기화) |
| `Ctrl + (+ / - / 0 / 마우스 휠)` | 동일 배율 조절 (옵션에서 끄기 가능) |
| `Ctrl + F` | 문서 내 검색 (`Enter` / `Shift+Enter` / `Esc`) |
| `Ctrl + Shift + O` | 목차(Outline) 패널 토글 |
| `Ctrl + S` | 명시적 저장 (편집 모드에서 읽기 전용 복귀) |
| `Ctrl + P` | Windows 11 A4 인쇄 |
| `F5` / `F11` | 파일 새로고침 / 전체화면 전환 |

### 로컬 격리 Rust 가상환경(`.rust-env`) 빌드 및 패키징

```powershell
# 가상환경 초기화 (최초 1회)
.\.rust-env\Scripts\setup-rust-env.ps1

# 검사 · 테스트 · 포터블/설치판 패키징 및 E2E 설치 검증
.\cargo-local.ps1 fmt --check
.\cargo-local.ps1 clippy --all-targets -- -D warnings
.\cargo-local.ps1 test
.\tools\build_release_artifacts.ps1
```

---

## English

**Graphite** is a lightweight, modernist Markdown (`.md`, `.markdown`) viewer and A4 print studio for Windows 11, built with Rust (`tao`, `wry`/WebView2, `pulldown-cmark`, `ammonia`, and `rfd`).

### Downloads (`v1.0.0`)

| Edition | File | Description |
| :--- | :--- | :--- |
| **Windows Installer (Setup)** | [Graphite_Setup_v1.0.0.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.0/Graphite_Setup_v1.0.0.exe) | Per-user installer with Start Menu & Desktop shortcuts, `.md` "Open with" registration, and uninstaller (no admin required) |
| **Portable Edition** | [Graphite_v1.0.0.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.0/Graphite_v1.0.0.exe) | Zero-install single executable; stores settings beside the exe in `graphite.settings.json` |

### Key Features

- **Multi-Tab Windows 11 Interface**: Open files via dialog, drag-and-drop, or CLI arguments, with duplicate prevention, `Ctrl+Tab` cycling, and instant reflow on window resize or `F11` fullscreen.
- **Dual Viewing Modes**:
  - **Notepad Mode**: Continuous rendered Markdown flow inside a fixed reading measure so zooming increases font size and strictly decreases characters per line.
  - **A4 Layout Mode**: Exact **210mm × 297mm** A4 pagination with orphan-heading protection, `thead`-cloning table splits, code-block line splits, explicit `<!-- pagebreak -->` directives, and local relative image rendering. Zooming scales the physical paper sheets with invariant line & page breaks.
- **6 Shared Typography Themes**: Both modes share identical font family, size, paragraph width, sentence measure, line height, and letter spacing. *Graphite Dark* automatically converts to crisp white paper when printing (configurable in Options).
- **Read-Only First & Explicit Save Safety**: Files always open Read-Only. Click **`[Edit Mode]`** to reveal physically separated **`[Save]`** and **`[Edit]`** buttons. Auto-save is permanently disabled, and confirmation guards protect unsaved edits while keeping original files intact byte-for-byte on unsaved close.
- **Options Menu (`Ctrl + ,`) & Auto-Detected Language**:
  - **Language**: Defaults to **Windows display language** (`GetUserDefaultUILanguage`), with live switching between **Korean** and **English**.
  - **Preferences**: Default view mode, default theme, default zoom (`40%–300%`), open outline on startup, allow `Ctrl` zoom without `Shift`, show A4 page numbers, force white paper on print, show Notepad pagebreak dividers, confirm before discarding unsaved edits, external file modification watcher, editor tab size (2/4 spaces), and editor word wrap.
- **Long-Document Utilities**: `Ctrl+F` floating document search, `Ctrl+Shift+O` collapsible outline (`TOC`), and `F5` reload with external modification detection banner.

### Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + ,` | Toggle Options menu |
| `Ctrl + O` / `Ctrl + N` / `Ctrl + W` | Open file(s) / New tab / Close tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Cycle open tabs |
| `Ctrl + Shift + (+ / - / 0 / Wheel)` | Mode-aware zoom (`40%–300%`, reset `100%`) |
| `Ctrl + (+ / - / 0 / Wheel)` | Same mode-aware zoom (toggleable in Options) |
| `Ctrl + F` | Find in document (`Enter` / `Shift+Enter` / `Esc`) |
| `Ctrl + Shift + O` | Toggle collapsible outline (`TOC`) |
| `Ctrl + S` | Explicit save (returns to Read-Only) |
| `Ctrl + P` | Native Windows 11 A4 Print |
| `F5` / `F11` | Reload from disk / Toggle fullscreen |

### Build & Packaging (Isolated `.rust-env`)

```powershell
# Initialize project-local Rust environment (first time)
.\.rust-env\Scripts\setup-rust-env.ps1

# Check, test, and build both Portable & Setup artifacts with E2E verification
.\cargo-local.ps1 fmt --check
.\cargo-local.ps1 clippy --all-targets -- -D warnings
.\cargo-local.ps1 test
.\tools\build_release_artifacts.ps1
```

### Documentation & Samples

- [CHANGELOG.md](CHANGELOG.md) — Version history (`v0.1.0` → `v1.0.0`)
- [WORK_GUIDELINES.md](WORK_GUIDELINES.md) — Architecture invariants & engineering rules
- [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) — Detailed technical design
- [samples/](samples/) — Guide, pagination stress test, XSS security test, and local SVG diagram
