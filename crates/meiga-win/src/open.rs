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
//!
//! The file of a link opens as an item of the shell, which its path names
//! as it is (`SHParseDisplayName`), and not by its path: for a file that is
//! not there, `ShellExecuteExW` would look for a program with its name and
//! an extension of `PATHEXT`, as `cmd` for `C:\Windows\System32\cmd`, and
//! run it without the question of meiga.

use std::ffi::{CStr, c_void};
use std::path::Path;
use std::sync::OnceLock;
use std::{io, mem, ptr, slice, thread};

use meiga_core::link::Target;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MessageBoxW, SW_SHOWNORMAL,
};

use crate::link::{full_path, runs_program};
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
    fn CoTaskMemFree(memory: *const c_void);
}

/// The apartment of the thread, `COINIT_APARTMENTTHREADED`, without the
/// old DDE of OLE 1, `COINIT_DISABLE_OLE1DDE`, as `ShellExecuteExW` asks.
const COINIT: u32 = 0x2 | 0x4;

/// `SHELLEXECUTEINFOW`, of `shellapi.h`: meiga fills in the size, the
/// flags, what it opens (a file by its name, with its parameters, or the
/// item of the shell of a link, `id_list`) and how its window shows, and the
/// rest is zero.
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

/// `SHParseDisplayName`.
type ParseFn =
    unsafe extern "system" fn(*const u16, *mut c_void, *mut *mut c_void, u32, *mut u32) -> i32;

/// `SHGetNameFromIDList`.
type NameFn = unsafe extern "system" fn(*const c_void, u32, *mut *mut u16) -> i32;

/// `AssocQueryStringW`.
type AssocFn =
    unsafe extern "system" fn(u32, i32, *const u16, *const u16, *mut u16, *mut u32) -> i32;

/// The flags of `ShellExecuteExW`: wait until the program starts, also
/// through DDE, before the thread goes; and show no error. And, for the
/// file of a link, open the item of the shell of `id_list`, and not a file
/// by its name.
const SEE_MASK_NOASYNC: u32 = 0x100;
const SEE_MASK_FLAG_NO_UI: u32 = 0x400;
const SEE_MASK_INVOKEIDLIST: u32 = 0xC;

/// What `SHGetNameFromIDList` gives of an item: its path in the file
/// system, as Windows has it, with its long names.
const SIGDN_FILESYSPATH: u32 = 0x8005_8000;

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
/// no program, Windows asks which one opens it. A file opens only if it is
/// there as its path names it, and one that can run a program only if the
/// user was `asked` (`open_item`). On a thread of its own, as [`open`]:
/// it returns at once, and if Windows cannot, a message box with `title`
/// tells why. Returns an error if Windows cannot start the thread.
pub fn open_link(target: &Target, asked: bool, title: &str) -> io::Result<()> {
    match target {
        Target::Web(uri) => on_its_thread(uri, title, |uri| shell_execute(uri, None)),
        Target::File(path) => on_its_thread(path, title, move |path| open_item(path, asked)),
    }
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
pub(crate) fn with_com<T>(work: impl FnOnce() -> T) -> T {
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
    let file = wide(file);
    let parameters = parameters.map(wide);
    let mut info = execute_info();
    info.file = file.as_ptr();
    info.parameters = parameters
        .as_ref()
        .map_or(ptr::null(), |text| text.as_ptr());
    with_com(|| execute(&mut info))
}

/// Opens the file or the folder at `path`, as a double click in the
/// Explorer opens it, on this thread, which takes COM for it while it
/// waits: the item of the shell that `path` names as it is ([`Item`]), so
/// that Windows does not look for a program with that name and an
/// extension of `PATHEXT`, as it does for a file that is not there. Returns
/// why it could not, or why it does not open it ([`item_to_open`]).
fn open_item(path: &str, asked: bool) -> io::Result<()> {
    with_com(|| {
        let item = item_to_open(path, asked)?;
        let mut info = execute_info();
        info.mask |= SEE_MASK_INVOKEIDLIST;
        info.id_list = item.0;
        execute(&mut info)
    })
}

/// The item of the shell of `path`, a file or a folder that is there as
/// `path` names it, once Windows has read its `.` and `..` segments
/// ([`full_path`]), which `SHParseDisplayName` does not take; to open it, on
/// a thread with COM. One that can run a program, by its name as Windows has
/// it, opens only if the user was `asked`: a short name could hide it from
/// the question of meiga, which only had the path of the link. Otherwise,
/// why it does not open.
fn item_to_open(path: &str, asked: bool) -> io::Result<Item> {
    let item = Item::parse(&full_path(path).unwrap_or_else(|| path.to_owned()))?;
    if !asked && runs_program(&item.path()?) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "it can run a program, which meiga opens only after asking",
        ));
    }
    Ok(item)
}

