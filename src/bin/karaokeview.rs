//! The karaoke wipe following the words: a line with the times of its words (enhanced LRC) and the same line estimated, at four moments, in the
//! small pill and in the open player. Run: cargo run --release --bin karaokeview <folder>
use island::lyrics::{parse_lrc, Found};
use island::settings::Settings;
use island::ui::{MediaInfo, Ui, TOP, W};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

const SCALE: f32 = 1.5;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let enhanced = "[00:10.00]<00:10.00>Remember <00:10.90>those <00:11.30>walls <00:11.80>I <00:12.00>built?<00:13.50>\n[00:14.00]<00:14.00>Well, <00:14.60>baby, <00:15.20>they're <00:15.60>tumbling <00:16.40>down<00:18.50>\n[00:20.00]<00:20.00>And <00:20.40>they <00:20.80>didn't <00:21.40>even <00:21.90>put <00:22.20>up <00:22.50>a <00:22.70>fight<00:24.50>\n[00:26.00] They didn't even make a sound";
    let plain = "[00:10.00]Remember those walls I built?\n[00:14.00]Well, baby, they're tumbling down\n[00:20.00]And they didn't even put up a fight\n[00:26.00]They didn't even make a sound";
    let times = [20.3f32, 21.0, 22.0, 23.4];
    let tile_w = ((W + 20.0) * SCALE) as u32;
    let (ph, oh) = (90u32, 330u32);
    let mut pills = Pixmap::new(tile_w * 4, ph * 2).unwrap();
    let mut opens = Pixmap::new(tile_w * 4, oh * 2).unwrap();
    pills.fill(Color::from_rgba8(60, 64, 80, 255));
    opens.fill(Color::from_rgba8(60, 64, 80, 255));
    for (row, lrc) in [enhanced, plain].iter().enumerate() {
        for (col, t) in times.iter().enumerate() {
            for hover in [false, true] {
                let mut ui = Ui::new(SCALE);
                let mut s = Settings::default();
                s.lyrics_anim = 1;
                ui.set_settings(&s);
                // (the position runs on the clock of the computer, not the ticks: it is set to the wanted time as it is)
                let settle = if hover { 2.0 } else { 3.2 };
                let media = |pos: f64| MediaInfo { active: true, title: "Halo".into(), artist: "Beyonce".into(), playing: true, pos, dur: 261.0 };
                ui.set_media(media(2.0));
                for _ in 0..60 {
                    ui.tick(1.0 / 60.0);
                }
                ui.set_cursor(Some((W / 2.0 * SCALE, (TOP + 18.0) * SCALE)));
                for _ in 0..40 {
                    ui.tick(1.0 / 60.0);
                }
                ui.toggle_lyrics();
                let req = ui.take_lyrics_request().unwrap();
                ui.set_lyrics(&req.key, Some(Found { synced: true, lines: parse_lrc(lrc) }));
                ui.set_media(media((*t + 0.85) as f64));
                if !hover {
                    ui.set_cursor(None);
                }
                for _ in 0..(settle * 60.0) as u32 {
                    ui.tick(1.0 / 60.0);
                }
                let img = ui.render().clone();
                let (sheet, h) = if hover { (&mut opens, oh) } else { (&mut pills, ph) };
                let mut tile = Pixmap::new(tile_w, h).unwrap();
                tile.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                sheet.draw_pixmap(col as i32 * tile_w as i32, row as i32 * h as i32, tile.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
        }
    }
    pills.save_png(format!("{out}/karaoke_pill.png")).unwrap();
    opens.save_png(format!("{out}/karaoke_open.png")).unwrap();
}
