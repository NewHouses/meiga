//! Whether the user can see the window, although it is not minimized
//! (subphase 8.6): it is not cloaked, as on another virtual desktop, and the
//! session of the user is neither locked nor disconnected. ADR 0009 left
//! those cases for this subphase, to measure what knowing them costs.
//!
//! Windows tells the lock and the disconnection of the session to a window
//! that registers with `WTSRegisterSessionNotification`, of `wtsapi32.dll`,
//! with `WM_WTSSESSION_CHANGE`, in no fixed order with `WM_DISPLAYCHANGE` and
//! the other messages of a new connection; the window asks the state of the
//! session at each one. And it tells the cloak of a window with the
//! WinEvents `EVENT_OBJECT_CLOAKED` and `EVENT_OBJECT_UNCLOAKED`, to a hook
//! out of context, which gets them in the message loop of its thread, only
//! for this process; the window asks DWM whether it is cloaked
//! (`DWMWA_CLOAKED`, of `dwmapi.dll`) at each one. meiga does not need those
//! libraries to start: it loads `wtsapi32.dll` once its window is on the
//! screen, and `dwmapi.dll` with the first change of the cloak. Measured on
//! Windows 11, loading `wtsapi32.dll` takes about 2.3 ms, registering 4.7
//! ms, asking the state 0.7 ms, loading `dwmapi.dll` 0.7 ms, and the hook
//! 0.01 ms.

use std::cell::Cell;
use std::ffi::{CStr, c_void};
use std::sync::OnceLock;
use std::{mem, ptr, slice};

use windows_sys::Win32::Foundation::{HANDLE, HMODULE, HWND};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED, OBJID_WINDOW, PostMessageW,
    WINEVENT_OUTOFCONTEXT, WM_APP,
};

use crate::wide;

/// The message of the session changes (`WM_WTSSESSION_CHANGE`), and the
/// changes that it gives in `wParam` that matter for the window.
pub(crate) const WM_WTSSESSION_CHANGE: u32 = 0x02B1;
const WTS_CONSOLE_CONNECT: usize = 1;
const WTS_CONSOLE_DISCONNECT: usize = 2;
const WTS_REMOTE_CONNECT: usize = 3;
const WTS_REMOTE_DISCONNECT: usize = 4;
const WTS_SESSION_LOCK: usize = 7;
const WTS_SESSION_UNLOCK: usize = 8;

/// The message that the hook posts to the window when its cloak changes:
/// `wParam` is 1 if it is cloaked now. After the one of the wake-ups
/// (`WM_APP`).
pub(crate) const WM_CLOAK: u32 = WM_APP + 1;

/// `NOTIFY_FOR_THIS_SESSION`: only the changes of the session of the
/// process.
const NOTIFY_FOR_THIS_SESSION: u32 = 0;

/// `WTS_CURRENT_SESSION`, and `WTSSessionInfoEx` of `WTS_INFO_CLASS`.
const WTS_CURRENT_SESSION: u32 = u32::MAX;
const WTS_SESSION_INFO_EX: i32 = 25;

/// `WTSDisconnected` of `WTS_CONNECTSTATE_CLASS`, and
/// `WTS_SESSIONSTATE_LOCK`, in the `SessionFlags` of `WTSINFOEX_LEVEL1_W`.
const WTS_DISCONNECTED: i32 = 4;
const WTS_SESSIONSTATE_LOCK: i32 = 0;

/// `DWMWA_CLOAKED`: whether DWM hides the window, and why.
const DWMWA_CLOAKED: u32 = 14;

/// What keeps the window out of sight although it is not minimized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Visibility {
    /// The window is cloaked: on another virtual desktop, for example.
    pub cloaked: bool,
    /// The session of the user is locked.
    pub locked: bool,
    /// The session of the user is disconnected: the one of the Remote
    /// Desktop, or the one of the console.
    pub disconnected: bool,
}

