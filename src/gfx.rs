//! Drawing: rounded shapes, icons, album art and text. Everything is drawn on a premultiplied RGBA pixmap.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use tiny_skia::{FillRule, FilterQuality, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};

#[derive(Clone, Copy, PartialEq)]
pub enum Weight {
    Regular,
    Semibold,
    Bold,
}

pub struct Fonts {
    regular: Arc<fontdue::Font>,
    semibold: Arc<fontdue::Font>,
    bold: Arc<fontdue::Font>,
    index: HashMap<(u8, u32, char), usize>,
    store: Vec<(fontdue::Metrics, Vec<u8>)>,
    /// glyphs moved a third or two thirds of a pixel to the right (so the letters keep an even rhythm instead of snapping to whole pixels)
    shifted: HashMap<(usize, u8), Vec<u8>>,
    /// how many bytes of letters are kept (see `GLYPH_CACHE_LIMIT`)
    bytes: usize,
}

/// The pictures of letters are kept so they are not drawn again, one for every size a letter was asked for (a size that moves, like a lit lyric line
/// that grows, asks for a new one every picture). Past this many bytes they are all let go and made again as needed.
const GLYPH_CACHE_LIMIT: usize = 3_000_000;

impl Fonts {
    pub fn new() -> Fonts {
        // (the three Inter fonts are read once for the whole program and shared: every copy of the data is about 4 MB, and the island and the settings
        // window each had their own)
        static INTER: OnceLock<[Arc<fontdue::Font>; 3]> = OnceLock::new();
        let load = |b: &'static [u8]| Arc::new(fontdue::Font::from_bytes(b, fontdue::FontSettings::default()).expect("font"));
        let [regular, semibold, bold] = INTER
            .get_or_init(|| [load(include_bytes!("../assets/Inter-Regular.ttf")), load(include_bytes!("../assets/Inter-Semibold.ttf")), load(include_bytes!("../assets/Inter-Bold.ttf"))])
            .clone();
        Fonts {
            regular,
            semibold,
            bold,
            index: HashMap::new(),
            store: Vec::new(),
            shifted: HashMap::new(),
            bytes: 0,
        }
    }

    /// Like `new`, but with Windows' own interface font (Segoe UI) where it is installed, so the settings look like any Windows app.
    pub fn new_ui() -> Fonts {
        let mut f = Fonts::new();
        let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
        let load = |name: &str| std::fs::read(dir.join(name)).ok().and_then(|b| fontdue::Font::from_bytes(b, fontdue::FontSettings::default()).ok()).map(Arc::new);
        if let Some(x) = load("segoeui.ttf") {
            f.regular = x;
        }
        if let Some(x) = load("seguisb.ttf") {
            f.semibold = x;
        }
        if let Some(x) = load("segoeuib.ttf") {
            f.bold = x;
        }
        f
    }

    fn glyph(&mut self, w: Weight, px: f32, c: char) -> usize {
        let wk = match w {
            Weight::Regular => 0u8,
            Weight::Semibold => 1,
            Weight::Bold => 2,
        };
        let key = (wk, (px * 10.0) as u32, c);
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        // (nobody holds a letter's number across calls, so everything can go at once)
        if self.bytes > GLYPH_CACHE_LIMIT {
            self.index.clear();
            self.store.clear();
            self.shifted.clear();
            self.bytes = 0;
        }
        let font = match w {
            Weight::Regular => &self.regular,
            Weight::Semibold => &self.semibold,
            Weight::Bold => &self.bold,
        };
        let g = if font.lookup_glyph_index(c) == 0 && !c.is_whitespace() {
            // Inter has no music notes (and no CJK / emoji): draw the notes ourselves, leave other missing characters blank instead of a box
            match note_glyph(c, px) {
                Some(g) => g,
                None => {
                    let (mut m, _) = font.rasterize(' ', px);
                    m.advance_width = px * 0.5;
                    (m, Vec::new())
                }
            }
        } else {
            font.rasterize(c, px)
        };
        self.bytes += g.1.len() + 40;
        self.store.push(g);
        self.index.insert(key, self.store.len() - 1);
        self.store.len() - 1
    }

