//! The Quit button in the top bar: one press asks, only "Yes" quits, anything else puts the question away.
use island::panel_ring::{Act, Id, Panel};
use island::settings::Settings;

fn panel() -> Panel {
    Panel::new(1.0, Settings::default(), true, (980, 810))
}

fn quits(a: Option<Act>) -> bool {
    matches!(a, Some(Act::Quit))
}

#[test]
fn quit_asks_first() {
    let mut p = panel();
    p.render();
    // a first press does not quit: it asks
    assert!(!quits(p.press(Id::QuitTop)), "the first press only asks");
    p.render();
    assert!(p.center_of_hot(Id::QuitYes).is_some() && p.center_of_hot(Id::QuitNo).is_some(), "the question has its two answers");
    assert!(p.center_of_hot(Id::QuitTop).is_none(), "the button is replaced by the question");
    // "Yes" quits
    assert!(quits(p.press(Id::QuitYes)));
}

#[test]
fn cancel_and_other_presses_put_the_question_away() {
    let mut p = panel();
    p.render();
    p.press(Id::QuitTop);
    p.render();
    assert!(!quits(p.press(Id::QuitNo)), "cancel does not quit");
    p.render();
    assert!(p.center_of_hot(Id::QuitTop).is_some(), "the button is back");
    // a press anywhere else also puts it away
    p.press(Id::QuitTop);
    p.render();
    let (x, y) = p.center_of_hot(Id::Nav(1)).expect("a label");
    let _ = p.mouse_move(x, y);
    let _ = p.mouse_down(x, y);
    let _ = p.mouse_up(x, y);
    p.render();
    assert!(p.center_of_hot(Id::QuitYes).is_none(), "the question is gone");
}

#[test]
fn the_quit_button_is_there_on_every_page_and_with_unsaved_changes() {
    let mut p = panel();
    for page in 0..6u8 {
        p.set_page(page);
        for _ in 0..90 {
            p.tick(1.0 / 60.0);
            let _ = p.frame();
        }
        p.render();
        assert!(p.center_of_hot(Id::QuitTop).is_some(), "Quit is on show on page {page}");
    }
    let _ = p.press(Id::Notif);
    p.render();
    assert!(p.dirty());
    assert!(p.center_of_hot(Id::QuitTop).is_some(), "and with unsaved changes");
}
