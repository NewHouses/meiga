//! What reading a folder costs (ADR 0037): the ways of Windows, and the
//! listing of meiga, from the request to the sorted listing, which has to
//! take less than 50 ms with 5 000 entries, also through 9P (ADR 0043): over
//! that budget, or without its 5 000 entries, it fails, with the exit code
//! 1, also in CI, which has no WSL (subphase 5.7).
//!
//! ```text
//! cargo bench -p meiga-win --bench listing -- [--rounds <n>] [<folder>...]
//! ```
//!
//! It makes a folder of 5 000 entries in the temporary folder, 500 folders
//! and 4 500 files, with names as the ones of a real folder, with numbers,
//! accents and upper and lower case, and removes it at the end; then it
//! reads it, the folder of the system (`System32`, of about 5 000 entries),
//! the same folder in `/var/tmp` of the default distribution of WSL, if there
//! is one, made through its share, which Windows reads through 9P (ADR 0042),
//! and the folders given, in each of these ways:
//!
//! - `std::fs::read_dir`, with the name and the attributes of each entry;
//! - `FindFirstFileExW` with `FindExInfoBasic`, as `read_dir`, and also
//!   with `FIND_FIRST_EX_LARGE_FETCH`;
//! - `GetFileInformationByHandleEx` with `FileFullDirectoryInfo`, in blocks
//!   of 4, 16, 32 and 64 KiB;
//! - `folders::read`, the reading of meiga, which also makes the sort keys
//!   and puts the entries in order;
//! - and `folders::spawn`, the same on a thread of its own, up to its
//!   answer and the end of its thread: the time of the gate of subphase
//!   5.1.
//!
//! The ways of Windows only take the names, in UTF-16, and the attributes.
//! Each round reads each folder once in each way, starting with a different
//! one in each round, so that a busy moment of the machine falls on all of
//! them. After a round that is not counted, it shows the median of the
//! rounds, 21 unless `--rounds` says otherwise, and the lowest and the
//! highest time.

use std::fs;
use std::hint::black_box;
use std::mem::offset_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::ptr;
use std::slice;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use meiga_core::explorer::Explorer;
use meiga_core::wsl;
use meiga_win::{folders, profiles};
use windows_sys::Win32::Foundation::{CloseHandle, FALSE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FULL_DIR_INFO, FILE_LIST_DIRECTORY,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FIND_FIRST_EX_LARGE_FETCH,
    FileFullDirectoryInfo, FileFullDirectoryRestartInfo, FindClose, FindExInfoBasic,
    FindExSearchNameMatch, FindFirstFileExW, FindNextFileW, GetFileInformationByHandleEx,
    OPEN_EXISTING, WIN32_FIND_DATAW,
};

const USAGE: &str = "Usage: listing [--rounds <n>] [<folder>...]";

/// The entries of the folder that the benchmark makes: one in ten, a
/// folder.
const ENTRIES: usize = 5_000;

/// The names of the files of that folder, with the number of each one.
const FILES: [&str; 10] = [
    "IMG_{n:04}.jpg",
    "informe {n}.docx",
    "canción {n}.mp3",
    "Árbore_{n}.txt",
    "README{n}.md",
    "data-{n}.json",
    "Foto {n} (copia).png",
    "z{n}.log",
    "época {n}.ods",
    "nota{n}.TXT",
];

/// What the gate of subphase 5.1 allows for 5 000 entries, and, since
/// subphase 5.7, the same through 9P (ADR 0043).
const BUDGET: Duration = Duration::from_millis(50);

/// A way of reading a folder, which gives how many entries it has.
struct Way {
    name: &'static str,
    read: fn(&Path) -> usize,
}

/// The ways, the gate the last one.
const WAYS: &[Way] = &[
    Way {
        name: "std::fs::read_dir",
        read: read_dir,
    },
    Way {
        name: "FindFirstFileExW",
        read: |folder| find(folder, false),
    },
    Way {
        name: "FindFirstFileExW, large fetch",
        read: |folder| find(folder, true),
    },
    Way {
        name: "GetFileInformationByHandleEx, 4 KiB",
        read: |folder| by_handle(folder, 4 * 1024),
    },
    Way {
        name: "GetFileInformationByHandleEx, 16 KiB",
        read: |folder| by_handle(folder, 16 * 1024),
    },
    Way {
        name: "GetFileInformationByHandleEx, 32 KiB",
        read: |folder| by_handle(folder, 32 * 1024),
    },
    Way {
        name: "GetFileInformationByHandleEx, 64 KiB",
        read: |folder| by_handle(folder, 64 * 1024),
    },
    Way {
        name: "meiga: folders::read",
        read: meiga_read,
    },
    Way {
        name: "meiga: folders::spawn (the gate)",
        read: meiga_spawn,
    },
];

/// The names, in UTF-16 one after the other, and the attributes of each
/// entry, which the ways of Windows keep.
#[derive(Default)]
struct Names {
    units: Vec<u16>,
    entries: Vec<(usize, u32)>,
}

