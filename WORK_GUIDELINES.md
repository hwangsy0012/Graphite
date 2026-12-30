# 작업 지침서 (WORK GUIDELINES) — Graphite (Windows 11 Rust MD Viewer & Print Studio)

본 문서는 **Graphite** (`992_MD_file_viewer`, 실행 파일 `graphite.exe`) 프로젝트의 모든 설계, 코딩, 빌드, 테스트 및 유지보수 과정에서 개발자와 에이전트가 반드시 준수해야 하는 **작업 표준 및 불변 규칙(Invariants)**을 정의합니다.

---

## 1. 프로젝트 내 격리 Rust 가상환경(`.rust-env`) 운영 지침

본 프로젝트는 호스트 OS의 전역 Cargo/Rustup 경로(`%USERPROFILE%\.cargo`, `%USERPROFILE%\.rustup`)를 오염시키지 않도록 **프로젝트 폴더 내부에 격리된 Rust 가상환경(`.rust-env/`)**을 사용합니다.

### 1.1 가상환경 디렉터리 구조
- `.rust-env/cargo/` : 프로젝트 전용 `CARGO_HOME` (크레이트 레지스트리 캐시, 로컬 바이너리 `bin/`)
- `.rust-env/rustup/` : 프로젝트 전용 `RUSTUP_HOME` (`stable-x86_64-pc-windows-msvc` 툴체인)
- `.rust-env/target/` : 프로젝트 전용 `CARGO_TARGET_DIR` (컴파일 아티팩트)
- `.rust-env/Scripts/` : 가상환경 초기화(`setup-rust-env.ps1`) 및 활성화(`Activate.ps1`, `activate.cmd`) 스크립트
- `activate-rust.ps1` : 대화형 PowerShell 세션 활성화 엔트리포인트
- `cargo-local.ps1` : 비대화형/단발성 명령 실행용 Cargo 래퍼 스크립트

### 1.2 필수 빌드·실행 규칙
1. **전역 `cargo` 직접 호출 금지**:
   - 대화형 터미널 작업 시 반드시 먼저 가상환경을 활성화합니다:
     ```powershell
     . .\activate-rust.ps1
     cargo check
     ```
   - 에이전트 도구 호출 또는 자동화 스크립트 등 새 PowerShell 프로세스마다 실행되는 환경에서는 반드시 `cargo-local.ps1` 래퍼를 사용합니다:
     ```powershell
     powershell -ExecutionPolicy Bypass -File .\cargo-local.ps1 check
     powershell -ExecutionPolicy Bypass -File .\cargo-local.ps1 test
     powershell -ExecutionPolicy Bypass -File .\cargo-local.ps1 clippy -- -D warnings
     powershell -ExecutionPolicy Bypass -File .\cargo-local.ps1 run
     ```
2. **외부 런타임 의존성 추가 금지**:
   - Node.js, npm, Python 등 별도 외부 런타임 의존성을 요구하지 않고, 오직 프로젝트 내 `.rust-env`의 `cargo`만으로 단일 Windows 11 실행 파일(`graphite.exe`)이 빌드되어야 합니다.
3. **가상환경 재구축**:
   - 다른 PC로 프로젝트를 이동했거나 툴체인 재설정이 필요한 경우 `.\.rust-env\Scripts\setup-rust-env.ps1 -Force` (독립 설치 시 `-Standalone` 추가)를 실행합니다.

---

## 2. 플랫폼 및 아키텍처 지침 (Windows 11 + Rust)

1. **타겟 플랫폼**: Windows 11 (`x86_64-pc-windows-msvc`), Windows 11 기본 내장 Microsoft Edge WebView2 런타임 활용 (`tao` + `wry` 순수 Rust 크레이트 기반).
2. **콘솔 창 숨김 및 브랜드 아이콘 적용 규칙**:
   - 디버그 빌드(`cargo run`)에서는 로그 확인을 위해 콘솔 출력을 허용하되, 릴리스 빌드(`--release`)에서는 불필요한 검은색 콘솔 창이 뜨지 않도록 `src/main.rs` 상단에 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`를 반드시 선언합니다.
   - Windows 11 작업 표시줄·탐색기·타이틀바 아이콘이 일관되게 표시되도록 `assets/icons/graphite.ico`(빌드 타임 `build.rs` Win32 리소스 임베딩) 및 `assets/icons/graphite-256.png`(`tao::window::Icon` 런타임 창 아이콘)를 함께 연결합니다.
3. **역할 분리 (Rust Backend vs Embedded UI Layer)**:
   - **Rust 코어 계층**이 단일 진실 공급원(Single Source of Truth, SSoT) 역할을 수행합니다:
     - 탭 생명주기, 미저장 변경(`is_dirty`) 상태 및 파일 수정 시각(`mtime`) 추적 (`TabManager`)
     - 디스크 파일 읽기/쓰기, 외부 변경 감지 및 로컬 상대 경로 이미지 리졸빙 (`FileService` + `graphite-asset://` 커스텀 프로토콜)
     - Markdown → HTML 변환, 헤딩 목차(TOC) 트리 추출, `<!-- pagebreak -->` 토큰 변환 및 보안 정제 (`MarkdownRenderer`, `pulldown-cmark` 기반)
     - 공유 테마 프리셋 정의 및 CSS 변수 직렬화 (`ThemeRegistry`)
     - 네이티브 파일 열기/저장 대화상자 (`rfd`), 창 닫기 인터셉트 및 네이티브 인쇄 호출
   - **내장 뷰 레이어(Embedded HTML/CSS/JS, `include_str!` 컴파일 타임 번들링)**는 순수 렌더링·A4 페이지 높이 측정·문서 내 검색 하이라이트·입력 이벤트 전달만 담당하며, 임의로 디스크 상태를 변경하지 않습니다.

