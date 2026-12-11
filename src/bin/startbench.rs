//! How long does the settings window take to appear, and what does a picture cost while it is used? Run: cargo run --release --bin startbench
use island::panel_ring::{Id, Panel};
use island::settings::Settings;
use std::time::Instant;

fn main() {
    let t = Instant::now();
    let mut p = Panel::new(1.25, Settings::default(), true, (1150, 825));
    println!("Panel::new            : {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    let t = Instant::now();
    p.tick(1.0 / 60.0);
    let _ = p.frame();
    println!("first frame           : {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    // the opening animation (labels flying out)
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for _ in 0..100 {
        p.tick(1.0 / 60.0);
        let t = Instant::now();
        let _ = p.frame();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        sum += ms;
        worst = worst.max(ms);
    }
    println!("opening 100 frames    : avg {:.1} ms, worst {:.1} ms", sum / 100.0, worst);
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for _ in 0..300 {
        p.tick(1.0 / 60.0);
        let t = Instant::now();
        let _ = p.frame();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        sum += ms;
        worst = worst.max(ms);
    }
    println!("idle home 300 frames  : avg {:.1} ms, worst {:.1} ms", sum / 300.0, worst);
    // mouse moving over the window
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for i in 0..300 {
        let x = 200.0 + (i as f32 * 3.0) % 800.0;
        let _ = p.mouse_move(x, 400.0 + (i as f32 * 0.1).sin() * 100.0);
        p.tick(1.0 / 60.0);
        let t = Instant::now();
        let _ = p.frame();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        sum += ms;
        worst = worst.max(ms);
    }
    println!("mouse moving 300 fr.  : avg {:.1} ms, worst {:.1} ms", sum / 300.0, worst);
    // opening a page
    p.set_page(2);
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for _ in 0..90 {
        p.tick(1.0 / 60.0);
        let t = Instant::now();
        let _ = p.frame();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        sum += ms;
        worst = worst.max(ms);
    }
    println!("page opening 90 fr.   : avg {:.1} ms, worst {:.1} ms", sum / 90.0, worst);
    // a page open with a tank on it (the water moves all the time)
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for _ in 0..300 {
        p.tick(1.0 / 60.0);
        let t = Instant::now();
        let _ = p.frame();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        sum += ms;
        worst = worst.max(ms);
    }
    println!("page open, tank 300   : avg {:.1} ms, worst {:.1} ms", sum / 300.0, worst);
    let _ = p.press(Id::Bubble);
    let t = Instant::now();
    for _ in 0..20 {
        p.invalidate();
        let _ = p.frame();
    }
    println!("full redraw (open)    : {:.1} ms", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
}
