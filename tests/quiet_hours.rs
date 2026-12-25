//! Quiet hours: between two hours of the day notifications are only listed (also over midnight).
use island::settings::Settings;
use island::ui::{Mode, NotifData, Ui};

fn card_at(hour: u32, from: u32, to: u32, on: bool) -> bool {
    let mut s = Settings::default();
    s.quiet_hours = on;
    s.quiet_from = from;
    s.quiet_to = to;
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    ui.set_hour(hour);
    for _ in 0..30 {
        ui.tick(1.0 / 60.0);
    }
    ui.push_notification(NotifData { app: "Messages".into(), aumid: "m!app".into(), title: "Mum".into(), body: "Hi".into(), icon: None });
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.log_len(), 1, "it is always listed");
    ui.mode() == Mode::Card
}

#[test]
fn quiet_hours_hold_cards_back_also_over_midnight() {
    assert!(card_at(12, 22, 7, true), "noon is not quiet");
    assert!(!card_at(23, 22, 7, true), "11 pm is quiet");
    assert!(!card_at(3, 22, 7, true), "3 am is quiet");
    assert!(card_at(7, 22, 7, true), "7 am: over");
    assert!(!card_at(13, 12, 14, true), "a window inside one day");
    assert!(card_at(15, 12, 14, true));
    assert!(card_at(3, 22, 7, false), "switched off");
    assert!(card_at(3, 5, 5, true), "from = to means nothing");
}
