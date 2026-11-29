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
    { p.render(); p.render() }.save_png(format!("{out}/stage_small.png")).unwrap();
    // the island opened by the mouse (the player over the satellites' column)
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.set_page(4);
    run(&mut p, 1.0);
    p.render();
    p.mouse_move(490.0, 100.0);
    run(&mut p, 1.6);
    { p.render(); p.render() }.save_png(format!("{out}/stage_open.png")).unwrap();
    // the light theme, the updates page
    let mut s = Settings::default();
    s.theme = 5;
    let mut p = Panel::new(1.0, s, true, (980, 810));
    p.set_page(5);
    run(&mut p, 1.5);
    { p.render(); p.render() }.save_png(format!("{out}/stage_light.png")).unwrap();
    // the window opening: the satellites fly out from behind the island, the sheet rises
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.set_page(1);
    let mut frames: Vec<tiny_skia::Pixmap> = Vec::new();
    let mut t = 0.0f32;
    for target in [0.12f32, 0.3, 0.5, 0.75, 1.1, 2.4] {
        while t < target {
            p.tick(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        frames.push(p.render().clone());
    }
    let (fw, fh) = (frames[0].width() / 2, frames[0].height() / 2);
    let mut sheet = tiny_skia::Pixmap::new(fw * 3, fh * 2).unwrap();
    for (i, f) in frames.iter().enumerate() {
        let small = {
            let mut o = tiny_skia::Pixmap::new(fw, fh).unwrap();
            o.draw_pixmap(0, 0, f.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, tiny_skia::Transform::from_scale(0.5, 0.5), None);
            o
        };
        sheet.draw_pixmap(((i as u32 % 3) * fw) as i32, ((i as u32 / 3) * fh) as i32, small.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/stage_anim.png")).unwrap();
    let _ = Id::Save;
}
