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
    // the island in one of its looks (the gradients move: a second apart shows it)
    for (n, name) in [(1u8, "aurora"), (2, "sunset"), (5, "cover")] {
        let mut p = Panel::new(1.0, Settings::default(), true, size);
        p.set_page(4);
        run(&mut p, 1.0);
        let _ = p.press(Id::Look(n));
        run(&mut p, 1.5);
        p.render().save_png(format!("{out}/look_{name}_a.png")).unwrap();
        run(&mut p, 3.0);
        p.render().save_png(format!("{out}/look_{name}_b.png")).unwrap();
    }
    // the window opening: a few moments of it
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    let mut t = 0.0;
    for (i, at) in [0.05f32, 0.15, 0.3, 0.6].iter().enumerate() {
        while t < *at {
            p.tick(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        p.render().save_png(format!("{out}/open_{i}.png")).unwrap();
    }
    // changing page: the pill glides and the cards slide in
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    p.set_page(1);
    run(&mut p, 1.2);
    let _ = p.press(Id::Nav(4));
    let mut t = 0.0;
    for (i, at) in [0.06f32, 0.14, 0.24, 0.4].iter().enumerate() {
        while t < *at {
            p.tick(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        p.render().save_png(format!("{out}/switch_{i}.png")).unwrap();
    }
    // saved, asking to quit, and the smallest window with something unsaved
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    p.set_page(1);
    let _ = p.mouse_move(10.0, 10.0);
    p.render();
    let _ = p.press(Id::Lyrics);
    p.render();
    run(&mut p, 0.5);
    p.render();
    let _ = p.mouse_move(10.0, 10.0);
    p.mark_saved();
    run(&mut p, 0.5);
    p.render().save_png(format!("{out}/saved.png")).unwrap();
    p.set_page(0);
    let _ = p.press(Id::Quit);
    run(&mut p, 0.3);
    p.render().save_png(format!("{out}/quit_ask.png")).unwrap();
    let mut p = Panel::new(1.0, Settings::default(), true, (860, 640));
    p.set_page(1);
    let _ = p.mouse_move(10.0, 10.0);
    p.render();
    let _ = p.press(Id::Lyrics);
    p.render();
    run(&mut p, 0.8);
    p.render().save_png(format!("{out}/small_unsaved.png")).unwrap();
    // the tour
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    p.start_tour();
    for step in 0..4 {
        run(&mut p, 0.6);
        p.render().save_png(format!("{out}/tour_{step}.png")).unwrap();
        let _ = p.press(Id::TourNext);
    }
}
