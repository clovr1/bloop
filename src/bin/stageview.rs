//! The settings window's stage in a few situations (small window, island open, light theme). Run: cargo run --release --bin stageview
use island::panel::{Id, Panel};
use island::settings::Settings;

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    // the smallest window, the notifications page
    let mut p = Panel::new(1.0, Settings::default(), true, (780, 640));
    p.set_page(2);
    run(&mut p, 1.5);
    p.render().save_png(format!("{out}/stage_small.png")).unwrap();
    // the island opened by the mouse (the player over the satellites' column)
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.set_page(4);
    run(&mut p, 1.0);
    p.render();
    p.mouse_move(490.0, 100.0);
    run(&mut p, 1.6);
    p.render().save_png(format!("{out}/stage_open.png")).unwrap();
    // the light theme, the updates page
    let mut s = Settings::default();
    s.theme = 5;
    let mut p = Panel::new(1.0, s, true, (980, 810));
    p.set_page(5);
    run(&mut p, 1.5);
    p.render().save_png(format!("{out}/stage_light.png")).unwrap();
    let _ = Id::Save;
}