impl Visibility {
    /// Whether the user can see the window, unless it is minimized.
    pub const fn seen(self) -> bool {
        !self.cloaked && !self.locked && !self.disconnected
    }

    /// What the session is after `change`, the `wParam` of
    /// `WM_WTSSESSION_CHANGE`, as far as the change says: for when Windows
    /// does not tell the state of the session.
    pub(crate) const fn after(self, change: usize) -> Self {
        let mut next = self;
        match change {
            WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => next.disconnected = false,
            WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => next.disconnected = true,
            WTS_SESSION_LOCK => next.locked = true,
            WTS_SESSION_UNLOCK => next.locked = false,
            _ => {}
        }
        next
    }

    /// With the lock and the connection of the session that Windows tells
    /// now, or, if it does not, as far as `change` says ([`Self::after`]).
    pub(crate) fn of_session(self, change: usize) -> Self {
        match wts().and_then(session) {
            Some((locked, disconnected)) => Self {
                locked,
                disconnected,
                ..self
            },
            None => self.after(change),
        }
    }
}

/// The functions of `wtsapi32.dll` that the window uses.
struct Wts {
    register: RegisterFn,
    unregister: UnregisterFn,
    query: QueryFn,
    free: FreeFn,
}

/// `WTSRegisterSessionNotification`.
type RegisterFn = unsafe extern "system" fn(HWND, u32) -> i32;
/// `WTSUnRegisterSessionNotification`.
type UnregisterFn = unsafe extern "system" fn(HWND) -> i32;
/// `WTSQuerySessionInformationW`.
type QueryFn = unsafe extern "system" fn(HANDLE, u32, i32, *mut *mut u16, *mut u32) -> i32;
/// `WTSFreeMemory`.
type FreeFn = unsafe extern "system" fn(*mut c_void);

/// The functions of `dwmapi.dll` that the window uses.
pub(crate) struct Dwm {
    pub(crate) attribute: AttributeFn,
}

/// `DwmGetWindowAttribute`.
type AttributeFn = unsafe extern "system" fn(HWND, u32, *mut c_void, u32) -> i32;

/// `wtsapi32.dll`, which the first call loads, or `None` if it cannot.
fn wts() -> Option<&'static Wts> {
    static WTS: OnceLock<Option<Wts>> = OnceLock::new();
    WTS.get_or_init(|| {
        let module = system_library("wtsapi32.dll")?;
        let register = function(module, c"WTSRegisterSessionNotification")?;
        let unregister = function(module, c"WTSUnRegisterSessionNotification")?;
        let query = function(module, c"WTSQuerySessionInformationW")?;
        let free = function(module, c"WTSFreeMemory")?;
        // SAFETY: wtsapi32.h declares the four functions with these
        // signatures.
        unsafe {
            Some(Wts {
                register: mem::transmute::<AnyFn, RegisterFn>(register),
                unregister: mem::transmute::<AnyFn, UnregisterFn>(unregister),
                query: mem::transmute::<AnyFn, QueryFn>(query),
                free: mem::transmute::<AnyFn, FreeFn>(free),
            })
        }
    })
    .as_ref()
}

/// `dwmapi.dll`, which the first call loads, or `None` if it cannot.
pub(crate) fn dwm() -> Option<&'static Dwm> {
    static DWM: OnceLock<Option<Dwm>> = OnceLock::new();
    DWM.get_or_init(|| {
        let module = system_library("dwmapi.dll")?;
        let attribute = function(module, c"DwmGetWindowAttribute")?;
        Some(Dwm {
            // SAFETY: dwmapi.h declares the function with this signature.
            attribute: unsafe { mem::transmute::<AnyFn, AttributeFn>(attribute) },
        })
    })
    .as_ref()
}

/// What `GetProcAddress` gives.
type AnyFn = unsafe extern "system" fn() -> isize;

