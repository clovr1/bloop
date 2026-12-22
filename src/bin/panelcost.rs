//! How long one picture of the settings window takes, in its busy moments. `cargo run --release --bin panelcost`
use island::panel::{Id, Panel};
use island::settings::Settings;
use std::time::Instant;

fn main() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    let t = |name: &str, p: &mut Panel, n: usize, f: &dyn Fn(&mut Panel, usize)| {
        let st = Instant::now();
        for i in 0..n {
            f(p, i);
            p.tick(1.0 / 60.0);
            let _ = p.frame();
        }
        println!("{name:<22} {:.2} ms/frame  (wants {:?})", st.elapsed().as_secs_f64() * 1000.0 / n as f64, p.frame_ms());
    };
    for i in 0..40 {
        let st = Instant::now();
        p.tick(1.0 / 60.0);
        let _ = p.frame();
        if i % 4 == 0 { print!("{:.0} ", st.elapsed().as_secs_f64() * 1000.0); }
    }
    println!(" <- ms of the first frames of the opening");
    t("idle", &mut p, 60, &|_, _| {});
    p.set_page(1);
    t("page change", &mut p, 40, &|_, _| {});
    t("idle (music page)", &mut p, 60, &|_, _| {});
    p.set_page(4);
    t("look page", &mut p, 60, &|_, _| {});
    let _ = p.press(Id::Look(2));
    t("look page, a look on", &mut p, 60, &|_, _| {});
    p.set_page(0);
    t("scroll", &mut p, 40, &|p, i| { let _ = p.mouse_move(300.0 + i as f32, 300.0); });
}
