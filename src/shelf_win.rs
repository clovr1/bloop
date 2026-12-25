//! The file shelf on Windows: the island is a drop target for files (Explorer, the desktop, a mail ...), and a file on the shelf can be
//! dragged out again with the normal Windows drag and drop, so any folder, mail or chat takes it. The shelf only remembers where the files
//! are (their paths, in `shelf.txt`): nothing is copied, and a drag out copies, it never moves or deletes the original.

use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::{implement, w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, POINTL, S_OK};
use windows::Win32::System::Com::{CoTaskMemFree, IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::Ole::{
    DoDragDrop, IDropSource, IDropSource_Impl, IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::{DragQueryFileW, SHCreateDataObject, SHParseDisplayName, ShellExecuteW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// A drag out of the shelf is going on (the island must not take its own file back in).
static DRAGGING_OUT: AtomicBool = AtomicBool::new(false);

fn shelf_file() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(std::path::PathBuf::from(base).join("DynamicIsland").join("shelf.txt"))
}

pub fn load() -> String {
    shelf_file().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default()
}

pub fn save(text: &str) {
    if let Some(p) = shelf_file() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, text);
    }
}

/// A small square picture of an image file (None when it is too big, or cannot be read). The shelf only looks; nothing is changed.
pub fn thumbnail(path: &str) -> Option<crate::ui::ArtData> {
    // (a very big file is not worth the wait or the memory)
    if std::fs::metadata(path).ok()?.len() > 40 * 1024 * 1024 {
        return None;
    }
    let mut reader = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(300 * 1024 * 1024);
    limits.max_image_width = Some(16_000);
    limits.max_image_height = Some(16_000);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let (w, h) = (img.width(), img.height());
    let side = w.min(h);
    let sq = img.crop_imm((w - side) / 2, (h - side) / 2, side, side);
    let small = image::imageops::resize(&sq.to_rgba8(), 96, 96, image::imageops::FilterType::Triangle);
    Some(crate::ui::ArtData { w: 96, h: 96, rgba: small.into_raw() })
}

/// Open a file or folder the way a double click would.
pub fn open_path(path: &str) {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOWNORMAL);
    }
}

/// Show a file in its folder (Explorer opens with the file selected).
pub fn reveal_path(path: &str) {
    let args = format!("/select,\"{}\"", path.replace('/', "\\"));
    let wide: Vec<u16> = args.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        ShellExecuteW(None, w!("open"), w!("explorer.exe"), PCWSTR(wide.as_ptr()), None, SW_SHOWNORMAL);
    }
}

/// The paths a drag carries (when it carries files).
fn paths_of(data: &IDataObject) -> Vec<String> {
    let fmt = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    let mut out = Vec::new();
    unsafe {
        let Ok(mut medium) = data.GetData(&fmt) else { return out };
        let hdrop = HDROP(medium.u.hGlobal.0 as _);
        let n = DragQueryFileW(hdrop, u32::MAX, None);
        for i in 0..n.min(64) {
            let len = DragQueryFileW(hdrop, i, None) as usize;
            let mut buf = vec![0u16; len + 1];
            let got = DragQueryFileW(hdrop, i, Some(&mut buf)) as usize;
            out.push(String::from_utf16_lossy(&buf[..got.min(buf.len())]));
        }
        ReleaseStgMedium(&mut medium);
    }
    out
}

fn carries_files(data: &IDataObject) -> bool {
    let fmt = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    unsafe { data.QueryGetData(&fmt) == S_OK }
}

#[implement(IDropTarget)]
struct Target;

#[allow(non_snake_case)]
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, pdataobj: Option<&IDataObject>, _key: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let ok = !DRAGGING_OUT.load(Ordering::Relaxed) && pdataobj.map(carries_files).unwrap_or(false) && crate::win::shelf_enabled();
        unsafe {
            *pdweffect = if ok { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
        }
        if ok {
            crate::win::shelf_drag(true);
        }
        Ok(())
    }

    fn DragOver(&self, _key: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let ok = !DRAGGING_OUT.load(Ordering::Relaxed) && crate::win::shelf_enabled();
        unsafe {
            *pdweffect = if ok { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
        }
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        crate::win::shelf_drag(false);
        Ok(())
    }

    fn Drop(&self, pdataobj: Option<&IDataObject>, _key: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let paths = if DRAGGING_OUT.load(Ordering::Relaxed) { Vec::new() } else { pdataobj.map(paths_of).unwrap_or_default() };
        unsafe {
            *pdweffect = if paths.is_empty() { DROPEFFECT_NONE } else { DROPEFFECT_COPY };
        }
        crate::win::shelf_dropped(paths);
        Ok(())
    }
}

#[implement(IDropSource)]
struct Source;

#[allow(non_snake_case)]
impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, fescapepressed: BOOL, grfkeystate: MODIFIERKEYS_FLAGS) -> windows::core::HRESULT {
        use windows::Win32::Foundation::DRAGDROP_S_CANCEL;
        use windows::Win32::Foundation::DRAGDROP_S_DROP;
        if fescapepressed.as_bool() {
            DRAGDROP_S_CANCEL
        } else if grfkeystate.0 & MK_LBUTTON.0 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }

    fn GiveFeedback(&self, _effect: DROPEFFECT) -> windows::core::HRESULT {
        windows::Win32::Foundation::DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Make the island a drop target (call once, on the thread that runs the window).
pub fn register(hwnd: HWND) {
    unsafe {
        let _ = OleInitialize(None);
        let target: IDropTarget = Target.into();
        if let Err(e) = RegisterDragDrop(hwnd, &target) {
            crate::win::log(&format!("shelf: could not become a drop target ({e})"));
        }
    }
}

/// Take a file out of the shelf: the usual Windows drag, from where the mouse is until the button goes up. True when it was dropped
/// somewhere that took it (a copy).
pub fn drag_out(path: &str) -> bool {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut pidl = std::ptr::null_mut();
        if SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut pidl, 0, None).is_err() || pidl.is_null() {
            return false;
        }
        let data: windows::core::Result<IDataObject> = SHCreateDataObject(None, Some(&[pidl as *const _]), None);
        let dropped = match data {
            Ok(data) => {
                let src: IDropSource = Source.into();
                let mut effect = DROPEFFECT_NONE;
                DRAGGING_OUT.store(true, Ordering::Relaxed);
                let hr = DoDragDrop(&data, &src, DROPEFFECT_COPY, &mut effect);
                DRAGGING_OUT.store(false, Ordering::Relaxed);
                hr == windows::Win32::Foundation::DRAGDROP_S_DROP && effect != DROPEFFECT_NONE
            }
            Err(e) => {
                crate::win::log(&format!("shelf: no data object for the file ({e})"));
                false
            }
        };
        CoTaskMemFree(Some(pidl as *const _));
        dropped
    }
}
