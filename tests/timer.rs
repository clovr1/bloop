//! The focus timer: the time counts down in the pill, and a message says when it is over (and a break follows a Pomodoro).
use island::panel::{Act, Id, Panel};
use island::settings::Settings;
use island::ui::{MediaInfo, Mode, Ui};
use std::time::Duration;

fn calm() -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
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
fn the_time_is_shown_and_runs_down() {
    let mut ui = calm();
    assert!(ui.timer_left().is_none());
    ui.start_timer(90.0, "Timer", None);
    secs(&mut ui, 1.0);
    let left = ui.timer_left().unwrap();
    assert!(left <= 90.0 && left > 85.0, "{left}");
    // (the face is gone: the pill shows the time instead)
    let with = ui.render().clone();
    ui.stop_timer();
    assert!(ui.timer_left().is_none());
    secs(&mut ui, 0.5);
    let without = ui.render().clone();
    assert_ne!(with.data(), without.data());
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = with.save_png(format!("{dir}/timer_idle.png"));
    }
}

#[test]
fn when_it_is_over_a_message_comes_and_a_break_follows_a_pomodoro() {
    let mut ui = calm();
    ui.start_timer(1.0, "Focus", Some((1.0, "Break")));
    secs(&mut ui, 0.5);
    assert_ne!(ui.mode(), Mode::Card);
    std::thread::sleep(Duration::from_millis(1100));
    secs(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card, "focus time is over");
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/timer_done.png"));
    }
    // the break is running now
    assert!(ui.timer_left().is_some());
    secs(&mut ui, 4.0);
    std::thread::sleep(Duration::from_millis(1100));
    secs(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card, "break is over");
    assert!(ui.timer_left().is_none());
}

#[test]
fn it_ends_with_the_status_pills_off_too_and_shows_in_the_music_pill() {
    let mut s = Settings::default();
    s.status_pills = false;
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    ui.set_media(MediaInfo { active: true, title: "A".into(), artist: "B".into(), playing: true, pos: 5.0, dur: 200.0 });
    secs(&mut ui, 1.5);
    assert_eq!(ui.mode(), Mode::Play);
    ui.start_timer(1.0, "Timer", None);
    secs(&mut ui, 0.5);
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/timer_play.png"));
    }
    std::thread::sleep(Duration::from_millis(1100));
    secs(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card);
}

#[test]
fn the_buttons_in_settings_start_and_stop_it() {
    let mut p = Panel::new(1.0, Settings::default(), false, (980, 810));
    for _ in 0..60 {
        p.tick(1.0 / 60.0);
    }
    p.set_page(0);
    assert!(matches!(p.press(Id::TimerStart(2)), Some(Act::Timer(25, 5))));
    assert!(matches!(p.press(Id::TimerStart(0)), Some(Act::Timer(5, 0))));
    assert!(matches!(p.press(Id::TimerStop), Some(Act::TimerStop)));
}
