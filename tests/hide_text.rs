//! "Hide what messages say": cards and the list show the program's name only.
use island::settings::Settings;
use island::ui::{Mode, NotifData, Ui};

#[test]
fn the_text_is_hidden_when_asked() {
    for hide in [false, true] {
        let mut s = Settings::default();
        s.hide_text = hide;
        let mut ui = Ui::new(1.0);
        ui.set_settings(&s);
        for _ in 0..30 {
            ui.tick(1.0 / 60.0);
        }
        ui.push_notification(NotifData { app: "Messages".into(), aumid: "m!app".into(), title: "Mum".into(), body: "The bank code is 1234".into(), icon: None });
        for _ in 0..50 {
            ui.tick(1.0 / 60.0);
        }
        assert_eq!(ui.mode(), Mode::Card);
        let (t, b) = ui.top_log_text().expect("in the list");
        if hide {
            assert_eq!((t.as_str(), b.as_str()), ("Messages", "New notification"));
        } else {
            assert_eq!((t.as_str(), b.as_str()), ("Mum", "The bank code is 1234"));
        }
    }
}
