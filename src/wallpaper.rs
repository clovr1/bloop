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
}
