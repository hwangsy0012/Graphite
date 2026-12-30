"""Graphite Automated Real-Browser UI, DOM Geometry, Zoom & A4 Print PDF Audit.

Drives Microsoft Edge (--headless=new) over the real src/ui/{index.html,styles.css,app.js}
and Rust-rendered UiSnapshot JSON produced by `examples/render_snapshot.rs`.
Verifies every Graphite requirement invariant and saves visual screenshots + A4 PDF
under verify_out/ for visual inspection.
"""

from __future__ import annotations

import functools
import http.server
import json
import mimetypes
import os
import re
import shutil
import socketserver
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
from urllib.parse import unquote, urlparse

PROJECT_ROOT = Path(__file__).resolve().parent.parent
UI_DIR = PROJECT_ROOT / "src" / "ui"
SAMPLES_DIR = PROJECT_ROOT / "samples"
ICON_SVG = PROJECT_ROOT / "assets" / "icons" / "graphite.svg"
KATEX_DIR = PROJECT_ROOT / "assets" / "vendor" / "katex"
OUT_DIR = PROJECT_ROOT / "verify_out"
CARGO_LOCAL = PROJECT_ROOT / "cargo-local.ps1"
EDGE_EXE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"

EDGE_USER_DATA: Path = OUT_DIR / "edge_profile"


def run_snapshot(md_rel_path: str) -> dict:
    proc = subprocess.run(
        [
            "powershell",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            str(CARGO_LOCAL),
            "run",
            "--quiet",
            "--example",
            "render_snapshot",
            "--",
            str(PROJECT_ROOT / md_rel_path),
        ],
        cwd=str(PROJECT_ROOT),
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=120,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"render_snapshot failed for {md_rel_path}: {proc.stderr}")
    return json.loads(proc.stdout.strip())


def build_injected_html(scenario: str, snapshot_json: str, mode: str = "dom") -> bytes:
    index_html = (UI_DIR / "index.html").read_text(encoding="utf-8")
    # Inject a tiny harness script right before </body> that waits for app.js then drives the scenario
    harness_tag = (
        f'<script id="graphite-verify-data" type="application/json">{snapshot_json.replace("</", "<\\/")}</script>\n'
        f'<script>window.__GRAPHITE_SCENARIO = {json.dumps(scenario)}; window.__VERIFY_MODE = {json.dumps(mode)};</script>\n'
        '<script src="/__verify_harness.js"></script>\n'
    )
    return index_html.replace("</body>", harness_tag + "</body>").encode("utf-8")


