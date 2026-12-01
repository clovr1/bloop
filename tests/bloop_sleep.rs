//! Bloop (the pill in the settings window) falls asleep when the mouse is still for 20 seconds, and wakes with a start when it moves.
use island::panel::Panel;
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
