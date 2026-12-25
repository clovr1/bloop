//! A middle click on the island plays or pauses the music (the window does it; the island only says when it counts).
use island::settings::Settings;
use island::ui::{MediaInfo, Ui, TOP, W};

#[test]
fn the_middle_click_counts_over_the_island_while_a_song_is_on() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    for _ in 0..30 {
        ui.tick(1.0 / 60.0);
    }
    let spot = (W as f32 / 2.0, TOP + 20.0);
    assert!(!ui.wants_middle_toggle(spot.0, spot.1), "no song, nothing to pause");
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    let r = ui.rect_px();
    assert!(ui.wants_middle_toggle(r.0 + r.2 / 2.0, r.1 + r.3 / 2.0));
    assert!(!ui.wants_middle_toggle(5.0, 300.0), "not away from the island");
}

#[test]
fn the_song_line_is_artist_dash_title() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    assert_eq!(ui.song_line(), None);
    ui.set_media(MediaInfo { active: true, title: " Neon Moon ".into(), artist: "Cigarettes After Sex".into(), playing: true, pos: 5.0, dur: 200.0 });
    assert_eq!(ui.song_line().as_deref(), Some("Cigarettes After Sex - Neon Moon"));
    ui.set_media(MediaInfo { active: true, title: "Podcast 12".into(), artist: "".into(), playing: true, pos: 5.0, dur: 200.0 });
    assert_eq!(ui.song_line().as_deref(), Some("Podcast 12"));
}
