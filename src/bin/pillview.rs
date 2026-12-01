//! Bloop as a pill: home, a page open (he peeks out), poked. Run: cargo run --release --bin pillview <folder>
use island::panel::Panel;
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
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 7.0);
    p.mouse_move(700.0, 300.0);
    run(&mut p, 0.5);
    p.render().save_png(format!("{out}/pill_home.png")).unwrap();
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.mouse_move(700.0, 300.0);
    run(&mut p, 26.0);
    p.render().save_png(format!("{out}/pill_asleep.png")).unwrap();
    p.mouse_move(705.0, 305.0);
    run(&mut p, 0.2);
    p.render().save_png(format!("{out}/pill_woke.png")).unwrap();
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 2.0);
    p.set_page(1);
    run(&mut p, 4.0);
    p.render().save_png(format!("{out}/pill_open.png")).unwrap();
}
