//! What meiga asks of DWM, whose `dwmapi.dll` it loads only when it needs
//! it: whether a window is cloaked, as on another virtual desktop
//! ([`crate::visibility`]); the colours of the title bar of a message box
//! (`dialog.rs`, ADR 0071); and, on Windows 10, the frame that goes into the
//! top of the client area of a window with the title bar of meiga (subphase
//! 8.6).
//!
//! The client area of that window goes up to its top (`WM_NCCALCSIZE`).
//! Windows 11 draws the border of the window on its four sides anyway, but
//! Windows 10 draws the one of the top only on the frame of Windows, which
//! the window no longer has there: a probe on windows-2022, whose DWM is the
//! one of Windows 10, saw the border on the other three sides, `1D1D1D`
//! while the window was active and `313131` while it was not, and the colour
//! of the title bar of meiga on top. As Windows Terminal
//! (`NonClientIslandWindow`), the window extends the frame of DWM into the
//! top of its client area, as high as the top of the frame of a window with
//! the title bar of Windows; the pixels there are opaque but the first row,
//! which stays transparent, and DWM draws its border on it, with its colour
//! and its transparency, active or not, and with the accent colour when
//! Windows puts it there. With the frame extended, the DWM of Windows 10
//! draws the border of the window as for any window with its frame extended,
//! as Windows Terminal's: white on its four sides while it is active, and
//! `AAAAAA` on top while it is not (a probe on windows-2022 after the code).
//! Not while the window is maximized, as in Windows Terminal.

use std::ffi::c_void;
use std::sync::OnceLock;
use std::{mem, ptr};

use meiga_core::theme::Ui;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleHandleW, GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows_sys::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows_sys::Win32::UI::WindowsAndMessaging::WS_OVERLAPPEDWINDOW;

use crate::dialog::colorref;
use crate::wide;

/// `DWMWA_CLOAKED`: whether DWM hides the window, and why.
const DWMWA_CLOAKED: u32 = 14;

/// `DWMWA_USE_IMMERSIVE_DARK_MODE`: whether the title bar is the dark one of
/// Windows, from Windows 10 2004. And `DWMWA_BORDER_COLOR`,
/// `DWMWA_CAPTION_COLOR` and `DWMWA_TEXT_COLOR`: the colours of the border,
/// of the title bar and of its text, from Windows 11.
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWA_CAPTION_COLOR: u32 = 35;
const DWMWA_TEXT_COLOR: u32 = 36;

/// The first build of Windows 11, whose DWM draws the border of a window on
/// top without the frame of Windows there.
const WINDOWS_11: u32 = 22_000;

/// The functions of `dwmapi.dll` that meiga uses.
struct Dwm {
    attribute: AttributeFn,
    set_attribute: SetAttributeFn,
    extend: ExtendFn,
}

/// `DwmGetWindowAttribute`.
type AttributeFn = unsafe extern "system" fn(HWND, u32, *mut c_void, u32) -> i32;
/// `DwmSetWindowAttribute`.
type SetAttributeFn = unsafe extern "system" fn(HWND, u32, *const c_void, u32) -> i32;
/// `DwmExtendFrameIntoClientArea`.
type ExtendFn = unsafe extern "system" fn(HWND, *const Margins) -> i32;
/// `RtlGetVersion`, of ntdll.dll.
type VersionFn = unsafe extern "system" fn(*mut OSVERSIONINFOW) -> i32;
/// What `GetProcAddress` gives.
type AnyFn = unsafe extern "system" fn() -> isize;

/// The `MARGINS` of uxtheme.h: how far the frame goes into each side of the
/// client area.
#[repr(C)]
struct Margins {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

/// `dwmapi.dll`, which the first call loads, or `None` if it cannot.
fn dwm() -> Option<&'static Dwm> {
    static DWM: OnceLock<Option<Dwm>> = OnceLock::new();
    DWM.get_or_init(|| {
        let name = wide("dwmapi.dll");
        // SAFETY: the name is null-terminated, and the flag looks for the
        // library, and the ones that it needs, only in System32.
        let module =
            unsafe { LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return None;
        }
        // The module is never freed: the functions point into it.
        // SAFETY: the module is loaded, and the names are null-terminated.
        let (attribute, set_attribute, extend) = unsafe {
            (
                GetProcAddress(module, c"DwmGetWindowAttribute".as_ptr().cast())?,
                GetProcAddress(module, c"DwmSetWindowAttribute".as_ptr().cast())?,
                GetProcAddress(module, c"DwmExtendFrameIntoClientArea".as_ptr().cast())?,
            )
        };
        // SAFETY: dwmapi.h declares the functions with these signatures.
        unsafe {
            Some(Dwm {
                attribute: mem::transmute::<AnyFn, AttributeFn>(attribute),
                set_attribute: mem::transmute::<AnyFn, SetAttributeFn>(set_attribute),
                extend: mem::transmute::<AnyFn, ExtendFn>(extend),
            })
        }
    })
    .as_ref()
}

