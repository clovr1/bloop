//! The small notification bubble beside the music pill, from its entrance to its exit. `cargo run --release --bin pillframes <folder> [look]`
use island::settings::Settings;
use island::ui::{ArtData, MediaInfo, NotifData, Ui};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let look: u8 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut ui = Ui::new(1.0);
    let mut s = Settings::default();
    s.theme = look;
    ui.set_settings(&s);
    let (w, h) = (64u32, 64u32);
    let rgba: Vec<u8> = (0..w * h * 4).map(|i| if i % 4 == 3 { 255 } else { (i * 7 % 200) as u8 }).collect();
    ui.set_art(Some(ArtData { w, h, rgba }));
    ui.set_media(MediaInfo { active: true, title: "Neon Moon".into(), artist: "Cigarettes After Sex".into(), playing: true, pos: 103.0, dur: 225.0 });
    for _ in 0..120 { ui.tick(1.0 / 60.0); }
    ui.push_notification(NotifData { app: "Bloop".into(), aumid: "x".into(), title: "Hi".into(), body: "hello".into(), icon: None });
    let mut cells: Vec<Pixmap> = Vec::new();
    let mut t = 0.0f32;
    for m in [0.05f32, 0.3, 0.8, 1.2, 3.0, 6.9, 7.1, 7.25, 7.4, 7.55, 7.8, 8.4] {
        while t < m { ui.tick(1.0 / 60.0); t += 1.0 / 60.0; }
        cells.push(ui.render().clone());
    }
    let mut sheet = Pixmap::new(300 * 6, 70 * 2).unwrap();
    sheet.fill(Color::from_rgba8(60, 70, 90, 255));
    for (i, c) in cells.iter().enumerate() {
        sheet.draw_pixmap((i % 6) as i32 * 300, (i / 6) as i32 * 70, c.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/bubble.png")).unwrap();
}
