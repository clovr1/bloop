//! The Caps Lock pill: a slim pill without a sound, with a switch of its own.
use island::settings::Settings;
use island::ui::{Mode, Sound, StatusData, Ui};

fn run(ui: &mut Ui, n: i32) {
    for _ in 0..n {
        ui.tick(1.0 / 60.0);
    }
}

fn caps(on: bool) -> StatusData {
    StatusData::Sys { key: "capslock".into(), on }
}

#[test]
fn it_shows_a_pill_and_makes_no_sound() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    run(&mut ui, 30);
    ui.push_status(caps(true));
    run(&mut ui, 40);
    assert_eq!(ui.mode(), Mode::Card);
    assert!(ui.take_sounds().iter().all(|s| !matches!(s, Sound::Status(_))), "no sound of its own");
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/caps_on.png"));
    }
    run(&mut ui, 300);
    ui.push_status(caps(false));
    run(&mut ui, 40);
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/caps_off.png"));
    }
    assert_eq!(ui.mode(), Mode::Card);
}

#[test]
fn it_has_a_switch_of_its_own() {
    // off: nothing, even with the status pills on
    let mut s = Settings::default();
    s.caps_pill = false;
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    run(&mut ui, 30);
    ui.push_status(caps(true));
    run(&mut ui, 40);
    assert_ne!(ui.mode(), Mode::Card);
    // on: shown even when the other status pills are off
    let mut s = Settings::default();
    s.status_pills = false;
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    run(&mut ui, 30);
    ui.push_status(caps(true));
    run(&mut ui, 40);
    assert_eq!(ui.mode(), Mode::Card);
    // and the setting is kept in the file
    let text = s.to_text();
    assert!(text.contains("caps_pill = yes"), "{text}");
    let back = Settings::parse(&text);
    assert!(back.caps_pill && !back.status_pills);
}
