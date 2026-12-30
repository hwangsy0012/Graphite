"""
Graphite Brand Icon Studio Renderer (4096x4096 -> Multi-Resolution PNG, ICO & SVG)
Concept: Modernist Bauhaus / Windows 11 Fluent fusion of:
  1. Continuous-curvature dark carbon squircle tile with brushed graphite grain & Swiss grid
  2. Faceted 3D hexagonal crystalline graphite prism
  3. High-contrast porcelain-white A4 sheet with 45-degree geometric corner fold
  4. Two-tone faceted graphite nib / Markdown downward symbol + Bauhaus structural header accent
"""

import math
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageChops

PROJECT_ROOT = Path(__file__).resolve().parent.parent
ICONS_DIR = PROJECT_ROOT / "assets" / "icons"
ICONS_DIR.mkdir(parents=True, exist_ok=True)


def superellipse_points(cx: float, cy: float, rx: float, ry: float, n: float = 4.8, steps: int = 720):
    pts = []
    for i in range(steps):
        theta = 2.0 * math.pi * i / steps
        ct = math.cos(theta)
        st = math.sin(theta)
        x = cx + rx * (1.0 if ct >= 0 else -1.0) * (abs(ct) ** (2.0 / n))
        y = cy + ry * (1.0 if st >= 0 else -1.0) * (abs(st) ** (2.0 / n))
        pts.append((x, y))
    return pts


def rounded_polygon_points(vertices, radius: float, arc_steps: int = 24):
    """Generate smooth rounded-corner polygon vertices for precision machined edges."""
    pts = []
    k = len(vertices)
    for i in range(k):
        p_prev = np.array(vertices[(i - 1) % k], dtype=float)
        p_curr = np.array(vertices[i], dtype=float)
        p_next = np.array(vertices[(i + 1) % k], dtype=float)

        v1 = p_prev - p_curr
        v2 = p_next - p_curr
        l1 = np.linalg.norm(v1)
        l2 = np.linalg.norm(v2)
        u1 = v1 / l1
        u2 = v2 / l2

        dot = float(np.clip(np.dot(u1, u2), -0.9999, 0.9999))
        angle = math.acos(dot)
        tan_half = math.tan(angle / 2.0)
        d = min(radius / tan_half, l1 * 0.45, l2 * 0.45)
        eff_r = d * tan_half

        start_pt = p_curr + u1 * d
        end_pt = p_curr + u2 * d

        bisector = u1 + u2
        bisector = bisector / np.linalg.norm(bisector)
        center_dist = eff_r / math.sin(angle / 2.0)
        arc_center = p_curr + bisector * center_dist

        a1 = math.atan2(start_pt[1] - arc_center[1], start_pt[0] - arc_center[0])
        a2 = math.atan2(end_pt[1] - arc_center[1], end_pt[0] - arc_center[0])
        diff = (a2 - a1 + math.pi) % (2.0 * math.pi) - math.pi

        for s in range(arc_steps + 1):
            t = s / arc_steps
            ang = a1 + diff * t
            pts.append((float(arc_center[0] + eff_r * math.cos(ang)),
                        float(arc_center[1] + eff_r * math.sin(ang))))
    return pts


def linear_gradient_rgba(size: int, p0, p1, c0, c1) -> Image.Image:
    """Smooth float64 linear gradient between p0 and p1."""
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float64)
    dx = p1[0] - p0[0]
    dy = p1[1] - p0[1]
    denom = dx * dx + dy * dy
    t = ((xx - p0[0]) * dx + (yy - p0[1]) * dy) / max(denom, 1e-6)
    t = np.clip(t, 0.0, 1.0)[..., None]

    c0_arr = np.array(c0, dtype=np.float64)
    c1_arr = np.array(c1, dtype=np.float64)
    out = c0_arr * (1.0 - t) + c1_arr * t
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), mode="RGBA")


def composite_masked(canvas: Image.Image, fill_img: Image.Image, mask: Image.Image) -> Image.Image:
    layer = fill_img.copy()
    existing_a = layer.getchannel("A")
    combined_a = ImageChops.multiply(existing_a, mask)
    layer.putalpha(combined_a)
    return Image.alpha_composite(canvas, layer)


def make_drop_shadow(mask: Image.Image, offset_x: int, offset_y: int, blur_radius: float, opacity: float, color=(4, 6, 10)) -> Image.Image:
    size = mask.size[0]
    shifted = Image.new("L", (size, size), 0)
    shifted.paste(mask, (offset_x, offset_y))
    blurred = shifted.filter(ImageFilter.GaussianBlur(radius=blur_radius))
    arr = np.array(blurred, dtype=np.float64) * opacity
    rgba = np.zeros((size, size, 4), dtype=np.uint8)
    rgba[..., 0] = color[0]
    rgba[..., 1] = color[1]
    rgba[..., 2] = color[2]
    rgba[..., 3] = np.clip(arr, 0, 255).astype(np.uint8)
    return Image.fromarray(rgba, mode="RGBA")


