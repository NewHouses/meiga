//! The taskbars that hide themselves, on the edges of each monitor, where a
//! maximized window with the title bar of meiga leaves a few pixels free, so
//! that the pointer can show them, as in Windows Terminal (subphase 2.9).
//!
//! `SHAppBarMessage` tells where they are, and Explorer answers it: while
//! Explorer does not, it waits, without a limit. A probe on windows-2022,
//! with Explorer suspended, waited 4 s to maximize meiga (subphase 8.6). So,
//! as in Chromium, a thread of its own asks, and the answers stay, by
//! monitor: the window takes the one that there is, or none, and when an
//! answer that changes something comes, it calculates its frame again. The
//! window asks once its first frame is on the screen, and again when Windows
//! tells that the work area, the displays or the taskbar changed: about its
//! monitor, and then about the other ones whose answers it has.

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::{mem, ptr, thread};

use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
    MonitorFromWindow,
};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, MSGFLT_ALLOW, PostMessageW, RegisterWindowMessageW, WM_APP,
};

use crate::wide;

/// The pixels that a maximized window leaves free on an edge where a taskbar
/// hides itself: as many as in Windows Terminal.
const GAP: i32 = 2;

/// The message that the thread posts to the window when an answer changes
/// what the window knows. After the ones of the wake-ups and of the cloak.
pub(crate) const WM_TASKBARS: u32 = WM_APP + 2;

/// The edges of a monitor where a taskbar hides itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Hidden {
    left: bool,
    top: bool,
    right: bool,
    bottom: bool,
}

impl Hidden {
    /// Leaves [`GAP`] pixels of `client`, the client area of a maximized
    /// window, free on those edges.
    pub(crate) fn leave_room(self, client: &mut RECT) {
        if self.left {
            client.left += GAP;
        }
        if self.top {
            client.top += GAP;
        }
        if self.right {
            client.right -= GAP;
        }
        if self.bottom {
            client.bottom -= GAP;
        }
    }
}

/// A monitor, by its rectangle on the screen: its handle can change when
/// the displays do.
type Monitor = (i32, i32, i32, i32);

/// What the window knows of the taskbars, and what it asks.
struct Known {
    /// The answers, by monitor.
    answers: Vec<(Monitor, Hidden)>,
    /// The monitors to ask about, in order: the first one while the thread
    /// asks about it.
    queue: Vec<Monitor>,
    /// Whether the thread runs.
    asking: bool,
    /// The window to tell, as a number, which can go to the thread: one per
    /// process.
    window: usize,
}

impl Known {
    const fn new() -> Self {
        Self {
            answers: Vec::new(),
            queue: Vec::new(),
            asking: false,
            window: 0,
        }
    }

    /// The answer about `monitor`, if there is one.
    fn answer(&self, monitor: Monitor) -> Option<Hidden> {
        self.answers
            .iter()
            .find(|(known, _)| *known == monitor)
            .map(|&(_, hidden)| hidden)
    }

    /// The thread has to ask about `monitor`: after the one that it asks
    /// about now, which may be the same, whose answer may be older than
    /// what changed. Returns whether the thread has to start.
    fn request(&mut self, monitor: Monitor) -> bool {
        if !self.queue.iter().skip(1).any(|&queued| queued == monitor) {
            self.queue.push(monitor);
        }
        !mem::replace(&mut self.asking, true)
    }

    /// Something changed: the thread has to ask about `current`, the monitor
    /// of the window, and then about the other ones that it has answers
    /// about, where the window may go back. Returns whether the thread has
    /// to start.
    fn request_all(&mut self, current: Monitor) -> bool {
        let others: Vec<Monitor> = self
            .answers
            .iter()
            .map(|&(monitor, _)| monitor)
            .filter(|&monitor| monitor != current)
            .collect();
        let start = self.request(current);
        for monitor in others {
            self.request(monitor);
        }
        start
    }

