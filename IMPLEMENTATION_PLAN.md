# 개발 계획서 (IMPLEMENTATION PLAN) — Graphite

## 1. 프로젝트 개요

Windows 11 환경에서 Markdown(`.md`, `.markdown`) 파일을 **가볍고 직관적으로 열람·검수·편집·A4 인쇄**할 수 있는 Rust 기반 모더니즘 데스크톱 애플리케이션 **Graphite**(`graphite.exe`)를 구축합니다.

### 핵심 목표
1. **창 화면 + 파일별 다중 탭 인터페이스** 및 창 크기/전체화면(`F11`)/목차 패널 개폐에 반응하는 실시간 출력 재정렬
2. **메모장 모드**(연속 리플로우 + MD 태그 렌더링)와 **프린터 인쇄 레이아웃 모드**(A4 210mm × 297mm 용지 규격 산정 페이지 분할, 지능형 경계 보호, `<!-- pagebreak -->` 지원, 로컬 상대 경로 이미지 렌더링) 지원
3. 두 모드가 **동일하게 공유하는 다중 타이포그래피 테마**(글꼴 종류, 글꼴 크기, 문단 너비, 문장 너비/줄간격 — 인쇄 친화 5종 + 화면 열람용 다크 테마 1종)
4. **안전한 읽기 전용 기본 동작** 및 명시적 `[편집 모드]` → `[저장]` / `[편집]` 상태 전이 + **미저장 수정분(`is_dirty`) 오클릭 손실 방지 확인 가드** (저장 미클릭 종료 시 디스크 원본 파일 변경 절대 없음)
5. **`Ctrl + Shift + (+, -, 휠)` 공식 단축키 및 `Ctrl + (+, -, 휠)` 표준 단축키 통합 지원** 기반 **모드별 맞춤 배율 제어**(레이아웃 모드: 종이 확대/축소, 메모장 모드: 글꼴 확대 및 줄당 글자 수 감소)
6. 장문 열람 실전 유틸리티 3종 탑재: **`Ctrl + F` 문서 내 검색**, **헤더 기반 목차(Outline) 빠른 이동**, **`F5` 외부 파일 변경 새로고침 및 변경 감지 알림**
7. 프로젝트 폴더 내부에 격리된 **로컬 Rust 가상환경(`.rust-env`)** 기반 순수 Rust 단일 실행 파일 빌드

---

## 2. 기술 스택 및 크레이트 구성

Windows 11에 기본 탑재된 **Microsoft Edge WebView2**와 순수 Rust 창/렌더링 크레이트를 결합하여, Node.js 등 외부 프런트엔드 빌드 도구 없이 **`cargo build` 한 번으로 단일 `graphite.exe`를 생성**하고 실제 A4 프린터 출력과 화면 레이아웃의 1:1 정합성을 달성합니다.

| 영역 | 사용 크레이트 / 기술 | 선정 근거 |
| :--- | :--- | :--- |
| **창 및 이벤트 루프** | `tao` | Windows 11 네이티브 창 제어, 리사이즈 감지, 전체화면(`F11`) 전환, 미저장 종료 인터셉트(`CloseRequested`), 브랜드 창 아이콘 적용 |
| **뷰포트 · 에셋 · 인쇄 엔진** | `wry` (WebView2) | Windows 11 내장 WebView2 활용, 기본 브라우저 줌 차단, 로컬 이미지 서빙용 커스텀 프로토콜(`graphite-asset://`), 드래그 앤 드롭, 네이티브 A4 인쇄(`webview.print()`) |
| **Markdown 파서 & TOC** | `pulldown-cmark` | 순수 Rust 표준 고속 파서 (GFM 표, 체크리스트, 취소선, 코드블록 파싱 및 헤딩 목차 트리 자동 추출) |
| **HTML 보안 정제** | `ammonia` | Markdown 내 악성 `<script>` 및 이벤트 핸들러(XSS) 원천 차단 (정제 전 `<!-- pagebreak -->` 안전 마커 치환) |
| **파일/확인 대화상자** | `rfd` | Windows 11 네이티브 파일 열기(다중 선택)/저장 대화상자 및 미저장 변경분 확인 대화상자 지원 |
| **직렬화 / IPC** | `serde`, `serde_json` | Rust 백엔드 상태(탭, 목차, 테마, 배율, 파일 변경 알림)와 뷰 레이어 간 타입 안전 통신 |
| **실행 파일 아이콘 리소스** | `winresource` (`build-dependencies`) | `build.rs`를 통해 `assets/icons/graphite.ico`를 `graphite.exe` Win32 바이너리 리소스에 직접 임베딩 |

