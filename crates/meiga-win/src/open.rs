//! Opening a file with the program that Windows associates with its type, as
//! the Explorer does, or else with Notepad (subphase 8.4): `config.toml`,
//! which the menu of the profiles opens. And opening a link of the output
//! (subphase 8.5): a web page in the default browser, or a file or a folder
//! as a double click in the Explorer opens it.
//!
//! `ShellExecuteExW` is in `shell32.dll`, and `AssocQueryStringW`, which says
//! whether the type has a program, in `shlwapi.dll`: meiga loads them only
//! the first time, as `SHAppBarMessage` (`window.rs`), and `meiga.exe` keeps
//! its nine DLLs. For a type without a program, `ShellExecuteExW` would ask
//! the user which one opens it, whatever its flags say: Notepad opens it,
//! without asking. Finding the program, which can be a COM server, and
//! starting it can take a while, so it goes on a thread of its own, with
//! COM, as Windows asks, and the window does not wait.

use std::ffi::{CStr, c_void};
use std::path::Path;
use std::sync::OnceLock;
use std::{io, mem, ptr, thread};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MessageBoxW, SW_SHOWNORMAL,
};

use crate::wide;

// COM for the thread, from ole32.dll, which meiga.exe already imports. Not
// from the feature Win32_System_Com of windows-sys: it declares the
// functions of COM that the crate windows uses, as
// CoCreateFreeThreadedMarshaler, from combase.dll, and the linker would take
// them from there, a tenth DLL.
#[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *const c_void, init: u32) -> i32;
    fn CoUninitialize();
}

/// The apartment of the thread, `COINIT_APARTMENTTHREADED`, without the
/// old DDE of OLE 1, `COINIT_DISABLE_OLE1DDE`, as `ShellExecuteExW` asks.
const COINIT: u32 = 0x2 | 0x4;

/// `SHELLEXECUTEINFOW`, of `shellapi.h`: meiga fills in the size, the
/// flags, the file and how its window shows, and the rest is zero.
#[repr(C)]
struct ExecuteInfo {
    size: u32,
    mask: u32,
    window: HWND,
    verb: *const u16,
    file: *const u16,
    parameters: *const u16,
    directory: *const u16,
    show: i32,
    instance: *mut c_void,
    id_list: *mut c_void,
    class: *const u16,
    class_key: *mut c_void,
    hot_key: u32,
    icon: *mut c_void,
    process: *mut c_void,
}

/// `ShellExecuteExW`.
type ExecuteFn = unsafe extern "system" fn(*mut ExecuteInfo) -> i32;

/// `AssocQueryStringW`.
type AssocFn =
    unsafe extern "system" fn(u32, i32, *const u16, *const u16, *mut u16, *mut u32) -> i32;

/// The flags of `ShellExecuteExW`: wait until the program starts, also
/// through DDE, before the thread goes; and show no error.
const SEE_MASK_NOASYNC: u32 = 0x100;
const SEE_MASK_FLAG_NO_UI: u32 = 0x400;

/// What `AssocQueryStringW` asks: the name of the program of a type, which
/// Windows also gives for the apps of the Store, unlike their command;
/// without the key `Unknown`, which asks the user which program opens a type
/// that has none.
const ASSOCSTR_FRIENDLYAPPNAME: i32 = 4;
const ASSOCF_INIT_IGNOREUNKNOWN: u32 = 0x400;
/// What it returns when there is a program, without a buffer for its name.
const S_FALSE: i32 = 1;

/// Opens the file at `path` with the program that Windows associates with
/// its type, or else with `notepad`, the path of Notepad, on a thread of its
/// own: it returns at once. If neither can, a message box with `title`
/// tells why. Returns an error if Windows cannot start the thread.
pub fn open(path: &str, notepad: &str, title: &str) -> io::Result<()> {
    let notepad = notepad.to_owned();
    on_its_thread(path, title, move |path| open_now(path, &notepad))
}

/// Opens a link of the output (subphase 8.5): `target`, the URI of a web
/// page, in the default browser, or the path of a file or of a folder, as a
/// double click in the Explorer opens it, without Notepad: if its type has
/// no program, Windows asks which one opens it. On a thread of its own, as
/// [`open`]: it returns at once, and if Windows cannot, a message box with
/// `title` tells why. Returns an error if Windows cannot start the thread.
pub fn open_link(target: &str, title: &str) -> io::Result<()> {
    on_its_thread(target, title, |target| shell_execute(target, None))
}

