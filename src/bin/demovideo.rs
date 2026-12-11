//! Frames of a scripted tour of the settings window (the real drawing code, a pretend mouse). Run: cargo run --release --bin demovideo <folder>
//! then: ffmpeg -framerate 30 -i <folder>/f%04d.png -c:v libx264 -pix_fmt yuv420p demo.mp4
use island::panel_ring::{Id, Panel};
use island::settings::Settings;
use tiny_skia::{FillRule, Paint, PathBuilder, Stroke, Transform};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let (w, h) = (960u32, 620u32);
    let mut p = Panel::new(1.0, Settings::default(), true, (w, h));
    // (time, what to press)
    let script: Vec<(f32, Id)> = vec![
        (2.6, Id::Nav(2)),
        (5.2, Id::Bubble),
        (6.2, Id::Bubble),
        (9.0, Id::Group(1)),
        (11.0, Id::StatusPills),
        (14.0, Id::Close),
        (16.2, Id::Nav(1)),
        (18.4, Id::Group(1)),
        (20.4, Id::LyrAnim(1)),
    ];
    let (fps, total) = (30.0f32, 29.0f32);
    let mut cursor = (w as f32 - 160.0, h as f32 - 90.0);
    let mut from = cursor;
    let mut target: Option<(f32, f32)> = None;
    let mut next = 0usize;
    let mut clicks: Vec<(f32, (f32, f32))> = Vec::new();
    let mut last_t = 0.0f32;
    let frames = (fps * total) as usize;
    for i in 0..frames {
        let t = i as f32 / fps;
        p.tick(1.0 / fps);
        if next < script.len() {
            let (te, id) = script[next];
            // the mouse starts moving a moment before the press
            if t >= te - 0.9 && target.is_none() {
                p.render();
                p.render();
                target = p.center_of(id);
                from = cursor;
                last_t = t;
            }
            if let Some(tg) = target {
                let u = ((t - last_t) / (te - 0.15 - last_t)).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                cursor = (from.0 + (tg.0 - from.0) * e, from.1 + (tg.1 - from.1) * e);
                let _ = p.mouse_move(cursor.0, cursor.1);
                if t >= te {
                    let _ = p.press(id);
                    clicks.push((t, tg));
                    target = None;
                    next += 1;
                }
            }
        }
        let mut pm = p.render().clone();
        for (tc, (cx, cy)) in &clicks {
            let u = (t - tc) / 0.5;
            if (0.0..1.0).contains(&u) {
                let mut pb = PathBuilder::new();
                pb.push_circle(*cx, *cy, 8.0 + 30.0 * u);
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(255, 255, 255, (180.0 * (1.0 - u)) as u8);
                    paint.anti_alias = true;
                    pm.stroke_path(&path, &paint, &Stroke { width: 2.0, ..Default::default() }, Transform::identity(), None);
                }
            }
        }
        let mut pb = PathBuilder::new();
        for (k, (x, y)) in [(0.0, 0.0), (0.0, 17.0), (4.5, 13.0), (8.0, 20.0), (10.5, 19.0), (7.2, 12.0), (13.0, 12.0)].iter().enumerate() {
            if k == 0 {
                pb.move_to(cursor.0 + x, cursor.1 + y);
            } else {
                pb.line_to(cursor.0 + x, cursor.1 + y);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(255, 255, 255, 255);
            paint.anti_alias = true;
            pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            let mut edge = Paint::default();
            edge.set_color_rgba8(0, 0, 0, 255);
            edge.anti_alias = true;
            pm.stroke_path(&path, &edge, &Stroke { width: 1.2, ..Default::default() }, Transform::identity(), None);
        }
        pm.save_png(format!("{out}/f{i:04}.png")).unwrap();
    }
}