---

## 3. 시스템 아키텍처 및 디렉터리 구조

```mermaid
flowchart LR
    subgraph Win11["Windows 11 OS"]
        FS["로컬 .md 및 상대경로 이미지"]
        Dialog["네이티브 파일/확인 창 (rfd)"]
        Printer["Windows 11 프린터 / PDF (A4)"]
    end

    subgraph RustCore["Rust Core Application (graphite.exe)"]
        Main["tao Window / F11 / CloseGuard"]
        AssetProto["graphite-asset:// 로컬 이미지 로더"]
        IPC["IPC Command & FileWatch Polling"]
        Tabs["TabManager (탭별 원본/임시버퍼/mtime 격리)"]
        MD["MarkdownEngine (pulldown-cmark + TOC + PageBreak)"]
        Themes["ThemeRegistry (공유 타이포그래피 6종)"]
        Files["FileService (읽기 / F5 리로드 / 명시적 저장)"]
    end

    subgraph ViewLayer["Embedded UI Layer (wry WebView2)"]
        TabBar["다중 탭 바 + 모드/테마/목차/편집 툴바"]
        SearchTOC["Ctrl+F 플로팅 검색 바 & 접이식 목차(TOC)"]
        NotepadView["메모장 모드 뷰어 (연속 리플로우)"]
        LayoutView["A4 레이아웃 뷰어 (210x297mm 지능형 페이지 분할)"]
        EditorView["Markdown 편집 버퍼 뷰"]
        ZoomCtrl["이중 단축키 배율 엔진 (Ctrl+Shift & Ctrl +/- / Wheel)"]
    end

    FS <--> Files
    FS --> AssetProto
    Dialog <--> Files
    Files <--> Tabs
    Tabs --> MD
    Themes --> IPC
    MD --> IPC
    Main <--> IPC
    AssetProto --> NotepadView
    AssetProto --> LayoutView
    IPC <--> TabBar
    IPC <--> SearchTOC
    IPC <--> NotepadView
    IPC <--> LayoutView
    IPC <--> EditorView
    ZoomCtrl --> NotepadView
    ZoomCtrl --> LayoutView
    LayoutView --> Printer
```

