"""Fetch and vendor minimal woff2-only KaTeX assets into assets/vendor/katex/.

Downloads the official KaTeX v0.19.5 release tarball from GitHub, keeps only:
- katex.min.js
- katex.min.css (rewritten so @font-face rules reference only woff2)
- fonts/*.woff2
- LICENSE
"""

from __future__ import annotations

import io
import re
import tarfile
import urllib.request
from pathlib import Path

KATEX_VERSION = "0.19.5"
TARBALL_URL = f"https://github.com/KaTeX/KaTeX/releases/download/v{KATEX_VERSION}/katex.tar.gz"
ROOT = Path(__file__).resolve().parent.parent
DEST = ROOT / "assets" / "vendor" / "katex"
FONTS_DEST = DEST / "fonts"


def trim_css_to_woff2_only(css: str) -> str:
    """Rewrite @font-face src declarations to keep only url(fonts/*.woff2) format('woff2')."""
    def repl(match: re.Match[str]) -> str:
        name = match.group(1)
        return f'src:url(fonts/{name}.woff2) format("woff2")'

    # Match minified KaTeX @font-face src list containing woff2, woff, ttf
    pattern = re.compile(
        r'src\s*:\s*url\(fonts/([^)]+?)\.woff2\)\s*format\("woff2"\)'
        r'(?:\s*,\s*url\(fonts/[^)]+?\.(?:woff|ttf)\)\s*format\("(?:woff|truetype)"\))+',
        flags=re.IGNORECASE,
    )
    trimmed = pattern.sub(repl, css)

    # Double-check no legacy .woff or .ttf references remain
    if re.search(r'\.ttf\b', trimmed, flags=re.IGNORECASE):
        raise RuntimeError("Found remaining .ttf reference after trimming katex.min.css")
    if re.search(r'\.woff(?!2)\b', trimmed, flags=re.IGNORECASE):
        raise RuntimeError("Found remaining .woff reference after trimming katex.min.css")
    return trimmed


def main() -> int:
    DEST.mkdir(parents=True, exist_ok=True)
    FONTS_DEST.mkdir(parents=True, exist_ok=True)

    print(f"[fetch_katex] Downloading {TARBALL_URL} ...")
    req = urllib.request.Request(TARBALL_URL, headers={"User-Agent": "Graphite-VendorScript/1.0"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        tar_bytes = resp.read()
    print(f"[fetch_katex] Downloaded {len(tar_bytes):,} bytes")

    js_bytes: bytes | None = None
    css_bytes: bytes | None = None
    license_bytes: bytes | None = None
    woff2_files: dict[str, bytes] = {}

    with tarfile.open(fileobj=io.BytesIO(tar_bytes), mode="r:gz") as tf:
        for member in tf.getmembers():
            if not member.isfile():
                continue
            norm = member.name.replace("\\", "/")
            if norm.endswith("/katex.min.js") or norm == "katex.min.js":
                f = tf.extractfile(member)
                if f:
                    js_bytes = f.read()
            elif norm.endswith("/katex.min.css") or norm == "katex.min.css":
                f = tf.extractfile(member)
                if f:
                    css_bytes = f.read()
            elif norm.endswith("/LICENSE") or norm == "LICENSE":
                f = tf.extractfile(member)
                if f:
                    license_bytes = f.read()
            elif "/fonts/" in norm and norm.endswith(".woff2"):
                fname = Path(norm).name
                f = tf.extractfile(member)
                if f:
                    woff2_files[fname] = f.read()

    if not js_bytes or not css_bytes or not woff2_files:
        raise RuntimeError(
            f"Incomplete KaTeX archive: js={bool(js_bytes)} css={bool(css_bytes)} fonts={len(woff2_files)}"
        )

    trimmed_css = trim_css_to_woff2_only(css_bytes.decode("utf-8"))
    referenced = sorted(set(re.findall(r'url\(fonts/([^)]+?\.woff2)\)', trimmed_css)))
    missing = [r for r in referenced if r not in woff2_files]
    if missing:
        raise RuntimeError(f"Fonts referenced in CSS missing from tarball: {missing}")

    # Remove stale woff2 files not in referenced set
    for old in FONTS_DEST.glob("*.woff2"):
        if old.name not in referenced:
            old.unlink()

    (DEST / "katex.min.js").write_bytes(js_bytes)
    (DEST / "katex.min.css").write_text(trimmed_css, encoding="utf-8")

    for name in referenced:
        (FONTS_DEST / name).write_bytes(woff2_files[name])

    if license_bytes:
        (DEST / "LICENSE").write_bytes(license_bytes)
    else:
        (DEST / "LICENSE").write_text(
            f"KaTeX v{KATEX_VERSION} — MIT License\n"
            "Copyright (c) 2013-2026 Khan Academy and other contributors\n"
            "https://github.com/KaTeX/KaTeX\n",
            encoding="utf-8",
        )

    total_font_bytes = sum(len(woff2_files[n]) for n in referenced)
    print(f"[fetch_katex] katex.min.js  : {len(js_bytes):,} bytes")
    print(f"[fetch_katex] katex.min.css : {len(trimmed_css.encode('utf-8')):,} bytes (woff2-only)")
    print(f"[fetch_katex] fonts/*.woff2 : {len(referenced)} files, {total_font_bytes:,} bytes total")
    for name in referenced:
        print(f"  - {name} ({len(woff2_files[name]):,} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