HARNESS_JS = r"""
(function () {
  const scenario = window.__GRAPHITE_SCENARIO || 'notepad_100';
  const raw = document.getElementById('graphite-verify-data').textContent;
  const baseSnap = JSON.parse(raw);

  // Stub window.ipc so app.js doesn't fail without wry
  window.ipc = { postMessage: function () {} };

  function cloneSnap() {
    return JSON.parse(JSON.stringify(baseSnap));
  }

  function emitReport(data) {
    const pre = document.createElement('pre');
    pre.id = '__verify_report';
    pre.style.display = 'none';
    pre.textContent = JSON.stringify(data);
    document.body.appendChild(pre);
    document.title = 'VERIFY_DONE';
  }

  function measureNotepadLines() {
    const art = document.getElementById('notepad-article');
    const firstP = art.querySelector('p');
    const cs = window.getComputedStyle(art);
    const fontSizePx = parseFloat(cs.fontSize);
    let maxLineChars = 0;
    let avgLineChars = 0;
    let lineCount = 0;

    if (firstP && firstP.firstChild) {
      // Find longest paragraph for reliable line wrapping measurement
      let targetP = firstP;
      for (const p of art.querySelectorAll('p')) {
        if ((p.textContent || '').length > (targetP.textContent || '').length) {
          targetP = p;
        }
      }
      const range = document.createRange();
      const lines = new Map();
      const walker = document.createTreeWalker(targetP, NodeFilter.SHOW_TEXT);
      let node;
      while ((node = walker.nextNode())) {
        const text = node.nodeValue || '';
        for (let i = 0; i < text.length; i++) {
          if (/\s/.test(text[i]) && i > 0) continue;
          range.setStart(node, i);
          range.setEnd(node, i + 1);
          const rects = range.getClientRects();
          if (rects.length > 0) {
            const topKey = Math.round(rects[0].top / 4) * 4;
            lines.set(topKey, (lines.get(topKey) || 0) + 1);
          }
        }
      }
      const counts = Array.from(lines.values());
      lineCount = counts.length;
      if (counts.length > 0) {
        maxLineChars = Math.max(...counts);
        avgLineChars = counts.reduce((a, b) => a + b, 0) / counts.length;
      }
    }
    return { fontSizePx, artWidthPx: art.getBoundingClientRect().width, lineCount, maxLineChars, avgLineChars };
  }

  function measureA4Sheets() {
    const slots = Array.from(document.querySelectorAll('.a4-sheet-slot'));
    const sheets = Array.from(document.querySelectorAll('.a4-sheet'));
    const contents = Array.from(document.querySelectorAll('.a4-sheet-content'));
    const imgs = Array.from(document.querySelectorAll('#layout-view img'));
    const overflowPages = [];
    const tableHeaders = [];

    contents.forEach((c, idx) => {
      const ov = c.scrollHeight - c.clientHeight;
      if (ov > 3) {
        overflowPages.push({ page: idx + 1, scrollHeight: c.scrollHeight, clientHeight: c.clientHeight, overflow: ov });
      }
      c.querySelectorAll('table').forEach((t) => {
        tableHeaders.push({ page: idx + 1, hasThead: !!t.querySelector('thead'), rows: t.querySelectorAll('tbody tr').length });
      });
    });

    const firstSlotRect = slots[0] ? slots[0].getBoundingClientRect() : { width: 0, height: 0 };
    const firstSheetContent = contents[0] ? contents[0].innerText.slice(0, 120) : '';
    const sheetTexts = contents.map((c) => c.innerText.slice(0, 60));
    const sheetCs = sheets[0] ? window.getComputedStyle(sheets[0]) : null;
    const contentCs = contents[0] ? window.getComputedStyle(contents[0]) : null;
    const firstCaptionEl = document.querySelector('.sheet-caption');
    const modeLayoutBtn = document.getElementById('btn-mode-layout');

    return {
      pageCount: sheets.length,
      slotWidthPx: firstSlotRect.width,
      slotHeightPx: firstSlotRect.height,
      sheetInnerWidthPx: sheets[0] ? sheets[0].offsetWidth : 0,
      sheetInnerHeightPx: sheets[0] ? sheets[0].offsetHeight : 0,
      sheetFontSizePx: contentCs ? parseFloat(contentCs.fontSize) || 0 : 0,
      sheetPadTopPx: sheetCs ? parseFloat(sheetCs.paddingTop) || 0 : 0,
      sheetPadRightPx: sheetCs ? parseFloat(sheetCs.paddingRight) || 0 : 0,
      sheetPadBottomPx: sheetCs ? parseFloat(sheetCs.paddingBottom) || 0 : 0,
      sheetPadLeftPx: sheetCs ? parseFloat(sheetCs.paddingLeft) || 0 : 0,
      firstCaption: firstCaptionEl ? firstCaptionEl.textContent : '',
      modeLayoutText: modeLayoutBtn ? modeLayoutBtn.textContent : '',
      overflowPages,
      tableHeaders,
      imgCount: imgs.length,
      imgLoadedCount: imgs.filter((im) => im.complete && im.naturalWidth > 0).length,
      firstSheetContent,
      sheetTexts,
    };
  }

  async function waitForImagesAndLayout() {
    const imgs = Array.from(document.querySelectorAll('img'));
    await Promise.all(
      imgs.map((im) =>
        im.complete
          ? Promise.resolve()
          : new Promise((res) => {
              im.addEventListener('load', res, { once: true });
              im.addEventListener('error', res, { once: true });
              setTimeout(res, 1500);
            })
      )
    );
    if (document.fonts && document.fonts.ready) {
      await Promise.race([document.fonts.ready, new Promise((r) => setTimeout(r, 1200))]);
    }
    if (window.__graphiteRepaginateNow) window.__graphiteRepaginateNow();
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  }

  function measureMath() {
    const katexCount = document.querySelectorAll('.katex').length;
    const displayCount = document.querySelectorAll('.math-display .katex').length;
    const hasErrorHighlight =
      document.querySelectorAll('.katex-error, .katex [style*="239, 68, 68"], .katex [style*="ef4444" i]').length > 0;
    const unsafeJsLinks = Array.from(document.querySelectorAll('a[href]')).filter((a) =>
      /^\s*javascript:/i.test(a.getAttribute('href') || '')
    ).length;
    const scriptCount = document.querySelectorAll('#notepad-article script, #layout-view script').length;
    let katexFontCount = 0;
    if (document.fonts) {
      for (const f of document.fonts) {
        if (f.status === 'loaded' && /^KaTeX_/i.test(f.family.replace(/['"]/g, ''))) {
          katexFontCount += 1;
        }
      }
    }
    return { katexCount, displayCount, katexFontCount, hasErrorHighlight, unsafeJsLinks, scriptCount };
  }

  async function runScenario() {
    const snap = cloneSnap();
    try {
    if (scenario === 'notepad_100') {
      snap.view_mode = 'notepad';
      snap.active_tab.zoom_percent = 100;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      const cwBtn = document.getElementById('btn-comfortable-width');
      const fsCtrl = document.getElementById('font-scale-control');
      const toolbar = document.querySelector('.toolbar');
      emitReport({
        scenario,
        notepad: measureNotepadLines(),
        comfortBtnVisible: cwBtn.getBoundingClientRect().width > 0,
        comfortBtnActive: cwBtn.classList.contains('active'),
        fontScaleVisible: fsCtrl.getBoundingClientRect().width > 0,
        toolbarHeight: toolbar.getBoundingClientRect().height,
      });
    } else if (scenario === 'notepad_full_width') {
      snap.view_mode = 'notepad';
      snap.active_tab.zoom_percent = 100;
      snap.settings.use_comfortable_width = false;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      const cwBtn = document.getElementById('btn-comfortable-width');
      emitReport({
        scenario,
        notepad: measureNotepadLines(),
        comfortBtnVisible: cwBtn.getBoundingClientRect().width > 0,
        comfortBtnActive: cwBtn.classList.contains('active'),
      });
    } else if (scenario === 'fullscreen_layout_1920') {
      snap.view_mode = 'layout_a4';
      snap.fullscreen = true;
      snap.active_tab.zoom_percent = 100;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      const cwBtn = document.getElementById('btn-comfortable-width');
      emitReport({
        scenario,
        a4: measureA4Sheets(),
        comfortBtnVisible: cwBtn.getBoundingClientRect().width > 0,
        fullscreenBtnText: document.getElementById('btn-fullscreen').textContent,
      });
    } else if (scenario === 'notepad_160') {
      snap.view_mode = 'notepad';
      snap.active_tab.zoom_percent = 160;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, notepad: measureNotepadLines() });
    } else if (scenario === 'a4_100' || scenario === 'a4_stress_100') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 100;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      const cwBtn = document.getElementById('btn-comfortable-width');
      const fsCtrl = document.getElementById('font-scale-control');
      const toolbar = document.querySelector('.toolbar');
      emitReport({
        scenario,
        a4: measureA4Sheets(),
        comfortBtnVisible: cwBtn.getBoundingClientRect().width > 0,
        fontScaleVisible: fsCtrl.getBoundingClientRect().width > 0,
        fontScaleReadout: document.getElementById('btn-font-scale-reset').textContent,
        toolbarHeight: toolbar.getBoundingClientRect().height,
      });
    } else if (scenario === 'a4_font_scale_140') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 100;
      snap.settings.layout_font_scale_percent = 140;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      const fsCtrl = document.getElementById('font-scale-control');
      emitReport({
        scenario,
        a4: measureA4Sheets(),
        fontScaleVisible: fsCtrl.getBoundingClientRect().width > 0,
        fontScaleReadout: document.getElementById('btn-font-scale-reset').textContent,
      });
    } else if (scenario === 'a4_150') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 150;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets() });
    } else if (scenario === 'dark_theme') {
      snap.view_mode = 'layout_a4';
      snap.theme_id = 'graphite-dark';
      snap.active_theme = snap.themes.find((t) => t.id === 'graphite-dark');
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets(), darkAttr: document.body.dataset.dark });
    } else if (scenario === 'report_serif') {
      snap.view_mode = 'layout_a4';
      snap.theme_id = 'report-serif';
      snap.active_theme = snap.themes.find((t) => t.id === 'report-serif');
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets(), theme: snap.theme_id });
    } else if (scenario === 'edit_mode') {
      snap.view_mode = 'notepad';
      snap.active_tab.edit_mode = 'editing';
      snap.active_tab.is_dirty = true;
      snap.tabs[0].is_dirty = true;
      snap.tabs[0].edit_mode = 'editing';
      snap.active_tab.draft_content = '# 편집 중인 문서\n\n저장 버튼을 누르기 전까지 디스크에 절대 반영되지 않습니다.\n\n- [ ] 검토 완료\n';
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      const enterHidden = document.getElementById('btn-enter-edit').classList.contains('hidden');
      const saveVisible = !document.getElementById('edit-active-group').classList.contains('hidden');
      const saveBtnText = document.getElementById('btn-save').textContent;
      const exitBtnText = document.getElementById('btn-exit-edit').textContent;
      const ta = document.getElementById('editor-textarea');
      const taRect = ta.getBoundingClientRect();
      emitReport({ scenario, enterHidden, saveVisible, saveBtnText, exitBtnText, textareaVisible: taRect.width > 300 && taRect.height > 200, textareaHeight: taRect.height });
    } else if (scenario === 'toc_and_search') {
      snap.view_mode = 'layout_a4';
      snap.toc_open = true;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      document.getElementById('btn-search').click();
      const input = document.getElementById('search-input');
      input.value = 'Graphite';
      input.dispatchEvent(new Event('input', { bubbles: true }));
      await new Promise((r) => setTimeout(r, 150));
      const hitCount = document.querySelectorAll('mark.search-hit').length;
      const tocCount = document.querySelectorAll('#toc-list .toc-item').length;
      emitReport({ scenario, hitCount, tocCount, expectedToc: snap.active_tab.toc.length, countLabel: document.getElementById('search-count').textContent });
    } else if (scenario === 'print_dark') {
      snap.view_mode = 'layout_a4';
      snap.theme_id = 'graphite-dark';
      snap.active_theme = snap.themes.find((t) => t.id === 'graphite-dark');
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets() });
    } else if (scenario === 'options_ko') {
      snap.view_mode = 'layout_a4';
      snap.resolved_lang = 'ko';
      snap.system_lang = 'ko';
      snap.is_portable = true;
      snap.settings.language = 'system';
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      window.__graphiteOpenOptions();
      await new Promise((r) => setTimeout(r, 120));
      const modalVisible = !document.getElementById('options-modal').classList.contains('hidden');
      const secCount = document.querySelectorAll('#options-modal .opt-section').length;
      const paperPresetVisible = document.getElementById('opt-paper-preset').getBoundingClientRect().width > 0;
      const paperWidthVisible = document.getElementById('opt-paper-width').getBoundingClientRect().width > 0;
      const marginTopVisible = document.getElementById('opt-margin-top').getBoundingClientRect().width > 0;
      const texMathVisible = document.getElementById('opt-tex-math').getBoundingClientRect().width > 0;
      emitReport({ scenario, modalVisible, secCount, paperPresetVisible, paperWidthVisible, marginTopVisible, texMathVisible, optBtnText: document.getElementById('lbl-options').textContent, editBtnText: document.getElementById('btn-enter-edit').textContent, editionText: document.getElementById('opt-edition-pill').textContent });
    } else if (scenario === 'options_en') {
      snap.view_mode = 'layout_a4';
      snap.resolved_lang = 'en';
      snap.system_lang = 'en';
      snap.is_portable = false;
      snap.settings.language = 'en';
      const enThemes = {
        'standard': 'Standard Document (Default)',
        'wide-notepad': 'Wide Notepad',
        'report-serif': 'Report Serif',
        'focused-reading': 'Focused Reading',
        'tech-mono': 'Tech Mono',
        'graphite-dark': 'Graphite Dark',
      };
      snap.themes.forEach((th) => { if (enThemes[th.id]) th.name = enThemes[th.id]; });
      if (enThemes[snap.active_theme.id]) snap.active_theme.name = enThemes[snap.active_theme.id];
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      window.__graphiteOpenOptions();
      await new Promise((r) => setTimeout(r, 120));
      const modalVisible = !document.getElementById('options-modal').classList.contains('hidden');
      const secCount = document.querySelectorAll('#options-modal .opt-section').length;
      const paperPresetVisible = document.getElementById('opt-paper-preset').getBoundingClientRect().width > 0;
      const paperWidthVisible = document.getElementById('opt-paper-width').getBoundingClientRect().width > 0;
      const marginTopVisible = document.getElementById('opt-margin-top').getBoundingClientRect().width > 0;
      const texMathVisible = document.getElementById('opt-tex-math').getBoundingClientRect().width > 0;
      emitReport({ scenario, modalVisible, secCount, paperPresetVisible, paperWidthVisible, marginTopVisible, texMathVisible, optBtnText: document.getElementById('lbl-options').textContent, editBtnText: document.getElementById('btn-enter-edit').textContent, modeNotepadText: document.getElementById('btn-mode-notepad').textContent, statusText: document.getElementById('status-mode-pill').textContent, optTitle: document.getElementById('opt-modal-title').textContent });
    } else if (scenario === 'math_notepad_100') {
      snap.view_mode = 'notepad';
      snap.active_tab.zoom_percent = 100;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, math: measureMath() });
    } else if (scenario === 'math_layout_a4') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 100;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets(), math: measureMath() });
    } else if (scenario === 'math_dark_theme') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 100;
      snap.theme_id = 'graphite-dark';
      snap.active_theme = snap.themes.find((t) => t.id === 'graphite-dark');
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets(), math: measureMath(), darkAttr: document.body.dataset.dark });
    } else if (scenario === 'links_and_folder_nav') {
      const ipcLog = [];
      window.ipc = { postMessage: function (raw) { ipcLog.push(JSON.parse(raw)); } };
      snap.view_mode = 'notepad';
      snap.resolved_lang = 'ko';
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();

      const folderPos = document.getElementById('folder-nav-pos').textContent;
      const prevBtn = document.getElementById('btn-folder-prev');
      const nextBtn = document.getElementById('btn-folder-next');
      const prevDisabled = prevBtn.disabled;
      const nextDisabled = nextBtn.disabled;
      const prevTitle = prevBtn.title;

      // 1) Click local .md link -> expects open_local_link IPC
      const localAnchor = Array.from(document.querySelectorAll('#notepad-article a')).find((a) =>
        (a.getAttribute('href') || '').includes('04_tex_math_showcase.md')
      );
      if (localAnchor) localAnchor.click();
      const localLinkMsg = ipcLog.find((m) => m.type === 'open_local_link') || null;

      // 2) Click external URL -> popup MUST open and NO open_external_url IPC yet!
      const extAnchor = Array.from(document.querySelectorAll('#notepad-article a')).find((a) =>
        (a.getAttribute('href') || '').startsWith('https://github.com/')
      );
      if (extAnchor) extAnchor.click();
      await new Promise((r) => setTimeout(r, 80));

      const modal = document.getElementById('url-confirm-modal');
      const modalOpen = !modal.classList.contains('hidden');
      const modalTitle = document.getElementById('url-confirm-title').textContent;
      const modalUrl = document.getElementById('url-confirm-target').textContent;
      const openBtnText = document.getElementById('btn-url-open').textContent;
      const cancelBtnText = document.getElementById('btn-url-cancel').textContent;
      const sentBeforeConfirm = ipcLog.filter((m) => m.type === 'open_external_url').length;

      // Check cancel then re-open & confirm only when dumping DOM (skip closing for screenshot mode)
      let cancelHidesModal = false;
      let sentAfterCancel = 0;
      let sentAfterConfirm = 0;
      if (window.__VERIFY_MODE === 'dom') {
        document.getElementById('btn-url-cancel').click();
        cancelHidesModal = modal.classList.contains('hidden');
        sentAfterCancel = ipcLog.filter((m) => m.type === 'open_external_url').length;
        if (extAnchor) extAnchor.click();
        document.getElementById('btn-url-open').click();
        sentAfterConfirm = ipcLog.filter((m) => m.type === 'open_external_url').length;
      }

      emitReport({
        scenario,
        folderPos,
        prevDisabled,
        nextDisabled,
        prevTitle,
        localLinkMsg,
        modalOpen,
        modalTitle,
        modalUrl,
        openBtnText,
        cancelBtnText,
        sentBeforeConfirm,
        cancelHidesModal,
        sentAfterCancel,
        sentAfterConfirm,
      });
    } else if (scenario === 'letter_preset') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 100;
      snap.settings.paper_preset = 'letter';
      snap.settings.paper_width_mm = 215.9;
      snap.settings.paper_height_mm = 279.4;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets() });
    } else if (scenario === 'custom_paper_margins') {
      snap.view_mode = 'layout_a4';
      snap.active_tab.zoom_percent = 100;
      snap.settings.paper_preset = 'custom';
      snap.settings.paper_width_mm = 160;
      snap.settings.paper_height_mm = 220;
      snap.settings.use_custom_margins = true;
      snap.settings.margin_top_mm = 30;
      snap.settings.margin_bottom_mm = 15;
      snap.settings.margin_left_mm = 25;
      snap.settings.margin_right_mm = 10;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, a4: measureA4Sheets() });
    } else {
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario });
    }
    } catch (err) {
      emitReport({ scenario, error: String(err && err.stack || err) });
    }
  }

  if (document.readyState === 'complete') {
    setTimeout(runScenario, 50);
  } else {
    window.addEventListener('load', () => setTimeout(runScenario, 50));
  }
})();
"""


