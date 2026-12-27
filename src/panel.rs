//! The settings window's contents, drawn by ourselves: the live island on a pretend desktop with buttons that make things happen on the
//! left, the settings of the chosen page on the right, like the website's "Play with it". This file only knows about pixels and mouse
//! positions; `settings_win.rs` puts it into a window.

#![allow(non_snake_case)]

use crate::gfx::{fill_rrect, Fonts, Weight};
use crate::lyrics::{parse_lrc, Found};
use crate::settings::{MaxMode, Settings};
use crate::ui::{ArtData, Env, Hit, MediaInfo, Need, NotifData, Ui};
use tiny_skia::{Color, GradientStop, Mask, Paint, PathBuilder, Pixmap, Point, RadialGradient, Rect, SpreadMode, Stroke, Transform};

pub const PAGES: [&str; 6] = ["General", "Music", "Alerts", "Screen", "Look", "Updates"];

// ---- the look: black window, cream cards, orange (the colours of Bloop) ----
const WIN: [u8; 3] = [243, 243, 247];
const CARD: [u8; 3] = [255, 255, 255];
const CARD_HOVER: [u8; 3] = [246, 246, 250];
const LINE: [u8; 3] = [232, 232, 239];
const CHIP: [u8; 3] = [238, 238, 244];
const CHIP_HOVER: [u8; 3] = [226, 226, 235];
const INK: [u8; 3] = [26, 26, 33];
const DIM: [u8; 3] = [112, 112, 126];
const OFF: [u8; 3] = [212, 212, 224];
const ACC: [u8; 3] = [255, 106, 26];
const ACC_HOVER: [u8; 3] = [255, 130, 62];
/// text on the window itself (the top bar, the hint bar) and the buttons that sit on it
const TXT: [u8; 3] = [26, 26, 33];
const TXT_DIM: [u8; 3] = [118, 118, 132];
const DARK: [u8; 3] = [255, 255, 255];
const DARK_EDGE: [u8; 3] = [221, 221, 232];

const BAR: f32 = 56.0;
const M: f32 = 24.0;
const GAP: f32 = 16.0;
const FOOT: f32 = 48.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Id {
    /// a page's tab
    Nav(u8),
    Autostart,
    Pill,
    SongPill,
    PlayerFront,
    Lyrics,
    Eq,
    Notif,
    Bubble,
    CardSecs,
    Test,
    MaxOpt(u8),
    FsHide,
    GameCalm,
    Scale,
    Speed,
    /// how deep or light the Cover look is
    CoverLight,
    /// the file shelf on or off
    Shelf,
    /// a note (it only reads)
    Tip(u8),
    CheckUpd,
    CheckNow,
    Reset,
    Quit,
    InstallFile,
    Save,
    Discard,
    /// the buttons that make something happen on the stage
    DemoNotif,
    DemoStatus,
    DemoDevice,
    DemoMic,
    DemoDownload,
    DemoCopied,
    /// the pretend window: normal, maximized, full screen
    DemoNormal,
    DemoMax,
    DemoFs,
    StatusPills,
    DevicePills,
    CopiedPill,
    PrivacyDots,
    DownloadPill,
    Mascot,
    HidePopups,
    DndQuiet,
    Sounds,
    Volume,
    PlayerVolume,
    VolumePill,
    CapsPill,
    NumPill,
    CallQuiet,
    HideText,
    ClickOpen,
    PauseOnCall,
    PosX,
    Monitor,
    BatteryPill,
    QuietHours,
    CopyCodes,
    QuietFrom,
    QuietTo,
    LowBattery,
    OpenDelay,
    RealEq,
    LyrAnim(u8),
    /// the rule of the n-th program in the list of the Alerts page (see `apps`)
    AppRule(u8),
    /// one of the island's looks (an index into `LOOKS`)
    Look(u8),
    /// the logo in the top bar
    Logo,
    /// the small Quit button in the top bar, and the two answers of its question
    QuitYes,
    QuitNo,
    /// "How to use", and the tour's buttons
    Help,
    TourNext,
    TourSkip,
}

/// What the panel asks its window to do.
pub enum Act {
    /// the draft was edited (nothing is applied yet)
    Changed(Settings),
    /// "Save": apply to the running island: settings, start with Windows
    Save(Settings, bool),
    CheckNow,
    Install,
    Test,
    Quit,
    InstallFile,
}

/// The groups of a page: a heading and what is under it. (A page without groups is one card.)
fn groups(page: u8) -> &'static [(&'static str, &'static [Id])] {
    match page {
        0 => &[("General", &[Id::Autostart, Id::Reset, Id::Quit]), ("Good to know", &[Id::Tip(0)])],
        1 => &[("Pill", &[Id::Pill, Id::SongPill, Id::PlayerFront]), ("Lyrics", &[Id::Lyrics, Id::LyrAnim(0)]), ("Player", &[Id::PlayerVolume, Id::Eq, Id::RealEq, Id::PauseOnCall])],
        2 => &[("Cards", &[Id::Notif, Id::Bubble, Id::HidePopups, Id::CardSecs, Id::CopyCodes, Id::Test]), ("Pills", &[Id::StatusPills, Id::DevicePills, Id::DownloadPill, Id::CopiedPill, Id::VolumePill, Id::CapsPill, Id::NumPill, Id::BatteryPill, Id::LowBattery]), ("Privacy", &[Id::PrivacyDots, Id::HideText, Id::CallQuiet, Id::DndQuiet, Id::QuietHours, Id::QuietFrom, Id::QuietTo]), ("Programs", &[Id::AppRule(0)])],
        3 => &[("Notch", &[Id::MaxOpt(0)]), ("Opening", &[Id::ClickOpen, Id::OpenDelay]), ("Position", &[Id::Monitor, Id::PosX]), ("Games", &[Id::FsHide, Id::GameCalm]), ("Shelf", &[Id::Shelf])],
        4 => &[("Sound", &[Id::Sounds, Id::Volume]), ("Island look", &[Id::Look(0), Id::CoverLight]), ("Island", &[Id::Mascot, Id::Scale, Id::Speed])],
        _ => &[],
    }
}

fn same_kind(a: Id, b: Id) -> bool {
    std::mem::discriminant(&a) == std::mem::discriminant(&b)
}

enum Row {
    /// id, title, description, on
    Toggle(Id, &'static str, &'static str, bool),
    /// id, title, description, value, min, max, text
    Slider(Id, &'static str, &'static str, f32, f32, f32, String),
    /// title, description, chosen, options
    Radio(&'static str, &'static str, usize, [&'static str; 3]),
    /// how the lyrics move: chosen
    LyrAnims(u8),
    /// the island's looks (moving gradients): chosen
    Looks(u8),
    /// id, title, description, button text, style (0 normal / 1 primary / 2 danger)
    Button(Id, String, String, String, u8),
    /// a note: title, text
    Note(&'static str, &'static str),
}

fn row_id(r: &Row) -> Id {
    match r {
        Row::Toggle(id, ..) | Row::Slider(id, ..) | Row::Button(id, ..) => *id,
        Row::Radio(..) => Id::MaxOpt(0),
        Row::LyrAnims(_) => Id::LyrAnim(0),
        Row::Looks(_) => Id::Look(0),
        Row::Note(..) => Id::Tip(0),
    }
}

struct Hot {
    id: Id,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn sample_art() -> ArtData {
    let n = 96u32;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let t = (x + y) as f32 / (2.0 * n as f32);
            let (cx, cy) = (x as f32 - n as f32 * 0.68, y as f32 - n as f32 * 0.32);
            let sun = (1.0 - ((cx * cx + cy * cy).sqrt() / (n as f32 * 0.22))).clamp(0.0, 1.0);
            let r = 40.0 + 190.0 * t + 60.0 * sun;
            let g = 30.0 + 60.0 * (1.0 - t) + 150.0 * sun;
            let b = 150.0 - 90.0 * t;
            rgba.extend_from_slice(&[r.min(255.0) as u8, g.min(255.0) as u8, b.min(255.0) as u8, 255]);
        }
    }
    ArtData { w: n, h: n, rgba }
}

const SAMPLE_LRC: &str = "[00:30.00]Streetlights are counting down\n[00:36.00]Windows rolling, nobody's around\n[00:42.00]Every mile a little brighter\n[00:48.00]Every turn a little lighter\n[00:54.00]Take the long way home tonight\n[01:00.00]Keep the radio on low\n[01:06.00]Let the city fade to light\n[01:12.00]Nowhere else I want to go\n[01:20.00]Midnight drive\n[01:30.00]";

fn rr(pm: &mut Pixmap, s: f32, x: f32, y: f32, w: f32, h: f32, r: f32, rgb: [u8; 3], a: f32) {
    fill_rrect(pm, x * s, y * s, w * s, h * s, [r * s; 4], rgb, a);
}

fn blit_over(dst: &mut Pixmap, src: &Pixmap, dx: i32, dy: i32) {
    let (dw, dh) = (dst.width() as i32, dst.height() as i32);
    let (sw, sh) = (src.width() as i32, src.height() as i32);
    let x0 = dx.max(0);
    let x1 = (dx + sw).min(dw);
    if x1 <= x0 {
        return;
    }
    let sdata = src.data();
    let ddata = dst.data_mut();
    for y in dy.max(0)..(dy + sh).min(dh) {
        let srow = (((y - dy) * sw + (x0 - dx)) * 4) as usize;
        let drow = ((y * dw + x0) * 4) as usize;
        let n = ((x1 - x0) * 4) as usize;
        for (d, s) in ddata[drow..drow + n].chunks_exact_mut(4).zip(sdata[srow..srow + n].chunks_exact(4)) {
            let a = s[3] as u32;
            if a == 0 {
                continue;
            }
            if a == 255 {
                d.copy_from_slice(s);
            } else {
                let inv = 255 - a;
                for k in 0..4 {
                    d[k] = (s[k] as u32 + (d[k] as u32 * inv + 127) / 255).min(255) as u8;
                }
            }
        }
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round().clamp(0.0, 255.0) as u8;
    [m(0), m(1), m(2)]
}


pub struct Panel {
    fonts: Fonts,
    scale: f32,
    /// logical size of the window's inside
    w: f32,
    h: f32,
    pm: Pixmap,
    /// the draft: what the window shows (and the preview); the running island has `saved`
    pub s: Settings,
    autostart: bool,
    saved: Settings,
    saved_autostart: bool,
    status: String,
    ready: bool,
    busy: bool,
    page: u8,
    /// seconds since the page changed (its cards slide in)
    page_anim: f32,
    /// which way the last page change went (+1: to a page further right, -1: back)
    page_dir: f32,
    /// the dark pill behind the chosen tab: where it is and how fast it moves (x, width), and where it is going
    tab_pill: [f32; 2],
    tab_vel: [f32; 2],
    tab_goal: [f32; 2],
    scroll: f32,
    scroll_to: f32,
    max_scroll: f32,
    hot: Vec<Hot>,
    hover: Option<Id>,
    down: Option<Id>,
    drag: Option<Id>,
    /// moving values (switch positions): id, now, target
    anim: Vec<(Id, f32, f32)>,
    /// the live island: the real island, with the settings applied to it
    preview: Ui,
    demo_max: bool,
    /// how far the pretend window has come to the top of the screen (0 floating lower down, 1 maximized)
    max_anim: f32,
    max_env: bool,
    demo_fs: bool,
    /// a short demonstration that is running in the live island (what, until when) after a setting was changed
    demo_until: Option<(u8, f32)>,
    demo_open_until: Option<f32>,
    demo_lyrics: bool,
    /// programs that have sent notifications (newest first), for the list of rules
    known_apps: Vec<String>,
    demo_island: bool,
    preview_pct: u32,
    preview_sc: f32,
    status_n: usize,
    notif_n: usize,
    /// where the stage is (logical), and where the island's own picture starts inside the window (physical)
    stage: (f32, f32, f32, f32),
    canvas_at: (f32, f32),
    cursor_in: bool,
    preview_hand: bool,
    preview_down: bool,
    /// the live island needs to be drawn again
    stage_force: bool,
    /// everything must be drawn again
    needs_full: bool,
    /// the words in the little black pill on the stage (what the last button did)
    caption: String,
    caption_t: f32,
    /// seconds since the window opened
    t_anim: f32,
    /// scratch picture for the looks on the Look page
    look_tex: Pixmap,
    last_input: f32,
    /// is the top bar asking "Quit Bloop?"
    quit_ask: bool,
    /// seconds since Save was pressed (-1: not lately)
    saved_t: f32,
    /// the tour: which step is on show
    tour: Option<u8>,
    tour_t: f32,
    /// where things are (logical): for the tour
    save_rect: (f32, f32, f32, f32),
    chips_rect: (f32, f32, f32, f32),
    settings_rect: (f32, f32, f32, f32),
    /// the position of every row on the page, in the page's own coordinates: id, top, height
    row_pos: Vec<(Id, f32, f32)>,
    /// what each setting does, for the line at the bottom: id, text
    hints: Vec<(Id, String)>,
    drag_v0: f32,
    /// the settings' viewport and the stage's backdrop, kept for a size
    vp_pm: Option<Pixmap>,
    backdrop: Option<Pixmap>,
    active: bool,
    visible: bool,
    dev: bool,
    /// the last picture that was shown (to send only what changed)
    shown: Vec<u8>,
}

impl Panel {
    /// The default (and smallest) size of the window's inside, logical pixels.
    pub const DEFAULT_SIZE: (f32, f32) = (980.0, 810.0);
    pub const MIN_SIZE: (f32, f32) = (860.0, 640.0);

    pub fn new(scale: f32, s: Settings, autostart: bool, size_px: (u32, u32)) -> Panel {
        let mut p = Panel {
            fonts: Fonts::new_ui(),
            scale,
            w: 1.0,
            h: 1.0,
            pm: Pixmap::new(1, 1).unwrap(),
            saved: s.clone(),
            saved_autostart: autostart,
            s,
            autostart,
            status: String::new(),
            ready: false,
            busy: false,
            page: 1,
            page_anim: 0.0,
            page_dir: 1.0,
            tab_pill: [0.0; 2],
            tab_vel: [0.0; 2],
            tab_goal: [0.0; 2],
            scroll: 0.0,
            scroll_to: 0.0,
            max_scroll: 0.0,
            hot: Vec::new(),
            hover: None,
            down: None,
            drag: None,
            anim: Vec::new(),
            preview: Ui::new(scale),
            demo_max: false,
            max_anim: 0.0,
            max_env: false,
            demo_fs: false,
            demo_until: None,
            demo_open_until: None,
            demo_lyrics: false,
            known_apps: Vec::new(),
            demo_island: true,
            preview_pct: 100,
            preview_sc: 0.0,
            status_n: 0,
            notif_n: 0,
            stage: (0.0, 0.0, 0.0, 0.0),
            canvas_at: (0.0, 0.0),
            cursor_in: false,
            preview_hand: false,
            preview_down: false,
            stage_force: true,
            needs_full: true,
            caption: String::new(),
            caption_t: -10.0,
            t_anim: 0.0,
            look_tex: Pixmap::new(crate::wallpaper::TEX_W, crate::wallpaper::TEX_H).unwrap(),
            last_input: -10.0,
            quit_ask: false,
            saved_t: -1.0,
            tour: None,
            tour_t: 0.0,
            save_rect: (0.0, 0.0, 0.0, 0.0),
            chips_rect: (0.0, 0.0, 0.0, 0.0),
            settings_rect: (0.0, 0.0, 0.0, 0.0),
            row_pos: Vec::new(),
            hints: Vec::new(),
            drag_v0: 0.0,
            vp_pm: None,
            backdrop: None,
            active: true,
            visible: true,
            dev: std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("DynamicIsland").join("developer.txt").exists()).unwrap_or(false),
            shown: Vec::new(),
        };
        p.status = format!("Updates come from github.com/{}", p.s.update_repo);
        p.resize(size_px.0, size_px.1);
        p.start_preview();
        // the first time the window is opened, a short tour says how to use it
        if let Some(f) = Self::tour_marker() {
            if !f.exists() {
                p.tour = Some(0);
            }
        }
        p
    }

    /// The file that says the tour has been seen (only on a PC that has an %APPDATA%).
    fn tour_marker() -> Option<std::path::PathBuf> {
        std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("DynamicIsland").join("tour_done"))
    }

