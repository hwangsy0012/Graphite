<p align="center">
  <img src="assets/icons/graphite-256.png" alt="Graphite icon" width="112" />
</p>

<h1 align="center">Graphite <small>v1.0.5</small></h1>

<p align="center">
  <strong>모더니즘 마크다운 뷰어 · 인쇄 스튜디오</strong><br />
  <strong>Modernist Markdown Viewer &amp; Print Studio</strong><br />
  <a href="#한국어">한국어</a> · <a href="#english">English</a> · <a href="https://github.com/hwangsy0012/Graphite/releases/tag/v1.0.5">Releases</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

---

## 한국어

**Graphite**는 Rust(`tao`, `wry`/WebView2, `pulldown-cmark`, `ammonia`, `rfd`)로 제작된 가볍고 정밀한 Windows용 **모더니즘 마크다운 뷰어 · 인쇄 스튜디오**(`.md`, `.markdown`)입니다.

### 다운로드 (`v1.0.5`)

| 구분 | 파일명 | 설명 |
| :--- | :--- | :--- |
| **설치 버전 (Setup)** | [Graphite_Setup_v1.0.5.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.5/Graphite_Setup_v1.0.5.exe) | 시작 메뉴·바탕화면 바로가기, `.md` 연결 프로그램 등록, 제거 프로그램 포함 (관리자 권한 불필요) |
| **포터블 버전 (Portable)** | [Graphite_v1.0.5.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.5/Graphite_v1.0.5.exe) | 설치 없이 즉시 실행 가능한 단일 파일 (설정은 실행 파일 옆 `graphite.settings.json`에 저장) |

### 실행 가능 환경 (Windows 호환성)

| 구분 | 지원 여부 | 상세 설명 |
| :--- | :--- | :--- |
| **Windows 11 (64-bit)** | **권장** | Microsoft Edge WebView2 런타임 기본 내장 — 별도 설치 없이 즉시 실행 |
| **Windows 10 (64-bit, 1803 이상 / 권장 20H2·22H2)** | **최소 지원** | Edge WebView2 런타임 설치 필요 (최신 업데이트된 Windows 10에는 대부분 기본 포함) |
| **Windows 7 / 8 / 8.1 및 32-bit(x86)** | 미지원 | Rust 1.100 MSVC 및 최신 Evergreen WebView2 런타임 지원 종료 |

> **호환성 추론 근거 (실제 빌드 바이너리 기준)**
> - **바이너리 구조**: `PE32+` `x86_64` (64비트 전용, `OS/Subsystem 6.0`).
> - **런타임 API**: Rust `1.100.0` `x86_64-pc-windows-msvc` 표준 라이브러리가 `bcryptprimitives.dll!ProcessPrng`, `api-ms-win-core-synch-l1-2-0.dll!WaitOnAddress`, `kernel32.dll!GetUserDefaultUILanguage` 등 **Windows 10 기준 API**를 직접 임포트합니다.
> - **웹 렌더링 엔진**: `wry 0.58.3`이 사용하는 **Microsoft Edge WebView2 Evergreen 런타임**은 공식적으로 **Windows 10 이상(Win7/8/8.1 지원 종료)**에서만 동작합니다.
> - **필수 구성 요소 안내**: Windows 10에서 WebView2가 없다면 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)을, `VCRUNTIME140.dll` 누락 오류가 발생한다면 [Visual C++ 2015–2022 재배포 가능 패키지(x64)](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist)를 설치해 주세요.

### 주요 기능

- **다중 탭 Windows 인터페이스**: 파일 열기 대화상자, 드래그 앤 드롭, CLI 인자 실행, 중복 탭 방지, `Ctrl+Tab` 순환, 창 리사이즈 및 `F11` 전체화면 실시간 재정렬
- **동일 폴더 자연순 순회 (`<<` / `>>` · `Alt+←/→`)**: 열려 있는 파일과 같은 폴더의 `.md` 문서를 숫자 크기 기준 자연순(`1_시작.md → 2_대기.md → … → 9_단원정리.md → 10_마무리.md → … → 100`)으로 오름차순 정렬하여 이전/다음 파일로 즉시 이동합니다.
- **안전한 하이퍼링크 처리**:
  - 로컬 `.md` 파일 링크(상대경로·절대경로·`file:///...`)는 **새 탭**으로 열리며, 이미 열려 있으면 해당 탭으로 이동합니다(비-Markdown 실행/시스템 파일 차단).
  - 웹 URL(`http://`, `https://`, `mailto:`)은 **`연결할까요?`** 팝업 알림에서 주소를 확인한 뒤 **`[연결]`** 을 누를 때만 Windows 기본 웹 브라우저로 열리며, **`[취소]`** 를 누르면 열지 않습니다.