def make_handler(snapshots: dict[str, str]):
    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, format, *args):
            return

        def do_GET(self):
            parsed = urlparse(self.path)
            path = unquote(parsed.path)

            if path == "/__verify_harness.js":
                data = HARNESS_JS.encode("utf-8")
                self._send(200, "application/javascript; charset=utf-8", data)
                return
            if path == "/styles.css":
                self._send(200, "text/css; charset=utf-8", (UI_DIR / "styles.css").read_bytes())
                return
            if path == "/app.js":
                self._send(200, "application/javascript; charset=utf-8", (UI_DIR / "app.js").read_bytes())
                return
            if path == "/graphite.svg":
                self._send(200, "image/svg+xml", ICON_SVG.read_bytes())
                return
            if path == "/katex/katex.min.js":
                self._send(200, "application/javascript; charset=utf-8", (KATEX_DIR / "katex.min.js").read_bytes())
                return
            if path == "/katex/katex.min.css":
                self._send(200, "text/css; charset=utf-8", (KATEX_DIR / "katex.min.css").read_bytes())
                return
            if path.startswith("/katex/fonts/"):
                fname = path[len("/katex/fonts/"):]
                fpath = (KATEX_DIR / "fonts" / fname).resolve()
                if fpath.is_file() and str(fpath).startswith(str((KATEX_DIR / "fonts").resolve())):
                    self._send(200, "font/woff2", fpath.read_bytes())
                    return
                self._send(404, "text/plain", b"font not found")
                return
            if path.startswith("/asset/"):
                parts = path[len("/asset/"):].split("/", 1)
                if len(parts) == 2:
                    asset_file = (SAMPLES_DIR / parts[1]).resolve()
                    if asset_file.is_file() and str(asset_file).startswith(str(SAMPLES_DIR.resolve())):
                        mime = mimetypes.guess_type(str(asset_file))[0] or "application/octet-stream"
                        if asset_file.suffix.lower() == ".svg":
                            mime = "image/svg+xml"
                        self._send(200, mime, asset_file.read_bytes())
                        return
                self._send(404, "text/plain", b"asset not found")
                return
            if path.startswith("/scenario/"):
                # /scenario/<doc_key>/<scenario_name>
                segs = path[len("/scenario/"):].split("/", 1)
                if len(segs) == 2 and segs[0] in snapshots:
                    mode = "shot" if "mode=shot" in parsed.query else "dom"
                    body = build_injected_html(segs[1], snapshots[segs[0]], mode=mode)
                    self._send(200, "text/html; charset=utf-8", body)
                    return

            self._send(404, "text/plain", b"not found")

        def _send(self, code: int, ctype: str, data: bytes):
            self.send_response(code)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(data)

    return Handler


