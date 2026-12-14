use island::panel::{Act, Id, Panel};
use island::settings::{MaxMode, Settings};

fn panel() -> Panel {
    Panel::new(1.0, Settings::default(), false, (920, 660))
}

fn changed(a: Option<Act>) -> Option<Settings> {
    match a {
        Some(Act::Changed(s)) => Some(s),
        _ => None,
    }
}

#[test]
fn pages_and_toggle() {
    let mut p = panel();
    p.render();
    p.set_page(1);
    let s = changed(p.press(Id::Pill)).expect("toggle changes the settings");
    assert!(!s.show_music_pill);
    let s = changed(p.press(Id::Pill)).expect("and back");
    assert!(s.show_music_pill);
}

#[test]
fn slider_and_radio() {
    let mut p = panel();
    p.set_page(2);
    // a tank of water: pressing it does NOT move it; the value follows how far the mouse is dragged up or down from where it went down
    let (cx, cy) = p.center_of(Id::CardSecs).expect("the slider");
    let before = p.s.card_secs;
    assert!(p.mouse_down(cx, cy).is_none(), "no jump on press");
    assert_eq!(p.s.card_secs, before);
    let _ = p.mouse_move(cx, cy + 400.0);
    assert_eq!(p.s.card_secs, 2, "dragged far down");
    let _ = p.mouse_move(cx, cy - 400.0);
    assert_eq!(p.s.card_secs, 20, "dragged far up");
    let _ = p.mouse_move(cx, cy);
    assert_eq!(p.s.card_secs, before, "back where it started: the same value");
    let _ = p.mouse_up(cx, cy);
    p.set_page(3);
    let s = changed(p.press(Id::MaxOpt(2))).expect("radio option");
    assert_eq!(s.maximized, MaxMode::Normal);
    // pressing on one thing and releasing on another does nothing
    p.render();
    let _ = p.mouse_down(500.0, 400.0);
    assert!(p.mouse_up(500.0, 20.0).is_none());
}

#[test]
fn preview_buttons_and_quit() {
    let mut p = panel();
    // the preview's own buttons do not change any setting
    assert!(p.press(Id::DemoMax).is_none());
    assert!(p.press(Id::DemoNotif).is_none());
    for _ in 0..120 {
        p.tick(1.0 / 60.0);
    }
    p.render();
    assert!(matches!(p.press(Id::Quit), Some(Act::Quit)));
    p.resize(1400, 900);
    p.render();
    p.resize(700, 460);
    p.wheel(-5.0);
    p.render();
    assert_eq!(p.size_px(), (700, 460));
}

#[test]
fn the_preview_follows_the_settings() {
    let mut p = panel();
    p.set_page(4);
    let before = p.render().data().to_vec();
    let (cx, cy) = p.center_of(Id::Scale).expect("size slider");
    assert!(p.mouse_down(cx, cy).is_none());
    let s = changed(p.mouse_move(cx, cy - 60.0)).expect("size slider");
    let _ = p.mouse_up(cx, cy - 60.0);
    assert!(s.scale_pct != 100);
    for _ in 0..90 {
        p.tick(1.0 / 60.0);
    }
    let after = p.render().data().to_vec();
    assert_ne!(before, after, "the live island looks different");
}

#[test]
fn changes_wait_for_save() {
    let mut p = panel();
    assert!(!p.dirty());
    p.set_page(1);
    let s = changed(p.press(Id::Pill)).expect("edited");
    assert!(!s.show_music_pill);
    assert!(p.dirty(), "an unsaved change");
    // Save hands the draft out and clears the mark once the window says it is applied
    p.render();
    match p.press(Id::Save) {
        Some(Act::Save(s, _)) => assert!(!s.show_music_pill),
        _ => panic!("Save should give the settings out"),
    }
    p.mark_saved();
    assert!(!p.dirty());
    // Discard goes back to what was saved
    let _ = p.press(Id::Pill);
    assert!(p.dirty());
    p.render();
    let _ = p.press(Id::Discard);
    assert!(!p.dirty());
    assert!(!p.s.show_music_pill);
    // the start-with-Windows switch is a draft too
    p.set_page(0);
    let _ = p.press(Id::Autostart);
    assert!(p.dirty());
}

