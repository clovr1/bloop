//! The settings window draws only what moved (the live island on its stage): that must look exactly like drawing everything again.
use island::panel_ring::Panel;
use island::settings::Settings;

#[test]
fn a_partial_picture_equals_a_full_one() {
    let mut p = Panel::new(1.0, Settings::default(), false, (980, 810));
    p.set_page(1);
    for _ in 0..90 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    // (the music is playing in the preview: the equalizer moves, so the next pictures are partial ones)
    for _ in 0..20 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    let partial = p.frame().0.data().to_vec();
    p.invalidate();
    let full = p.frame().0.data().to_vec();
    assert_eq!(partial.len(), full.len());
    let diff = partial.iter().zip(full.iter()).filter(|(a, b)| a != b).count();
    assert_eq!(diff, 0, "{diff} bytes differ between the partial and the full picture");
}

#[test]
fn the_stage_survives_a_resize() {
    let mut p = Panel::new(1.0, Settings::default(), false, (980, 810));
    for _ in 0..30 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    for (w, h) in [(780, 640), (1400, 900), (980, 810)] {
        p.resize(w, h);
        for _ in 0..10 {
            p.tick(1.0 / 60.0);
            let _ = p.frame();
        }
        assert_eq!(p.size_px(), (w, h));
    }
}