---

## 3. 핵심 기능 불변 규칙 (Feature Invariants)

구현 및 리팩터링 시 아래 **7가지 핵심 동작 규칙**을 절대 위반해서는 안 됩니다.

### 규칙 1: 창 화면 · 파일별 탭 · 반응형 재정렬
- 열린 각 `.md` 파일은 독립된 탭으로 관리되며, 탭마다 고유한 파일 경로, 디스크 스냅샷(`disk_content`), 작업 버퍼(`draft_content`), 최종 수정 시각(`last_mtime`), 편집 모드 여부, 스크롤 비율, 배율 상태를 유지합니다.
- 이미 열려 있는 동일 경로의 파일을 다시 열면 중복 탭을 생성하지 않고 기존 탭으로 포커스를 전환합니다.
- 창 크기 조절(Resize), 화면 분할(Windows 11 Snap), 최대화, 전체화면(`F11`) 전환, 목차 사이드 패널 개폐 시 콘텐츠가 깨짐 없이 즉시 재정렬되어야 합니다.

### 규칙 2: 두 가지 열람 모드 및 정밀 A4 페이지 경계·로컬 이미지 처리
- **메모장 모드 (Notepad Mode)**:
  - 페이지 경계선 없이 메모장처럼 위에서 아래로 글이 연속 나열됩니다.
  - Raw Markdown 텍스트가 아니라 **Markdown 태그(제목, 목록, 표, 굵게, 인용구, 코드블록, 이미지 등)가 렌더링된 상태**로 화면에 표시되며, 창 너비 변화에 맞춰 줄바꿈이 유동적으로 재정렬(Reflow)됩니다.
- **프린터 인쇄 레이아웃 모드 (A4 Layout Mode)**:
  - **A4 용지 규격(가로 210mm × 세로 297mm)**의 물리적 비율과 여백을 정확히 산정하여 페이지 단위로 분할(Pagination)된 종이 시트를 화면에 표시하며, 실제 Windows 프린터 출력과 1:1로 일치해야 합니다.
  - **지능형 페이지 경계 보호**:
    1. 제목(`h1`~`h4`)이 페이지 맨 아랫줄에 홀로 남지 않도록 다음 문단 블록과 함께 다음 페이지로 넘깁니다(`keep-with-next` / `break-after: avoid`).
    2. 대형 표(`table`)가 페이지를 넘어갈 때 행(`tr`) 중간이 잘리지 않도록 분할하고 `<thead>` 머리글을 유지합니다.
    3. Markdown 원문 내 **`<!-- pagebreak -->`** (또는 `<!-- page-break -->`, `<div class="page-break"></div>`) 주석이 있으면 A4 레이아웃 모드와 실제 인쇄에서 즉시 다음 A4 용지로 강제 개페이지합니다(메모장 모드에서는 은은한 구분선 또는 비표시 처리).
- **로컬 상대 경로 이미지 지원**:
  - 열린 `.md` 파일의 부모 폴더를 기준으로 상대 경로 이미지(`./img/chart.png`, `../diagram.svg` 등)를 안전하게 해석하여 화면과 A4 인쇄 모두에서 깨짐 없이 표시하고, 이미지 크기가 A4 본문 가용 영역을 넘지 않도록 자동 맞춤(`max-width: 100%`, 안전 최대 높이 제한) 처리합니다.

