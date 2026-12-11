//! Real mouse clicks (move, press, release, with pictures drawn in between) on every label, tab and button.
use island::panel_ring::{Act, Id, Panel};
use island::settings::Settings;

fn wait_card(p: &mut Panel) {
    // (a demonstration in the island puts the card away for a few seconds)
    let mut n = 0;
    while !p.card_visible() && n < 60 {
        settle(p, 0.2);
        n += 1;
    }
    settle(p, 0.5);
}

fn settle(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
        t += 1.0 / 60.0;
    }
}

fn click(p: &mut Panel, x: f32, y: f32) -> Option<Act> {
    let _ = p.mouse_move(x, y);
    settle(p, 0.05);
    let d = p.mouse_down(x, y);
    settle(p, 0.05);
    let u = p.mouse_up(x, y);
    d.or(u)
}

#[test]
fn every_button_works_with_a_real_mouse_click() {
    for size in [(780u32, 640u32), (1100, 800)] {
        let mut p = Panel::new(1.0, Settings::default(), true, size);
        settle(&mut p, 2.0);
        for page in 0..6u8 {
            // press the label
            p.render();
            let (x, y) = p.center_of(Id::Nav(page)).unwrap_or_else(|| panic!("label {page} has a place at {size:?}"));
            click(&mut p, x, y);
            settle(&mut p, 1.3);
            p.render();
            assert!(p.center_of(Id::Close).is_some(), "the way back is there after opening page {page} at {size:?}");
            // every tab and every round button
            for g in 0..4u8 {
                p.render();
                if let Some((gx, gy)) = p.center_of_hot(Id::Group(g)) {
                    click(&mut p, gx, gy);
                    settle(&mut p, 0.9);
                    p.render();
                }
                // the things of the group
                for id in [Id::Pill, Id::Lyrics, Id::PlayerVolume, Id::Eq, Id::Notif, Id::Bubble, Id::StatusPills, Id::DevicePills, Id::DownloadPill, Id::CopiedPill, Id::PrivacyDots, Id::DndQuiet, Id::FsHide, Id::GameCalm, Id::Sounds, Id::Mascot, Id::Autostart, Id::CheckUpd] {
                    if let Some((ix, iy)) = p.center_of_hot(id) {
                        let before = p.s.clone();
                        let act = click(&mut p, ix, iy);
                        settle(&mut p, 0.1);
                        wait_card(&mut p);
                        let changed = matches!(act, Some(Act::Changed(_))) || p.dirty();
                        assert!(changed, "{id:?} on page {page} group {g} at {size:?} did not react (before {:?})", before.sounds);
                        // and back, so the next one starts the same
                        click(&mut p, ix, iy);
                        settle(&mut p, 0.1);
                        wait_card(&mut p);
                        p.render();
                    }
                }
            }
            // back
            p.render();
            let (bx, by) = p.center_of_hot(Id::Close).unwrap_or_else(|| panic!("back on page {page} at {size:?}"));
            click(&mut p, bx, by);
            settle(&mut p, 1.0);
            p.render();
            assert!(p.center_of_hot(Id::Nav(page)).is_some(), "labels are pressable again after going back (page {page}, {size:?})");
        }
    }
}
