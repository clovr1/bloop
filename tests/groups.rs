//! The pages' small planets: a page's settings come in groups, one card for the open group.
use island::panel_ring::{Act, Id, Panel};
use island::settings::Settings;

fn panel() -> Panel {
    Panel::new(1.0, Settings::default(), false, (980, 810))
}

#[test]
fn a_group_shows_only_its_own_switches() {
    let mut p = panel();
    p.set_page(2);
    p.render();
    p.render();
    // the first group (Cards) has the island switch, the second (Pills) has not
    assert!(p.center_of(Id::Notif).is_some());
    assert!(p.center_of(Id::StatusPills).is_some(), "asking for it brings its group up");
    p.render();
    assert!(p.center_of(Id::Notif).is_some(), "and the other group again");
    // pressing the small planet switches the group
    p.press(Id::Group(1));
    p.render();
    p.render();
    let s = match p.press(Id::StatusPills) {
        Some(Act::Changed(s)) => s,
        _ => panic!("the switch in the second group works"),
    };
    assert!(!s.status_pills);
}

#[test]
fn the_card_closes_and_comes_back() {
    let mut p = panel();
    p.set_page(1);
    p.render();
    p.render();
    p.press(Id::Close);
    p.render();
    p.render();
    // closed: no card, so the switch is not on show until the capsule is pressed again
    p.press(Id::Nav(1));
    p.render();
    p.render();
    assert!(matches!(p.press(Id::Pill), Some(Act::Changed(_))));
}

#[test]
fn every_group_of_every_page_can_be_drawn() {
    for page in 0..6u8 {
        for group in 0..4u8 {
            let mut p = panel();
            p.set_page(page);
            p.press(Id::Group(group));
            for _ in 0..30 {
                p.tick(1.0 / 60.0);
                let _ = p.frame();
            }
            let _ = p.render();
        }
    }
}

#[test]
fn changing_a_setting_shows_it_in_the_island() {
    let mut p = panel();
    p.set_page(3);
    for _ in 0..60 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    let _ = p.render();
    // the "maximized" demo draws a window bar under the island (and takes it away again after a few seconds)
    let before = p.render().data().to_vec();
    assert!(matches!(p.press(Id::MaxOpt(1)), Some(Act::Changed(_))));
    for _ in 0..20 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    p.render();
    let during = p.render().data().to_vec();
    assert_ne!(before, during, "the island shows what the option does");
    for _ in 0..300 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    let _ = p.render();
}
