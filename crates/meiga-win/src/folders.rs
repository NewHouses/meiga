//! The folders of the explorer (ADR 0037): reads the entries of a folder, on
//! a thread of its own, and puts them in the order of the Explorer of
//! Windows, the folders first.
//!
//! It reads them with `GetFileInformationByHandleEx` and
//! `FileFullDirectoryInfo`, 32 KiB at a time, the fastest of the ways that
//! subphase 5.1 measured: `FindFirstFileExW`, which `std::fs::read_dir`
//! uses, asks for them 4 KiB at a time, or 64 KiB with
//! `FIND_FIRST_EX_LARGE_FETCH`, which was slower, and copies each one; and
//! `read_dir` also makes a string of each name. Each record gives the name
//! and the attributes of an entry and, for a reparse point, its tag, in place
//! of the size of the extended attributes, which it cannot have: so the
//! listing never opens an entry, which with the files of OneDrive could
//! bring them from the network.
//!
//! The order is the one of the sort keys of `LCMapStringEx` with
//! `SORT_DIGITSASNUMBERS`, in the language of the user, which is the one of
//! the Explorer: the numbers in the names go by their values, and upper and
//! lower case and accents only count when nothing else tells two names
//! apart. Making the key of each name once, and comparing the keys byte by
//! byte, is several times faster than comparing the names with
//! `CompareStringEx`.
//!
//! Each listing runs on a thread of its own, which ends with it: while
//! nothing is read, the explorer has no thread. [`Readings`] keeps them: a
//! newer listing cancels the one before it, which stops before its next
//! block, or before it sorts; and at the end of the program, it waits for
//! all of them. A folder of the network that does not answer keeps only its
//! own thread waiting, until Windows gives up.
//!
//! This PC lists the drives and the distributions of WSL (ADR 0042), whose
//! folders Windows serves through `\\wsl.localhost` over 9P: there, the
//! names that start with a dot are hidden, as `ls` hides them, since WSL
//! gives them without the attribute.

use std::borrow::Cow;
use std::io;
use std::mem::offset_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use std::slice;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use meiga_core::explorer::path::THIS_PC;
use meiga_core::explorer::{Kind, Listing, Request, Ticket};
use meiga_core::wsl;
use windows_sys::Win32::Foundation::{
    ERROR_CANCELLED, ERROR_DIRECTORY, ERROR_FILE_NOT_FOUND, ERROR_INSUFFICIENT_BUFFER,
    ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, FALSE, GetLastError, INVALID_HANDLE_VALUE,
    WAIT_OBJECT_0,
};
use windows_sys::Win32::Globalization::{LCMAP_SORTKEY, LCMapStringEx, SORT_DIGITSASNUMBERS};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FULL_DIR_INFO, FILE_LIST_DIRECTORY, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FileFullDirectoryInfo, FileFullDirectoryRestartInfo,
    GetFileInformationByHandleEx, GetLogicalDrives, OPEN_EXISTING,
};
use windows_sys::Win32::System::Threading::WaitForSingleObject;

use crate::{Error, profiles, wide};

/// How much of a folder each call reads: in subphase 5.1, 16 and 32 KiB were
/// the fastest, and 4 and 64 KiB, the sizes of `FindFirstFileExW`, slower.
const BLOCK: usize = 32 * 1024;

/// The bytes of a record of `FileFullDirectoryInfo` before its name.
const HEADER: usize = offset_of!(FILE_FULL_DIR_INFO, FileName);

/// The bit of the tags of the reparse points that name another entry:
/// symbolic links, junctions, and the symbolic links of WSL
/// (`IsReparseTagNameSurrogate`).
const NAME_SURROGATE: u32 = 0x2000_0000;

/// Reads the entries of `folder`, a path of the explorer
/// ([`meiga_core::explorer::path::normalize`]), and puts them in the order
/// of the Explorer of Windows, the folders first. It stops with
/// `ERROR_CANCELLED` if `cancel` is true before a block of the folder, or
/// before it sorts them. A file is not a folder: `ERROR_DIRECTORY`. This
/// PC ([`THIS_PC`]) gives the drives and the distributions of WSL. In a
/// folder of a distribution, a name that starts with a dot is hidden
/// ([`hidden`]).
pub fn read(folder: &str, cancel: &AtomicBool) -> Result<Listing, Error> {
    if folder == THIS_PC {
        return this_pc();
    }
    let entries = entries(folder, cancel)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(cancelled());
    }
    Ok(entries.sorted(wsl::is_wsl(folder)))
}

/// The entries of `folder`, a path of the explorer, as Windows gives them,
/// without `.` and `..`, nor an order. It stops with `ERROR_CANCELLED` if
/// `cancel` is true before a block of the folder. A file is not a folder:
/// `ERROR_DIRECTORY`.
pub(crate) fn entries(folder: &str, cancel: &AtomicBool) -> Result<Entries, Error> {
    let handle = open(folder)?;
    let mut entries = Entries::default();
    // Of u64, so that it is aligned to 8 bytes, as the records are.
    let mut block = vec![0_u64; BLOCK / 8];
    let mut class = FileFullDirectoryRestartInfo;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(cancelled());
        }
        // SAFETY: the handle is open, and the block is valid to write for
        // its BLOCK bytes.
        let read = unsafe {
            GetFileInformationByHandleEx(
                handle.as_raw_handle(),
                class,
                block.as_mut_ptr().cast(),
                BLOCK as u32,
            )
        };
        if read == FALSE {
            // SAFETY: GetLastError has no preconditions.
            let code = unsafe { GetLastError() };
            ended(code, class == FileFullDirectoryRestartInfo)?;
            return Ok(entries);
        }
        entries.take(&block)?;
        class = FileFullDirectoryInfo;
    }
}