- **듀얼 열람 모드**:
  - **메모장 모드**: 페이지 경계 없이 연속 출력되며, 확대 시 고정된 문장 너비 안에서 글꼴이 커지고 **한 줄당 글자 수가 줄어듭니다**. 상단 **`[읽기 좋은 폭]`** 버튼(레이아웃 모드에서는 숨김)을 해제하면 창의 좌우 폭 전체에 맞춰 내용이 넓게 나열됩니다.
  - **레이아웃 모드 (기본 A4 + 프리셋·커스텀 용지)**: 기본 **A4(`210 × 297 mm`)** 외에 **A3, A5, B5(JIS), US Letter, US Legal, Executive** 프리셋과 **사용자 지정 가로 × 세로(`80–600 mm`)**, 가로/세로 방향 전환(`⇄`), **상·하·좌·우 4면 개별 여백(`0–80 mm`)**을 옵션에서 조정할 수 있습니다. 상단 툴바의 **`용지`** 배율 옆에 독립적인 **`글꼴`** 배율(`50%–200%`) 컨트롤을 제공하며, **실제 인쇄 및 PDF 출력에도 글꼴 배율이 1:1 동일하게 반영**됩니다. 제목 고립 방지, 표 `thead` 복제 분할, 코드 블록 분할, `<!-- pagebreak -->`, 로컬 상대경로 이미지를 지원합니다.