def downsample_premultiplied(img: Image.Image, target_size: int) -> Image.Image:
    """Premultiplied-alpha Lanczos downsampling to eliminate dark edge halos."""
    arr = np.array(img, dtype=np.float64) / 255.0
    rgb = arr[..., :3]
    alpha = arr[..., 3:4]
    premul = np.concatenate([rgb * alpha, alpha], axis=-1)
    premul_u8 = np.clip(premul * 255.0 + 0.5, 0, 255).astype(np.uint8)
    resized = Image.fromarray(premul_u8, mode="RGBA").resize((target_size, target_size), Image.Resampling.LANCZOS)

    r_arr = np.array(resized, dtype=np.float64) / 255.0
    r_alpha = r_arr[..., 3:4]
    safe_alpha = np.where(r_alpha > 1e-4, r_alpha, 1.0)
    unpremul_rgb = np.where(r_alpha > 1e-4, r_arr[..., :3] / safe_alpha, 0.0)
    final = np.concatenate([np.clip(unpremul_rgb, 0.0, 1.0), r_alpha], axis=-1)
    return Image.fromarray(np.clip(final * 255.0 + 0.5, 0, 255).astype(np.uint8), mode="RGBA")


def render_master_icon(S: int = 2048) -> Image.Image:
    """Render studio-grade 2048x2048 master icon (later supersampled/downsampled)."""
    scale = S / 1024.0
    cx = cy = S / 2.0

    canvas = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    # ------------------------------------------------------------------
    # 1. Windows 11 Squircle Base Tile (888x888 on 1024 grid -> transparent padding)
    # ------------------------------------------------------------------
    tile_r = 444.0 * scale
    sq_pts = superellipse_points(cx, cy, tile_r, tile_r, n=4.8, steps=900)
    sq_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(sq_mask).polygon(sq_pts, fill=255)

    # Rich dark obsidian-graphite base surface + radial top-left studio light + brushed micro-grain
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float64)
    nx = (xx - cx) / tile_r
    ny = (yy - cy) / tile_r

    diag_t = np.clip((nx * 0.65 + ny * 0.85 + 1.1) / 2.2, 0.0, 1.0)
    base_r = 34.0 * (1.0 - diag_t) + 12.0 * diag_t
    base_g = 39.0 * (1.0 - diag_t) + 14.0 * diag_t
    base_b = 49.0 * (1.0 - diag_t) + 19.0 * diag_t

    # Studio key-light glow at upper-left
    dist_key = np.sqrt((nx + 0.38) ** 2 + (ny + 0.48) ** 2)
    glow = np.exp(-(dist_key ** 2) / 0.95) * 24.0
    base_r += glow * 0.82
    base_g += glow * 0.90
    base_b += glow * 1.08

    # Subtle bottom-right ambient bounce (cool slate)
    dist_rim = np.sqrt((nx - 0.55) ** 2 + (ny - 0.60) ** 2)
    rim_bounce = np.exp(-(dist_rim ** 2) / 0.80) * 9.0
    base_r += rim_bounce * 0.7
    base_g += rim_bounce * 0.85
    base_b += rim_bounce * 1.15

    # Anisotropic diagonal brushed carbon texture (extremely subtle, tactile)
    rng = np.random.default_rng(42)
    stripe_coord = ((xx * 0.7071 + yy * 0.7071) / max(1.0, scale)).astype(int)
    stripe_lut = rng.normal(0.0, 0.85, size=S * 3)
    brushed = stripe_lut[stripe_coord % (S * 3)]
    fine_grain = rng.normal(0.0, 0.55, size=(S, S))
    tex = brushed + fine_grain

    tile_rgba = np.zeros((S, S, 4), dtype=np.uint8)
    tile_rgba[..., 0] = np.clip(base_r + tex, 0, 255).astype(np.uint8)
    tile_rgba[..., 1] = np.clip(base_g + tex, 0, 255).astype(np.uint8)
    tile_rgba[..., 2] = np.clip(base_b + tex, 0, 255).astype(np.uint8)
    tile_rgba[..., 3] = 255
    tile_img = Image.fromarray(tile_rgba, mode="RGBA")
    canvas = composite_masked(canvas, tile_img, sq_mask)

    # Subtle Swiss Modernist geometric construction grid inside tile
    grid_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grid_layer)
    grid_lw = max(1, int(round(1.4 * scale)))
    grid_col = (203, 213, 225, 11)
    for pos in (256, 512, 768):
        p = int(round(pos * scale))
        gd.line([(p, int(68 * scale)), (p, int(956 * scale))], fill=grid_col, width=grid_lw)
        gd.line([(int(68 * scale), p), (int(956 * scale), p)], fill=grid_col, width=grid_lw)
    circ_r = 342 * scale
    gd.ellipse([cx - circ_r, cy - circ_r, cx + circ_r, cy + circ_r], outline=(203, 213, 225, 14), width=grid_lw)
    canvas = composite_masked(canvas, grid_layer, sq_mask)

    # ------------------------------------------------------------------
    # 2. Faceted 3D Hexagonal Graphite Crystal Prism
    # ------------------------------------------------------------------
    hex_R = 340.0 * scale
    hex_raw_verts = []
    for k in range(6):
        ang = -math.pi / 2.0 + k * (math.pi / 3.0)  # Point-top regular hexagon
        hex_raw_verts.append((cx + hex_R * math.cos(ang), cy + hex_R * math.sin(ang)))

    hex_smooth = rounded_polygon_points(hex_raw_verts, radius=24.0 * scale, arc_steps=20)
    hex_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(hex_mask).polygon(hex_smooth, fill=255)

    # Deep sculptural shadow beneath hexagonal crystal
    hex_shadow_deep = make_drop_shadow(
        hex_mask,
        offset_x=int(round(0 * scale)),
        offset_y=int(round(28 * scale)),
        blur_radius=34.0 * scale,
        opacity=0.68,
        color=(2, 4, 8),
    )
    hex_shadow_tight = make_drop_shadow(
        hex_mask,
        offset_x=int(round(0 * scale)),
        offset_y=int(round(10 * scale)),
        blur_radius=10.0 * scale,
        opacity=0.45,
        color=(0, 0, 0),
    )
    canvas = composite_masked(canvas, hex_shadow_deep, sq_mask)
    canvas = composite_masked(canvas, hex_shadow_tight, sq_mask)

    # Three isometric 3D crystal facets inside the hexagon (meeting at center)
    # Facet A (Top-Left: v5 -> v0 -> v1 -> center -> v4? Let's split cleanly along 3 120-deg Y-axes from center!)
    # Vertices: v0=Top(12 o'clock), v1=Top-Right(2), v2=Bot-Right(4), v3=Bottom(6), v4=Bot-Left(8), v5=Top-Left(10)
    v = hex_raw_verts
    center_pt = (cx, cy)

    # Left-Upper lit titanium-graphite facet (v4 -> v5 -> v0 -> v1_mid -> center)
    # Actually 3 clean isometric rhombuses meeting at center:
    #   1) Top-Left Facet: center -> v4(8h) -> v5(10h) -> v0(12h)
    #   2) Top-Right Facet: center -> v0(12h) -> v1(2h) -> v2(4h)
    #   3) Bottom Facet: center -> v2(4h) -> v3(6h) -> v4(8h)
    # Wait: extend outer vertices by 1.15x and clip with hex_mask so rounded outer corners are seamless!
    def ext(pt, factor=1.18):
        return (cx + (pt[0] - cx) * factor, cy + (pt[1] - cy) * factor)

    facets_img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    # Facet 1: Top-Left (Key-lit satin titanium-graphite)
    f1_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(f1_mask).polygon([center_pt, ext(v[4]), ext(v[5]), ext(v[0])], fill=255)
    f1_grad = linear_gradient_rgba(
        S,
        (cx - 260 * scale, cy - 260 * scale),
        (cx + 40 * scale, cy + 120 * scale),
        (96, 108, 130, 255),
        (52, 59, 73, 255),
    )
    facets_img = composite_masked(facets_img, f1_grad, f1_mask)

    # Facet 2: Top-Right (Brushed mid gunmetal graphite)
    f2_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(f2_mask).polygon([center_pt, ext(v[0]), ext(v[1]), ext(v[2])], fill=255)
    f2_grad = linear_gradient_rgba(
        S,
        (cx + 40 * scale, cy - 280 * scale),
        (cx + 260 * scale, cy + 160 * scale),
        (72, 81, 98, 255),
        (37, 42, 53, 255),
    )
    facets_img = composite_masked(facets_img, f2_grad, f2_mask)

    # Facet 3: Bottom (Deep rich carbon-obsidian base facet)
    f3_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(f3_mask).polygon([center_pt, ext(v[2]), ext(v[3]), ext(v[4])], fill=255)
    f3_grad = linear_gradient_rgba(
        S,
        (cx, cy),
        (cx, cy + 340 * scale),
        (41, 46, 58, 255),
        (22, 25, 33, 255),
    )
    facets_img = composite_masked(facets_img, f3_grad, f3_mask)

    # Inner recessed hexagonal step (layered graphene depth ring!)
    inner_hex_R = 290.0 * scale
    inner_hex_verts = [
        (cx + inner_hex_R * math.cos(-math.pi / 2.0 + k * math.pi / 3.0),
         cy + inner_hex_R * math.sin(-math.pi / 2.0 + k * math.pi / 3.0))
        for k in range(6)
    ]
    inner_hex_smooth = rounded_polygon_points(inner_hex_verts, radius=18.0 * scale, arc_steps=18)
    inner_hex_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(inner_hex_mask).polygon(inner_hex_smooth, fill=255)
    inner_hex_grad = linear_gradient_rgba(
        S,
        (cx - 200 * scale, cy - 240 * scale),
        (cx + 200 * scale, cy + 260 * scale),
        (44, 50, 63, 235),
        (20, 23, 30, 245),
    )
    facets_img = composite_masked(facets_img, inner_hex_grad, inner_hex_mask)

    # Specular crystal ridge lines + inner & outer hexagonal metallic bevels
    ridge_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    rd = ImageDraw.Draw(ridge_layer)
    ridge_w = max(2, int(round(2.2 * scale)))
    for idx, alpha in [(0, 120), (2, 55), (4, 80)]:
        rd.line([center_pt, v[idx]], fill=(226, 232, 240, alpha), width=ridge_w)
    rd.line(inner_hex_smooth + [inner_hex_smooth[0]], fill=(203, 213, 225, 65), width=max(1, int(round(1.8 * scale))))

    facets_img = Image.alpha_composite(facets_img, ridge_layer)
    canvas = composite_masked(canvas, facets_img, hex_mask)

    # Outer hexagon specular rim highlight (bright top-left platinum -> subtle dark steel bottom-right)
    hex_border_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(hex_border_mask).line(
        hex_smooth + [hex_smooth[0]],
        fill=255,
        width=max(2, int(round(3.2 * scale))),
    )
    hex_rim_grad = linear_gradient_rgba(
        S,
        (cx - 280 * scale, cy - 320 * scale),
        (cx + 280 * scale, cy + 320 * scale),
        (241, 245, 249, 195),
        (100, 116, 139, 45),
    )
    canvas = composite_masked(canvas, hex_rim_grad, ImageChops.multiply(hex_border_mask, hex_mask))

    # ------------------------------------------------------------------
    # 3. Crisp Modernist Porcelain-White A4 Document Sheet (with 45° Fold)
    # ------------------------------------------------------------------
    # A4-proportioned card centered inside the hexagonal graphite prism
    doc_w = 306.0 * scale
    doc_h = 416.0 * scale
    fold_s = 84.0 * scale
    doc_cr = 22.0 * scale

    x0 = cx - doc_w / 2.0
    y0 = cy - doc_h / 2.0
    x1 = cx + doc_w / 2.0
    y1 = cy + doc_h / 2.0

    # Build A4 sheet polygon: rounded top-left, bottom-left, bottom-right, and crisp 45-deg cut at top-right
    # Vertices clockwise: top-left, fold-top, fold-right, bottom-right, bottom-left
    doc_raw = [
        (x0, y0),
        (x1 - fold_s, y0),
        (x1, y0 + fold_s),
        (x1, y1),
        (x0, y1),
    ]
    # Round corners selectively (larger radius on 3 outer corners, tiny crisp 4px radius on fold vertices)
    def build_doc_outline():
        pts = []
        radii = [doc_cr, 4.0 * scale, 4.0 * scale, doc_cr, doc_cr]
        k = len(doc_raw)
        for i in range(k):
            p_prev = np.array(doc_raw[(i - 1) % k], dtype=float)
            p_curr = np.array(doc_raw[i], dtype=float)
            p_next = np.array(doc_raw[(i + 1) % k], dtype=float)
            v1 = p_prev - p_curr
            v2 = p_next - p_curr
            l1, l2 = np.linalg.norm(v1), np.linalg.norm(v2)
            u1, u2 = v1 / l1, v2 / l2
            angle = math.acos(float(np.clip(np.dot(u1, u2), -0.9999, 0.9999)))
            tan_half = math.tan(angle / 2.0)
            r = radii[i]
            d = min(r / tan_half, l1 * 0.45, l2 * 0.45)
            eff_r = d * tan_half
            s_pt = p_curr + u1 * d
            e_pt = p_curr + u2 * d
            bis = (u1 + u2) / np.linalg.norm(u1 + u2)
            ac = p_curr + bis * (eff_r / math.sin(angle / 2.0))
            a1 = math.atan2(s_pt[1] - ac[1], s_pt[0] - ac[0])
            a2 = math.atan2(e_pt[1] - ac[1], e_pt[0] - ac[0])
            diff = (a2 - a1 + math.pi) % (2.0 * math.pi) - math.pi
            for s in range(21):
                ang = a1 + diff * (s / 20.0)
                pts.append((float(ac[0] + eff_r * math.cos(ang)), float(ac[1] + eff_r * math.sin(ang))))
        return pts

    doc_pts = build_doc_outline()
    doc_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(doc_mask).polygon(doc_pts, fill=255)

    # Studio shadow beneath A4 document sheet onto the graphite prism
    doc_shadow = make_drop_shadow(
        doc_mask,
        offset_x=0,
        offset_y=int(round(18 * scale)),
        blur_radius=22.0 * scale,
        opacity=0.65,
        color=(5, 7, 12),
    )
    canvas = composite_masked(canvas, doc_shadow, hex_mask)

    # Luminous porcelain-alabaster paper gradient
    doc_grad = linear_gradient_rgba(
        S,
        (x0, y0),
        (x1, y1),
        (255, 255, 255, 255),
        (228, 234, 243, 255),
    )
    canvas = composite_masked(canvas, doc_grad, doc_mask)

    # Folded corner flap + cast triangle shadow onto page
    flap_pts = [
        (x1 - fold_s, y0),
        (x1, y0 + fold_s),
        (x1 - fold_s + 2 * scale, y0 + fold_s - 2 * scale),
    ]
    flap_rounded = rounded_polygon_points(
        [(x1 - fold_s, y0), (x1, y0 + fold_s), (x1 - fold_s, y0 + fold_s)],
        radius=6.0 * scale,
        arc_steps=12,
    )
    flap_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(flap_mask).polygon(flap_rounded, fill=255)
    flap_mask = ImageChops.multiply(flap_mask, doc_mask)

    flap_shadow = make_drop_shadow(
        flap_mask,
        offset_x=int(round(-5 * scale)),
        offset_y=int(round(8 * scale)),
        blur_radius=8.0 * scale,
        opacity=0.22,
        color=(15, 23, 42),
    )
    canvas = composite_masked(canvas, flap_shadow, doc_mask)

    flap_grad = linear_gradient_rgba(
        S,
        (x1 - fold_s, y0 + fold_s),
        (x1 - fold_s * 0.3, y0 + fold_s * 0.3),
        (203, 213, 225, 255),
        (235, 240, 247, 255),
    )
    canvas = composite_masked(canvas, flap_grad, flap_mask)

    # ------------------------------------------------------------------
    # 4. Bauhaus-Modernist Sculpted Graphite "M" + Markdown Chevron Accent
    #    Strictly aligned on a Swiss typographic grid inside the A4 sheet
    # ------------------------------------------------------------------
    pad_x = 42.0 * scale
    ix0 = x0 + pad_x
    ix1 = x1 - pad_x  # Inner width = 306 - 84 = 222 * scale

    # (A) Top Swiss Editorial Meta Bars (left of the 45-deg folded corner)
    meta_y = y0 + 48.0 * scale
    meta_h = 12.0 * scale

    meta1_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(meta1_mask).rounded_rectangle(
        [ix0, meta_y, ix0 + 42.0 * scale, meta_y + meta_h],
        radius=6.0 * scale,
        fill=255,
    )
    canvas = composite_masked(canvas, Image.new("RGBA", (S, S), (28, 33, 44, 255)), meta1_mask)

    meta2_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(meta2_mask).rounded_rectangle(
        [ix0 + 54.0 * scale, meta_y, x1 - fold_s - 20.0 * scale, meta_y + meta_h],
        radius=6.0 * scale,
        fill=255,
    )
    canvas = composite_masked(canvas, Image.new("RGBA", (S, S), (180, 192, 208, 175)), meta2_mask)

    # (B) Monumental 4-Facet Sculpted Graphite "M" (Modernist Ribbon Architecture)
    m_top = y0 + 114.0 * scale
    m_bot = y0 + 306.0 * scale
    m_mid_y = y0 + 244.0 * scale
    col_w = 45.0 * scale
    cr_m = 7.0 * scale

    # Combined silhouette mask of the geometric M for unified subtle drop shadow
    p_left_pillar = [
        (ix0, m_top),
        (ix0 + col_w, m_top),
        (ix0 + col_w, m_bot),
        (ix0, m_bot),
    ]
    p_right_pillar = [
        (ix1 - col_w, m_top),
        (ix1, m_top),
        (ix1, m_bot),
        (ix1 - col_w, m_bot),
    ]
    v_half = 21.0 * scale
    p_right_diag = [
        (cx - v_half, m_mid_y),
        (ix1 - col_w, m_top),
        (ix1, m_top),
        (cx + v_half, m_mid_y),
    ]
    p_left_diag = [
        (ix0, m_top),
        (ix0 + col_w, m_top),
        (cx + v_half, m_mid_y),
        (cx - v_half, m_mid_y),
    ]

    lp_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(lp_mask).polygon(rounded_polygon_points(p_left_pillar, cr_m, 12), fill=255)

    rp_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(rp_mask).polygon(rounded_polygon_points(p_right_pillar, cr_m, 12), fill=255)

    rd_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(rd_mask).polygon(rounded_polygon_points(p_right_diag, cr_m, 12), fill=255)

    ld_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(ld_mask).polygon(rounded_polygon_points(p_left_diag, cr_m, 12), fill=255)

    m_union = ImageChops.lighter(ImageChops.lighter(lp_mask, rp_mask), ImageChops.lighter(rd_mask, ld_mask))
    m_shadow = make_drop_shadow(
        m_union,
        offset_x=0,
        offset_y=int(round(7 * scale)),
        blur_radius=8.0 * scale,
        opacity=0.18,
        color=(15, 23, 42),
    )
    canvas = composite_masked(canvas, m_shadow, doc_mask)

    # Layer 1 & 2: Left and Right Deep Carbon Vertical Pillars
    pillar_grad_l = linear_gradient_rgba(
        S, (ix0, m_top), (ix0 + col_w, m_bot),
        (24, 28, 38, 255), (14, 17, 24, 255),
    )
    pillar_grad_r = linear_gradient_rgba(
        S, (ix1 - col_w, m_top), (ix1, m_bot),
        (28, 33, 44, 255), (16, 19, 27, 255),
    )
    canvas = composite_masked(canvas, pillar_grad_l, lp_mask)
    canvas = composite_masked(canvas, pillar_grad_r, rp_mask)

    # Layer 3: Right Ascending Satin-Gunmetal Ribbon (with subtle shadow on right pillar)
    rd_grad = linear_gradient_rgba(
        S, (cx, m_mid_y), (ix1, m_top),
        (45, 53, 68, 255), (66, 76, 95, 255),
    )
    canvas = composite_masked(canvas, rd_grad, rd_mask)

    # Layer 4: Left Descending Key-Lit Brushed Graphite Ribbon overlapping cleanly at center V
    ld_fold_shadow = make_drop_shadow(
        ld_mask,
        offset_x=int(round(4 * scale)),
        offset_y=int(round(4 * scale)),
        blur_radius=5.0 * scale,
        opacity=0.28,
        color=(8, 10, 16),
    )
    canvas = composite_masked(canvas, ld_fold_shadow, ImageChops.lighter(rd_mask, lp_mask))

    ld_grad = linear_gradient_rgba(
        S, (ix0, m_top), (cx + v_half, m_mid_y),
        (82, 94, 116, 255), (42, 49, 63, 255),
    )
    canvas = composite_masked(canvas, ld_grad, ld_mask)

    # Precision specular bevel highlight along the overlapping ribbon edge
    crease_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(crease_layer).line(
        [(ix0 + col_w, m_top + 4 * scale), (cx + v_half - 2 * scale, m_mid_y - 3 * scale)],
        fill=(226, 232, 240, 110),
        width=max(1, int(round(1.6 * scale))),
    )
    canvas = composite_masked(canvas, crease_layer, ld_mask)

    # (C) Bottom Swiss Baseline Grid: Editorial Slate Bar + Bauhaus Vermilion-Orange Markdown Chevron (▾)
    base_y = y0 + 344.0 * scale
    chev_w = 50.0 * scale
    chev_h = 32.0 * scale

    # Left baseline bar aligned with left pillar
    bbar_h = 13.0 * scale
    bbar_y = base_y + (chev_h - bbar_h) / 2.0
    bbar_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(bbar_mask).rounded_rectangle(
        [ix0, bbar_y, ix1 - chev_w - 20.0 * scale, bbar_y + bbar_h],
        radius=6.5 * scale,
        fill=255,
    )
    canvas = composite_masked(canvas, Image.new("RGBA", (S, S), (180, 192, 208, 190)), bbar_mask)

    # Flush-right Dieter-Rams Vermilion-Amber Downward Markdown Triangle (▾)
    chev_verts = [
        (ix1 - chev_w, base_y),
        (ix1, base_y),
        (ix1 - chev_w / 2.0, base_y + chev_h),
    ]
    chev_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(chev_mask).polygon(rounded_polygon_points(chev_verts, 5.0 * scale, 14), fill=255)
    chev_shadow = make_drop_shadow(
        chev_mask,
        offset_x=0,
        offset_y=int(round(4 * scale)),
        blur_radius=5.0 * scale,
        opacity=0.22,
        color=(180, 60, 10),
    )
    canvas = composite_masked(canvas, chev_shadow, doc_mask)

    chev_grad = linear_gradient_rgba(
        S,
        (ix1 - chev_w, base_y),
        (ix1, base_y + chev_h),
        (252, 136, 38, 255),
        (224, 78, 14, 255),
    )
    canvas = composite_masked(canvas, chev_grad, chev_mask)

    # ------------------------------------------------------------------
    # 5. Outer Squircle Specular Glass Bevel Rim
    # ------------------------------------------------------------------
    rim_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(rim_mask).line(
        sq_pts + [sq_pts[0]],
        fill=255,
        width=max(2, int(round(3.6 * scale))),
    )
    rim_mask = ImageChops.multiply(rim_mask, sq_mask)
    rim_grad = linear_gradient_rgba(
        S,
        (64 * scale, 64 * scale),
        (960 * scale, 960 * scale),
        (241, 245, 249, 130),
        (148, 163, 184, 24),
    )
    canvas = composite_masked(canvas, rim_grad, rim_mask)

    return canvas


