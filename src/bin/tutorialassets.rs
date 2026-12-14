//! Draws the pictures for the Ask screen tutorial video from the real Bloop code: the island (as numbered frames, to play back like
//! a movie) and the settings card (as stills), plus where the controls are, so the video's pointer can go to the right place.
//!
//! `cargo run --release --bin tutorialassets -- <folder>`
use island::panel::{Id, KeyStatus, Panel};
use island::settings::Settings;
use island::ui::{NotifData, Ui};
use std::fmt::Write as _;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

const FPS: f32 = 30.0;
/// The island is drawn at twice its size, so it stays sharp in a 1080p video.
const ISLAND_SCALE: f32 = 2.0;
/// The settings window (logical size), drawn at 2x, and the part of it that is the card (logical x, y, w, h).
const WIN: (u32, u32) = (980, 1100);
const PANEL_SCALE: f32 = 2.0;
const CROP: (f32, f32, f32, f32) = (306.0, 480.0, 368.0, 500.0);

fn tick(ui: &mut Ui, secs: f32) {
    ui.tick(secs);
}

fn island() -> Ui {
    let mut ui = Ui::new(ISLAND_SCALE);
    ui.set_settings(&Settings::default());
    ui.set_clock("Monday, 14 December  14:05".into());
    ui
}

fn save(ui: &mut Ui, dir: &str, name: &str, n: usize) {
    ui.render().save_png(format!("{dir}/{name}_{n:04}.png")).unwrap();
}

