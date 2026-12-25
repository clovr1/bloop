//! Looks for frames where the island is a wide thin line (a leftover of a shrinking move). `cargo run --release --bin linescan [look]`
use island::settings::Settings;
use island::ui::{ArtData, Env, MediaInfo, NotifData, Ui};

fn bbox(pm: &tiny_skia::Pixmap) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = (pm.width(), pm.height());
    let d = pm.data();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if d[((y * w + x) * 4 + 3) as usize] > 20 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x1 >= x0 && y1 >= y0 { Some((x0, y0, x1 - x0 + 1, y1 - y0 + 1)) } else { None }
}

fn main() {
    let look: u8 = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(5);
    let mk = || {
        let mut ui = Ui::new(1.0);
        let mut s = Settings::default();
        s.theme = look;
        ui.set_settings(&s);
        let rgba: Vec<u8> = (0..64 * 64 * 4).map(|i| if i % 4 == 3 { 255 } else if i % 4 == 0 { 200 } else { 20 }).collect();
        ui.set_art(Some(ArtData { w: 64, h: 64, rgba }));
        ui.set_media(MediaInfo { active: true, title: "Drag Path".into(), artist: "Twenty One Pilots".into(), playing: true, pos: 14.0, dur: 224.0 });
        for _ in 0..120 { ui.tick(1.0 / 60.0); }
        ui
    };
    let scenarios: Vec<(&str, Box<dyn Fn(&mut Ui) -> Vec<(f32, Box<dyn Fn(&mut Ui)>)>>)> = vec![];
    let _ = scenarios;
    let mut names: Vec<(String, Ui)> = Vec::new();
    // each scenario is a list of (seconds to run, action before it)
    type Step = (f32, fn(&mut Ui));
    let scen: Vec<(&str, Vec<Step>)> = vec![
        ("open then close, floating", vec![(0.0, |u| u.set_cursor(Some((235.0, 20.0)))), (2.0, |u| u.set_cursor(None)), (3.0, |_| {})]),
        ("maximized: notch, open, close", vec![(0.0, |u| u.set_env(Env { maximized: true, ..Env::default() })), (2.0, |u| u.set_cursor(Some((235.0, 5.0)))), (2.0, |u| u.set_cursor(None)), (3.0, |_| {})]),
        ("maximized: pause (hides), play", vec![(0.0, |u| u.set_env(Env { maximized: true, ..Env::default() })), (2.0, |u| u.toggle_playing_locally()), (2.0, |u| u.toggle_playing_locally()), (2.0, |_| {})]),
        ("maximized then open then restore", vec![(0.0, |u| u.set_env(Env { maximized: true, ..Env::default() })), (2.0, |u| u.set_cursor(Some((235.0, 5.0)))), (2.0, |u| u.set_env(Env::default())), (2.0, |u| u.set_cursor(None)), (3.0, |_| {})]),
        ("fullscreen in and out", vec![(0.0, |u| u.set_env(Env { fullscreen: true, ..Env::default() })), (2.0, |u| u.set_env(Env::default())), (2.0, |_| {})]),
        ("peek under maximized", vec![(0.0, |u| u.set_env(Env { maximized: true, peek: true, ..Env::default() })), (2.0, |u| u.set_env(Env { maximized: true, ..Env::default() })), (2.0, |_| {})]),
        ("card under maximized", vec![(0.0, |u| u.set_env(Env { maximized: true, ..Env::default() })), (2.0, |u| u.push_notification(NotifData { app: "Bloop".into(), aumid: String::new(), title: "Hi".into(), body: "there".into(), icon: None })), (6.0, |_| {})]),
    ];
    let _ = &mut names;
    // a lyric line in the notch (a wide, low island)
    {
        let mut ui = mk();
        ui.set_cursor(Some((235.0, 20.0)));
        for _ in 0..120 { ui.tick(1.0 / 60.0); }
        ui.toggle_lyrics();
        if let Some(req) = ui.take_lyrics_request() {
            ui.set_lyrics(&req.key, Some(island::lyrics::Found { synced: true, lines: island::lyrics::parse_lrc("[00:10.00]first line of the song here\n[00:20.00]second line is a bit longer than the first\n[00:30.00]third") }));
        }
        ui.set_cursor(None);
        for _ in 0..180 { ui.tick(1.0 / 60.0); }
        ui.set_env(Env { maximized: true, ..Env::default() });
        for i in 0..240 {
            ui.tick(1.0 / 60.0);
            if i % 20 == 0 {
                let img = ui.render().clone();
                println!("lyrics-notch t={:.2}: {:?} line={:?}", i as f32 / 60.0, bbox(&img), ui.line_for_test());
            }
        }
        let img = ui.render().clone();
        let mut sheet = tiny_skia::Pixmap::new(img.width(), 40).unwrap();
        sheet.fill(tiny_skia::Color::from_rgba8(200, 200, 205, 255));
        sheet.draw_pixmap(0, 0, img.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        sheet.save_png(format!("{}/lyricnotch.png", std::env::args().nth(2).unwrap_or_else(|| ".".into()))).unwrap();
    }
    for (name, steps) in scen {
        let mut ui = mk();
        let mut worst: Option<(f32, (u32, u32, u32, u32))> = None;
        let mut t = 0.0f32;
        for (secs, act) in steps {
            act(&mut ui);
            let end = t + secs.max(1.0 / 60.0);
            while t < end {
                ui.tick(1.0 / 60.0);
                t += 1.0 / 60.0;
                let img = ui.render().clone();
                if let Some(b) = bbox(&img) {
                    // wide and thin: wider than a notch can be, lower than a pill
                    if b.2 > 300 && b.3 < 36 {
                        if worst.map(|(_, w)| b.3 < w.3).unwrap_or(true) {
                            worst = Some((t, b));
                        }
                    }
                }
            }
        }
        match worst {
            Some((t, b)) => println!("LINE   {name}: at {t:.2}s the island is {}x{} at ({}, {})", b.2, b.3, b.0, b.1),
            None => println!("clean  {name}"),
        }
    }
}