def write_matching_svg(svg_path: Path):
    """Write a clean, resolution-independent vector SVG matching the master icon design."""
    svg = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="tileBg" x1="12%" y1="8%" x2="88%" y2="92%">
      <stop offset="0%" stop-color="#252B37"/>
      <stop offset="52%" stop-color="#141820"/>
      <stop offset="100%" stop-color="#0B0D12"/>
    </linearGradient>
    <radialGradient id="keyGlow" cx="30%" cy="24%" r="62%">
      <stop offset="0%" stop-color="#94A3B8" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#94A3B8" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="tileRim" x1="8%" y1="8%" x2="92%" y2="92%">
      <stop offset="0%" stop-color="#F1F5F9" stop-opacity="0.42"/>
      <stop offset="50%" stop-color="#94A3B8" stop-opacity="0.12"/>
      <stop offset="100%" stop-color="#94A3B8" stop-opacity="0.06"/>
    </linearGradient>
    <linearGradient id="facetTL" x1="15%" y1="10%" x2="65%" y2="65%">
      <stop offset="0%" stop-color="#606C82"/>
      <stop offset="100%" stop-color="#343B49"/>
    </linearGradient>
    <linearGradient id="facetTR" x1="45%" y1="10%" x2="90%" y2="75%">
      <stop offset="0%" stop-color="#485162"/>
      <stop offset="100%" stop-color="#252A35"/>
    </linearGradient>
    <linearGradient id="facetBot" x1="50%" y1="45%" x2="50%" y2="100%">
      <stop offset="0%" stop-color="#292E3A"/>
      <stop offset="100%" stop-color="#161921"/>
    </linearGradient>
    <linearGradient id="innerHex" x1="20%" y1="15%" x2="80%" y2="85%">
      <stop offset="0%" stop-color="#2C323F"/>
      <stop offset="100%" stop-color="#14171E"/>
    </linearGradient>
    <linearGradient id="hexRim" x1="18%" y1="12%" x2="82%" y2="88%">
      <stop offset="0%" stop-color="#F1F5F9" stop-opacity="0.72"/>
      <stop offset="100%" stop-color="#64748B" stop-opacity="0.18"/>
    </linearGradient>
    <linearGradient id="paperBg" x1="20%" y1="15%" x2="85%" y2="90%">
      <stop offset="0%" stop-color="#FFFFFF"/>
      <stop offset="100%" stop-color="#E4EAF3"/>
    </linearGradient>
    <linearGradient id="paperFlap" x1="0%" y1="100%" x2="75%" y2="25%">
      <stop offset="0%" stop-color="#CBD5E1"/>
      <stop offset="100%" stop-color="#EBF0F7"/>
    </linearGradient>
    <linearGradient id="amberNode" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#FB8524"/>
      <stop offset="100%" stop-color="#E15310"/>
    </linearGradient>
    <linearGradient id="nibLeft" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#171B24"/>
      <stop offset="100%" stop-color="#0E1117"/>
    </linearGradient>
    <linearGradient id="nibRight" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#404A5C"/>
      <stop offset="100%" stop-color="#272D3A"/>
    </linearGradient>
    <filter id="hexShadow" x="-15%" y="-10%" width="130%" height="135%">
      <feDropShadow dx="0" dy="24" stdDeviation="24" flood-color="#020408" flood-opacity="0.65"/>
    </filter>
    <filter id="docShadow" x="-18%" y="-12%" width="136%" height="138%">
      <feDropShadow dx="0" dy="16" stdDeviation="16" flood-color="#05070C" flood-opacity="0.60"/>
    </filter>
    <clipPath id="squircleClip">
      <rect x="68" y="68" width="888" height="888" rx="204" ry="204"/>
    </clipPath>
    <clipPath id="hexClip">
      <polygon points="512,172 806,342 806,682 512,852 218,682 218,342"/>
    </clipPath>
  </defs>

  <!-- Base Windows 11 Squircle -->
  <g clip-path="url(#squircleClip)">
    <rect x="68" y="68" width="888" height="888" fill="url(#tileBg)"/>
    <rect x="68" y="68" width="888" height="888" fill="url(#keyGlow)"/>
    <g stroke="#CBD5E1" stroke-opacity="0.045" stroke-width="1.5" fill="none">
      <line x1="256" y1="68" x2="256" y2="956"/>
      <line x1="512" y1="68" x2="512" y2="956"/>
      <line x1="768" y1="68" x2="768" y2="956"/>
      <line x1="68" y1="256" x2="956" y2="256"/>
      <line x1="68" y1="512" x2="956" y2="512"/>
      <line x1="68" y1="768" x2="956" y2="768"/>
      <circle cx="512" cy="512" r="342"/>
    </g>
  </g>
  <rect x="69.5" y="69.5" width="885" height="885" rx="203" ry="203" fill="none" stroke="url(#tileRim)" stroke-width="3"/>

  <!-- Faceted Hexagonal Graphite Prism -->
  <g filter="url(#hexShadow)">
    <g clip-path="url(#hexClip)">
      <polygon points="512,512 218,682 218,342 512,172" fill="url(#facetTL)"/>
      <polygon points="512,512 512,172 806,342 806,682" fill="url(#facetTR)"/>
      <polygon points="512,512 806,682 512,852 218,682" fill="url(#facetBot)"/>
      <polygon points="512,222 763,367 763,657 512,802 261,657 261,367" fill="url(#innerHex)" stroke="#CBD5E1" stroke-opacity="0.25" stroke-width="2"/>
      <line x1="512" y1="512" x2="512" y2="172" stroke="#E2E8F0" stroke-opacity="0.45" stroke-width="2"/>
      <line x1="512" y1="512" x2="806" y2="682" stroke="#E2E8F0" stroke-opacity="0.22" stroke-width="2"/>
      <line x1="512" y1="512" x2="218" y2="682" stroke="#E2E8F0" stroke-opacity="0.30" stroke-width="2"/>
    </g>
    <polygon points="512,172 806,342 806,682 512,852 218,682 218,342" fill="none" stroke="url(#hexRim)" stroke-width="3"/>
  </g>

  <!-- Crisp Modernist A4 Document Sheet -->
  <g filter="url(#docShadow)">
    <path d="M 381,304 H 581 L 665,388 V 698 A 22,22 0 0 1 643,720 H 381 A 22,22 0 0 1 359,698 V 326 A 22,22 0 0 1 381,304 Z" fill="url(#paperBg)"/>
    <path d="M 581,304 L 665,388 H 589 A 8,8 0 0 1 581,380 Z" fill="url(#paperFlap)"/>
  </g>

  <!-- Swiss Editorial Meta Header -->
  <rect x="401" y="352" width="42" height="12" rx="6" fill="#1C212C"/>
  <rect x="455" y="352" width="106" height="12" rx="6" fill="#B4C0D0" fill-opacity="0.7"/>

  <!-- Bauhaus 4-Facet Sculpted Graphite "M" -->
  <rect x="401" y="418" width="45" height="192" rx="7" fill="url(#nibLeft)"/>
  <rect x="578" y="418" width="45" height="192" rx="7" fill="url(#nibLeft)"/>
  <polygon points="491,548 578,418 623,418 533,548" fill="url(#nibRight)"/>
  <polygon points="401,418 446,418 533,548 491,548" fill="url(#facetTL)"/>
  <line x1="446" y1="422" x2="531" y2="545" stroke="#E2E8F0" stroke-opacity="0.45" stroke-width="1.6"/>

  <!-- Bottom Editorial Baseline & Bauhaus Vermilion-Orange Markdown Chevron -->
  <rect x="401" y="657" width="152" height="13" rx="6.5" fill="#B4C0D0" fill-opacity="0.75"/>
  <polygon points="573,648 623,648 598,680" fill="url(#amberNode)"/>
