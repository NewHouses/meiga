//! What Windows says of a link of the output (subphase 8.5, ADR 0056):
//! the path of the file that it opens, as Windows reads it; whether that
//! file can run a program, which meiga asks before opening it; and the name
//! of a host in ASCII, as the browser looks it up, which the tooltip of a
//! link shows.
//!
//! `AssocIsDangerous` is in `shlwapi.dll`, which meiga loads the first time,
//! as `AssocQueryStringW` (`open.rs`); `IdnToAscii` comes from
//! `kernel32.dll`, which `meiga.exe` already imports, and not from
//! `normaliz.dll`, where `windows-sys` takes it: `meiga.exe` keeps its nine
//! DLLs.

use std::sync::OnceLock;
use std::{mem, ptr};

use meiga_core::link;
use windows_sys::Win32::Storage::FileSystem::GetFullPathNameW;

use crate::open::{load, with_com};
use crate::wide;

#[link(name = "kernel32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
unsafe extern "system" {
    fn IdnToAscii(
        flags: u32,
        unicode: *const u16,
        unicode_length: i32,
        ascii: *mut u16,
        ascii_length: i32,
    ) -> i32;
}

/// `AssocIsDangerous`.
type DangerousFn = unsafe extern "system" fn(*const u16) -> i32;

/// The most characters of the name of a host in ASCII, as DNS allows it.
const MAX_HOST: usize = 255;

/// The path of the file of a link as Windows reads it (`GetFullPathNameW`):
/// without its `.` and `..` segments and its doubled separators, with
/// backslashes, and without what Windows drops at the end of its names (the
/// dots and the spaces of the last one, and a dot of the others). Only the
/// text changes: Windows neither looks at the disk nor guesses an
/// extension, and a `..` does not go above the drive, nor above the
/// distribution of WSL. A path of the file of a link is absolute, so the
/// folder of meiga does not change it. `None` if Windows cannot read it.
pub fn full_path(path: &str) -> Option<String> {
    let path = wide(path);
    let mut full = vec![0_u16; 260];
    // The second try has the room that the first one asked for.
    for _ in 0..2 {
        // SAFETY: the path is null-terminated, and the buffer has the size
        // that it is given, which fits in a u32; without room, Windows
        // writes nothing and says how much it needs.
        let length = unsafe {
            GetFullPathNameW(
                path.as_ptr(),
                u32::try_from(full.len()).ok()?,
                full.as_mut_ptr(),
                ptr::null_mut(),
            )
        } as usize;
        if length == 0 {
            return None;
        }
        // With room, the length without the null; without it, with it.
        if length < full.len() {
            return Some(String::from_utf16_lossy(&full[..length]));
        }
        full.resize(length, 0);
    }
    None
}

/// Whether the file at `path` can run a program when it opens, by its name:
/// as in Windows Terminal, its path, as Windows reads it, ends with an
/// extension of the `PATHEXT` of meiga, as `.exe` or `.cmd`; or else
/// Windows says that its type is dangerous (`AssocIsDangerous`), as the
/// ones of a shortcut, of a screen saver, of an application of HTML or of
/// an installer (`.lnk`, `.scr`, `.hta` and `.msi`), which are not in
/// `PATHEXT`. If Windows cannot say it, it can. The name is the one of the
/// file only if it is there as `path` names it, which `open::open_link`
/// makes sure of: for a file that is not there, `ShellExecuteExW` would
/// look for a program with its name and an extension of `PATHEXT`.
pub fn runs_program(path: &str) -> bool {
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    link::in_pathext(path, &pathext) || link::extension(path).is_some_and(dangerous_type)
}

/// Whether Windows says that the type of `extension`, with its dot, is
/// dangerous, or cannot say it.
fn dangerous_type(extension: &str) -> bool {
    dangerous_function().is_none_or(|dangerous| ask(dangerous, extension))
}

/// What `dangerous`, `AssocIsDangerous`, says of the type of `extension`.
/// The thread takes COM while it asks, which the one of the window does not
/// have: without it, Windows uses the COM of the other threads, and crashes
/// now and then if one of them leaves it meanwhile, as the one that opens
/// another link (maintenance M7).
fn ask(dangerous: DangerousFn, extension: &str) -> bool {
    let extension = wide(extension);
    with_com(|| {
        // SAFETY: the function is AssocIsDangerous, and the extension is
        // null-terminated.
        unsafe { dangerous(extension.as_ptr()) != 0 }
    })
}

/// `AssocIsDangerous`, in `shlwapi.dll`, which meiga loads the first time
/// that it asks it. `None` if it cannot.
fn dangerous_function() -> Option<DangerousFn> {
    static FUNCTION: OnceLock<Option<DangerousFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let function = load("shlwapi.dll", c"AssocIsDangerous")?;
        // SAFETY: shlwapi.h declares AssocIsDangerous with this signature.
        Some(unsafe {
            mem::transmute::<unsafe extern "system" fn() -> isize, DangerousFn>(function)
        })
    })
}

