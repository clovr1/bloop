//! Little round-button pictures for the settings: one simple drawing for each switch. Drawn from a few shapes (circles, lines, boxes, corners),
//! in one colour on a round background (the second colour is used to cut holes).
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, StrokeDash, Transform};

pub const COUNT: u8 = 20;

struct G<'a> {
    pm: &'a mut Pixmap,
    cx: f32,
    cy: f32,
    sz: f32,
    fg: [u8; 3],
    bg: [u8; 3],
}

impl G<'_> {
    fn paint(c: [u8; 3]) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color_rgba8(c[0], c[1], c[2], 255);
        p.anti_alias = true;
        p
    }
    fn disc(&mut self, x: f32, y: f32, r: f32, c: [u8; 3]) {
        let mut pb = PathBuilder::new();
        pb.push_circle(self.cx + x * self.sz, self.cy + y * self.sz, (r * self.sz).max(0.1));
        if let Some(p) = pb.finish() {
            self.pm.fill_path(&p, &Self::paint(c), FillRule::Winding, Transform::identity(), None);
        }
    }
    fn ring(&mut self, x: f32, y: f32, r: f32, w: f32, c: [u8; 3]) {
        let mut pb = PathBuilder::new();
        pb.push_circle(self.cx + x * self.sz, self.cy + y * self.sz, (r * self.sz).max(0.1));
        if let Some(p) = pb.finish() {
            let st = Stroke { width: (w * self.sz).max(0.8), ..Default::default() };
            self.pm.stroke_path(&p, &Self::paint(c), &st, Transform::identity(), None);
        }
    }
    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: [u8; 3]) {
        let mut pb = PathBuilder::new();
        pb.move_to(self.cx + x1 * self.sz, self.cy + y1 * self.sz);
        pb.line_to(self.cx + x2 * self.sz, self.cy + y2 * self.sz);
        if let Some(p) = pb.finish() {
            let st = Stroke { width: (w * self.sz).max(0.8), line_cap: tiny_skia::LineCap::Round, ..Default::default() };
            self.pm.stroke_path(&p, &Self::paint(c), &st, Transform::identity(), None);
        }
    }
    fn boxr(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: [u8; 3]) {
        let (x0, y0, w0, h0) = (self.cx + x * self.sz, self.cy + y * self.sz, w * self.sz, h * self.sz);
        let r = (r * self.sz).min(w0 / 2.0).min(h0 / 2.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x0 + r, y0);
        pb.line_to(x0 + w0 - r, y0);
        pb.quad_to(x0 + w0, y0, x0 + w0, y0 + r);
        pb.line_to(x0 + w0, y0 + h0 - r);
        pb.quad_to(x0 + w0, y0 + h0, x0 + w0 - r, y0 + h0);
        pb.line_to(x0 + r, y0 + h0);
        pb.quad_to(x0, y0 + h0, x0, y0 + h0 - r);
        pb.line_to(x0, y0 + r);
        pb.quad_to(x0, y0, x0 + r, y0);
        pb.close();
        if let Some(p) = pb.finish() {
            self.pm.fill_path(&p, &Self::paint(c), FillRule::Winding, Transform::identity(), None);
        }
    }
    fn poly(&mut self, pts: &[(f32, f32)], c: [u8; 3]) {
        let mut pb = PathBuilder::new();
        for (i, (x, y)) in pts.iter().enumerate() {
            let (px, py) = (self.cx + x * self.sz, self.cy + y * self.sz);
            if i == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        pb.close();
        if let Some(p) = pb.finish() {
            self.pm.fill_path(&p, &Self::paint(c), FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// Draw glyph `kind` (0..COUNT) centred at (cx, cy) in physical pixels, `sz` pixels across.
pub fn draw(pm: &mut Pixmap, kind: u8, cx: f32, cy: f32, sz: f32, fg: [u8; 3], bg: [u8; 3]) {
    let mut g = G { pm, cx, cy, sz, fg, bg };
    let (fg, bg) = (g.fg, g.bg);
    let _ = (Rect::from_xywh(0.0, 0.0, 1.0, 1.0), StrokeDash::new(vec![1.0, 1.0], 0.0));
    match kind {
        // power
        0 => {
            g.ring(0.0, 0.04, 0.26, 0.08, fg);
            g.boxr(-0.1, -0.36, 0.2, 0.26, 0.0, bg);
            g.line(0.0, -0.34, 0.0, -0.02, 0.09, fg);
        }
        // the music pill: a capsule with a round cover
        1 => {
            g.boxr(-0.42, -0.17, 0.84, 0.34, 0.17, fg);
            g.disc(-0.25, 0.0, 0.1, bg);
            g.boxr(0.0, -0.04, 0.26, 0.08, 0.04, bg);
        }
        // a window
        2 => {
            g.boxr(-0.34, -0.26, 0.68, 0.52, 0.07, fg);
            g.boxr(-0.28, -0.12, 0.56, 0.32, 0.03, bg);
        }
        // lyrics: lines of text
        3 => {
            g.line(-0.3, -0.2, 0.3, -0.2, 0.07, fg);
            g.line(-0.3, 0.0, 0.18, 0.0, 0.07, fg);
            g.line(-0.3, 0.2, 0.3, 0.2, 0.07, fg);
        }
        // a speaker
        4 => {
            g.boxr(-0.34, -0.1, 0.14, 0.2, 0.02, fg);
            g.poly(&[(-0.22, -0.1), (0.0, -0.28), (0.0, 0.28), (-0.22, 0.1)], fg);
            g.ring(0.02, 0.0, 0.2, 0.06, fg);
            g.boxr(-0.2, -0.3, 0.22, 0.6, 0.0, bg);
            g.boxr(-0.34, -0.1, 0.14, 0.2, 0.02, fg);
            g.poly(&[(-0.22, -0.1), (0.0, -0.28), (0.0, 0.28), (-0.22, 0.1)], fg);
        }
        // equalizer bars
        5 => {
            for (i, h) in [0.3f32, 0.55, 0.42, 0.62].iter().enumerate() {
                g.boxr(-0.33 + i as f32 * 0.18, 0.3 - h, 0.1, *h, 0.04, fg);
            }
        }
        // a bell
        6 => {
            g.disc(0.0, -0.05, 0.2, fg);
            g.poly(&[(-0.2, -0.05), (0.2, -0.05), (0.3, 0.2), (-0.3, 0.2)], fg);
            g.disc(0.0, 0.27, 0.07, fg);
            g.line(0.0, -0.3, 0.0, -0.2, 0.06, fg);
        }
        // a speech bubble
        7 => {
            g.boxr(-0.34, -0.26, 0.68, 0.46, 0.14, fg);
            g.poly(&[(-0.16, 0.16), (-0.02, 0.16), (-0.2, 0.34)], fg);
            g.disc(-0.15, -0.03, 0.045, bg);
            g.disc(0.0, -0.03, 0.045, bg);
            g.disc(0.15, -0.03, 0.045, bg);
        }
        // a shield
        8 => {
            g.poly(&[(-0.27, -0.28), (0.27, -0.28), (0.27, 0.06), (0.0, 0.34), (-0.27, 0.06)], fg);
            g.line(-0.1, 0.02, -0.02, 0.1, 0.07, bg);
            g.line(-0.02, 0.1, 0.12, -0.08, 0.07, bg);
        }
        // signal bars
        9 => {
            for (i, h) in [0.18f32, 0.32, 0.46, 0.6].iter().enumerate() {
                g.boxr(-0.33 + i as f32 * 0.18, 0.3 - h, 0.1, *h, 0.04, fg);
            }
        }
        // headphones
        10 => {
            g.ring(0.0, 0.04, 0.27, 0.08, fg);
            g.boxr(-0.34, 0.04, 0.68, 0.4, 0.0, bg);
            g.boxr(-0.37, 0.02, 0.15, 0.3, 0.06, fg);
            g.boxr(0.22, 0.02, 0.15, 0.3, 0.06, fg);
        }
        // a microphone
        11 => {
            g.boxr(-0.1, -0.34, 0.2, 0.4, 0.1, fg);
            g.ring(0.0, 0.0, 0.22, 0.06, fg);
            g.boxr(-0.3, -0.3, 0.6, 0.3, 0.0, bg);
            g.boxr(-0.1, -0.34, 0.2, 0.4, 0.1, fg);
            g.line(0.0, 0.2, 0.0, 0.34, 0.06, fg);
            g.line(-0.12, 0.34, 0.12, 0.34, 0.06, fg);
        }
        // download
        12 => {
            g.line(0.0, -0.32, 0.0, 0.1, 0.09, fg);
            g.poly(&[(-0.2, 0.0), (0.2, 0.0), (0.0, 0.22)], fg);
            g.line(-0.28, 0.32, 0.28, 0.32, 0.08, fg);
        }
        // a clipboard
        13 => {
            g.boxr(-0.26, -0.28, 0.52, 0.62, 0.07, fg);
            g.boxr(-0.19, -0.18, 0.38, 0.46, 0.03, bg);
            g.boxr(-0.12, -0.35, 0.24, 0.12, 0.04, fg);
            g.line(-0.1, 0.0, 0.1, 0.0, 0.06, fg);
            g.line(-0.1, 0.14, 0.06, 0.14, 0.06, fg);
        }
        // a moon
        14 => {
            g.disc(-0.03, 0.0, 0.3, fg);
            g.disc(0.1, -0.1, 0.25, bg);
        }
        // full screen: four corners
        15 => {
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                g.line(sx * 0.3, sy * 0.3, sx * 0.3, sy * 0.12, 0.07, fg);
                g.line(sx * 0.3, sy * 0.3, sx * 0.12, sy * 0.3, 0.07, fg);
            }
        }
        // a game pad
        16 => {
            g.boxr(-0.4, -0.16, 0.8, 0.34, 0.17, fg);
            g.line(-0.24, 0.01, -0.1, 0.01, 0.06, bg);
            g.line(-0.17, -0.06, -0.17, 0.08, 0.06, bg);
            g.disc(0.14, -0.02, 0.04, bg);
            g.disc(0.26, 0.06, 0.04, bg);
        }
        // a note
        17 => {
            g.disc(-0.12, 0.2, 0.12, fg);
            g.line(0.0, 0.2, 0.0, -0.3, 0.07, fg);
            g.line(0.0, -0.3, 0.22, -0.16, 0.07, fg);
        }
        // a face
        18 => {
            g.ring(0.0, 0.0, 0.3, 0.07, fg);
            g.disc(-0.1, -0.06, 0.045, fg);
            g.disc(0.1, -0.06, 0.045, fg);
            g.line(-0.1, 0.12, 0.1, 0.12, 0.06, fg);
        }
        // refresh
        _ => {
            g.ring(0.0, 0.0, 0.26, 0.08, fg);
            g.poly(&[(0.0, -0.36), (0.36, -0.36), (0.36, 0.0)], bg);
            g.poly(&[(0.12, -0.38), (0.36, -0.38), (0.36, -0.14)], fg);
        }
    }
}
