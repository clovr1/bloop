//! Moving gradients for the island's body ("live wallpaper"): three soft blobs of colour drift over a base colour, slowly. The picture is tiny
//! (it is stretched over the island, and a gradient does not need more), so drawing it costs next to nothing. Portable: no Windows in here.

use tiny_skia::{Color, GradientStop, Paint, Pixmap, Point, RadialGradient, Rect, SpreadMode, Transform};

pub const TEX_W: u32 = 64;
pub const TEX_H: u32 = 32;

/// The mean of the three colours: what flat things drawn on the island (its hover patches ...) are made from.
pub fn mean(pal: &[[f32; 3]; 3]) -> [f32; 3] {
    [0, 1, 2].map(|c| (pal[0][c] + pal[1][c] + pal[2][c]) / 3.0)
}

/// How different the three colours are (0 for a flat colour).
pub fn spread(pal: &[[f32; 3]; 3]) -> f32 {
    let m = mean(pal);
    pal.iter().map(|p| (0..3).map(|c| (p[c] - m[c]).abs()).sum::<f32>()).fold(0.0, f32::max)
}

/// The cover itself, blurred and drifting, over what `render` drew (the "Cover" look): two copies of the picture turn slowly against each
/// other at different sizes, so the colours of the cover flow into each other like the background of a music app. `small` is the cover
/// already shrunk to a few pixels (the blur), `a` fades it in (0..1) and `t` is the time in seconds.
pub fn render_cover(pm: &mut Pixmap, small: &Pixmap, a: f32, t: f32, light: f32) {
    use tiny_skia::{FilterQuality, PixmapPaint};
    if a <= 0.003 {
        return;
    }
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let cs = small.width() as f32;
    // (the picture is stretched over a wide island afterwards, so a "circle" here is an ellipse there: sizes are in texture pixels)
    let layers = [(1.5f32, 0.26f32, 0.31f32, 0.41f32, 0.0f32, 0.95f32), (2.2, -0.2, 0.23, 0.33, 2.4, 0.65)];
    for (side_k, spin, fx, fy, ph, op) in layers {
        let side = h * side_k;
        let (cx, cy) = (w * (0.5 + 0.38 * (t * fx + ph).sin()), h * (0.5 + 0.34 * (t * fy + ph * 1.3).cos()));
        let k = side / cs;
        let ang = (t * spin + ph).to_degrees();
        let ts = Transform::from_translate(cx, cy).pre_rotate(ang).pre_scale(k, k).pre_translate(-cs / 2.0, -cs / 2.0);
        let pp = PixmapPaint { opacity: (op * a).clamp(0.0, 1.0), quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
        pm.draw_pixmap(0, 0, small.as_ref(), &pp, ts, None);
    }
    // Blur it all: the cover is only a few pixels, and its edges would show as blocks once the picture is stretched over the island.
    let (iw, ih) = (pm.width() as usize, pm.height() as usize);
    for _ in 0..2 {
        box_blur(pm.data_mut(), iw, ih, 2);
    }
    // A white cover would make the island a pale grey and a grey one a muddy one, and a bright red one a loud red: the picture is brought to
    // a depth that white words and buttons read well on. Grey and white parts go nearly black (a grey island looks like dirty plastic), the
    // coloured parts keep their colour, a little deeper. The picture is tiny, so this is cheap.
    // (`light`: 1.0 as designed; the setting "Cover brightness" makes the whole picture deeper or lighter)
    let light = light.clamp(0.3, 2.0);
    for px in pm.data_mut().chunks_exact_mut(4) {
        let (r, g, b) = (px[0] as f32 * 0.78 * light, px[1] as f32 * 0.78 * light, px[2] as f32 * 0.78 * light);
        let lum = 0.3 * r + 0.59 * g + 0.11 * b;
        let mx = r.max(g).max(b).max(1.0);
        let sat = ((mx - r.min(g).min(b)) / mx).clamp(0.0, 1.0);
        let cap = (30.0 + 44.0 * (sat * 3.0).min(1.0)) * light;
        let k = if lum > cap { cap / lum } else { 1.0 };
        // (a little more colour, so that the blur does not wash the cover out)
        let l = lum * k;
        for (i, c) in [r, g, b].into_iter().enumerate() {
            px[i] = (l + (c * k - l) * 1.3).clamp(0.0, 255.0) as u8;
        }
    }
}

/// A box blur of the colour channels of an RGBA picture, `r` pixels each way (the edges repeat).
fn box_blur(data: &mut [u8], w: usize, h: usize, r: usize) {
    let n = (2 * r + 1) as u32;
    let mut tmp = data.to_vec();
    // along the rows
    for y in 0..h {
        for c in 0..3 {
            let at = |x: isize| data[(y * w + x.clamp(0, w as isize - 1) as usize) * 4 + c] as u32;
            let mut sum: u32 = (-(r as isize)..=r as isize).map(at).sum();
            for x in 0..w {
                tmp[(y * w + x) * 4 + c] = (sum / n) as u8;
                sum = sum + at(x as isize + r as isize + 1) - at(x as isize - r as isize);
            }
        }
    }
    // down the columns
    for x in 0..w {
        for c in 0..3 {
            let at = |y: isize| tmp[(y.clamp(0, h as isize - 1) as usize * w + x) * 4 + c] as u32;
            let mut sum: u32 = (-(r as isize)..=r as isize).map(at).sum();
            for y in 0..h {
                data[(y * w + x) * 4 + c] = (sum / n) as u8;
                sum = sum + at(y as isize + r as isize + 1) - at(y as isize - r as isize);
            }
        }
    }
}

/// Draw the wallpaper of `pal` at time `t` seconds into `pm`.
pub fn render(pm: &mut Pixmap, pal: &[[f32; 3]; 3], t: f32) {
    let m = mean(pal);
    let c8 = |c: [f32; 3], a: u8| Color::from_rgba8(c[0].round().clamp(0.0, 255.0) as u8, c[1].round().clamp(0.0, 255.0) as u8, c[2].round().clamp(0.0, 255.0) as u8, a);
    pm.fill(c8(m, 255));
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let Some(full) = Rect::from_xywh(0.0, 0.0, w, h) else { return };
    for (i, col) in pal.iter().enumerate() {
        // (each blob wanders on its own slow loop; the speeds are not multiples of each other, so the picture does not repeat soon)
        let ph = i as f32 * 2.1;
        let cx = w * (0.5 + 0.42 * (t * 0.23 + ph).sin());
        let cy = h * (0.5 + 0.40 * (t * 0.31 + ph * 1.7).cos());
        let stops = vec![GradientStop::new(0.0, c8(*col, 255)), GradientStop::new(1.0, c8(*col, 0))];
        if let Some(sh) = RadialGradient::new(Point::from_xy(cx, cy), Point::from_xy(cx, cy), w * 0.62, stops, SpreadMode::Pad, Transform::identity()) {
            let mut paint = Paint::default();
            paint.shader = sh;
            pm.fill_rect(full, &paint, Transform::identity(), None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_palette_is_flat_and_a_colourful_one_moves() {
        let flat = [[10.0, 20.0, 30.0]; 3];
        assert!(spread(&flat) < 0.01);
        let mut pm = Pixmap::new(TEX_W, TEX_H).unwrap();
        render(&mut pm, &flat, 3.0);
        let p0 = pm.pixel(5, 5).unwrap();
        let p1 = pm.pixel(TEX_W - 6, TEX_H - 8).unwrap();
        // (the same colour everywhere, give or take a level of rounding)
        assert!((p0.red() as i32 - p1.red() as i32).abs() <= 1 && (p0.blue() as i32 - p1.blue() as i32).abs() <= 1);
        let pal = [[110.0, 30.0, 20.0], [20.0, 30.0, 110.0], [20.0, 100.0, 40.0]];
        assert!(spread(&pal) > 100.0);
        let (mut a, mut b) = (Pixmap::new(TEX_W, TEX_H).unwrap(), Pixmap::new(TEX_W, TEX_H).unwrap());
        render(&mut a, &pal, 0.0);
        render(&mut b, &pal, 6.0);
        assert_ne!(a.data(), b.data(), "the picture moves with time");
        // the picture is not the same everywhere
        let (x, y) = (a.pixel(2, 2).unwrap(), a.pixel(TEX_W - 3, TEX_H - 3).unwrap());
        assert_ne!((x.red(), x.green(), x.blue()), (y.red(), y.green(), y.blue()));
    }

    /// A picture of the island's look "Cover" must visibly move: within a few seconds a good part of it has another colour.
    fn cover8() -> Pixmap {
        let mut c = Pixmap::new(8, 8).unwrap();
        for y in 0..8usize {
            for x in 0..8usize {
                let o = (y * 8 + x) * 4;
                let d = c.data_mut();
                // a red cover with a dark figure, and a warm patch low on the left
                let (r, g, b) = if (3..5).contains(&x) && (2..7).contains(&y) { (40, 6, 6) } else if x < 3 && y > 4 { (230, 120, 20) } else { (200, 20, 20) };
                d[o] = r;
                d[o + 1] = g;
                d[o + 2] = b;
                d[o + 3] = 255;
            }
        }
        c
    }

    #[test]
    fn the_cover_look_moves_visibly() {
        let pal = [[66.0, 5.0, 5.0], [50.0, 20.0, 5.0], [40.0, 5.0, 20.0]];
        let cover = cover8();
        let draw = |t: f32| {
            let mut pm = Pixmap::new(TEX_W, TEX_H).unwrap();
            render(&mut pm, &pal, t);
            render_cover(&mut pm, &cover, 1.0, t, 1.0);
            pm
        };
        let (a, b) = (draw(10.0), draw(13.0));
        let n = (TEX_W * TEX_H) as f32;
        let diff: f32 = a.data().chunks_exact(4).zip(b.data().chunks_exact(4)).map(|(p, q)| (0..3).map(|c| (p[c] as f32 - q[c] as f32).abs()).sum::<f32>() / 3.0).sum::<f32>() / n;
        // (and the picture is not flat: the colours of the cover are in it)
        let lums: Vec<f32> = a.data().chunks_exact(4).map(|p| p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11).collect();
        let (lo, hi) = lums.iter().fold((f32::MAX, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
        println!("movement in 3 s: {diff:.1} levels, spread of brightness {:.0}..{:.0}", lo, hi);
        assert!(diff > 9.0, "the picture hardly moves: {diff}");
        assert!(hi - lo > 25.0, "the picture is nearly flat: {lo}..{hi}");
    }

    #[test]
    fn the_cover_brightness_makes_it_deeper_or_lighter() {
        let pal = [[66.0, 5.0, 5.0], [50.0, 20.0, 5.0], [40.0, 5.0, 20.0]];
        let cover = cover8();
        let mean = |light: f32| {
            let mut pm = Pixmap::new(TEX_W, TEX_H).unwrap();
            render(&mut pm, &pal, 4.0);
            render_cover(&mut pm, &cover, 1.0, 4.0, light);
            let d = pm.data();
            d.chunks_exact(4).map(|p| p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11).sum::<f32>() / (d.len() / 4) as f32
        };
        let (dark, normal, bright) = (mean(0.5), mean(1.0), mean(1.6));
        println!("mean brightness: {dark:.1} / {normal:.1} / {bright:.1}");
        assert!(dark < normal - 3.0 && normal < bright - 3.0, "{dark} {normal} {bright}");
    }
}
