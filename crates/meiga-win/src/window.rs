//! The main window, its frame timer and the message loop.

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use std::{io, ptr};

use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::mouse::{Button, ClickSettings, DragThreshold, Modifiers};
use meiga_core::saved::Placement;
use meiga_core::ui::titlebar::{Hit, TitleBar, min_client};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_CLASS_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT,
    WAIT_FAILED, WAIT_OBJECT_0, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, EndPaint, GetMonitorInfoW, InvalidateRect,
    MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromPoint, PAINTSTRUCT,
    ScreenToClient, UpdateWindow, ValidateRect,
};
use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CancelWaitableTimer, CreateWaitableTimerExW,
    GetStartupInfoW, INFINITE, STARTF_USESHOWWINDOW, STARTUPINFOW, SetWaitableTimer,
    TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetCapture, GetDoubleClickTime, GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE,
    TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CS_OWNDC, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EnableMenuItem, FlashWindow, GWLP_USERDATA, GetCaretBlinkTime, GetClientRect, GetCursorPos,
    GetForegroundWindow, GetSystemMenu, GetSystemMetrics, GetWindowLongPtrW, GetWindowPlacement,
    GetWindowRect, HCURSOR, HTCAPTION, HTCLIENT, HTCLOSE, HTMAXBUTTON, HTMINBUTTON, HTTOP,
    HTTOPLEFT, IDC_ARROW, IDC_IBEAM, IDC_SIZEWE, IDOK, IsIconic, IsWindow, IsZoomed, KillTimer,
    LoadCursorW, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_OKCANCEL, MF_BYCOMMAND,
    MF_ENABLED, MF_GRAYED, MINMAXINFO, MSG, MWMO_INPUTAVAILABLE, MessageBoxW,
    MsgWaitForMultipleObjectsEx, PM_REMOVE, PeekMessageW, PostMessageW, PostQuitMessage,
    QS_ALLINPUT, RegisterClassExW, SC_CLOSE, SC_KEYMENU, SC_MAXIMIZE, SC_MINIMIZE, SC_MOVE,
    SC_RESTORE, SC_SIZE, SM_CARETBLINKINGENABLED, SM_CXDOUBLECLK, SM_CXDRAG, SM_CXPADDEDBORDER,
    SM_CYDOUBLECLK, SM_CYDRAG, SM_CYSIZEFRAME, SM_REMOTESESSION, SPI_GETCARETTIMEOUT,
    SPI_GETCARETWIDTH, SPI_GETMENUSHOWDELAY, SPI_GETMOUSEHOVERTIME, SPI_GETWHEELSCROLLCHARS,
    SPI_GETWHEELSCROLLLINES, SPI_SETWORKAREA, SW_FORCEMINIMIZE, SW_HIDE, SW_MINIMIZE,
    SW_SHOWDEFAULT, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE, SW_SHOWNA,
    SW_SHOWNOACTIVATE, SW_SHOWNORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetCursor, SetMenuDefaultItem, SetTimer, SetWindowLongPtrW, SetWindowPlacement,
    SetWindowPos, SetWindowTextW, ShowWindow, SystemParametersInfoW, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, USER_DEFAULT_SCREEN_DPI, USER_TIMER_MAXIMUM,
    USER_TIMER_MINIMUM, WINDOWPLACEMENT, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_ENDSESSION, WM_ENTERMENULOOP, WM_ENTERSIZEMOVE, WM_ERASEBKGND, WM_EXITMENULOOP,
    WM_EXITSIZEMOVE, WM_GETICON, WM_GETMINMAXINFO, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN,
    WM_MBUTTONUP, WM_MOUSEMOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCMBUTTONDBLCLK, WM_NCMBUTTONDOWN, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_NCRBUTTONDBLCLK,
    WM_NCRBUTTONDOWN, WM_PAINT, WM_QUERYENDSESSION, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE, WM_SYSCOMMAND, WM_TIMER, WNDCLASSEXW,
    WPF_RESTORETOMAXIMIZED, WS_OVERLAPPEDWINDOW, WindowFromPoint,
};

use crate::event::{
    Event, Handler, HandlerError, NonClient, WM_MOUSELEAVE, WM_WAKE, decode, decode_nonclient,
    point,
};
use crate::icon::Icons;
use crate::keyboard::{Destination, Keyboard, is_keyboard_message};
use crate::taskbars::{self, WM_TASKBARS};
use crate::visibility::{Visibility, WM_CLOAK, WM_WTSSESSION_CHANGE, Watch};
use crate::{Error, colors, dwm, wide};

/// Name of the window class of meiga windows.
const CLASS_NAME: &str = "meiga";

/// Identifier of the window timer that replaces the frame timer while
/// Windows runs its own message loop.
const FRAME_TIMER_ID: usize = 1;

/// The longest time that a caret can stay shown, and then hidden, while it
/// blinks, in milliseconds. Windows Terminal does not make it blink with
/// more: Windows lets the user choose between 200 and 1 200 ms, and
/// `GetCaretBlinkTime` gives `INFINITE` when the caret does not blink.
const MAX_BLINK_MS: u32 = 10_000;

/// How long the caret of Windows blinks before it stops, if Windows does not
/// say: its default value.
const DEFAULT_CARET_TIMEOUT: Duration = Duration::from_secs(5);

/// How long Windows waits before the pointer opens or closes a submenu, if
/// it does not say: its default value, which the menus of meiga wait until
/// the window reads it.
pub const DEFAULT_MENU_DELAY: Duration = Duration::from_millis(400);

/// How long the pointer stays on a part of a window before Windows says that
/// it hovers there, if Windows does not say: its default value, which the
/// tooltips of meiga wait until the window reads it (subphase 8.3).
pub const DEFAULT_HOVER_TIME: Duration = Duration::from_millis(400);

/// Where the flag of the title bar of meiga ([`WindowOptions::title_bar`])
/// is, in the extra bytes of each window of the class: the window procedure
/// reads it also before [`Window::run`], while Windows creates the window
/// and asks for its frame.
const CUSTOM_FRAME: i32 = 0;

/// How far from its left side the top edge of a window resizes it also to
/// the left, in pixels at any scale: as on a window of Windows 11 with the
/// title bar of Windows, which does not scale it.
const TOP_LEFT_CORNER: i32 = 19;

/// How a new window looks.
pub struct WindowOptions<'a> {
    /// The text of the window, which the taskbar shows, and the title bar of
    /// Windows, if the window has it.
    pub title: &'a str,
    /// Whether the window has the title bar of meiga: its client area goes
    /// up to the top of the window, where the title bar of Windows would
    /// be, and the handler draws it, and tells the window what each part of
    /// it is with [`Window::set_title_bar`]. The window keeps the frame of
    /// Windows on its other sides, which resizes it. Without it, the window
    /// has the frame and the title bar of Windows.
    pub title_bar: bool,
    /// Where the window opens, from a restored session (ADR 0050): its
    /// rectangle while it is not maximized, and whether it is maximized. With
    /// `None`, Windows chooses the place and the size.
    pub placement: Option<Placement>,
}

/// The shape of the mouse pointer over the client area of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    /// The arrow: the clicks go to the program in the terminal.
    Arrow,
    /// The I-beam of text: the clicks select text.
    Text,
    /// The arrows to both sides: what is under it can be pulled to them.
    Resize,
}

/// A top-level window.
///
/// It belongs to the thread that creates it. It lives until the user closes
/// it, which ends [`Window::run`], or until it is dropped. It paints nothing
/// by itself: its [`Handler`] paints every pixel.
pub struct Window {
    handle: HWND,
    timer: FrameTimer,
    arrow: HCURSOR,
    text: HCURSOR,
    resize: HCURSOR,
    /// The pointer over the client area.
    pointer: Cell<HCURSOR>,
    /// Whether the window has the title bar of meiga.
    custom: bool,
    /// Whether the window of a restored session was maximized, which it is
    /// again when it shows; `None` without one ([`WindowOptions::placement`]).
    restored: Option<bool>,
    /// What each part of the title bar of meiga is, from the handler.
    title_bar: Cell<Option<TitleBar>>,
    /// What the pointer was over for Windows in the last mouse message: its
    /// answer to `WM_NCHITTEST`, `HTCLIENT` over the client area.
    hit: Cell<u32>,
    /// Whether the window watches for the pointer to leave it.
    leave: Cell<Leave>,
    /// Whether the window asked Windows again to tell when the pointer
    /// leaves, after it went from a part of the window to another, since the
    /// pointer last moved.
    retracked: Cell<bool>,
    /// Whether the user can see the window, although it is not minimized,
    /// as far as it knows ([`Window::watch_visibility`]).
    visibility: Cell<Visibility>,
    /// What it registered to follow it, while it does.
    watch: Cell<Option<Watch>>,
    /// How many rows at the top of the client area the frame of DWM
    /// covers: on Windows 10, with the title bar of meiga, while the window
    /// is not maximized ([`Window::frame_rows`]).
    frame_rows: Cell<u32>,
    /// The icon of the program, for what shows the one of the window.
    icons: Icons,
}

/// Whether the window watches for the pointer to leave it, for
/// [`Event::MouseLeft`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leave {
    /// It does not: the handler did not ask, or the event already came.
    Off,
    /// Windows tells it when the pointer leaves the part of the window where
    /// it is: the client area, or the title bar of meiga or its buttons,
    /// which are not of the client area for Windows.
    Armed,
    /// The pointer went from one of those parts to another, which are all
    /// of the handler: the window asks Windows again when the pointer moves.
    Rearm,
}

