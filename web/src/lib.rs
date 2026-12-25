//! The settings window of Bloop, with the live island on its stage, for the browser. It is the very code of the Windows app (`island::panel`
//! and `island::ui`) compiled to WebAssembly: the page only hands it the time and the mouse and draws the picture it makes.
//! No wasm-bindgen: plain C functions, so that nothing but the Rust target is needed to build it.

use island::panel::{Act, Id, Panel};
use island::settings::Settings;

struct Demo {
    panel: Panel,
    status: String,
}

static mut DEMO: Option<Demo> = None;
static mut PIXELS: (usize, usize, usize) = (0, 0, 0); // pointer, width, height of the last picture

#[allow(static_mut_refs)]
fn demo() -> Option<&'static mut Demo> {
    unsafe { DEMO.as_mut() }
}

fn handle(d: &mut Demo, act: Option<Act>) {
    match act {
        Some(Act::Save(_, _)) => d.panel.mark_saved(),
        Some(Act::Test) => {
            let _ = d.panel.press(Id::DemoNotif);
        }
        Some(Act::CheckNow) | Some(Act::Install) | Some(Act::InstallFile) => d.panel.set_status("This is a demo: no updates here", true),
        Some(Act::Quit) | Some(Act::Changed(_)) | None => {}
    }
}

/// Start the demo with a window of `w` x `h` pixels at `scale_pct` percent (100 = normal).
#[no_mangle]
pub extern "C" fn demo_init(w: u32, h: u32, scale_pct: u32, now_ms: f64) {
    island::clock::set_now_ms(now_ms);
    let scale = (scale_pct as f32 / 100.0).clamp(0.5, 3.0);
    let mut panel = Panel::new(scale, Settings::default(), false, (w, h));
    panel.set_visible(true);
    panel.set_active(true);
    unsafe {
        DEMO = Some(Demo { panel, status: String::new() });
    }
}

/// One step of `dt_ms` milliseconds at time `now_ms`. Returns 1 when the picture changed (read it with `demo_pixels`), else 0.
#[no_mangle]
pub extern "C" fn demo_tick(now_ms: f64, dt_ms: f64) -> u32 {
    island::clock::set_now_ms(now_ms);
    let Some(d) = demo() else { return 0 };
    d.panel.tick((dt_ms / 1000.0).clamp(0.0, 0.1) as f32);
    let _ = d.panel.take_sounds();
    let _ = &d.status;
    let (pm, rects) = d.panel.frame();
    unsafe {
        PIXELS = (pm.data().as_ptr() as usize, pm.width() as usize, pm.height() as usize);
    }
    (!rects.is_empty()) as u32
}

#[no_mangle]
pub extern "C" fn demo_pixels() -> usize {
    unsafe { PIXELS.0 }
}

#[no_mangle]
pub extern "C" fn demo_width() -> u32 {
    unsafe { PIXELS.1 as u32 }
}

#[no_mangle]
pub extern "C" fn demo_height() -> u32 {
    unsafe { PIXELS.2 as u32 }
}

#[no_mangle]
pub extern "C" fn demo_mouse_move(x: f32, y: f32) {
    if let Some(d) = demo() {
        let a = d.panel.mouse_move(x, y);
        handle(d, a);
    }
}

#[no_mangle]
pub extern "C" fn demo_mouse_down(x: f32, y: f32) {
    if let Some(d) = demo() {
        let a = d.panel.mouse_down(x, y);
        handle(d, a);
    }
}

#[no_mangle]
pub extern "C" fn demo_mouse_up(x: f32, y: f32) {
    if let Some(d) = demo() {
        let a = d.panel.mouse_up(x, y);
        handle(d, a);
    }
}

#[no_mangle]
pub extern "C" fn demo_leave() {
    if let Some(d) = demo() {
        d.panel.leave();
    }
}

#[no_mangle]
pub extern "C" fn demo_wheel(notches: f32) {
    if let Some(d) = demo() {
        d.panel.wheel(notches);
    }
}

/// 1 when the mouse is over something that can be pressed (the page shows a hand).
#[no_mangle]
pub extern "C" fn demo_hand() -> u32 {
    demo().map(|d| d.panel.hand() as u32).unwrap_or(0)
}
