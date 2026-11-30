//! The logo's face in the top bar: it falls asleep when nothing is done, and wakes when the mouse moves.
use island::panel::Panel;
use island::settings::Settings;

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
        t += 1.0 / 60.0;
    }
}

/// The eye part of the logo pill, as pixels (the pill is at x 22..78, y 14..40 in a window of scale 1).
fn eyes(p: &mut Panel) -> Vec<u8> {
    let pm = p.render().clone();
    let w = pm.width() as usize;
    let mut out = Vec::new();
    for y in 18..36usize {
        for x in 50..76usize {
            let o = (y * w + x) * 4;
            out.extend_from_slice(&pm.data()[o..o + 4]);
        }
    }
    out
}

fn bright(v: &[u8]) -> usize {
    v.chunks_exact(4).filter(|c| c[0] > 200 && c[1] > 200).count()
}

#[test]
fn the_logo_sleeps_when_idle_and_wakes_with_the_mouse() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 2.5);
    let awake = eyes(&mut p);
    assert!(bright(&awake) > 20, "two open eyes are bright");
    // nothing done for a long time: the eyes are closed (thin arcs: far fewer bright pixels)
    run(&mut p, 24.0);
    let asleep = eyes(&mut p);
    assert!(bright(&asleep) < bright(&awake) / 2, "the eyes are closed when it sleeps ({} against {})", bright(&asleep), bright(&awake));
    // the mouse moves: it wakes
    let _ = p.mouse_move(300.0, 200.0);
    run(&mut p, 1.5);
    let up = eyes(&mut p);
    assert!(bright(&up) > bright(&asleep), "the eyes are open again");
}

#[test]
fn it_does_not_sleep_while_the_mouse_is_used() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 2.0);
    for i in 0..30 {
        let _ = p.mouse_move(300.0 + i as f32 * 5.0, 300.0);
        run(&mut p, 1.0);
    }
    assert!(bright(&eyes(&mut p)) > 20, "still awake after 30 s of use");
}
