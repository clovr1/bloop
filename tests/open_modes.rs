//! How the island opens: quickly by hovering (default), after a longer wait, or only by a click.
use island::settings::Settings;
use island::ui::{Hit, MediaInfo, Mode, Ui, TOP, W};

fn playing(s: &Settings) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    ui.set_media(MediaInfo { active: true, title: "Song".into(), artist: "Artist".into(), playing: true, pos: 5.0, dur: 200.0 });
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    ui
}

fn secs(ui: &mut Ui, s: f32) {
    for _ in 0..(s * 60.0) as i32 {
        ui.tick(1.0 / 60.0);
    }
}

const SPOT: (f32, f32) = (W as f32 / 2.0, TOP + 12.0);

#[test]
fn a_longer_wait_opens_later() {
    let mut s = Settings::default();
    s.open_delay_ms = 600;
    let mut ui = playing(&s);
    ui.set_cursor(Some(SPOT));
    secs(&mut ui, 0.3);
    assert_ne!(ui.mode(), Mode::Open, "not yet");
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Open);
}

#[test]
fn the_default_opens_at_once() {
    let mut ui = playing(&Settings::default());
    ui.set_cursor(Some(SPOT));
    secs(&mut ui, 0.5);
    assert_eq!(ui.mode(), Mode::Open);
}

#[test]
fn click_to_open_ignores_hovering_and_opens_on_a_click() {
    let mut s = Settings::default();
    s.click_open = true;
    let mut ui = playing(&s);
    ui.set_cursor(Some(SPOT));
    secs(&mut ui, 2.0);
    assert_ne!(ui.mode(), Mode::Open, "hovering alone does nothing");
    let r = ui.rect_px();
    let (x, y) = (r.0 + r.2 / 2.0, r.1 + r.3 / 2.0);
    ui.set_cursor(Some((x, y)));
    ui.mouse_down(x, y);
    assert_eq!(ui.mouse_up(x, y), Hit::None, "the click only opens");
    secs(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Open);
    // the mouse leaves: it closes, and hovering is quiet again
    ui.set_cursor(None);
    secs(&mut ui, 1.5);
    assert_ne!(ui.mode(), Mode::Open);
    ui.set_cursor(Some(SPOT));
    secs(&mut ui, 2.0);
    assert_ne!(ui.mode(), Mode::Open);
}