- **6종 공유 타이포그래피 테마**: 메모장 모드와 레이아웃 모드가 동일한 글꼴, 크기, 문단 너비, 문장 너비, 줄간격을 공유하며, *그래파이트 다크* 테마는 인쇄 시 자동으로 백색 용지로 전환됩니다.
- **완전 오프라인 TeX 수식 조판 (KaTeX v0.19.5 내장)**: 단일 실행 파일에 KaTeX JS/CSS 및 `.woff2` 수학 폰트 20종을 내장하여 인라인(`$...$`), 디스플레이(`$$...$$`), 정렬 수식(`\begin{aligned}`), 행렬, ```` ```math ```` 펜스 블록을 인터넷 없이 고품질로 렌더링하고 1:1 인쇄에 반영합니다. `trust: false` 및 `ammonia` 정제로 수식 내 XSS를 차단하며, 옵션(`Ctrl + ,`)에서 켜고 끌 수 있습니다.
- **읽기 전용 우선 & 안전한 편집**: 항상 읽기 전용으로 열리며 **`[편집 모드]`** 클릭 시 **`[저장]`** 과 **`[편집]`** 버튼이 나타납니다. 자동 저장은 절대 수행하지 않으며, 미저장 확인 가드로 오클릭 및 종료 시 원본 파일을 100% 보존합니다.
- **옵션 메뉴 (`Ctrl + ,`) & 언어 설정**:
  - **언어**: 기본값 **Windows 언어 자동 감지** (`GetUserDefaultUILanguage`), **한국어**, **English** 실시간 전환 지원
  - **용지 레이아웃 및 인쇄**: 용지 크기 프리셋(A4 기본), 사용자 지정 가로 × 세로(`mm`), 방향 전환(`⇄`), 상·하·좌·우 4면 여백(`mm`, 테마 기본/사용자 지정), 페이지 번호 표시, 다크 테마 백색 인쇄 변환, 메모장 `pagebreak` 구분선 표시
  - **기타 설정**: 기본 열람 모드, 기본 테마, 기본 배율(`40%~300%`), 시작 시 목차 열기, `Shift` 없는 `Ctrl+±/휠` 허용, 미저장 확인 가드, 외부 변경 자동 감지, 탭 들여쓰기 크기(2/4), 편집기 자동 줄바꿈
- **장문 열람 유틸리티**: `Ctrl+F` 문서 내 검색, `Ctrl+Shift+O` 접이식 목차(`TOC`), `F5` 외부 변경 새로고침

### 주요 단축키

| 단축키 | 동작 |
| :--- | :--- |
| `Ctrl + ,` | 옵션 메뉴 열기 / 닫기 |
| `Ctrl + O` / `Ctrl + N` / `Ctrl + W` | 파일 열기 / 새 탭 / 탭 닫기 |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | 열린 탭 전환 |
| `Alt + ←` / `Alt + →` (또는 `<<` / `>>`) | 같은 폴더 `.md` 파일 자연순(`1→2→…→9→10`) 이전/다음 이동 |
| `Ctrl + Shift + (+ / - / 0 / 마우스 휠)` | 모드별 배율 조절 (`40%–300%`, `100%` 초기화) |
| `Ctrl + (+ / - / 0 / 마우스 휠)` | 동일 배율 조절 (옵션에서 끄기 가능) |
| `Ctrl + F` | 문서 내 검색 (`Enter` / `Shift+Enter` / `Esc`) |
| `Ctrl + Shift + O` | 목차(Outline) 패널 토글 |
| `Ctrl + S` | 명시적 저장 (편집 모드에서 읽기 전용 복귀) |
| `Ctrl + P` | Windows 네이티브 인쇄 (선택한 용지·여백 그대로 출력) |
| `F5` / `F11` | 파일 새로고침 / 전체화면 전환 (`Esc`로 전체화면 해제 가능) |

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

**Graphite** is a lightweight **Modernist Markdown Viewer & Print Studio** (`.md`, `.markdown`) for Windows, built with Rust (`tao`, `wry`/WebView2, `pulldown-cmark`, `ammonia`, and `rfd`).

### Downloads (`v1.0.5`)

| Edition | File | Description |
| :--- | :--- | :--- |
| **Windows Installer (Setup)** | [Graphite_Setup_v1.0.5.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.5/Graphite_Setup_v1.0.5.exe) | Per-user installer with Start Menu & Desktop shortcuts, `.md` "Open with" registration, and uninstaller (no admin required) |
| **Portable Edition** | [Graphite_v1.0.5.exe](https://github.com/hwangsy0012/Graphite/releases/download/v1.0.5/Graphite_v1.0.5.exe) | Zero-install single executable; stores settings beside the exe in `graphite.settings.json` |

### System Requirements (Windows Compatibility)

| OS Version | Status | Notes |
| :--- | :--- | :--- |
| **Windows 11 (64-bit)** | **Recommended** | Microsoft Edge WebView2 Runtime is pre-installed; runs out of the box |
| **Windows 10 (64-bit, 1803+ / recommended 20H2·22H2)** | **Minimum Supported** | Requires Edge WebView2 Runtime (already present on most up-to-date Windows 10 PCs) |
| **Windows 7 / 8 / 8.1 & 32-bit (x86)** | Unsupported | Dropped by Rust 1.100 MSVC and Evergreen WebView2 Runtime |

> **Technical Basis (Inferred from Built Binaries)**
> - **Binary format**: `PE32+` `x86_64` 64-bit executable (`OS/Subsystem 6.0`).
> - **Imported APIs**: Standard Rust `1.100.0` `x86_64-pc-windows-msvc` imports include Windows 10-era APIs such as `bcryptprimitives.dll!ProcessPrng`, `api-ms-win-core-synch-l1-2-0.dll!WaitOnAddress`, and `kernel32.dll!GetUserDefaultUILanguage`.
> - **WebView engine**: `wry 0.58.3` relies on the **Microsoft Edge WebView2 Evergreen Runtime**, which officially requires **Windows 10 or later** (Win7/8/8.1 support has ended).
> - **Prerequisites**: On older Windows 10 installs without WebView2, install the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). If `VCRUNTIME140.dll` is missing, install the [Microsoft Visual C++ 2015–2022 Redistributable (x64)](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist).

### Key Features

- **Multi-Tab Windows Interface**: Open files via dialog, drag-and-drop, or CLI arguments, with duplicate prevention, `Ctrl+Tab` cycling, and instant reflow on window resize or `F11` fullscreen.
- **Natural-Order Folder Traversal (`<<` / `>>` · `Alt+←/→`)**: Browse sibling `.md` files inside the current folder sorted numerically in ascending natural order (`1 → 2 → … → 9 → 10 → … → 99 → 100`).
- **Safe Hyperlink Handling**:
  - Local Markdown links (relative, Windows absolute, or `file:///.../*.md`) open inside a **new tab** (or focus the tab if already open; non-Markdown targets are blocked).
  - External web URLs (`http://`, `https://`, `mailto:`) display an **`Open external link?` (`연결할까요?`)** confirmation dialog showing the full URL before launching the default Windows browser on **Open (`연결`)**, or aborting cleanly on **Cancel (`취소`)**.