def edge_screenshot(url: str, out_png: Path, window_size: str = "1320,880"):
    cmd = [
        EDGE_EXE,
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        f"--user-data-dir={EDGE_USER_DATA}",
        f"--window-size={window_size}",
        "--virtual-time-budget=8000",
        f"--screenshot={out_png}",
        url,
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
    if proc.returncode != 0 or not out_png.exists():
        raise RuntimeError(f"Edge screenshot failed ({out_png.name}): {proc.stderr}")


def edge_dump_report(url: str, window_size: str = "1320,880") -> dict:
    cmd = [
        EDGE_EXE,
        "--headless=new",
        "--disable-gpu",
        "--disable-extensions",
        "--disable-background-networking",
        "--no-first-run",
        "--no-default-browser-check",
        f"--window-size={window_size}",
        "--virtual-time-budget=12000",
        "--dump-dom",
        url,
    ]
    last_err = ""
    for attempt in range(3):
        prof = tempfile.mkdtemp(prefix="graphite_edge_rep_")
        try:
            proc = subprocess.run(
                cmd[:-1] + [f"--user-data-dir={prof}", url],
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=60,
            )
            m = re.search(r'<pre id="__verify_report"[^>]*>(.*?)</pre>', proc.stdout, flags=re.DOTALL)
            if m:
                raw = (
                    m.group(1)
                    .replace("&quot;", '"')
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&")
                )
                return json.loads(raw)
            last_err = f"Could not find __verify_report in DOM for {url} (attempt={attempt+1}, rc={proc.returncode}, stdout_len={len(proc.stdout)}, stderr={proc.stderr[:300]!r})"
        finally:
            shutil.rmtree(prof, ignore_errors=True)
        time.sleep(0.4)
    raise RuntimeError(last_err)


def edge_print_pdf(url: str, out_pdf: Path):
    cmd = [
        EDGE_EXE,
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        f"--user-data-dir={EDGE_USER_DATA}",
        "--window-size=1320,880",
        "--virtual-time-budget=8000",
        "--no-pdf-header-footer",
        f"--print-to-pdf={out_pdf}",
        url,
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
    if proc.returncode != 0 or not out_pdf.exists():
        raise RuntimeError(f"Edge print-to-pdf failed: {proc.stderr}")


def parse_pdf_mediabox(pdf_path: Path) -> tuple[float, float] | None:
    data = pdf_path.read_bytes()
    m = re.search(rb"/MediaBox\s*\[\s*0\s+0\s+([0-9.]+)\s+([0-9.]+)\s*\]", data)
    if not m:
        return None
    return (float(m.group(1)), float(m.group(2)))


def count_pdf_pages(pdf_path: Path) -> int:
    data = pdf_path.read_bytes()
    return len(re.findall(rb"/Type\s*/Page(?!s)\b", data))


def main() -> int:
    global EDGE_USER_DATA
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    tmp_profile = Path(tempfile.mkdtemp(prefix="graphite_edge_"))
    EDGE_USER_DATA = tmp_profile

    print("[verify_ui] Exporting exact Rust UiSnapshot JSONs...")
    guide_snap = run_snapshot("samples/01_graphite_guide.md")
    stress_snap = run_snapshot("samples/02_pagination_stress.md")
    math_snap = run_snapshot("samples/04_tex_math_showcase.md")
    links_snap = run_snapshot("samples/05_links_and_navigation.md")

    snapshots = {
        "guide": json.dumps(guide_snap, ensure_ascii=False),
        "stress": json.dumps(stress_snap, ensure_ascii=False),
        "math": json.dumps(math_snap, ensure_ascii=False),
        "links": json.dumps(links_snap, ensure_ascii=False),
    }

    handler = make_handler(snapshots)
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    print(f"[verify_ui] Local test server listening at http://127.0.0.1:{port}")

    failures: list[str] = []
    reports: dict[str, dict] = {}

    try:
        scenarios = [
            ("guide", "notepad_100", "01_notepad_100.png"),
            ("guide", "notepad_160", "02_notepad_160.png"),
            ("guide", "a4_100", "03_a4_guide_100.png"),
            ("guide", "a4_150", "04_a4_guide_150.png"),
            ("stress", "a4_stress_100", "05_a4_stress_100.png"),
            ("guide", "dark_theme", "06_dark_theme.png"),
            ("guide", "report_serif", "07_report_serif.png"),
            ("guide", "edit_mode", "08_edit_mode.png"),
            ("guide", "toc_and_search", "09_toc_and_search.png"),
            ("guide", "options_ko", "11_options_ko.png"),
            ("guide", "options_en", "12_options_en.png"),
            ("guide", "letter_preset", "13_letter_preset.png"),
            ("guide", "custom_paper_margins", "14_custom_paper_margins.png"),
            ("math", "math_notepad_100", "16_math_notepad.png"),
            ("math", "math_layout_a4", "17_math_layout_a4.png"),
            ("math", "math_dark_theme", "19_math_dark_theme.png"),
            ("links", "links_and_folder_nav", "20_url_confirm_modal.png"),
            ("guide", "notepad_full_width", "21_notepad_full_width.png"),
            ("guide", "fullscreen_layout_1920", "22_fullscreen_1920.png"),
            ("guide", "a4_font_scale_140", "23_a4_font_scale_140.png"),
        ]

        for doc_key, sc_name, png_name in scenarios:
            url = f"http://127.0.0.1:{port}/scenario/{doc_key}/{sc_name}"
            win_sz = "1920,1080" if sc_name == "fullscreen_layout_1920" else "1320,880"
            print(f"[verify_ui] Running {doc_key}/{sc_name} ...")
            rep = edge_dump_report(url, window_size=win_sz)
            reports[sc_name] = rep
            shot_url = url + ("?mode=shot" if sc_name == "links_and_folder_nav" else "")
            edge_screenshot(shot_url, OUT_DIR / png_name, window_size=win_sz)

        # Print-to-PDF from Graphite Dark theme to verify auto white-paper print conversion
        pdf_url = f"http://127.0.0.1:{port}/scenario/stress/print_dark"
        pdf_path = OUT_DIR / "10_print_dark_to_white.pdf"
        print("[verify_ui] Generating real A4 Print PDF from Graphite Dark theme ...")
        edge_print_pdf(pdf_url, pdf_path)

        # Print-to-PDF from custom 160x220mm paper to verify dynamic @page size
        custom_pdf_url = f"http://127.0.0.1:{port}/scenario/guide/custom_paper_margins"
        custom_pdf_path = OUT_DIR / "15_print_custom_160x220.pdf"
        print("[verify_ui] Generating real Custom 160x220mm Print PDF ...")
        edge_print_pdf(custom_pdf_url, custom_pdf_path)

        # Print-to-PDF from TeX math showcase in A4 Layout Mode
        math_pdf_url = f"http://127.0.0.1:{port}/scenario/math/math_layout_a4"
        math_pdf_path = OUT_DIR / "18_print_math_a4.pdf"
        print("[verify_ui] Generating real TeX Math A4 Print PDF ...")
        edge_print_pdf(math_pdf_url, math_pdf_path)

        # Print-to-PDF at 140% Layout font scale to verify 1:1 WYSIWYG print parity
        fs140_pdf_url = f"http://127.0.0.1:{port}/scenario/guide/a4_font_scale_140"
        fs140_pdf_path = OUT_DIR / "24_print_font_scale_140.pdf"
        print("[verify_ui] Generating real 140% Font Scale A4 Print PDF ...")
        edge_print_pdf(fs140_pdf_url, fs140_pdf_path)

        # ================= Assertions =================
        n100 = reports["notepad_100"]["notepad"]
        n160 = reports["notepad_160"]["notepad"]
        font_ratio = n160["fontSizePx"] / max(0.01, n100["fontSizePx"])
        print(f"  [Notepad Zoom] 100%: font={n100['fontSizePx']:.2f}px maxChars={n100['maxLineChars']} avgChars={n100['avgLineChars']:.1f}")
        print(f"  [Notepad Zoom] 160%: font={n160['fontSizePx']:.2f}px maxChars={n160['maxLineChars']} avgChars={n160['avgLineChars']:.1f} ratio={font_ratio:.2f}")
        if not (1.50 <= font_ratio <= 1.70):
            failures.append(f"Notepad font zoom ratio expected ~1.6, got {font_ratio:.2f}")
        if not (n160["maxLineChars"] < n100["maxLineChars"]):
            failures.append(f"Notepad maxLineChars did not decrease at 160% zoom: {n100['maxLineChars']} -> {n160['maxLineChars']}")

        g100 = reports["a4_100"]["a4"]
        g150 = reports["a4_150"]["a4"]
        slot_ratio = g150["slotWidthPx"] / max(0.01, g100["slotWidthPx"])
        print(f"  [A4 Guide] pages={g100['pageCount']} slot100={g100['slotWidthPx']:.1f} slot150={g150['slotWidthPx']:.1f} ratio={slot_ratio:.2f} imgs={g100['imgLoadedCount']}/{g100['imgCount']} overflows={g100['overflowPages']}")
        if g100["pageCount"] < 2:
            failures.append(f"A4 guide should have >=2 pages due to pagebreak, got {g100['pageCount']}")
        if g100["pageCount"] != g150["pageCount"]:
            failures.append(f"A4 page count changed on zoom: 100%={g100['pageCount']} vs 150%={g150['pageCount']}")
        if not (1.45 <= slot_ratio <= 1.55):
            failures.append(f"A4 slot scale ratio expected ~1.5, got {slot_ratio:.2f}")
        if g100["imgCount"] < 1 or g100["imgLoadedCount"] != g100["imgCount"]:
            failures.append(f"A4 SVG local image did not load: {g100['imgLoadedCount']}/{g100['imgCount']}")
        if g100["overflowPages"]:
            failures.append(f"A4 guide has page overflow: {g100['overflowPages']}")
        if g100["sheetTexts"] != g150["sheetTexts"]:
            failures.append("A4 sheet text splits changed between 100% and 150% zoom!")

        s100 = reports["a4_stress_100"]["a4"]
        print(f"  [A4 Stress] pages={s100['pageCount']} tableChunks={len(s100['tableHeaders'])} theadOk={all(t['hasThead'] for t in s100['tableHeaders'])} overflows={s100['overflowPages']}")
        if s100["pageCount"] < 4:
            failures.append(f"A4 stress doc should span >=4 pages, got {s100['pageCount']}")
        if len(s100["tableHeaders"]) < 2:
            failures.append(f"Stress 45-row table should split into >=2 chunks, got {s100['tableHeaders']}")
        if not all(t["hasThead"] for t in s100["tableHeaders"]):
            failures.append(f"Some split table chunks missed cloned thead: {s100['tableHeaders']}")
        if s100["overflowPages"]:
            failures.append(f"A4 stress doc has page overflow: {s100['overflowPages']}")

        em = reports["edit_mode"]
        print(f"  [Edit Mode] enterHidden={em['enterHidden']} saveVisible={em['saveVisible']} textareaVisible={em.get('textareaVisible')} (h={em.get('textareaHeight', 0):.0f}px) btns=({em['saveBtnText']}, {em['exitBtnText']})")
        if not (em["enterHidden"] and em["saveVisible"] and em.get("textareaVisible") and em["saveBtnText"] == "저장" and em["exitBtnText"] == "편집"):
            failures.append(f"Edit mode toolbar/textarea invariant failed: {em}")

        ts = reports["toc_and_search"]
        print(f"  [TOC & Search] hits={ts['hitCount']} ({ts['countLabel']}) toc={ts['tocCount']}/{ts['expectedToc']}")
        if ts["hitCount"] < 1:
            failures.append("Ctrl+F search found 0 hits for 'Graphite'")
        if ts["tocCount"] != ts["expectedToc"]:
            failures.append(f"TOC count mismatch: {ts['tocCount']} != {ts['expectedToc']}")

        oko = reports["options_ko"]
        oen = reports["options_en"]
        print(f"  [Options KO] visible={oko['modalVisible']} sections={oko['secCount']} btn={oko['optBtnText']} edition={oko['editionText']}")
        print(f"  [Options EN] visible={oen['modalVisible']} sections={oen['secCount']} btn={oen['optBtnText']} title={oen['optTitle']} edit={oen['editBtnText']} status={oen['statusText']}")
        if not (oko["modalVisible"] and oko["secCount"] == 4 and oko["optBtnText"] == "옵션" and oko["editionText"] == "포터블 모드" and oko["paperPresetVisible"] and oko["paperWidthVisible"] and oko["marginTopVisible"] and oko["texMathVisible"]):
            failures.append(f"Options KO check failed: {oko}")
        if not (oen["modalVisible"] and oen["secCount"] == 4 and oen["optBtnText"] == "Options" and oen["optTitle"] == "Options" and oen["editBtnText"] == "Edit Mode" and oen["statusText"] == "Read-Only" and oen["paperPresetVisible"] and oen["paperWidthVisible"] and oen["marginTopVisible"] and oen["texMathVisible"]):
            failures.append(f"Options EN check failed: {oen}")

        px_per_mm = 96.0 / 25.4
        lp = reports["letter_preset"]["a4"]
        exp_lw, exp_lh = 215.9 * px_per_mm, 279.4 * px_per_mm
        print(f"  [Letter Preset] {lp['sheetInnerWidthPx']}x{lp['sheetInnerHeightPx']}px (exp {exp_lw:.1f}x{exp_lh:.1f}px) caption='{lp['firstCaption']}' overflows={lp['overflowPages']}")
        if abs(lp["sheetInnerWidthPx"] - exp_lw) > 3.0 or abs(lp["sheetInnerHeightPx"] - exp_lh) > 3.0:
            failures.append(f"Letter sheet size mismatch: got {lp['sheetInnerWidthPx']}x{lp['sheetInnerHeightPx']}, expected {exp_lw:.1f}x{exp_lh:.1f}")
        if "Letter (215.9×279.4 mm)" not in lp["firstCaption"]:
            failures.append(f"Letter caption mismatch: {lp['firstCaption']}")
        if lp["overflowPages"]:
            failures.append(f"Letter preset has page overflow: {lp['overflowPages']}")

        cm = reports["custom_paper_margins"]["a4"]
        exp_cw, exp_ch = 160.0 * px_per_mm, 220.0 * px_per_mm
        exp_pt, exp_pr, exp_pb, exp_pl = 30.0 * px_per_mm, 10.0 * px_per_mm, 15.0 * px_per_mm, 25.0 * px_per_mm
        print(
            f"  [Custom 160x220] {cm['sheetInnerWidthPx']}x{cm['sheetInnerHeightPx']}px "
            f"(exp {exp_cw:.1f}x{exp_ch:.1f}px) "
            f"pad=({cm['sheetPadTopPx']:.1f},{cm['sheetPadRightPx']:.1f},{cm['sheetPadBottomPx']:.1f},{cm['sheetPadLeftPx']:.1f}) "
            f"exp=({exp_pt:.1f},{exp_pr:.1f},{exp_pb:.1f},{exp_pl:.1f}) "
            f"caption='{cm['firstCaption']}' overflows={cm['overflowPages']}"
        )
        if abs(cm["sheetInnerWidthPx"] - exp_cw) > 3.0 or abs(cm["sheetInnerHeightPx"] - exp_ch) > 3.0:
            failures.append(f"Custom sheet size mismatch: got {cm['sheetInnerWidthPx']}x{cm['sheetInnerHeightPx']}, expected {exp_cw:.1f}x{exp_ch:.1f}")
        if (
            abs(cm["sheetPadTopPx"] - exp_pt) > 2.0
            or abs(cm["sheetPadRightPx"] - exp_pr) > 2.0
            or abs(cm["sheetPadBottomPx"] - exp_pb) > 2.0
            or abs(cm["sheetPadLeftPx"] - exp_pl) > 2.0
        ):
            failures.append(
                f"Custom padding mismatch: got ({cm['sheetPadTopPx']:.1f},{cm['sheetPadRightPx']:.1f},{cm['sheetPadBottomPx']:.1f},{cm['sheetPadLeftPx']:.1f})"
            )
        if "160×220 mm" not in cm["firstCaption"]:
            failures.append(f"Custom caption mismatch: {cm['firstCaption']}")
        if cm["overflowPages"]:
            failures.append(f"Custom paper has page overflow: {cm['overflowPages']}")

        pdf_size = pdf_path.stat().st_size
        print(f"  [Print PDF] {pdf_path.name} ({pdf_size:,} bytes)")
        if pdf_size < 10_000:
            failures.append(f"Printed PDF unexpectedly tiny: {pdf_size} bytes")

        custom_pdf_size = custom_pdf_path.stat().st_size
        mbox = parse_pdf_mediabox(custom_pdf_path)
        exp_w_pt = 160.0 * 72.0 / 25.4
        exp_h_pt = 220.0 * 72.0 / 25.4
        print(f"  [Custom PDF] {custom_pdf_path.name} ({custom_pdf_size:,} bytes) MediaBox={mbox} (exp {exp_w_pt:.1f}x{exp_h_pt:.1f} pt)")
        if custom_pdf_size < 10_000:
            failures.append(f"Custom PDF unexpectedly tiny: {custom_pdf_size} bytes")
        if not mbox or abs(mbox[0] - exp_w_pt) > 3.0 or abs(mbox[1] - exp_h_pt) > 3.0:
            failures.append(f"Custom PDF MediaBox mismatch: got {mbox}, expected {exp_w_pt:.1f}x{exp_h_pt:.1f} pt")

        mn = reports["math_notepad_100"]["math"]
        print(f"  [Math Notepad] katex={mn['katexCount']} display={mn['displayCount']} fontsLoaded={mn['katexFontCount']} errHighlight={mn['hasErrorHighlight']} jsLinks={mn['unsafeJsLinks']} scripts={mn['scriptCount']}")
        if mn["katexCount"] < 10 or mn["displayCount"] < 3:
            failures.append(f"Math Notepad expected >=10 katex & >=3 display nodes: {mn}")
        if mn["katexFontCount"] < 1:
            failures.append(f"KaTeX woff2 fonts did not load in document.fonts: {mn}")
        if mn["unsafeJsLinks"] != 0 or mn["scriptCount"] != 0:
            failures.append(f"Math XSS guard failed: {mn}")
        if not mn["hasErrorHighlight"]:
            failures.append(f"Expected graceful KaTeX error highlight for \\unknowncmd: {mn}")

        ml = reports["math_layout_a4"]
        mla, mlm = ml["a4"], ml["math"]
        print(f"  [Math A4] pages={mla['pageCount']} katex={mlm['katexCount']} overflows={mla['overflowPages']}")
        if mla["pageCount"] < 2 or mlm["katexCount"] < 10 or mla["overflowPages"]:
            failures.append(f"Math A4 layout check failed: {ml}")

        mdk = reports["math_dark_theme"]
        print(f"  [Math Dark] dark={mdk['darkAttr']} pages={mdk['a4']['pageCount']} katex={mdk['math']['katexCount']} overflows={mdk['a4']['overflowPages']}")
        if mdk["darkAttr"] != "true" or mdk["math"]["katexCount"] < 10 or mdk["a4"]["overflowPages"]:
            failures.append(f"Math dark theme check failed: {mdk}")

        math_pdf_size = math_pdf_path.stat().st_size
        print(f"  [Math PDF] {math_pdf_path.name} ({math_pdf_size:,} bytes)")
        if math_pdf_size < 20_000:
            failures.append(f"Math PDF unexpectedly tiny: {math_pdf_size} bytes")

        ln = reports["links_and_folder_nav"]
        print(
            f"  [Links & Nav] pos={ln['folderPos']} prevDis={ln['prevDisabled']} nextDis={ln['nextDisabled']} "
            f"local={ln['localLinkMsg']} modal='{ln['modalTitle']}' btns=({ln['openBtnText']},{ln['cancelBtnText']}) "
            f"ipc=({ln['sentBeforeConfirm']},{ln['sentAfterCancel']},{ln['sentAfterConfirm']})"
        )
        if not (ln["folderPos"] == "5/5" and not ln["prevDisabled"] and ln["nextDisabled"] and "04_tex_math_showcase.md" in ln["prevTitle"]):
            failures.append(f"Folder nav check failed: {ln}")
        if not (ln["localLinkMsg"] and ln["localLinkMsg"].get("href") == "./04_tex_math_showcase.md"):
            failures.append(f"Local link IPC check failed: {ln}")
        if not (
            ln["modalOpen"]
            and ln["modalTitle"] == "연결할까요?"
            and ln["openBtnText"] == "연결"
            and ln["cancelBtnText"] == "취소"
            and ln["sentBeforeConfirm"] == 0
            and ln["cancelHidesModal"]
            and ln["sentAfterCancel"] == 0
            and ln["sentAfterConfirm"] == 1
        ):
            failures.append(f"URL confirm modal check failed: {ln}")

        np100_rep = reports["notepad_100"]
        npfw_rep = reports["notepad_full_width"]
        a4_rep = reports["a4_100"]
        fs_rep = reports["fullscreen_layout_1920"]
        print(
            f"  [Comfort Width] on_vis={np100_rep['comfortBtnVisible']} on_act={np100_rep['comfortBtnActive']} w={np100_rep['notepad']['artWidthPx']:.0f}px "
            f"toolbarH={np100_rep['toolbarHeight']:.0f}px | off_w={npfw_rep['notepad']['artWidthPx']:.0f}px "
            f"| layout_vis={a4_rep['comfortBtnVisible']} | fs1920_btn='{fs_rep['fullscreenBtnText']}' fs_vis={fs_rep['comfortBtnVisible']}"
        )
        if not (np100_rep["comfortBtnVisible"] and np100_rep["comfortBtnActive"] and np100_rep["notepad"]["artWidthPx"] < 900):
            failures.append(f"Comfortable width ON check failed: {np100_rep}")
        if np100_rep["toolbarHeight"] > 52:
            failures.append(f"Toolbar wrapped to two lines at 1320px: height={np100_rep['toolbarHeight']}")
        if not (npfw_rep["comfortBtnVisible"] and not npfw_rep["comfortBtnActive"] and npfw_rep["notepad"]["artWidthPx"] >= 1200):
            failures.append(f"Comfortable width OFF (full-width) check failed: {npfw_rep}")
        if a4_rep["comfortBtnVisible"]:
            failures.append("Comfortable width button MUST be hidden in Layout Mode!")
        if not (fs_rep["fullscreenBtnText"] == "창 화면" and not fs_rep["comfortBtnVisible"] and not fs_rep["a4"]["overflowPages"] and fs_rep["a4"]["sheetInnerWidthPx"] > 780):
            failures.append(f"Fullscreen 1920x1080 Layout check failed: {fs_rep}")

        fs140_rep = reports["a4_font_scale_140"]
        fs140_ratio = fs140_rep["a4"]["sheetFontSizePx"] / max(0.01, a4_rep["a4"]["sheetFontSizePx"])
        fs140_pdf_size = fs140_pdf_path.stat().st_size
        fs140_pdf_pages = count_pdf_pages(fs140_pdf_path)
        print(
            f"  [Font Scale] notepad_vis={np100_rep['fontScaleVisible']} a4_vis={a4_rep['fontScaleVisible']} a4_toolbarH={a4_rep['toolbarHeight']:.0f}px "
            f"| 100%={a4_rep['a4']['sheetFontSizePx']:.2f}px ({a4_rep['a4']['pageCount']}p) "
            f"| 140%={fs140_rep['a4']['sheetFontSizePx']:.2f}px ratio={fs140_ratio:.2f} ({fs140_rep['a4']['pageCount']}p) "
            f"| PDF={fs140_pdf_pages}p ({fs140_pdf_size:,} bytes) overflows={fs140_rep['a4']['overflowPages']}"
        )
        if np100_rep["fontScaleVisible"]:
            failures.append("Font scale control MUST be hidden in Notepad Mode!")
        if not (a4_rep["fontScaleVisible"] and a4_rep["toolbarHeight"] <= 52):
            failures.append(f"Layout toolbar check failed (fontScaleVisible/single-row): {a4_rep}")
        if not (
            fs140_rep["fontScaleVisible"]
            and fs140_rep["fontScaleReadout"] == "140%"
            and 1.35 <= fs140_ratio <= 1.45
            and fs140_rep["a4"]["pageCount"] >= a4_rep["a4"]["pageCount"]
            and not fs140_rep["a4"]["overflowPages"]
        ):
            failures.append(f"Layout 140% font scale check failed: {fs140_rep}")
        if fs140_pdf_size < 15_000 or fs140_pdf_pages != fs140_rep["a4"]["pageCount"]:
            failures.append(
                f"140% Font Scale PDF mismatch: pages={fs140_pdf_pages} (exp {fs140_rep['a4']['pageCount']}) size={fs140_pdf_size}"
            )

        (OUT_DIR / "reports.json").write_text(json.dumps(reports, ensure_ascii=False, indent=2), encoding="utf-8")

        if failures:
            print("\n[verify_ui] FAILED assertions:")
            for f in failures:
                print("  -", f)
            return 1

        print("\n[verify_ui] ALL ASSERTIONS PASSED!")
        return 0
    finally:
        httpd.shutdown()
        shutil.rmtree(tmp_profile, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