    fn finish_tour(&mut self) {
        self.tour = None;
        self.needs_full = true;
        if let Some(f) = Self::tour_marker() {
            if let Some(d) = f.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(f, b"1");
        }
    }

    /// Show the tour from the start ("How to use").
    pub fn start_tour(&mut self) {
        self.tour = Some(0);
        self.tour_t = self.t_anim;
        self.needs_full = true;
    }

    pub fn tour_step(&self) -> Option<u8> {
        self.tour
    }

    fn left_w(&self) -> f32 {
        (self.w * 0.42).clamp(380.0, 440.0)
    }

    /// How much the island on the stage is scaled to fit the stage.
    fn stage_k(&self) -> f32 {
        ((self.left_w() - 8.0) / 470.0).clamp(0.8, 1.0)
    }

    fn preview_scale(&self) -> f32 {
        self.scale * self.stage_k() * self.s.scale_pct as f32 / 100.0
    }


    fn start_preview(&mut self) {
        self.preview_pct = self.s.scale_pct;
        self.preview_sc = self.preview_scale();
        self.preview.set_scale(self.preview_sc);
        self.preview.set_settings(&self.s);
        self.preview.set_art(Some(sample_art()));
        self.preview.set_media(MediaInfo { active: true, title: "Midnight Drive".into(), artist: "The Islanders".into(), playing: true, pos: 52.0, dur: 214.0 });
    }

    fn sync_preview(&mut self) {
        self.stage_force = true;
        self.preview_pct = self.s.scale_pct;
        let sc = self.preview_scale();
        if (sc - self.preview_sc).abs() > 0.0005 {
            self.preview_sc = sc;
            self.preview.set_scale(sc);
        }
        self.preview.set_settings(&self.s);
        // (the island turns into a notch only when the window has arrived at the top, and is a pill again as soon as the window lets go)
        self.max_env = self.demo_max && self.max_anim > 0.82;
        self.preview.set_env(Env { maximized: self.max_env, fullscreen: self.demo_fs, ..Env::default() });
    }

    fn feed_lyrics(&mut self) {
        if let Some(r) = self.preview.take_lyrics_request() {
            self.preview.set_lyrics(&r.key, Some(Found { synced: true, lines: parse_lrc(SAMPLE_LRC) }));
        }
    }

    fn demo_status(&mut self) {
        use crate::ui::StatusData;
        let t = crate::clock::now_ms() as usize;
        let keys = ["wifi", "bluetooth", "airplane", "dnd", "nightlight", "energy", "hotspot", "cellular"];
        self.status_n += 1;
        if self.status_n % 3 == 0 {
            use crate::deviceicons::Kind;
            let devs = [("JBL Flip 6", Kind::Speaker), ("AirPods Pro", Kind::Earbuds), ("Xbox Wireless Controller", Kind::Controller), ("WH-1000XM5", Kind::Headphones), ("MX Keys", Kind::Keyboard), ("MX Master 3", Kind::Mouse)];
            let (name, kind) = devs[(self.status_n / 3 + t / 7) % devs.len()];
            self.preview.push_status(StatusData::Device { name: name.into(), kind, connected: true, battery: None });
            return;
        }
        if self.status_n % 11 == 0 {
            self.preview.push_status(StatusData::Privacy { kind: "microphone".into(), app: "Chrome".into() });
            return;
        }
        if self.status_n % 5 == 0 {
            self.preview.push_status(StatusData::Download { name: "Bloop.exe".into(), bytes: 1_800_000 + self.status_n as u64 * 90_000, done: self.status_n % 10 == 0 });
            return;
        }
        if self.status_n % 7 == 0 {
            self.preview.push_status(StatusData::Copied { kind: "Text".into() });
            return;
        }
        if self.status_n % 9 == 0 {
            self.preview.push_status(StatusData::Battery { label: "Charging".into(), level: 64, charging: true, low: false });
        } else {
            let key = keys[(t / 7 + self.status_n) % keys.len()];
            self.preview.push_status(StatusData::Sys { key: key.into(), on: self.status_n % 2 == 1 });
        }
    }


    fn demo_for(&mut self, id: Id) {
        use crate::ui::{Sound, StatusData};
        let s = self.s.clone();
        let until = self.t_anim;
        match id {
            Id::Notif if s.notifications => self.demo_notification(),
            Id::Bubble | Id::HidePopups | Id::DndQuiet | Id::CardSecs | Id::HideText => self.demo_notification(),
            Id::BatteryPill if s.battery_pill => self.preview.push_status(StatusData::Battery { label: "Charging".into(), level: 64, charging: true, low: false }),
            Id::StatusPills if s.status_pills => self.preview.push_status(StatusData::Sys { key: "wifi".into(), on: true }),
            Id::CapsPill if s.caps_pill => self.preview.push_status(StatusData::Sys { key: "capslock".into(), on: self.status_n % 2 == 0 }),
            Id::SongPill if s.song_pill => self.preview.push_status(StatusData::Song { title: "Neon Moon".into(), artist: "Cigarettes After Sex".into() }),
            Id::VolumePill if s.volume_pill => self.preview.push_status(StatusData::Volume { level: 35 + (self.status_n as i32 * 15) % 60, muted: false }),
            Id::DevicePills if s.device_pills => self.preview.push_status(StatusData::Device { name: "AirPods Pro".into(), kind: crate::deviceicons::Kind::Earbuds, connected: true, battery: None }),
            Id::PrivacyDots if s.privacy_dots => self.preview.push_status(StatusData::Privacy { kind: "microphone".into(), app: "Chrome".into() }),
            Id::DownloadPill if s.download_pill => self.preview.push_status(StatusData::Download { name: "Bloop.exe".into(), bytes: 2_400_000, done: false }),
            Id::CopiedPill if s.copied_pill => self.preview.push_status(StatusData::Copied { kind: "Text".into() }),
            Id::MaxOpt(_) => {
                self.demo_max = true;
                self.demo_fs = false;
                self.demo_until = Some((1, until + 3.0));
                self.sync_preview();
            }
            Id::FsHide if s.fullscreen_hide => {
                self.demo_fs = true;
                self.demo_max = false;
                self.demo_until = Some((2, until + 2.6));
                self.sync_preview();
            }
            Id::Mascot if s.mascot => {
                // a moment without music, so the little face shows
                if self.preview.is_playing() {
                    self.preview.toggle_playing_locally();
                }
                self.demo_until = Some((3, until + 3.4));
            }
            Id::Sounds | Id::Volume if s.sounds => self.preview.play_sound(Sound::Notify),
            // the island opens by itself and shows it
            Id::LyrAnim(_) if s.lyrics_button => self.demo_lyrics_pill(11.0),
            Id::Lyrics if s.lyrics_button => self.demo_lyrics_pill(8.0),
            Id::PlayerVolume if s.player_volume => self.demo_open(3.0, false),
            Id::RealEq if s.real_eq => self.demo_open(3.0, false),
            _ => {}
        }
    }


    /// The programs of the list of rules: the ones that have sent a notification and the ones with a rule, by name.
    fn apps(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for n in self.known_apps.iter().chain(self.s.app_rules.iter().map(|(n, _)| n)) {
            if !v.iter().any(|o| o.eq_ignore_ascii_case(n)) {
                v.push(n.clone());
            }
        }
        v.sort_by_key(|n| n.to_lowercase());
        v.truncate(40);
        v
    }

    /// The programs that have sent a notification (newest first): they can be given a rule on the Alerts page.
    pub fn set_known_apps(&mut self, apps: Vec<String>) {
        self.known_apps = apps;
    }

    fn app_rows(&self) -> Vec<Row> {
        use crate::settings::AppRule;
        let mut rows = Vec::new();
        for (i, app) in self.apps().iter().enumerate() {
            let (desc, label, style) = match self.s.rule_for(app) {
                AppRule::Normal => ("Its notifications show as usual. Press to change.", "Normal", 0),
                AppRule::Mute => ("Never shown as a card or bubble: only listed in the home view.", "Muted", 2),
                AppRule::Long => ("Its cards stay twice as long.", "Longer", 1),
            };
            rows.push(Row::Button(Id::AppRule(i as u8), app.clone(), desc.to_string(), label.to_string(), style));
        }
        if rows.is_empty() {
            rows.push(Row::Button(Id::AppRule(255), "Programs".into(), "Programs that send you notifications appear here, and you can mute one or let its cards stay longer.".into(), "-".into(), 0));
        }
        rows
    }

    fn demo_open(&mut self, secs: f32, lyrics: bool) {
        self.demo_island = true;
        self.demo_open_until = Some(self.t_anim + secs);
        if lyrics {
            self.preview.set_media(MediaInfo { active: true, title: "Midnight Drive".into(), artist: "The Islanders".into(), playing: true, pos: 53.7, dur: 214.0 });
            if !self.preview.lyrics_showing() {
                self.preview.toggle_lyrics();
                self.demo_lyrics = true;
            }
        }
        self.stage_force = true;
    }


    fn demo_lyrics_pill(&mut self, secs: f32) {
        self.demo_island = false;
        self.demo_open_until = Some(self.t_anim + secs);
        self.preview.set_media(MediaInfo { active: true, title: "Midnight Drive".into(), artist: "The Islanders".into(), playing: true, pos: 53.3, dur: 214.0 });
        if !self.preview.lyrics_showing() {
            self.preview.toggle_lyrics();
            self.demo_lyrics = true;
        }
        self.stage_force = true;
    }

    fn demo_notification(&mut self) {
        let who = [
            ("Alex", "Are we still on for tonight?"),
            ("Mum", "Dinner at 7 tonight, don't be late. I made your favourite and everyone is already waiting for you."),
            ("Nova", "Your build finished: 0 errors, 2 warnings. Tap to see the full log and the list of changed files."),
        ];
        self.notif_n += 1;
        let (name, text) = who[self.notif_n % who.len()];
        self.preview.forget_recent();
        self.preview.push_notification(NotifData { app: "Messages".into(), aumid: String::new(), title: name.into(), body: text.into(), icon: None });
    }


