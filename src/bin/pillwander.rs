//! Bloop with no mouse about: his eyes wander by themselves. Run: cargo run --release --bin pillwander <folder>
use island::panel_ring::Panel;
use island::settings::Settings;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    let mut sheet = Pixmap::new(220 * 6, 120).unwrap();
    for i in 0..6 {
        for _ in 0..(1.7 * 60.0) as u32 {
            p.tick(1.0 / 60.0);
        }
        let pic = p.render().clone();
        let mut tile = Pixmap::new(220, 120).unwrap();
        tile.draw_pixmap(-380, -420, pic.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        sheet.draw_pixmap(i as i32 * 220, 0, tile.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/pill_wander.png")).unwrap();
}
