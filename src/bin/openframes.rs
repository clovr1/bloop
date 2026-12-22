//! The player opening, a few moments of it side by side: `cargo run --release --bin openframes <folder> [look]`
use island::settings::Settings;
use island::ui::{ArtData, MediaInfo, Ui};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let look: u8 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut ui = Ui::new(1.0);
    let mut s = Settings::default();
    s.theme = look;
    ui.set_settings(&s);
    // a warm square as the cover
    let (w, h) = (64u32, 64u32);
    let mut rgba = vec![255u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            rgba[i] = (200 - y * 2) as u8;
            rgba[i + 1] = (90 + x) as u8;
            rgba[i + 2] = (60 + y) as u8;
        }
    }
    ui.set_art(Some(ArtData { w, h, rgba }));
    ui.set_media(MediaInfo { active: true, title: "Neon Moon".into(), artist: "Cigarettes After Sex".into(), playing: true, pos: 103.0, dur: 225.0 });
    ui.set_cursor(None);
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((235.0, 20.0)));
    let marks = [0.08f32, 0.16, 0.25, 0.35, 0.5, 0.8];
    let mut sheet = Pixmap::new(430 * 3, 250 * 2).unwrap();
    sheet.fill(Color::from_rgba8(60, 70, 90, 255));
    let mut t = 0.0;
    for (i, m) in marks.iter().enumerate() {
        while t < *m {
            ui.tick(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let img = ui.render().clone();
        sheet.draw_pixmap((i as i32 % 3) * 430, (i as i32 / 3) * 250, img.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/openframes.png")).unwrap();
    // a new song while it is open, then pause
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_media(MediaInfo { active: true, title: "Ho Hey".into(), artist: "The Lumineers".into(), playing: true, pos: 2.0, dur: 160.0 });
    let mut sheet = Pixmap::new(430 * 3, 250 * 2).unwrap();
    sheet.fill(Color::from_rgba8(60, 70, 90, 255));
    let mut t = 0.0;
    for (i, m) in [0.05f32, 0.12, 0.2, 0.3, 0.45, 0.7].iter().enumerate() {
        while t < *m {
            ui.tick(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let img = ui.render().clone();
        sheet.draw_pixmap((i as i32 % 3) * 430, (i as i32 / 3) * 250, img.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/songchange.png")).unwrap();
}
