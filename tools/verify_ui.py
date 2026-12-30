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
import socketserver
import subprocess
import sys
import threading
import time
from pathlib import Path
from urllib.parse import unquote, urlparse

PROJECT_ROOT = Path(__file__).resolve().parent.parent
UI_DIR = PROJECT_ROOT / "src" / "ui"
SAMPLES_DIR = PROJECT_ROOT / "samples"
ICON_SVG = PROJECT_ROOT / "assets" / "icons" / "graphite.svg"
OUT_DIR = PROJECT_ROOT / "verify_out"
CARGO_LOCAL = PROJECT_ROOT / "cargo-local.ps1"
EDGE_EXE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"

EDGE_USER_DATA = OUT_DIR / "edge_profile"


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


def build_injected_html(scenario: str, snapshot_json: str) -> bytes:
    index_html = (UI_DIR / "index.html").read_text(encoding="utf-8")
    # Inject a tiny harness script right before </body> that waits for app.js then drives the scenario
    harness_tag = (
        f'<script id="graphite-verify-data" type="application/json">{snapshot_json.replace("</", "<\\/")}</script>\n'
        f'<script>window.__GRAPHITE_SCENARIO = {json.dumps(scenario)};</script>\n'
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

    return {
      pageCount: sheets.length,
      slotWidthPx: firstSlotRect.width,
      slotHeightPx: firstSlotRect.height,
      sheetInnerWidthPx: sheets[0] ? sheets[0].offsetWidth : 0,
      sheetInnerHeightPx: sheets[0] ? sheets[0].offsetHeight : 0,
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
    if (window.__graphiteRepaginateNow) window.__graphiteRepaginateNow();
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  }

  async function runScenario() {
    const snap = cloneSnap();
    try {
    if (scenario === 'notepad_100') {
      snap.view_mode = 'notepad';
      snap.active_tab.zoom_percent = 100;
      window.__graphiteReceiveState(snap);
      await waitForImagesAndLayout();
      emitReport({ scenario, notepad: measureNotepadLines() });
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
      emitReport({ scenario, a4: measureA4Sheets() });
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
      emitReport({ scenario, modalVisible, secCount, optBtnText: document.getElementById('lbl-options').textContent, editBtnText: document.getElementById('btn-enter-edit').textContent, editionText: document.getElementById('opt-edition-pill').textContent });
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
      emitReport({ scenario, modalVisible, secCount, optBtnText: document.getElementById('lbl-options').textContent, editBtnText: document.getElementById('btn-enter-edit').textContent, modeNotepadText: document.getElementById('btn-mode-notepad').textContent, statusText: document.getElementById('status-mode-pill').textContent, optTitle: document.getElementById('opt-modal-title').textContent });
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
                    body = build_injected_html(segs[1], snapshots[segs[0]])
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


def edge_screenshot(url: str, out_png: Path):
    cmd = [
        EDGE_EXE,
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        f"--user-data-dir={EDGE_USER_DATA}",
        "--window-size=1320,880",
        "--virtual-time-budget=8000",
        f"--screenshot={out_png}",
        url,
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
    if proc.returncode != 0 or not out_png.exists():
        raise RuntimeError(f"Edge screenshot failed ({out_png.name}): {proc.stderr}")


def edge_dump_report(url: str) -> dict:
    cmd = [
        EDGE_EXE,
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        f"--user-data-dir={EDGE_USER_DATA}",
        "--window-size=1320,880",
        "--virtual-time-budget=8000",
        "--dump-dom",
        url,
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=60)
    m = re.search(r'<pre id="__verify_report"[^>]*>(.*?)</pre>', proc.stdout, flags=re.DOTALL)
    if not m:
        raise RuntimeError(f"Could not find __verify_report in DOM for {url} (rc={proc.returncode}, stdout_len={len(proc.stdout)}, stderr={proc.stderr[:300]!r})")
    raw = (
        m.group(1)
        .replace("&quot;", '"')
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
    )
    return json.loads(raw)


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


def main() -> int:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    EDGE_USER_DATA.mkdir(parents=True, exist_ok=True)

    print("[verify_ui] Exporting exact Rust UiSnapshot JSONs...")
    guide_snap = run_snapshot("samples/01_graphite_guide.md")
    stress_snap = run_snapshot("samples/02_pagination_stress.md")

    snapshots = {
        "guide": json.dumps(guide_snap, ensure_ascii=False),
        "stress": json.dumps(stress_snap, ensure_ascii=False),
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
        ]

        for doc_key, sc_name, png_name in scenarios:
            url = f"http://127.0.0.1:{port}/scenario/{doc_key}/{sc_name}"
            print(f"[verify_ui] Running {doc_key}/{sc_name} ...")
            rep = edge_dump_report(url)
            reports[sc_name] = rep
            edge_screenshot(url, OUT_DIR / png_name)

        # Print-to-PDF from Graphite Dark theme to verify auto white-paper print conversion
        pdf_url = f"http://127.0.0.1:{port}/scenario/stress/print_dark"
        pdf_path = OUT_DIR / "10_print_dark_to_white.pdf"
        print("[verify_ui] Generating real A4 Print PDF from Graphite Dark theme ...")
        edge_print_pdf(pdf_url, pdf_path)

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
        if not (oko["modalVisible"] and oko["secCount"] == 4 and oko["optBtnText"] == "옵션" and oko["editionText"] == "포터블 모드"):
            failures.append(f"Options KO check failed: {oko}")
        if not (oen["modalVisible"] and oen["secCount"] == 4 and oen["optBtnText"] == "Options" and oen["optTitle"] == "Options" and oen["editBtnText"] == "Edit Mode" and oen["statusText"] == "Read-Only"):
            failures.append(f"Options EN check failed: {oen}")

        pdf_size = pdf_path.stat().st_size
        print(f"  [Print PDF] {pdf_path.name} ({pdf_size:,} bytes)")
        if pdf_size < 10_000:
            failures.append(f"Printed PDF unexpectedly tiny: {pdf_size} bytes")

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


if __name__ == "__main__":
    sys.exit(main())