    /// How many bytes of letters are kept now (for tests).
    pub fn cache_bytes(&self) -> usize {
        self.bytes
    }

    pub fn measure(&mut self, w: Weight, text: &str, px: f32) -> f32 {
        text.chars().map(|c| { let i = self.glyph(w, px, c); self.store[i].0.advance_width }).sum()
    }

    /// Shortens `text` with an ellipsis so it is at most `max` pixels wide.
    pub fn fit(&mut self, w: Weight, text: &str, px: f32, max: f32) -> String {
        if self.measure(w, text, px) <= max {
            return text.to_string();
        }
        let mut s: Vec<char> = text.chars().collect();
        while !s.is_empty() {
            s.pop();
            while s.last() == Some(&' ') {
                s.pop();
            }
            let cand: String = s.iter().collect::<String>() + "…";
            if self.measure(w, &cand, px) <= max {
                return cand;
            }
        }
        "…".to_string()
    }

    /// Draws `text` with its left end at `x` on the given baseline.
    pub fn draw(&mut self, pm: &mut Pixmap, w: Weight, text: &str, x: f32, baseline: f32, px: f32, rgb: [u8; 3], alpha: f32) {
        self.draw_faded(pm, w, text, x, baseline, px, rgb, alpha, None);
    }

    /// Like `draw`, but inside a window `(top, bottom, fade)` (pixels): the text fades out towards the top and bottom edge and is cut off
    /// beyond them (the same soft mask the lyrics had in the Electron version).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_faded(&mut self, pm: &mut Pixmap, w: Weight, text: &str, x: f32, baseline: f32, px: f32, rgb: [u8; 3], alpha: f32, window: Option<(f32, f32, f32)>) {
        self.draw_inner(pm, w, text, x, baseline, px, rgb, alpha, window, None)
    }

    fn draw_inner(&mut self, pm: &mut Pixmap, w: Weight, text: &str, x: f32, baseline: f32, px: f32, rgb: [u8; 3], alpha: f32, window: Option<(f32, f32, f32)>, sweep: Option<(f32, f32, f32)>) {
        if alpha <= 0.003 {
            return;
        }
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let mut cx = x;
        // light text on a dark ground looks thinner than it is: its coverage is raised a little (the way browsers do it)
        let light = rgb[0] as u32 + rgb[1] as u32 + rgb[2] as u32 > 384;
        let boost = boost_table();
        for c in text.chars() {
            let gi = self.glyph(w, px, c);
            let m = self.store[gi].0;
            // where the glyph's left edge falls: a whole pixel plus a fraction, rounded to a third
            let fx = cx + m.xmin as f32;
            let mut ix = fx.floor() as i32;
            let mut q = ((fx - fx.floor()) * 3.0).round() as u8;
            if q >= 3 {
                q = 0;
                ix += 1;
            }
            let (bmp, bw): (&Vec<u8>, usize) = if q == 0 || m.width == 0 {
                (&self.store[gi].1, m.width)
            } else {
                let src = &self.store[gi].1;
                let f = q as f32 / 3.0;
                let v = self.shifted.entry((gi, q)).or_insert_with(|| {
                    let w1 = m.width + 1;
                    let mut out = vec![0u8; w1 * m.height];
                    self.bytes += w1 * m.height;
                    for row in 0..m.height {
                        for col in 0..w1 {
                            let cur = if col < m.width { src[row * m.width + col] as f32 } else { 0.0 };
                            let prev = if col > 0 { src[row * m.width + col - 1] as f32 } else { 0.0 };
                            out[row * w1 + col] = (cur * (1.0 - f) + prev * f).round() as u8;
                        }
                    }
                    out
                });
                (&*v, m.width + 1)
            };
            let gx = ix;
            let gy = (baseline - m.ymin as f32 - m.height as f32).round() as i32;
            let data = pm.data_mut();
            for row in 0..m.height as i32 {
                let y = gy + row;
                if y < 0 || y >= ph {
                    continue;
                }
                let row_a = match window {
                    None => 1.0,
                    Some((top, bottom, fade)) => {
                        let yf = y as f32;
                        if yf < top || yf > bottom {
                            continue;
                        }
                        let t = ((yf - top) / fade).clamp(0.0, 1.0).min(((bottom - yf) / fade).clamp(0.0, 1.0));
                        t * t * (3.0 - 2.0 * t)
                    }
                };
                for col in 0..bw as i32 {
                    let xx = gx + col;
                    if xx < 0 || xx >= pw {
                        continue;
                    }
                    let mut cov = bmp[(row as usize) * bw + col as usize];
                    if cov == 0 {
                        continue;
                    }
                    if light {
                        cov = boost[cov as usize];
                    }
                    let sw = match sweep {
                        None => 1.0,
                        Some((edge, soft, rest)) => {
                            let k = ((edge + soft * 0.5 - xx as f32) / soft).clamp(0.0, 1.0);
                            rest + (1.0 - rest) * k * k * (3.0 - 2.0 * k)
                        }
                    };
                    let a = cov as f32 / 255.0 * alpha * row_a * sw;
                    let i = ((y * pw + xx) * 4) as usize;
                    for k in 0..3 {
                        data[i + k] = (rgb[k] as f32 * a + data[i + k] as f32 * (1.0 - a)).round().min(255.0) as u8;
                    }
                    data[i + 3] = (255.0 * a + data[i + 3] as f32 * (1.0 - a)).round().min(255.0) as u8;
                }
            }
            cx += m.advance_width;
        }
    }
}