    fn rows(&self) -> Vec<Row> {
        let s = &self.s;
        match self.page {
            0 => vec![
                Row::Toggle(Id::Autostart, "Start with Windows", "Open the island automatically when you sign in (applied when you press Save)", self.autostart),
                Row::Button(Id::Reset, "Reset all settings".into(), "Put every setting back to how it was at the start (press Save to apply)".into(), "Reset".into(), 0),
                Row::Button(Id::Quit, "Quit Bloop".into(), "Close the island completely".into(), "Quit".into(), 2),
                Row::Note("Two pages", "Open the island and use the arrows under it, the two dots or the mouse wheel to go between the player (or your messages) and the file shelf."),
                Row::Note("Timer", "Right click the Bloop icon near the clock, then Timer: 5 minutes to 1 hour. A pill says it began, and another one (with a sound) when the time is up."),
                Row::Note("Sleep timer", "While music plays, tap the moon next to the controls: the music stops after 15, 30 or 60 minutes, or when the song ends (it says \"end\")."),
                                Row::Note("Little shortcuts", "Wheel over the progress bar: wind the song. Click the speaker: mute. Middle click on the island: play or pause. Right click: next song (or dismiss a card). Ctrl and a click on the title: copy \"Artist - Title\". Ctrl and the wheel over synced lyrics: move them earlier or later."),
                Row::Note("Pin a message", "With no music playing, the island lists your messages. The pin at the end of a row keeps that message at the top until you take the pin off."),
            ],
            1 => vec![
                Row::Toggle(Id::Pill, "Small pill while music plays", "Show the cover and equalizer at the top while a song plays", s.show_music_pill),
                Row::Toggle(Id::SongPill, "New song pill", "When a new song begins and the player is closed, a pill shows its cover, title and artist for a moment", s.song_pill),
                Row::Toggle(Id::PlayerFront, "Hide it while the music app is in front", "No need for the pill when the player's own window is open", s.hide_when_player_front),
                Row::Toggle(Id::Lyrics, "Lyrics button", "Show a lyrics button in the player (lyrics come from lrclib.net)", s.lyrics_button),
                Row::LyrAnims(s.lyrics_anim),
                Row::Toggle(Id::PlayerVolume, "Volume slider in the player", "Change the volume of the music right from the open player", s.player_volume),
                Row::Toggle(Id::Eq, "Equalizer in the cover's colour", "Otherwise the equalizer is white", s.accent_eq),
                Row::Toggle(Id::RealEq, "Equalizer follows the sound", "The bars move with what you hear. Only levels are measured: nothing is recorded or sent. Otherwise they dance by themselves", s.real_eq),
                Row::Toggle(Id::PauseOnCall, "Pause when a call starts", "The music pauses when a program (Teams, Zoom, Discord ...) starts using the microphone. It does not start again by itself", s.pause_on_call),
            ],
            2 => vec![
                Row::Toggle(Id::Notif, "Show notifications in the island", "Messages from your apps appear at the top of the screen", s.notifications),
                Row::Toggle(Id::Bubble, "Small bubble next to the music pill", "A small bubble while music plays, otherwise a card", s.use_bubble),
                Row::Toggle(Id::HidePopups, "Only show them in Bloop", "While Bloop runs, Windows' own pop-ups are switched off for your apps (they come back when Bloop quits)", s.hide_windows_popups),
                Row::Toggle(Id::StatusPills, "Status pills", "A slim pill when Wi-Fi, Bluetooth, airplane mode, battery ... change", s.status_pills),
                Row::Toggle(Id::DevicePills, "Bluetooth device pills", "A pill with the device's picture (speaker, controller ...) when it connects", s.device_pills),
                Row::Toggle(Id::PrivacyDots, "Microphone and camera dot", "A small dot beside the island (orange: microphone, green: camera) while a program uses them, and a pill when one starts", s.privacy_dots),
                Row::Toggle(Id::DownloadPill, "Download pill", "A pill with the file's name and size while a browser downloads something into your Downloads folder", s.download_pill),
                Row::Toggle(Id::CopiedPill, "Copied pill", "A small pill when you copy text, a picture or files (it never shows what was copied)", s.copied_pill),
                Row::Toggle(Id::VolumePill, "Volume pill", "A slim pill with the volume when you change it (volume keys, the mixer). The player has its own slider", s.volume_pill),
                Row::Toggle(Id::BatteryPill, "Battery pills", "Pills when the charger is plugged in or out, when the battery is full and when it runs low", s.battery_pill),
                Row::Slider(Id::LowBattery, "Low battery at", "The \"Low Battery\" pill shows when the battery falls to this level", s.low_battery_pct as f32, 5.0, 50.0, format!("{}%", s.low_battery_pct)),
                Row::Toggle(Id::NumPill, "Num Lock pill", "A slim pill when Num Lock is turned on or off", s.num_pill),
                Row::Toggle(Id::CapsPill, "Caps Lock pill", "A slim pill when Caps Lock is turned on or off", s.caps_pill),
                Row::Toggle(Id::HideText, "Hide what messages say", "Cards and the list only show which program wrote (\"New notification\"), not the text: good when you share your screen", s.hide_text),
                Row::Toggle(Id::CallQuiet, "Quiet during calls", "While a program uses the microphone or the camera, notifications are only listed in the island's home view, so a card does not pop up on a shared screen", s.call_quiet),
                Row::Toggle(Id::QuietHours, "Quiet hours", "Between the two hours below (local time) notifications are only listed in the home view, never shown as a card", s.quiet_hours),
                Row::Slider(Id::QuietFrom, "Quiet from", "The hour the quiet time begins", s.quiet_from as f32, 0.0, 23.0, format!("{:02}:00", s.quiet_from)),
                Row::Slider(Id::QuietTo, "Quiet until", "The hour it ends", s.quiet_to as f32, 0.0, 23.0, format!("{:02}:00", s.quiet_to)),
                Row::Toggle(Id::DndQuiet, "Respect Do Not Disturb", "While it is on, notifications are only listed in the island's home view", s.dnd_quiet),
                Row::Slider(Id::CardSecs, "How long a card stays", "Seconds before it goes away", s.card_secs as f32, 2.0, 20.0, format!("{} s", s.card_secs)),
                Row::Toggle(Id::CopyCodes, "Click a code to copy it", "A message with a one-time code (a bank, a login) says \"Click to copy\": one click puts the code on the clipboard, and keeps it out of the clipboard history", s.copy_codes),
                Row::Button(Id::Test, "Test".into(), "Show a test notification now".into(), "Show".into(), 0),
            ]
            .into_iter()
            .chain(self.app_rows())
            .collect(),
            3 => vec![
                Row::Radio("Under a maximized window", "What the island does when a window covers the top of the screen", match s.maximized { MaxMode::Notch => 0, MaxMode::Hide => 1, MaxMode::Normal => 2 }, ["Shrink to a thin bar at the top", "Hide (move the mouse to the top edge to bring it back)", "Stay as it is, on top of the window"]),
                Row::Toggle(Id::ClickOpen, "Open only when I click", "The island does not open by itself when the mouse passes over it: click it to open it (it closes when the mouse leaves)", s.click_open),
                Row::Slider(Id::OpenDelay, "Wait before it opens", "How long the mouse rests on the island before it opens (not used when it opens by click)", s.open_delay_ms as f32, 30.0, 800.0, format!("{} ms", s.open_delay_ms)),
                Row::Slider(Id::Monitor, "Screen", "Which screen the island lives on, when there is more than one (it stays on the main screen if there is no such screen). Applied after you press Save", s.monitor as f32, 1.0, 4.0, if s.monitor == 1 { "Main screen".to_string() } else { format!("Screen {}", s.monitor) }),
                Row::Slider(Id::PosX, "Place on the screen", "Where the island sits along the top edge (the middle is the default). Move the slider to see it on the real screen after you press Save", s.pos_x as f32, 0.0, 100.0, match s.pos_x { 50 => "Middle".to_string(), v if v < 50 => format!("{}% left", (50 - v) * 2), v => format!("{}% right", (v - 50) * 2) }),
                Row::Toggle(Id::FsHide, "Hide for full-screen apps", "Videos and games get the whole screen", s.fullscreen_hide),
                Row::Toggle(Id::GameCalm, "Calm while gaming", "While a game or another full-screen app is in front, Bloop pauses its animations, sounds and watching, so it takes almost nothing", s.pause_in_games),
                Row::Toggle(Id::Shelf, "File shelf", "Drag files onto the island to keep them there, and drag them out again later into a folder, a mail or a chat (Ctrl and a click shows a file in its folder, Alt and a click copies its path). Nothing is copied: the shelf only remembers where they are", s.shelf),
            ],
            4 => vec![
                Row::Toggle(Id::Sounds, "Sound effects", "Soft sounds for notifications, status pills and the play, pause and skip buttons (hovering is silent)", s.sounds),
                Row::Looks(s.theme),
                Row::Slider(Id::CoverLight, "Cover brightness", "How deep or light the picture of the Cover look is (only for that look): lower is darker, higher shows more colour", s.cover_light as f32, 40.0, 180.0, format!("{} %", s.cover_light)),
                Row::Toggle(Id::Mascot, "Pill face", "A little face in the pill while nothing is playing: it blinks, looks around, and falls asleep when it is quiet", s.mascot),
                Row::Slider(Id::Volume, "Volume", "How loud the sound effects are", s.volume as f32, 0.0, 100.0, format!("{} %", s.volume)),
                Row::Slider(Id::Scale, "Size", "Makes the whole island bigger or smaller", s.scale_pct as f32, 80.0, 140.0, format!("{} %", s.scale_pct)),
                Row::Slider(Id::Speed, "Animation speed", "Slower is calmer, faster is snappier", s.speed_pct as f32, 50.0, 200.0, format!("{} %", s.speed_pct)),
            ],
            _ => {
                let (label, style) = if self.ready {
                    ("Restart now".to_string(), 1)
                } else if self.busy {
                    ("Checking...".to_string(), 0)
                } else {
                    ("Check now".to_string(), 0)
                };
                let mut rows = vec![
                    Row::Toggle(Id::CheckUpd, "Check automatically", "Every 6 hours, from GitHub", s.check_updates),
                    Row::Button(Id::CheckNow, "Bloop".into(), format!("Version {} - {}", crate::version::VERSION, self.status), label, style),
                ];
                // only for whoever builds Bloop: a file named developer.txt in %APPDATA%\DynamicIsland turns this on
                if self.dev {
                    rows.push(Row::Button(Id::InstallFile, "Install from a file".into(), "Pick a newer Bloop.exe on this PC (to try a build before it is published)".into(), "Choose file...".into(), 0));
                }
                rows
            }
        }
    }


    fn want(&mut self, id: Id, target: f32) -> f32 {
        if let Some(a) = self.anim.iter_mut().find(|a| a.0 == id) {
            a.2 = target;
            return a.1;
        }
        self.anim.push((id, target, target));
        target
    }

    /// Text whose vertical middle is at `cy`.

