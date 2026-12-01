//! Ctrl and the mouse wheel over the lyrics move one song's words earlier or later, and the move is remembered for that song.
use island::lyrics::{parse_lrc, Found};
use island::settings::Settings;
use island::ui::{MediaInfo, Ui, TOP, W};

fn open_lyrics(scale: f32, title: &str, pos: f64) -> Ui {
    let mut ui = Ui::new(scale);
    ui.set_settings(&Settings::default());
    let media = |pos: f64| MediaInfo { active: true, title: title.into(), artist: "Someone".into(), playing: false, pos, dur: 200.0 };
    ui.set_media(media(2.0));
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((W / 2.0 * scale, (TOP + 18.0) * scale)));
    for _ in 0..40 {
        ui.tick(1.0 / 60.0);
    }
    ui.toggle_lyrics();
    let req = ui.take_lyrics_request().unwrap();
    ui.set_lyrics(&req.key, Some(Found { synced: true, lines: parse_lrc("[00:10.00]first line\n[00:20.00]second line\n[00:30.00]third line") }));
    ui.set_media(media(pos));
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui
}

#[test]
fn the_wheel_moves_the_words_of_that_song_only_and_it_is_remembered() {
    let mut ui = open_lyrics(1.0, "Song A", 19.0);
    let line = |ui: &mut Ui| {
        ui.tick(1.0 / 60.0);
        ui.line_for_test()
    };
    let before = line(&mut ui);
    assert_eq!(before, "first line", "just before the second line");
    // the wheel moves the words earlier by a tenth of a second a notch: the song is at 19.0 s, the setting's own move is -0.7 s and the second line starts
    // at 20.0 s, so 18 notches (+1.8 s) light it
    // (one turn of the wheel counts at most ten notches)
    assert!(ui.wheel_nudge(10.0), "the lyrics are on show");
    assert!(ui.wheel_nudge(8.0));
    assert_eq!(line(&mut ui), "second line", "the words moved earlier");
    // kept: written out as text, and read back by another run
    let text = ui.take_lyric_offsets().expect("it changed");
    assert!(text.contains("Song A|Someone") && text.starts_with("1.8"), "{text}");
    let mut again = open_lyrics(1.0, "Song A", 19.0);
    again.set_lyric_offsets(&text);
    again.tick(1.0 / 60.0);
    assert_eq!(again.line_for_test(), "second line", "remembered");
    // another song is not moved
    let mut other = open_lyrics(1.0, "Song B", 19.0);
    other.set_lyric_offsets(&text);
    other.tick(1.0 / 60.0);
    assert_eq!(other.line_for_test(), "first line", "only that song is moved");
    // the middle button puts it back
    ui.nudge_lyrics(0);
    assert_eq!(line(&mut ui), "first line");
    assert_eq!(ui.take_lyric_offsets().as_deref(), Some(""));
}
