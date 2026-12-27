//! The island itself: its state, its springs and how it is drawn. Nothing in here knows about Windows,
//! so the whole look can be rendered (and tested) anywhere.

use crate::anim::{clamp01, lerp, smooth, Curve, Tween, EASE, H_EXPAND, SPRING, SUCK, W_EXPAND};
use crate::gfx::{self, Fonts, Weight};
use crate::lyrics::{self, Found, Line};
use crate::settings::{MaxMode, Settings, LOOKS};
use std::collections::{HashMap, VecDeque};
use crate::clock::Instant;
use tiny_skia::{Color, FillRule, Mask, Pixmap, PixmapPaint, Transform};

/// Logical size of the (transparent) window, and the gap between the screen edge and the island.
pub const W: f32 = 470.0;
pub const H: f32 = 262.0;
pub const TOP: f32 = 10.0;

/// the slim notch under a maximized window (a real notch is wide and low)
const NOTCH_W: f32 = 196.0;

#[derive(Clone, Default, Debug)]
pub struct MediaInfo {
    pub active: bool,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    /// position in seconds at the moment `Ui::set_media` is called
    pub pos: f64,
    pub dur: f64,
}

/// An image with straight (non-premultiplied) RGBA pixels.
pub struct ArtData {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// A notification as it arrives from Windows.
pub struct NotifData {
    pub app: String,
    pub aumid: String,
    pub title: String,
    pub body: String,
    pub icon: Option<ArtData>,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// full-bleed picture: a rounded square
    Square,
    /// picture with see-through corners: a circle
    Round,
    /// a shape on nothing (white glyph): small, on a dark disc
    Glyph,
}

struct Icon {
    pm: Pixmap,
    shape: Shape,
}

/// The sounds the island can make (the window plays them).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    Open,
    Close,
    Notify,
    /// a notification that became the small bubble (music is playing)
    Bubble,
    /// a status pill: which one (see `status_sound_code`)
    Status(u8),
    /// the play / pause / skip buttons
    Pause,
    Play,
    Skip,
}

/// Which sound a status pill makes: 0..16 = wifi, bluetooth, hotspot, cellular, airplane, dnd, nightlight, energy (off, on each);
/// 16 = charging, 17 = unplugged, 18 = low battery.
/// After this many seconds of nothing happening (the mouse still, no message) the face nods off.
const FACE_SLEEP_AFTER: f32 = 20.0;
/// ... and after this long asleep the little z's stop floating (so the island can doze with almost no work).
const FACE_NAP_FOR: f32 = 90.0;
const FACE_BLINK_EVERY: f32 = 4.3;
const FACE_GLANCE_EVERY: f32 = 2.9;

/// What `Pixmap::apply_mask` does, but only inside the box `bbox` (left, top, right, bottom in pixels) where the mask can be anything but zero:
/// everything outside the box is made transparent without looking at the mask, and inside it each pixel is multiplied by the mask.
fn apply_mask_in(pm: &mut Pixmap, mask: &Mask, bbox: (i32, i32, i32, i32)) {
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    let x0 = bbox.0.clamp(0, w as i32) as usize;
    let y0 = bbox.1.clamp(0, h as i32) as usize;
    let x1 = (bbox.2.clamp(0, w as i32) as usize).max(x0);
    let y1 = (bbox.3.clamp(0, h as i32) as usize).max(y0);
    let m = mask.data();
    let data = pm.data_mut();
    for y in 0..h {
        let row = &mut data[y * w * 4..(y + 1) * w * 4];
        if y < y0 || y >= y1 {
            row.fill(0);
            continue;
        }
        row[..x0 * 4].fill(0);
        row[x1 * 4..].fill(0);
        let mrow = &m[y * w..(y + 1) * w];
        for (px, &c) in row[x0 * 4..x1 * 4].chunks_exact_mut(4).zip(mrow[x0..x1].iter()) {
            match c {
                255 => {}
                0 => px.fill(0),
                c => {
                    let c = c as u32;
                    for v in px.iter_mut() {
                        *v = ((*v as u32 * c + 127) / 255) as u8;
                    }
                }
            }
        }
    }
}

pub fn status_sound_code(st: &StatusData) -> u8 {
    match st {
        StatusData::Sys { key, on } => {
            let i = ["wifi", "bluetooth", "hotspot", "cellular", "airplane", "dnd", "nightlight", "energy"].iter().position(|k| *k == key).unwrap_or(0) as u8;
            i * 2 + *on as u8
        }
        StatusData::Device { connected, .. } => {
            if *connected {
                3
            } else {
                2
            }
        }
        StatusData::Copied { .. } => 15,
        StatusData::Song { .. } => 0,
        StatusData::Timer { done: true, .. } => 16,
        StatusData::Timer { .. } => 0,
        StatusData::Privacy { .. } => 11,
        StatusData::Download { done: true, .. } => 16,
        StatusData::Download { .. } => 15,
        StatusData::Battery { low: true, .. } => 18,
        StatusData::Battery { charging: true, .. } => 16,
        StatusData::Battery { .. } => 17,
        StatusData::Volume { .. } | StatusData::Sleep => 0, // (no sound: Volume would play at every step; the music stops by itself)
    }
}

/// A system change shown as the slim status pill.
#[derive(Clone, Debug, PartialEq)]
pub enum StatusData {
    /// a quick setting (see sysicons::info for the keys) switched on / off
    Sys { key: String, on: bool },
    /// battery: "Charging" / "Unplugged" / "Low Battery"
    Battery { label: String, level: i32, charging: bool, low: bool },
    /// a Bluetooth device connected / disconnected
    /// `battery`: its charge in percent, when Windows knows it
    Device { name: String, kind: crate::deviceicons::Kind, connected: bool, battery: Option<i32> },
    /// something was copied: "Text", "Image" or "Files" (never the content)
    Copied { kind: String },
    /// a new song began while the player was closed: its cover, title and artist, for a moment
    Song { title: String, artist: String },
    /// the countdown timer from the tray menu: it began (`done` false, `text` = how long) or it has run out
    Timer { text: String, done: bool },
    /// a program started using the microphone ("microphone") or the camera ("camera")
    Privacy { kind: String, app: String },
    /// a file is being downloaded (`done`: it is finished); the total size is not known, so there is no percentage
    Download { name: String, bytes: u64, done: bool },
    /// the main volume changed (0..100), or it was muted
    Volume { level: i32, muted: bool },
    /// the sleep timer ran out and the music was stopped
    Sleep,
}

#[derive(Clone)]
struct Notif {
    app: String,
    aumid: String,
    title: String,
    body: String,
    icon: Option<std::rc::Rc<Icon>>,
    count: u32,
    status: Option<StatusData>,
    /// a program whose cards stay twice as long
    long: bool,
    /// a one-time code in the message: a click copies it
    code: Option<String>,
}

/// One line of the notification list in the home view.
/// A card that has just gone: it fades out while the island shrinks back (like the Electron version), instead of vanishing at once.
struct Ghost {
    n: Notif,
    lines: Vec<String>,
    since: f32,
}

struct LogEntry {
    n: Notif,
    at: Instant,
    /// kept at the top of the list: "Clear" leaves it, and a click opens the app without taking it off
    pinned: bool,
}

/// How many messages can be pinned.
const PIN_MAX: usize = 3;

/// What the window must look up (title / artist / length of the song).
pub struct LyricRequest {
    pub key: String,
    pub title: String,
    pub artist: String,
    pub dur: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum LyrStatus {
    None,
    Loading,
    Missing,
    Ready,
}

/// One lyric line, already wrapped to the width of the lyrics view.
struct LyrBlock {
    t: f32,
    rows: Vec<String>,
    top: f32,
    h: f32,
}

struct Card {
    n: Notif,
    left: f32,
    /// seconds on screen in total: a card never stays longer than 25 s, whatever the mouse does
    age: f32,
    /// it grew out of the small bubble (the mouse went over it): it shrinks back into the bubble when the mouse leaves
    from_bubble: bool,
    /// seconds the mouse has been away from it
    away: f32,
}

struct Bubble {
    n: Notif,
    left: f32,
    hover: f32,
}

/// A file or folder on the shelf.
#[derive(Clone, PartialEq, Debug)]
pub struct ShelfItem {
    pub path: String,
    pub name: String,
    /// its extension in lower case ("" for none and for folders)
    pub ext: String,
    pub dir: bool,
    /// when it was put on the shelf (the island's clock): it comes in then
    pub born: f32,
}

/// How many the shelf holds, and where its places are (from the island's top left).
const SHELF_MAX: usize = 8;
const SHELF_X: f32 = 18.0;
const SHELF_Y: f32 = 54.0;
const SHELF_DX: f32 = 88.0;
const SHELF_DY: f32 = 84.0;
const SHELF_CW: f32 = 80.0;
const SHELF_CH: f32 = 76.0;
/// the two dots that tell the pages apart: how far from the middle, how far above the bottom edge
const PAGE_DOT_DX: f32 = 7.0;
const PAGE_DOT_UP: f32 = 12.0;
/// the round arrows beside the dots: their radius, and the room the pager takes at the bottom of a page
const PAGE_ARROW_R: f32 = 10.0;
const PAGER_ROOM: f32 = 10.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Hit {
    None,
    Pill,
    Prev,
    PlayPause,
    Next,
    /// fraction 0..1 along the progress bar
    Seek(f32),
    /// the notification card; carries the app to open ("" when unknown)
    Card(String),
    Bubble,
    /// the lyrics button / the way back from the lyrics view
    LyricsToggle,
    /// a lyric line was clicked: jump there (seconds)
    LyricLine(f32),
    /// the small pill, or the cover / title in the player: bring the music app forward
    OpenSource,
    /// the volume slider of the player: fraction 0..1 along it
    Volume(f32),
    /// a line of the notification list (home view)
    HomeRow(usize),
    /// "Clear" in the home view
    HomeClear,
    /// the pin of a row of the home list
    HomePin(usize),
    /// the moon in the open player: the sleep timer (off, 15, 30, 60 minutes)
    SleepToggle,
    /// the speaker icon beside the volume slider: mute / unmute
    Mute,
    /// the pager at the bottom of the open island: a dot (that page), and the round arrows (one page back / on)
    Page(usize),
    PagePrev,
    PageNext,
    /// the shelf: a file (click to open it, drag to take it out), its small x and "Clear"
    ShelfItem(usize),
    ShelfRemove(usize),
    ShelfClear,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Idle,
    Play,
    Open,
    Card,
}

/// What the timer has to do next.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Need {
    /// nothing moves: stop the timer, draw nothing
    Rest,
    /// the face is asleep and its little z's float: 10 frames a second
    Nap,
    /// the face has been asleep for long: a look at the mouse about twice a second, to wake it when it moves
    Doze,
    /// only the resting pill's face is alive: 10 frames a second are enough to catch its next blink
    Idle,
    /// the equalizer / progress bar / a notification countdown: ~30 frames a second
    Slow,
    /// a transition: ~60 frames a second
    Fast,
}

/// What the rest of the screen is doing.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Env {
    /// a full-screen app (video, game, presentation)
    pub fullscreen: bool,
    /// the window in front is maximized (it would sit right under the island)
    pub maximized: bool,
    /// the cursor is at the very top edge: show the island again for a moment
    pub peek: bool,
    /// the window in front belongs to the music app that is playing (Spotify ...): its own window already shows the song
    pub player_front: bool,
    /// a game (or another full-screen app) is in front and Bloop is asked to be calm: no animations, nothing running
    pub game: bool,
}

pub struct Ui {
    scale: f32,
    /// the island, drawn on its own layer
    pm: Pixmap,
    /// what the window shows (the layer, possibly tucked away)
    out: Pixmap,
    fonts: Fonts,
    art: Option<Icon>,
    /// the cover shrunk to a few pixels (the look "Cover" blurs it over the island), and when it arrived
    art_small: Option<Pixmap>,
    art_since: f32,
    /// whether the player hung from the top edge when it was opened (it keeps that while it is open)
    open_attached: Option<bool>,
    /// colour of the equalizer, taken from the cover
    accent: [u8; 3],
    /// the three colours of the island's body now (they move to the look's colours a little at a time)
    pal_c: [[f32; 3]; 3],
    /// the moving gradient of the body, a small picture stretched over the island
    wall: Pixmap,
    /// the lighter shades drawn on the body (the hover patch of a button, the track of a slider ...): the body made lighter by 11, 17, 15 and 23 %,
    /// which on a black island are the greys they always were
    surf: [[u8; 3]; 4],
    media: MediaInfo,
    media_at: Instant,
    w: Tween,
    h: Tween,
    y: Tween,
    rt: Tween,
    rb: Tween,
    /// 0..1: how far the island is tucked away (movement) and how invisible it is (opacity)
    tuck: Tween,
    tuck_a: Tween,
    shift: Tween,
    bubble_k: Tween,
    /// extra space above the content while the island hangs from the top edge (it has no gap above it then)
    pad: Tween,
    /// 0..1: is there music to show in the small pill (0 = just the empty island)
    content: Tween,
    // ----- lyrics -----
    lyrics_on: bool,
    lyr_status: LyrStatus,
    lyr_key: String,
    lyr_synced: bool,
    lyr_lines: Vec<Line>,
    /// how long a letter takes to sing in this song (seconds), found from its lines
    lyr_blocks: Vec<LyrBlock>,
    lyr_total: f32,
    lyr_layout_w: f32,
    lyr_idx: i32,
    lyr_prev: i32,
    lyr_since: f32,
    lyr_scroll: Tween,
    /// 0..1: the open player shows lyrics instead of the controls
    lyr_k: Tween,
    /// 1 while the player is open, 0 otherwise: the open player's content only shows while the island is really "open" (a tall card
    /// that shrinks back must not show it)
    open_k: Tween,
    vol_k: Tween,
    /// the volume as it is drawn (it glides to the real one, so muting is seen), whether the sound is on at all, and the speaker's bump
    vol_show: Tween,
    muted_k: Tween,
    mute_pop: Tween,
    /// the line shown inside the small pill, and how wide the pill is for it
    line_text: String,
    line_w: f32,
    /// the notch's width for the same line (smaller text, so narrower)
    notch_line_w: f32,
    line_since: f32,
    lyr_req: Option<LyricRequest>,
    /// notifications shown lately (so the very same one is not shown again for a minute)
    recent: Vec<(String, Instant)>,
    cfg: Settings,
    /// animation speed (1.0 = normal); real time for things that must not speed up (the equalizer)
    speed: f32,
    t_real: f32,
    /// seconds since the player opened (the things in it come in one after the other); large while it is closed or long open
    open_clock: f32,
    /// when the song changed, the old title and artist, and when play / pause last flipped (for the little moves that show it)
    song_t: f32,
    prev_text: (String, String),
    play_t: f32,
    was_open: bool,
    /// the lyrics are being scrolled by hand (mouse wheel) until this time
    lyr_manual_until: f32,
    /// how much this song's words are moved (seconds, + = earlier), by the song's name, as set with the small buttons of the lyrics view
    lyr_song_off: HashMap<String, f32>,
    /// the programs that have sent a notification (for the list of rules in Settings), and whether it changed since it was last kept
    seen_apps: Vec<String>,
    seen_dirty: bool,
    /// the file shelf: what is on it, whether it changed (to keep it), whether files are being dragged over the island,
    /// whether the open island shows it, and how long it stays after a drop
    shelf: Vec<ShelfItem>,
    shelf_dirty: bool,
    shelf_dragging: bool,
    shelf_view: bool,
    shelf_hold: f32,
    /// the shelf page came into view at this time (its things come in one after the other), until when it is moving, and was it shown
    shelf_since: f32,
    shelf_anim_end: f32,
    shelf_prev: bool,
    /// the sleep timer: when it began and how long it is; and that it has just run out
    sleep: Option<(Instant, f32)>,
    sleep_fired: bool,
    /// the timer is "until this song ends" (the number is the song's `song_t` when it began: a new song means the end has come)
    sleep_song: Option<f32>,
    /// the countdown timer (from the tray menu): when it began, and how many seconds it is
    timer: Option<(Instant, f32)>,
    /// small pictures of the image files on the shelf (by path), and the ones that still have to be made
    shelf_thumbs: HashMap<String, Pixmap>,
    thumb_wanted: Vec<String>,
    /// 0: the main page (player / home view), 1: the shelf: the pages slide
    page_k: Tween,
    /// the bar heights of the sound that plays (from the sound card), and when they last came
    eq_live: Option<[f32; 7]>,
    eq_live_at: f32,
    lyr_nudge_at: f32,
    lyr_offsets_dirty: bool,
    // ----- touch feedback (all of it as in the Electron version) -----
    /// 0..1: the whole island is pressed in a little
    press_pill: Tween,
    /// prev, play/pause, next, lyrics button, way back: hover highlight / pressed-in
    btn_hover: [Tween; 6],
    btn_press: [Tween; 6],
    /// 0..1: the progress bar is thick (hovered or dragged)
    track_k: Tween,
    down: Option<Hit>,
    drag_frac: Option<f32>,
    env: Env,
    cursor: Option<(f32, f32)>,
    open: bool,
    hover_acc: f32,
    leave_acc: f32,
    card: Option<Card>,
    queue: VecDeque<Notif>,
    /// the notification list of the home view (newest first)
    log: Vec<LogEntry>,
    /// the list is being cleared: when it started and how many rows are going; and when the empty view appeared (it fades in)
    clear_anim: Option<(f32, usize)>,
    empty_since: f32,
    dnd: bool,
    /// the notification being pushed is a test: it is shown whatever Do Not Disturb says
    test_note: bool,
    sys_last: Vec<(String, bool, Instant)>,
    status_since: f32,
    /// the resting pill's face: how happy it is (pointed at), and when something last happened (it falls asleep after a while)
    face_happy: f32,
    face_poke: f32,
    face_wake: f32,
    face_had_card: bool,
    /// where the mouse is on the screen, relative to the island (logical px), and where the eyes look now (-1..1 each way)
    look_target: Option<(f32, f32)>,
    look_prev: (f32, f32),
    face_look: (f32, f32),
    face_vel: (f32, f32),
    /// how near the mouse is (0..1, smoothed), when the mouse last moved, and when it last jumped far (a startle)
    face_near: f32,
    look_moved_at: f32,
    face_startle: f32,
    /// when the face woke up last (it gets a start: wide eyes and a small !)
    face_woke: f32,
    face_turn_since: f32,
    /// who uses the microphone / camera now, which dots to draw (kept while the dot fades out), and the dot's entrance
    privacy: (Option<String>, Option<String>),
    privacy_shown: (bool, bool),
    /// is the small dot capsule out (it comes out after the pill that announces a use has finished), and when that pill was last up
    privacy_on: bool,
    privacy_ann_t: f32,
    privacy_k: Tween,
    /// the date and time shown in the home view (set by the window)
    clock: String,
    /// the home view was closed by a click: stays closed until the mouse has left
    open_block: bool,
    /// a click opened the island ("click to open" mode) and the mouse has not left it yet
    click_open: bool,
    /// a call began while music played (and "pause on call" is on): the window pauses the music, once
    call_pause: bool,
    /// a click on the card unfolded its long message
    card_expanded: bool,
    /// the volume of the music app, 0..1 (read from Windows), and a drag in progress
    vol: f32,
    vol_drag: Option<f32>,
    vol_req: Option<f32>,
    /// the hour of the day (local, 0..23), for quiet hours
    hour: u32,
    seek_req: Option<f64>,
    vol_before_mute: f32,
    sounds: Vec<Sound>,
    open_prev: bool,
    ghost: Option<Ghost>,
    card_lines: Vec<String>,
    gap: f32,
    bubble: Option<Bubble>,
    /// a bubble whose time is up: it keeps showing while it slides back into the pill
    bubble_exit: Option<Bubble>,
    t: f32,
}

const WHITE: [u8; 3] = [255, 255, 255];

fn premultiplied(a: ArtData) -> Option<Pixmap> {
    let mut pm = Pixmap::new(a.w, a.h)?;
    for (d, s) in pm.data_mut().chunks_exact_mut(4).zip(a.rgba.chunks_exact(4)) {
        let al = s[3] as u32;
        d[0] = (s[0] as u32 * al / 255) as u8;
        d[1] = (s[1] as u32 * al / 255) as u8;
        d[2] = (s[2] as u32 * al / 255) as u8;
        d[3] = s[3];
    }
    Some(pm)
}

/// The cover's colour: 16x16 samples taken like a browser's canvas does (bilinear at each cell centre), weighted towards the colourful
/// samples and brightened. Same maths as the Electron version.
fn accent_of(a: &ArtData) -> [u8; 3] {
    let n = 16u32;
    let px = |x: i32, y: i32| -> [f32; 3] {
        let (x, y) = (x.clamp(0, a.w as i32 - 1) as u32, y.clamp(0, a.h as i32 - 1) as u32);
        let i = ((y * a.w + x) * 4) as usize;
        [a.rgba[i] as f32, a.rgba[i + 1] as f32, a.rgba[i + 2] as f32]
    };
    let (mut r, mut g, mut b, mut w) = (0f32, 0f32, 0f32, 0f32);
    for cy in 0..n {
        for cx in 0..n {
            let fx = (cx as f32 + 0.5) * a.w as f32 / n as f32 - 0.5;
            let fy = (cy as f32 + 0.5) * a.h as f32 / n as f32 - 0.5;
            let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
            let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
            let mut c = [0f32; 3];
            for (k, ch) in c.iter_mut().enumerate() {
                let top = px(x0, y0)[k] * (1.0 - tx) + px(x0 + 1, y0)[k] * tx;
                let bot = px(x0, y0 + 1)[k] * (1.0 - tx) + px(x0 + 1, y0 + 1)[k] * tx;
                *ch = top * (1.0 - ty) + bot * ty;
            }
            let wt = c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]) + 8.0;
            r += c[0] * wt;
            g += c[1] * wt;
            b += c[2] * wt;
            w += wt;
        }
    }
    if w == 0.0 {
        return [255, 255, 255];
    }
    let (r, g, b) = (r / w, g / w, b / w);
    let k = 215.0 / r.max(g).max(b).max(1.0);
    [(r * k).min(255.0) as u8, (g * k).min(255.0) as u8, (b * k).min(255.0) as u8]
}