    fn wrap_lines(&mut self, text: &str, width: f32, size: f32) -> Vec<String> {
        let s = self.scale;
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in text.split(' ') {
            let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if cur.is_empty() || self.fonts.measure(Weight::Regular, &trial, size * s) / s <= width {
                cur = trial;
            } else {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }


    // ---------- the window ----------

    /// The window changed size.
    pub fn resize(&mut self, w_px: u32, h_px: u32) {
        let (w_px, h_px) = (w_px.max(2), h_px.max(2));
        self.needs_full = true;
        self.shown.clear(); // (the window gets a new, empty picture: everything must be sent)
        if let Some(pm) = Pixmap::new(w_px, h_px) {
            self.pm = pm;
            self.w = w_px as f32 / self.scale;
            self.h = h_px as f32 / self.scale;
            let sc = self.preview_scale();
            if (sc - self.preview_sc).abs() > 0.0005 {
                self.preview_sc = sc;
                self.preview.set_scale(sc);
                self.stage_force = true;
            }
        }
    }

    /// The window lost its picture (it must be sent again, all of it).
    pub fn invalidate(&mut self) {
        self.needs_full = true;
        self.shown.clear();
    }

    pub fn size_px(&self) -> (u32, u32) {
        (self.pm.width(), self.pm.height())
    }

    pub fn set_settings(&mut self, s: Settings, autostart: bool) {
        self.needs_full = true;
        self.saved = s.clone();
        self.saved_autostart = autostart;
        self.s = s;
        self.autostart = autostart;
        self.sync_preview();
    }

    /// Unsaved changes?
    pub fn dirty(&self) -> bool {
        self.s != self.saved || self.autostart != self.saved_autostart
    }

    pub fn autostart_draft(&self) -> bool {
        self.autostart
    }

    /// Sounds the live island wants to play (the window plays them with the draft's volume).
    pub fn take_sounds(&mut self) -> Vec<crate::ui::Sound> {
        self.preview.take_sounds()
    }

    /// The draft was applied: it is now what the running island has.
    pub fn mark_saved(&mut self) {
        self.needs_full = true;
        self.saved = self.s.clone();
        self.saved_autostart = self.autostart;
        self.saved_t = 0.0;
    }

    fn discard(&mut self) {
        self.s = self.saved.clone();
        self.autostart = self.saved_autostart;
        self.sync_preview();
    }

    pub fn set_page(&mut self, page: u8) {
        let page = page.min(PAGES.len() as u8 - 1);
        self.needs_full = true;
        if self.page != page {
            self.page_anim = 0.0;
            self.page_dir = if page > self.page { 1.0 } else { -1.0 };
        }
        self.page = page;
        self.scroll = 0.0;
        self.scroll_to = 0.0;
    }

    pub fn set_status(&mut self, text: &str, ready: bool) {
        self.needs_full = true;
        self.status = text.to_string();
        self.ready = ready;
        self.busy = false;
    }

    pub fn set_busy(&mut self, text: &str) {
        self.needs_full = true;
        self.status = text.to_string();
        self.busy = true;
    }

    /// For the window's title bar: (dark?, colour as a Windows COLORREF 0x00BBGGRR).
    pub fn title_colors(&self) -> (bool, u32) {
        (false, (WIN[2] as u32) << 16 | (WIN[1] as u32) << 8 | WIN[0] as u32)
    }

    /// The window came to the front or went to the background.
    pub fn set_active(&mut self, on: bool) {
        if self.active != on {
            self.active = on;
            self.needs_full = true;
        }
    }

    /// The window is on show, or minimized.
    pub fn set_visible(&mut self, on: bool) {
        if self.visible != on {
            self.visible = on;
            self.needs_full = true;
        }
    }

    // ---------- time ----------

    /// Moves the switches (and the live island) forward. True while something still moves.
    pub fn tick(&mut self, dt: f32) -> bool {
        let mut moving = false;
        self.t_anim += dt;
        self.page_anim += dt;
        if self.page_anim < 1.0 {
            moving = true;
        }
        if self.saved_t >= 0.0 {
            self.saved_t += dt;
            if self.saved_t > 2.6 {
                self.saved_t = -1.0;
            }
            moving = true;
        }
        if self.tour.is_some() {
            moving = true;
        }
        for a in self.anim.iter_mut() {
            let d = a.2 - a.1;
            if d.abs() > 0.002 {
                a.1 += d * (1.0 - (-dt * 16.0).exp());
                moving = true;
            } else {
                a.1 = a.2;
            }
        }
        let d = self.scroll_to - self.scroll;
        if d.abs() > 0.3 {
            self.scroll += d * (1.0 - (-dt * 14.0).exp());
            moving = true;
        } else {
            self.scroll = self.scroll_to;
        }
        if let Some((kind, until)) = self.demo_until {
            if self.t_anim >= until {
                self.demo_until = None;
                match kind {
                    1 => self.demo_max = false,
                    2 => self.demo_fs = false,
                    _ => {
                        if !self.preview.is_playing() {
                            self.preview.toggle_playing_locally();
                        }
                    }
                }
                self.sync_preview();
            }
        }
        // the live island is kept open for a few seconds when a setting is shown off
        if let Some(until) = self.demo_open_until {
            if self.t_anim >= until {
                self.demo_open_until = None;
                if self.demo_lyrics {
                    self.demo_lyrics = false;
                    if self.preview.lyrics_showing() {
                        self.preview.toggle_lyrics();
                    }
                }
                if !self.cursor_in {
                    self.preview.set_cursor(None);
                }
            } else {
                if self.demo_island {
                    let (pw_, _) = self.preview.size_px();
                    self.preview.set_cursor(Some((pw_ as f32 / 2.0, (crate::ui::TOP + 20.0) * self.preview_sc)));
                }
                moving = true;
            }
        }
        // the pretend window: it rises and grows to the top of the screen (maximizes), and goes back down the same way
        {
            let target = if self.demo_max { 1.0 } else { 0.0 };
            let d = target - self.max_anim;
            if d.abs() > 0.0005 {
                let step = dt / 0.6;
                self.max_anim = if d.abs() <= step { target } else { self.max_anim + step * d.signum() };
                self.stage_force = true;
                moving = true;
            }
            let env = self.demo_max && self.max_anim > 0.82;
            if env != self.max_env {
                self.sync_preview();
            }
        }
        // the pill behind the chosen tab glides to it: a soft spring, so it arrives a touch fast and settles
        if self.tab_goal[1] > 0.0 {
            if self.tab_pill[1] <= 0.0 {
                self.tab_pill = self.tab_goal;
            }
            for i in 0..2 {
                let dt = dt.min(0.033);
                let acc = 520.0 * (self.tab_goal[i] - self.tab_pill[i]) - 30.0 * self.tab_vel[i];
                self.tab_vel[i] += acc * dt;
                self.tab_pill[i] += self.tab_vel[i] * dt;
                if (self.tab_goal[i] - self.tab_pill[i]).abs() < 0.15 && self.tab_vel[i].abs() < 2.0 {
                    self.tab_pill[i] = self.tab_goal[i];
                    self.tab_vel[i] = 0.0;
                } else {
                    moving = true;
                }
            }
        }
        // the opening: the window grows into place
        if self.t_anim < 0.75 {
            moving = true;
        }
        // the looks on the Look page drift
        if self.page == 4 && self.visible {
            moving = true;
        }
        if moving {
            self.needs_full = true;
        }
        let need = self.preview.tick(dt);
        if need != Need::Rest {
            self.stage_force = true;
        }
        self.feed_lyrics();
        moving || need != Need::Rest
    }

    /// How soon the next picture is wanted (None: nothing moves).
    pub fn frame_ms(&self) -> Option<u32> {
        if !self.visible {
            return None;
        }
        if !self.active && self.t_anim > 2.0 {
            return Some(100);
        }
        let busy = self.t_anim < 1.2
            || self.t_anim - self.last_input < 0.6
            || self.page_anim < 1.0
            || self.tab_vel[0] != 0.0
            || self.tab_vel[1] != 0.0
            || self.saved_t >= 0.0
            || self.tour.is_some()
            || self.demo_open_until.is_some()
            || self.demo_until.is_some()
            || (self.scroll_to - self.scroll).abs() > 0.3
            || self.anim.iter().any(|a| (a.2 - a.1).abs() > 0.001)
            || (self.max_anim > 0.0005 && self.max_anim < 0.9995);
        if busy {
            return Some(16);
        }
        if self.page == 4 {
            return Some(33);
        }
        match self.preview.need() {
            Need::Fast => Some(16),
            Need::Slow => Some(33),
            Need::Idle => Some(100),
            Need::Nap => Some(100),
            Need::Doze => Some(500),
            Need::Rest => None,
        }
    }

    /// The next picture, and the boxes of it that changed since the last one.
    pub fn frame(&mut self) -> (&Pixmap, Vec<(i32, i32, i32, i32)>) {
        let (w, h) = self.size_px();
        if !(self.needs_full || self.stage_force || self.shown.len() != self.pm.data().len()) {
            return (&self.pm, Vec::new());
        }
        // only the island on the stage moved (its equalizer, a cover's glow ...): redraw the stage, not the whole window, which costs
        // several times as much and is what a window left open on a playing song would otherwise pay 30 times a second
        if !self.needs_full && self.stage_force && self.shown.len() == self.pm.data().len() && self.tour.is_none() && self.t_anim >= 0.75 {
            self.render_stage_only();
        } else {
            self.render();
        }
        // find the rows that really changed since the last picture, and give only those
        let stride = (w * 4) as usize;
        let data = self.pm.data();
        if self.shown.len() != data.len() {
            self.shown = data.to_vec();
            return (&self.pm, vec![(0, 0, w as i32, h as i32)]);
        }
        let (mut first, mut last) = (None, 0usize);
        for row in 0..h as usize {
            let r = row * stride..(row + 1) * stride;
            if data[r.clone()] != self.shown[r.clone()] {
                if first.is_none() {
                    first = Some(row);
                }
                last = row;
            }
        }
        match first {
            Some(f) => {
                self.shown[f * stride..(last + 1) * stride].copy_from_slice(&self.pm.data()[f * stride..(last + 1) * stride]);
                (&self.pm, vec![(0, f as i32, w as i32, (last - f + 1) as i32)])
            }
            None => (&self.pm, Vec::new()),
        }
    }

    // ---------- small drawing helpers ----------

    fn text_a(&mut self, pm: &mut Pixmap, w: Weight, t: &str, x: f32, cy: f32, px: f32, rgb: [u8; 3], a: f32) {
        let s = self.scale;
        self.fonts.draw(pm, w, t, x * s, (cy + px * 0.36) * s, px * s, rgb, a);
    }

    fn text_w(&mut self, w: Weight, t: &str, px: f32) -> f32 {
        let s = self.scale;
        self.fonts.measure(w, t, px * s) / s
    }

    fn add_hot(&mut self, id: Id, x: f32, y: f32, w: f32, h: f32, clip: (f32, f32)) {
        let (y0, y1) = (y.max(clip.0), (y + h).min(clip.1));
        if y1 > y0 {
            self.hot.push(Hot { id, x, y: y0, w, h: y1 - y0 });
        }
    }

    /// A button or chip. `off` is where the picture's corner is in the window, `clip` the window rows its hot spot may be in.
    /// Styles: 0 cream chip, 1 orange, 2 danger (on dark), 3 dark, 4 dark and chosen, 5 dark and unavailable, 6 orange chip on cream, 7 danger on cream.
    #[allow(clippy::too_many_arguments)]
    fn button(&mut self, pm: &mut Pixmap, id: Option<Id>, label: &str, x: f32, y: f32, w: f32, h: f32, style: u8, off: (f32, f32), clip: (f32, f32), a: f32) {
        let s = self.scale;
        let hov = id.is_some() && self.hover == id;
        let (bg, edge, fg): ([u8; 3], Option<[u8; 3]>, [u8; 3]) = match style {
            0 => (if hov { CHIP_HOVER } else { CHIP }, None, INK),
            1 => (if hov { ACC_HOVER } else { ACC }, None, [255, 255, 255]),
            2 => ([254, 238, 235], Some([244, 192, 184]), [196, 52, 40]),
            3 => (if hov { [244, 244, 250] } else { DARK }, Some(DARK_EDGE), if hov { TXT } else { [84, 84, 100] }),
            4 => (INK, None, [255, 255, 255]),
            5 => ([238, 238, 244], Some([228, 228, 236]), [170, 170, 184]),
            6 => (if hov { ACC_HOVER } else { ACC }, None, [255, 255, 255]),
            _ => (if hov { [250, 224, 218] } else { [252, 236, 232] }, None, [196, 52, 40]),
        };
        if let Some(e) = edge {
            rr(pm, s, x, y, w, h, h / 2.0, e, a);
            rr(pm, s, x + 1.0, y + 1.0, w - 2.0, h - 2.0, (h - 2.0) / 2.0, bg, a);
        } else {
            rr(pm, s, x, y, w, h, h / 2.0, bg, a);
        }
        let tw = self.text_w(Weight::Semibold, label, 13.0);
        self.text_a(pm, Weight::Semibold, label, x + (w - tw) / 2.0, y + h / 2.0, 13.0, fg, a);
        if let Some(id) = id {
            if style != 5 {
                self.add_hot(id, x + off.0, y + off.1, w, h, clip);
            }
        }
    }

    /// Chips in rows that wrap at `width`: (x, y, w) of each and the height of all of them.
    fn flow(&mut self, labels: &[&str], width: f32) -> (Vec<(f32, f32, f32)>, f32) {
        let (mut x, mut y) = (0.0f32, 0.0f32);
        let mut out = Vec::new();
        for l in labels {
            let cw = (self.text_w(Weight::Semibold, l, 13.0) + 28.0).max(40.0);
            if x > 0.0 && x + cw > width {
                x = 0.0;
                y += 40.0;
            }
            out.push((x, y, cw));
            x += cw + 8.0;
        }
        (out, y + 32.0)
    }

    /// What to press to see the island react, and what hovering says about it
    const CHIPS: [(Id, &'static str, &'static str); 6] = [
        (Id::DemoNotif, "Message", "A message arrives: the island shows it as a card."),
        (Id::DemoStatus, "Wi-Fi", "A system change (Wi-Fi, Bluetooth, battery ...) gets a slim pill."),
        (Id::DemoDevice, "Device", "A Bluetooth speaker connects and brings its own picture."),
        (Id::DemoMic, "Microphone", "A program starts listening: a pill says who, then a small dot stays."),
        (Id::DemoDownload, "Download", "A download shows its file name and size."),
        (Id::DemoCopied, "Copied", "You copied something: a small pill (it never shows what)."),
    ];
    /// The pretend window on the stage
    const WINS: [(Id, &'static str, &'static str); 3] = [
        (Id::DemoNormal, "Normal", "A normal window: the island stays a pill."),
        (Id::DemoMax, "Maximized", "A maximized window covers the top: the island follows \"Under a maximized window\" (Screen page)."),
        (Id::DemoFs, "Full screen", "Full screen: the island tucks away. Move the mouse to the top edge to peek."),
    ];
    /// Height of the card under the stage: title, two rows of three buttons, a line, the pill with the pretend windows
    const DEMO_H: f32 = 38.0 + 72.0 + 14.0 + 4.0 + 34.0 + 16.0;

    fn card(&mut self, pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, title: &str, a: f32) {
        let s = self.scale;
        rr(pm, s, x, y, w, h, 18.0, LINE, a);
        rr(pm, s, x + 1.0, y + 1.0, w - 2.0, h - 2.0, 17.0, CARD, a);
        self.text_a(pm, Weight::Bold, &title.to_uppercase(), x + 18.0, y + 24.0, 11.0, DIM, a);
    }

    // ---------- drawing ----------

    fn render_stage_only(&mut self) {
        let mut pm = std::mem::replace(&mut self.pm, Pixmap::new(1, 1).unwrap());
        let lw = self.left_w();
        let top = BAR + 8.0;
        let bottom = self.h - FOOT - 8.0;
        let stage_h = (bottom - top - GAP - Self::DEMO_H).clamp(230.0, 480.0);
        let sc = self.scale;
        // (the stage's rounded corners are see-through: they lay over the window's own colour again, not over their last picture)
        if let Some(r) = Rect::from_xywh((M * sc).floor(), (top * sc).floor(), (lw * sc).ceil() + 2.0, (stage_h * sc).ceil() + 2.0) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(WIN[0], WIN[1], WIN[2], 255);
            pm.fill_rect(r, &paint, Transform::identity(), None);
        }
        self.draw_stage(&mut pm, M, top, lw, stage_h);
        // (the logo in the top bar has an equalizer that moves with the same clock)
        if let Some(r) = Rect::from_xywh(0.0, 0.0, self.w * sc, BAR * sc) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(WIN[0], WIN[1], WIN[2], 255);
            pm.fill_rect(r, &paint, Transform::identity(), None);
        }
        self.draw_bar(&mut pm);
        self.pm = pm;
    }

    pub fn render(&mut self) -> &Pixmap {
        self.needs_full = false;
        let mut pm = std::mem::replace(&mut self.pm, Pixmap::new(1, 1).unwrap());
        pm.fill(Color::from_rgba8(WIN[0], WIN[1], WIN[2], 255));
        self.hot.clear();
        self.row_pos.clear();
        let (w, h) = (self.w, self.h);
        let lw = self.left_w();
        let top = BAR + 8.0;
        let bottom = h - FOOT - 8.0;
        let stage_h = (bottom - top - GAP - Self::DEMO_H).clamp(230.0, 480.0);
        self.draw_bar(&mut pm);
        self.draw_stage(&mut pm, M, top, lw, stage_h);
        let rx = M + lw + GAP + 8.0;
        // (the settings first: they start the list of hints that the buttons under the stage add to)
        self.draw_right(&mut pm, rx, top, w - M - rx, bottom - top);
        let cy = top + stage_h + GAP;
        self.draw_demo_buttons(&mut pm, M, cy, lw);
        self.chips_rect = (M, cy, lw, Self::DEMO_H);
        self.draw_foot(&mut pm);
        if self.tour.is_some() {
            self.draw_tour(&mut pm);
        }
        // the opening: the window fades in from its own background colour (the cards slide in one after the other on top of that). A
        // scaling of the whole picture looked livelier but cost ~60 ms a frame; this is a plain blend
        let u = (self.t_anim / 0.6).clamp(0.0, 1.0);
        if u < 1.0 {
            let e = (256.0 * (1.0 - (1.0 - u).powi(3))) as i32;
            for px in pm.data_mut().chunks_exact_mut(4) {
                for c in 0..3 {
                    let win = WIN[c] as i32;
                    px[c] = (win + (((px[c] as i32 - win) * e) >> 8)) as u8;
                }
            }
        }
        self.pm = pm;
        &self.pm
    }

    fn draw_bar(&mut self, pm: &mut Pixmap) {
        let s = self.scale;
        // the logo: a small island with a cover and a moving equalizer
        let (px, py, pw, ph) = (M, 15.0, 56.0, 26.0);
        rr(pm, s, px - 1.0, py - 1.0, pw + 2.0, ph + 2.0, ph / 2.0 + 1.0, DARK_EDGE, 1.0);
        rr(pm, s, px, py, pw, ph, ph / 2.0, [0, 0, 0], 1.0);
        rr(pm, s, px + 5.0, py + ph / 2.0 - 7.5, 15.0, 15.0, 5.0, [255, 138, 76], 1.0);
        rr(pm, s, px + 8.5, py + ph / 2.0 - 4.0, 8.0, 8.0, 3.0, [255, 80, 150], 0.85);
        let t = self.t_anim;
        for i in 0..3 {
            let bh = 4.0 + 7.0 * (0.5 + 0.5 * (t * (5.0 + i as f32 * 1.7) + i as f32 * 1.3).sin());
            rr(pm, s, px + pw - 21.0 + i as f32 * 5.5, py + ph / 2.0 - bh / 2.0, 2.6, bh, 1.3, [255, 255, 255], 0.9);
        }
        let tx = px + pw + 14.0;
        self.text_a(pm, Weight::Bold, "Bloop", tx, 28.0, 21.0, TXT, 1.0);
        let vw = self.text_w(Weight::Bold, "Bloop", 21.0);
        self.text_a(pm, Weight::Regular, &format!("v{}", crate::version::VERSION), tx + vw + 8.0, 28.0, 12.0, TXT_DIM, 1.0);
        self.add_hot(Id::Logo, px, 8.0, pw + vw + 90.0, 40.0, (0.0, BAR));
    }