/// The entries of This PC ([`THIS_PC`]): the roots of the drives, as `C:\`,
/// in the order of their letters, also the drives of the network that the
/// user connected; and then the roots of the distributions of WSL, as
/// `\\wsl.localhost\Ubuntu\` (ADR 0042), from the registry, in the order of
/// the menu of the profiles, if WSL is there
/// ([`profiles::installed_distributions`]). It reads nothing from them,
/// which a drive of the network that does not answer, or a distribution
/// that is not running, could make wait.
fn this_pc() -> Result<Listing, Error> {
    // SAFETY: GetLogicalDrives has no preconditions.
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return Err(Error::last("GetLogicalDrives"));
    }
    Ok(this_pc_roots(mask, &profiles::installed_distributions()))
}

/// The roots of the drives whose letters are the bits of `mask`, from A,
/// the lowest one, to Z, and then the ones of the `distributions` of WSL,
/// as folders.
fn this_pc_roots(mask: u32, distributions: &[String]) -> Listing {
    let folder = Kind {
        folder: true,
        ..Kind::default()
    };
    let mut listing = Listing::new();
    for (letter, bit) in (b'A'..=b'Z').zip(0..) {
        if mask & (1 << bit) != 0 {
            listing.push(&format!("{}:\\", char::from(letter)), folder);
        }
    }
    for name in distributions {
        listing.push(&wsl::root(name), folder);
    }
    listing
}

/// Opens `folder`, a path of the explorer, to list its entries. Meanwhile,
/// the others can still open it, also to rename or delete it: a folder of
/// the network can take long to list.
fn open(folder: &str) -> Result<OwnedHandle, Error> {
    let path = wide(&verbatim(folder));
    // SAFETY: the path ends with a null. With FILE_FLAG_BACKUP_SEMANTICS,
    // CreateFileW opens folders.
    let handle = unsafe {
        CreateFileW(
            path.as_ptr(),
            FILE_LIST_DIRECTORY,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(Error::last("CreateFileW"));
    }
    // SAFETY: CreateFileW has just opened the handle, and nothing else owns
    // it.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// `folder`, a path of the explorer, with `\\?\` before it, so that Windows
/// takes it as it is, also if it is longer than 260 characters, as
/// `std::fs` does with long paths: `C:\a` becomes `\\?\C:\a`, and
/// `\\server\share\a`, `\\?\UNC\server\share\a`. One that already has
/// `\\?\` or `\\.\` stays as it is, and so does one that is not absolute,
/// as `C:` or `\a`, which the explorer never gives: Windows takes those
/// from the current folders.
fn verbatim(folder: &str) -> Cow<'_, str> {
    if folder.starts_with(r"\\?\") || folder.starts_with(r"\\.\") {
        return Cow::Borrowed(folder);
    }
    if let Some(share) = folder.strip_prefix(r"\\") {
        return Cow::Owned(format!(r"\\?\UNC\{share}"));
    }
    let bytes = folder.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return Cow::Owned(format!(r"\\?\{folder}"));
    }
    Cow::Borrowed(folder)
}

/// Whether `code`, what `GetFileInformationByHandleEx` failed with, is the
/// end of the entries of the folder, or an error; `first` if it was the
/// first call on the folder.
fn ended(code: u32, first: bool) -> Result<(), Error> {
    match code {
        ERROR_NO_MORE_FILES => Ok(()),
        // A root has no `.` nor `..`: on an empty one, as a new USB stick,
        // the first call finds nothing, and says so with this
        // (rust-lang/rust#120040). CreateFileW has already opened the
        // folder.
        ERROR_FILE_NOT_FOUND if first => Ok(()),
        // What a file gives, which has no entries.
        ERROR_INVALID_PARAMETER if first => Err(os_error(ERROR_DIRECTORY)),
        _ => Err(os_error(code)),
    }
}

fn os_error(code: u32) -> Error {
    // The codes of Windows go up to 0xFFFF.
    Error::new(
        "GetFileInformationByHandleEx",
        io::Error::from_raw_os_error(i32::try_from(code).unwrap_or(i32::MAX)),
    )
}

fn cancelled() -> Error {
    os_error(ERROR_CANCELLED)
}

/// The entries of a folder as Windows gives them: their names in UTF-16, one
/// after the other, and the attributes and the tag of each one.
#[derive(Default)]
pub(crate) struct Entries {
    pub(crate) units: Vec<u16>,
    pub(crate) records: Vec<Record>,
}

pub(crate) struct Record {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) attributes: u32,
    pub(crate) tag: u32,
}

