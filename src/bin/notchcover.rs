//! The slim notch under a maximized window in the look Cover, enlarged. `cargo run --release --bin notchcover <folder> [look]`
use island::settings::Settings;
use island::ui::{ArtData, Env, MediaInfo, Ui};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let look: u8 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(5);
    let mut ui = Ui::new(1.0);
    let mut s = Settings::default();
    s.theme = look;
    ui.set_settings(&s);
    let (cw, ch) = (96u32, 96u32);
    let mut rgba = vec![255u8; (cw * ch * 4) as usize];
    for y in 0..ch {
        for x in 0..cw {
            let i = ((y * cw + x) * 4) as usize;
            rgba[i] = (214.0 - (x as f32 - 48.0).abs() * 0.5) as u8;
            rgba[i + 1] = (18.0 + y as f32 * 0.2) as u8;
            rgba[i + 2] = 14;
        }
    }
    ui.set_art(Some(ArtData { w: cw, h: ch, rgba }));
    ui.set_env(Env { maximized: true, ..Env::default() });
    ui.set_media(MediaInfo { active: true, title: "Drag Path".into(), artist: "Twenty One Pilots".into(), playing: true, pos: 14.0, dur: 224.0 });
    for _ in 0..240 { ui.tick(1.0 / 60.0); }
    if std::env::args().nth(3).as_deref() == Some("open") {
        ui.set_cursor(Some((235.0, 5.0)));
        for _ in 0..150 { ui.tick(1.0 / 60.0); }
    }
    let img = ui.render().clone();
    let mut sheet = Pixmap::new(img.width(), 260).unwrap();
    sheet.fill(Color::from_rgba8(200, 200, 205, 255));
    sheet.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    sheet.save_png(format!("{out}/notchcover.png")).unwrap();
}