    fn make_backdrop(&self, pw: u32, ph: u32) -> Option<Pixmap> {
        let s = self.scale;
        let mut b = Pixmap::new(pw, ph)?;
        b.fill(Color::from_rgba8(18, 17, 28, 255));
        for (fx, fy, fr, c) in [(0.15f32, 0.1f32, 0.55f32, [74u8, 47, 168]), (0.88, 0.2, 0.5, [29, 90, 102]), (0.92, 0.98, 0.55, [138, 58, 28])] {
            let (cx, cy, r) = (fx * pw as f32, fy * ph as f32, fr * pw as f32);
            let stops = vec![GradientStop::new(0.0, Color::from_rgba8(c[0], c[1], c[2], 215)), GradientStop::new(1.0, Color::from_rgba8(c[0], c[1], c[2], 0))];
            if let Some(sh) = RadialGradient::new(Point::from_xy(cx, cy), Point::from_xy(cx, cy), r, stops, SpreadMode::Pad, Transform::identity()) {
                let mut paint = Paint::default();
                paint.shader = sh;
                if let Some(rect) = Rect::from_xywh(0.0, 0.0, pw as f32, ph as f32) {
                    b.fill_rect(rect, &paint, Transform::identity(), None);
                }
            }
        }
        let mut mask = Mask::new(pw, ph)?;
        let path = crate::gfx::rrect(0.0, 0.0, pw as f32, ph as f32, [22.0 * s; 4])?;
        mask.fill_path(&path, tiny_skia::FillRule::Winding, true, Transform::identity());
        b.apply_mask(&mask);
        Some(b)
    }