#[test]
fn the_pictures_of_letters_do_not_grow_without_end() {
    // a size that keeps moving (a lit lyric line that grows) asks for new letters every picture: the kept pictures stay under a few megabytes
    let mut fonts = island::gfx::Fonts::new();
    let mut pm = tiny_skia::Pixmap::new(600, 100).unwrap();
    let mut peak = 0;
    for i in 0..4000 {
        let px = 14.0 + i as f32 * 0.037;
        fonts.draw(&mut pm, island::gfx::Weight::Bold, "Take the long way home with me", 10.0, 50.0, px, [255, 255, 255], 1.0);
        peak = peak.max(fonts.cache_bytes());
    }
    assert!(peak < 3_300_000, "peak {peak} bytes");
}

#[test]
fn ask_screen_page_changes_only_what_it_says() {
    use island::settings::{AskProvider, AskScope};
    let mut p = panel();
    p.render();
    p.set_page(0);
    // off until it is turned on, and the defaults are Gemini / the window in front
    assert!(!p.s.ask_enabled);
    let s = changed(p.press(Id::AskEnabled)).expect("the switch");
    assert!(s.ask_enabled);
    assert_eq!(s.ask_provider, AskProvider::Gemini);
    assert_eq!(s.ask_scope, AskScope::Window);
    let s = changed(p.press(Id::AskProvider(1))).expect("another provider");
    assert_eq!(s.ask_provider, AskProvider::Claude);
    assert!(s.ask_model.is_empty());
    assert!(p.press(Id::AskProvider(1)).is_none(), "the same choice again is no change");
    let s = changed(p.press(Id::AskScope(1))).expect("the whole screen");
    assert_eq!(s.ask_scope, AskScope::Screen);
    assert!(p.press(Id::AskScope(1)).is_none());
    // the key button asks the window for the clipboard, it changes no setting
    assert!(matches!(p.press(Id::AskKey), Some(Act::AskKey(AskProvider::Claude))), "the key is for the provider that is chosen");
    p.set_ask_keys(island::panel::KeyStatus::NotSet, island::panel::KeyStatus::Active);
    p.render();
    // while a key is saved there are two more buttons: check it and remove it (each for the provider that is chosen)
    assert!(matches!(p.press(Id::AskKeyCheck), Some(Act::AskKeyCheck(AskProvider::Claude))));
    assert!(matches!(p.press(Id::AskKeyDelete), Some(Act::AskKeyDelete(AskProvider::Claude))));
    // the old things on the General page still work
    let s = changed(p.press(Id::AskEnabled)).expect("off again");
    assert!(!s.ask_enabled);
    assert!(matches!(p.press(Id::Quit), Some(Act::Quit)));
}

#[test]
fn ask_screen_controls_can_be_found_by_pointing_at_them() {
    let mut p = panel();
    for id in [Id::Autostart, Id::AskEnabled, Id::AskProvider(0), Id::AskProvider(1), Id::AskScope(0), Id::AskScope(1), Id::AskKey] {
        assert!(p.center_of(id).is_some(), "{id:?} is on show somewhere");
    }
}

#[test]
fn the_shortcut_can_be_changed_by_pressing_the_new_keys() {
    let mut p = panel();
    p.render();
    p.set_page(0);
    assert_eq!(p.s.ask_hotkey, "Ctrl+Alt+Space");
    // keys do nothing until the button was pressed
    assert!(p.key_down(b'B' as u32, true, true, false).is_none());
    assert!(!p.capturing_keys());
    assert!(p.press(Id::AskHotkey).is_none(), "the button only starts the wait");
    assert!(p.capturing_keys());
    // a modifier on its own, and a key without a modifier, are not a shortcut: the wait goes on
    assert!(p.key_down(0x11, true, false, false).is_none());
    assert!(p.key_down(b'B' as u32, false, false, false).is_none());
    assert!(p.capturing_keys());
    assert_eq!(p.s.ask_hotkey, "Ctrl+Alt+Space");
    // a real one
    let s = changed(p.key_down(b'B' as u32, true, true, false)).expect("a new shortcut");
    assert_eq!(s.ask_hotkey, "Ctrl+Alt+B");
    assert!(!p.capturing_keys());
    // Esc gives up
    let _ = p.press(Id::AskHotkey);
    assert!(p.key_down(0x1B, false, false, false).is_none());
    assert!(!p.capturing_keys());
    assert_eq!(p.s.ask_hotkey, "Ctrl+Alt+B");
    // pressing something else ends the wait too
    let _ = p.press(Id::AskHotkey);
    assert!(p.capturing_keys());
    let _ = p.press(Id::AskScope(1));
    assert!(!p.capturing_keys());
}
