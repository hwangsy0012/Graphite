/* ==========================================================================
   Graphite — Embedded UI Controller
   Handles: IPC, Shared Themes, Intelligent A4 Pagination, Dual-Shortcut Zoom,
            Ctrl+F Search, Collapsible TOC, F5 Polling, Edit Draft Sync, Print
   ========================================================================== */
(function () {
  'use strict';

  const ZOOM_MIN = 40;
  const ZOOM_MAX = 300;
  const ZOOM_STEP = 10;

  let state = null;
  let lastRenderedKey = '';
  let lastDraftSynced = '';
  let lastEditorTabId = null;
  let draftTimer = null;
  let scrollTimer = null;
  let bannerDismissedForTab = new Set();
  let pageCount = 1;
  let paginationGeneration = 0;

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
    btnOpen: document.getElementById('btn-open'),
    btnReload: document.getElementById('btn-reload'),
    btnPrint: document.getElementById('btn-print'),
    btnModeNotepad: document.getElementById('btn-mode-notepad'),
    btnModeLayout: document.getElementById('btn-mode-layout'),
    themeSelect: document.getElementById('theme-select'),
    btnZoomOut: document.getElementById('btn-zoom-out'),
    btnZoomReset: document.getElementById('btn-zoom-reset'),
    btnZoomIn: document.getElementById('btn-zoom-in'),
    btnSearch: document.getElementById('btn-search'),
    btnEnterEdit: document.getElementById('btn-enter-edit'),
    editActiveGroup: document.getElementById('edit-active-group'),
    btnSave: document.getElementById('btn-save'),
    btnExitEdit: document.getElementById('btn-exit-edit'),
    btnFullscreen: document.getElementById('btn-fullscreen'),
    externalBanner: document.getElementById('external-banner'),
    btnBannerReload: document.getElementById('btn-banner-reload'),
    btnBannerDismiss: document.getElementById('btn-banner-dismiss'),
    tocDrawer: document.getElementById('toc-drawer'),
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
  };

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
    // Malgun Gothic / Korean fonts have narrower '0' glyphs than average prose; calibrate at 1.18x for crisp Swiss measure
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
    root.setProperty('--theme-a4-margin-top', `${theme.a4_margin_top_mm}mm`);
    root.setProperty('--theme-a4-margin-bottom', `${theme.a4_margin_bottom_mm}mm`);
    root.setProperty('--theme-a4-margin-x', `${theme.a4_margin_x_mm}mm`);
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
    dom.statusZoomInfo.textContent = `${clamped}%`;
  }

  // ======================== Precision A4 Pagination Engine ========================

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
    const rows = tbody ? Array.from(tbody.querySelectorAll(':scope > tr')) : Array.from(tableEl.querySelectorAll('tr'));

    if (rows.length === 0) {
      return;
    }

    const measureShell = document.createElement('table');
    measureShell.className = tableEl.className;
    if (thead) measureShell.appendChild(thead.cloneNode(true));
    const measureBody = document.createElement('tbody');
    measureShell.appendChild(measureBody);

    // Measure header and each row height inside dedicated sibling splitProbe (never clears measureContent!)
    dom.splitProbe.innerHTML = '';
    dom.splitProbe.appendChild(measureShell);
    const liveThead = measureShell.querySelector('thead');
    const theadHeight = liveThead ? liveThead.getBoundingClientRect().height : 0;

    let activeTable = null;
    let activeBody = null;

    function startTableChunk(page) {
      activeTable = document.createElement('table');
      activeTable.className = tableEl.className;
      if (thead) {
        activeTable.appendChild(thead.cloneNode(true));
      }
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
      if (
        activeBody.children.length > 0 &&
        currentRef.page.usedHeight + rh > maxContentHeight
      ) {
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

    // Measure single line height inside dedicated sibling splitProbe (never clears measureContent!)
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

    // Reset sandbox to exact scale 1.0 A4 printable width
    const contentWidthMm = 210 - theme.a4_margin_x_mm * 2;
    const contentHeightMm = 297 - theme.a4_margin_top_mm - theme.a4_margin_bottom_mm;
    const footerReservePx = measureMmToPx(11); // generous clearance for crisp page footer
    const maxContentHeight = Math.max(200, measureMmToPx(contentHeightMm) - footerReservePx);

    dom.measureSandbox.style.width = `${contentWidthMm}mm`;
    dom.measureContent.innerHTML = html || '';

    const sourceNodes = Array.from(dom.measureContent.children);
    const heights = sourceNodes.map((el) => getBlockOuterHeight(el));

    // Guard empty doc
    if (sourceNodes.length === 0) {
      dom.layoutView.innerHTML = '';
      const single = createSheetEntry(1);
      single.footer.textContent = '1 / 1';
      single.caption.textContent = 'PAGE 1 / 1 · A4 (210×297 mm)';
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

      // Orphan Heading Protection: keep H1-H4 attached to its following block
      if (isHeadingEl(el) && currentRef.page.blockCount > 0) {
        const nextEl = sourceNodes[i + 1];
        if (nextEl && !isPageBreakEl(nextEl)) {
          const nextPeekHeight = Math.min(heights[i + 1] || 48, 130);
          if (currentRef.page.usedHeight + h + nextPeekHeight > maxContentHeight) {
            currentRef.page = makeNextPage();
          }
        }
      }

      // Large table splitting with cloned thead
      if (el.tagName === 'TABLE' && currentRef.page.usedHeight + h > maxContentHeight) {
        splitTableAcrossPages(el, pages, currentRef, maxContentHeight, makeNextPage);
        continue;
      }

      // Large code block splitting
      if (el.tagName === 'PRE' && h > maxContentHeight * 0.72 && currentRef.page.usedHeight + h > maxContentHeight) {
        splitPreAcrossPages(el, currentRef, maxContentHeight, makeNextPage);
        continue;
      }

      // Standard block overflow check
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
      p.caption.textContent = `PAGE ${idx + 1} / ${total} · A4 (210×297 mm)`;
      frag.appendChild(p.wrapper);
    }

    dom.layoutView.innerHTML = '';
    dom.layoutView.appendChild(frag);
    dom.measureContent.innerHTML = '';
    pageCount = total;
    updateStatusBar();

    // Watch images in rendered sheets so lazy-decoded local/remote images trigger accurate re-pagination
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

  // Expose helper for automated verification harness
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
    if (!trimmed) {
      return;
    }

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
    dom.tocList.innerHTML = '';
    if (!entries || entries.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'toc-empty';
      empty.textContent = '이 문서에 제목 헤더(# ~ ####)가 없습니다.';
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
    // Force reflow so animation restarts cleanly
    void target.offsetWidth;
    target.classList.add('toc-pulse');
  }

  // ======================== Tab Strip & Status Bar ========================

  function renderTabs(tabs, activeId) {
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
        dot.title = '저장되지 않은 변경 사항 있음';
        item.appendChild(dot);
      } else if (tab.externally_modified) {
        const dot = document.createElement('span');
        dot.className = 'tab-ext-dot';
        dot.title = '외부에서 수정됨 (F5 새로고침)';
        item.appendChild(dot);
      }

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = tab.title;
      item.appendChild(title);

      const close = document.createElement('button');
      close.className = 'tab-close';
      close.textContent = '×';
      close.title = '탭 닫기';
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

  function renderThemeOptions(themes, activeThemeId) {
    if (dom.themeSelect.children.length !== themes.length) {
      dom.themeSelect.innerHTML = '';
      for (const theme of themes) {
        const opt = document.createElement('option');
        opt.value = theme.id;
        opt.textContent = theme.name;
        opt.title = theme.description;
        dom.themeSelect.appendChild(opt);
      }
    }
    dom.themeSelect.value = activeThemeId;
  }

  function updateLiveDirtyUi() {
    if (!state || !state.active_tab || state.active_tab.edit_mode !== 'editing') return;
    const tab = state.active_tab;
    const isDirty = dom.editorTextarea.value !== tab.disk_content;
    tab.is_dirty = isDirty;

    const summary = state.tabs.find((t) => t.id === tab.id);
    if (summary) summary.is_dirty = isDirty;

    dom.statusModePill.textContent = isDirty ? '편집 중 · 미저장' : '편집 중';
    dom.statusModePill.classList.add('editing');

    const activeItem = dom.tabList.querySelector('.tab-item.active');
    if (activeItem) {
      let dirtyDot = activeItem.querySelector('.tab-dirty-dot');
      if (isDirty && !dirtyDot) {
        dirtyDot = document.createElement('span');
        dirtyDot.className = 'tab-dirty-dot';
        dirtyDot.title = '저장되지 않은 변경 사항 있음';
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
    dom.editorStats.textContent = `${lines.toLocaleString()}줄 · ${val.length.toLocaleString()}자`;
  }

  function updateStatusBar() {
    if (!state || !state.active_tab) return;
    const tab = state.active_tab;

    if (tab.edit_mode === 'editing') {
      dom.statusModePill.textContent = tab.is_dirty ? '편집 중 · 미저장' : '편집 중';
      dom.statusModePill.classList.add('editing');
    } else {
      dom.statusModePill.textContent = '읽기 전용';
      dom.statusModePill.classList.remove('editing');
    }

    dom.statusFilePath.textContent = tab.file_path || `${tab.title} (내장/새 문서)`;
    dom.statusFilePath.title = tab.file_path || tab.title;

    if (state.view_mode === 'layout_a4') {
      dom.statusLayoutInfo.textContent = `A4 레이아웃 · ${pageCount} 페이지`;
    } else {
      dom.statusLayoutInfo.textContent = '메모장 모드';
    }

    dom.statusThemeInfo.textContent = state.active_theme ? state.active_theme.name : '';
    dom.statusZoomInfo.textContent = `${tab.zoom_percent}%`;
  }

  // ======================== Main State Receiver ========================

  window.__graphiteReceiveState = function (snapshot) {
    if (!snapshot || !snapshot.active_tab) return;

    const prevMode = state ? state.view_mode : null;
    const prevTabId = state && state.active_tab ? state.active_tab.id : null;
    state = snapshot;

    const tab = snapshot.active_tab;
    dom.body.dataset.mode = snapshot.view_mode;
    dom.body.dataset.edit = tab.edit_mode;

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
    dom.btnFullscreen.textContent = snapshot.fullscreen ? '창 화면' : '전체화면';

    // External change banner
    if (!tab.externally_modified) {
      bannerDismissedForTab.delete(tab.id);
    }
    const showBanner = tab.externally_modified && !bannerDismissedForTab.has(tab.id);
    dom.externalBanner.classList.toggle('hidden', !showBanner);

    renderTabs(snapshot.tabs, tab.id);
    renderThemeOptions(snapshot.themes, snapshot.theme_id);
    applyTheme(snapshot.active_theme);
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

    // Re-render document content and A4 sheets when HTML or theme changes
    const renderKey = `${tab.id}|${snapshot.theme_id}|${tab.rendered_html.length}|${hashQuick(tab.rendered_html)}`;
    const contentChanged = renderKey !== lastRenderedKey;
    if (contentChanged) {
      lastRenderedKey = renderKey;
      dom.notepadArticle.innerHTML = tab.rendered_html;
      renderToc(tab.toc);
      paginateA4(tab.rendered_html, snapshot.active_theme);
    } else if (prevMode !== snapshot.view_mode && snapshot.view_mode === 'layout_a4') {
      paginateA4(tab.rendered_html, snapshot.active_theme);
    }

    // Restore scroll ratio when switching tabs or reloading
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

  // ======================== Print Pipeline ========================

  function triggerPrint() {
    if (!state || !state.active_tab) return;
    if (state.active_tab.edit_mode === 'editing' && state.active_tab.is_dirty) {
      window.__graphiteToast(
        'info',
        '편집 중인 변경 사항은 저장 후 인쇄에 반영됩니다. 저장된 원본을 인쇄합니다.'
      );
    }
    if (searchOpen) {
      clearSearchHighlights();
    }
    // Always guarantee fresh A4 sheets match current theme & document before native print dialog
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

  dom.btnModeNotepad.addEventListener('click', () => sendIpc({ type: 'set_view_mode', mode: 'notepad' }));
  dom.btnModeLayout.addEventListener('click', () => sendIpc({ type: 'set_view_mode', mode: 'layout_a4' }));
  dom.themeSelect.addEventListener('change', (e) => sendIpc({ type: 'set_theme', theme_id: e.target.value }));

  dom.btnZoomOut.addEventListener('click', () => stepZoom(-ZOOM_STEP));
  dom.btnZoomIn.addEventListener('click', () => stepZoom(ZOOM_STEP));
  dom.btnZoomReset.addEventListener('click', resetZoom);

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
      const ta = dom.editorTextarea;
      const start = ta.selectionStart;
      const end = ta.selectionEnd;
      ta.value = ta.value.slice(0, start) + '    ' + ta.value.slice(end);
      ta.selectionStart = ta.selectionEnd = start + 4;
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

  // Dual-Shortcut Mode-Aware Zoom: BOTH Ctrl+Shift+Wheel AND Ctrl+Wheel
  window.addEventListener(
    'wheel',
    (e) => {
      if (e.ctrlKey) {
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

      // F11: Fullscreen
      if (key === 'F11') {
        e.preventDefault();
        sendIpc({ type: 'toggle_fullscreen' });
        return;
      }

      // F5: Reload from disk
      if (key === 'F5') {
        e.preventDefault();
        flushDraftNow();
        sendIpc({ type: 'reload_tab' });
        return;
      }

      // Escape: Close search bar
      if (key === 'Escape' && searchOpen) {
        e.preventDefault();
        closeSearchBar();
        return;
      }

      if (!e.ctrlKey || e.altKey) return;

      // Ctrl+Tab / Ctrl+Shift+Tab: cycle open file tabs
      if (key === 'Tab') {
        e.preventDefault();
        cycleTab(e.shiftKey ? -1 : 1);
        return;
      }

      // Zoom In: Ctrl+Shift+(+/=/NumpadAdd) OR Ctrl+(+/=/NumpadAdd)
      if (key === '+' || key === '=' || code === 'Equal' || code === 'NumpadAdd') {
        e.preventDefault();
        stepZoom(ZOOM_STEP);
        return;
      }

      // Zoom Out: Ctrl+Shift+(-/_/NumpadSubtract) OR Ctrl+(-/NumpadSubtract)
      if (key === '-' || key === '_' || code === 'Minus' || code === 'NumpadSubtract') {
        e.preventDefault();
        stepZoom(-ZOOM_STEP);
        return;
      }

      // Zoom Reset: Ctrl+Shift+0 OR Ctrl+0
      if (key === '0' || key === ')' || code === 'Digit0' || code === 'Numpad0') {
        e.preventDefault();
        resetZoom();
        return;
      }

      const lower = key.toLowerCase();

      // Ctrl+Shift+O: Toggle TOC drawer
      if (e.shiftKey && lower === 'o') {
        e.preventDefault();
        sendIpc({ type: 'toggle_toc' });
        return;
      }

      // Ctrl+O: Open file dialog
      if (!e.shiftKey && lower === 'o') {
        e.preventDefault();
        sendIpc({ type: 'open_files_dialog' });
        return;
      }

      // Ctrl+N: New tab
      if (!e.shiftKey && lower === 'n') {
        e.preventDefault();
        flushDraftNow();
        sendIpc({ type: 'new_tab' });
        return;
      }

      // Ctrl+W: Close active tab
      if (!e.shiftKey && lower === 'w') {
        e.preventDefault();
        if (state && state.active_tab) {
          flushDraftNow();
          sendIpc({ type: 'close_tab', id: state.active_tab.id });
        }
        return;
      }

      // Ctrl+F: Document search
      if (!e.shiftKey && lower === 'f') {
        e.preventDefault();
        openSearchBar();
        return;
      }

      // Ctrl+P: A4 Print
      if (!e.shiftKey && lower === 'p') {
        e.preventDefault();
        triggerPrint();
        return;
      }

      // Ctrl+S: Explicit save when in Editing mode
      if (!e.shiftKey && lower === 's') {
        e.preventDefault();
        if (state && state.active_tab && state.active_tab.edit_mode === 'editing') {
          flushDraftNow();
          sendIpc({ type: 'save_tab' });
        }
        return;
      }

      // Ctrl+R: Reload from disk (block WebView hard reload)
      if (!e.shiftKey && lower === 'r') {
        e.preventDefault();
        flushDraftNow();
        sendIpc({ type: 'reload_tab' });
      }
    },
    true
  );

  // Responsive ResizeObserver for smooth Notepad reflow & A4 recentering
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

  // External file modification polling (every 2s + on window focus)
  setInterval(() => {
    if (state && state.active_tab && state.active_tab.file_path) {
      sendIpc({ type: 'poll_external_changes' });
    }
  }, 2000);

  window.addEventListener('focus', () => {
    if (state && state.active_tab && state.active_tab.file_path) {
      sendIpc({ type: 'poll_external_changes' });
    }
  });

  // Safe link interception inside rendered Markdown (anchors scroll locally; external opens in OS browser)
  document.addEventListener('click', (e) => {
    const anchor = e.target.closest && e.target.closest('.md-content a[href]');
    if (!anchor) return;
    const href = anchor.getAttribute('href') || '';
    if (href.startsWith('#')) {
      e.preventDefault();
      jumpToHeading(href.slice(1));
      return;
    }
    if (/^(https?:|mailto:)/i.test(href)) {
      e.preventDefault();
      sendIpc({ type: 'open_external_url', url: href });
    }
  });

  // Notify Rust backend that WebView DOM is mounted and ready
  sendIpc({ type: 'ready' });
})();