/// The name of `host` in ASCII, as the browser looks it up: its labels that
/// are not ASCII in Punycode (`xn--…`, `IdnToAscii`). `None` if it is all
/// ASCII already, or Windows cannot convert it, as when a label is too long.
pub fn ascii_host(host: &str) -> Option<String> {
    if host.is_ascii() {
        return None;
    }
    let unicode: Vec<u16> = host.encode_utf16().collect();
    let length = i32::try_from(unicode.len()).ok()?;
    let mut ascii = [0_u16; MAX_HOST];
    // SAFETY: the name is valid for `length` units, and the buffer for
    // MAX_HOST, which fits in an i32; IdnToAscii writes no more than it says.
    let written = unsafe {
        IdnToAscii(
            0,
            unicode.as_ptr(),
            length,
            ascii.as_mut_ptr(),
            MAX_HOST as i32,
        )
    };
    let written = usize::try_from(written)
        .ok()
        .filter(|&written| written > 0)?;
    Some(String::from_utf16_lossy(&ascii[..written]))
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
    unsafe extern "system" {
        fn CoGetApartmentType(apartment: *mut i32, qualifier: *mut i32) -> i32;
    }

    /// In the place of `AssocIsDangerous`: whether the thread that asks has
    /// COM, in an apartment of its own (`APTTYPE_STA` or `APTTYPE_MAINSTA`).
    /// A thread without it is in the one of all the threads, if the process
    /// has it.
    unsafe extern "system" fn has_com(_: *const u16) -> i32 {
        let (mut apartment, mut qualifier) = (0, 0);
        // SAFETY: both are valid for CoGetApartmentType to fill in.
        let result = unsafe { CoGetApartmentType(&mut apartment, &mut qualifier) };
        i32::from(result >= 0 && matches!(apartment, 0 | 3))
    }

    #[test]
    fn the_thread_that_asks_has_com_only_while_it_asks() {
        thread::spawn(|| {
            // SAFETY: the function does not read its parameter.
            let now = || unsafe { has_com(ptr::null()) } != 0;
            assert!(!now());
            assert!(ask(has_com, ".txt"));
            assert!(!now());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn a_program_or_a_dangerous_type_runs_a_program() {
        // On a thread without COM, as the one of the window.
        thread::spawn(|| {
            for path in [
                r"C:\meiga\a.exe",
                r"C:\meiga\a.CMD",
                r"C:\meiga\a.bat. ",
                r"C:\meiga\a.lnk",
                r"C:\meiga\a.hta",
                r"C:\meiga\a.scr",
                r"C:\meiga\a.msi",
                r"C:\meiga\a.reg",
                r"\\wsl$\Ubuntu\home\a.url",
            ] {
                assert!(runs_program(path), "{path}");
            }
            for path in [
                r"C:\meiga\a.txt",
                r"C:\meiga\a.pdf",
                r"C:\meiga\a.png",
                r"C:\meiga\README",
                r"C:\meiga\",
                r"\\wsl$\Ubuntu\home\a.rs",
            ] {
                assert!(!runs_program(path), "{path}");
            }
        })
        .join()
        .unwrap();
        assert!(dangerous_function().is_some());
    }

    #[test]
    fn the_path_of_a_file_is_read_as_windows_reads_it() {
        for (path, full) in [
            (r"C:\x\sub\..\a.txt", r"C:\x\a.txt"),
            (r"C:\x\.\a.txt", r"C:\x\a.txt"),
            (r"C:\x\\a.txt", r"C:\x\a.txt"),
            ("C:/x/a.txt", r"C:\x\a.txt"),
            (r"C:\x\run.cmd. ", r"C:\x\run.cmd"),
            (r"C:\x\a.\b.txt", r"C:\x\a\b.txt"),
            (r"C:\..\..\x", r"C:\x"),
            (r"C:\x\", r"C:\x\"),
            (r"C:\x\...\y", r"C:\x\...\y"),
            // A `..` does not go above the distribution of WSL.
            (r"\\wsl$\Ubuntu\home\..\..\x", r"\\wsl$\Ubuntu\x"),
            (
                r"\\wsl.localhost\Ubuntu\a\..\b",
                r"\\wsl.localhost\Ubuntu\b",
            ),
        ] {
            assert_eq!(full_path(path).as_deref(), Some(full), "{path}");
        }
        // Longer than the room of the first try.
        let long = "x".repeat(400);
        assert_eq!(
            full_path(&format!(r"C:\{long}\.\a.txt")),
            Some(format!(r"C:\{long}\a.txt"))
        );
    }

    #[test]
    fn a_host_that_is_not_ascii_has_its_name_in_punycode() {
        assert_eq!(ascii_host("аpple.com").as_deref(), Some("xn--pple-43d.com"));
        assert_eq!(ascii_host("bücher.de").as_deref(), Some("xn--bcher-kva.de"));
        assert_eq!(ascii_host("日本.jp").as_deref(), Some("xn--wgv71a.jp"));
        // ASCII already, or a label that DNS does not allow.
        assert_eq!(ascii_host("example.com"), None);
        assert_eq!(ascii_host("xn--pple-43d.com"), None);
        assert_eq!(ascii_host(&format!("{}á.com", "a".repeat(70))), None);
        assert_eq!(ascii_host("á..b"), None);
    }
}
