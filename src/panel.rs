//! The settings window's contents, drawn by ourselves: a side list of pages on the left, the settings of the chosen page on the right,
//! like an ordinary Windows app. This file only knows about pixels and mouse positions; `settings_win.rs` puts it into a window.

#![allow(non_snake_case)] // (the palette's colours are named in capitals on purpose: CARD, EDGE, TEXT, DIM)

use crate::gfx::{fill_rrect, Fonts, Weight};
use crate::settings::{AskProvider, AskScope, MaxMode, Settings};
use crate::lyrics::{parse_lrc, Found};
use crate::ui::{ArtData, Env, Hit, MediaInfo, Need, NotifData, Ui};
use tiny_skia::{Color, Mask, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// width of the list of pages (logical pixels)
const SIDE: f32 = 224.0;
/// The colours of one theme.
#[derive(Clone, Copy)]
pub struct Palette {
    pub name: &'static str,
    pub win_bg: [u8; 3],
    pub page_bg: [u8; 3],
    pub card: [u8; 3],
    pub card_hover: [u8; 3],
    pub edge: [u8; 3],
    pub text: [u8; 3],
    pub dim: [u8; 3],
    pub accent: [u8; 3],
    /// text on top of the accent colour
    pub on_accent: [u8; 3],
    pub nav_on: [u8; 3],
    pub nav_hover: [u8; 3],
    pub light: bool,
    /// the colour of the soft glows in the background (None: the colour of the open page)
    pub tint: Option<[u8; 3]>,
    /// the colours of the six pages (None: the usual bright ones)
    pub cats: Option<[[u8; 3]; 6]>,
}

/// The one look of the app, in the colours of Bloop: black like the island, cream cards, orange.
pub const THEMES: [Palette; 1] = [
    Palette { name: "Bloop", win_bg: [15, 15, 14], page_bg: [22, 22, 20], card: [34, 33, 30], card_hover: [46, 44, 40], edge: [64, 61, 55], text: [246, 240, 226], dim: [170, 163, 146], accent: [255, 106, 26], on_accent: [26, 14, 6], nav_on: [46, 44, 40], nav_hover: [30, 29, 27], light: false, tint: Some([15, 15, 14]), cats: Some([[255, 122, 36]; 6]) },
];

pub const PAGES: [&str; 6] = ["General", "Music", "Notifications", "Windows", "Look", "Updates"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Id {
    Nav(u8),
    Autostart,
    Pill,
    PlayerFront,
    Lyrics,
    Eq,
    Notif,
    Bubble,
    CardSecs,
    Test,
    MaxOpt(u8),
    /// "Ask screen": the switch, the provider (0 Gemini / 1 Claude), the scope (0 window / 1 whole screen), the key button, and a note
    AskEnabled,
    AskProvider(u8),
    AskScope(u8),
    /// 0 fast model (the default), 1 careful model
    AskSpeed(u8),
    /// the button that starts listening for a new shortcut
    AskHotkey,
    AskKey,
    AskKeyCheck,
    AskKeyDelete,
    AskNote,
    FsHide,
    GameCalm,
    Scale,
    Speed,
    CheckUpd,
    CheckNow,
    Reset,
    Quit,
    InstallFile,
    Save,
    Discard,
    /// the little buttons under the preview
    DemoNotif,
    DemoMax,
    DemoFs,
    DemoStatus,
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
    Theme(u8),
    LyrAnim(u8),
    Logo,
    /// the little cross of the card that holds a page's settings
    Close,
    /// a small planet round a page's capsule: one group of the page's settings
    Group(u8),
    /// the small Quit button in the top bar, and the two answers of its question
    QuitTop,
    QuitYes,
    QuitNo,
    /// Bloop while he is at home (poking him makes him squish)
    Poke,
    /// Bloop while a page is open (pressing him goes back)
    Planet,
}

/// What is known about the API key of Ask screen for one service.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KeyStatus {
    /// no key is saved
    NotSet,
    /// a key is saved, and has not been tried yet
    Saved,
    /// the service is being asked whether it accepts the key
    Checking,
    /// the service accepted the key
    Active,
    /// the service refused the key
    Rejected,
    /// a key is saved, but the check found no connection
    NoConnection,
}

impl KeyStatus {
    pub fn is_saved(self) -> bool {
        self != KeyStatus::NotSet
    }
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
    /// "Use key from clipboard" was pressed, for this provider
    AskKey(AskProvider),
    /// "Check key" (ask the service whether it accepts the key), "Remove key"
    AskKeyCheck(AskProvider),
    AskKeyDelete(AskProvider),
}

/// The groups of a page, the small planets that come out of its capsule: a name and what is in it. (A page without groups shows its card at once.)
fn groups(page: u8) -> &'static [(&'static str, &'static [Id])] {
    match page {
        0 => &[("Startup", &[Id::Autostart, Id::Reset, Id::Quit]), ("Ask", &[Id::AskEnabled, Id::AskScope(0), Id::AskHotkey, Id::AskNote]), ("Model", &[Id::AskProvider(0), Id::AskSpeed(0)]), ("API key", &[Id::AskKey, Id::AskKeyCheck, Id::AskKeyDelete])],
        1 => &[("Pill", &[Id::Pill, Id::PlayerFront]), ("Lyrics", &[Id::Lyrics, Id::LyrAnim(0)]), ("Player", &[Id::PlayerVolume, Id::Eq])],
        2 => &[("Cards", &[Id::Notif, Id::Bubble, Id::HidePopups, Id::CardSecs, Id::Test]), ("Pills", &[Id::StatusPills, Id::DevicePills, Id::DownloadPill, Id::CopiedPill]), ("Privacy", &[Id::PrivacyDots, Id::DndQuiet])],
        3 => &[("Notch", &[Id::MaxOpt(0)]), ("Games", &[Id::FsHide, Id::GameCalm])],
        4 => &[("Sound", &[Id::Sounds, Id::Volume]), ("Island", &[Id::Mascot, Id::Scale, Id::Speed])],
        _ => &[],
    }
}

/// The same thing, whatever its number (the three radio options are one row, the themes one row).
/// A little number for an id (it only shifts the waves of the water a bit).
fn id_num(id: Id) -> u32 {
    match id {
        Id::CardSecs => 1,
        Id::Scale => 2,
        Id::Speed => 3,
        Id::Volume => 4,
        _ => 5,
    }
}

fn same_kind(a: Id, b: Id) -> bool {
    std::mem::discriminant(&a) == std::mem::discriminant(&b)
}

/// The name under a switch's round button and the picture on it.
fn icon_for(id: Id) -> (&'static str, u8) {
    match id {
        Id::Autostart => ("Startup", 0),
        Id::Pill => ("Music pill", 1),
        Id::PlayerFront => ("Hide", 2),
        Id::Lyrics => ("Lyrics", 3),
        Id::PlayerVolume => ("Volume", 4),
        Id::Eq => ("Equalizer", 5),
        Id::Notif => ("Island", 6),
        Id::Bubble => ("Bubble", 7),
        Id::HidePopups => ("Only Bloop", 8),
        Id::StatusPills => ("Status", 9),
        Id::DevicePills => ("Bluetooth", 10),
        Id::PrivacyDots => ("Mic dot", 11),
        Id::DownloadPill => ("Download", 12),
        Id::CopiedPill => ("Copied", 13),
        Id::DndQuiet => ("DND", 14),
        Id::FsHide => ("Full-screen", 15),
        Id::GameCalm => ("Gaming", 16),
        Id::Sounds => ("Sounds", 17),
        Id::Mascot => ("Face", 18),
        _ => ("Auto check", 19),
    }
}

