//! The message boxes of meiga (ADR 0071): a question with OK and Cancel, or a
//! text with OK, in the colours of the theme that the window has, instead of
//! the ones of `MessageBoxW`, which are always the light ones of Windows.
//!
//! A box is a dialog box of Windows, with the controls of `MessageBoxW` and
//! their identifiers, so that the keyboard, the screen readers and its own
//! message loop work as in it: Tab and the arrows go from a button to the
//! other, Enter and Space press the one with the focus, Esc is Cancel, and
//! Ctrl+C copies the text. meiga draws what is in it: the background, the
//! icon and the buttons, with GDI, and asks DWM for the colours of its title
//! bar. If Windows cannot create it, `MessageBoxW` shows the text.

use std::cell::{Cell, RefCell};
use std::ptr;
use std::sync::{Mutex, PoisonError};

use meiga_core::color::Rgb;
use meiga_core::geometry::{Rect, Size};
use meiga_core::language;
use meiga_core::theme::{self, Ui};
use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BeginPaint, CLIP_DEFAULT_PRECIS, CreateFontW, CreateSolidBrush,
    DEFAULT_CHARSET, DRAW_TEXT_FORMAT, DT_CALCRECT, DT_CENTER, DT_EDITCONTROL, DT_EXPANDTABS,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, DeleteObject, DrawTextW, EndPaint,
    FF_DONTCARE, FW_NORMAL, FillRect, GetDC, GetMonitorInfoW, GetTextFaceW, HDC, HGDIOBJ,
    InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, ReleaseDC, SelectObject, SetBkColor, SetBkMode, SetPixelV, SetTextColor,
    TRANSPARENT,
};
use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, DDC_DISABLE_ALL, GetDpiForWindow, SetDialogDpiChangeBehavior,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_CONTROL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_OWNERDRAW, CallWindowProcW, CreateWindowExW, DLGTEMPLATE, DM_SETDEFID, DS_MODALFRAME,
    DS_SETFOREGROUND, DefWindowProcW, DialogBoxIndirectParamW, EndDialog, GWL_EXSTYLE, GWL_STYLE,
    GWLP_WNDPROC, GetDlgCtrlID, GetDlgItem, GetParent, GetWindowLongPtrW, GetWindowRect, IDCANCEL,
    IDOK, IsIconic, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_OKCANCEL,
    MB_SETFOREGROUND, MessageBoxW, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW, SetWindowLongPtrW,
    SetWindowPos, SetWindowTextW, WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLORDLG, WM_CTLCOLORSTATIC,
    WM_DPICHANGED, WM_DRAWITEM, WM_INITDIALOG, WM_KEYDOWN, WM_MOUSEMOVE, WM_PAINT, WM_SETFOCUS,
    WM_SETFONT, WNDPROC, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_GROUP, WS_POPUP, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE,
};

use crate::event::WM_MOUSELEAVE;
use crate::{clipboard, dwm, wide};

/// The identifier of the text, as in the box of `MessageBoxW`: the programs
/// that read the boxes of Windows find it there.
const TEXT_ID: i32 = 0xffff;

/// Where the dialog box keeps its [`Dialog`]: `DWLP_USER` of `winuser.h`,
/// after the result of a message and the dialog procedure.
const DWLP_USER: i32 = 2 * size_of::<isize>() as i32;

/// `SS_NOPREFIX`: an `&` of the text is an `&`, and not an underline. And
/// `SS_EDITCONTROL`: a word that does not fit in a line, as a path, goes on
/// in the next one.
const SS_NOPREFIX: u32 = 0x80;
const SS_EDITCONTROL: u32 = 0x2000;

/// How the text is measured, which is how its control draws it.
const TEXT_FORMAT: DRAW_TEXT_FORMAT = DT_WORDBREAK | DT_EDITCONTROL | DT_EXPANDTABS | DT_NOPREFIX;

/// What a button of `DRAWITEMSTRUCT` can be: pressed, or with the focus.
const ODS_SELECTED: u32 = 0x1;
const ODS_FOCUS: u32 = 0x10;

/// The font of the text: the one of the bar and of the menus of meiga, the
/// first one that is installed, at the same size.
const FONT_FAMILIES: [&str; 2] = ["Cascadia Mono", "Consolas"];
const FONT_POINTS: u32 = 9;

/// The font of the icons, which Windows 10 and 11 have.
const ICON_FAMILY: &str = "Segoe MDL2 Assets";

/// The sizes of a box, in pixels at a scale of 100 %.
const MARGIN: u32 = 20;
const ICON: u32 = 24;
const ICON_GAP: u32 = 14;
const TEXT_WIDTH: u32 = 460;
const MIN_WIDTH: u32 = 320;
const BUTTON_WIDTH: u32 = 92;
const BUTTON_HEIGHT: u32 = 30;
const BUTTON_GAP: u32 = 8;
const RADIUS: u32 = 4;

/// The buttons of a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Buttons {
    Ok,
    /// With Cancel chosen.
    OkCancel,
}

