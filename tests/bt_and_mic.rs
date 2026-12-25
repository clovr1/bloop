//! The Bluetooth pill with a battery, and the pill for the microphone's mute switch.
use island::deviceicons::Kind;
use island::settings::Settings;
use island::ui::{Mode, Sound, StatusData, Ui};

fn calm() -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    ui
}

fn secs(ui: &mut Ui, s: f32) {
    for _ in 0..(s * 60.0) as i32 {
        ui.tick(1.0 / 60.0);
    }
}

fn shot(ui: &mut Ui, name: &str) {
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/{name}.png"));
    }
}

#[test]
fn the_device_pill_shows_the_battery_when_it_is_known() {
    let mut with = calm();
    with.push_status(StatusData::Device { name: "AirPods Pro".into(), kind: Kind::Earbuds, connected: true, battery: Some(80) });
    secs(&mut with, 1.0);
    shot(&mut with, "bt_battery_80");
    let mut without = calm();
    without.push_status(StatusData::Device { name: "AirPods Pro".into(), kind: Kind::Earbuds, connected: true, battery: None });
    secs(&mut without, 1.0);
    // (the floating picture moves with the clock: only the right half of the second row is compared)
    let (a, b) = (with.render().clone(), without.render().clone());
    let (w, _) = (a.width() as usize, 0);
    let row = |p: &tiny_skia::Pixmap, y0: usize, y1: usize| -> Vec<u8> {
        let mut v = Vec::new();
        for y in y0..y1 {
            let off = (y * w + w * 5 / 8) * 4;
            v.extend_from_slice(&p.data()[off..off + w * 3 / 8 * 4]);
        }
        v
    };
    assert_ne!(row(&a, 46, 62), row(&b, 46, 62), "a battery is drawn at the right of the second row");
    // a low one is drawn too (and a disconnected device never shows one)
    let mut low = calm();
    low.push_status(StatusData::Device { name: "Buds".into(), kind: Kind::Earbuds, connected: true, battery: Some(9) });
    secs(&mut low, 1.0);
    shot(&mut low, "bt_battery_9");
    let mut gone = calm();
    gone.push_status(StatusData::Device { name: "Buds".into(), kind: Kind::Earbuds, connected: false, battery: Some(9) });
    secs(&mut gone, 1.0);
    assert_eq!(gone.mode(), Mode::Card);
}

#[test]
fn muting_the_microphone_shows_a_pill_without_a_sound() {
    let mut ui = calm();
    ui.push_status(StatusData::Sys { key: "microphone".into(), on: false });
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Card);
    shot(&mut ui, "mic_muted");
    assert!(!ui.take_sounds().iter().any(|s| matches!(s, Sound::Status(_))), "no pill sound for the microphone");
    secs(&mut ui, 5.0);
    assert_ne!(ui.mode(), Mode::Card);
    ui.push_status(StatusData::Sys { key: "microphone".into(), on: true });
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Card);
    shot(&mut ui, "mic_on");
}