/// A `SHELLEXECUTEINFOW` with the flags of meiga, the default verb, as a
/// double click in the Explorer, and a window shown as usual, without what
/// it opens yet.
fn execute_info() -> ExecuteInfo {
    ExecuteInfo {
        size: mem::size_of::<ExecuteInfo>() as u32,
        mask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        window: ptr::null_mut(),
        verb: ptr::null(),
        file: ptr::null(),
        parameters: ptr::null(),
        directory: ptr::null(),
        show: SW_SHOWNORMAL,
        instance: ptr::null_mut(),
        id_list: ptr::null_mut(),
        class: ptr::null(),
        class_key: ptr::null_mut(),
        hot_key: 0,
        icon: ptr::null_mut(),
        process: ptr::null_mut(),
    }
}

/// Calls `ShellExecuteExW` with `info`, on a thread with COM, and waits
/// until the program starts. Returns why it could not.
fn execute(info: &mut ExecuteInfo) -> io::Result<()> {
    let execute = execute_function().ok_or_else(no_shell)?;
    // SAFETY: the function is ShellExecuteExW, and `info` is a valid
    // SHELLEXECUTEINFOW for it, whose strings and item outlive the call.
    let started = unsafe { execute(info) } != 0;
    // Before COM goes, which may change it.
    (!started)
        .then(io::Error::last_os_error)
        .map_or(Ok(()), Err)
}

/// An item of the shell, a file or a folder, as `SHParseDisplayName` gives
/// it: its list of identifiers, freed when it is dropped.
struct Item(*mut c_void);

impl Item {
    /// The item that `path` names as it is, on a thread with COM: a file or
    /// a folder that is there, without guessing an extension, and without
    /// what Windows drops at the end of a path. Otherwise, why not, as
    /// `ERROR_FILE_NOT_FOUND`.
    fn parse(path: &str) -> io::Result<Self> {
        let parse = parse_function().ok_or_else(no_shell)?;
        let path = wide(path);
        let (mut list, mut attributes) = (ptr::null_mut(), 0);
        // SAFETY: the function is SHParseDisplayName, the path is
        // null-terminated, there is no bind context, and it writes the list
        // and the attributes that it was asked for, none.
        let result = unsafe {
            parse(
                path.as_ptr(),
                ptr::null_mut(),
                &mut list,
                0,
                &mut attributes,
            )
        };
        if result < 0 || list.is_null() {
            return Err(hresult_error(result));
        }
        Ok(Self(list))
    }

    /// Its path in the file system, as Windows has it, with the long names.
    fn path(&self) -> io::Result<String> {
        let name = name_function().ok_or_else(no_shell)?;
        let mut text = ptr::null_mut();
        // SAFETY: the function is SHGetNameFromIDList, the list is valid
        // while `self` exists, and it gives a string that CoTaskMemFree
        // frees.
        let result = unsafe { name(self.0, SIGDN_FILESYSPATH, &mut text) };
        if result < 0 || text.is_null() {
            return Err(hresult_error(result));
        }
        // SAFETY: the string is null-terminated, and freed once it is read.
        let path = unsafe {
            let length = (0..).take_while(|&at| *text.add(at) != 0).count();
            let path = String::from_utf16_lossy(slice::from_raw_parts(text, length));
            CoTaskMemFree(text.cast());
            path
        };
        Ok(path)
    }
}

impl Drop for Item {
    fn drop(&mut self) {
        // SAFETY: SHParseDisplayName gave the list, which CoTaskMemFree
        // frees, as ILFree does.
        unsafe { CoTaskMemFree(self.0) };
    }
}

/// The error of an `HRESULT` that failed: the error of Windows that it
/// carries, as `ERROR_FILE_NOT_FOUND`, if it carries one (`FACILITY_WIN32`).
fn hresult_error(result: i32) -> io::Error {
    let code = result as u32;
    if code & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((code & 0xFFFF) as i32)
    } else {
        io::Error::other(format!("HRESULT {code:#010x}"))
    }
}

