//! The sleep timer: a moon in the open player (15, 30, 60 minutes, off), the minutes left show in the pill, and when it runs out the
//! window is told to pause the music and a pill says so.
use island::settings::Settings;
use island::ui::{Hit, MediaInfo, Mode, Ui, TOP, W};
use std::time::Duration;

fn playing(s: &Settings) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    secs(&mut ui, 1.5);
    ui
}

fn secs(ui: &mut Ui, s: f32) {
    for _ in 0..(s * 60.0) as i32 {
        ui.tick(1.0 / 60.0);
    }
}

fn shot(ui: &mut Ui, name: &str) {
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/{name}.png"));
    }
}

#[test]
fn the_moon_cycles_through_the_times_and_shows_what_is_left() {
    let mut ui = playing(&Settings::default());
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    secs(&mut ui, 1.2);
    assert_eq!(ui.mode(), Mode::Open);
    let r = ui.rect_px();
    let (x, y) = (r.0 + 38.0, r.1 + 145.0);
    assert_eq!(ui.hit(x, y), Hit::SleepToggle);
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::SleepToggle);
    shot(&mut ui, "sleep_off");
    ui.cycle_sleep();
    let left = ui.sleep_left().unwrap();
    assert!(left > 14.0 * 60.0 && left <= 15.0 * 60.0, "{left}");
    secs(&mut ui, 0.5);
    shot(&mut ui, "sleep_15");
    ui.cycle_sleep();
    assert!(ui.sleep_left().unwrap() > 29.0 * 60.0);
    ui.cycle_sleep();
    assert!(ui.sleep_left().unwrap() > 59.0 * 60.0);
    ui.cycle_sleep();
    let left = ui.sleep_left().unwrap();
    assert!(left > 150.0 && left < 205.0, "the end of the song: {left}");
    shot(&mut ui, "sleep_song");
    ui.cycle_sleep();
    assert!(ui.sleep_left().is_none(), "and one more press is off");
    // the pill (player closed) shows the minutes beside the equalizer
    ui.cycle_sleep();
    ui.set_cursor(None);
    secs(&mut ui, 1.5);
    assert_eq!(ui.mode(), Mode::Play);
    shot(&mut ui, "sleep_pill");
}

#[test]
fn when_it_runs_out_the_music_is_to_be_stopped_and_a_pill_says_so() {
    let mut ui = playing(&Settings::default());
    ui.start_sleep(1.0);
    secs(&mut ui, 0.5);
    assert!(!ui.take_sleep_fired());
    std::thread::sleep(Duration::from_millis(1100));
    secs(&mut ui, 0.8);
    assert!(ui.take_sleep_fired(), "the window pauses the music");
    assert!(!ui.take_sleep_fired(), "only once");
    assert!(ui.sleep_left().is_none());
    assert_eq!(ui.mode(), Mode::Card);
    shot(&mut ui, "sleep_done");
}

#[test]
fn the_pill_is_shown_with_the_status_pills_off_and_nothing_playing_cancels_it() {
    let mut s = Settings::default();
    s.status_pills = false;
    let mut ui = playing(&s);
    ui.start_sleep(1.0);
    std::thread::sleep(Duration::from_millis(1100));
    secs(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card);
    // the music is gone: a timer that was running is forgotten
    let mut ui = playing(&Settings::default());
    ui.start_sleep(600.0);
    ui.set_media(MediaInfo { active: false, title: String::new(), artist: String::new(), playing: false, pos: 0.0, dur: 0.0 });
    secs(&mut ui, 0.3);
    assert!(ui.sleep_left().is_none());
}

#[test]
fn until_the_end_of_the_song_it_stops_when_the_next_one_begins() {
    let mut ui = playing(&Settings::default());
    for _ in 0..4 {
        ui.cycle_sleep();
    }
    assert!(ui.sleep_left().is_some());
    ui.take_sleep_fired();
    ui.set_media(MediaInfo { active: true, title: "Next".into(), artist: "Artist".into(), playing: true, pos: 0.0, dur: 180.0 });
    secs(&mut ui, 0.5);
    assert!(ui.take_sleep_fired(), "a new song began: the music is to be stopped");
    assert!(ui.sleep_left().is_none());
}