impl Entries {
    /// Takes the records of a block that `GetFileInformationByHandleEx`
    /// filled in, without `.` and `..`.
    fn take(&mut self, block: &[u64]) -> Result<(), Error> {
        let size = size_of_val(block);
        let start = block.as_ptr().cast::<u8>();
        let mut offset = 0;
        loop {
            if offset + HEADER > size {
                return Err(broken());
            }
            // SAFETY: the record starts at `offset`, and its header is in
            // the block: each field is read without a reference, wherever
            // it is.
            let field =
                |at: usize| unsafe { ptr::read_unaligned(start.add(offset + at).cast::<u32>()) };
            let next = field(offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset)) as usize;
            let attributes = field(offset_of!(FILE_FULL_DIR_INFO, FileAttributes));
            let length = field(offset_of!(FILE_FULL_DIR_INFO, FileNameLength)) as usize;
            let tag = field(offset_of!(FILE_FULL_DIR_INFO, EaSize));
            let name_at = offset + HEADER;
            if name_at + length > size || !length.is_multiple_of(2) || !name_at.is_multiple_of(2) {
                return Err(broken());
            }
            // SAFETY: the name is in the block, as the check above says, and
            // aligned to 2 bytes, as its UTF-16 needs.
            let name =
                unsafe { slice::from_raw_parts(start.add(name_at).cast::<u16>(), length / 2) };
            if name != [u16::from(b'.')] && name != [u16::from(b'.'); 2] {
                let begin = self.units.len();
                self.units.extend_from_slice(name);
                self.records.push(Record {
                    start: begin,
                    end: self.units.len(),
                    attributes,
                    tag,
                });
            }
            if next == 0 {
                return Ok(());
            }
            offset += next;
        }
    }

    /// The listing of the entries, in the order of the Explorer; in a folder
    /// of a distribution of WSL, if `linux`, with the names that start with a
    /// dot hidden ([`hidden`]).
    fn sorted(self, linux: bool) -> Listing {
        let mut listing = Listing::with_capacity(self.records.len(), self.units.len() * 3 / 2);
        let mut name = String::new();
        for record in &self.records {
            name.clear();
            let mut lossy = false;
            let units = &self.units[record.start..record.end];
            for decoded in char::decode_utf16(units.iter().copied()) {
                name.push(decoded.unwrap_or_else(|_| {
                    lossy = true;
                    char::REPLACEMENT_CHARACTER
                }));
            }
            listing.push(&name, kind(record, units, lossy, linux));
        }
        let keys = SortKeys::of(&self);
        listing.sort_by(|a, b| keys.get(a).cmp(keys.get(b)));
        listing
    }
}

/// What a record says that its entry is, whose name is `name`, in UTF-16;
/// `linux` if it is in a folder of a distribution of WSL ([`hidden`]).
pub(crate) fn kind(record: &Record, name: &[u16], lossy: bool, linux: bool) -> Kind {
    let reparse_point = record.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    Kind {
        folder: record.attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
        link: reparse_point && record.tag & NAME_SURROGATE != 0,
        hidden: hidden(record, name, linux),
        lossy,
    }
}

/// Whether the entry of a record, whose name is `name`, in UTF-16, is
/// hidden: its attribute says so; or, in a folder of a distribution of WSL,
/// if `linux`, its name starts with a dot, as `ls` hides it, since WSL gives
/// its files without the attribute (ADR 0042).
pub(crate) fn hidden(record: &Record, name: &[u16], linux: bool) -> bool {
    record.attributes & FILE_ATTRIBUTE_HIDDEN != 0
        || (linux && name.first() == Some(&u16::from(b'.')))
}

fn broken() -> Error {
    Error::new(
        "GetFileInformationByHandleEx",
        io::Error::from(io::ErrorKind::InvalidData),
    )
}

/// The sort key of each name, which `LCMapStringEx` makes in the language of
/// the user, one after the other.
struct SortKeys {
    bytes: Vec<u8>,
    ends: Vec<usize>,
}

impl SortKeys {
    fn of(entries: &Entries) -> Self {
        let mut keys = Self {
            // A key takes about two bytes for each character, and more with
            // accents and numbers.
            bytes: Vec::with_capacity(entries.units.len() * 3),
            ends: Vec::with_capacity(entries.records.len()),
        };
        for record in &entries.records {
            keys.push(&entries.units[record.start..record.end]);
        }
        keys
    }

    /// Adds the key of `name`: an empty one, which goes first, if Windows
    /// cannot make it.
    fn push(&mut self, name: &[u16]) {
        let start = self.bytes.len();
        let mut room = name.len() * 4 + 16;
        loop {
            self.bytes.resize(start + room, 0);
            match sort_key(name, &mut self.bytes[start..]) {
                Ok(length) => {
                    self.bytes.truncate(start + length);
                    break;
                }
                Err(Some(needed)) if needed > room => room = needed,
                Err(_) => {
                    self.bytes.truncate(start);
                    break;
                }
            }
        }
        self.ends.push(self.bytes.len());
    }

    /// The key of the entry at `index`, in the order of the records.
    fn get(&self, index: usize) -> &[u8] {
        let start = index
            .checked_sub(1)
            .and_then(|before| self.ends.get(before))
            .copied()
            .unwrap_or(0);
        let end = self.ends.get(index).copied().unwrap_or(start);
        &self.bytes[start..end]
    }
}

