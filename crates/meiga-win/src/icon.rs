//! The icon of a window, from the resources of its program (maintenance M9).

use std::ptr;

use windows_sys::Win32::Foundation::{HINSTANCE, HWND};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, SM_CXICON,
    SM_CXSMICON, SendMessageW, WM_SETICON,
};

/// The name of the icon in the resources of `meiga.exe`, a number, which the
/// `build.rs` of the program writes.
const RESOURCE: u16 = 1;

/// The two icons that Windows asks of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// The one of its title bar and of the lists of windows.
    Small,
    /// The one of the taskbar and of Alt+Tab.
    Large,
}

impl Kind {
    /// The side of the icon at `dpi`, in pixels: 16 and 32 at a scale of
    /// 100 %, and 24 and 48 at 150 %.
    fn size(self, dpi: u32) -> i32 {
        let metric = match self {
            Self::Small => SM_CXSMICON,
            Self::Large => SM_CXICON,
        };
        // SAFETY: GetSystemMetricsForDpi has no preconditions, and gives 0
        // for a metric that it does not know, with which LoadImageW takes
        // the size of the resource.
        unsafe { GetSystemMetricsForDpi(metric, dpi) }
    }
}

/// An icon of this process, which is destroyed with it.
///
/// Windows does not copy the icon that a window gets: it has to live as long
/// as the window has it.
#[derive(Debug)]
pub(crate) struct Icon(HICON);

impl Icon {
    /// The icon of this program at `dpi`; `None` if the program has none, as
    /// the ones of the tests, and then the window keeps the one of Windows.
    pub(crate) fn of_program(kind: Kind, dpi: u32) -> Option<Self> {
        // SAFETY: a null name returns the handle of the executable of this
        // process, which stays loaded while the process runs.
        let program = unsafe { GetModuleHandleW(ptr::null()) };
        Self::load(program, RESOURCE, kind.size(dpi))
    }

    /// The icon `name` of `module`, `size` pixels wide and high: the image
    /// of that size, or the nearest one, scaled.
    fn load(module: HINSTANCE, name: u16, size: i32) -> Option<Self> {
        // Not shared (LR_SHARED): Windows documents that it may give the
        // size that it loaded first, whatever the one that it is asked for.
        // SAFETY: a name below 65 536 is a number, and not a pointer
        // (MAKEINTRESOURCE). LoadImageW fails without effects for a resource
        // that the module does not have.
        let icon = unsafe {
            LoadImageW(
                module,
                ptr::without_provenance(usize::from(name)),
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            )
        };
        (!icon.is_null()).then_some(Self(icon))
    }

    /// Gives the icon to `window`, which must have another one, or be
    /// destroyed, before this one is dropped.
    pub(crate) fn give(&self, window: HWND, kind: Kind) {
        let kind = match kind {
            Kind::Small => ICON_SMALL,
            Kind::Large => ICON_BIG,
        };
        // SAFETY: the icon lives while the window has it, as the caller
        // ensures; the message only keeps its handle.
        unsafe { SendMessageW(window, WM_SETICON, kind as usize, self.0 as isize) };
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: LoadImageW gave the icon to this value, not shared, and
        // nothing else destroys it.
        unsafe { DestroyIcon(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::Graphics::Gdi::{BITMAP, DeleteObject, GetObjectW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO, WM_GETICON};

    use super::*;
    use crate::wide;
    use crate::window::{Window, WindowOptions};

    /// The icon of a program for Windows, in user32.dll.
    fn icon_of_windows(size: i32) -> Icon {
        let name = wide("user32.dll");
        // SAFETY: the name is null-terminated, and user32.dll stays loaded:
        // this program is linked with it.
        let user32 = unsafe { GetModuleHandleW(name.as_ptr()) };
        assert!(!user32.is_null());
        Icon::load(user32, 100, size).unwrap()
    }

    /// The width and the height of an icon, as Windows has it, or `None` if
    /// it was destroyed.
    fn size_of_icon(icon: HICON) -> Option<(i32, i32)> {
        let mut info = ICONINFO::default();
        // SAFETY: `info` is a valid ICONINFO to fill in, and GetIconInfo
        // fails without effects for an icon that is not there.
        if unsafe { GetIconInfo(icon, &mut info) } == 0 {
            return None;
        }
        let mut bitmap = BITMAP::default();
        // SAFETY: the bitmaps of `info` are of this function, which deletes
        // them, and `bitmap` has room for what GetObjectW writes.
        unsafe {
            GetObjectW(
                info.hbmColor,
                size_of::<BITMAP>() as i32,
                (&raw mut bitmap).cast(),
            );
            DeleteObject(info.hbmColor);
            DeleteObject(info.hbmMask);
        }
        Some((bitmap.bmWidth, bitmap.bmHeight))
    }

    #[test]
    fn each_icon_has_the_size_of_its_scale() {
        for (dpi, small, large) in [
            (96, 16, 32),
            (120, 20, 40),
            (144, 24, 48),
            (168, 28, 56),
            (192, 32, 64),
        ] {
            assert_eq!(Kind::Small.size(dpi), small, "at {dpi} DPI");
            assert_eq!(Kind::Large.size(dpi), large, "at {dpi} DPI");
        }
    }

    #[test]
    fn an_icon_loads_at_each_size_and_not_only_at_the_first_one() {
        // All of them live at once.
        let sizes = [16, 32, 24, 48];
        let icons = sizes.map(icon_of_windows);
        assert_eq!(
            icons.each_ref().map(|icon| size_of_icon(icon.0)),
            sizes.map(|size| Some((size, size)))
        );
    }

    #[test]
    fn a_window_has_the_icon_that_it_gets_until_it_is_dropped() {
        let window = Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        let icon_of_window = |kind: u32| {
            // SAFETY: the window is of this thread, and the message has no
            // pointers.
            unsafe { SendMessageW(window.handle(), WM_GETICON, kind as usize, 0) as HICON }
        };
        let (small, large) = (icon_of_windows(16), icon_of_windows(32));
        small.give(window.handle(), Kind::Small);
        assert_eq!(icon_of_window(ICON_SMALL), small.0);
        assert_ne!(icon_of_window(ICON_BIG), small.0);
        large.give(window.handle(), Kind::Large);
        assert_eq!(icon_of_window(ICON_SMALL), small.0);
        assert_eq!(icon_of_window(ICON_BIG), large.0);

        // The window first, as in its fields.
        drop(window);
        let handles = [small.0, large.0];
        assert_eq!(handles.map(size_of_icon), [Some((16, 16)), Some((32, 32))]);
        drop((small, large));
        assert_eq!(handles.map(size_of_icon), [None, None]);
    }

    #[test]
    fn a_program_without_an_icon_has_none() {
        // The one of these tests: only meiga.exe has the resource.
        assert!(Icon::of_program(Kind::Small, 96).is_none());
        assert!(Icon::of_program(Kind::Large, 144).is_none());
    }
}