/// Whether DWM hides `window`, as on another virtual desktop, or `None` if
/// it does not tell.
pub(crate) fn is_cloaked(window: HWND) -> Option<bool> {
    let dwm = dwm()?;
    let mut cloaked = 0u32;
    // SAFETY: the function has the signature of dwmapi.h, and `cloaked` is
    // a DWORD, valid for it to fill in.
    let result = unsafe {
        (dwm.attribute)(
            window,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    };
    (result >= 0).then_some(cloaked != 0)
}

/// Asks DWM for the colours `ui` in the title bar and the border of `window`,
/// which Windows draws. Windows 10 only makes the bar dark or light, and what
/// it does not know changes nothing.
pub(crate) fn set_colors(window: HWND, ui: &Ui) {
    let Some(dwm) = dwm() else {
        return;
    };
    let dark = ui.bar.luminance() < ui.tab_text.luminance();
    for (attribute, value) in [
        (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(dark)),
        (DWMWA_BORDER_COLOR, colorref(ui.border)),
        (DWMWA_CAPTION_COLOR, colorref(ui.bar)),
        (DWMWA_TEXT_COLOR, colorref(ui.tab_text)),
    ] {
        // SAFETY: the function has the signature of dwmapi.h, and `value`,
        // which outlives the call, is the BOOL or the COLORREF that each
        // attribute takes, both of 4 bytes.
        unsafe {
            (dwm.set_attribute)(
                window,
                attribute,
                (&raw const value).cast(),
                size_of::<u32>() as u32,
            )
        };
    }
}

/// Whether DWM draws the top border of a window only on the frame of
/// Windows: before Windows 11. Asked once.
pub(crate) fn draws_no_top_border() -> bool {
    static BEFORE_11: OnceLock<bool> = OnceLock::new();
    *BEFORE_11.get_or_init(|| build().is_some_and(|build| build < WINDOWS_11))
}

/// The build of Windows, as `RtlGetVersion` of `ntdll.dll` tells it, which
/// every process has, and which does not depend on the manifest.
fn build() -> Option<u32> {
    let name = wide("ntdll.dll");
    // SAFETY: the name is null-terminated; ntdll.dll is in every process.
    let module = unsafe { GetModuleHandleW(name.as_ptr()) };
    if module.is_null() {
        return None;
    }
    // SAFETY: the module is loaded, and the name is null-terminated.
    let function = unsafe { GetProcAddress(module, c"RtlGetVersion".as_ptr().cast()) }?;
    // SAFETY: wdm.h declares RtlGetVersion with this signature.
    let version = unsafe { mem::transmute::<AnyFn, VersionFn>(function) };
    // SAFETY: OSVERSIONINFOW is plain data, for which zeroes are valid.
    let mut info: OSVERSIONINFOW = unsafe { mem::zeroed() };
    info.dwOSVersionInfoSize = size_of::<OSVERSIONINFOW>() as u32;
    // SAFETY: `info` is a valid OSVERSIONINFOW, with its size, to fill in.
    (unsafe { version(&mut info) } >= 0).then_some(info.dwBuildNumber)
}

/// How many rows the top of the frame of a window with the title bar of
/// Windows has at `dpi`: its title bar and its frame.
pub(crate) fn top_rows(dpi: u32) -> u32 {
    let mut rect = RECT::default();
    // SAFETY: `rect` is a valid RECT for the function to fill in.
    if unsafe { AdjustWindowRectExForDpi(&mut rect, WS_OVERLAPPEDWINDOW, 0, 0, dpi) } == 0 {
        return 0;
    }
    rect.top.unsigned_abs()
}

/// Extends the frame of DWM `rows` rows into the top of the client area of
/// `window`, or not at all with 0. Returns whether it could.
pub(crate) fn extend_frame(window: HWND, rows: u32) -> bool {
    let Some(dwm) = dwm() else {
        return false;
    };
    let margins = Margins {
        left: 0,
        right: 0,
        top: i32::try_from(rows).unwrap_or(i32::MAX),
        bottom: 0,
    };
    // SAFETY: the function has the signature of dwmapi.h, and `margins`
    // outlives the call.
    unsafe { (dwm.extend)(window, &margins) >= 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_of_windows_is_the_one_of_the_registry() {
        // The registry has it as text, as Windows writes it.
        let key = std::process::Command::new("reg")
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                "/v",
                "CurrentBuildNumber",
            ])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&key.stdout);
        let registry: u32 = text
            .split_whitespace()
            .last()
            .and_then(|build| build.parse().ok())
            .unwrap();
        assert_eq!(build(), Some(registry));
        assert_eq!(draws_no_top_border(), registry < WINDOWS_11);
    }

    #[test]
    fn the_top_of_the_frame_grows_with_the_scale() {
        let at_96 = top_rows(96);
        assert!(at_96 > 20, "{at_96}");
        assert!(top_rows(192) > at_96);
    }
}
