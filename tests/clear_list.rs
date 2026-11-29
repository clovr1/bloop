//! Clearing the notification list of the home view: the rows leave one after another.
use island::settings::Settings;
use island::ui::{NotifData, Need, Ui, TOP, W};

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn note(ui: &mut Ui, who: &str) {
    ui.push_notification(NotifData { app: "Messages".into(), aumid: String::new(), title: who.into(), body: format!("Hello from {who}"), icon: None });
    run(ui, 6.0);
}

#[test]
fn the_rows_swipe_out_and_the_island_closes_round_an_empty_list() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    for who in ["Ann", "Budi", "Cici"] {
        note(&mut ui, who);
    }
    assert!(ui.has_log());
    ui.set_cursor(Some((W / 2.0, TOP + 18.0)));
    run(&mut ui, 1.2);
    assert!(ui.is_open(), "the home view is open");
    ui.clear_log();
    assert!(ui.has_log(), "the rows are still there as they start to leave");
    assert_eq!(ui.need(), Need::Fast, "and it is drawn every frame meanwhile");
    run(&mut ui, 0.2);
    assert!(ui.has_log());
    run(&mut ui, 1.2);
    assert!(!ui.has_log(), "all gone afterwards");
}

#[test]
fn a_list_that_is_not_on_screen_is_simply_emptied() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    note(&mut ui, "Ann");
    ui.clear_log();
    assert!(!ui.has_log());
}
