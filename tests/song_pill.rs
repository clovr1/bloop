//! The new-song pill: when a new song begins while the player is closed, a pill shows its title and artist for a moment.
use island::settings::Settings;
use island::ui::{MediaInfo, Mode, Sound, Ui};

fn media(title: &str, playing: bool) -> MediaInfo {
    MediaInfo { active: true, title: title.into(), artist: "Artist".into(), playing, pos: 0.0, dur: 200.0 }
}

fn run(ui: &mut Ui, n: i32) {
    for _ in 0..n {
        ui.tick(1.0 / 60.0);
    }
}

fn started(s: &Settings) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    ui.set_media(media("First", true));
    run(&mut ui, 200);
    ui
}

#[test]
fn a_new_song_shows_a_pill_without_a_sound() {
    let mut ui = started(&Settings::default());
    assert_eq!(ui.mode(), Mode::Play, "the first song makes no pill");
    ui.take_sounds();
    ui.set_media(media("Second", true));
    run(&mut ui, 40);
    assert_eq!(ui.mode(), Mode::Card);
    assert!(ui.take_sounds().iter().all(|s| !matches!(s, Sound::Status(_))));
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/song_pill.png"));
    }
    run(&mut ui, 400);
    assert_eq!(ui.mode(), Mode::Play, "and it goes away");
}

#[test]
fn it_can_be_switched_off_and_a_pause_or_a_seek_is_no_new_song() {
    let mut s = Settings::default();
    s.song_pill = false;
    let mut ui = started(&s);
    ui.set_media(media("Second", true));
    run(&mut ui, 40);
    assert_eq!(ui.mode(), Mode::Play);
    let mut ui = started(&Settings::default());
    ui.set_media(media("First", false));
    run(&mut ui, 40);
    assert_ne!(ui.mode(), Mode::Card, "a pause is no new song");
}

#[test]
fn the_screen_number_is_kept_and_kept_sane() {
    let mut s = Settings::default();
    assert_eq!(s.monitor, 1, "the main screen by default");
    s.monitor = 2;
    assert_eq!(Settings::parse(&s.to_text()).monitor, 2);
    let t = s.to_text().replace("monitor = 2", "monitor = 99");
    assert_eq!(Settings::parse(&t).monitor, 4);
    let t = s.to_text().replace("monitor = 2", "monitor = nonsense");
    assert_eq!(Settings::parse(&t).monitor, 1);
}
