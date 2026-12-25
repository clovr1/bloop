//! The slim pill with the volume (volume keys, the mixer): it shows up on a change, changes in place, stays short and keeps out of the way.
use island::settings::Settings;
use island::ui::{MediaInfo, Mode, StatusData, Ui, TOP, W};

fn calm(s: &Settings) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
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

#[test]
fn a_change_of_volume_shows_a_short_pill_that_updates_in_place() {
    let mut ui = calm(&Settings::default());
    ui.push_status(StatusData::Volume { level: 40, muted: false });
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Card);
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/volume_pill.png"));
    }
    // a key held down: many steps, one pill that stays up as long as they come
    for step in 0..30 {
        ui.push_status(StatusData::Volume { level: 40 + step, muted: false });
        secs(&mut ui, 0.1);
    }
    assert_eq!(ui.mode(), Mode::Card, "still the same pill after 3 s of steps");
    // 1.8 s after the last step it is gone
    secs(&mut ui, 1.6);
    assert_eq!(ui.mode(), Mode::Card);
    secs(&mut ui, 1.2);
    assert_ne!(ui.mode(), Mode::Card);
}

#[test]
fn it_can_be_switched_off_and_stays_away_from_the_open_player_and_from_messages() {
    let mut s = Settings::default();
    s.volume_pill = false;
    let mut ui = calm(&s);
    ui.push_status(StatusData::Volume { level: 40, muted: false });
    secs(&mut ui, 0.5);
    assert_ne!(ui.mode(), Mode::Card);

    // the open player has its own slider
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_media(MediaInfo { active: true, title: "A".into(), artist: "B".into(), playing: true, pos: 5.0, dur: 200.0 });
    secs(&mut ui, 1.0);
    ui.set_cursor(Some((W / 2.0, TOP + 18.0)));
    secs(&mut ui, 1.5);
    assert_eq!(ui.mode(), Mode::Open);
    ui.push_status(StatusData::Volume { level: 40, muted: false });
    secs(&mut ui, 0.5);
    assert_eq!(ui.mode(), Mode::Open);
}

#[test]
fn a_status_pill_that_is_up_is_not_pushed_away_by_the_volume() {
    let mut ui = calm(&Settings::default());
    ui.push_status(StatusData::Sys { key: "wifi".into(), on: true });
    secs(&mut ui, 0.8);
    ui.push_status(StatusData::Volume { level: 40, muted: false });
    secs(&mut ui, 0.2);
    // (nothing queued behind it: when the Wi-Fi pill has gone there is no volume pill after it)
    secs(&mut ui, 4.5);
    assert_ne!(ui.mode(), Mode::Card);
}