    /// The monitor that the thread asks about next, or `None` when there is
    /// none, and then it ends.
    fn next(&mut self) -> Option<Monitor> {
        let next = self.queue.first().copied();
        if next.is_none() {
            self.asking = false;
        }
        next
    }

    /// The thread has the answer about `monitor`, the first one of the
    /// queue. Returns whether it changes what the window has: without an
    /// answer, the window left no room.
    fn answered(&mut self, monitor: Monitor, hidden: Hidden) -> bool {
        if self.queue.first() == Some(&monitor) {
            self.queue.remove(0);
        }
        let before = match self.answers.iter_mut().find(|(known, _)| *known == monitor) {
            Some((_, known)) => mem::replace(known, hidden),
            None => {
                self.answers.push((monitor, hidden));
                Hidden::default()
            }
        };
        before != hidden
    }
}

static KNOWN: Mutex<Known> = Mutex::new(Known::new());

fn known() -> MutexGuard<'static, Known> {
    // The thread asks without the lock: nothing panics with it.
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The edges of the monitor of `client`, the client area that `window` is
/// going to have, where a taskbar hides itself, as far as the window knows.
/// If it does not know them yet, none: the thread asks, and the window
/// leaves the room when the answer comes.
///
/// The monitor is the one of `client`: Windows sends WM_NCCALCSIZE before it
/// moves the window, which, as it is restored from minimized, is still at
/// (-32000, -32000), and, as Win+Shift+Arrow takes it to another monitor,
/// still on the one that it leaves.
pub(crate) fn hidden(window: HWND, client: &RECT) -> Hidden {
    // SAFETY: `client` is a valid RECT for MonitorFromRect to read, which
    // always gives a monitor with MONITOR_DEFAULTTONEAREST.
    let Some(monitor) = monitor_rect(unsafe { MonitorFromRect(client, MONITOR_DEFAULTTONEAREST) })
    else {
        return Hidden::default();
    };
    let mut known = known();
    if let Some(hidden) = known.answer(monitor) {
        return hidden;
    }
    ask(&mut known, window, monitor);
    Hidden::default()
}

/// Once the first frame of `window` is on the screen: asks about the
/// taskbars of its monitor, and lets Explorer tell it that it created the
/// taskbar again, also if meiga runs as administrator.
pub(crate) fn start(window: HWND) {
    // SAFETY: the window is of this thread, and the message is registered.
    // If it fails, the window does not learn that Explorer restarted.
    unsafe {
        ChangeWindowMessageFilterEx(window, taskbar_created(), MSGFLT_ALLOW, ptr::null_mut())
    };
    ask_again(window);
}

/// Windows told that the work area, the displays or the taskbar changed: the
/// thread asks again about the monitor of `window`, and then about the other
/// ones that it knows. Meanwhile the window keeps the answers that it had.
pub(crate) fn ask_again(window: HWND) {
    // SAFETY: MonitorFromWindow accepts any window, and always gives a
    // monitor with MONITOR_DEFAULTTONEAREST.
    let Some(monitor) =
        monitor_rect(unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) })
    else {
        return;
    };
    let mut known = known();
    known.window = window as usize;
    if known.request_all(monitor) {
        start_thread(&mut known);
    }
}

/// The message that Explorer broadcasts when it creates the taskbar, as
/// after it restarts, or 0 if Windows cannot register it.
pub(crate) fn taskbar_created() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    *MESSAGE.get_or_init(|| {
        let name = wide("TaskbarCreated");
        // SAFETY: the name is null-terminated.
        unsafe { RegisterWindowMessageW(name.as_ptr()) }
    })
}

/// Asks about `monitor` for `window`, starting the thread if it does not
/// run.
fn ask(known: &mut Known, window: HWND, monitor: Monitor) {
    known.window = window as usize;
    if known.request(monitor) {
        start_thread(known);
    }
}