impl Buttons {
    /// Each button, from the left: its identifier and its text. The one that
    /// is alone has the identifier of Cancel, as in `MessageBoxW`: Esc and
    /// the button of the title bar press it.
    fn list(self) -> Vec<(i32, &'static str)> {
        let ok = language::pick("OK", "Aceptar");
        match self {
            Self::Ok => vec![(IDCANCEL, ok)],
            Self::OkCancel => vec![(IDOK, ok), (IDCANCEL, language::pick("Cancel", "Cancelar"))],
        }
    }
}

/// What a box tells, which its icon and its sound say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Warning,
    Error,
}

/// The colours of the boxes ([`set_ui`]).
static UI: Mutex<Ui> = Mutex::new(theme::DEFAULT.ui);

/// The message boxes have the colours `ui` from now on: the ones of the
/// theme of the window, when it opens and when it takes another theme. A
/// process has one window, so they are the ones of the process, also for the
/// boxes that another thread shows.
pub fn set_ui(ui: Ui) {
    *UI.lock().unwrap_or_else(PoisonError::into_inner) = ui;
}

/// Shows `text` in a message box with `title`, in front of `owner`, or of
/// the other windows if it is null, and waits until the user closes it.
/// Returns whether the user chose OK in a box that also has Cancel.
pub(crate) fn show(owner: HWND, title: &str, text: &str, buttons: Buttons, kind: Kind) -> bool {
    let ui = *UI.lock().unwrap_or_else(PoisonError::into_inner);
    let dialog = Dialog {
        owner,
        title: wide(title),
        text,
        buttons,
        kind,
        ui,
        surface: Object::brush(ui.surface),
        scaled: RefCell::new(None),
        hovered: Cell::new(ptr::null_mut()),
        button_proc: Cell::new(None),
    };
    match dialog.run() {
        IDOK => true,
        IDCANCEL => false,
        _ => native(owner, title, text, buttons, kind),
    }
}

/// The message box of Windows, when it cannot create the one of meiga: what
/// it says matters more than its colours.
fn native(owner: HWND, title: &str, text: &str, buttons: Buttons, kind: Kind) -> bool {
    let (title, text) = (wide(title), wide(text));
    let mut style = match buttons {
        Buttons::Ok => MB_OK,
        Buttons::OkCancel => MB_OKCANCEL | MB_DEFBUTTON2,
    } | icon_style(kind);
    if owner.is_null() {
        style |= MB_SETFOREGROUND;
    }
    // SAFETY: both strings are null-terminated and outlive the call, and the
    // owner is null or a window of this thread.
    let button = unsafe { MessageBoxW(owner, text.as_ptr(), title.as_ptr(), style) };
    buttons == Buttons::OkCancel && button == IDOK
}

/// The icon of `MessageBoxW` for `kind`, which is also its sound for
/// `MessageBeep`.
const fn icon_style(kind: Kind) -> u32 {
    match kind {
        Kind::Warning => MB_ICONWARNING,
        Kind::Error => MB_ICONERROR,
    }
}

/// Where everything goes in a box, in pixels from the top-left corner of its
/// client area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    client: Size,
    icon: Rect,
    text: Rect,
    /// The first button on the left; the others are at `step` pixels.
    button: Rect,
    step: i32,
}

impl Layout {
    /// The layout at `dpi` of a box with a text of `text` pixels and
    /// `buttons` buttons, which go to the right. The text goes down to the
    /// middle of the icon if it is lower than it.
    fn new(text: Size, buttons: u32, dpi: u32) -> Self {
        let px = |size| scaled(size, dpi);
        let (margin, icon) = (px(MARGIN), px(ICON));
        let (width, height, gap) = (px(BUTTON_WIDTH), px(BUTTON_HEIGHT), px(BUTTON_GAP));
        let text_left = margin + icon + px(ICON_GAP);
        let text_top = margin + icon.saturating_sub(text.height) / 2;
        let row = buttons * width + buttons.saturating_sub(1) * gap;
        let client_width = (text_left + text.width)
            .max(margin + row)
            .saturating_add(margin)
            .max(px(MIN_WIDTH));
        let button_top = (text_top + text.height).max(margin + icon) + margin;
        Self {
            client: Size::new(client_width, button_top + height + margin),
            icon: rect(margin, margin, icon, icon),
            text: rect(text_left, text_top, text.width, text.height),
            button: rect(client_width - margin - row, button_top, width, height),
            step: (width + gap) as i32,
        }
    }

    /// The button at `index`, from the left.
    fn button(&self, index: usize) -> Rect {
        let by = self.step * index as i32;
        Rect::new(
            self.button.left + by,
            self.button.top,
            self.button.right + by,
            self.button.bottom,
        )
    }
}

/// `size`, in pixels at a scale of 100 %, at `dpi`.
const fn scaled(size: u32, dpi: u32) -> u32 {
    (size * dpi + 48) / 96
}

/// The rectangle of `width` by `height` at (`left`, `top`).
fn rect(left: u32, top: u32, width: u32, height: u32) -> Rect {
    Rect::new(
        left as i32,
        top as i32,
        (left + width) as i32,
        (top + height) as i32,
    )
}

/// What a box has for the scale of its monitor.
struct Scaled {
    dpi: u32,
    layout: Layout,
    font: Object,
    icon_font: Object,
}

