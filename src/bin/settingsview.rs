//! Draws the settings window to PNG files (to look at the design without Windows): `cargo run --release --bin settingsview -- out_dir`
use island::panel::{Id, Panel, PAGES};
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
    let size = (980, 810);
    for (i, name) in PAGES.iter().enumerate() {
        let mut p = Panel::new(1.0, Settings::default(), true, size);
        p.set_page(i as u8);
        run(&mut p, 2.0);
        p.render().save_png(format!("{out}/page_{i}_{}.png", name.to_lowercase())).unwrap();
    }
    // an unsaved change, and a button pressed
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    p.set_page(1);
    run(&mut p, 1.0);
    let _ = p.press(Id::Lyrics);
    let _ = p.press(Id::DemoNotif);
    run(&mut p, 1.2);
    p.render().save_png(format!("{out}/unsaved.png")).unwrap();
    // the island in a colour of its own: the colour slider dragged to a place, and the cover
    for (frac, name) in [(0.62f32, "blue"), (0.08, "orange"), (0.82, "purple")] {
        let mut p = Panel::new(1.0, Settings::default(), true, size);
        p.set_page(4);
        run(&mut p, 1.0);
        let (x, y) = p.center_of(Id::IslandHue).unwrap();
        let _ = p.mouse_move(x, y);
        let _ = p.mouse_down(x - 200.0 + 400.0 * frac, y);
        let _ = p.mouse_up(x - 200.0 + 400.0 * frac, y);
        run(&mut p, 1.5);
        p.render().save_png(format!("{out}/colour_{name}.png")).unwrap();
    }
    // the tour
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    p.start_tour();
    for step in 0..4 {
        run(&mut p, 0.6);
        p.render().save_png(format!("{out}/tour_{step}.png")).unwrap();
        let _ = p.press(Id::TourNext);
    }
}
