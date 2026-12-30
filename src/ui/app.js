/* ==========================================================================
   Graphite — Embedded UI Controller (v1.0.3)
   Handles: IPC, Live KO/EN i18n, Options Modal, Paper Presets & Margins,
            Offline KaTeX Math, Folder Natural-Order Traversal (<< / >>),
            Local Link New-Tab & External URL Confirm Modal,
            Shared Themes, Intelligent Pagination, Dual-Shortcut Zoom,
            Ctrl+F Search, Collapsible TOC, F5 Polling, Edit Draft Sync, Print
   ========================================================================== */
(function () {
  'use strict';

  const ZOOM_MIN = 40;
  const ZOOM_MAX = 300;
  const ZOOM_STEP = 10;

  const FONT_SCALE_MIN = 50;
  const FONT_SCALE_MAX = 200;
  const FONT_SCALE_STEP = 5;

  const PAPER_MIN_MM = 80;
  const PAPER_MAX_MM = 600;
  const MARGIN_MIN_MM = 0;
  const MARGIN_MAX_MM = 80;
  const MIN_PRINTABLE_MM = 40;

  const PAPER_PRESETS = {
    a4: { w: 210, h: 297, shortKo: 'A4', shortEn: 'A4', labelKo: 'A4 (210 × 297 mm)', labelEn: 'A4 (210 × 297 mm)' },
    a3: { w: 297, h: 420, shortKo: 'A3', shortEn: 'A3', labelKo: 'A3 (297 × 420 mm)', labelEn: 'A3 (297 × 420 mm)' },
    a5: { w: 148, h: 210, shortKo: 'A5', shortEn: 'A5', labelKo: 'A5 (148 × 210 mm)', labelEn: 'A5 (148 × 210 mm)' },
    b5: { w: 182, h: 257, shortKo: 'B5', shortEn: 'B5', labelKo: 'B5 JIS (182 × 257 mm)', labelEn: 'B5 JIS (182 × 257 mm)' },
    letter: { w: 215.9, h: 279.4, shortKo: 'Letter', shortEn: 'Letter', labelKo: 'US Letter (215.9 × 279.4 mm)', labelEn: 'US Letter (215.9 × 279.4 mm)' },
    legal: { w: 215.9, h: 355.6, shortKo: 'Legal', shortEn: 'Legal', labelKo: 'US Legal (215.9 × 355.6 mm)', labelEn: 'US Legal (215.9 × 355.6 mm)' },
    executive: { w: 184.2, h: 266.7, shortKo: 'Executive', shortEn: 'Executive', labelKo: 'Executive (184.2 × 266.7 mm)', labelEn: 'Executive (184.2 × 266.7 mm)' },
    custom: { w: null, h: null, shortKo: '사용자 지정', shortEn: 'Custom', labelKo: '사용자 지정 (Custom)', labelEn: 'Custom' },
  };

  const I18N = {
    ko: {
      tabOpen: '+ 열기',
      tabNew: '새 탭',
      tabOpenTitle: '파일 열기 (Ctrl+O)',
      tabNewTitle: '새 문서 탭 (Ctrl+N)',
      tabCloseTitle: '탭 닫기',
      tabDirtyTitle: '저장되지 않은 변경 사항 있음',
      tabExtTitle: '외부에서 수정됨 (F5 새로고침)',
      toc: '목차',
      tocTitle: '목차 토글 (Ctrl+Shift+O)',
      tocHeader: '목차 (OUTLINE)',
      tocCloseTitle: '목차 닫기',
      tocEmpty: '이 문서에 제목 헤더(# ~ ####)가 없습니다.',
      open: '열기',
      openTitle: 'Markdown 파일 열기 (Ctrl+O)',
      reload: '새로고침',
      reloadTitle: '파일 새로고침 (F5)',
      print: '인쇄',
      printTitle: (paper) => `프린터 인쇄 — ${paper} (Ctrl+P)`,
      modeNotepad: '메모장 모드',
      modeNotepadTitle: '메모장 모드 (연속 리플로우)',
      modeLayout: (short) => `레이아웃 (${short})`,
      modeLayoutTitle: (short, w, h) => `레이아웃 모드 (${short} ${w}×${h} mm)`,
      comfortableWidth: '읽기 좋은 폭',
      comfortableWidthTitle: '읽기 좋은 폭 사용 (해제 시 창 좌우 폭 전체 사용)',
      optLblComfortWidth: '메모장 모드 읽기 좋은 폭 사용',
      optSubComfortWidth: '끄면 창 좌우 폭 전체에 맞춰 내용이 나열됩니다',
      theme: '테마',
      themeTitle: '메모장·레이아웃 공유 테마',
      zoomTitle: 'Ctrl+Shift+(+/-, 휠) 또는 Ctrl+(+/-, 휠)',
      zoomResetTitle: '100%로 초기화 (Ctrl+Shift+0)',
      paperZoomLabel: '용지',
      fontScaleLabel: '글꼴',
      fontScaleTitle: '레이아웃 · 인쇄 글꼴 배율 (50%–200%, 인쇄에 동일 반영)',
      fontScaleResetTitle: '글꼴 배율 100%로 초기화',
      statusZoomLayout: (paperPct, fontPct) => `용지 ${paperPct}% · 글꼴 ${fontPct}%`,
      optLblLayoutFontScale: '레이아웃 · 인쇄 글꼴 배율',
      optSubLayoutFontScale: '종이 배율과 별도로 본문 글꼴 크기를 조절하며 인쇄에 동일 반영됩니다 (50%–200%)',
      search: '검색',
      searchTitle: '문서 내 검색 (Ctrl+F)',
      searchPlaceholder: '문서 내 검색...',
      searchPrevTitle: '이전 결과 (Shift+Enter)',
      searchNextTitle: '다음 결과 (Enter)',
      searchCloseTitle: '검색 닫기 (Esc)',
      enterEdit: '편집 모드',
      enterEditTitle: '편집 모드로 전환',
      save: '저장',
      saveTitle: '변경 사항을 디스크에 저장하고 읽기 전용으로 복귀 (Ctrl+S)',
      exitEdit: '편집',
      exitEditTitle: '저장하지 않고 읽기 전용으로 복귀',
      options: '옵션',
      optionsTitle: '옵션 (Ctrl+,)',
      fullscreen: '전체화면',
      exitFullscreen: '창 화면',
      fullscreenTitle: '전체화면 전환 (F11)',
      bannerText: '외부 프로그램에서 이 파일이 수정되었습니다.',
      bannerReload: '지금 새로고침 (F5)',
      bannerDismissTitle: '알림 닫기',
      editorBadge: '편집 모드 · 자동 저장 안 됨',
      editorPlaceholder: 'Markdown 내용을 입력하세요. [저장] 버튼을 눌러야 파일에 반영됩니다.',
      editorStats: (lines, chars) => `${lines.toLocaleString()}줄 · ${chars.toLocaleString()}자`,
      statusReadOnly: '읽기 전용',
      statusEditing: '편집 중',
      statusEditingDirty: '편집 중 · 미저장',
      statusBuiltinSuffix: ' (내장/새 문서)',
      statusLayout: (short, n) => `레이아웃 (${short}) · ${n} 페이지`,
      statusNotepad: '메모장 모드',
      statusHint: 'Ctrl+Shift+휠/± 배율 · Ctrl+F 검색 · F5 새로고침 · Ctrl+, 옵션',
      toastPrintUnsaved: '편집 중인 변경 사항은 저장 후 인쇄에 반영됩니다. 저장된 원본을 인쇄합니다.',
      // Options modal
      optTitle: '옵션',
      optSecLang: '언어 (Language)',
      optLangDesc: '기본값은 Windows 언어 설정을 따르며, 한국어와 영어를 지원합니다.',
      optLangSystem: 'Windows 기본 설정',
      optLangSystemSub: (sys) => `감지됨: ${sys === 'ko' ? '한국어' : 'English'}`,
      optSecAppearance: '화면 및 열람',
      optLblDefaultMode: '기본 열람 모드',
      optSubDefaultMode: '시작 시 적용할 기본 문서 표시 방식',
      optLblTheme: '기본 표시 테마',
      optSubTheme: '메모장 모드와 레이아웃 모드에 동일하게 적용',
      optLblZoom: '기본 배율',
      optSubZoom: '새 문서 열기 시 적용할 기본 배율 (40% ~ 300%)',
      optLblTocStartup: '시작 시 목차(Outline) 패널 자동 열기',
      optSubTocStartup: '프로그램을 열 때 왼쪽 목차 드로어를 펼쳐 둡니다',
      optLblCtrlZoom: 'Shift 없이 Ctrl + (±, 휠) 배율 조절 허용',
      optSubCtrlZoom: '끄면 Ctrl + Shift + (±, 휠) 단축키만 동작합니다',
      optLblTexMath: 'TeX 수식 렌더링 (KaTeX)',
      optSubTexMath: '$...$, $$...$$ 및 ```math 블록을 수식으로 조판합니다',
      optSecPrint: '용지 레이아웃 및 인쇄',
      optLblPaperPreset: '용지 크기',
      optSubPaperPreset: '기본값은 A4이며 자주 쓰는 규격과 사용자 지정을 지원합니다',
      optLblPaperDim: '용지 가로 × 세로 (mm)',
      optSubPaperDim: '직접 변경 시 사용자 지정 크기로 전환 (80–600 mm)',
      optLblPaperW: '가로',
      optLblPaperH: '세로',
      optSwapTitle: '가로/세로 방향 바꾸기',
      optLblCustomMargins: '사용자 지정 여백 사용',
      optSubCustomMargins: '끄면 선택한 표시 테마의 기본 인쇄 여백을 사용합니다',
      optLblMTop: '상 (Top)',
      optLblMBottom: '하 (Bottom)',
      optLblMLeft: '좌 (Left)',
      optLblMRight: '우 (Right)',
      optLblPageNumbers: '페이지 번호 표시',
      optSubPageNumbers: '각 용지 하단에 1 / N 페이지 번호를 표시합니다',
      optLblPrintWhite: '다크 테마 인쇄 시 자동 백색 용지 변환',
      optSubPrintWhite: '잉크 절약을 위해 인쇄 시 흰 배경과 검은 글씨로 전환합니다',
      optLblNotepadPb: '메모장 모드에서 페이지 나눔 구분선 표시',
      optSubNotepadPb: '<!-- pagebreak --> 위치를 점선으로 안내합니다',
      optSecEditor: '편집 및 파일 안전',
      optLblConfirmDiscard: '미저장 변경 사항 파기·종료 시 확인 창 표시',
      optSubConfirmDiscard: '디스크 자동 저장은 항상 비활성화되어 있습니다',
      optLblWatchExt: '외부 파일 변경 자동 감지 알림',
      optSubWatchExt: '다른 프로그램이 파일을 수정하면 새로고침 배너를 표시합니다',
      optLblTabSize: '편집기 탭 들여쓰기',
      optSubTabSize: '편집 모드에서 Tab 키 입력 시 삽입할 공백 수',
      optTab2: '2 스페이스',
      optTab4: '4 스페이스',
      optLblWordWrap: '편집기 자동 줄바꿈',
      optSubWordWrap: '긴 Markdown 줄을 창 너비에 맞춰 자동으로 감쌉니다',
      optPortable: '포터블 모드',
      optInstalled: '설치 모드',
      optReset: '기본값 복원',
      optDone: '닫기',
      folderPrevTitle: (name) => `이전 파일: ${name} (Alt+←)`,
      folderNextTitle: (name) => `다음 파일: ${name} (Alt+→)`,
      folderNonePrev: '폴더의 첫 번째 파일입니다',
      folderNoneNext: '폴더의 마지막 파일입니다',
      folderPosTitle: (pos, total) => `같은 폴더 Markdown 파일 ${pos} / ${total}`,
      folderEmptyTitle: '디스크에 저장된 파일이 아닙니다',
      urlConfirmTitle: '연결할까요?',
      urlConfirmDesc: 'Windows 기본 웹 브라우저로 아래 주소에 연결하시겠습니까?',
      urlConfirmOpen: '연결',
      urlConfirmCancel: '취소',
    },
    en: {
      tabOpen: '+ Open',
      tabNew: 'New Tab',
      tabOpenTitle: 'Open file (Ctrl+O)',
      tabNewTitle: 'New document tab (Ctrl+N)',
      tabCloseTitle: 'Close tab',
      tabDirtyTitle: 'Unsaved changes',
      tabExtTitle: 'Modified externally (F5 to reload)',
      toc: 'TOC',
      tocTitle: 'Toggle outline (Ctrl+Shift+O)',
      tocHeader: 'OUTLINE',
      tocCloseTitle: 'Close outline',
      tocEmpty: 'This document has no heading elements (# – ####).',
      open: 'Open',
      openTitle: 'Open Markdown file(s) (Ctrl+O)',
      reload: 'Reload',
      reloadTitle: 'Reload from disk (F5)',
      print: 'Print',
      printTitle: (paper) => `Print document — ${paper} (Ctrl+P)`,
      modeNotepad: 'Notepad Mode',
      modeNotepadTitle: 'Notepad Mode (continuous reflow)',
      modeLayout: (short) => `Layout (${short})`,
      modeLayoutTitle: (short, w, h) => `Print Layout Mode (${short} ${w}×${h} mm)`,
      comfortableWidth: 'Reading Width',
      comfortableWidthTitle: 'Use comfortable reading width (off = full window width)',
      optLblComfortWidth: 'Use comfortable reading width in Notepad Mode',
      optSubComfortWidth: 'When off, Notepad Mode fills the full window width',
      theme: 'Theme',
      themeTitle: 'Shared theme for Notepad and Layout Mode',
      zoomTitle: 'Ctrl+Shift+(+/-, Wheel) or Ctrl+(+/-, Wheel)',
      zoomResetTitle: 'Reset zoom to 100% (Ctrl+Shift+0)',
      paperZoomLabel: 'Paper',
      fontScaleLabel: 'Font',
      fontScaleTitle: 'Layout & print font scale (50%–200%, applied 1:1 on print)',
      fontScaleResetTitle: 'Reset font scale to 100%',
      statusZoomLayout: (paperPct, fontPct) => `Paper ${paperPct}% · Font ${fontPct}%`,
      optLblLayoutFontScale: 'Layout & Print Font Scale',
      optSubLayoutFontScale: 'Scales document font size independently of paper zoom and applies 1:1 on print (50%–200%)',
      search: 'Find',
      searchTitle: 'Find in document (Ctrl+F)',
      searchPlaceholder: 'Find in document...',
      searchPrevTitle: 'Previous match (Shift+Enter)',
      searchNextTitle: 'Next match (Enter)',
      searchCloseTitle: 'Close search (Esc)',
      enterEdit: 'Edit Mode',
      enterEditTitle: 'Switch to Edit Mode',
      save: 'Save',
      saveTitle: 'Save changes to disk and return to Read-Only (Ctrl+S)',
      exitEdit: 'Edit',
      exitEditTitle: 'Return to Read-Only without saving',
      options: 'Options',
      optionsTitle: 'Options (Ctrl+,)',
      fullscreen: 'Fullscreen',
      exitFullscreen: 'Windowed',
      fullscreenTitle: 'Toggle fullscreen (F11)',
      bannerText: 'This file was modified by another application.',
      bannerReload: 'Reload Now (F5)',
      bannerDismissTitle: 'Dismiss notice',
      editorBadge: 'Edit Mode · Auto-Save Disabled',
      editorPlaceholder: 'Type Markdown here. Click [Save] to write changes to disk.',
      editorStats: (lines, chars) => `${lines.toLocaleString()} lines · ${chars.toLocaleString()} chars`,
      statusReadOnly: 'Read-Only',
      statusEditing: 'Editing',
      statusEditingDirty: 'Editing · Unsaved',
      statusBuiltinSuffix: ' (Built-in / Untitled)',
      statusLayout: (short, n) => `Layout (${short}) · ${n} ${n === 1 ? 'page' : 'pages'}`,
      statusNotepad: 'Notepad Mode',
      statusHint: 'Ctrl+Shift+Wheel/± Zoom · Ctrl+F Find · F5 Reload · Ctrl+, Options',
      toastPrintUnsaved: 'Unsaved edits are not printed until saved. Printing the saved file.',
      // Options modal
      optTitle: 'Options',
      optSecLang: 'Language',
      optLangDesc: 'Follows your Windows display language by default. Supports Korean and English.',
      optLangSystem: 'Windows Default',
      optLangSystemSub: (sys) => `Detected: ${sys === 'ko' ? '한국어 (Korean)' : 'English'}`,
      optSecAppearance: 'Appearance & Reading',
      optLblDefaultMode: 'Default View Mode',
      optSubDefaultMode: 'Document layout used when launching Graphite',
      optLblTheme: 'Default Theme',
      optSubTheme: 'Shared identically by Notepad Mode and Layout Mode',
      optLblZoom: 'Default Zoom',
      optSubZoom: 'Initial zoom applied to newly opened documents (40% – 300%)',
      optLblTocStartup: 'Open Outline (TOC) panel at startup',
      optSubTocStartup: 'Show the left heading outline drawer automatically on launch',
      optLblCtrlZoom: 'Allow Ctrl + (±, Wheel) zoom without Shift',
      optSubCtrlZoom: 'When off, only Ctrl + Shift + (±, Wheel) changes zoom',
      optLblTexMath: 'Render TeX math (KaTeX)',
      optSubTexMath: 'Typeset $...$, $$...$$, and ```math blocks offline with KaTeX',
      optSecPrint: 'Page Layout & Printing',
      optLblPaperPreset: 'Paper Size',
      optSubPaperPreset: 'Defaults to A4 with common presets and custom dimensions',
      optLblPaperDim: 'Paper Width × Height (mm)',
      optSubPaperDim: 'Editing either value switches to Custom size (80–600 mm)',
      optLblPaperW: 'W',
      optLblPaperH: 'H',
      optSwapTitle: 'Swap width and height (orientation)',
      optLblCustomMargins: 'Use custom margins',
      optSubCustomMargins: 'When off, uses the active theme’s default print margins',
      optLblMTop: 'Top',
      optLblMBottom: 'Bottom',
      optLblMLeft: 'Left',
      optLblMRight: 'Right',
      optLblPageNumbers: 'Show page numbers',
      optSubPageNumbers: 'Display 1 / N page numbers at the bottom of each sheet',
      optLblPrintWhite: 'Convert dark themes to white paper on print',
      optSubPrintWhite: 'Save ink by switching to white background & dark ink when printing',
      optLblNotepadPb: 'Show page break divider in Notepad Mode',
      optSubNotepadPb: 'Render <!-- pagebreak --> directives as a subtle dashed line',
      optSecEditor: 'Editing & File Safety',
      optLblConfirmDiscard: 'Confirm before discarding unsaved edits or closing',
      optSubConfirmDiscard: 'Auto-save to disk is always permanently disabled',
      optLblWatchExt: 'Detect external file changes automatically',
      optSubWatchExt: 'Show a reload banner when another app modifies the open file',
      optLblTabSize: 'Editor tab indentation',
      optSubTabSize: 'Number of spaces inserted when pressing Tab in Edit Mode',
      optTab2: '2 spaces',
      optTab4: '4 spaces',
      optLblWordWrap: 'Editor word wrap',
      optSubWordWrap: 'Wrap long Markdown lines inside the editor viewport',
      optPortable: 'Portable Mode',
      optInstalled: 'Installed Mode',
      optReset: 'Reset Defaults',
      optDone: 'Close',
      folderPrevTitle: (name) => `Previous file: ${name} (Alt+←)`,
      folderNextTitle: (name) => `Next file: ${name} (Alt+→)`,
      folderNonePrev: 'First file in folder',
      folderNoneNext: 'Last file in folder',
      folderPosTitle: (pos, total) => `Markdown file ${pos} / ${total} in folder`,
      folderEmptyTitle: 'Not backed by a folder on disk',
      urlConfirmTitle: 'Open external link?',
      urlConfirmDesc: 'Open the following web address in your default Windows browser?',
      urlConfirmOpen: 'Open',
      urlConfirmCancel: 'Cancel',
    },
  };

  let state = null;
  let lastRenderedKey = '';
  let lastDraftSynced = '';
  let lastEditorTabId = null;
  let draftTimer = null;
  let scrollTimer = null;
  let bannerDismissedForTab = new Set();
  let pageCount = 1;
  let paginationGeneration = 0;
  let optionsOpen = false;
  let katexFontsReady = false;
  let urlConfirmOpen = false;
  let pendingExternalUrl = null;

  // Search state
  let searchOpen = false;
  let searchQuery = '';
  let searchHits = [];
  let searchActiveIndex = -1;

  // DOM Elements
  const dom = {
    body: document.body,
    tabList: document.getElementById('tab-list'),
    btnTabOpen: document.getElementById('btn-tab-open'),
    btnTabNew: document.getElementById('btn-tab-new'),
    btnToc: document.getElementById('btn-toc'),
    lblToc: document.getElementById('lbl-toc'),
    btnOpen: document.getElementById('btn-open'),
    lblOpen: document.getElementById('lbl-open'),
    btnReload: document.getElementById('btn-reload'),
    lblReload: document.getElementById('lbl-reload'),
    btnPrint: document.getElementById('btn-print'),
    lblPrint: document.getElementById('lbl-print'),
    btnFolderPrev: document.getElementById('btn-folder-prev'),
    btnFolderNext: document.getElementById('btn-folder-next'),
    folderNavPos: document.getElementById('folder-nav-pos'),
    btnModeNotepad: document.getElementById('btn-mode-notepad'),
    btnModeLayout: document.getElementById('btn-mode-layout'),
    btnComfortableWidth: document.getElementById('btn-comfortable-width'),
    lblComfortableWidth: document.getElementById('lbl-comfortable-width'),
    lblTheme: document.getElementById('lbl-theme'),
    themeSelect: document.getElementById('theme-select'),
    zoomControl: document.querySelector('.zoom-control'),
    lblPaperZoom: document.getElementById('lbl-paper-zoom'),
    btnZoomOut: document.getElementById('btn-zoom-out'),
    btnZoomReset: document.getElementById('btn-zoom-reset'),
    btnZoomIn: document.getElementById('btn-zoom-in'),
    fontScaleControl: document.getElementById('font-scale-control'),
    lblFontScale: document.getElementById('lbl-font-scale'),
    btnFontScaleOut: document.getElementById('btn-font-scale-out'),
    btnFontScaleReset: document.getElementById('btn-font-scale-reset'),
    btnFontScaleIn: document.getElementById('btn-font-scale-in'),
    btnSearch: document.getElementById('btn-search'),
    lblSearch: document.getElementById('lbl-search'),
    btnEnterEdit: document.getElementById('btn-enter-edit'),
    editActiveGroup: document.getElementById('edit-active-group'),
    btnSave: document.getElementById('btn-save'),
    btnExitEdit: document.getElementById('btn-exit-edit'),
    btnOptions: document.getElementById('btn-options'),
    lblOptions: document.getElementById('lbl-options'),
    btnFullscreen: document.getElementById('btn-fullscreen'),
    externalBanner: document.getElementById('external-banner'),
    lblBannerText: document.getElementById('lbl-banner-text'),
    btnBannerReload: document.getElementById('btn-banner-reload'),
    btnBannerDismiss: document.getElementById('btn-banner-dismiss'),
    tocDrawer: document.getElementById('toc-drawer'),
    lblTocTitle: document.getElementById('lbl-toc-title'),
    tocList: document.getElementById('toc-list'),
    btnTocClose: document.getElementById('btn-toc-close'),
    searchBar: document.getElementById('search-bar'),
    searchInput: document.getElementById('search-input'),
    searchCount: document.getElementById('search-count'),
    btnSearchPrev: document.getElementById('btn-search-prev'),
    btnSearchNext: document.getElementById('btn-search-next'),
    btnSearchClose: document.getElementById('btn-search-close'),
    viewport: document.getElementById('viewport'),
    notepadArticle: document.getElementById('notepad-article'),
    layoutView: document.getElementById('layout-view'),
    editorView: document.getElementById('editor-view'),
    lblEditorBadge: document.getElementById('lbl-editor-badge'),
    editorTextarea: document.getElementById('editor-textarea'),
    editorStats: document.getElementById('editor-stats'),
    measureSandbox: document.getElementById('a4-measure-sandbox'),
    measureContent: document.getElementById('a4-measure-content'),
    splitProbe: document.getElementById('a4-split-probe'),
    toastContainer: document.getElementById('toast-container'),
    statusModePill: document.getElementById('status-mode-pill'),
    statusFilePath: document.getElementById('status-file-path'),
    statusLayoutInfo: document.getElementById('status-layout-info'),
    statusThemeInfo: document.getElementById('status-theme-info'),
    statusZoomInfo: document.getElementById('status-zoom-info'),
    statusHint: document.getElementById('status-hint'),
    // Options modal elements
    optionsModal: document.getElementById('options-modal'),
    optModalTitle: document.getElementById('opt-modal-title'),
    optVersionBadge: document.getElementById('opt-version-badge'),
    btnOptionsClose: document.getElementById('btn-options-close'),
    btnOptionsReset: document.getElementById('btn-options-reset'),
    btnOptionsDone: document.getElementById('btn-options-done'),
    optEditionPill: document.getElementById('opt-edition-pill'),
    optLangCards: Array.from(document.querySelectorAll('.opt-lang-card')),
    optLangSystemTitle: document.getElementById('opt-lang-system-title'),
    optLangSystemSub: document.getElementById('opt-lang-system-sub'),
    optDefaultMode: document.getElementById('opt-default-mode'),
    optModeNotepadOpt: document.getElementById('opt-mode-notepad-opt'),
    optModeLayoutOpt: document.getElementById('opt-mode-layout-opt'),
    optTheme: document.getElementById('opt-theme'),
    optDefaultZoom: document.getElementById('opt-default-zoom'),
    optDefaultZoomVal: document.getElementById('opt-default-zoom-val'),
    optComfortableWidth: document.getElementById('opt-comfortable-width'),
    optTocStartup: document.getElementById('opt-toc-startup'),
    optCtrlZoom: document.getElementById('opt-ctrl-zoom'),
    optTexMath: document.getElementById('opt-tex-math'),
    optPaperPreset: document.getElementById('opt-paper-preset'),
    optPaperWidth: document.getElementById('opt-paper-width'),
    optPaperHeight: document.getElementById('opt-paper-height'),
    btnPaperSwap: document.getElementById('btn-paper-swap'),
    optCustomMargins: document.getElementById('opt-custom-margins'),
    optMarginsGrid: document.getElementById('opt-margins-grid'),
    optMarginTop: document.getElementById('opt-margin-top'),
    optMarginBottom: document.getElementById('opt-margin-bottom'),
    optMarginLeft: document.getElementById('opt-margin-left'),
    optMarginRight: document.getElementById('opt-margin-right'),
    optLayoutFontScale: document.getElementById('opt-layout-font-scale'),
    optLayoutFontScaleVal: document.getElementById('opt-layout-font-scale-val'),
    optPageNumbers: document.getElementById('opt-page-numbers'),
    optPrintWhite: document.getElementById('opt-print-white'),
    optNotepadPb: document.getElementById('opt-notepad-pb'),
    optConfirmDiscard: document.getElementById('opt-confirm-discard'),
    optWatchExt: document.getElementById('opt-watch-ext'),
    optTabSize: document.getElementById('opt-tab-size'),
    optTab2: document.getElementById('opt-tab-2'),
    optTab4: document.getElementById('opt-tab-4'),
    optWordWrap: document.getElementById('opt-word-wrap'),
    urlConfirmModal: document.getElementById('url-confirm-modal'),
    urlConfirmTitle: document.getElementById('url-confirm-title'),
    urlConfirmDesc: document.getElementById('url-confirm-desc'),
    urlConfirmTarget: document.getElementById('url-confirm-target'),
    btnUrlClose: document.getElementById('btn-url-close'),
    btnUrlCancel: document.getElementById('btn-url-cancel'),
    btnUrlOpen: document.getElementById('btn-url-open'),
  };

  function tr() {
    const lang = state && state.resolved_lang === 'en' ? 'en' : 'ko';
    return I18N[lang];
  }

  function fmtMm(v) {
    const rounded = Math.round((Number(v) || 0) * 10) / 10;
    return Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1);
  }

  function cleanMm(v, fallback, min, max) {
    const n = Number(v);
    if (!Number.isFinite(n)) return fallback;
    return Math.round(Math.max(min, Math.min(max, n)) * 10) / 10;
  }

  function clampMarginPair(a, b, totalMm) {
    const maxSum = Math.max(0, totalMm - MIN_PRINTABLE_MM);
    const ca = Math.max(0, a);
    const cb = Math.max(0, b);
    const sum = ca + cb;
    if (sum <= maxSum || sum <= 1e-6) return [ca, cb];
    const scale = maxSum / sum;
    return [
      Math.floor(ca * scale * 10) / 10,
      Math.floor(cb * scale * 10) / 10,
    ];
  }

  function resolvePageGeometry(settings, theme) {
    const lang = state && state.resolved_lang === 'en' ? 'en' : 'ko';
    const presetKey =
      settings && settings.paper_preset && PAPER_PRESETS[settings.paper_preset]
        ? settings.paper_preset
        : 'a4';
    const meta = PAPER_PRESETS[presetKey];
    const widthMm =
      meta.w != null
        ? meta.w
        : cleanMm(settings && settings.paper_width_mm, 210, PAPER_MIN_MM, PAPER_MAX_MM);
    const heightMm =
      meta.h != null
        ? meta.h
        : cleanMm(settings && settings.paper_height_mm, 297, PAPER_MIN_MM, PAPER_MAX_MM);

    let rawT = theme ? theme.a4_margin_top_mm : 20;
    let rawR = theme ? theme.a4_margin_x_mm : 20;
    let rawB = theme ? theme.a4_margin_bottom_mm : 20;
    let rawL = theme ? theme.a4_margin_x_mm : 20;

    if (settings && settings.use_custom_margins) {
      rawT = cleanMm(settings.margin_top_mm, 20, MARGIN_MIN_MM, MARGIN_MAX_MM);
      rawR = cleanMm(settings.margin_right_mm, 20, MARGIN_MIN_MM, MARGIN_MAX_MM);
      rawB = cleanMm(settings.margin_bottom_mm, 20, MARGIN_MIN_MM, MARGIN_MAX_MM);
      rawL = cleanMm(settings.margin_left_mm, 20, MARGIN_MIN_MM, MARGIN_MAX_MM);
    }

    const [marginLeftMm, marginRightMm] = clampMarginPair(rawL, rawR, widthMm);
    const [marginTopMm, marginBottomMm] = clampMarginPair(rawT, rawB, heightMm);

    return {
      preset: presetKey,
      shortLabel: lang === 'en' ? meta.shortEn : meta.shortKo,
      widthMm,
      heightMm,
      marginTopMm,
      marginRightMm,
      marginBottomMm,
      marginLeftMm,
      contentWidthMm: Math.max(MIN_PRINTABLE_MM, widthMm - marginLeftMm - marginRightMm),
      contentHeightMm: Math.max(MIN_PRINTABLE_MM, heightMm - marginTopMm - marginBottomMm),
    };
  }

  function applyPageGeometry(geom) {
    const root = document.documentElement.style;
    root.setProperty('--page-width', `${geom.widthMm}mm`);
    root.setProperty('--page-height', `${geom.heightMm}mm`);
    root.setProperty('--page-margin-top', `${geom.marginTopMm}mm`);
    root.setProperty('--page-margin-right', `${geom.marginRightMm}mm`);
    root.setProperty('--page-margin-bottom', `${geom.marginBottomMm}mm`);
    root.setProperty('--page-margin-left', `${geom.marginLeftMm}mm`);

    let dyn = document.getElementById('graphite-dynamic-page-style');
    if (!dyn) {
      dyn = document.createElement('style');
      dyn.id = 'graphite-dynamic-page-style';
      document.head.appendChild(dyn);
    }
    dyn.textContent = `@page { size: ${geom.widthMm}mm ${geom.heightMm}mm; margin: 0; }`;
  }

  function applyI18n(lang) {
    const t = I18N[lang === 'en' ? 'en' : 'ko'];
    const geom = resolvePageGeometry(state && state.settings, state && state.active_theme);
    document.documentElement.lang = lang === 'en' ? 'en' : 'ko';

    dom.btnTabOpen.textContent = t.tabOpen;
    dom.btnTabOpen.title = t.tabOpenTitle;
    dom.btnTabNew.textContent = t.tabNew;
    dom.btnTabNew.title = t.tabNewTitle;
    dom.lblToc.textContent = t.toc;
    dom.btnToc.title = t.tocTitle;
    dom.lblTocTitle.textContent = t.tocHeader;
    dom.btnTocClose.title = t.tocCloseTitle;
    dom.lblOpen.textContent = t.open;
    dom.btnOpen.title = t.openTitle;
    dom.lblReload.textContent = t.reload;
    dom.btnReload.title = t.reloadTitle;
    dom.lblPrint.textContent = t.print;
    dom.btnPrint.title = t.printTitle(geom.shortLabel);
    dom.btnModeNotepad.textContent = t.modeNotepad;
    dom.btnModeNotepad.title = t.modeNotepadTitle;
    dom.btnModeLayout.textContent = t.modeLayout(geom.shortLabel);
    dom.btnModeLayout.title = t.modeLayoutTitle(
      geom.shortLabel,
      fmtMm(geom.widthMm),
      fmtMm(geom.heightMm)
    );
    dom.lblComfortableWidth.textContent = t.comfortableWidth;
    dom.btnComfortableWidth.title = t.comfortableWidthTitle;
    dom.lblTheme.textContent = t.theme;
    dom.themeSelect.parentElement.title = t.themeTitle;
    if (dom.zoomControl) dom.zoomControl.title = t.zoomTitle;
    dom.lblPaperZoom.textContent = t.paperZoomLabel;
    dom.btnZoomReset.title = t.zoomResetTitle;
    dom.lblFontScale.textContent = t.fontScaleLabel;
    dom.fontScaleControl.title = t.fontScaleTitle;
    dom.btnFontScaleReset.title = t.fontScaleResetTitle;
    dom.lblSearch.textContent = t.search;
    dom.btnSearch.title = t.searchTitle;
    dom.searchInput.placeholder = t.searchPlaceholder;
    dom.btnSearchPrev.title = t.searchPrevTitle;
    dom.btnSearchNext.title = t.searchNextTitle;
    dom.btnSearchClose.title = t.searchCloseTitle;
    dom.btnEnterEdit.textContent = t.enterEdit;
    dom.btnEnterEdit.title = t.enterEditTitle;
    dom.btnSave.textContent = t.save;
    dom.btnSave.title = t.saveTitle;
    dom.btnExitEdit.textContent = t.exitEdit;
    dom.btnExitEdit.title = t.exitEditTitle;
    dom.lblOptions.textContent = t.options;
    dom.btnOptions.title = t.optionsTitle;
    dom.btnFullscreen.title = t.fullscreenTitle;
    dom.lblBannerText.textContent = t.bannerText;
    dom.btnBannerReload.textContent = t.bannerReload;
    dom.btnBannerDismiss.title = t.bannerDismissTitle;
    dom.lblEditorBadge.textContent = t.editorBadge;
    dom.editorTextarea.placeholder = t.editorPlaceholder;
    dom.statusHint.textContent = t.statusHint;

    // Options modal strings
    dom.optModalTitle.textContent = t.optTitle;
    document.getElementById('opt-sec-lang').textContent = t.optSecLang;
    document.getElementById('opt-lang-desc').textContent = t.optLangDesc;
    dom.optLangSystemTitle.textContent = t.optLangSystem;
    if (state) {
      dom.optLangSystemSub.textContent = t.optLangSystemSub(state.system_lang);
    }
    document.getElementById('opt-sec-appearance').textContent = t.optSecAppearance;
    document.getElementById('opt-lbl-default-mode').textContent = t.optLblDefaultMode;
    document.getElementById('opt-sub-default-mode').textContent = t.optSubDefaultMode;
    dom.optModeNotepadOpt.textContent = t.modeNotepad;
    dom.optModeLayoutOpt.textContent = t.modeLayout(geom.shortLabel);
    document.getElementById('opt-lbl-theme').textContent = t.optLblTheme;
    document.getElementById('opt-sub-theme').textContent = t.optSubTheme;
    document.getElementById('opt-lbl-zoom').textContent = t.optLblZoom;
    document.getElementById('opt-sub-zoom').textContent = t.optSubZoom;
    document.getElementById('opt-lbl-comfort-width').textContent = t.optLblComfortWidth;
    document.getElementById('opt-sub-comfort-width').textContent = t.optSubComfortWidth;
    document.getElementById('opt-lbl-toc-startup').textContent = t.optLblTocStartup;
    document.getElementById('opt-sub-toc-startup').textContent = t.optSubTocStartup;
    document.getElementById('opt-lbl-ctrl-zoom').textContent = t.optLblCtrlZoom;
    document.getElementById('opt-sub-ctrl-zoom').textContent = t.optSubCtrlZoom;
    document.getElementById('opt-lbl-tex-math').textContent = t.optLblTexMath;
    document.getElementById('opt-sub-tex-math').textContent = t.optSubTexMath;
    document.getElementById('opt-sec-print').textContent = t.optSecPrint;
    document.getElementById('opt-lbl-paper-preset').textContent = t.optLblPaperPreset;
    document.getElementById('opt-sub-paper-preset').textContent = t.optSubPaperPreset;
    Array.from(dom.optPaperPreset.options).forEach((opt) => {
      const p = PAPER_PRESETS[opt.value];
      if (p) opt.textContent = lang === 'en' ? p.labelEn : p.labelKo;
    });
    document.getElementById('opt-lbl-paper-dim').textContent = t.optLblPaperDim;
    document.getElementById('opt-sub-paper-dim').textContent = t.optSubPaperDim;
    document.getElementById('opt-lbl-paper-w').textContent = t.optLblPaperW;
    document.getElementById('opt-lbl-paper-h').textContent = t.optLblPaperH;
    dom.btnPaperSwap.title = t.optSwapTitle;
    document.getElementById('opt-lbl-custom-margins').textContent = t.optLblCustomMargins;
    document.getElementById('opt-sub-custom-margins').textContent = t.optSubCustomMargins;
    document.getElementById('opt-lbl-m-top').textContent = t.optLblMTop;
    document.getElementById('opt-lbl-m-bottom').textContent = t.optLblMBottom;
    document.getElementById('opt-lbl-m-left').textContent = t.optLblMLeft;
    document.getElementById('opt-lbl-m-right').textContent = t.optLblMRight;
    document.getElementById('opt-lbl-layout-font-scale').textContent = t.optLblLayoutFontScale;
    document.getElementById('opt-sub-layout-font-scale').textContent = t.optSubLayoutFontScale;
    document.getElementById('opt-lbl-page-numbers').textContent = t.optLblPageNumbers;
    document.getElementById('opt-sub-page-numbers').textContent = t.optSubPageNumbers;
    document.getElementById('opt-lbl-print-white').textContent = t.optLblPrintWhite;
    document.getElementById('opt-sub-print-white').textContent = t.optSubPrintWhite;
    document.getElementById('opt-lbl-notepad-pb').textContent = t.optLblNotepadPb;
    document.getElementById('opt-sub-notepad-pb').textContent = t.optSubNotepadPb;
    document.getElementById('opt-sec-editor').textContent = t.optSecEditor;
    document.getElementById('opt-lbl-confirm-discard').textContent = t.optLblConfirmDiscard;
    document.getElementById('opt-sub-confirm-discard').textContent = t.optSubConfirmDiscard;
    document.getElementById('opt-lbl-watch-ext').textContent = t.optLblWatchExt;
    document.getElementById('opt-sub-watch-ext').textContent = t.optSubWatchExt;
    document.getElementById('opt-lbl-tab-size').textContent = t.optLblTabSize;
    document.getElementById('opt-sub-tab-size').textContent = t.optSubTabSize;
    dom.optTab2.textContent = t.optTab2;
    dom.optTab4.textContent = t.optTab4;
    document.getElementById('opt-lbl-word-wrap').textContent = t.optLblWordWrap;
    document.getElementById('opt-sub-word-wrap').textContent = t.optSubWordWrap;
    dom.btnOptionsReset.textContent = t.optReset;
    dom.btnOptionsDone.textContent = t.optDone;
    dom.urlConfirmTitle.textContent = t.urlConfirmTitle;
    dom.urlConfirmDesc.textContent = t.urlConfirmDesc;
    dom.btnUrlOpen.textContent = t.urlConfirmOpen;
    dom.btnUrlCancel.textContent = t.urlConfirmCancel;
  }

  function applySettingsToDom(settings) {
    if (!settings) return;
    dom.body.dataset.pageNumbers = settings.show_a4_page_numbers ? 'true' : 'false';
    dom.body.dataset.printWhite = settings.force_white_paper_on_print ? 'true' : 'false';
    dom.body.dataset.notepadPb = settings.show_pagebreak_hint_in_notepad ? 'true' : 'false';
    dom.body.dataset.editorWrap = settings.editor_word_wrap ? 'true' : 'false';
    const useComfort = settings.use_comfortable_width !== false;
    dom.body.dataset.comfortableWidth = useComfort ? 'true' : 'false';
    dom.btnComfortableWidth.classList.toggle('active', useComfort);
    dom.btnComfortableWidth.setAttribute('aria-pressed', useComfort ? 'true' : 'false');
    dom.editorTextarea.style.tabSize = String(settings.editor_tab_size || 4);

    // Sync Options modal controls
    dom.optLangCards.forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.lang === settings.language);
    });
    dom.optDefaultMode.value = settings.default_view_mode;
    dom.optTheme.value = settings.theme_id;
    dom.optDefaultZoom.value = String(settings.default_zoom_percent);
    dom.optDefaultZoomVal.textContent = `${settings.default_zoom_percent}%`;
    dom.optComfortableWidth.checked = settings.use_comfortable_width !== false;
    dom.optTocStartup.checked = !!settings.open_toc_on_startup;
    dom.optCtrlZoom.checked = !!settings.allow_ctrl_zoom_without_shift;
    dom.optTexMath.checked = settings.enable_tex_math !== false;

    const geom = resolvePageGeometry(settings, state && state.active_theme);
    dom.optPaperPreset.value = geom.preset;
    dom.optPaperWidth.value = fmtMm(geom.widthMm);
    dom.optPaperHeight.value = fmtMm(geom.heightMm);
    dom.optCustomMargins.checked = !!settings.use_custom_margins;
    dom.optMarginsGrid.classList.toggle('is-theme-default', !settings.use_custom_margins);
    dom.optMarginTop.value = fmtMm(geom.marginTopMm);
    dom.optMarginBottom.value = fmtMm(geom.marginBottomMm);
    dom.optMarginLeft.value = fmtMm(geom.marginLeftMm);
    dom.optMarginRight.value = fmtMm(geom.marginRightMm);

    const fontPct = applyLayoutFontScale(settings.layout_font_scale_percent);
    dom.optLayoutFontScale.value = String(fontPct);
    dom.optLayoutFontScaleVal.textContent = `${fontPct}%`;

    dom.optPageNumbers.checked = !!settings.show_a4_page_numbers;
    dom.optPrintWhite.checked = !!settings.force_white_paper_on_print;
    dom.optNotepadPb.checked = !!settings.show_pagebreak_hint_in_notepad;
    dom.optConfirmDiscard.checked = !!settings.confirm_unsaved_discard;
    dom.optWatchExt.checked = !!settings.watch_external_changes;
    dom.optTabSize.value = String(settings.editor_tab_size || 4);
    dom.optWordWrap.checked = !!settings.editor_word_wrap;
  }

  function commitSettingsPatch(patch) {
    if (!state || !state.settings) return;
    const next = Object.assign({}, state.settings, patch);
    state.settings = next;
    applySettingsToDom(next);
    sendIpc({ type: 'update_settings', settings: next });
  }

  function openOptionsModal() {
    optionsOpen = true;
    dom.optionsModal.classList.remove('hidden');
    dom.btnOptions.classList.add('active');
  }

  function closeOptionsModal() {
    optionsOpen = false;
    dom.optionsModal.classList.add('hidden');
    dom.btnOptions.classList.remove('active');
  }

  // Expose helpers for automated visual audit harness & Rust fragment jumps
  window.__graphiteOpenOptions = openOptionsModal;
  window.__graphiteCloseOptions = closeOptionsModal;
  window.__graphiteOnWindowResize = function () {
    if (!state || !state.active_tab) return;
    const maxScroll = dom.viewport.scrollHeight - dom.viewport.clientHeight;
    if (maxScroll > 0 && dom.viewport.scrollTop > maxScroll) {
      dom.viewport.scrollTop = maxScroll;
    }
  };

  function openUrlConfirmModal(url) {
    pendingExternalUrl = url;
    urlConfirmOpen = true;
    dom.urlConfirmTarget.textContent = url;
    dom.urlConfirmModal.classList.remove('hidden');
    setTimeout(() => dom.btnUrlOpen.focus(), 0);
  }

  function closeUrlConfirmModal() {
    pendingExternalUrl = null;
    urlConfirmOpen = false;
    dom.urlConfirmModal.classList.add('hidden');
  }

  function updateFolderNavUi(folderNav) {
    const t = tr();
    if (!folderNav || !folderNav.total) {
      dom.btnFolderPrev.disabled = true;
      dom.btnFolderNext.disabled = true;
      dom.btnFolderPrev.title = t.folderEmptyTitle;
      dom.btnFolderNext.title = t.folderEmptyTitle;
      dom.folderNavPos.textContent = '—';
      dom.folderNavPos.title = t.folderEmptyTitle;
      return;
    }
    dom.btnFolderPrev.disabled = !folderNav.has_prev;
    dom.btnFolderNext.disabled = !folderNav.has_next;
    dom.btnFolderPrev.title = folderNav.has_prev && folderNav.prev_name
      ? t.folderPrevTitle(folderNav.prev_name)
      : t.folderNonePrev;
    dom.btnFolderNext.title = folderNav.has_next && folderNav.next_name
      ? t.folderNextTitle(folderNav.next_name)
      : t.folderNoneNext;
    dom.folderNavPos.textContent = `${folderNav.position}/${folderNav.total}`;
    dom.folderNavPos.title = t.folderPosTitle(folderNav.position, folderNav.total);
  }

  // ======================== IPC Bridge ========================

  function sendIpc(payload) {
    if (window.ipc && typeof window.ipc.postMessage === 'function') {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  function flushDraftNow() {
    if (draftTimer) {
      clearTimeout(draftTimer);
      draftTimer = null;
    }
    const tab = state && state.active_tab;
    if (tab && tab.edit_mode === 'editing') {
      const value = dom.editorTextarea.value;
      if (value !== lastDraftSynced) {
        lastDraftSynced = value;
        sendIpc({ type: 'update_draft', content: value });
      }
    }
  }

  // ======================== Theme Application ========================

  function measureBaseSentenceMaxPx(theme) {
    if (!theme || !theme.sentence_max_ch) {
      return '100%';
    }
    const probe = document.createElement('div');
    probe.style.position = 'fixed';
    probe.style.top = '-9999px';
    probe.style.left = '-9999px';
    probe.style.visibility = 'hidden';
    probe.style.fontFamily = theme.font_family;
    probe.style.fontSize = `${theme.base_font_size_pt}pt`;
    probe.style.letterSpacing = `${theme.letter_spacing_em}em`;
    probe.style.width = `calc(${theme.sentence_max_ch}ch * 1.18)`;
    document.body.appendChild(probe);
    const px = Math.round(probe.getBoundingClientRect().width);
    probe.remove();
    return `${Math.max(360, px)}px`;
  }

  function applyTheme(theme) {
    if (!theme) return;
    const root = document.documentElement.style;
    root.setProperty('--theme-font-family', theme.font_family);
    root.setProperty('--theme-code-font', theme.code_font_family);
    root.setProperty('--theme-font-size-pt', `${theme.base_font_size_pt}pt`);
    root.setProperty('--theme-notepad-width', `${theme.notepad_width_pct}%`);
    root.setProperty(
      '--theme-sentence-max',
      theme.sentence_max_ch ? `${theme.sentence_max_ch}ch` : 'none'
    );
    root.setProperty('--theme-sentence-max-px', measureBaseSentenceMaxPx(theme));
    root.setProperty('--theme-line-height', String(theme.line_height));
    root.setProperty('--theme-letter-spacing', `${theme.letter_spacing_em}em`);
    root.setProperty('--theme-paragraph-gap', `${theme.paragraph_gap_em}em`);

    root.setProperty('--theme-surface-bg', theme.surface_bg);
    root.setProperty('--theme-paper-bg', theme.paper_bg);
    root.setProperty('--theme-text', theme.text_color);
    root.setProperty('--theme-heading', theme.heading_color);
    root.setProperty('--theme-muted', theme.muted_color);
    root.setProperty('--theme-accent', theme.accent_color);
    root.setProperty('--theme-border', theme.border_color);
    root.setProperty('--theme-code-bg', theme.code_bg);
    root.setProperty('--theme-quote-bg', theme.quote_bg);

    dom.body.dataset.dark = theme.is_dark ? 'true' : 'false';
  }

  function applyLayoutFontScale(percent) {
    const raw = Number(percent);
    const clamped = Number.isFinite(raw)
      ? Math.max(FONT_SCALE_MIN, Math.min(FONT_SCALE_MAX, Math.round(raw)))
      : 100;
    document.documentElement.style.setProperty('--layout-font-scale', String(clamped / 100));
    dom.btnFontScaleReset.textContent = `${clamped}%`;
    return clamped;
  }

  function applyZoom(mode, percent) {
    const clamped = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, percent));
    const factor = clamped / 100;
    const root = document.documentElement.style;
    if (mode === 'layout_a4') {
      root.setProperty('--sheet-scale', String(factor));
      root.setProperty('--notepad-zoom', '1');
    } else {
      root.setProperty('--notepad-zoom', String(factor));
      root.setProperty('--sheet-scale', '1');
    }
    dom.btnZoomReset.textContent = `${clamped}%`;
    updateStatusBar();
  }

  function renderMathInContainer(rootEl) {
    if (!rootEl || typeof window.katex === 'undefined') return;
    if (state && state.settings && state.settings.enable_tex_math === false) return;
    const nodes = rootEl.querySelectorAll('.math.math-inline, .math.math-display');
    nodes.forEach((el) => {
      if (el.dataset.katexRendered === '1') return;
      const tex = el.textContent || '';
      el.dataset.tex = tex;
      el.dataset.katexRendered = '1';
      const displayMode = el.classList.contains('math-display');
      window.katex.render(tex, el, {
        displayMode,
        throwOnError: false,
        strict: 'ignore',
        trust: false,
        output: 'html',
        errorColor: '#ef4444',
      });
    });
  }

  // ======================== Precision Page Pagination Engine ========================

  function measureMmToPx(mm) {
    const probe = document.createElement('div');
    probe.style.position = 'fixed';
    probe.style.top = '-9999px';
    probe.style.left = '-9999px';
    probe.style.width = `${mm}mm`;
    probe.style.height = '1px';
    probe.style.visibility = 'hidden';
    document.body.appendChild(probe);
    const px = probe.getBoundingClientRect().width;
    probe.remove();
    return px;
  }

  function getBlockOuterHeight(el) {
    const rect = el.getBoundingClientRect();
    const cs = window.getComputedStyle(el);
    const mt = parseFloat(cs.marginTop) || 0;
    const mb = parseFloat(cs.marginBottom) || 0;
    return rect.height + mt + mb;
  }

  function isHeadingEl(el) {
    return /^H[1-4]$/.test(el.tagName);
  }

  function isPageBreakEl(el) {
    return el.classList && el.classList.contains('graphite-pagebreak');
  }

  function createSheetEntry(pageNumber) {
    const wrapper = document.createElement('div');
    wrapper.className = 'a4-sheet-wrapper';

    const slot = document.createElement('div');
    slot.className = 'a4-sheet-slot';

    const sheet = document.createElement('article');
    sheet.className = 'a4-sheet';
    sheet.dataset.page = String(pageNumber);

    const content = document.createElement('div');
    content.className = 'md-content a4-sheet-content';

    const footer = document.createElement('div');
    footer.className = 'a4-sheet-footer';

    const caption = document.createElement('div');
    caption.className = 'sheet-caption no-print';

    sheet.appendChild(content);
    sheet.appendChild(footer);
    slot.appendChild(sheet);
    wrapper.appendChild(slot);
    wrapper.appendChild(caption);

    return { wrapper, content, footer, caption, usedHeight: 0, blockCount: 0 };
  }

  function splitTableAcrossPages(tableEl, pages, currentRef, maxContentHeight, makeNextPage) {
    const thead = tableEl.querySelector('thead');
    const tbody = tableEl.querySelector('tbody');
    const rows = tbody
      ? Array.from(tbody.querySelectorAll(':scope > tr'))
      : Array.from(tableEl.querySelectorAll('tr'));

    if (rows.length === 0) return;

    const measureShell = document.createElement('table');
    measureShell.className = tableEl.className;
    if (thead) measureShell.appendChild(thead.cloneNode(true));
    const measureBody = document.createElement('tbody');
    measureShell.appendChild(measureBody);

    dom.splitProbe.innerHTML = '';
    dom.splitProbe.appendChild(measureShell);
    const liveThead = measureShell.querySelector('thead');
    const theadHeight = liveThead ? liveThead.getBoundingClientRect().height : 0;

    let activeTable = null;
    let activeBody = null;

    function startTableChunk(page) {
      activeTable = document.createElement('table');
      activeTable.className = tableEl.className;
      if (thead) activeTable.appendChild(thead.cloneNode(true));
      activeBody = document.createElement('tbody');
      activeTable.appendChild(activeBody);
      page.content.appendChild(activeTable);
      page.usedHeight += theadHeight + 16;
      page.blockCount += 1;
    }

    const rowHeights = rows.map((tr) => {
      measureBody.innerHTML = '';
      measureBody.appendChild(tr.cloneNode(true));
      const measuredTr = measureBody.querySelector('tr');
      return measuredTr ? Math.max(22, measuredTr.getBoundingClientRect().height) : 28;
    });
    dom.splitProbe.innerHTML = '';

    const firstNeeded = theadHeight + (rowHeights[0] || 28) + 18;
    if (currentRef.page.blockCount > 0 && currentRef.page.usedHeight + firstNeeded > maxContentHeight) {
      currentRef.page = makeNextPage();
    }

    startTableChunk(currentRef.page);

    for (let i = 0; i < rows.length; i++) {
      const rh = rowHeights[i];
      if (activeBody.children.length > 0 && currentRef.page.usedHeight + rh > maxContentHeight) {
        currentRef.page = makeNextPage();
        startTableChunk(currentRef.page);
      }
      activeBody.appendChild(rows[i].cloneNode(true));
      currentRef.page.usedHeight += rh;
    }
    currentRef.page.usedHeight += 12;
  }

  function splitPreAcrossPages(preEl, currentRef, maxContentHeight, makeNextPage) {
    const codeEl = preEl.querySelector('code');
    const codeClass = codeEl ? codeEl.className : '';
    const fullText = preEl.textContent || '';
    const lines = fullText.replace(/\n$/, '').split('\n');

    const probePre = document.createElement('pre');
    const probeCode = document.createElement('code');
    probeCode.className = codeClass;
    probeCode.textContent = 'Ag한글';
    probePre.appendChild(probeCode);
    dom.splitProbe.innerHTML = '';
    dom.splitProbe.appendChild(probePre);
    const cs = window.getComputedStyle(probePre);
    const padY = (parseFloat(cs.paddingTop) || 12) + (parseFloat(cs.paddingBottom) || 12);
    const lh = parseFloat(cs.lineHeight) || 18;
    const preMargin = (parseFloat(cs.marginTop) || 0) + (parseFloat(cs.marginBottom) || 0) + 4;

    let lineIdx = 0;
    while (lineIdx < lines.length) {
      let avail = maxContentHeight - currentRef.page.usedHeight - padY - preMargin;
      if (avail < lh * 2 && currentRef.page.blockCount > 0) {
        currentRef.page = makeNextPage();
        avail = maxContentHeight - padY - preMargin;
      }

      const chunkLines = [];
      let estH = 0;

      while (lineIdx < lines.length) {
        const candidate = lines[lineIdx];
        probeCode.textContent = chunkLines.concat(candidate).join('\n');
        const measured = probePre.getBoundingClientRect().height;
        if (chunkLines.length > 0 && currentRef.page.usedHeight + measured + preMargin > maxContentHeight) {
          break;
        }
        chunkLines.push(candidate);
        estH = measured;
        lineIdx += 1;
        if (measured > avail + padY) {
          break;
        }
      }

      const preChunk = document.createElement('pre');
      const codeChunk = document.createElement('code');
      if (codeClass) codeChunk.className = codeClass;
      codeChunk.textContent = chunkLines.join('\n');
      preChunk.appendChild(codeChunk);

      currentRef.page.content.appendChild(preChunk);
      currentRef.page.usedHeight += estH + preMargin;
      currentRef.page.blockCount += 1;

      if (lineIdx < lines.length) {
        currentRef.page = makeNextPage();
      }
    }
    dom.splitProbe.innerHTML = '';
  }

  function paginateA4(html, theme) {
    const gen = ++paginationGeneration;
    if (!theme) return;

    const geom = resolvePageGeometry(state && state.settings, theme);
    applyPageGeometry(geom);
    applyLayoutFontScale(
      state && state.settings ? state.settings.layout_font_scale_percent : 100
    );

    const footerReservePx = measureMmToPx(11);
    const maxContentHeight = Math.max(120, measureMmToPx(geom.contentHeightMm) - footerReservePx);
    const captionSuffix = `${geom.shortLabel} (${fmtMm(geom.widthMm)}×${fmtMm(geom.heightMm)} mm)`;

    dom.measureSandbox.style.width = `${geom.contentWidthMm}mm`;
    dom.measureContent.innerHTML = html || '';
    renderMathInContainer(dom.measureContent);

    const sourceNodes = Array.from(dom.measureContent.children);
    const heights = sourceNodes.map((el) => getBlockOuterHeight(el));

    if (sourceNodes.length === 0) {
      dom.layoutView.innerHTML = '';
      const single = createSheetEntry(1);
      single.footer.textContent = '1 / 1';
      single.caption.textContent = `PAGE 1 / 1 · ${captionSuffix}`;
      dom.layoutView.appendChild(single.wrapper);
      pageCount = 1;
      updateStatusBar();
      return;
    }

    const pages = [];
    function makeNextPage() {
      const entry = createSheetEntry(pages.length + 1);
      pages.push(entry);
      return entry;
    }

    const currentRef = { page: makeNextPage() };

    for (let i = 0; i < sourceNodes.length; i++) {
      const el = sourceNodes[i];
      const h = heights[i];

      if (isPageBreakEl(el)) {
        if (currentRef.page.blockCount > 0) {
          currentRef.page = makeNextPage();
        }
        continue;
      }

      if (isHeadingEl(el) && currentRef.page.blockCount > 0) {
        const nextEl = sourceNodes[i + 1];
        if (nextEl && !isPageBreakEl(nextEl)) {
          const nextPeekHeight = Math.min(heights[i + 1] || 48, 130);
          if (currentRef.page.usedHeight + h + nextPeekHeight > maxContentHeight) {
            currentRef.page = makeNextPage();
          }
        }
      }

      if (el.tagName === 'TABLE' && currentRef.page.usedHeight + h > maxContentHeight) {
        splitTableAcrossPages(el, pages, currentRef, maxContentHeight, makeNextPage);
        continue;
      }

      if (el.tagName === 'PRE' && h > maxContentHeight * 0.72 && currentRef.page.usedHeight + h > maxContentHeight) {
        splitPreAcrossPages(el, currentRef, maxContentHeight, makeNextPage);
        continue;
      }

      if (currentRef.page.blockCount > 0 && currentRef.page.usedHeight + h > maxContentHeight) {
        currentRef.page = makeNextPage();
      }

      currentRef.page.content.appendChild(el.cloneNode(true));
      currentRef.page.usedHeight += h;
      currentRef.page.blockCount += 1;
    }

    while (pages.length > 1 && pages[pages.length - 1].blockCount === 0) {
      pages.pop();
    }

    const total = pages.length;
    const frag = document.createDocumentFragment();
    for (let idx = 0; idx < total; idx++) {
      const p = pages[idx];
      p.footer.textContent = `${idx + 1} / ${total}`;
      p.caption.textContent = `PAGE ${idx + 1} / ${total} · ${captionSuffix}`;
      frag.appendChild(p.wrapper);
    }

    dom.layoutView.innerHTML = '';
    dom.layoutView.appendChild(frag);
    dom.measureContent.innerHTML = '';
    pageCount = total;
    updateStatusBar();

    if (!katexFontsReady && dom.layoutView.querySelector('.katex') && document.fonts && document.fonts.ready) {
      document.fonts.ready.then(() => {
        katexFontsReady = true;
        if (gen === paginationGeneration && state && state.active_tab) {
          paginateA4(state.active_tab.rendered_html, state.active_theme);
          if (searchOpen && searchQuery) {
            runSearch(searchQuery, false);
          }
        }
      });
    }

    const imgs = Array.from(dom.layoutView.querySelectorAll('img'));
    let pending = 0;
    imgs.forEach((img) => {
      if (!img.complete) {
        pending += 1;
        const done = () => {
          pending -= 1;
          if (pending === 0 && gen === paginationGeneration && state && state.active_tab) {
            paginateA4(state.active_tab.rendered_html, state.active_theme);
            if (searchOpen && searchQuery) {
              runSearch(searchQuery, false);
            }
          }
        };
        img.addEventListener('load', done, { once: true });
        img.addEventListener('error', done, { once: true });
      }
    });

    if (searchOpen && searchQuery) {
      runSearch(searchQuery, false);
    }
  }

  window.__graphiteRepaginateNow = function () {
    if (state && state.active_tab) {
      paginateA4(state.active_tab.rendered_html, state.active_theme);
    }
  };

  // ======================== Ctrl+F Document Search ========================

  function clearSearchHighlights() {
    const marks = document.querySelectorAll('mark.search-hit');
    marks.forEach((mark) => {
      const parent = mark.parentNode;
      if (!parent) return;
      parent.replaceChild(document.createTextNode(mark.textContent || ''), mark);
      parent.normalize();
    });
    searchHits = [];
    searchActiveIndex = -1;
    dom.searchCount.textContent = '0 / 0';
  }

  function getActiveSearchRoots() {
    if (!state || !state.active_tab || state.active_tab.edit_mode === 'editing') {
      return [];
    }
    if (state.view_mode === 'layout_a4') {
      return Array.from(dom.layoutView.querySelectorAll('.a4-sheet-content'));
    }
    return [dom.notepadArticle];
  }

  function runSearch(query, scrollToFirst) {
    clearSearchHighlights();
    searchQuery = query;
    const trimmed = query.trim();
    if (!trimmed) return;

    const needle = trimmed.toLowerCase();
    const roots = getActiveSearchRoots();
    const found = [];

    for (const root of roots) {
      const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
        acceptNode(node) {
          if (!node.nodeValue || !node.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
          const p = node.parentElement;
          if (!p) return NodeFilter.FILTER_REJECT;
          if (p.tagName === 'SCRIPT' || p.tagName === 'STYLE' || p.classList.contains('search-hit')) {
            return NodeFilter.FILTER_REJECT;
          }
          if (p.closest && p.closest('.katex')) {
            return NodeFilter.FILTER_REJECT;
          }
          return NodeFilter.FILTER_ACCEPT;
        },
      });

      const textNodes = [];
      let current;
      while ((current = walker.nextNode())) {
        textNodes.push(current);
      }

      for (const textNode of textNodes) {
        const text = textNode.nodeValue;
        const lowerText = text.toLowerCase();
        let startIdx = 0;
        let matchIdx = lowerText.indexOf(needle, startIdx);
        if (matchIdx === -1) continue;

        const frag = document.createDocumentFragment();
        while (matchIdx !== -1) {
          if (matchIdx > startIdx) {
            frag.appendChild(document.createTextNode(text.slice(startIdx, matchIdx)));
          }
          const mark = document.createElement('mark');
          mark.className = 'search-hit';
          mark.textContent = text.slice(matchIdx, matchIdx + trimmed.length);
          frag.appendChild(mark);
          found.push(mark);

          startIdx = matchIdx + trimmed.length;
          matchIdx = lowerText.indexOf(needle, startIdx);
        }
        if (startIdx < text.length) {
          frag.appendChild(document.createTextNode(text.slice(startIdx)));
        }
        textNode.parentNode.replaceChild(frag, textNode);
      }
    }

    searchHits = found;
    if (searchHits.length > 0) {
      searchActiveIndex = 0;
      highlightActiveSearchHit(scrollToFirst);
    } else {
      dom.searchCount.textContent = '0 / 0';
    }
  }

  function highlightActiveSearchHit(shouldScroll) {
    searchHits.forEach((m) => m.classList.remove('active-hit'));
    if (searchHits.length === 0 || searchActiveIndex < 0) {
      dom.searchCount.textContent = '0 / 0';
      return;
    }
    const hit = searchHits[searchActiveIndex];
    hit.classList.add('active-hit');
    dom.searchCount.textContent = `${searchActiveIndex + 1} / ${searchHits.length}`;
    if (shouldScroll) {
      hit.scrollIntoView({ behavior: 'smooth', block: 'center' });
    }
  }

  function stepSearch(delta) {
    if (searchHits.length === 0) return;
    searchActiveIndex = (searchActiveIndex + delta + searchHits.length) % searchHits.length;
    highlightActiveSearchHit(true);
  }

  function openSearchBar() {
    searchOpen = true;
    dom.searchBar.classList.remove('hidden');
    dom.btnSearch.classList.add('active');
    dom.searchInput.focus();
    dom.searchInput.select();
    if (dom.searchInput.value) {
      runSearch(dom.searchInput.value, true);
    }
  }

  function closeSearchBar() {
    searchOpen = false;
    dom.searchBar.classList.add('hidden');
    dom.btnSearch.classList.remove('active');
    clearSearchHighlights();
  }

  // ======================== TOC Drawer Rendering ========================

  function renderToc(entries) {
    const t = tr();
    dom.tocList.innerHTML = '';
    if (!entries || entries.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'toc-empty';
      empty.textContent = t.tocEmpty;
      dom.tocList.appendChild(empty);
      return;
    }

    const frag = document.createDocumentFragment();
    for (const entry of entries) {
      const btn = document.createElement('button');
      btn.className = `toc-item toc-level-${entry.level}`;
      btn.textContent = entry.text;
      btn.title = entry.text;
      btn.addEventListener('click', () => jumpToHeading(entry.id));
      frag.appendChild(btn);
    }
    dom.tocList.appendChild(frag);
  }

  function jumpToHeading(id) {
    if (!state) return;
    const container = state.view_mode === 'layout_a4' ? dom.layoutView : dom.notepadArticle;
    const target = container.querySelector(`#${CSS.escape(id)}`);
    if (!target) return;
    target.scrollIntoView({ behavior: 'smooth', block: 'start' });
    target.classList.remove('toc-pulse');
    void target.offsetWidth;
    target.classList.add('toc-pulse');
  }
  window.__graphiteJumpToHeading = jumpToHeading;

  // ======================== Tab Strip & Theme Dropdowns ========================

  function renderTabs(tabs, activeId) {
    const t = tr();
    dom.tabList.innerHTML = '';
    const frag = document.createDocumentFragment();

    for (const tab of tabs) {
      const item = document.createElement('div');
      item.className = `tab-item${tab.id === activeId ? ' active' : ''}`;
      item.setAttribute('role', 'tab');
      item.setAttribute('aria-selected', tab.id === activeId ? 'true' : 'false');
      item.title = tab.file_path || tab.title;

      if (tab.is_dirty) {
        const dot = document.createElement('span');
        dot.className = 'tab-dirty-dot';
        dot.title = t.tabDirtyTitle;
        item.appendChild(dot);
      } else if (tab.externally_modified) {
        const dot = document.createElement('span');
        dot.className = 'tab-ext-dot';
        dot.title = t.tabExtTitle;
        item.appendChild(dot);
      }

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = tab.title;
      item.appendChild(title);

      const close = document.createElement('button');
      close.className = 'tab-close';
      close.textContent = '×';
      close.title = t.tabCloseTitle;
      close.addEventListener('click', (e) => {
        e.stopPropagation();
        flushDraftNow();
        sendIpc({ type: 'close_tab', id: tab.id });
      });
      item.appendChild(close);

      item.addEventListener('click', () => {
        if (tab.id !== activeId) {
          flushDraftNow();
          sendIpc({ type: 'select_tab', id: tab.id });
        }
      });

      frag.appendChild(item);
    }

    dom.tabList.appendChild(frag);
  }

  function populateThemeSelect(selectEl, themes, activeThemeId) {
    selectEl.innerHTML = '';
    for (const theme of themes) {
      const opt = document.createElement('option');
      opt.value = theme.id;
      opt.textContent = theme.name;
      opt.title = theme.description;
      selectEl.appendChild(opt);
    }
    selectEl.value = activeThemeId;
  }

  function updateLiveDirtyUi() {
    if (!state || !state.active_tab || state.active_tab.edit_mode !== 'editing') return;
    const t = tr();
    const tab = state.active_tab;
    const isDirty = dom.editorTextarea.value !== tab.disk_content;
    tab.is_dirty = isDirty;

    const summary = state.tabs.find((s) => s.id === tab.id);
    if (summary) summary.is_dirty = isDirty;

    dom.statusModePill.textContent = isDirty ? t.statusEditingDirty : t.statusEditing;
    dom.statusModePill.classList.add('editing');

    const activeItem = dom.tabList.querySelector('.tab-item.active');
    if (activeItem) {
      let dirtyDot = activeItem.querySelector('.tab-dirty-dot');
      if (isDirty && !dirtyDot) {
        dirtyDot = document.createElement('span');
        dirtyDot.className = 'tab-dirty-dot';
        dirtyDot.title = t.tabDirtyTitle;
        activeItem.insertBefore(dirtyDot, activeItem.firstChild);
      } else if (!isDirty && dirtyDot) {
        dirtyDot.remove();
      }
    }
  }

  function cycleTab(delta) {
    if (!state || !state.tabs || state.tabs.length < 2 || !state.active_tab) return;
    const idx = state.tabs.findIndex((t) => t.id === state.active_tab.id);
    if (idx === -1) return;
    const nextIdx = (idx + delta + state.tabs.length) % state.tabs.length;
    flushDraftNow();
    sendIpc({ type: 'select_tab', id: state.tabs[nextIdx].id });
  }

  function updateEditorStats() {
    const val = dom.editorTextarea.value;
    const lines = val ? val.split('\n').length : 1;
    dom.editorStats.textContent = tr().editorStats(lines, val.length);
  }

  function updateStatusBar() {
    if (!state || !state.active_tab) return;
    const t = tr();
    const tab = state.active_tab;

    if (tab.edit_mode === 'editing') {
      dom.statusModePill.textContent = tab.is_dirty ? t.statusEditingDirty : t.statusEditing;
      dom.statusModePill.classList.add('editing');
    } else {
      dom.statusModePill.textContent = t.statusReadOnly;
      dom.statusModePill.classList.remove('editing');
    }

    dom.statusFilePath.textContent = tab.file_path || `${tab.title}${t.statusBuiltinSuffix}`;
    dom.statusFilePath.title = tab.file_path || tab.title;

    if (state.view_mode === 'layout_a4') {
      const geom = resolvePageGeometry(state.settings, state.active_theme);
      dom.statusLayoutInfo.textContent = t.statusLayout(geom.shortLabel, pageCount);
    } else {
      dom.statusLayoutInfo.textContent = t.statusNotepad;
    }

    dom.statusThemeInfo.textContent = state.active_theme ? state.active_theme.name : '';
    if (state.view_mode === 'layout_a4') {
      const fontPct =
        state.settings && Number.isFinite(Number(state.settings.layout_font_scale_percent))
          ? Math.max(FONT_SCALE_MIN, Math.min(FONT_SCALE_MAX, Math.round(Number(state.settings.layout_font_scale_percent))))
          : 100;
      dom.statusZoomInfo.textContent = t.statusZoomLayout(tab.zoom_percent, fontPct);
    } else {
      dom.statusZoomInfo.textContent = `${tab.zoom_percent}%`;
    }
  }

  // ======================== Main State Receiver ========================

  window.__graphiteReceiveState = function (snapshot) {
    if (!snapshot || !snapshot.active_tab) return;

    const prevMode = state ? state.view_mode : null;
    const prevTabId = state && state.active_tab ? state.active_tab.id : null;
    const prevLang = state ? state.resolved_lang : null;
    state = snapshot;

    const lang = snapshot.resolved_lang || 'ko';
    const t = tr();
    const tab = snapshot.active_tab;
    dom.body.dataset.mode = snapshot.view_mode;
    dom.body.dataset.edit = tab.edit_mode;

    dom.optVersionBadge.textContent = `v${snapshot.app_version || '1.0.5'}`;
    dom.optEditionPill.textContent = snapshot.is_portable ? t.optPortable : t.optInstalled;
    dom.optEditionPill.title = snapshot.settings_path || '';

    applyI18n(lang);
    updateFolderNavUi(tab.folder_nav);

    // Mode toggle buttons
    dom.btnModeNotepad.classList.toggle('active', snapshot.view_mode === 'notepad');
    dom.btnModeLayout.classList.toggle('active', snapshot.view_mode === 'layout_a4');

    // Edit buttons (strict Read-Only vs Editing invariant!)
    const isEditing = tab.edit_mode === 'editing';
    dom.btnEnterEdit.classList.toggle('hidden', isEditing);
    dom.editActiveGroup.classList.toggle('hidden', !isEditing);
    dom.editorView.classList.toggle('hidden', !isEditing);

    // TOC drawer
    dom.tocDrawer.classList.toggle('hidden', !snapshot.toc_open);
    dom.btnToc.classList.toggle('active', snapshot.toc_open);

    // Fullscreen button label
    dom.btnFullscreen.classList.toggle('active', snapshot.fullscreen);
    dom.btnFullscreen.textContent = snapshot.fullscreen ? t.exitFullscreen : t.fullscreen;

    // External change banner
    if (!tab.externally_modified) {
      bannerDismissedForTab.delete(tab.id);
    }
    const showBanner = tab.externally_modified && !bannerDismissedForTab.has(tab.id);
    dom.externalBanner.classList.toggle('hidden', !showBanner);

    renderTabs(snapshot.tabs, tab.id);
    if (prevLang !== lang || dom.themeSelect.children.length !== snapshot.themes.length) {
      populateThemeSelect(dom.themeSelect, snapshot.themes, snapshot.theme_id);
      populateThemeSelect(dom.optTheme, snapshot.themes, snapshot.theme_id);
    } else {
      dom.themeSelect.value = snapshot.theme_id;
      dom.optTheme.value = snapshot.theme_id;
    }

    if (snapshot.settings) {
      applySettingsToDom(snapshot.settings);
    }
    applyTheme(snapshot.active_theme);
    const geom = resolvePageGeometry(snapshot.settings, snapshot.active_theme);
    applyPageGeometry(geom);
    applyZoom(snapshot.view_mode, tab.zoom_percent);

    // Populate editor textarea when entering editing or switching edited tab
    if (isEditing && (lastEditorTabId !== tab.id || dom.editorTextarea.dataset.loaded !== '1')) {
      dom.editorTextarea.value = tab.draft_content;
      lastDraftSynced = tab.draft_content;
      lastEditorTabId = tab.id;
      dom.editorTextarea.dataset.loaded = '1';
      updateEditorStats();
      dom.editorTextarea.focus();
    } else if (!isEditing) {
      dom.editorTextarea.dataset.loaded = '0';
      lastEditorTabId = null;
    }

    const mathEnabled = snapshot.settings ? snapshot.settings.enable_tex_math !== false : true;
    const fontScalePct =
      snapshot.settings && Number.isFinite(Number(snapshot.settings.layout_font_scale_percent))
        ? Math.round(Number(snapshot.settings.layout_font_scale_percent))
        : 100;
    const geomKey = `${geom.preset}|${geom.widthMm}x${geom.heightMm}|${geom.marginTopMm},${geom.marginRightMm},${geom.marginBottomMm},${geom.marginLeftMm}|math:${mathEnabled}|fs:${fontScalePct}`;
    const renderKey = `${tab.id}|${snapshot.theme_id}|${geomKey}|${tab.rendered_html.length}|${hashQuick(tab.rendered_html)}`;
    const contentChanged = renderKey !== lastRenderedKey;
    if (contentChanged) {
      lastRenderedKey = renderKey;
      dom.notepadArticle.innerHTML = tab.rendered_html;
      renderMathInContainer(dom.notepadArticle);
      renderToc(tab.toc);
      paginateA4(tab.rendered_html, snapshot.active_theme);
    } else if (prevMode !== snapshot.view_mode && snapshot.view_mode === 'layout_a4') {
      paginateA4(tab.rendered_html, snapshot.active_theme);
    } else if (prevLang !== lang) {
      renderToc(tab.toc);
    }

    if ((prevTabId !== tab.id || contentChanged) && !isEditing) {
      requestAnimationFrame(() => {
        const maxScroll = dom.viewport.scrollHeight - dom.viewport.clientHeight;
        if (maxScroll > 0) {
          dom.viewport.scrollTop = Math.round(maxScroll * (tab.scroll_ratio || 0));
        } else {
          dom.viewport.scrollTop = 0;
        }
      });
    }

    if (searchOpen && searchQuery && (prevMode !== snapshot.view_mode || contentChanged)) {
      requestAnimationFrame(() => runSearch(searchQuery, false));
    }

    updateStatusBar();
  };

  function hashQuick(str) {
    let h = 2166136261;
    for (let i = 0; i < str.length; i += Math.max(1, Math.floor(str.length / 256))) {
      h ^= str.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return (h >>> 0).toString(16);
  }

  // ======================== Toast Notifications ========================

  window.__graphiteToast = function (level, message) {
    const el = document.createElement('div');
    el.className = `toast ${level || 'info'}`;
    el.textContent = message;
    dom.toastContainer.appendChild(el);
    setTimeout(() => {
      el.style.transition = 'opacity 0.25s ease, transform 0.25s ease';
      el.style.opacity = '0';
      el.style.transform = 'translateY(8px)';
      setTimeout(() => el.remove(), 260);
    }, 3200);
  };

  // ======================== Zoom Helpers ========================

  function stepZoom(delta) {
    if (!state || !state.active_tab) return;
    const next = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, state.active_tab.zoom_percent + delta));
    state.active_tab.zoom_percent = next;
    applyZoom(state.view_mode, next);
    sendIpc({ type: 'set_zoom', percent: next });
  }

  function resetZoom() {
    if (!state || !state.active_tab) return;
    state.active_tab.zoom_percent = 100;
    applyZoom(state.view_mode, 100);
    sendIpc({ type: 'reset_zoom' });
  }

  function stepFontScale(delta) {
    if (!state || !state.settings) return;
    const cur = Number(state.settings.layout_font_scale_percent) || 100;
    const next = Math.max(FONT_SCALE_MIN, Math.min(FONT_SCALE_MAX, cur + delta));
    state.settings.layout_font_scale_percent = next;
    applyLayoutFontScale(next);
    dom.optLayoutFontScale.value = String(next);
    dom.optLayoutFontScaleVal.textContent = `${next}%`;
    sendIpc({ type: 'set_layout_font_scale', percent: next });
  }

  function resetFontScale() {
    if (!state || !state.settings) return;
    state.settings.layout_font_scale_percent = 100;
    applyLayoutFontScale(100);
    dom.optLayoutFontScale.value = '100';
    dom.optLayoutFontScaleVal.textContent = '100%';
    sendIpc({ type: 'reset_layout_font_scale' });
  }

  // ======================== Print Pipeline ========================

  function triggerPrint() {
    if (!state || !state.active_tab) return;
    if (state.active_tab.edit_mode === 'editing' && state.active_tab.is_dirty) {
      window.__graphiteToast('info', tr().toastPrintUnsaved);
    }
    if (searchOpen) {
      clearSearchHighlights();
    }
    paginateA4(state.active_tab.rendered_html, state.active_theme);
    requestAnimationFrame(() => {
      sendIpc({ type: 'print_document' });
      if (searchOpen && searchQuery) {
        setTimeout(() => runSearch(searchQuery, false), 400);
      }
    });
  }

  // ======================== Event Wiring ========================

  dom.btnTabOpen.addEventListener('click', () => sendIpc({ type: 'open_files_dialog' }));
  dom.btnOpen.addEventListener('click', () => sendIpc({ type: 'open_files_dialog' }));
  dom.btnTabNew.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'new_tab' });
  });
  dom.btnToc.addEventListener('click', () => sendIpc({ type: 'toggle_toc' }));
  dom.btnTocClose.addEventListener('click', () => sendIpc({ type: 'toggle_toc' }));
  dom.btnReload.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'reload_tab' });
  });
  dom.btnBannerReload.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'reload_tab' });
  });
  dom.btnBannerDismiss.addEventListener('click', () => {
    if (state && state.active_tab) {
      bannerDismissedForTab.add(state.active_tab.id);
    }
    dom.externalBanner.classList.add('hidden');
  });
  dom.btnPrint.addEventListener('click', triggerPrint);
  dom.btnFolderPrev.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'navigate_folder', delta: -1 });
  });
  dom.btnFolderNext.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'navigate_folder', delta: 1 });
  });
  dom.btnUrlClose.addEventListener('click', closeUrlConfirmModal);
  dom.btnUrlCancel.addEventListener('click', closeUrlConfirmModal);
  dom.urlConfirmModal.addEventListener('click', (e) => {
    if (e.target === dom.urlConfirmModal) closeUrlConfirmModal();
  });
  dom.btnUrlOpen.addEventListener('click', () => {
    const url = pendingExternalUrl;
    closeUrlConfirmModal();
    if (url) {
      sendIpc({ type: 'open_external_url', url });
    }
  });

  dom.btnModeNotepad.addEventListener('click', () => sendIpc({ type: 'set_view_mode', mode: 'notepad' }));
  dom.btnModeLayout.addEventListener('click', () => sendIpc({ type: 'set_view_mode', mode: 'layout_a4' }));
  dom.btnComfortableWidth.addEventListener('click', () => sendIpc({ type: 'toggle_comfortable_width' }));
  dom.themeSelect.addEventListener('change', (e) => sendIpc({ type: 'set_theme', theme_id: e.target.value }));

  dom.btnZoomOut.addEventListener('click', () => stepZoom(-ZOOM_STEP));
  dom.btnZoomIn.addEventListener('click', () => stepZoom(ZOOM_STEP));
  dom.btnZoomReset.addEventListener('click', resetZoom);

  dom.btnFontScaleOut.addEventListener('click', () => stepFontScale(-FONT_SCALE_STEP));
  dom.btnFontScaleIn.addEventListener('click', () => stepFontScale(FONT_SCALE_STEP));
  dom.btnFontScaleReset.addEventListener('click', resetFontScale);

  dom.btnSearch.addEventListener('click', () => (searchOpen ? closeSearchBar() : openSearchBar()));
  dom.btnSearchClose.addEventListener('click', closeSearchBar);
  dom.btnSearchNext.addEventListener('click', () => stepSearch(1));
  dom.btnSearchPrev.addEventListener('click', () => stepSearch(-1));
  dom.searchInput.addEventListener('input', (e) => runSearch(e.target.value, true));
  dom.searchInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      stepSearch(e.shiftKey ? -1 : 1);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      closeSearchBar();
    }
  });

  dom.btnEnterEdit.addEventListener('click', () => sendIpc({ type: 'enter_edit_mode' }));
  dom.btnSave.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'save_tab' });
  });
  dom.btnExitEdit.addEventListener('click', () => {
    flushDraftNow();
    sendIpc({ type: 'exit_edit_mode' });
  });
  dom.btnFullscreen.addEventListener('click', () => sendIpc({ type: 'toggle_fullscreen' }));

  // Options modal wiring
  dom.btnOptions.addEventListener('click', () => (optionsOpen ? closeOptionsModal() : openOptionsModal()));
  dom.btnOptionsClose.addEventListener('click', closeOptionsModal);
  dom.btnOptionsDone.addEventListener('click', closeOptionsModal);
  dom.optionsModal.addEventListener('click', (e) => {
    if (e.target === dom.optionsModal) closeOptionsModal();
  });
  dom.btnOptionsReset.addEventListener('click', () => sendIpc({ type: 'reset_settings' }));

  dom.optLangCards.forEach((btn) => {
    btn.addEventListener('click', () => commitSettingsPatch({ language: btn.dataset.lang }));
  });
  dom.optDefaultMode.addEventListener('change', (e) =>
    commitSettingsPatch({ default_view_mode: e.target.value })
  );
  dom.optTheme.addEventListener('change', (e) =>
    commitSettingsPatch({ theme_id: e.target.value })
  );
  dom.optDefaultZoom.addEventListener('input', (e) => {
    dom.optDefaultZoomVal.textContent = `${e.target.value}%`;
  });
  dom.optDefaultZoom.addEventListener('change', (e) =>
    commitSettingsPatch({ default_zoom_percent: parseInt(e.target.value, 10) || 100 })
  );
  dom.optComfortableWidth.addEventListener('change', (e) =>
    commitSettingsPatch({ use_comfortable_width: e.target.checked })
  );
  dom.optTocStartup.addEventListener('change', (e) =>
    commitSettingsPatch({ open_toc_on_startup: e.target.checked })
  );
  dom.optCtrlZoom.addEventListener('change', (e) =>
    commitSettingsPatch({ allow_ctrl_zoom_without_shift: e.target.checked })
  );
  dom.optTexMath.addEventListener('change', (e) =>
    commitSettingsPatch({ enable_tex_math: e.target.checked })
  );
  dom.optPaperPreset.addEventListener('change', (e) => {
    const key = e.target.value;
    const preset = PAPER_PRESETS[key];
    if (preset && preset.w != null) {
      commitSettingsPatch({
        paper_preset: key,
        paper_width_mm: preset.w,
        paper_height_mm: preset.h,
      });
    } else {
      const w = cleanMm(dom.optPaperWidth.value, 210, PAPER_MIN_MM, PAPER_MAX_MM);
      const h = cleanMm(dom.optPaperHeight.value, 297, PAPER_MIN_MM, PAPER_MAX_MM);
      commitSettingsPatch({
        paper_preset: 'custom',
        paper_width_mm: w,
        paper_height_mm: h,
      });
    }
  });
  function commitCustomPaperDims() {
    const w = cleanMm(dom.optPaperWidth.value, 210, PAPER_MIN_MM, PAPER_MAX_MM);
    const h = cleanMm(dom.optPaperHeight.value, 297, PAPER_MIN_MM, PAPER_MAX_MM);
    commitSettingsPatch({
      paper_preset: 'custom',
      paper_width_mm: w,
      paper_height_mm: h,
    });
  }
  dom.optPaperWidth.addEventListener('change', commitCustomPaperDims);
  dom.optPaperHeight.addEventListener('change', commitCustomPaperDims);
  dom.btnPaperSwap.addEventListener('click', () => {
    const w = cleanMm(dom.optPaperWidth.value, 210, PAPER_MIN_MM, PAPER_MAX_MM);
    const h = cleanMm(dom.optPaperHeight.value, 297, PAPER_MIN_MM, PAPER_MAX_MM);
    commitSettingsPatch({
      paper_preset: 'custom',
      paper_width_mm: h,
      paper_height_mm: w,
    });
  });
  function readMarginInputs() {
    return {
      margin_top_mm: cleanMm(dom.optMarginTop.value, 20, MARGIN_MIN_MM, MARGIN_MAX_MM),
      margin_bottom_mm: cleanMm(dom.optMarginBottom.value, 20, MARGIN_MIN_MM, MARGIN_MAX_MM),
      margin_left_mm: cleanMm(dom.optMarginLeft.value, 20, MARGIN_MIN_MM, MARGIN_MAX_MM),
      margin_right_mm: cleanMm(dom.optMarginRight.value, 20, MARGIN_MIN_MM, MARGIN_MAX_MM),
    };
  }
  dom.optCustomMargins.addEventListener('change', (e) => {
    if (e.target.checked) {
      commitSettingsPatch(Object.assign({ use_custom_margins: true }, readMarginInputs()));
    } else {
      commitSettingsPatch({ use_custom_margins: false });
    }
  });
  [dom.optMarginTop, dom.optMarginBottom, dom.optMarginLeft, dom.optMarginRight].forEach((input) => {
    input.addEventListener('change', () => {
      commitSettingsPatch(Object.assign({ use_custom_margins: true }, readMarginInputs()));
    });
  });
  dom.optLayoutFontScale.addEventListener('input', (e) => {
    dom.optLayoutFontScaleVal.textContent = `${e.target.value}%`;
  });
  dom.optLayoutFontScale.addEventListener('change', (e) => {
    const val = Math.max(
      FONT_SCALE_MIN,
      Math.min(FONT_SCALE_MAX, parseInt(e.target.value, 10) || 100)
    );
    commitSettingsPatch({ layout_font_scale_percent: val });
  });
  dom.optPageNumbers.addEventListener('change', (e) =>
    commitSettingsPatch({ show_a4_page_numbers: e.target.checked })
  );
  dom.optPrintWhite.addEventListener('change', (e) =>
    commitSettingsPatch({ force_white_paper_on_print: e.target.checked })
  );
  dom.optNotepadPb.addEventListener('change', (e) =>
    commitSettingsPatch({ show_pagebreak_hint_in_notepad: e.target.checked })
  );
  dom.optConfirmDiscard.addEventListener('change', (e) =>
    commitSettingsPatch({ confirm_unsaved_discard: e.target.checked })
  );
  dom.optWatchExt.addEventListener('change', (e) =>
    commitSettingsPatch({ watch_external_changes: e.target.checked })
  );
  dom.optTabSize.addEventListener('change', (e) =>
    commitSettingsPatch({ editor_tab_size: parseInt(e.target.value, 10) === 2 ? 2 : 4 })
  );
  dom.optWordWrap.addEventListener('change', (e) =>
    commitSettingsPatch({ editor_word_wrap: e.target.checked })
  );

  // Editor draft live sync (strictly in-memory on Rust side, never auto-saved!)
  dom.editorTextarea.addEventListener('input', () => {
    updateEditorStats();
    updateLiveDirtyUi();
    if (draftTimer) clearTimeout(draftTimer);
    draftTimer = setTimeout(flushDraftNow, 80);
  });

  dom.editorTextarea.addEventListener('keydown', (e) => {
    if (e.key === 'Tab' && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      const spaces = state && state.settings && state.settings.editor_tab_size === 2 ? '  ' : '    ';
      const ta = dom.editorTextarea;
      const start = ta.selectionStart;
      const end = ta.selectionEnd;
      ta.value = ta.value.slice(0, start) + spaces + ta.value.slice(end);
      ta.selectionStart = ta.selectionEnd = start + spaces.length;
      updateEditorStats();
      updateLiveDirtyUi();
      if (draftTimer) clearTimeout(draftTimer);
      draftTimer = setTimeout(flushDraftNow, 80);
    }
  });

  // Scroll ratio sync for F5 reload preservation
  dom.viewport.addEventListener(
    'scroll',
    () => {
      if (scrollTimer) clearTimeout(scrollTimer);
      scrollTimer = setTimeout(() => {
        const maxScroll = dom.viewport.scrollHeight - dom.viewport.clientHeight;
        const ratio = maxScroll > 0 ? dom.viewport.scrollTop / maxScroll : 0;
        sendIpc({ type: 'update_scroll_ratio', ratio });
      }, 160);
    },
    { passive: true }
  );

  function isZoomGestureAllowed(ctrlKey, shiftKey) {
    if (!ctrlKey) return false;
    if (shiftKey) return true;
    return !state || !state.settings || state.settings.allow_ctrl_zoom_without_shift !== false;
  }

  // Dual-Shortcut Mode-Aware Zoom
  window.addEventListener(
    'wheel',
    (e) => {
      if (isZoomGestureAllowed(e.ctrlKey, e.shiftKey)) {
        e.preventDefault();
        stepZoom(e.deltaY < 0 ? ZOOM_STEP : -ZOOM_STEP);
      }
    },
    { passive: false, capture: true }
  );

  // Global Keyboard Shortcuts
  window.addEventListener(
    'keydown',
    (e) => {
      const key = e.key;
      const code = e.code;

      if (key === 'F11') {
        e.preventDefault();
        sendIpc({ type: 'toggle_fullscreen' });
        return;
      }

      if (key === 'F5') {
        e.preventDefault();
        flushDraftNow();
        sendIpc({ type: 'reload_tab' });
        return;
      }

      if (key === 'Escape') {
        if (urlConfirmOpen) {
          e.preventDefault();
          closeUrlConfirmModal();
          return;
        }
        if (optionsOpen) {
          e.preventDefault();
          closeOptionsModal();
          return;
        }
        if (searchOpen) {
          e.preventDefault();
          closeSearchBar();
          return;
        }
        if (state && state.fullscreen) {
          e.preventDefault();
          sendIpc({ type: 'toggle_fullscreen' });
          return;
        }
      }

      // Alt + Left/Right: Natural-order sibling traversal in same folder
      if (e.altKey && !e.ctrlKey && !e.shiftKey) {
        const isEditing = state && state.active_tab && state.active_tab.edit_mode === 'editing';
        if (!isEditing && key === 'ArrowLeft') {
          e.preventDefault();
          flushDraftNow();
          sendIpc({ type: 'navigate_folder', delta: -1 });
          return;
        }
        if (!isEditing && key === 'ArrowRight') {
          e.preventDefault();
          flushDraftNow();
          sendIpc({ type: 'navigate_folder', delta: 1 });
          return;
        }
      }

      if (!e.ctrlKey || e.altKey) return;

      // Ctrl+,: Toggle Options modal
      if (!e.shiftKey && (key === ',' || code === 'Comma')) {
        e.preventDefault();
        optionsOpen ? closeOptionsModal() : openOptionsModal();
        return;
      }

      // Ctrl+Tab / Ctrl+Shift+Tab: cycle open file tabs
      if (key === 'Tab') {
        e.preventDefault();
        cycleTab(e.shiftKey ? -1 : 1);
        return;
      }

      if (isZoomGestureAllowed(e.ctrlKey, e.shiftKey)) {
        if (key === '+' || key === '=' || code === 'Equal' || code === 'NumpadAdd') {
          e.preventDefault();
          stepZoom(ZOOM_STEP);
          return;
        }
        if (key === '-' || key === '_' || code === 'Minus' || code === 'NumpadSubtract') {
          e.preventDefault();
          stepZoom(-ZOOM_STEP);
          return;
        }
        if (key === '0' || key === ')' || code === 'Digit0' || code === 'Numpad0') {
          e.preventDefault();
          resetZoom();
          return;
        }
      }

      const lower = key.toLowerCase();

      if (e.shiftKey && lower === 'o') {
        e.preventDefault();
        sendIpc({ type: 'toggle_toc' });
        return;
      }

      if (!e.shiftKey && lower === 'o') {
        e.preventDefault();
        sendIpc({ type: 'open_files_dialog' });
        return;
      }

      if (!e.shiftKey && lower === 'n') {
        e.preventDefault();
        flushDraftNow();
        sendIpc({ type: 'new_tab' });
        return;
      }

      if (!e.shiftKey && lower === 'w') {
        e.preventDefault();
        if (state && state.active_tab) {
          flushDraftNow();
          sendIpc({ type: 'close_tab', id: state.active_tab.id });
        }
        return;
      }

      if (!e.shiftKey && lower === 'f') {
        e.preventDefault();
        openSearchBar();
        return;
      }

      if (!e.shiftKey && lower === 'p') {
        e.preventDefault();
        triggerPrint();
        return;
      }

      if (!e.shiftKey && lower === 's') {
        e.preventDefault();
        if (state && state.active_tab && state.active_tab.edit_mode === 'editing') {
          flushDraftNow();
          sendIpc({ type: 'save_tab' });
        }
        return;
      }

      if (!e.shiftKey && lower === 'r') {
        e.preventDefault();
        flushDraftNow();
        sendIpc({ type: 'reload_tab' });
      }
    },
    true
  );

  // Responsive ResizeObserver
  if (typeof ResizeObserver !== 'undefined') {
    let resizeRaf = null;
    const ro = new ResizeObserver(() => {
      if (resizeRaf) cancelAnimationFrame(resizeRaf);
      resizeRaf = requestAnimationFrame(() => {
        if (!state || !state.active_tab) return;
        const maxScroll = dom.viewport.scrollHeight - dom.viewport.clientHeight;
        if (maxScroll > 0 && dom.viewport.scrollTop > maxScroll) {
          dom.viewport.scrollTop = maxScroll;
        }
      });
    });
    ro.observe(dom.viewport);
  }

  // External file modification polling (respects user option)
  setInterval(() => {
    if (
      state &&
      state.active_tab &&
      state.active_tab.file_path &&
      (!state.settings || state.settings.watch_external_changes !== false)
    ) {
      sendIpc({ type: 'poll_external_changes' });
    }
  }, 2000);

  window.addEventListener('focus', () => {
    if (
      state &&
      state.active_tab &&
      state.active_tab.file_path &&
      (!state.settings || state.settings.watch_external_changes !== false)
    ) {
      sendIpc({ type: 'poll_external_changes' });
    }
  });

  // Safe link interception inside rendered Markdown
  document.addEventListener('click', (e) => {
    const anchor = e.target.closest && e.target.closest('.md-content a[href]');
    if (!anchor) return;
    const href = (anchor.getAttribute('href') || '').trim();
    if (!href) return;
    e.preventDefault();
    if (href.startsWith('#')) {
      jumpToHeading(href.slice(1));
      return;
    }
    if (/^(https?:|mailto:)/i.test(href)) {
      openUrlConfirmModal(href);
      return;
    }
    if (/^(javascript:|vbscript:|data:)/i.test(href)) {
      return;
    }
    flushDraftNow();
    sendIpc({ type: 'open_local_link', href });
  });

  sendIpc({ type: 'ready' });
})();