/// Does `work` with `what`, a file or a link, on a thread of its own, and
/// if it fails, tells why in a message box with `title`. Returns an error
/// if Windows cannot start the thread.
fn on_its_thread(
    what: &str,
    title: &str,
    work: impl FnOnce(&str) -> io::Result<()> + Send + 'static,
) -> io::Result<()> {
    let (what, title) = (what.to_owned(), title.to_owned());
    thread::Builder::new()
        .name("meiga open".to_owned())
        .spawn(move || {
            if let Err(error) = work(&what) {
                let text = wide(&format!("meiga could not open {what}:\n\n{error}"));
                let title = wide(&title);
                // SAFETY: both strings are null-terminated and outlive the
                // call. Without an owner, the box comes to the front itself.
                unsafe {
                    MessageBoxW(
                        ptr::null_mut(),
                        text.as_ptr(),
                        title.as_ptr(),
                        MB_OK | MB_ICONWARNING | MB_SETFOREGROUND,
                    )
                };
            }
        })
        .map(drop)
}

/// Opens the file at `path`, as [`open`] does, on this thread, and waits
/// until its program starts. Returns why Notepad could not open it, when
/// the program of its type could not either, or it has none.
fn open_now(path: &str, notepad: &str) -> io::Result<()> {
    if has_program(path) && shell_execute(path, None).is_ok() {
        return Ok(());
    }
    // A path of Windows has no quotes.
    shell_execute(notepad, Some(&format!("\"{path}\"")))
}

/// Whether Windows associates a program with the type of the file at
/// `path`, its extension. The thread takes COM while it asks: without it,
/// Windows cannot read the name of a program in its executable, the first
/// time, before it keeps it, and says that the type has none.
fn has_program(path: &str) -> bool {
    let Some(extension) = Path::new(path).extension().and_then(|text| text.to_str()) else {
        return false;
    };
    let Some(query) = assoc_function() else {
        return false;
    };
    let extension = wide(&format!(".{extension}"));
    let mut size = 0;
    let found = with_com(|| {
        // SAFETY: the function is AssocQueryStringW, the extension is
        // null-terminated, and without a buffer it only writes the size of
        // the name in `size`.
        unsafe {
            query(
                ASSOCF_INIT_IGNOREUNKNOWN,
                ASSOCSTR_FRIENDLYAPPNAME,
                extension.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                &mut size,
            )
        }
    });
    found == S_FALSE
}

/// Does `work` with COM on this thread, in the apartment of [`COINIT`], and
/// then gives COM back, if it took it: each call leaves COM as it found it.
fn with_com<T>(work: impl FnOnce() -> T) -> T {
    // SAFETY: the reserved parameter is null, as it has to be.
    let com = unsafe { CoInitializeEx(ptr::null(), COINIT) };
    let done = work();
    if com >= 0 {
        // SAFETY: CoInitializeEx succeeded on this thread, S_OK or S_FALSE,
        // and each success has its CoUninitialize.
        unsafe { CoUninitialize() };
    }
    done
}

/// Opens `file` with the program that Windows associates with its type, or
/// runs it, if it is a program, with `parameters`, on this thread, which
/// takes COM for it while it waits. Returns why it could not.
fn shell_execute(file: &str, parameters: Option<&str>) -> io::Result<()> {
    let execute = execute_function().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "shell32.dll could not be loaded")
    })?;
    let file = wide(file);
    let parameters = parameters.map(wide);
    let mut info = ExecuteInfo {
        size: mem::size_of::<ExecuteInfo>() as u32,
        mask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        window: ptr::null_mut(),
        // The default verb, as a double click in the Explorer.
        verb: ptr::null(),
        file: file.as_ptr(),
        parameters: parameters
            .as_ref()
            .map_or(ptr::null(), |text| text.as_ptr()),
        directory: ptr::null(),
        show: SW_SHOWNORMAL,
        instance: ptr::null_mut(),
        id_list: ptr::null_mut(),
        class: ptr::null(),
        class_key: ptr::null_mut(),
        hot_key: 0,
        icon: ptr::null_mut(),
        process: ptr::null_mut(),
    };
    with_com(|| {
        // SAFETY: the function is ShellExecuteExW, and `info` is a valid
        // SHELLEXECUTEINFOW for it, whose strings outlive the call.
        let started = unsafe { execute(&mut info) } != 0;
        // Before COM goes, which may change it.
        (!started)
            .then(io::Error::last_os_error)
            .map_or(Ok(()), Err)
    })
}