impl Window {
    /// Registers the window class, unless this process did, and creates the
    /// window, still hidden.
    pub fn create(options: &WindowOptions<'_>) -> Result<Self, Error> {
        let timer = FrameTimer::new()?;

        // SAFETY: a null name returns the handle of the executable of this
        // process, which stays loaded while the process runs.
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        if instance.is_null() {
            return Err(Error::last("GetModuleHandleW"));
        }

        // SAFETY: all are predefined system cursors, which are loaded
        // without an instance handle, and are never destroyed.
        let (arrow, text, resize) = unsafe {
            (
                LoadCursorW(ptr::null_mut(), IDC_ARROW),
                LoadCursorW(ptr::null_mut(), IDC_IBEAM),
                LoadCursorW(ptr::null_mut(), IDC_SIZEWE),
            )
        };
        if arrow.is_null() || text.is_null() || resize.is_null() {
            return Err(Error::last("LoadCursorW"));
        }

        // No background brush: the handler paints the whole client area in
        // WM_PAINT, so erasing it first would only paint it twice.
        let class_name = wide(CLASS_NAME);
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            // The window has a device context of its own: the frames keep
            // it, instead of getting one and releasing it each time
            // (subphase 9.2).
            style: CS_OWNDC,
            lpfnWndProc: Some(window_proc),
            // The flag of the title bar of meiga (CUSTOM_FRAME).
            cbWndExtra: size_of::<isize>() as i32,
            hInstance: instance,
            hCursor: arrow,
            lpszClassName: class_name.as_ptr(),
            ..Default::default()
        };
        // SAFETY: `class` is fully initialised and its strings are
        // null-terminated and outlive the call, which copies them.
        if unsafe { RegisterClassExW(&class) } == 0 {
            // Another window of this process registered it: the same class.
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS as i32) {
                return Err(Error::new("RegisterClassExW", error));
            }
        }

        let title = wide(options.title);
        // SAFETY: the class is registered, both strings are null-terminated
        // and outlive the call, and the window has no parent, menu or
        // creation data.
        let handle = unsafe {
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null(),
            )
        };
        if handle.is_null() {
            return Err(Error::last("CreateWindowExW"));
        }
        let custom = options.title_bar && own_title_bar(handle);
        if let Some(placement) = &options.placement {
            place(handle, placement);
        }
        let window = Self {
            handle,
            timer,
            arrow,
            text,
            resize,
            pointer: Cell::new(arrow),
            custom,
            restored: options.placement.map(|placement| placement.maximized),
            title_bar: Cell::new(None),
            hit: Cell::new(HTCLIENT),
            leave: Cell::new(Leave::Off),
            retracked: Cell::new(false),
            visibility: Cell::new(Visibility::default()),
            watch: Cell::new(None),
            frame_rows: Cell::new(0),
            icons: Icons::of_program(),
        };
        window.update_frame();
        Ok(window)
    }

    /// The Windows handle of the window, for the functions that draw in it.
    pub const fn handle(&self) -> HWND {
        self.handle
    }

    /// The size of the client area: the window without the frame and the
    /// title bar of Windows.
    pub fn client_size(&self) -> Result<Size, Error> {
        let mut rect = RECT::default();
        // SAFETY: `rect` is a valid RECT for GetClientRect to fill in.
        if unsafe { GetClientRect(self.handle, &mut rect) } == 0 {
            return Err(Error::last("GetClientRect"));
        }
        // The client rectangle starts at (0, 0).
        Ok(Size::new(
            rect.right.max(0) as u32,
            rect.bottom.max(0) as u32,
        ))
    }

    /// The dots per inch of the monitor of the window: 96 at a scale of
    /// 100 %, 120 at 125 % and 144 at 150 %.
    pub fn dpi(&self) -> u32 {
        window_dpi(self.handle)
    }

    /// Whether the user can see the window, although it is not minimized:
    /// as far as it knows, after [`Window::watch_visibility`]; until then,
    /// it can.
    pub fn visibility(&self) -> Visibility {
        self.visibility.get()
    }

    /// From now on, the window follows whether the user can see it,
    /// although it is not minimized ([`Window::visibility`]), and gives
    /// [`Event::VisibilityChanged`] when that changes: whether the session
    /// of the user is locked or disconnected, which it asks now, and whether
    /// the window is cloaked, as on another virtual desktop. It takes some
    /// milliseconds, once (subphase 8.6): for when the first frame is on the
    /// screen. Returns whether its visibility changed, as in a session that
    /// was locked already.
    pub fn watch_visibility(&self) -> bool {
        if self.watch.get().is_some() {
            return false;
        }
        self.watch.set(Some(Watch::start(self.handle)));
        let before = self.visibility.get();
        // Not a change of the session: if Windows does not tell its state,
        // nothing changes.
        let now = before.of_session(0);
        self.visibility.set(now);
        now != before
    }

    /// Stops following whether the user can see the window, before it is
    /// destroyed.
    fn stop_watching(&self) {
        if let Some(watch) = self.watch.take() {
            watch.stop(self.handle);
        }
    }

    /// `WM_WTSSESSION_CHANGE`: the session of the user changed, as `change`
    /// says.
    fn session_changed(&self, state: &State<'_>, change: usize) {
        let visibility = self.visibility.get().of_session(change);
        self.set_visibility(state, visibility);
    }

    /// `WM_CLOAK`: the cloak of the window changed; to `cloaked`, unless DWM
    /// tells otherwise, which it does by the time the message comes.
    fn cloak_changed(&self, state: &State<'_>, cloaked: bool) {
        let cloaked = dwm::is_cloaked(self.handle).unwrap_or(cloaked);
        let visibility = Visibility {
            cloaked,
            ..self.visibility.get()
        };
        self.set_visibility(state, visibility);
    }

    /// The window can, or cannot, be seen as `visibility` says: if that
    /// changed, the handler learns it.
    fn set_visibility(&self, state: &State<'_>, visibility: Visibility) {
        if self.visibility.replace(visibility) != visibility {
            state.dispatch(Event::VisibilityChanged);
        }
    }

    /// How many rows at the top of the client area the frame of DWM covers:
    /// the first one has to be transparent, where DWM draws the top border
    /// of the window, and the others opaque, with an alpha of 255. On
    /// Windows 10, with the title bar of meiga, while the window is not
    /// maximized; otherwise 0 (subphase 8.6).
    pub fn frame_rows(&self) -> u32 {
        self.frame_rows.get()
    }

    /// Extends the frame of DWM as far as [`Window::frame_rows`] has to say
    /// now, or stops: when the window is created, maximized, restored, or
    /// at another scale. Minimized, it keeps what it had, for when it is
    /// restored as it was.
    fn update_frame(&self) {
        if !self.custom || !dwm::draws_no_top_border() || self.is_minimized() {
            return;
        }
        let rows = if self.is_maximized() {
            0
        } else {
            dwm::top_rows(self.dpi())
        };
        if rows != self.frame_rows.get() && dwm::extend_frame(self.handle, rows) {
            self.frame_rows.set(rows);
        }
    }

    /// Whether the window is minimized.
    pub fn is_minimized(&self) -> bool {
        // SAFETY: IsIconic accepts any handle.
        unsafe { IsIconic(self.handle) != 0 }
    }

    /// Whether the window is maximized.
    pub fn is_maximized(&self) -> bool {
        // SAFETY: IsZoomed accepts any handle.
        unsafe { IsZoomed(self.handle) != 0 }
    }

    /// Where the window is, for the saved session (ADR 0049): its rectangle
    /// while it is not maximized, in the coordinates of the work area of the
    /// main monitor, as `GetWindowPlacement` gives it and
    /// `SetWindowPlacement` takes it back, and whether it is maximized; or,
    /// while it is minimized, how it was before. And, since subphase 7.3,
    /// the dots per inch of its monitor, in which its rectangle is.
    pub fn placement(&self) -> Result<Placement, Error> {
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: `placement` is a valid WINDOWPLACEMENT, with its length,
        // for GetWindowPlacement to fill in.
        if unsafe { GetWindowPlacement(self.handle, &mut placement) } == 0 {
            return Err(Error::last("GetWindowPlacement"));
        }
        Ok(Placement {
            dpi: Some(window_dpi(self.handle)),
            ..placement_of(&placement)
        })
    }

    /// Whether the window has the title bar of meiga
    /// ([`WindowOptions::title_bar`]).
    pub const fn has_title_bar(&self) -> bool {
        self.custom
    }

    /// How many pixels at the top of the client area, at `dpi`, resize the
    /// window from its top edge: as many as its frame, while it has the
    /// title bar of meiga and is not maximized, or else none.
    pub fn resize_band(&self, dpi: u32) -> u32 {
        if self.custom && !self.is_maximized() {
            frame(dpi)
        } else {
            0
        }
    }

    /// Tells the window what each part of its title bar is, from the next
    /// time that Windows asks: what drags the window, what resizes it, and
    /// its buttons. Without the title bar of meiga, Windows never asks.
    pub fn set_title_bar(&self, bar: TitleBar) {
        self.title_bar.set(Some(bar));
    }

    /// Minimizes the window, as the button of its title bar does, once the
    /// handler returns.
    pub fn minimize(&self) {
        self.command(SC_MINIMIZE);
    }

    /// Maximizes the window, or restores it if it is maximized, as the button
    /// of its title bar does, once the handler returns.
    pub fn toggle_maximize(&self) {
        self.command(if self.is_maximized() {
            SC_RESTORE
        } else {
            SC_MAXIMIZE
        });
    }

    /// Shows the window, paints it, tells `handler` with [`Event::Shown`],
    /// and delivers its events to it until the window closes.
    ///
    /// While nothing happens, the thread sleeps inside
    /// `MsgWaitForMultipleObjectsEx`, waiting for a message or for the frame
    /// timer, so an idle window uses no CPU. If the handler returns an error,
    /// the window is destroyed, and the error is returned.
    pub fn run(&self, handler: &mut dyn Handler) -> Result<(), HandlerError> {
        let state = State {
            window: self,
            handler: RefCell::new(handler),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(self.handle, &state);

        self.show_first();
        // Paint it before waiting for messages, so that the first frame is
        // on the screen as soon as possible.
        // SAFETY: `self.handle` is a window of this thread.
        let result = if unsafe { UpdateWindow(self.handle) } == 0 {
            Err(Error::last("UpdateWindow"))
        } else {
            state.dispatch(Event::Shown);
            // Once the first frame is on the screen: where the taskbars hide
            // themselves, for when the window is maximized.
            if self.custom {
                taskbars::start(self.handle);
            }
            self.pump(&state)
        };
        if let Some(failure) = state.failure.take() {
            return Err(failure);
        }
        result.map_err(Into::into)
    }

    /// Shows the window for the first time ([`first_show`]). Without a
    /// restored session, `SW_SHOWDEFAULT` honours how the launcher asked to
    /// start the program, minimized or maximized from a shortcut, for
    /// example. With one, the window shows as it was, unless the launcher
    /// asked for another way, which the window reads itself: the placement
    /// of the hidden window took that request of Windows already.
    fn show_first(&self) {
        match first_show(startup_show(), self.restored) {
            // SAFETY: `self.handle` is a window of this thread. The return
            // value is the previous visibility, not an error.
            FirstShow::Default => unsafe {
                ShowWindow(self.handle, SW_SHOWDEFAULT);
            },
            // SAFETY: as above.
            FirstShow::Command(command) => unsafe {
                ShowWindow(self.handle, command);
            },
            FirstShow::Minimized { command, maximized } => {
                // Minimized, and maximized when it is restored, if it was: a
                // placement says both at once, which ShowWindow cannot.
                let mut placement = WINDOWPLACEMENT {
                    length: size_of::<WINDOWPLACEMENT>() as u32,
                    ..Default::default()
                };
                // SAFETY: `placement` is a valid WINDOWPLACEMENT, with its
                // length, for GetWindowPlacement to fill in, and then for
                // SetWindowPlacement to read.
                unsafe {
                    if GetWindowPlacement(self.handle, &mut placement) == 0 {
                        ShowWindow(self.handle, command);
                        return;
                    }
                    placement.showCmd = command as u32;
                    placement.flags = if maximized { WPF_RESTORETOMAXIMIZED } else { 0 };
                    SetWindowPlacement(self.handle, &placement);
                }
            }
        }
    }

    /// Asks for [`Event::FrameTimer`] after `delay`, instead of the one asked
    /// before, if any.
    pub fn start_frame_timer(&self, delay: Duration) -> Result<(), Error> {
        let due_time = due_time(delay);
        // SAFETY: the timer handle is valid while `self` exists, and
        // `due_time` outlives the call. Without a period or a completion
        // routine, the timer is signalled once. Setting it again also
        // clears the signal of the previous time, if it was not waited for.
        let started =
            unsafe { SetWaitableTimer(self.timer.handle, &due_time, 0, None, ptr::null(), 0) };
        if started == 0 {
            return Err(Error::last("SetWaitableTimer"));
        }
        let now = Instant::now();
        self.timer
            .due
            .set(Some(now.checked_add(delay).unwrap_or(now)));
        if self.timer.modal.get() {
            self.start_window_timer(delay)?;
        }
        Ok(())
    }

    /// Cancels the frame timer, if it was started.
    pub fn stop_frame_timer(&self) {
        if self.timer.due.take().is_some() {
            // SAFETY: the timer handle is valid while `self` exists, and
            // KillTimer accepts a timer that does not exist.
            unsafe {
                CancelWaitableTimer(self.timer.handle);
                KillTimer(self.handle, FRAME_TIMER_ID);
            }
        }
    }

    /// Sends all the mouse input to this window, also when the mouse leaves
    /// it, until [`Window::release_mouse`]. For dragging.
    pub fn capture_mouse(&self) {
        // SAFETY: the window is of this thread. The return value is the
        // window that had the capture before.
        unsafe { SetCapture(self.handle) };
    }

    /// Ends [`Window::capture_mouse`].
    pub fn release_mouse(&self) {
        // SAFETY: GetCapture and ReleaseCapture have no preconditions.
        unsafe {
            if GetCapture() == self.handle {
                ReleaseCapture();
            }
        }
    }

    /// Asks for [`Event::MouseLeft`] when the pointer leaves the client
    /// area, once. With the title bar of meiga, which is of the client area
    /// for the handler, also its buttons, it comes when the pointer leaves
    /// the window, or goes to the frame that resizes it.
    pub fn track_mouse_leave(&self) {
        self.leave.set(Leave::Armed);
        self.track(self.hit.get());
    }

    /// Asks Windows to tell when the pointer leaves the part of the window
    /// where it is for Windows, `hit`: the client area, or another part. If
    /// it is elsewhere, Windows tells it at once.
    fn track(&self, hit: u32) {
        let mut flags = TME_LEAVE;
        if hit != HTCLIENT {
            flags |= TME_NONCLIENT;
        }
        let mut track = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: flags,
            hwndTrack: self.handle,
            dwHoverTime: 0,
        };
        // SAFETY: `track` is a valid TRACKMOUSEEVENT for a window of this
        // thread. If it fails, the event does not come, and the pointer
        // only looks over the window for longer.
        unsafe { TrackMouseEvent(&mut track) };
    }

    /// The pointer moved over the window: if it went from a part of the
    /// window to another, asks Windows again to tell when it leaves, now
    /// that the window knows where it is. Not while the window has the
    /// mouse: the handler asks again when it lets the mouse go.
    fn rearm(&self) {
        // SAFETY: GetCapture has no preconditions.
        if self.leave.get() == Leave::Rearm && unsafe { GetCapture() } != self.handle {
            self.leave.set(Leave::Armed);
            self.track(self.hit.get());
        }
    }

    /// Windows says that the pointer left the client area, or another part
    /// of the window.
    fn mouse_left(&self, state: &State<'_>) {
        match self.leave.get() {
            Leave::Off => {}
            // It went between the client area and the title bar of meiga,
            // which are both of the handler. The move that took it there
            // comes after this message, which Windows posted: until then,
            // the window does not know where it is for Windows. It asks again
            // once, which is right if the move already came, and else waits
            // for the move: asking with the wrong part, Windows would tell
            // it at once, again and again, before the move.
            _ if self.custom && self.pointer_inside() => {
                if self.retracked.replace(true) {
                    self.leave.set(Leave::Rearm);
                } else {
                    self.leave.set(Leave::Armed);
                    self.track(self.hit.get());
                }
            }
            _ => {
                self.leave.set(Leave::Off);
                state.dispatch(Event::MouseLeft);
            }
        }
    }

    /// Whether the pointer is over the client area of the window, and not
    /// over another window in front of it. If Windows cannot tell where the
    /// pointer is, as while the client of Remote Desktop is minimized, it
    /// is not.
    fn pointer_inside(&self) -> bool {
        let mut cursor = POINT::default();
        // SAFETY: `cursor` is a valid POINT for GetCursorPos to fill in.
        if unsafe { GetCursorPos(&mut cursor) } == 0 {
            return false;
        }
        // SAFETY: WindowFromPoint has no preconditions.
        (unsafe { WindowFromPoint(cursor) } == self.handle)
            && self.in_client_area(self.client_point(Point::new(cursor.x, cursor.y)))
    }

    /// Whether `at`, a point from the top-left corner of the client area,
    /// is in it.
    fn in_client_area(&self, at: Point) -> bool {
        self.client_size()
            .is_ok_and(|size| Rect::from_size(size).contains_point(at))
    }

    /// Whether the window is the one that the user is using: the
    /// foreground window. A window that a program starts in the background
    /// can have the focus of its thread without being it.
    pub fn is_foreground(&self) -> bool {
        // SAFETY: GetForegroundWindow has no preconditions.
        unsafe { GetForegroundWindow() == self.handle }
    }

    /// Asks Windows for a `WM_PAINT` of `area`, or of the whole window.
    pub fn invalidate(&self, area: Option<Rect>) {
        let rect = area.map(|area| RECT {
            left: area.left,
            top: area.top,
            right: area.right,
            bottom: area.bottom,
        });
        let rect = rect.as_ref().map_or(ptr::null(), ptr::from_ref);
        // SAFETY: the RECT, if there is one, outlives the call. FALSE: do not
        // erase the background first.
        unsafe { InvalidateRect(self.handle, rect, 0) };
    }

    /// Changes the text of the window, which the taskbar and Alt+Tab show,
    /// and the title bar of Windows, if the window has it.
    pub fn set_title(&self, title: &str) {
        let title = wide(title);
        // SAFETY: the window is of this thread, and the string is
        // null-terminated and outlives the call. Windows sends WM_SETTEXT to
        // the window, which DefWindowProcW handles without the handler, so
        // it can be called from the handler.
        unsafe { SetWindowTextW(self.handle, title.as_ptr()) };
    }

    /// Asks to close the window as Alt+F4 does, once the handler returns:
    /// [`Handler::close_requested`] says whether it closes, and then the
    /// message loop of [`Window::run`] ends.
    pub fn close(&self) {
        // SAFETY: PostMessageW accepts any handle, and the message has no
        // parameters. DefWindowProcW destroys the window when it gets it.
        unsafe { PostMessageW(self.handle, WM_CLOSE, 0, 0) };
    }

    /// Changes the pointer over the client area, from the next time that
    /// the mouse moves.
    pub fn set_pointer(&self, pointer: Pointer) {
        self.pointer.set(match pointer {
            Pointer::Arrow => self.arrow,
            Pointer::Text => self.text,
            Pointer::Resize => self.resize,
        });
    }

    /// Asks the user to confirm `text` in a message box with OK and Cancel,
    /// in front of the window, with Cancel chosen. Returns whether the user
    /// chose OK.
    ///
    /// While the box is open, the window keeps receiving messages, but its
    /// events do not reach the handler, which is waiting for this call: a
    /// [`Event::Wake`] is lost, for example, or a new size or scale of the
    /// window. [`Event::MouseLeft`] comes once the box closes, if the
    /// pointer is not over the window then.
    pub fn confirm(&self, title: &str, text: &str) -> bool {
        self.message_box(title, text, MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2) == IDOK
    }

    /// Shows `text` in a message box with OK, in front of the window, and
    /// waits until the user closes it. As with [`Window::confirm`], the
    /// events of the window do not reach the handler meanwhile.
    pub fn alert(&self, title: &str, text: &str) {
        self.message_box(title, text, MB_OK | MB_ICONWARNING);
    }

    /// Shows `text` in a message box of `style`, in front of the window, and
    /// waits until the user closes it. Returns the button that closed it.
    fn message_box(&self, title: &str, text: &str, style: u32) -> i32 {
        let title = wide(title);
        let text = wide(text);
        // SAFETY: the window is of this thread, and both strings are
        // null-terminated and outlive the call.
        let button = unsafe { MessageBoxW(self.handle, text.as_ptr(), title.as_ptr(), style) };
        // The pointer may have left the window while the box was open, and
        // the handler did not learn it: the button that it was over would
        // stay lit until it came back. If it is elsewhere, Windows tells it
        // now.
        self.track_mouse_leave();
        button
    }

    /// What wakes this window up from another thread.
    pub fn waker(&self) -> Waker {
        Waker(self.handle as usize)
    }

    /// The button of the window in the taskbar flashes, if the window is
    /// not the active one, until it is: the bell rang (subphase 8.4), as in
    /// Windows Terminal (`IslandWindow::FlashTaskbar`).
    pub fn flash_taskbar(&self) {
        // SAFETY: the window is of this thread. FALSE: it only flashes
        // while the window is not the active one.
        unsafe { FlashWindow(self.handle, 0) };
    }

    /// Dispatches the messages of this thread until WM_QUIT. Between them,
    /// it sleeps until another message arrives or the frame timer is due.
    fn pump(&self, state: &State<'_>) -> Result<(), Error> {
        let mut message = MSG::default();
        loop {
            // SAFETY: `message` is a valid MSG for PeekMessageW to fill in.
            while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                if message.message == WM_QUIT {
                    return Ok(());
                }
                // SAFETY: `message` holds the message that PeekMessageW has
                // just retrieved.
                unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            // SAFETY: the array has one handle, valid while `self` exists.
            // MWMO_INPUTAVAILABLE also wakes for input that arrived before
            // the call.
            let woke = unsafe {
                MsgWaitForMultipleObjectsEx(
                    1,
                    &self.timer.handle,
                    INFINITE,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                )
            };
            if woke == WAIT_OBJECT_0 {
                self.frame_timer_due(state);
            } else if woke == WAIT_FAILED {
                return Err(Error::last("MsgWaitForMultipleObjectsEx"));
            }
        }
    }

    /// The frame timer, or the window timer that replaces it, is due.
    fn frame_timer_due(&self, state: &State<'_>) {
        // The other of the two timers already delivered it, or it was
        // stopped after it was signalled: CancelWaitableTimer does not clear
        // the signal.
        if self.timer.due.take().is_none() {
            return;
        }
        // SAFETY: the timer handle is valid while `self` exists, and
        // KillTimer accepts a timer that does not exist.
        unsafe {
            CancelWaitableTimer(self.timer.handle);
            KillTimer(self.handle, FRAME_TIMER_ID);
        }
        state.dispatch(Event::FrameTimer);
    }

    /// Windows starts a message loop of its own, which does not wait for the
    /// frame timer: a window timer replaces it until the loop ends.
    fn enter_modal_loop(&self) {
        self.timer.modal.set(true);
        if let Some(due) = self.timer.due.get() {
            // If it fails, the frame waits until the loop of Windows ends.
            let _ = self.start_window_timer(due.saturating_duration_since(Instant::now()));
        }
    }

    fn leave_modal_loop(&self) {
        self.timer.modal.set(false);
        // SAFETY: KillTimer accepts a timer that does not exist.
        unsafe { KillTimer(self.handle, FRAME_TIMER_ID) };
    }

    fn start_window_timer(&self, delay: Duration) -> Result<(), Error> {
        // SAFETY: the window is of this thread, and without a callback the
        // timer posts WM_TIMER.
        if unsafe { SetTimer(self.handle, FRAME_TIMER_ID, timer_millis(delay), None) } == 0 {
            return Err(Error::last("SetTimer"));
        }
        Ok(())
    }

    /// The point of the client area at `on_screen`, a point from the
    /// top-left corner of the screen.
    fn client_point(&self, on_screen: Point) -> Point {
        let mut point = POINT {
            x: on_screen.x,
            y: on_screen.y,
        };
        // SAFETY: the window is of this thread, and `point` is a valid
        // POINT for ScreenToClient to change. If it fails, the point stays.
        unsafe { ScreenToClient(self.handle, &mut point) };
        Point::new(point.x, point.y)
    }

    /// The point from the top-left corner of the screen at `at`, a point of
    /// the client area.
    fn screen_point(&self, at: Point) -> Point {
        let mut point = POINT { x: at.x, y: at.y };
        // SAFETY: the window is of this thread, and `point` is a valid
        // POINT for ClientToScreen to change. If it fails, the point stays.
        unsafe { ClientToScreen(self.handle, &mut point) };
        Point::new(point.x, point.y)
    }

    /// Asks Windows for a command of the menu of the window, such as
    /// `SC_MINIMIZE`, once the handler returns.
    fn command(&self, command: u32) {
        // SAFETY: PostMessageW accepts any handle. DefWindowProcW does the
        // command when it gets the message.
        unsafe { PostMessageW(self.handle, WM_SYSCOMMAND, command as WPARAM, 0) };
    }

    /// What the point `on_screen` of the client area is for Windows, with
    /// the title bar of meiga: its answer to `WM_NCHITTEST`.
    fn hit_test(&self, on_screen: Point) -> u32 {
        let Some(bar) = self.title_bar.get() else {
            return HTCLIENT;
        };
        let at = self.client_point(on_screen);
        // The frame on the left of the client area: the top edge resizes the
        // window also to the left as far from the side of the window as on a
        // window with the title bar of Windows.
        let mut rect = RECT::default();
        // SAFETY: `rect` is a valid RECT for GetWindowRect to fill in.
        let left = if unsafe { GetWindowRect(self.handle, &mut rect) } == 0 {
            0
        } else {
            on_screen.x - at.x - rect.left
        };
        match bar.hit(at, TOP_LEFT_CORNER - left) {
            Hit::Client => HTCLIENT,
            Hit::Caption => HTCAPTION,
            Hit::Top => HTTOP,
            Hit::TopLeft => HTTOPLEFT,
            Hit::Minimize => HTMINBUTTON,
            Hit::Maximize => HTMAXBUTTON,
            Hit::Close => HTCLOSE,
        }
    }

    /// A mouse message of a part of the window that is not of its client
    /// area for Windows, with the title bar of meiga: the title bar, its
    /// buttons, the band that resizes the window from its top edge and the
    /// frame. Returns whether Windows does what it does with the message
    /// too: drag the window, resize it, or maximize it with a double click.
    /// A button that goes down elsewhere than on the buttons of the window
    /// reaches the handler first, as [`Event::FrameMouseDown`].
    fn nonclient_mouse(&self, state: &State<'_>, mouse: NonClient) -> bool {
        self.hit.set(mouse.hit);
        let button = matches!(mouse.hit, HTMINBUTTON | HTMAXBUTTON | HTCLOSE);
        match mouse.event {
            Event::MouseMoved { at, modifiers, .. } => {
                self.retracked.set(false);
                let at = self.client_point(at);
                if self.in_client_area(at) {
                    self.rearm();
                    state.dispatch(Event::MouseMoved {
                        at,
                        button: None,
                        modifiers,
                    });
                } else if self.leave.get() != Leave::Off {
                    // The frame, which resizes the window, is not of the
                    // handler.
                    self.leave.set(Leave::Off);
                    state.dispatch(Event::MouseLeft);
                }
                // Over its buttons, Windows would draw its own ones: the
                // handler draws them. Windows opens the snap layouts of
                // Windows 11 below the button to maximize anyway, because
                // of WM_NCHITTEST.
                !button
            }
            Event::MouseDown {
                button: pressed,
                at,
                modifiers,
            } if button => {
                state.dispatch(Event::MouseDown {
                    button: pressed,
                    at: self.client_point(at),
                    modifiers,
                });
                false
            }
            Event::MouseUp {
                button: released,
                at,
                modifiers,
            } if button => {
                state.dispatch(Event::MouseUp {
                    button: released,
                    at: self.client_point(at),
                    modifiers,
                });
                false
            }
            Event::MouseDown { .. } => {
                state.dispatch(Event::FrameMouseDown);
                true
            }
            // Windows does nothing with the right button on the title bar of
            // meiga: the window opens its menu.
            Event::MouseUp {
                button: Button::Right,
                at,
                ..
            } if mouse.hit == HTCAPTION => {
                self.system_menu(at);
                false
            }
            _ => true,
        }
    }

    /// Opens the menu of the window at `at`, a point from the top-left
    /// corner of the screen, as the title bar of Windows does with the right
    /// button, and does the command that the user chooses.
    ///
    /// The menu runs a message loop of Windows, whose messages reach the
    /// window procedure, and the handler, until it closes; once it closes,
    /// unlike the menu that Windows opens with Alt+Space, the next key
    /// reaches the window.
    fn system_menu(&self, at: Point) {
        // SAFETY: the window is of this thread. FALSE: the menu of the
        // window, and not a copy of the default one.
        let menu = unsafe { GetSystemMenu(self.handle, 0) };
        if menu.is_null() {
            return;
        }
        let maximized = self.is_maximized();
        for (command, enabled) in [
            (SC_RESTORE, maximized),
            (SC_MOVE, !maximized),
            (SC_SIZE, !maximized),
            (SC_MINIMIZE, true),
            (SC_MAXIMIZE, !maximized),
            (SC_CLOSE, true),
        ] {
            let state = if enabled { MF_ENABLED } else { MF_GRAYED };
            // SAFETY: the menu is the one of the window, which lives as long
            // as it. It returns the state before, or -1 without the item.
            unsafe { EnableMenuItem(menu, command, MF_BYCOMMAND | state) };
        }
        // SAFETY: as above. Close is the default item, in bold, as in the
        // menu that Windows opens with Alt+Space.
        unsafe { SetMenuDefaultItem(menu, SC_CLOSE, 0) };
        // SAFETY: the menu and the window are of this thread, and there is no
        // rectangle. TPM_RETURNCMD: it returns the command that the user
        // chose, or 0, instead of sending it.
        let command = unsafe {
            TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                at.x,
                at.y,
                0,
                self.handle,
                ptr::null(),
            )
        };
        if command > 0 {
            self.command(command as u32);
        }
    }

    /// Opens the menu of the window from the keyboard, with Alt+Space: the
    /// window opens it itself, as Windows Terminal does, but below the title
    /// bar of meiga, at the left side of the window, where the terminal
    /// starts, and not at the top left corner of the window (ADR 0027).
    /// Windows would open it in its menu mode, which goes on after Esc closes
    /// the menu, and takes the next key. Returns whether it opened it:
    /// without the title bar of meiga, or minimized, the window leaves it to
    /// Windows.
    fn keyboard_menu(&self) -> bool {
        if !self.custom || self.is_minimized() {
            return false;
        }
        let Some(bar) = self.title_bar.get() else {
            return false;
        };
        self.system_menu(self.screen_point(bar.menu_corner()));
        true
    }

    /// WM_PAINT: the handler paints the area that Windows asks for.
    fn paint(&self, state: &State<'_>) {
        let mut paint = PAINTSTRUCT::default();
        // SAFETY: the window is of this thread, and `paint` is a valid
        // PAINTSTRUCT for BeginPaint to fill in.
        let dc = unsafe { BeginPaint(self.handle, &mut paint) };
        if dc.is_null() {
            // Without a device context nothing can be painted. Validate the
            // window anyway: while it has an area to paint, Windows keeps
            // sending WM_PAINT, and the loop would never sleep.
            // SAFETY: the window is of this thread, and null means all of it.
            unsafe { ValidateRect(self.handle, ptr::null()) };
            return;
        }
        let area = Rect::new(
            paint.rcPaint.left,
            paint.rcPaint.top,
            paint.rcPaint.right,
            paint.rcPaint.bottom,
        );
        let result = state.deliver(|handler, window| handler.paint(window, dc, area));
        // SAFETY: ends the BeginPaint above, with the same PAINTSTRUCT.
        unsafe { EndPaint(self.handle, &paint) };
        state.check(result);
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // The window is usually destroyed already, when the user closed it.
        // SAFETY: IsWindow accepts any handle, and the window is of this
        // thread, because a Window cannot move to another one.
        unsafe {
            if IsWindow(self.handle) != 0 {
                self.stop_watching();
                DestroyWindow(self.handle);
            }
        }
    }
}