### 소스 디렉터리 구조 계획
```text
992_MD_file_viewer/
├── .rust-env/                 # [구축 완료] 프로젝트 전용 격리 Rust 가상환경
├── .cargo/config.toml         # [구축 완료] 로컬 빌드 타겟 설정
├── rust-toolchain.toml        # [구축 완료] stable-x86_64-pc-windows-msvc 고정
├── activate-rust.ps1          # [구축 완료] 가상환경 활성화 스크립트
├── cargo-local.ps1            # [구축 완료] 격리 Cargo 실행 래퍼
├── WORK_GUIDELINES.md         # [갱신 완료] 작업 지침서
├── IMPLEMENTATION_PLAN.md     # 본 개발 계획서
├── Cargo.toml                 # 패키지(graphite) 및 크레이트 의존성 정의
├── build.rs                   # Windows 실행 파일(.exe)에 graphite.ico 리소스 임베딩
├── assets/
│   └── icons/                 # [제작 완료] Graphite 모더니즘 대표 아이콘 (PNG, ICO, SVG)
├── tools/
│   └── generate_icons.py      # [제작 완료] 아이콘 마스터 렌더링 스크립트
├── samples/                   # 검증용 한국어/표/로컬이미지/pagebreak/장문 목차 샘플 MD
└── src/
    ├── main.rs                # 엔트리포인트, tao 창/아이콘, wry 커스텀 프로토콜, 종료 가드
    ├── error.rs               # 통합 에러 타입 (AppError)
    ├── state.rs               # AppState, TabState(is_dirty, mtime), ViewMode, EditMode
    ├── file_io.rs             # UTF-8/BOM 로드, F5 새로고침, 명시적 저장, 로컬 이미지 경로 검증
    ├── markdown.rs            # pulldown-cmark 파싱, TOC 추출, <!-- pagebreak --> 변환, XSS 정제
    ├── theme.rs               # 공유 테마 구조체 및 6종 프리셋 정의
    ├── ipc.rs                 # UI <-> Rust 명령어/응답 프로토콜 및 외부 변경 감지 응답
    └── ui/
        ├── mod.rs             # 컴파일 타임 정적 에셋 임베딩 (include_str!)
        ├── index.html         # 탭 바, 조건부 편집 툴바, 플로팅 검색 바, 목차 드로어, 문서 캔버스
        ├── styles.css         # 공유 테마 CSS 변수, 메모장/A4 레이아웃, @media print 규칙
        └── app.js             # A4 지능형 페이지네이션, Ctrl+F 검색기, 이중 단축키 줌, IPC 브리지
```

---

## 4. 핵심 요구사항 및 4대 보완 설계 상세

### 4.1 창 인터페이스 · 다중 탭 · 반응형 재정렬
- **상단 영역 2단 모더니즘 구성**:
  1. **탭 바(Tab Strip)**: 브랜드 로고(`graphite.svg`) + `[파일명.md ●] [×]` 형태의 파일별 탭 목록(미저장 시 오렌지 점 `●` 표시) + `[+ 열기]` + `[새 문서]` 버튼.
  2. **컨트롤 툴바**:
     - 좌측: `[목차 (TOC)]`, `[열기]`, `[새로고침 (F5)]`, `[인쇄 (A4)]`
     - 중앙: 모드 세그먼트 토글 (`[메모장 모드]` | `[레이아웃 모드 (A4)]`), 공유 테마 드롭다운 (`테마: 표준 문서 ▼`), 배율 컨트롤 (`[-] 100% [+]`), `[검색 (Ctrl+F)]`
     - 우측: 편집 상태 제어 영역 (읽기 전용일 때는 **`[편집 모드]`** 단독 표시; 편집 중일 때는 물리적 간격과 색상이 분리된 **`[저장]`** 강조 버튼 + **`[편집]`** 보조 버튼 표시), `[전체화면 (F11)]`
- **외부 변경 감지 배너**:
  - 창 포커스 복귀 및 주기적(2초) 가벼운 메타데이터(`mtime`) 확인을 통해 외부에서 `.md` 파일이 갱신되면 상단에 비간섭 슬림 배너(*"외부에서 파일이 업데이트되었습니다. [새로고침 (F5)]"*)를 표시합니다.
- **반응형 재정렬 (`ResizeObserver` + 창 이벤트)**:
  - 창 크기 변경, `F11` 전체화면 전환, 좌측 목차 드로어 열기/닫기 시 메모장 모드는 본문 줄바꿈을 즉시 재정렬하고, 레이아웃 모드는 가용 작업 영역 중앙에 A4 시트들을 매끄럽게 재배치합니다.

### 4.2 메모장 모드 vs A4 프린터 인쇄 레이아웃 모드 (보완 ③ 반영)

