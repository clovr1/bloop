//! Rules for single programs' notifications: muted ones are only listed, "longer" ones stay twice as long; the list in Settings comes from the
//! programs that have sent something.
use island::panel::{Act, Id, Panel};
use island::settings::{AppRule, Settings};
use island::ui::{Mode, NotifData, Ui};

fn note(app: &str, n: u32) -> NotifData {
    NotifData { app: app.into(), aumid: String::new(), title: format!("Hello {n}"), body: "text".into(), icon: None }
}

fn secs(ui: &mut Ui, s: f32) {
    for _ in 0..(s * 60.0) as i32 {
        ui.tick(1.0 / 60.0);
    }
}

fn ui_with(rules: &[(&str, AppRule)]) -> Ui {
    let mut s = Settings::default();
    s.card_secs = 3;
    s.app_rules = rules.iter().map(|(n, r)| (n.to_string(), *r)).collect();
    let mut ui = Ui::new(1.0);
    ui.set_settings(&s);
    secs(&mut ui, 1.0);
    ui
}

#[test]
fn a_muted_program_shows_nothing_but_the_others_do() {
    let mut ui = ui_with(&[("Slack", AppRule::Mute)]);
    ui.push_notification(note("slack", 1)); // (capitals do not matter)
    secs(&mut ui, 0.8);
    assert_ne!(ui.mode(), Mode::Card, "muted");
    ui.push_notification(note("Mail", 2));
    secs(&mut ui, 0.8);
    assert_eq!(ui.mode(), Mode::Card);
}

#[test]
fn a_longer_program_stays_twice_as_long() {
    let stays = |rules: &[(&str, AppRule)]| {
        let mut ui = ui_with(rules);
        ui.push_notification(note("Mail", 1));
        secs(&mut ui, 1.0);
        let mut t = 1.0;
        while ui.mode() == Mode::Card && t < 20.0 {
            secs(&mut ui, 0.25);
            t += 0.25;
        }
        t
    };
    let normal = stays(&[]);
    let long = stays(&[("Mail", AppRule::Long)]);
    assert!(long > normal * 1.6, "{long} vs {normal}");
}

#[test]
fn the_programs_that_sent_something_are_remembered_and_listed() {
    let mut ui = ui_with(&[]);
    ui.push_notification(note("Slack", 1));
    ui.push_notification(note("Mail", 2));
    ui.push_notification(note("slack", 3));
    ui.push_notification(note("Bloop", 4)); // (the island's own messages are not a program to mute)
    let text = ui.take_seen_apps().expect("it changed");
    assert_eq!(text, "Mail\nSlack\n");
    assert!(ui.take_seen_apps().is_none());
    let mut again = ui_with(&[]);
    again.set_seen_apps(&text);
    assert_eq!(again.seen_apps(), vec!["Mail".to_string(), "Slack".to_string()]);
}

#[test]
fn the_list_in_settings_cycles_normal_muted_longer() {
    let mut s = Settings::default();
    s.app_rules = vec![("Zoom".into(), AppRule::Long)];
    let mut p = Panel::new(1.0, s, false, (980, 810));
    p.set_known_apps(vec!["Slack".into(), "Mail".into()]);
    for _ in 0..60 {
        p.tick(1.0 / 60.0);
    }
    p.set_page(2);
    // the list is by name: Mail, Slack, Zoom
    assert!(matches!(p.press(Id::AppRule(0)), Some(Act::Changed(_))));
    assert_eq!(p.s.rule_for("Mail"), AppRule::Mute);
    let _ = p.press(Id::AppRule(0));
    assert_eq!(p.s.rule_for("Mail"), AppRule::Long);
    let _ = p.press(Id::AppRule(0));
    assert_eq!(p.s.rule_for("Mail"), AppRule::Normal);
    assert!(p.s.app_rules.iter().all(|(n, _)| n != "Mail"), "normal is not kept");
    let _ = p.press(Id::AppRule(2));
    assert_eq!(p.s.rule_for("Zoom"), AppRule::Normal, "Zoom went from longer to normal");
    // a row that does not exist does nothing
    assert!(p.press(Id::AppRule(40)).is_none());
}

#[test]
fn the_rules_are_kept_in_the_file_and_odd_ones_are_harmless() {
    let mut s = Settings::default();
    s.set_rule("Slack", AppRule::Mute);
    s.set_rule("My;odd=name", AppRule::Long);
    s.set_rule("", AppRule::Mute);
    let back = Settings::parse(&s.to_text());
    assert_eq!(back, s);
    assert_eq!(back.rule_for("slack"), AppRule::Mute);
    assert_eq!(back.rule_for("Myoddname"), AppRule::Long);
    let odd = Settings::parse("app_rules = =mute;x=banana;;Slack=mute;slack=long;Zed=long=long\n");
    assert_eq!(odd.rule_for("Slack"), AppRule::Mute, "the first one wins");
    assert_eq!(odd.rule_for("x"), AppRule::Normal);
}

#[test]
fn the_page_can_be_drawn_with_the_list() {
    let mut s = Settings::default();
    s.app_rules = vec![("Zoom".into(), AppRule::Long), ("Discord".into(), AppRule::Mute)];
    let mut p = Panel::new(1.0, s, false, (980, 810));
    p.set_known_apps(vec!["Slack".into(), "Mail".into(), "a very long program name that goes on and on and on and on".into()]);
    for _ in 0..90 {
        p.tick(1.0 / 60.0);
    }
    p.set_page(2);
    for _ in 0..60 {
        p.tick(1.0 / 60.0);
    }
    let _ = p.center_of(Id::AppRule(4));
    for _ in 0..60 {
        p.tick(1.0 / 60.0);
    }
    if let Ok(dir) = std::env::var("VOLPNG") {
        let _ = p.render().save_png(format!("{dir}/apps_page.png"));
    }
    assert!(p.render().width() > 100);
}
