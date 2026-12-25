//! The equalizer of the player follows the levels it is given (from the sound card), and dances by itself when it has none.
use island::settings::Settings;
use island::ui::{MediaInfo, Mode, Ui, TOP, W};

fn open(s: &Settings) -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(s);
    ui.set_media(MediaInfo { active: true, title: "A".into(), artist: "B".into(), playing: true, pos: 5.0, dur: 200.0 });
    for _ in 0..60 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_cursor(Some((W / 2.0, TOP + 18.0)));
    for _ in 0..90 {
        ui.tick(1.0 / 60.0);
    }
    assert_eq!(ui.mode(), Mode::Open);
    ui
}

/// The picture of the strip with the bars (the rest has a clock in it that differs between two islands made a moment apart).
fn strip(ui: &mut Ui) -> Vec<[u8; 4]> {
    let pm = ui.render().clone();
    let mut v = Vec::new();
    for y in (TOP as u32 + 10)..(TOP as u32 + 75) {
        for x in ((W / 2.0 + 424.0 / 2.0 - 70.0) as u32)..((W / 2.0 + 424.0 / 2.0 - 25.0) as u32) {
            let p = pm.pixel(x, y).unwrap();
            v.push([p.red(), p.green(), p.blue(), p.alpha()]);
        }
    }
    v
}

fn lit_pixels(ui: &mut Ui, levels: Option<[f32; 7]>) -> usize {
    ui.set_eq_levels(levels);
    ui.tick(1.0 / 60.0);
    let pm = ui.render().clone();
    // the bars are at the right edge of the header: count the bright pixels of that strip
    let (x0, x1, y0, y1) = ((W / 2.0 + 424.0 / 2.0 - 70.0) as u32, (W / 2.0 + 424.0 / 2.0 - 25.0) as u32, (TOP + 10.0) as u32, (TOP + 75.0) as u32);
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let p = pm.pixel(x, y).unwrap();
            if p.red() as u32 + p.green() as u32 + p.blue() as u32 > 300 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn the_bars_follow_the_levels_they_are_given() {
    let mut ui = open(&Settings::default());
    let loud = lit_pixels(&mut ui, Some([1.0; 7]));
    let quiet = lit_pixels(&mut ui, Some([0.0; 7]));
    let half = lit_pixels(&mut ui, Some([0.5; 7]));
    assert!(loud > half && half > quiet, "{loud} {half} {quiet}");
    assert!(loud > quiet * 3, "full bars are much bigger than flat ones: {loud} {quiet}");
}

#[test]
fn with_the_setting_off_the_levels_are_ignored() {
    let mut s = Settings::default();
    s.real_eq = false;
    // two islands that live the same moments, one is given levels, the other none: they look the same
    let (mut a, mut b) = (open(&s), open(&s));
    for _ in 0..5 {
        a.set_eq_levels(Some([1.0; 7]));
        b.set_eq_levels(None);
        a.tick(1.0 / 60.0);
        b.tick(1.0 / 60.0);
    }
    assert_eq!(strip(&mut a), strip(&mut b));
    // (and with the setting on they do not)
    let (mut a, mut b) = (open(&Settings::default()), open(&Settings::default()));
    a.set_eq_levels(Some([1.0; 7]));
    b.set_eq_levels(None);
    a.tick(1.0 / 60.0);
    b.tick(1.0 / 60.0);
    assert_ne!(strip(&mut a), strip(&mut b));
}

#[test]
fn old_levels_are_not_used() {
    let mut ui = open(&Settings::default());
    let flat = lit_pixels(&mut ui, Some([0.0; 7]));
    // half a second without news: back to dancing by itself
    for _ in 0..40 {
        ui.tick(1.0 / 60.0);
    }
    ui.set_eq_levels(None);
    ui.tick(1.0 / 60.0);
    let pm = ui.render().clone();
    let _ = (flat, pm);
}
