//! A program starts using the microphone: first the pill says so ("Microphone  Discord"), and only when that has finished and gone back does the small
//! dot capsule come out beside the island (not both at once).
use island::settings::Settings;
use island::ui::Ui;

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

/// How many orange pixels (the microphone's colour) are in the picture to the left of the island, outside it.
fn orange_left_of_island(ui: &mut Ui) -> usize {
    let (rx, _, _, _) = ui.rect_px();
    let pic = ui.render().clone();
    let (w, h) = (pic.width() as i32, pic.height() as i32);
    let mut n = 0;
    for y in 0..h {
        for x in 0..((rx - 2.0) as i32).clamp(0, w) {
            let i = ((y * w + x) * 4) as usize;
            let (r, g, b, a) = (pic.data()[i], pic.data()[i + 1], pic.data()[i + 2], pic.data()[i + 3]);
            if a > 200 && r > 220 && (120..190).contains(&g) && b < 60 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn the_pill_comes_first_and_the_capsule_after_it() {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    run(&mut ui, 1.0);
    ui.set_privacy(Some("Discord".into()), None, false);
    // the pill is up (about 3.5 s): no capsule beside the island yet
    run(&mut ui, 1.5);
    assert!(ui.is_announcing_privacy_for_test(), "the pill is on show");
    assert_eq!(orange_left_of_island(&mut ui), 0, "no capsule while the pill is up");
    // the pill goes, and then the capsule comes out
    run(&mut ui, 5.0);
    assert!(!ui.is_announcing_privacy_for_test(), "the pill has gone");
    assert!(orange_left_of_island(&mut ui) > 10, "the dot capsule is out after the pill");
    // the use ends: the capsule goes
    ui.set_privacy(None, None, false);
    run(&mut ui, 1.5);
    assert_eq!(orange_left_of_island(&mut ui), 0, "gone with the use");
}

#[test]
fn with_the_pills_switched_off_the_capsule_comes_out_at_once() {
    let mut ui = Ui::new(1.0);
    let mut s = Settings::default();
    s.status_pills = false;
    ui.set_settings(&s);
    run(&mut ui, 1.0);
    ui.set_privacy(Some("Discord".into()), None, false);
    run(&mut ui, 1.4);
    assert!(orange_left_of_island(&mut ui) > 10, "no pill to wait for: the capsule is out at once");
}