/// hue and saturation (%) of an rgb colour (HSL)
fn hue_sat(c: [u8; 3]) -> (f32, f32) {
    let (r, g, b) = (c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let (d, l) = (mx - mn, (mx + mn) / 2.0);
    let mut h = 0.0;
    if d > 0.0 {
        h = if mx == r { ((g - b) / d) % 6.0 } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
    }
    let sat = if d > 0.0 { d / (1.0 - (2.0 * l - 1.0).abs()) } else { 0.0 };
    (h, sat * 100.0)
}

fn make_icon(a: ArtData) -> Option<Icon> {
    // classify like the Electron version: look at a 32x32 version of the picture
    const N: u32 = 32;
    let mut alpha = vec![0f32; (N * N) as usize];
    for cy in 0..N {
        for cx in 0..N {
            let (x0, x1) = (cx * a.w / N, ((cx + 1) * a.w / N).max(cx * a.w / N + 1));
            let (y0, y1) = (cy * a.h / N, ((cy + 1) * a.h / N).max(cy * a.h / N + 1));
            let (mut sum, mut c) = (0f32, 0f32);
            for y in y0..y1.min(a.h) {
                for x in x0..x1.min(a.w) {
                    sum += a.rgba[((y * a.w + x) * 4 + 3) as usize] as f32;
                    c += 1.0;
                }
            }
            alpha[(cy * N + cx) as usize] = if c > 0.0 { sum / c } else { 0.0 };
        }
    }
    let ratio = alpha.iter().filter(|&&v| v > 40.0).count() as f32 / (N * N) as f32;
    let corner = |cx: u32, cy: u32| -> f32 {
        let mut t = 0.0;
        for j in 0..3 {
            for k in 0..3 {
                t += alpha[((cy + j) * N + cx + k) as usize];
            }
        }
        t / 9.0
    };
    let clear = [corner(0, 0), corner(N - 3, 0), corner(0, N - 3), corner(N - 3, N - 3)].iter().filter(|&&v| v < 60.0).count();
    let shape = if ratio >= 0.88 {
        Shape::Square
    } else if ratio > 0.6 && clear >= 3 {
        Shape::Round
    } else {
        Shape::Glyph
    };
    Some(Icon { pm: premultiplied(a)?, shape })
}

impl Ui {
    pub fn new(scale: f32) -> Ui {
        let pw = (W * scale).ceil() as u32;
        let ph = (H * scale).ceil() as u32;
        let mut ui = Ui {
            scale,
            pm: Pixmap::new(pw, ph).expect("pixmap"),
            out: Pixmap::new(pw, ph).expect("pixmap"),
            fonts: Fonts::new(),
            art: None,
            art_small: None,
            art_since: 0.0,
            open_attached: None,
            accent: [255, 255, 255],
            pal_c: [[0.0; 3]; 3],
            wall: Pixmap::new(crate::wallpaper::TEX_W, crate::wallpaper::TEX_H).expect("pixmap"),
            surf: [[28, 28, 28], [44, 44, 44], [38, 38, 38], [58, 58, 58]],
            media: MediaInfo::default(),
            media_at: Instant::now(),
            w: Tween::new(120.0),
            h: Tween::new(36.0),
            y: Tween::new(TOP),
            rt: Tween::new(18.0),
            rb: Tween::new(18.0),
            tuck: Tween::new(0.0),
            tuck_a: Tween::new(0.0),
            shift: Tween::new(0.0),
            bubble_k: Tween::new(0.0),
            pad: Tween::new(0.0),
            content: Tween::new(0.0),
            lyrics_on: false,
            lyr_status: LyrStatus::None,
            lyr_key: String::new(),
            lyr_synced: false,
            lyr_lines: Vec::new(),
            lyr_blocks: Vec::new(),
            lyr_total: 0.0,
            lyr_layout_w: 0.0,
            lyr_idx: -2,
            lyr_prev: -2,
            lyr_since: 0.0,
            lyr_scroll: Tween::new(0.0),
            lyr_k: Tween::new(0.0),
            open_k: Tween::new(0.0),
            vol_k: Tween::new(0.0),
            vol_show: Tween::new(0.5),
            muted_k: Tween::new(1.0),
            mute_pop: Tween::new(0.0),
            line_text: String::new(),
            line_w: 240.0,
            notch_line_w: NOTCH_W,
            line_since: 0.0,
            lyr_req: None,
            recent: Vec::new(),
            cfg: Settings::default(),
            speed: 1.0,
            t_real: 0.0,
            open_clock: 99.0,
            song_t: -99.0,
            prev_text: (String::new(), String::new()),
            play_t: -99.0,
            was_open: false,
            lyr_manual_until: 0.0,
            lyr_song_off: HashMap::new(),
            seen_apps: Vec::new(),
            seen_dirty: false,
            shelf: Vec::new(),
            shelf_dirty: false,
            shelf_dragging: false,
            shelf_view: false,
            shelf_hold: 0.0,
            shelf_since: -10.0,
            shelf_anim_end: 0.0,
            shelf_prev: false,
            sleep: None,
            sleep_fired: false,
            sleep_song: None,
            timer: None,
            shelf_thumbs: HashMap::new(),
            thumb_wanted: Vec::new(),
            page_k: Tween::new(0.0),
            eq_live: None,
            eq_live_at: -100.0,
            lyr_nudge_at: -100.0,
            lyr_offsets_dirty: false,
            press_pill: Tween::new(0.0),
            btn_hover: [Tween::new(0.0); 6],
            btn_press: [Tween::new(0.0); 6],
            track_k: Tween::new(0.0),
            down: None,
            drag_frac: None,
            env: Env::default(),
            cursor: None,
            open: false,
            hover_acc: 0.0,
            leave_acc: 0.0,
            card: None,
            queue: VecDeque::new(),
            log: Vec::new(),
            clear_anim: None,
            empty_since: -100.0,
            dnd: false,
            test_note: false,
            sys_last: Vec::new(),
            status_since: 0.0,
            face_happy: 0.0,
            face_poke: 0.0,
            face_wake: -100.0,
            face_had_card: false,
            look_target: None,
            look_prev: (0.0, 0.0),
            face_look: (0.0, 0.0),
            face_vel: (0.0, 0.0),
            face_near: 0.0,
            look_moved_at: -100.0,
            face_startle: -100.0,
            face_woke: -100.0,
            face_turn_since: -1.0,
            privacy: (None, None),
            privacy_shown: (false, false),
            privacy_on: false,
            privacy_ann_t: -100.0,
            privacy_k: Tween::new(0.0),
            clock: String::new(),
            open_block: false,
            click_open: false,
            call_pause: false,
            card_expanded: false,
            vol: 0.5,
            vol_drag: None,
            vol_req: None,
            hour: 12,
            seek_req: None,
            vol_before_mute: 0.5,
            sounds: Vec::new(),
            open_prev: false,
            ghost: None,
            card_lines: Vec::new(),
            gap: 0.0,
            bubble: None,
            bubble_exit: None,
            t: 0.0,
        };
        ui.retarget();
        for s in ui.tweens_mut() {
            let t = s.target;
            s.jump(t);
        }
        ui
    }

    fn tweens_mut(&mut self) -> Vec<&mut Tween> {
        let mut v: Vec<&mut Tween> = vec![&mut self.w, &mut self.h, &mut self.y, &mut self.rt, &mut self.rb, &mut self.tuck, &mut self.tuck_a, &mut self.shift, &mut self.bubble_k, &mut self.pad, &mut self.content, &mut self.lyr_scroll, &mut self.lyr_k, &mut self.open_k, &mut self.vol_k, &mut self.vol_show, &mut self.muted_k, &mut self.mute_pop, &mut self.press_pill, &mut self.track_k, &mut self.privacy_k, &mut self.page_k];
        v.extend(self.btn_hover.iter_mut());
        v.extend(self.btn_press.iter_mut());
        v
    }

    fn tweens(&self) -> Vec<&Tween> {
        let mut v: Vec<&Tween> = vec![&self.w, &self.h, &self.y, &self.rt, &self.rb, &self.tuck, &self.tuck_a, &self.shift, &self.bubble_k, &self.pad, &self.content, &self.lyr_scroll, &self.lyr_k, &self.open_k, &self.vol_k, &self.vol_show, &self.muted_k, &self.mute_pop, &self.press_pill, &self.track_k, &self.privacy_k, &self.page_k];
        v.extend(self.btn_hover.iter());
        v.extend(self.btn_press.iter());
        v
    }

    /// Apply the user's settings (everything except the size, see `set_scale`).
    pub fn set_settings(&mut self, s: &Settings) {
        self.cfg = s.clone();
        self.speed = s.speed_pct as f32 / 100.0;
        self.privacy_retarget();
        if !s.lyrics_button && self.lyrics_on {
            self.lyrics_on = false;
        }
        if !s.notifications {
            self.end_card();
            self.bubble = None;
            self.queue.clear();
        }
        self.retarget();
    }

    /// A different size of the whole island: the picture is made again. Returns the new size in pixels.
    pub fn set_scale(&mut self, scale: f32) -> (u32, u32) {
        let (pw, ph) = ((W * scale).ceil() as u32, (H * scale).ceil() as u32);
        if let (Some(pm), Some(out)) = (Pixmap::new(pw, ph), Pixmap::new(pw, ph)) {
            self.scale = scale;
            self.pm = pm;
            self.out = out;
            self.lyr_layout_w = 0.0; // the lyrics are wrapped again
        }
        self.size_px()
    }

    fn fs(&self) -> bool {
        self.env.fullscreen && self.cfg.fullscreen_hide
    }

    fn mx(&self) -> bool {
        self.env.maximized && self.cfg.maximized != MaxMode::Normal
    }

    fn pf(&self) -> bool {
        self.env.player_front && self.cfg.hide_when_player_front
    }

    pub fn size_px(&self) -> (u32, u32) {
        (self.out.width(), self.out.height())
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    // ---------- input ----------

    pub fn set_media(&mut self, mut m: MediaInfo) {
        let mut song_changed = false;
        // The position the system reports is a little different every time (a player hands it over in whole or half seconds, at moments of its
        // own): taken as it comes, the lyrics would jump a little back and forth, sometimes ahead of the singer and sometimes behind. During the
        // same song, playing on, a new position only pulls ours a third of the way: the small errors average out, a real jump (a seek) is taken at once.
        if self.media.active && m.active && self.media.playing && m.playing && self.media.title == m.title && self.media.artist == m.artist {
            let expect = self.position();
            let delta = m.pos - expect;
            if delta.abs() < 1.5 {
                m.pos = expect + delta * 0.3;
            }
        }
        if self.media.active && m.active {
            if self.media.title != m.title || self.media.artist != m.artist {
                self.prev_text = (self.media.title.clone(), self.media.artist.clone());
                self.song_t = self.t;
                song_changed = m.playing && !m.title.trim().is_empty();
            }
            if self.media.playing != m.playing {
                self.play_t = self.t;
            }
        }
        self.media = m;
        self.media_at = Instant::now();
        if !self.media.active {
            self.art = None;
        }
        // a new song while the player is closed: a pill with its cover, title and artist, for a moment
        if song_changed && self.cfg.song_pill && !self.open && self.card.is_none() && self.mode() != Mode::Open && !self.concealed() {
            let (title, artist) = (self.media.title.trim().to_string(), self.media.artist.trim().to_string());
            self.push_status(StatusData::Song { title, artist });
        }
        let key = if self.media.active { format!("{}|{}", self.media.title, self.media.artist) } else { String::new() };
        if key != self.lyr_key {
            // a different song: forget the old lyrics (and look the new ones up if lyrics are switched on)
            self.lyr_key = key;
            self.lyr_status = LyrStatus::None;
            self.lyr_lines.clear();
            self.lyr_blocks.clear();
            self.lyr_idx = -2;
            self.lyr_prev = -2;
            self.line_text.clear();
            self.line_w = 240.0;
            self.notch_line_w = NOTCH_W;
            self.lyr_scroll.jump(0.0);
            self.lyr_req = None;
            if self.lyrics_on {
                self.request_lyrics();
            }
        }
        self.retarget();
    }

    // ---------- lyrics ----------

    fn request_lyrics(&mut self) {
        if self.media.active && self.lyr_status == LyrStatus::None && !self.media.title.is_empty() {
            self.lyr_status = LyrStatus::Loading;
            self.lyr_req = Some(LyricRequest { key: self.lyr_key.clone(), title: self.media.title.clone(), artist: self.media.artist.clone(), dur: self.media.dur });
        }
    }

    /// The lookup the window should start (once per song, and only while lyrics are switched on).
    pub fn take_lyrics_request(&mut self) -> Option<LyricRequest> {
        self.lyr_req.take()
    }

    pub fn toggle_lyrics(&mut self) {
        self.lyrics_on = !self.lyrics_on;
        if self.lyrics_on {
            self.request_lyrics();
        }
        self.retarget();
    }

    pub fn set_lyrics(&mut self, key: &str, found: Option<Found>) {
        if key != self.lyr_key {
            return; // an answer for a song that is no longer playing
        }
        match found {
            Some(f) if !f.lines.is_empty() => {
                self.lyr_synced = f.synced;
                self.lyr_lines = f.lines;
                self.lyr_status = LyrStatus::Ready;
                self.lyr_layout_w = 0.0; // laid out on the next tick
                self.lyr_idx = -2;
            }
            _ => self.lyr_status = LyrStatus::Missing,
        }
        self.retarget();
    }

    /// Wrap every line to the width of the lyrics view.
    fn layout_lyrics(&mut self) {
        let s = self.scale;
        let aw = self.open_w() - 52.0;
        let (px, lh) = if self.lyr_synced { (19.0, 23.75) } else { (15.0, 18.75) };
        // (a little room above the first line: at the start of the song it must be in plain view, not in the fade at the top edge)
        let mut top = 12.0;
        self.lyr_blocks.clear();
        for l in &self.lyr_lines {
            let text = if l.text.is_empty() { "♪" } else { l.text.as_str() };
            // (the lit line is drawn up to 7 % bigger: the rows are broken a little earlier, so that it still fits between the margins)
            let rows = wrap(&mut self.fonts, text, px * s, aw * s / if self.lyr_synced { 1.08 } else { 1.0 });
            let h = rows.len() as f32 * lh + 10.0;
            self.lyr_blocks.push(LyrBlock { t: l.t, rows, top, h });
            top += h;
        }
        self.lyr_total = top + 12.0; // (and a little room under the last line)
        self.lyr_layout_w = aw;
    }

    fn lyric_line_active(&self) -> bool {
        self.lyrics_on && self.lyr_status == LyrStatus::Ready && self.lyr_synced
    }

    fn lyr_view(&self) -> bool {
        self.lyrics_on && self.mode() == Mode::Open
    }

    fn update_lyric_line(&mut self) {
        if self.lyr_status != LyrStatus::Ready {
            return;
        }
        if (self.open_w() - 52.0 - self.lyr_layout_w).abs() > 0.5 {
            self.layout_lyrics();
        }
        if self.lyr_manual_until > 0.0 && self.t >= self.lyr_manual_until {
            self.lyr_manual_until = 0.0;
            self.lyr_idx = -2; // glide back to the current line
        }
        if !self.lyr_synced {
            return;
        }
        let idx = lyrics::index_at(&self.lyr_lines, self.position() as f32 + 0.15 + self.lyrics_offset());
        if idx == self.lyr_idx {
            return;
        }
        self.lyr_prev = self.lyr_idx;
        self.lyr_idx = idx;
        self.lyr_since = self.t;
        // scroll: the current line sits near the top of the lyrics view, the next ones below it
        let area_h = self.open_height() - 72.0 - 12.0;
        let target = if idx >= 0 {
            let b = &self.lyr_blocks[idx as usize];
            // the lit line goes in the middle, so there is a line before it and one after it; but a line that wraps into two rows is tall, and in the
            // middle the line after it would be cut off in half by the island's lower edge: it is moved up until the next line fits whole
            let next_h = self.lyr_blocks.get(idx as usize + 1).map(|n| n.h).unwrap_or(0.0);
            let mid = area_h / 2.0 - b.h / 2.0;
            let top_in_view = mid.min(area_h - 4.0 - b.h - next_h).max(6.0).min(mid.max(6.0));
            (b.top - top_in_view).max(0.0)
        } else {
            0.0
        };
        if self.t >= self.lyr_manual_until {
            let dur = [0.6, 0.6][(self.cfg.lyrics_anim as usize).min(1)];
            self.lyr_scroll.go(target, self.t, dur, 0.0, Curve(0.3, 0.9, 0.3, 1.0));
        }
        // the pill shows this line, and is as wide as the line needs
        let text = if idx >= 0 && !self.lyr_lines[idx as usize].text.is_empty() { self.lyr_lines[idx as usize].text.clone() } else { "♪".to_string() };
        let tw = self.fonts.measure(Weight::Semibold, &text, 14.0 * self.scale) / self.scale;
        self.line_w = (tw + 108.0).clamp(220.0, 400.0);
        let tn = self.fonts.measure(Weight::Semibold, &text, 12.0 * self.scale) / self.scale;
        self.notch_line_w = (tn + 78.0).clamp(NOTCH_W, 400.0);
        self.line_text = text;
        self.line_since = self.t;
    }

    pub fn set_art(&mut self, art: Option<ArtData>) {
        self.accent = art.as_ref().map(accent_of).unwrap_or([255, 255, 255]);
        self.art = art.and_then(make_icon);
        self.art_small = self.art.as_ref().and_then(|i| {
            // (each of the 8x8 cells is the average of the part of the cover under it: a plain scaling down would only sample a few pixels)
            let mut sm = Pixmap::new(8, 8)?;
            let (w, h) = (i.pm.width() as usize, i.pm.height() as usize);
            let src = i.pm.data();
            let out = sm.data_mut();
            for cy in 0..8usize {
                for cx in 0..8usize {
                    let (x0, x1) = (cx * w / 8, ((cx + 1) * w / 8).max(cx * w / 8 + 1).min(w));
                    let (y0, y1) = (cy * h / 8, ((cy + 1) * h / 8).max(cy * h / 8 + 1).min(h));
                    let (mut sum, mut n) = ([0u32; 3], 0u32);
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let p = (y * w + x) * 4;
                            for c in 0..3 {
                                sum[c] += src[p + c] as u32;
                            }
                            n += 1;
                        }
                    }
                    let o = (cy * 8 + cx) * 4;
                    for c in 0..3 {
                        out[o + c] = (sum[c] / n.max(1)) as u8;
                    }
                    out[o + 3] = 255;
                }
            }
            Some(sm)
        });
        self.art_since = self.t;
    }

    pub fn set_env(&mut self, env: Env) {
        self.env = env;
        self.retarget();
    }

    pub fn env(&self) -> Env {
        self.env
    }

    /// `Some((x, y))` in window pixels while the mouse is over the island, `None` when it left.
    /// Does the island think the mouse is over it?
    pub fn has_cursor(&self) -> bool {
        self.cursor.is_some()
    }

    pub fn set_cursor(&mut self, c: Option<(f32, f32)>) {
        self.cursor = c;
    }

    pub fn duration(&self) -> f64 {
        self.media.dur
    }

    /// Are the lyrics switched on?
    pub fn lyrics_showing(&self) -> bool {
        self.lyrics_on
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Is the whole island being moved / scaled right now (tucked away, pressed)? Then it is not where its rectangle says.
    pub fn is_transformed(&self) -> bool {
        self.tuck.x.abs() > 0.001 || self.tuck_a.x.abs() > 0.001 || self.press_pill.x.abs() > 0.001
    }

    pub fn is_hidden(&self) -> bool {
        self.tuck_a.x > 0.995
    }

    /// Optimistic update when a button is pressed (the real state follows from Windows a moment later).
    pub fn toggle_playing_locally(&mut self) {
        let now = self.position();
        self.media.pos = now;
        self.media_at = Instant::now();
        self.media.playing = !self.media.playing;
        self.play_t = self.t;
    }

    /// A test notification (the "Show a test notification" button): it is shown even while Do Not Disturb is on, since it only tests the look.
    pub fn push_test_notification(&mut self, d: NotifData) {
        self.test_note = true;
        self.push_notification(d);
        self.test_note = false;
    }

    /// Do Not Disturb switched on / off: while it is on, notifications only go to the list.
    pub fn set_dnd(&mut self, on: bool) {
        self.dnd = on;
        if on && self.cfg.dnd_quiet {
            self.bubble = None;
            self.queue.retain(|n| n.status.is_some());
            if self.card.as_ref().map(|c| c.n.status.is_none()).unwrap_or(false) {
                self.end_card();
            }
        }
    }

    /// Notifications are only listed (no card, no bubble): Do Not Disturb is on and respected, or a call is going on (a program uses the
    /// microphone or the camera) and the island is told to be quiet then.
    fn quiet_now(&self) -> bool {
        (self.dnd && self.cfg.dnd_quiet) || self.in_quiet_hours() || (self.cfg.call_quiet && (self.privacy.0.is_some() || self.privacy.1.is_some()))
    }

    /// The hour of the day on the clock (0..23), told by the window.
    pub fn set_hour(&mut self, h: u32) {
        self.hour = h.min(23);
    }

    /// Is it within the quiet hours the user set (from - to, which may go over midnight)?
    fn in_quiet_hours(&self) -> bool {
        if !self.cfg.quiet_hours || self.cfg.quiet_from == self.cfg.quiet_to {
            return false;
        }
        let (a, b, h) = (self.cfg.quiet_from, self.cfg.quiet_to, self.hour);
        if a < b {
            h >= a && h < b
        } else {
            h >= a || h < b
        }
    }

    /// Is Windows' Do Not Disturb on, and does the island respect it?
    pub fn dnd_state(&self) -> (bool, bool) {
        (self.dnd, self.cfg.dnd_quiet)
    }

    /// The date / time line of the home view.
    pub fn set_clock(&mut self, text: String) {
        self.clock = text;
    }

    pub fn has_log(&self) -> bool {
        !self.log.is_empty()
    }

    /// A row of the home list was clicked: drop it, close the view, and give back the app to open.
    pub fn home_take(&mut self, i: usize) -> String {
        // (a pinned message stays on the list)
        let aumid = match self.log.get(i) {
            Some(e) if e.pinned => e.n.aumid.clone(),
            Some(_) => self.log.remove(i).n.aumid,
            None => String::new(),
        };
        self.open = false;
        self.open_block = true;
        self.retarget();
        aumid
    }


    // ---------- the sleep timer ----------

    /// Stop the music after `secs` seconds (the window pauses it when `take_sleep_fired` says so).
    pub fn start_sleep(&mut self, secs: f32) {
        self.sleep = Some((Instant::now(), secs.clamp(1.0, 12.0 * 3600.0)));
        self.sleep_fired = false;
        self.sleep_song = None;
        self.retarget();
    }

    pub fn stop_sleep(&mut self) {
        self.sleep = None;
        self.sleep_song = None;
    }

    /// Stop the music when the song that plays now has ended (or, if a list goes on by itself, as soon as the next one begins).
    pub fn start_sleep_song(&mut self) {
        let left = (self.media.dur - self.position()).max(1.0) as f32;
        self.start_sleep(left + 0.5);
        self.sleep_song = Some(self.song_t);
    }

    /// The moon button: off -> 15 minutes -> 30 -> 60 -> the end of this song -> off.
    pub fn cycle_sleep(&mut self) {
        if self.sleep_song.is_some() {
            self.stop_sleep();
            self.sound(Sound::Skip);
            return;
        }
        let next = match self.sleep_total_minutes() {
            None => Some(15.0),
            Some(m) if m < 20.0 => Some(30.0),
            Some(m) if m < 40.0 => Some(60.0),
            _ if self.media.dur > 5.0 && self.media.active => {
                self.start_sleep_song();
                self.sound(Sound::Skip);
                return;
            }
            _ => None,
        };
        match next {
            Some(m) => self.start_sleep(m * 60.0),
            None => self.stop_sleep(),
        }
        self.sound(Sound::Skip);
    }

    fn sleep_total_minutes(&self) -> Option<f32> {
        self.sleep.map(|(_, total)| total / 60.0)
    }

    /// Seconds left of the sleep timer.
    pub fn sleep_left(&self) -> Option<f32> {
        self.sleep.map(|(start, total)| (total - start.elapsed().as_secs_f32()).max(0.0))
    }

    /// "28m" (or "45s" in the last minute): what is left, for the button and the pill.
    fn sleep_label(&self) -> String {
        if self.sleep_song.is_some() {
            return "end".to_string();
        }
        match self.sleep_left() {
            Some(s) if s >= 60.0 => format!("{}m", (s / 60.0).ceil() as i32),
            Some(s) => format!("{}s", s.ceil() as i32),
            None => String::new(),
        }
    }

    fn sleep_tick(&mut self) {
        // (nothing playing any more: there is nothing to stop)
        if self.sleep.is_some() && !self.media.active {
            self.sleep = None;
            return;
        }
        // (the song it was waiting for has ended and another has begun)
        let song_over = self.sleep_song.map(|t| self.song_t != t).unwrap_or(false);
        if self.sleep_left() == Some(0.0) || song_over {
            self.sleep = None;
            self.sleep_song = None;
            self.sleep_fired = true;
            self.push_status(StatusData::Sleep);
        }
    }

    // ---------- the countdown timer ----------

    /// Start (or restart) the countdown: a pill says it began, and another one when the time is up.
    pub fn start_timer(&mut self, minutes: u32) {
        let minutes = minutes.clamp(1, 600);
        self.timer = Some((Instant::now(), minutes as f32 * 60.0));
        let text = if minutes >= 60 && minutes % 60 == 0 { format!("{} h", minutes / 60) } else { format!("{minutes} min") };
        self.push_status(StatusData::Timer { text, done: false });
    }

    /// (for tests) pretend `secs` seconds have passed
    pub fn wind_timer_for_test(&mut self, secs: f32) {
        if let Some((start, total)) = self.timer {
            self.timer = Some((start - std::time::Duration::from_secs_f32(secs), total));
        }
    }

    pub fn cancel_timer(&mut self) {
        self.timer = None;
    }

    /// Seconds left of the countdown timer.
    pub fn timer_left(&self) -> Option<f32> {
        self.timer.map(|(start, total)| (total - start.elapsed().as_secs_f32()).max(0.0))
    }

    fn timer_tick(&mut self) {
        if self.timer_left() == Some(0.0) {
            self.timer = None;
            self.push_status(StatusData::Timer { text: "Time is up".to_string(), done: true });
        }
    }

    /// Did the sleep timer run out since the last call? (then the music has to be paused)
    pub fn take_sleep_fired(&mut self) -> bool {
        std::mem::take(&mut self.sleep_fired)
    }

    // ---------- the file shelf ----------

    /// Keep these files (or folders) on the shelf (the newest eight stay). Returns how many were new.
    pub fn shelf_add(&mut self, paths: Vec<String>) -> usize {
        if !self.cfg.shelf {
            return 0;
        }
        let mut added = 0;
        for p in paths {
            let p = p.trim().to_string();
            if p.is_empty() || self.shelf.iter().any(|i| i.path.eq_ignore_ascii_case(&p)) {
                continue;
            }
            let name = p.rsplit(['\\', '/']).find(|s| !s.is_empty()).unwrap_or(&p).to_string();
            let dir = std::path::Path::new(&p).is_dir();
            let ext = if dir { String::new() } else { name.rsplit_once('.').filter(|(a, _)| !a.is_empty()).map(|(_, e)| e.to_lowercase()).unwrap_or_default() };
            if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp") && !self.shelf_thumbs.contains_key(&p) {
                self.thumb_wanted.push(p.clone());
            }
            self.shelf.push(ShelfItem { path: p, name, ext, dir, born: self.t });
            added += 1;
        }
        while self.shelf.len() > SHELF_MAX {
            self.shelf.remove(0);
        }
        self.forget_thumbs();
        if added > 0 {
            self.shelf_dirty = true;
            self.shelf_hold = 3.0;
            self.shelf_anim_end = self.t + 1.0;
            self.retarget();
        }
        added
    }

    pub fn shelf_remove(&mut self, i: usize) {
        if i < self.shelf.len() {
            self.shelf.remove(i);
            self.forget_thumbs();
            self.shelf_dirty = true;
            self.retarget();
        }
    }

    pub fn shelf_clear(&mut self) {
        if !self.shelf.is_empty() {
            self.shelf.clear();
            self.forget_thumbs();
            self.shelf_dirty = true;
            self.retarget();
        }
    }

    /// Thumbnails of what is not on the shelf any more are dropped.
    fn forget_thumbs(&mut self) {
        let keep: Vec<&str> = self.shelf.iter().map(|i| i.path.as_str()).collect();
        self.shelf_thumbs.retain(|k, _| keep.contains(&k.as_str()));
        self.thumb_wanted.retain(|k| keep.contains(&k.as_str()));
    }

    /// The image files that still need a small picture (the window makes them and hands them back with `set_shelf_thumb`).
    pub fn take_thumb_requests(&mut self) -> Vec<String> {
        std::mem::take(&mut self.thumb_wanted)
    }

    /// The small picture of a file on the shelf (any size; it is shown as a square).
    pub fn set_shelf_thumb(&mut self, path: &str, art: ArtData) {
        if !self.shelf.iter().any(|i| i.path == path) {
            return;
        }
        if let Some(pm) = premultiplied(art) {
            self.shelf_thumbs.insert(path.to_string(), pm);
        }
    }

    pub fn shelf_items(&self) -> &[ShelfItem] {
        &self.shelf
    }

    /// Forget what is not there any more (a file that was moved or deleted); returns true if something went.
    pub fn shelf_prune(&mut self) -> bool {
        let before = self.shelf.len();
        self.shelf.retain(|i| std::path::Path::new(&i.path).exists());
        self.forget_thumbs();
        let gone = self.shelf.len() != before;
        if gone {
            self.shelf_dirty = true;
            self.retarget();
        }
        gone
    }

    /// The shelf as the text that is kept in a file (one path a line), when it changed since the last time.
    pub fn take_shelf(&mut self) -> Option<String> {
        if !std::mem::take(&mut self.shelf_dirty) {
            return None;
        }
        Some(self.shelf.iter().map(|i| i.path.as_str()).collect::<Vec<_>>().join("\n"))
    }

    /// Put back what was kept (at start).
    pub fn set_shelf(&mut self, text: &str) {
        self.shelf.clear();
        self.shelf_dirty = false;
        let keep = self.cfg.shelf;
        self.cfg.shelf = true;
        self.shelf_add(text.lines().map(|l| l.to_string()).collect());
        self.cfg.shelf = keep;
        self.shelf_dirty = false;
        self.shelf_hold = 0.0;
    }

    /// Files are being dragged over the island (or no longer): it opens into the shelf.
    pub fn shelf_drag(&mut self, over: bool) {
        if over && !self.cfg.shelf {
            return;
        }
        if over && !self.shelf_dragging {
            self.shelf_view = true;
        }
        self.shelf_dragging = over;
    }

    /// Is the shelf what the open island shows?
    pub fn shelf_showing(&self) -> bool {
        self.shelf_view && self.mode() == Mode::Open
    }

    pub fn shelf_open_now(&mut self) {
        self.shelf_view = true;
        self.retarget();
    }

    pub fn shelf_back(&mut self) {
        self.shelf_view = false;
        self.shelf_hold = 0.0;
        self.retarget();
    }

    // ---------- the pages of the open island: the first one and the shelf ----------

    /// How many pages there are (the first; and the shelf if it is on).
    pub fn page_count(&self) -> usize {
        1 + self.cfg.shelf as usize
    }

    /// The number of the page that is (being) shown.
    pub fn page_target(&self) -> usize {
        self.shelf_view as usize
    }

    pub fn page_is_shelf(&self, i: usize) -> bool {
        i == 1 && self.cfg.shelf
    }

    /// Go to page `i` (the arrows, the dots and the wheel).
    pub fn go_page(&mut self, i: usize) {
        if i >= self.page_count() {
            return;
        }
        if self.page_is_shelf(i) {
            self.shelf_open_now();
        } else {
            self.shelf_back();
        }
    }

    /// One page on (`1`) or back (`-1`).
    pub fn page_step(&mut self, d: i32) {
        let to = self.page_target() as i32 + d;
        if to >= 0 {
            self.go_page(to as usize);
        }
    }

    /// The shelf's file the mouse went down on (to drag it out, or None).
    pub fn pressed_shelf_item(&self) -> Option<usize> {
        match self.down {
            Some(Hit::ShelfItem(i)) if i < self.shelf.len() => Some(i),
            _ => None,
        }
    }

    /// A drag took the mouse away: the press is over (no click follows).
    pub fn cancel_press(&mut self) {
        self.down = None;
        self.press_pill.go(0.0, self.t, 0.2, 0.0, SPRING);
    }


    fn shelf_h(&self) -> f32 {
        let n = self.shelf.len();
        if n == 0 {
            140.0
        } else {
            SHELF_Y + ((n + 3) / 4) as f32 * SHELF_DY + 26.0
        }
    }


    /// On an island that is taller than the shelf needs (it keeps the size of the player), the files stand in the middle of the room
    /// between the header and the pager.
    fn shelf_dy(&self, h: f32) -> f32 {
        let rows = ((self.shelf.len() + 3) / 4) as f32;
        let grid = (rows - 1.0).max(0.0) * SHELF_DY + SHELF_CH;
        (((h - 26.0 - 46.0) - grid) / 2.0 - (SHELF_Y - 46.0)).max(0.0)
    }

    fn shelf_hit(&self, rx: f32, ry: f32, w: f32, h: f32) -> Hit {
        // (the grid is 380 wide: on a wider island it stands in the middle)
        let rx = rx - ((w - 380.0) / 2.0).max(0.0);
        if ry < 46.0 {
            if rx > 380.0 - 90.0 && !self.shelf.is_empty() {
                return Hit::ShelfClear;
            }
            return Hit::Pill;
        }
        let ry = ry - self.shelf_dy(h);
        for i in 0..self.shelf.len().min(SHELF_MAX) {
            let (cx, cy) = (SHELF_X + (i % 4) as f32 * SHELF_DX, SHELF_Y + (i / 4) as f32 * SHELF_DY);
            if rx >= cx && rx < cx + SHELF_CW && ry >= cy && ry < cy + SHELF_CH {
                if (rx - (cx + SHELF_CW - 10.0)).abs() <= 11.0 && (ry - (cy + 10.0)).abs() <= 11.0 {
                    return Hit::ShelfRemove(i);
                }
                return Hit::ShelfItem(i);
            }
        }
        Hit::Pill
    }

    pub fn clear_log(&mut self) {
        let loose = self.log.iter().filter(|e| !e.pinned).count();
        if loose == 0 || self.clear_anim.is_some() {
            return;
        }
        // seen on screen: the rows swipe out one after another; otherwise the list is simply emptied (pinned ones stay)
        if self.open && self.mode() == Mode::Open && !self.media.active {
            self.clear_anim = Some((self.t, loose));
            self.sound(Sound::Skip);
        } else {
            self.log.retain(|e| e.pinned);
            self.retarget();
        }
    }

    /// Pin a message of the home list to the top (or take the pin off). At most three.
    pub fn toggle_pin(&mut self, i: usize) {
        let pinned = self.log.iter().filter(|e| e.pinned).count();
        let Some(e) = self.log.get_mut(i) else { return };
        if e.pinned {
            e.pinned = false;
        } else if pinned < PIN_MAX {
            e.pinned = true;
        } else {
            return;
        }
        // (pinned ones first, otherwise in the same order)
        self.log.sort_by_key(|e| !e.pinned);
        self.sound(Sound::Skip);
        self.retarget();
    }

    /// "Artist - Title" of the song that is on (for copying), if one is.
    pub fn song_line(&self) -> Option<String> {
        if !self.media.active || self.media.title.trim().is_empty() {
            return None;
        }
        Some(if self.media.artist.trim().is_empty() { self.media.title.trim().to_string() } else { format!("{} - {}", self.media.artist.trim(), self.media.title.trim()) })
    }

    /// The one-time code of the card that is up, if its message holds one (a click copies it).
    pub fn card_code(&self) -> Option<String> {
        self.card.as_ref().filter(|c| c.n.status.is_none()).and_then(|c| c.n.code.clone())
    }

    /// The title and text of the newest message in the home list.
    pub fn top_log_text(&self) -> Option<(String, String)> {
        self.log.first().map(|e| (e.n.title.clone(), e.n.body.clone()))
    }

    /// A call began while music played and the island is told to pause it: true once.
    pub fn take_call_pause(&mut self) -> bool {
        std::mem::take(&mut self.call_pause)
    }

    /// How many messages are in the home list.
    pub fn log_len(&self) -> usize {
        self.log.len()
    }

    pub fn pinned_count(&self) -> usize {
        self.log.iter().filter(|e| e.pinned).count()
    }

    /// How far a row has gone (0 there .. 1 gone) while the list is being cleared: the first row leaves first, each a little after the one before.
    fn clear_progress(&self, row: usize) -> f32 {
        match self.clear_anim {
            // (a pinned row stays; the others leave one after the other, the first loose one first)
            Some(_) if self.log.get(row).map(|e| e.pinned).unwrap_or(false) => 0.0,
            Some((start, _)) => {
                let k = row.saturating_sub(self.log.iter().take_while(|e| e.pinned).count());
                clamp01((self.t - start - k as f32 * 0.09) / 0.38)
            }
            None => 0.0,
        }
    }

    /// The sounds to play since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Is the volume slider part of the open player?
    fn has_vol(&self) -> bool {
        self.cfg.player_volume && !self.lyrics_on
    }

    /// The bar heights of the sound that is playing now (None: not known: the bars dance by themselves).
    pub fn set_eq_levels(&mut self, levels: Option<[f32; 7]>) {
        self.eq_live = levels;
        if levels.is_some() {
            self.eq_live_at = self.t_real;
        }
    }

    /// The volume Windows reports (ignored while the slider is being dragged).
    pub fn set_volume(&mut self, v: f32) {
        if self.vol_drag.is_none() {
            self.vol = v.clamp(0.0, 1.0);
        }
    }

    /// A place in the song the wheel asked for (seconds), to be given to the music app (once).
    pub fn take_seek_request(&mut self) -> Option<f64> {
        self.seek_req.take()
    }

    /// A volume the user dragged to, to be given to Windows (once).
    pub fn take_volume_request(&mut self) -> Option<f32> {
        self.vol_req.take()
    }

    pub fn wants_volume(&self) -> bool {
        self.cfg.player_volume && self.mode() == Mode::Open && self.media.active
    }

    /// Ask for a sound (the window plays it).
    pub fn play_sound(&mut self, s: Sound) {
        self.sound(s);
    }

    fn sound(&mut self, s: Sound) {
        if self.sounds.len() < 4 {
            self.sounds.push(s);
        }
    }

    /// The card is over: it fades out (see `Ghost`).
    fn end_card(&mut self) {
        if let Some(c) = self.card.take() {
            let lines = if self.card_expanded { self.card_lines.clone() } else { Vec::new() };
            self.ghost = Some(Ghost { n: c.n, lines, since: self.t });
        }
    }

    /// A left click on the notification card: a long message unfolds (true). Short messages, or an already unfolded card: false (the
    /// click then opens the app the notification came from).
    pub fn card_click(&mut self) -> bool {
        let Some(c) = self.card.as_ref().filter(|c| c.n.status.is_none()) else { return false };
        if self.card_expanded {
            return false;
        }
        let body = c.n.body.clone();
        let lines = wrap(&mut self.fonts, &body, 13.0 * self.scale, (360.0 - 71.0 - 22.0) * self.scale);
        if lines.len() < 2 {
            return false;
        }
        self.card_lines = lines.into_iter().take(5).collect();
        self.card_expanded = true;
        if let Some(c) = &mut self.card {
            c.left = c.left.max(self.cfg.card_secs as f32 + 4.0);
        }
        self.retarget();
        true
    }

    /// How much taller the card is while a long message is unfolded.
    fn card_extra(&self) -> f32 {
        if self.card_expanded && self.card_lines.len() > 1 {
            17.0 * (self.card_lines.len() - 1) as f32
        } else {
            0.0
        }
    }

    /// Forget which notifications were seen lately (the preview in the settings window repeats the same ones).
    pub fn forget_recent(&mut self) {
        self.recent.clear();
    }

    fn home_h(&self) -> f32 {
        let n = self.log.len().min(3);
        let room = if self.page_count() > 1 { PAGER_ROOM } else { 0.0 };
        room + if n > 0 { 66.0 + 44.0 * n as f32 } else { 112.0 }
    }

    /// Who is using the microphone / camera now (a program's name), or nobody. A use that has just started gets a pill; while it lasts, a
    /// small dot (orange: microphone, green: camera) sits beside the island.
    pub fn set_privacy(&mut self, mic: Option<String>, cam: Option<String>, first: bool) {
        let (old_mic, old_cam) = self.privacy.clone();
        self.privacy = (mic.clone(), cam.clone());
        if mic.is_some() || cam.is_some() {
            self.privacy_shown = (mic.is_some(), cam.is_some());
        }
        self.privacy_retarget();
        if self.cfg.pause_on_call && !first && mic.is_some() && old_mic.is_none() && self.media.playing {
            self.call_pause = true;
        }
        if self.cfg.call_quiet && (mic.is_some() || cam.is_some()) && old_mic.is_none() && old_cam.is_none() {
            // a call began: what is up goes away (it stays in the list)
            self.bubble = None;
            self.queue.retain(|n| n.status.is_some());
            if self.card.as_ref().map(|c| c.n.status.is_none()).unwrap_or(false) {
                self.end_card();
            }
        }
        if !first {
            if let (None, Some(app)) = (&old_mic, &mic) {
                self.push_status(StatusData::Privacy { kind: "microphone".into(), app: app.clone() });
            }
            if let (None, Some(app)) = (&old_cam, &cam) {
                self.push_status(StatusData::Privacy { kind: "camera".into(), app: app.clone() });
            }
        }
    }

    fn privacy_retarget(&mut self) {
        self.privacy_update();
    }

    /// Is the pill that announces a microphone / camera use on show or waiting (for tests)?
    pub fn is_announcing_privacy_for_test(&self) -> bool {
        let is_privacy = |n: &Notif| matches!(n.status, Some(StatusData::Privacy { .. }));
        self.card.as_ref().map_or(false, |c| is_privacy(&c.n)) || self.queue.iter().any(is_privacy)
    }

    /// Is a program using the microphone or the camera, and the dot capsule not out yet (waiting for the pill that announces it to finish)?
    fn privacy_waiting(&self) -> bool {
        self.cfg.privacy_dots && (self.privacy.0.is_some() || self.privacy.1.is_some()) && !self.privacy_on
    }

    /// The small dot capsule beside the island comes out *after* the pill that announces the use ("Microphone  Discord") has finished and gone
    /// back, not together with it; it goes at once when the use ends. (With no pill - they are switched off, or the use began before Bloop started -
    /// it comes out at once.)
    fn privacy_update(&mut self) {
        let is_privacy = |n: &Notif| matches!(n.status, Some(StatusData::Privacy { .. }));
        let announcing = self.card.as_ref().map_or(false, |c| is_privacy(&c.n)) || self.queue.iter().any(is_privacy);
        if announcing {
            self.privacy_ann_t = self.t;
        }
        let active = self.cfg.privacy_dots && (self.privacy.0.is_some() || self.privacy.1.is_some());
        let on = active && !announcing && self.t - self.privacy_ann_t > 0.6;
        if on != self.privacy_on {
            self.privacy_on = on;
            let now = self.t;
            self.privacy_k.go(if on { 1.0 } else { 0.0 }, now, 0.5, 0.0, SPRING);
        }
    }

    /// A system change (Wi-Fi, battery ...): the slim status pill.
    pub fn push_status(&mut self, st: StatusData) {
        // (the end of the sleep timer is asked for by the user: it is shown whatever the pills' setting)
        if !self.cfg.status_pills && !matches!(st, StatusData::Sleep | StatusData::Timer { .. }) {
            // (Caps Lock, Num Lock and the new-song pill have a switch of their own; the timers are asked for by the user)
            if !matches!(&st, StatusData::Sys { key, .. } if key == "capslock" || key == "numlock") && !matches!(st, StatusData::Song { .. }) {
                return;
            }
        }
        if !self.cfg.caps_pill && matches!(&st, StatusData::Sys { key, .. } if key == "capslock") {
            return;
        }
        if !self.cfg.num_pill && matches!(&st, StatusData::Sys { key, .. } if key == "numlock") {
            return;
        }
        if !self.cfg.battery_pill && matches!(st, StatusData::Battery { .. }) {
            return;
        }
        let (is_dl, dl_done) = match &st {
            StatusData::Download { done, .. } => (true, *done),
            _ => (false, false),
        };
        if matches!(st, StatusData::Privacy { .. }) && !self.cfg.privacy_dots {
            return;
        }
        if is_dl {
            if !self.cfg.download_pill {
                return;
            }
            // progress: while the download's pill is up it only changes in place (no new sound, no new entrance)
            if let Some(c) = self.card.as_mut() {
                if matches!(c.n.status, Some(StatusData::Download { done: false, .. })) && !dl_done {
                    c.n.status = Some(st);
                    c.left = 3.5;
                    return;
                }
            }
            // a download that is merely running never pushes anything else off the screen
            if !dl_done && (self.card.is_some() || self.bubble.is_some() || !self.queue.is_empty()) {
                return;
            }
        }
        if let StatusData::Device { name, connected, .. } = &st {
            if !self.cfg.device_pills {
                return;
            }
            // the same device reported twice (classic and low-energy): shown once
            let key = format!("dev:{name}");
            self.sys_last.retain(|(_, _, at)| at.elapsed().as_secs() < 10);
            if self.sys_last.iter().any(|(k, o, at)| *k == key && o == connected && at.elapsed().as_secs_f32() < 5.0) {
                return;
            }
            self.sys_last.push((key, *connected, Instant::now()));
        }
        if matches!(st, StatusData::Copied { .. }) {
            if !self.cfg.copied_pill {
                return;
            }
            // a copy often announces itself several times in a row
            self.sys_last.retain(|(_, _, at)| at.elapsed().as_secs() < 10);
            if self.sys_last.iter().any(|(k, _, at)| k == "copied" && at.elapsed().as_secs_f32() < 1.5) {
                return;
            }
            self.sys_last.push(("copied".to_string(), true, Instant::now()));
        }
        if let StatusData::Sys { key, on } = &st {
            // the same change reported twice (our own detector and Windows' toast)
            self.sys_last.retain(|(_, _, at)| at.elapsed().as_secs() < 10);
            if self.sys_last.iter().any(|(k, o, at)| k == key && o == on && at.elapsed().as_secs_f32() < 3.0) {
                return;
            }
            self.sys_last.push((key.clone(), *on, Instant::now()));
        }
        let is_volume = matches!(st, StatusData::Volume { .. });
        if is_volume {
            // the player's own slider shows the volume while it is open; a message that is up is not pushed away by it
            if !self.cfg.volume_pill || (self.mode() == Mode::Open && self.media.active) {
                return;
            }
            match self.card.as_mut() {
                Some(c) if matches!(c.n.status, Some(StatusData::Volume { .. })) => {
                    // (the pill that is up changes in place and stays a moment longer)
                    c.n.status = Some(st);
                    c.left = 1.8;
                    return;
                }
                Some(_) => return,
                None => {}
            }
        } else if !matches!(&st, StatusData::Sys { key, .. } if key == "microphone" || key == "capslock" || key == "numlock") && !matches!(st, StatusData::Sleep | StatusData::Song { .. } | StatusData::Timer { done: false, .. }) {
            // (the microphone's and Caps Lock's pills have no sound of their own)
            let code = status_sound_code(&st);
            self.sound(Sound::Status(code));
        }
        let n = Notif { app: String::new(), aumid: String::new(), title: String::new(), body: String::new(), icon: None, count: 1, status: Some(st), long: false, code: None };
        self.queue.retain(|q| q.status.is_none());
        match &mut self.card {
            Some(c) if c.n.status.is_some() => {
                // a pill is already up: it changes in place
                c.n = n;
                c.left = 3.5;
                c.age = 0.0;
                self.status_since = self.t;
            }
            Some(_) => self.queue.push_back(n),
            None => {
                self.bubble = None;
                self.card = Some(Card { n, left: if is_volume { 1.8 } else { 3.5 }, age: 0.0, from_bubble: false, away: 0.0 });
                self.status_since = self.t;
            }
        }
        self.retarget();
    }

    /// The programs that have sent a notification (newest first), one name per line when kept in a file.
    pub fn seen_apps(&self) -> Vec<String> {
        self.seen_apps.clone()
    }

    pub fn set_seen_apps(&mut self, text: &str) {
        self.seen_apps = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).take(40).collect();
    }

    pub fn take_seen_apps(&mut self) -> Option<String> {
        if !self.seen_dirty {
            return None;
        }
        self.seen_dirty = false;
        Some(self.seen_apps.iter().map(|a| format!("{a}\n")).collect())
    }

    fn note_app(&mut self, app: &str) {
        let app = app.trim();
        if app.is_empty() || app.eq_ignore_ascii_case("bloop") || app.len() > 60 || self.seen_apps.iter().any(|a| a.eq_ignore_ascii_case(app)) {
            return;
        }
        self.seen_apps.insert(0, app.to_string());
        self.seen_apps.truncate(40);
        self.seen_dirty = true;
    }

    pub fn push_notification(&mut self, d: NotifData) {
        if !self.cfg.notifications {
            return;
        }
        if !self.test_note {
            self.note_app(&d.app);
        }
        // a download's pill gives way at once to a message
        if let Some(c) = self.card.as_mut() {
            if matches!(c.n.status, Some(StatusData::Download { done: false, .. })) {
                c.left = c.left.min(0.3);
            }
        }
        let icon = d.icon.and_then(make_icon).map(std::rc::Rc::new);
        let mut n = Notif { app: d.app, aumid: d.aumid, title: d.title, body: d.body, icon, count: 1, status: None, long: false, code: None };
        let rule = if self.test_note { crate::settings::AppRule::Normal } else { self.cfg.rule_for(&n.app) };
        n.long = rule == crate::settings::AppRule::Long;
        // the very same notification again (a browser re-sends "You have unseen notifications" over and over): nothing new to show
        let same = |o: &Notif| o.app == n.app && o.title == n.title && o.body == n.body;
        // (the test button may be pressed again and again: each press shows a card)
        if !self.test_note && self.card.as_ref().map(|c| same(&c.n)).unwrap_or(false) || self.bubble.as_ref().map(|b| same(&b.n)).unwrap_or(false) || self.queue.back().map(same).unwrap_or(false) {
            return;
        }
        // ... and the same one that was shown a moment ago is not shown again either
        let sig = format!("{}|{}|{}", n.app, n.title, n.body);
        self.recent.retain(|(_, at)| at.elapsed().as_secs() < 60);
        if !self.test_note && self.recent.iter().any(|(s, _)| *s == sig) {
            return;
        }
        self.recent.push((sig, Instant::now()));
        if self.recent.len() > 24 {
            self.recent.remove(0);
        }
        // a one-time code (a bank, a login): a click on the card copies it
        if self.cfg.copy_codes && !self.test_note {
            if let Some(code) = crate::codes::find_code(&format!("{} {}", n.title, n.body)) {
                n.body = if self.cfg.hide_text { "New notification  -  click to copy the code".into() } else { format!("Click to copy {code}  -  {}", n.body) };
                n.code = Some(code);
            }
        }
        // (privacy: only the program's name is shown, not what was written)
        if self.cfg.hide_text && !self.test_note && n.code.is_none() {
            n.title = n.app.clone();
            n.body = "New notification".into();
        }
        // the list in the home view keeps everything (also what Do Not Disturb kept quiet)
        // (new ones come right under the pinned ones; only unpinned ones are ever pushed off the end)
        let at = self.log.iter().take_while(|e| e.pinned).count();
        self.log.insert(at, LogEntry { n: n.clone(), at: Instant::now(), pinned: false });
        while self.log.len() > 8 {
            match self.log.iter().rposition(|e| !e.pinned) {
                Some(i) => {
                    self.log.remove(i);
                }
                None => break,
            }
        }
        if self.quiet_now() && !self.test_note {
            return;
        }
        // the rule for this program: muted ones are only listed in the home view; "long" ones stay twice as long
        if rule == crate::settings::AppRule::Mute {
            return;
        }
        // while music plays in the small pill: a small bubble beside it (it stays as long as a card does). Otherwise: a card.
        let bubble_secs = self.cfg.card_secs.max(2) as f32 * if n.long { 2.0 } else { 1.0 };
        if self.mode() == Mode::Play && !self.concealed() && self.cfg.use_bubble {
            match &mut self.bubble {
                Some(b) if b.n.app == n.app => {
                    n.count = b.n.count + 1;
                    b.n = n;
                    b.left = bubble_secs;
                }
                _ => {
                    self.bubble_exit = None;
                    self.bubble = Some(Bubble { n, left: bubble_secs, hover: 0.0 })
                }

            }
        } else if let Some(c) = &mut self.card {
            self.bubble = None;
            // another one while a card is up: the same card gets the new content, no queue of cards
            let count = c.n.count + 1;
            c.n = n;
            c.n.count = count;
            c.left = self.cfg.card_secs as f32 * if c.n.long { 2.0 } else { 1.0 };
            self.card_expanded = false;
            self.card_lines.clear();
        } else if let Some(last) = { self.bubble = None; self.queue.back_mut() }.filter(|q| q.app == n.app) {
            let count = last.count + 1;
            *last = n;
            last.count = count;
        } else {
            self.queue.push_back(n);
        }
        let bubble = self.card.is_none() && self.bubble.as_ref().map(|b| b.n.status.is_none()).unwrap_or(false);
        self.sound(if bubble { Sound::Bubble } else { Sound::Notify });
        self.retarget();
    }

    // ---------- state ----------

    fn concealed(&self) -> bool {
        (self.fs() || self.mx()) && !self.env.peek
    }

    /// The island hangs from the top edge (flat top, no gap) instead of floating: used under a maximized window.
    fn attached(&self) -> bool {
        // (an open player keeps the shape it was opened in: it must not change under the hands of someone using it when another window is
        // maximized or restored; it follows the window again when it closes)
        if self.mode() == Mode::Open {
            if let Some(v) = self.open_attached {
                return v;
            }
        }
        self.attached_now()
    }

    fn attached_now(&self) -> bool {
        self.cfg.maximized == MaxMode::Notch && self.mx() && !self.fs() && !self.env.peek
    }

    /// Is the island hidden right now, so that the top-edge "peek" is how you get it back?
    pub fn needs_peek(&self) -> bool {
        self.fs() || (self.mx() && (self.cfg.maximized == MaxMode::Hide || !(self.media.active && self.media.playing) || self.pf()) && self.card.is_none())
    }

    /// maximized window + music: the island shrinks into a slim notch on the top edge
    fn notch(&self) -> bool {
        self.cfg.maximized == MaxMode::Notch && self.mx() && !self.fs() && !self.env.peek && self.media.active && self.media.playing && !self.pf() && self.card.is_none()
    }

    pub fn mode(&self) -> Mode {
        if self.card.is_some() {
            Mode::Card
        } else if self.open {
            Mode::Open
        } else if self.media.active && self.media.playing && !self.pf() && self.cfg.show_music_pill {
            Mode::Play
        } else {
            Mode::Idle
        }
    }

    fn has_time(&self) -> bool {
        self.media.dur > 0.5
    }

    /// the open player: 400 wide, a bit smaller when it hangs from the top edge as an enlarged notch
    fn open_w(&self) -> f32 {
        // the lyrics need the full width (as in the Electron version); only the plain player is smaller when it hangs from the edge
        if self.attached() { 424.0 } else { 400.0 }
    }

    /// the player hanging from the top edge: a lower, more compact version (wide and low, like a notch)
    fn compact(&self) -> bool {
        false // (m7 squeezed the rows together to make it lower: too tight. Same spacing as the Electron player now.)
    }

    fn open_height(&self) -> f32 {
        let v = if self.has_vol() { 38.0 } else { 0.0 };
        // (room for the pager under the controls; not under the lyrics)
        let room = if self.lyrics_on { 0.0 } else { PAGER_ROOM };
        v + room + self.open_height_base()
    }

    fn open_height_base(&self) -> f32 {
        if self.lyrics_on {
            // (room for a line before and after the lit one even when the lit one wraps into two rows)
            232.0
        } else if self.compact() {
            if self.has_time() { 164.0 } else { 136.0 }
        } else if self.has_time() {
            180.0
        } else {
            150.0
        }
    }

    fn retarget(&mut self) {
        let notch = self.notch() && self.mode() == Mode::Play;
        let hang = self.attached();
        let home = !self.media.active;
        let status = self.card.as_ref().map(|c| c.n.status.is_some()).unwrap_or(false);
        let dev = matches!(self.card.as_ref().and_then(|c| c.n.status.as_ref()), Some(StatusData::Device { .. }) | Some(StatusData::Download { .. }) | Some(StatusData::Song { .. }));
        let (w, h, y, rt, rb) = match self.mode() {
            Mode::Idle => (120.0, 36.0, TOP, 18.0, 18.0),
            Mode::Play if notch => (if self.lyric_line_active() && !self.line_text.is_empty() { self.notch_line_w } else { NOTCH_W }, 28.0, 0.0, 0.0, 17.0),
            Mode::Play if self.lyric_line_active() && !self.line_text.is_empty() => (self.line_w, 40.0, TOP, 20.0, 20.0),
            Mode::Play => (240.0, 40.0, TOP, 20.0, 20.0),
            // the shelf keeps the size of the page it came from (or its own, if that is bigger): the island must not shrink under the
            // mouse that has just pressed the button at the bottom
            Mode::Open if self.shelf_view => {
                let (w, h, y, rt, rb) = if home && hang {
                    (380.0, self.home_h() + 10.0, 0.0, 0.0, 30.0)
                } else if home {
                    (380.0, self.home_h(), TOP, 36.0, 36.0)
                } else if hang {
                    (self.open_w(), self.open_height() + 10.0, 0.0, 0.0, 34.0)
                } else {
                    (400.0, self.open_height(), TOP, 42.0, 42.0)
                };
                (w, h.max(self.shelf_h() + if hang { 10.0 } else { 0.0 }), y, rt, rb)
            }
            // under a maximized window the big island is an enlarged notch: it stays on the top edge
            Mode::Open if home && hang => (380.0, self.home_h() + 10.0, 0.0, 0.0, 30.0),
            Mode::Open if home => (380.0, self.home_h(), TOP, 36.0, 36.0),
            Mode::Open if hang => (self.open_w(), self.open_height() + 10.0, 0.0, 0.0, 34.0),
            Mode::Open => (400.0, self.open_height(), TOP, 42.0, 42.0),
            Mode::Card if dev && hang => (300.0, 60.0, 0.0, 0.0, 26.0),
            Mode::Card if dev => (300.0, 56.0, TOP, 28.0, 28.0),
            Mode::Card if status && hang => (272.0, 48.0, 0.0, 0.0, 22.0),
            Mode::Card if status => (272.0, 44.0, TOP, 22.0, 22.0),
            Mode::Card if hang => (360.0, 74.0 + self.card_extra(), 0.0, 0.0, 30.0),
            Mode::Card => (360.0, 70.0 + self.card_extra(), TOP, 35.0, 35.0),
        };
        let pad = match (hang, self.mode()) {
            (true, Mode::Open) => 10.0,
            (true, Mode::Card) => 4.0,
            _ => 0.0,
        };
        self.pad.go(pad, self.t, 0.5, 0.0, SPRING);
        self.lyr_k.go(if self.lyr_view() { 1.0 } else { 0.0 }, self.t, 0.4, 0.0, EASE);
        // the pages slide only while the island is open
        if self.mode() == Mode::Open {
            self.page_k.go(self.page_target() as f32, self.t, 0.38, 0.0, EASE);
        } else {
            self.page_k.jump(self.page_target() as f32);
        }
        if self.mode() == Mode::Open {
            self.open_k.jump(1.0);
        } else {
            self.open_k.go(0.0, self.t, 0.16, 0.0, EASE);
        }
        let has_content = self.media.active && matches!(self.mode(), Mode::Play | Mode::Open);
        self.content.go(if has_content { 1.0 } else { 0.0 }, self.t, 0.25, 0.0, EASE);
        // growing uses the bouncy curves; shrinking is "sucked in" (ease in, out, faster)
        let now = self.t;
        let shrink = w < self.w.target - 0.5 || h < self.h.target - 0.5;
        let line_pill = self.mode() == Mode::Play && self.lyric_line_active() && !self.line_text.is_empty();
        if line_pill {
            // the pill follows the lyric: a calmer curve while it stretches / shrinks from line to line
            self.w.go(w, now, 0.55, 0.0, Curve(0.25, 1.06, 0.4, 1.0));
            self.h.go(h, now, 0.60, 0.03, H_EXPAND);
            self.rt.go(rt, now, 0.60, 0.0, SPRING);
            self.rb.go(rb, now, 0.60, 0.0, SPRING);
            self.y.go(y, now, 0.50, 0.0, SPRING);
        } else if shrink {
            self.w.go(w, now, 0.36, 0.0, SUCK);
            self.h.go(h, now, 0.40, 0.0, SUCK);
            self.rt.go(rt, now, 0.40, 0.0, SUCK);
            self.rb.go(rb, now, 0.40, 0.0, SUCK);
            self.y.go(y, now, 0.40, 0.0, SUCK);
        } else {
            self.w.go(w, now, 0.50, 0.0, W_EXPAND);
            self.h.go(h, now, 0.60, 0.03, H_EXPAND);
            self.rt.go(rt, now, 0.60, 0.0, SPRING);
            self.rb.go(rb, now, 0.60, 0.0, SPRING);
            self.y.go(y, now, 0.50, 0.0, SPRING);
        }
        // tucked away: only the resting island hides; cards and the open player stay
        let hide = matches!(self.mode(), Mode::Idle | Mode::Play)
            && self.concealed()
            && !(self.cfg.maximized == MaxMode::Notch && self.mx() && !self.fs() && self.media.active && self.media.playing && !self.pf() && self.cfg.show_music_pill);
        if hide {
            self.tuck.go(1.0, now, 0.45, 0.0, Curve(0.5, 0.0, 0.8, 0.3));
            self.tuck_a.go(1.0, now, 0.28, 0.12, EASE);
        } else {
            self.tuck.go(0.0, now, 0.45, 0.0, SPRING);
            self.tuck_a.go(0.0, now, 0.22, 0.0, EASE);
        }
        let split = self.bubble.is_some() && matches!(self.mode(), Mode::Play | Mode::Open);
        self.shift.go(if split { -24.0 } else { 0.0 }, now, 0.85, 0.0, SPRING);
        if split {
            self.bubble_k.go(1.0, now, 1.05, 0.0, Curve(0.34, 1.5, 0.5, 1.0));
        } else {
            self.bubble_k.go(0.0, now, 0.58, 0.0, Curve(0.5, 0.0, 0.9, 0.4));
        }
    }

    /// How many seconds the words are moved earlier (+) or later (-) than the song position the player reports: the fixed move for every song plus
    /// the song's own (Ctrl and the wheel).
    fn lyrics_offset(&self) -> f32 {
        LYRICS_SHIFT + self.song_offset()
    }

    /// The move of this song's words set with the small buttons of the lyrics view (seconds, + = earlier).
    fn song_offset(&self) -> f32 {
        self.lyr_song_off.get(&self.lyr_key).copied().unwrap_or(0.0)
    }

    /// The line that is lit now (for tests): empty before the first line.
    pub fn line_for_test(&mut self) -> String {
        self.update_lyric_line();
        match self.lyr_idx {
            i if i >= 0 => self.lyr_lines[i as usize].text.clone(),
            _ => String::new(),
        }
    }

    /// Move this song's words a tenth of a second earlier (+1) or later (-1), or back to where they were (0). Remembered for the song.
    pub fn nudge_lyrics(&mut self, d: i8) {
        if self.lyr_key.is_empty() {
            return;
        }
        let new = if d == 0 { 0.0 } else { ((self.song_offset() * 10.0).round() + d as f32).clamp(-60.0, 60.0) / 10.0 };
        if new == 0.0 {
            self.lyr_song_off.remove(&self.lyr_key);
        } else {
            self.lyr_song_off.insert(self.lyr_key.clone(), new);
        }
        self.lyr_nudge_at = self.t;
        self.lyr_offsets_dirty = true;
        // (the line to be lit is worked out again at once)
        self.lyr_idx = -2;
    }

    /// The moves of the songs, one per line ("seconds, tab, the song's name"), when they changed since last asked (to be kept in a file).
    pub fn take_lyric_offsets(&mut self) -> Option<String> {
        if !self.lyr_offsets_dirty {
            return None;
        }
        self.lyr_offsets_dirty = false;
        let mut rows: Vec<(&String, &f32)> = self.lyr_song_off.iter().collect();
        rows.sort_by(|a, b| a.0.cmp(b.0));
        Some(rows.iter().map(|(k, v)| format!("{:.1}\t{}\n", v, k)).collect())
    }

    /// Put back the moves kept in a file (see `take_lyric_offsets`).
    pub fn set_lyric_offsets(&mut self, text: &str) {
        self.lyr_song_off.clear();
        for line in text.lines().take(2000) {
            if let Some((v, k)) = line.split_once('\t') {
                if let Ok(v) = v.trim().parse::<f32>() {
                    if v != 0.0 && !k.is_empty() {
                        self.lyr_song_off.insert(k.to_string(), v.clamp(-6.0, 6.0));
                    }
                }
            }
        }
    }

    pub fn position(&self) -> f64 {
        let mut p = self.media.pos;
        if self.media.playing {
            p += self.media_at.elapsed().as_secs_f64();
        }
        if self.media.dur > 0.0 {
            p = p.min(self.media.dur);
        }
        p.max(0.0)
    }

    // ---------- geometry (logical px) ----------

    fn pill_rect(&self) -> (f32, f32, f32, f32) {
        let (w, h) = (self.w.x, self.h.x);
        (W / 2.0 + self.shift.x - w / 2.0, self.y.x, w, h)
    }

    /// The bubble: a circle beside the pill, or a small tab hanging from the top edge beside the notch.
    fn bubble_rect(&self) -> (f32, f32, f32, f32) {
        let (px, py, pw, _) = self.pill_rect();
        let notch = self.y.x < 4.0;
        let (bw, bh) = if notch { (38.0, 28.0) } else { (40.0, 40.0) };
        (px + pw + 8.0, if notch { 0.0 } else { py }, bw, bh)
    }

    fn inside(r: (f32, f32, f32, f32), x: f32, y: f32, m: f32) -> bool {
        x >= r.0 - m && x <= r.0 + r.2 + m && y >= r.1 - m && y <= r.1 + r.3 + m
    }

    /// The island's rectangle in window pixels (x, y, w, h), including the bubble.
    pub fn rect_px(&self) -> (f32, f32, f32, f32) {
        let p = self.pill_rect();
        let (mut x1, mut y1, mut x2, mut y2) = (p.0, p.1, p.0 + p.2, p.1 + p.3);
        if self.bubble.is_some() || (self.bubble_exit.is_some() && self.bubble_k.x > 0.02) {
            let b = self.bubble_rect();
            x2 = x2.max(b.0 + b.2);
            y2 = y2.max(b.1 + b.3);
            y1 = y1.min(b.1);
            x1 = x1.min(b.0);
        }
        let s = self.scale;
        (x1 * s, y1 * s, (x2 - x1) * s, (y2 - y1) * s)
    }

    /// Advance the animation by `dt` seconds.
    pub fn tick(&mut self, dt: f32) -> Need {
        self.t += dt * self.speed;
        self.t_real += dt;
        self.sleep_tick();
        self.timer_tick();
        // the volume that is drawn glides to the real one (a mute is seen as the bar running down), and the speaker's waves go out
        {
            let want = self.vol;
            if self.vol_drag.is_some() {
                self.vol_show.jump(want);
            } else if (self.vol_show.target - want).abs() > 0.001 {
                let now = self.t;
                self.vol_show.go(want, now, 0.32, 0.0, EASE);
            }
            let sound = if want > 0.01 { 1.0 } else { 0.0 };
            if (self.muted_k.target - sound).abs() > 0.5 {
                let now = self.t;
                self.muted_k.go(sound, now, 0.28, 0.0, EASE);
            }
        }
        // the player opening: a clock for the things that come in one after the other
        let open_now = self.mode() == Mode::Open;
        if open_now && !self.was_open {
            self.open_clock = 0.0;
        } else if open_now {
            self.open_clock += dt * self.speed;
        }
        if open_now && !self.was_open {
            self.open_attached = Some(self.attached_now());
        } else if !open_now {
            self.open_attached = None;
        }
        self.was_open = open_now;
        if self.bubble_exit.is_some() && self.bubble_k.x <= 0.02 {
            self.bubble_exit = None;
        }
        let target = self.pal_target();
        let k = 1.0 - (-dt * 7.0).exp();
        for i in 0..3 {
            for c in 0..3 {
                self.pal_c[i][c] += (target[i][c] - self.pal_c[i][c]) * k;
                if (target[i][c] - self.pal_c[i][c]).abs() < 0.3 {
                    self.pal_c[i][c] = target[i][c];
                }
            }
        }
        let b = self.body();
        for (i, k) in [0.11f32, 0.1725, 0.149, 0.227].iter().enumerate() {
            self.surf[i] = b.map(|c| (c as f32 + (255.0 - c as f32) * k).round() as u8);
        }
        if let Some((start, count)) = self.clear_anim {
            let total = 0.34 + 0.09 * count.min(3).saturating_sub(1) as f32;
            if self.t - start >= total {
                // the rows that were there are gone (a message that came meanwhile stays)
                for _ in 0..count {
                    if let Some(i) = self.log.iter().rposition(|e| !e.pinned) {
                        self.log.remove(i);
                    }
                }
                self.clear_anim = None;
                self.empty_since = self.t;
                self.retarget();
            }
        }
        let (over_pill, over_bubble) = match self.cursor {
            Some((cx, cy)) if !self.is_hidden() => {
                let (x, y) = (cx / self.scale, cy / self.scale);
                (Self::inside(self.pill_rect(), x, y, 0.0), self.bubble.is_some() && Self::inside(self.bubble_rect(), x, y, 0.0))
            }
            _ => (false, false),
        };

        // the face: it smiles for a moment when a notification or a pill has just gone; anything happening wakes it up
        let has_card = self.card.is_some() || self.bubble.is_some();
        if self.face_had_card && !has_card {
            self.face_wake = self.t_real;
        }
        self.face_had_card = has_card;
        let want = if self.t_real - self.face_wake < 1.6 { 1.0 } else { 0.0 };
        self.face_happy += (want - self.face_happy) * (1.0 - (-dt * 10.0).exp());
        if self.face_happy < 0.002 {
            self.face_happy = 0.0;
        }
        if over_pill || has_card || !self.queue.is_empty() || self.media.active || self.open {
            self.face_poke = self.t_real;
        }
        // the eyes follow the mouse: each one is a slightly bouncy spring, so they turn quickly and settle with a little overshoot
        let (gx, gy) = self.look_goal();
        let mut left = dt.min(0.1);
        while left > 0.0 {
            let h = left.min(1.0 / 120.0);
            left -= h;
            let ax = (gx - self.face_look.0) * 300.0 - self.face_vel.0 * 24.0;
            let ay = (gy - self.face_look.1) * 300.0 - self.face_vel.1 * 24.0;
            self.face_vel.0 += ax * h;
            self.face_vel.1 += ay * h;
            self.face_look.0 += self.face_vel.0 * h;
            self.face_look.1 += self.face_vel.1 * h;
        }
        if self.face_turning() {
            if self.face_turn_since < 0.0 {
                self.face_turn_since = self.t_real;
            }
        } else {
            self.face_turn_since = -1.0;
        }
        let near = self.near_goal();
        self.face_near += (near - self.face_near) * (1.0 - (-dt * 6.0).exp());
        // while a card is up and the mouse is on it, the player must not pop open when the card ends
        if self.card.is_some() && over_pill {
            self.open_block = true;
        }
        self.privacy_update();
        // notification countdowns
        if let Some(c) = &mut self.card {
            if over_pill {
                c.left = c.left.max(1.4); // reading it: it stays
            } else {
                c.left -= dt;
            }
            c.age += dt;
            c.away = if over_pill { 0.0 } else { c.away + dt };
            if c.from_bubble && c.away > 0.8 {
                // it grew out of the bubble and the mouse has left: it is over, back to the small pill
                c.left = 0.0;
            }
            if c.left <= 0.0 || c.age > 25.0 {
                self.end_card();
                self.gap = 0.6;
            }
        } else if self.gap > 0.0 {
            self.gap -= dt;
        } else if let Some(n) = self.queue.pop_front() {
            let secs = if n.status.is_some() { 3.5 } else { self.cfg.card_secs as f32 * if n.long { 2.0 } else { 1.0 } };
            if n.status.is_some() {
                self.status_since = self.t;
            }
            self.card = Some(Card { n, left: secs, age: 0.0, from_bubble: false, away: 0.0 });
        }
        if let Some(b) = &mut self.bubble {
            b.left -= dt;
            b.hover = if over_bubble { b.hover + dt } else { 0.0 };
            if b.left <= 0.0 {
                self.bubble_exit = self.bubble.take();
            } else if b.hover > 0.15 {
                // hover the small bubble: it grows into the card
                let b = self.bubble.take().unwrap();
                let left = (self.cfg.card_secs as f32 + 2.0) * if b.n.long { 2.0 } else { 1.0 };
                self.card = Some(Card { n: b.n, left, age: 0.0, from_bubble: true, away: 0.0 });
            }
        }

        // an unfolded card goes back to normal when it goes away
        if self.card.as_ref().map(|c| c.n.status.is_some()).unwrap_or(true) {
            self.card_expanded = false;
            self.card_lines.clear();
        }
        // hovering opens the player after a short moment; leaving closes it after a longer one (a flick of the mouse does nothing)
        if !over_pill {
            self.open_block = false;
        }
        if over_pill && self.card.is_none() {
            self.hover_acc += dt;
            self.leave_acc = 0.0;
            let wait = if self.cfg.click_open { f32::INFINITY } else { self.cfg.open_delay_ms as f32 / 1000.0 };
            if (self.hover_acc >= wait || self.click_open) && !self.open_block {
                self.open = true;
            }
        } else {
            self.leave_acc += dt;
            self.hover_acc = 0.0;
            if self.leave_acc >= 0.30 {
                self.open = false;
                self.click_open = false;
            }
        }
        // the file shelf: files over the island, or just dropped, keep it open on the shelf
        if self.shelf_hold > 0.0 {
            self.shelf_hold -= dt;
        }
        if self.shelf_dragging || self.shelf_hold > 0.0 {
            self.open = true;
            self.leave_acc = 0.0;
            self.shelf_view = true;
        } else if !self.open && self.open_k.x < 0.02 {
            self.shelf_view = false;
        }
        if self.shelf_view && !self.shelf_prev {
            self.shelf_since = self.t;
            self.shelf_anim_end = self.t + 1.4;
        }
        self.shelf_prev = self.shelf_view;
        // (no sound for hovering: opening and closing the island is silent)
        self.open_prev = self.open;
        self.update_lyric_line();
        self.retarget();
        let now = self.t;
        // touch feedback: hover highlight and press on the buttons, a thick progress bar
        let cur = self.cursor;
        let hov = cur.map(|(cx, cy)| self.hit(cx, cy));
        let hov_btn = hov.as_ref().and_then(|h| self.btn_index(h));
        let on_track = self.drag_frac.is_some() || cur.map(|(cx, cy)| self.on_track(cx, cy)).unwrap_or(false);
        let down_btn = self.down.as_ref().and_then(|h| self.btn_index(h));
        for i in 0..6 {
            self.btn_hover[i].go(if hov_btn == Some(i) { 1.0 } else { 0.0 }, now, 0.15, 0.0, EASE);
            self.btn_press[i].go(if down_btn == Some(i) { 1.0 } else { 0.0 }, now, 0.12, 0.0, EASE);
        }
        let on_vol = self.vol_drag.is_some() || matches!(hov, Some(Hit::Volume(_)));
        self.vol_k.go(if on_vol { 1.0 } else { 0.0 }, now, 0.18, 0.0, Curve(0.22, 1.0, 0.36, 1.0));
        self.track_k.go(if on_track { 1.0 } else { 0.0 }, now, 0.18, 0.0, Curve(0.22, 1.0, 0.36, 1.0));
        for s in self.tweens_mut() {
            s.step(now);
        }
        self.need()
    }

    /// The three colours the body of the island is moving to: the look's, or (the look "Cover") shades of the cover of the song that plays.
    fn pal_target(&self) -> [[f32; 3]; 3] {
        let t = (self.cfg.theme as usize).min(LOOKS.len() - 1);
        if t == LOOKS.len() - 1 {
            let a = self.accent;
            let mx = a[0].max(a[1]).max(a[2]) as f32;
            // (white is what "no cover" leaves: the island stays black then)
            if a == [255, 255, 255] || mx < 1.0 {
                return [[0.0; 3]; 3];
            }
            let k = 66.0 / mx;
            let c1 = [a[0] as f32 * k, a[1] as f32 * k, a[2] as f32 * k];
            // the same colour turned towards its two neighbours on the colour wheel (the channels rotated), so the gradient has something to drift between
            let mix = |r: [f32; 3]| [0, 1, 2].map(|c| c1[c] * 0.45 + r[c] * 0.55);
            return [c1, mix([c1[1], c1[2], c1[0]]), mix([c1[2], c1[0], c1[1]])];
        }
        LOOKS[t].1.map(|c| c.map(|v| v as f32))
    }

    /// The colour of flat things on the island (the lighter shades are made from it): the mean of the body's three colours.
    fn body(&self) -> [u8; 3] {
        crate::wallpaper::mean(&self.pal_c).map(|v| v.round() as u8)
    }

    /// Paint a rounded rectangle in the body of the island: its moving gradient, or black (the first look) as it always was. In pixels.
    fn paint_body(&mut self, x: f32, y: f32, w: f32, h: f32, r: [f32; 4], a: f32) {
        if self.cfg.theme == 0 {
            let b = self.body();
            gfx::fill_rrect(&mut self.pm, x, y, w, h, r, b, a);
        } else {
            gfx::fill_rrect_tex(&mut self.pm, &self.wall, x, y, w, h, r, a);
        }
    }

    pub fn need(&self) -> Need {
        let springs = !self.tweens().iter().all(|s| s.settled());
        let target = self.pal_target();
        if (0..3).any(|i| (0..3).any(|c| (target[i][c] - self.pal_c[i][c]).abs() >= 0.3)) {
            return Need::Fast;
        }
        let over = self.cursor.is_some();
        let delay = (over && !self.open && !self.open_block && !self.cfg.click_open) || (!over && self.open);
        if springs || delay {
            return Need::Fast;
        }
        if self.clear_anim.is_some() {
            return Need::Fast;
        }
        if (self.shelf_view && self.t < self.shelf_anim_end) || (self.was_open && self.open_clock < 1.0) || self.t - self.song_t < 0.9 || self.t - self.play_t < 0.5 {
            return Need::Fast;
        }
        // a game is in front: nothing moves of its own accord (a message still gets its time)
        if self.env.game && self.card.is_none() && self.bubble.is_none() && self.queue.is_empty() {
            return Need::Rest;
        }
        // a moving gradient needs a picture about 30 times a second while the island shows
        if self.cfg.theme != 0 && !self.is_hidden() && crate::wallpaper::spread(&self.pal_c) > 2.0 {
            return Need::Slow;
        }
        if self.card.is_some() || self.bubble.is_some() || !self.queue.is_empty() || self.gap > 0.0 || self.privacy_waiting() {
            return Need::Slow;
        }
        if self.media.active && matches!(self.mode(), Mode::Play | Mode::Open) && (self.media.playing || self.open) && !self.is_hidden() {
            return Need::Slow;
        }
        if self.sleep.is_some() && !self.is_hidden() {
            return Need::Idle; // (the minutes change once a minute, but it must not be forgotten)
        }
        if self.face_visible() {
            return if self.face_turning() && self.t_real - self.face_turn_since < 0.8 {
                Need::Fast
            } else if self.face_busy() {
                Need::Slow
            } else if self.face_napping() {
                Need::Nap
            } else if self.face_sleep_raw() >= 0.999 {
                Need::Doze
            } else {
                Need::Idle
            };
        }
        Need::Rest
    }

    /// A small black capsule beside the island with a dot in it: orange while a program uses the microphone, green for the camera.
    fn draw_privacy(&mut self, x0: f32, ytop: f32, h: f32) {
        let k = self.privacy_k.x;
        if k <= 0.01 || h > 80.0 {
            return;
        }
        let (mic, cam) = self.privacy_shown;
        let n = mic as usize + cam as usize;
        if n == 0 {
            return;
        }
        let s = self.scale;
        let grow = 0.35 + 0.65 * k.min(1.2);
        let a = clamp01(k * 1.5);
        let full_w = if n == 2 { 44.0 } else { 24.0 };
        let (cw, ch) = (full_w * grow, 24.0 * grow);
        let cx = x0 - 8.0 - full_w / 2.0;
        let cy = ytop + h.min(44.0) / 2.0;
        self.paint_body((cx - cw / 2.0) * s, (cy - ch / 2.0) * s, cw * s, ch * s, [ch / 2.0 * s; 4], a);
        let mut cols: Vec<[u8; 3]> = Vec::new();
        if mic {
            cols.push([255, 159, 10]);
        }
        if cam {
            cols.push([48, 209, 88]);
        }
        for (i, col) in cols.iter().enumerate() {
            let dx = cx + (i as f32 - (n as f32 - 1.0) / 2.0) * 20.0 * grow;
            let r = 4.6 * grow;
            gfx::fill_rrect(&mut self.pm, (dx - r) * s, (cy - r) * s, 2.0 * r * s, 2.0 * r * s, [r * s; 4], *col, a);
        }
    }

    // ---------- the face in the resting pill ----------

    /// Is the little face on show: nothing playing, no card, the island not tucked away.
    fn face_visible(&self) -> bool {
        self.cfg.mascot && !self.env.game && self.mode() == Mode::Idle && self.card.is_none() && self.ghost.is_none() && self.queue.is_empty() && self.bubble.is_none() && !self.is_hidden() && !self.concealed()
    }

    /// 0 awake .. 1 asleep: after twenty seconds of nothing happening it nods off.
    fn face_sleepy(&self) -> f32 {
        // (waking is not instant: for half a second the eyes are still opening)
        let age = self.t_real - self.face_woke;
        let opening = if (0.0..0.5).contains(&age) { 1.0 - smooth(age / 0.5) } else { 0.0 };
        self.face_sleep_raw().max(opening)
    }

    /// The same by the clock alone.
    fn face_sleep_raw(&self) -> f32 {
        smooth((self.t_real - self.face_poke - FACE_SLEEP_AFTER) / 2.4)
    }

    /// Is the face asleep and still floating its z's (it stops after a while)?
    fn face_napping(&self) -> bool {
        self.face_sleep_raw() >= 0.999 && self.t_real - self.face_poke - FACE_SLEEP_AFTER < FACE_NAP_FOR
    }

    /// Is something about the face moving right now (a blink, a glance, falling asleep, a smile)? A little ahead of time, so the faster timer is
    /// already running when the movement starts.
    fn face_busy(&self) -> bool {
        let t = self.t_real;
        let cyc = (t / FACE_BLINK_EVERY) as u32;
        let blink = (t + 0.12) % FACE_BLINK_EVERY;
        let glance = (t + 0.12) % FACE_GLANCE_EVERY;
        let sleepy = self.face_sleepy();
        let (gx, gy) = self.look_goal();
        let turning = self.face_turning();
        let _ = (gx, gy);
        // fast asleep: no blinks, no glances, only a smile or eyes still turning
        if self.face_sleep_raw() >= 0.999 {
            return self.face_happy > 0.0 || turning || self.t_real - self.face_woke < 1.0;
        }
        blink < if cyc % 3 == 2 { 0.7 } else { 0.34 } || (self.look_target.is_none() && glance < 0.34) || self.face_happy > 0.0 || (sleepy > 0.0 && sleepy < 1.0) || turning
    }

    /// Where the eyes want to look: towards the mouse wherever it is on the screen (-1 left .. 1 right, -1 up .. 1 down).
    fn look_goal(&self) -> (f32, f32) {
        match self.look_target {
            Some((dx, dy)) => ((dx / 260.0).clamp(-1.0, 1.0), (dy / 200.0).clamp(-1.0, 1.0)),
            None => (0.0, 0.0),
        }
    }

    /// How close the mouse is to the island: 1 right there .. 0 far away.
    fn near_goal(&self) -> f32 {
        match self.look_target {
            Some((dx, dy)) => smooth(1.0 - (dx.hypot(dy) / 240.0).min(1.0)),
            None => 0.0,
        }
    }

    /// Are the eyes still turning (or is something else about them still changing)?
    fn face_turning(&self) -> bool {
        let (gx, gy) = self.look_goal();
        (gx - self.face_look.0).abs() > 0.004 || (gy - self.face_look.1).abs() > 0.004 || self.face_vel.0.abs() > 0.02 || self.face_vel.1.abs() > 0.02 || (self.near_goal() - self.face_near).abs() > 0.01 || self.t_real - self.face_startle < 0.45
    }

    /// For the log: where the lyrics think the song is, to find out why a song is out of sync.
    pub fn lyric_debug(&self) -> Option<String> {
        if !self.lyrics_on || self.lyr_status != LyrStatus::Ready || !self.lyr_synced || self.lyr_lines.is_empty() {
            return None;
        }
        let pos = self.position() as f32;
        let idx = lyrics::index_at(&self.lyr_lines, pos + 0.15 + self.lyrics_offset());
        let (t, text) = if idx >= 0 { (self.lyr_lines[idx as usize].t, self.lyr_lines[idx as usize].text.clone()) } else { (0.0, String::new()) };
        Some(format!(
            "lyrics: song at {:.1} s of {:.0} s, lit line {} at {:.1} s \"{}\" ({} lines, first at {:.1} s, last at {:.1} s)",
            pos,
            self.media.dur,
            idx,
            t,
            text.chars().take(40).collect::<String>(),
            self.lyr_lines.len(),
            self.lyr_lines.first().map(|l| l.t).unwrap_or(0.0),
            self.lyr_lines.last().map(|l| l.t).unwrap_or(0.0)
        ))
    }

    /// Does the face want to know where the mouse is (the window asks Windows for it)?
    pub fn face_follows(&self) -> bool {
        self.face_visible()
    }

    /// The mouse's place on the screen, as an offset from the island's middle in logical px (None: not looking).
    pub fn set_look(&mut self, p: Option<(f32, f32)>) {
        if let Some((x, y)) = p {
            // a moving mouse is somebody there: it wakes the face
            let moved = (x - self.look_prev.0).abs() + (y - self.look_prev.1).abs();
            if moved > 8.0 {
                // (asleep: waking gives it a start)
                if self.face_sleep_raw() > 0.5 {
                    self.face_woke = self.t_real;
                }
                self.face_poke = self.t_real;
                self.look_moved_at = self.t_real;
                // the mouse flew far in no time: a startled blink
                if moved > 320.0 && self.look_target.is_some() && self.t_real - self.face_startle > 2.0 {
                    self.face_startle = self.t_real;
                }
                self.look_prev = (x, y);
            }
        }
        self.look_target = p;
    }

    /// How open the eyes are (0..1) and which way they look (-1 left .. 1 right): towards the mouse while it moves; when it has been still for a
    /// few seconds the eyes wander again on their own.
    fn face_eyes(&self) -> (f32, f32) {
        let t = self.t_real;
        let sleepy = self.face_sleepy();
        // a blink: a quick close and open; every third time twice; and a startled one when the mouse flies far
        let tri = |x: f32| if (0.0..0.2).contains(&x) { 1.0 - (x / 0.1 - 1.0).abs() } else { 0.0 };
        let ph = t % FACE_BLINK_EVERY;
        let mut closed = tri(ph);
        if ((t / FACE_BLINK_EVERY) as u32) % 3 == 2 {
            closed = closed.max(tri(ph - 0.34));
        }
        closed = closed.max(tri(t - self.face_startle - 0.04));
        let open = lerp(1.0 - closed, 0.16, sleepy);
        // a glance now and then, to one side and back
        const LOOK: [f32; 10] = [0.0, -1.0, 0.0, 0.8, 0.0, 0.0, -0.6, 0.0, 1.0, 0.0];
        let seg = (t / FACE_GLANCE_EVERY) as usize;
        let (prev, next) = (LOOK[(seg + LOOK.len() - 1) % LOOK.len()], LOOK[seg % LOOK.len()]);
        let glance = lerp(prev, next, smooth((t % FACE_GLANCE_EVERY) / 0.2));
        // how much the mouse still holds the eyes: fully while it moves, not at all after a few seconds of stillness
        let hold = if self.look_target.is_some() { 1.0 - smooth((t - self.look_moved_at - 5.0) / 1.2) } else { 0.0 };
        (open, lerp(glance, self.face_look.0, hold) * (1.0 - sleepy))
    }

    /// Two pill-shaped eyes that turn towards the mouse (the one on the side it looks to turns a little further, as in a real turn of the head),
    /// get bigger when the mouse is close, and squint when it is below them; for a moment after a notification or a pill it smiles (the eyes turn
    /// into little arches and a smile appears).
    fn draw_face(&mut self, x0: f32, y0: f32, w: f32, h: f32) {
        let s = self.scale;
        let a = smooth((w - 96.0) / 20.0) * smooth((h - 30.0) / 6.0) * clamp01(1.0 - self.content.x * 2.0);
        if a <= 0.01 {
            return;
        }
        let (open, look) = self.face_eyes();
        let hold = if self.look_target.is_some() { 1.0 - smooth((self.t_real - self.look_moved_at - 5.0) / 1.2) } else { 0.0 };
        let vy = self.face_look.1 * hold * (1.0 - self.face_sleepy());
        let near = self.face_near * hold;
        let happy = self.face_happy;
        let (cx, cy) = (x0 + w / 2.0, y0 + h / 2.0 - 2.0 * happy);
        let sleepy = self.face_sleepy();
        // waking up gives a start: the eyes go wide and a small ! shows for a moment
        let wake_age = self.t_real - self.face_woke;
        let start = if (0.1..1.0).contains(&wake_age) { let u = (wake_age - 0.1) / 0.9; (std::f32::consts::PI * u).sin().powf(0.8) } else { 0.0 };
        let ew = (5.6 + 0.9 * near) * (1.0 + 0.12 * start);
        // looking up opens the eyes a little wider, looking down squints them
        let eh = lerp(2.6, 12.5 + 1.6 * near, open) * (1.0 + 0.07 * (-vy).max(0.0) - 0.16 * vy.max(0.0)) * (1.0 + 0.4 * start) * (1.0 - 0.5 * sleepy);
        // (asleep, the bars give way to closed eyes, little arcs)
        let bars_a = 1.0 - ((sleepy - 0.45) / 0.35).clamp(0.0, 1.0);
        let sign = if look >= 0.0 { 1.0f32 } else { -1.0 };
        for side in [-1.0f32, 1.0] {
            let ex = cx + side * (9.5 + 0.8 * near) + look * (6.0 + 1.8 * side * sign);
            let ey = cy + vy * 3.0;
            gfx::fill_rrect(&mut self.pm, (ex - ew / 2.0) * s, (ey - eh / 2.0) * s, ew * s, eh * s, [ew / 2.0 * s; 4], WHITE, a * (1.0 - happy) * bars_a);
        }
        if sleepy > 0.5 && happy < 0.5 {
            let arc_a = ((sleepy - 0.5) / 0.4).clamp(0.0, 1.0) * a * (1.0 - happy);
            let mut paint = tiny_skia::Paint::default();
            paint.set_color_rgba8(255, 255, 255, (arc_a * 255.0) as u8);
            paint.anti_alias = true;
            let st = tiny_skia::Stroke { width: 2.2 * s, line_cap: tiny_skia::LineCap::Round, ..Default::default() };
            let mut pb = tiny_skia::PathBuilder::new();
            for side in [-1.0f32, 1.0] {
                let ex = cx + side * 9.5;
                pb.move_to((ex - 3.9) * s, (cy - 0.4) * s);
                pb.quad_to(ex * s, (cy + 3.9) * s, (ex + 3.9) * s, (cy - 0.4) * s);
            }
            if let Some(p) = pb.finish() {
                self.pm.stroke_path(&p, &paint, &st, Transform::identity(), None);
            }
        }
        if start > 0.05 {
            self.fonts.draw(&mut self.pm, Weight::Bold, "!", (cx + 21.0) * s, (cy - 5.0) * s, 12.0 * s, WHITE, a * start.min(1.0));
        }
        if sleepy >= 0.9 {
            // the z's: two of them, one after the other, each grows a little and fades as it floats up (they stand still once it has slept for long)
            let drift = if self.face_napping() { self.t_real } else { 0.0 };
            let fade_in = ((sleepy - 0.9) / 0.1).clamp(0.0, 1.0);
            for (k, size) in [(0.0f32, 10.5f32), (0.5, 8.0)] {
                let ph = (drift * 0.36 + k).fract();
                let (alpha, ph) = if self.face_napping() { ((std::f32::consts::PI * ph).sin().max(0.0), ph) } else { (if k == 0.0 { 0.55 } else { 0.3 }, 0.3 + k * 0.4) };
                self.fonts.draw(&mut self.pm, Weight::Bold, "z", (cx + 22.0 + ph * 9.0) * s, (cy - 1.0 - ph * 10.0) * s, size * (0.8 + 0.4 * ph) * s, WHITE, a * alpha * 0.85 * fade_in);
            }
        }
        if happy > 0.01 {
            let mut paint = tiny_skia::Paint::default();
            paint.set_color_rgba8(255, 255, 255, (a * happy * 255.0) as u8);
            paint.anti_alias = true;
            let st = tiny_skia::Stroke { width: 2.4 * s, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            let mut pb = tiny_skia::PathBuilder::new();
            for side in [-1.0f32, 1.0] {
                let ex = cx + side * 9.5;
                pb.move_to((ex - 4.3) * s, (cy + 2.6) * s);
                pb.quad_to(ex * s, (cy - 6.2) * s, (ex + 4.3) * s, (cy + 2.6) * s);
            }
            pb.move_to((cx - 4.6) * s, (cy + 8.0) * s);
            pb.quad_to(cx * s, (cy + 12.4) * s, (cx + 4.6) * s, (cy + 8.0) * s);
            if let Some(p) = pb.finish() {
                self.pm.stroke_path(&p, &paint, &st, Transform::identity(), None);
            }
        }
    }

    // ---------- the open player ----------

    /// Positions (relative to the island's top-left), copied from the Electron version's CSS: the times sit left and right of the bar,
    /// the buttons are big and solid white.
    fn open_layout(&self) -> OpenLayout {
        let ow = self.open_w();
        let time = self.has_time();
        let c = self.compact();
        let yc = match (time, c) {
            (true, false) => 145.0,
            (true, true) => 132.0,
            (false, false) => 118.0,
            (false, true) => 108.0,
        };
        OpenLayout {
            ow,
            // track: x, y (centre line), width (the two times take 34 px + 10 px gap on each side)
            track: if time { Some((26.0 + 34.0 + 10.0, if c { 98.0 } else { 106.0 }, ow - 52.0 - 88.0)) } else { None },
            prev: (ow / 2.0 - 88.0, yc),
            play: (ow / 2.0, yc),
            next: (ow / 2.0 + 88.0, yc),
            lyr_btn: (ow - 38.0, yc),
            vol: if self.has_vol() { Some((26.0 + 30.0, yc + 48.0, ow - 52.0 - 60.0)) } else { None },
        }
    }

    pub fn hit(&self, px: f32, py: f32) -> Hit {
        if self.tuck_a.x > 0.5 {
            return Hit::None;
        }
        let (x, y) = (px / self.scale, py / self.scale);
        if self.bubble.is_some() && Self::inside(self.bubble_rect(), x, y, 0.0) {
            return Hit::Bubble;
        }
        let r = self.pill_rect();
        if !Self::inside(r, x, y, 0.0) {
            return Hit::None;
        }
        if self.mode() == Mode::Card {
            let app = self.card.as_ref().map(|c| c.n.aumid.clone()).unwrap_or_default();
            return Hit::Card(app);
        }
        if self.mode() == Mode::Play {
            return Hit::OpenSource;
        }
        // (the pager at the bottom: round arrows and one dot for each page)
        if self.mode() == Mode::Open && self.page_count() > 1 && self.w.x > 340.0 && self.lyr_k.x < 0.5 {
            let (rx, ry) = (x - r.0, y - r.1 - self.pad.x);
            let cy = r.3 - self.pad.x - PAGE_DOT_UP;
            if (ry - cy).abs() <= PAGE_ARROW_R + 3.0 {
                let n = self.page_count();
                let (mid, t) = (r.2 / 2.0, self.page_target());
                let off = Self::pager_arrow_off(n);
                if t > 0 && (rx - (mid - off)).abs() <= PAGE_ARROW_R + 4.0 {
                    return Hit::PagePrev;
                }
                if t + 1 < n && (rx - (mid + off)).abs() <= PAGE_ARROW_R + 4.0 {
                    return Hit::PageNext;
                }
                for i in 0..n {
                    if (rx - (mid + (i as f32 - (n as f32 - 1.0) / 2.0) * 2.0 * PAGE_DOT_DX)).abs() <= PAGE_DOT_DX {
                        return Hit::Page(i);
                    }
                }
            }
        }
        if self.mode() == Mode::Open && self.page_k.x > 0.5 {
            if self.w.x > 340.0 {
                return self.shelf_hit(x - r.0, y - r.1 - self.pad.x, r.2, r.3 - self.pad.x);
            }
            return Hit::Pill;
        }
        if self.mode() == Mode::Open && !self.media.active {
            if self.w.x > 340.0 {
                let (rx, ry) = (x - r.0, y - r.1 - self.pad.x);
                if self.clear_anim.is_some() {
                    return Hit::Pill;
                }
                if ry < 46.0 && rx > r.2 - 100.0 && !self.log.is_empty() {
                    return Hit::HomeClear;
                }
                if ry >= 50.0 {
                    let i = ((ry - 50.0) / 44.0) as usize;
                    if i < self.log.len().min(3) {
                        // (the pin, at the right end of the row)
                        if rx > r.2 - 44.0 && ((ry - 50.0) % 44.0) < 42.0 {
                            return Hit::HomePin(i);
                        }
                        return Hit::HomeRow(i);
                    }
                }
            }
            return Hit::Pill;
        }
        if self.mode() == Mode::Open && self.w.x > 340.0 {
            let l = self.open_layout();
            let (rx, ry) = (x - r.0, y - r.1 - self.pad.x);
            if rx >= 20.0 && rx <= l.ow - 70.0 && ry >= 14.0 && ry <= 72.0 {
                return Hit::OpenSource; // the cover and the title
            }
            let near = |c: (f32, f32), rr: f32| (rx - c.0).abs() <= rr && (ry - c.1).abs() <= rr;
            if self.lyr_k.x > 0.5 {
                // the lyrics view: the way back, or a line to jump to
                if near((l.ow - 37.0, 39.0), 22.0) {
                    return Hit::LyricsToggle;
                }
                if self.lyr_synced && self.lyr_status == LyrStatus::Ready {
                    let (top, bottom) = (72.0, self.open_height() - 12.0);
                    if ry >= top && ry <= bottom {
                        for b in &self.lyr_blocks {
                            let by = top + b.top - self.lyr_scroll.x;
                            if ry >= by && ry < by + b.h {
                                return Hit::LyricLine(b.t);
                            }
                        }
                    }
                }
                return Hit::Pill;
            }
            if self.media.active && near((38.0, l.play.1), 22.0) {
                return Hit::SleepToggle;
            }
            if self.cfg.lyrics_button && near(l.lyr_btn, 24.0) {
                return Hit::LyricsToggle;
            }
            if near(l.play, 28.0) {
                return Hit::PlayPause;
            }
            if near(l.prev, 26.0) {
                return Hit::Prev;
            }
            if near(l.next, 26.0) {
                return Hit::Next;
            }
            if let Some((tx, ty, tw)) = l.track {
                if (ry - ty).abs() <= 11.0 && rx >= tx - 6.0 && rx <= tx + tw + 6.0 {
                    return Hit::Seek(clamp01((rx - tx) / tw));
                }
            }
            if let Some((vx, vy, vw)) = l.vol {
                if (ry - vy).abs() <= 12.0 && (rx - (vx - 16.0)).abs() <= 11.0 {
                    return Hit::Mute;
                }
                if (ry - vy).abs() <= 12.0 && rx >= vx - 22.0 && rx <= vx + vw + 8.0 {
                    return Hit::Volume(clamp01((rx - vx) / vw));
                }
            }
        }
        Hit::Pill
    }

    /// A click with the middle button (the wheel) here: play or pause the music, without opening the player. Only over the island
    /// itself, while a song is on, and not while a card or the shelf is up.
    pub fn wants_middle_toggle(&self, px: f32, py: f32) -> bool {
        self.media.active && self.card.is_none() && !self.shelf_view && self.hit(px, py) != Hit::None
    }

    pub fn is_playing(&self) -> bool {
        self.media.playing
    }

    pub fn has_bubble(&self) -> bool {
        self.bubble.is_some()
    }

    pub fn bubble_aumid(&self) -> String {
        self.bubble.as_ref().map(|b| b.n.aumid.clone()).unwrap_or_default()
    }

    fn btn_index(&self, h: &Hit) -> Option<usize> {
        match h {
            Hit::Prev => Some(0),
            Hit::PlayPause => Some(1),
            Hit::Next => Some(2),
            Hit::LyricsToggle => Some(if self.lyr_k.x > 0.5 { 4 } else { 3 }),
            Hit::SleepToggle => Some(5),
            _ => None,
        }
    }

    fn on_track(&self, px: f32, py: f32) -> bool {
        if self.mode() != Mode::Open || self.w.x < 340.0 || self.lyr_k.x > 0.5 {
            return false;
        }
        let l = self.open_layout();
        let Some((tx, ty, tw)) = l.track else { return false };
        let r = self.pill_rect();
        let (rx, ry) = (px / self.scale - r.0, py / self.scale - r.1 - self.pad.x);
        (ry - ty).abs() <= 11.0 && rx >= tx - 6.0 && rx <= tx + tw + 6.0
    }

    fn frac_at(&self, px: f32) -> f32 {
        let l = self.open_layout();
        let r = self.pill_rect();
        match l.track {
            Some((tx, _, tw)) => clamp01((px / self.scale - r.0 - tx) / tw),
            None => 0.0,
        }
    }

    /// The mouse went down: buttons press in, the island itself gives a little, the progress bar can be dragged.
    pub fn mouse_down(&mut self, px: f32, py: f32) -> Hit {
        let h = self.hit(px, py);
        self.down = Some(h.clone());
        match &h {
            Hit::Seek(f) => self.drag_frac = Some(*f),
            Hit::Volume(f) => {
                self.vol_drag = Some(*f);
                self.vol = *f;
                self.vol_req = Some(*f);
            }
            Hit::Pill | Hit::Card(_) | Hit::Bubble | Hit::OpenSource => self.press_pill.go(1.0, self.t, 0.12, 0.0, EASE),
            _ => {}
        }
        h
    }

    pub fn mouse_move(&mut self, px: f32) {
        if self.vol_drag.is_some() {
            let l = self.open_layout();
            if let Some((vx, _, vw)) = l.vol {
                let r = self.pill_rect();
                let f = clamp01((px / self.scale - r.0 - vx) / vw);
                self.vol_drag = Some(f);
                self.vol = f;
                self.vol_req = Some(f);
            }
        }
        if self.drag_frac.is_some() {
            self.drag_frac = Some(self.frac_at(px));
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_frac.is_some()
    }

    /// The mouse went up: the click happens if it is still on what it went down on (a drag of the bar seeks to where it ends).
    pub fn mouse_up(&mut self, px: f32, py: f32) -> Hit {
        self.press_pill.go(0.0, self.t, 0.35, 0.0, SPRING);
        let down = self.down.take();
        if let Some(f) = self.vol_drag.take() {
            self.vol_req = Some(f);
            return Hit::Volume(f);
        }
        if let Some(f) = self.drag_frac.take() {
            return Hit::Seek(f);
        }
        let up = self.hit(px, py);
        let res = match down {
            Some(d) if d == up => up,
            _ => Hit::None,
        };
        if res == Hit::Mute {
            // (the speaker: sound off, and back to what it was)
            if self.vol > 0.01 {
                self.vol_before_mute = self.vol;
                self.vol = 0.0;
            } else {
                self.vol = self.vol_before_mute.max(0.25);
            }
            self.vol_req = Some(self.vol);
            self.mute_pop.jump(0.0);
            let now = self.t;
            self.mute_pop.go(1.0, now, 0.45, 0.0, EASE);
        }
        // ("click to open": a click on the closed island opens it, and does nothing else)
        if self.cfg.click_open && !self.open && self.mode() != Mode::Open && self.card.is_none() && matches!(res, Hit::Pill | Hit::OpenSource) {
            self.click_open = true;
            self.open_block = false;
            return Hit::None;
        }
        res
    }

    /// Should the mouse cursor be a hand here?
    pub fn wants_hand(&self, px: f32, py: f32) -> bool {
        matches!(self.hit(px, py), Hit::Prev | Hit::PlayPause | Hit::Next | Hit::LyricsToggle | Hit::Seek(_) | Hit::Card(_) | Hit::Bubble | Hit::OpenSource | Hit::LyricLine(_) | Hit::Volume(_) | Hit::HomeRow(_) | Hit::HomeClear | Hit::HomePin(_) | Hit::SleepToggle | Hit::Mute | Hit::Page(_) | Hit::PagePrev | Hit::PageNext | Hit::ShelfItem(_) | Hit::ShelfRemove(_) | Hit::ShelfClear)
    }

    /// Ctrl and the mouse wheel over the lyrics: move this song's words earlier (wheel up) or later, a tenth of a second a notch. Kept for the song.
    pub fn wheel_nudge(&mut self, notches: f32) -> bool {
        if !self.lyr_view() || self.lyr_status != LyrStatus::Ready || !self.lyr_synced {
            return false;
        }
        let n = notches.round() as i32;
        for _ in 0..n.abs().min(10) {
            self.nudge_lyrics(if n > 0 { 1 } else { -1 });
        }
        true
    }

    /// Mouse wheel over the lyrics: scroll by hand (the lyrics stop following the song for a few seconds).
    pub fn wheel(&mut self, notches: f32) {
        // (over the progress bar the wheel winds the song: 5 seconds a notch, up is forward)
        if notches != 0.0 && self.mode() == Mode::Open && self.media.active && self.media.dur > 1.0 && self.page_k.x < 0.05 && !self.shelf_view && !self.lyr_view() {
            if let Some((cx, cy)) = self.cursor {
                if matches!(self.hit(cx, cy), Hit::Seek(_)) {
                    let to = (self.position() + notches as f64 * 5.0).clamp(0.0, self.media.dur - 0.5);
                    self.seek_req = Some(to);
                    return;
                }
            }
        }
        // (the open island has two pages: the wheel turns from one to the other; the lyrics keep the wheel for scrolling)
        if self.mode() == Mode::Open && self.page_count() > 1 && !self.lyr_view() && notches != 0.0 {
            self.page_step(if notches < 0.0 { 1 } else { -1 });
            return;
        }
        if !self.lyr_view() || self.lyr_status != LyrStatus::Ready || !self.lyr_synced {
            return;
        }
        let area_h = self.open_height() - 84.0;
        let max = (self.lyr_total - area_h).max(0.0);
        let v = (self.lyr_scroll.x - notches * 34.0).clamp(0.0, max);
        self.lyr_scroll.jump(v);
        self.lyr_manual_until = self.t + 3.0;
    }

    /// Dismiss the card (after a click).
    pub fn dismiss_card(&mut self) {
        if self.cursor.is_some() {
            self.open_block = true; // the player must not pop open under the cursor
        }
        self.end_card();
        self.gap = 0.3;
        self.retarget();
    }

    /// Opened the source app from the bubble / card.
    pub fn dismiss_bubble(&mut self) {
        if self.cursor.is_some() {
            self.open_block = true;
        }
        self.bubble = None;
        self.retarget();
    }

    // ---------- drawing ----------

    /// The picture made by the last `render` (nothing is drawn again).
    pub fn last_picture(&self) -> &Pixmap {
        &self.out
    }

    pub fn render(&mut self) -> &Pixmap {
        self.out.fill(Color::TRANSPARENT);
        if self.is_hidden() {
            return &self.out;
        }
        self.pm.fill(Color::TRANSPARENT);
        if self.cfg.theme != 0 {
            crate::wallpaper::render(&mut self.wall, &self.pal_c, self.t);
            // the look "Cover": the cover itself, blurred and moving, over the soft colours
            if self.cfg.theme as usize >= LOOKS.len() - 1 {
                if let Some(sm) = &self.art_small {
                    let a = smooth(clamp01((self.t - self.art_since) / 1.2));
                    crate::wallpaper::render_cover(&mut self.wall, sm, a, self.t, self.cfg.cover_light as f32 / 100.0);
                }
            }
        }
        self.draw_island();
        // like `overflow: hidden` on the island: nothing may show outside its (moving) shape
        if let Some((mask, bbox)) = self.island_mask() {
            apply_mask_in(&mut self.pm, &mask, bbox);
        }
        self.draw_ears();
        let s = self.scale;
        let k = self.tuck.x;
        let paint = PixmapPaint { opacity: clamp01(1.0 - self.tuck_a.x), ..PixmapPaint::default() };
        // tucked away = it slides up and shrinks a little towards the top edge
        let sc = 1.0 - 0.18 * k;
        let (cx, cy) = (W / 2.0 * s, TOP * s);
        let t = Transform::from_row(sc, 0.0, 0.0, sc, cx - cx * sc, cy - cy * sc - 64.0 * s * k);
        let pr = 1.0 - 0.05 * self.press_pill.x;
        let (px, py, _, ph) = self.pill_rect();
        let (pcx, pcy) = ((px + self.w.x / 2.0) * s, (py + ph / 2.0) * s);
        let t = t.pre_concat(Transform::from_row(pr, 0.0, 0.0, pr, pcx - pcx * pr, pcy - pcy * pr));
        if sc == 1.0 && pr == 1.0 && paint.opacity >= 0.999 {
            // nothing moves the whole island (the usual case): the picture is simply copied
            self.out.data_mut().copy_from_slice(self.pm.data());
        } else {
            self.out.draw_pixmap(0, 0, self.pm.as_ref(), &paint, t, None);
        }
        &self.out
    }

    /// The island's shape (and the bubble's, with a margin for its count badge): what is allowed to show.
    fn island_mask(&self) -> Option<(Mask, (i32, i32, i32, i32))> {
        let s = self.scale;
        let mut mask = Mask::new(self.pm.width(), self.pm.height())?;
        let (x0, y0, w, h) = self.pill_rect();
        // (the box round everything the mask lets through)
        let (mut bl, mut bt, mut br, mut bb) = (x0 * s, y0 * s, (x0 + w) * s, (y0 + h) * s);
        let (rt, rb) = (self.rt.x, self.rb.x);
        let p = gfx::rrect(x0 * s, y0 * s, w * s, h * s, [rt * s, rt * s, rb * s, rb * s])?;
        mask.fill_path(&p, FillRule::Winding, true, Transform::identity());
        if self.privacy_k.x > 0.02 {
            if let Some(b) = gfx::rrect((x0 - 78.0) * s, (y0 - 4.0).max(0.0) * s, 74.0 * s, 56.0 * s, [0.0; 4]) {
                mask.fill_path(&b, FillRule::Winding, true, Transform::identity());
                bl = bl.min((x0 - 78.0) * s);
                bt = bt.min((y0 - 4.0).max(0.0) * s);
                bb = bb.max(((y0 - 4.0).max(0.0) + 56.0) * s);
            }
        }
        if (self.bubble.is_some() || self.bubble_exit.is_some()) && self.bubble_k.x > 0.02 {
            let (bx, by, bw, bh) = self.bubble_rect();
            let m = 10.0;
            if let Some(b) = gfx::rrect((bx - m) * s, (by - m).max(0.0) * s, (bw + 2.0 * m) * s, (bh + 2.0 * m) * s, [0.0; 4]) {
                mask.fill_path(&b, FillRule::Winding, true, Transform::identity());
                bl = bl.min((bx - m) * s);
                bt = bt.min((by - m).max(0.0) * s);
                br = br.max((bx + bw + m) * s);
                bb = bb.max((by + bh + m) * s);
            }
        }
        Some((mask, (bl.floor() as i32 - 2, bt.floor() as i32 - 2, br.ceil() as i32 + 2, bb.ceil() as i32 + 2)))
    }

    /// A notch is not a box hanging from the edge: at its top corners the black flares outwards in a concave curve and melts into the
    /// screen's edge. Only when the island really touches the top (flat top corners).
    fn draw_ears(&mut self) {
        let hang = (1.0 - clamp01(self.y.x / 5.0)) * (1.0 - clamp01(self.rt.x / 5.0));
        if hang <= 0.02 || self.tuck_a.x > 0.5 {
            return;
        }
        let (x0, ytop, w, h) = self.pill_rect();
        let r = (if h > 40.0 { 13.0 } else { 8.0 }) * hang;
        let s = self.scale;
        const K: f32 = 0.552_284_75;
        let mut pb = tiny_skia::PathBuilder::new();
        // left ear: the corner between the top edge and the island's left wall
        pb.move_to((x0 - r) * s, 0.0);
        pb.line_to(x0 * s + 0.5, 0.0);
        pb.line_to(x0 * s + 0.5, r * s);
        pb.cubic_to(x0 * s, (r - K * r) * s, (x0 - r + K * r) * s, 0.0, (x0 - r) * s, 0.0);
        pb.close();
        // right ear: the mirror image
        let x1 = x0 + w;
        pb.move_to((x1 + r) * s, 0.0);
        pb.line_to(x1 * s - 0.5, 0.0);
        pb.line_to(x1 * s - 0.5, r * s);
        pb.cubic_to(x1 * s, (r - K * r) * s, (x1 + r - K * r) * s, 0.0, (x1 + r) * s, 0.0);
        pb.close();
        if let Some(path) = pb.finish() {
            if self.cfg.theme == 0 {
                let mut p = tiny_skia::Paint::default();
                p.set_color_rgba8(0, 0, 0, 255);
                p.anti_alias = true;
                self.pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
            } else {
                // (the same picture as the island's, so the ears are the same colour as the wall they grow from)
                let p = gfx::tex_paint(&self.wall, x0 * s, ytop * s, w * s, h * s, 1.0);
                self.pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    fn draw_island(&mut self) {
        let s = self.scale;
        let (x0, ytop, w, h_full) = self.pill_rect();
        let (rt, rb) = (self.rt.x, self.rb.x);
        self.paint_body(x0 * s, ytop * s, w * s, h_full * s, [rt * s, rt * s, rb * s, rb * s], 1.0);
        // the content starts below `pad` when the island hangs from the top edge
        let (y0, h) = (ytop + self.pad.x, h_full - self.pad.x);

        // the small notification bubble
        if (self.bubble.is_some() || self.bubble_exit.is_some()) && self.bubble_k.x > 0.02 {
            self.draw_bubble();
        }
        self.draw_privacy(x0, ytop, h_full);

        if self.card.as_ref().map(|c| c.n.status.is_some()).unwrap_or(false) {
            let st = self.card.as_ref().and_then(|c| c.n.status.clone()).unwrap();
            let a = smooth((w - 200.0) / 60.0);
            self.draw_status(x0, y0, w, h, a, &st);
            return;
        }
        let closing_shelf = self.shelf_view && self.mode() != Mode::Open && self.open_k.x > 0.02 && self.card.is_none();
        if (self.mode() == Mode::Open && self.page_k.x > 0.002) || closing_shelf {
            self.draw_paged(x0, ytop, w, h_full, y0, h);
        } else {
            self.draw_content(x0, ytop, w, h_full, y0, h);
        }
        self.draw_page_dots(x0, y0, w, h);
    }

    /// Everything the island shows on its main page (the card, the music pill, the player, the home view, the face).
    fn draw_content(&mut self, x0: f32, ytop: f32, w: f32, h_full: f32, y0: f32, h: f32) {
        let s = self.scale;
        let _ = (ytop, h_full);
        let (rt, rb) = (self.rt.x, self.rb.x);
        let _ = (rt, rb);
        if !self.media.active && self.mode() == Mode::Open {
            let a = smooth((w - 330.0) / 40.0) * smooth((h - 60.0) / 36.0);
            self.draw_home(x0, y0, w, h, a);
            return;
        }
        if let Some(card) = self.card.as_ref() {
            let a = smooth((w - 250.0) / 100.0);
            // (borrowed fields are copied out first)
            let (name, title, body, icon, count) = (if card.n.app.is_empty() { card.n.title.clone() } else { card.n.app.clone() }, card.n.title.clone(), card.n.body.clone(), card.n.icon.clone(), card.n.count);
            let lines = if self.card_expanded { self.card_lines.clone() } else { Vec::new() };
            self.draw_card(x0, y0, w, h, a, &name, &title, &body, icon.as_deref(), count, &lines);
            return;
        }
        // a card that has just ended fades out while the island shrinks (and the music pill fades in)
        if let Some(g) = self.ghost.take() {
            let fade = clamp01(1.0 - (self.t - g.since) / 0.25);
            if fade > 0.01 {
                if let Some(st) = g.n.status.clone() {
                    let a = smooth((w - 200.0) / 60.0) * fade;
                    self.draw_status(x0, y0, w, h, a, &st);
                } else {
                    let a = smooth((w - 250.0) / 100.0) * fade;
                    let name = if g.n.app.is_empty() { g.n.title.clone() } else { g.n.app.clone() };
                    self.draw_card(x0, y0, w, h, a, &name, &g.n.title, &g.n.body, g.n.icon.as_deref(), g.n.count, &g.lines);
                }
                self.ghost = Some(g);
            }
        }

        if self.media.active && self.content.x > 0.01 {
            // how open the player is comes from the HEIGHT: a wide pill that shows a lyric line is still the small pill
            let p_open = smooth((h - 48.0) / 70.0) * self.open_k.x;
            // the music pill's cover and equalizer appear once the card that has just gone is faded out (no overlap)
            let gate = self.ghost.as_ref().map(|g| smooth((self.t - g.since - 0.12) / 0.22)).unwrap_or(1.0);
            let show = smooth((w - 112.0) / 24.0) * self.content.x * gate;
            // the album art is ONE element that grows from the small pill into the open player (like the iPhone)
            let ts = clamp01((h - 28.0) / 12.0); // notch -> small pill (by height: a wide notch showing a lyric is still a notch)
            let k = self.lyr_k.x;
            let (ax, ay, asz, ar) = (
                lerp(lerp(12.0, 14.0, ts), 26.0, p_open),
                lerp(lerp(5.0, 6.0, ts), lerp(20.0, 18.0, k), p_open),
                lerp(lerp(16.0, 28.0, ts), lerp(64.0, 42.0, k), p_open),
                lerp(lerp(5.0, 9.0, ts), lerp(16.0, 11.0, k), p_open),
            );
            // the open player glows softly in the colour of the cover, from behind it, and the glow drifts a little (over the whole body, also
            // the strip at the top that a player hanging from the screen's edge has above its content: else that strip shows as a darker line)
            if p_open > 0.02 && self.accent != [255, 255, 255] {
                let g = p_open * (1.0 - self.lyr_k.x) * self.content.x;
                let drift = (self.t * 0.7).sin();
                let (gx, gy) = ((x0 + 58.0 + 26.0 * drift) * s, (y0 + 52.0 + 8.0 * (self.t * 0.5).cos()) * s);
                let c = |a: u8| Color::from_rgba8(self.accent[0], self.accent[1], self.accent[2], a);
                let stops = vec![tiny_skia::GradientStop::new(0.0, c((70.0 * g) as u8)), tiny_skia::GradientStop::new(1.0, c(0))];
                if let Some(sh) = tiny_skia::RadialGradient::new(tiny_skia::Point::from_xy(gx, gy), tiny_skia::Point::from_xy(gx, gy), 230.0 * s, stops, tiny_skia::SpreadMode::Pad, Transform::identity()) {
                    let mut paint = tiny_skia::Paint::default();
                    paint.shader = sh;
                    if let Some(r) = tiny_skia::Rect::from_xywh((x0 * s).floor(), ((y0 - self.pad.x) * s).floor(), (w * s).ceil(), ((h + self.pad.x) * s).ceil()) {
                        self.pm.fill_rect(r, &paint, Transform::identity(), None);
                    }
                }
            }
            // a new song: the cover pops in, from a little smaller with a bounce
            let (ax, ay, asz) = {
                let u = clamp01((self.t - self.song_t) / 0.5);
                let f = if u >= 1.0 { 1.0 } else { 0.78 + 0.22 * (1.0 + 2.9 * (u - 1.0).powi(3) + 1.9 * (u - 1.0).powi(2)) };
                (ax + asz * (1.0 - f) / 2.0, ay + asz * (1.0 - f) / 2.0, asz * f)
            };
            match &self.art {
                Some(art) => gfx::draw_art(&mut self.pm, &art.pm, (x0 + ax) * s, (y0 + ay) * s, asz * s, ar * s, show),
                None => gfx::fill_rrect(&mut self.pm, (x0 + ax) * s, (y0 + ay) * s, asz * s, asz * s, [ar * s; 4], self.surf[1], show),
            }
            let playing = self.media.playing;
            // equalizer: tiny in the notch, small in the pill, large in the player
            let a_mini = show * clamp01(1.0 - p_open * 1.6);
            let t = clamp01((h - 28.0) / 12.0);
            let (eh, ebw, egap, eright) = (lerp(12.0, 18.0, t), lerp(2.2, 3.0, t), lerp(2.0, 2.5, t), lerp(13.0, 14.0, t));
            let ewidth = 4.0 * ebw + 3.0 * egap;
            self.eq(x0 + w - eright - ewidth, y0 + h / 2.0 + eh / 2.0, ebw, egap, eh, 4, a_mini, playing);
            // the sleep timer runs: a moon and the minutes left, beside the equalizer (not over a line of lyrics)
            if self.sleep.is_some() && a_mini > 0.01 && h < 48.0 && !(self.lyric_line_active() && !self.line_text.is_empty()) {
                let label = self.sleep_label();
                let lw = self.fonts.measure(Weight::Semibold, &label, 11.0 * s) / s;
                let right = x0 + w - eright - ewidth - 9.0;
                self.fonts.draw(&mut self.pm, Weight::Semibold, &label, (right - lw) * s, (y0 + h / 2.0 + 4.0) * s, 11.0 * s, [125, 122, 255], a_mini);
                crate::sysicons::draw(&mut self.pm, "dnd", (right - lw - 9.0) * s, (y0 + h / 2.0) * s, 12.0 * s, [125, 122, 255], a_mini, true, 1.0);
            }
            let a_wide = smooth((p_open - 0.5) / 0.5) * clamp01((0.5 - self.lyr_k.x) / 0.5);
            self.eq(x0 + w - 26.0 - 39.0, y0 + 24.0 + 26.0, 3.0, 3.0, 26.0, 7, a_wide, playing);

            // lyrics on: the pill shows the line that is being sung
            if self.lyric_line_active() && !self.line_text.is_empty() && self.mode() == Mode::Play {
                let t = smooth((self.t - self.line_since) / 0.45);
                // in the slim notch the line is a little smaller and closer to the cover / equalizer
                let sz = clamp01((h - 28.0) / 12.0);
                let (px, l, r, base) = (lerp(12.0, 14.0, sz), lerp(36.0, 54.0, sz), lerp(34.0, 46.0, sz), lerp(4.3, 5.0, sz));
                let text = self.fonts.fit(Weight::Semibold, &self.line_text, px * s, (w - l - r) * s);
                let tw = self.fonts.measure(Weight::Semibold, &text, px * s);
                let cx = (x0 + l + x0 + w - r) / 2.0 * s;
                let (tx, ty, ta) = (cx - tw / 2.0, (y0 + h / 2.0 + base + (1.0 - t) * 9.0 * (px / 14.0)) * s, show * t * (1.0 - p_open));
                // (the "Colour" style: the line takes the colour of the cover)
                let ink = if self.cfg.lyrics_anim == 2 { self.lyric_ink() } else { WHITE };
                self.fonts.draw(&mut self.pm, Weight::Semibold, &text, tx, ty, px * s, ink, ta);
            }

            let a_open = smooth((p_open - 0.5) / 0.5);
            if a_open > 0.01 {
                self.draw_open(x0, y0, w, h, a_open);
            }
        }
        // nothing playing and nothing to show: the little face
        if self.cfg.mascot && self.mode() == Mode::Idle && self.card.is_none() {
            self.draw_face(x0, y0, w, h);
        }
        }

    /// The island's two pages slide: the main page (player or home view) goes out to the left while the shelf comes in from the right.
    fn draw_paged(&mut self, x0: f32, ytop: f32, w: f32, h_full: f32, y0: f32, h: f32) {
        let pos = self.page_k.x.max(0.0);
        let pk = clamp01(pos);
        // (while the island closes on the shelf, the shelf fades with it)
        let gone = if self.mode() == Mode::Open { 1.0 } else { clamp01(self.open_k.x * 1.5) };
        if pk < 0.999 {
            // (the first page is drawn where it is now, shifted to the left: the island's edge cuts it off; no picture of its own, which was slow)
            self.draw_content(x0 - pk * w, ytop, w, h_full, y0, h);
        }
        // the shelf stands to the right of the first page; it shows while it is near
        let d = (1.0 - pos).abs();
        if d < 1.0 {
            let a = smooth((w - 330.0) / 40.0) * smooth((h - 60.0) / 36.0) * clamp01(1.0 - d * 0.5) * gone;
            self.draw_shelf(x0 + (1.0 - pos) * w, y0, w, h, a);
        }
    }

    /// Two small dots at the bottom of the open island: which page it is on (a press on one goes there).
    fn draw_page_dots(&mut self, x0: f32, y0: f32, w: f32, h: f32) {
        if self.mode() != Mode::Open || self.page_count() < 2 || w < 340.0 {
            return;
        }
        let s = self.scale;
        let a = smooth((w - 330.0) / 40.0) * smooth((h - 112.0) / 50.0) * clamp01((0.5 - self.lyr_k.x) / 0.5);
        if a <= 0.01 {
            return;
        }
        let pos = self.page_k.x.max(0.0);
        let n = self.page_count();
        let cy = y0 + h - PAGE_DOT_UP;
        let hover = self.cursor.map(|(cx, cy)| self.hit(cx, cy));
        let mid = x0 + w / 2.0;
        for i in 0..n {
            // (the page that is shown is a short pill, the others small dots; the pill travels with the slide)
            let on = clamp01(1.0 - (pos - i as f32).abs());
            let hot = matches!(&hover, Some(Hit::Page(j)) if *j == i);
            let (hw, hh) = (lerp(2.6, 6.0, on) + if hot { 0.7 } else { 0.0 }, lerp(2.6, 2.9, on) + if hot { 0.7 } else { 0.0 });
            let al = a * (0.38 + 0.62 * on);
            let dx = (i as f32 - (n as f32 - 1.0) / 2.0) * 2.0 * PAGE_DOT_DX;
            gfx::fill_rrect(&mut self.pm, (mid + dx - hw) * s, (cy - hh) * s, 2.0 * hw * s, 2.0 * hh * s, [hh * s; 4], WHITE, al);
        }
        // the arrows, one on each side of the dots, always there: the one that cannot be used is only dimmer, so the row does not
        // jump about from page to page. A faint round plate shows under the one the mouse is on.
        let off = Self::pager_arrow_off(n);
        for (dir, k) in [(-1.0f32, clamp01(pos * 2.0)), (1.0, clamp01((n as f32 - 1.0 - pos) * 2.0))] {
            let al = a * (0.26 + 0.74 * k);
            let hot = k > 0.5 && matches!((dir < 0.0, &hover), (true, Some(Hit::PagePrev)) | (false, Some(Hit::PageNext)));
            let cx = mid + dir * off;
            if hot {
                gfx::fill_rrect(&mut self.pm, (cx - PAGE_ARROW_R) * s, (cy - PAGE_ARROW_R) * s, 2.0 * PAGE_ARROW_R * s, 2.0 * PAGE_ARROW_R * s, [PAGE_ARROW_R * s; 4], self.surf[1], a);
            }
            self.draw_chevron(cx + dir * 0.6, cy, dir, 7.5, if hot { WHITE } else { [174, 174, 178] }, al);
        }
    }

    /// How far the round arrows stand from the middle (the dots are between them).
    fn pager_arrow_off(n: usize) -> f32 {
        (n as f32 - 1.0) * PAGE_DOT_DX + PAGE_ARROW_R + 14.0
    }

    /// A small arrow head, pointing right (`dir` 1) or left (-1).
    fn draw_chevron(&mut self, cx: f32, cy: f32, dir: f32, size: f32, rgb: [u8; 3], a: f32) {
        let s = self.scale;
        let mut pb = tiny_skia::PathBuilder::new();
        pb.move_to((cx - dir * size * 0.28) * s, (cy - size * 0.5) * s);
        pb.line_to((cx + dir * size * 0.28) * s, cy * s);
        pb.line_to((cx - dir * size * 0.28) * s, (cy + size * 0.5) * s);
        if let Some(path) = pb.finish() {
            let mut p = tiny_skia::Paint::default();
            p.set_color_rgba8(rgb[0], rgb[1], rgb[2], (a.clamp(0.0, 1.0) * 255.0) as u8);
            p.anti_alias = true;
            let st = tiny_skia::Stroke { width: 1.9 * s, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&path, &p, &st, Transform::identity(), None);
        }
    }

    /// A small battery and its percentage, ending at `right` (pixels), on the baseline `base`.
    fn draw_battery_chip(&mut self, right: f32, base: f32, level: i32, a: f32) {
        let s = self.scale;
        let level = level.clamp(0, 100);
        let text = format!("{level}%");
        let tw = self.fonts.measure(Weight::Regular, &text, 12.5 * s);
        self.fonts.draw(&mut self.pm, Weight::Regular, &text, right - tw, base, 12.5 * s, [142, 142, 147], a);
        let col = if level <= 10 { [255, 69, 58] } else if level <= 20 { [255, 159, 10] } else { [48, 209, 88] };
        let (bw, bh) = (19.0 * s, 9.0 * s);
        let (bx, by) = (right - tw - 6.0 * s - bw - 2.0 * s, base - 9.0 * s);
        gfx::fill_rrect(&mut self.pm, bx, by, bw, bh, [2.5 * s; 4], [142, 142, 147], a * 0.35);
        gfx::fill_rrect(&mut self.pm, bx + bw + 0.5 * s, by + 2.5 * s, 1.5 * s, bh - 5.0 * s, [0.7 * s; 4], [142, 142, 147], a * 0.6);
        let fw = ((bw - 2.0 * s) * level as f32 / 100.0).max(2.0 * s);
        gfx::fill_rrect(&mut self.pm, bx + 1.0 * s, by + 1.0 * s, fw, bh - 2.0 * s, [1.6 * s; 4], col, a);
    }

    /// A logo in a badge of `size`: a circle (round / glyph), or a rounded square (`sq_radius`). No logo: the first letter on a coloured disc.
    fn draw_icon(&mut self, icon: Option<&Icon>, name: &str, x: f32, y: f32, size: f32, sq_radius: f32, alpha: f32) {
        let s = self.scale;
        match icon {
            Some(i) if i.shape == Shape::Glyph => {
                gfx::fill_rrect(&mut self.pm, x * s, y * s, size * s, size * s, [size / 2.0 * s; 4], self.surf[2], alpha);
                let g = size * 0.62;
                gfx::draw_art(&mut self.pm, &i.pm, (x + (size - g) / 2.0) * s, (y + (size - g) / 2.0) * s, g * s, 0.0, alpha);
            }
            Some(i) if i.shape == Shape::Round => gfx::draw_art(&mut self.pm, &i.pm, x * s, y * s, size * s, size / 2.0 * s, alpha),
            Some(i) => gfx::draw_art(&mut self.pm, &i.pm, x * s, y * s, size * s, sq_radius * s, alpha),
            None => {
                let mut hue = 0u32;
                for ch in name.chars() {
                    hue = (hue * 31 + ch as u32) % 360;
                }
                let h = hue as f32;
                gfx::fill_gradient_circle(&mut self.pm, x * s, y * s, size * s, gfx::hsl(h, 80.0, 62.0), gfx::hsl(h + 28.0, 75.0, 45.0), alpha);
                if let Some(c) = name.chars().next() {
                    let letter = c.to_uppercase().to_string();
                    let px = size * 0.476 * s; // 20px in a 42px badge
                    let w = self.fonts.measure(Weight::Bold, &letter, px);
                    self.fonts.draw(&mut self.pm, Weight::Bold, &letter, (x + size / 2.0) * s - w / 2.0, (y + size / 2.0) * s + px * 0.36, px, WHITE, alpha);
                }
            }
        }
    }

    fn draw_bubble(&mut self) {
        let s = self.scale;
        let k = self.bubble_k.x;
        let (bx, by, bw, bh) = self.bubble_rect();
        let notch = self.y.x < 4.0;
        // it pinches off the pill: starts hidden inside it and slides out
        let (px, _, pw, _) = self.pill_rect();
        let from = px + pw - bw;
        let x = lerp(from, bx, clamp01(k));
        let r = if notch { [0.0, 0.0, bw / 2.0 * s, bw / 2.0 * s] } else { [bw / 2.0 * s; 4] };
        let scale_k = clamp01(k * 1.4);
        let (cw, ch) = (bw * scale_k, bh * scale_k);
        self.paint_body((x + (bw - cw) / 2.0) * s, by * s + (if notch { 0.0 } else { (bh - ch) / 2.0 * s }), cw * s, ch * s, if notch { [0.0, 0.0, cw / 2.0 * s, cw / 2.0 * s] } else { [cw / 2.0 * s; 4] }, 1.0);
        let _ = r;
        let a = smooth((k - 0.55) / 0.45);
        if a > 0.01 {
            let (icon, count) = match self.bubble.as_ref().or(self.bubble_exit.as_ref()) {
                Some(b) => (b.n.icon.clone(), b.n.count),
                None => (None, 0),
            };
            let isz = if notch { 18.0 } else { 30.0 };
            let (ix, iy) = (x + (bw - isz) / 2.0, by + (bh - isz) / 2.0 - if notch { 1.0 } else { 0.0 });
            let nm = self.bubble.as_ref().or(self.bubble_exit.as_ref()).map(|b| b.n.app.clone()).unwrap_or_default();
            let sq = if notch { 5.0 } else { 9.0 };
            self.draw_icon(icon.as_deref(), &nm, ix, iy, isz, sq, a);
            if count > 1 {
                let label = if count > 9 { "9+".to_string() } else { count.to_string() };
                let (rx, ry) = (ix + isz - 8.0, iy - 6.0);
                gfx::fill_rrect(&mut self.pm, rx * s, ry * s, 17.0 * s, 17.0 * s, [8.5 * s; 4], [255, 69, 58], a);
                let tw = self.fonts.measure(Weight::Semibold, &label, 11.0 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &label, (rx + 8.5) * s - tw / 2.0, (ry + 12.5) * s, 11.0 * s, WHITE, a);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_card(&mut self, x0: f32, y0: f32, w: f32, h: f32, a: f32, name: &str, title: &str, body: &str, icon: Option<&Icon>, count: u32, lines: &[String]) {
        if a <= 0.01 {
            return;
        }
        let s = self.scale;
        self.draw_icon(icon, name, x0 + 16.0, y0 + 14.0, 42.0, 11.0, a);
        let tx = x0 + 71.0;
        let label = if count > 1 { format!("+{}", count - 1) } else { "now".to_string() };
        let lw = self.fonts.measure(Weight::Regular, &label, 12.0 * s);
        // the text column ends where the "now" label begins (the two sit side by side, 13px apart)
        let max_w = (x0 + w - 20.0 - 13.0) - tx - lw / s;
        let title = self.fonts.fit(Weight::Semibold, title, 15.0 * s, max_w * s);
        let body = self.fonts.fit(Weight::Regular, body, 13.0 * s, max_w * s);
        self.fonts.draw(&mut self.pm, Weight::Semibold, &title, tx * s, (y0 + 32.0) * s, 15.0 * s, WHITE, a);
        if lines.len() > 1 && h > 78.0 {
            for (i, l) in lines.iter().enumerate() {
                self.fonts.draw(&mut self.pm, Weight::Regular, l, tx * s, (y0 + 51.0 + 17.0 * i as f32) * s, 13.0 * s, [142, 142, 147], a);
            }
        } else {
            self.fonts.draw(&mut self.pm, Weight::Regular, &body, tx * s, (y0 + 51.0) * s, 13.0 * s, [142, 142, 147], a);
        }
        self.fonts.draw(&mut self.pm, Weight::Regular, &label, (x0 + w - 20.0) * s - lw, (y0 + 27.0) * s, 12.0 * s, [99, 99, 102], a);
    }

    /// The slim status pill: icon and name on the left, On / Off (or the battery level) on the right.
    fn draw_status(&mut self, x0: f32, y0: f32, w: f32, h: f32, a: f32, st: &StatusData) {
        let s = self.scale;
        let cy = y0 + h / 2.0;
        let pop = clamp01((self.t - self.status_since) / 0.45);
        const GRAY: [u8; 3] = [142, 142, 147];
        match st {
            StatusData::Sys { key, on } => {
                let (label, color) = crate::sysicons::info(key);
                let col = if *on { color } else { GRAY };
                crate::sysicons::draw(&mut self.pm, key, (x0 + 31.0) * s, cy * s, 22.0 * s, col, a, *on, pop);
                self.fonts.draw(&mut self.pm, Weight::Semibold, label, (x0 + 52.0) * s, (cy + 5.4) * s, 15.0 * s, WHITE, a);
                let t = match (key.as_str(), *on) {
                    ("microphone", false) => "Muted",
                    (_, true) => "On",
                    _ => "Off",
                };
                let tw = self.fonts.measure(Weight::Semibold, t, 14.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, t, (x0 + w - 22.0) * s - tw, (cy + 5.2) * s, 14.5 * s, if *on { color } else { GRAY }, a);
            }
            StatusData::Device { name, kind, connected, battery } => {
                // like the iPhone's "connected" card: the device's picture, its name, and what happened
                let x = pop.clamp(0.0, 1.0) - 1.0;
                let grow = 0.55 + 0.45 * (1.0 + 2.70158 * x * x * x + 1.70158 * x * x);
                // it floats: it rises and sinks slowly, and its shadow and glow breathe with it
                let lift = 0.5 + 0.5 * (self.t_real * 2.6).sin();
                crate::deviceicons::draw_floating(&mut self.pm, *kind, (x0 + 31.0) * s, (cy - 0.5) * s, 36.0 * grow * s, a * pop.clamp(0.0, 1.0).sqrt(), lift);
                let max_w = (w - 58.0 - 18.0).max(40.0);
                let n = self.fonts.fit(Weight::Semibold, name, 15.5 * s, max_w * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &n, (x0 + 58.0) * s, (cy - 1.5) * s, 15.0 * s, WHITE, a);
                let (txt, col) = if *connected { ("Connected", [48, 209, 88]) } else { ("Disconnected", GRAY) };
                self.fonts.draw(&mut self.pm, Weight::Regular, txt, (x0 + 58.0) * s, (cy + 15.5) * s, 12.5 * s, col, a);
                if let (true, Some(level)) = (*connected, *battery) {
                    self.draw_battery_chip((x0 + w - 22.0) * s, (cy + 15.5) * s, level, a);
                }
            }
            StatusData::Song { title, artist } => {
                // the cover, and under the title who sings
                let x = pop.clamp(0.0, 1.0) - 1.0;
                let grow = 0.7 + 0.3 * (1.0 + 2.70158 * x * x * x + 1.70158 * x * x);
                let sz = 38.0 * grow;
                let (ax, ay) = (x0 + 14.0 + (38.0 - sz) / 2.0, cy - sz / 2.0);
                match &self.art {
                    Some(art) => gfx::draw_art(&mut self.pm, &art.pm, ax * s, ay * s, sz * s, 9.0 * s, a * pop.clamp(0.0, 1.0).sqrt()),
                    None => gfx::fill_rrect(&mut self.pm, ax * s, ay * s, sz * s, sz * s, [9.0 * s; 4], self.surf[1], a),
                }
                let max_w = (w - 64.0 - 18.0).max(40.0);
                let t = self.fonts.fit(Weight::Semibold, title, 15.0 * s, max_w * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &t, (x0 + 64.0) * s, (cy - 1.5) * s, 15.0 * s, WHITE, a);
                let ar = self.fonts.fit(Weight::Regular, artist, 12.5 * s, max_w * s);
                self.fonts.draw(&mut self.pm, Weight::Regular, &ar, (x0 + 64.0) * s, (cy + 15.5) * s, 12.5 * s, GRAY, a);
            }
            StatusData::Copied { kind } => {
                let (label, color) = crate::sysicons::info("clipboard");
                crate::sysicons::draw(&mut self.pm, "clipboard", (x0 + 31.0) * s, cy * s, 22.0 * s, color, a, true, pop);
                self.fonts.draw(&mut self.pm, Weight::Semibold, label, (x0 + 52.0) * s, (cy + 5.4) * s, 15.0 * s, WHITE, a);
                let tw = self.fonts.measure(Weight::Semibold, kind, 14.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, kind, (x0 + w - 22.0) * s - tw, (cy + 5.2) * s, 14.5 * s, GRAY, a);
            }
            StatusData::Privacy { kind, app } => {
                let key = if kind == "camera" { "camera" } else { "microphone" };
                let (label, col) = crate::sysicons::info(key);
                // (a soft glow behind the icon, and the icon itself: a microphone, or a camera)
                let r = 15.0 * (0.55 + 0.45 * pop);
                gfx::fill_rrect(&mut self.pm, (x0 + 31.0 - r) * s, (cy - r) * s, 2.0 * r * s, 2.0 * r * s, [r * s; 4], col, a * 0.16);
                crate::sysicons::draw(&mut self.pm, key, (x0 + 31.0) * s, cy * s, 22.0 * s, col, a, true, pop);
                self.fonts.draw(&mut self.pm, Weight::Semibold, label, (x0 + 52.0) * s, (cy + 5.4) * s, 15.0 * s, WHITE, a);
                let lw = self.fonts.measure(Weight::Semibold, label, 15.0 * s) / s;
                let max_w = (w - 52.0 - lw - 22.0 - 14.0).max(30.0);
                let t = self.fonts.fit(Weight::Semibold, app, 14.5 * s, max_w * s);
                let tw = self.fonts.measure(Weight::Semibold, &t, 14.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &t, (x0 + w - 22.0) * s - tw, (cy + 5.2) * s, 14.5 * s, GRAY, a);
            }
            StatusData::Download { name, bytes, done } => {
                let (icon, col) = if *done { ("check", [48u8, 209, 88]) } else { ("download", [10u8, 132, 255]) };
                crate::sysicons::draw(&mut self.pm, icon, (x0 + 31.0) * s, (cy - 0.5) * s, 24.0 * s, col, a, true, pop);
                let max_w = (w - 58.0 - 18.0).max(40.0);
                let n = self.fonts.fit(Weight::Semibold, name, 15.5 * s, max_w * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &n, (x0 + 58.0) * s, (cy - 1.5) * s, 15.0 * s, WHITE, a);
                let size = crate::watchlogic::fmt_bytes(*bytes);
                if *done {
                    self.fonts.draw(&mut self.pm, Weight::Regular, "Downloaded", (x0 + 58.0) * s, (cy + 15.5) * s, 12.5 * s, [48, 209, 88], a);
                    let tw = self.fonts.measure(Weight::Regular, &size, 12.5 * s);
                    self.fonts.draw(&mut self.pm, Weight::Regular, &size, (x0 + w - 22.0) * s - tw, (cy + 15.5) * s, 12.5 * s, GRAY, a);
                } else {
                    let txt = format!("{size} - downloading");
                    self.fonts.draw(&mut self.pm, Weight::Regular, &txt, (x0 + 58.0) * s, (cy + 15.5) * s, 12.5 * s, GRAY, a);
                    // the total size is not known: no percentage, a light that runs along a track
                    let tw = self.fonts.measure(Weight::Regular, &txt, 12.5 * s) / s;
                    let bx = x0 + 58.0 + tw + 12.0;
                    let bw = (x0 + w - 22.0) - bx;
                    if bw > 24.0 {
                        let (by, bh) = (cy + 11.3, 3.6);
                        gfx::fill_rrect(&mut self.pm, bx * s, by * s, bw * s, bh * s, [bh / 2.0 * s; 4], self.surf[3], a);
                        let seg = bw * 0.38;
                        let hx = bx + (bw + seg) * (self.t_real * 0.9).fract() - seg;
                        let (l, r) = (hx.max(bx), (hx + seg).min(bx + bw));
                        if r > l {
                            gfx::fill_rrect(&mut self.pm, l * s, by * s, (r - l) * s, bh * s, [bh / 2.0 * s; 4], [10, 132, 255], a);
                        }
                    }
                }
            }
            StatusData::Sleep => {
                let col = [125, 122, 255];
                crate::sysicons::draw(&mut self.pm, "dnd", (x0 + 31.0) * s, cy * s, 22.0 * s, col, a, true, pop);
                self.fonts.draw(&mut self.pm, Weight::Semibold, "Sleep timer", (x0 + 52.0) * s, (cy + 5.4) * s, 15.0 * s, WHITE, a);
                let t = "Music stopped";
                let tw = self.fonts.measure(Weight::Semibold, t, 14.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, t, (x0 + w - 22.0) * s - tw, (cy + 5.2) * s, 14.5 * s, [142, 142, 147], a);
            }
            StatusData::Timer { text, done } => {
                let col = if *done { [255, 159, 10] } else { [10, 132, 255] };
                // a clock: a ring, and two hands (the minute hand turns while the pill pops in)
                let (cx, ccy, r) = ((x0 + 31.0) * s, cy * s, 10.5 * s);
                if let Some(path) = gfx::rrect(cx - r, ccy - r, 2.0 * r, 2.0 * r, [r; 4]) {
                    let mut p = tiny_skia::Paint::default();
                    p.set_color_rgba8(col[0], col[1], col[2], (a * 255.0) as u8);
                    p.anti_alias = true;
                    let st = tiny_skia::Stroke { width: 2.2 * s, ..Default::default() };
                    self.pm.stroke_path(&path, &p, &st, Transform::identity(), None);
                    let ang = (-90.0f32 + 270.0 * (1.0 - pop.clamp(0.0, 1.0))).to_radians();
                    let mut hands = tiny_skia::PathBuilder::new();
                    hands.move_to(cx + r * 0.62 * ang.cos(), ccy + r * 0.62 * ang.sin());
                    hands.line_to(cx, ccy);
                    hands.line_to(cx + r * 0.42, ccy);
                    if let Some(h) = hands.finish() {
                        let hst = tiny_skia::Stroke { width: 2.0 * s, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
                        self.pm.stroke_path(&h, &p, &hst, Transform::identity(), None);
                    }
                }
                self.fonts.draw(&mut self.pm, Weight::Semibold, "Timer", (x0 + 52.0) * s, (cy + 5.4) * s, 15.0 * s, WHITE, a);
                let tw = self.fonts.measure(Weight::Semibold, text, 14.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, text, (x0 + w - 22.0) * s - tw, (cy + 5.2) * s, 14.5 * s, if *done { col } else { GRAY }, a);
            }
            StatusData::Volume { level, muted } => {
                let ic = gfx::icons();
                let (ix, iy) = ((x0 + 31.0) * s, cy * s);
                let on = !*muted && *level > 0;
                gfx::fill_icon(&mut self.pm, &ic.speaker, ix, iy, 20.0 * s, false, if on { WHITE } else { GRAY }, a);
                if on {
                    gfx::stroke_icon(&mut self.pm, &ic.waves, ix, iy, 20.0 * s, 1.7, WHITE, a * if *level > 50 { 1.0 } else { 0.55 });
                }
                let label = if *muted { "Muted".to_string() } else { format!("{}%", level) };
                let lw = self.fonts.measure(Weight::Semibold, &label, 14.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &label, (x0 + w - 22.0) * s - lw, (cy + 5.2) * s, 14.5 * s, GRAY, a);
                // the bar between the icon and the number
                let (bx, bw, bh) = (x0 + 56.0, w - 56.0 - 22.0 - 52.0, 7.0);
                gfx::fill_rrect(&mut self.pm, bx * s, (cy - bh / 2.0) * s, bw * s, bh * s, [bh / 2.0 * s; 4], self.surf[1], a);
                let fw = if *muted { 0.0 } else { (bw * (*level as f32 / 100.0).clamp(0.0, 1.0)).max(bh * 0.5) };
                if fw > 0.0 {
                    gfx::fill_rrect(&mut self.pm, bx * s, (cy - bh / 2.0) * s, fw * s, bh * s, [bh / 2.0 * s; 4], WHITE, a);
                }
            }
            StatusData::Battery { label, level, charging, low } => {
                let green = [48, 209, 88];
                let red = [255, 69, 58];
                let mut lx = x0 + 22.0;
                if *charging && !*low {
                    crate::sysicons::draw(&mut self.pm, "bolt", (lx + 8.0) * s, cy * s, 18.0 * s, green, a, true, pop);
                    lx += 22.0;
                }
                let fill = if *low { red } else if *charging { green } else { WHITE };
                self.fonts.draw(&mut self.pm, Weight::Semibold, label, lx * s, (cy + 5.4) * s, 15.0 * s, if *low { red } else { WHITE }, a);
                let pct = format!("{}%", level);
                let pw = self.fonts.measure(Weight::Semibold, &pct, 14.5 * s);
                let right = x0 + w - 22.0;
                self.fonts.draw(&mut self.pm, Weight::Semibold, &pct, right * s - pw, (cy + 5.2) * s, 14.5 * s, GRAY, a);
                // the battery: outline, level, cap
                let (bw, bh) = (28.0, 14.0);
                let bx = right - pw / s - 10.0 - bw - 2.5;
                let body = self.body();
                let by = cy - bh / 2.0;
                gfx::fill_rrect(&mut self.pm, bx * s, by * s, bw * s, bh * s, [4.2 * s; 4], [99, 99, 102], a);
                gfx::fill_rrect(&mut self.pm, (bx + 1.4) * s, (by + 1.4) * s, (bw - 2.8) * s, (bh - 2.8) * s, [3.0 * s; 4], body, a);
                let fw = ((bw - 4.6) * (*level as f32 / 100.0).clamp(0.0, 1.0)).max(2.0);
                gfx::fill_rrect(&mut self.pm, (bx + 2.3) * s, (by + 2.3) * s, fw * s, (bh - 4.6) * s, [2.2 * s; 4], fill, a);
                gfx::fill_rrect(&mut self.pm, (bx + bw + 1.0) * s, (cy - 2.5) * s, 2.2 * s, 5.0 * s, [1.1 * s; 4], [99, 99, 102], a);
            }
        }
        let _ = h;
    }

    /// The home view (nothing is playing): the date and the latest notifications.




    /// What colour a kind of file gets.
    fn shelf_colour(it: &ShelfItem) -> [u8; 3] {
        if it.dir {
            return [255, 204, 0];
        }
        match it.ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "heic" | "avif" | "tif" | "tiff" => [48, 209, 88],
            "pdf" | "doc" | "docx" | "txt" | "rtf" | "md" | "odt" | "pages" => [10, 132, 255],
            "xls" | "xlsx" | "csv" | "ods" | "numbers" => [52, 199, 89],
            "ppt" | "pptx" | "key" | "odp" => [255, 159, 10],
            "zip" | "rar" | "7z" | "tar" | "gz" | "iso" => [255, 159, 10],
            "mp3" | "wav" | "flac" | "m4a" | "ogg" | "mp4" | "mkv" | "mov" | "avi" | "webm" => [255, 69, 58],
            "rs" | "py" | "js" | "ts" | "html" | "css" | "json" | "c" | "cpp" | "h" | "java" | "go" | "sh" | "bat" | "ps1" | "exe" | "msi" => [191, 90, 242],
            _ => [142, 142, 147],
        }
    }

    fn draw_shelf(&mut self, x0: f32, y0: f32, w: f32, h: f32, a: f32) {
        let s = self.scale;
        const GRAY: [u8; 3] = [142, 142, 147];
        let hover = self.cursor.map(|(cx, cy)| self.hit(cx, cy));
        let dy = self.shelf_dy(h);
        // header: no title (the page says what it is); only how many files, in the middle, and "Clear" at the right
        let sub = match (self.shelf.len(), self.shelf_dragging) {
            (_, true) => "Drop to keep".to_string(),
            (0, _) => String::new(),
            (1, _) => "1 file".to_string(),
            (n, _) => format!("{n} files"),
        };
        if !sub.is_empty() {
            let subw = self.fonts.measure(Weight::Regular, &sub, 12.5 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, &sub, (x0 + w / 2.0) * s - subw / 2.0, (y0 + 30.0) * s, 12.5 * s, if self.shelf_dragging { [255, 149, 0] } else { GRAY }, a);
        }
        if !self.shelf.is_empty() {
            let cw = self.fonts.measure(Weight::Regular, "Clear", 12.5 * s);
            let hot = matches!(hover, Some(Hit::ShelfClear));
            self.fonts.draw(&mut self.pm, Weight::Regular, "Clear", (x0 + w - 30.0) * s - cw, (y0 + 30.0) * s, 12.5 * s, if hot { WHITE } else { GRAY }, a);
        }
        if self.shelf.is_empty() {
            let t = if self.shelf_dragging { "Drop them here" } else { "Nothing on the shelf" };
            let tw = self.fonts.measure(Weight::Semibold, t, 15.0 * s);
            // (in the middle of the room between the header and the pager)
            let mid = 46.0 + (h - 26.0 - 46.0) / 2.0;
            // (it comes in a moment after the page: it rises a little and fades in)
            let k = clamp01((self.t - self.shelf_since - 0.12) / 0.4);
            let (a, mid) = (a * clamp01(k * 1.8), mid + (1.0 - k).powi(3) * 8.0);
            self.fonts.draw(&mut self.pm, Weight::Semibold, t, (x0 + w / 2.0) * s - tw / 2.0, (y0 + mid - 7.0) * s, 15.0 * s, WHITE, a);
            let u = if self.shelf_dragging { "They stay here until you drag them out" } else { "Drag files onto the island to keep them here" };
            let uw = self.fonts.measure(Weight::Regular, u, 12.5 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, u, (x0 + w / 2.0) * s - uw / 2.0, (y0 + mid + 13.0) * s, 12.5 * s, GRAY, a);
        }
        let hov_i = match hover {
            Some(Hit::ShelfItem(i)) | Some(Hit::ShelfRemove(i)) => Some(i),
            _ => None,
        };
        for i in 0..self.shelf.len().min(SHELF_MAX) {
            let (cx, cy) = (x0 + (w - 380.0).max(0.0) / 2.0 + SHELF_X + (i % 4) as f32 * SHELF_DX, y0 + dy + SHELF_Y + (i / 4) as f32 * SHELF_DY);
            let it = self.shelf[i].clone();
            // (each thing rises into its place and fades in, one after the other; one that is put there now comes in alone)
            let start = (self.shelf_since + 0.12 + 0.05 * i as f32).max(it.born);
            let u = clamp01((self.t - start) / 0.4);
            let (a, cy) = (a * clamp01(u * 1.8), cy + (1.0 - u).powi(3) * 10.0);
            let hot = hov_i == Some(i);
            gfx::fill_rrect(&mut self.pm, cx * s, cy * s, SHELF_CW * s, SHELF_CH * s, [14.0 * s; 4], self.surf[if hot { 1 } else { 0 }], a);
            // the page: its colour says what kind of file it is, the letters say which
            let col = Self::shelf_colour(&it);
            let (px, py, pw, ph) = (cx + SHELF_CW / 2.0 - 15.0, cy + 9.0, 30.0, 36.0);
            if it.dir {
                // a folder: a darker back with its tab, and a lighter front
                let dark = [(col[0] as f32 * 0.72) as u8, (col[1] as f32 * 0.72) as u8, (col[2] as f32 * 0.72) as u8];
                gfx::fill_rrect(&mut self.pm, (px - 3.0) * s, (py + 4.0) * s, 15.0 * s, 9.0 * s, [3.0 * s, 3.0 * s, 0.0, 0.0], dark, a);
                gfx::fill_rrect(&mut self.pm, (px - 3.0) * s, (py + 8.0) * s, (pw + 6.0) * s, (ph - 11.0) * s, [4.0 * s; 4], dark, a);
                gfx::fill_rrect(&mut self.pm, (px - 3.0) * s, (py + 12.0) * s, (pw + 6.0) * s, (ph - 15.0) * s, [4.0 * s; 4], col, a);
            } else if let Some(th) = self.shelf_thumbs.get(&it.path) {
                // an image: its own small picture, in place of the page
                gfx::draw_art(&mut self.pm, th, (cx + SHELF_CW / 2.0 - 21.0) * s, (cy + 7.0) * s, 42.0 * s, 8.0 * s, a);
            } else {
                // a sheet of paper with its corner folded, and a coloured band with the letters of the kind of file
                let (px, py, pw, ph) = (px + 1.0, py - 1.0, pw - 2.0, ph + 2.0);
                gfx::fill_page(&mut self.pm, px * s, py * s, pw * s, ph * s, 4.0 * s, 9.0 * s, [238, 238, 243], a);
                gfx::fill_fold(&mut self.pm, px * s, py * s, pw * s, 9.0 * s, [188, 188, 197], a);
                let label: String = it.ext.chars().take(4).collect::<String>().to_uppercase();
                let label = if label.is_empty() { "FILE".to_string() } else { label };
                let px_size = if label.chars().count() > 3 { 8.0 } else { 9.0 };
                gfx::fill_rrect(&mut self.pm, (px - 4.0) * s, (py + ph - 18.0) * s, (pw + 8.0) * s, 12.0 * s, [3.0 * s; 4], col, a);
                let lw = self.fonts.measure(Weight::Semibold, &label, px_size * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &label, (px + pw / 2.0) * s - lw / 2.0, (py + ph - 9.0 + px_size * 0.36 - 0.5) * s, px_size * s, [255, 255, 255], a);
            }
            let name = self.fonts.fit(Weight::Regular, &it.name, 11.0 * s, (SHELF_CW - 12.0) * s);
            let nw = self.fonts.measure(Weight::Regular, &name, 11.0 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, &name, (cx + SHELF_CW / 2.0) * s - nw / 2.0, (cy + SHELF_CH - 11.0) * s, 11.0 * s, if hot { WHITE } else { [200, 200, 205] }, a);
            if hot {
                let on = matches!(hover, Some(Hit::ShelfRemove(_)));
                gfx::fill_rrect(&mut self.pm, (cx + SHELF_CW - 18.0) * s, (cy + 2.0) * s, 16.0 * s, 16.0 * s, [8.0 * s; 4], if on { [255, 69, 58] } else { [99, 99, 102] }, a);
                let xw = self.fonts.measure(Weight::Semibold, "x", 11.0 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, "x", (cx + SHELF_CW - 10.0) * s - xw / 2.0, (cy + 13.2) * s, 11.0 * s, WHITE, a);
            }
        }
        if self.shelf_dragging {
            // a dashed line around the whole place: this is where it goes
            if let Some(path) = gfx::rrect((x0 + 8.0) * s, (y0 + 42.0) * s, (w - 16.0) * s, (h - 50.0) * s, [18.0 * s; 4]) {
                let mut p = tiny_skia::Paint::default();
                p.set_color_rgba8(255, 149, 0, (a * 0.9 * 255.0) as u8);
                p.anti_alias = true;
                let mut st = tiny_skia::Stroke { width: 2.0 * s, ..Default::default() };
                st.dash = tiny_skia::StrokeDash::new(vec![7.0 * s, 6.0 * s], 0.0);
                self.pm.stroke_path(&path, &p, &st, Transform::identity(), None);
            }
        }
    }

    fn draw_home(&mut self, x0: f32, y0: f32, w: f32, h: f32, a: f32) {
        let s = self.scale;
        const GRAY: [u8; 3] = [142, 142, 147];
        let _ = h;
        let rows = self.log.len().min(3);
        if rows == 0 {
            // the empty view comes in softly after the rows have gone
            let k = smooth((self.t - self.empty_since) / 0.45);
            let a = a * k;
            let y0 = y0 + (1.0 - k) * 8.0;
            let t = "All quiet";
            let tw = self.fonts.measure(Weight::Semibold, t, 15.5 * s);
            self.fonts.draw(&mut self.pm, Weight::Semibold, t, (x0 + w / 2.0) * s - tw / 2.0, (y0 + 52.0) * s, 15.5 * s, WHITE, a);
            let sub = if self.clock.is_empty() { "No notifications".to_string() } else { format!("No notifications - {}", self.clock) };
            let sub = self.fonts.fit(Weight::Regular, &sub, 12.5 * s, (w - 36.0) * s);
            let sw = self.fonts.measure(Weight::Regular, &sub, 12.5 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, &sub, (x0 + w / 2.0) * s - sw / 2.0, (y0 + 73.0) * s, 12.5 * s, GRAY, a);
            return;
        }
        // header: the date on the left, "Clear" on the right
        let date = self.fonts.fit(Weight::Regular, &self.clock.clone(), 13.0 * s, (w - 110.0) * s);
        self.fonts.draw(&mut self.pm, Weight::Regular, &date, (x0 + 22.0) * s, (y0 + 32.0) * s, 13.0 * s, GRAY, a);
        let clear_hover = self.cursor.map(|(cx, cy)| matches!(self.hit(cx, cy), Hit::HomeClear)).unwrap_or(false);
        let cw = self.fonts.measure(Weight::Regular, "Clear", 12.5 * s);
        // while the list leaves, the word "Clear" fades with it
        let clear_a = a * (1.0 - self.clear_progress(0));
        self.fonts.draw(&mut self.pm, Weight::Regular, "Clear", (x0 + w - 22.0) * s - cw, (y0 + 32.0) * s, 12.5 * s, if clear_hover { WHITE } else { GRAY }, clear_a);
        let hov_row = self.cursor.and_then(|(cx, cy)| match self.hit(cx, cy) {
            Hit::HomeRow(i) | Hit::HomePin(i) => Some(i),
            _ => None,
        });
        let hov_pin = self.cursor.and_then(|(cx, cy)| if let Hit::HomePin(i) = self.hit(cx, cy) { Some(i) } else { None });
        for i in 0..rows {
            // a row being cleared swipes to the right, faster and faster, and fades; the island's edge cuts it off
            let gone = self.clear_progress(i);
            let (x0, a) = (x0 + 150.0 * gone * gone * gone, a * (1.0 - smooth((gone - 0.1) / 0.9)));
            if a <= 0.004 {
                continue;
            }
            let top = y0 + 50.0 + 44.0 * i as f32;
            if hov_row == Some(i) && self.clear_anim.is_none() {
                gfx::fill_rrect(&mut self.pm, (x0 + 10.0) * s, top * s, (w - 20.0) * s, 42.0 * s, [14.0 * s; 4], self.surf[0], a);
            }
            let (name, title, body, icon, at, pinned) = {
                let e = &self.log[i];
                (if e.n.app.is_empty() { e.n.title.clone() } else { e.n.app.clone() }, e.n.title.clone(), e.n.body.clone(), e.n.icon.clone(), e.at, e.pinned)
            };
            self.draw_icon(icon.as_deref(), &name, x0 + 20.0, top + 7.0, 28.0, 8.0, a);
            let secs = at.elapsed().as_secs();
            let ago = if secs < 45 { "now".to_string() } else if secs < 3600 { format!("{}m", (secs / 60).max(1)) } else if secs < 86400 { format!("{}h", secs / 3600) } else { format!("{}d", secs / 86400) };
            let aw = self.fonts.measure(Weight::Regular, &ago, 12.0 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, &ago, (x0 + w - 22.0 - 20.0) * s - aw, (top + 18.0) * s, 12.0 * s, [99, 99, 102], a);
            // the pin: orange when it is pinned, a grey outline of it while the mouse is on the row
            {
                let col = if pinned { [255, 149, 0] } else if hov_pin == Some(i) { WHITE } else { [125, 125, 130] };
                let pa = a;
                let (px, py) = (x0 + w - 26.0, top + 22.0);
                gfx::fill_rrect(&mut self.pm, (px - 4.0) * s, (py - 7.0) * s, 8.0 * s, 3.0 * s, [1.2 * s; 4], col, pa);
                gfx::fill_rrect(&mut self.pm, (px - 2.8) * s, (py - 4.5) * s, 5.6 * s, 6.0 * s, [1.8 * s; 4], col, pa);
                gfx::fill_rrect(&mut self.pm, (px - 0.6) * s, (py + 1.0) * s, 1.2 * s, 5.5 * s, [0.6 * s; 4], col, pa);
            }
            let max_w = (w - 20.0 - 58.0 - 18.0 - 20.0) - aw / s - 10.0;
            let t = self.fonts.fit(Weight::Semibold, &title, 13.5 * s, max_w * s);
            let b = self.fonts.fit(Weight::Regular, &body, 12.0 * s, max_w * s);
            self.fonts.draw(&mut self.pm, Weight::Semibold, &t, (x0 + 58.0) * s, (top + 18.0) * s, 13.5 * s, WHITE, a);
            self.fonts.draw(&mut self.pm, Weight::Regular, &b, (x0 + 58.0) * s, (top + 34.0) * s, 12.0 * s, GRAY, a);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn eq(&mut self, x: f32, bottom: f32, bw: f32, gap: f32, height: f32, n: usize, alpha: f32, playing: bool) {
        let base = if self.cfg.accent_eq { self.accent } else { WHITE };
        let (hue, sat) = hue_sat(base);
        let accent2 = gfx::hsl(hue + 42.0, sat.max(55.0), 68.0);
        if alpha <= 0.01 {
            return;
        }
        let s = self.scale;
        let live = if self.cfg.real_eq && self.t_real - self.eq_live_at < 0.6 { self.eq_live } else { None };
        for i in 0..n {
            let speed = [5.2, 7.4, 4.1, 6.3, 5.7, 8.1, 4.6][i % 7];
            let phase = [0.0, 1.7, 0.6, 2.4, 3.1, 0.9, 2.0][i % 7];
            let level = match live {
                // the sound itself: seven bands; the small equalizer has four bars, each the louder of two bands
                Some(l) if playing => {
                    let v = if n >= 7 { l[i % 7] } else { [l[0].max(l[1]), l[2].max(l[3]), l[4].max(l[5]), l[6]][i % 4] };
                    0.16 + 0.84 * v
                }
                _ if playing => 0.22 + 0.78 * (0.5 + 0.5 * (self.t_real * speed + phase).sin()),
                _ => 0.22,
            };
            let bh = (height * level).max(2.5);
            // the 7-bar equalizer fades from the accent (first bar) to the second accent (last bar); the small one is a single colour
            let accent = if n >= 7 {
                let f = 1.0 - i as f32 / (n - 1) as f32;
                let m = |a: u8, b: u8| (a as f32 * f + b as f32 * (1.0 - f)).round() as u8;
                [m(base[0], accent2[0]), m(base[1], accent2[1]), m(base[2], accent2[2])]
            } else {
                base
            };
            gfx::fill_rrect(&mut self.pm, (x + i as f32 * (bw + gap)) * s, (bottom - bh) * s, bw * s, bh * s, [bw * 0.5 * s; 4], accent, alpha);
        }
    }

    fn draw_open(&mut self, x0: f32, y0: f32, w: f32, h: f32, a: f32) {
        let s = self.scale;
        let lay = self.open_layout();
        let k = self.lyr_k.x; // 0 = the player, 1 = the lyrics
        // an element appears once the bottom edge of the (still growing) island has passed it
        let reach = |y: f32| smooth((h - y) / 18.0);
        let dy = (1.0 - a) * 4.0; // the content drifts up into place while it fades in
        const GRAY: [u8; 3] = [142, 142, 147];

        // the things in the player come in one after the other (the clock starts when it opens): the words slide in, the bars fill, the buttons pop
        let tc = self.open_clock;
        let ease = |d: f32, dur: f32| {
            let u = clamp01((tc - d) / dur);
            1.0 - (1.0 - u).powi(3)
        };
        let pop = |d: f32, dur: f32| {
            let u = clamp01((tc - d) / dur);
            let c = 1.9;
            1.0 + (c + 1.0) * (u - 1.0).powi(3) + c * (u - 1.0).powi(2)
        };
        let left = x0 + lerp(104.0, 82.0, k);
        let max_w = (x0 + w - 26.0 - 44.0) - left;
        let (tpx, apx) = (lerp(17.0, 14.5, k), lerp(15.0, 12.0, k));
        let title = self.fonts.fit(Weight::Semibold, &self.media.title, tpx * s, max_w * s);
        let artist = self.fonts.fit(Weight::Regular, &self.media.artist, apx * s, max_w * s);
        let (t_in, a_in) = (ease(0.10, 0.45), ease(0.16, 0.45));
        // a new song: the old words slide out to the left, the new ones come in from the right
        let sg = clamp01((self.t - self.song_t) / 0.5);
        let sge = 1.0 - (1.0 - sg).powi(3);
        if sg < 1.0 && !self.prev_text.0.is_empty() {
            let (pt, pa) = (self.fonts.fit(Weight::Semibold, &self.prev_text.0, tpx * s, max_w * s), self.fonts.fit(Weight::Regular, &self.prev_text.1, apx * s, max_w * s));
            let fo = a * clamp01(1.0 - sg * 3.2);
            self.fonts.draw(&mut self.pm, Weight::Semibold, &pt, (left - 16.0 * sge) * s, (y0 + lerp(47.0, 38.0, k) + dy) * s, tpx * s, WHITE, fo);
            self.fonts.draw(&mut self.pm, Weight::Regular, &pa, (left - 16.0 * sge) * s, (y0 + lerp(69.0, 55.0, k) + dy) * s, apx * s, GRAY, fo);
        }
        let (t_in, a_in) = (t_in * clamp01(sg * 2.0 - 0.4).max(if sg >= 1.0 { 1.0 } else { 0.0 }), a_in * clamp01(sg * 2.0 - 0.5).max(if sg >= 1.0 { 1.0 } else { 0.0 }));
        let slide = 30.0 * (1.0 - sge);
        self.fonts.draw(&mut self.pm, Weight::Semibold, &title, (left - 18.0 * (1.0 - t_in) + slide) * s, (y0 + lerp(47.0, 38.0, k) + dy) * s, tpx * s, WHITE, a * t_in.max(0.001));
        self.fonts.draw(&mut self.pm, Weight::Regular, &artist, (left - 18.0 * (1.0 - a_in) + slide) * s, (y0 + lerp(69.0, 55.0, k) + dy) * s, apx * s, GRAY, a * a_in.max(0.001));

        // lyrics and controls never show at the same time: one is gone before the other appears (like the Electron version)
        let a_player = a * clamp01((0.5 - k) / 0.5);
        let k_in = clamp01((k - 0.5) / 0.5);
        if let Some((tx, ty, tw)) = lay.track {
            let frac = self.drag_frac.unwrap_or(if self.media.dur > 0.0 { (self.position() / self.media.dur) as f32 } else { 0.0 });
            let (bx, by) = (x0 + tx, y0 + ty + dy);
            let ar = a_player * reach(ty + 8.0);
            let th = lerp(6.0, 10.0, self.track_k.x); // thick while hovered or dragged
            gfx::fill_rrect(&mut self.pm, bx * s, (by - th / 2.0) * s, tw * s, th * s, [th / 2.0 * s; 4], self.surf[1], ar);
            gfx::fill_rrect(&mut self.pm, bx * s, (by - th / 2.0) * s, ((tw * frac).max(th) * ease(0.18, 0.6)).max(th * 0.5) * s, th * s, [th / 2.0 * s; 4], WHITE, ar);
            // the playhead: a bright dot with a soft glow in the colour of the cover where the bar is filled up to
            let fw = ((tw * frac).max(th) * ease(0.18, 0.6)).max(th * 0.5);
            let kn = lerp(th + 2.0, th + 6.0, self.track_k.x);
            if self.accent != [255, 255, 255] {
                gfx::glow(&mut self.pm, (bx + fw - th / 2.0) * s, by * s, 22.0 * s, self.accent, 0.45 * ar);
            }
            gfx::fill_rrect(&mut self.pm, (bx + fw - th / 2.0 - kn / 2.0) * s, (by - kn / 2.0) * s, kn * s, kn * s, [kn / 2.0 * s; 4], WHITE, ar);
            let cur = fmt_time(self.position());
            let rem = format!("-{}", fmt_time((self.media.dur - self.position()).max(0.0)));
            let rw = self.fonts.measure(Weight::Regular, &rem, 12.0 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, &cur, (x0 + 26.0) * s, (by + 4.3) * s, 12.0 * s, GRAY, ar);
            self.fonts.draw(&mut self.pm, Weight::Regular, &rem, (x0 + lay.ow - 26.0) * s - rw, (by + 4.3) * s, 12.0 * s, GRAY, ar);
        }

        let cy = y0 + lay.play.1 + dy;
        let ac = a_player * reach(lay.play.1 + 16.0);
        let ic = gfx::icons();
        // each button: a soft grey square behind it while the mouse is over it, and it shrinks a little while pressed
        let btn_bg = |this: &mut Ui, i: usize, cx: f32, bw: f32| -> f32 {
            let sc = 1.0 - 0.12 * this.btn_press[i].x;
            let al = this.btn_hover[i].x * ac;
            if al > 0.01 {
                gfx::fill_rrect(&mut this.pm, (cx - bw * sc / 2.0) * s, (cy - 24.0 * sc) * s, bw * sc * s, 48.0 * sc * s, [14.0 * sc * s; 4], this.surf[0], al);
            }
            sc
        };
        // (the play button pops first, the others fan out from it)
        let (pp, pn, pl, pv) = (pop(0.14, 0.5), pop(0.20, 0.5), pop(0.24, 0.5), pop(0.30, 0.5));
        let (ep, en, el) = (ease(0.20, 0.45), ease(0.24, 0.45), ease(0.28, 0.45));
        let (xp, xn) = (x0 + lay.prev.0 + 22.0 * (1.0 - ep), x0 + lay.next.0 - 22.0 * (1.0 - en));
        let sc = btn_bg(self, 0, xp, 52.0);
        gfx::fill_icon(&mut self.pm, &ic.fwd, xp * s, cy * s, 32.0 * sc * pn.max(0.01) * s, true, WHITE, ac * clamp01(pn * 1.5));
        let sc = btn_bg(self, 2, xn, 52.0);
        gfx::fill_icon(&mut self.pm, &ic.fwd, xn * s, cy * s, 32.0 * sc * pl.max(0.01) * s, false, WHITE, ac * clamp01(pl * 1.5));
        let sc = btn_bg(self, 1, x0 + lay.play.0, 56.0);
        let main = if self.media.playing { &ic.pause } else { &ic.play };
        let flip = {
            let u = clamp01((self.t - self.play_t) / 0.4);
            if u >= 1.0 { 1.0 } else { 0.68 + 0.32 * (1.0 + 2.9 * (u - 1.0).powi(3) + 1.9 * (u - 1.0).powi(2)) }
        };
        gfx::fill_icon(&mut self.pm, main, (x0 + lay.play.0) * s, cy * s, 38.0 * sc * pp.max(0.01) * flip * s, false, WHITE, ac * clamp01(pp * 1.5));
        let _ = (el, pv);
        // the lyrics button, at the right end of the controls (22px icon)
        if self.cfg.lyrics_button {
            let sc = btn_bg(self, 3, x0 + lay.lyr_btn.0, 44.0);
            let (lx, ly) = ((x0 + lay.lyr_btn.0) * s, cy * s);
            gfx::stroke_icon(&mut self.pm, &ic.lyrics_bubble, lx, ly, 22.0 * sc * s, 1.7, WHITE, ac * 0.9);
            gfx::stroke_icon(&mut self.pm, &ic.lyrics_lines, lx, ly, 22.0 * sc * s, 1.7, WHITE, ac * 0.9);
        }
        // the sleep timer: a moon on the left end of the controls (a press: 15, 30, 60 minutes, the end of the song, off); the minutes left under it
        {
            let sc = btn_bg(self, 5, x0 + 38.0, 44.0);
            let on = self.sleep.is_some();
            let col = if on { [125, 122, 255] } else { [255, 255, 255] };
            let iy = if on { cy - 5.0 } else { cy };
            crate::sysicons::draw(&mut self.pm, "dnd", (x0 + 38.0) * s, iy * s, 19.0 * sc * s, col, ac * if on { 1.0 } else { 0.9 }, true, 1.0);
            if on {
                let t = self.sleep_label();
                let tw = self.fonts.measure(Weight::Semibold, &t, 10.5 * s);
                self.fonts.draw(&mut self.pm, Weight::Semibold, &t, (x0 + 38.0) * s - tw / 2.0, (cy + 15.0) * s, 10.5 * s, col, ac);
            }
        }


        // the volume of the music: a speaker, and a slider like the progress bar
        if let Some((vx, vy, vw)) = lay.vol {
            let av = a_player * reach(vy + 10.0);
            let by = y0 + vy + dy;
            let th = lerp(6.0, 10.0, self.vol_k.x);
            let vol = self.vol_show.x.clamp(0.0, 1.0);
            gfx::fill_rrect(&mut self.pm, (x0 + vx) * s, (by - th / 2.0) * s, vw * s, th * s, [th / 2.0 * s; 4], self.surf[1], av);
            gfx::fill_rrect(&mut self.pm, (x0 + vx) * s, (by - th / 2.0) * s, ((vw * vol).max(th) * ease(0.30, 0.55)).max(th * 0.5) * s, th * s, [th / 2.0 * s; 4], WHITE, av);
            let (sx, sy) = ((x0 + vx - 16.0) * s, by * s);
            // (a press on the speaker makes it bump; the waves fade out when the sound is off and back in when it is on again)
            let bump = 1.0 + 0.32 * (4.0 * self.mute_pop.x * (1.0 - self.mute_pop.x));
            gfx::fill_icon(&mut self.pm, &ic.speaker, sx, sy, 17.0 * bump * s, false, [142, 142, 147], av);
            let waves = clamp01(self.muted_k.x);
            if waves > 0.02 {
                gfx::stroke_icon(&mut self.pm, &ic.waves, sx, sy, 17.0 * bump * s, 1.7, [142, 142, 147], av * waves * if vol > 0.5 { 1.0 } else { 0.55 });
            }
            let pct = format!("{}%", (vol * 100.0).round() as i32);
            let pw = self.fonts.measure(Weight::Regular, &pct, 11.5 * s);
            self.fonts.draw(&mut self.pm, Weight::Regular, &pct, (x0 + vx + vw + 8.0) * s - 0.0, (by + 4.0) * s, 11.5 * s, GRAY, av * 0.0 + av);
            let _ = pw;
        }

        // lyrics view: the way back, and the lines
        if k_in > 0.01 {
            // the way back: the filled lyrics bubble (as in the Electron version)
            let (bx, by) = ((x0 + lay.ow - 37.0) * s, (y0 + 39.0) * s);
            let body = self.body();
            let sc = 1.0 - 0.12 * self.btn_press[4].x;
            let al = self.btn_hover[4].x * a * k_in;
            if al > 0.01 {
                gfx::fill_rrect(&mut self.pm, bx - 17.0 * sc * s, by - 17.0 * sc * s, 34.0 * sc * s, 34.0 * sc * s, [11.0 * sc * s; 4], self.surf[0], al);
            }
            gfx::fill_icon(&mut self.pm, &ic.lyrics_bubble, bx, by, 22.0 * sc * s, false, WHITE, a * k_in);
            gfx::stroke_icon(&mut self.pm, &ic.lyrics_lines, bx, by, 22.0 * sc * s, 1.7, body, a * k_in);
            self.draw_lyrics_area(x0, y0, h, a * k_in);
            self.draw_nudge(x0, y0, lay.ow, a * k_in);
        }
    }

    /// This song's move of the words, shown in the header for a moment after it was changed (Ctrl and the mouse wheel over the lyrics).
    fn draw_nudge(&mut self, x0: f32, y0: f32, ow: f32, a: f32) {
        let s = self.scale;
        let flash = clamp01((self.lyr_nudge_at + 1.8 - self.t) / 0.4);
        let al = a * flash;
        if al < 0.02 {
            return;
        }
        let off = self.song_offset();
        let text = if off == 0.0 { "This song: 0.0 s".to_string() } else { format!("This song: {:+.1} s", off) };
        let tw = self.fonts.measure(Weight::Semibold, &text, 12.0 * s);
        let pw = tw / s + 22.0;
        let (px, py) = (x0 + ow - 64.0 - pw, y0 + 39.0);
        gfx::fill_rrect(&mut self.pm, px * s, (py - 13.0) * s, pw * s, 26.0 * s, [13.0 * s; 4], self.surf[1], al);
        self.fonts.draw(&mut self.pm, Weight::Semibold, &text, (px + 11.0) * s, (py + 4.2) * s, 12.0 * s, WHITE, al);
    }

    /// The lines of the song, scrolling so that the one being sung is lit.
    fn draw_lyrics_area(&mut self, x0: f32, y0: f32, h: f32, a: f32) {
        let s = self.scale;
        let (top, bottom) = (y0 + 72.0, y0 + h - 12.0);
        let fade = (bottom - top) * 0.14;
        let win = Some((top * s, bottom * s, fade * s));
        const GRAY: [u8; 3] = [142, 142, 147];
        let mid = (top + bottom) / 2.0;
        let message = |this: &mut Ui, text: &str| {
            let tw = this.fonts.measure(Weight::Regular, text, 14.0 * s);
            let cx = x0 + this.open_w() / 2.0;
            this.fonts.draw(&mut this.pm, Weight::Regular, text, cx * s - tw / 2.0, (mid + 5.0) * s, 14.0 * s, GRAY, a);
        };
        match self.lyr_status {
            LyrStatus::Loading | LyrStatus::None => message(self, "Looking for lyrics…"),
            LyrStatus::Missing => message(self, "No lyrics found for this song"),
            LyrStatus::Ready => {
                let (px, lh) = if self.lyr_synced { (19.0, 23.75) } else { (15.0, 18.75) };
                let scroll = if self.lyr_synced { self.lyr_scroll.x } else { 0.0 };
                // the style the user chose: 0 smooth, 1 focus (the lit line grows, the others shrink and dim), 2 colour (smooth, the lit line in the cover's colour)
                let style = self.cfg.lyrics_anim.min(2);
                let lit_dur = if style == 1 { 0.4 } else { 0.3 };
                let (dim_a, dim_s, lit_s) = if style == 1 { (0.22, 0.84, 1.06) } else { (0.34, 0.93, 1.0) };
                let tint = if style == 2 { self.lyric_ink() } else { WHITE };
                for (i, b) in self.lyr_blocks.iter().enumerate() {
                    let by = top + b.top - scroll;
                    if by + b.h < top - 4.0 || by > bottom + 4.0 {
                        continue;
                    }
                    // the lit line fades in, the one before it fades out
                    let lit = smooth((self.t - self.lyr_since) / lit_dur);
                    let (la, glow) = if !self.lyr_synced {
                        (0.85, 0.0)
                    } else if i as i32 == self.lyr_idx {
                        (lerp(dim_a, 1.0, lit), lit)
                    } else if i as i32 == self.lyr_prev {
                        (lerp(1.0, dim_a, lit), 1.0 - lit)
                    } else {
                        (dim_a, 0.0)
                    };
                    // the other lines are smaller (scaled about their left-centre) and dimmer
                    let sk = if !self.lyr_synced { 1.0 } else if i as i32 == self.lyr_idx { lerp(dim_s, lit_s, lit) } else if i as i32 == self.lyr_prev { lerp(lit_s, dim_s, lit) } else { dim_s };
                    let ink = [0, 1, 2].map(|c| (WHITE[c] as f32 + (tint[c] as f32 - WHITE[c] as f32) * glow) as u8);
                    for (ri, row) in b.rows.iter().enumerate() {
                        let center = by + 5.0 + ri as f32 * lh + lh / 2.0;
                        let (rx, ry, rpx) = ((x0 + 26.0) * s, (center + 0.31 * px * sk) * s, px * sk * s);
                        self.fonts.draw_faded(&mut self.pm, Weight::Bold, row, rx, ry, rpx, ink, a * la, win);
                    }
                }
            }
        }
    }

    /// The colour of the lit lyric line in the "Colour" style: the cover's colour, made light enough to read on the island.
    fn lyric_ink(&self) -> [u8; 3] {
        let a = self.accent;
        let mx = a[0].max(a[1]).max(a[2]) as f32;
        // (a grey cover has no colour to take: white stays white)
        let k = if mx < 1.0 { 1.0 } else { (235.0 / mx).min(1.6) };
        [a[0], a[1], a[2]].map(|c| ((c as f32 * k).min(255.0) * 0.8 + 255.0 * 0.2) as u8)
    }
}

/// Word-wrap `text` to `max` pixels (measured at `px`, both already scaled).
fn wrap(fonts: &mut Fonts, text: &str, px: f32, max: f32) -> Vec<String> {
    let mut rows = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if cur.is_empty() || fonts.measure(Weight::Semibold, &cand, px) <= max {
            cur = cand;
        } else {
            rows.push(std::mem::take(&mut cur));
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    if rows.is_empty() {
        rows.push(String::new());
    }
    rows
}

struct OpenLayout {
    ow: f32,
    /// x, y (centre line) and width of the progress track
    track: Option<(f32, f32, f32)>,
    prev: (f32, f32),
    play: (f32, f32),
    next: (f32, f32),
    /// the lyrics button, at the right end of the controls row
    lyr_btn: (f32, f32),
    /// the volume slider: x, y (centre line), width
    vol: Option<(f32, f32, f32)>,
}



/// The words come this many seconds later than the time stamps of the lyrics file (found by trying on a real computer; a song that does not
/// fit is moved by hand, see `nudge_lyrics`).
const LYRICS_SHIFT: f32 = -0.5;

pub fn fmt_time(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod apply_mask_tests {
    use super::*;

    #[test]
    fn the_box_version_gives_the_same_picture_as_the_whole_canvas_one() {
        let (w, h) = (200u32, 120u32);
        let mut a = Pixmap::new(w, h).unwrap();
        for (i, px) in a.data_mut().chunks_exact_mut(4).enumerate() {
            let v = ((i * 37) % 251) as u8;
            // (premultiplied: the colours never exceed the alpha)
            px.copy_from_slice(&[v / 2, v / 3, v / 4, v.max(v / 2 + 1)]);
        }
        let mut b = a.clone();
        let mut mask = Mask::new(w, h).unwrap();
        let path = gfx::rrect(40.0, 30.0, 100.0, 40.0, [12.0; 4]).unwrap();
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
        a.apply_mask(&mask);
        apply_mask_in(&mut b, &mask, (38, 28, 142, 72));
        let worst = a.data().iter().zip(b.data().iter()).map(|(x, y)| (*x as i32 - *y as i32).abs()).max().unwrap();
        assert!(worst <= 1, "the two differ by {worst}");
    }
}
