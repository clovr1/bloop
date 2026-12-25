//! "Quiet during calls": while a program uses the microphone or the camera, notifications are only listed.
use island::settings::Settings;
use island::ui::{Mode, NotifData, Ui};

fn note(who: &str) -> NotifData {
    NotifData { app: "Messages".into(), aumid: "m!app".into(), title: who.into(), body: "Dinner?".into(), icon: None }
}

fn run(ui: &mut Ui, n: i32) {
    for _ in 0..n {
        ui.tick(1.0 / 60.0);
    }
}

fn with(call_quiet: bool) -> Ui {
    let mut s = Settings::default();
    s.call_quiet = call_quiet;
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    run(&mut ui, 30);
    ui
}

#[test]
fn a_call_holds_cards_back_and_they_are_still_in_the_list() {
    let mut ui = with(true);
    ui.set_privacy(Some("Zoom".into()), None, false);
    run(&mut ui, 400);
    ui.push_notification(note("Mum"));
    run(&mut ui, 60);
    assert_ne!(ui.mode(), Mode::Card, "no card during a call");
    assert_eq!(ui.log_len(), 1, "but it is in the list");
    ui.set_privacy(None, None, false);
    run(&mut ui, 60);
    ui.push_notification(note("Dad"));
    run(&mut ui, 60);
    assert_eq!(ui.mode(), Mode::Card, "after the call cards come back");
}

#[test]
fn off_by_default_cards_come_during_a_call() {
    let mut ui = with(false);
    ui.set_privacy(Some("Zoom".into()), None, false);
    run(&mut ui, 400);
    ui.push_notification(note("Mum"));
    run(&mut ui, 60);
    assert_eq!(ui.mode(), Mode::Card);
}

#[test]
fn a_call_pauses_the_music_once_when_asked() {
    use island::ui::MediaInfo;
    for on in [false, true] {
        let mut s = Settings::default();
        s.pause_on_call = on;
        let mut ui = Ui::new(1.0);
        ui.set_settings(&s);
        ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
        run(&mut ui, 60);
        assert!(!ui.take_call_pause());
        ui.set_privacy(Some("Teams".into()), None, false);
        assert_eq!(ui.take_call_pause(), on);
        assert!(!ui.take_call_pause(), "only once");
        // (the camera alone is not a call; and a call that was already going when Bloop started does not count)
        ui.set_privacy(None, None, false);
        ui.set_privacy(None, Some("Camera".into()), false);
        assert!(!ui.take_call_pause());
        ui.set_privacy(Some("Teams".into()), None, true);
        assert!(!ui.take_call_pause());
    }
}
