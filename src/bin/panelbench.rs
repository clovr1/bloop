//! How long does a frame of the settings window take? (full redraw vs. only the live island)
use island::panel_ring::Panel;
use island::settings::Settings;
use std::time::Instant;

fn main() {
    let mut p = Panel::new(1.25, Settings::default(), true, (1150, 825));
    p.render();
    for _ in 0..30 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    let t = Instant::now();
    for _ in 0..200 {
        p.render();
    }
    println!("full redraw : {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / 200.0);
    let t = Instant::now();
    for _ in 0..200 {
        p.tick(1.0 / 60.0);
    }
    println!("tick only   : {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / 200.0);
    let t = Instant::now();
    for _ in 0..200 {
        let _ = p.frame();
    }
    println!("frame only  : {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / 200.0);
    let t = Instant::now();
    for _ in 0..200 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    // changing the page: the frames of the slide-in
    let mut worst = 0.0f64;
    let mut sum = 0.0f64;
    let mut n = 0;
    for page in [2u8, 4, 1, 3, 5, 0] {
        p.set_page(page);
        for _ in 0..40 {
            p.tick(1.0 / 60.0);
            let t = Instant::now();
            let _ = p.frame();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            worst = worst.max(ms);
            sum += ms;
            n += 1;
        }
    }
    {
        // the window just sitting there: the satellites going round, the island floating (what runs all the time)
        let mut p = Panel::new(1.25, Settings::default(), true, (1150, 825));
        for _ in 0..200 {
            p.tick(1.0 / 60.0);
            let _ = p.frame();
        }
        let (mut worst, mut sum) = (0.0f64, 0.0f64);
        let mut tick_sum = 0.0f64;
        for _ in 0..300 {
            let t = Instant::now();
            p.tick(1.0 / 60.0);
            tick_sum += t.elapsed().as_secs_f64() * 1000.0;
            let t = Instant::now();
            let _ = p.frame();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            worst = worst.max(ms);
            sum += ms;
        }
        println!("idle tick   : average {:.2} ms", tick_sum / 300.0);
        println!("idle frame  : average {:.2} ms, worst {:.2} ms", sum / 300.0, worst);
        p.set_page(2);
        for _ in 0..90 {
            p.tick(1.0 / 60.0);
            let _ = p.frame();
        }
        let (mut worst, mut sum) = (0.0f64, 0.0f64);
        for _ in 0..300 {
            p.tick(1.0 / 60.0);
            let t = Instant::now();
            let _ = p.frame();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            worst = worst.max(ms);
            sum += ms;
        }
        println!("idle, card open: average {:.2} ms, worst {:.2} ms", sum / 300.0, worst);
    }
    {
        let mut q = Panel::new(1.25, Settings::default(), true, (1150, 825));
        for _ in 0..120 {
            q.tick(1.0 / 60.0);
            let _ = q.frame();
        }
        q.set_page(2);
        let (mut tr, mut tf) = (0.0f64, 0.0f64);
        for _ in 0..30 {
            q.tick(1.0 / 60.0);
            let t = Instant::now();
            q.invalidate();
            let _ = q.render();
            tr += t.elapsed().as_secs_f64() * 1000.0;
            let t = Instant::now();
            q.invalidate();
            let _ = q.frame();
            tf += t.elapsed().as_secs_f64() * 1000.0;
        }
        println!("opening a card: render {:.2} ms, frame (render + compare) {:.2} ms", tr / 30.0, tf / 30.0);
    }
    println!("page change : average {:.2} ms, worst frame {:.2} ms", sum / n as f64, worst);
    // changing the theme: the fade
    p.set_page(4);
    for _ in 0..60 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    let _ = p.press(island::panel_ring::Id::Theme(3));
    let (mut worst, mut sum, mut n) = (0.0f64, 0.0f64, 0);
    for _ in 0..40 {
        p.tick(1.0 / 60.0);
        let t = Instant::now();
        let _ = p.frame();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(ms);
        sum += ms;
        n += 1;
    }
    println!("theme change: average {:.2} ms, worst frame {:.2} ms", sum / n as f64, worst);
    println!("island only : {:.2} ms (tick + draw)", t.elapsed().as_secs_f64() * 1000.0 / 200.0);
}