/// Writes in `key` the sort key of `name` and returns its length, or, if
/// it does not fit, the length that it needs, if Windows says it.
fn sort_key(name: &[u16], key: &mut [u8]) -> Result<usize, Option<usize>> {
    let length = i32::try_from(name.len()).map_err(|_| None)?;
    let room = i32::try_from(key.len()).unwrap_or(i32::MAX);
    // SAFETY: the name has `length` code units, and `key` has room for
    // `room` bytes: with LCMAP_SORTKEY, the destination takes bytes. A
    // null locale is the one of the user (LOCALE_NAME_USER_DEFAULT).
    let written = unsafe {
        LCMapStringEx(
            ptr::null(),
            LCMAP_SORTKEY | SORT_DIGITSASNUMBERS,
            name.as_ptr(),
            length,
            key.as_mut_ptr().cast(),
            room,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    if let Ok(written @ 1..) = usize::try_from(written) {
        return Ok(written);
    }
    // SAFETY: GetLastError has no preconditions.
    if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
        return Err(None);
    }
    // SAFETY: as above; with no room, it only says how much it needs.
    let needed = unsafe {
        LCMapStringEx(
            ptr::null(),
            LCMAP_SORTKEY | SORT_DIGITSASNUMBERS,
            name.as_ptr(),
            length,
            ptr::null_mut(),
            0,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    Err(usize::try_from(needed).ok().filter(|&needed| needed > 0))
}

/// A folder that is read on a thread of its own ([`spawn`]). Dropping it
/// cancels the reading.
#[derive(Debug)]
pub struct Reading {
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// Reads the folder of `request` on a thread of its own, which gives its
/// listing, or why it could not read it, to `done`, with the ticket of the
/// request, and ends. `done` runs on that thread: it should only hand the
/// answer over, as to the window, with a `Waker`.
pub fn spawn(
    request: Request,
    done: impl FnOnce(Ticket, Result<Listing, Error>) + Send + 'static,
) -> Result<Reading, Error> {
    spawn_with(request, read, done)
}

/// [`spawn`], with the function that reads.
fn spawn_with(
    request: Request,
    read: impl FnOnce(&str, &AtomicBool) -> Result<Listing, Error> + Send + 'static,
    done: impl FnOnce(Ticket, Result<Listing, Error>) + Send + 'static,
) -> Result<Reading, Error> {
    let cancel = Arc::new(AtomicBool::new(false));
    let thread = {
        let cancel = Arc::clone(&cancel);
        thread::Builder::new()
            .name("folder reader".to_owned())
            .spawn(move || done(request.ticket, read(&request.folder, &cancel)))
            .map_err(|error| Error::new("CreateThread", error))?
    };
    Ok(Reading {
        cancel,
        thread: Some(thread),
    })
}

impl Reading {
    /// Asks the thread to stop: it does, with `ERROR_CANCELLED`, before the
    /// next block of the folder, or before it sorts the entries.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Whether its thread has ended.
    fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Cancels the reading, and waits `timeout` at most for its thread to
    /// end, as meiga does with its threads before it exits (ADR 0036): one
    /// that the end of the process stops could leave the memory of the
    /// process taken. Returns whether the thread ended: one that waits for
    /// a folder of the network that does not answer can take longer.
    pub fn finish(mut self, timeout: Duration) -> bool {
        self.cancel();
        let Some(thread) = self.thread.take() else {
            return true;
        };
        // Never INFINITE, which is u32::MAX.
        let milliseconds =
            u32::try_from(timeout.as_millis()).map_or(u32::MAX - 1, |ms| ms.min(u32::MAX - 1));
        // SAFETY: the JoinHandle keeps the handle of the thread open, also
        // after the thread ends.
        let ended =
            unsafe { WaitForSingleObject(thread.as_raw_handle(), milliseconds) } == WAIT_OBJECT_0;
        if ended {
            // The thread has ended: it does not wait.
            let _ = thread.join();
        }
        ended
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// The readings of an explorer: the one of its last request, and the ones
/// before it, cancelled, until their threads end. At the end of the
/// program, [`Readings::finish`] waits for all of them, as meiga does with
/// its threads (ADR 0036): an older reading can still wait for a folder of
/// the network, or sort a big one, and a thread that the end of the process
/// stops could leave the memory of the process taken.
#[derive(Debug, Default)]
pub struct Readings {
    last: Option<Reading>,
    /// The ones before, cancelled, whose threads had not ended.
    older: Vec<Reading>,
}

impl Readings {
    /// Keeps `reading`, the one of the last request, and cancels the one
    /// before it. Forgets the older ones whose threads have ended.
    pub fn push(&mut self, reading: Reading) {
        self.older.retain(|older| !older.ended());
        if let Some(before) = self.last.replace(reading) {
            before.cancel();
            self.older.push(before);
        }
    }

    /// Cancels all the readings, and waits `timeout` at most for all their
    /// threads to end. Returns whether they all ended.
    pub fn finish(self, timeout: Duration) -> bool {
        let deadline = Instant::now().checked_add(timeout);
        let all: Vec<Reading> = self.older.into_iter().chain(self.last).collect();
        for reading in &all {
            reading.cancel();
        }
        let mut ended = true;
        for reading in all {
            let left = deadline.map_or(timeout, |deadline| {
                deadline.saturating_duration_since(Instant::now())
            });
            ended &= reading.finish(left);
        }
        ended
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::mpsc;

    use meiga_core::explorer::Explorer;
    use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;
    use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_ARCHIVE, SetFileAttributesW};

    use super::*;

    const FILE: Kind = Kind {
        folder: false,
        link: false,
        hidden: false,
        lossy: false,
    };

    /// A folder of the tests, in the temporary folder, which goes away with
    /// what is in it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("meiga-folders-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &str {
            self.0.to_str().unwrap()
        }

        fn file(&self, name: &str) {
            fs::write(self.0.join(name), b"").unwrap();
        }

        fn folder(&self, name: &str) {
            fs::create_dir(self.0.join(name)).unwrap();
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn read_now(folder: &str) -> Result<Listing, Error> {
        read(folder, &AtomicBool::new(false))
    }

    fn os_code(error: &Error) -> Option<i32> {
        error.os_error().and_then(io::Error::raw_os_error)
    }

    fn names(listing: &Listing) -> Vec<&str> {
        listing.iter().map(|entry| entry.name).collect()
    }

    fn hide(path: &Path) {
        let path = wide(path.to_str().unwrap());
        // SAFETY: the path ends with a null.
        let hidden = unsafe { SetFileAttributesW(path.as_ptr(), FILE_ATTRIBUTE_HIDDEN) };
        assert_ne!(hidden, FALSE);
    }

    /// Writes in `bytes`, at `offset`, a record of `FileFullDirectoryInfo`,
    /// as Windows fills a block in: the offset of the next one, the
    /// attributes, the length of the name in bytes, which can say more or
    /// less than `name`, and the name.
    fn record(
        bytes: &mut [u8],
        offset: usize,
        next: u32,
        attributes: u32,
        length: u32,
        name: &str,
    ) {
        for (at, value) in [
            (offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset), next),
            (offset_of!(FILE_FULL_DIR_INFO, FileAttributes), attributes),
            (offset_of!(FILE_FULL_DIR_INFO, FileNameLength), length),
        ] {
            bytes[offset + at..offset + at + 4].copy_from_slice(&value.to_ne_bytes());
        }
        for (index, unit) in name.encode_utf16().enumerate() {
            let at = offset + HEADER + 2 * index;
            bytes[at..at + 2].copy_from_slice(&unit.to_ne_bytes());
        }
    }

    /// The entries that `bytes` give, as a block that Windows filled in.
    fn take(bytes: &[u8]) -> Result<Entries, Error> {
        let block: Vec<u64> = bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|&eight| u64::from_ne_bytes(eight))
            .collect();
        let mut entries = Entries::default();
        entries.take(&block).map(|()| entries)
    }

    #[test]
    fn it_reads_each_entry_with_what_it_is() {
        let folder = Folder::new("kinds");
        folder.file("notes.txt");
        // Not hidden in a folder of Windows without the attribute, as in one
        // of WSL (ADR 0042).
        folder.file(".config");
        folder.folder("src");
        folder.folder("cache");
        hide(&folder.0.join("cache"));
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .attributes(FILE_ATTRIBUTE_HIDDEN)
            .open(folder.0.join(".secret"))
            .unwrap();
        // A junction, which any user can make.
        let made = Command::new("cmd.exe")
            .args(["/d", "/c", "mklink", "/J", "link", "src"])
            .current_dir(&folder.0)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        let listing = read_now(folder.path()).unwrap();
        let entries: Vec<(&str, Kind)> = listing
            .iter()
            .map(|entry| (entry.name, entry.kind))
            .collect();
        let folder_kind = Kind {
            folder: true,
            ..FILE
        };
        assert_eq!(
            entries,
            [
                (
                    "cache",
                    Kind {
                        hidden: true,
                        ..folder_kind
                    }
                ),
                (
                    "link",
                    Kind {
                        link: true,
                        ..folder_kind
                    }
                ),
                ("src", folder_kind),
                (".config", FILE),
                (
                    ".secret",
                    Kind {
                        hidden: true,
                        ..FILE
                    }
                ),
                ("notes.txt", FILE),
            ]
        );
    }

    #[test]
    fn only_a_reparse_point_that_names_another_entry_is_a_link() {
        let kind_of = |attributes, tag| {
            kind(
                &Record {
                    start: 0,
                    end: 0,
                    attributes,
                    tag,
                },
                &[],
                false,
                false,
            )
        };
        // A junction to a folder, and a symbolic link.
        assert_eq!(
            kind_of(
                FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY,
                0xA000_0003
            ),
            Kind {
                folder: true,
                link: true,
                ..FILE
            }
        );
        assert!(kind_of(FILE_ATTRIBUTE_REPARSE_POINT, 0xA000_000C).link);
        // A file of OneDrive is a reparse point too, which names nothing.
        assert_eq!(kind_of(FILE_ATTRIBUTE_REPARSE_POINT, 0x9000_701A), FILE);
        // Without the attribute, the place of the tag holds the size of the
        // extended attributes.
        assert_eq!(kind_of(FILE_ATTRIBUTE_ARCHIVE, 0xA000_000C), FILE);
    }

    #[test]
    fn the_order_is_the_one_of_the_explorer_of_windows() {
        // In the order of CompareStringEx with SORT_DIGITSASNUMBERS, with
        // letters that are the same in the languages of Western Europe: the
        // numbers by their values, and with more zeros before them first;
        // accents and case only when nothing else counts; and `-` and `'`
        // only then too.
        let expected = [
            ".gitignore",
            "_a.txt",
            "a b.txt",
            "abeto.txt",
            "Árbore.txt",
            "arbusto.txt",
            "cancion.mp3",
            "canción.mp3",
            "cancionero.mp3",
            "can't.txt",
            "file01.txt",
            "file1.txt",
            "file'1.txt",
            "file-1.txt",
            "file2.txt",
            "file10.txt",
            "IMG_0001.jpg",
            "IMG_1.jpg",
            "IMG_2.jpg",
            "IMG_0010.jpg",
            "IMG_10.jpg",
            "README.md",
            "readme.txt",
            "v1.9",
            "v1.10",
            "Zeta.txt",
        ];
        let folder = Folder::new("order");
        // Made in another order, as a folder of FAT gives them: the odd ones
        // backwards, and then the even ones.
        for name in expected
            .iter()
            .skip(1)
            .step_by(2)
            .rev()
            .chain(expected.iter().step_by(2))
        {
            folder.file(name);
        }
        folder.folder("zz");
        folder.folder("Aa");
        let listing = read_now(folder.path()).unwrap();
        let mut all = vec!["Aa", "zz"];
        all.extend(expected);
        assert_eq!(names(&listing), all);
    }

    #[test]
    fn a_key_that_needs_more_room_than_it_gets_first_is_whole() {
        // A ligature sorts as its letters: the key of ﬃ, as the one of
        // `ffi`, takes about six bytes, more than the four for each
        // character that a key gets first.
        let name: Vec<u16> = "\u{FB03}".repeat(100).encode_utf16().collect();
        let mut whole = vec![0; 4096];
        let length = sort_key(&name, &mut whole).unwrap();
        assert!(length > name.len() * 4 + 16, "{length}");
        // When it does not fit, Windows says how much it needs.
        assert_eq!(sort_key(&name, &mut [0; 16]), Err(Some(length)));
        let mut keys = SortKeys {
            bytes: Vec::new(),
            ends: Vec::new(),
        };
        keys.push(&name);
        assert_eq!(keys.get(0), &whole[..length]);
    }

    #[test]
    fn a_name_that_is_not_valid_utf16_is_shown_with_a_replacement() {
        let folder = Folder::new("lossy");
        let name = OsString::from_wide(&[u16::from(b'a'), 0xD800, u16::from(b'b')]);
        fs::write(folder.0.join(&name), b"").unwrap();
        folder.file("c");
        let listing = read_now(folder.path()).unwrap();
        let entries: Vec<(&str, Kind)> = listing
            .iter()
            .map(|entry| (entry.name, entry.kind))
            .collect();
        assert_eq!(
            entries,
            [
                (
                    "a\u{FFFD}b",
                    Kind {
                        lossy: true,
                        ..FILE
                    }
                ),
                ("c", FILE)
            ]
        );
    }

    #[test]
    fn an_empty_folder_and_a_root_have_no_dots() {
        let folder = Folder::new("empty");
        assert!(read_now(folder.path()).unwrap().is_empty());
        // A root has no `.` nor `..`, and the others have them first.
        let root = read_now(r"C:\").unwrap();
        assert!(!root.is_empty());
        assert!(
            root.iter()
                .all(|entry| entry.name != "." && entry.name != "..")
        );
    }

    #[test]
    fn this_pc_has_the_roots_of_the_drives_and_of_the_distributions_of_wsl() {
        let distributions = ["Ubuntu".to_owned(), "Debian".to_owned()];
        let roots = this_pc_roots(0b101 | 1 << 25 | 1 << 26 | 1 << 31, &distributions);
        // Only A to Z: the other bits are not drives. The distributions
        // after them, in their order.
        assert_eq!(
            names(&roots),
            [
                r"A:\",
                r"C:\",
                r"Z:\",
                r"\\wsl.localhost\Ubuntu\",
                r"\\wsl.localhost\Debian\"
            ]
        );
        assert!(roots.iter().all(|entry| entry.kind.folder
            && !entry.kind.link
            && !entry.kind.hidden
            && !entry.kind.lossy));
        assert!(this_pc_roots(0, &[]).is_empty());
        let drive = std::env::var("SystemDrive").expect("the drive of Windows");
        let this_pc = read_now(THIS_PC).unwrap();
        assert!(names(&this_pc).contains(&format!(r"{}\", drive.to_ascii_uppercase()).as_str()));
        // The distributions of this computer, as the profiles find them,
        // with wsl.exe.
        let found: Vec<String> = profiles::installed_distributions()
            .iter()
            .map(|name| wsl::root(name))
            .collect();
        assert!(names(&this_pc).ends_with(&found.iter().map(String::as_str).collect::<Vec<_>>()));
    }

    #[test]
    fn in_a_folder_of_wsl_the_names_that_start_with_a_dot_are_hidden() {
        // As WSL gives them: without the attribute. Records of 88 bytes, to
        // fit the names after their headers.
        let mut block = vec![0; 4 * 88];
        record(&mut block, 0, 88, 0, 14, ".bashrc");
        record(&mut block, 88, 88, FILE_ATTRIBUTE_DIRECTORY, 12, ".cache");
        record(&mut block, 176, 88, FILE_ATTRIBUTE_DIRECTORY, 6, "src");
        record(&mut block, 264, 0, FILE_ATTRIBUTE_HIDDEN, 2, "h");
        let hidden_names = |linux| {
            let listing = take(&block).unwrap().sorted(linux);
            let mut hidden: Vec<String> = listing
                .iter()
                .filter(|entry| entry.kind.hidden)
                .map(|entry| entry.name.to_owned())
                .collect();
            hidden.sort();
            hidden
        };
        assert_eq!(hidden_names(true), [".bashrc", ".cache", "h"]);
        assert_eq!(hidden_names(false), ["h"]);
    }

    #[test]
    fn an_empty_root_is_an_empty_folder() {
        // A root has no `.` nor `..`: the first call on an empty one, as a
        // new USB stick, finds nothing, and Windows says that it found no
        // file, not that the entries ended.
        assert!(ended(ERROR_FILE_NOT_FOUND, true).is_ok());
        assert!(ended(ERROR_NO_MORE_FILES, true).is_ok());
        assert!(ended(ERROR_NO_MORE_FILES, false).is_ok());
        let error = |code, first| os_code(&ended(code, first).unwrap_err());
        assert_eq!(error(ERROR_FILE_NOT_FOUND, false), Some(2));
        assert_eq!(
            error(ERROR_INVALID_PARAMETER, true),
            Some(ERROR_DIRECTORY as i32)
        );
        assert_eq!(error(ERROR_INVALID_PARAMETER, false), Some(87));
        assert_eq!(error(ERROR_ACCESS_DENIED, true), Some(5));
    }

    #[test]
    fn the_records_of_a_block_are_checked_before_they_are_read() {
        // `.`, `..` and `ab`, in 72 bytes each, the last one up to the end
        // of the block.
        let mut good = vec![0; 3 * 72];
        record(&mut good, 0, 72, FILE_ATTRIBUTE_DIRECTORY, 2, ".");
        record(&mut good, 72, 72, FILE_ATTRIBUTE_DIRECTORY, 4, "..");
        record(&mut good, 144, 0, FILE_ATTRIBUTE_HIDDEN, 4, "ab");
        let entries = take(&good).unwrap();
        assert_eq!(entries.units, "ab".encode_utf16().collect::<Vec<_>>());
        assert_eq!(entries.records.len(), 1);
        assert_eq!(entries.records[0].attributes, FILE_ATTRIBUTE_HIDDEN);
        let broken = |bytes: &[u8]| {
            let error = take(bytes).err().expect("a broken block");
            assert_eq!(
                error.os_error().map(io::Error::kind),
                Some(io::ErrorKind::InvalidData),
                "{error}"
            );
        };
        let mut bytes = good.clone();
        // A name that goes past the end of the block.
        record(&mut bytes, 144, 0, 0, 6, "ab");
        broken(&bytes);
        // A length that UTF-16 cannot have.
        record(&mut bytes, 144, 0, 0, 3, "ab");
        broken(&bytes);
        // A next record whose fields would go past the end.
        record(&mut bytes, 144, 8, 0, 4, "ab");
        broken(&bytes);
        // A name that is not aligned to 2 bytes, after a record whose next
        // one starts at an odd offset.
        let mut bytes = vec![0; 152];
        record(&mut bytes, 0, 73, 0, 2, "a");
        record(&mut bytes, 73, 0, 0, 4, "ab");
        broken(&bytes);
    }

    #[test]
    fn a_long_path_is_read() {
        let folder = Folder::new("long");
        let mut long = folder.0.clone();
        while long.as_os_str().len() < 300 {
            long.push("a-folder-with-a-long-name");
        }
        // std::fs adds \\?\ to long paths itself.
        fs::create_dir_all(&long).unwrap();
        fs::write(long.join("deep.txt"), b"").unwrap();
        let listing = read_now(long.to_str().unwrap()).unwrap();
        assert_eq!(names(&listing), ["deep.txt"]);
    }

    #[test]
    fn a_folder_that_cannot_be_read_says_why() {
        let folder = Folder::new("errors");
        folder.file("file.txt");
        let missing = read_now(&format!(r"{}\missing", folder.path())).unwrap_err();
        assert_eq!(os_code(&missing), Some(2), "{missing}");
        let missing = read_now(&format!(r"{}\missing\below", folder.path())).unwrap_err();
        assert_eq!(os_code(&missing), Some(3), "{missing}");
        let file = read_now(&format!(r"{}\file.txt", folder.path())).unwrap_err();
        assert_eq!(os_code(&file), Some(ERROR_DIRECTORY as i32), "{file}");
        // A folder that nobody can list.
        folder.folder("denied");
        let denied_path = folder.0.join("denied");
        let icacls = |args: &[&str]| {
            let status = Command::new("icacls.exe")
                .arg(&denied_path)
                .args(args)
                .output()
                .unwrap();
            assert!(status.status.success(), "{status:?}");
        };
        icacls(&["/deny", "*S-1-1-0:(RD)"]);
        let denied = read_now(denied_path.to_str().unwrap());
        icacls(&["/remove:d", "*S-1-1-0"]);
        let denied = denied.unwrap_err();
        assert_eq!(os_code(&denied), Some(5), "{denied}");
    }

    #[test]
    fn a_folder_that_is_being_read_can_be_renamed_and_deleted() {
        let folder = Folder::new("shared");
        folder.folder("inside");
        let inside = folder.0.join("inside");
        // Open, as while a folder of the network takes long to list.
        let handle = open(inside.to_str().unwrap()).unwrap();
        let renamed = folder.0.join("renamed");
        fs::rename(&inside, &renamed).unwrap();
        fs::remove_dir(&renamed).unwrap();
        drop(handle);
    }

    #[test]
    fn a_cancelled_reading_stops() {
        let folder = Folder::new("cancelled");
        folder.file("a");
        let cancelled = read(folder.path(), &AtomicBool::new(true)).unwrap_err();
        assert_eq!(
            os_code(&cancelled),
            Some(ERROR_CANCELLED as i32),
            "{cancelled}"
        );
    }

    #[test]
    fn paths_get_their_verbatim_prefix() {
        for (path, expected) in [
            (r"C:\Users", r"\\?\C:\Users"),
            (r"c:\", r"\\?\c:\"),
            (r"\\server\share\a", r"\\?\UNC\server\share\a"),
            (
                r"\\wsl.localhost\Ubuntu\home",
                r"\\?\UNC\wsl.localhost\Ubuntu\home",
            ),
            (r"\\?\C:\a", r"\\?\C:\a"),
            (r"\\.\pipe\x", r"\\.\pipe\x"),
            ("C:", "C:"),
            (r"\a", r"\a"),
            (r"relative\a", r"relative\a"),
            ("", ""),
        ] {
            assert_eq!(verbatim(path), expected, "{path}");
        }
    }

    #[test]
    fn the_thread_gives_the_listing_with_the_ticket_of_its_request() {
        let folder = Folder::new("thread");
        folder.file("b");
        folder.file("a");
        let mut explorer = Explorer::new(false);
        let request = explorer.open(folder.path());
        let (sender, receiver) = mpsc::channel();
        let reading = spawn(request.clone(), move |ticket, answer| {
            let name = thread::current().name().map(str::to_owned);
            sender.send((ticket, answer, name)).unwrap();
        })
        .unwrap();
        let (ticket, answer, name) = receiver.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(ticket, request.ticket);
        assert_eq!(name.as_deref(), Some("folder reader"));
        assert!(reading.finish(Duration::from_secs(10)));
        assert!(explorer.listed(ticket, answer.map_err(|error| error.to_string())));
        let shown: Vec<&str> = explorer.entries().map(|entry| entry.name).collect();
        assert_eq!(shown, ["a", "b"]);
    }

    /// A reading that waits until it is cancelled, for 10 s at most, and
    /// says whether it was.
    fn waiting(_: &str, cancel: &AtomicBool) -> Result<Listing, Error> {
        let start = Instant::now();
        while !cancel.load(Ordering::Relaxed) {
            if start.elapsed() > Duration::from_secs(10) {
                return Ok(Listing::new());
            }
            thread::sleep(Duration::from_millis(1));
        }
        Err(cancelled())
    }

    fn request(folder: &str) -> Request {
        Explorer::new(false).open(folder)
    }

    #[test]
    fn cancelling_finishing_or_dropping_a_reading_stops_it() {
        for how in ["cancel", "finish", "drop"] {
            let (sender, receiver) = mpsc::channel();
            let reading = spawn_with(request(r"C:\"), waiting, move |_, answer| {
                sender
                    .send(answer.map_err(|error| os_code(&error)))
                    .unwrap();
            })
            .unwrap();
            match how {
                "cancel" => reading.cancel(),
                "finish" => assert!(reading.finish(Duration::from_secs(10))),
                _ => drop(reading),
            }
            let answer = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(answer, Err(Some(ERROR_CANCELLED as i32)), "{how}");
        }
    }

    #[test]
    fn finishing_waits_for_the_thread_a_while_at_most() {
        let (sender, receiver) = mpsc::channel::<()>();
        // A thread that does not stop when it is cancelled, as one that waits
        // for a folder of the network that does not answer.
        let reading = spawn_with(
            request(r"C:\"),
            move |_, _| {
                let _ = receiver.recv_timeout(Duration::from_secs(10));
                Ok(Listing::new())
            },
            |_, _| {},
        )
        .unwrap();
        let start = Instant::now();
        assert!(!reading.finish(Duration::from_millis(100)));
        let waited = start.elapsed();
        assert!(
            waited >= Duration::from_millis(50) && waited < Duration::from_secs(5),
            "{waited:?}"
        );
        sender.send(()).unwrap();
    }

    #[test]
    fn a_newer_reading_cancels_the_one_before_it() {
        let mut explorer = Explorer::new(false);
        let requests = [explorer.open(r"C:\a"), explorer.open(r"C:\b")];
        let (sender, receiver) = mpsc::channel();
        let mut readings = Readings::default();
        for request in requests.clone() {
            let sender = sender.clone();
            let reading = spawn_with(request, waiting, move |ticket, answer| {
                sender
                    .send((ticket, answer.map_err(|error| os_code(&error))))
                    .unwrap();
            })
            .unwrap();
            readings.push(reading);
        }
        let cancelled = Err(Some(ERROR_CANCELLED as i32));
        let first = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(first, (requests[0].ticket, cancelled.clone()));
        // The last one reads until the end, which cancels it, and waits for
        // it.
        assert!(receiver.recv_timeout(Duration::from_millis(50)).is_err());
        assert!(readings.finish(Duration::from_secs(10)));
        assert_eq!(receiver.try_recv(), Ok((requests[1].ticket, cancelled)));
    }

    #[test]
    fn the_end_waits_for_the_older_readings_too() {
        let (stop, stopped) = mpsc::channel::<()>();
        let mut readings = Readings::default();
        // An older reading that does not stop when it is cancelled, as one
        // that waits for a folder of the network that does not answer.
        let slow = spawn_with(
            request(r"C:\slow"),
            move |_, _| {
                let _ = stopped.recv_timeout(Duration::from_secs(10));
                Ok(Listing::new())
            },
            |_, _| {},
        )
        .unwrap();
        readings.push(slow);
        // Kept while its thread runs, also when newer readings come.
        for _ in 0..2 {
            readings.push(spawn_with(request(r"C:\"), waiting, |_, _| {}).unwrap());
        }
        let start = Instant::now();
        assert!(!readings.finish(Duration::from_millis(100)));
        let waited = start.elapsed();
        assert!(
            waited >= Duration::from_millis(50) && waited < Duration::from_secs(5),
            "{waited:?}"
        );
        stop.send(()).unwrap();
    }

    #[test]
    fn the_readings_forget_the_ones_that_ended() {
        let mut readings = Readings::default();
        let done = spawn_with(request(r"C:\"), |_, _| Ok(Listing::new()), |_, _| {}).unwrap();
        readings.push(done);
        let start = Instant::now();
        while !readings.last.as_ref().is_some_and(Reading::ended) {
            assert!(start.elapsed() < Duration::from_secs(10));
            thread::sleep(Duration::from_millis(1));
        }
        for _ in 0..2 {
            readings.push(spawn_with(request(r"C:\"), waiting, |_, _| {}).unwrap());
        }
        // The first one ended: only the second one is kept until it ends.
        assert_eq!(readings.older.len(), 1);
        assert!(readings.finish(Duration::from_secs(10)));
    }
}
