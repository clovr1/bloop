//! The home view's notification list being cleared, frame by frame. Run: cargo run --release --bin clearview
use island::settings::Settings;
use island::ui::{NotifData, Ui, TOP, W};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

const S: f32 = 1.5;

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut ui = Ui::new(S);
    ui.set_settings(&Settings::default());
    ui.set_clock("Friday, 27 November  14:05".into());
    for (app, who, body) in [("Messages", "Ann", "See you tonight?"), ("Mail", "Budi", "The slides are ready"), ("Calendar", "Dinner", "Today at 7:30 PM")] {
        ui.push_notification(NotifData { app: app.into(), aumid: String::new(), title: who.into(), body: body.into(), icon: None });
        run(&mut ui, 6.0);
    }
    ui.set_cursor(Some((W / 2.0 * S, (TOP + 18.0) * S)));
    run(&mut ui, 1.5);
    let (cw, ch) = ((400.0 * S) as u32, (200.0 * S) as u32);
    let crop = |ui: &mut Ui| {
        let mut o = Pixmap::new(cw, ch).unwrap();
        o.fill(Color::from_rgba8(60, 64, 80, 255));
        let img = ui.render().clone();
        o.draw_pixmap(-(((W / 2.0 - 200.0) * S) as i32), -(((TOP - 6.0) * S) as i32), img.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        o
    };
    let mut frames = vec![crop(&mut ui)];
    ui.clear_log();
    for _ in 0..9 {
        run(&mut ui, 0.12);
        frames.push(crop(&mut ui));
    }
    run(&mut ui, 0.7);
    frames.push(crop(&mut ui));
    let cols = 4u32;
    let rows = (frames.len() as u32 + cols - 1) / cols;
    let mut sheet = Pixmap::new(cw * cols, ch * rows).unwrap();
    sheet.fill(Color::from_rgba8(30, 30, 34, 255));
    for (i, p) in frames.iter().enumerate() {
        sheet.draw_pixmap(((i as u32 % cols) * cw) as i32, ((i as u32 / cols) * ch) as i32, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/clearview.png")).unwrap();
}
