//! The lyrics view with the chip "Version 1/3" and the chip of a move of the words, for a look. `cargo run --release --bin versionchip <folder>`
use island::lyrics::{parse_lrc, Found};
use island::settings::Settings;
use island::ui::{MediaInfo, Ui, TOP, W};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut ui = Ui::new(1.0);
    ui.set_settings(&Settings::default());
    let m = |pos: f64| MediaInfo { active: true, title: "Carry U with a rather long title".into(), artist: "riserayss, SOULIFY".into(), playing: false, pos, dur: 200.0 };
    ui.set_media(m(2.0));
    for _ in 0..60 { ui.tick(1.0 / 60.0); }
    ui.set_cursor(Some((W / 2.0, TOP + 18.0)));
    for _ in 0..60 { ui.tick(1.0 / 60.0); }
    ui.toggle_lyrics();
    let req = ui.take_lyrics_request().unwrap();
    let f = |t: &str| Found { synced: true, lines: parse_lrc(t) };
    let v = vec![f("[00:10.00]first line of the song\n[00:20.00]second line\n[00:30.00]third"), f("[00:12.00]alpha\n[00:22.00]beta"), f("[00:14.00]one\n[00:24.00]two")];
    ui.set_lyrics(&req.key, Some(v[0].clone()));
    ui.set_lyric_versions(&req.key, v);
    ui.set_media(m(15.0));
    for _ in 0..120 { ui.tick(1.0 / 60.0); }
    ui.next_lyric_version();
    ui.nudge_lyrics(3);
    for _ in 0..12 { ui.tick(1.0 / 60.0); }
    ui.render().save_png(format!("{out}/versionchip.png")).unwrap();
}