/// Rounded rectangle with a separate radius for each corner: top-left, top-right, bottom-right, bottom-left.
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> Option<Path> {
    let lim = (w.min(h) / 2.0).max(0.0);
    let r = [r[0].min(lim), r[1].min(lim), r[2].min(lim), r[3].min(lim)];
    const K: f32 = 0.552_284_75;
    let mut p = PathBuilder::new();
    p.move_to(x + r[0], y);
    p.line_to(x + w - r[1], y);
    p.cubic_to(x + w - r[1] + r[1] * K, y, x + w, y + r[1] - r[1] * K, x + w, y + r[1]);
    p.line_to(x + w, y + h - r[2]);
    p.cubic_to(x + w, y + h - r[2] + r[2] * K, x + w - r[2] + r[2] * K, y + h, x + w - r[2], y + h);
    p.line_to(x + r[3], y + h);
    p.cubic_to(x + r[3] - r[3] * K, y + h, x, y + h - r[3] + r[3] * K, x, y + h - r[3]);
    p.line_to(x, y + r[0]);
    p.cubic_to(x, y + r[0] - r[0] * K, x + r[0] - r[0] * K, y, x + r[0], y);
    p.close();
    p.finish()
}

fn paint(rgb: [u8; 3], alpha: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(rgb[0], rgb[1], rgb[2], (alpha.clamp(0.0, 1.0) * 255.0).round() as u8);
    p.anti_alias = true;
    p
}

pub fn fill_rrect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: [f32; 4], rgb: [u8; 3], alpha: f32) {
    if alpha <= 0.003 || w <= 0.0 || h <= 0.0 {
        return;
    }
    if let Some(path) = rrect(x, y, w, h, r) {
        pm.fill_path(&path, &paint(rgb, alpha), FillRule::Winding, Transform::identity(), None);
    }
}

