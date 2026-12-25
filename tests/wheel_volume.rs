//! The mouse wheel over the player's volume slider is the volume (5 % a notch); anywhere else it still turns the page.
use island::settings::Settings;
use island::ui::{Hit, MediaInfo, Mode, Ui, TOP, W};

fn open() -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    ui.set_volume(0.5);
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((W as f32 / 2.0, TOP + 20.0)));
    for _ in 0..80 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Open);
    ui
}

fn find_volume(ui: &Ui) -> (f32, f32) {
    let r = ui.rect_px();
    for y in (r.1 as i32..(r.1 + r.3) as i32).step_by(2) {
        for x in (r.0 as i32..(r.0 + r.2) as i32).step_by(4) {
            if matches!(ui.hit(x as f32, y as f32), Hit::Volume(_)) {
                return (x as f32, y as f32);
            }
        }
    }
    panic!("no volume slider");
}

#[test]
fn the_wheel_over_the_slider_changes_the_volume() {
    let mut ui = open();
    let (x, y) = find_volume(&ui);
    ui.set_cursor(Some((x, y)));
    ui.wheel(2.0);
    let v = ui.take_volume_request().expect("a volume was asked for");
    assert!((v - 0.6).abs() < 0.001, "{v}");
    assert_eq!(ui.page_target(), 0, "the page did not turn");
    ui.wheel(-20.0);
    assert_eq!(ui.take_volume_request(), Some(0.0));
}

#[test]
fn the_wheel_elsewhere_turns_the_page() {
    let mut ui = open();
    let r = ui.rect_px();
    ui.set_cursor(Some((r.0 + 100.0, r.1 + 30.0)));
    ui.wheel(-1.0);
    assert!(ui.take_volume_request().is_none());
    assert_eq!(ui.page_target(), 1);
}

#[test]
fn the_speaker_mutes_and_unmutes() {
    let mut ui = open();
    let r = ui.rect_px();
    let mut spot = None;
    'f: for y in (r.1 as i32..(r.1 + r.3) as i32).step_by(2) {
        for x in (r.0 as i32..(r.0 + r.2) as i32).step_by(2) {
            if ui.hit(x as f32, y as f32) == Hit::Mute {
                spot = Some((x as f32, y as f32));
                break 'f;
            }
        }
    }
    let (x, y) = spot.expect("the speaker can be pressed");
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::Mute);
    assert_eq!(ui.take_volume_request(), Some(0.0));
    ui.mouse_down(x, y);
    ui.mouse_up(x, y);
    let back = ui.take_volume_request().expect("and back");
    assert!((back - 0.5).abs() < 0.001, "{back}");
}

#[test]
fn the_wheel_over_the_progress_bar_winds_the_song() {
    let mut ui = open();
    let r = ui.rect_px();
    let mut spot = None;
    'f: for y in (r.1 as i32..(r.1 + r.3) as i32).step_by(2) {
        for x in (r.0 as i32..(r.0 + r.2) as i32).step_by(2) {
            if matches!(ui.hit(x as f32, y as f32), Hit::Seek(_)) {
                spot = Some((x as f32, y as f32));
                break 'f;
            }
        }
    }
    let (x, y) = spot.expect("a progress bar");
    ui.set_cursor(Some((x, y)));
    ui.wheel(2.0);
    let t = ui.take_seek_request().expect("a place was asked for");
    assert!((t - (ui.position() + 10.0)).abs() < 1.0, "{t}");
    ui.wheel(-100.0);
    assert_eq!(ui.take_seek_request(), Some(0.0));
}
