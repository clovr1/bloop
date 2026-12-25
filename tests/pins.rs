//! Pinned messages: kept at the top of the home list, they survive "Clear" and a click on them does not take them off.
use island::settings::Settings;
use island::ui::{Hit, Mode, NotifData, Ui};

fn run(ui: &mut Ui, secs: f32) {
    for _ in 0..(secs * 60.0) as i32 {
        ui.tick(1.0 / 60.0);
    }
}

fn note(app: &str, title: &str) -> NotifData {
    NotifData { app: app.into(), aumid: format!("{app}!app"), title: title.into(), body: "hello there".into(), icon: None }
}

fn with_list() -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_dnd(true);
    // (they come one after the other: the newest is on top)
    for (a, t) in [("Messages", "Alex"), ("Mail", "Nova"), ("Calendar", "Meeting at 3"), ("Slack", "Sam")] {
        ui.push_notification(note(a, t));
        run(&mut ui, 0.1);
        // (the same sender and text again is ignored for a minute: the titles differ)
    }
    ui
}

fn open(ui: &mut Ui) {
    // (after a click the view stays shut until the mouse has gone away)
    ui.set_cursor(None);
    run(ui, 0.8);
    ui.set_cursor(Some((235.0, 28.0)));
    run(ui, 1.5);
    assert_eq!(ui.mode(), Mode::Open);
}

#[test]
fn a_pinned_message_goes_to_the_top_and_stays_when_the_list_is_cleared() {
    let mut ui = with_list();
    open(&mut ui);
    let (x, y, w, _) = ui.rect_px();
    // rows: Slack, Calendar, Mail (newest first). Pin the third (Mail): the pin is at the right end of the row
    let pin = |row: f32| (x + w - 26.0, y + 50.0 + 44.0 * row + 22.0);
    let (px, py) = pin(2.0);
    assert_eq!(ui.hit(px, py), Hit::HomePin(2));
    ui.mouse_down(px, py);
    assert_eq!(ui.mouse_up(px, py), Hit::HomePin(2));
    ui.toggle_pin(2);
    assert_eq!(ui.pinned_count(), 1);
    run(&mut ui, 0.5);
    ui.set_cursor(Some((x + w / 2.0, y + 60.0)));
    run(&mut ui, 0.3);
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/pins.png"));
    }
    // clicking the first row (the pinned Mail, now on top) opens the app and keeps the message
    assert_eq!(ui.home_take(0), "Mail!app");
    assert!(ui.has_log());
    open(&mut ui);
    ui.clear_log();
    run(&mut ui, 1.5);
    assert!(ui.has_log(), "the pinned one stays");
    assert_eq!(ui.pinned_count(), 1);
    assert_eq!(ui.home_take(0), "Mail!app", "and it is the only one");
    // not even a second "Clear" removes it; with the pin off, it goes
    ui.clear_log();
    assert!(ui.has_log());
    ui.toggle_pin(0);
    assert_eq!(ui.pinned_count(), 0);
    ui.clear_log();
    run(&mut ui, 1.5);
    assert!(!ui.has_log());
}

#[test]
fn at_most_three_and_new_messages_come_under_the_pinned_ones() {
    let mut ui = with_list();
    for i in 0..4 {
        ui.toggle_pin(i);
    }
    assert_eq!(ui.pinned_count(), 3, "the fourth is refused");
    ui.push_notification(note("Photos", "New"));
    run(&mut ui, 0.2);
    open(&mut ui);
    let (x, y, w, _) = ui.rect_px();
    // the new one is not among the three rows that show: they are all pinned
    assert!(matches!(ui.hit(x + w / 2.0, y + 50.0 + 20.0), Hit::HomeRow(0)));
    assert_eq!(ui.pinned_count(), 3);
    // many more messages never push a pinned one off
    for i in 0..20 {
        ui.push_notification(note("Chat", &format!("m{i}")));
    }
    assert_eq!(ui.pinned_count(), 3);
    ui.clear_log();
    run(&mut ui, 2.0);
    assert!(ui.has_log());
    assert_eq!(ui.pinned_count(), 3);
}
