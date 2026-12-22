//! The open player in a few looks of the island, to see that the buttons, tracks and hover patches follow the colour.
//! Run: cargo run --release --bin islandcolours <folder>
use island::settings::Settings;
use island::ui::{MediaInfo, Ui};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    // (the looks of the island, by number)
    let looks: [u8; 5] = [0, 1, 2, 3, 4];
    let mut sheet = Pixmap::new(470 * 3, 290 * 2).unwrap();
    sheet.fill(Color::from_rgba8(60, 70, 90, 255));
    for (i, look) in looks.iter().enumerate() {
        let mut ui = Ui::new(1.0);
        let mut s = Settings::default();
        s.theme = *look;
        ui.set_settings(&s);
        ui.set_media(MediaInfo { active: true, title: "Carry U".into(), artist: "riserayss, SOULIFY".into(), playing: true, pos: 49.0, dur: 188.0 });
        ui.set_cursor(Some((235.0, 40.0)));
        for _ in 0..90 {
            ui.tick(1.0 / 60.0);
        }
        // the mouse over the lyrics button, to see its hover patch
        ui.set_cursor(Some((433.0, 86.0)));
        for _ in 0..30 {
            ui.tick(1.0 / 60.0);
        }
        let img = ui.render().clone();
        sheet.draw_pixmap((i as i32 % 3) * 470, (i as i32 / 3) * 290, img.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/islandcolours.png")).unwrap();
}
