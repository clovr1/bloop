use island::settings::Settings;
use island::ui::{Env, MediaInfo, Mode, Ui};

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn playing() -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui.set_media(MediaInfo { active: true, title: "A".into(), artist: "B".into(), playing: true, pos: 5.0, dur: 200.0 });
    run(&mut ui, 1.0);
    ui
}

fn open(ui: &mut Ui) {
    ui.set_cursor(Some((235.0, 20.0)));
    run(ui, 2.0);
    assert_eq!(ui.mode(), Mode::Open);
}

#[test]
fn an_open_player_does_not_change_shape_when_another_window_is_maximized() {
    let mut ui = playing();
    open(&mut ui);
    let (_, y0, w0, _) = ui.rect_px();
    assert!((w0 - 400.0).abs() < 1.0 && y0 > 2.0, "floating: 400 wide with a gap above ({w0}, {y0})");
    ui.set_env(Env { maximized: true, ..Env::default() });
    run(&mut ui, 2.0);
    let (_, y1, w1, _) = ui.rect_px();
    assert_eq!(ui.mode(), Mode::Open);
    assert!((w1 - w0).abs() < 0.5 && (y1 - y0).abs() < 0.5, "it stays as it was opened ({w1}, {y1})");
    // closed, it follows the maximized window again (a slim notch hanging from the top edge)
    ui.set_cursor(None);
    run(&mut ui, 4.0);
    let (_, y2, w2, _) = ui.rect_px();
    assert!(w2 < 200.0 && y2 < 1.0, "back to the notch ({w2}, {y2})");
}

#[test]
fn a_player_opened_under_a_maximized_window_stays_attached_when_it_is_restored() {
    let mut ui = playing();
    ui.set_env(Env { maximized: true, ..Env::default() });
    run(&mut ui, 2.0);
    open(&mut ui);
    let (_, y0, w0, _) = ui.rect_px();
    assert!(y0 < 1.0 && (w0 - 424.0).abs() < 1.0, "attached: 424 wide on the top edge ({w0}, {y0})");
    ui.set_env(Env::default());
    run(&mut ui, 2.0);
    let (_, y1, w1, _) = ui.rect_px();
    assert!((w1 - w0).abs() < 0.5 && y1 < 1.0, "unchanged ({w1}, {y1})");
}
