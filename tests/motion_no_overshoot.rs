//! The island's shell is one shape that flows from one mode to the next: it never goes past where it is going and comes back
//! (no overshoot), and it never stalls halfway.

use island::anim::{bezier, Curve, Tween, INOUT3, OUT3, OUT4, SUCK};
use island::settings::Settings;
use island::ui::{MediaInfo, NotifData, Ui};

fn note() -> NotifData {
    NotifData { app: "Dynamic Island".into(), aumid: String::new(), title: "Alex".into(), body: "Are you coming tonight?".into(), icon: None }
}

fn music() -> MediaInfo {
    MediaInfo { active: true, title: "A".into(), artist: "B".into(), playing: true, pos: 5.0, dur: 200.0 }
}

/// width and height of the island at every frame (60 per second) for `secs` seconds
fn record(ui: &mut Ui, secs: f32) -> Vec<(f32, f32)> {
    let mut v = Vec::new();
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        let (_, _, w, h) = ui.rect_px();
        v.push((w, h));
        t += 1.0 / 60.0;
    }
    v
}

/// every value stays between where the shape was and where it ended up
fn assert_between(name: &str, series: &[f32], start: f32, end: f32) {
    let (lo, hi) = (start.min(end) - 0.5, start.max(end) + 0.5);
    for (i, x) in series.iter().enumerate() {
        assert!(*x >= lo && *x <= hi, "{name}: frame {i} is {x}, outside {lo}..{hi} (start {start}, end {end}) - it overshoots");
    }
}

fn check_transition(label: &str, before: (f32, f32), frames: &[(f32, f32)]) {
    let after = *frames.last().unwrap();
    let ws: Vec<f32> = frames.iter().map(|f| f.0).collect();
    let hs: Vec<f32> = frames.iter().map(|f| f.1).collect();
    assert_between(&format!("{label} width"), &ws, before.0, after.0);
    assert_between(&format!("{label} height"), &hs, before.1, after.1);
}

fn settled(ui: &mut Ui, secs: f32) -> (f32, f32) {
    let f = record(ui, secs);
    *f.last().unwrap()
}

#[test]
fn curves_never_leave_zero_to_one() {
    for (name, c) in [("OUT3", OUT3), ("OUT4", OUT4), ("INOUT3", INOUT3), ("SUCK", SUCK)] {
        let mut prev = 0.0;
        for i in 0..=200 {
            let y = bezier(c, i as f32 / 200.0);
            assert!((-0.001..=1.001).contains(&y), "{name} leaves 0..1 at {i}/200: {y}");
            assert!(y >= prev - 0.001, "{name} goes backwards at {i}/200");
            prev = y;
        }
        assert!((bezier(c, 1.0) - 1.0).abs() < 0.01, "{name} does not end at 1");
    }
}

#[test]
fn a_tween_ends_exactly_on_its_target() {
    let mut t = Tween::new(0.0);
    t.go(10.0, 0.0, 0.5, 0.0, Curve(0.215, 0.61, 0.355, 1.0));
    let mut now = 0.0;
    while now < 0.6 {
        t.step(now);
        assert!(t.x <= 10.0 + 1e-3);
        now += 1.0 / 60.0;
    }
    assert!((t.x - 10.0).abs() < 1e-3);
}

#[test]
fn island_does_not_overshoot_between_modes() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    let rest = settled(&mut ui, 1.0);

    // resting pill -> music pill (grows)
    ui.set_media(music());
    let f = record(&mut ui, 1.5);
    check_transition("idle -> music", rest, &f);
    let pill = *f.last().unwrap();

    // music pill -> notification card (grows)
    ui.push_notification(note());
    let f = record(&mut ui, 1.5);
    check_transition("music -> card", pill, &f);
    let card = *f.last().unwrap();
    assert!(card.0 > pill.0 + 20.0, "the card is wider than the pill");

    // card -> back to the music pill (shrinks), after the card has gone by itself
    let f = record(&mut ui, 14.0);
    let back = *f.last().unwrap();
    assert!((back.0 - pill.0).abs() < 1.0, "back to the pill, got {back:?} want {pill:?}");
    // the shrink is one move: find where it starts and check only that stretch
    let start = f.iter().position(|x| (x.0 - card.0).abs() > 0.5).unwrap_or(0);
    let stretch = &f[start.saturating_sub(1)..];
    check_transition("card -> music", card, stretch);
}

#[test]
fn island_never_stalls_while_it_grows() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    settled(&mut ui, 1.0);
    ui.set_media(music());
    let f = record(&mut ui, 1.0);
    // while the width is between 10% and 90% of the move, it changes every single frame
    let (a, b) = (f[0].0, f.last().unwrap().0);
    let moving: Vec<f32> = f.iter().map(|x| x.0).filter(|w| *w > a + 0.1 * (b - a) && *w < a + 0.9 * (b - a)).collect();
    assert!(moving.len() >= 3, "the move is over too fast: {} frames", moving.len());
    for p in moving.windows(2) {
        assert!((p[1] - p[0]).abs() > 1e-3, "the shape stalls mid-move");
    }
}
