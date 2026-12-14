//! "Ask screen", the part that needs Windows: take a picture of the window in front (or the screen), shrink it, ask the AI service in
//! the background, keep the API key safe, and put the answer on the clipboard when it is clicked. What to ask and how to read the
//! reply is in ask.rs, which knows nothing about Windows.
//!
//! What goes where, in short:
//! - The picture is taken only when the hotkey is pressed (or the tray item is chosen), and only lives in memory until the reply is in.
//! - The key is kept in `%APPDATA%\DynamicIsland\ask-gemini.key` / `ask-claude.key`, encrypted with Windows' DPAPI (it only opens for
//!   the same Windows account). It is typed nowhere: it is read from the clipboard once, and the clipboard is emptied.
//! - Neither the picture, the key nor the answer is ever written to bloop.log.

use crate::ask::{self, AskError};
use crate::net;
use crate::panel::KeyStatus;
use crate::settings::{AskProvider, AskScope};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::WindowsAndMessaging::*;

/// "the answer (or an error) is ready" (WM_APP + 8)
pub const WM_ASK: u32 = 0x8008;

/// the plain text clipboard format (CF_UNICODETEXT)
const CF_UNICODETEXT: u32 = 13;

// ---------------------------------------------------------------------------------------------------------------------------------
// The key
// ---------------------------------------------------------------------------------------------------------------------------------

fn key_path(p: AskProvider) -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    let name = match p {
        AskProvider::Gemini => "ask-gemini.key",
        AskProvider::Claude => "ask-claude.key",
    };
    Some(std::path::PathBuf::from(base).join("DynamicIsland").join(name))
}

/// A little extra secret mixed into the encryption, so that another program of the same user does not get the key by asking DPAPI
/// to open the file with no entropy. (It is not a password: it is in this file. It only has to differ from "nothing".)
const ENTROPY: &[u8] = b"Bloop Ask screen key";

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 }
}

fn protect(plain: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let input = blob(plain);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptProtectData(&input, PCWSTR::null(), Some(&entropy), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()?;
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out.pbData as *mut c_void));
        Some(v)
    }
}

fn unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let input = blob(cipher);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(&input, None, Some(&entropy), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()?;
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out.pbData as *mut c_void));
        Some(v)
    }
}

/// What the last check of each service's key found (Gemini, Claude). Only for this run of Bloop: a key is checked again when asked.
static CHECKED: Mutex<[Option<KeyStatus>; 2]> = Mutex::new([None, None]);

fn slot(p: AskProvider) -> usize {
    matches!(p, AskProvider::Claude) as usize
}

/// What is known about the key of this service: none, saved, being checked, accepted, refused.
pub fn key_status(p: AskProvider) -> KeyStatus {
    if !has_key(p) {
        return KeyStatus::NotSet;
    }
    CHECKED.lock().ok().and_then(|c| c[slot(p)]).unwrap_or(KeyStatus::Saved)
}

fn set_checked(p: AskProvider, st: Option<KeyStatus>) {
    if let Ok(mut c) = CHECKED.lock() {
        c[slot(p)] = st;
    }
}

/// Delete the saved key (and what was known about it).
pub fn delete_key(p: AskProvider) {
    if let Some(path) = key_path(p) {
        let _ = std::fs::remove_file(path);
    }
    set_checked(p, None);
}

/// Ask the service, in the background, whether it accepts the key (a request for the list of models: no picture, no question, only the
/// key). The window is told with WM_ASK (wparam 1) when the answer is in; `key_status` then tells it.
pub fn check_key(hwnd: isize, p: AskProvider) {
    if !has_key(p) {
        return;
    }
    set_checked(p, Some(KeyStatus::Checking));
    let _ = std::thread::Builder::new().name("ask-key".into()).spawn(move || {
        let st = match load_key(p) {
            None => KeyStatus::Rejected,
            Some(key) => {
                let path = match p {
                    AskProvider::Gemini => "/v1beta/models?pageSize=1",
                    AskProvider::Claude => "/v1/models?limit=1",
                };
                match net::request("GET", p.host(), path, &p.headers(&key), &[], 200_000) {
                    Some((200, _)) | Some((429, _)) => KeyStatus::Active,
                    Some((400, _)) | Some((401, _)) | Some((403, _)) => KeyStatus::Rejected,
                    _ => KeyStatus::NoConnection,
                }
            }
        };
        set_checked(p, Some(st));
        unsafe {
            let _ = PostMessageW(HWND(hwnd as *mut _), WM_ASK, WPARAM(1), LPARAM(0));
        }
    });
}