/// Gives `window` the title bar of meiga: its client area goes up to its
/// top, and it keeps the frame of Windows on its other sides. Returns
/// whether it has it.
fn own_title_bar(window: HWND) -> bool {
    // SAFETY: the window is of this thread, and its class has the extra
    // bytes of the flag. It returns the flag before, 0.
    unsafe { SetWindowLongPtrW(window, CUSTOM_FRAME, 1) };
    // Windows asks for the frame again, with WM_NCCALCSIZE, now with the
    // flag.
    // SAFETY: the window is of this thread. It keeps its place, size and
    // order.
    let changed = unsafe {
        SetWindowPos(
            window,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    } != 0;
    if !changed {
        // SAFETY: as above.
        unsafe { SetWindowLongPtrW(window, CUSTOM_FRAME, 0) };
    }
    changed && custom_frame(window)
}

/// Whether `window`, of the class of meiga, has the title bar of meiga.
fn custom_frame(window: HWND) -> bool {
    // SAFETY: the windows of the class have the extra bytes of the flag,
    // which are 0 until `own_title_bar` sets them.
    unsafe { GetWindowLongPtrW(window, CUSTOM_FRAME) != 0 }
}

/// The dots per inch of the monitor of `window`.
fn window_dpi(window: HWND) -> u32 {
    // SAFETY: GetDpiForWindow accepts any handle, and returns 0 for one that
    // is not a window.
    match unsafe { GetDpiForWindow(window) } {
        0 => USER_DEFAULT_SCREEN_DPI,
        dpi => dpi,
    }
}

/// The frame of Windows on each side of a window at `dpi`, which resizes it,
/// in pixels: 8 at a scale of 100 %, 9 at 125 %, 11 at 150 % and 13 at
/// 200 %. Most of it is invisible.
fn frame(dpi: u32) -> u32 {
    // SAFETY: GetSystemMetricsForDpi has no preconditions, and gives 0 for a
    // metric that it does not know.
    let metric = |index| unsafe { GetSystemMetricsForDpi(index, dpi) };
    u32::try_from(metric(SM_CXPADDEDBORDER).saturating_add(metric(SM_CYSIZEFRAME))).unwrap_or(0)
}

/// Whether this program runs in a remote session (Remote Desktop). It can
/// change while it runs, for example when the user connects from another
/// computer.
pub fn is_remote_session() -> bool {
    // SAFETY: GetSystemMetrics has no preconditions.
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
}

/// Plays the sound of the errors of Windows, without waiting for it: the
/// bell rang (subphase 8.4), as in Windows Terminal, which plays the same
/// sound of the system, `SystemHand`.
pub fn beep() {
    // SAFETY: MessageBeep has no preconditions.
    unsafe { MessageBeep(MB_ICONERROR) };
}

/// Wakes the message loop of a window up from any thread: the window gives
/// [`Event::Wake`] to its handler, with the number that the call gave, for
/// example to say who woke it up.
///
/// Each call posts a message to the window, which waits in its queue until
/// the loop takes it, and the queue of a thread holds 10 000 at most:
/// whoever calls it should post only a few with the same number while they
/// wait, for example one for each kind of change. Once the window is
/// destroyed, it does nothing.
#[derive(Clone, Debug)]
pub struct Waker(
    /// The handle of the window, as a number, which can go to other threads.
    usize,
);

// The number of a wake-up goes whole in the wParam of its message: meiga is
// only built for x64, where it has 64 bits.
const _: () = assert!(size_of::<WPARAM>() == size_of::<u64>());

impl Waker {
    pub fn wake(&self, number: u64) {
        let number = number as WPARAM;
        // SAFETY: PostMessageW accepts any handle, and fails without effects
        // if the window no longer exists.
        unsafe { PostMessageW(self.0 as HWND, WM_WAKE, number, 0) };
    }

    /// The window that it wakes up.
    pub fn window(&self) -> HWND {
        self.0 as HWND
    }
}

/// How the user wants the text caret, which a terminal also uses for its
/// cursor. The settings can change while meiga runs: for example, Remote
/// Desktop turns blinking off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaretSettings {
    /// How long the caret stays shown, and then hidden, while it blinks, or
    /// `None` if it does not blink. It blinks, as in Windows Terminal, if
    /// `SM_CARETBLINKINGENABLED` says so and `GetCaretBlinkTime` gives a
    /// time of at most 10 s.
    pub blink: Option<Duration>,
    /// How long it blinks before it stops, shown, until there is activity
    /// again: `SPI_GETCARETTIMEOUT`, 5 s by default.
    pub timeout: Duration,
    /// Its width in pixels at a scale of 100 %, `SPI_GETCARETWIDTH`: the
    /// "text cursor thickness" of the accessibility settings, 1 by default.
    pub width: u32,
}