| 구분 | 메모장 모드 (Notepad Mode) | 레이아웃 모드 (A4 Print Layout Mode) |
| :--- | :--- | :--- |
| **화면 형태** | 페이지 구분선이 없는 단일 연속 스크롤 문서 | 모더니즘 워크스페이스 배경 위 **A4 용지(210mm × 297mm)** 시트 단위 분할 표시 |
| **콘텐츠 표현** | Markdown 태그 및 로컬 상대 경로 이미지가 서식으로 렌더링되어 연속 나열 | 동일한 렌더링 결과를 A4 인쇄 가능 영역(`210mm - 좌우 여백`, `297mm - 상하 여백`) 기준으로 정밀 페이지 분할 |
| **`<!-- pagebreak -->`** | 독서 흐름을 끊지 않도록 은은한 점선 배지(또는 숨김)로 표현 | **해당 지점에서 즉시 다음 A4 용지 시트로 강제 페이지 넘김** (인쇄 시 동일 적용) |
| **창 크기 변경 시** | 창 가로 폭에 맞춰 문단 폭과 줄바꿈이 유동적으로 재정렬 | A4 용지 내부의 줄바꿈·페이지 나눔은 고정된 채, 창 내 용지 배치와 뷰포트 정렬만 재조정 |
| **배율 변경 시** | **글꼴 크기가 확대/축소**되어 한 줄에 들어가는 글자 수가 반비례하여 증감 | **A4 종이 시트 자체가 확대/축소**되며 한 줄당 글자 수와 페이지 분할은 불변 |

- **지능형 A4 페이지 분할(Pagination) & 로컬 이미지 보호**:
  1. **제목 고립(Orphan Heading) 방지**: `h1~h4` 제목 블록이 페이지 하단 잔여 높이에만 겨우 들어가고 직후 문단 블록이 다음 페이지로 넘어갈 경우, 제목을 다음 A4 페이지 상단으로 함께 이동시킵니다.
  2. **대형 표·코드블록 안전 분할**: 단일 A4 페이지 높이를 초과하는 큰 `table`은 `thead`를 복제 유지하며 `tr`(행) 단위로 분할하고, 긴 `pre` 코드블록은 줄 단위로 깔끔하게 다음 시트로 이어집니다.
  3. **로컬 상대 경로 이미지(`graphite-asset://`)**:
     - Markdown 파싱 시 상대 경로 이미지(`src="./diagrams/arch.png"` 등)를 현재 탭 파일의 디렉터리 기준 안전 URL(`http://graphite-asset.localhost/<tab_id>/<encoded_rel_path>`)로 매핑하여 WebView2에서 즉시 렌더링합니다.
     - CSS `max-width: 100%` 및 페이지 가용 높이 기준 `max-height` 제약을 부여하여 큰 이미지도 A4 용지 밖으로 잘리지 않고 선명하게 인쇄됩니다.

### 4.3 공유 MD 표시 테마 시스템 (`ThemePreset`)
메모장 모드와 레이아웃 모드가 동일한 타이포그래피 CSS 커스텀 프로퍼티를 100% 공유합니다.

| 테마 프리셋명 | 글꼴 종류 (`font_family`) | 기본 글꼴 크기 | 문단 너비 (메모장 폭 / A4 여백) | 문장 너비 (최대 글자 폭 / 줄간격 / 자간) |
| :--- | :--- | :---: | :--- | :--- |
| **1. 표준 문서 (기본)** | `Malgun Gothic`, `Segoe UI` | `11pt` | 표준 (`86%` / 여백 `20mm`) | 균형 (`72ch` / 줄간격 `1.68` / `0em`) |
| **2. 메모장 와이드** | `Malgun Gothic`, Sans-serif | `10.5pt` | 와이드 (`96%` / 여백 `12mm`) | 넓음 (`제한 없음` / 줄간격 `1.52` / `-0.01em`) |
| **3. 보고서·학술 명조** | `Batang`, `Georgia`, Serif | `11pt` | 정형 (`80%` / 여백 `25mm`) | 정독 (`66ch` / 줄간격 `1.80` / `0.01em`) |
| **4. 집중 독서** | `Malgun Gothic`, `Segoe UI` | `12.5pt` | 좁음 (`70%` / 여백 `28mm`) | 단문 호흡 (`56ch` / 줄간격 `1.90` / `0.015em`) |
| **5. 기술 명세·코딩** | `Cascadia Mono`, `Malgun Gothic` | `10pt` | 넓음 (`92%` / 여백 `15mm`) | 코드 친화 (`88ch` / 줄간격 `1.60` / `0em`) |
| **6. 그래파이트 다크** | `Malgun Gothic`, `Segoe UI` | `11pt` | 표준 (`86%` / 여백 `20mm`) | 균형 (`72ch` / 줄간격 `1.70` / `0.005em`, *인쇄 시 자동 백색 용지 전환*) |