/// Is there a key saved for this service? (Only whether: the key itself stays in this file.)
pub fn has_key(p: AskProvider) -> bool {
    key_path(p).map(|f| f.is_file()).unwrap_or(false)
}

/// The key, decrypted. None when there is none or it cannot be opened (another Windows account, a damaged file).
fn load_key(p: AskProvider) -> Option<String> {
    let bytes = std::fs::read(key_path(p)?).ok()?;
    let plain = unprotect(&bytes)?;
    let key = String::from_utf8(plain).ok()?;
    key_looks_right(&key).then_some(key)
}

/// Keys are one "word" of letters, digits, `-` and `_`, of a reasonable length. This only keeps junk (a sentence that was copied by
/// mistake, a file's content) from being saved as a key; the service is the one that really knows.
pub fn key_looks_right(k: &str) -> bool {
    (20..=256).contains(&k.len()) && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

/// "Use key from clipboard": read the text on the clipboard, check that it looks like a key, save it encrypted and empty the clipboard
/// so the key does not stay there. Returns a short line to show when it did not work (never the key or any part of it).
pub fn key_from_clipboard(p: AskProvider) -> Result<(), &'static str> {
    let text = read_clipboard_text().ok_or("Copy your key first")?;
    let key = text.trim();
    if !key_looks_right(key) {
        return Err("That is not a key");
    }
    let sealed = protect(key.as_bytes()).ok_or("Could not save the key")?;
    let path = key_path(p).ok_or("Could not save the key")?;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(path, sealed).map_err(|_| "Could not save the key")?;
    set_checked(p, None);
    let _ = clear_clipboard();
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// The clipboard
// ---------------------------------------------------------------------------------------------------------------------------------

/// When Bloop itself last changed the clipboard (milliseconds since the first call). The "Copied" pill ignores the changes that Bloop
/// made itself.
static OWN_CHANGE_MS: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// Did Bloop itself change the clipboard a moment ago? (Windows reports each change after the fact, sometimes twice.)
pub fn own_clipboard_change() -> bool {
    let t = OWN_CHANGE_MS.load(Ordering::Relaxed);
    t != 0 && now_ms().saturating_sub(t) < 1500
}

/// Open the clipboard (another program may have it for a moment: try a few times).
unsafe fn open_clipboard() -> bool {
    for _ in 0..8 {
        if OpenClipboard(None).is_ok() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    false
}

fn read_clipboard_text() -> Option<String> {
    unsafe {
        if !open_clipboard() {
            return None;
        }
        let text = (|| {
            let h = GetClipboardData(CF_UNICODETEXT).ok()?;
            let mem = HGLOBAL(h.0);
            let p = GlobalLock(mem) as *const u16;
            if p.is_null() {
                return None;
            }
            // (at most 4096 characters: a key is short, and a huge copy is not one)
            let mut n = 0;
            while n < 4096 && *p.add(n) != 0 {
                n += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            let _ = GlobalUnlock(mem);
            Some(s)
        })();
        let _ = CloseClipboard();
        text
    }
}

fn clear_clipboard() -> bool {
    unsafe {
        if !open_clipboard() {
            return false;
        }
        OWN_CHANGE_MS.store(now_ms(), Ordering::Relaxed);
        let ok = EmptyClipboard().is_ok();
        let _ = CloseClipboard();
        ok
    }
}

/// Put plain text on the clipboard (the answer card was clicked).
pub fn copy_text(text: &str) -> bool {
    unsafe {
        if !open_clipboard() {
            return false;
        }
        OWN_CHANGE_MS.store(now_ms(), Ordering::Relaxed);
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let ok = (|| {
            EmptyClipboard().ok()?;
            let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2).ok()?;
            let p = GlobalLock(mem) as *mut u16;
            if p.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
            let _ = GlobalUnlock(mem);
            // (when this works, the clipboard owns the memory; when it does not, nothing else does, and a few bytes are lost)
            SetClipboardData(CF_UNICODETEXT, HANDLE(mem.0)).ok()?;
            Some(())
        })()
        .is_some();
        let _ = CloseClipboard();
        ok
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// The picture
// ---------------------------------------------------------------------------------------------------------------------------------

/// A picture of the screen: pixels as the screen has them (blue, green, red, unused), top row first.
pub struct Shot {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

/// Programs whose window must not be sent anywhere: password managers (what they show on screen is the secrets themselves).
const NEVER: [&str; 9] = ["keepass", "keepassxc", "1password", "bitwarden", "dashlane", "lastpass", "nordpass", "enpass", "roboform"];

/// Is this a program whose window is never photographed? `program` is the file name without .exe, lowercase.
pub fn never_photograph(program: &str) -> bool {
    NEVER.iter().any(|n| program.starts_with(n))
}

/// The rectangle to photograph, in screen pixels: the window in front (its visible frame, without the invisible shadow border), or the
/// whole monitor it is on. The whole monitor too when there is no usable window in front (the desktop, the taskbar, a minimized window).
unsafe fn target_rect(scope: AskScope) -> RECT {
    let fg = GetForegroundWindow();
    let monitor_of = |h: HWND| {
        let mon = MonitorFromWindow(h, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(mon, &mut mi).as_bool() {
            mi.rcMonitor
        } else {
            RECT { left: 0, top: 0, right: GetSystemMetrics(SM_CXSCREEN), bottom: GetSystemMetrics(SM_CYSCREEN) }
        }
    };
    if fg.0.is_null() {
        return monitor_of(fg);
    }
    if scope == AskScope::Screen {
        return monitor_of(fg);
    }
    let mut buf = [0u16; 96];
    let n = GetClassNameW(fg, &mut buf) as usize;
    let class = String::from_utf16_lossy(&buf[..n]);
    let shell = matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd");
    if shell || IsIconic(fg).as_bool() || !IsWindowVisible(fg).as_bool() {
        return monitor_of(fg);
    }
    let mut r = RECT::default();
    let ok = DwmGetWindowAttribute(fg, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut c_void, std::mem::size_of::<RECT>() as u32).is_ok() || GetWindowRect(fg, &mut r).is_ok();
    if !ok || r.right - r.left < 8 || r.bottom - r.top < 8 {
        return monitor_of(fg);
    }
    // (a window that hangs over the edge of the screen: only the part that is on the screen)
    let screen = monitor_of(fg);
    RECT { left: r.left.max(screen.left), top: r.top.max(screen.top), right: r.right.min(screen.right), bottom: r.bottom.min(screen.bottom) }
}

/// Take the picture. `island` is Bloop's own window: it is left out of the picture for the moment the picture is taken (so that an
/// answer that is still on the island is not read as part of the question), and shown normally again right after.
pub fn capture(scope: AskScope, island: HWND) -> Result<Shot, AskError> {
    unsafe {
        let r = target_rect(scope);
        let (w, h) = ((r.right - r.left).max(0) as u32, (r.bottom - r.top).max(0) as u32);
        if w < 8 || h < 8 {
            return Err(AskError::BlackScreen);
        }
        // WDA_EXCLUDEFROMCAPTURE needs Windows 10 version 2004; on older ones the call fails and the island may be in the picture, which is harmless
        let hidden = SetWindowDisplayAffinity(island, WDA_EXCLUDEFROMCAPTURE).is_ok();
        if hidden {
            let _ = windows::Win32::Graphics::Dwm::DwmFlush();
        }
        let shot = grab(r, w, h);
        if hidden {
            let _ = SetWindowDisplayAffinity(island, WDA_NONE);
        }
        shot.ok_or(AskError::BlackScreen)
    }
}

unsafe fn grab(r: RECT, w: u32, h: u32) -> Option<Shot> {
    let screen = GetDC(None);
    if screen.is_invalid() {
        return None;
    }
    let mem = CreateCompatibleDC(screen);
    let bmp = CreateCompatibleBitmap(screen, w as i32, h as i32);
    let mut out = None;
    if !mem.is_invalid() && !bmp.is_invalid() {
        let old = SelectObject(mem, bmp);
        // CAPTUREBLT: windows that are drawn "layered" (many modern apps) are in the picture too
        let rop = ROP_CODE(SRCCOPY.0 | 0x4000_0000);
        if BitBlt(mem, 0, 0, w as i32, h as i32, screen, r.left, r.top, rop).is_ok() {
            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut px = vec![0u8; w as usize * h as usize * 4];
            let got = GetDIBits(mem, bmp, 0, h, Some(px.as_mut_ptr() as *mut c_void), &mut bmi, DIB_RGB_COLORS);
            if got != 0 {
                out = Some(Shot { w, h, bgra: px });
            }
        }
        SelectObject(mem, old);
    }
    if !bmp.is_invalid() {
        let _ = DeleteObject(bmp);
    }
    if !mem.is_invalid() {
        let _ = DeleteDC(mem);
    }
    ReleaseDC(None, screen);
    out
}

/// Shrink the picture (longest side at most `ask::MAX_SIDE`) and make a JPEG of it. Err(BlackScreen) when it is all black.
fn to_jpeg(shot: Shot) -> Result<Vec<u8>, AskError> {
    use image::imageops::{resize, FilterType};
    let rgb: Vec<u8> = shot.bgra.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    let img = image::RgbImage::from_raw(shot.w, shot.h, rgb).ok_or(AskError::BlackScreen)?;
    let (tw, th) = ask::scaled_size(shot.w, shot.h);
    let img = if (tw, th) != (shot.w, shot.h) { resize(&img, tw, th, FilterType::Triangle) } else { img };
    // brightness of about 2000 evenly spread pixels
    let step = (img.as_raw().len() / 3 / 2000).max(1);
    let luma: Vec<u8> = img.pixels().step_by(step).map(|p| ((p[0] as u32 * 3 + p[1] as u32 * 6 + p[2] as u32) / 10) as u8).collect();
    if ask::looks_black(&luma) {
        return Err(AskError::BlackScreen);
    }
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 80).encode_image(&img).map_err(|_| AskError::Other("jpeg".into()))?;
    Ok(jpeg)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// The question, in the background
// ---------------------------------------------------------------------------------------------------------------------------------

/// Which way of asking Gemini not to think worked last (an index of `ask::Think`).
static THINK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Which question is the current one. Starting or cancelling one changes it; an answer that arrives for an older one is thrown away.
static CURRENT: AtomicU32 = AtomicU32::new(0);

/// The finished answer waits here for the window to pick it up (WM_ASK).
static OUTBOX: Mutex<Option<Result<String, AskError>>> = Mutex::new(None);

/// Forget the question that is under way: its answer will not be shown.
pub fn cancel() {
    CURRENT.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut o) = OUTBOX.lock() {
        *o = None;
    }
}

/// The answer that is ready, if any (taken: the next call gives None).
pub fn take_result() -> Option<Result<String, AskError>> {
    OUTBOX.lock().ok().and_then(|mut o| o.take())
}

/// Send the picture to the service and tell the window (WM_ASK) when there is an answer or an error.
pub fn spawn(hwnd: isize, provider: AskProvider, model: String, shot: Shot) {
    let id = CURRENT.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = std::thread::Builder::new().name("ask".into()).spawn(move || {
        let result = run(provider, &model, shot);
        // cancelled, or another question started in the meantime: nobody wants this answer any more
        if CURRENT.load(Ordering::SeqCst) != id {
            return;
        }
        if let Ok(mut o) = OUTBOX.lock() {
            *o = Some(result);
        }
        unsafe {
            let _ = PostMessageW(HWND(hwnd as *mut _), WM_ASK, WPARAM(0), LPARAM(0));
        }
    });
}

fn run(provider: AskProvider, model: &str, shot: Shot) -> Result<String, AskError> {
    // the key is opened only now, in this thread, and only lives in this function
    let t0 = Instant::now();
    let key = load_key(provider).ok_or(AskError::NoKey)?;
    let jpeg = to_jpeg(shot)?;
    let (jpeg_kb, t_prep) = (jpeg.len() / 1024, t0.elapsed().as_millis());
    let b64 = ask::base64(&jpeg);
    drop(jpeg);
    let headers = provider.headers(&key);
    let send = |t: ask::Think| {
        let body = ask::build_request_with(provider, model, &b64, t);
        net::post_json(provider.host(), &provider.path(model), &headers, body.as_bytes(), 1_000_000)
    };
    // The least thinking the model understands: a model answers 400 to a kind of setting it does not know (that is quick), and the next kind
    // is tried. The kind that worked is remembered, so only the first question of a session can pay for the tries.
    let mut think = ask::Think::from_index(THINK.load(Ordering::Relaxed));
    let mut tries = 1;
    let mut reply = send(think);
    while let Some((status, body)) = &reply {
        match think.next() {
            Some(next) if ask::rejects_thinking_setting(*status, body) => {
                think = next;
                tries += 1;
                reply = send(think);
            }
            _ => break,
        }
    }
    if matches!(&reply, Some((200, _))) {
        THINK.store(think.index(), Ordering::Relaxed);
    }
    // (only numbers go to the log: how big the picture was, how long it took to prepare and the whole question, and which way of thinking worked)
    crate::win::log(&format!("ask: picture {jpeg_kb} KB ready after {t_prep} ms, reply after {} ms ({tries} tries, thinking {:?})", t0.elapsed().as_millis(), think));
    match reply {
        Some((status, reply)) => ask::parse_response(provider, status, &reply),
        None => Err(AskError::Offline),
    }
}
