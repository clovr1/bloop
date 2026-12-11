//! Bloop (the pill in the settings window) falls asleep when the mouse is still for 20 seconds, and wakes with a start when it moves.
use island::panel_ring::Panel;
use island::settings::Settings;

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

/// How many pixels of a region differ between two pictures.
fn diff(a: &tiny_skia::Pixmap, b: &tiny_skia::Pixmap, x0: u32, y0: u32, w: u32, h: u32) -> usize {
    let mut n = 0;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let i = ((y * a.width() + x) * 4) as usize;
            if a.data()[i..i + 3] != b.data()[i..i + 3] {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn he_sleeps_when_the_mouse_is_still_and_wakes_when_it_moves() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 3.0);
    p.mouse_move(700.0, 300.0);
    run(&mut p, 1.0);
    let awake = p.render().clone();
    run(&mut p, 24.0);
    let asleep = p.render().clone();
    // (his place: the middle of the window, a little below the island)
    assert!(diff(&awake, &asleep, 400, 420, 180, 120) > 150, "his face changes when he falls asleep");
    // the mouse moves: he wakes with a start (the "!" shows), and a moment later he is awake again
    p.mouse_move(710.0, 310.0);
    run(&mut p, 0.2);
    let start = p.render().clone();
    assert!(diff(&asleep, &start, 400, 420, 180, 120) > 100, "he wakes with a start");
    run(&mut p, 2.0);
    let again = p.render().clone();
    assert!(diff(&start, &again, 400, 420, 180, 120) > 100, "the start passes");
}

#[test]
fn he_does_not_sleep_while_the_mouse_moves() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 2.0);
    for i in 0..60 {
        p.mouse_move(600.0 + (i % 2) as f32 * 8.0, 300.0);
        run(&mut p, 0.5);
    }
    // 30 seconds of a moving mouse: no closed eyes (the picture matches one from a moment ago in the face's rows, up to the blink and the look)
    let a = p.render().clone();
    run(&mut p, 0.05);
    let b = p.render().clone();
    assert!(diff(&a, &b, 400, 420, 180, 120) < 400, "still awake");
}

#[test]
fn a_mouse_outside_the_window_is_not_followed() {
    // (the window does not hear about a mouse that is outside it: after it leaves, his eyes go their own way whatever the mouse does)
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 2.0);
    p.mouse_move(100.0, 400.0);
    run(&mut p, 1.0);
    p.leave();
    run(&mut p, 5.0);
    let a = p.render().clone();
    let mut q = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut q, 2.0);
    q.mouse_move(900.0, 400.0);
    run(&mut q, 1.0);
    q.leave();
    run(&mut q, 5.0);
    let b = q.render().clone();
    // (where the mouse left does not decide where he looks afterwards)
    assert!(diff(&a, &b, 400, 420, 180, 120) < 30, "he does not follow where the mouse went");
}

#[test]
fn with_no_mouse_about_he_looks_around_by_himself() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 3.0);
    let mut pics = Vec::new();
    for _ in 0..6 {
        run(&mut p, 2.4);
        pics.push(p.render().clone());
    }
    let moved = pics.windows(2).filter(|w| diff(&w[0], &w[1], 400, 420, 180, 120) > 40).count();
    assert!(moved >= 2, "his eyes wander now and then while nobody is about ({moved} glances)");
}