### 4.4 읽기 전용 / 편집 모드 상태 머신 및 오클릭 방지 가드 (보완 ① 반영)

```mermaid
stateDiagram-v2
    [*] --> ReadOnly : 파일 열기 / 새 탭
    state "읽기 전용 모드 (ReadOnly)" as ReadOnly {
        [*] --> LockedView
        LockedView : 본문 수정 잠금 (MD 태그 렌더링)
        LockedView : 툴바 = [편집 모드]
    }

    state "편집 모드 (Editing)" as Editing {
        Clean : 미수정 상태 (is_dirty == false)
        Dirty : 수정됨 상태 (is_dirty == true, 탭 ● 표시)
        [*] --> Clean
        Clean --> Dirty : 텍스트 입력/수정 (메모리 버퍼만 변경, 자동 저장 없음)
        Dirty --> Clean : 원본과 동일하게 되돌림
    }

    state "변경 파기 확인 가드" as ConfirmDiscard

    ReadOnly --> Editing : [편집 모드] 클릭
    Editing --> ReadOnly : [저장] 클릭 (디스크에 파일 저장 후 복귀)
    Clean --> ReadOnly : [편집] 클릭 (수정분 없으므로 즉시 복귀)
    Dirty --> ConfirmDiscard : [편집] 클릭 (오클릭 보호 확인 창)
    ConfirmDiscard --> ReadOnly : [버리고 돌아가기] (원본 복원 후 복귀, 디스크 미변경)
    ConfirmDiscard --> Dirty : [계속 편집]
    Dirty --> [*] : 탭/창 닫기 후 [저장 안 함] 확인 (디스크 원본 100% 보존)
    Clean --> [*] : 탭/창 닫기 (즉시 종료, 디스크 원본 보존)
    ReadOnly --> [*] : 탭/창 닫기
```

- **원본 보호와 작업 손실 방지의 조화**:
  - 디스크 쓰기(`std::fs::write`)는 오직 **`[저장]` 버튼 클릭**(또는 편집 모드 중 `Ctrl + S`) 시에만 실행됩니다.
  - 수정 사항(`is_dirty`)이 있는 상태에서 실수로 `[저장]` 옆의 `[편집]` 버튼이나 창 닫기(`×`)를 클릭하더라도 확인 대화상자가 실수를 막아주며, 사용자가 저장하지 않고 닫기를 확정하면 디스크 원본 파일은 바이트 단위로 100% 그대로 보존됩니다.

### 4.5 이중 단축키 배율(Zoom) 컨트롤 (보완 ② 반영)
- **단축키 매핑 (`40% ~ 300%`, `10%` 단위, 기본 `100%`)**:
  - **확대**: `Ctrl + Shift + (+ / = / NumpadAdd)` **및** `Ctrl + (+ / = / NumpadAdd)`, `Ctrl + Shift + 마우스 휠 Up` **및** `Ctrl + 마우스 휠 Up`
  - **축소**: `Ctrl + Shift + (- / _ / NumpadSubtract)` **및** `Ctrl + (- / NumpadSubtract)`, `Ctrl + Shift + 마우스 휠 Down` **및** `Ctrl + 마우스 휠 Down`
  - **초기화 (`100%`)**: `Ctrl + Shift + 0` **및** `Ctrl + 0` (또는 툴바 배율 수치 클릭)