/// A sheet of paper: rounded corners, and the top right corner folded over. Returns nothing; the fold itself is `fill_fold`.
pub fn fill_page(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, fold: f32, rgb: [u8; 3], alpha: f32) {
    if alpha <= 0.003 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - fold, y);
    p.line_to(x + w, y + fold);
    p.line_to(x + w, y + h - r);
    p.quad_to(x + w, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.quad_to(x, y + h, x, y + h - r);
    p.line_to(x, y + r);
    p.quad_to(x, y, x + r, y);
    p.close();
    if let Some(path) = p.finish() {
        pm.fill_path(&path, &paint(rgb, alpha), FillRule::Winding, Transform::identity(), None);
    }
}

/// The folded corner of a sheet (a small triangle).
pub fn fill_fold(pm: &mut Pixmap, x: f32, y: f32, w: f32, fold: f32, rgb: [u8; 3], alpha: f32) {
    let mut p = PathBuilder::new();
    p.move_to(x + w - fold, y);
    p.line_to(x + w, y + fold);
    p.line_to(x + w - fold, y + fold);
    p.close();
    if let Some(path) = p.finish() {
        pm.fill_path(&path, &paint(rgb, alpha), FillRule::Winding, Transform::identity(), None);
    }
}

/// A soft round glow: `rgb` at the centre fading to nothing at radius `r`.
pub fn glow(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, rgb: [u8; 3], alpha: f32) {
    if alpha <= 0.01 || r <= 1.0 {
        return;
    }
    let c = |a: f32| tiny_skia::Color::from_rgba8(rgb[0], rgb[1], rgb[2], (a.clamp(0.0, 1.0) * 255.0) as u8);
    let stops = vec![tiny_skia::GradientStop::new(0.0, c(alpha)), tiny_skia::GradientStop::new(1.0, c(0.0))];
    let Some(sh) = tiny_skia::RadialGradient::new(tiny_skia::Point::from_xy(cx, cy), tiny_skia::Point::from_xy(cx, cy), r, stops, tiny_skia::SpreadMode::Pad, Transform::identity()) else { return };
    let mut p = Paint::default();
    p.shader = sh;
    if let Some(rect) = Rect::from_xywh(cx - r, cy - r, r * 2.0, r * 2.0) {
        pm.fill_rect(rect, &p, Transform::identity(), None);
    }
}

/// A rounded rectangle filled with a picture stretched over the rectangle (the island's moving gradient).
///
/// Done by hand: the smooth, opaque picture is stretched bilinearly and laid over the canvas through the shape's coverage. tiny-skia's own
/// bilinear pattern runs its slow float pipeline on every pixel, which was most of the cost of a frame.
#[allow(clippy::too_many_arguments)]
pub fn fill_rrect_tex(pm: &mut Pixmap, tex: &Pixmap, x: f32, y: f32, w: f32, h: f32, r: [f32; 4], alpha: f32) {
    if alpha <= 0.003 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let Some(path) = rrect(x, y, w, h, r) else { return };
    let (cw, ch) = (pm.width() as usize, pm.height() as usize);
    let (x0, y0) = (x.floor().max(0.0) as usize, y.floor().max(0.0) as usize);
    let (x1, y1) = (((x + w).ceil().max(0.0) as usize).min(cw), ((y + h).ceil().max(0.0) as usize).min(ch));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let Some(mut mask) = Mask::new(pm.width(), pm.height()) else { return };
    mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    let cov = mask.data();
    let (tw, th) = (tex.width() as usize, tex.height() as usize);
    let src = tex.data();
    let alpha = (alpha.clamp(0.0, 1.0) * 256.0) as u32;
    // the columns are the same on every row: where each one reads from, and how much of the next one
    let cols: Vec<(usize, usize, u32)> = (x0..x1)
        .map(|px| {
            let u = ((px as f32 + 0.5 - x) / w * tw as f32 - 0.5).clamp(0.0, tw as f32 - 1.0);
            let a = u.floor() as usize;
            (a * 4, (a + 1).min(tw - 1) * 4, ((u - a as f32) * 256.0) as u32)
        })
        .collect();
    let dst = pm.data_mut();
    for py in y0..y1 {
        let v = ((py as f32 + 0.5 - y) / h * th as f32 - 0.5).clamp(0.0, th as f32 - 1.0);
        let r0 = v.floor() as usize;
        let r1 = (r0 + 1).min(th - 1);
        let fy = ((v - r0 as f32) * 256.0) as u32;
        let (row0, row1) = (&src[r0 * tw * 4..(r0 + 1) * tw * 4], &src[r1 * tw * 4..(r1 + 1) * tw * 4]);
        for (i, &(a, b, fx)) in cols.iter().enumerate() {
            let px = x0 + i;
            let c = (cov[py * cw + px] as u32 * alpha) >> 8; // 0..=255
            if c == 0 {
                continue;
            }
            let o = (py * cw + px) * 4;
            for k in 0..3 {
                let top = row0[a + k] as u32 * (256 - fx) + row0[b + k] as u32 * fx;
                let bot = row1[a + k] as u32 * (256 - fx) + row1[b + k] as u32 * fx;
                let s = (top * (256 - fy) + bot * fy) >> 16;
                dst[o + k] = ((s * c + dst[o + k] as u32 * (255 - c) + 127) / 255) as u8;
            }
            dst[o + 3] = (c + (dst[o + 3] as u32 * (255 - c) + 127) / 255).min(255) as u8;
        }
    }
}