/// Starts the thread, which asks about the monitors of the queue.
fn start_thread(known: &mut Known) {
    let started = thread::Builder::new()
        .name("taskbars".to_owned())
        .spawn(answer);
    if started.is_err() {
        // Without the thread, the window leaves no room: it may ask again
        // later.
        known.queue.clear();
        known.asking = false;
    }
}

/// The thread: asks about one monitor after another, and tells the window
/// when an answer changes what it has.
fn answer() {
    loop {
        let Some(monitor) = known().next() else {
            return;
        };
        let hidden = query(monitor);
        let (changed, window) = {
            let mut known = known();
            (known.answered(monitor, hidden), known.window)
        };
        if changed {
            // SAFETY: a number of a window, which Windows checks: if the
            // window no longer exists, nothing is posted.
            unsafe { PostMessageW(window as HWND, WM_TASKBARS, 0, 0) };
        }
    }
}

/// The rectangle of `monitor` on the screen.
fn monitor_rect(monitor: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid MONITORINFO for GetMonitorInfoW to fill in.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    let rect = info.rcMonitor;
    Some((rect.left, rect.top, rect.right, rect.bottom))
}

/// Asks Explorer where the taskbars of `monitor` hide themselves: on this
/// thread, which may wait for it.
fn query(monitor: Monitor) -> Hidden {
    let Some(app_bar_message) = app_bar_message() else {
        return Hidden::default();
    };
    let mut state = AppBarData::new(0, RECT::default());
    // SAFETY: the function is SHAppBarMessage, and `state` is a valid
    // APPBARDATA for it, which outlives the call.
    if unsafe { app_bar_message(ABM_GETSTATE, &mut state) } & ABS_AUTOHIDE == 0 {
        return Hidden::default();
    }
    let rect = RECT {
        left: monitor.0,
        top: monitor.1,
        right: monitor.2,
        bottom: monitor.3,
    };
    let hides_on = |edge| {
        let mut query = AppBarData::new(edge, rect);
        // SAFETY: as above. It gives the taskbar that hides itself on that
        // edge of the monitor, or 0.
        unsafe { app_bar_message(ABM_GETAUTOHIDEBAREX, &mut query) != 0 }
    };
    Hidden {
        left: hides_on(ABE_LEFT),
        top: hides_on(ABE_TOP),
        right: hides_on(ABE_RIGHT),
        bottom: hides_on(ABE_BOTTOM),
    }
}

/// What `SHAppBarMessage` takes: the `APPBARDATA` of shellapi.h, which
/// windows-sys has in a feature that meiga does not use.
#[repr(C)]
struct AppBarData {
    size: u32,
    window: HWND,
    callback_message: u32,
    edge: u32,
    rect: RECT,
    lparam: LPARAM,
}

// As in shellapi.h for x64, where its members have their natural alignment.
const _: () = assert!(size_of::<AppBarData>() == 48);

impl AppBarData {
    fn new(edge: u32, rect: RECT) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            window: ptr::null_mut(),
            callback_message: 0,
            edge,
            rect,
            lparam: 0,
        }
    }
}

/// `SHAppBarMessage`.
type AppBarFn = unsafe extern "system" fn(u32, *mut AppBarData) -> usize;

/// The messages of `SHAppBarMessage` that say whether the taskbar hides
/// itself, and whether it does on an edge of a monitor.
const ABM_GETSTATE: u32 = 4;
const ABM_GETAUTOHIDEBAREX: u32 = 11;

/// What `ABM_GETSTATE` gives when the taskbar hides itself.
const ABS_AUTOHIDE: usize = 1;

/// The edges of a monitor.
const ABE_LEFT: u32 = 0;
const ABE_TOP: u32 = 1;
const ABE_RIGHT: u32 = 2;
const ABE_BOTTOM: u32 = 3;

