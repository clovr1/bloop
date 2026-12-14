//! Draws the settings window to PNG files (to look at the design without Windows).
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
    // the Ask screen group of the General page
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    let _ = p.press(Id::AskEnabled);
    let _ = p.center_of(Id::AskKey);
    run(&mut p, 2.0);
    p.render().save_png(format!("{out}/ask_group.png")).unwrap();
    for (name, st) in [("notset", island::panel::KeyStatus::NotSet), ("active", island::panel::KeyStatus::Active), ("refused", island::panel::KeyStatus::Rejected)] {
        let mut p = Panel::new(1.0, Settings::default(), true, (980, 1100));
        let _ = p.press(Id::AskEnabled);
        p.set_ask_keys(st, st);
        let _ = p.center_of(Id::AskKey);
        run(&mut p, 2.0);
        p.render().save_png(format!("{out}/ask_key_{name}.png")).unwrap();
        if name == "active" {
            let _ = p.press(Id::AskHotkey);
            let _ = p.center_of(Id::AskEnabled);
            run(&mut p, 2.0);
            p.render().save_png(format!("{out}/ask_tab_options.png")).unwrap();
            let _ = p.press(Id::AskHotkey);
            let _ = p.center_of(Id::AskSpeed(0));
            run(&mut p, 2.0);
            p.render().save_png(format!("{out}/ask_tab_model.png")).unwrap();
        }
    }
    // an unsaved change, the island open, a notification
    let mut p = Panel::new(1.0, Settings::default(), true, size);
    p.set_page(1);
    run(&mut p, 1.0);
    let _ = p.press(Id::Pill);
    run(&mut p, 1.0);
    p.mouse_move(490.0, 90.0);
    run(&mut p, 1.2);
    p.render().save_png(format!("{out}/unsaved_open.png")).unwrap();
}
