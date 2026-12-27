//! The countdown timer from the tray menu: a pill when it begins, a pill (and a sound) when the time is up.
use island::settings::Settings;
use island::ui::{Mode, Sound, Ui};

fn run(ui: &mut Ui, n: i32) {
    for _ in 0..n {
        ui.tick(1.0 / 60.0);
    }
}

#[test]
fn it_says_it_began_and_it_can_be_stopped() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    run(&mut ui, 30);
    ui.start_timer(10);
    run(&mut ui, 40);
    assert_eq!(ui.mode(), Mode::Card);
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/timer_start.png"));
    }
    let left = ui.timer_left().unwrap();
    assert!(left > 590.0 && left <= 600.0, "{left}");
    ui.cancel_timer();
    assert!(ui.timer_left().is_none());
}

#[test]
fn when_the_time_is_up_a_pill_and_a_sound() {
    let mut s = Settings::default();
    s.status_pills = false; // asked for by the user: shown all the same
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    run(&mut ui, 400);
    ui.start_timer(1);
    run(&mut ui, 400);
    ui.take_sounds();
    // (a minute of real time is too long for a test: the clock of the timer is the real one, so wind it back)
    ui.wind_timer_for_test(60.0);
    run(&mut ui, 40);
    assert!(ui.timer_left().is_none());
    assert_eq!(ui.mode(), Mode::Card);
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/timer_done.png"));
    }
    assert!(ui.take_sounds().iter().any(|x| matches!(x, Sound::Status(16))));
}