/// A box that is open.
struct Dialog<'a> {
    owner: HWND,
    title: Vec<u16>,
    text: &'a str,
    buttons: Buttons,
    kind: Kind,
    ui: Ui,
    /// The brush of its background.
    surface: Object,
    scaled: RefCell<Option<Scaled>>,
    /// The button under the pointer, or null.
    hovered: Cell<HWND>,
    /// The window procedure of the buttons of Windows, below
    /// [`button_proc`].
    button_proc: Cell<WNDPROC>,
}

/// The template of an empty dialog box, which has to be aligned to 4 bytes:
/// a `DLGTEMPLATE`, and no menu, class or title. `WM_INITDIALOG` creates
/// what is in it, in pixels.
#[repr(C, align(4))]
struct Template {
    header: DLGTEMPLATE,
    menu: u16,
    class: u16,
    title: u16,
}

impl Dialog<'_> {
    /// Shows the box until the user closes it. Returns the button that did
    /// it, or something else if Windows could not show the box.
    fn run(&self) -> i32 {
        let mut style = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN | DS_MODALFRAME as u32;
        if self.owner.is_null() {
            style |= DS_SETFOREGROUND as u32;
        }
        let template = Template {
            header: DLGTEMPLATE {
                style,
                dwExtendedStyle: 0,
                cdit: 0,
                x: 0,
                y: 0,
                cx: 0,
                cy: 0,
            },
            menu: 0,
            class: 0,
            title: 0,
        };
        // SAFETY: the template is a whole one, aligned, and this dialog
        // outlives the call, which returns once the box is destroyed: until
        // then, the dialog procedure only uses it through shared references.
        let button = unsafe {
            DialogBoxIndirectParamW(
                GetModuleHandleW(ptr::null()),
                (&raw const template).cast(),
                self.owner,
                Some(dialog_proc),
                ptr::from_ref(self) as isize,
            )
        };
        button as i32
    }

    /// `WM_INITDIALOG`: puts the title, the text and the buttons in the box
    /// `window`, gives the focus to the last button, and centers the box.
    /// Returns whether it could.
    fn create(&self, window: HWND) -> bool {
        // SAFETY: the box is of this thread, and the title is
        // null-terminated. meiga scales the box itself, in WM_DPICHANGED.
        unsafe {
            SetWindowTextW(window, self.title.as_ptr());
            SetDialogDpiChangeBehavior(window, DDC_DISABLE_ALL, DDC_DISABLE_ALL);
        }
        dwm::set_colors(window, &self.ui);
        let text = child(
            window,
            "STATIC",
            self.text,
            SS_NOPREFIX | SS_EDITCONTROL,
            TEXT_ID,
        );
        let mut last = ptr::null_mut();
        for (index, &(id, label)) in self.buttons.list().iter().enumerate() {
            let group = if index == 0 { WS_GROUP } else { 0 };
            let style = BS_OWNERDRAW as u32 | WS_TABSTOP | group;
            last = child(window, "BUTTON", label, style, id);
            if last.is_null() {
                return false;
            }
            // SAFETY: the button is of this thread, and `button_proc` passes
            // what it does not handle to the procedure that it had, which is
            // the same for all the buttons: null or a window procedure.
            let procedure = unsafe {
                std::mem::transmute::<isize, WNDPROC>(SetWindowLongPtrW(
                    last,
                    GWLP_WNDPROC,
                    button_proc as *const () as isize,
                ))
            };
            self.button_proc.set(procedure);
        }
        // SAFETY: GetDpiForWindow accepts any handle.
        let dpi = unsafe {
            GetDpiForWindow(if self.owner.is_null() {
                window
            } else {
                self.owner
            })
        };
        if text.is_null() || dpi == 0 || !self.place(window, dpi, None) {
            return false;
        }
        // SAFETY: the button is of this thread.
        unsafe { SetFocus(last) };
        true
    }

    /// Gives the box `window`, and what is in it, their size at `dpi`: with
    /// its top-left corner at `at`, or else in the middle of its owner, or of
    /// the monitor, and always inside the monitor. Returns whether it could.
    fn place(&self, window: HWND, dpi: u32, at: Option<(i32, i32)>) -> bool {
        let Some(work) = work_area(if self.owner.is_null() {
            window
        } else {
            self.owner
        }) else {
            return false;
        };
        // SAFETY: the box is of this thread.
        let (style, extended) = unsafe {
            (
                GetWindowLongPtrW(window, GWL_STYLE) as u32,
                GetWindowLongPtrW(window, GWL_EXSTYLE) as u32,
            )
        };
        let mut frame = RECT::default();
        // SAFETY: `frame` is a valid RECT for the function to fill in.
        if unsafe { AdjustWindowRectExForDpi(&mut frame, style, 0, extended, dpi) } == 0 {
            return false;
        }
        let (frame_width, frame_height) = (frame.right - frame.left, frame.bottom - frame.top);
        let room = Size::new(
            (work.width() as i32 - frame_width).max(0) as u32,
            (work.height() as i32 - frame_height).max(0) as u32,
        );

        let size = -(scaled(FONT_POINTS * 4, dpi) as i32) / 3;
        let Some(font) = Object::font(window, &FONT_FAMILIES, size) else {
            return false;
        };
        let icon = -(scaled(ICON, dpi) as i32);
        let Some(icon_font) = Object::font(window, &[ICON_FAMILY], icon) else {
            return false;
        };
        let buttons = self.buttons.list();
        let layout = |width| {
            let text = measure(window, &font, self.text, width);
            Layout::new(text, buttons.len() as u32, dpi)
        };
        // What the text leaves to its sides. If it does not fit in the height
        // of the monitor, it takes the width.
        let sides = scaled(2 * MARGIN + ICON + ICON_GAP, dpi);
        let widest = room.width.saturating_sub(sides).max(1);
        let mut layout = match layout(scaled(TEXT_WIDTH, dpi).min(widest)) {
            tall if tall.client.height > room.height => layout(widest),
            layout => layout,
        };
        // And if it does not fit either, its end is cut, and not the buttons.
        let cut = layout.client.height.saturating_sub(room.height) as i32;
        if cut > 0 {
            layout.text.bottom -= cut;
            layout.button.top -= cut;
            layout.button.bottom -= cut;
            layout.client.height = room.height;
        }

        let fonts = font.0;
        // The fonts of the old scale live until the controls have the new
        // ones.
        let old = self.scaled.replace(Some(Scaled {
            dpi,
            layout,
            font,
            icon_font,
        }));
        set_place(window, TEXT_ID, layout.text, fonts);
        for (index, &(id, _)) in buttons.iter().enumerate() {
            set_place(window, id, layout.button(index), fonts);
        }
        drop(old);

        let width = layout.client.width as i32 + frame_width;
        let height = layout.client.height as i32 + frame_height;
        let (left, top) = at.unwrap_or_else(|| {
            let around = owner_rect(self.owner).unwrap_or(work);
            (
                around.left + (around.width() as i32 - width) / 2,
                around.top + (around.height() as i32 - height) / 2,
            )
        });
        let left = left.min(work.right - width).max(work.left);
        let top = top.min(work.bottom - height).max(work.top);
        // SAFETY: the box is of this thread. On a monitor of another scale,
        // it gets WM_DPICHANGED inside the call, which places it again:
        // nothing of `self` is borrowed.
        unsafe {
            SetWindowPos(
                window,
                ptr::null_mut(),
                left,
                top,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(window, ptr::null(), 1);
        }
        true
    }

    /// `WM_PAINT`: draws the icon of the box `window`, on its background.
    fn paint(&self, window: HWND) {
        let mut paint = PAINTSTRUCT::default();
        // SAFETY: the box is of this thread, `paint` is valid to fill in, and
        // EndPaint gets the same one.
        let dc = unsafe { BeginPaint(window, &mut paint) };
        if let Some(scaled) = &*self.scaled.borrow()
            && !dc.is_null()
        {
            // The glyphs Warning and ErrorBadge.
            let (glyph, color) = match self.kind {
                Kind::Warning => ("\u{e7ba}", self.ui.bell),
                Kind::Error => ("\u{ea39}", self.ui.ended),
            };
            draw_text(dc, &scaled.icon_font, glyph, scaled.layout.icon, color);
        }
        // SAFETY: as above.
        unsafe { EndPaint(window, &paint) };
    }

    /// `WM_DRAWITEM`: draws a button, as the ones of the settings page: the
    /// one with the focus has a border of the accent, twice as thick.
    fn draw_button(&self, item: &DrawItem) {
        let scaled = self.scaled.borrow();
        let Some(scaled) = &*scaled else {
            return;
        };
        let Some(&(_, label)) = self
            .buttons
            .list()
            .iter()
            .find(|&&(id, _)| id as u32 == item.id)
        else {
            return;
        };
        let ui = &self.ui;
        let fill = if item.state & ODS_SELECTED != 0 {
            ui.pressed
        } else if self.hovered.get() == item.window {
            ui.selected
        } else {
            ui.highlight
        };
        let (border, thick) = if item.state & ODS_FOCUS != 0 {
            (ui.matched, 2)
        } else {
            (ui.border, 1)
        };
        let area = Rect::new(
            item.area.left,
            item.area.top,
            item.area.right,
            item.area.bottom,
        );
        let thick = scaled_line(thick, scaled.dpi);
        let inside = Rect::new(
            area.left + thick,
            area.top + thick,
            area.right - thick,
            area.bottom - thick,
        );
        let radius = self::scaled(RADIUS, scaled.dpi) as i32;
        fill_rounded(item.dc, area, radius, border, ui.surface);
        fill_rounded(item.dc, inside, (radius - thick).max(0), fill, border);
        draw_text(item.dc, &scaled.font, label, area, ui.text);
    }

    /// The pointer is over `button` now, or over none if it is null: draws
    /// again the buttons that change.
    fn hover(&self, button: HWND) {
        let old = self.hovered.replace(button);
        if old == button {
            return;
        }
        for button in [old, button] {
            if !button.is_null() {
                // SAFETY: the button is of this thread. FALSE: it draws all
                // its pixels.
                unsafe { InvalidateRect(button, ptr::null(), 0) };
            }
        }
    }
}

