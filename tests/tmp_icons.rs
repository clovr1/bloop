use island::settings::Settings;
use island::ui::Ui;
#[test]
fn icons() {
    let mut ui = Ui::new(2.0); ui.set_settings(&Settings::default());
    for _ in 0..30 { ui.tick(1.0/60.0); }
    ui.shelf_add(vec!["/tmp/a.txt".into(), "/tmp/b.zip".into(), "/tmp/c.pdf".into(), "/tmp/d.mp3".into(), "/tmp/main.rs".into(), "/tmp/Makefile".into(), "/tmp".into(), "/tmp/n.docx".into()]);
    for _ in 0..140 { ui.tick(1.0/60.0); }
    let _ = ui.render().save_png(format!("{}/icons.png", std::env::var("VOLPNG").unwrap()));
}
