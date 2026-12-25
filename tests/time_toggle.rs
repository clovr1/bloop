//! A click on the time at the right end of the progress bar switches it between "what is left" and "how long the song is".
use island::settings::Settings;
use island::ui::{Hit, MediaInfo, Mode, Ui, TOP, W};

#[test]
fn the_time_switches_between_left_and_total() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    for _ in 0..80 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Open);
    let r = ui.rect_px();
    let mut spot = None;
    'f: for y in (r.1 as i32..(r.1 + r.3) as i32).step_by(2) {
        for x in (r.0 as i32..(r.0 + r.2) as i32).step_by(2) {
            if ui.hit(x as f32, y as f32) == Hit::TimeToggle {
                spot = Some((x as f32, y as f32));
                break 'f;
            }
        }
    }
    let (x, y) = spot.expect("the time can be clicked");
    assert!(x > r.0 + r.2 * 0.7, "it is at the right end");
    assert!(!ui.shows_total_time());
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::TimeToggle);
    assert!(ui.shows_total_time());
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = ui.render().save_png(format!("{dir}/time_total.png"));
    }
    ui.mouse_down(x, y);
    ui.mouse_up(x, y);
    assert!(!ui.shows_total_time());
}