/// Why nothing opens without `shell32.dll`.
fn no_shell() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "shell32.dll could not be loaded")
}

/// `SHParseDisplayName`, in `shell32.dll`, which meiga loads the first time
/// that it opens the file of a link. `None` if it cannot.
fn parse_function() -> Option<ParseFn> {
    static FUNCTION: OnceLock<Option<ParseFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let function = load("shell32.dll", c"SHParseDisplayName")?;
        // SAFETY: shlobj_core.h declares SHParseDisplayName with this
        // signature.
        Some(unsafe { mem::transmute::<unsafe extern "system" fn() -> isize, ParseFn>(function) })
    })
}

/// `SHGetNameFromIDList`, in `shell32.dll`, which meiga loads the first
/// time that it opens the file of a link. `None` if it cannot.
fn name_function() -> Option<NameFn> {
    static FUNCTION: OnceLock<Option<NameFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let function = load("shell32.dll", c"SHGetNameFromIDList")?;
        // SAFETY: shobjidl_core.h declares SHGetNameFromIDList with this
        // signature.
        Some(unsafe { mem::transmute::<unsafe extern "system" fn() -> isize, NameFn>(function) })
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
    fn the_file_of_a_link_opens_only_as_its_path_names_it_and_asked_if_it_runs_a_program() {
        use windows_sys::Win32::Storage::FileSystem::{GetLongPathNameW, GetShortPathNameW};

        /// `path` with the long or the short names of Windows.
        fn named(path: &str, long: bool) -> String {
            let path = wide(path);
            let mut named = [0_u16; 1024];
            // SAFETY: the path is null-terminated, and the buffer has the
            // size that it is given. Without short names on its disk, both
            // are the same.
            let length = unsafe {
                if long {
                    GetLongPathNameW(path.as_ptr(), named.as_mut_ptr(), named.len() as u32)
                } else {
                    GetShortPathNameW(path.as_ptr(), named.as_mut_ptr(), named.len() as u32)
                }
            } as usize;
            assert!(length > 0 && length < named.len());
            String::from_utf16(&named[..length]).unwrap()
        }

        let folder = std::env::temp_dir().join(format!("meiga-open-item-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("a folder")).unwrap();
        std::fs::write(folder.join("run.cmd"), "@echo meiga").unwrap();
        std::fs::write(folder.join("note.txt"), "meiga").unwrap();
        std::fs::write(folder.join("a long name.cmd"), "@echo meiga").unwrap();
        // The temporary folder may be named with short names, as on the CI.
        let long = named(folder.to_str().unwrap(), true);
        let path = |name: &str| format!(r"{long}\{name}");
        let opened = |path: &str, asked: bool| {
            with_com(|| item_to_open(path, asked).and_then(|item| item.path()))
        };
        // Without its extension, or with a dot at its end, Windows does not
        // look for `run.cmd`, which `ShellExecuteExW` would run.
        for name in ["run", "run.", "missing.txt"] {
            let error = opened(&path(name), true).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{name}");
        }
        // Its `.` and `..` segments and its doubled separators are read as
        // Windows reads them, which `SHParseDisplayName` does not take.
        for name in [r"a folder\..\note.txt", r".\note.txt", r"\note.txt"] {
            assert_eq!(
                opened(&path(name), false).unwrap(),
                path("note.txt"),
                "{name}"
            );
        }
        let error = opened(&path(r"a folder\..\run.cmd"), false).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        // A program opens only if the user was asked, also when its path has
        // what Windows drops at its end, or is its short name.
        let short = named(&path("a long name.cmd"), false);
        for (link, opens) in [
            (path("run.cmd"), path("run.cmd")),
            (path("run.cmd."), path("run.cmd")),
            (path("run.cmd "), path("run.cmd")),
            (short, path("a long name.cmd")),
        ] {
            let error = opened(&link, false).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{link}");
            assert_eq!(opened(&link, true).unwrap(), opens, "{link}");
        }
        // Text and a folder open without asking, as Windows has them.
        assert_eq!(opened(&path("note.txt"), false).unwrap(), path("note.txt"));
        assert_eq!(opened(&path("a folder"), false).unwrap(), path("a folder"));
        assert_eq!(
            opened(&path(r"a folder\"), false).unwrap(),
            path("a folder")
        );
        std::fs::remove_dir_all(&folder).unwrap();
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
