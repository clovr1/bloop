//! "Fully Charged": the pill the window shows when a plugged-in laptop reaches 100 %.
use island::settings::Settings;
use island::ui::{Mode, StatusData, Ui};

#[test]
fn the_full_battery_pill_shows() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    for _ in 0..30 {
        ui.tick(1.0 / 60.0);
    }
    ui.push_status(StatusData::Battery { label: "Fully Charged".into(), level: 100, charging: true, low: false });
    for _ in 0..40 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Card);
}

#[test]
fn the_battery_pills_have_their_own_switch() {
    let mut s = Settings::default();
    s.battery_pill = false;
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    for _ in 0..30 {
        ui.tick(1.0 / 60.0);
    }
    ui.push_status(StatusData::Battery { label: "Charging".into(), level: 64, charging: true, low: false });
    for _ in 0..40 {
        ui.tick(1.0 / 60.0);
    }
    assert_ne!(ui.mode(), Mode::Card);
    // the other pills still come
    ui.push_status(StatusData::Sys { key: "wifi".into(), on: true });
    for _ in 0..40 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Card);
    // and the level at which "Low Battery" shows is kept in the file, between 5 and 50
    let back = Settings::parse("low_battery_pct = 90\n");
    assert_eq!(back.low_battery_pct, 50);
}