</svg>
"""
    svg_path.write_text(svg.strip() + "\n", encoding="utf-8")


def build_preview_sheet(icon_1024: Image.Image, out_path: Path):
    """Create a multi-scale presentation board (Dark & Light taskbar / desktop test)."""
    W, H = 1400, 760
    board = Image.new("RGBA", (W, H), (14, 16, 21, 255))
    bd = ImageDraw.Draw(board)

    # Left card: Dark studio hero showcase (512px)
    bd.rounded_rectangle([40, 40, 660, 720], radius=28, fill=(22, 26, 34, 255), outline=(51, 65, 85, 140), width=2)
    hero = downsample_premultiplied(icon_1024, 480)
    board.alpha_composite(hero, (110, 120))

    # Right top card: Windows 11 Dark Taskbar / Explorer sizes (128, 64, 48, 32, 24, 16)
    bd.rounded_rectangle([700, 40, 1360, 365], radius=24, fill=(24, 27, 34, 255), outline=(51, 65, 85, 140), width=2)
    # Right bottom card: Windows 11 Light Theme / Paper backdrop sizes (128, 64, 48, 32, 24, 16)
    bd.rounded_rectangle([700, 395, 1360, 720], radius=24, fill=(241, 245, 249, 255), outline=(203, 213, 225, 255), width=2)

    sizes = [128, 64, 48, 32, 24, 16]
    for card_y in (40, 395):
        cur_x = 755
        center_y = card_y + 162
        for sz in sizes:
            scaled = downsample_premultiplied(icon_1024, sz)
            board.alpha_composite(scaled, (cur_x, center_y - sz // 2))
            cur_x += sz + 44

    board.convert("RGB").save(out_path, format="PNG", optimize=True)


def main():
    print("[Graphite Icon Studio] Rendering 2048x2048 master RGBA canvas...")
    master = render_master_icon(2048)

    png_sizes = {
        1024: ICONS_DIR / "graphite-1024.png",
        512: ICONS_DIR / "graphite-512.png",
        256: ICONS_DIR / "graphite-256.png",
        128: ICONS_DIR / "graphite-128.png",
        64: ICONS_DIR / "graphite-64.png",
        48: ICONS_DIR / "graphite-48.png",
        32: ICONS_DIR / "graphite-32.png",
        24: ICONS_DIR / "graphite-24.png",
        16: ICONS_DIR / "graphite-16.png",
    }

    rendered = {}
    for sz, path in png_sizes.items():
        img = downsample_premultiplied(master, sz)
        img.save(path, format="PNG", optimize=True)
        rendered[sz] = img
        print(f"  -> Saved {path.name} ({sz}x{sz})")

    # Build true multi-resolution Windows 11 .ico (256 down to 16)
    ico_path = ICONS_DIR / "graphite.ico"
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    rendered[256].save(
        ico_path,
        format="ICO",
        sizes=[(s, s) for s in ico_sizes],
        append_images=[rendered[s] for s in ico_sizes if s != 256],
    )
    print(f"  -> Saved multi-resolution Windows 11 ICO: {ico_path.name} ({ico_sizes})")

    svg_path = ICONS_DIR / "graphite.svg"
    write_matching_svg(svg_path)
    print(f"  -> Saved vector SVG: {svg_path.name}")

    preview_path = ICONS_DIR / "graphite-preview-sheet.png"
    build_preview_sheet(rendered[1024], preview_path)
    print(f"  -> Saved multi-scale preview board: {preview_path.name}")


if __name__ == "__main__":
    main()