- **모드별 차별화 스케일링**:
  - WebView2 자체 줌 핫키(`with_zoom_hotkeys_enabled(false)`)를 비활성화하여 상단 탭 바·툴바·검색창·목차 UI 크기는 항상 선명하게 고정합니다.
  - **메모장 모드**: `--effective-font-size: calc(var(--theme-font-size) * var(--zoom-factor))` 적용 → 확대 시 글꼴이 커지고 한 줄에 들어오는 글자 수가 줄어들며 자동 리플로우됩니다.
  - **레이아웃 모드(A4)**: A4 용지(`210mm × 297mm`) 내부 타이포그래피와 줄바꿈·페이지 분할은 `100%` 기준으로 고정한 채 시트 스케일(`--sheet-scale: var(--zoom-factor)`)만 비례 확대/축소되어 **종이 자체가 커지고 작아지는 효과**를 냅니다 (실제 인쇄 시에는 항상 정배율 `100%` A4로 출력).

### 4.6 장문 열람 유틸리티 3종 상세 설계 (보완 ④ 반영)
1. **`Ctrl + F` 문서 내 텍스트 검색**:
   - 플로팅 검색 바에서 입력 즉시 현재 렌더링된 문서(메모장 본문 또는 분할된 모든 A4 시트 내부 텍스트 노드)에서 일치 구간을 `<mark class="search-hit">`로 하이라이트하고 현재 포커스 항목(`.active-hit`)으로 부드럽게 스크롤합니다.
   - `Enter`(다음), `Shift + Enter`(이전), `Esc`(검색 닫기 및 하이라이트 해제)를 지원하며 인쇄 시 검색 하이라이트와 검색 바는 자동 숨김 처리됩니다.
2. **헤더 기반 목차(Outline / TOC) 빠른 이동**:
   - `pulldown-cmark` 이벤트 스트림에서 `Heading(H1~H4)` 텍스트와 고유 앵커 ID(`toc-sec-0`, `toc-sec-1`, ...)를 추출하여 HTML과 함께 직렬화합니다.
   - 툴바 `[목차]` 버튼(`Ctrl + Shift + O`) 클릭 시 좌측에 슬림한 모더니즘 목차 드로어가 열리며, 항목 클릭 시 메모장 모드 위치 또는 해당 헤더가 속한 A4 시트 페이지로 즉시 점프합니다.
3. **`F5` 외부 변경 새로고침 & 자동 감지**:
   - `F5` 키 입력 시 현재 활성 탭의 디스크 파일을 다시 읽어 최신 HTML과 목차를 갱신하고 기존 스크롤 비율(`scroll_ratio`)을 복원합니다.
   - 백그라운드(AI 에이전트 등)에서 파일이 수정되어 디스크 `mtime`이 갱신된 경우, 읽기 전용 모드에서는 상단 알림 배너로 즉시 새로고침을 제안하고, 편집 중(`is_dirty`)일 때는 실수로 편집본을 덮어쓰지 않도록 확인 후 리로드합니다.

---

## 5. 단계별 구현 로드맵

### Phase 1: 코어 도메인 · 리소스 아이콘 · 의존성 구성
- `Cargo.toml` 의존성(`tao`, `wry`, `pulldown-cmark`, `ammonia`, `rfd`, `serde`, `serde_json`, `winresource`) 설정 및 `build.rs`로 `graphite.ico` 실행 파일 리소스 연결
- `error.rs`, `theme.rs`(6종 공유 테마), `markdown.rs`(GFM 파서 + TOC 추출 + `<!-- pagebreak -->` 처리 + XSS 정제), `state.rs`(다중 탭, `is_dirty`, `mtime`, 상태 머신), `file_io.rs` 구현 및 단위 테스트 작성

### Phase 2: 창 프레임워크 · 다중 탭 · 로컬 이미지 프로토콜 · 편집 안전 가드 구축
- `tao` + `wry` 메인 창(`Graphite` 타이틀 및 창 아이콘), `graphite-asset://` 로컬 상대 경로 이미지 서빙 프로토콜, 드래그 앤 드롭, CLI 인자 열기, `F11` 전체화면 구현
- 파일별 탭 바 및 `[편집 모드]` ↔ `[저장]` / `[편집]` 전환 UI + 미저장 변경분(`is_dirty`) 오클릭/창 닫기 확인 가드 연동
- 미저장 종료 시 디스크 원본 불변성 통합 테스트 작성

