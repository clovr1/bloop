//! The settings window in each look, side by side. Run: cargo run --release --bin themeview <folder>
use island::panel_ring::{Id, Panel, THEMES};
use island::settings::Settings;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let n = THEMES.len() * 2;
    let mut tiles = Vec::new();
    for t in 0..THEMES.len() {
        let mut s = Settings::default();
        s.theme = t as u8;
        let mut p = Panel::new(1.0, s, true, (980, 700));
        for _ in 0..90 {
            p.tick(1.0 / 60.0);
        }
        p.render();
        tiles.push(p.render().clone());
        p.set_page(3);
        for _ in 0..90 {
            p.tick(1.0 / 60.0);
        }
        p.render();
        tiles.push(p.render().clone());
        let _ = Id::Save;
    }
    let (tw, th) = (tiles[0].width() / 2, tiles[0].height() / 2);
    let mut sheet = tiny_skia::Pixmap::new(tw * 2, th * ((n as u32 + 1) / 2)).unwrap();
    for (i, f) in tiles.iter().enumerate() {
        let mut small = tiny_skia::Pixmap::new(tw, th).unwrap();
        small.draw_pixmap(0, 0, f.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, tiny_skia::Transform::from_scale(0.5, 0.5), None);
        sheet.draw_pixmap(((i as u32 % 2) * tw) as i32, ((i as u32 / 2) * th) as i32, small.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/themes.png")).unwrap();
}