### 규칙 3: 모드 간 동일 테마 완벽 공유
- 메모장 모드와 레이아웃 모드는 **동일한 테마 객체(`ThemePreset`)와 CSS 타이포그래피 토큰**을 공유해야 합니다.
- 모든 테마는 최소 다음 속성을 일관되게 제어해야 합니다:
  1. **글꼴 종류** (`font_family`, `code_font_family`)
  2. **글꼴 크기** (`base_font_size_pt`)
  3. **문단 너비** (`paragraph_width` / 좌우 본문 영역 폭·여백 및 문단 간격)
  4. **문장 너비** (`sentence_width` / 한 줄 최대 호흡 `ch`·줄 간격 `line_height`·자간)
- 테마 변경 시 현재 모드가 무엇이든 즉시 동일하게 반영되며, 화면 열람용 다크 테마를 선택하더라도 실제 프린터 인쇄 시에는 잉크 낭비가 없도록 깨끗한 백색 용지 배색으로 자동 전환해 동일한 타이포그래피를 유지합니다.

### 규칙 4: 엄격한 읽기 전용 / 편집 모드 상태 전이 · 미저장 종료 규칙 · 오클릭 손실 방지 가드
- **기본 상태는 항상 읽기 전용(`ReadOnly`)**입니다.
  - 읽기 전용 상태에서는 문서 본문 수정이 불가능하며, 툴바에는 **`[편집 모드]`** 버튼이 표시됩니다 (`[저장]`, `[편집]` 버튼 비표시).
- **`[편집 모드]` 버튼 클릭 시 편집 상태(`Editing`)로 전환**됩니다.
  - 툴바에 **`[저장]`**(강조 버튼)과 **`[편집]`**(보조 아웃라인 버튼) 두 버튼이 오클릭 방지를 위해 충분한 시각·물리적 간격을 두고 표시되며, 변경 발생 시 탭 제목에 미저장 표시(`●`)가 나타납니다.
  - 두 버튼 중 하나를 통한 읽기 전용 복귀 규칙:
    - **`[저장]` 클릭**: 편집된 내용을 실제 디스크 파일에 기록(`disk_content = draft_content`, `is_dirty = false`)한 뒤 즉시 읽기 전용 모드(`ReadOnly`)로 복귀합니다.
    - **`[편집]` 클릭**:
      - 수정된 글자가 없을 때(`!is_dirty`): 확인 창 없이 즉시 디스크 미기록 상태로 읽기 전용 모드(`ReadOnly`)로 복귀합니다.
      - 수정된 글자가 있을 때(`is_dirty`): 오클릭으로 인한 작업 증발을 막기 위해 *"저장하지 않은 변경 사항이 있습니다. 변경 사항을 버리고 읽기 전용 모드로 돌아갈까요?"* 확인 대화상자를 표시하고, 확인 시 `draft_content`를 원본(`disk_content`)으로 되돌린 뒤 읽기 전용 모드로 복귀합니다.
- **자동 저장(Auto-Save) 절대 금지 및 종료 가드**:
  - **저장 버튼을 누르지 않고 탭을 닫거나 프로그램을 종료할 경우, 디스크의 원본 `.md` 파일에 변경 사항이 절대 반영되어서는 안 됩니다.**
  - 단, 편집 중 미저장 변경분(`is_dirty`)이 있는 상태에서 탭 닫기(`×` / `Ctrl+W`) 또는 창 닫기(`CloseRequested`)를 누르면 실수 방지를 위해 *"저장하지 않은 변경 사항이 있습니다. 저장하지 않고 닫으시겠습니까?"* 확인을 거치며, `[저장하지 않고 닫기]` 선택 시 디스크 원본을 일절 건드리지 않고 즉시 종료합니다.

### 규칙 5: 모드별 차별화된 배율(Zoom) 동작 및 Windows 표준 단축키 호환
- **입력 단축키 이중 지원 (공식 단축키 + Windows 근육 기억 호환)**:
  - **공식 요구 단축키**: `Ctrl + Shift + (+ / = / NumpadAdd)`, `Ctrl + Shift + (- / _ / NumpadSubtract)`, `Ctrl + Shift + 0`(100% 복원), `Ctrl + Shift + 마우스 휠 위/아래`
  - **Windows 표준 호환 단축키**: `Shift` 없는 `Ctrl + (+ / = / NumpadAdd)`, `Ctrl + (- / NumpadSubtract)`, `Ctrl + 0`, `Ctrl + 마우스 휠 위/아래` 역시 동일하게 연결