/// A line of `width` pixels at a scale of 100 %, at `dpi`: as the borders of
/// the menus, it only grows at whole scales.
const fn scaled_line(width: i32, dpi: u32) -> i32 {
    let scale = (dpi / 96) as i32;
    if scale > 1 { width * scale } else { width }
}

/// Creates a control of `class` in the box `window`, still without its
/// place, with `text`, `style` and the identifier `id`. Returns null if
/// Windows cannot.
fn child(window: HWND, class: &str, text: &str, style: u32, id: i32) -> HWND {
    let (class, text) = (wide(class), wide(text));
    // SAFETY: the class is one of Windows, both strings are null-terminated
    // and outlive the call, and for a child the menu is its identifier.
    unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            text.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            0,
            0,
            0,
            0,
            window,
            id as isize as _,
            GetModuleHandleW(ptr::null()),
            ptr::null(),
        )
    }
}

/// Puts the control `id` of the box `window` at `place`, with `font`.
fn set_place(window: HWND, id: i32, place: Rect, font: HGDIOBJ) {
    // SAFETY: the box and its controls are of this thread, and the font lives
    // until the control has another one or the box is destroyed.
    unsafe {
        let control = GetDlgItem(window, id);
        SendMessageW(control, WM_SETFONT, font as usize, 1);
        SetWindowPos(
            control,
            ptr::null_mut(),
            place.left,
            place.top,
            place.width() as i32,
            place.height() as i32,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

/// The work area of the monitor of `window`: without the taskbar.
fn work_area(window: HWND) -> Option<Rect> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: MonitorFromWindow accepts any handle, and `info` is a valid
    // MONITORINFO, with its size, to fill in.
    let found = unsafe {
        GetMonitorInfoW(
            MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
            &mut info,
        )
    };
    let work = info.rcWork;
    (found != 0).then(|| Rect::new(work.left, work.top, work.right, work.bottom))
}

/// Where `owner` is, if there is one and it is not minimized.
fn owner_rect(owner: HWND) -> Option<Rect> {
    let mut rect = RECT::default();
    // SAFETY: both functions accept any handle, and `rect` is valid to fill
    // in.
    let found = unsafe { IsIconic(owner) == 0 && GetWindowRect(owner, &mut rect) != 0 };
    found.then(|| Rect::new(rect.left, rect.top, rect.right, rect.bottom))
}

/// The size of `text` with `font`, in lines of `width` pixels at most, on
/// the screen of `window`.
fn measure(window: HWND, font: &Object, text: &str, width: u32) -> Size {
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut rect = RECT {
        right: width as i32,
        ..Default::default()
    };
    // SAFETY: the device context is released after it gets its font back, and
    // the text has the length that DrawTextW gets, which with DT_CALCRECT
    // only changes `rect`.
    unsafe {
        let dc = GetDC(window);
        let old = SelectObject(dc, font.0);
        DrawTextW(
            dc,
            text.as_ptr(),
            text.len() as i32,
            &mut rect,
            TEXT_FORMAT | DT_CALCRECT,
        );
        SelectObject(dc, old);
        ReleaseDC(window, dc);
    }
    Size::new(
        (rect.right.max(0) as u32).min(width),
        rect.bottom.max(0) as u32,
    )
}

/// Draws `text`, of one line, in the middle of `area`, with `font` and
/// `color`.
fn draw_text(dc: HDC, font: &Object, text: &str, area: Rect, color: Rgb) {
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut rect = RECT {
        left: area.left,
        top: area.top,
        right: area.right,
        bottom: area.bottom,
    };
    // SAFETY: the device context is valid while Windows asks to draw, and
    // gets its font back, and the text has the length that DrawTextW gets.
    unsafe {
        let old = SelectObject(dc, font.0);
        SetBkMode(dc, TRANSPARENT as _);
        SetTextColor(dc, colorref(color));
        DrawTextW(
            dc,
            text.as_ptr(),
            text.len() as i32,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(dc, old);
    }
}

/// Fills `area` with `color`, with its corners rounded over `behind`.
fn fill_rounded(dc: HDC, area: Rect, radius: i32, color: Rgb, behind: Rgb) {
    let brush = Object::brush(color);
    let fill = |left, top, right, bottom| {
        let rect = RECT {
            left,
            top,
            right,
            bottom,
        };
        // SAFETY: the device context is valid while Windows asks to draw, and
        // the RECT and the brush outlive the call.
        unsafe { FillRect(dc, &rect, brush.0) };
    };
    let (inner_top, inner_bottom) = (area.top + radius, area.bottom - radius);
    fill(area.left, inner_top, area.right, inner_bottom);
    fill(area.left + radius, area.top, area.right - radius, inner_top);
    fill(
        area.left + radius,
        inner_bottom,
        area.right - radius,
        area.bottom,
    );
    for y in 0..radius {
        for x in 0..radius {
            let color = colorref(behind.mix(color, coverage(x, y, radius)));
            for (x, y) in [
                (area.left + x, area.top + y),
                (area.right - 1 - x, area.top + y),
                (area.left + x, area.bottom - 1 - y),
                (area.right - 1 - x, area.bottom - 1 - y),
            ] {
                // SAFETY: as above.
                unsafe { SetPixelV(dc, x, y, color) };
            }
        }
    }
}

/// How much of the pixel (`x`, `y`) of a corner of `radius` pixels is inside
/// its arc, out of 255, from the distance of its middle to the centre.
fn coverage(x: i32, y: i32, radius: i32) -> u8 {
    let (radius, x, y) = (radius as f32, x as f32 + 0.5, y as f32 + 0.5);
    let distance = (radius - x).hypot(radius - y);
    ((radius - distance + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8
}

/// `color` as the colours of GDI and DWM: `0x00BBGGRR`.
pub(crate) const fn colorref(color: Rgb) -> COLORREF {
    u32::from_le_bytes([color.r, color.g, color.b, 0])
}

/// A font or a brush of GDI, deleted when it is dropped.
struct Object(HGDIOBJ);

impl Object {
    fn brush(color: Rgb) -> Self {
        // SAFETY: CreateSolidBrush has no preconditions.
        Self(unsafe { CreateSolidBrush(colorref(color)) })
    }

    /// The first of `families` that is installed, or else what Windows gives
    /// for the last one, of `height`: negative, the size of its letters.
    fn font(window: HWND, families: &[&str], height: i32) -> Option<Self> {
        let mut font = None;
        for family in families {
            let name = wide(family);
            // SAFETY: the name is null-terminated and outlives the call,
            // which copies it.
            let handle = unsafe {
                CreateFontW(
                    height,
                    0,
                    0,
                    0,
                    FW_NORMAL as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as _,
                    OUT_DEFAULT_PRECIS as _,
                    CLIP_DEFAULT_PRECIS as _,
                    ANTIALIASED_QUALITY as _,
                    FF_DONTCARE as _,
                    name.as_ptr(),
                )
            };
            if handle.is_null() {
                continue;
            }
            let object = Self(handle);
            let found = face(window, &object).eq_ignore_ascii_case(family);
            font = Some(object);
            if found {
                break;
            }
        }
        font
    }
}

/// The family that Windows draws `font` with.
fn face(window: HWND, font: &Object) -> String {
    // The longest name of a family has 31 letters.
    let mut name = [0u16; 32];
    // SAFETY: the device context is released after it gets its font back, and
    // `name` has the length that GetTextFaceW gets.
    unsafe {
        let dc = GetDC(window);
        let old = SelectObject(dc, font.0);
        GetTextFaceW(dc, name.len() as i32, name.as_mut_ptr());
        SelectObject(dc, old);
        ReleaseDC(window, dc);
    }
    let end = name
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(name.len());
    String::from_utf16_lossy(&name[..end])
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: nothing else owns the object, and no device context has it
        // selected.
        unsafe { DeleteObject(self.0) };
    }
}

/// `DRAWITEMSTRUCT`, of `winuser.h`. It is in the `Win32_UI_Controls` feature
/// of `windows-sys`, which would bring thousands of declarations for it.
#[repr(C)]
struct DrawItem {
    kind: u32,
    id: u32,
    item: u32,
    action: u32,
    state: u32,
    window: HWND,
    dc: HDC,
    area: RECT,
    data: usize,
}

/// The [`Dialog`] of the box `window`, from `WM_INITDIALOG` on.
fn dialog_of<'a>(window: HWND) -> Option<&'a Dialog<'a>> {
    // SAFETY: the boxes of this module keep there 0 or a pointer to their
    // Dialog, which outlives them (`Dialog::run`), and is only used through
    // shared references.
    unsafe { (GetWindowLongPtrW(window, DWLP_USER) as *const Dialog<'a>).as_ref() }
}

/// Handles the messages of the boxes: 1 if it did, or 0 for Windows to do
/// what it does in any dialog box.
unsafe extern "system" fn dialog_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    if message == WM_INITDIALOG {
        // SAFETY: the box is of this thread, and `lparam` is the pointer of
        // `Dialog::run`.
        unsafe { SetWindowLongPtrW(window, DWLP_USER, lparam) };
    }
    let Some(dialog) = dialog_of(window) else {
        return 0;
    };
    match message {
        WM_INITDIALOG => {
            if dialog.create(window) {
                // The boxes of the tests are silent.
                if !cfg!(test) {
                    // SAFETY: MessageBeep has no preconditions.
                    unsafe { MessageBeep(icon_style(dialog.kind)) };
                }
            } else {
                // SAFETY: the box is of this thread. It closes without
                // showing.
                unsafe { EndDialog(window, 0) };
            }
            // The focus is already where it goes.
            0
        }
        // The box moved to a monitor with another scale: what is in it, and
        // the box, take their new size, where Windows suggests.
        WM_DPICHANGED => {
            // SAFETY: for WM_DPICHANGED, `lparam` points to a RECT that is
            // valid while the message is handled.
            let suggested = unsafe { &*(lparam as *const RECT) };
            let dpi = u32::from(wparam as u16);
            dialog.place(window, dpi, Some((suggested.left, suggested.top)));
            1
        }
        // The brush of the background, and the colours of the text, which are
        // the result of these messages.
        WM_CTLCOLORDLG | WM_CTLCOLORBTN | WM_CTLCOLORSTATIC => {
            let dc = wparam as HDC;
            // SAFETY: for these messages, `wparam` is a device context that
            // is valid while the message is handled.
            unsafe {
                SetTextColor(dc, colorref(dialog.ui.text));
                SetBkColor(dc, colorref(dialog.ui.surface));
            }
            dialog.surface.0 as isize
        }
        WM_PAINT => {
            dialog.paint(window);
            1
        }
        WM_DRAWITEM => {
            // SAFETY: for WM_DRAWITEM, `lparam` points to a DRAWITEMSTRUCT
            // that is valid while the message is handled.
            dialog.draw_button(unsafe { &*(lparam as *const DrawItem) });
            1
        }
        // A button was pressed, which is 0 in the high word, or Esc or the
        // button of the title bar, which are Cancel.
        WM_COMMAND => {
            let (button, what) = ((wparam & 0xffff) as i32, (wparam >> 16) as u16);
            let has = dialog.buttons.list().iter().any(|&(id, _)| id == button);
            if what == 0 && has {
                // SAFETY: the box is of this thread.
                unsafe { EndDialog(window, button as isize) };
            }
            1
        }
        _ => 0,
    }
}

/// Handles the messages of the buttons, before the procedure that Windows
/// gives them: what meiga draws under the pointer, the button that Enter
/// presses, and Ctrl+C.
unsafe extern "system" fn button_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: GetParent accepts any handle.
    let parent = unsafe { GetParent(window) };
    let Some(dialog) = dialog_of(parent) else {
        // SAFETY: the arguments are the ones that Windows passed to this
        // window procedure.
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        // Windows does it for its own buttons, but not for the ones that the
        // program draws.
        WM_SETFOCUS => {
            // SAFETY: the box and the button are of this thread.
            unsafe { SendMessageW(parent, DM_SETDEFID, GetDlgCtrlID(window) as usize, 0) };
        }
        WM_MOUSEMOVE if dialog.hovered.get() != window => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: window,
                dwHoverTime: 0,
            };
            // SAFETY: `track` is a valid TRACKMOUSEEVENT, with its size.
            unsafe { TrackMouseEvent(&mut track) };
            dialog.hover(window);
        }
        WM_MOUSELEAVE => dialog.hover(ptr::null_mut()),
        WM_KEYDOWN if wparam == usize::from(b'C') => {
            // SAFETY: GetKeyState has no preconditions. It is negative while
            // the key is down.
            if unsafe { GetKeyState(i32::from(VK_CONTROL)) } < 0 {
                // If another program keeps the clipboard, nothing is copied,
                // as in the box of Windows.
                let _ = clipboard::write_text_of(parent, dialog.text);
                return 0;
            }
        }
        _ => {}
    }
    // SAFETY: the procedure is the one that the button had, and the arguments
    // are the ones that Windows passed to this one.
    unsafe { CallWindowProcW(dialog.button_proc.get(), window, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, GetPixel,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DC_HASDEFID, DM_GETDEFID, FindWindowW, GetDlgItemTextW, PostMessageW, WM_CLOSE,
        WM_ERASEBKGND,
    };

    use super::*;

    // The desktops of Windows, here instead of the feature
    // Win32_System_StationsAndDesktops of windows-sys, which only the tests
    // would use.
    #[link(name = "user32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
    unsafe extern "system" {
        fn CreateDesktopW(
            name: *const u16,
            device: *const u16,
            mode: *const c_void,
            flags: u32,
            access: u32,
            security: *const c_void,
        ) -> *mut c_void;
        fn SetThreadDesktop(desktop: *mut c_void) -> i32;
    }

    /// The windows of this thread go to a desktop that is not shown, so that
    /// the boxes of the tests do not take the focus of who runs them.
    fn leave_the_desktop() {
        /// `GENERIC_ALL`.
        const ALL: u32 = 0x1000_0000;
        static DESKTOP: OnceLock<usize> = OnceLock::new();
        let desktop = *DESKTOP.get_or_init(|| {
            let name = wide(&format!("meiga test {}", std::process::id()));
            // SAFETY: the name is null-terminated, and the rest is optional.
            // The desktop goes with the process.
            unsafe {
                CreateDesktopW(name.as_ptr(), ptr::null(), ptr::null(), 0, ALL, ptr::null())
                    as usize
            }
        });
        // SAFETY: the desktop is never closed, and this thread has no windows
        // yet.
        let moved = unsafe { SetThreadDesktop(desktop as *mut c_void) };
        assert!(moved != 0, "{}", std::io::Error::last_os_error());
    }

    /// The colour that the box `window` gives to its background.
    fn background(window: HWND) -> COLORREF {
        // SAFETY: the bitmap and the device contexts are freed after their
        // use, and the box only draws in them during the message.
        unsafe {
            let screen = GetDC(ptr::null_mut());
            let dc = CreateCompatibleDC(screen);
            let bitmap = Object(CreateCompatibleBitmap(screen, 8, 8));
            let old = SelectObject(dc, bitmap.0);
            SendMessageW(window, WM_ERASEBKGND, dc as usize, 0);
            let pixel = GetPixel(dc, 4, 4);
            SelectObject(dc, old);
            DeleteDC(dc);
            ReleaseDC(ptr::null_mut(), screen);
            pixel
        }
    }

    /// Shows a box without an owner on another thread, calls `check` with it
    /// once it is there, and returns what the box returned.
    fn with_box(text: &'static str, buttons: Buttons, check: impl FnOnce(HWND)) -> bool {
        static LAST: AtomicU32 = AtomicU32::new(0);
        let number = LAST.fetch_add(1, Ordering::Relaxed);
        let title = format!("meiga test {} {number}", std::process::id());
        let name = wide(&title);
        leave_the_desktop();
        let shown = thread::spawn(move || {
            leave_the_desktop();
            show(ptr::null_mut(), &title, text, buttons, Kind::Warning)
        });
        let class = wide("#32770");
        let limit = Instant::now() + Duration::from_secs(10);
        let window = loop {
            // SAFETY: both strings are null-terminated.
            let window = unsafe { FindWindowW(class.as_ptr(), name.as_ptr()) };
            // Its default button is the last thing that it gets.
            if !window.is_null() && default_button(window) != 0 {
                break window;
            }
            assert!(Instant::now() < limit, "the box did not show");
            thread::sleep(Duration::from_millis(10));
        };
        check(window);
        shown.join().unwrap()
    }

    /// The identifier of the button that Enter presses, or 0.
    fn default_button(window: HWND) -> i32 {
        // SAFETY: the message has no pointers.
        let answer = unsafe { SendMessageW(window, DM_GETDEFID, 0, 0) } as u32;
        if answer >> 16 == DC_HASDEFID {
            (answer & 0xffff) as i32
        } else {
            0
        }
    }

    fn post(window: HWND, message: u32, wparam: usize) {
        // SAFETY: the messages have no pointers.
        unsafe { PostMessageW(window, message, wparam, 0) };
    }

    #[test]
    fn a_question_has_the_text_and_cancel_chosen_and_says_what_the_user_chose() {
        let text = "A command is running in this tab.\n\nClose it & go?";
        let accepted = with_box(text, Buttons::OkCancel, |window| {
            assert_eq!(default_button(window), IDCANCEL);
            let mut said = [0u16; 128];
            // SAFETY: the buffer has the length that the function gets.
            let length =
                unsafe { GetDlgItemTextW(window, TEXT_ID, said.as_mut_ptr(), said.len() as i32) };
            assert_eq!(String::from_utf16_lossy(&said[..length as usize]), text);
            post(window, WM_COMMAND, IDOK as usize);
        });
        assert!(accepted);
        for (message, wparam) in [(WM_COMMAND, IDCANCEL as usize), (WM_CLOSE, 0)] {
            let accepted = with_box(text, Buttons::OkCancel, |window| {
                post(window, message, wparam);
            });
            assert!(!accepted);
        }
    }

    #[test]
    fn a_text_has_one_button_which_closes_it() {
        let accepted = with_box("Something failed.", Buttons::Ok, |window| {
            assert_eq!(default_button(window), IDCANCEL);
            // SAFETY: GetDlgItem accepts any handle.
            assert!(unsafe { GetDlgItem(window, IDOK) }.is_null());
            post(window, WM_CLOSE, 0);
        });
        assert!(!accepted);
    }

    #[test]
    fn a_box_has_the_colours_of_the_theme() {
        // The only test that changes them, and the others do not look.
        for theme in [theme::DEFAULT_LIGHT, theme::LOUSA, theme::DEFAULT] {
            set_ui(theme.ui);
            with_box("In colour.", Buttons::OkCancel, |window| {
                assert_eq!(background(window), colorref(theme.ui.surface));
                post(window, WM_CLOSE, 0);
            });
        }
    }

    #[test]
    fn the_layout_keeps_everything_apart_and_inside_at_any_scale() {
        for dpi in [96, 120, 144, 168, 192, 288] {
            for (text, buttons) in [
                (Size::new(10, 12), 1),
                (Size::new(300, 40), 2),
                (Size::new(900, 700), 2),
            ] {
                let layout = Layout::new(text, buttons, dpi);
                let client = Rect::from_size(layout.client);
                let last = layout.button(buttons as usize - 1);
                for area in [layout.icon, layout.text, layout.button(0), last] {
                    assert!(client.contains(area), "{dpi} {layout:?}");
                }
                assert!(layout.icon.right < layout.text.left);
                assert!(layout.text.bottom.max(layout.icon.bottom) < layout.button.top);
                let margin = scaled(MARGIN, dpi) as i32;
                assert_eq!(client.right - last.right, margin);
                assert_eq!(client.bottom - last.bottom, margin);
                if buttons == 2 {
                    assert!(layout.button(0).right < last.left);
                }
            }
        }
    }

    #[test]
    fn the_corners_are_empty_outside_their_arc_and_full_inside() {
        assert_eq!(coverage(0, 0, 4), 0);
        assert_eq!(coverage(3, 3, 4), 255);
        let edge = coverage(1, 0, 4);
        assert!(edge > 0 && edge < 255, "{edge}");
        assert_eq!(coverage(0, 1, 4), edge);
    }
}