/// `SHAppBarMessage`, in `shell32.dll`, which the thread loads the first
/// time that it asks, because it takes about a millisecond. `None` if it
/// cannot.
fn app_bar_message() -> Option<AppBarFn> {
    static FUNCTION: OnceLock<Option<AppBarFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let name = wide("shell32.dll");
        // SAFETY: the name is null-terminated, and the flag looks for the
        // library, and the ones that it needs, only in System32.
        let module =
            unsafe { LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return None;
        }
        // The module is never freed: the function points into it.
        // SAFETY: the module is loaded, and the name is null-terminated.
        let function = unsafe { GetProcAddress(module, c"SHAppBarMessage".as_ptr().cast()) }?;
        // SAFETY: shellapi.h declares SHAppBarMessage with this signature.
        Some(unsafe { mem::transmute::<unsafe extern "system" fn() -> isize, AppBarFn>(function) })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Monitor = (0, 0, 1920, 1080);
    const TWO: Monitor = (1920, 0, 3840, 1080);
    const BOTTOM: Hidden = Hidden {
        left: false,
        top: false,
        right: false,
        bottom: true,
    };

    #[test]
    fn the_room_goes_on_the_edges_where_a_taskbar_hides_itself() {
        let mut client = RECT {
            left: 0,
            top: 0,
            right: 100,
            bottom: 50,
        };
        BOTTOM.leave_room(&mut client);
        assert_eq!(
            (client.left, client.top, client.right, client.bottom),
            (0, 0, 100, 48)
        );
        let all = Hidden {
            left: true,
            top: true,
            right: true,
            bottom: true,
        };
        all.leave_room(&mut client);
        assert_eq!(
            (client.left, client.top, client.right, client.bottom),
            (2, 2, 98, 46)
        );
    }

    #[test]
    fn one_thread_asks_about_each_monitor_once_at_a_time() {
        let mut known = Known::new();
        // The first request starts the thread; the next ones wait in order.
        assert!(known.request(ONE));
        assert!(!known.request(TWO));
        assert!(!known.request(TWO));
        assert_eq!(known.queue, [ONE, TWO]);
        assert_eq!(known.next(), Some(ONE));
        // While it asks about ONE, a change asks again after it.
        assert!(!known.request(ONE));
        assert_eq!(known.queue, [ONE, TWO, ONE]);
        // Without an answer, the window left no room: an answer of none
        // changes nothing, and another one does.
        assert!(!known.answered(ONE, Hidden::default()));
        assert_eq!(known.next(), Some(TWO));
        assert!(known.answered(TWO, BOTTOM));
        assert_eq!(known.next(), Some(ONE));
        assert!(known.answered(ONE, BOTTOM));
        assert_eq!(
            (known.answer(ONE), known.answer(TWO)),
            (Some(BOTTOM), Some(BOTTOM))
        );
        // The same answer again changes nothing.
        assert!(!known.request(TWO));
        assert_eq!(known.next(), Some(TWO));
        assert!(!known.answered(TWO, BOTTOM));
        // With nothing left, the thread ends, and the next request starts it
        // again.
        assert_eq!(known.next(), None);
        assert!(!known.asking);
        assert!(known.request(ONE));
    }

    #[test]
    fn a_change_asks_again_about_every_monitor_that_has_an_answer() {
        let mut known = Known::new();
        assert!(known.request(ONE));
        assert_eq!(known.next(), Some(ONE));
        assert!(known.answered(ONE, BOTTOM));
        assert!(!known.request(TWO));
        assert_eq!(known.next(), Some(TWO));
        assert!(!known.answered(TWO, Hidden::default()));
        assert_eq!(known.next(), None);
        assert_eq!(
            (known.answer(ONE), known.answer(TWO)),
            (Some(BOTTOM), Some(Hidden::default()))
        );
        // The window is on TWO when the taskbars change: the thread asks
        // about TWO first, and then about ONE, where it may go back.
        assert!(known.request_all(TWO));
        assert_eq!(known.queue, [TWO, ONE]);
        // Another change while it asks about TWO: both again, after it.
        assert_eq!(known.next(), Some(TWO));
        assert!(!known.request_all(TWO));
        assert_eq!(known.queue, [TWO, ONE, TWO]);
    }
}
