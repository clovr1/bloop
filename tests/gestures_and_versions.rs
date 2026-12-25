//! The chip "Version 2/3" of the lyrics view (another version of the words when these do not fit), and the mouse gestures on the island.
use island::lyrics::{parse_lrc, Found};
use island::settings::Settings;
use island::ui::{Hit, MediaInfo, Mode, Ui, TOP, W};

fn media(title: &str, pos: f64) -> MediaInfo {
    MediaInfo { active: true, title: title.into(), artist: "Someone".into(), playing: false, pos, dur: 200.0 }
}

fn open_player(s: &Settings, title: &str) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    ui.set_media(media(title, 2.0));
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((W / 2.0, TOP + 18.0)));
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Open);
    ui
}

fn versions() -> Vec<Found> {
    let f = |t: &str| Found { synced: true, lines: parse_lrc(t) };
    vec![f("[00:10.00]first\n[00:20.00]second"), f("[00:12.00]alpha\n[00:22.00]beta"), f("[00:14.00]one\n[00:24.00]two")]
}

fn with_lyrics(title: &str, text: Option<&str>) -> Ui {
    let mut ui = open_player(&Settings::default(), title);
    ui.toggle_lyrics();
    let req = ui.take_lyrics_request().unwrap();
    let v = versions();
    ui.set_lyrics(&req.key, Some(v[0].clone()));
    if let Some(t) = text {
        ui.set_lyric_offsets(t);
    }
    ui.set_lyric_versions(&req.key, v);
    ui.set_media(media(title, 15.0));
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui
}

#[test]
fn the_chip_tries_the_next_version_and_the_choice_is_kept_for_the_song() {
    let mut ui = with_lyrics("Song A", None);
    assert_eq!(ui.lyric_version_count(), 3);
    assert_eq!(ui.line_for_test(), "first");
    // the chip sits in the header of the lyrics view, left of the way back
    let (cx, cy) = (W / 2.0 + 424.0 / 2.0 - 64.0 - 39.0, TOP + 39.0);
    assert_eq!(ui.hit(cx, cy), Hit::LyricsVersion);
    ui.next_lyric_version();
    ui.tick(1.0 / 60.0);
    assert_eq!(ui.line_for_test(), "alpha");
    ui.next_lyric_version();
    ui.tick(1.0 / 60.0);
    assert_eq!(ui.line_for_test(), "one");
    ui.next_lyric_version();
    ui.tick(1.0 / 60.0);
    assert_eq!(ui.line_for_test(), "first", "after the last one the first again");
    ui.next_lyric_version();
    // kept in the same file as the moves of the words, and read back by another run
    let text = ui.take_lyric_offsets().expect("it changed");
    assert!(text.contains("v1\tSong A|Someone"), "{text}");
    let mut again = with_lyrics("Song A", Some(&text));
    again.tick(1.0 / 60.0);
    assert_eq!(again.line_for_test(), "alpha", "remembered");
    let mut other = with_lyrics("Song B", Some(&text));
    other.tick(1.0 / 60.0);
    assert_eq!(other.line_for_test(), "first", "another song keeps its own");
    // a file from before (or an odd line) is harmless
    let mut odd = with_lyrics("Song A", Some("v99\tSong A|Someone\nvx\tSong A|Someone\n"));
    odd.tick(1.0 / 60.0);
    assert_eq!(odd.line_for_test(), "first");
}

#[test]
fn a_song_with_one_version_has_no_chip() {
    let mut ui = open_player(&Settings::default(), "Song C");
    ui.toggle_lyrics();
    let req = ui.take_lyrics_request().unwrap();
    ui.set_lyrics(&req.key, Some(versions().remove(0)));
    ui.set_lyric_versions(&req.key, versions().into_iter().take(1).collect());
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.lyric_version_count(), 0);
    assert_ne!(ui.hit(W / 2.0 + 424.0 / 2.0 - 64.0 - 39.0, TOP + 39.0), Hit::LyricsVersion);
}

#[test]
fn the_wheel_over_the_open_player_changes_the_volume_five_percent_a_notch() {
    let mut ui = open_player(&Settings::default(), "Song A");
    ui.set_volume(0.5);
    assert!(ui.wheel_volume(2.0));
    assert!((ui.take_volume_request().unwrap() - 0.6).abs() < 1e-4);
    assert!(ui.wheel_volume(-30.0), "one turn counts at most ten notches");
    assert!((ui.take_volume_request().unwrap() - 0.1).abs() < 1e-4);
    assert!(ui.wheel_volume(-30.0));
    assert_eq!(ui.take_volume_request(), Some(0.0), "not below nothing");
}

#[test]
fn the_gestures_can_be_switched_off_and_leave_the_lyrics_wheel_alone() {
    let mut off = Settings::default();
    off.gestures = false;
    let mut ui = open_player(&off, "Song A");
    assert!(!ui.wheel_volume(1.0));
    assert!(!ui.gesture_at(W / 2.0, TOP + 20.0));
    assert!(ui.take_volume_request().is_none());
    // on: a click on the island counts, one away from it does not
    let mut on = open_player(&Settings::default(), "Song A");
    assert!(on.gesture_at(W / 2.0, TOP + 20.0));
    assert!(!on.gesture_at(5.0, 600.0));
    // in the lyrics view the wheel scrolls the words, not the volume
    on.toggle_lyrics();
    let req = on.take_lyrics_request().unwrap();
    on.set_lyrics(&req.key, Some(versions().remove(0)));
    for _ in 0..60 {
        on.tick(1.0 / 60.0);
    }
    assert!(!on.wheel_volume(1.0));
}

#[test]
fn the_setting_is_kept_in_the_file() {
    let mut s = Settings::default();
    assert!(s.gestures);
    s.gestures = false;
    assert!(!Settings::parse(&s.to_text()).gestures);
    assert!(Settings::parse("notifications = yes\n").gestures, "an old file has them on");
}