/// The current settings of the caret.
pub fn caret_settings() -> CaretSettings {
    // SAFETY: neither function has preconditions. GetSystemMetrics takes the
    // index as an i32, which the constant fits in.
    let (enabled, blink) = unsafe {
        (
            GetSystemMetrics(SM_CARETBLINKINGENABLED as i32),
            GetCaretBlinkTime(),
        )
    };
    let blink = (enabled != 0 && (1..=MAX_BLINK_MS).contains(&blink))
        .then(|| Duration::from_millis(u64::from(blink)));
    let timeout = system_parameter(SPI_GETCARETTIMEOUT)
        .filter(|&ms| ms > 0)
        .map_or(DEFAULT_CARET_TIMEOUT, |ms| {
            Duration::from_millis(u64::from(ms))
        });
    let width = system_parameter(SPI_GETCARETWIDTH)
        .filter(|&width| width > 0)
        .unwrap_or(1);
    CaretSettings {
        blink,
        timeout,
        width,
    }
}

/// A system parameter that Windows gives as a `DWORD`, or `None` if it
/// fails, for example because the version of Windows does not have it.
fn system_parameter(action: u32) -> Option<u32> {
    let mut value = 0_u32;
    // SAFETY: for these actions, pvParam points to a DWORD that receives the
    // value. 0: the user profile does not change.
    let read = unsafe { SystemParametersInfoW(action, 0, ptr::from_mut(&mut value).cast(), 0) };
    (read != 0).then_some(value)
}

/// What Windows waits, with the pointer on an item of a menu that opens a
/// submenu, before it opens it, and on another item, before it closes it:
/// `SPI_GETMENUSHOWDELAY`, 400 ms if Windows does not say.
pub fn menu_delay() -> Duration {
    system_parameter(SPI_GETMENUSHOWDELAY).map_or(DEFAULT_MENU_DELAY, |ms| {
        Duration::from_millis(u64::from(ms))
    })
}

/// What the pointer stays on a button of the bar before its tooltip shows:
/// the hover time of Windows, `SPI_GETMOUSEHOVERTIME`, 400 ms if Windows
/// does not say.
pub fn hover_time() -> Duration {
    system_parameter(SPI_GETMOUSEHOVERTIME).map_or(DEFAULT_HOVER_TIME, |ms| {
        Duration::from_millis(u64::from(ms))
    })
}

/// What `SPI_GETWHEELSCROLLLINES` gives when a notch of the wheel scrolls
/// a page (`WHEEL_PAGESCROLL`).
const WHEEL_PAGE: u32 = u32::MAX;

/// How the user wants the mouse. The settings can change while meiga
/// runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseSettings {
    /// When two clicks are a double click.
    pub clicks: ClickSettings,
    /// The lines that a notch of the wheel scrolls, 3 by default, or
    /// `None` if it scrolls a page.
    pub wheel_lines: Option<u32>,
    /// The characters that a notch of the wheel to a side scrolls, 3 by
    /// default.
    pub wheel_chars: u32,
}

/// The current settings of the mouse.
pub fn mouse_settings() -> MouseSettings {
    let defaults = ClickSettings::default();
    // SAFETY: neither function has preconditions.
    let (time, width, height) = unsafe {
        (
            GetDoubleClickTime(),
            GetSystemMetrics(SM_CXDOUBLECLK),
            GetSystemMetrics(SM_CYDOUBLECLK),
        )
    };
    let clicks = ClickSettings {
        time: Some(time)
            .filter(|&ms| ms > 0)
            .map_or(defaults.time, |ms| Duration::from_millis(u64::from(ms))),
        width: u32::try_from(width).unwrap_or(defaults.width),
        height: u32::try_from(height).unwrap_or(defaults.height),
    };
    let wheel_lines = match system_parameter(SPI_GETWHEELSCROLLLINES) {
        Some(WHEEL_PAGE) => None,
        Some(lines) => Some(lines),
        None => Some(3),
    };
    MouseSettings {
        clicks,
        wheel_lines,
        wheel_chars: system_parameter(SPI_GETWHEELSCROLLCHARS).unwrap_or(3),
    }
}

/// How far the pointer can go from where a button went down before it
/// drags what is there, in pixels on either side, for a window at `dpi`:
/// `SM_CXDRAG` and `SM_CYDRAG`, which Windows does not scale, as the
/// rectangle of a double click. It can change while meiga runs.
pub fn drag_threshold(dpi: u32) -> DragThreshold {
    // SAFETY: GetSystemMetricsForDpi has no preconditions.
    let metric = |index| unsafe { GetSystemMetricsForDpi(index, dpi) };
    threshold_of(metric(SM_CXDRAG), metric(SM_CYDRAG))
}

/// The threshold of a drag for `x` and `y`, the metrics of Windows. For 0,
/// which Windows gives when it fails, as for a metric that it does not
/// know, and also for a threshold set to 0, the one by default. Windows
/// documents that a negative value is subtracted from the left of the point
/// where the button went down and added to its right, which leaves no
/// point inside, so that any move would start a drag: meiga takes its
/// absolute value, so that a click can still be a click (ADR 0047).
fn threshold_of(x: i32, y: i32) -> DragThreshold {
    let defaults = DragThreshold::default();
    let pixels = |metric: i32, default| match metric {
        0 => default,
        metric => metric.unsigned_abs(),
    };
    DragThreshold {
        x: pixels(x, defaults.x),
        y: pixels(y, defaults.y),
    }
}

/// Shows an error message and waits until the user closes it.
pub fn show_error(title: &str, text: &str) {
    let title = wide(title);
    let text = wide(text);
    // A WM_QUIT waiting in the queue, posted when the window was destroyed,
    // would close the message box at once: its message loop ends when it
    // finds one. Take it out while the box is shown, and post it again
    // after.
    let mut quit = MSG::default();
    // SAFETY: `quit` is a valid MSG for PeekMessageW to fill in.
    let pending =
        unsafe { PeekMessageW(&mut quit, ptr::null_mut(), WM_QUIT, WM_QUIT, PM_REMOVE) } != 0;
    // SAFETY: both strings are null-terminated and outlive the call, and the
    // message box has no owner window.
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
    if pending {
        // SAFETY: PostQuitMessage has no preconditions. The exit code of
        // WM_QUIT is in its wParam.
        unsafe { PostQuitMessage(quit.wParam as i32) };
    }
}

/// The timer of the next frame.
///
/// It is a high-resolution waitable timer, which the message loop waits for
/// together with the messages. A window timer (`SetTimer`) only fires at the
/// ticks of the system clock, every 15.6 ms by default, and would turn 30
/// frames per second into 21. While Windows runs a message loop of its own
/// (when the user moves or resizes the window, or opens its menu), the
/// waitable timer is not waited for, and a window timer replaces it.
struct FrameTimer {
    handle: HANDLE,
    /// When it is due, while it is started.
    due: Cell<Option<Instant>>,
    /// Whether a message loop of Windows is running.
    modal: Cell<bool>,
}

impl FrameTimer {
    fn new() -> Result<Self, Error> {
        let create = |flags| {
            // SAFETY: no security attributes and no name. It returns null on
            // failure.
            unsafe { CreateWaitableTimerExW(ptr::null(), ptr::null(), flags, TIMER_ALL_ACCESS) }
        };
        let mut handle = create(CREATE_WAITABLE_TIMER_HIGH_RESOLUTION);
        if handle.is_null() {
            // Windows 10 has high-resolution timers since version 1803.
            handle = create(0);
        }
        if handle.is_null() {
            return Err(Error::last("CreateWaitableTimerExW"));
        }
        Ok(Self {
            handle,
            due: Cell::new(None),
            modal: Cell::new(false),
        })
    }
}

impl Drop for FrameTimer {
    fn drop(&mut self) {
        // SAFETY: the handle was created in `new`, and nothing else owns it.
        unsafe { CloseHandle(self.handle) };
    }
}

/// What the window procedure needs while [`Window::run`] runs.
struct State<'a> {
    window: &'a Window,
    handler: RefCell<&'a mut dyn Handler>,
    /// The first error of the handler.
    failure: RefCell<Option<HandlerError>>,
    keyboard: Keyboard,
}