enum Row {
    /// id, title, description, on
    Toggle(Id, &'static str, &'static str, bool),
    /// id, title, description, value, min, max, text
    Slider(Id, &'static str, &'static str, f32, f32, f32, String),
    /// title, description, chosen, options
    Radio(&'static str, &'static str, usize, [&'static str; 3]),
    /// the theme picker: chosen (there is only one look now, so it is never made)
    #[allow(dead_code)]
    Themes(u8),
    /// how the lyrics move: chosen
    LyrAnims(u8),
    /// a choice of a few: the id of option n, title, chosen, (name, description) of each
    Pick(fn(u8) -> Id, &'static str, usize, Vec<(&'static str, &'static str)>),
    /// a line of small text
    Note(Id, String),
    /// id, title, description, button text, style (0 normal / 1 primary / 2 danger)
    Button(Id, &'static str, String, String, u8),
}

impl Row {
}

struct Hot {
    id: Id,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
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
    /// is there an API key saved for Ask screen, for Gemini and for Claude (the window only shows whether, never the key)
    ask_keys: [KeyStatus; 2],
    /// is the window waiting for the keys of a new shortcut, and what it wants to tell about the last try
    capturing_hotkey: bool,
    hotkey_hint: &'static str,
    scroll: f32,
    max_scroll: f32,
    hot: Vec<Hot>,
    hover: Option<Id>,
    down: Option<Id>,
    drag: Option<Id>,
    /// moving values (switch positions): id, now, target
    anim: Vec<(Id, f32, f32)>,
    /// the live island at the top: the real island, with the settings applied to it
    preview: Ui,
    demo_max: bool,
    /// how far the pretend window has come to the top of the screen (0 floating lower down, 1 maximized), and whether the island has already turned into a notch for it
    max_anim: f32,
    max_env: bool,
    demo_fs: bool,
    /// a short demonstration that is running in the live island (what, until when) after a setting was changed
    demo_until: Option<(u8, f32)>,
    /// when the mouse or wheel was last used (the window draws 60 pictures a second only while it is being used, 30 while it just sits there)
    last_input: f32,
    /// how far the live island is open (0..1): the satellites make way for it
    open_k: f32,
    /// how far the card has shrunk away to leave the room to the island while it shows something by itself (0 there, 1 gone)
    card_hide: f32,
    /// is the top bar asking "Quit Bloop?"
    quit_ask: bool,
    /// is a tank of water on show (its water and bubbles move all the time, so the card is drawn again every picture)
    tank_seen: bool,
    /// how far the zoom into the open page has gone (0..1), and which page it is
    zoom_t: f32,
    zoom_page: u8,
    /// where the mouse is (logical px) for Bloop's eyes, when he was last poked or a switch was flipped, and how much the water in the tanks is sloshing
    mouse_l: Option<(f32, f32)>,
    bounce_t: f32,
    /// when he was last woken from his sleep (for the start)
    woke_t: f32,
    /// where his eyes are looking now (they ease towards where they want to look) and when that was last moved
    look_cur: (f32, f32),
    look_t: f32,
    slosh: f32,
    drag_y0: f32,
    /// the group whose things are on show (the group pressed takes over after the old things have popped away), and when it was pressed
    group_shown: u8,
    swap_t: f32,
    /// the card's height as drawn (it eases to the height of what is on it)
    sheet_disp: f32,
    /// Bloop peeking out from behind the card: which side, how far out (0..1), what he is doing (0 coming out, 1 staying, 2 going back), for how long, and a little luck
    peek_side: u8,
    peek_k: f32,
    peek_state: u8,
    peek_clock: f32,
    peek_hold: f32,
    rng: u32,
    /// how far each satellite has stepped aside along the orbit to leave the open card free (radians), and where it is going
    sat_shift: [f32; 6],
    sat_shift_target: [f32; 6],
    /// a short opening of the live island to show what a setting does (until when, and whether it switched the lyrics on)
    demo_open_until: Option<f32>,
    demo_lyrics: bool,
    /// does the short demonstration open the island (the player), or only show it as it is (the lyrics in the pill)?
    demo_island: bool,
    preview_pct: u32,
    /// where the preview stage is (logical) and where the island's own picture starts inside the window (physical)
    stage: (f32, f32, f32, f32),
    canvas_at: (f32, f32),
    cursor_in: bool,
    preview_hand: bool,
    preview_down: bool,
    status_n: usize,
    notif_n: usize,
    /// everything must be drawn again (otherwise only the live island moves)
    needs_full: bool,
    stage_pm: Option<Pixmap>,
    stage_bg: Option<Pixmap>,
    stage_mask: Option<Mask>,
    /// seconds since the window opened (drives the little animations)
    t_anim: f32,
    /// seconds since the page changed (the rows slide in one after another)
    page_anim: f32,
    /// where the highlight in the page list is (it glides)
    #[allow(dead_code)]
    nav_y: f32,
    /// the theme being faded to, the colours it came from, and how far the fade is (0..1)
    pal_theme: u8,
    pal_prev: Option<Palette>,
    pal_k: f32,
    ripples: Vec<Ripple>,
    /// seconds since the logo was clicked (-1: not now)
    burst: f32,
    /// the live island needs to be drawn again
    stage_force: bool,
    /// where the wheel wants the page to be (the page eases there)
    scroll_to: f32,
    stage_valid: bool,
    stage_direct: bool,
    /// is the window the one in front, and is it on show at all (not minimized)? A window in the background draws a few pictures a second, a minimized one none.
    active: bool,
    visible: bool,
    /// the card's shadow, edge and cream body, made once for a size (key: width and height in pixels)
    card_chrome: Option<((u32, u32, u32), Pixmap)>,
    /// Bloop's body (the bubble: rim, fill and shine) for a few sizes, made once each (key: width and height in pixels)
    mascot_bodies: Vec<((u32, u32, u32, bool), Pixmap)>,
    /// the builder's extras (see developer.txt)
    dev: bool,
    /// a slider drag: where the mouse went down and what the value was then
    drag_x0: f32,
    drag_v0: f32,
    /// the last picture that was shown (to send only what changed)
    shown: Vec<u8>,
    /// how "chosen" each dock button is (they swell and bounce)
    dock_k: [f32; 6],
    bg_cache: Option<((u32, u32, u8, u8), Pixmap)>,
    /// the dots, rings and lines of the stage (made once per size and colours), and the scale the live island is drawn at
    preview_sc: f32,
    /// the page just chosen and when (a ring spreads from its satellite), and how far the mouse has lifted each satellite (0..1)
    pulse: (u8, f32),
    sat_hov: [f32; 6],
    /// is the card with a page's settings open, how tall it was last time, and where it is (logical)
    open: bool,
    sheet_h: f32,
    card_rect: (f32, f32, f32, f32),
    /// which of the hot regions belong to the card (they win over what lies under it)
    card_hot: (usize, usize),
    /// the card's pixels in the rows of the stage (drawn over the island again every picture without drawing the whole window)
    card_strip: Option<(i32, i32, Pixmap)>,
    /// the satellites' pictures, kept while nothing about them changes
    /// pictures kept for the card's layers (made once, then only the part that was drawn on is wiped)
    layers: Vec<(Pixmap, (i32, i32, i32, i32))>,
    /// when a layer was last taken or given back (they are the size of the window: they are let go when nothing has moved for a while)
    layer_t: f32,
    sat_cache: [Option<((u8, u8, u32, u8, bool, String, u32), Pixmap)>; 6],
    /// how far round the satellites have gone (radians), and how fast they go now (0 = still, 1 = their slow pace)
    orbit: f32,
    orbit_v: f32,
    /// which group of the page's settings is open
    group: u8,
}

/// A ripple that spreads from where a row or button was pressed.
struct Ripple {
    x: f32,
    y: f32,
    t0: f32,
    rect: (f32, f32, f32, f32),
}

/// height of the bar at the top
const TOPBAR: f32 = 56.0;
/// The stage: the live island in the middle, the pages as satellites on both sides of it (logical pixels, window at the top).
const STAGE_Y: f32 = 62.0;
const STAGE_H: f32 = 480.0;
/// the width of the column each side that the island leaves free
const SIDE_COL: f32 = 188.0;
const SAT_W: f32 = 160.0;
const SAT_H: f32 = 56.0;
/// At home Bloop is a pill like the island: this much wider and this much lower than a circle of radius 56 (at size 1). Peeking out from behind
/// a card he is a round bubble.
/// seconds without the mouse before Bloop falls asleep
const BLOOP_SLEEP_AFTER: f32 = 20.0;
const PILL_W: f32 = 1.34;
const PILL_H: f32 = 0.8;

/// A thing on a page, as it is drawn: switches are chips, sliders are dials, themes are orbs.
enum Piece {
    Heading(String),
    Text(String),
    Chip { id: Id, label: String, desc: String, on: bool, radio: bool },
    Action { id: Id, label: String, style: u8 },
    Dial { id: Id, label: String, v: f32, lo: f32, hi: f32, val: String, unit: String },
    Orb(u8, &'static str, bool),
    /// a switch as a round button: id, name, picture, on
    Icon { id: Id, label: &'static str, glyph: u8, on: bool },
}

const SUBTITLES: [&str; 6] = [
    "The basics.",
    "Tune the little pill that follows your songs.",
    "How loudly (or quietly) the world gets to knock.",
    "Manners for when windows get in the way.",
    "Make it yours: colours, size, sounds, speed.",
    "Keep Bloop fresh.",
];

/// A made-up song for the preview (a gradient cover, so the equalizer takes its colour from it).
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

/// Put `src` (premultiplied) over `dst` at (dx, dy): transparent pixels are skipped, solid ones copied, the rest blended.
/// (A plain loop: much faster than the general drawing routine for big pictures.)
/// Put the part `r` (x, y, w, h in pixels) of a layer over a picture, with some opacity (only that part is blended, pixel by pixel; empty pixels are skipped).
fn composite_region(dst: &mut Pixmap, layer: &Pixmap, r: (i32, i32, i32, i32), opacity: f32) {
    let (x0, y0) = (r.0.max(0), r.1.max(0));
    let (x1, y1) = ((r.0 + r.2).min(layer.width() as i32).min(dst.width() as i32), (r.1 + r.3).min(layer.height() as i32).min(dst.height() as i32));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let q = (opacity.clamp(0.0, 1.0) * 256.0) as u32;
    let stride = layer.width() as usize * 4;
    let src = layer.data();
    let dd = dst.data_mut();
    if q >= 256 {
        // full strength: transparent pixels are skipped, solid ones copied, the rest blended (most of a card is solid)
        for y in y0 as usize..y1 as usize {
            let row = y * stride;
            let (a, b) = (row + x0 as usize * 4, row + x1 as usize * 4);
            for (d, s) in dd[a..b].chunks_exact_mut(4).zip(src[a..b].chunks_exact(4)) {
                match s[3] {
                    0 => {}
                    255 => d.copy_from_slice(s),
                    sa => {
                        let inv = 255 - sa as u32;
                        for k in 0..4 {
                            d[k] = (s[k] as u32 + (d[k] as u32 * inv + 127) / 255).min(255) as u8;
                        }
                    }
                }
            }
        }
        return;
    }
    for y in y0 as usize..y1 as usize {
        let row = y * stride;
        for x in x0 as usize..x1 as usize {
            let o = row + x * 4;
            let sa = src[o + 3] as u32;
            if sa == 0 {
                continue;
            }
            let sa = (sa * q) >> 8;
            let inv = 255 - sa;
            for c in 0..4 {
                dd[o + c] = (((src[o + c] as u32 * q) >> 8) + (dd[o + c] as u32 * inv + 127) / 255).min(255) as u8;
            }
        }
    }
}

/// The same, with some opacity (0..1).
fn blit_alpha(dst: &mut Pixmap, src: &Pixmap, dx: i32, dy: i32, opacity: f32) {
    let (dw, dh) = (dst.width() as i32, dst.height() as i32);
    let (sw, sh) = (src.width() as i32, src.height() as i32);
    let x0 = dx.max(0);
    let x1 = (dx + sw).min(dw);
    if x1 <= x0 {
        return;
    }
    let q = (opacity.clamp(0.0, 1.0) * 256.0) as u32;
    let sdata = src.data();
    let ddata = dst.data_mut();
    for y in dy.max(0)..(dy + sh).min(dh) {
        let srow = (((y - dy) * sw + (x0 - dx)) * 4) as usize;
        let drow = ((y * dw + x0) * 4) as usize;
        let n = ((x1 - x0) * 4) as usize;
        for (d, s) in ddata[drow..drow + n].chunks_exact_mut(4).zip(sdata[srow..srow + n].chunks_exact(4)) {
            if s[3] == 0 {
                continue;
            }
            let inv = 255 - ((s[3] as u32 * q) >> 8);
            for k in 0..4 {
                d[k] = (((s[k] as u32 * q) >> 8) + (d[k] as u32 * inv + 127) / 255).min(255) as u8;
            }
        }
    }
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

impl Panel {
    /// The default (and smallest) size of the window's inside, logical pixels.
    pub const DEFAULT_SIZE: (f32, f32) = (980.0, 810.0);
    pub const MIN_SIZE: (f32, f32) = (780.0, 640.0);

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
            page: 0,
            scroll: 0.0,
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
            last_input: -10.0,
            open_k: 0.0,
            card_hide: 0.0,
            quit_ask: false,
            tank_seen: false,
            zoom_t: 0.0,
            zoom_page: 0,
            mouse_l: None,
            bounce_t: -10.0,
            woke_t: -100.0,
            look_cur: (0.0, 0.0),
            look_t: 0.0,
            slosh: 0.0,
            drag_y0: 0.0,
            group_shown: 0,
            ask_keys: [KeyStatus::NotSet; 2],
            capturing_hotkey: false,
            hotkey_hint: "",
            swap_t: -10.0,
            sheet_disp: 260.0,
            peek_side: 0,
            peek_k: 0.0,
            peek_state: 0,
            peek_clock: 0.0,
            peek_hold: 4.0,
            rng: 0x9e3779b9,
            sat_shift: [0.0; 6],
            sat_shift_target: [0.0; 6],
            demo_open_until: None,
            demo_lyrics: false,
            demo_island: true,
            preview_pct: 100,
            stage: (0.0, 0.0, 0.0, 0.0),
            canvas_at: (0.0, 0.0),
            cursor_in: false,
            preview_hand: false,
            preview_down: false,
            status_n: 0,
            notif_n: 0,
            needs_full: true,
            stage_pm: None,
            stage_bg: None,
            stage_mask: None,
            t_anim: 0.0,
            page_anim: 0.0,
            nav_y: 84.0,
            pal_theme: 0,
            pal_prev: None,
            pal_k: 1.0,
            ripples: Vec::new(),
            burst: -1.0,
            stage_force: true,
            scroll_to: 0.0,
            stage_valid: false,
            stage_direct: false,
            active: true,
            visible: true,
            card_chrome: None,
            mascot_bodies: Vec::new(),
            dev: std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("DynamicIsland").join("developer.txt").exists()).unwrap_or(false),
            drag_x0: 0.0,
            drag_v0: 0.0,
            shown: Vec::new(),
            dock_k: [0.0; 6],
            bg_cache: None,
            preview_sc: 0.0,
            pulse: (0, -10.0),
            sat_hov: [0.0; 6],
            open: false,
            sheet_h: 260.0,
            card_rect: (0.0, 0.0, 0.0, 0.0),
            card_hot: (0, 0),
            card_strip: None,
            layers: Vec::new(),
            layer_t: 0.0,
            sat_cache: [None, None, None, None, None, None],
            orbit: 0.0,
            orbit_v: 1.0,
            group: 0,
        };
        p.pal_theme = p.s.theme;
        p.status = format!("Updates come from github.com/{}", p.s.update_repo);
        p.resize(size_px.0, size_px.1);
        p.start_preview();
        p
    }

    /// How much bigger than life the island on the stage is: as big as the space between the satellites allows.
    fn stage_k(&self) -> f32 {
        ((self.w - 2.0 * SIDE_COL) / 400.0).clamp(0.85, 1.1 + 0.4 * (self.stage_dy() / 300.0).min(1.0))
    }

    /// How tall the stage is: the window under the top bar (never less than a small window's).
    fn stage_h(&self) -> f32 {
        (self.h - STAGE_Y - 14.0).max(STAGE_H)
    }

    /// How far everything is moved down to stay in the middle of a tall window.
    fn stage_dy(&self) -> f32 {
        (self.stage_h() / 2.0 - STAGE_H / 2.0).max(0.0)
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
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as usize).unwrap_or(0);
        let keys = ["wifi", "bluetooth", "airplane", "dnd", "nightlight", "energy", "hotspot", "cellular"];
        self.status_n += 1;
        if self.status_n % 3 == 0 {
            use crate::deviceicons::Kind;
            let devs = [("JBL Flip 6", Kind::Speaker), ("AirPods Pro", Kind::Earbuds), ("Xbox Wireless Controller", Kind::Controller), ("WH-1000XM5", Kind::Headphones), ("MX Keys", Kind::Keyboard), ("MX Master 3", Kind::Mouse)];
            let (name, kind) = devs[(self.status_n / 3 + t / 7) % devs.len()];
            self.preview.push_status(StatusData::Device { name: name.into(), kind, connected: true });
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

    /// After a setting was changed: the live island shows, briefly, what that setting does (a notification, a pill, a notch ...).
    fn demo_for(&mut self, id: Id) {
        use crate::ui::{Sound, StatusData};
        let s = self.s.clone();
        let until = self.t_anim;
        match id {
            Id::Notif if s.notifications => self.demo_notification(),
            Id::Bubble | Id::HidePopups | Id::DndQuiet | Id::CardSecs => self.demo_notification(),
            Id::StatusPills if s.status_pills => self.preview.push_status(StatusData::Sys { key: "wifi".into(), on: true }),
            Id::DevicePills if s.device_pills => self.preview.push_status(StatusData::Device { name: "AirPods Pro".into(), kind: crate::deviceicons::Kind::Earbuds, connected: true }),
            Id::PrivacyDots if s.privacy_dots => self.preview.push_status(StatusData::Privacy { kind: "microphone".into(), app: "Chrome".into() }),
            Id::DownloadPill if s.download_pill => self.preview.push_status(StatusData::Download { name: "Bloop.exe".into(), bytes: 2_400_000, done: false }),
            Id::CopiedPill if s.copied_pill => self.preview.push_status(StatusData::Copied { kind: "Text".into() }),
            Id::AskEnabled if s.ask_enabled => self.preview.ask_answer("Your answers show up here.\n\nClick one to copy it.", 7.0),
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
            _ => {}
        }
    }

    /// Open the live island by itself for a few seconds (the lyrics on, starting at the beginning of a line, if asked).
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

    /// Show the lyrics in the island's pill (it does not open): a line moves in, or the words light up, in the style that was chosen.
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

    /// A transparent layer the size of the window, to draw the card on: one kept from before when there is one (wiped where it was drawn on).
    fn take_layer(&mut self, w: u32, h: u32, region: (i32, i32, i32, i32)) -> Option<Pixmap> {
        self.layer_t = self.t_anim;
        if let Some(i) = self.layers.iter().position(|(p, _)| p.width() == w && p.height() == h) {
            let (mut p, old) = self.layers.swap_remove(i);
            let (x0, y0) = (old.0.min(region.0).max(0), old.1.min(region.1).max(0));
            let (x1, y1) = ((old.0 + old.2).max(region.0 + region.2).min(w as i32), (old.1 + old.3).max(region.1 + region.3).min(h as i32));
            if x1 > x0 && y1 > y0 {
                let stride = w as usize * 4;
                let data = p.data_mut();
                for row in y0 as usize..y1 as usize {
                    data[row * stride + x0 as usize * 4..row * stride + x1 as usize * 4].fill(0);
                }
            }
            return Some(p);
        }
        self.layers.clear();
        Pixmap::new(w, h)
    }

    fn give_layer(&mut self, p: Pixmap, region: (i32, i32, i32, i32)) {
        self.layer_t = self.t_anim;
        if self.layers.len() < 2 {
            self.layers.push((p, region));
        }
    }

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
                self.stage_valid = false;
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

    /// The draft was applied: it is now what the running island has.
    /// Sounds the live island wants to play (the window plays them with the draft's volume).
    pub fn take_sounds(&mut self) -> Vec<crate::ui::Sound> {
        self.preview.take_sounds()
    }

    pub fn mark_saved(&mut self) {
        self.needs_full = true;
        self.saved = self.s.clone();
        self.saved_autostart = self.autostart;
    }

    fn discard(&mut self) {
        self.s = self.saved.clone();
        self.autostart = self.saved_autostart;
        self.sync_preview();
    }

    /// Put the card with the page's settings away (the page stays chosen: pressing its capsule again brings the card back).
    pub fn close_card(&mut self) {
        if self.open {
            self.preview.play_sound(crate::ui::Sound::Close);
            self.open = false;
            self.needs_full = true;
            self.scroll = 0.0;
            self.scroll_to = 0.0;
        }
    }

    pub fn set_page(&mut self, page: u8) {
        self.needs_full = true;
        self.capturing_hotkey = false;
        if self.page != page || !self.open {
            self.page_anim = 0.0;
            self.pulse = (page.min(PAGES.len() as u8 - 1), self.t_anim);
        }
        if !self.open {
            // the page opens with a soft "bloop"
            self.preview.play_sound(crate::ui::Sound::Bubble);
        }
        self.open = true;
        if self.page != page.min(PAGES.len() as u8 - 1) {
            self.group = 0;
            self.group_shown = 0;
        }
        self.page = page.min(PAGES.len() as u8 - 1);
        self.zoom_page = self.page;
        self.scroll = 0.0;
        self.scroll_to = 0.0;
    }

    pub fn set_status(&mut self, text: &str, ready: bool) {
        self.needs_full = true;
        self.status = text.to_string();
        self.ready = ready;
        self.busy = false;
    }

    /// Tell the window which API keys for Ask screen are saved.
    pub fn set_ask_keys(&mut self, gemini: KeyStatus, claude: KeyStatus) {
        if self.ask_keys != [gemini, claude] {
            self.ask_keys = [gemini, claude];
            self.needs_full = true;
        }
    }

    /// Is the window waiting for the keys of a new shortcut? (Then the keys must not do anything else.)
    pub fn capturing_keys(&self) -> bool {
        self.capturing_hotkey
    }

    /// A key went down while the window waits for a new shortcut. `ctrl`, `alt`, `shift`: which modifiers are held. Esc gives up; a
    /// modifier on its own is waited out; a usable combination becomes the draft's shortcut (applied when "Save" is pressed).
    pub fn key_down(&mut self, vk: u32, ctrl: bool, alt: bool, shift: bool) -> Option<Act> {
        if !self.capturing_hotkey {
            return None;
        }
        self.needs_full = true;
        if vk == 0x1B {
            self.capturing_hotkey = false;
            self.hotkey_hint = "";
            return None;
        }
        // Shift, Ctrl, Alt (and their left / right ones), and the Windows keys: not a key of a shortcut by themselves
        if matches!(vk, 0x10 | 0x11 | 0x12 | 0xA0..=0xA5 | 0x5B | 0x5C) {
            return None;
        }
        match crate::ask::Hotkey::new(ctrl, alt, shift, vk) {
            Some(h) => {
                self.capturing_hotkey = false;
                self.hotkey_hint = "";
                if h.text() == self.s.ask_hotkey {
                    return None;
                }
                self.s.ask_hotkey = h.text();
                self.sync_preview();
                Some(Act::Changed(self.s.clone()))
            }
            None => {
                self.hotkey_hint = if ctrl || alt || shift { "That key cannot be used." } else { "Hold Ctrl, Alt or Shift as well." };
                None
            }
        }
    }

    /// What is known about the key of the provider that is chosen in the window?
    fn ask_key_status(&self) -> KeyStatus {
        self.ask_keys[matches!(self.s.ask_provider, AskProvider::Claude) as usize]
    }

    pub fn set_busy(&mut self, text: &str) {
        self.needs_full = true;
        self.status = text.to_string();
        self.busy = true;
    }

    pub fn pal(&self) -> Palette {
        let to = THEMES[(self.pal_theme as usize).min(THEMES.len() - 1)];
        match &self.pal_prev {
            Some(from) if self.pal_k < 1.0 => {
                let k = self.pal_k * self.pal_k * (3.0 - 2.0 * self.pal_k);
                let m = |a: [u8; 3], b: [u8; 3]| mix(a, b, k);
                Palette { name: to.name, win_bg: m(from.win_bg, to.win_bg), page_bg: m(from.page_bg, to.page_bg), card: m(from.card, to.card), card_hover: m(from.card_hover, to.card_hover), edge: m(from.edge, to.edge), text: m(from.text, to.text), dim: m(from.dim, to.dim), accent: m(from.accent, to.accent), on_accent: m(from.on_accent, to.on_accent), nav_on: m(from.nav_on, to.nav_on), nav_hover: m(from.nav_hover, to.nav_hover), light: to.light , tint: to.tint, cats: to.cats }
            }
            _ => to,
        }
    }

    /// For the window's title bar: (dark?, colour as a Windows COLORREF 0x00BBGGRR).
    pub fn title_colors(&self) -> (bool, u32) {
        let t = THEMES[(self.pal_theme as usize).min(THEMES.len() - 1)];
        let c = t.win_bg;
        (!t.light, (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32)
    }

    fn rows(&self) -> Vec<Row> {
        let s = &self.s;
        match self.page {
            0 => vec![
                Row::Toggle(Id::Autostart, "Start with Windows", "Open the island automatically when you sign in (applied when you press Save)", self.autostart),
                Row::Button(Id::Reset, "Reset all settings", "Put every setting back to how it was at the start (press Save to apply)".into(), "Reset".into(), 0),
                Row::Button(Id::Quit, "Quit Bloop", "Close the island completely".into(), "Quit".into(), 2),
                Row::Toggle(Id::AskEnabled, "Ask screen", "Press the hotkey and Bloop looks at your screen, finds the question and answers it in the island. Off until you turn it on", s.ask_enabled),
                Row::Button(Id::AskKey, "API key", match self.ask_key_status() {
                    KeyStatus::NotSet => "Not set. Copy your key, then press the button.".into(),
                    KeyStatus::Saved => "Saved on this PC (encrypted for your Windows account). Not checked yet.".into(),
                    KeyStatus::Checking => "Checking with the service ...".into(),
                    KeyStatus::Active => "Active: the service accepted this key.".into(),
                    KeyStatus::Rejected => "Refused: the service did not accept this key. Copy a new one and press the button.".into(),
                    KeyStatus::NoConnection => "Saved, but it could not be checked (no connection).".into(),
                }, "Use key from clipboard".into(), if matches!(self.ask_key_status(), KeyStatus::NotSet | KeyStatus::Rejected) { 1 } else { 0 }),
                Row::Button(Id::AskKeyCheck, "Check key", String::new(), "Check key".into(), 0),
                Row::Button(Id::AskKeyDelete, "Remove key", String::new(), "Remove key".into(), 2),
                Row::Pick(Id::AskProvider, "Who answers", match s.ask_provider { AskProvider::Gemini => 0, AskProvider::Claude => 1 }, vec![("Gemini", "Google's Gemini (a free key exists, see the note)"), ("Claude", "Anthropic's Claude (a paid key)")]),
                Row::Pick(Id::AskScope, "What it looks at", match s.ask_scope { AskScope::Window => 0, AskScope::Screen => 1 }, vec![("Window", "Only the window in front"), ("Screen", "Everything on the screen")]),
                Row::Pick(Id::AskSpeed, "Speed", if s.ask_model.is_empty() { 0 } else { 1 }, vec![("Fast", "A small, quick model: the answer comes in a few seconds"), ("Careful", "A bigger model: better for hard questions, but it can take much longer")]),
                Row::Button(
                    Id::AskHotkey,
                    "Shortcut",
                    if self.capturing_hotkey {
                        format!("Press the new keys now: hold Ctrl, Alt or Shift and press a key. Esc cancels. {}", self.hotkey_hint)
                    } else {
                        format!("Ask about the screen with {}.", s.ask_hotkey)
                    },
                    if self.capturing_hotkey { "Waiting for the keys ...".into() } else { "Change shortcut".into() },
                    if self.capturing_hotkey { 1 } else { 0 },
                ),
                Row::Note(Id::AskNote, match s.ask_provider {
                    AskProvider::Gemini => "Only when you press the hotkey, one picture of the window goes to Google. On Gemini's free tier Google may use it to improve its products; a paid key does not allow that. Nothing is kept by Bloop.".into(),
                    AskProvider::Claude => "Only when you press the hotkey, one picture of the window goes to Anthropic. Nothing is kept by Bloop.".into(),
                }),
            ],
            1 => vec![
                Row::Toggle(Id::Pill, "Small pill while music plays", "Show the cover and equalizer at the top while a song plays", s.show_music_pill),
                Row::Toggle(Id::PlayerFront, "Hide it while the music app is in front", "No need for the pill when the player's own window is open", s.hide_when_player_front),
                Row::Toggle(Id::Lyrics, "Lyrics button", "Show a lyrics button in the player (lyrics come from lrclib.net)", s.lyrics_button),
                Row::LyrAnims(s.lyrics_anim),
                Row::Toggle(Id::PlayerVolume, "Volume slider in the player", "Change the volume of the music right from the open player", s.player_volume),
                Row::Toggle(Id::Eq, "Equalizer in the cover's colour", "Otherwise the equalizer is white", s.accent_eq),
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
                Row::Toggle(Id::DndQuiet, "Respect Do Not Disturb", "While it is on, notifications are only listed in the island's home view", s.dnd_quiet),
                Row::Slider(Id::CardSecs, "How long a card stays", "Seconds before it goes away", s.card_secs as f32, 2.0, 20.0, format!("{} s", s.card_secs)),
                Row::Button(Id::Test, "Test", "Show a test notification now".into(), "Show".into(), 0),
            ],
            3 => vec![
                Row::Radio("Under a maximized window", "What the island does when a window covers the top of the screen", match s.maximized { MaxMode::Notch => 0, MaxMode::Hide => 1, MaxMode::Normal => 2 }, ["Become a slim notch", "Hide (move the mouse to the top edge to bring it back)", "Do nothing"]),
                Row::Toggle(Id::FsHide, "Hide for full-screen apps", "Videos and games get the whole screen", s.fullscreen_hide),
                Row::Toggle(Id::GameCalm, "Calm while gaming", "While a game or another full-screen app is in front, Bloop pauses its animations, sounds and watching, so it takes almost nothing", s.pause_in_games),
            ],
            4 => vec![
                Row::Toggle(Id::Sounds, "Sound effects", "Soft sounds for notifications, status pills and the play, pause and skip buttons (hovering is silent)", s.sounds),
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
                    Row::Button(Id::CheckNow, "Bloop", format!("Version {} - {}", crate::version::VERSION, self.status), label, style),
                ];
                // only for whoever builds Bloop: a file named developer.txt in %APPDATA%\DynamicIsland turns this on
                if self.dev {
                    rows.push(Row::Button(Id::InstallFile, "Install from a file", "Pick a newer Bloop.exe on this PC (to try a build before it is published)".into(), "Choose file...".into(), 0));
                }
                rows
            }
        }
    }

    /// Moves the switches (and the live island) forward. True while something still moves.
    pub fn tick(&mut self, dt: f32) -> bool {
        let mut moving = false;
        for a in self.anim.iter_mut() {
            let d = a.2 - a.1;
            if d.abs() > 0.001 {
                let step = dt * 10.0;
                a.1 = if d.abs() <= step { a.2 } else { a.1 + step * d.signum() };
                moving = true;
            }
        }
        // the little animations of the window itself
        self.t_anim += dt;
        // (the kept layers are as big as the window, several megabytes each: let them go once the card has stopped moving)
        if !self.layers.is_empty() && self.t_anim - self.layer_t > 2.5 {
            self.layers = Vec::new();
        }
        self.page_anim += dt;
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
        for i in 0..6 {
            let target = if self.open && self.page as usize == i { 1.0 } else { 0.0 };
            let d = target - self.dock_k[i];
            if d.abs() > 0.004 {
                self.dock_k[i] += d * (1.0 - (-dt * 14.0).exp());
                moving = true;
            } else {
                self.dock_k[i] = target;
            }
        }
        if self.page_anim < 0.8 || self.t_anim < 1.4 || self.t_anim - self.pulse.1 < 0.8 {
            moving = true;
        }
        {
            let calm = self.open || matches!(self.hover, Some(Id::Nav(_))) || self.drag.is_some();
            let target = if calm { 0.0 } else { 1.0 };
            self.orbit_v += (target - self.orbit_v) * (1.0 - (-dt * if calm { 9.0 } else { 2.0 }).exp());
            if self.open {
                self.orbit_v = 0.0;
            }
            if self.t_anim > 0.9 {
                self.orbit += dt * 0.07 * self.orbit_v;
            }
        }
        for i in 0..6 {
            let target = if self.hover == Some(Id::Nav(i as u8)) { 1.0 } else { 0.0 };
            self.sat_hov[i] += (target - self.sat_hov[i]) * (1.0 - (-dt * 14.0).exp());
            if (target - self.sat_hov[i]).abs() < 0.002 {
                self.sat_hov[i] = target;
            }
        }
        // the wheel scrolls smoothly: the page eases towards where it was told to go
        let ds = self.scroll_to - self.scroll;
        if ds.abs() > 0.3 {
            self.scroll += ds * (1.0 - (-dt * 16.0).exp());
            moving = true;
        } else {
            self.scroll = self.scroll_to;
        }
        if self.s.theme != self.pal_theme {
            self.pal_prev = Some(self.pal());
            self.pal_theme = self.s.theme;
            self.pal_k = 0.0;
        }
        if self.pal_k < 1.0 {
            self.pal_k = (self.pal_k + dt / 0.4).min(1.0);
            moving = true;
        }
        {
            let target = if self.open { 1.0 } else { 0.0 };
            let d = target - self.zoom_t;
            if d.abs() > 0.0005 {
                let step = dt / if self.open { 1.0 } else { 0.75 };
                self.zoom_t = if d.abs() <= step { target } else { self.zoom_t + step * d.signum() };
                moving = true;
            }
        }
        for i in 0..6 {
            let d = self.sat_shift_target[i] - self.sat_shift[i];
            if d.abs() > 0.002 {
                self.sat_shift[i] += d * (1.0 - (-dt * 8.0).exp());
                moving = true;
            } else {
                self.sat_shift[i] = self.sat_shift_target[i];
            }
        }
        // the live island: kept open for a few seconds when a setting is shown off; the satellites make way while it is open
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
        {
            let target = if self.preview.is_open() { 1.0 } else { 0.0 };
            let d = target - self.open_k;
            if d.abs() > 0.004 {
                self.open_k += d * (1.0 - (-dt * 7.0).exp());
                moving = true;
            } else {
                self.open_k = target;
            }
        }
        if self.slosh > 0.01 {
            self.slosh *= (-dt * 2.2).exp();
            moving = true;
        } else {
            self.slosh = 0.0;
        }
        if self.t_anim - self.bounce_t < 0.9 {
            moving = true;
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
        // the new group takes over once the old things have popped away
        if self.group_shown != self.group && self.t_anim - self.swap_t >= 0.2 {
            self.group_shown = self.group;
            self.scroll = 0.0;
            self.scroll_to = 0.0;
            self.needs_full = true;
        }
        if self.t_anim - self.swap_t < 1.2 {
            moving = true;
        }
        // the card's height eases to the height of what is on it
        {
            let d = self.sheet_h - self.sheet_disp;
            if !self.open && self.zoom_t <= 0.0 {
                self.sheet_disp = self.sheet_h;
            } else if d.abs() > 0.4 {
                self.sheet_disp += d * (1.0 - (-dt * 15.0).exp());
                moving = true;
            } else {
                self.sheet_disp = self.sheet_h;
            }
        }
        // Bloop peeks out from behind the card, now from one side, now from another
        if self.open && self.zoom_t > 0.84 {
            let sy = -self.scroll;
            self.peek_clock += dt;
            match self.peek_state {
                0 => {
                    self.peek_k = (self.peek_k + dt / 0.6).min(1.0);
                    if self.peek_k >= 1.0 {
                        self.peek_state = 1;
                        self.peek_clock = 0.0;
                        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                        self.peek_hold = 3.5 + (self.rng >> 24) as f32 / 255.0 * 3.0;
                    }
                }
                1 => {
                    if self.peek_clock > self.peek_hold {
                        self.peek_state = 2;
                    }
                }
                _ => {
                    self.peek_k = (self.peek_k - dt / 0.5).max(0.0);
                    if self.peek_k <= 0.0 {
                        // another place: not the same, and one that has room
                        let mut next = self.peek_side;
                        for _ in 0..16 {
                            self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                            let cand = ((self.rng >> 24) % 8) as u8;
                            if cand != self.peek_side && self.peek_fits(cand, sy) {
                                next = cand;
                                break;
                            }
                        }
                        self.peek_side = next;
                        self.peek_state = 0;
                    }
                }
            }
            moving = moving || self.peek_state != 1;
        } else if !self.open {
            self.peek_k = (self.peek_k - dt / 0.3).max(0.0);
            self.peek_state = 0;
            self.peek_clock = 0.0;
        } else if self.peek_state == 0 && self.peek_k <= 0.0 {
            // (while the page is opening he slips behind the card; a place with room is chosen first)
            let sy = -self.scroll;
            if !self.peek_fits(self.peek_side, sy) {
                for cand in [0u8, 1, 6, 7, 2, 3, 4, 5] {
                    if self.peek_fits(cand, sy) {
                        self.peek_side = cand;
                        break;
                    }
                }
            }
        }
        {
            let want = self.preview.is_open() || self.open_k > 0.04 || (self.demo_open_until.is_some() && self.demo_island);
            let target = if want { 1.0 } else { 0.0 };
            let d = target - self.card_hide;
            if d.abs() > 0.001 {
                let step = dt / if want { 0.16 } else { 0.3 };
                self.card_hide = if d.abs() <= step { target } else { self.card_hide + step * d.signum() };
                moving = true;
            }
        }
        if self.open && self.tank_seen && self.zoom_t > 0.9 && self.card_hide < 0.5 {
            moving = true;
        }
        let now = self.t_anim;
        self.ripples.retain(|r| now - r.t0 < 0.55);
        if !self.ripples.is_empty() {
            moving = true;
        }
        if self.burst >= 0.0 {
            self.burst += dt;
            if self.burst > 0.9 {
                self.burst = -1.0;
            }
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
    /// The window came to the front or went to the background.
    pub fn set_active(&mut self, on: bool) {
        if self.active != on {
            self.active = on;
            self.needs_full = true;
        }
    }

    /// How asleep Bloop is by the clock alone (0 awake .. 1 asleep): after 20 seconds of nothing from the mouse his eyes close.
    fn bloop_sleep_raw(&self) -> f32 {
        let u = ((self.t_anim - self.last_input - BLOOP_SLEEP_AFTER) / 2.4).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    }

    /// How asleep he looks: as above, but waking is not instant, the eyes take half a second to open.
    fn bloop_sleepy(&self) -> f32 {
        let age = self.t_anim - self.woke_t;
        let opening = if (0.0..0.5).contains(&age) { let u = age / 0.5; 1.0 - u * u * (3.0 - 2.0 * u) } else { 0.0 };
        self.bloop_sleep_raw().max(opening)
    }

    /// The mouse is back: if he was asleep he wakes with a start.
    fn wake_bloop(&mut self) {
        if self.bloop_sleep_raw() > 0.5 {
            self.woke_t = self.t_anim;
            self.bounce_t = self.t_anim - 0.25;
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

    pub fn frame_ms(&self) -> Option<u32> {
        if !self.visible {
            return None;
        }
        if !self.active && self.t_anim > 2.0 {
            // (behind another window: the ring still turns, but there is no need for more than a few pictures a second)
            // (and still smooth enough for his blinks and glances; asleep he needs less)
            return Some(if self.bloop_sleepy() > 0.5 { 100 } else { 40 });
        }
        if self.open && self.tank_seen && self.zoom_t > 0.9 && self.card_hide < 0.5 {
            return Some(if self.t_anim - self.last_input < 1.5 { 16 } else { 40 });
        }
        if self.t_anim - self.last_input < 0.6 || self.t_anim - self.woke_t < 1.0 {
            return Some(16);
        }
        if self.anim.iter().any(|a| (a.2 - a.1).abs() > 0.001) {
            return Some(16);
        }
        if (self.scroll_to - self.scroll).abs() > 0.3 || self.page_anim < 0.8 || self.t_anim < 1.4 || self.pal_k < 1.0 || !self.ripples.is_empty() || self.burst >= 0.0 || (0..6).any(|i| (self.dock_k[i] - if self.open && self.page as usize == i { 1.0 } else { 0.0 }).abs() > 0.004) {
            return Some(16);
        }
        if (0..6).any(|i| (self.sat_shift_target[i] - self.sat_shift[i]).abs() > 0.002) || (self.zoom_t - if self.open { 1.0 } else { 0.0 }).abs() > 0.0005 {
            return Some(16);
        }
        match self.preview.need() {
            Need::Fast if self.t_anim - self.last_input < 1.5 || self.demo_until.is_some() || self.demo_open_until.is_some() || self.hover.is_some() || self.open_k > 0.0 => Some(16),
            Need::Fast => Some(if !self.open { 16 } else { 33 }),
            // (the ring turns at home: 60 pictures a second while the window is the one in use, so that it is smooth; a card that is open and still
            // needs only 25)
            _ if !self.open => Some(16),
            _ => Some(40),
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
    #[allow(clippy::too_many_arguments)]
    fn text_mid(&mut self, pm: &mut Pixmap, w: Weight, t: &str, x: f32, cy: f32, px: f32, rgb: [u8; 3]) {
        let s = self.scale;
        self.fonts.draw(pm, w, t, x * s, (cy + px * 0.36) * s, px * s, rgb, 1.0);
    }

    #[allow(non_snake_case, unused_variables)]
    /// The next picture: the whole window when something changed, otherwise only the logo (always drifting) and, when it moves,
    /// the live island's box. Gives the boxes that changed.
    pub fn frame(&mut self) -> (&Pixmap, Vec<(i32, i32, i32, i32)>) {
        if self.needs_full || self.stage.2 == 0.0 || (self.scroll > 0.5 && (self.stage_force || self.t_anim > 0.0)) {
            let (w, h) = self.size_px();
            self.render();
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
            return match first {
                Some(f) => {
                    self.shown[f * stride..(last + 1) * stride].copy_from_slice(&self.pm.data()[f * stride..(last + 1) * stride]);
                    (&self.pm, vec![(0, f as i32, w as i32, (last - f + 1) as i32)])
                }
                None => (&self.pm, Vec::new()),
            };
        }
        let s = self.scale;
        let mut pm = std::mem::replace(&mut self.pm, Pixmap::new(1, 1).unwrap());
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let mut rects = Vec::new();
        // the logo
        self.draw_logo(&mut pm, false);
        rects.push((0, 0, ((SIDE * s).ceil() as i32).min(pw), ((84.0 * s).ceil() as i32).min(ph)));
        {
            let sy = -self.scroll;
            self.draw_zone(&mut pm, sy, true);
            if let Some((sx0, sy0, strip)) = &self.card_strip {
                blit_over(&mut pm, strip, *sx0, *sy0);
            }
            let y0 = ((STAGE_Y - 4.0 + sy) * s).floor().max(0.0) as i32;
            let hh = (((self.stage_h() + 8.0) * s).ceil() as i32).min(ph - y0).max(1);
            rects.push((0, y0, pw, hh));
        }
        self.pm = pm;
        // (what was sent now counts as shown - only the columns that were really sent)
        if self.shown.len() == self.pm.data().len() {
            let stride = (pw * 4) as usize;
            for &(rx, ry, rw, rh) in &rects {
                for row in ry.max(0)..(ry + rh).min(ph) {
                    let (c0, c1) = (row as usize * stride + rx.max(0) as usize * 4, row as usize * stride + ((rx + rw).min(pw)).max(0) as usize * 4);
                    if c0 < c1 && c1 <= self.shown.len() {
                        self.shown[c0..c1].copy_from_slice(&self.pm.data()[c0..c1]);
                    }
                }
            }
        }
        (&self.pm, rects)
    }

    /// The colour of each page (its dock button, its switches, its dials).
    fn cat_color(&self, page: u8) -> [u8; 3] {
        const CAT: [[u8; 3]; 6] = [[100, 210, 255], [255, 92, 141], [255, 159, 10], [64, 156, 255], [176, 132, 255], [48, 209, 88]];
        match self.pal().cats {
            Some(c) => c[(page as usize).min(5)],
            None => CAT[(page as usize).min(5)],
        }
    }

    /// The background: the theme's colour with two soft glows in the colour of the page. (Made once, then copied.)
    fn paint_bg(&self, pm: &mut Pixmap) {
        let pal = self.pal();
        let c = pal.tint.unwrap_or_else(|| self.cat_color(self.page));
        pm.fill(Color::from_rgba8(pal.win_bg[0], pal.win_bg[1], pal.win_bg[2], 255));
        // two soft glows, worked out per pixel (a falling-off curve, no square roots), only where they reach
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let k = if pal.light { 0.55 } else { 1.0 };
        let (w, h) = (pw as f32, ph as f32);
        let data = pm.data_mut();
        for (cx, cy, r, a0) in [(w * 0.12, h * 0.05, w * 0.55, 46.0 * k), (w * 0.95, h * 0.95, w * 0.5, 30.0 * k)] {
            let (y0, y1) = (((cy - r).max(0.0)) as i32, ((cy + r).min(h)) as i32);
            let r2 = r * r;
            for y in y0..y1 {
                let dy = y as f32 + 0.5 - cy;
                let rem = r2 - dy * dy;
                if rem <= 0.0 {
                    continue;
                }
                let half = rem.sqrt();
                let (x0, x1) = (((cx - half).max(0.0)) as i32, ((cx + half).min(w)) as i32);
                let row = (y * pw) as usize * 4;
                for x in x0..x1 {
                    let dx = x as f32 + 0.5 - cx;
                    let t = 1.0 - (dx * dx + dy * dy) / r2;
                    let a = a0 * t * t / 255.0; // 0..1
                    let o = row + x as usize * 4;
                    let inv = 1.0 - a;
                    data[o] = (data[o] as f32 * inv + c[0] as f32 * a) as u8;
                    data[o + 1] = (data[o + 1] as f32 * inv + c[1] as f32 * a) as u8;
                    data[o + 2] = (data[o + 2] as f32 * inv + c[2] as f32 * a) as u8;
                }
            }
        }
        // the field of faint dots behind the stage
        let sc = self.scale;
        let mut gy = 12.0;
        while gy < self.stage_h() {
            let mut gx = 13.0;
            while gx < self.w {
                rr(pm, sc, gx - 1.0, STAGE_Y + gy - 1.0, 2.0, 2.0, 1.0, pal.text, 0.10);
                gx += 26.0;
            }
            gy += 26.0;
        }
    }

    /// Copy rows `y0..y1` (physical pixels) of the background over what is there (the cache, or painted fresh while the theme fades).
    /// Like `restore_bg`, but only the columns `0..x1` of the rows (so what lies further right in those rows - the buttons of the top bar - stays).
    fn restore_bg_cols(&mut self, pm: &mut Pixmap, y0: u32, y1: u32, x1: u32) {
        let (pw, ph) = (pm.width(), pm.height());
        self.restore_bg(pm, y0, y0); // (only makes sure the background is made)
        let (y1, x1) = (y1.min(ph), x1.min(pw));
        let fading = self.pal_k < 1.0;
        let flat = self.pal().win_bg;
        for y in y0..y1 {
            let (a, b) = ((y * pw * 4) as usize, (y * pw * 4 + x1 * 4) as usize);
            match (&self.bg_cache, fading) {
                (Some((_, bg)), false) => pm.data_mut()[a..b].copy_from_slice(&bg.data()[a..b]),
                _ => {
                    for px in pm.data_mut()[a..b].chunks_exact_mut(4) {
                        px.copy_from_slice(&[flat[0], flat[1], flat[2], 255]);
                    }
                }
            }
        }
    }

    fn restore_bg(&mut self, pm: &mut Pixmap, y0: u32, y1: u32) {
        let (pw, ph) = (pm.width(), pm.height());
        let key = (pw, ph, self.pal_theme, self.page);
        let fading = self.pal_k < 1.0;
        if !fading && self.bg_cache.as_ref().map(|(k, _)| *k != key).unwrap_or(true) {
            let mut bg = Pixmap::new(pw, ph).unwrap();
            self.paint_bg(&mut bg);
            self.bg_cache = Some((key, bg));
        }
        let y1 = y1.min(ph);
        let (a, b) = ((y0 * pw * 4) as usize, (y1 * pw * 4) as usize);
        match (&self.bg_cache, fading) {
            (Some((_, bg)), false) => pm.data_mut()[a..b].copy_from_slice(&bg.data()[a..b]),
            _ => {
                // (while the colours fade: just the flat colour, the glows come back when it is done)
                let c = self.pal().win_bg;
                for px in pm.data_mut()[a..b].chunks_exact_mut(4) {
                    px.copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    }

    /// The top bar: the logo (a little pill that lets a bubble float up now and then; click it for a burst), the name and version, and
    /// - when there are unsaved changes - Discard and Save.
    #[allow(non_snake_case, unused_variables)]
    fn draw_logo(&mut self, pm: &mut Pixmap, push_hot: bool) {
        let s = self.scale;
        let pal = self.pal();
        let (TEXT, DIM) = (pal.text, pal.dim);
        let ACCENT = self.cat_color(self.page);
        let h = (TOPBAR * s).ceil() as u32;
        let full = pm.width();
        // (the bar's own background first; when only the logo is drawn again, just the logo's side of it)
        if push_hot {
            self.restore_bg(pm, 0, h);
        } else {
            self.restore_bg_cols(pm, 0, h, (SIDE * s).ceil() as u32);
        }
        let t = self.t_anim;
        // the pill
        let (px, py, pw, ph) = (22.0, 14.0, 56.0, 26.0);
        let squash = if self.burst >= 0.0 { 1.0 + 0.14 * (self.burst * 14.0).sin() * (-self.burst * 4.0).exp() } else { 1.0 };
        let (qw, qh) = (pw * squash, ph / squash);
        let (qx, qy) = (px + (pw - qw) / 2.0, py + (ph - qh) / 2.0);
        rr(pm, s, qx, qy, qw, qh, qh / 2.0, [0, 0, 0], 1.0);
        rr(pm, s, qx + 5.0, qy + qh / 2.0 - 7.5, 15.0, 15.0, 5.0, [255, 138, 76], 1.0);
        rr(pm, s, qx + 8.5, qy + qh / 2.0 - 4.0, 8.0, 8.0, 3.0, [255, 80, 150], 0.85);
        for i in 0..3 {
            let bh = 4.0 + 7.0 * (0.5 + 0.5 * (t * (5.0 + i as f32 * 1.7) + i as f32 * 1.3).sin());
            rr(pm, s, qx + qw - 21.0 + i as f32 * 5.5, qy + qh / 2.0 - bh / 2.0, 2.6, bh, 1.3, [255, 255, 255], 0.9);
        }
        // a bubble leaves the pill every few seconds, floats up and pops
        let p = (t % 3.8) / 3.8;
        if p < 0.55 {
            let q = p / 0.55;
            let (bx, by) = (qx + qw + 3.0 + q * 10.0, qy + qh / 2.0 - q * 12.0);
            let r = 2.0 + 3.6 * (std::f32::consts::PI * (q * 0.9).min(1.0)).sin().max(0.2) * (1.0 - q * 0.3);
            let a = if q > 0.82 { 1.0 - (q - 0.82) / 0.18 } else { 1.0 };
            rr(pm, s, bx - r, by - r, r * 2.0, r * 2.0, r, ACCENT, 0.9 * a);
            if q > 0.8 {
                let ring = (q - 0.8) / 0.2;
                let rd = r + ring * 6.0;
                rr(pm, s, bx - rd, by - rd, rd * 2.0, rd * 2.0, rd, ACCENT, 0.25 * (1.0 - ring));
            }
        }
        if self.burst >= 0.0 {
            let b = (self.burst / 0.9).min(1.0);
            for i in 0..9 {
                let ang = i as f32 / 9.0 * std::f32::consts::TAU + 0.4;
                let d = 10.0 + 38.0 * (1.0 - (1.0 - b).powi(3));
                let r = 4.5 * (1.0 - b * 0.7);
                let (bx, by) = (px + pw / 2.0 + ang.cos() * d * 1.5, py + ph / 2.0 + ang.sin() * d);
                rr(pm, s, bx - r, by - r, r * 2.0, r * 2.0, r, if i % 2 == 0 { ACCENT } else { [255, 138, 76] }, 0.85 * (1.0 - b));
            }
        }
        self.fonts.draw(pm, Weight::Bold, "Bloop", 94.0 * s, 32.0 * s, 21.0 * s, TEXT, 1.0);
        self.fonts.draw(pm, Weight::Regular, &format!("v{}", crate::version::VERSION), 160.0 * s, 32.0 * s, 12.0 * s, DIM, 1.0);
        if push_hot {
            self.hot.push(Hot { id: Id::Logo, x: px - 8.0, y: 4.0, w: 190.0, h: 46.0 });
        }
        let _ = full;
    }

    /// A flat little icon for the dock (white shapes on the coloured circle).
    fn draw_glyph(&self, pm: &mut Pixmap, kind: usize, cx: f32, cy: f32, sz: f32, fg: [u8; 3], bg: [u8; 3]) {
        let s = self.scale;
        let c = |pm: &mut Pixmap, x: f32, y: f32, r: f32, col: [u8; 3]| rr(pm, s, cx + x * sz - r * sz, cy + y * sz - r * sz, 2.0 * r * sz, 2.0 * r * sz, r * sz, col, 1.0);
        let b = |pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, col: [u8; 3]| rr(pm, s, cx + x * sz, cy + y * sz, w * sz, h * sz, r * sz, col, 1.0);
        match kind {
            0 => {
                // two sliders
                b(pm, -0.34, -0.19, 0.68, 0.07, 0.035, fg);
                b(pm, -0.34, 0.12, 0.68, 0.07, 0.035, fg);
                c(pm, -0.1, -0.155, 0.11, fg);
                c(pm, -0.1, -0.155, 0.05, bg);
                c(pm, 0.14, 0.155, 0.11, fg);
                c(pm, 0.14, 0.155, 0.05, bg);
            }
            1 => {
                // a note
                c(pm, -0.1, 0.17, 0.14, fg);
                b(pm, 0.02, -0.3, 0.06, 0.5, 0.03, fg);
                b(pm, 0.02, -0.3, 0.24, 0.11, 0.05, fg);
            }
            2 => {
                // a bell
                c(pm, 0.0, -0.06, 0.2, fg);
                b(pm, -0.2, -0.06, 0.4, 0.2, 0.02, fg);
                b(pm, -0.27, 0.08, 0.54, 0.09, 0.045, fg);
                c(pm, 0.0, 0.25, 0.065, fg);
            }
            3 => {
                // a window
                b(pm, -0.3, -0.24, 0.6, 0.48, 0.07, fg);
                b(pm, -0.26, -0.12, 0.52, 0.32, 0.03, bg);
                c(pm, -0.2, -0.18, 0.025, bg);
            }
            4 => {
                // a drop
                c(pm, 0.0, 0.09, 0.21, fg);
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy - 0.32 * sz);
                pb.line_to(cx + 0.19 * sz, cy);
                pb.line_to(cx - 0.19 * sz, cy);
                pb.close();
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(fg[0], fg[1], fg[2], 255);
                    paint.anti_alias = true;
                    pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
                }
            }
            _ => {
                // an arrow up
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy - 0.3 * sz);
                pb.line_to(cx + 0.24 * sz, cy - 0.02 * sz);
                pb.line_to(cx - 0.24 * sz, cy - 0.02 * sz);
                pb.close();
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(fg[0], fg[1], fg[2], 255);
                    paint.anti_alias = true;
                    pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
                }
                b(pm, -0.075, -0.04, 0.15, 0.3, 0.03, fg);
            }
        }
    }

    /// What the thing under the mouse does (shown under the dock).
    fn hint_for(&self, rows: &[Row], id: Id) -> String {
        for r in rows {
            match r {
                Row::Toggle(i, t, d, _) if *i == id => return format!("{t}: {d}"),
                Row::Slider(i, t, d, ..) if *i == id => return format!("{t}: {d}"),
                Row::Button(i, t, d, _, _) if *i == id => return format!("{t}: {d}"),
                Row::Radio(t, _, _, opts) => {
                    if let Id::MaxOpt(n) = id {
                        return format!("{t}: {}", opts[(n as usize).min(2)]);
                    }
                }
                Row::Pick(f, t, _, opts) => {
                    if let Some(i) = (0..opts.len()).find(|i| f(*i as u8) == id) {
                        return format!("{t}: {}", opts[i].1);
                    }
                }
                Row::Themes(_) => {
                    if let Id::Theme(n) = id {
                        return format!("Theme {}: the colours of this window (the island itself stays black)", THEMES[(n as usize).min(THEMES.len() - 1)].name);
                    }
                }
                _ => {}
            }
        }
        match id {
            Id::Nav(i) => SUBTITLES[(i as usize).min(5)].to_string(),
            Id::Logo => "Bloop! Click for bubbles".to_string(),
            Id::DemoNotif => "Send a notification to the live island above".to_string(),
            Id::DemoStatus => "Show a status pill (Wi-Fi, Bluetooth, battery ...)".to_string(),
            Id::DemoMax => "Pretend a window is maximized under the island".to_string(),
            Id::DemoFs => "Pretend a full-screen app is open".to_string(),
            Id::Save => "Apply everything to the running island".to_string(),
            Id::Discard => "Throw the changes away".to_string(),
            _ => String::new(),
        }
    }

    pub fn render(&mut self) -> &Pixmap {
        self.needs_full = false;
        let pal = self.pal();
        let s = self.scale;
        let mut pm = std::mem::replace(&mut self.pm, Pixmap::new(1, 1).unwrap());
        let (pw, ph) = (pm.width(), pm.height());
        self.restore_bg(&mut pm, 0, ph);
        self.hot.clear();
        self.tank_seen = false;
        let (w, h) = (self.w, self.h);
        let rows = self.rows();

        // ---- the settings of the page: switches as chips, sliders as dials, themes as orbs ----
        let sy = -self.scroll;
        // the stage: the live island in the middle, the pages as satellites on both sides of it
        self.draw_zone(&mut pm, sy, false);
        // the card is cream, whatever the window is: dark ink, an orange accent
        let cream = [242, 234, 216];
        let (CARD, CARD_HOVER, EDGE, TEXT, DIM) = ([251, 247, 237], [243, 236, 220], [221, 209, 183], [27, 26, 23], [122, 114, 96]);
        let (acc, on_acc) = ([255, 106, 26], [26, 14, 6]);
        // the cream card of the open page: tabs for its groups, then its switches (round buttons), tanks, options and buttons
        let ze = self.zoom_e();
        // the card pops out of Bloop: a small solid circle at his middle that grows (with a little overshoot) to the card; its contents fade in at the end
        let zt = self.zoom_t.clamp(0.0, 1.0);
        let grow = { let u = ((zt - 0.27) / 0.55).clamp(0.0, 1.0); if u >= 1.0 { 1.0 } else { let v = u - 1.0; 1.0 + 2.2 * v * v * v + 1.2 * v * v } };
        // (while the island shows something by itself the card shrinks away - a small solid thing getting smaller, never a see-through ghost over the island)
        let hidek = { let u = self.card_hide.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
        let fade = { let u = ((zt - 0.76) / 0.22).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) } * (1.0 - hidek * 6.0).clamp(0.0, 1.0);
        // (while the island is open by itself the card is not drawn at all: no ghost of it behind the island)
        let open = (self.zoom_t > 0.001 || self.open) && grow > 0.01 && hidek < 0.97;
        let bob = 0.0f32;
        // the card is drawn on a layer of its own, so that its part over the stage can be put back over the moving island
        let mut card_base = None;
        let mut card_region = (0, 0, 0, 0);
        let (card_x0, cw, _, card_top0) = self.open_layout(sy);
        let sw_ = cw + 36.0;
        let sx = card_x0;
        let card_top = card_top0 + bob;
        let ml = sx + 18.0;
        let tabs = groups(self.page);
        let tabs_h = if tabs.len() > 1 { 40.0 } else { 0.0 };
        if open {
            let sh_h = self.sheet_disp.max(80.0);
            self.card_rect = (sx, card_top, sw_, sh_h);
            card_region = (((sx - 30.0) * s).floor() as i32, ((card_top - 30.0) * s).floor() as i32, ((sw_ + 60.0) * s).ceil() as i32, ((sh_h + 80.0) * s).ceil() as i32);
            if let Some(layer) = self.take_layer(pw, ph, card_region) {
                card_base = Some(std::mem::replace(&mut pm, layer));
            }
            // (solid from the first moment: nothing shows through it)
            let (hx, hy) = self.mascot_home(sy);
            let pe = grow.clamp(0.0, 1.0);
            let (fx, fy) = (sx + sw_ / 2.0, card_top + sh_h / 2.0);
            let (cxx, cyy) = (hx + (fx - hx) * pe, hy + (fy - hy) * pe);
            let (gw, gh) = ((30.0 + (sw_ - 30.0) * grow) * (1.0 - hidek), (30.0 + (sh_h - 30.0) * grow) * (1.0 - hidek));
            let (gx, gy) = (cxx - gw / 2.0, cyy - gh / 2.0);
            let rad = (15.0 + 9.0 * pe).min(gw / 2.0).min(gh / 2.0);
            // the picture of the card (shadow, edge, cream body) is made once for its final size and put in place (three big rounded shapes cost a lot
            // every frame); while it grows or shrinks only its edge and body are drawn (no shadow: it is quick and barely seen)
            let (fw_, fh_) = (sw_, sh_h);
            if (gw - fw_).abs() < 0.5 && (gh - fh_).abs() < 0.5 {
                let key = ((fw_ * s).round() as u32, (fh_ * s).round() as u32, s.to_bits());
                if self.card_chrome.as_ref().map(|(k, _)| *k != key).unwrap_or(true) {
                    if let Some(mut c) = Pixmap::new(((fw_ + 14.0) * s).ceil() as u32 + 2, ((fh_ + 14.0) * s).ceil() as u32 + 2) {
                        rr(&mut c, s, 0.0, 0.0, fw_ + 14.0, fh_ + 14.0, 24.0 + 6.0, [0, 0, 0], 0.16);
                        rr(&mut c, s, 6.0, 0.0, fw_ + 2.0, fh_ + 2.0, 24.0 + 1.0, EDGE, 0.8);
                        rr(&mut c, s, 7.0, 1.0, fw_, fh_, 24.0, cream, 1.0);
                        self.card_chrome = Some((key, c));
                    }
                }
                if let Some((_, c)) = &self.card_chrome {
                    blit_over(&mut pm, c, ((gx - 7.0) * s).round() as i32, ((gy - 1.0) * s).round() as i32);
                }
            } else {
                rr(&mut pm, s, gx - 1.0, gy - 1.0, gw + 2.0, gh + 2.0, rad + 1.0, EDGE, 0.8);
                rr(&mut pm, s, gx, gy, gw, gh, rad, cream, 1.0);
            }
            self.card_hot.0 = self.hot.len();
            // the tabs of the groups
            if tabs.len() > 1 {
                let mut tx = ml;
                for (i, (name, _)) in tabs.iter().enumerate() {
                    let id = Id::Group(i as u8);
                    let sel = self.group as usize == i;
                    let hov = self.hover == Some(id);
                    let nw = self.fonts.measure(Weight::Semibold, name, 12.0 * s) / s;
                    let w_ = nw + 28.0;
                    rr(&mut pm, s, tx - 1.0, card_top + 13.0, w_ + 2.0, 30.0, 15.0, if sel { acc } else { EDGE }, fade);
                    rr(&mut pm, s, tx, card_top + 14.0, w_, 28.0, 14.0, if sel { acc } else if hov { CARD_HOVER } else { CARD }, fade);
                    self.fonts.draw(&mut pm, Weight::Semibold, name, (tx + 14.0) * s, (card_top + 32.5) * s, 12.0 * s, if sel { on_acc } else { TEXT }, fade);
                    self.hot.push(Hot { id, x: tx, y: card_top + 14.0, w: w_, h: 28.0 });
                    tx += w_ + 8.0;
                }
            }
        } else {
            self.card_rect = (0.0, 0.0, 0.0, 0.0);
        }
        let _ = (CARD, TEXT, DIM);
        let pieces = if open { self.pieces(&rows) } else { Vec::new() };
        let mut x = ml;
        let mut y = card_top + 16.0 + tabs_h;
        // while the card is still growing the settings are drawn on their own layer, which fades in
        // after a tab was pressed: the old things pop away (the non-round ones fade), then the new ones grow in
        let swap_age = self.t_anim - self.swap_t;
        let content_a = if swap_age < 1.2 { if swap_age < 0.2 { 1.0 - { let u = (swap_age / 0.2).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) } } else { let u = ((swap_age - 0.2) / 0.3).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) } } else { 1.0 };
        let mut icon_draws: Vec<(Id, &'static str, u8, bool, f32, f32, f32, usize)> = Vec::new();
        let mut under = None;
        if open && (fade < 1.0 || content_a < 0.999 || (self.sheet_disp - self.sheet_h).abs() > 1.0) {
            if let Some(layer) = self.take_layer(pw, ph, card_region) {
                under = Some(std::mem::replace(&mut pm, layer));
            }
        }
        let mut line_h = 0.0f32;
        let gap = 8.0;
        for (i, pc) in pieces.iter().enumerate() {
            let (iw, ih, newline) = match pc {
                Piece::Heading(_) => (cw, 22.0, true),
                Piece::Text(t) => {
                    let n = self.wrap_lines(t, cw, 12.0).len().max(1) as f32;
                    (cw, 6.0 + 16.0 * n, true)
                }
                Piece::Chip { .. } => (cw, 40.0, false),
                Piece::Action { label, .. } => (self.fonts.measure(Weight::Semibold, label, 13.0 * s) / s + 32.0, 34.0, false),
                Piece::Dial { .. } => (92.0, 178.0, false),
                Piece::Orb(..) => (54.0, 62.0, false),
                Piece::Icon { .. } => (56.0, 64.0, false),
            };
            // a new line when it does not fit, for headings, and when the kind of thing changes (switches / dials / orbs)
            let group = |pc: &Piece| match pc {
                Piece::Chip { .. } | Piece::Dial { .. } => 0,
                Piece::Action { .. } => 1,
                Piece::Orb(..) => 2,
                Piece::Icon { .. } => 4,
                _ => 3,
            };
            let changed = i > 0 && group(&pieces[i - 1]) != group(pc);
            if (newline && x > ml) || (x > ml && (x + iw > ml + cw || changed)) {
                y += line_h + gap;
                x = ml;
                line_h = 0.0;
            }
            let k = ((self.page_anim - 0.35 - 0.03 * i as f32) / 0.3).clamp(0.0, 1.0);
            let off = 22.0 * (1.0 - k).powi(3);
            let oy = y + off;
            match pc {
                Piece::Heading(t) => {
                    self.fonts.draw(&mut pm, Weight::Semibold, &t.to_uppercase(), x * s, (oy + 15.0) * s, 10.5 * s, DIM, 1.0);
                }
                Piece::Text(t) => {
                    for (li, line) in self.wrap_lines(t, iw, 12.0).iter().enumerate() {
                        self.fonts.draw(&mut pm, Weight::Regular, line, x * s, (oy + 15.0 + 16.0 * li as f32) * s, 12.0 * s, DIM, 1.0);
                    }
                }
                Piece::Chip { id, label, desc, on, radio } => {
                    // a card: the name and what it does on the left, a switch (or a round choice dot) on the right
                    let t = self.want(*id, if *on { 1.0 } else { 0.0 });
                    let e = t * t * (3.0 - 2.0 * t);
                    let hov = self.hover == Some(*id);
                    let base = if hov { CARD_HOVER } else { CARD };
                    let _ = desc;
                    rr(&mut pm, s, x - 1.0, oy - 1.0, iw + 2.0, ih + 2.0, 13.0, mix(EDGE, acc, e * 0.7), 1.0);
                    rr(&mut pm, s, x, oy, iw, ih, 12.0, base, 1.0);
                    let tw = iw - 14.0 - 56.0;
                    let l = self.fonts.fit(Weight::Semibold, label, 13.0 * s, tw * s);
                    self.text_mid(&mut pm, Weight::Semibold, &l, x + 12.0, oy + ih / 2.0, 13.0, TEXT);
                    if *radio {
                        let (rx, ry) = (x + iw - 12.0 - 18.0, oy + ih / 2.0 - 9.0);
                        rr(&mut pm, s, rx, ry, 18.0, 18.0, 9.0, mix(EDGE, acc, e), 1.0);
                        rr(&mut pm, s, rx + 2.0, ry + 2.0, 14.0, 14.0, 7.0, base, 1.0);
                        rr(&mut pm, s, rx + 5.0, ry + 5.0, 8.0, 8.0, 4.0, acc, e);
                    } else {
                        let (sw_, sh_) = (38.0, 22.0);
                        let (sx, sy) = (x + iw - 12.0 - sw_, oy + ih / 2.0 - sh_ / 2.0);
                        rr(&mut pm, s, sx, sy, sw_, sh_, sh_ / 2.0, mix([205, 195, 171], acc, e), 1.0);
                        // the knob stretches while it travels, like a drop of water
                        let kd = 16.0;
                        let stretch = (std::f32::consts::PI * t).sin() * 7.0;
                        let kx = sx + 3.0 + e * (sw_ - 6.0 - kd) - stretch * e;
                        rr(&mut pm, s, kx, sy + 3.0, kd + stretch, kd, kd / 2.0, [255, 255, 255], 1.0);
                    }
                    self.hot.push(Hot { id: *id, x, y: oy, w: iw, h: ih });
                }
                Piece::Action { id, label, style } => {
                    let hov = self.hover == Some(*id);
                    let pressed = hov && self.down == Some(*id);
                    let base = if *style == 1 { acc } else { CARD };
                    let col = if pressed { mix(base, [0, 0, 0], 0.25) } else if hov { mix(base, [255, 255, 255], 0.14) } else { base };
                    let grow = if hov { 1.04 } else { 1.0 };
                    let (bw, bh) = (iw * grow, ih * grow);
                    let (bx, by) = (x + (iw - bw) / 2.0, oy + (ih - bh) / 2.0);
                    rr(&mut pm, s, bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, bh / 2.0 + 1.0, if *style == 2 { [255, 105, 97] } else { EDGE }, if *style == 1 { 0.0 } else { 1.0 });
                    rr(&mut pm, s, bx, by, bw, bh, bh / 2.0, col, 1.0);
                    let tc = if *style == 1 { on_acc } else if *style == 2 { [200, 56, 44] } else { TEXT };
                    self.text_mid(&mut pm, Weight::Semibold, label, bx + 16.0, by + bh / 2.0, 13.0, tc);
                    self.hot.push(Hot { id: *id, x, y: oy, w: iw, h: ih });
                }
                Piece::Dial { id, label, v, lo, hi, val, unit } => {
                    self.tank_seen = true;
                    // a tank of water: the level is the value; drag it up and down (the water sloshes), bubbles rise in it
                    let frac = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
                    let held = self.drag == Some(*id);
                    let hov = self.hover == Some(*id);
                    let (gx, gy, gw, gh) = (x + (iw - 62.0) / 2.0, oy, 62.0f32, 132.0f32);
                    let (wp, hp) = ((gw * s).ceil() as u32, (gh * s).ceil() as u32);
                    if let (Some(mut tp), Some(mut mask)) = (Pixmap::new(wp, hp), Mask::new(wp, hp)) {
                        let r = gw / 2.0 * s;
                        if let Some(full) = crate::gfx::rrect(0.0, 0.0, wp as f32, hp as f32, [r; 4]) {
                            mask.fill_path(&full, tiny_skia::FillRule::Winding, true, Transform::identity());
                            let mut glass = Paint::default();
                            glass.set_color_rgba8(40, 38, 34, 255);
                            glass.anti_alias = true;
                            tp.fill_path(&full, &glass, tiny_skia::FillRule::Winding, Transform::identity(), None);
                            // the water
                            let top_y = ((gh - 12.0) * (1.0 - frac) + 6.0).clamp(6.0, gh) * s;
                            let amp = (1.3 + 4.5 * self.slosh) * s;
                            let phase = self.t_anim * 2.4 + (id_num(*id) as f32);
                            let mut pb = PathBuilder::new();
                            let mut foam = PathBuilder::new();
                            let steps = 20;
                            for i in 0..=steps {
                                let px = wp as f32 * i as f32 / steps as f32;
                                let py = top_y + amp * (px / wp as f32 * std::f32::consts::TAU * 1.25 + phase).sin();
                                if i == 0 {
                                    pb.move_to(px, py);
                                    foam.move_to(px, py);
                                } else {
                                    pb.line_to(px, py);
                                    foam.line_to(px, py);
                                }
                            }
                            pb.line_to(wp as f32, hp as f32);
                            pb.line_to(0.0, hp as f32);
                            pb.close();
                            if let Some(water) = pb.finish() {
                                let mut wpaint = Paint::default();
                                wpaint.set_color_rgba8(255, 122, 36, 255);
                                wpaint.anti_alias = true;
                                tp.fill_path(&water, &wpaint, tiny_skia::FillRule::Winding, Transform::identity(), Some(&mask));
                            }
                            if let Some(fl) = foam.finish() {
                                let mut fpaint = Paint::default();
                                fpaint.set_color_rgba8(255, 214, 170, 200);
                                fpaint.anti_alias = true;
                                tp.stroke_path(&fl, &fpaint, &Stroke { width: 1.6 * s, ..Default::default() }, Transform::identity(), Some(&mask));
                            }
                            // bubbles rising in the water
                            if frac > 0.12 {
                                for j in 0..3 {
                                    let ph = (self.t_anim * 0.35 + j as f32 / 3.0 + id_num(*id) as f32 * 0.17).fract();
                                    let bx = wp as f32 * (0.28 + 0.22 * j as f32) + (self.t_anim * 1.6 + j as f32 * 2.0).sin() * 3.0 * s;
                                    let by = hp as f32 - ph * (hp as f32 - top_y - 6.0 * s);
                                    let mut bb = PathBuilder::new();
                                    bb.push_circle(bx, by, (1.8 + j as f32 * 0.8) * s);
                                    if let Some(bp) = bb.finish() {
                                        let mut bpaint = Paint::default();
                                        bpaint.set_color_rgba8(255, 240, 220, (200.0 * (1.0 - ph)) as u8);
                                        bpaint.anti_alias = true;
                                        tp.stroke_path(&bp, &bpaint, &Stroke { width: 1.1 * s, ..Default::default() }, Transform::identity(), Some(&mask));
                                    }
                                }
                            }
                            // the glass: its rim and a little shine
                            let mut rim = Paint::default();
                            let rc = if held { [255, 122, 36] } else if hov { [190, 178, 150] } else { [96, 90, 78] };
                            rim.set_color_rgba8(rc[0], rc[1], rc[2], 255);
                            rim.anti_alias = true;
                            tp.stroke_path(&full, &rim, &Stroke { width: 3.0 * s, ..Default::default() }, Transform::identity(), None);
                            let mut shine = PathBuilder::new();
                            shine.move_to(gw * 0.2 * s, gh * 0.22 * s);
                            shine.line_to(gw * 0.2 * s, gh * 0.5 * s);
                            if let Some(sp) = shine.finish() {
                                let mut spaint = Paint::default();
                                spaint.set_color_rgba8(255, 255, 255, 70);
                                spaint.anti_alias = true;
                                tp.stroke_path(&sp, &spaint, &Stroke { width: 2.4 * s, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, Transform::identity(), Some(&mask));
                            }
                        }
                        blit_over(&mut pm, &tp, (gx * s).round() as i32, (gy * s).round() as i32);
                    }
                    let lab = self.fonts.fit(Weight::Semibold, label, 11.5 * s, (iw + 6.0) * s);
                    let lw = self.fonts.measure(Weight::Semibold, &lab, 11.5 * s) / s;
                    self.fonts.draw(&mut pm, Weight::Semibold, &lab, (x + (iw - lw) / 2.0) * s, (oy + gh + 14.0) * s, 11.5 * s, TEXT, 1.0);
                    let vt = if unit.is_empty() { val.clone() } else { format!("{val} {unit}") };
                    let vw = self.fonts.measure(Weight::Bold, &vt, 12.5 * s) / s;
                    self.fonts.draw(&mut pm, Weight::Bold, &vt, (x + (iw - vw) / 2.0) * s, (oy + gh + 30.0) * s, 12.5 * s, acc, 1.0);
                    self.hot.push(Hot { id: *id, x, y: oy, w: iw, h: ih });
                }
                Piece::Icon { id, label, glyph, on } => {
                    // (drawn after the rest, see below)
                    icon_draws.push((*id, label, *glyph, *on, x, oy, iw, i));
                    self.hot.push(Hot { id: *id, x: x - 2.0, y: oy - 2.0, w: iw + 4.0, h: ih });
                }
                Piece::Orb(n, name, chosen) => {
                    let t = &THEMES[(*n as usize).min(THEMES.len() - 1)];
                    let id = Id::Theme(*n);
                    let hov = self.hover == Some(id);
                    let (ocx, ocy, r) = (x + iw / 2.0, oy + 20.0, if hov { 19.0 } else { 17.0 });
                    if *chosen {
                        rr(&mut pm, s, ocx - r - 3.0, ocy - r - 3.0, 2.0 * (r + 3.0), 2.0 * (r + 3.0), r + 3.0, acc, 1.0);
                    }
                    rr(&mut pm, s, ocx - r, ocy - r, 2.0 * r, 2.0 * r, r, t.win_bg, 1.0);
                    rr(&mut pm, s, ocx - r + 4.0, ocy - r + 4.0, 2.0 * r - 8.0, 2.0 * r - 8.0, r - 4.0, t.card, 1.0);
                    rr(&mut pm, s, ocx - 6.0, ocy - 6.0, 12.0, 12.0, 6.0, t.accent, 1.0);
                    let nw = self.fonts.measure(Weight::Regular, name, 10.5 * s) / s;
                    self.text_mid(&mut pm, Weight::Regular, name, ocx - nw / 2.0, oy + 52.0, 10.5, if *chosen { TEXT } else { DIM });
                    self.hot.push(Hot { id, x: ocx - 26.0, y: oy - 2.0, w: 52.0, h: 62.0 });
                }
            }
            x += iw + gap;
            line_h = line_h.max(ih);
        }
        // the footer of the card: the way back on the left, and (with unsaved changes) Discard and Save on the right - all inside the card, near what was changed
        if open {
            let fy = card_top + self.sheet_disp.max(80.0) - 46.0;
            let (fx0, fx1) = (ml, sx + sw_ - 18.0);
            let bw = 84.0;
            let hov = self.hover == Some(Id::Close);
            let base = if hov { CARD_HOVER } else { CARD };
            rr(&mut pm, s, fx0 - 1.0, fy - 1.0, bw + 2.0, 34.0, 17.0, EDGE, fade);
            rr(&mut pm, s, fx0, fy, bw, 32.0, 16.0, base, fade);
            self.fonts.draw(&mut pm, Weight::Semibold, "\u{2039}  Back", (fx0 + 18.0) * s, (fy + 21.0) * s, 12.5 * s, TEXT, fade);
            self.hot.push(Hot { id: Id::Close, x: fx0, y: fy, w: bw, h: 32.0 });
            if self.dirty() {
                let mut rx = fx1;
                for (id, label, primary) in [(Id::Save, "Save", true), (Id::Discard, "Discard", false)] {
                    let tw = self.fonts.measure(Weight::Semibold, label, 12.5 * s) / s;
                    let w_ = tw + 30.0;
                    rx -= w_;
                    let hv = self.hover == Some(id);
                    let dn = hv && self.down == Some(id);
                    let b0 = if primary { acc } else { CARD };
                    let col = if dn { mix(b0, [0, 0, 0], 0.25) } else if hv { mix(b0, [255, 255, 255], 0.14) } else { b0 };
                    rr(&mut pm, s, rx - 1.0, fy - 1.0, w_ + 2.0, 34.0, 17.0, if primary { acc } else { EDGE }, fade);
                    rr(&mut pm, s, rx, fy, w_, 32.0, 16.0, col, fade);
                    self.fonts.draw(&mut pm, Weight::Semibold, label, (rx + 15.0) * s, (fy + 21.0) * s, 12.5 * s, if primary { on_acc } else { TEXT }, fade);
                    self.hot.push(Hot { id, x: rx, y: fy, w: w_, h: 32.0 });
                    rx -= 8.0;
                }
            }
        }
        self.card_hot.1 = self.hot.len();
        if let Some(base) = under.take() {
            let layer = std::mem::replace(&mut pm, base);
            // (only inside the card: what has not fitted yet while the card changes height is not shown)
            let clip = (((sx - 2.0) * s).floor() as i32, ((card_top - 2.0) * s).floor() as i32, ((sw_ + 4.0) * s).ceil() as i32, ((self.sheet_disp.max(80.0) + 4.0) * s).ceil() as i32);
            composite_region(&mut pm, &layer, clip, fade * content_a);
            self.give_layer(layer, card_region);
        }
        // the round buttons: each pops away or grows in on its own (a little bubble that shrinks to nothing and a new one that swells with a small overshoot)
        for (id, label, glyph, on, x, oy, iw, i) in icon_draws {
            let enter = { let u = ((self.page_anim - 0.35 - 0.05 * i as f32) / 0.4).clamp(0.0, 1.0); if u >= 1.0 { 1.0 } else { let v = u - 1.0; 1.0 + 2.70158 * v * v * v + 1.70158 * v * v } };
            let swap = if swap_age < 1.2 {
                if swap_age < 0.2 {
                    let u = ((swap_age - 0.035 * i as f32) / 0.16).clamp(0.0, 1.0);
                    1.0 - u * u * (3.0 - 2.0 * u)
                } else {
                    let u = ((swap_age - 0.2 - 0.05 * i as f32) / 0.4).clamp(0.0, 1.0);
                    if u >= 1.0 { 1.0 } else { let v = u - 1.0; 1.0 + 2.70158 * v * v * v + 1.70158 * v * v }
                }
            } else {
                1.0
            };
            let sc = (enter * swap).max(0.0);
            if sc < 0.03 || fade < 0.02 || oy + 44.0 > card_top + self.sheet_disp.max(80.0) + 2.0 {
                continue;
            }
            let al = (sc * 1.3).min(1.0) * fade;
            let t = self.want(id, if on { 1.0 } else { 0.0 });
            let e = t * t * (3.0 - 2.0 * t);
            let hov = self.hover == Some(id);
            let (icx, icy) = (x + iw / 2.0, oy + 22.0);
            let r = (if hov { 22.0 } else { 20.0 }) * sc;
            let off = mix(CARD, TEXT, if hov { 0.16 } else { 0.08 });
            let fill = mix(cream, mix(off, acc, e), al);
            rr(&mut pm, s, icx - r - 1.0, icy - r - 1.0, 2.0 * r + 2.0, 2.0 * r + 2.0, r + 1.0, mix(cream, mix(EDGE, acc, e), al), 1.0);
            rr(&mut pm, s, icx - r, icy - r, 2.0 * r, 2.0 * r, r, fill, 1.0);
            if sc > 0.25 {
                crate::glyphs::draw(&mut pm, glyph, icx * s, icy * s, 24.0 * s * sc, mix(cream, mix(DIM, on_acc, e), al), fill);
            }
            if sc > 0.55 {
                let lab = self.fonts.fit(Weight::Regular, label, 9.5 * s, (iw + 6.0) * s);
                let lw = self.fonts.measure(Weight::Regular, &lab, 9.5 * s) / s;
                let col = mix(cream, if on { TEXT } else { DIM }, al);
                self.text_mid(&mut pm, Weight::Regular, &lab, icx - lw / 2.0, oy + 54.0, 9.5, col);
            }
        }
        if open {
            let measured = (y + line_h) - card_top + 16.0 + 46.0;
            if (measured - self.sheet_h).abs() > 0.5 {
                // (the card was drawn as tall as the last page: once more, with the right height)
                self.sheet_h = measured;
                self.needs_full = true;
            }
        }
        let total = y + line_h + self.scroll + 40.0;
        self.max_scroll = if open { (total - h).max(0.0) } else { 0.0 };
        self.scroll = self.scroll.min(self.max_scroll);
        self.scroll_to = self.scroll_to.min(self.max_scroll);

        // ripples from presses
        // (not over the island while the card has shrunk away for its demonstration)
        for r in self.ripples.iter().filter(|_| hidek < 0.02) {
            let age = (self.t_anim - r.t0) / 0.55;
            let (rx, ry, rw, rh) = r.rect;
            let rad = age.sqrt() * rw.max(rh) * 0.5;
            if let (Some(mut mask), Some(clip), Some(circle)) = (Mask::new(pw, ph), crate::gfx::rrect(rx * s, ry * s, rw * s, rh * s, [rh.min(30.0) * 0.5 * s; 4]), crate::gfx::rrect((r.x - rad) * s, (r.y - rad) * s, rad * 2.0 * s, rad * 2.0 * s, [rad * s; 4])) {
                mask.fill_path(&clip, tiny_skia::FillRule::Winding, true, Transform::identity());
                let mut paint = Paint::default();
                paint.set_color_rgba8(255, 255, 255, ((1.0 - age) * 60.0) as u8);
                paint.anti_alias = true;
                pm.fill_path(&circle, &paint, tiny_skia::FillRule::Winding, Transform::identity(), Some(&mask));
            }
        }

        // what the thing under the mouse does (under the stage)
        if self.open && ze > 0.9 {
            if let Some(id) = self.hover {
                if !matches!(id, Id::Close | Id::Nav(_) | Id::Group(_)) {
                    let hint = self.hint_for(&rows, id);
                    let hint = hint.splitn(2, ": ").last().unwrap_or("").to_string();
                    let hint = self.fonts.fit(Weight::Regular, &hint, 12.0 * s, (w - 80.0) * s);
                    let hw = self.fonts.measure(Weight::Regular, &hint, 12.0 * s) / s;
                    self.fonts.draw(&mut pm, Weight::Regular, &hint, (w / 2.0 - hw / 2.0) * s, (card_top + self.sheet_disp + 26.0) * s, 12.0 * s, pal.dim, 1.0);
                }
            }
        }
        let (CARD, _, EDGE, TEXT, _) = (pal.card, pal.card_hover, pal.edge, pal.text, pal.dim);
        let acc = self.cat_color(self.page);
        let on_acc = if acc[0] as f32 * 0.299 + acc[1] as f32 * 0.587 + acc[2] as f32 * 0.114 > 150.0 { [20, 20, 26] } else { [255, 255, 255] };
        self.card_strip = None;
        if let Some(base) = card_base.take() {
            let layer = std::mem::replace(&mut pm, base);
            composite_region(&mut pm, &layer, card_region, 1.0);
            // the card's part in the rows of the stage, to be put over the moving island again each picture
            let ph_i = ph as i32;
            let y0 = (((STAGE_Y - 4.0 + sy) * s).floor().max(0.0) as i32).max(card_region.1).min(ph_i);
            let y1 = ((((STAGE_Y + self.stage_h() + 4.0 + sy) * s).ceil() as i32).min(ph_i)).max(y0);
            let (x0, x1) = (card_region.0.max(0), (card_region.0 + card_region.2).min(pw as i32));
            if y1 > y0 && x1 > x0 {
                if let Some(mut strip) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) {
                    let stride = pw as usize * 4;
                    let sw_px = (x1 - x0) as usize * 4;
                    for row in 0..(y1 - y0) as usize {
                        let a = (y0 as usize + row) * stride + x0 as usize * 4;
                        strip.data_mut()[row * sw_px..(row + 1) * sw_px].copy_from_slice(&layer.data()[a..a + sw_px]);
                    }
                    self.card_strip = Some((x0, y0, strip));
                }
            }
            self.give_layer(layer, card_region);
        }
        let _ = (h, EDGE);

        // the bar at the top never scrolls: it covers what went under it
        self.restore_bg(&mut pm, 0, (TOPBAR * s) as u32);
        self.draw_logo(&mut pm, true);
        // the small Quit button at the far right of the top bar (one press asks "Quit Bloop?", a second one on Yes quits), on every page, even before a page is open
        let mut bx = w - 24.0;
        {
            let red_edge = [120, 52, 44];
            let red_fill = [52, 26, 22];
            let red_text = [255, 150, 138];
            let hot_at = |this: &mut Panel, id: Id, x: f32, wd: f32| {
                this.hot.insert(0, Hot { id, x, y: 12.0, w: wd, h: 32.0 });
                this.card_hot = (this.card_hot.0 + 1, this.card_hot.1 + 1);
            };
            if self.quit_ask {
                // "Quit Bloop?"  [Yes]  [Cancel]
                let mut rx = w - 24.0;
                for (id, label, yes) in [(Id::QuitNo, "Cancel", false), (Id::QuitYes, "Yes, quit", true)] {
                    let tw = self.fonts.measure(Weight::Semibold, label, 13.0 * s) / s;
                    let bw = tw + 30.0;
                    rx -= bw;
                    let hv = self.hover == Some(id);
                    let col = if yes { if hv { [226, 70, 58] } else { [200, 56, 44] } } else if hv { mix(CARD, [255, 255, 255], 0.14) } else { CARD };
                    rr(&mut pm, s, rx, 12.0, bw, 32.0, 16.0, col, 1.0);
                    self.text_mid(&mut pm, Weight::Semibold, label, rx + 15.0, 28.0, 13.0, if yes { [255, 255, 255] } else { TEXT });
                    hot_at(self, id, rx, bw);
                    rx -= 8.0;
                }
                let q = "Quit Bloop?";
                let qw = self.fonts.measure(Weight::Semibold, q, 13.0 * s) / s;
                self.text_mid(&mut pm, Weight::Semibold, q, rx - qw - 4.0, 28.0, 13.0, red_text);
                bx = rx - qw - 24.0;
            } else {
                let tw = self.fonts.measure(Weight::Semibold, "Quit", 13.0 * s) / s;
                let bw = tw + 46.0;
                let bxq = w - 24.0 - bw;
                let hv = self.hover == Some(Id::QuitTop);
                rr(&mut pm, s, bxq - 1.0, 11.0, bw + 2.0, 34.0, 17.0, red_edge, 1.0);
                rr(&mut pm, s, bxq, 12.0, bw, 32.0, 16.0, if hv { mix(red_fill, [255, 120, 100], 0.18) } else { red_fill }, 1.0);
                crate::glyphs::draw(&mut pm, 0, (bxq + 20.0) * s, 28.0 * s, 17.0 * s, red_text, if hv { mix(red_fill, [255, 120, 100], 0.18) } else { red_fill });
                self.text_mid(&mut pm, Weight::Semibold, "Quit", bxq + 33.0, 28.0, 13.0, red_text);
                hot_at(self, Id::QuitTop, bxq, bw);
                bx = bxq - 12.0;
            }
        }
        // Save / Discard (only with unsaved changes; with a card open they are in its footer; hidden while the question is asked)
        if self.dirty() && !self.quit_ask {
            let pulse = 0.5 + 0.5 * (self.t_anim * 4.0).sin();
            let in_footer = open && fade > 0.6;
            for (id, label, primary) in [(Id::Save, "Save", true), (Id::Discard, "Discard", false)].into_iter().filter(|_| !in_footer) {
                let tw = self.fonts.measure(Weight::Semibold, label, 14.0 * s) / s;
                let bw = tw + 36.0;
                bx -= bw;
                let hov = self.hover == Some(id);
                let down = hov && self.down == Some(id);
                let base = if primary { acc } else { CARD };
                let col = if down { mix(base, [0, 0, 0], 0.25) } else if hov { mix(base, [255, 255, 255], 0.14) } else { base };
                rr(&mut pm, s, bx, 12.0, bw, 32.0, 16.0, col, 1.0);
                self.text_mid(&mut pm, Weight::Semibold, label, bx + 18.0, 28.0, 14.0, if primary { on_acc } else { TEXT });
                self.hot.insert(0, Hot { id, x: bx, y: 12.0, w: bw, h: 32.0 });
                self.card_hot = (self.card_hot.0 + 1, self.card_hot.1 + 1);
                bx -= 10.0;
            }
            let msg = "Unsaved changes";
            let mw = self.fonts.measure(Weight::Regular, msg, 13.0 * s) / s;
            self.text_mid(&mut pm, Weight::Regular, msg, bx - mw - 4.0, 28.0, 13.0, TEXT);
            rr(&mut pm, s, bx - mw - 20.0, 24.0, 8.0, 8.0, 4.0, acc, 0.5 + 0.5 * pulse);
        }


        self.pm = pm;
        &self.pm
    }

    /// The stage: dots, rings and lines, the pages as satellites, and the live island over it all. `restore`: put the window's background back
    /// under it first (when only the stage is drawn again).
    fn draw_zone(&mut self, pm: &mut Pixmap, sy: f32, restore: bool) {
        let s = self.scale;
        if restore {
            let y0 = ((STAGE_Y - 4.0 + sy) * s).floor().max(0.0) as u32;
            let y1 = ((STAGE_Y + self.stage_h() + 4.0 + sy) * s).ceil().max(0.0) as u32;
            self.restore_bg(pm, y0.min(pm.height()), y1);
        }
        // a line for the empty space under the resting pill
        {
            let pal = self.pal();
            let t = "Pick a page. The island answers.";
            let tw = self.fonts.measure(Weight::Regular, t, 12.5 * s);
            let ty = (self.mascot_home(sy).1 + 190.0) * s;
            let a = 0.75 * (1.0 - { let u = (self.zoom_t / 0.2).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) });
            if a > 0.01 {
                self.fonts.draw(pm, Weight::Regular, t, (self.w / 2.0) * s - tw / 2.0, ty, 12.5 * s, pal.dim, a);
            }
        }
        self.draw_links(pm, sy);
        self.draw_mascot(pm, sy);
        self.draw_satellites(pm, sy);
        let w = self.w;
        // the island: at the top, over Bloop (its picture starts a little higher)
        let off = (crate::ui::TOP + 20.0) * (self.preview_sc / s);
        let pill_y = self.pill_y();
        let top = pill_y - off - 30.0 * self.open_k;
        self.draw_stage(pm, SIDE_COL, top + sy, w - 2.0 * SIDE_COL, (STAGE_Y + self.stage_h() - top).max(60.0));
    }

    /// The faint dots, two dashed rings round the island and a dashed line from it to each satellite (made once for a size and colours).
    /// How far the island is lifted now (logical px): it floats up and down very slowly.
    fn island_bob(&self) -> f32 {
        (self.t_anim * 1.25).sin() * 2.2
    }

    /// Where the island sits (centre y, logical, without the scroll): at the top of the stage, whatever the page.
    fn pill_y(&self) -> f32 {
        STAGE_Y + 60.0 + self.stage_dy()
    }

    /// Bloop's place when nothing is open (centre, logical, with the scroll).
    fn mascot_home(&self, sy: f32) -> (f32, f32) {
        (self.w / 2.0, STAGE_Y + 292.0 + self.stage_dy() + sy)
    }

    /// The open page: x of its card, the card's inner width, x of Bloop's place at its side, y of the card's top (with the scroll).
    fn open_layout(&self, sy: f32) -> (f32, f32, f32, f32) {
        let w = self.w;
        let cw = 300.0f32.min(w - 100.0).max(220.0);
        let sw_ = cw + 36.0;
        ((w - sw_) / 2.0, cw, 0.0, STAGE_Y + 150.0 + self.stage_dy() + sy)
    }

    /// The places Bloop can peek from, round the card: eight of them. (hidden centre, peeking centre, which way his face turns) for place `side`.
    fn peek_place(&self, side: u8, sy: f32) -> ((f32, f32), (f32, f32), (f32, f32)) {
        let (x0, cw, _, top) = self.open_layout(sy);
        let (w_, h_) = (cw + 36.0, self.sheet_disp.max(80.0));
        let r = 56.0 * 0.8;
        let mid_y = top + h_ * 0.6;
        match side % 8 {
            0 => ((x0 + 1.05 * r, mid_y), (x0 - 0.1 * r, mid_y), (-1.0, 0.0)),
            1 => ((x0 + w_ - 1.05 * r, mid_y), (x0 + w_ + 0.1 * r, mid_y), (1.0, 0.0)),
            2 => ((x0 + w_ * 0.2, top + 1.05 * r), (x0 + w_ * 0.2, top - 0.1 * r), (0.0, -1.0)),
            3 => ((x0 + w_ * 0.8, top + 1.05 * r), (x0 + w_ * 0.8, top - 0.1 * r), (0.0, -1.0)),
            4 => ((x0 + w_ * 0.2, top + h_ - 1.05 * r), (x0 + w_ * 0.2, top + h_ + 0.1 * r), (0.0, 1.0)),
            5 => ((x0 + w_ * 0.8, top + h_ - 1.05 * r), (x0 + w_ * 0.8, top + h_ + 0.1 * r), (0.0, 1.0)),
            6 => ((x0 + 1.0 * r, top + 1.0 * r), (x0 - 0.02 * r, top - 0.02 * r), (-0.7, -0.7)),
            _ => ((x0 + w_ - 1.0 * r, top + 1.0 * r), (x0 + w_ + 0.02 * r, top - 0.02 * r), (0.7, -0.7)),
        }
    }

    /// Is there room outside the card for him to peek from this place?
    fn peek_fits(&self, side: u8, sy: f32) -> bool {
        let (_, (px, py), _) = self.peek_place(side, sy);
        let r = 56.0 * 0.8;
        px - r >= 6.0 && px + r <= self.w - 6.0 && py - r >= STAGE_Y + 40.0 + self.stage_dy() + sy && py + r <= STAGE_Y + self.stage_h() - 6.0 + sy
    }

    /// Bloop's place now: at home, or behind the open card (peeking out of it); centre x, centre y, size, and how far his face is shifted.
    fn mascot_now(&self, sy: f32) -> (f32, f32, f32, f32, f32) {
        let zt = self.zoom_t.clamp(0.0, 1.0);
        let back = |u: f32| { let u = u.clamp(0.0, 1.0); if u >= 1.0 { 1.0 } else { let v = u - 1.0; 1.0 + 2.2 * v * v * v + 1.2 * v * v } };
        let sm = |u: f32| { let u = u.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
        let (hx, hy) = self.mascot_home(sy);
        let (hid, pk, dir) = self.peek_place(self.peek_side, sy);
        // how far out of the card he is: coming out overshoots a little (a pop), going back is smooth
        let t = self.peek_k.clamp(0.0, 1.0);
        let pe = if self.peek_state == 0 { back(t) } else { sm(t) };
        let (tx, ty) = (hid.0 + (pk.0 - hid.0) * pe, hid.1 + (pk.1 - hid.1) * pe);
        let r = 56.0 * 0.8;
        let sh = 0.78 * r * pe.clamp(0.0, 1.0);
        // a little swell just before the pop
        let swell = 1.0 + 0.14 * (std::f32::consts::PI * (zt / 0.14).clamp(0.0, 1.0)).sin();
        if self.open {
            if zt < 0.14 {
                (hx, hy, swell, 0.0, 0.0)
            } else if zt < 0.84 {
                // (popped: only the burst is drawn, see draw_mascot)
                (hx, hy, 0.0, 0.0, 0.0)
            } else {
                // he forms again, peeking out from behind the card
                (tx, ty, 0.8, dir.0 * sh, dir.1 * sh)
            }
        } else if zt > 0.85 {
            // the card is being put away: he pops away from where he peeks
            (tx, ty, 0.8 * sm((zt - 0.85) / 0.15), dir.0 * sh, dir.1 * sh)
        } else if zt > 0.3 {
            (hx, hy, 0.0, 0.0, 0.0)
        } else {
            // and forms again at home as the card goes
            (hx, hy, back((0.3 - zt) / 0.3), 0.0, 0.0)
        }
    }

    /// Where a page's label is (its top left corner): round Bloop, three on each side, level with the part of him it belongs to.
    fn sat_pos(&self, page: u8, sy: f32) -> (f32, f32) {
        let (mx, my) = self.mascot_home(sy);
        let (rx, ry) = self.ring_size();
        let i = page as f32;
        let a = self.sat_angle(page);
        // (a label under the mouse holds still, so it is easy to press)
        let bob = (self.t_anim * 0.9 + i * 1.3).sin() * 2.0 * (1.0 - self.sat_hov[(page as usize).min(5)]);
        let (x, y) = (mx + rx * a.cos() - SAT_W / 2.0, my + ry * a.sin() + bob - SAT_H / 2.0);
        // arriving: out of Bloop, one after another, with a little overshoot
        let q = ((self.t_anim - 0.08 - 0.07 * i) / 0.65).clamp(0.0, 1.0);
        let e = if q >= 1.0 { 1.0 } else { let u = q - 1.0; 1.0 + 2.70158 * u * u * u + 1.70158 * u * u };
        let (cx, cy) = (mx - SAT_W / 2.0, my - SAT_H / 2.0);
        (cx + (x - cx) * e, cy + (y - cy) * e)
    }

    /// The ring the labels go round Bloop on (half width, half height). The top and the bottom of it stay clear of the island and of the stage's edge.
    fn ring_size(&self) -> (f32, f32) {
        ((self.w / 2.0 - SAT_W / 2.0 - 24.0).clamp(190.0, 250.0), 148.0)
    }

    /// Where on the ring a page's label is now (radians, 0 = right, clockwise on the screen): evenly spaced, and the whole ring turns slowly.
    fn sat_angle(&self, page: u8) -> f32 {
        self.orbit + (210.0 + 60.0 * page as f32).to_radians()
    }

    /// How far the zoom into the open page has come (eased, 0..1).
    fn zoom_e(&self) -> f32 {
        let t = self.zoom_t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// A line of text broken into lines that fit `width` (logical px) at `size`: at spaces, and after " - " if it fits better.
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

    fn set_hot(&mut self, hot: Hot) {
        match self.hot.iter_mut().find(|r| r.id == hot.id) {
            Some(r) => *r = hot,
            None => self.hot.push(hot),
        }
    }

    /// The switches of the open group: id, name, picture, on (two or more of them are round buttons on the card; a single one is a row).
    fn moon_items(&self) -> Vec<(Id, &'static str, u8, bool)> {
        let rows = self.rows();
        rows.iter()
            .filter(|r| self.in_group(r))
            .filter_map(|r| match r {
                Row::Toggle(id, _, _, on) => {
                    let (l, g) = icon_for(*id);
                    Some((*id, l, g, *on))
                }
                _ => None,
            })
            .collect()
    }

    fn switches_are_moons(&self, rows: &[Row]) -> bool {
        rows.iter().filter(|r| self.in_group(r) && matches!(r, Row::Toggle(..))).count() >= 2
    }

    /// Bloop: a pill like the island, with a thin cream rim, two tall pill eyes that follow the mouse and a small orange smile.
    /// He wobbles, squishes when he is poked or a switch is flipped, and blinks now and then.
    fn draw_mascot(&mut self, pm: &mut Pixmap, sy: f32) {
        let s = self.scale;
        let (mx, my, k, fdx, fdy) = self.mascot_now(sy);
        let t = self.t_anim;
        let ze = self.zoom_e();
        // at home he is a pill; peeking out from behind the open card he is a round bubble
        let zt_ = self.zoom_t.clamp(0.0, 1.0);
        let round = if self.open { zt_ >= 0.84 } else { zt_ > 0.85 };
        let (pw, ph_) = if round { (1.0, 1.0) } else { (PILL_W, PILL_H) };
        // the pop: the bubble bursts into a ring and little drops that fly out and fade (just as the card comes out of him)
        if self.open && self.zoom_t > 0.12 && self.zoom_t < 0.66 {
            let p = ((self.zoom_t - 0.14) / 0.46).clamp(0.0, 1.0);
            let (bx, by) = self.mascot_home(sy);
            let cream = [242, 234, 216];
            let r0 = 56.0;
            let a = (1.0 - p).powf(1.3);
            let mut ring = PathBuilder::new();
            let (rrx, rry) = (r0 * PILL_W * (1.0 + 0.55 * p), r0 * PILL_H * (1.0 + 0.55 * p));
            if let Some(oval) = tiny_skia::Rect::from_xywh((bx - rrx) * s, (by - rry) * s, 2.0 * rrx * s, 2.0 * rry * s) {
                ring.push_oval(oval);
            }
            if let Some(path) = ring.finish() {
                let mut paint = Paint::default();
                paint.set_color_rgba8(cream[0], cream[1], cream[2], (230.0 * a) as u8);
                paint.anti_alias = true;
                pm.stroke_path(&path, &paint, &Stroke { width: (3.0 * (1.0 - p) + 0.8) * s, ..Default::default() }, Transform::identity(), None);
            }
            for j in 0..12 {
                let ang = j as f32 / 12.0 * std::f32::consts::TAU + 0.3;
                let dist = r0 * (0.85 + 1.35 * p) * if j % 2 == 0 { 1.0 } else { 0.78 };
                let (dx, dy) = (bx + ang.cos() * dist * PILL_W, by + ang.sin() * dist * PILL_H);
                let mut pb = PathBuilder::new();
                pb.push_circle(dx * s, dy * s, (2.0 + 3.2 * (1.0 - p) + (j % 3) as f32 * 0.8) * s);
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(cream[0], cream[1], cream[2], (210.0 * a) as u8);
                    paint.anti_alias = true;
                    pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
                }
            }
        }
        if k < 0.03 {
            // (not taken out of the list - that would shift the places of the card's buttons - but made too small to press)
            for r in self.hot.iter_mut().filter(|r| r.id == Id::Planet || r.id == Id::Poke) {
                r.w = 0.0;
                r.h = 0.0;
            }
            return;
        }
        let sl = self.bloop_sleepy();
        let wake_age = t - self.woke_t;
        let start = if (0.1..1.0).contains(&wake_age) { let u = (wake_age - 0.1) / 0.9; (std::f32::consts::PI * u).sin().powf(0.8) } else { 0.0 };
        let my = my + (t * (1.2 - 0.7 * sl)).sin() * 3.0 * (1.0 - 0.4 * sl);
        let age = t - self.bounce_t;
        let (sq, happy) = if (0.0..0.8).contains(&age) { ((age * 13.0).sin() * (1.0 - age / 0.8) * 0.1, 1.0 - age / 0.8) } else { (0.0, 0.0) };
        let wob = (t * 1.7).sin() * 0.025;
        let r = 56.0 * k;
        let (rw, rh) = (r * pw * (1.0 + sq + wob), r * ph_ * (1.0 - sq - wob));
        let cream = [242, 234, 216];
        let orange = [255, 122, 36];
        // a soft shadow on the floor (only when he is at home)
        if ze < 0.5 {
            rr(pm, s, mx - r * 0.62 * pw.min(1.3), my + r * ph_ + 10.0 * k, r * 1.24 * pw.min(1.3), 9.0 * k, 4.5 * k, [0, 0, 0], 0.35 * (1.0 - ze * 2.0));
        }
        // the pill (a faint cream fill, a thin rim and the dark body): kept as a picture for each size (to the pixel) it takes
        {
            let (wpx, hpx) = ((rw * s).round().max(4.0) as u32, (rh * s).round().max(4.0) as u32);
            let key = (wpx, hpx, s.to_bits(), round);
            let idx = match self.mascot_bodies.iter().position(|(k, _)| *k == key) {
                Some(i) => i,
                None => {
                    let pad = (6.0 * s).ceil() as u32;
                    let mut body = Pixmap::new(wpx * 2 + pad * 2, hpx * 2 + pad * 2).unwrap_or_else(|| Pixmap::new(1, 1).unwrap());
                    let (bw_, bh_) = (wpx as f32, hpx as f32);
                    let (cx_, cy_) = (pad as f32 + bw_, pad as f32 + bh_);
                    rr(&mut body, 1.0, cx_ - bw_ - 4.0, cy_ - bh_ - 4.0, 2.0 * bw_ + 8.0, 2.0 * bh_ + 8.0, bh_ + 4.0, cream, 0.06);
                    rr(&mut body, 1.0, cx_ - bw_ - 1.5, cy_ - bh_ - 1.5, 2.0 * bw_ + 3.0, 2.0 * bh_ + 3.0, bh_ + 1.5, cream, 0.95);
                    rr(&mut body, 1.0, cx_ - bw_, cy_ - bh_, 2.0 * bw_, 2.0 * bh_, bh_, [15, 15, 14], 1.0);
                    rr(&mut body, 1.0, cx_ - bw_, cy_ - bh_, 2.0 * bw_, 2.0 * bh_, bh_, cream, 0.05);
                    if round {
                        // the shine, up on the left (the bubble)
                        let mut pb = PathBuilder::new();
                        let (sx0, sy0) = (cx_ - bw_ * 0.46, cy_ - bh_ * 0.5);
                        if let Some(rect) = tiny_skia::Rect::from_xywh(sx0 - 10.0 * k * s, sy0 - 5.5 * k * s, 20.0 * k * s, 11.0 * k * s) {
                            pb.push_oval(rect);
                            if let Some(p) = pb.finish() {
                                let mut paint = Paint::default();
                                paint.set_color_rgba8(255, 255, 255, 120);
                                paint.anti_alias = true;
                                body.fill_path(&p, &paint, tiny_skia::FillRule::Winding, Transform::from_rotate_at(-35.0, sx0, sy0), None);
                            }
                        }
                    }
                    if self.mascot_bodies.len() >= 24 {
                        self.mascot_bodies.clear();
                    }
                    self.mascot_bodies.push((key, body));
                    self.mascot_bodies.len() - 1
                }
            };
            let pad = (6.0 * s).ceil() as i32;
            let (bx, by) = ((mx * s).round() as i32 - wpx as i32 - pad, (my * s).round() as i32 - hpx as i32 - pad);
            blit_over(pm, &self.mascot_bodies[idx].1, bx, by);
        }
        // the eyes: two dots that follow the mouse (a little way), and blink
        let ph = t % 4.3;
        let blink = if ph < 0.13 { ((ph - 0.065).abs() / 0.065).clamp(0.0, 1.0) } else { 1.0 };
        let (fx, fy) = (mx + fdx, my + fdy);
        // he looks at the mouse; when it is not about, at the card
        let (open_x, open_w, _, open_top) = self.open_layout(sy);
        let target = match self.mouse_l {
            Some(p) => Some(p),
            None if ze > 0.5 => Some((open_x + (open_w + 36.0) / 2.0, open_top + self.sheet_disp / 2.0)),
            None => None,
        };
        let goal = match target {
            Some((px, py)) => {
                let (vx, vy) = (px - fx, py - fy);
                let d = (vx * vx + vy * vy).sqrt().max(1.0);
                let f = (d / 220.0).min(1.0);
                (vx / d * f, vy / d * f)
            }
            // the mouse is not about: he looks around by himself, now and then (and straight ahead when he sleeps)
            None if sl < 0.5 => {
                const SPOTS: [(f32, f32); 8] = [(0.0, 0.0), (-0.85, 0.15), (0.0, 0.0), (0.8, -0.25), (0.15, 0.7), (0.0, 0.0), (0.9, 0.3), (-0.6, -0.6)];
                let seg = (t / 2.4).floor();
                let h = ((seg * 12.9898).sin() * 43758.5453).fract().abs();
                SPOTS[(h * 8.0) as usize % 8]
            }
            None => (0.0, 0.0),
        };
        // (the eyes ease to where they want to look: nothing jumps when the mouse leaves or comes back)
        let dt_ = (t - self.look_t).clamp(0.0, 0.1);
        self.look_t = t;
        let ease = 1.0 - (-dt_ * 9.0).exp();
        self.look_cur = (self.look_cur.0 + (goal.0 - self.look_cur.0) * ease, self.look_cur.1 + (goal.1 - self.look_cur.1) * ease);
        let (look_x, look_y) = (self.look_cur.0 * 9.0 * k, self.look_cur.1 * 7.0 * k);
        let bars_a = 1.0 - ((sl - 0.45) / 0.35).clamp(0.0, 1.0);
        let arc_a = ((sl - 0.5) / 0.4).clamp(0.0, 1.0);
        for sd in [-1.0f32, 1.0] {
            let (ex, ey) = if round { (fx + sd * 20.0 * k + look_x, fy - 6.0 * k + look_y) } else { (fx + sd * 21.0 * k + look_x, fy - 5.0 * k + look_y) };
            let (ew0, eh0) = if round { (13.0, 13.0) } else { (10.0, 21.0) };
            // (opening, the eyes are narrow first, then they widen with the start)
            let (ew, eh) = (ew0 * k * (1.0 + 0.2 * start), eh0 * k * blink.max(0.1) * (1.0 + 0.3 * start) * (1.0 - 0.5 * sl));
            if bars_a > 0.01 {
                rr(pm, s, ex - ew / 2.0, ey - eh / 2.0, ew, eh, ew.min(eh) / 2.0, cream, bars_a);
            }
            if arc_a > 0.01 {
                // a closed eye: a little curve, like the island's
                let mut pb = PathBuilder::new();
                pb.move_to((ex - 7.0 * k) * s, (ey + 1.0 * k) * s);
                pb.quad_to(ex * s, (ey + 8.0 * k) * s, (ex + 7.0 * k) * s, (ey + 1.0 * k) * s);
                if let Some(p) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(cream[0], cream[1], cream[2], (255.0 * arc_a) as u8);
                    paint.anti_alias = true;
                    pm.stroke_path(&p, &paint, &Stroke { width: 3.0 * k * s, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, Transform::identity(), None);
                }
            }
        }
        // the smile (bigger right after a poke; a small one asleep)
        {
            let (cx, cy) = (fx + look_x * 0.5, fy + if round { 22.0 } else { 16.0 } * k + look_y * 0.4);
            let (hw, dp) = if round { (15.0, 13.0) } else { (9.0, 7.0) };
            let mut pb = PathBuilder::new();
            pb.move_to((cx - hw * k) * s, cy * s);
            pb.quad_to(cx * s, (cy + (dp + 0.8 * dp * happy - 0.4 * dp * sl) * k) * s, (cx + hw * k) * s, cy * s);
            if let Some(p) = pb.finish() {
                let mut paint = Paint::default();
                paint.set_color_rgba8(orange[0], orange[1], orange[2], 255);
                paint.anti_alias = true;
                pm.stroke_path(&p, &paint, &Stroke { width: if round { 4.2 } else { 3.4 } * k * s, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, Transform::identity(), None);
            }
        }
        // asleep (at home): two z's float up from his head; just woken: a small "!"
        if ze < 0.3 && !round {
            let zt = t % 3.2;
            if sl > 0.9 {
                for (j, size) in [(0.0f32, 13.0f32), (0.45, 19.0)] {
                    let u = ((zt / 3.2) + j) % 1.0;
                    let a = (u / 0.2).min(1.0) * (1.0 - u).powf(0.8);
                    let (zx, zy) = (mx + (0.55 + 0.45 * u) * r * PILL_W, my - r * PILL_H * (0.7 + 0.9 * u));
                    self.fonts.draw(pm, Weight::Bold, "z", zx * s, zy * s, size * k * s, cream, a * sl);
                }
            }
            if start > 0.01 {
                self.fonts.draw(pm, Weight::Bold, "!", (mx + 0.62 * r * PILL_W) * s, (my - 0.55 * r * PILL_H) * s, 22.0 * k * s, orange, start.min(1.0));
            }
        }
        // two little bubbles beside him (at home)
        for (i, (dx, dy, br)) in [(-0.9f32, -0.55f32, 3.2f32), (0.95, -0.8, 2.4)].iter().enumerate().filter(|_| ze < 0.3) {
            let fl = (t * 0.9 + i as f32 * 2.3).sin() * 3.0;
            let mut pb = PathBuilder::new();
            pb.push_circle((mx + dx * r * pw) * s, (my + dy * r * ph_ + fl) * s, br * k * s);
            if let Some(p) = pb.finish() {
                let mut paint = Paint::default();
                paint.set_color_rgba8(cream[0], cream[1], cream[2], 150);
                paint.anti_alias = true;
                pm.stroke_path(&p, &paint, &Stroke { width: 1.3 * s, ..Default::default() }, Transform::identity(), None);
            }
        }
        // pressing him: a poke when he is at home, the way back when a page is open
        // (replaced where it is, never taken out and put at the end: that would shift the places of the card's own buttons in the list)
        // (while the card is put away for the island's demonstration he is not pressable: his hidden half must not catch presses meant for nothing)
        if k <= 0.5 || (self.open && self.open_k >= 0.2) {
            for r in self.hot.iter_mut().filter(|r| r.id == Id::Planet || r.id == Id::Poke) {
                r.w = 0.0;
                r.h = 0.0;
            }
        } else {
            let hot = Hot { id: if self.open { Id::Planet } else { Id::Poke }, x: mx - r * pw - 8.0, y: my - r * ph_ - 8.0, w: 2.0 * r * pw + 16.0, h: 2.0 * r * ph_ + 16.0 };
            self.set_hot(hot);
        }
    }

    /// The way back (bottom left) while a page is open.
    fn draw_scene_layer(&mut self, _pm: &mut Pixmap, _sy: f32) {
        // (the way back is in the card's footer now)
    }

    /// A trail of little bubbles behind each label (the way it goes round): the direction of the turn can be seen without any line. The trails fade
    /// when the ring slows down to a stop (the mouse on a label, a page open).
    fn draw_links(&mut self, pm: &mut Pixmap, sy: f32) {
        let s = self.scale;
        let pal = self.pal();
        let (mx, my) = self.mascot_home(sy);
        let (rx, ry) = self.ring_size();
        let arrive = ((self.t_anim - 0.6) / 0.6).clamp(0.0, 1.0) * (1.0 - self.zoom_e() * 3.0).clamp(0.0, 1.0);
        let moving = self.orbit_v.clamp(0.0, 1.0);
        if arrive <= 0.0 || moving < 0.02 {
            return;
        }
        for page in 0..6u8 {
            let col = mix(pal.text, [242, 234, 216], 0.6);
            let a0 = self.sat_angle(page);
            let (lx, ly) = (mx + rx * a0.cos(), my + ry * a0.sin());
            for k in 1..=5 {
                let a = a0 - k as f32 * 0.16;
                let (x, y) = (mx + rx * a.cos(), my + ry * a.sin());
                // (not under its own label)
                if (x - lx).abs() < SAT_W / 2.0 + 7.0 && (y - ly).abs() < SAT_H / 2.0 + 7.0 {
                    continue;
                }
                let r = (4.4 - 0.5 * k as f32).max(1.0);
                let al = (1.0 - k as f32 / 6.0) * 0.9 * arrive * moving * (1.0 - 0.6 * self.open_k);
                let mut pb = PathBuilder::new();
                pb.push_circle(x * s, y * s, r * s);
                if let Some(p) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(col[0], col[1], col[2], (255.0 * 0.65 * al) as u8);
                    paint.anti_alias = true;
                    pm.stroke_path(&p, &paint, &Stroke { width: 1.3 * s, ..Default::default() }, Transform::identity(), None);
                }
            }
        }
    }

    /// What a page's satellite says under its name.
    fn sat_caption(&self, page: u8) -> String {
        let s = &self.s;
        match page {
            0 => if self.autostart { "Autostart on" } else { "Autostart off" }.to_string(),
            1 => format!("{} - {}", if s.show_music_pill { "Pill on" } else { "Pill off" }, if s.lyrics_anim == 1 { "Karaoke" } else { "Smooth" }),
            2 => {
                let on = [s.notifications, s.use_bubble, s.hide_windows_popups, s.status_pills, s.device_pills, s.privacy_dots, s.download_pill, s.copied_pill, s.dnd_quiet].iter().filter(|b| **b).count();
                format!("{on} of 9 on")
            }
            3 => match s.maximized {
                MaxMode::Notch => "Slim notch",
                MaxMode::Hide => "Hidden",
                MaxMode::Normal => "Plain",
            }
            .to_string(),
            4 => format!("Size {} %", s.scale_pct),
            _ => if self.ready { "Update ready".to_string() } else { format!("v{}", crate::version::VERSION) },
        }
    }

    /// The six pages as capsules on both sides of the island: an icon, the name, a line of what is set. The chosen one is filled with its colour.
    #[allow(non_snake_case, unused_variables)]
    /// One satellite's picture (its shadow, body, icon and two lines of text) with its top left corner at (x, y). Drawn once and kept (see `draw_satellites`).
    fn draw_sat_body(&mut self, pm: &mut Pixmap, page: u8, x: f32, y: f32, k: f32, hov: bool) {
        let s = self.scale;
        let pal = self.pal();
        let (CARD, CARD_HOVER, EDGE, TEXT, DIM) = (pal.card, pal.card_hover, pal.edge, pal.text, pal.dim);
        let lum = |c: [u8; 3]| c[0] as f32 * 0.299 + c[1] as f32 * 0.587 + c[2] as f32 * 0.114;
        let col = self.cat_color(page);
        let on_col: [u8; 3] = if lum(col) > 150.0 { [20, 20, 26] } else { [255, 255, 255] };
        // a soft shadow under it, so it hovers
        for (grow, drop, a) in [(7.0, 10.0, 0.05f32), (4.0, 7.0, 0.07), (1.5, 4.0, 0.09)] {
            rr(pm, s, x - grow, y + drop - grow * 0.4, SAT_W + 2.0 * grow, SAT_H + 2.0 * grow * 0.6, 18.0 + grow, [0, 0, 0], a * if pal.light { 0.5 } else { 1.0 });
        }
        let base = if hov { CARD_HOVER } else { CARD };
        if k > 0.05 {
            rr(pm, s, x - 5.0, y - 5.0, SAT_W + 10.0, SAT_H + 10.0, 23.0, col, 0.16 * k);
        }
        rr(pm, s, x - 1.0, y - 1.0, SAT_W + 2.0, SAT_H + 2.0, 19.0, mix(EDGE, col, k), 1.0);
        rr(pm, s, x, y, SAT_W, SAT_H, 18.0, mix(base, col, k * 0.92), 1.0);
        // the icon, in a round badge
        let (cx, cy) = (x + 28.0, y + SAT_H / 2.0);
        let badge = mix(mix(CARD, col, 0.22), on_col, k * 0.14);
        rr(pm, s, cx - 16.0, cy - 16.0, 32.0, 32.0, 16.0, badge, 1.0);
        self.draw_glyph(pm, page as usize, cx, cy, 20.0, mix(col, on_col, k), badge);
        let name_col = mix(TEXT, on_col, k);
        let cap_col = mix(DIM, on_col, k * 0.75);
        let tw = SAT_W - 52.0 - 8.0;
        let name = self.fonts.fit(Weight::Semibold, PAGES[page as usize], 13.5 * s, tw * s);
        self.text_mid(pm, Weight::Semibold, &name, x + 52.0, y + 21.0, 13.5, name_col);
        let cap = self.sat_caption(page);
        let cap = self.fonts.fit(Weight::Regular, &cap, 11.5 * s, tw * s);
        self.text_mid(pm, Weight::Regular, &cap, x + 52.0, y + 39.0, 11.5, cap_col);
    }

    fn draw_satellites(&mut self, pm: &mut Pixmap, sy: f32) {
        let s = self.scale;
        const M: f32 = 16.0;
        for page in 0..6u8 {
            let id = Id::Nav(page);
            let col = self.cat_color(page);
            let k = self.dock_k[page as usize];
            let hov = self.hover == Some(id);
            let lift_k = self.sat_hov[page as usize];
            let (x, y0) = self.sat_pos(page, sy);
            let y = y0 - 3.0 * k - 3.0 * lift_k;
            // opening a page: the labels burst outward from Bloop and fade fast (the pressed one too); coming back they are drawn in again
            let ze = self.zoom_e();
            let zt = self.zoom_t.clamp(0.0, 1.0);
            let (mut x, mut y, mut alpha) = (x, y, 1.0f32);
            if zt > 0.0 {
                let (hx, hy) = self.mascot_home(sy);
                let out = 1.0 + 0.32 * { let u = (zt / 0.45).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
                x = hx + (x + SAT_W / 2.0 - hx) * out - SAT_W / 2.0;
                y = hy + (y + SAT_H / 2.0 - hy) * out - SAT_H / 2.0;
                alpha = 1.0 - { let u = ((zt - 0.04) / 0.3).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
            }
            // a ring that spreads from the satellite that was just chosen
            let age = (self.t_anim - self.pulse.1) / 0.7;
            if self.pulse.0 == page && (0.0..1.0).contains(&age) && ze <= 0.0 {
                let g = 4.0 + 22.0 * (1.0 - (1.0 - age).powi(3));
                rr(pm, s, x - g, y - g, SAT_W + 2.0 * g, SAT_H + 2.0 * g, 18.0 + g, col, 0.34 * (1.0 - age));
            }
            // the picture of the satellite is kept while nothing about it changes (the colour, the open state, the mouse), and put in place each time
            let cap = self.sat_caption(page);
            let key = (page, self.pal_theme, self.pal_k.to_bits(), (k * 24.0).round() as u8, hov, cap, s.to_bits());
            let cached = self.sat_cache[page as usize].as_ref().map(|(kk, _)| *kk == key).unwrap_or(false);
            if !cached {
                let (w_, h_) = (((SAT_W + 2.0 * M) * s).ceil() as u32, ((SAT_H + 2.0 * M) * s).ceil() as u32);
                if let Some(mut small) = Pixmap::new(w_, h_) {
                    self.draw_sat_body(&mut small, page, M, M, k, hov);
                    self.sat_cache[page as usize] = Some((key, small));
                }
            }
            if let Some((kk, small)) = self.sat_cache[page as usize].take() {
                let (px, py) = ((x - M) * s, (y - M) * s);
                let a = alpha * (1.0 - 0.5 * self.open_k);
                if a <= 0.01 {
                } else if a < 0.99 {
                    blit_alpha(pm, &small, px.round() as i32, py.round() as i32, a);
                } else {
                    blit_over(pm, &small, px.round() as i32, py.round() as i32);
                }
                self.sat_cache[page as usize] = Some((kk, small));
            }
            if self.zoom_t < 0.2 && !self.open {
                let hot = Hot { id, x, y, w: SAT_W, h: SAT_H };
                match self.hot.iter_mut().find(|r| r.id == id) {
                    Some(r) => *r = hot,
                    None => self.hot.push(hot),
                }
            }
        }
        self.draw_scene_layer(pm, sy);
    }

    /// An arc of a circle, from `a0` to `a1` degrees (0 = right, going clockwise on the screen), with round ends.
    #[allow(clippy::too_many_arguments)]
    /// The short line under a card's name (the long one is shown under the dock while the mouse is on it).
    fn short_desc(id: Id) -> Option<&'static str> {
        Some(match id {
            Id::Autostart => "Open Bloop when you sign in",
            Id::Pill => "Cover and equalizer at the top",
            Id::PlayerFront => "No pill while the player is open",
            Id::Lyrics => "Lyrics button, from lrclib.net",
            Id::PlayerVolume => "Music volume in the player",
            Id::Eq => "Otherwise it is white",
            Id::Notif => "Messages from your apps",
            Id::Bubble => "A small bubble while music plays",
            Id::StatusPills => "Wi-Fi, Bluetooth, battery ...",
            Id::DevicePills => "Speaker, controller ... connected",
            Id::CopiedPill => "A pill when you copy something",
            Id::PrivacyDots => "A dot while the microphone or camera is in use",
            Id::DownloadPill => "A pill while something downloads",
            Id::Mascot => "A little face in the resting pill",
            Id::HidePopups => "No double pop-ups from Windows",
            Id::DndQuiet => "Only listed in the home view",
            Id::Sounds => "Notifications, pills, play / skip",
            Id::FsHide => "Videos and games get the screen",
            Id::GameCalm => "Pauses everything while a game is in front",
            Id::CheckUpd => "Every 6 hours, from GitHub",
            Id::AskEnabled => "A hotkey that answers what is on screen",
            Id::MaxOpt(0) => "A thin notch hangs from the top",
            Id::MaxOpt(1) => "Gone until the mouse hits the top",
            Id::MaxOpt(2) => "The island stays as it is",
            _ => return None,
        })
    }

    /// The rows of a page as the pieces the page is made of: chips, dials, orbs and buttons.
    /// Is this row in the group that is open (a page without groups shows all of its rows)?
    fn in_group(&self, r: &Row) -> bool {
        let g = groups(self.page);
        if g.len() < 2 {
            return true;
        }
        let id = match r {
            Row::Toggle(i, ..) | Row::Slider(i, ..) | Row::Button(i, ..) => *i,
            Row::Radio(..) => Id::MaxOpt(0),
            Row::LyrAnims(_) => Id::LyrAnim(0),
            Row::Themes(_) => Id::Theme(0),
            Row::Pick(f, ..) => f(0),
            Row::Note(i, _) => *i,
        };
        g[(self.group_shown as usize).min(g.len() - 1)].1.iter().any(|i| same_kind(*i, id))
    }

    /// Bring up the page and group that hold a control (so it can be pressed), if it is not on show.
    fn reveal(&mut self, id: Id) -> bool {
        for page in 0..6u8 {
            let g = groups(page);
            for (gi, (_, ids)) in g.iter().enumerate() {
                if ids.iter().any(|i| same_kind(*i, id)) {
                    self.set_page(page);
                    self.group = gi as u8;
                    self.group_shown = gi as u8;
                    self.page_anim = 1.0;
                    self.zoom_t = 1.0;
                    return true;
                }
            }
            if g.is_empty() {
                let keep = self.page;
                self.page = page;
                let has = self.rows().iter().any(|r| match r {
                    Row::Toggle(i, ..) | Row::Slider(i, ..) | Row::Button(i, ..) => *i == id,
                    _ => false,
                });
                self.page = keep;
                if has {
                    self.set_page(page);
                    self.page_anim = 1.0;
                    self.zoom_t = 1.0;
                    return true;
                }
            }
        }
        false
    }

    fn pieces(&self, rows: &[Row]) -> Vec<Piece> {
        let mut out = Vec::new();
        for r in rows {
            if !self.in_group(r) {
                continue;
            }
            match r {
                Row::Toggle(id, title, desc, on) => {
                    if self.switches_are_moons(rows) {
                        let (label, glyph) = icon_for(*id);
                        out.push(Piece::Icon { id: *id, label, glyph, on: *on });
                    } else {
                        out.push(Piece::Chip { id: *id, label: title.to_string(), desc: desc.to_string(), on: *on, radio: false });
                    }
                }
                Row::Slider(id, title, _, v, lo, hi, text) => {
                    let (val, unit) = match text.split_once(' ') {
                        Some((a, b)) => (a.to_string(), b.to_string()),
                        None => (text.clone(), String::new()),
                    };
                    out.push(Piece::Dial { id: *id, label: match id { Id::CardSecs => "Card time".to_string(), Id::Speed => "Speed".to_string(), Id::Scale => "Size".to_string(), _ => title.to_string() }, v: *v, lo: *lo, hi: *hi, val, unit });
                }
                Row::Radio(title, _, chosen, opts) => {
                    out.push(Piece::Heading(title.to_string()));
                    let short = ["Slim notch", "Hide", "Do nothing"];
                    for i in 0..3 {
                        out.push(Piece::Chip { id: Id::MaxOpt(i as u8), label: short[i].to_string(), desc: Self::short_desc(Id::MaxOpt(i as u8)).map(|d| d.to_string()).unwrap_or_else(|| opts[i].to_string()), on: *chosen == i, radio: true });
                    }
                }
                Row::Pick(f, title, chosen, opts) => {
                    out.push(Piece::Heading(title.to_string()));
                    for (i, (n, d)) in opts.iter().enumerate() {
                        out.push(Piece::Chip { id: f(i as u8), label: n.to_string(), desc: d.to_string(), on: *chosen == i, radio: true });
                    }
                }
                Row::Note(_, text) => out.push(Piece::Text(text.clone())),
                Row::LyrAnims(chosen) => {
                    out.push(Piece::Heading("How the lyrics move".into()));
                    let names = [("Smooth", "Lines glide, the lit one grows"), ("Karaoke", "Words light up as they are sung")];
                    for (i, (n, d)) in names.iter().enumerate() {
                        out.push(Piece::Chip { id: Id::LyrAnim(i as u8), label: n.to_string(), desc: d.to_string(), on: *chosen as usize == i, radio: true });
                    }
                    out.push(Piece::Text("Tip: hold Ctrl and turn the mouse wheel over the lyrics to move one song's words earlier or later (it is remembered for that song).".into()));
                }
                Row::Themes(chosen) => {
                    if groups(self.page).len() < 2 {
                        out.push(Piece::Heading("Theme".into()));
                    }
                    for (i, t) in THEMES.iter().enumerate() {
                        out.push(Piece::Orb(i as u8, t.name, *chosen as usize == i));
                    }
                }
                Row::Button(id, title, desc, label, style) => {
                    // (the two small buttons of the key only exist while a key is saved)
                    if matches!(id, Id::AskKeyCheck | Id::AskKeyDelete) && !self.ask_key_status().is_saved() {
                        continue;
                    }
                    if *id == Id::AskKey {
                        out.push(Piece::Heading("API key".into()));
                    }
                    if *id == Id::AskHotkey {
                        out.push(Piece::Heading("Shortcut".into()));
                    }
                    if matches!(id, Id::CheckNow | Id::AskKey | Id::AskHotkey) {
                        out.push(Piece::Text(desc.clone()));
                    }
                    let text = match id {
                        Id::Test => "Show a test notification".to_string(),
                        Id::Reset => "Reset all settings".to_string(),
                        Id::Quit => "Quit Bloop".to_string(),
                        Id::InstallFile => "Install from a file".to_string(),
                        Id::AskKey => "Use key from clipboard".to_string(),
                        Id::AskKeyCheck => "Check key".to_string(),
                        Id::AskKeyDelete => "Remove key".to_string(),
                        _ => {
                            let _ = title;
                            label.clone()
                        }
                    };
                    out.push(Piece::Action { id: *id, label: text, style: *style });
                }
            }
        }
        out
    }

    /// The live island: the real island, drawn with the settings as they are right now. Hover it, click its buttons, open the player.
    /// It is drawn into its own small picture (with the wallpaper and the rounded corners made once), then placed in the window.
    fn draw_stage(&mut self, pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32) {
        let s = self.scale;
        self.stage = (x, y, w, h);
        let (pw, ph) = ((w * s).round().max(1.0) as u32, (h * s).round().max(1.0) as u32);
        // the usual case: only the island, put straight on the window (no big see-through picture to fill, draw on and blend over the window every time)
        let direct = self.max_anim <= 0.001 && !self.preview.is_hidden();
        if direct != self.stage_direct {
            self.stage_direct = direct;
            self.stage_valid = false;
        }
        if direct {
            if self.stage_force || !self.stage_valid {
                let _ = self.preview.render();
                self.stage_force = false;
                self.stage_valid = true;
            }
            let bob = self.island_bob();
            let island = self.preview.last_picture();
            let ox = ((pw as f32 - island.width() as f32) / 2.0).round();
            self.canvas_at = (x * s + ox, y * s + (bob * s).round());
            blit_over(pm, island, (x * s).round() as i32 + ox as i32, ((y + bob) * s).round() as i32);
            return;
        }
        if self.stage_pm.as_ref().map(|p| (p.width(), p.height())) != Some((pw, ph)) {
            // (re)build: a transparent picture for the island, to be put over the window's own background
            self.stage_bg = Pixmap::new(pw, ph);
            self.stage_mask = None;
            self.stage_pm = Pixmap::new(pw, ph);
            self.stage_valid = false;
        }
        if !self.stage_force && self.stage_valid {
            // nothing changed in the live island: the picture from last time is simply put in place again
            if let Some(st) = self.stage_pm.take() {
                let bob = self.island_bob();
                self.canvas_at = (self.canvas_at.0, y * s + (bob * s).round());
                blit_over(pm, &st, (x * s).round() as i32, ((y + bob) * s).round() as i32);
                self.stage_pm = Some(st);
                return;
            }
        }
        self.stage_force = false;
        self.stage_valid = true;
        let (Some(mut st), Some(bg)) = (self.stage_pm.take(), self.stage_bg.as_ref()) else { return };
        st.data_mut().copy_from_slice(bg.data());
        // a window under the island: it starts floating a little way down, then rises and grows to the full width at the very top (maximizes);
        // its title bar (app icon, title, minimize / maximize / close) and the first lines of its page grow with it
        if self.max_anim > 0.001 {
            let e = { let u = self.max_anim.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
            let (wx, wy, ww, wh, rad) = (w * 0.1 * (1.0 - e), 70.0 * (1.0 - e), w * (0.8 + 0.2 * e), 112.0 + 20.0 * e, 14.0 * (1.0 - e));
            let a = (self.max_anim * 4.0).min(1.0);
            let bar = [46, 44, 40];
            let body = [30, 29, 27];
            let ink = [120, 114, 100];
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
            // the three window buttons
            let cx = wx + ww - 22.0;
            rr(&mut st, s, cx - 82.0, wy + 17.2, 10.0, 1.6, 0.8, [190, 184, 168], a);
            rr(&mut st, s, cx - 46.0, wy + 13.0, 10.0, 10.0, 2.0, [190, 184, 168], a);
            rr(&mut st, s, cx - 44.8, wy + 14.2, 7.6, 7.6, 1.2, bar, a);
            let mut pb = tiny_skia::PathBuilder::new();
            pb.move_to((cx - 5.0) * s, (wy + 13.0) * s);
            pb.line_to((cx + 5.0) * s, (wy + 23.0) * s);
            pb.move_to((cx + 5.0) * s, (wy + 13.0) * s);
            pb.line_to((cx - 5.0) * s, (wy + 23.0) * s);
            if let Some(p) = pb.finish() {
                let mut paint = tiny_skia::Paint::default();
                paint.set_color_rgba8(190, 184, 168, (255.0 * a) as u8);
                paint.anti_alias = true;
                st.stroke_path(&p, &paint, &tiny_skia::Stroke { width: 1.6 * s, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, tiny_skia::Transform::identity(), None);
            }
            // the first lines of the page
            for (i, (lw, la)) in [(0.46f32, 0.55f32), (0.62, 0.42), (0.36, 0.3), (0.54, 0.2)].iter().enumerate() {
                let ly = wy + 56.0 + i as f32 * 18.0;
                if ly + 7.0 < wy + wh - 6.0 {
                    rr(&mut st, s, wx + 24.0, ly, ww * lw, 7.0, 3.5, ink, *la * a);
                }
            }
        }
        // (the stage's top edge is the top edge of the screen: the island's own picture starts there)
        let island = self.preview.render();
        let ox = ((pw as f32 - island.width() as f32) / 2.0).round();
        blit_over(&mut st, island, ox as i32, 0);
        let bob = self.island_bob();
        self.canvas_at = (x * s + ox, y * s + (bob * s).round());
        if self.preview.is_hidden() {
            let t = "Hidden while a full-screen app is open (move the mouse to the top edge to peek)";
            let tw = self.fonts.measure(Weight::Regular, t, 12.5 * s);
            self.fonts.draw(&mut st, Weight::Regular, t, (pw as f32) / 2.0 - tw / 2.0, ph as f32 / 2.0, 12.5 * s, [150, 150, 160], 1.0);
        }
        blit_over(pm, &st, (x * s).round() as i32, ((y + bob) * s).round() as i32);
        self.stage_pm = Some(st);
    }

    // ---------- mouse ----------

    fn hit_at(&self, x: f32, y: f32) -> Option<Id> {
        let (x, y) = (x / self.scale, y / self.scale);
        let (cx0, cy0, cw0, ch0) = self.card_rect;
        if self.open && x >= cx0 && x <= cx0 + cw0 && y >= cy0 && y <= cy0 + ch0 {
            let (a, b) = self.card_hot;
            return self.hot.get(a..b.min(self.hot.len())).and_then(|h| h.iter().find(|r| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h).map(|r| r.id));
        }
        self.hot.iter().find(|r| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h).map(|r| r.id)
    }

    pub fn hand(&self) -> bool {
        self.hover.is_some() || self.preview_hand
    }

    pub fn leave(&mut self) {
        self.mouse_l = None;
        if self.hover.is_some() {
            self.needs_full = true;
        }
        self.hover = None;
        self.preview.set_cursor(None);
        self.cursor_in = false;
    }

    /// Is the point over the live island's stage? Then the island's own coordinates.
    fn in_stage(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        // (the live island is only shown, never touched: it opens by itself to show what a setting does)
        if true {
            return None;
        }
        let (sx, sy, sw, sh) = self.stage;
        let k = self.scale;
        let (cx0, cy0, cw0, ch0) = self.card_rect;
        if self.open && x >= cx0 * k && x <= (cx0 + cw0) * k && y >= cy0 * k && y <= (cy0 + ch0) * k {
            return None;
        }
        if x >= sx * k && x <= (sx + sw) * k && y >= sy * k && y <= (sy + sh) * k {
            Some((x - self.canvas_at.0, y - self.canvas_at.1))
        } else {
            None
        }
    }

    pub fn cancel(&mut self) {
        self.down = None;
        self.drag = None;
    }

    pub fn mouse_move(&mut self, x: f32, y: f32) -> Option<Act> {
        self.wake_bloop();
        self.last_input = self.t_anim;
        self.mouse_l = Some((x / self.scale, y / self.scale));
        let before = self.hover;
        self.hover = self.hit_at(x, y);
        if before != self.hover || self.drag.is_some() {
            self.needs_full = true;
        }
        match self.in_stage(x, y) {
            Some((px, py)) => {
                self.stage_force = true;
                self.preview.set_cursor(Some((px, py)));
                self.preview.mouse_move(px);
                self.preview_hand = self.preview.wants_hand(px, py);
                self.cursor_in = true;
            }
            None => {
                if self.cursor_in {
                    self.preview.set_cursor(None);
                    self.cursor_in = false;
                    self.preview_hand = false;
                }
            }
        }
        if let Some(id) = self.drag {
            return self.set_slider(id, x, y);
        }
        None
    }

    pub fn mouse_down(&mut self, x: f32, y: f32) -> Option<Act> {
        self.wake_bloop();
        self.last_input = self.t_anim;
        self.needs_full = true;
        let id = self.hit_at(x, y);
        if self.quit_ask && !matches!(id, Some(Id::QuitYes) | Some(Id::QuitNo)) {
            self.quit_ask = false;
        }
        self.hover = id;
        self.down = id;
        if let Some(i) = id {
            if !matches!(i, Id::Nav(_) | Id::Quit | Id::Logo | Id::Save | Id::Discard | Id::Close | Id::Planet | Id::Poke | Id::QuitTop | Id::QuitYes | Id::QuitNo | Id::Group(_)) {
                if let Some(r) = self.hot.iter().find(|r| r.id == i) {
                    let rect = (r.x, r.y, r.w, r.h);
                    self.ripples.push(Ripple { x: x / self.scale, y: y / self.scale, t0: self.t_anim, rect });
                }
            }
        }
        if id.is_none() {
            if let Some((px, py)) = self.in_stage(x, y) {
                self.preview.mouse_down(px, py);
                self.preview_down = true;
            }
        }
        match id {
            Some(Id::Nav(n)) => {
                if self.open && self.page == n {
                    self.close_card();
                } else {
                    self.set_page(n);
                }
                self.down = None;
                None
            }
            Some(Id::Poke) => {
                self.bounce_t = self.t_anim;
                self.preview.play_sound(crate::ui::Sound::Bubble);
                self.needs_full = true;
                self.down = None;
                None
            }
            Some(Id::Close) | Some(Id::Planet) => {
                self.close_card();
                self.down = None;
                None
            }
            Some(Id::Group(n)) => {
                if self.group != n {
                    // the card stays where it is: the round buttons on it pop away one by one and the new ones grow in
                    self.group = n;
                    self.swap_t = self.t_anim;
                    self.bounce_t = self.t_anim;
                    self.needs_full = true;
                    self.scroll = 0.0;
                    self.scroll_to = 0.0;
                }
                self.down = None;
                None
            }
            Some(id @ (Id::CardSecs | Id::Scale | Id::Speed | Id::Volume)) => {
                // pressing a slider does not move it: it only starts a drag, and the value follows how far the mouse then moves
                self.drag = Some(id);
                self.drag_x0 = x;
                self.drag_y0 = y;
                self.drag_v0 = self.slider_value(id);
                None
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
        }
        if released.is_none() || released != pressed {
            return None;
        }
        // pressing anything else ends the wait for a shortcut
        if released != Some(Id::AskHotkey) {
            self.capturing_hotkey = false;
        }
        let mut s = self.s.clone();
        match released? {
            Id::Autostart => {
                self.autostart = !self.autostart;
                return Some(Act::Changed(self.s.clone()));
            }
            Id::AskEnabled => s.ask_enabled = !s.ask_enabled,
            Id::AskProvider(n) => {
                s.ask_provider = if n == 0 { AskProvider::Gemini } else { AskProvider::Claude };
                if s.ask_provider == self.s.ask_provider {
                    return None;
                }
                // the model name belongs to one provider
                s.ask_model.clear();
            }
            Id::AskScope(n) => {
                s.ask_scope = if n == 0 { AskScope::Window } else { AskScope::Screen };
                if s.ask_scope == self.s.ask_scope {
                    return None;
                }
            }
            Id::AskSpeed(n) => {
                // "Fast" is the empty setting (the provider's quick model); "Careful" names the provider's bigger one
                s.ask_model = if n == 0 { String::new() } else { s.ask_provider.careful_model().to_string() };
                if s.ask_model == self.s.ask_model {
                    return None;
                }
            }
            Id::AskKey => return Some(Act::AskKey(self.s.ask_provider)),
            Id::AskHotkey => {
                self.capturing_hotkey = !self.capturing_hotkey;
                self.hotkey_hint = "";
                self.needs_full = true;
                return None;
            }
            Id::AskKeyCheck => return Some(Act::AskKeyCheck(self.s.ask_provider)),
            Id::AskKeyDelete => return Some(Act::AskKeyDelete(self.s.ask_provider)),
            Id::Pill => s.show_music_pill = !s.show_music_pill,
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
            Id::DndQuiet => s.dnd_quiet = !s.dnd_quiet,
            Id::Theme(n) => {
                if s.theme == n {
                    return None;
                }
                s.theme = n.min(THEMES.len() as u8 - 1);
            }
            Id::LyrAnim(n) => {
                if s.lyrics_anim == n {
                    return None;
                }
                s.lyrics_anim = n.min(1);
            }
            Id::MaxOpt(n) => {
                s.maximized = [MaxMode::Notch, MaxMode::Hide, MaxMode::Normal][n as usize % 3];
                if s.maximized == self.s.maximized {
                    return None;
                }
            }
            Id::Logo => {
                // a burst of bubbles, and the island answers with a notification
                self.burst = 0.0;
                self.demo_notification();
                return None;
            }
            Id::DemoNotif => {
                self.demo_notification();
                return None;
            }
            Id::DemoStatus => {
                self.demo_status();
                return None;
            }
            Id::DemoMax => {
                self.demo_max = !self.demo_max;
                self.sync_preview();
                return None;
            }
            Id::DemoFs => {
                self.demo_fs = !self.demo_fs;
                self.sync_preview();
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
            Id::Quit | Id::QuitYes => return Some(Act::Quit),
            Id::QuitTop => {
                self.quit_ask = true;
                self.needs_full = true;
                return None;
            }
            Id::QuitNo => {
                self.quit_ask = false;
                self.needs_full = true;
                return None;
            }
            Id::InstallFile => return Some(Act::InstallFile),
            _ => return None,
        }
        self.s = s.clone();
        self.sync_preview();
        if let Some(id) = released {
            // a soft "bloop" for a switch: a plip when it goes on, a tok when it goes off
            self.bounce_t = self.t_anim;
            if let Some((_, _, _, on)) = self.moon_items().into_iter().find(|m| m.0 == id) {
                self.preview.play_sound(if on { crate::ui::Sound::Bubble } else { crate::ui::Sound::Pause });
            }
            self.demo_for(id);
        }
        Some(Act::Changed(s))
    }

    /// The range of a slider and its value now.
    fn slider_range(id: Id) -> (f32, f32) {
        match id {
            Id::CardSecs => (2.0, 20.0),
            Id::Scale => (80.0, 140.0),
            Id::Volume => (0.0, 100.0),
            _ => (50.0, 200.0),
        }
    }

    fn slider_value(&self, id: Id) -> f32 {
        (match id {
            Id::CardSecs => self.s.card_secs,
            Id::Scale => self.s.scale_pct,
            Id::Volume => self.s.volume,
            _ => self.s.speed_pct,
        }) as f32
    }

    fn set_slider(&mut self, id: Id, x: f32, _y: f32) -> Option<Act> {
        let r = self.hot.iter().find(|r| r.id == id)?;
        // moving the mouse up the height of the water covers the whole range, starting from where the value was when the mouse went down
        let _ = (r, x);
        let (lo, hi) = Self::slider_range(id);
        let v = (self.drag_v0 + (self.drag_y0 - _y) / self.scale / 110.0 * (hi - lo)).clamp(lo, hi).round() as u32;
        let slot = match id {
            Id::CardSecs => &mut self.s.card_secs,
            Id::Scale => &mut self.s.scale_pct,
            Id::Volume => &mut self.s.volume,
            _ => &mut self.s.speed_pct,
        };
        if *slot == v {
            return None;
        }
        let moved = (*slot as f32 - v as f32).abs() / (hi - lo);
        *slot = v;
        self.slosh = (self.slosh + 2.0 * moved + 0.1).min(1.0);
        self.sync_preview();
        Some(Act::Changed(self.s.clone()))
    }

    /// The middle of a control, in window pixels (for tests and tools).
    pub fn center_of(&mut self, id: Id) -> Option<(f32, f32)> {
        self.render();
        if !self.hot.iter().any(|r| r.id == id) && self.reveal(id) {
            self.render();
            self.render();
        }
        let r = self.hot.iter().find(|r| r.id == id)?;
        Some(((r.x + r.w / 2.0) * self.scale, (r.y + r.h / 2.0) * self.scale))
    }

    #[doc(hidden)]
    pub fn dbg_open(&self) -> String {
        format!("open={} zoom_t={} open_k={} page={} group={} shown={}", self.open, self.zoom_t, self.open_k, self.page, self.group, self.group_shown)
    }

    /// Is the card on show (not shrunk away for the island's demonstration)?
    pub fn card_visible(&self) -> bool {
        self.card_hide < 0.02
    }

    /// The middle of a control that is on show now, in window pixels (nothing is brought up for it).
    pub fn center_of_hot(&mut self, id: Id) -> Option<(f32, f32)> {
        self.render();
        let r = self.hot.iter().find(|r| r.id == id)?;
        Some(((r.x + r.w / 2.0) * self.scale, (r.y + r.h / 2.0) * self.scale))
    }

    /// Press the control `id` as if it was clicked (used by the preview tool and tests).
    pub fn press(&mut self, id: Id) -> Option<Act> {
        self.render();
        if !self.hot.iter().any(|r| r.id == id) && self.reveal(id) {
            self.render();
            self.render();
        }
        let r = self.hot.iter().find(|r| r.id == id)?;
        let (x, y) = ((r.x + r.w / 2.0) * self.scale, (r.y + r.h / 2.0) * self.scale);
        let _ = self.mouse_move(x, y);
        let down = self.mouse_down(x, y);
        let up = self.mouse_up(x, y);
        up.or(down)
    }

    pub fn wheel(&mut self, notches: f32) {
        self.needs_full = true;
        if self.cursor_in {
            self.preview.wheel(notches);
            return;
        }
        self.scroll_to = (self.scroll_to - notches * 70.0).clamp(0.0, self.max_scroll);
    }
}