/// A paint that shows `tex` stretched over the rectangle x, y, w, h.
pub fn tex_paint<'a>(tex: &'a Pixmap, x: f32, y: f32, w: f32, h: f32, alpha: f32) -> Paint<'a> {
    let mut p = Paint::default();
    let t = Transform::from_row(w / tex.width() as f32, 0.0, 0.0, h / tex.height() as f32, x, y);
    p.shader = tiny_skia::Pattern::new(tex.as_ref(), tiny_skia::SpreadMode::Pad, FilterQuality::Bilinear, alpha.clamp(0.0, 1.0), t);
    p.anti_alias = true;
    p
}

/// Album art clipped to a rounded square. `art` is square; it is scaled to `size`.
pub fn draw_art(pm: &mut Pixmap, art: &Pixmap, x: f32, y: f32, size: f32, radius: f32, alpha: f32) {
    if alpha <= 0.003 || size <= 1.0 {
        return;
    }
    let Some(path) = rrect(x, y, size, size, [radius; 4]) else { return };
    let Some(mut mask) = Mask::new(pm.width(), pm.height()) else { return };
    mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    let s = size / art.width() as f32;
    let pp = PixmapPaint { opacity: alpha.clamp(0.0, 1.0), blend_mode: tiny_skia::BlendMode::SourceOver, quality: FilterQuality::Bilinear };
    pm.draw_pixmap(0, 0, art.as_ref(), &pp, Transform::from_row(s, 0.0, 0.0, s, x, y), Some(&mask));
}

// ----- icons (all centred on cx, cy; `s` is the icon's nominal size) -----