impl State<'_> {
    fn dispatch(&self, event: Event) {
        let result = self.deliver(|handler, window| handler.event(window, event));
        self.check(result);
    }

    /// Calls the handler, unless it cannot take more calls.
    fn deliver(
        &self,
        call: impl FnOnce(&mut dyn Handler, &Window) -> Result<(), HandlerError>,
    ) -> Result<(), HandlerError> {
        // After an error, the window is being destroyed: nothing else reaches
        // the handler.
        if self.failure.borrow().is_some() {
            return Ok(());
        }
        // The handler is already running: it called a function that sent a
        // message to the window and waits for it (see `Handler`). The message
        // is not delivered.
        let Ok(mut handler) = self.handler.try_borrow_mut() else {
            return Ok(());
        };
        call(&mut **handler, self.window)
    }

    /// If the handler failed, keeps its error for [`Window::run`] and
    /// destroys the window, which ends the message loop.
    fn check(&self, result: Result<(), HandlerError>) {
        if let Err(error) = result {
            *self.failure.borrow_mut() = Some(error);
            // SAFETY: the window is of this thread. Destroying it posts
            // WM_QUIT (see WM_DESTROY), which ends the message loop.
            unsafe { DestroyWindow(self.window.handle) };
        }
    }

    /// WM_CLOSE: whether the window closes, as the handler says. While the
    /// handler runs, it cannot say it: a message box of it is open, for
    /// example, and the window stays. After an error of the handler, the
    /// window is being destroyed already.
    fn close_requested(&self) -> bool {
        if self.failure.borrow().is_some() {
            return false;
        }
        let Ok(mut handler) = self.handler.try_borrow_mut() else {
            return false;
        };
        let result = handler.close_requested(self.window);
        drop(handler);
        result.unwrap_or_else(|error| {
            self.check(Err(error));
            false
        })
    }
}

/// Stores the state of [`Window::run`] in the window for the window
/// procedure, and removes it when dropped.
struct Installed(HWND);

impl Installed {
    fn new(window: HWND, state: &State<'_>) -> Self {
        // SAFETY: the window is of this thread. The state outlives this
        // guard, which removes the pointer when it is dropped.
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, ptr::from_ref(state) as isize) };
        Self(window)
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        // If the loop failed, the window still exists, and its messages must
        // no longer reach the state, which is about to be dropped.
        // SAFETY: SetWindowLongPtrW fails without effects for a window that
        // no longer exists.
        unsafe { SetWindowLongPtrW(self.0, GWLP_USERDATA, 0) };
    }
}

