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
