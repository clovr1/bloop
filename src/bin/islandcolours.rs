//! The open player in a few looks of the island, to see that the buttons, tracks and hover patches follow the colour.
//! Run: cargo run --release --bin islandcolours <folder>
use island::settings::Settings;
use island::ui::{ArtData, MediaInfo, Ui};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    // (the looks of the island, by number)
    let kind = std::env::args().nth(2).unwrap_or_default();
    let light = kind == "light";
    let red = kind == "red";
    let looks: [u8; 5] = [0, 5, 2, 3, 4];
    let mut sheet = Pixmap::new(470 * 3, 290 * 2).unwrap();
    sheet.fill(Color::from_rgba8(60, 70, 90, 255));
    for (i, look) in looks.iter().enumerate() {
        let mut ui = Ui::new(1.0);
        let mut s = Settings::default();
        s.theme = *look;
        ui.set_settings(&s);
        // a cover with a dark blue top, a pale square (a door under water) and a warm lower corner
        let (cw, ch) = (96u32, 96u32);
        let mut rgba = vec![255u8; (cw * ch * 4) as usize];
        for y in 0..ch {
            for x in 0..cw {
                let i = ((y * cw + x) * 4) as usize;
                let (mut r, mut g, mut b) = if light { (236.0, 232.0, 228.0) } else { (10.0 + y as f32 * 0.2, 40.0 + y as f32 * 0.3, 90.0 - y as f32 * 0.3) };
                if red {
                    (r, g, b) = (214.0 - (x as f32 - 48.0).abs() * 0.5, 18.0 + (y as f32) * 0.2, 14.0);
                    if (30..66).contains(&x) && (22..80).contains(&y) {
                        (r, g, b) = (120.0, 14.0, 12.0);
                    }
                }
                if !red && (24..72).contains(&x) && (8..30).contains(&y) {
                    (r, g, b) = (190.0, 190.0, 175.0);
                }
                let warm = (((x as f32 - 20.0).powi(2) + (y as f32 - 95.0).powi(2)).sqrt() / 60.0).min(1.0);
                r = r + (1.0 - warm) * 120.0;
                g = g + (1.0 - warm) * 80.0;
                rgba[i] = r.min(255.0) as u8;
                rgba[i + 1] = g.min(255.0) as u8;
                rgba[i + 2] = b.max(0.0) as u8;
            }
        }
        ui.set_art(Some(ArtData { w: cw, h: ch, rgba }));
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
