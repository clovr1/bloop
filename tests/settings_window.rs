//! The settings window: what the buttons do, so that nobody gets lost.
use island::panel::{Act, Id, Panel, PAGES};
use island::settings::Settings;

fn panel() -> Panel {
    let mut p = Panel::new(1.0, Settings::default(), false, (980, 810));
    run(&mut p, 1.0);
    p
}

fn run(p: &mut Panel, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        p.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

#[test]
fn a_switch_changes_the_draft_and_save_applies_it() {
    let mut p = panel();
    assert!(!p.dirty());
    p.set_page(1);
    let before = p.s.lyrics_button;
    let act = p.press(Id::Lyrics);
    assert!(matches!(act, Some(Act::Changed(_))));
    assert_ne!(p.s.lyrics_button, before, "the switch flips");
    assert!(p.dirty(), "an unsaved change is noticed");
    match p.press(Id::Save) {
        Some(Act::Save(s, _)) => assert_eq!(s.lyrics_button, !before),
        _ => panic!("Save gives the draft to the window"),
    }
    p.mark_saved();
    assert!(!p.dirty());
}

#[test]
fn discard_puts_everything_back() {
    let mut p = panel();
    p.set_page(1);
    let before = p.s.clone();
    let _ = p.press(Id::Lyrics);
    let _ = p.press(Id::PlayerVolume);
    assert!(p.dirty());
    let _ = p.press(Id::Discard);
    assert!(!p.dirty());
    assert_eq!(p.s, before);
}

#[test]
fn every_setting_can_be_found_and_pressed() {
    // each page's controls are reachable (scrolled into view when needed)
    let ids = [
        (0u8, Id::Autostart),
        (1, Id::Pill),
        (1, Id::PlayerFront),
        (1, Id::Lyrics),
        (1, Id::LyrAnim(1)),
        (1, Id::PlayerVolume),
        (1, Id::RealEq),
        (1, Id::PauseOnCall),
        (1, Id::SongPill),
        (1, Id::Eq),
        (2, Id::Notif),
        (2, Id::Bubble),
        (2, Id::HidePopups),
        (2, Id::CardSecs),
        (2, Id::CopyCodes),
        (2, Id::StatusPills),
        (2, Id::DevicePills),
        (2, Id::PrivacyDots),
        (2, Id::DownloadPill),
        (2, Id::CopiedPill),
        (2, Id::VolumePill),
        (2, Id::CapsPill),
        (2, Id::NumPill),
        (2, Id::BatteryPill),
        (2, Id::LowBattery),
        (2, Id::CallQuiet),
        (2, Id::HideText),
        (2, Id::DndQuiet),
        (2, Id::QuietHours),
        (2, Id::QuietFrom),
        (2, Id::QuietTo),
        (3, Id::MaxOpt(1)),
        (3, Id::ClickOpen),
        (3, Id::OpenDelay),
        (3, Id::PosX),
        (3, Id::Monitor),
        (3, Id::FsHide),
        (3, Id::GameCalm),
        (4, Id::Sounds),
        (4, Id::Volume),
        (4, Id::Mascot),
        (4, Id::Scale),
        (4, Id::Speed),
        (4, Id::CoverLight),
        (3, Id::Shelf),
        (5, Id::CheckUpd),
        (5, Id::CheckNow),
    ];
    let mut p = panel();
    for (page, id) in ids {
        p.set_page(page);
        run(&mut p, 0.6);
        assert!(p.center_of(id).is_some(), "{id:?} cannot be found on page {page}");
    }
}

#[test]
fn tabs_change_the_page_and_show_its_things() {
    let mut p = panel();
    for i in 0..PAGES.len() as u8 {
        let _ = p.press(Id::Nav(i));
        run(&mut p, 0.6);
        // the page is on show: its first control can be found
        let first = [Id::Autostart, Id::Pill, Id::Notif, Id::MaxOpt(0), Id::Sounds, Id::CheckUpd][i as usize];
        assert!(p.center_of_hot(first).is_some(), "page {i} shows {first:?}");
    }
}

#[test]
fn a_slider_follows_the_mouse() {
    let mut p = panel();
    p.set_page(4);
    run(&mut p, 0.6);
    let (x, y) = p.center_of(Id::Scale).unwrap();
    let _ = p.mouse_move(x, y);
    let _ = p.mouse_down(x, y);
    let mid = p.s.scale_pct;
    // drag to the far right: the largest size
    let _ = p.mouse_move(x + 400.0, y);
    assert_eq!(p.s.scale_pct, 140, "all the way right is the biggest");
    let _ = p.mouse_move(x - 400.0, y);
    assert_eq!(p.s.scale_pct, 80, "all the way left is the smallest");
    let _ = p.mouse_up(x - 400.0, y);
    assert_ne!(mid, 80);
    assert!(p.dirty());
}

#[test]
fn quit_asks_first() {
    let mut p = panel();
    assert!(p.press(Id::Quit).is_none(), "the first press only asks");
    assert!(p.center_of_hot(Id::QuitYes).is_some() && p.center_of_hot(Id::QuitNo).is_some());
    assert!(matches!(p.press(Id::QuitYes), Some(Act::Quit)));
    let mut p = panel();
    let _ = p.press(Id::Quit);
    let _ = p.press(Id::QuitNo);
    assert!(p.center_of_hot(Id::QuitYes).is_none(), "No takes the question back");
}

#[test]
fn the_tour_goes_through_four_steps_and_can_be_skipped() {
    let mut p = panel();
    p.start_tour();
    assert_eq!(p.tour_step(), Some(0));
    for want in 1..4u8 {
        let _ = p.press(Id::TourNext);
        assert_eq!(p.tour_step(), Some(want));
    }
    let _ = p.press(Id::TourNext);
    assert_eq!(p.tour_step(), None, "the last step ends it");
    // while the tour is on, the settings do not answer (it is modal)
    p.start_tour();
    run(&mut p, 0.5);
    assert!(p.center_of_hot(Id::Pill).is_none() && p.center_of_hot(Id::Save).is_none());
    let _ = p.press(Id::TourSkip);
    assert_eq!(p.tour_step(), None);
    // "How to use" brings it back
    let _ = p.press(Id::Help);
    assert_eq!(p.tour_step(), Some(0));
}

#[test]
fn the_buttons_on_the_stage_make_the_island_react() {
    let mut p = panel();
    for id in [Id::DemoNotif, Id::DemoStatus, Id::DemoDevice, Id::DemoMic, Id::DemoDownload, Id::DemoCopied] {
        assert!(p.press(id).is_none(), "{id:?} only shows something, it changes no setting");
        run(&mut p, 0.2);
    }
    assert!(!p.dirty(), "showing things never makes a change to save");
    let _ = p.press(Id::DemoMax);
    run(&mut p, 1.0);
    let _ = p.press(Id::DemoNormal);
    run(&mut p, 1.0);
    assert!(!p.dirty());
}

#[test]
fn the_window_can_be_small_and_big() {
    let mut p = panel();
    p.set_page(1);
    let _ = p.press(Id::Lyrics); // (Save only answers when there is something to save)
    for (w, h) in [(860u32, 640u32), (980, 810), (1400, 900)] {
        p.resize(w, h);
        run(&mut p, 0.3);
        let (pm, _) = p.frame();
        assert_eq!((pm.width(), pm.height()), (w, h));
        assert!(p.center_of_hot(Id::Save).is_some(), "Save is on show at {w}x{h}");
    }
}

#[test]
fn nothing_moves_when_nothing_happens() {
    let mut p = panel();
    run(&mut p, 3.0);
    let _ = p.frame();
    // the picture is only sent again when something changed
    let (_, rects) = p.frame();
    assert!(rects.is_empty() || p.frame_ms().is_some());
}

#[test]
fn the_look_of_the_island_is_chosen_and_the_lyrics_style_too() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.set_page(4);
    assert_eq!(p.s.theme, 0, "the island starts black");
    // pressing a look picks it: a change that waits for Save
    let _ = p.press(Id::Look(2));
    assert_eq!(p.s.theme, 2);
    assert!(p.dirty());
    assert!(p.press(Id::Look(2)).is_none(), "the same look again changes nothing");
    let _ = p.press(Id::Look(5));
    assert_eq!(p.s.theme, 5);
    let _ = p.press(Id::Look(0));
    assert_eq!(p.s.theme, 0);
    // (the page shows them all, moving, and hovering says what a look is)
    let _ = p.mouse_move(1.0, 1.0);
    p.set_page(4);
    p.render();
    p.set_page(1);
    let _ = p.press(Id::LyrAnim(1));
    assert_eq!(p.s.lyrics_anim, 1);
    let _ = p.press(Id::LyrAnim(2));
    assert_eq!(p.s.lyrics_anim, 2);
    let mut s = p.s.clone();
    s.theme = 3;
    let text = s.to_text();
    assert!(text.contains("lyrics_style = 2") && text.contains("theme = 3"), "{text}");
    assert_eq!(Settings::parse(&text), s);
    // a settings file of an older version (it had karaoke as lyrics_anim = 1 or 3) is read as the smooth style
    assert_eq!(Settings::parse("lyrics_anim = 3\ntheme = 0").lyrics_anim, 0);
    // a look this build does not know is black
    assert_eq!(Settings::parse("theme = 77").theme, 0);
}

/// While only the island on the stage moves, only the stage is redrawn: the picture must be the very one a full redraw gives.
#[test]
fn redrawing_only_the_stage_gives_the_same_picture_as_redrawing_everything() {
    let mut p = Panel::new(1.0, Settings::default(), true, (980, 810));
    p.set_page(1);
    for _ in 0..240 {
        p.tick(1.0 / 60.0);
        let _ = p.frame();
    }
    for _ in 0..30 {
        p.tick(1.0 / 60.0);
        let quick = p.frame().0.data().to_vec();
        let full = p.render().data().to_vec();
        if quick != full {
            let w = 980usize * 4;
            let rows: Vec<usize> = (0..quick.len() / w).filter(|r| quick[r * w..(r + 1) * w] != full[r * w..(r + 1) * w]).collect();
            panic!("the stage-only picture differs from a full redraw in rows {:?}..{:?}", rows.first(), rows.last());
        }
    }
}
