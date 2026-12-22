//! How long one island picture takes to paint, per look and state. `cargo run --release --bin framecost [only-open-look]`
use island::settings::Settings;
use island::ui::{ArtData, MediaInfo, Ui};
use std::time::Instant;

fn setup(look: u8) -> Ui {
    let mut ui = Ui::new(1.0);
    let mut s = Settings::default();
    s.theme = look;
    ui.set_settings(&s);
    let (w, h) = (64u32, 64u32);
    let rgba: Vec<u8> = (0..w * h * 4).map(|i| if i % 4 == 3 { 255 } else { (i * 7 % 200) as u8 }).collect();
    ui.set_art(Some(ArtData { w, h, rgba }));
    ui.set_media(MediaInfo { active: true, title: "Ho Hey".into(), artist: "The Lumineers".into(), playing: true, pos: 5.0, dur: 160.0 });
    for _ in 0..180 { ui.tick(1.0 / 60.0); }
    ui
}

fn main() {
    if let Some(l) = std::env::args().nth(1).and_then(|v| v.parse::<u8>().ok()) {
        let mut ui = setup(l);
        ui.set_cursor(Some((235.0, 20.0)));
        for _ in 0..90 { ui.tick(1.0 / 60.0); }
        for _ in 0..30 { ui.tick(1.0 / 60.0); let _ = ui.render(); }
        return;
    }
    for look in [0u8, 2] {
        let mut ui = setup(look);
        let time = |name: &str, ui: &mut Ui, n: usize| {
            let t = Instant::now();
            for _ in 0..n { ui.tick(1.0 / 60.0); let _ = ui.render(); }
            println!("look {look} {name:<10} {:.2} ms/frame", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
        };
        time("pill", &mut ui, 120);
        ui.set_cursor(Some((235.0, 20.0)));
        for _ in 0..90 { ui.tick(1.0 / 60.0); }
        time("open", &mut ui, 120);
    }
}