### Phase 3: 메모장 모드 & A4 지능형 레이아웃 렌더러 및 공유 테마 연동
- 6종 공유 테마 CSS 변수 파이프라인 연결 (글꼴 종류/크기, 문단 너비, 문장 너비, 인쇄 시 백색 용지 자동 보정)
- 메모장 모드 연속 리플로우 뷰어 구현
- A4(`210mm × 297mm`) 지능형 페이지 분할 엔진(제목 고립 방지, 대형 표/코드블록 분할, `<!-- pagebreak -->` 강제 개페이지, 이미지 크기 자동 맞춤) 및 반응형 시트 재배치 구현

### Phase 4: 이중 단축키 배율(Zoom) · 열람 유틸리티 3종 · A4 프린터 출력
- `Ctrl + Shift + (+/-, 휠)` 및 `Ctrl + (+/-, 휠)` 통합 인터셉터와 모드별 차별화 스케일링 구현
- `Ctrl + F` 문서 내 검색, 접이식 목차(TOC) 점프 패널, `F5` 새로고침 및 외부 파일 변경 감지 배너 구현
- Windows 11 네이티브 프린터 A4 인쇄(`@page { size: 210mm 297mm; margin: 0; }`) 정밀 검증

### Phase 5: 샘플 문서 세트 검증 · 코드 품질 게이트 · 릴리스 빌드
- `samples/` 폴더에 한국어 보고서, 표·코드블록·로컬 SVG/PNG 이미지·`<!-- pagebreak -->`·다단계 목차가 포함된 종합 샘플 `.md` 세트 구성
- `.\cargo-local.ps1 fmt --check`, `clippy --all-targets -- -D warnings`, `test`, `build --release` 전수 통과 검증

---

## 6. 검증 계획 (Verification Checklist)

- [ ] **가상환경 및 아이콘**: `.rust-env/` 격리 빌드 성공 여부 및 생성된 `graphite.exe`에 Graphite 모더니즘 아이콘이 적용되었는지 확인
- [ ] **다중 탭 및 반응형**: 여러 `.md` 탭 열기/전환/중복 방지, 창 리사이즈·`F11` 전체화면·목차 패널 개폐 시 실시간 출력 재정렬 확인
- [ ] **테마 공유 일관성**: 6종 테마 전환 시 메모장 모드와 A4 레이아웃 모드 모두 글꼴·문단 너비·문장 너비가 동일하게 반영되고, 다크 테마에서도 인쇄 시 깨끗한 흰 용지로 출력되는지 확인
- [ ] **편집 상태 전이 · 오클릭 가드 · 원본 보존**:
  - 초기 읽기 전용 상태 및 `[편집 모드]` → `[저장]` / `[편집]` 전환 동작 확인
  - 수정 후(`is_dirty`) `[편집]` 또는 닫기 클릭 시 확인 가드가 동작하고, 저장 없이 종료했을 때 원본 `.md` 파일 해시(SHA-256)가 100% 불변인지 확인
- [ ] **배율 이중 단축키 및 모드별 효과**: `Ctrl + Shift + (+/-, 휠)`과 `Ctrl + (+/-, 휠)` 모두에서 레이아웃 모드는 종이가 커지고, 메모장 모드는 글꼴이 커지며 한 줄 글자 수가 줄어드는지 확인
- [ ] **A4 인쇄 품질 및 보완 기능**: 로컬 상대 경로 이미지 표시, 제목 고립 방지, `<!-- pagebreak -->` 강제 페이지 넘김, `Ctrl + F` 검색, 목차 점프, `F5` 외부 변경 새로고침이 모두 정상 동작하는지 확인