impl Names {
    fn push(&mut self, name: &[u16], attributes: u32) {
        if name != [u16::from(b'.')] && name != [u16::from(b'.'); 2] {
            self.units.extend_from_slice(name);
            self.entries.push((self.units.len(), attributes));
        }
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn read_dir(folder: &Path) -> usize {
    let entries: Vec<(String, u32)> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| {
                    let attributes = entry.metadata().map_or(0, |data| data.file_attributes());
                    (entry.file_name().to_string_lossy().into_owned(), attributes)
                })
                .collect()
        })
        .unwrap_or_default();
    black_box(&entries);
    entries.len()
}

fn find(folder: &Path, large: bool) -> usize {
    let pattern = wide(&folder.join("*"));
    let mut data = WIN32_FIND_DATAW::default();
    // SAFETY: the pattern ends with a null, and `data` is valid to write.
    let handle = unsafe {
        FindFirstFileExW(
            pattern.as_ptr(),
            FindExInfoBasic,
            (&raw mut data).cast(),
            FindExSearchNameMatch,
            ptr::null(),
            if large { FIND_FIRST_EX_LARGE_FETCH } else { 0 },
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return 0;
    }
    let mut names = Names::default();
    loop {
        let length = data
            .cFileName
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(data.cFileName.len());
        names.push(&data.cFileName[..length], data.dwFileAttributes);
        // SAFETY: the handle is open, and `data` is valid to write.
        if unsafe { FindNextFileW(handle, &mut data) } == FALSE {
            break;
        }
    }
    // SAFETY: the handle is open, and nothing uses it after this.
    unsafe { FindClose(handle) };
    black_box(&names);
    names.entries.len()
}

fn by_handle(folder: &Path, block: usize) -> usize {
    let path = wide(folder);
    // SAFETY: the path ends with a null.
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
        return 0;
    }
    // Of u64, aligned to 8 bytes, as the records.
    let mut buffer = vec![0_u64; block / 8];
    let mut names = Names::default();
    let mut class = FileFullDirectoryRestartInfo;
    loop {
        // SAFETY: the handle is open, and the buffer is valid to write for
        // `block` bytes.
        let read = unsafe {
            GetFileInformationByHandleEx(handle, class, buffer.as_mut_ptr().cast(), block as u32)
        };
        if read == FALSE {
            break;
        }
        class = FileFullDirectoryInfo;
        let start = buffer.as_ptr().cast::<u8>();
        let mut offset = 0;
        loop {
            // SAFETY: Windows wrote whole records in the buffer, one after
            // the other, each header at `offset`: each field is read without
            // a reference.
            let field =
                |at: usize| unsafe { ptr::read_unaligned(start.add(offset + at).cast::<u32>()) };
            let next = field(offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset)) as usize;
            let attributes = field(offset_of!(FILE_FULL_DIR_INFO, FileAttributes));
            let length = field(offset_of!(FILE_FULL_DIR_INFO, FileNameLength)) as usize;
            // SAFETY: the name follows the header of its record, aligned to
            // 2 bytes.
            let name = unsafe {
                slice::from_raw_parts(
                    start
                        .add(offset + offset_of!(FILE_FULL_DIR_INFO, FileName))
                        .cast::<u16>(),
                    length / 2,
                )
            };
            names.push(name, attributes);
            if next == 0 {
                break;
            }
            offset += next;
        }
    }
    // SAFETY: the handle is open, and nothing uses it after this.
    unsafe { CloseHandle(handle) };
    black_box(&names);
    names.entries.len()
}

fn meiga_read(folder: &Path) -> usize {
    let folder = folder.to_str().unwrap_or_default();
    folders::read(folder, &AtomicBool::new(false)).map_or(0, |listing| black_box(listing).len())
}

fn meiga_spawn(folder: &Path) -> usize {
    let request = Explorer::new(true).open(folder.to_str().unwrap_or_default());
    let (sender, receiver) = mpsc::channel();
    let Ok(reading) = folders::spawn(request, move |_, answer| {
        let _ = sender.send(answer.map_or(0, |listing| listing.len()));
    }) else {
        return 0;
    };
    let entries = receiver.recv().unwrap_or(0);
    reading.finish(Duration::from_secs(10));
    entries
}

/// Makes the folder of the benchmark.
fn make(folder: &Path) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    for n in 0..ENTRIES {
        if n % 10 == 0 {
            let name = match (n / 10) % 4 {
                0 => format!("Cartafol {n}"),
                1 => format!("src-{n}"),
                2 => format!("Ánxeles {n}"),
                _ => format!("build_{n:05}"),
            };
            fs::create_dir(folder.join(name))?;
        } else {
            // The files, counted apart from the folders, take each name in
            // turn.
            let file = n - n / 10 - 1;
            let name = FILES[file % FILES.len()]
                .replace("{n:04}", &format!("{n:04}"))
                .replace("{n}", &n.to_string());
            fs::write(folder.join(name), b"")?;
        }
    }
    Ok(())
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1e3
}