- **Dual Viewing Modes**:
  - **Notepad Mode**: Continuous rendered Markdown flow inside a fixed reading measure so zooming increases font size and strictly decreases characters per line. Toggle **`[Reading Width]`** in the toolbar (hidden in Layout Mode) to switch between comfortable reading measure and full window width.
  - **Layout Mode (A4 Default + Presets & Custom Paper)**: Paginates using **A4 (`210 × 297 mm`)** by default, plus **A3, A5, B5 (JIS), US Letter, US Legal, Executive**, custom **Width × Height (`80–600 mm`)**, quick orientation swap (`⇄`), and individual **Top / Bottom / Left / Right margins (`0–80 mm`)**. Includes an independent **`Font` scale (`50%–200%`)** control right beside **`Paper` zoom** that re-paginates live and applies **1:1 on printed/PDF output**. Includes orphan-heading protection, `thead`-cloning table splits, code-block line splits, explicit `<!-- pagebreak -->` directives, and local relative image rendering.
- **6 Shared Typography Themes**: Both modes share identical font family, size, paragraph width, sentence measure, line height, and letter spacing. *Graphite Dark* automatically converts to crisp white paper when printing (configurable in Options).
- **Offline TeX Math Rendering (Bundled KaTeX v0.19.5)**: Embeds KaTeX JS/CSS and 20 `.woff2` math fonts directly inside the executable for zero-network inline (`$...$`), display (`$$...$$`), `\begin{aligned}`, matrix, and fenced ```` ```math ```` rendering with accurate pagination and print output. Hardened with `trust: false` + `ammonia` sanitization, and toggleable in Options (`Ctrl + ,`).
- **Read-Only First & Explicit Save Safety**: Files always open Read-Only. Click **`[Edit Mode]`** to reveal physically separated **`[Save]`** and **`[Edit]`** buttons. Auto-save is permanently disabled, and confirmation guards protect unsaved edits while keeping original files intact byte-for-byte on unsaved close.
- **Options Menu (`Ctrl + ,`) & Auto-Detected Language**:
  - **Language**: Defaults to **Windows display language** (`GetUserDefaultUILanguage`), with live switching between **Korean** and **English**.
  - **Page Layout & Printing**: Paper size presets (A4 default), custom width × height (`mm`), orientation swap (`⇄`), 4-side margins (`mm`, theme default or custom), show page numbers, force white paper on print, and show Notepad pagebreak dividers.
  - **General Preferences**: Default view mode, default theme, default zoom (`40%–300%`), open outline on startup, allow `Ctrl` zoom without `Shift`, confirm before discarding unsaved edits, external file modification watcher, editor tab size (2/4 spaces), and editor word wrap.
- **Long-Document Utilities**: `Ctrl+F` floating document search, `Ctrl+Shift+O` collapsible outline (`TOC`), and `F5` reload with external modification detection banner.

### Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + ,` | Toggle Options menu |
| `Ctrl + O` / `Ctrl + N` / `Ctrl + W` | Open file(s) / New tab / Close tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Cycle open tabs |
| `Alt + ←` / `Alt + →` (or `<<` / `>>`) | Previous / next `.md` file in same folder (natural numeric order) |
| `Ctrl + Shift + (+ / - / 0 / Wheel)` | Mode-aware zoom (`40%–300%`, reset `100%`) |
| `Ctrl + (+ / - / 0 / Wheel)` | Same mode-aware zoom (toggleable in Options) |
| `Ctrl + F` | Find in document (`Enter` / `Shift+Enter` / `Esc`) |
| `Ctrl + Shift + O` | Toggle collapsible outline (`TOC`) |
| `Ctrl + S` | Explicit save (returns to Read-Only) |
| `Ctrl + P` | Native Windows Print (uses selected paper size & margins) |
| `F5` / `F11` | Reload from disk / Toggle fullscreen (`Esc` also exits fullscreen) |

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

- [CHANGELOG.md](CHANGELOG.md) — Version history (`v0.1.0` → `v1.0.5`)
- [WORK_GUIDELINES.md](WORK_GUIDELINES.md) — Architecture invariants & engineering rules
- [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) — Detailed technical design
- [samples/](samples/) — Guide, pagination stress test, XSS security test, TeX math showcase, and local SVG diagram
- Third-party notice: bundles [KaTeX v0.19.5](https://github.com/KaTeX/KaTeX) (MIT License, see [assets/vendor/katex/LICENSE](assets/vendor/katex/LICENSE))