pub fn icon_play(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, rgb: [u8; 3], a: f32) {
    let mut p = PathBuilder::new();
    let (w, h) = (s * 0.78, s * 0.9);
    let x0 = cx - w * 0.38;
    p.move_to(x0, cy - h / 2.0);
    p.line_to(x0 + w, cy);
    p.line_to(x0, cy + h / 2.0);
    p.close();
    if let Some(path) = p.finish() {
        let pa = paint(rgb, a);
        pm.fill_path(&path, &pa, FillRule::Winding, Transform::identity(), None);
        let st = Stroke { width: s * 0.16, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        pm.stroke_path(&path, &pa, &st, Transform::identity(), None);
    }
}

pub fn icon_pause(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, rgb: [u8; 3], a: f32) {
    let (bw, bh, gap) = (s * 0.26, s * 0.86, s * 0.2);
    fill_rrect(pm, cx - gap / 2.0 - bw, cy - bh / 2.0, bw, bh, [bw * 0.3; 4], rgb, a);
    fill_rrect(pm, cx + gap / 2.0, cy - bh / 2.0, bw, bh, [bw * 0.3; 4], rgb, a);
}

/// `dir` = -1 for "previous" (triangle pointing left), +1 for "next".
pub fn icon_skip(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, dir: f32, rgb: [u8; 3], a: f32) {
    let (w, h) = (s * 0.5, s * 0.74);
    let tri = |off: f32| {
        let mut p = PathBuilder::new();
        let x0 = cx + dir * off;
        p.move_to(x0 - dir * w / 2.0, cy - h / 2.0);
        p.line_to(x0 + dir * w / 2.0, cy);
        p.line_to(x0 - dir * w / 2.0, cy + h / 2.0);
        p.close();
        p.finish()
    };
    let pa = paint(rgb, a);
    let st = Stroke { width: s * 0.14, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
    for off in [-w * 0.42, w * 0.42] {
        if let Some(path) = tri(off) {
            pm.fill_path(&path, &pa, FillRule::Winding, Transform::identity(), None);
            pm.stroke_path(&path, &pa, &st, Transform::identity(), None);
        }
    }
}

/// A speech bubble with two lines of text: the "lyrics" button.
pub fn icon_lyrics(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, rgb: [u8; 3], a: f32) {
    let pa = paint(rgb, a);
    let st = Stroke { width: s * 0.085, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
    let (w, h) = (s * 0.86, s * 0.62);
    let (x, y) = (cx - w / 2.0, cy - h / 2.0 - s * 0.06);
    let mut p = PathBuilder::new();
    let r = s * 0.16;
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.quad_to(x + w, y, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.quad_to(x + w, y + h, x + w - r, y + h);
    p.line_to(x + w * 0.42, y + h);
    p.line_to(x + w * 0.22, y + h + s * 0.2);
    p.line_to(x + w * 0.25, y + h);
    p.line_to(x + r, y + h);
    p.quad_to(x, y + h, x, y + h - r);
    p.line_to(x, y + r);
    p.quad_to(x, y, x + r, y);
    p.close();
    if let Some(path) = p.finish() {
        pm.stroke_path(&path, &pa, &st, Transform::identity(), None);
    }
    let mut l = PathBuilder::new();
    l.move_to(x + w * 0.22, y + h * 0.36);
    l.line_to(x + w * 0.78, y + h * 0.36);
    l.move_to(x + w * 0.22, y + h * 0.66);
    l.line_to(x + w * 0.6, y + h * 0.66);
    if let Some(path) = l.finish() {
        pm.stroke_path(&path, &pa, &st, Transform::identity(), None);
    }
}

/// A chevron pointing down: "back from lyrics".
pub fn icon_chevron_down(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, rgb: [u8; 3], a: f32) {
    let mut p = PathBuilder::new();
    p.move_to(cx - s * 0.3, cy - s * 0.12);
    p.line_to(cx, cy + s * 0.16);
    p.line_to(cx + s * 0.3, cy - s * 0.12);
    if let Some(path) = p.finish() {
        let st = Stroke { width: s * 0.11, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        pm.stroke_path(&path, &paint(rgb, a), &st, Transform::identity(), None);
    }
}

// ---------- the icons of the Electron version: the very same SVG shapes ----------


pub struct Icons {
    pub play: Path,
    pub pause: Path,
    pub fwd: Path,
    pub lyrics_bubble: Path,
    pub lyrics_lines: Path,
    pub speaker: Path,
    pub waves: Path,
}

pub fn icons() -> &'static Icons {
    static I: OnceLock<Icons> = OnceLock::new();
    I.get_or_init(|| {
        let p = |d: &str| crate::svgpath::parse(d).expect("icon path");
        Icons {
            play: p("M8 5.14v13.72a1 1 0 0 0 1.5.86l11-6.86a1 1 0 0 0 0-1.72l-11-6.86A1 1 0 0 0 8 5.14z"),
            pause: p("M7 4h3.5a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zm6.5 0H17a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-3.5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"),
            fwd: p("M2 6.2v11.6a1 1 0 0 0 1.55.83l8-5.8a1 1 0 0 0 0-1.66l-8-5.8A1 1 0 0 0 2 6.2zM12.2 6.2v11.6a1 1 0 0 0 1.55.83l8-5.8a1 1 0 0 0 0-1.66l-8-5.8a1 1 0 0 0-1.55.83z"),
            lyrics_bubble: p("M5.5 4.5h13a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H12l-4.5 3.5V16.5h-2a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z"),
            lyrics_lines: p("M8 9.3h8M8 12.5h5"),
            speaker: p("M3 9.2v5.6h3.8l5.2 4.2V5L6.8 9.2z"),
            waves: p("M15.6 8.6a4.6 4.6 0 0 1 0 6.8M18.3 5.8a8.4 8.4 0 0 1 0 12.4"),
        }
    })
}

/// Fill an icon drawn in a 24x24 box, shown at `size` pixels, centred on (cx, cy). `flip` mirrors it left-right.
pub fn fill_icon(pm: &mut Pixmap, path: &Path, cx: f32, cy: f32, size: f32, flip: bool, rgb: [u8; 3], alpha: f32) {
    if alpha <= 0.003 {
        return;
    }
    let k = size / 24.0;
    let t = if flip {
        Transform::from_row(-k, 0.0, 0.0, k, cx + size / 2.0, cy - size / 2.0)
    } else {
        Transform::from_row(k, 0.0, 0.0, k, cx - size / 2.0, cy - size / 2.0)
    };
    pm.fill_path(path, &paint(rgb, alpha), FillRule::Winding, t, None);
}

/// Stroke an icon (round caps and joins) with a line width given in the 24x24 box.
pub fn stroke_icon(pm: &mut Pixmap, path: &Path, cx: f32, cy: f32, size: f32, width: f32, rgb: [u8; 3], alpha: f32) {
    if alpha <= 0.003 {
        return;
    }
    let k = size / 24.0;
    let t = Transform::from_row(k, 0.0, 0.0, k, cx - size / 2.0, cy - size / 2.0);
    let st = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
    pm.stroke_path(path, &paint(rgb, alpha), &st, t, None);
}

/// hsl(h, s%, l%) -> rgb
pub fn hsl(h: f32, s: f32, l: f32) -> [u8; 3] {
    let (s, l) = (s / 100.0, l / 100.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [((r + m) * 255.0).round() as u8, ((g + m) * 255.0).round() as u8, ((b + m) * 255.0).round() as u8]
}

/// A circle filled with a CSS-style `linear-gradient(145deg, a, b)`.
pub fn fill_gradient_circle(pm: &mut Pixmap, x: f32, y: f32, size: f32, a: [u8; 3], b: [u8; 3], alpha: f32) {
    use tiny_skia::{Color, GradientStop, LinearGradient, Point, SpreadMode};
    if alpha <= 0.003 {
        return;
    }
    let (cx, cy) = (x + size / 2.0, y + size / 2.0);
    let ang = 145.0f32.to_radians();
    let (dx, dy) = (ang.sin(), -ang.cos());
    let half = size * (ang.sin().abs() + ang.cos().abs()) / 2.0;
    let col = |c: [u8; 3]| Color::from_rgba8(c[0], c[1], c[2], (alpha.clamp(0.0, 1.0) * 255.0) as u8);
    let Some(shader) = LinearGradient::new(Point::from_xy(cx - dx * half, cy - dy * half), Point::from_xy(cx + dx * half, cy + dy * half), vec![GradientStop::new(0.0, col(a)), GradientStop::new(1.0, col(b))], SpreadMode::Pad, Transform::identity()) else { return };
    let mut p = Paint::default();
    p.shader = shader;
    p.anti_alias = true;
    if let Some(path) = rrect(x, y, size, size, [size / 2.0; 4]) {
        pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
    }
}

/// A music note (U+266A) or two beamed notes (U+266B) as a glyph of the given size, drawn as a vector shape.
fn note_glyph(c: char, px: f32) -> Option<(fontdue::Metrics, Vec<u8>)> {
    if c != '\u{266A}' && c != '\u{266B}' {
        return None;
    }
    let double = c == '\u{266B}';
    let (w, h) = ((px * if double { 0.95 } else { 0.62 }).ceil().max(2.0), (px * 0.95).ceil().max(2.0));
    let mut pm = Pixmap::new(w as u32, h as u32)?;
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    let head = |pm: &mut Pixmap, paint: &Paint, cx: f32, cy: f32| {
        // a slightly tilted oval
        let (rx, ry) = (px * 0.19, px * 0.135);
        let mut pb = PathBuilder::new();
        pb.push_oval(Rect::from_xywh(-rx, -ry, rx * 2.0, ry * 2.0).unwrap());
        if let Some(p) = pb.finish() {
            let t = Transform::from_rotate(-22.0).post_translate(cx, cy);
            pm.fill_path(&p, paint, FillRule::Winding, t, None);
        }
    };
    let stem = (px * 0.075).max(1.2);
    let rect = |pm: &mut Pixmap, paint: &Paint, x: f32, y: f32, w: f32, h: f32| {
        if let Some(r) = Rect::from_xywh(x, y, w, h) {
            pm.fill_rect(r, paint, Transform::identity(), None);
        }
    };
    let top = px * 0.04;
    let hy = h - px * 0.17;
    if double {
        let (x1, x2) = (px * 0.2, px * 0.72);
        head(&mut pm, &paint, x1, hy);
        head(&mut pm, &paint, x2, hy - px * 0.08);
        rect(&mut pm, &paint, x1 + px * 0.13, top + px * 0.08, stem, hy - top - px * 0.08);
        rect(&mut pm, &paint, x2 + px * 0.13, top, stem, hy - px * 0.08 - top);
        // the beam joining the two stems
        let mut pb = PathBuilder::new();
        pb.move_to(x1 + px * 0.13, top + px * 0.08);
        pb.line_to(x2 + px * 0.13 + stem, top);
        pb.line_to(x2 + px * 0.13 + stem, top + px * 0.15);
        pb.line_to(x1 + px * 0.13, top + px * 0.23);
        pb.close();
        if let Some(p) = pb.finish() {
            pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    } else {
        let x = px * 0.2;
        head(&mut pm, &paint, x, hy);
        let sx = x + px * 0.13;
        rect(&mut pm, &paint, sx, top, stem, hy - top);
        // the flag
        let mut pb = PathBuilder::new();
        pb.move_to(sx, top);
        pb.cubic_to(sx + px * 0.05, top + px * 0.2, sx + px * 0.3, top + px * 0.22, sx + px * 0.28, top + px * 0.5);
        pb.cubic_to(sx + px * 0.2, top + px * 0.33, sx + px * 0.12, top + px * 0.3, sx, top + px * 0.3);
        pb.close();
        if let Some(p) = pb.finish() {
            pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
    let cov: Vec<u8> = pm.data().chunks_exact(4).map(|p| p[3]).collect();
    let mut m = fontdue::Metrics::default();
    m.width = w as usize;
    m.height = h as usize;
    m.xmin = (px * 0.04) as i32;
    m.ymin = (-px * 0.02) as i32;
    m.advance_width = w + px * 0.12;
    Some((m, cov))
}

/// Coverage -> coverage, a little stronger in the middle values (for light text).
fn boost_table() -> &'static [u8; 256] {
    static T: OnceLock<[u8; 256]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0u8; 256];
        for (i, v) in t.iter_mut().enumerate() {
            *v = (255.0 * (i as f32 / 255.0).powf(0.78)).round().min(255.0) as u8;
        }
        t
    })
}