- WebView2의 기본 브라우저 UI 전체 줌(툴바·탭 바까지 찌그러지는 현상)은 원천 비활성화하고, **MD 문서 출력 영역에만** 아래 모드별 규칙을 적용합니다:
  - **레이아웃 모드(A4)에서의 배율 변경**:
    - 한 줄에 들어가는 글자 수나 페이지 분할 위치는 `100%` 기준 그대로 고정된 상태로, **A4 종이 시트 자체가 화면에서 커지거나 작아지는 시각적 스케일 효과**로 동작합니다.
  - **메모장 모드에서의 배율 변경**:
    - 컨테이너(창) 가로 폭은 고정된 상태에서 **글꼴 크기(및 비례 타이포그래피 요소)가 커지거나 작아져, 확대할수록 한 줄에 오는 글씨 수가 줄어들고 줄바꿈이 다시 일어나는 리플로우 효과**로 동작합니다.

### 규칙 6: 실전 장문 열람 유틸리티 3종 (`Ctrl + F` 검색 · 목차 이동 · `F5` 새로고침)
1. **문서 내 텍스트 검색 (`Ctrl + F`)**:
   - `Ctrl + F` 입력 시 문서 상단 플로팅 검색 바를 열고, 검색어 일치 항목 하이라이트·매치 카운터(`현재 / 전체`)·이전/다음 이동(`Shift + Enter` / `Enter`)·닫기(`Esc`)를 메모장 모드와 A4 레이아웃 모드 모두에서 지원합니다.
2. **헤더 기반 목차(Outline / TOC) 빠른 이동 (`Ctrl + Shift + O` 또는 툴바 `[목차]` 버튼)**:
   - 문서 내 `#` ~ `####` 헤딩 계층을 자동 추출하여 접이식 목차 패널을 제공하고, 항목 클릭 시 현재 열람 모드(메모장 또는 해당 A4 페이지 위치)로 즉시 스크롤 이동합니다(인쇄 시 자동 비표시).
3. **외부 변경 새로고침 (`F5`) 및 파일 변경 감지**:
   - `F5`(또는 툴바 `[새로고침]`) 입력 시 디스크에서 최신 `.md` 파일을 다시 읽어 스크롤 비율을 유지한 채 재렌더링합니다.
   - 외부 프로그램(AI 에이전트, 코드 에디터 등)이 열린 파일을 수정한 경우 파일 수정 시각(`mtime`) 변화를 감지하여 비간섭 새로고침 안내 배너를 표시합니다 (`is_dirty` 편집 중일 때는 덮어쓰기 확인 후 갱신).

### 규칙 7: 보안 및 안정성 (XSS / 경로 탈출 방지 및 예외 처리)
- 악성 스크립트가 포함된 `.md` 파일을 열더라도 임의 JS가 실행되지 않도록 원시 `<script>`, 인라인 `on*=` 이벤트 핸들러, `javascript:` URL 등을 안전하게 정제(Sanitize)합니다 (`<!-- pagebreak -->`는 파서 전처리 단계에서 안전한 전용 페이지 분할 마커로 변환).
- 로컬 이미지 커스텀 프로토콜(`graphite-asset://`)은 허용된 이미지 확장자(`png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`, `bmp`, `ico`)와 정규화된 파일 경로만 서빙합니다.
- 잘못된 인코딩, 읽기/쓰기 권한 오류, 외부에서 삭제된 파일 접근 시 패닉(`unwrap()` 금지) 대신 한국어 토스트/대화상자로 안전하게 안내합니다.

---

## 4. 코드 품질 및 검증 지침

1. **코딩 컨벤션**:
   - 프로덕션 경로에서 `unwrap()` / `expect()` 남용을 금지하고 `Result<T, AppError>`로 에러를 전파합니다.
   - 모듈은 단일 책임 원칙에 따라 `error`, `state`, `markdown`, `theme`, `file_io`, `ipc`, `ui`로 명확히 분리합니다.
   - PowerShell 5.1 환경 호환성을 위해 `.ps1` 스크립트는 ASCII(또는 UTF-8 with BOM) 인코딩을 유지하고 `&&` 연산자 대신 `;` 및 `$LASTEXITCODE` 검사를 사용합니다.
2. **단계별 필수 검증 게이트**:
   - 모든 기능 구현 단계 완료 시 아래 3종 검사를 통과해야 합니다:
     1. `.\cargo-local.ps1 fmt --check`
     2. `.\cargo-local.ps1 clippy --all-targets -- -D warnings`
     3. `.\cargo-local.ps1 test`
3. **인쇄 및 실사용 시나리오 검증**:
   - 한글/영문 혼합, 대형 표(Table), 코드블록, 로컬 상대 경로 이미지, `<!-- pagebreak -->`, 다단계 헤더 목차가 포함된 샘플 `.md` 세트를 `samples/` 폴더에 구비하여 메모장 리플로우, A4 페이지 분할, 테마 공유, 이중 배율 단축키, 오클릭 방지 가드 및 미저장 종료 시 원본 무결성(SHA-256)을 검증합니다.
