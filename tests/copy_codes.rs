//! A message with a one-time code says "Click to copy" and the card knows the code (the window puts it on the clipboard).
use island::settings::Settings;
use island::ui::{Mode, NotifData, Ui};

fn card(s: &Settings, title: &str, body: &str) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    for _ in 0..30 {
        ui.tick(1.0 / 60.0);
    }
    ui.push_notification(NotifData { app: "Bank".into(), aumid: "b!app".into(), title: title.into(), body: body.into(), icon: None });
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Card);
    ui
}

#[test]
fn a_code_card_knows_its_code() {
    let ui = card(&Settings::default(), "MyBank", "Your verification code is 482913");
    assert_eq!(ui.card_code().as_deref(), Some("482913"));
    let (_, body) = ui.top_log_text().unwrap();
    assert!(body.starts_with("Click to copy 482913"), "{body}");
}

#[test]
fn other_cards_are_left_alone_and_it_can_be_switched_off() {
    let ui = card(&Settings::default(), "Mum", "Dinner at 19:30?");
    assert_eq!(ui.card_code(), None);
    let mut s = Settings::default();
    s.copy_codes = false;
    let ui = card(&s, "MyBank", "Your verification code is 482913");
    assert_eq!(ui.card_code(), None);
}

#[test]
fn hiding_the_text_does_not_show_the_code() {
    let mut s = Settings::default();
    s.hide_text = true;
    let ui = card(&s, "MyBank", "Your verification code is 482913");
    assert_eq!(ui.card_code().as_deref(), Some("482913"));
    let (t, b) = ui.top_log_text().unwrap();
    assert!(!t.contains("482913") && !b.contains("482913"), "{t} / {b}");
}