fn crop(src: &Pixmap, x: f32, y: f32, w: f32, h: f32, scale: f32) -> Pixmap {
    let (cw, ch) = ((w * scale) as u32, (h * scale) as u32);
    let mut out = Pixmap::new(cw, ch).unwrap();
    out.draw_pixmap(-(x * scale) as i32, -(y * scale) as i32, src.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    out
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&out).unwrap();
    let dt = 1.0 / FPS;

    // ---- A: the island while a question is asked: resting, "Reading your screen", the answer, the answer copied (8 s)
    {
        let mut ui = island();
        for n in 0..240usize {
            let t = n as f32 * dt;
            if n == 15 {
                ui.ask_start();
            }
            if n == 105 {
                ui.ask_answer("Canberra. Sydney is the biggest city, but Canberra has been the capital since 1913.", 60.0);
                ui.ask_took(2.4);
            }
            if n == 190 {
                ui.answer_copied();
            }
            let _ = t;
            tick(&mut ui, dt);
            save(&mut ui, &out, "ask", n);
        }
    }

    // ---- B: the home list with the kept answers, then "Clear" (6 s)
    {
        let mut ui = island();
        ui.ask_answer("Canberra. Sydney is the biggest city, but Canberra has been the capital since 1913.", 3.0);
        for _ in 0..(40.0 * FPS) as usize {
            tick(&mut ui, dt);
        }
        ui.ask_answer("The error is a missing semicolon on line 12. Add one after the closing parenthesis.", 3.0);
        for _ in 0..(40.0 * FPS) as usize {
            tick(&mut ui, dt);
        }
        ui.push_notification(NotifData { app: "Mail".into(), aumid: String::new(), title: "Nova".into(), body: "Your build finished: 0 errors".into(), icon: None });
        for _ in 0..(40.0 * FPS) as usize {
            tick(&mut ui, dt);
        }
        for n in 0..180usize {
            if n == 10 {
                ui.set_cursor(Some((ISLAND_SCALE * 235.0, ISLAND_SCALE * 28.0)));
            }
            if n == 110 {
                ui.clear_log();
            }
            if n == 112 {
                ui.set_cursor(Some((ISLAND_SCALE * 235.0, ISLAND_SCALE * 28.0)));
            }
            tick(&mut ui, dt);
            save(&mut ui, &out, "history", n);
        }
    }

    // ---- the settings card, as stills, and where its controls are (as fractions of the still)
    let mut pos = String::from("{\n");
    let mut still = |name: &str, p: &mut Panel, targets: &[(&str, Id)], pos: &mut String| {
        // (drawn a few times while it settles, so a switch that has just moved is really drawn where it ended up)
        for _ in 0..4 {
            for _ in 0..40 {
                p.tick(1.0 / 60.0);
            }
            p.render();
        }
        let full = p.render().clone();
        let c = crop(&full, CROP.0, CROP.1, CROP.2, CROP.3, PANEL_SCALE);
        // the card is the cream part: cut the picture exactly to it (the hint under the window and Bloop's side stay out)
        let (cw, ch) = (c.width() as usize, c.height() as usize);
        let cream = |x: usize, y: usize| {
            let d = &c.data()[(y * cw + x) * 4..];
            d[0] > 220 && d[1] > 210 && d[2] > 190 && (d[0] as i32 - d[2] as i32) < 60
        };
        let rows: Vec<usize> = (0..ch).filter(|&y| (0..cw).filter(|&x| cream(x, y)).count() > cw / 3).collect();
        let cols: Vec<usize> = (0..cw).filter(|&x| (0..ch).filter(|&y| cream(x, y)).count() > ch / 8).collect();
        let (y0, y1) = (*rows.first().unwrap_or(&0), *rows.last().unwrap_or(&(ch - 1)));
        let (x0, x1) = (*cols.first().unwrap_or(&0), *cols.last().unwrap_or(&(cw - 1)));
        let (bw, bh) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
        let card = crop(&c, x0 as f32, y0 as f32, bw, bh, 1.0);
        card.save_png(format!("{out}/panel_{name}.png")).unwrap();
        let _ = writeln!(pos, "  \"{name}_size\": [{bw}, {bh}],");
        for (label, id) in targets {
            if let Some((x, y)) = p.center_of_hot(*id) {
                let fx = (x - CROP.0 * PANEL_SCALE - x0 as f32) / bw;
                let fy = (y - CROP.1 * PANEL_SCALE - y0 as f32) / bh;
                let _ = writeln!(pos, "  \"{name}_{label}\": [{fx:.4}, {fy:.4}],");
            }
        }
    };
    let size = ((WIN.0 as f32 * PANEL_SCALE) as u32, (WIN.1 as f32 * PANEL_SCALE) as u32);
    let new_panel = || Panel::new(PANEL_SCALE, Settings::default(), true, size);

    // 1. turn it on
    let mut p = new_panel();
    let _ = p.center_of(Id::AskEnabled);
    still("on_off", &mut p, &[("switch", Id::AskEnabled), ("shortcut", Id::AskHotkey)], &mut pos);
    let _ = p.press(Id::AskEnabled);
    still("on_on", &mut p, &[("switch", Id::AskEnabled)], &mut pos);

    // 2. the key
    for (name, st) in [("key_notset", KeyStatus::NotSet), ("key_checking", KeyStatus::Checking), ("key_active", KeyStatus::Active)] {
        let mut p = new_panel();
        let _ = p.press(Id::AskEnabled);
        p.set_ask_keys(st, st);
        let _ = p.center_of(Id::AskKey);
        still(name, &mut p, &[("use", Id::AskKey), ("check", Id::AskKeyCheck), ("remove", Id::AskKeyDelete)], &mut pos);
    }

    // 3. the shortcut
    let mut p = new_panel();
    let _ = p.press(Id::AskEnabled);
    let _ = p.center_of(Id::AskHotkey);
    still("sc_idle", &mut p, &[("change", Id::AskHotkey)], &mut pos);
    let _ = p.press(Id::AskHotkey);
    still("sc_wait", &mut p, &[("change", Id::AskHotkey)], &mut pos);
    let _ = p.key_down(b'K' as u32, true, true, false);
    still("sc_done", &mut p, &[("change", Id::AskHotkey)], &mut pos);

    pos.truncate(pos.trim_end_matches([',', '\n']).len());
    pos.push_str("\n}\n");
    std::fs::write(format!("{out}/positions.json"), pos).unwrap();
}