/// Handles the messages of meiga windows.
unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: GWLP_USERDATA holds 0 or a pointer to the State of the running
    // `Window::run`, which removes it before the State is dropped. The State
    // is only used through shared references.
    let state = unsafe { (GetWindowLongPtrW(window, GWLP_USERDATA) as *const State<'_>).as_ref() };
    match message {
        // The window moved to a monitor with another scale, or the scale of
        // its monitor changed. The handler learns it first, to have its font
        // ready for the size that comes next. The window takes the size and
        // position that Windows suggests, so it keeps its physical size.
        WM_DPICHANGED => {
            if let Some(state) = state {
                // The top of the frame of DWM, at the new scale, for the
                // frame of the new size.
                state.window.update_frame();
                // Both words of wParam have the new DPI: horizontal and
                // vertical, which are the same.
                let dpi = u32::from(wparam as u16);
                state.dispatch(Event::DpiChanged { dpi });
            }
            // SAFETY: for WM_DPICHANGED, `lparam` points to a RECT that is
            // valid while the message is handled.
            let suggested = unsafe { &*(lparam as *const RECT) };
            // SAFETY: `window` is the window that receives the message.
            unsafe {
                SetWindowPos(
                    window,
                    ptr::null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            return 0;
        }
        // The handler paints every pixel in WM_PAINT: say that the background
        // is erased, so that Windows does not paint it first.
        WM_ERASEBKGND => return 1,
        WM_DESTROY => {
            // Before it is destroyed: Windows wants the notifications of the
            // session unregistered while the window exists.
            if let Some(state) = state {
                state.window.stop_watching();
            }
            // SAFETY: PostQuitMessage has no preconditions.
            unsafe { PostQuitMessage(0) };
            return 0;
        }
        // With the title bar of meiga, the client area goes up to the top of
        // the window, and Windows keeps its frame on the other sides.
        WM_NCCALCSIZE if custom_frame(window) => {
            // For WM_NCCALCSIZE, `lparam` points to the rectangle of the
            // window, alone or as the first member of a NCCALCSIZE_PARAMS,
            // and DefWindowProcW leaves the client area in it.
            let rect = lparam as *mut RECT;
            // SAFETY: as above: it is valid while the message is handled.
            let top = unsafe { (*rect).top };
            // SAFETY: the arguments are the ones that Windows passed to this
            // window procedure.
            let result = unsafe { DefWindowProcW(window, message, wparam, lparam) };
            // SAFETY: as above.
            let mut client = unsafe { *rect };
            client.top = top;
            // Maximized, the window goes beyond its monitor as far as its
            // frame on each side: its client area starts below the frame, at
            // the top of the monitor, as with the title bar of Windows.
            // SAFETY: IsZoomed accepts any handle.
            if unsafe { IsZoomed(window) } != 0 {
                client.top += frame(window_dpi(window)) as i32;
                taskbars::hidden(window, &client).leave_room(&mut client);
            }
            // SAFETY: as above.
            unsafe { *rect = client };
            return result;
        }
        // The smallest window has room for the narrowest title bar of meiga,
        // with the frame of Windows on its sides and below it.
        WM_GETMINMAXINFO if custom_frame(window) => {
            let dpi = window_dpi(window);
            let band = frame(dpi);
            let min = min_client(dpi, band);
            let pixels = |value: u32| i32::try_from(value).unwrap_or(i32::MAX);
            // SAFETY: for WM_GETMINMAXINFO, `lparam` points to a MINMAXINFO
            // that is valid while the message is handled.
            let info = unsafe { &mut *(lparam as *mut MINMAXINFO) };
            info.ptMinTrackSize.x = info
                .ptMinTrackSize
                .x
                .max(pixels(min.width.saturating_add(band.saturating_mul(2))));
            info.ptMinTrackSize.y = info
                .ptMinTrackSize
                .y
                .max(pixels(min.height.saturating_add(band)));
            return 0;
        }
        // An answer about the taskbars that hide themselves changed what the
        // window knows: if it is maximized, its frame is calculated again
        // (subphase 8.6).
        WM_TASKBARS => {
            // SAFETY: IsZoomed accepts any handle, and the window is the one
            // that receives the message.
            if custom_frame(window) && unsafe { IsZoomed(window) } != 0 {
                // SAFETY: as above. It sends WM_NCCALCSIZE, which takes the
                // answer now.
                unsafe {
                    SetWindowPos(
                        window,
                        ptr::null_mut(),
                        0,
                        0,
                        0,
                        0,
                        SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
            }
            return 0;
        }
        // The displays, the work area or the taskbar changed: the window asks
        // again where the taskbars hide themselves. Windows goes on with the
        // message as before.
        WM_DISPLAYCHANGE if custom_frame(window) => taskbars::ask_again(window),
        WM_SETTINGCHANGE if custom_frame(window) && wparam == SPI_SETWORKAREA as WPARAM => {
            taskbars::ask_again(window);
        }
        _ if message != 0 && message == taskbars::taskbar_created() && custom_frame(window) => {
            taskbars::ask_again(window);
        }
        _ => {}
    }

    let Some(state) = state else {
        // SAFETY: the arguments are the ones that Windows passed to this
        // window procedure.
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    let this = state.window;
    match message {
        WM_PAINT => this.paint(state),
        // The window closes only if the handler says so (DefWindowProcW
        // destroys it).
        WM_CLOSE => {
            if state.close_requested() {
                // SAFETY: the arguments are the ones that Windows passed to
                // this window procedure.
                return unsafe { DefWindowProcW(window, message, wparam, lparam) };
            }
        }
        WM_TIMER if wparam == FRAME_TIMER_ID => this.frame_timer_due(state),
        // Before the session of the user ends, the handler takes what it
        // has to keep, and the window answers that it can end, as
        // DefWindowProcW does: 0 would tell Windows that meiga stops it.
        WM_QUERYENDSESSION => {
            state.dispatch(Event::QueryEndSession);
            return 1;
        }
        WM_ENDSESSION => state.dispatch(Event::EndSession {
            ending: wparam != 0,
        }),
        WM_ENTERSIZEMOVE => {
            this.enter_modal_loop();
            state.dispatch(Event::SizeMoveStarted);
        }
        WM_EXITSIZEMOVE => {
            this.leave_modal_loop();
            state.dispatch(Event::SizeMoveEnded);
        }
        WM_ENTERMENULOOP => this.enter_modal_loop(),
        WM_EXITMENULOOP => this.leave_modal_loop(),
        // What shows the icon of the window asks for it: the taskbar of each
        // monitor, at its own scale (maintenance M9).
        WM_GETICON if let Some(icon) = this.icons.answer(wparam, lparam, this.dpi()) => {
            return icon as LRESULT;
        }
        // Whether the user can see the window (subphase 8.6).
        WM_WTSSESSION_CHANGE => this.session_changed(state, wparam),
        WM_CLOAK => this.cloak_changed(state, wparam != 0),
        // The colours of Windows, which may be dark or light now (subphase
        // 10.2).
        // SAFETY: the text of a WM_SETTINGCHANGE, if it has one, ends with a
        // null character.
        WM_SETTINGCHANGE if unsafe { colors::changed(wparam, lparam) } => {
            state.dispatch(Event::ColorsChanged);
        }
        // Alt+Space, which the keyboard leaves to Windows, opens the menu of
        // the window: with the title bar of meiga, the window opens its own.
        WM_SYSCOMMAND if is_alt_space(wparam, lparam) => {
            if !this.keyboard_menu() {
                // SAFETY: the arguments are the ones that Windows passed to
                // this window procedure.
                return unsafe { DefWindowProcW(window, message, wparam, lparam) };
            }
        }
        // Over the client area, the pointer that the handler chose.
        WM_SETCURSOR if (lparam & 0xffff) as u32 == HTCLIENT => {
            // SAFETY: the cursor is a system one, loaded in Window::create.
            unsafe { SetCursor(this.pointer.get()) };
            return 1;
        }
        // With the title bar of meiga, what a point of the client area is for
        // Windows: the title bar drags the window, its top edge resizes it,
        // and its buttons are the ones of the window, so that the one to
        // maximize opens the snap layouts of Windows 11.
        WM_NCHITTEST if this.custom => {
            // The frame of Windows, on the sides and below. The answer stays
            // a LRESULT, because HTERROR is negative.
            // SAFETY: the arguments are the ones that Windows passed to this
            // window procedure.
            let default = unsafe { DefWindowProcW(window, message, wparam, lparam) };
            if default != HTCLIENT as LRESULT {
                return default;
            }
            return this.hit_test(point(lparam)) as LRESULT;
        }
        WM_NCMOUSEMOVE..=WM_NCMBUTTONDBLCLK if this.custom => {
            // SAFETY: GetKeyState has no preconditions. The high bit of the
            // state of a key says that it is down, as the thread got the
            // message.
            let down = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
            let modifiers = || Modifiers {
                shift: down(VK_SHIFT),
                alt: down(VK_MENU),
                ctrl: down(VK_CONTROL),
            };
            if let Some(mouse) = decode_nonclient(message, wparam, lparam, modifiers)
                && !this.nonclient_mouse(state, mouse)
            {
                return 0;
            }
            // SAFETY: the arguments are the ones that Windows passed to this
            // window procedure.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        WM_MOUSELEAVE => this.mouse_left(state),
        // Without the title bar of meiga, the handler learns too that a
        // button went down on the title bar or the frame of Windows, before
        // Windows does what it does with it.
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCMBUTTONDOWN | WM_NCMBUTTONDBLCLK
        | WM_NCRBUTTONDOWN | WM_NCRBUTTONDBLCLK => {
            state.dispatch(Event::FrameMouseDown);
            // SAFETY: the arguments are the ones that Windows passed to this
            // window procedure.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        WM_NCMOUSELEAVE if this.custom => {
            this.mouse_left(state);
            // SAFETY: the arguments are the ones that Windows passed to this
            // window procedure.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        _ if is_keyboard_message(message) => {
            let mut send = |key| state.dispatch(Event::Key(key));
            let destination = state
                .keyboard
                .message(window, message, wparam, lparam, &mut send);
            if destination == Destination::Windows {
                // SAFETY: the arguments are the ones that Windows passed to
                // this window procedure.
                return unsafe { DefWindowProcW(window, message, wparam, lparam) };
            }
        }
        _ => {
            match message {
                // The pointer is over the client area for Windows, or the
                // window has the mouse.
                WM_MOUSEMOVE => {
                    this.hit.set(HTCLIENT);
                    this.retracked.set(false);
                    this.rearm();
                }
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_RBUTTONDOWN
                | WM_RBUTTONUP => this.hit.set(HTCLIENT),
                // Maximized or restored: the frame of DWM, before the handler
                // draws the new size.
                WM_SIZE => this.update_frame(),
                _ => {}
            }
            // The mouse messages do not say whether Alt is down. The high
            // bit of the state of the key says it, as the thread got the
            // message.
            // SAFETY: GetKeyState has no preconditions.
            let alt = || unsafe { GetKeyState(i32::from(VK_MENU)) } < 0;
            match decode(message, wparam, lparam, alt) {
                Some(Event::Wheel {
                    at,
                    delta,
                    horizontal,
                    modifiers,
                }) => state.dispatch(Event::Wheel {
                    at: this.client_point(at),
                    delta,
                    horizontal,
                    modifiers,
                }),
                Some(event) => state.dispatch(event),
                // SAFETY: the arguments are the ones that Windows passed to
                // this window procedure.
                None => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
            }
        }
    }
    0
}

/// Where a window is, from what `GetWindowPlacement` gives: the rectangle
/// that it has while it is not maximized nor minimized, at least a pixel
/// wide and high, and whether it is maximized or, while it is minimized,
/// whether it was maximized before.
fn placement_of(placement: &WINDOWPLACEMENT) -> Placement {
    let rect = placement.rcNormalPosition;
    let side = |from: i32, to: i32| {
        u32::try_from(i64::from(to) - i64::from(from))
            .unwrap_or(0)
            .max(1)
    };
    let maximized = match placement.showCmd {
        show if show == SW_SHOWMAXIMIZED as u32 => true,
        // Microsoft says that the flags that GetWindowPlacement gives are
        // always zero, but Windows gives this one to a window that was
        // maximized before it was minimized, which tools/check-session.ps1
        // checks (ADR 0049).
        show if show == SW_SHOWMINIMIZED as u32 => placement.flags & WPF_RESTORETOMAXIMIZED != 0,
        _ => false,
    };
    Placement {
        x: rect.left,
        y: rect.top,
        width: side(rect.left, rect.right),
        height: side(rect.top, rect.bottom),
        dpi: None,
        maximized,
    }
}

/// Puts the hidden window where a restored session says (ADR 0050): its
/// rectangle while it is not maximized, which `SetWindowPlacement` takes in
/// the coordinates of the work area, as `GetWindowPlacement` gave it, and
/// moves onto a monitor if it would be off all of them; and, if the top-left
/// corner that the user sees, without the invisible part of the frame, is
/// still on no monitor, with that corner at the one of the work area of the
/// nearest monitor, as Windows Terminal does, so that its title bar can be
/// reached. On a monitor with other dots per inch than the ones that the
/// session saved, its size goes to them, with the same corner, as Windows
/// Terminal does (subphase 7.3): its client area keeps its size in
/// device-independent pixels ([`scaled`]). It stays hidden: [`Window::run`]
/// shows it, maximized if it was. If Windows refuses, the window stays where
/// it chose.
fn place(handle: HWND, placement: &Placement) {
    let side = |start: i32, length: u32| {
        i32::try_from(i64::from(start) + i64::from(length)).unwrap_or(i32::MAX)
    };
    let set = |width: u32, height: u32| {
        let hidden = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            showCmd: SW_HIDE as u32,
            rcNormalPosition: RECT {
                left: placement.x,
                top: placement.y,
                right: side(placement.x, width),
                bottom: side(placement.y, height),
            },
            ..Default::default()
        };
        // SAFETY: `hidden` is a valid WINDOWPLACEMENT, with its length.
        unsafe { SetWindowPlacement(handle, &hidden) != 0 }
    };
    if !set(placement.width, placement.height) {
        return;
    }
    // On its monitor now, the window has its dots per inch. The size that it
    // has to have also undoes the one that Windows gave it if it scaled it on
    // its way there, with WM_DPICHANGED: a session without them keeps its
    // pixels.
    let dpi = window_dpi(handle);
    let custom = custom_frame(handle);
    let (width, height) = match placement.dpi {
        Some(saved) if saved != dpi => {
            scaled((placement.width, placement.height), saved, dpi, |dpi| {
                if custom { frame(dpi) } else { 0 }
            })
        }
        _ => (placement.width, placement.height),
    };
    let mut now = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    // SAFETY: `now` is a valid WINDOWPLACEMENT, with its length, for
    // GetWindowPlacement to fill in.
    let read = unsafe { GetWindowPlacement(handle, &mut now) } != 0;
    let normal = now.rcNormalPosition;
    let size = (
        i64::from(normal.right) - i64::from(normal.left),
        i64::from(normal.bottom) - i64::from(normal.top),
    );
    let moved = normal.left != placement.x || normal.top != placement.y;
    if (!read || moved || size != (i64::from(width), i64::from(height))) && !set(width, height) {
        return;
    }
    let mut rect = RECT::default();
    // SAFETY: `rect` is a valid RECT for GetWindowRect to fill in, in the
    // coordinates of the screen.
    if unsafe { GetWindowRect(handle, &mut rect) } == 0 {
        return;
    }
    // The top-left corner that the user sees: GetWindowRect counts the frame
    // that resizes the window, mostly invisible, also on its left side, which
    // is off the monitor while the window is against the left side of the
    // leftmost one.
    let corner = POINT {
        x: rect
            .left
            .saturating_add(i32::try_from(frame(window_dpi(handle))).unwrap_or(0)),
        y: rect.top,
    };
    let to = reachable(
        corner,
        // SAFETY: MonitorFromPoint takes any point, and gives no monitor
        // with MONITOR_DEFAULTTONULL if the point is on none.
        |point| unsafe { !MonitorFromPoint(point, MONITOR_DEFAULTTONULL).is_null() },
        |point| {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            // SAFETY: MonitorFromPoint always gives a monitor with
            // MONITOR_DEFAULTTONEAREST, and `info` is a valid MONITORINFO,
            // with its size, for GetMonitorInfoW to fill in.
            let found = unsafe {
                GetMonitorInfoW(MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST), &mut info) != 0
            };
            found.then_some(info.rcWork)
        },
    );
    if let Some(to) = to {
        // SAFETY: `handle` is a window of this thread; the flags keep its
        // size and its place among the other windows.
        unsafe {
            SetWindowPos(
                handle,
                ptr::null_mut(),
                to.x,
                to.y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

/// Where the top-left corner of a window, at `corner` on the screen, has to
/// go so that its title bar can be reached (ADR 0050): nowhere if it is on a
/// monitor, `on_monitor`; otherwise, to the top-left corner of the work
/// area of the nearest monitor, `nearest_work`, if Windows says it.
fn reachable(
    corner: POINT,
    on_monitor: impl Fn(POINT) -> bool,
    nearest_work: impl Fn(POINT) -> Option<RECT>,
) -> Option<POINT> {
    if on_monitor(corner) {
        return None;
    }
    nearest_work(corner).map(|work| POINT {
        x: work.left,
        y: work.top,
    })
}

/// The size of a window of `size` pixels at `from` dots per inch, at `to`
/// (subphase 7.3): its client area keeps its size in device-independent
/// pixels, rounded to the nearest pixel, and the frame of `frame` of each
/// one goes on its sides and below it, as the title bar of meiga has it.
/// With a `frame` of 0, as the windows with the title bar of Windows, all of
/// it is scaled.
fn scaled(size: (u32, u32), from: u32, to: u32, frame: impl Fn(u32) -> u32) -> (u32, u32) {
    if from == 0 || from == to {
        return size;
    }
    let scale = |pixels: u32| {
        let scaled = (u64::from(pixels) * u64::from(to) + u64::from(from) / 2) / u64::from(from);
        u32::try_from(scaled).unwrap_or(u32::MAX)
    };
    let (before, after) = (frame(from), frame(to));
    let width = scale(size.0.saturating_sub(before.saturating_mul(2)))
        .saturating_add(after.saturating_mul(2));
    let height = scale(size.1.saturating_sub(before)).saturating_add(after);
    (width.max(1), height.max(1))
}

/// How a window shows for the first time ([`Window::show_first`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FirstShow {
    /// As its launcher asked: `SW_SHOWDEFAULT`.
    Default,
    /// With this command of `ShowWindow`.
    Command(i32),
    /// Minimized with this command, and, when it is restored, maximized if
    /// `maximized`.
    Minimized { command: i32, maximized: bool },
}

/// How a window shows for the first time, from `launcher`, the command
/// that its launcher asked for in its `STARTUPINFO`, if it asked one, and
/// `restored`, whether the window of a restored session was maximized (ADR
/// 0050). Without a restored session, as the launcher asked. With one, a
/// launcher that asks for it minimized or maximized, as a shortcut can, or
/// hidden, wins; otherwise, the window shows as it was, maximized or not,
/// and without the focus if the launcher asked for that.
fn first_show(launcher: Option<u16>, restored: Option<bool>) -> FirstShow {
    let Some(maximized) = restored else {
        return FirstShow::Default;
    };
    match launcher.map(i32::from) {
        Some(
            command @ (SW_SHOWMINIMIZED | SW_MINIMIZE | SW_SHOWMINNOACTIVE | SW_FORCEMINIMIZE),
        ) => FirstShow::Minimized { command, maximized },
        Some(command @ (SW_SHOWMAXIMIZED | SW_HIDE)) => FirstShow::Command(command),
        _ if maximized => FirstShow::Command(SW_SHOWMAXIMIZED),
        Some(command @ (SW_SHOWNOACTIVATE | SW_SHOWNA)) => FirstShow::Command(command),
        _ => FirstShow::Command(SW_SHOWNORMAL),
    }
}

/// The command of `ShowWindow` that the launcher of this process asked for
/// in its `STARTUPINFO`, if it asked one: a shortcut that runs the program
/// minimized or maximized, for example.
fn startup_show() -> Option<u16> {
    let mut info = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid STARTUPINFOW, with its size, for
    // GetStartupInfoW to fill in.
    unsafe { GetStartupInfoW(&mut info) };
    (info.dwFlags & STARTF_USESHOWWINDOW != 0).then_some(info.wShowWindow)
}

/// Whether a `WM_SYSCOMMAND` is the one of Alt+Space, which opens the menu
/// of the window from the keyboard: `SC_KEYMENU`, with the space. The four
/// low bits of `wparam` are for Windows.
fn is_alt_space(wparam: WPARAM, lparam: LPARAM) -> bool {
    (wparam & 0xfff0) as u32 == SC_KEYMENU && lparam == LPARAM::from(b' ')
}

/// The due time of a waitable timer `delay` from now: negative, because it
/// is relative, in units of 100 ns, and at least one.
fn due_time(delay: Duration) -> i64 {
    -i64::try_from(delay.as_nanos().div_ceil(100))
        .unwrap_or(i64::MAX)
        .max(1)
}

/// The milliseconds of a window timer for `delay`, rounded up, within the
/// limits of `SetTimer`.
fn timer_millis(delay: Duration) -> u32 {
    u32::try_from(delay.as_nanos().div_ceil(1_000_000))
        .unwrap_or(USER_TIMER_MAXIMUM)
        .clamp(USER_TIMER_MINIMUM, USER_TIMER_MAXIMUM)
}

#[cfg(test)]
mod tests {
    use meiga_core::ui::tabbar::{CaptionButton, Layout};
    use windows_sys::Win32::Graphics::Gdi::{GetDC, HDC};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HTBOTTOM, HTLEFT, ICON_BIG, ICON_SMALL, IsWindowVisible, SM_XVIRTUALSCREEN,
        SPI_GETWORKAREA, SW_SHOW, SendMessageW, WM_NCLBUTTONUP,
    };

    use super::*;

    /// Keeps the events that reach it.
    #[derive(Default)]
    struct Recorder(Vec<Event>);

    impl Handler for Recorder {
        fn event(&mut self, _window: &Window, event: Event) -> Result<(), HandlerError> {
            self.0.push(event);
            Ok(())
        }

        fn paint(&mut self, _window: &Window, _dc: HDC, _area: Rect) -> Result<(), HandlerError> {
            Ok(())
        }
    }

    /// Answers whether the window closes, and counts the questions.
    #[derive(Default)]
    struct Closer {
        answer: bool,
        /// It fails instead of answering.
        fails: bool,
        asked: usize,
        /// Whether the window stayed after the handler asked to close it
        /// while it was answering, as from a message box.
        stayed: bool,
    }

    impl Handler for Closer {
        fn event(&mut self, _window: &Window, _event: Event) -> Result<(), HandlerError> {
            Ok(())
        }

        fn paint(&mut self, _window: &Window, _dc: HDC, _area: Rect) -> Result<(), HandlerError> {
            Ok(())
        }

        fn close_requested(&mut self, window: &Window) -> Result<bool, HandlerError> {
            self.asked += 1;
            // SAFETY: the window is of this thread, and the message has no
            // parameters.
            unsafe { SendMessageW(window.handle(), WM_CLOSE, 0, 0) };
            // SAFETY: IsWindow accepts any handle.
            self.stayed = unsafe { IsWindow(window.handle()) } != 0;
            if self.fails {
                return Err("no answer".into());
            }
            Ok(self.answer)
        }
    }

    /// Asks again whether the session of the user can end while it handles
    /// an event, as a message box of it would get it.
    #[derive(Default)]
    struct Busy {
        events: Vec<Event>,
        /// The answer of the window to the second question.
        answer: Option<LRESULT>,
    }

    impl Handler for Busy {
        fn event(&mut self, window: &Window, event: Event) -> Result<(), HandlerError> {
            self.events.push(event);
            if self.answer.is_none() {
                // SAFETY: the window is of this thread, and the message has
                // no parameters.
                let answer = unsafe { SendMessageW(window.handle(), WM_QUERYENDSESSION, 0, 0) };
                self.answer = Some(answer);
            }
            Ok(())
        }

        fn paint(&mut self, _window: &Window, _dc: HDC, _area: Rect) -> Result<(), HandlerError> {
            Ok(())
        }
    }

    /// Sends `message`, with `wparam`, to `window`, with `handler` as its
    /// handler, and returns the answer of the window.
    fn send_to(
        window: &Window,
        handler: &mut dyn Handler,
        message: u32,
        wparam: WPARAM,
    ) -> LRESULT {
        let state = State {
            window,
            handler: RefCell::new(handler),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(window.handle(), &state);
        // SAFETY: the window is of this thread, and the message is handled
        // before the call returns.
        unsafe { SendMessageW(window.handle(), message, wparam, 0) }
    }

    #[test]
    fn the_window_lets_the_session_of_the_user_end_and_tells_the_handler() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        let mut recorder = Recorder::default();
        // Asked, it says that it can end, 1, as DefWindowProcW; and the end
        // is cancelled, or comes.
        assert_eq!(send_to(&window, &mut recorder, WM_QUERYENDSESSION, 0), 1);
        assert_eq!(send_to(&window, &mut recorder, WM_ENDSESSION, 0), 0);
        assert_eq!(send_to(&window, &mut recorder, WM_QUERYENDSESSION, 0), 1);
        assert_eq!(send_to(&window, &mut recorder, WM_ENDSESSION, 1), 0);
        assert_eq!(
            recorder.0,
            [
                Event::QueryEndSession,
                Event::EndSession { ending: false },
                Event::QueryEndSession,
                Event::EndSession { ending: true },
            ]
        );
        // While the handler runs, it does not get the question, and the
        // window says that the session can end all the same.
        let mut busy = Busy::default();
        assert_eq!(send_to(&window, &mut busy, WM_QUERYENDSESSION, 0), 1);
        assert_eq!(busy.answer, Some(1));
        assert_eq!(busy.events, [Event::QueryEndSession]);
        // Without a handler, Windows answers for it.
        // SAFETY: the window is of this thread, and the message has no
        // parameters.
        let answer = unsafe { SendMessageW(window.handle(), WM_QUERYENDSESSION, 0, 0) };
        assert_eq!(answer, 1);
    }

    /// Sends WM_CLOSE to `window`, with `handler` as its handler. Returns
    /// the error of the handler, if it failed.
    fn ask_to_close(window: &Window, handler: &mut dyn Handler) -> Option<HandlerError> {
        let state = State {
            window,
            handler: RefCell::new(handler),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(window.handle(), &state);
        // SAFETY: the window is of this thread, and the message has no
        // parameters.
        unsafe { SendMessageW(window.handle(), WM_CLOSE, 0, 0) };
        state.failure.take()
    }

    #[test]
    fn the_placement_is_the_restored_rectangle_and_whether_it_is_maximized() {
        let placement = |show: i32, flags: u32, rect: RECT| {
            placement_of(&WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                flags,
                showCmd: show as u32,
                rcNormalPosition: rect,
                ..Default::default()
            })
        };
        // On a monitor on the left of the main one.
        let rect = RECT {
            left: -1907,
            top: 64,
            right: 93,
            bottom: 864,
        };
        let normal = Placement {
            x: -1907,
            y: 64,
            width: 2000,
            height: 800,
            dpi: None,
            maximized: false,
        };
        let maximized = Placement {
            maximized: true,
            ..normal
        };
        assert_eq!(placement(SW_SHOWNORMAL, 0, rect), normal);
        assert_eq!(placement(SW_SHOWMAXIMIZED, 0, rect), maximized);
        // Minimized, how it was before.
        assert_eq!(
            placement(SW_SHOWMINIMIZED, WPF_RESTORETOMAXIMIZED, rect),
            maximized
        );
        assert_eq!(placement(SW_SHOWMINIMIZED, 0, rect), normal);
        // The flag counts only while it is minimized.
        assert_eq!(
            placement(SW_SHOWNORMAL, WPF_RESTORETOMAXIMIZED, rect),
            normal
        );
        // A rectangle without width or height has a pixel of each.
        let empty = RECT {
            left: 10,
            top: 20,
            right: 10,
            bottom: 5,
        };
        assert_eq!(
            placement(SW_SHOWNORMAL, 0, empty),
            Placement {
                x: 10,
                y: 20,
                width: 1,
                height: 1,
                dpi: None,
                maximized: false,
            }
        );
        // And the widest one fits.
        let widest = RECT {
            left: i32::MIN,
            top: i32::MIN,
            right: i32::MAX,
            bottom: i32::MAX,
        };
        let widest = placement(SW_SHOWNORMAL, 0, widest);
        assert_eq!((widest.width, widest.height), (u32::MAX, u32::MAX));
    }

    #[test]
    fn a_window_has_a_device_context_of_its_own() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        // SAFETY: GetDC accepts any handle, and what it returns goes away
        // with the window.
        let get = || unsafe { GetDC(window.handle()) };
        let first = get();
        assert!(!first.is_null());
        // A common one would be another, since the first one is still in use.
        assert_eq!(get(), first);
    }

    #[test]
    fn a_window_says_where_it_is() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        // Hidden, as it was created.
        let placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            showCmd: SW_HIDE as u32,
            rcNormalPosition: RECT {
                left: 120,
                top: 80,
                right: 760,
                bottom: 560,
            },
            ..Default::default()
        };
        // SAFETY: the window is of this thread, and `placement` is a valid
        // WINDOWPLACEMENT, with its length.
        let placed = unsafe { SetWindowPlacement(window.handle(), &placement) };
        assert_ne!(placed, 0);
        // With the dots per inch of its monitor, in which its rectangle is.
        assert_eq!(
            window.placement().unwrap(),
            Placement {
                x: 120,
                y: 80,
                width: 640,
                height: 480,
                dpi: Some(window_dpi(window.handle())),
                maximized: false,
            }
        );
    }

    #[test]
    fn a_restored_window_opens_hidden_where_it_was() {
        let saved = Placement {
            x: 120,
            y: 80,
            width: 640,
            height: 480,
            dpi: None,
            maximized: true,
        };
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: Some(saved),
        })
        .unwrap();
        // Hidden, with its rectangle: it is maximized only once it shows.
        // SAFETY: IsWindowVisible accepts any handle.
        assert_eq!(unsafe { IsWindowVisible(window.handle()) }, 0);
        assert_eq!(
            window.placement().unwrap(),
            Placement {
                dpi: Some(window_dpi(window.handle())),
                maximized: false,
                ..saved
            }
        );
        assert_eq!(window.restored, Some(true));
        // A new window, without a saved one, keeps where Windows puts it.
        let new = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        assert_eq!(new.restored, None);
    }

    #[test]
    fn a_restored_window_whose_corner_is_on_no_monitor_goes_onto_one() {
        let mut work = RECT::default();
        // SAFETY: SPI_GETWORKAREA fills in a RECT, which `work` is.
        let read = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0) };
        assert_ne!(read, 0);
        // SAFETY: GetSystemMetrics has no preconditions.
        let left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        // Its top-left corner on the left of all the monitors, in the
        // coordinates of the work area of the main monitor.
        let saved = Placement {
            x: left - 300 - work.left,
            y: 50,
            width: 640,
            height: 480,
            dpi: None,
            maximized: false,
        };
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: Some(saved),
        })
        .unwrap();
        let mut rect = RECT::default();
        // SAFETY: the window is of this thread, and `rect` a valid RECT.
        assert_ne!(unsafe { GetWindowRect(window.handle(), &mut rect) }, 0);
        let corner = POINT {
            x: rect.left,
            y: rect.top,
        };
        // SAFETY: MonitorFromPoint takes any point.
        let monitor = unsafe { MonitorFromPoint(corner, MONITOR_DEFAULTTONULL) };
        assert!(!monitor.is_null(), "the corner stayed off the monitors");
        assert_eq!((rect.right - rect.left, rect.bottom - rect.top), (640, 480));
    }

    #[test]
    fn a_restored_window_against_the_left_side_of_the_monitors_stays_there() {
        let mut work = RECT::default();
        // SAFETY: SPI_GETWORKAREA fills in a RECT, which `work` is.
        let read = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0) };
        assert_ne!(read, 0);
        // SAFETY: GetSystemMetrics has no preconditions.
        let left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        // Its rectangle 4 pixels on the left of all the monitors, which the
        // invisible part of its frame takes at any scale: what the user sees
        // starts on the leftmost monitor.
        let saved = Placement {
            x: left - 4 - work.left,
            y: 50,
            width: 640,
            height: 480,
            dpi: None,
            maximized: false,
        };
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: Some(saved),
        })
        .unwrap();
        let placed = window.placement().unwrap();
        assert_eq!(
            Placement {
                dpi: None,
                ..placed
            },
            saved,
            "the window moved"
        );
    }

    #[test]
    fn a_restored_window_of_other_dots_per_inch_keeps_the_size_of_its_client_area() {
        // The dots per inch of a window of meiga on the main monitor.
        let probe = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: true,
            placement: None,
        })
        .unwrap();
        let dpi = window_dpi(probe.handle());
        // Saved at twice them, and at half them: its client area keeps its
        // size in device-independent pixels, with the same corner. Large
        // enough for the narrowest title bar, and small enough for the
        // screen of 1024 × 768 of the CI.
        for (saved_dpi, size) in [(dpi * 2, (1200, 900)), (dpi / 2, (400, 300))] {
            let saved = Placement {
                x: 120,
                y: 80,
                width: size.0,
                height: size.1,
                dpi: Some(saved_dpi),
                maximized: false,
            };
            let window = Window::create(&WindowOptions {
                title: "meiga",
                title_bar: true,
                placement: Some(saved),
            })
            .unwrap();
            let (width, height) = scaled(size, saved_dpi, dpi, frame);
            assert_eq!(
                window.placement().unwrap(),
                Placement {
                    width,
                    height,
                    dpi: Some(dpi),
                    ..saved
                },
                "saved at {saved_dpi} dots per inch"
            );
        }
        // At the same ones, or without them, as it was: smaller than the
        // screen of 1024 × 768 of the CI, to which Windows limits a window.
        for saved_dpi in [Some(dpi), None] {
            let saved = Placement {
                x: 120,
                y: 80,
                width: 800,
                height: 600,
                dpi: saved_dpi,
                maximized: false,
            };
            let window = Window::create(&WindowOptions {
                title: "meiga",
                title_bar: true,
                placement: Some(saved),
            })
            .unwrap();
            assert_eq!(
                window.placement().unwrap(),
                Placement {
                    dpi: Some(dpi),
                    ..saved
                }
            );
        }
    }

    #[test]
    fn a_size_at_other_dots_per_inch_keeps_its_client_area() {
        // The frame of Windows at 100 %, 150 % and 200 %.
        let frame = |dpi| match dpi {
            96 => 8,
            144 => 11,
            192 => 13,
            _ => unreachable!("{dpi}"),
        };
        // 1258 × 789 pixels of client area at 150 % are 839 × 526 at 100 %,
        // with the frame of 100 % around them.
        assert_eq!(scaled((1280, 800), 144, 96, frame), (855, 534));
        assert_eq!(scaled((855, 534), 96, 192, frame), (1704, 1065));
        // Without a frame, all of it.
        assert_eq!(scaled((1280, 800), 144, 96, |_| 0), (853, 533));
        // At the same dots per inch, or without them, as it was.
        assert_eq!(scaled((1280, 800), 96, 96, frame), (1280, 800));
        assert_eq!(scaled((1280, 800), 0, 96, frame), (1280, 800));
        // A window smaller than its frame keeps the frame, and never 0.
        assert_eq!(scaled((10, 5), 144, 96, frame), (16, 8));
        assert_eq!(scaled((10, 5), 144, 96, |_| 0), (7, 3));
        assert_eq!(scaled((1, 1), 192, 96, |_| 0), (1, 1));
    }

    #[test]
    fn a_restored_window_of_other_dots_per_inch_whose_corner_is_on_no_monitor_goes_onto_one() {
        // The dots per inch of a window on the main monitor.
        let probe = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        let dpi = window_dpi(probe.handle());
        let mut work = RECT::default();
        // SAFETY: SPI_GETWORKAREA fills in a RECT, which `work` is.
        let read = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0) };
        assert_ne!(read, 0);
        // SAFETY: GetSystemMetrics has no preconditions.
        let left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        // Saved at twice them, with its top-left corner on the left of all
        // the monitors: once it has the size of its dots per inch, half of
        // it with the title bar of Windows, its corner goes onto one too.
        let saved = Placement {
            x: left - 300 - work.left,
            y: 50,
            width: 1200,
            height: 900,
            dpi: Some(dpi * 2),
            maximized: false,
        };
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: Some(saved),
        })
        .unwrap();
        let mut rect = RECT::default();
        // SAFETY: the window is of this thread, and `rect` a valid RECT.
        assert_ne!(unsafe { GetWindowRect(window.handle(), &mut rect) }, 0);
        let corner = POINT {
            x: rect.left,
            y: rect.top,
        };
        // SAFETY: MonitorFromPoint takes any point.
        let monitor = unsafe { MonitorFromPoint(corner, MONITOR_DEFAULTTONULL) };
        assert!(!monitor.is_null(), "the corner stayed off the monitors");
        assert_eq!((rect.right - rect.left, rect.bottom - rect.top), (600, 450));
    }

    #[test]
    fn a_corner_on_no_monitor_goes_to_the_work_area_of_the_nearest_one() {
        let work = RECT {
            left: 1920,
            top: 40,
            right: 3840,
            bottom: 1200,
        };
        let corner = POINT { x: -500, y: 300 };
        let to = |on: bool, nearest: Option<RECT>| {
            reachable(corner, |_| on, |_| nearest).map(|to| (to.x, to.y))
        };
        assert_eq!(to(false, Some(work)), Some((1920, 40)));
        // On a monitor, it stays.
        assert_eq!(to(true, Some(work)), None);
        // And without a nearest monitor, too.
        assert_eq!(to(false, None), None);
    }

    #[test]
    fn a_restored_window_shows_as_it_was_unless_its_launcher_asks_otherwise() {
        let show = |launcher: Option<i32>, restored| {
            first_show(launcher.map(|command| command as u16), restored)
        };
        // Without a restored session, as the launcher asked.
        assert_eq!(show(None, None), FirstShow::Default);
        assert_eq!(show(Some(SW_SHOWMINIMIZED), None), FirstShow::Default);
        // With one, as it was.
        for launcher in [
            None,
            Some(SW_SHOWNORMAL),
            Some(SW_SHOW),
            Some(SW_SHOWDEFAULT),
        ] {
            assert_eq!(
                show(launcher, Some(false)),
                FirstShow::Command(SW_SHOWNORMAL)
            );
            assert_eq!(
                show(launcher, Some(true)),
                FirstShow::Command(SW_SHOWMAXIMIZED)
            );
        }
        // A launcher that asks for it minimized, maximized or hidden wins:
        // minimized, it is restored maximized if it was.
        for command in [
            SW_SHOWMINIMIZED,
            SW_MINIMIZE,
            SW_SHOWMINNOACTIVE,
            SW_FORCEMINIMIZE,
        ] {
            for maximized in [false, true] {
                assert_eq!(
                    show(Some(command), Some(maximized)),
                    FirstShow::Minimized { command, maximized }
                );
            }
        }
        assert_eq!(
            show(Some(SW_SHOWMAXIMIZED), Some(false)),
            FirstShow::Command(SW_SHOWMAXIMIZED)
        );
        assert_eq!(show(Some(SW_HIDE), Some(true)), FirstShow::Command(SW_HIDE));
        // One that asks for it without the focus keeps that, unless it was
        // maximized.
        for command in [SW_SHOWNOACTIVATE, SW_SHOWNA] {
            assert_eq!(
                show(Some(command), Some(false)),
                FirstShow::Command(command)
            );
            assert_eq!(
                show(Some(command), Some(true)),
                FirstShow::Command(SW_SHOWMAXIMIZED)
            );
        }
    }

    #[test]
    fn the_window_closes_only_if_the_handler_says_so() {
        let create = || {
            Window::create(&WindowOptions {
                title: "meiga",
                title_bar: false,
                placement: None,
            })
            .unwrap()
        };
        // SAFETY: IsWindow accepts any handle.
        let exists = |window: &Window| unsafe { IsWindow(window.handle()) } != 0;
        let window = create();
        let mut closer = Closer::default();
        assert!(ask_to_close(&window, &mut closer).is_none());
        // Asked to close again while it answers, it is not asked: the window
        // stays.
        assert_eq!((closer.asked, closer.stayed), (1, true));
        assert!(exists(&window));

        closer.answer = true;
        assert!(ask_to_close(&window, &mut closer).is_none());
        assert_eq!((closer.asked, closer.stayed), (2, true));
        assert!(!exists(&window));
        // A handler that does not answer lets it close.
        let window = create();
        assert!(ask_to_close(&window, &mut Recorder::default()).is_none());
        assert!(!exists(&window));
        // A failure of the handler destroys it, with the error.
        let window = create();
        let mut failing = Closer {
            fails: true,
            ..Closer::default()
        };
        let failure = ask_to_close(&window, &mut failing);
        assert!(!exists(&window));
        assert_eq!(
            failure.map(|error| error.to_string()).as_deref(),
            Some("no answer")
        );
    }

    /// The rectangle of the window on the screen.
    fn window_rect(window: &Window) -> RECT {
        let mut rect = RECT::default();
        // SAFETY: `rect` is a valid RECT for GetWindowRect to fill in.
        unsafe { GetWindowRect(window.handle(), &mut rect) };
        rect
    }

    /// Gives the window `width` × `height` pixels, or as many as it can have.
    fn resize(window: &Window, width: i32, height: i32) {
        // SAFETY: the window is of this thread. It keeps its place and order.
        unsafe {
            SetWindowPos(
                window.handle(),
                ptr::null_mut(),
                0,
                0,
                width,
                height,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }

    /// Sends a mouse message of the frame to the window, at `at`, a point of
    /// its client area.
    fn send(window: &Window, message: u32, hit: u32, at: Point) -> LRESULT {
        let mut point = POINT { x: at.x, y: at.y };
        // SAFETY: the window is of this thread, and `point` is a valid POINT
        // for ClientToScreen to change.
        unsafe { ClientToScreen(window.handle(), &mut point) };
        // The screen point in two signed words, as Windows sends it.
        let lparam = (point.x as u16 as LPARAM) | ((point.y as u16 as LPARAM) << 16);
        // SAFETY: the window is of this thread, and the message is handled
        // before the call returns.
        unsafe { SendMessageW(window.handle(), message, hit as WPARAM, lparam) }
    }

    fn center(rect: Rect) -> Point {
        Point::new(
            rect.left + (rect.right - rect.left) / 2,
            rect.top + (rect.bottom - rect.top) / 2,
        )
    }

    // Each test that creates a window registers the class, unless another
    // one did.
    #[test]
    fn a_new_scale_reaches_the_handler_before_the_new_size() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        let mut recorder = Recorder::default();
        {
            let state = State {
                window: &window,
                handler: RefCell::new(&mut recorder),
                failure: RefCell::new(None),
                keyboard: Keyboard::default(),
            };
            let _installed = Installed::new(window.handle(), &state);
            let suggested = RECT {
                left: 40,
                top: 30,
                right: 817,
                bottom: 585,
            };
            // SAFETY: the window is of this thread, and the rectangle
            // outlives the call, which handles the message.
            unsafe {
                SendMessageW(
                    window.handle(),
                    WM_DPICHANGED,
                    144 | (144 << 16),
                    ptr::from_ref(&suggested) as LPARAM,
                )
            };
        }
        let rect = window_rect(&window);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (40, 30, 817, 585)
        );
        let resized = Event::Resized {
            size: window.client_size().unwrap(),
            minimized: false,
        };
        let events = &recorder.0;
        assert_eq!(events.first(), Some(&Event::DpiChanged { dpi: 144 }));
        assert!(events.contains(&resized), "{events:?}");
    }

    #[test]
    fn a_window_answers_with_the_icon_of_the_scale_that_it_is_asked_for() {
        let mut window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        window.icons = Icons::of_windows();
        let mut recorder = Recorder::default();
        let state = State {
            window: &window,
            handler: RefCell::new(&mut recorder),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(window.handle(), &state);
        let ask = |kind: u32, dpi: LPARAM| {
            // SAFETY: the window is of this thread, and the message has no
            // pointers.
            unsafe { SendMessageW(window.handle(), WM_GETICON, kind as WPARAM, dpi) }
        };
        let icon = |kind: u32, dpi: LPARAM| {
            let icon = window.icons.answer(kind as WPARAM, dpi, 0).unwrap();
            icon as LRESULT
        };
        assert_eq!(ask(ICON_BIG, 144), icon(ICON_BIG, 144));
        // The test is not aware of the DPI: the window is at 96.
        assert_eq!(ask(ICON_BIG, 0), icon(ICON_BIG, 96));
        assert_eq!(ask(ICON_SMALL, 0), icon(ICON_SMALL, 96));
    }

    #[test]
    fn the_title_bar_of_meiga_tells_windows_what_each_of_its_parts_is() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: true,
            placement: None,
        })
        .unwrap();
        assert!(window.has_title_bar());
        resize(&window, 800, 600);
        // The test is not aware of the DPI: 96.
        let dpi = window.dpi();
        let band = frame(dpi);
        let side = i32::try_from(band).unwrap();
        assert!(side > 0);
        assert_eq!(window.resize_band(dpi), band);

        // The client area goes up to the top of the window, and the frame of
        // Windows stays on the other sides.
        let rect = window_rect(&window);
        assert_eq!(
            window.client_point(Point::new(rect.left, rect.top)),
            Point::new(-side, 0)
        );
        let size = window.client_size().unwrap();
        assert_eq!(
            (
                i32::try_from(size.width).unwrap() + 2 * side,
                i32::try_from(size.height).unwrap() + side
            ),
            (rect.right - rect.left, rect.bottom - rect.top)
        );

        let mut recorder = Recorder::default();
        let layout = Layout::new(dpi, size.width, 3, band);
        let close = center(layout.caption(CaptionButton::Close));
        let left_frame = Point::new(-side / 2, 100);
        let drag = Point::new(layout.captions().left - 1, side + 5);
        {
            let state = State {
                window: &window,
                handler: RefCell::new(&mut recorder),
                failure: RefCell::new(None),
                keyboard: Keyboard::default(),
            };
            let _installed = Installed::new(window.handle(), &state);
            window.set_title_bar(TitleBar::new(&layout, false));
            let captions = layout.captions();
            let corner = TOP_LEFT_CORNER - side;
            let bottom = i32::try_from(size.height).unwrap();
            for (at, expected) in [
                (center(layout.caption(CaptionButton::Minimize)), HTMINBUTTON),
                (center(layout.caption(CaptionButton::Maximize)), HTMAXBUTTON),
                (close, HTCLOSE),
                (center(layout.tab(0)), HTCLIENT),
                (drag, HTCAPTION),
                (Point::new(captions.left - 1, 0), HTTOP),
                (Point::new(corner, 0), HTTOP),
                (Point::new(corner - 1, 0), HTTOPLEFT),
                (left_frame, HTLEFT),
                (Point::new(100, bottom + side / 2), HTBOTTOM),
            ] {
                let hit = send(&window, WM_NCHITTEST, 0, at);
                assert_eq!(hit, expected as LRESULT, "{at:?}");
            }

            // The handler draws the buttons of the window, and gets their
            // clicks.
            send(&window, WM_NCLBUTTONDOWN, HTCLOSE, close);
            send(&window, WM_NCLBUTTONUP, HTCLOSE, close);
            // The frame, which resizes the window, is not of the handler.
            window.track_mouse_leave();
            send(&window, WM_NCMOUSEMOVE, HTLEFT, left_frame);
            // But it learns first that a button went down on it, or on the
            // room to drag the window, also as a double click.
            send(&window, WM_NCRBUTTONDOWN, HTLEFT, left_frame);
            send(&window, WM_NCMBUTTONDBLCLK, HTCAPTION, drag);
        }
        let modifiers = Modifiers::default();
        assert_eq!(
            recorder.0,
            [
                Event::MouseDown {
                    button: Button::Left,
                    at: close,
                    modifiers,
                },
                Event::MouseUp {
                    button: Button::Left,
                    at: close,
                    modifiers,
                },
                Event::MouseLeft,
                Event::FrameMouseDown,
                Event::FrameMouseDown,
            ]
        );

        // The smallest window has room for the narrowest title bar.
        resize(&window, 100, 10);
        let rect = window_rect(&window);
        let min = min_client(dpi, band);
        assert_eq!(
            (rect.right - rect.left, rect.bottom - rect.top),
            (
                i32::try_from(min.width + 2 * band).unwrap(),
                i32::try_from(min.height + band).unwrap()
            )
        );
    }

    #[test]
    fn without_the_title_bar_of_meiga_the_handler_learns_of_the_buttons_on_the_frame() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        assert!(!window.has_title_bar());
        let mut recorder = Recorder::default();
        {
            let state = State {
                window: &window,
                handler: RefCell::new(&mut recorder),
                failure: RefCell::new(None),
                keyboard: Keyboard::default(),
            };
            let _installed = Installed::new(window.handle(), &state);
            // On the title bar of Windows, above the client area, and on its
            // frame, the buttons that go down reach the handler first, also
            // as a double click; the moves and the buttons that go up do
            // not.
            let title = Point::new(50, -10);
            let left_frame = Point::new(-2, 50);
            send(&window, WM_NCMOUSEMOVE, HTCAPTION, title);
            send(&window, WM_NCMBUTTONDOWN, HTCAPTION, title);
            send(&window, WM_NCLBUTTONUP, HTCAPTION, title);
            send(&window, WM_NCRBUTTONDBLCLK, HTLEFT, left_frame);
        }
        assert_eq!(recorder.0, [Event::FrameMouseDown, Event::FrameMouseDown]);
    }

    #[test]
    fn only_alt_and_the_space_open_the_menu_of_the_window_of_meiga() {
        let menu = SC_KEYMENU as WPARAM;
        assert!(is_alt_space(menu, LPARAM::from(b' ')));
        // The four low bits are for Windows.
        assert!(is_alt_space(menu | 0xf, LPARAM::from(b' ')));
        // Alt alone, and Alt with a letter, are for a menu bar.
        assert!(!is_alt_space(menu, 0));
        assert!(!is_alt_space(menu, LPARAM::from(b'f')));
        assert!(!is_alt_space(SC_CLOSE as WPARAM, LPARAM::from(b' ')));
    }

    #[test]
    fn waitable_timers_count_in_hundreds_of_nanoseconds_from_now() {
        assert_eq!(due_time(Duration::from_micros(33_334)), -333_340);
        assert_eq!(due_time(Duration::from_nanos(150)), -2);
        assert_eq!(due_time(Duration::ZERO), -1);
    }

    #[test]
    fn window_timers_round_up_within_their_limits() {
        assert_eq!(timer_millis(Duration::from_micros(33_334)), 34);
        assert_eq!(timer_millis(Duration::from_millis(2)), USER_TIMER_MINIMUM);
        assert_eq!(timer_millis(Duration::MAX), USER_TIMER_MAXIMUM);
    }

    #[test]
    fn the_tooltips_wait_for_the_hover_time_of_windows() {
        // A pause, 400 ms unless the user changed it.
        let ms = system_parameter(SPI_GETMOUSEHOVERTIME).unwrap();
        assert!(ms > 0);
        assert_eq!(hover_time(), Duration::from_millis(u64::from(ms)));
    }

    #[test]
    fn the_drag_threshold_is_the_one_of_windows_at_any_scale() {
        // SAFETY: GetSystemMetrics has no preconditions.
        let system = unsafe { (GetSystemMetrics(SM_CXDRAG), GetSystemMetrics(SM_CYDRAG)) };
        let threshold = drag_threshold(USER_DEFAULT_SCREEN_DPI);
        assert_eq!(threshold, threshold_of(system.0, system.1));
        for dpi in [120, 144, 192] {
            assert_eq!(drag_threshold(dpi), threshold, "{dpi}");
        }
    }

    #[test]
    fn the_drag_threshold_takes_the_one_by_default_for_0_and_the_size_of_a_negative_one() {
        let defaults = DragThreshold::default();
        assert_eq!(threshold_of(4, 4), DragThreshold { x: 4, y: 4 });
        assert_eq!(threshold_of(10, 2), DragThreshold { x: 10, y: 2 });
        assert_eq!(
            threshold_of(0, 7),
            DragThreshold {
                x: defaults.x,
                y: 7
            }
        );
        assert_eq!(
            threshold_of(7, 0),
            DragThreshold {
                x: 7,
                y: defaults.y
            }
        );
        assert_eq!(threshold_of(-6, -1), DragThreshold { x: 6, y: 1 });
    }
}
