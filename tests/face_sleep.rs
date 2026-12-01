//! The resting pill's face: it falls asleep when nothing happens (closed eyes, little z's), and wakes with a start when the mouse moves.
use island::settings::Settings;
use island::ui::{Need, Ui, TOP, W};

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

/// (white pixels in the pill's middle, white pixels to the right of the eyes where the z's and the ! are)
fn whites(ui: &mut Ui) -> (usize, usize) {
    let img = ui.render().clone();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let count = |x0: f32, x1: f32, y0: f32, y1: f32| {
        let mut n = 0;
        for y in y0 as usize..(y1 as usize).min(h) {
            for x in x0 as usize..(x1 as usize).min(w) {
                let p = &img.data()[(y * w + x) * 4..(y * w + x) * 4 + 4];
                if p[3] > 150 && p[0] > 150 && p[1] > 150 && p[2] > 150 {
                    n += 1;
                }
            }
        }
        n
    };
    (count(W / 2.0 - 18.0, W / 2.0 + 18.0, TOP + 4.0, TOP + 34.0), count(W / 2.0 + 19.0, W / 2.0 + 40.0, TOP - 4.0, TOP + 18.0))
}

#[test]
fn it_falls_asleep_after_twenty_seconds_and_wakes_with_a_start() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    run(&mut ui, 3.0);
    let (awake_eyes, awake_side) = whites(&mut ui);
    assert!(awake_eyes > 40, "two open eyes ({awake_eyes})");
    // nothing happens: after twenty seconds the eyes are arcs (fewer white pixels) and z's float
    run(&mut ui, 22.0);
    assert_eq!(ui.need(), Need::Nap, "asleep with its z's floating: the quiet timer for naps");
    let mut z_seen = false;
    let mut asleep_eyes = usize::MAX;
    for _ in 0..40 {
        run(&mut ui, 0.1);
        let (e, side) = whites(&mut ui);
        asleep_eyes = asleep_eyes.min(e);
        z_seen |= side > awake_side + 6;
    }
    assert!(asleep_eyes < awake_eyes, "the eyes are closed ({asleep_eyes} against {awake_eyes})");
    assert!(z_seen, "a z floats beside the eyes");
    // asleep for long: the z's stop and the island dozes
    run(&mut ui, 100.0);
    assert_eq!(ui.need(), Need::Doze, "asleep for long: almost no work");
    // the mouse moves: it wakes, with a start (a small ! beside the eyes), and awake it is not dozing any more
    ui.set_look(Some((300.0, 100.0)));
    ui.set_look(Some((10.0, 10.0)));
    // (the eyes open over half a second, and the ! is at its strongest about half a second in)
    run(&mut ui, 0.55);
    let (_, side) = whites(&mut ui);
    assert!(side > awake_side + 4, "the ! shows ({side})");
    run(&mut ui, 1.5);
    assert!(ui.need() != Need::Doze && ui.need() != Need::Nap, "awake again");
}

#[test]
fn it_does_not_sleep_while_the_mouse_moves() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    for i in 0..40 {
        ui.set_look(Some((100.0 + (i % 7) as f32 * 30.0, 50.0 + (i % 5) as f32 * 20.0)));
        run(&mut ui, 1.0);
    }
    assert!(ui.need() != Need::Nap && ui.need() != Need::Doze, "still awake after 40 s of mouse movement");
}
