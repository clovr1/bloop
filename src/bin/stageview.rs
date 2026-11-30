//! The settings window's stage in a few situations. Run: cargo run --release --bin stageview <folder>
use island::panel::{Id, Panel};
use island::settings::Settings;

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
        t += 1.0 / 60.0;
    }
}

fn shot(p: &mut Panel, path: String) {
    p.render();
    p.render().save_png(path).unwrap();
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    // the island in the middle, the pages going round it, nothing open
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 3.0);
    shot(&mut p, format!("{out}/stage_closed.png"));
    // a page opened: its small planets and the first card
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 1.5);
    p.set_page(2);
    run(&mut p, 1.2);
    shot(&mut p, format!("{out}/stage_notif.png"));
    // another group of the page
    p.press(Id::Group(1));
    run(&mut p, 1.0);
    shot(&mut p, format!("{out}/stage_pills.png"));
    // the look page (slider and colours), the cream theme
    let mut s = Settings::default();
    s.theme = 6;
    let mut p = Panel::new(1.0, s, true, (980, 810));
    run(&mut p, 1.5);
    p.set_page(4);
    run(&mut p, 1.2);
    shot(&mut p, format!("{out}/stage_look.png"));
    p.press(Id::Group(1));
    run(&mut p, 1.0);
    shot(&mut p, format!("{out}/stage_island.png"));
    // choose Karaoke: the island opens by itself and shows it
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 1.5);
    p.set_page(1);
    run(&mut p, 1.0);
    p.press(Id::LyrAnim(1));
    run(&mut p, 4.5);
    shot(&mut p, format!("{out}/stage_lyrics.png"));
    // the smallest window
    let mut p = Panel::new(1.0, Settings::default(), true, (780, 640));
    run(&mut p, 1.5);
    p.set_page(1);
    run(&mut p, 1.2);
    shot(&mut p, format!("{out}/stage_small.png"));
    // pages with a single switch: it is a row of the card
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 1.5);
    p.set_page(5);
    run(&mut p, 1.5);
    shot(&mut p, format!("{out}/stage_updates.png"));
    p.set_page(4);
    run(&mut p, 1.5);
    shot(&mut p, format!("{out}/stage_sound.png"));
    // a big window (maximized)
    let mut p = Panel::new(1.0, Settings::default(), true, (1600, 1000));
    run(&mut p, 2.0);
    shot(&mut p, format!("{out}/stage_big.png"));
    p.set_page(3);
    run(&mut p, 2.0);
    shot(&mut p, format!("{out}/stage_big_open.png"));
    // the maximized-window demo: the window rises and grows, then the island turns into a notch
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 1.5);
    p.set_page(3);
    run(&mut p, 1.0);
    let _ = p.press(Id::MaxOpt(2));
    let _ = p.press(Id::MaxOpt(0));
    let mut tt = 0.0f32;
    let mut k = 0;
    for target in [0.15f32, 0.3, 0.45, 0.6, 0.8, 1.2] {
        while tt < target {
            p.tick(1.0 / 60.0);
            let _ = p.frame();
            tt += 1.0 / 60.0;
        }
        shot(&mut p, format!("{out}/stage_max_{k}.png"));
        k += 1;
    }
    // a page opening: the first moments
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 1.5);
    p.set_page(3);
    let mut frames: Vec<tiny_skia::Pixmap> = Vec::new();
    let mut t = 0.0f32;
    for target in [0.1f32, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.85, 1.0, 1.3, 1.8, 2.6] {
        while t < target {
            p.tick(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        p.render();
        frames.push(p.render().clone());
    }
    let (fw, fh) = (frames[0].width() / 2, frames[0].height() / 2);
    let mut sheet = tiny_skia::Pixmap::new(fw * 3, fh * 4).unwrap();
    for (i, f) in frames.iter().enumerate() {
        let mut small = tiny_skia::Pixmap::new(fw, fh).unwrap();
        small.draw_pixmap(0, 0, f.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, tiny_skia::Transform::from_scale(0.5, 0.5), None);
        sheet.draw_pixmap(((i as u32 % 3) * fw) as i32, ((i as u32 / 3) * fh) as i32, small.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/stage_anim.png")).unwrap();
}
