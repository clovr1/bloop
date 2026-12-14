//! Draws the "Ask screen" states (waiting, answers, errors) to one PNG.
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
    let mk = || {
        let mut ui = Ui::new(1.0);
        ui.set_settings(&Settings::default());
        ui
    };
    let mut shots: Vec<tiny_skia::Pixmap> = Vec::new();
    let mut ui = mk();
    ui.ask_start();
    run(&mut ui, 0.9);
    shots.push(ui.render().clone());
    run(&mut ui, 0.25);
    shots.push(ui.render().clone());
    for text in [
        "Canberra.",
        "The error is a missing semicolon on line 12. Add one after the closing parenthesis and the build will pass.",
        "The capital of Australia is Canberra, not Sydney. It was chosen in 1908 as a compromise between Sydney and Melbourne, and it has been the seat of the national government since 1927. Parliament House sits on Capital Hill in the middle of the city, next to a large artificial lake named after its architect.\n\nIf the question was about the largest city, that one is Sydney.",
    ] {
        let mut ui = mk();
        ui.ask_answer(text, 20.0);
        run(&mut ui, 1.2);
        shots.push(ui.render().clone());
    }
    let mut ui = mk();
    ui.ask_answer("Canberra.", 20.0);
    run(&mut ui, 1.0);
    ui.answer_copied();
    run(&mut ui, 0.4);
    shots.push(ui.render().clone());
    for msg in ["Add a key in Settings", "No question found", "Daily limit reached"] {
        let mut ui = mk();
        ui.ask_failed(msg);
        run(&mut ui, 1.0);
        shots.push(ui.render().clone());
    }
    // the home list with two answers and a message
    let mut ui = mk();
    ui.ask_answer("The error is a missing semicolon on line 12. Add one after the closing parenthesis.", 3.0);
    ui.ask_answer("Canberra.", 3.0);
    ui.push_notification(island::ui::NotifData { app: "Mail".into(), aumid: String::new(), title: "Nova".into(), body: "Your build finished: 0 errors".into(), icon: None });
    run(&mut ui, 20.0);
    ui.set_clock("Friday, 27 November  14:05".into());
    ui.set_cursor(Some((235.0, 28.0)));
    run(&mut ui, 1.5);
    shots.push(ui.render().clone());
    let cols = 3usize;
    let rows = (shots.len() + cols - 1) / cols;
    let mut sheet = tiny_skia::Pixmap::new(470 * cols as u32, 262 * rows as u32).unwrap();
    sheet.fill(tiny_skia::Color::from_rgba8(60, 62, 80, 255));
    for (i, p) in shots.iter().enumerate() {
        let (cx, cy) = ((i % cols) as i32 * 470, (i / cols) as i32 * 262);
        sheet.draw_pixmap(cx, cy, p.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
    sheet.save_png(format!("{out}/ask_sheet.png")).unwrap();
}
