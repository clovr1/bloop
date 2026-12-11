//! The labels go round Bloop slowly, and stop while the mouse is on one.
use island::panel_ring::{Id, Panel};
use island::settings::Settings;

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
        t += 1.0 / 60.0;
    }
}

#[test]
fn the_ring_turns_and_stops_under_the_mouse() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    run(&mut p, 3.0);
    let a = p.center_of_hot(Id::Nav(0)).expect("label");
    run(&mut p, 8.0);
    let b = p.center_of_hot(Id::Nav(0)).expect("label");
    let moved = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    assert!(moved > 8.0, "the ring turns (moved {moved} px in 8 s)");
    // the mouse on the label: the ring slows to a stop
    let _ = p.mouse_move(b.0, b.1);
    run(&mut p, 1.0);
    let c = p.center_of_hot(Id::Nav(0)).expect("label");
    run(&mut p, 3.0);
    let d = p.center_of_hot(Id::Nav(0)).expect("label");
    let drift = ((c.0 - d.0).powi(2) + (c.1 - d.1).powi(2)).sqrt();
    assert!(drift < 1.5, "it stays put under the mouse (drifted {drift} px)");
}

#[test]
fn no_two_labels_touch_in_any_position_of_the_ring() {
    for size in [(780u32, 640u32), (980, 810), (1500, 950)] {
        let mut p = Panel::new(1.0, Settings::default(), true, size);
        run(&mut p, 2.0);
        for _ in 0..24 {
            run(&mut p, 3.5);
            let pos: Vec<(f32, f32)> = (0..6u8).map(|i| p.center_of_hot(Id::Nav(i)).unwrap()).collect();
            for i in 0..6 {
                for j in i + 1..6 {
                    let (dx, dy) = ((pos[i].0 - pos[j].0).abs(), (pos[i].1 - pos[j].1).abs());
                    assert!(dx > 160.0 || dy > 56.0, "labels {i} and {j} overlap at {size:?}: dx {dx}, dy {dy}");
                }
            }
        }
    }
}
