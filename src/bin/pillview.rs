//! Bloop as a pill at home (awake, asleep, waking in steps) and as a bubble peeking from a card. Run: cargo run --release --bin pillview <folder>
use island::panel_ring::Panel;
use island::settings::Settings;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn crop(p: &Pixmap, x: u32, y: u32, w: u32, h: u32) -> Pixmap {
    let mut out = Pixmap::new(w, h).unwrap();
    out.draw_pixmap(-(x as i32), -(y as i32), p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    out
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 7.0);
    p.mouse_move(700.0, 300.0);
    run(&mut p, 0.5);
    p.render().save_png(format!("{out}/pill_home.png")).unwrap();
    // asleep, then the wake in steps of 0.1 s
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.mouse_move(700.0, 300.0);
    run(&mut p, 26.0);
    let mut tiles = vec![crop(p.render(), 360, 400, 260, 170)];
    p.mouse_move(705.0, 305.0);
    for i in 0..9 {
        run(&mut p, if i == 0 { 0.02 } else { 0.1 });
        tiles.push(crop(p.render(), 360, 400, 260, 170));
    }
    let mut sheet = Pixmap::new(260 * 5, 170 * 2).unwrap();
    for (i, t) in tiles.iter().enumerate() {
        sheet.draw_pixmap((i as i32 % 5) * 260, (i as i32 / 5) * 170, t.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/pill_wake.png")).unwrap();
    // a page open: he peeks out as a bubble
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 2.0);
    p.set_page(1);
    run(&mut p, 4.0);
    p.render().save_png(format!("{out}/pill_open.png")).unwrap();
}
