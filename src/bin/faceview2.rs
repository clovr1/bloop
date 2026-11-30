//! The resting pill's face awake, asleep (a few moments of the z's) and waking with a start. Run: cargo run --release --bin faceview2 <folder>
use island::settings::Settings;
use island::ui::Ui;

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut ui = Ui::new(2.0);
    ui.set_settings(&Settings::default());
    let mut shots: Vec<tiny_skia::Pixmap> = Vec::new();
    run(&mut ui, 3.0);
    shots.push(ui.render().clone());
    ui.set_look(Some((200.0, 40.0)));
    run(&mut ui, 0.5);
    shots.push(ui.render().clone());
    ui.set_look(None);
    run(&mut ui, 23.0);
    shots.push(ui.render().clone());
    for _ in 0..3 {
        run(&mut ui, 0.9);
        shots.push(ui.render().clone());
    }
    ui.set_look(Some((10.0, 10.0)));
    ui.set_look(Some((250.0, 50.0)));
    run(&mut ui, 0.12);
    shots.push(ui.render().clone());
    run(&mut ui, 0.5);
    shots.push(ui.render().clone());
    // a strip of the pill's middle
    let (cw, ch) = (shots[0].width(), shots[0].height());
    let (x0, y0, sw, sh) = (cw / 2 - 150, 0u32, 300u32, 100u32.min(ch));
    let mut sheet = tiny_skia::Pixmap::new(sw * 4, sh * 2).unwrap();
    for (i, p) in shots.iter().enumerate() {
        let mut tile = tiny_skia::Pixmap::new(sw, sh).unwrap();
        tile.fill(tiny_skia::Color::from_rgba8(20, 20, 20, 255));
        let mut sub = tiny_skia::Pixmap::new(sw, sh).unwrap();
        for y in 0..sh as usize {
            let a = ((y0 as usize + y) * cw as usize + x0 as usize) * 4;
            sub.data_mut()[y * sw as usize * 4..(y + 1) * sw as usize * 4].copy_from_slice(&p.data()[a..a + sw as usize * 4]);
        }
        tile.draw_pixmap(0, 0, sub.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        sheet.draw_pixmap(((i as u32 % 4) * sw) as i32, ((i as u32 / 4) * sh) as i32, tile.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/island_face.png")).unwrap();
}
