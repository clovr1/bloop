//! "Ask screen": the waiting pill, the answer card and the short error pill.
use island::settings::Settings;
use island::ui::{Hit, Mode, NotifData, StatusData, Ui, TOP, W};

fn run(ui: &mut Ui, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        ui.tick(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
}

fn mk() -> Ui {
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    ui
}

/// the lowest row (in pixels) of the island, looking down the middle of the screen
fn bottom(ui: &mut Ui) -> usize {
    let img = ui.render().clone();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let x = (W / 2.0) as usize;
    (0..h).rev().find(|&y| img.data()[(y * w + x) * 4 + 3] > 200).unwrap_or(0)
}

fn long_text() -> String {
    "The capital of Australia is Canberra, not Sydney. It was chosen in 1908 as a compromise between Sydney and Melbourne, and it has \
     been the seat of the national government since 1927. Parliament House sits on Capital Hill in the middle of the city, next to \
     a large artificial lake that was named after the architect who planned the city, Walter Burley Griffin, an American."
        .to_string()
}

#[test]
fn the_waiting_pill_stays_until_the_answer_or_a_cancel() {
    let mut ui = mk();
    ui.ask_start();
    run(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card);
    assert!(ui.asking());
    // a slow answer: the ordinary 3.5 seconds of a pill do not end it
    run(&mut ui, 40.0);
    assert_eq!(ui.mode(), Mode::Card, "still waiting after 40 s");
    assert!(ui.asking());
    ui.ask_cancel();
    run(&mut ui, 1.0);
    assert_eq!(ui.mode(), Mode::Idle);
    assert!(!ui.asking());
}

#[test]
fn cancel_does_not_touch_something_else() {
    let mut ui = mk();
    ui.push_status(StatusData::Copied { kind: "Text".into() });
    run(&mut ui, 0.5);
    ui.ask_cancel();
    run(&mut ui, 0.3);
    assert_eq!(ui.mode(), Mode::Card, "the Copied pill is not an Ask pill");
}

#[test]
fn the_answer_card_is_taller_for_more_words_and_never_taller_than_nine_rows() {
    let mut a = mk();
    a.ask_answer("Canberra.", 8.0);
    run(&mut a, 1.0);
    let short = bottom(&mut a);

    let mut b = mk();
    b.ask_answer(&long_text(), 8.0);
    run(&mut b, 1.0);
    let tall = bottom(&mut b);
    assert!(tall > short + 40, "short {short}, tall {tall}");

    let mut c = mk();
    c.ask_answer(&long_text().repeat(6), 8.0);
    run(&mut c, 1.0);
    let capped = bottom(&mut c);
    // 9 rows: 49 + 9 * 17 below the top gap, and it must fit on the canvas
    assert!(capped as f32 <= TOP + 49.0 + 9.0 * 17.0 + 1.0, "capped at {capped}");
    assert!(capped >= tall);
}

#[test]
fn the_answer_can_be_clicked_to_copy_and_says_so() {
    let mut ui = mk();
    ui.ask_answer("Use a semicolon.", 6.0);
    run(&mut ui, 1.0);
    assert_eq!(ui.answer_text().as_deref(), Some("Use a semicolon."));
    ui.set_cursor(Some((W / 2.0, TOP + 20.0)));
    run(&mut ui, 0.2);
    assert_eq!(ui.hit(W / 2.0, TOP + 20.0), Hit::Answer);
    ui.answer_copied();
    run(&mut ui, 0.2);
    assert_eq!(ui.answer_text().as_deref(), Some("Use a semicolon."), "it is still there");
}

#[test]
fn an_answer_stays_while_pointed_at_and_goes_when_not() {
    let mut ui = mk();
    ui.ask_answer("Short.", 3.0);
    ui.set_cursor(Some((W / 2.0, TOP + 20.0)));
    run(&mut ui, 12.0);
    assert_eq!(ui.mode(), Mode::Card, "the mouse is on it");
    ui.set_cursor(None);
    run(&mut ui, 5.0);
    assert_eq!(ui.mode(), Mode::Idle);
    assert_eq!(ui.answer_text(), None);
}

#[test]
fn a_long_answer_stays_long_enough_to_read() {
    let mut ui = mk();
    ui.ask_answer(&long_text(), island::ask::hold_secs(&long_text(), 5));
    run(&mut ui, 10.0);
    assert_eq!(ui.mode(), Mode::Card, "about 55 words need about 13 seconds");
    run(&mut ui, 10.0);
    assert_eq!(ui.mode(), Mode::Idle);
}

#[test]
fn a_message_waits_behind_the_answer_instead_of_replacing_it() {
    let mut ui = mk();
    ui.ask_answer("The answer.", 6.0);
    run(&mut ui, 1.0);
    ui.push_notification(NotifData { app: "Mail".into(), aumid: String::new(), title: "Nova".into(), body: "Build finished".into(), icon: None });
    run(&mut ui, 1.0);
    assert_eq!(ui.answer_text().as_deref(), Some("The answer."), "the answer is still on the card");
    run(&mut ui, 8.0);
    // the answer has gone and the message had its turn
    assert_eq!(ui.answer_text(), None);
}

#[test]
fn the_error_pill_is_a_short_status_pill() {
    let mut ui = mk();
    ui.ask_failed("Add a key in Settings");
    run(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card);
    let b = bottom(&mut ui);
    assert!((b as f32) < TOP + 60.0, "a slim pill, not a card: {b}");
    run(&mut ui, 6.0);
    assert_eq!(ui.mode(), Mode::Idle);
}

#[test]
fn an_answer_replaces_the_waiting_pill() {
    let mut ui = mk();
    ui.ask_start();
    run(&mut ui, 1.0);
    ui.ask_answer("Done.", 5.0);
    run(&mut ui, 0.5);
    assert!(!ui.asking());
    assert_eq!(ui.answer_text().as_deref(), Some("Done."));
}

#[test]
fn answers_are_kept_in_the_list_with_the_notifications_and_clear_removes_them() {
    let mut ui = mk();
    assert!(!ui.has_log());
    ui.ask_answer("Use a semicolon.", 5.0);
    ui.push_notification(NotifData { app: "Mail".into(), aumid: "mail".into(), title: "Nova".into(), body: "Build finished".into(), icon: None });
    run(&mut ui, 0.5);
    assert!(ui.has_log());
    // newest first: the message, then the answer; the answer has its whole text, the message has none
    assert_eq!(ui.home_answer(0), None);
    assert_eq!(ui.home_answer(1).as_deref(), Some("Use a semicolon."));
    // the card has gone, the history stays
    run(&mut ui, 30.0);
    assert_eq!(ui.answer_text(), None);
    assert!(ui.has_log());
    assert_eq!(ui.home_answer(1).as_deref(), Some("Use a semicolon."), "a click on it copies it and does not remove it");
    ui.clear_log();
    run(&mut ui, 1.0);
    assert!(!ui.has_log());
    assert_eq!(ui.home_answer(0), None);
}

#[test]
fn only_the_last_eight_are_kept() {
    let mut ui = mk();
    for i in 0..12 {
        ui.ask_answer(&format!("Answer {i}"), 3.0);
    }
    assert_eq!(ui.home_answer(0).as_deref(), Some("Answer 11"));
    assert_eq!(ui.home_answer(7).as_deref(), Some("Answer 4"));
    assert_eq!(ui.home_answer(8), None);
}

#[test]
fn a_failed_question_is_not_kept() {
    let mut ui = mk();
    ui.ask_failed("No connection");
    assert!(!ui.has_log());
}