    /// The live island: the real island, drawn with the settings as they are right now, on a pretend desktop. Hover it, click its buttons.
    fn draw_stage(&mut self, pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32) {
        let s = self.scale;
        self.stage = (x, y, w, h);
        let (pw, ph) = ((w * s).round().max(1.0) as u32, (h * s).round().max(1.0) as u32);
        if self.backdrop.as_ref().map(|b| (b.width(), b.height())) != Some((pw, ph)) {
            self.backdrop = self.make_backdrop(pw, ph);
        }
        let Some(bd) = self.backdrop.as_ref() else { return };
        let mut st = bd.clone();
        // a window under the island: it starts floating a little way down, then rises and grows to the full width at the very top
        if self.max_anim > 0.001 {
            let e = { let u = self.max_anim.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
            let (wx, wy, ww, wh, rad) = (w * 0.1 * (1.0 - e), 70.0 * (1.0 - e), w * (0.8 + 0.2 * e), 112.0 + 20.0 * e, 14.0 * (1.0 - e));
            let a = (self.max_anim * 4.0).min(1.0);
            let (bar, body, ink) = ([46, 44, 40], [30, 29, 27], [120, 114, 100]);
            if e < 0.98 {
                rr(&mut st, s, wx - 8.0, wy + 4.0, ww + 16.0, wh + 12.0, rad + 8.0, [0, 0, 0], 0.22 * (1.0 - e) * a);
                rr(&mut st, s, wx - 1.0, wy - 1.0, ww + 2.0, wh + 2.0, rad + 1.0, [80, 76, 68], 0.9 * (1.0 - e) * a);
            }
            rr(&mut st, s, wx, wy, ww, wh, rad, body, a);
            rr(&mut st, s, wx, wy, ww, 36.0, rad, bar, a);
            rr(&mut st, s, wx, wy + 22.0, ww, 14.0, 0.0, bar, a);
            rr(&mut st, s, wx, wy + 35.0, ww, 1.0, 0.0, [70, 66, 58], a);
            rr(&mut st, s, wx + 14.0, wy + 11.0, 14.0, 14.0, 4.0, [255, 122, 36], a);
            rr(&mut st, s, wx + 36.0, wy + 15.0, 84.0, 6.0, 3.0, ink, 0.9 * a);
            rr(&mut st, s, wx + 128.0, wy + 15.0, 44.0, 6.0, 3.0, ink, 0.45 * a);
            let cx = wx + ww - 22.0;
            rr(&mut st, s, cx - 82.0, wy + 17.2, 10.0, 1.6, 0.8, [190, 184, 168], a);
            rr(&mut st, s, cx - 46.0, wy + 13.0, 10.0, 10.0, 2.0, [190, 184, 168], a);
            rr(&mut st, s, cx - 44.8, wy + 14.2, 7.6, 7.6, 1.2, bar, a);
            let mut pb = PathBuilder::new();
            pb.move_to((cx - 5.0) * s, (wy + 13.0) * s);
            pb.line_to((cx + 5.0) * s, (wy + 23.0) * s);
            pb.move_to((cx + 5.0) * s, (wy + 13.0) * s);
            pb.line_to((cx - 5.0) * s, (wy + 23.0) * s);
            if let Some(p) = pb.finish() {
                let mut paint = Paint::default();
                paint.set_color_rgba8(190, 184, 168, (255.0 * a) as u8);
                paint.anti_alias = true;
                st.stroke_path(&p, &paint, &Stroke { width: 1.6 * s, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, Transform::identity(), None);
            }
            for (i, (lw, la)) in [(0.46f32, 0.55f32), (0.62, 0.42), (0.36, 0.3), (0.54, 0.2)].iter().enumerate() {
                let ly = wy + 56.0 + i as f32 * 18.0;
                if ly + 7.0 < wy + wh - 6.0 {
                    rr(&mut st, s, wx + 24.0, ly, ww * lw, 7.0, 3.5, ink, *la * a);
                }
            }
        }
        // a taskbar along the bottom
        // (cut by the rounded shape of the stage, so its square corners do not poke out)
        if let (Some(bd), Some(r)) = (self.backdrop.as_ref(), Rect::from_xywh(0.0, (h - 34.0) * s, w * s, 34.0 * s)) {
            let mask = Mask::from_pixmap(bd.as_ref(), tiny_skia::MaskType::Alpha);
            let mut paint = Paint::default();
            paint.set_color_rgba8(0, 0, 0, 97);
            st.fill_rect(r, &paint, Transform::identity(), Some(&mask));
        }
        for (i, c) in [[90u8, 170, 255], [64, 64, 70], [255, 184, 64], [64, 64, 70], [255, 112, 170]].iter().enumerate() {
            rr(&mut st, s, w / 2.0 - 56.0 + i as f32 * 26.0, h - 25.0, 16.0, 16.0, 5.0, *c, 0.95);
        }
        // the island (its picture starts at the top edge of the pretend screen)
        if self.stage_force || self.preview.last_picture().width() < 2 {
            let _ = self.preview.render();
        }
        self.stage_force = false;
        let island = self.preview.last_picture();
        let ox = ((pw as f32 - island.width() as f32) / 2.0).round();
        blit_over(&mut st, island, ox as i32, 0);
        self.canvas_at = (x * s + ox, y * s);
        let hidden = self.preview.is_hidden();
        // the little black pill with the words
        let age = self.t_anim - self.caption_t;
        let text = if hidden {
            "Hidden while a full-screen app is open: move the mouse to the top edge to peek".to_string()
        } else if !self.caption.is_empty() && age < 7.0 {
            self.caption.clone()
        } else {
            "Hover the island. Change a setting: it answers here.".to_string()
        };
        let text = self.fonts.fit(Weight::Semibold, &text, 12.5 * s, (w - 28.0 - 24.0) * s);
        let tw = self.fonts.measure(Weight::Semibold, &text, 12.5 * s) / s;
        let fade = if self.caption.is_empty() || age >= 7.0 { 1.0 } else { (age / 0.25).clamp(0.0, 1.0).max(0.4) };
        rr(&mut st, s, 14.0, h - 34.0 - 14.0 - 32.0, tw + 28.0, 32.0, 16.0, [0, 0, 0], 0.82 * fade);
        let (tx, ty) = (14.0 + 14.0, h - 34.0 - 14.0 - 16.0);
        self.fonts.draw(&mut st, Weight::Semibold, &text, tx * s, (ty + 12.5 * 0.36) * s, 12.5 * s, [255, 255, 255], fade);
        blit_over(pm, &st, (x * s).round() as i32, (y * s).round() as i32);
    }

    /// Under the stage: one card with buttons that make the island do something, and a switch for the pretend window on the stage.
    fn draw_demo_buttons(&mut self, pm: &mut Pixmap, x: f32, y: f32, w: f32) {
        let s = self.scale;
        self.card(pm, x, y, w, Self::DEMO_H, "Try it on the island", 1.0);
        let bw = (w - 32.0 - 16.0) / 3.0;
        for i in 0..Self::CHIPS.len() {
            let (id, label, hint) = Self::CHIPS[i];
            let (cx, cy) = (x + 16.0 + (i % 3) as f32 * (bw + 8.0), y + 38.0 + (i / 3) as f32 * 40.0);
            self.button(pm, Some(id), label, cx, cy, bw, 32.0, 0, (0.0, 0.0), (0.0, self.h), 1.0);
            self.hints.push((id, hint.to_string()));
        }
        // the pretend window: three choices in one pill, like the lyrics styles
        let sy = y + 38.0 + 72.0 + 14.0;
        rr(pm, s, x + 16.0, sy - 7.0, w - 32.0, 1.0, 0.0, LINE, 1.0);
        let sy = sy + 4.0;
        rr(pm, s, x + 16.0, sy, w - 32.0, 34.0, 17.0, CHIP, 1.0);
        let sw = (w - 32.0) / 3.0;
        for i in 0..Self::WINS.len() {
            let (id, label, hint) = Self::WINS[i];
            let on = match id {
                Id::DemoMax => self.demo_max,
                Id::DemoFs => self.demo_fs,
                _ => !self.demo_max && !self.demo_fs,
            };
            let sx = x + 16.0 + sw * i as f32;
            if on {
                rr(pm, s, sx + 3.0, sy + 3.0, sw - 6.0, 28.0, 14.0, INK, 1.0);
            }
            let tw = self.text_w(Weight::Semibold, label, 12.5);
            let col = if on { [255, 255, 255] } else if self.hover == Some(id) { INK } else { DIM };
            self.text_a(pm, Weight::Semibold, label, sx + (sw - tw) / 2.0, sy + 17.5, 12.5, col, 1.0);
            self.hints.push((id, hint.to_string()));
            self.add_hot(id, sx, sy, sw, 34.0, (0.0, self.h));
        }
    }

    /// The bar at the bottom: what hovering a setting does; and, when something is waiting to be saved, Save and Discard come up here, next to the work.
    fn draw_foot(&mut self, pm: &mut Pixmap) {
        let s = self.scale;
        let y = self.h - FOOT;
        rr(pm, s, M, y, self.w - 2.0 * M, 1.0, 0.0, [226, 226, 235], 1.0);
        let (bh, by, cy) = (34.0, y + (FOOT - 34.0) / 2.0 + 1.0, y + FOOT / 2.0 + 1.0);
        // asking whether to quit: the question and its two answers take the bar
        if self.quit_ask {
            let (nw, yw) = (64.0, 108.0);
            let mut x = self.w - M - nw;
            self.button(pm, Some(Id::QuitNo), "No", x, by, nw, bh, 3, (0.0, 0.0), (0.0, self.h), 1.0);
            x -= 8.0 + yw;
            self.button(pm, Some(Id::QuitYes), "Yes, quit", x, by, yw, bh, 2, (0.0, 0.0), (0.0, self.h), 1.0);
            self.text_a(pm, Weight::Semibold, "Quit Bloop? The island closes until you start it again.", M, cy, 13.0, TXT, 1.0);
            return;
        }
        let dirty = self.dirty() || self.tour.is_some();
        let f = self.want(Id::Save, if dirty { 1.0 } else { 0.0 });
        let hw = self.text_w(Weight::Semibold, "How to use", 13.0) + 32.0;
        let mut x = self.w - M - hw;
        self.button(pm, Some(Id::Help), "How to use", x, by, hw, bh, 3, (0.0, 0.0), (0.0, self.h), 1.0);
        if f > 0.02 || dirty {
            let rise = (1.0 - f) * 10.0;
            let sw = self.text_w(Weight::Semibold, "Save", 14.0) + 48.0;
            x -= 14.0 + sw;
            if dirty {
                let br = 0.5 + 0.5 * (self.t_anim * 3.0).sin();
                rr(pm, s, x - 3.0, by + rise - 3.0, sw + 6.0, bh + 6.0, (bh + 6.0) / 2.0, ACC, (0.16 + 0.16 * br) * f);
            }
            self.button(pm, Some(Id::Save), "Save", x, by + rise, sw, bh, 1, (0.0, 0.0), (0.0, self.h), f);
            self.save_rect = (x, by, sw, bh);
            let dw = self.text_w(Weight::Semibold, "Discard", 13.0) + 32.0;
            x -= 8.0 + dw;
            self.button(pm, Some(Id::Discard), "Discard", x, by + rise, dw, bh, 3, (0.0, 0.0), (0.0, self.h), f);
            self.hints.push((Id::Save, "Apply your changes for real.".to_string()));
            self.hints.push((Id::Discard, "Throw your changes away and go back to what is saved.".to_string()));
        }
        let hint = self.hover.and_then(|h| self.hints.iter().find(|x| same_kind(x.0, h) && (x.0 == h || !matches!(h, Id::LyrAnim(_) | Id::MaxOpt(_) | Id::Look(_) | Id::AppRule(_)))).map(|x| x.1.clone()));
        // (what is said: what the mouse is over, or else the state of the settings)
        let free = x - 20.0 - M;
        let (text, col, lead): (String, [u8; 3], u8) = if let Some(h) = hint {
            (h, TXT_DIM, 0)
        } else if dirty {
            ("Unsaved changes. Press Save to apply them.".to_string(), ACC, 1)
        } else if self.saved_t >= 0.0 {
            ("Saved. The island has your changes.".to_string(), [24, 128, 62], 2)
        } else {
            ("Hover a setting to see what it does. Nothing changes for real until you press Save.".to_string(), TXT_DIM, 0)
        };
        let text = self.fonts.fit(Weight::Regular, &text, 12.5 * s, free * s);
        let mut tx = M;
        match lead {
            1 => {
                rr(pm, s, M, cy - 3.5, 7.0, 7.0, 3.5, ACC, 1.0);
                tx += 16.0;
            }
            2 => {
                // a tick in a small green disc
                rr(pm, s, M, cy - 8.0, 16.0, 16.0, 8.0, [24, 128, 62], 1.0);
                let mut pb = PathBuilder::new();
                pb.move_to((M + 4.3) * s, (cy + 0.2) * s);
                pb.line_to((M + 7.0) * s, (cy + 3.0) * s);
                pb.line_to((M + 11.8) * s, (cy - 2.8) * s);
                if let Some(path) = pb.finish() {
                    let mut p = Paint::default();
                    p.set_color_rgba8(255, 255, 255, 255);
                    p.anti_alias = true;
                    let st = Stroke { width: 1.8 * s, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Stroke::default() };
                    pm.stroke_path(&path, &p, &st, Transform::identity(), None);
                }
                tx += 24.0;
            }
            _ => {}
        }
        self.text_a(pm, Weight::Regular, &text, tx, cy, 12.5, col, 1.0);
    }

    // ---------- the settings on the right ----------

    /// The settings of the page, in groups: a heading and its rows.
    fn sections(&self) -> Vec<(String, Vec<Row>)> {
        let rows = self.rows();
        let gs = groups(self.page);
        if gs.is_empty() {
            return vec![(PAGES[self.page as usize].to_string(), rows)];
        }
        let mut out: Vec<(String, Vec<Row>)> = gs.iter().map(|g| (g.0.to_string(), Vec::new())).collect();
        for r in rows {
            let id = row_id(&r);
            let i = gs.iter().position(|g| g.1.iter().any(|x| same_kind(*x, id))).unwrap_or(0);
            out[i].1.push(r);
        }
        out.retain(|g| !g.1.is_empty());
        out
    }

    const SHORT: [&'static str; 3] = ["Slim notch", "Hide", "Do nothing"];

    fn row_h(&mut self, row: &Row, w: f32) -> f32 {
        match row {
            Row::Toggle(_, _, d, _) => {
                let n = self.wrap_lines(d, w - 36.0 - 44.0 - 16.0, 11.5).len() as f32;
                (14.0 + 18.0 + n * 15.0 + 14.0).max(54.0)
            }
            Row::Slider(_, _, d, ..) => {
                let n = self.wrap_lines(d, w - 36.0, 11.5).len() as f32;
                14.0 + 18.0 + n * 15.0 + 12.0 + 18.0 + 16.0
            }
            Row::Radio(_, d, ..) => {
                let n = self.wrap_lines(d, w - 36.0, 11.5).len() as f32;
                14.0 + 18.0 + n * 15.0 + 8.0 + 3.0 * 46.0 + 6.0
            }
            Row::LyrAnims(_) => {
                let n = self.wrap_lines(Self::LYR_TIP, w - 36.0, 11.5).len() as f32;
                14.0 + 18.0 + 12.0 + 36.0 + 12.0 + n * 15.0 + 14.0
            }
            Row::Looks(_) => {
                let n = self.wrap_lines(Self::LOOKS_TIP, w - 36.0, 11.5).len() as f32;
                14.0 + 18.0 + n * 15.0 + 10.0 + 2.0 * Self::LOOK_H + 8.0 + 16.0
            }
            Row::Note(_, d) => {
                let n = self.wrap_lines(d, w - 36.0, 11.5).len() as f32;
                14.0 + 18.0 + n * 15.0 + 12.0
            }
            Row::Button(_, _, d, label, _) => {
                let n = self.wrap_lines(d, w - 36.0 - 130.0, 11.5).len() as f32;
                let _ = label;
                (14.0 + 18.0 + n * 15.0 + 14.0).max(58.0)
            }
        }
    }

    const LOOKS_TIP: &'static str = "Pick how the island looks. The colours drift slowly, like a live wallpaper.";
    const LOOK_H: f32 = 62.0;
    /// What hovering a look says
    const LOOK_HINTS: [&'static str; 6] = [
        "The island as it always was: plain black.",
        "Aurora: teal, violet and green drifting over each other.",
        "Sunset: red, magenta and amber drifting over each other.",
        "Ocean: deep blue, teal and indigo drifting over each other.",
        "Berry: raspberry, purple and rose drifting over each other.",
        "Cover: while a song plays, the island drifts between dark shades of its cover.",
    ];
    const LYR_STYLES: [(&'static str, &'static str); 3] = [
        ("Smooth", "Lines glide up, the lit one is bright"),
        ("Focus", "The lit line grows, the others shrink and fade"),
        ("Colour", "The lit line takes the colour of the cover"),
    ];
    const LYR_TIP: &'static str = "Tip: hold Ctrl and turn the mouse wheel over the lyrics to move one song's words earlier or later (it is remembered for that song).";

    fn draw_right(&mut self, pm: &mut Pixmap, rx: f32, top: f32, rw: f32, hh: f32) {
        let s = self.scale;
        self.settings_rect = (rx, top, rw, hh);
        // the tabs: one for each page
        let labels: Vec<&str> = PAGES.to_vec();
        // (they share one row when they fit: the padding of each grows or shrinks a little to make them)
        let tw: f32 = labels.iter().map(|l| self.text_w(Weight::Semibold, l, 13.0)).sum();
        let gaps = 6.0 * (labels.len() as f32 - 1.0);
        let pad = ((rw - 8.0 - tw - gaps) / (2.0 * labels.len() as f32)).min(15.0);
        let (pos, th) = if pad >= 8.0 {
            let mut x = 0.0;
            let mut out = Vec::new();
            for l in &labels {
                let cw = self.text_w(Weight::Semibold, l, 13.0) + 2.0 * pad;
                out.push((x, 0.0, cw));
                x += cw + 6.0;
            }
            (out, 32.0)
        } else {
            self.flow(&labels, rw)
        };
        if let Some(&(gx, _, gw)) = pos.get(self.page as usize) {
            self.tab_goal = [rx + gx, gw];
        }
        let pill = if self.tab_pill[1] > 0.0 { self.tab_pill } else { self.tab_goal };
        let (py, ph) = (top + pos.first().map(|p| p.1).unwrap_or(0.0), 32.0);
        for (i, &(cx, cy, cw)) in pos.iter().enumerate() {
            self.button(pm, Some(Id::Nav(i as u8)), PAGES[i], rx + cx, top + cy, cw, 32.0, 3, (0.0, 0.0), (0.0, self.h), 1.0);
        }
        // the pill itself (a little taller while it is running), and over it the white label of each tab it covers
        let run = (self.tab_vel[0].abs() / 900.0).min(1.0);
        rr(pm, s, pill[0] - 1.5 * run, py - 1.5 * run, pill[1] + 3.0 * run, ph + 3.0 * run, (ph + 3.0 * run) / 2.0, INK, 1.0);
        for (i, &(cx, cy, cw)) in pos.iter().enumerate() {
            let (x0, x1) = ((rx + cx).max(pill[0]), (rx + cx + cw).min(pill[0] + pill[1]));
            let cover = ((x1 - x0) / cw).clamp(0.0, 1.0);
            if cover > 0.01 && cy == pos[0].1 {
                let lw = self.text_w(Weight::Semibold, PAGES[i], 13.0);
                self.text_a(pm, Weight::Semibold, PAGES[i], rx + cx + (cw - lw) / 2.0, top + cy + 16.0, 13.0, [255, 255, 255], cover);
            }
        }
        let vp_top = top + th + 12.0;
        let vp_h = (hh - th - 12.0).max(40.0);
        let (pw, ph) = ((rw * s).ceil() as u32, (vp_h * s).ceil() as u32);
        let mut vp = match self.vp_pm.take() {
            Some(p) if p.width() == pw && p.height() == ph => p,
            _ => match Pixmap::new(pw, ph) {
                Some(p) => p,
                None => return,
            },
        };
        vp.fill(Color::from_rgba8(WIN[0], WIN[1], WIN[2], 255));
        let sections = self.sections();
        let cw = rw - 8.0;
        let mut y = 0.0f32;
        self.hints.clear();
        let clip = (vp_top, vp_top + vp_h);
        for (si, (name, rows)) in sections.iter().enumerate() {
            let hs: Vec<f32> = rows.iter().map(|r| self.row_h(r, cw)).collect();
            let card_h = 44.0 + hs.iter().sum::<f32>() + 6.0;
            // (each card slides in from the side the page change came from, one after the other, and its rows follow it one by one)
            let ease = |t: f32| {
                let u = t.clamp(0.0, 1.0);
                1.0 - (1.0 - u).powi(3)
            };
            let e = ease((self.page_anim - si as f32 * 0.06) / 0.45);
            let dx = self.page_dir * (1.0 - e) * 44.0;
            let dy = (1.0 - e) * 12.0;
            let cy = y - self.scroll + dy;
            if cy + card_h > -20.0 && cy < vp_h + 20.0 {
                self.card(&mut vp, dx, cy, cw, card_h, name, e);
                let mut ry = cy + 40.0;
                for (ri, row) in rows.iter().enumerate() {
                    let er = ease((self.page_anim - si as f32 * 0.06 - 0.08 - ri as f32 * 0.035) / 0.4);
                    let rdx = dx + self.page_dir * (1.0 - er) * 14.0;
                    self.draw_row(&mut vp, row, rdx, ry, cw, hs[ri], er.min(e), (rx, vp_top), clip, ri > 0);
                    ry += hs[ri];
                }
            }
            let mut ry0 = y + 40.0;
            for (ri, row) in rows.iter().enumerate() {
                self.row_pos.push((row_id(row), ry0, hs[ri]));
                ry0 += hs[ri];
            }
            y += card_h + GAP;
        }
        self.max_scroll = (y - GAP - vp_h).max(0.0);
        if self.scroll_to > self.max_scroll {
            self.scroll_to = self.max_scroll;
        }
        if self.scroll > self.max_scroll {
            self.scroll = self.max_scroll;
        }
        // a thin scrollbar
        if self.max_scroll > 0.5 {
            let total = y - GAP;
            let bh = (vp_h * vp_h / total).max(30.0);
            let by = (vp_h - bh) * (self.scroll / self.max_scroll);
            rr(&mut vp, s, rw - 4.0, by, 4.0, bh, 2.0, [196, 196, 210], 1.0);
        }
        blit_over(pm, &vp, (rx * s).round() as i32, (vp_top * s).round() as i32);
        self.vp_pm = Some(vp);
    }

    /// One row of a card. `off` is where the viewport is in the window.
    #[allow(clippy::too_many_arguments)]
    fn draw_row(&mut self, vp: &mut Pixmap, row: &Row, x: f32, y: f32, w: f32, h: f32, a: f32, off: (f32, f32), clip: (f32, f32), sep: bool) {
        let s = self.scale;
        let id = row_id(row);
        let hov = self.hover == Some(id) || (matches!(row, Row::Radio(..)) && matches!(self.hover, Some(Id::MaxOpt(_)))) || (matches!(row, Row::LyrAnims(_)) && matches!(self.hover, Some(Id::LyrAnim(_)))) || (matches!(row, Row::Looks(_)) && matches!(self.hover, Some(Id::Look(_))));
        if sep {
            rr(vp, s, x + 18.0, y, w - 36.0, 1.0, 0.0, LINE, a);
        }
        if hov && !matches!(row, Row::Radio(..) | Row::LyrAnims(_) | Row::Looks(_) | Row::Slider(..) | Row::Button(..)) {
            rr(vp, s, x + 6.0, y + 2.0, w - 12.0, h - 4.0, 12.0, CARD_HOVER, a);
        }
        match row {
            Row::Toggle(id, title, desc, on) => {
                let t = self.want(*id, if *on { 1.0 } else { 0.0 });
                self.text_a(vp, Weight::Semibold, title, x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let lines = self.wrap_lines(desc, w - 36.0 - 44.0 - 16.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, y + 14.0 + 18.0 + 8.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
                self.hints.push((*id, desc.to_string()));
                let (sx, sy) = (x + w - 18.0 - 44.0, y + (h - 26.0) / 2.0);
                rr(vp, s, sx, sy, 44.0, 26.0, 13.0, mix(OFF, ACC, t), a);
                let kx = sx + 13.0 + 18.0 * t;
                rr(vp, s, kx - 10.0 + 0.0, sy + 3.0, 20.0, 20.0, 10.0, [255, 255, 255], a);
                self.add_hot(*id, x + off.0, y + off.1, w, h, clip);
            }
            Row::Note(title, text) => {
                self.text_a(vp, Weight::Semibold, title, x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let lines = self.wrap_lines(text, w - 36.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, y + 14.0 + 18.0 + 8.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
            }
            Row::Slider(id, title, desc, v, lo, hi, text) => {
                self.text_a(vp, Weight::Semibold, title, x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let vw = self.text_w(Weight::Semibold, text, 12.5);
                self.text_a(vp, Weight::Semibold, text, x + w - 18.0 - vw, y + 14.0 + 9.0, 12.5, if hov || self.drag == Some(*id) { ACC } else { DIM }, a);
                let lines = self.wrap_lines(desc, w - 36.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, y + 14.0 + 18.0 + 8.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
                self.hints.push((*id, desc.to_string()));
                let ty = y + h - 16.0 - 9.0;
                let (tx, tw) = (x + 18.0, w - 36.0);
                let f = ((*v - *lo) / (*hi - *lo)).clamp(0.0, 1.0);
                rr(vp, s, tx, ty - 3.0, tw, 6.0, 3.0, OFF, a);
                rr(vp, s, tx, ty - 3.0, (tw * f).max(6.0), 6.0, 3.0, ACC, a);
                let big = if hov || self.drag == Some(*id) { 11.0 } else { 9.0 };
                rr(vp, s, tx + tw * f - big, ty - big, big * 2.0, big * 2.0, big, ACC, a);
                rr(vp, s, tx + tw * f - big + 3.5, ty - big + 3.5, (big - 3.5) * 2.0, (big - 3.5) * 2.0, big - 3.5, [255, 255, 255], a);
                self.add_hot(*id, tx + off.0, ty - 14.0 + off.1, tw, 28.0, clip);
            }
            Row::Radio(title, desc, chosen, opts) => {
                self.text_a(vp, Weight::Semibold, title, x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let lines = self.wrap_lines(desc, w - 36.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, y + 14.0 + 18.0 + 8.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
                let mut oy = y + 14.0 + 18.0 + lines.len() as f32 * 15.0 + 8.0;
                for i in 0..3 {
                    let oid = Id::MaxOpt(i as u8);
                    let on = *chosen == i;
                    if self.hover == Some(oid) {
                        rr(vp, s, x + 6.0, oy, w - 12.0, 44.0, 12.0, CARD_HOVER, a);
                    }
                    rr(vp, s, x + 18.0, oy + 12.0, 20.0, 20.0, 10.0, if on { ACC } else { OFF }, a);
                    rr(vp, s, x + 20.0, oy + 14.0, 16.0, 16.0, 8.0, if on { ACC } else { CARD }, a);
                    if on {
                        rr(vp, s, x + 24.0, oy + 18.0, 8.0, 8.0, 4.0, [255, 255, 255], a);
                    }
                    self.text_a(vp, Weight::Semibold, Self::SHORT[i], x + 48.0, oy + 14.0, 13.0, INK, a);
                    let d = self.fonts.fit(Weight::Regular, opts[i], 11.5 * s, (w - 48.0 - 18.0) * s);
                    self.text_a(vp, Weight::Regular, &d, x + 48.0, oy + 31.0, 11.5, DIM, a);
                    self.hints.push((oid, opts[i].to_string()));
                    self.add_hot(oid, x + off.0, oy + off.1, w, 44.0, clip);
                    oy += 46.0;
                }
                self.hints.push((Id::MaxOpt(0), desc.to_string()));
            }
            Row::LyrAnims(chosen) => {
                self.text_a(vp, Weight::Semibold, "How the lyrics move", x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let sy = y + 14.0 + 18.0 + 12.0;
                let sw = (w - 36.0) / 3.0;
                rr(vp, s, x + 18.0, sy, w - 36.0, 36.0, 18.0, CHIP, a);
                for (i, (n, d)) in Self::LYR_STYLES.iter().enumerate() {
                    let on = *chosen as usize == i;
                    let sx = x + 18.0 + sw * i as f32;
                    if on {
                        rr(vp, s, sx + 3.0, sy + 3.0, sw - 6.0, 30.0, 15.0, INK, a);
                    }
                    let tw = self.text_w(Weight::Semibold, n, 13.0);
                    self.text_a(vp, Weight::Semibold, n, sx + (sw - tw) / 2.0, sy + 18.0, 13.0, if on { [255, 255, 255] } else if self.hover == Some(Id::LyrAnim(i as u8)) { INK } else { DIM }, a);
                    self.hints.push((Id::LyrAnim(i as u8), d.to_string()));
                    self.add_hot(Id::LyrAnim(i as u8), sx + off.0, sy + off.1, sw, 36.0, clip);
                }
                let lines = self.wrap_lines(Self::LYR_TIP, w - 36.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, sy + 36.0 + 18.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
            }
            Row::Looks(chosen) => {
                self.text_a(vp, Weight::Semibold, "Look of the island", x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let lines = self.wrap_lines(Self::LOOKS_TIP, w - 36.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, y + 14.0 + 18.0 + 8.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
                let top = y + 14.0 + 18.0 + lines.len() as f32 * 15.0 + 10.0;
                let gap = 8.0;
                let tw = (w - 36.0 - 2.0 * gap) / 3.0;
                for (i, (name, pal)) in crate::settings::LOOKS.iter().enumerate() {
                    let (tx, ty) = (x + 18.0 + (i % 3) as f32 * (tw + gap), top + (i / 3) as f32 * (Self::LOOK_H + gap));
                    let on = *chosen as usize == i;
                    let hovered = self.hover == Some(Id::Look(i as u8));
                    if on || hovered {
                        rr(vp, s, tx - 3.0, ty - 3.0, tw + 6.0, Self::LOOK_H + 6.0, 17.0, if on { ACC } else { [214, 204, 184] }, a);
                        rr(vp, s, tx - 1.5, ty - 1.5, tw + 3.0, Self::LOOK_H + 3.0, 15.5, CARD, a);
                    }
                    // the look itself, moving: a small picture of the same gradient the island has
                    let f = pal.map(|c| c.map(|v| v as f32));
                    crate::wallpaper::render(&mut self.look_tex, &f, self.t_anim + i as f32 * 1.7);
                    crate::gfx::fill_rrect_tex(vp, &self.look_tex, tx * s, ty * s, tw * s, Self::LOOK_H * s, [14.0 * s; 4], a);
                    let label = if i == crate::settings::LOOKS.len() - 1 { "Cover" } else { name };
                    let lw = self.text_w(Weight::Semibold, label, 12.5);
                    self.text_a(vp, Weight::Semibold, label, tx + (tw - lw) / 2.0, ty + Self::LOOK_H - 12.0, 12.5, [255, 255, 255], a);
                    self.hints.push((Id::Look(i as u8), Self::LOOK_HINTS[i].to_string()));
                    self.add_hot(Id::Look(i as u8), tx + off.0, ty + off.1, tw, Self::LOOK_H, clip);
                }
            }
            Row::Button(id, title, desc, label, style) => {
                // (a long program name is cut before the button)
                let mut title = title.clone();
                while title.chars().count() > 4 && self.text_w(Weight::Semibold, &title, 13.5) > w - 36.0 - 120.0 {
                    title.pop();
                    if self.text_w(Weight::Semibold, &title, 13.5) <= w - 36.0 - 120.0 {
                        title = format!("{}...", title.trim_end());
                        break;
                    }
                }
                self.text_a(vp, Weight::Semibold, &title, x + 18.0, y + 14.0 + 9.0, 13.5, INK, a);
                let lines = self.wrap_lines(desc, w - 36.0 - 130.0, 11.5);
                for (i, l) in lines.iter().enumerate() {
                    self.text_a(vp, Weight::Regular, l, x + 18.0, y + 14.0 + 18.0 + 8.0 + i as f32 * 15.0, 11.5, DIM, a);
                }
                self.hints.push((*id, desc.clone()));
                let bw = (self.text_w(Weight::Semibold, label, 13.0) + 32.0).max(72.0);
                self.button(vp, Some(*id), label, x + w - 18.0 - bw, y + (h - 32.0) / 2.0, bw, 32.0, match style { 1 => 1, 2 => 7, _ => 0 }, off, clip, a);
            }
        }
    }

    // ---------- the tour ----------

    fn draw_tour(&mut self, pm: &mut Pixmap) {
        let s = self.scale;
        let Some(step) = self.tour else { return };
        let (target, title, text) = match step {
            0 => (self.stage, "This is your island, live", "A real copy of Bloop. Hover it to open the player and click its buttons. Whatever you change in the settings shows up here."),
            1 => (self.chips_rect, "Try things on the island", "Press these to see how the island reacts: a message arrives, Wi-Fi changes, a speaker connects. Below them you can put a maximized or full-screen window on the stage."),
            2 => (self.settings_rect, "Your settings", "Pick a page above, then flip a switch or drag a slider. The island answers on the left at once. Hover a setting to read what it does at the bottom."),
            _ => (self.save_rect, "Press Save to keep it", "Nothing is applied for real until you press Save. Discard throws your changes away."),
        };
        let a = ((self.t_anim - self.tour_t) / 0.3).clamp(0.0, 1.0);
        let (tx, ty, tw, th) = (target.0 - 8.0, target.1 - 8.0, target.2 + 16.0, target.3 + 16.0);
        // the dim: everything except a rounded hole round the target
        let mut pb = PathBuilder::new();
        if let Some(r) = Rect::from_xywh(0.0, 0.0, pm.width() as f32, pm.height() as f32) {
            pb.push_rect(r);
        }
        if let Some(hole) = crate::gfx::rrect(tx * s, ty * s, tw * s, th * s, [20.0 * s; 4]) {
            pb.push_path(&hole);
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(0, 0, 0, (0.68 * a * 255.0) as u8);
            paint.anti_alias = true;
            pm.fill_path(&path, &paint, tiny_skia::FillRule::EvenOdd, Transform::identity(), None);
        }
        if let Some(hole) = crate::gfx::rrect(tx * s, ty * s, tw * s, th * s, [20.0 * s; 4]) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(ACC[0], ACC[1], ACC[2], (255.0 * a) as u8);
            paint.anti_alias = true;
            pm.stroke_path(&hole, &paint, &Stroke { width: 2.0 * s, ..Default::default() }, Transform::identity(), None);
        }
        // the speech bubble, next to the target (where there is room)
        let bw = 310.0;
        let lines = self.wrap_lines(text, bw - 40.0, 13.0);
        let bh = 22.0 + 22.0 + lines.len() as f32 * 18.0 + 16.0 + 40.0 + 14.0;
        let (w, h) = (self.w, self.h);
        let cands = [(tx + tw + 14.0, ty), (tx - 14.0 - bw, ty), (tx + (tw - bw) / 2.0, ty + th + 14.0), (tx + (tw - bw) / 2.0, ty - 14.0 - bh)];
        let mut at = (w - bw - 20.0, h - bh - 70.0);
        for c in cands {
            if c.0 >= 12.0 && c.1 >= 12.0 && c.0 + bw <= w - 12.0 && c.1 + bh <= h - 12.0 {
                at = c;
                break;
            }
        }
        let (bx, by) = (at.0, at.1 + (1.0 - a) * 8.0);
        rr(pm, s, bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, 19.0, ACC, a);
        rr(pm, s, bx, by, bw, bh, 18.0, CARD, a);
        self.text_a(pm, Weight::Semibold, &format!("{} of 4", step + 1), bx + 20.0, by + 22.0, 11.5, DIM, a);
        self.text_a(pm, Weight::Bold, title, bx + 20.0, by + 44.0, 16.0, INK, a);
        for (i, l) in lines.iter().enumerate() {
            self.text_a(pm, Weight::Regular, l, bx + 20.0, by + 70.0 + i as f32 * 18.0, 13.0, [70, 66, 58], a);
        }
        // the tour is modal: only its own buttons answer
        self.hot.clear();
        let yb = by + bh - 14.0 - 34.0;
        let sk = self.text_w(Weight::Semibold, "Skip", 13.0) + 32.0;
        self.button(pm, Some(Id::TourSkip), "Skip", bx + 20.0, yb, sk, 34.0, 0, (0.0, 0.0), (0.0, self.h), a);
        let nl = if step >= 3 { "Got it" } else { "Next" };
        let nw = self.text_w(Weight::Semibold, nl, 13.0) + 40.0;
        self.button(pm, Some(Id::TourNext), nl, bx + bw - 20.0 - nw, yb, nw, 34.0, 1, (0.0, 0.0), (0.0, self.h), a);
    }

    // ---------- mouse ----------

    fn hit_at(&self, x: f32, y: f32) -> Option<Id> {
        let (x, y) = (x / self.scale, y / self.scale);
        self.hot.iter().rev().find(|r| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h).map(|r| r.id)
    }

    pub fn hand(&self) -> bool {
        self.hover.is_some() || self.preview_hand
    }

    pub fn leave(&mut self) {
        if self.hover.is_some() {
            self.needs_full = true;
        }
        self.hover = None;
        self.preview.set_cursor(None);
        self.cursor_in = false;
    }

    pub fn cancel(&mut self) {
        self.down = None;
        self.drag = None;
    }

    /// Is the point over the live island's stage? Then the island's own coordinates.
    fn in_stage(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let (sx, sy, sw, sh) = self.stage;
        let k = self.scale;
        if self.tour.is_none() && x >= sx * k && x <= (sx + sw) * k && y >= sy * k && y <= (sy + sh) * k {
            Some((x - self.canvas_at.0, y - self.canvas_at.1))
        } else {
            None
        }
    }

    pub fn mouse_move(&mut self, x: f32, y: f32) -> Option<Act> {
        self.last_input = self.t_anim;
        let before = self.hover;
        self.hover = self.hit_at(x, y);
        if before != self.hover || self.drag.is_some() {
            self.needs_full = true;
        }
        match self.in_stage(x, y) {
            Some((px, py)) if self.hover.is_none() => {
                self.stage_force = true;
                self.preview.set_cursor(Some((px, py)));
                self.preview.mouse_move(px);
                self.preview_hand = self.preview.wants_hand(px, py);
                self.cursor_in = true;
            }
            _ => {
                if self.cursor_in {
                    self.preview.set_cursor(None);
                    self.cursor_in = false;
                    self.preview_hand = false;
                    self.stage_force = true;
                }
            }
        }
        if let Some(id) = self.drag {
            return self.slider_to(id, x);
        }
        None
    }

    pub fn mouse_down(&mut self, x: f32, y: f32) -> Option<Act> {
        self.last_input = self.t_anim;
        self.needs_full = true;
        let id = self.hit_at(x, y);
        if self.quit_ask && !matches!(id, Some(Id::QuitYes) | Some(Id::QuitNo)) {
            self.quit_ask = false;
        }
        self.hover = id;
        self.down = id;
        if id.is_none() {
            if let Some((px, py)) = self.in_stage(x, y) {
                self.preview.mouse_down(px, py);
                self.preview_down = true;
            }
        }
        match id {
            Some(Id::Nav(n)) => {
                if self.page != n {
                    self.preview.play_sound(crate::ui::Sound::Bubble);
                }
                self.set_page(n);
                self.down = None;
                None
            }
            Some(i @ (Id::CardSecs | Id::Scale | Id::Speed | Id::Volume | Id::CoverLight | Id::OpenDelay | Id::PosX | Id::Monitor | Id::LowBattery | Id::QuietFrom | Id::QuietTo)) => {
                // pressing a slider jumps to that place, and the value then follows the mouse
                self.drag = Some(i);
                self.drag_v0 = self.slider_value(i);
                self.slider_to(i, x)
            }
            _ => None,
        }
    }

    pub fn mouse_up(&mut self, x: f32, y: f32) -> Option<Act> {
        self.needs_full = true;
        if self.preview_down {
            self.preview_down = false;
            let (px, py) = (x - self.canvas_at.0, y - self.canvas_at.1);
            match self.preview.mouse_up(px, py) {
                Hit::PlayPause => {
                    self.preview.toggle_playing_locally();
                    let s = if self.preview.is_playing() { crate::ui::Sound::Play } else { crate::ui::Sound::Pause };
                    self.preview.play_sound(s);
                }
                Hit::Prev | Hit::Next => self.preview.play_sound(crate::ui::Sound::Skip),
                Hit::Card(_) => {
                    if !self.preview.card_click() {
                        self.preview.dismiss_card();
                    }
                }
                Hit::Bubble => self.preview.dismiss_bubble(),
                Hit::LyricsToggle => {
                    self.preview.toggle_lyrics();
                    self.feed_lyrics();
                }
                _ => {}
            }
        }
        let released = self.hit_at(x, y);
        let pressed = self.down.take();
        if let Some(id) = self.drag.take() {
            if matches!(id, Id::CardSecs | Id::Volume) && (self.slider_value(id) - self.drag_v0).abs() > 0.5 {
                self.demo_for(id);
            }
            return None;
        }
        if released.is_none() || released != pressed {
            return None;
        }
        let mut s = self.s.clone();
        match released? {
            Id::Autostart => {
                self.autostart = !self.autostart;
                return Some(Act::Changed(self.s.clone()));
            }
            Id::Pill => s.show_music_pill = !s.show_music_pill,
            Id::SongPill => s.song_pill = !s.song_pill,
            Id::PlayerFront => s.hide_when_player_front = !s.hide_when_player_front,
            Id::Lyrics => s.lyrics_button = !s.lyrics_button,
            Id::Eq => s.accent_eq = !s.accent_eq,
            Id::Notif => s.notifications = !s.notifications,
            Id::Bubble => s.use_bubble = !s.use_bubble,
            Id::FsHide => s.fullscreen_hide = !s.fullscreen_hide,
            Id::GameCalm => s.pause_in_games = !s.pause_in_games,
            Id::CheckUpd => s.check_updates = !s.check_updates,
            Id::StatusPills => s.status_pills = !s.status_pills,
            Id::DevicePills => s.device_pills = !s.device_pills,
            Id::CopiedPill => s.copied_pill = !s.copied_pill,
            Id::PrivacyDots => s.privacy_dots = !s.privacy_dots,
            Id::DownloadPill => s.download_pill = !s.download_pill,
            Id::Mascot => s.mascot = !s.mascot,
            Id::HidePopups => s.hide_windows_popups = !s.hide_windows_popups,
            Id::Sounds => s.sounds = !s.sounds,
            Id::PlayerVolume => s.player_volume = !s.player_volume,
            Id::VolumePill => s.volume_pill = !s.volume_pill,
            Id::CapsPill => s.caps_pill = !s.caps_pill,
            Id::NumPill => s.num_pill = !s.num_pill,
            Id::CallQuiet => s.call_quiet = !s.call_quiet,
            Id::HideText => s.hide_text = !s.hide_text,
            Id::ClickOpen => s.click_open = !s.click_open,
            Id::PauseOnCall => s.pause_on_call = !s.pause_on_call,
            Id::BatteryPill => s.battery_pill = !s.battery_pill,
            Id::QuietHours => s.quiet_hours = !s.quiet_hours,
            Id::CopyCodes => s.copy_codes = !s.copy_codes,
            Id::Shelf => s.shelf = !s.shelf,
            Id::RealEq => s.real_eq = !s.real_eq,
            Id::DndQuiet => s.dnd_quiet = !s.dnd_quiet,
            Id::AppRule(i) => {
                let apps = self.apps();
                let Some(app) = apps.get(i as usize) else { return None };
                let next = s.rule_for(app).next();
                s.set_rule(app, next);
            }
            Id::LyrAnim(n) => {
                if s.lyrics_anim == n {
                    return None;
                }
                s.lyrics_anim = n.min(2);
            }
            Id::Look(n) => {
                if s.theme == n {
                    return None;
                }
                s.theme = n.min(crate::settings::LOOKS.len() as u8 - 1);
            }
            Id::MaxOpt(n) => {
                s.maximized = [MaxMode::Notch, MaxMode::Hide, MaxMode::Normal][n as usize % 3];
                if s.maximized == self.s.maximized {
                    return None;
                }
            }
            Id::Logo => {
                self.demo_notification();
                self.set_caption("A message arrives.");
                return None;
            }
            Id::DemoNotif => {
                self.demo_notification();
                let msg = if self.s.notifications { "A message arrives. Click the card to unfold it." } else { "Notifications are off: turn on \"Show notifications in the island\" (Alerts page)." };
                self.set_caption(msg);
                return None;
            }
            Id::DemoStatus => {
                self.demo_status();
                let msg = if self.s.status_pills { "A system change (Wi-Fi, Bluetooth, battery ...) gets a slim pill." } else { "Status pills are off: turn them on in the Alerts page." };
                self.set_caption(msg);
                return None;
            }
            Id::DemoDevice => {
                self.preview.push_status(crate::ui::StatusData::Device { name: "JBL Flip 6".into(), kind: crate::deviceicons::Kind::Speaker, connected: true, battery: None });
                let msg = if self.s.device_pills { "A Bluetooth device connects and brings its own picture." } else { "Device pills are off: turn them on in the Alerts page." };
                self.set_caption(msg);
                return None;
            }
            Id::DemoMic => {
                self.preview.push_status(crate::ui::StatusData::Privacy { kind: "microphone".into(), app: "Chrome".into() });
                let msg = if self.s.privacy_dots { "A program starts listening: a pill says who, then a small dot stays beside the island." } else { "The microphone dot is off: turn it on in the Alerts page." };
                self.set_caption(msg);
                return None;
            }
            Id::DemoDownload => {
                self.preview.push_status(crate::ui::StatusData::Download { name: "Bloop.exe".into(), bytes: 2_400_000, done: false });
                let msg = if self.s.download_pill { "A download shows its file name and size." } else { "The download pill is off: turn it on in the Alerts page." };
                self.set_caption(msg);
                return None;
            }
            Id::DemoCopied => {
                self.preview.push_status(crate::ui::StatusData::Copied { kind: "Text".into() });
                let msg = if self.s.copied_pill { "You copied something. The pill never shows what." } else { "The Copied pill is off: turn it on in the Alerts page." };
                self.set_caption(msg);
                return None;
            }
            Id::DemoNormal => {
                self.demo_max = false;
                self.demo_fs = false;
                self.demo_until = None;
                self.sync_preview();
                self.set_caption("A normal window: the island stays a pill.");
                return None;
            }
            Id::DemoMax => {
                self.demo_max = !self.demo_max;
                self.demo_fs = false;
                self.demo_until = None;
                self.sync_preview();
                self.set_caption(if self.demo_max { "A maximized window covers the top: the island follows your \"Under a maximized window\" setting." } else { "A normal window again." });
                return None;
            }
            Id::DemoFs => {
                self.demo_fs = !self.demo_fs;
                self.demo_max = false;
                self.demo_until = None;
                self.sync_preview();
                self.set_caption(if self.demo_fs { "Full screen: the island tucks away. Move the mouse to the top edge to peek." } else { "Back to a normal window." });
                return None;
            }
            Id::Help => {
                self.start_tour();
                return None;
            }
            Id::TourNext => {
                match self.tour {
                    Some(n) if n < 3 => {
                        self.tour = Some(n + 1);
                        self.tour_t = self.t_anim;
                    }
                    _ => self.finish_tour(),
                }
                return None;
            }
            Id::TourSkip => {
                self.finish_tour();
                return None;
            }
            Id::Test => return Some(Act::Test),
            Id::CheckNow => return Some(if self.ready { Act::Install } else { Act::CheckNow }),
            Id::Reset => {
                // back to the defaults in the draft (applied when "Save" is pressed)
                let keep = s.update_repo.clone();
                s = Settings::default();
                s.update_repo = keep;
            }
            Id::Save => return Some(Act::Save(self.s.clone(), self.autostart)),
            Id::Discard => {
                self.discard();
                return Some(Act::Changed(self.s.clone()));
            }
            Id::QuitYes => return Some(Act::Quit),
            Id::Quit => {
                // (the first press only asks, in the bar at the bottom)
                self.quit_ask = true;
                return None;
            }
            Id::QuitNo => {
                self.quit_ask = false;
                return None;
            }
            Id::InstallFile => return Some(Act::InstallFile),
            _ => return None,
        }
        self.s = s.clone();
        self.sync_preview();
        if let Some(id) = released {
            // a soft "bloop" for a switch: a plip when it goes on, a tok when it goes off
            let on = self.rows().iter().any(|r| matches!(r, Row::Toggle(i, _, _, true) if *i == id));
            self.preview.play_sound(if on { crate::ui::Sound::Bubble } else { crate::ui::Sound::Pause });
            self.demo_for(id);
        }
        Some(Act::Changed(s))
    }

    fn set_caption(&mut self, t: &str) {
        self.caption = t.to_string();
        self.caption_t = self.t_anim;
        self.needs_full = true;
    }

    fn slider_range(id: Id) -> (f32, f32) {
        match id {
            Id::CardSecs => (2.0, 20.0),
            Id::Scale => (80.0, 140.0),
            Id::Volume => (0.0, 100.0),
            Id::CoverLight => (40.0, 180.0),
            Id::OpenDelay => (30.0, 800.0),
            Id::PosX => (0.0, 100.0),
            Id::Monitor => (1.0, 4.0),
            Id::LowBattery => (5.0, 50.0),
            Id::QuietFrom | Id::QuietTo => (0.0, 23.0),
            _ => (50.0, 200.0),
        }
    }

    fn slider_value(&self, id: Id) -> f32 {
        (match id {
            Id::CardSecs => self.s.card_secs,
            Id::Scale => self.s.scale_pct,
            Id::Volume => self.s.volume,
            Id::CoverLight => self.s.cover_light,
            Id::OpenDelay => self.s.open_delay_ms,
            Id::PosX => self.s.pos_x,
            Id::Monitor => self.s.monitor,
            Id::LowBattery => self.s.low_battery_pct,
            Id::QuietFrom => self.s.quiet_from,
            Id::QuietTo => self.s.quiet_to,
            _ => self.s.speed_pct,
        }) as f32
    }

    /// Move a slider to where the mouse is (window pixels).
    fn slider_to(&mut self, id: Id, x: f32) -> Option<Act> {
        let r = self.hot.iter().find(|r| r.id == id)?;
        let frac = ((x / self.scale - r.x) / r.w).clamp(0.0, 1.0);
        let (lo, hi) = Self::slider_range(id);
        let v = (lo + frac * (hi - lo)).round() as u32;
        let slot = match id {
            Id::CardSecs => &mut self.s.card_secs,
            Id::Scale => &mut self.s.scale_pct,
            Id::Volume => &mut self.s.volume,
            Id::CoverLight => &mut self.s.cover_light,
            Id::OpenDelay => &mut self.s.open_delay_ms,
            Id::PosX => &mut self.s.pos_x,
            Id::Monitor => &mut self.s.monitor,
            Id::LowBattery => &mut self.s.low_battery_pct,
            Id::QuietFrom => &mut self.s.quiet_from,
            Id::QuietTo => &mut self.s.quiet_to,
            _ => &mut self.s.speed_pct,
        };
        if *slot == v {
            return None;
        }
        *slot = v;
        self.sync_preview();
        Some(Act::Changed(self.s.clone()))
    }

    pub fn wheel(&mut self, notches: f32) {
        self.needs_full = true;
        if self.cursor_in {
            self.preview.wheel(notches);
            return;
        }
        self.scroll_to = (self.scroll_to - notches * 70.0).clamp(0.0, self.max_scroll);
    }

    // ---------- for tests and tools ----------

    /// Bring the control `id` on show (its page, its place in the list).
    fn reveal(&mut self, id: Id) {
        if let Id::Nav(_) | Id::Save | Id::Discard | Id::Help | Id::Logo | Id::DemoNotif | Id::DemoStatus | Id::DemoDevice | Id::DemoMic | Id::DemoDownload | Id::DemoCopied | Id::DemoNormal | Id::DemoMax | Id::DemoFs | Id::TourNext | Id::TourSkip | Id::QuitYes | Id::QuitNo = id {
            return;
        }
        for p in 0..PAGES.len() as u8 {
            if self.page != p {
                let keep = self.page;
                self.page = p;
                let found = self.rows().iter().any(|r| same_kind(row_id(r), id) && (row_id(r) == id || matches!(id, Id::MaxOpt(_) | Id::LyrAnim(_) | Id::Look(_))));
                self.page = keep;
                if found {
                    self.set_page(p);
                    break;
                }
            }
        }
        self.page_anim = 10.0;
        self.render();
        if let Some(&(_, y, h)) = self.row_pos.iter().find(|r| r.0 == id || (same_kind(r.0, id) && matches!(id, Id::MaxOpt(_) | Id::LyrAnim(_) | Id::Look(_)))) {
            let vp_h = self.settings_rect.3 - 60.0;
            self.scroll_to = (y + h / 2.0 - vp_h / 2.0).clamp(0.0, self.max_scroll);
            self.scroll = self.scroll_to;
        }
        self.render();
    }

    /// The middle of a control, in window pixels.
    pub fn center_of(&mut self, id: Id) -> Option<(f32, f32)> {
        self.render();
        if !self.hot.iter().any(|r| r.id == id) {
            self.reveal(id);
        }
        let r = self.hot.iter().find(|r| r.id == id)?;
        Some(((r.x + r.w / 2.0) * self.scale, (r.y + r.h / 2.0) * self.scale))
    }

    /// The middle of a control that is on show now, in window pixels (nothing is brought up for it).
    pub fn center_of_hot(&mut self, id: Id) -> Option<(f32, f32)> {
        self.render();
        let r = self.hot.iter().find(|r| r.id == id)?;
        Some(((r.x + r.w / 2.0) * self.scale, (r.y + r.h / 2.0) * self.scale))
    }

    /// Press the control `id` as if it was clicked (used by the preview tool and tests).
    pub fn press(&mut self, id: Id) -> Option<Act> {
        let (x, y) = self.center_of(id)?;
        let _ = self.mouse_move(x, y);
        let down = self.mouse_down(x, y);
        let up = self.mouse_up(x, y);
        up.or(down)
    }
}