/// The times of each way, in the order of [`WAYS`], and the entries that
/// each one found.
fn measure(folder: &Path, rounds: usize) -> Vec<(Vec<Duration>, usize)> {
    let mut times = vec![(Vec::with_capacity(rounds), 0); WAYS.len()];
    // A round that is not counted, to have the folder in the cache.
    for way in WAYS {
        black_box((way.read)(folder));
    }
    for round in 0..rounds {
        for step in 0..WAYS.len() {
            let index = (step + round) % WAYS.len();
            let start = Instant::now();
            let entries = (WAYS[index].read)(folder);
            times[index].0.push(start.elapsed());
            times[index].1 = entries;
        }
    }
    times
}

fn main() -> ExitCode {
    let mut rounds = 21;
    let mut given = Vec::new();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--rounds" => {
                let Some(n) = arguments
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                else {
                    eprintln!("--rounds needs a number greater than 0\n{USAGE}");
                    return ExitCode::from(2);
                };
                rounds = n;
            }
            // What cargo bench gives to every benchmark.
            "--bench" => {}
            _ if argument.starts_with("--") => {
                eprintln!("Unknown option: {argument}\n{USAGE}");
                return ExitCode::from(2);
            }
            folder => given.push(PathBuf::from(folder)),
        }
    }
    let made = std::env::temp_dir().join(format!("meiga-listing-{}", std::process::id()));
    let _ = fs::remove_dir_all(&made);
    if let Err(error) = make(&made) {
        eprintln!("Could not make {}: {error}", made.display());
        let _ = fs::remove_dir_all(&made);
        return ExitCode::from(1);
    }
    let mut folders = vec![made.clone()];
    folders.extend(std::env::var_os("SystemRoot").map(|root| Path::new(&root).join("System32")));
    let through_9p = wsl_folder();
    folders.extend(through_9p.clone());
    folders.extend(given);
    let mut gate = None;
    let mut wsl_time = None;
    for folder in &folders {
        let times = measure(folder, rounds);
        let entries = times.last().map_or(0, |(_, entries)| *entries);
        println!("{} ({entries} entries)", folder.display());
        println!("  {:<38} {:>10}  Lowest–highest", "Way", "Median ms");
        for (index, (way, (mut times, found))) in WAYS.iter().zip(times).enumerate() {
            times.sort();
            let median = times[times.len() / 2];
            println!(
                "  {:<38} {:>10.3}  {:.3}–{:.3}",
                way.name,
                milliseconds(median),
                milliseconds(times[0]),
                milliseconds(times[times.len() - 1]),
            );
            if index == WAYS.len() - 1 {
                if *folder == made {
                    gate = Some((median, found));
                } else if through_9p.as_ref() == Some(folder) {
                    wsl_time = Some((median, found));
                }
            }
        }
    }
    let _ = fs::remove_dir_all(&made);
    if let Some(folder) = &through_9p {
        let _ = fs::remove_dir_all(folder);
    }
    // A reading that fails is quick, and finds no entries: the count fails
    // too.
    let mut failed = false;
    if let Some((gate, found)) = gate {
        println!(
            "The gate of subphase 5.1: {found} entries in {:.3} ms on a thread, against a budget of {} ms.",
            milliseconds(gate),
            BUDGET.as_millis()
        );
        if found != ENTRIES {
            eprintln!("The folder of the gate has {found} entries instead of {ENTRIES}.");
            failed = true;
        } else if gate > BUDGET {
            eprintln!("The gate of subphase 5.1 is over its budget.");
            failed = true;
        }
    }
    if let Some((time, found)) = wsl_time {
        println!(
            "Through 9P, in WSL: {found} entries in {:.3} ms on a thread, against a budget of {} ms (subphase 5.7).",
            milliseconds(time),
            BUDGET.as_millis()
        );
        if found != ENTRIES {
            eprintln!("The folder through 9P has {found} entries instead of {ENTRIES}.");
            failed = true;
        } else if time > BUDGET {
            eprintln!("The reading through 9P is over its budget.");
            failed = true;
        }
    }
    if failed {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// The folder of the benchmark in `/var/tmp` of the default distribution of
/// WSL, made through its share, which the explorer reads through 9P (ADR
/// 0042): none without a distribution, or if it cannot be made, which it
/// says. Not in `/tmp`, which systemd empties when it starts: the first
/// session of the distribution starts it, also after the share started the
/// distribution.
fn wsl_folder() -> Option<PathBuf> {
    let Some(name) = profiles::installed_distributions().into_iter().next() else {
        println!("No distribution of WSL: the reading through 9P is left out.");
        return None;
    };
    let folder = PathBuf::from(format!(
        r"{}var\tmp\meiga-listing-{}",
        wsl::root(&name),
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&folder);
    if let Err(error) = make(&folder) {
        println!(
            "Could not make {}: {error}. The reading through 9P is left out.",
            folder.display()
        );
        let _ = fs::remove_dir_all(&folder);
        return None;
    }
    Some(folder)
}