/// `ShellExecuteExW`, in `shell32.dll`, which meiga loads the first time
/// that it opens a file. `None` if it cannot.
fn execute_function() -> Option<ExecuteFn> {
    static FUNCTION: OnceLock<Option<ExecuteFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let function = load("shell32.dll", c"ShellExecuteExW")?;
        // SAFETY: shellapi.h declares ShellExecuteExW with this signature.
        Some(unsafe { mem::transmute::<unsafe extern "system" fn() -> isize, ExecuteFn>(function) })
    })
}

/// `AssocQueryStringW`, in `shlwapi.dll`, which meiga loads the first time
/// that it opens a file. `None` if it cannot.
fn assoc_function() -> Option<AssocFn> {
    static FUNCTION: OnceLock<Option<AssocFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let function = load("shlwapi.dll", c"AssocQueryStringW")?;
        // SAFETY: shlwapi.h declares AssocQueryStringW with this signature.
        Some(unsafe { mem::transmute::<unsafe extern "system" fn() -> isize, AssocFn>(function) })
    })
}

/// The function `name` of the library `library`, of System32, if Windows
/// loads it. The library is never freed: the function points into it.
pub(crate) fn load(library: &str, name: &CStr) -> Option<unsafe extern "system" fn() -> isize> {
    let library = wide(library);
    // SAFETY: the name is null-terminated, and the flag looks for the
    // library, and the ones that it needs, only in System32.
    let module = unsafe {
        LoadLibraryExW(
            library.as_ptr(),
            ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if module.is_null() {
        return None;
    }
    // SAFETY: the module is loaded, and the name is null-terminated.
    unsafe { GetProcAddress(module, name.as_ptr().cast()) }
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use super::*;

    #[test]
    fn the_information_of_shell_execute_has_the_layout_of_windows() {
        // SHELLEXECUTEINFOW in x64: the pointers on boundaries of 8 bytes.
        assert_eq!(mem::size_of::<ExecuteInfo>(), 112);
        assert_eq!(offset_of!(ExecuteInfo, window), 8);
        assert_eq!(offset_of!(ExecuteInfo, show), 48);
        assert_eq!(offset_of!(ExecuteInfo, instance), 56);
        assert_eq!(offset_of!(ExecuteInfo, hot_key), 88);
        assert_eq!(offset_of!(ExecuteInfo, process), 104);
    }

    #[test]
    fn a_file_that_nothing_can_open_says_why() {
        let folder = std::env::temp_dir().join(format!("meiga-open-{}", std::process::id()));
        let missing = folder.join("config.toml");
        let path = missing.to_str().unwrap();
        // Neither the program of its type, which does not ask the user
        // anything, nor a Notepad that is not there.
        let error = shell_execute(path, None).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        let notepad = folder.join("notepad.exe");
        let error = open_now(path, notepad.to_str().unwrap()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        // Also when its type has a program, if the file is not there: then
        // Notepad tries.
        let text = folder.join("notes.txt");
        let error = open_now(text.to_str().unwrap(), notepad.to_str().unwrap()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(execute_function().is_some());
        // Each call leaves COM as it found it: this thread can take another
        // apartment now.
        // SAFETY: the reserved parameter is null, and the success has its
        // CoUninitialize.
        let com = unsafe { CoInitializeEx(ptr::null(), 0) };
        assert_eq!(com, 0, "{com:#x}");
        // SAFETY: CoInitializeEx succeeded on this thread.
        unsafe { CoUninitialize() };
    }

    #[test]
    fn a_type_has_a_program_only_if_windows_says_so() {
        // Windows opens text with Notepad, and a type that no program knows,
        // or no type, has none: not the dialog that asks for one. On a new
        // Windows, which has not kept the name of Notepad yet, as on the
        // CI, it says that text has a program only with COM.
        assert!(has_program(r"C:\meiga\notes.txt"));
        assert!(!has_program(r"C:\meiga\config.no-program-of-meiga"));
        assert!(!has_program(r"C:\meiga\README"));
        assert!(assoc_function().is_some());
    }
}
