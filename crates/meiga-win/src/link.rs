//! What Windows says of a link of the output (subphase 8.5, ADR 0056):
//! whether the file that it opens can run a program, which meiga asks
//! before opening, and the name of a host in ASCII, as the browser looks it
//! up, which the tooltip of a link shows next to the one that the link
//! has, when they differ.
//!
//! `AssocIsDangerous` is in `shlwapi.dll`, which meiga loads the first time,
//! as `AssocQueryStringW` (`open.rs`); `IdnToAscii` comes from
//! `kernel32.dll`, which `meiga.exe` already imports, and not from
//! `normaliz.dll`, where `windows-sys` takes it: `meiga.exe` keeps its nine
//! DLLs.

use std::mem;
use std::sync::OnceLock;

use meiga_core::link;

use crate::open::load;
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
    let Some(dangerous) = dangerous_function() else {
        return true;
    };
    let extension = wide(extension);
    // SAFETY: the function is AssocIsDangerous, and the extension is
    // null-terminated.
    unsafe { dangerous(extension.as_ptr()) != 0 }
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

    #[test]
    fn a_program_or_a_dangerous_type_runs_a_program() {
        // On a thread without COM.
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