/// The library `name` of System32, loaded for the rest of the process: the
/// functions point into it.
fn system_library(name: &str) -> Option<HMODULE> {
    let name = wide(name);
    // SAFETY: the name is null-terminated, and the flag looks for the
    // library, and the ones that it needs, only in System32.
    let module =
        unsafe { LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
    (!module.is_null()).then_some(module)
}

/// The function `name` of `module`.
fn function(module: HMODULE, name: &CStr) -> Option<AnyFn> {
    // SAFETY: the module is loaded, and the name is null-terminated.
    unsafe { GetProcAddress(module, name.as_ptr().cast()) }
}

/// Whether the session of this process is locked, and whether it is
/// disconnected, as `WTSQuerySessionInformationW` tells, or `None` if it
/// does not.
fn session(wts: &Wts) -> Option<(bool, bool)> {
    let mut buffer = ptr::null_mut();
    let mut bytes = 0;
    // SAFETY: the function has the signature of wtsapi32.h, a null server
    // is this computer, and both pointers are valid for it to fill in.
    let queried = unsafe {
        (wts.query)(
            ptr::null_mut(),
            WTS_CURRENT_SESSION,
            WTS_SESSION_INFO_EX,
            &mut buffer,
            &mut bytes,
        )
    };
    if queried == 0 || buffer.is_null() {
        return None;
    }
    // SAFETY: Windows gives `bytes` bytes at `buffer`, until it is freed.
    let info = unsafe { slice::from_raw_parts(buffer.cast::<u8>(), bytes as usize) };
    let parsed = parse_session(info);
    // SAFETY: the buffer came from WTSQuerySessionInformationW.
    unsafe { (wts.free)(buffer.cast()) };
    parsed
}

/// Whether the session is locked, and whether it is disconnected, from a
/// `WTSINFOEXW` of level 1: its `Level` at the byte 0, and, in the union
/// that follows, aligned for its `LARGE_INTEGER` at the byte 8, the
/// `SessionState` of its `WTSINFOEX_LEVEL1_W` at the byte 12 and its
/// `SessionFlags` at the byte 16. A lock that Windows does not know
/// (`WTS_SESSIONSTATE_UNKNOWN`) is no lock.
fn parse_session(info: &[u8]) -> Option<(bool, bool)> {
    let read = |at: usize| {
        let bytes = info.get(at..at + 4)?;
        Some(i32::from_le_bytes(bytes.try_into().ok()?))
    };
    if read(0)? != 1 {
        return None;
    }
    let state = read(12)?;
    let flags = read(16)?;
    Some((flags == WTS_SESSIONSTATE_LOCK, state == WTS_DISCONNECTED))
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

thread_local! {
    /// The window that this thread follows, for the hook of the cloak.
    static WATCHED: Cell<HWND> = const { Cell::new(ptr::null_mut()) };
}

/// What a window registered to follow whether it can be seen: the
/// notifications of the session, and the hook of the cloak.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Watch {
    registered: bool,
    hook: HWINEVENTHOOK,
}

impl Watch {
    /// Registers `window`, of this thread, for the changes of the session,
    /// and hooks the changes of its cloak. Either can fail: then the window
    /// does not learn of them, and counts as seen.
    pub(crate) fn start(window: HWND) -> Self {
        let registered = wts().is_some_and(|wts| {
            // SAFETY: the function has the signature of wtsapi32.h, and the
            // window is of this thread.
            unsafe { (wts.register)(window, NOTIFY_FOR_THIS_SESSION) != 0 }
        });
        WATCHED.set(window);
        // SAFETY: an out-of-context hook, without a module, for the events
        // of the windows of this process, which this thread gets in its
        // message loop.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_OBJECT_CLOAKED,
                EVENT_OBJECT_UNCLOAKED,
                ptr::null_mut(),
                Some(cloak_changed),
                GetCurrentProcessId(),
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        Self { registered, hook }
    }

    /// Undoes [`Watch::start`] for `window`, before it is destroyed.
    pub(crate) fn stop(self, window: HWND) {
        if self.registered
            && let Some(wts) = wts()
        {
            // SAFETY: the window registered, and still exists.
            unsafe { (wts.unregister)(window) };
        }
        if !self.hook.is_null() {
            // SAFETY: the hook was set by this thread.
            unsafe { UnhookWinEvent(self.hook) };
        }
        WATCHED.set(ptr::null_mut());
    }
}

/// The hook of the cloak: tells the window that this thread follows, with
/// [`WM_CLOAK`], that its cloak changed. Not the changes of its parts, nor
/// the ones of the other windows of the process, such as its menus.
unsafe extern "system" fn cloak_changed(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    if object != OBJID_WINDOW || child != CHILDID_SELF as i32 || window.is_null() {
        return;
    }
    if window != WATCHED.get() {
        return;
    }
    // SAFETY: the window is the one that this thread follows, which exists
    // while it does. If it fails, the window keeps the cloak that it knew.
    unsafe {
        PostMessageW(
            window,
            WM_CLOAK,
            usize::from(event == EVENT_OBJECT_CLOAKED),
            0,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_is_seen_only_without_cloak_lock_or_disconnection() {
        assert!(Visibility::default().seen());
        for unseen in [
            Visibility {
                cloaked: true,
                ..Visibility::default()
            },
            Visibility {
                locked: true,
                ..Visibility::default()
            },
            Visibility {
                disconnected: true,
                ..Visibility::default()
            },
        ] {
            assert!(!unseen.seen(), "{unseen:?}");
        }
    }

    #[test]
    fn each_change_of_the_session_says_what_it_changes() {
        let seen = Visibility::default();
        let cloaked = Visibility {
            cloaked: true,
            ..seen
        };
        let locked = Visibility {
            locked: true,
            ..cloaked
        };
        let away = Visibility {
            disconnected: true,
            ..locked
        };
        assert_eq!(cloaked.after(WTS_SESSION_LOCK), locked);
        assert_eq!(locked.after(WTS_REMOTE_DISCONNECT), away);
        assert_eq!(locked.after(WTS_CONSOLE_DISCONNECT), away);
        assert_eq!(away.after(WTS_REMOTE_CONNECT), locked);
        assert_eq!(away.after(WTS_CONSOLE_CONNECT), locked);
        assert_eq!(locked.after(WTS_SESSION_UNLOCK), cloaked);
        // The cloak is not of the session, and the other changes, such as a
        // logon (5), change nothing.
        for change in [5, 6, 9, 10, 11, 0] {
            assert_eq!(away.after(change), away, "{change}");
        }
    }

    /// A `WTSINFOEXW` of level 1 with `state` and `flags`, as Windows gives
    /// it: 8 bytes of the level, and its padding, before the union.
    fn info(level: i32, state: i32, flags: i32) -> Vec<u8> {
        let mut info = vec![0; 8 + 216];
        info[0..4].copy_from_slice(&level.to_le_bytes());
        info[8..12].copy_from_slice(&7_i32.to_le_bytes());
        info[12..16].copy_from_slice(&state.to_le_bytes());
        info[16..20].copy_from_slice(&flags.to_le_bytes());
        info
    }

    #[test]
    fn the_state_of_the_session_is_read_from_what_windows_gives() {
        // Active (0), unlocked (1); disconnected (4), locked (0).
        assert_eq!(parse_session(&info(1, 0, 1)), Some((false, false)));
        assert_eq!(parse_session(&info(1, 4, 0)), Some((true, true)));
        // A lock that Windows does not know is no lock.
        assert_eq!(parse_session(&info(1, 0, -1)), Some((false, false)));
        // Another level, or too few bytes, say nothing.
        assert_eq!(parse_session(&info(2, 4, 0)), None);
        assert_eq!(parse_session(&info(1, 4, 0)[..19]), None);
        assert_eq!(parse_session(&[]), None);
    }
}
