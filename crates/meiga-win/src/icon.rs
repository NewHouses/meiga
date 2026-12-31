//! The icon of a window, from the resources of its program (maintenance M9).
//!
//! The window does not give Windows an icon (`WM_SETICON`): it answers when
//! it is asked for one (`WM_GETICON`). The taskbar of each monitor asks at
//! its own scale, and gets the image of its size, instead of having to scale
//! the only one that the window would have.

use std::cell::RefCell;
use std::ops::RangeInclusive;
use std::ptr;

use windows_sys::Win32::Foundation::{HINSTANCE, LPARAM, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, HICON, ICON_BIG, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, USER_DEFAULT_SCREEN_DPI,
};

/// The name of the icon in the resources of `meiga.exe`, a number, which the
/// `build.rs` of the program writes.
const RESOURCE: u16 = 1;

/// The side of the small icon at a scale of 100 %, in pixels.
const SMALL: u32 = 16;

/// The side of the large one, as the taskbar shows it. `SM_CXICON`, the size
/// that Windows gives for it, is 32, which the taskbar reduces.
const LARGE: u32 = 24;

/// The DPI that a monitor can have, from 100 % to 500 %.
const SCALES: RangeInclusive<u32> = 96..=480;

/// The icon of a program, at each size that a window of it was asked for.
///
/// Windows does not copy the icon that a window answers with: each one lives
/// as long as this.
#[derive(Debug)]
pub(crate) struct Icons {
    program: HINSTANCE,
    name: u16,
    loaded: RefCell<Vec<Icon>>,
}

impl Icons {
    /// The icon of this program.
    pub(crate) fn of_program() -> Self {
        // SAFETY: a null name returns the handle of the executable of this
        // process, which stays loaded while the process runs.
        let program = unsafe { GetModuleHandleW(ptr::null()) };
        Self::new(program, RESOURCE)
    }

    fn new(program: HINSTANCE, name: u16) -> Self {
        Self {
            program,
            name,
            loaded: RefCell::default(),
        }
    }

    /// The answer of a window to `WM_GETICON`: `kind` and `dpi` are the
    /// parameters of the message. Some programs ask without a DPI, 0: then,
    /// or with one that no monitor has, the icon is the one for
    /// `window_dpi`. `None` if the program has no icon, as the ones of the
    /// tests.
    pub(crate) fn answer(&self, kind: WPARAM, dpi: LPARAM, window_dpi: u32) -> Option<HICON> {
        let dpi = u32::try_from(dpi)
            .ok()
            .filter(|dpi| SCALES.contains(dpi))
            .unwrap_or(window_dpi);
        let side = if kind == ICON_BIG as WPARAM {
            LARGE
        } else {
            SMALL
        };
        let size = side * dpi / USER_DEFAULT_SCREEN_DPI;
        if let Some(icon) = self.loaded.borrow().iter().find(|icon| icon.size == size) {
            return Some(icon.handle);
        }
        let icon = Icon::load(self.program, self.name, size)?;
        let handle = icon.handle;
        self.loaded.borrow_mut().push(icon);
        Some(handle)
    }
}

/// An icon of this process, which is destroyed with it.
#[derive(Debug)]
struct Icon {
    size: u32,
    handle: HICON,
}

impl Icon {
    /// The icon `name` of `module`, `size` pixels wide and high: the image
    /// of that size, or the nearest one, scaled.
    fn load(module: HINSTANCE, name: u16, size: u32) -> Option<Self> {
        let side = i32::try_from(size).ok()?;
        // Not shared (LR_SHARED): Windows documents that it may give the
        // size that it loaded first, whatever the one that it is asked for.
        // SAFETY: a name below 65 536 is a number, and not a pointer
        // (MAKEINTRESOURCE). LoadImageW fails without effects for a resource
        // that the module does not have.
        let handle = unsafe {
            LoadImageW(
                module,
                ptr::without_provenance(usize::from(name)),
                IMAGE_ICON,
                side,
                side,
                LR_DEFAULTCOLOR,
            )
        };
        (!handle.is_null()).then(|| Self { size, handle })
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: LoadImageW gave the icon to this value, not shared, and
        // nothing else destroys it.
        unsafe { DestroyIcon(self.handle) };
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::Graphics::Gdi::{BITMAP, DeleteObject, GetObjectW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetIconInfo, ICON_SMALL, ICON_SMALL2, ICONINFO,
    };

    use super::*;
    use crate::wide;

    impl Icons {
        /// The icon of a program for Windows, in user32.dll: the program of
        /// the tests has none.
        pub(crate) fn of_windows() -> Self {
            let name = wide("user32.dll");
            // SAFETY: the name is null-terminated, and user32.dll stays
            // loaded: this program is linked with it.
            let user32 = unsafe { GetModuleHandleW(name.as_ptr()) };
            assert!(!user32.is_null());
            Self::new(user32, 100)
        }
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
    fn each_scale_gets_an_icon_of_its_size() {
        let icons = Icons::of_windows();
        let size = |kind: u32, dpi: LPARAM| {
            let icon = icons.answer(kind as WPARAM, dpi, 120).unwrap();
            size_of_icon(icon).unwrap()
        };
        for (dpi, small, large) in [
            (96, 16, 24),
            (120, 20, 30),
            (144, 24, 36),
            (168, 28, 42),
            (192, 32, 48),
            (480, 80, 120),
        ] {
            assert_eq!(size(ICON_SMALL, dpi), (small, small), "at {dpi} DPI");
            assert_eq!(size(ICON_SMALL2, dpi), (small, small), "at {dpi} DPI");
            assert_eq!(size(ICON_BIG, dpi), (large, large), "at {dpi} DPI");
        }
        // The one of the window, of 120 DPI, for what is not a scale.
        for dpi in [0, 95, 481, -96, LPARAM::MIN, LPARAM::MAX] {
            assert_eq!(size(ICON_SMALL, dpi), (20, 20), "at {dpi} DPI");
            assert_eq!(size(ICON_BIG, dpi), (30, 30), "at {dpi} DPI");
        }
    }

    #[test]
    fn an_icon_is_loaded_once_and_lives_with_the_others() {
        let icons = Icons::of_windows();
        let ask = |kind: u32, dpi| icons.answer(kind as WPARAM, dpi, 96).unwrap();
        // The small one at 150 % and the large one at 100 % are the same.
        let handles = [
            ask(ICON_SMALL, 144),
            ask(ICON_BIG, 96),
            ask(ICON_BIG, 144),
            ask(ICON_BIG, 0),
        ];
        assert_eq!(handles[0], handles[1]);
        assert_eq!(handles[0], handles[3]);
        assert_ne!(handles[0], handles[2]);
        assert_eq!(icons.loaded.borrow().len(), 2);
        assert_eq!(size_of_icon(handles[0]), Some((24, 24)));
        assert_eq!(size_of_icon(handles[2]), Some((36, 36)));
        drop(icons);
        assert_eq!(handles.map(size_of_icon), [None; 4]);
    }

    #[test]
    fn a_program_without_an_icon_has_none() {
        // The one of these tests: only meiga.exe has the resource.
        let icons = Icons::of_program();
        assert!(icons.answer(ICON_BIG as WPARAM, 96, 96).is_none());
        assert!(icons.loaded.borrow().is_empty());
    }
}
