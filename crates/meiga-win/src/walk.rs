//! The search below a folder of the explorer (subphase 5.4, ADR 0040): it
//! walks the folders below the folder once, on a thread of its own, and
//! filters what it walked for each filter that comes, without walking
//! again, giving back the entries whose names match, by parts.
//!
//! The thread lowers its own priorities with `THREAD_MODE_BACKGROUND_BEGIN`:
//! the one of the processor, and the ones of the disk and of the memory, as
//! Microsoft advises for work in the background that reads the disk. It
//! walks breadth first, so that the entries nearer the folder come first,
//! and reads each folder as [`crate::folders`] does, 32 KiB at a time, but
//! without sorting it. It skips the folders that it is told to ignore, by
//! their names, without upper or lower case, as Windows compares them, and
//! the hidden entries, unless the search counts them: in a folder of a
//! distribution of WSL, also the ones whose names start with a dot, as the
//! explorer hides them (ADR 0042). It does not go into a
//! link, a symbolic link or a junction, which could make it walk a folder
//! twice or forever, nor into a folder whose entries are not all on the
//! disk, as the ones of OneDrive that are only in the cloud, which listing
//! would bring from the network, nor into one whose name is not valid
//! UTF-16, whose path it cannot write: it finds those, but it does not walk
//! them. It stops at its [`Limits`]: [`DEPTH`] folders down, [`ENTRIES`]
//! entries, or [`TIME`].
//!
//! It keeps the names of what it walked, and the path of each folder that it
//! walked once: each filter filters them again, a chunk at a time, so that
//! the next one waits little. Of each filter, it gives the entries that are
//! among the best [`KEPT`] ones as they come: the first ones at once, and
//! then every [`EVERY`], with how many entries it walked and how many of
//! them match. When it walked and filtered all, it says so, and waits,
//! without working, for another filter, until the search is dropped, which
//! ends its thread. Paused, while the filter of the explorer has no letters,
//! it walks and keeps what it walks for the next filter, but filters
//! nothing, nor gives anything.

use std::cmp::Reverse;
use std::collections::VecDeque;
use std::mem;
use std::os::windows::io::AsRawHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use meiga_core::explorer::{Batch, Found, KEPT, Kind, Progress, Search, Ticket, path};
use meiga_core::search::{Matcher, Query};
use meiga_core::wsl;
use windows_sys::Win32::Foundation::{TRUE, WAIT_OBJECT_0};
use windows_sys::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_RECALL_ON_OPEN,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN, WaitForSingleObject,
};

use crate::Error;
use crate::folders::{self, Entries};

/// How many folders down it walks: the entries of the folders of the folder
/// are one down.
pub const DEPTH: u16 = 10;
/// How many entries below the folder it walks.
pub const ENTRIES: usize = 100_000;
/// How long it walks and filters, from the start of its thread: it looks at
/// the clock after each folder.
pub const TIME: Duration = Duration::from_secs(5);
/// How often it gives what it found of a filter, after the first entries.
pub const EVERY: Duration = Duration::from_millis(50);

/// How many entries it filters before it looks for another filter.
const CHUNK: usize = 4096;

/// The attributes of a folder whose entries are not all on the disk:
/// listing it would bring them, as OneDrive does with the ones that are
/// only in the cloud.
const ELSEWHERE: u32 =
    FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;

/// Where a walk stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// How many folders down.
    pub depth: u16,
    /// How many entries.
    pub entries: usize,
    /// How long.
    pub time: Duration,
}

/// The limits of the search of the explorer.
pub const LIMITS: Limits = Limits {
    depth: DEPTH,
    entries: ENTRIES,
    time: TIME,
};

/// A search below a folder, walked on a thread of its own
/// ([`Searcher::spawn`]). Dropping it ends the search.
#[derive(Debug)]
pub struct Searcher {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    folder: String,
    reading: Ticket,
    show_hidden: bool,
}

/// What the thread of a search does with what it walks.
#[derive(Debug)]
enum Next {
    /// Filters it with a filter, whose ticket the parts of the answer bring.
    Filter(Ticket, String),
    /// Only keeps it, for the next filter.
    Pause,
}

/// What the search and its thread share.
#[derive(Debug, Default)]
struct Shared {
    /// What the thread does from now on, until it takes it.
    filter: Mutex<Option<Next>>,
    /// Wakes the thread when it waits for another filter.
    wake: Condvar,
    cancel: AtomicBool,
}

/// The lock of `mutex`, also if a thread panicked with it: the filter is
/// always whole.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Searcher {
    /// Walks the folders below the folder of `search`, on a thread of its
    /// own, skipping the ones named in `ignore`, and filters what it walks
    /// with the filter of `search`. `found` gets the parts of the answer,
    /// with the ticket of the search, on that thread: it should only hand
    /// them over, as to the window, with a `Waker`.
    pub fn spawn(
        search: &Search,
        ignore: &[String],
        found: impl FnMut(Batch) + Send + 'static,
    ) -> Result<Self, Error> {
        Self::spawn_with(search, ignore, LIMITS, found)
    }

    /// [`Searcher::spawn`], with other limits.
    fn spawn_with(
        search: &Search,
        ignore: &[String],
        limits: Limits,
        found: impl FnMut(Batch) + Send + 'static,
    ) -> Result<Self, Error> {
        let shared = Arc::new(Shared {
            filter: Mutex::new(Some(Next::Filter(search.ticket, search.filter.clone()))),
            ..Shared::default()
        });
        let walk = Walk {
            folder: search.folder.clone(),
            show_hidden: search.show_hidden,
            linux: wsl::is_wsl(&search.folder),
            ignore: ignore
                .iter()
                .map(|name| name.encode_utf16().collect())
                .collect(),
            limits,
        };
        let thread = {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("folder search".to_owned())
                .spawn(move || run(&walk, &shared, found))
                .map_err(|error| Error::new("CreateThread", error))?
        };
        Ok(Self {
            shared,
            thread: Some(thread),
            folder: search.folder.clone(),
            reading: search.reading,
            show_hidden: search.show_hidden,
        })
    }

    /// Whether it walks what `search` asks to walk: the same folder, read
    /// the same time, with the hidden entries or without them.
    pub fn walks(&self, search: &Search) -> bool {
        self.folder == search.folder
            && self.reading == search.reading
            && self.show_hidden == search.show_hidden
    }

    /// Filters what it walked, and what it walks from now on, with the
    /// filter of `search`, whose ticket the parts of the answer bring.
    pub fn filter(&self, search: &Search) {
        self.tell(Next::Filter(search.ticket, search.filter.clone()));
    }

    /// Stops filtering: it walks and keeps what it walks for the next
    /// filter, but gives nothing until it comes.
    pub fn pause(&self) {
        self.tell(Next::Pause);
    }

    fn tell(&self, next: Next) {
        *lock(&self.shared.filter) = Some(next);
        self.shared.wake.notify_one();
    }

    /// Asks the thread to stop: it does before the next block of a folder,
    /// or the next chunk that it filters, and at once if it waits.
    pub fn cancel(&self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
        // With the lock, so that the thread cannot miss it between looking
        // at the flag and waiting.
        let _filter = lock(&self.shared.filter);
        self.shared.wake.notify_one();
    }

    /// Whether its thread has ended.
    fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Cancels the search, and waits `timeout` at most for its thread to
    /// end, as meiga does with its threads before it exits (ADR 0036).
    /// Returns whether the thread ended: one that waits for a folder of the
    /// network that does not answer can take longer.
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

impl Drop for Searcher {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// The searches of an explorer: the one of the folder that it shows, and
/// the ones before it, cancelled, until their threads end. At the end of
/// the program, [`Searches::finish`] waits for all of them, as meiga does
/// with its threads (ADR 0036).
#[derive(Debug, Default)]
pub struct Searches {
    last: Option<Searcher>,
    /// The ones before, cancelled, whose threads had not ended.
    older: Vec<Searcher>,
}

impl Searches {
    /// Searches what `search` asks for: the last search filters again with
    /// its filter, if it walks what `search` asks to walk, and its thread
    /// has not ended; or else a new one walks it, which cancels the one
    /// before. `found` gets the parts of the answer of a new search. Forgets
    /// the older searches whose threads have ended.
    pub fn search(
        &mut self,
        search: &Search,
        ignore: &[String],
        found: impl FnMut(Batch) + Send + 'static,
    ) -> Result<(), Error> {
        self.older.retain(|older| !older.ended());
        if let Some(last) = &self.last
            && last.walks(search)
            && !last.ended()
        {
            last.filter(search);
            return Ok(());
        }
        self.stop();
        self.last = Some(Searcher::spawn(search, ignore, found)?);
        Ok(())
    }

    /// The last search, if there is one, stops filtering: it keeps what it
    /// walked, and walks, for the next filter of its walk
    /// ([`Searcher::pause`]).
    pub fn pause(&self) {
        if let Some(last) = &self.last {
            last.pause();
        }
    }

    /// Cancels the last search, if there is one.
    pub fn stop(&mut self) {
        if let Some(last) = self.last.take() {
            last.cancel();
            self.older.push(last);
        }
    }

    /// Cancels all the searches, and waits `timeout` at most for all their
    /// threads to end. Returns whether they all ended.
    pub fn finish(self, timeout: Duration) -> bool {
        let deadline = Instant::now().checked_add(timeout);
        let all: Vec<Searcher> = self.older.into_iter().chain(self.last).collect();
        for searcher in &all {
            searcher.cancel();
        }
        let mut ended = true;
        for searcher in all {
            let left = deadline.map_or(timeout, |deadline| {
                deadline.saturating_duration_since(Instant::now())
            });
            ended &= searcher.finish(left);
        }
        ended
    }
}

/// What a search walks.
struct Walk {
    /// The folder, a path of the explorer.
    folder: String,
    show_hidden: bool,
    /// The folder is one of a distribution of WSL, where the names that
    /// start with a dot are hidden ([`folders::hidden`]).
    linux: bool,
    /// The names of the folders that it skips, in UTF-16.
    ignore: Vec<Vec<u16>>,
    limits: Limits,
}

impl Walk {
    /// Whether it skips a folder named `name`, in UTF-16.
    fn ignores(&self, name: &[u16]) -> bool {
        self.ignore.iter().any(|ignored| same_name(ignored, name))
    }
}

/// Whether two names, in UTF-16, are the same without upper or lower case,
/// as Windows compares the names of the files: letter by letter, with its
/// table of upper case.
fn same_name(a: &[u16], b: &[u16]) -> bool {
    let (Ok(a_length), Ok(b_length)) = (i32::try_from(a.len()), i32::try_from(b.len())) else {
        return false;
    };
    // SAFETY: both slices are valid to read for their lengths.
    a.len() == b.len()
        && unsafe { CompareStringOrdinal(a.as_ptr(), a_length, b.as_ptr(), b_length, TRUE) }
            == CSTR_EQUAL
}

/// What a walk keeps: the path of each folder that it walks, from the
/// folder, and the entries that it found below it.
#[derive(Default)]
struct Store {
    /// The paths of the folders, one after the other: the first one, the
    /// folder itself, is empty.
    paths: String,
    folders: Vec<(u32, u32)>,
    /// The names of the entries, one after the other.
    names: String,
    entries: Vec<Stored>,
}

/// An entry that a walk found: in which of its folders it is, where its
/// name is in the names, what it is, and how many folders down.
struct Stored {
    folder: u32,
    start: u32,
    end: u32,
    kind: Kind,
    depth: u16,
}

impl Store {
    /// Keeps the folder at `path` from the folder, to walk it. Returns its
    /// number, or none if the paths would go past 4 GiB.
    fn add_folder(&mut self, path: &str) -> Option<u32> {
        let start = u32::try_from(self.paths.len()).ok()?;
        let end = u32::try_from(self.paths.len() + path.len()).ok()?;
        let number = u32::try_from(self.folders.len()).ok()?;
        self.paths.push_str(path);
        self.folders.push((start, end));
        Some(number)
    }

    fn folder(&self, number: u32) -> &str {
        let (start, end) = self.folders[number as usize];
        &self.paths[start as usize..end as usize]
    }

    /// Keeps the entry `name`, of the folder `folder`, `depth` folders down.
    /// Returns whether it could: the names take 4 GiB at most.
    fn add_entry(&mut self, folder: u32, name: &str, kind: Kind, depth: u16) -> bool {
        let (Ok(start), Ok(end)) = (
            u32::try_from(self.names.len()),
            u32::try_from(self.names.len() + name.len()),
        ) else {
            return false;
        };
        self.names.push_str(name);
        self.entries.push(Stored {
            folder,
            start,
            end,
            kind,
            depth,
        });
        true
    }

    fn name(&self, entry: &Stored) -> &str {
        &self.names[entry.start as usize..entry.end as usize]
    }

    /// The path of `entry` from the folder, and where its name starts in it.
    fn path(&self, entry: &Stored) -> (String, usize) {
        let folder = self.folder(entry.folder);
        let name = self.name(entry);
        if folder.is_empty() {
            return (name.to_owned(), 0);
        }
        (format!(r"{folder}\{name}"), folder.len() + 1)
    }
}

/// A filter of the search, and what it found with it.
struct Filter {
    ticket: Ticket,
    query: Query,
    matcher: Matcher,
    /// The first entry of the store that it has not filtered yet.
    next: usize,
    /// The places of the best ones that it found, in order: from the best
    /// score down, then the less deep, and then the first that came, as
    /// the explorer keeps them. [`KEPT`] at most.
    best: Vec<(Reverse<i32>, u16, u32)>,
    /// The ones that it put among the best, and has not given yet.
    found: Vec<Found>,
    /// How many entries match.
    matched: usize,
    /// When it started, and when it gave the last part, if any.
    started: Instant,
    given: Option<Instant>,
    /// Whether it gave some entries already: the first ones go at once.
    gave_entries: bool,
    /// What the last part said: how many entries it walked and how many
    /// match, and where the search was.
    told: Option<(usize, usize, Progress)>,
}

impl Filter {
    fn new(ticket: Ticket, filter: &str) -> Self {
        Self {
            ticket,
            query: Query::new(filter),
            matcher: Matcher::new(),
            next: 0,
            best: Vec::new(),
            found: Vec::new(),
            matched: 0,
            started: Instant::now(),
            given: None,
            gave_entries: false,
            told: None,
        }
    }

    /// Whether it filtered all the entries of `store`.
    fn caught_up(&self, store: &Store) -> bool {
        self.next >= store.entries.len()
    }

    /// Filters the next `count` entries of `store`.
    fn filter(&mut self, store: &Store, count: usize) {
        let end = store.entries.len().min(self.next.saturating_add(count));
        for index in self.next..end {
            let entry = &store.entries[index];
            let Some(score) = self.matcher.score(&self.query, store.name(entry)) else {
                continue;
            };
            self.matched += 1;
            let order = u32::try_from(index).unwrap_or(u32::MAX);
            let key = (Reverse(score), entry.depth, order);
            let place = self.best.partition_point(|other| *other <= key);
            if place >= KEPT {
                continue;
            }
            self.best.insert(place, key);
            self.best.truncate(KEPT);
            let (path, name) = store.path(entry);
            self.found.push(Found {
                path,
                name,
                kind: entry.kind,
                depth: entry.depth,
                order,
                score,
            });
        }
        self.next = end;
    }

    /// Gives `found` what it found, with how many entries `store` has and
    /// where the search is, if it is time, at `now`: the first entries that
    /// it finds at once, also after parts that only told the counts, and
    /// then every [`EVERY`], also only to tell the counts; and always at the
    /// end, `last`, once.
    fn give(
        &mut self,
        store: &Store,
        progress: Progress,
        last: bool,
        now: Instant,
        found: &mut impl FnMut(Batch),
    ) {
        let counts = (store.entries.len(), self.matched, progress);
        if self.found.is_empty() && self.told == Some(counts) {
            return;
        }
        let first = !self.gave_entries && !self.found.is_empty();
        let due = now.duration_since(self.given.unwrap_or(self.started)) >= EVERY;
        if !last && !first && !due {
            return;
        }
        let entries = mem::take(&mut self.found);
        self.gave_entries |= !entries.is_empty();
        found(Batch {
            ticket: self.ticket,
            found: entries,
            searched: counts.0,
            matched: counts.1,
            progress,
        });
        self.given = Some(now);
        self.told = Some(counts);
    }
}

/// The thread of a search: walks what `walk` says, and filters it with each
/// filter of `shared`, until it is cancelled.
fn run(walk: &Walk, shared: &Shared, mut found: impl FnMut(Batch)) {
    // SAFETY: the pseudo handle of the current thread, which this thread
    // runs on.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
    let started = Instant::now();
    let mut store = Store::default();
    let mut queue = VecDeque::new();
    if let Some(folder) = store.add_folder("") {
        queue.push_back((folder, 0));
    }
    let mut walking = true;
    let mut limited = false;
    let mut filter: Option<Filter> = None;
    loop {
        if shared.cancel.load(Ordering::Relaxed) {
            return;
        }
        let next = lock(&shared.filter).take();
        match next {
            Some(Next::Filter(ticket, text)) => filter = Some(Filter::new(ticket, &text)),
            Some(Next::Pause) => filter = None,
            None => {}
        }
        let progress = if walking {
            Progress::Searching
        } else if limited {
            Progress::Limited
        } else {
            Progress::Done
        };
        if let Some(filter) = &mut filter
            && !filter.caught_up(&store)
        {
            filter.filter(&store, CHUNK);
            let searching = walking || !filter.caught_up(&store);
            let progress = if searching {
                Progress::Searching
            } else {
                progress
            };
            filter.give(&store, progress, !searching, Instant::now(), &mut found);
            continue;
        }
        if walking {
            match queue.pop_front() {
                Some((folder, depth)) => {
                    limited |= read(walk, &mut store, folder, depth, &mut queue, &shared.cancel);
                    if store.entries.len() >= walk.limits.entries
                        || started.elapsed() >= walk.limits.time
                    {
                        walking = false;
                        limited |= !queue.is_empty();
                    }
                }
                None => walking = false,
            }
            continue;
        }
        if let Some(filter) = &mut filter {
            filter.give(&store, progress, true, Instant::now(), &mut found);
        }
        // Nothing to do until another filter comes, or the search ends.
        let mut waiting = lock(&shared.filter);
        while waiting.is_none() && !shared.cancel.load(Ordering::Relaxed) {
            waiting = shared
                .wake
                .wait(waiting)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Reads the folder `folder` of `store`, whose entries are `depth` folders
/// down, and keeps the ones that it does not skip, if they are below the
/// folder, and of those, the folders to walk, in `queue`. Returns whether
/// a limit left out some of them.
fn read(
    walk: &Walk,
    store: &mut Store,
    folder: u32,
    depth: u16,
    queue: &mut VecDeque<(u32, u16)>,
    cancel: &AtomicBool,
) -> bool {
    let from = store.folder(folder).to_owned();
    let full = if from.is_empty() {
        walk.folder.clone()
    } else {
        path::join(&walk.folder, &from)
    };
    // One that cannot be read is left out, as a folder with nothing: the
    // panel says why when it goes there.
    let Ok(entries) = folders::entries(&full, cancel) else {
        return false;
    };
    keep(walk, store, folder, depth, &from, &entries, queue)
}

/// Keeps the entries of `entries`, of the folder `folder` of `store`, which
/// is at `from`, as [`read`] says.
fn keep(
    walk: &Walk,
    store: &mut Store,
    folder: u32,
    depth: u16,
    from: &str,
    entries: &Entries,
    queue: &mut VecDeque<(u32, u16)>,
) -> bool {
    let mut left_out = false;
    let mut name = String::new();
    for record in &entries.records {
        let units = &entries.units[record.start..record.end];
        if !walk.show_hidden && folders::hidden(record, units, walk.linux) {
            continue;
        }
        name.clear();
        let mut lossy = false;
        for decoded in char::decode_utf16(units.iter().copied()) {
            name.push(decoded.unwrap_or_else(|_| {
                lossy = true;
                char::REPLACEMENT_CHARACTER
            }));
        }
        let kind = folders::kind(record, units, lossy, walk.linux);
        if kind.folder && walk.ignores(units) {
            continue;
        }
        // The entries of the folder itself are the ones of the explorer.
        if depth > 0 {
            if store.entries.len() >= walk.limits.entries {
                return true;
            }
            if !store.add_entry(folder, &name, kind, depth) {
                return true;
            }
        }
        if !kind.folder || kind.link || kind.lossy || record.attributes & ELSEWHERE != 0 {
            continue;
        }
        if depth >= walk.limits.depth {
            left_out = true;
            continue;
        }
        let path = if from.is_empty() {
            name.clone()
        } else {
            format!(r"{from}\{name}")
        };
        match store.add_folder(&path) {
            Some(number) => queue.push_back((number, depth + 1)),
            None => left_out = true,
        }
    }
    left_out
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};

    use meiga_core::explorer::{Explorer, Listing};
    use windows_sys::Win32::Foundation::FALSE;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, SetFileAttributesW,
    };

    use super::*;
    use crate::wide;

    /// A folder of the tests, in the temporary folder, which goes away with
    /// what is in it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("meiga-walk-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &str {
            self.0.to_str().unwrap()
        }

        /// Makes the file at `path` from the folder, and the folders on its
        /// way.
        fn file(&self, path: &str) {
            let full = self.0.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, b"").unwrap();
        }

        fn hide(&self, path: &str) {
            let full = wide(self.0.join(path).to_str().unwrap());
            // SAFETY: the path ends with a null.
            let hidden = unsafe { SetFileAttributesW(full.as_ptr(), FILE_ATTRIBUTE_HIDDEN) };
            assert_ne!(hidden, FALSE);
        }

        /// Makes a junction at `path` to the folder `target`, both from the
        /// folder: any user can make one.
        fn junction(&self, path: &str, target: &str) {
            let made = Command::new("cmd.exe")
                .args(["/d", "/c", "mklink", "/J", path, target])
                .current_dir(&self.0)
                .output()
                .unwrap();
            assert!(made.status.success(), "{made:?}");
        }

        /// Denies everybody listing the folder at `path`, from the folder,
        /// or lets them again.
        fn lock(&self, path: &str, locked: bool) {
            let rule = if locked {
                ["/deny", "*S-1-1-0:(RD)"]
            } else {
                ["/remove:d", "*S-1-1-0"]
            };
            let done = Command::new("icacls.exe")
                .arg(path)
                .args(rule)
                .current_dir(&self.0)
                .output()
                .unwrap();
            assert!(done.status.success(), "{done:?}");
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// An explorer that shows `folder`, read from the disk, with `filter`.
    fn explorer(folder: &Folder, filter: &str, show_hidden: bool) -> Explorer {
        let mut explorer = Explorer::new(show_hidden);
        let request = explorer.open(folder.path());
        let listing = folders::read(&request.folder, &AtomicBool::new(false)).unwrap();
        assert!(explorer.listed(request.ticket, Ok(listing)));
        explorer.set_filter(filter);
        explorer
    }

    /// Searches what `explorer` asks for, skipping `ignore`, with `limits`.
    fn spawn(explorer: &Explorer, ignore: &[&str], limits: Limits) -> (Searcher, Receiver<Batch>) {
        let (sender, receiver) = mpsc::channel();
        let ignore: Vec<String> = ignore.iter().map(|&name| name.to_owned()).collect();
        let search = explorer.search().expect("a search");
        let searcher = Searcher::spawn_with(search, &ignore, limits, move |batch| {
            let _ = sender.send(batch);
        })
        .unwrap();
        (searcher, receiver)
    }

    /// Gives `explorer` the parts of the answer that come to `receiver`,
    /// until the last one. Returns them.
    fn take(explorer: &mut Explorer, receiver: &Receiver<Batch>) -> Vec<Batch> {
        let mut parts = Vec::new();
        loop {
            let batch = receiver
                .recv_timeout(Duration::from_secs(20))
                .expect("a part of the answer");
            let last = batch.progress != Progress::Searching;
            explorer.found(batch.clone());
            parts.push(batch);
            if last {
                return parts;
            }
        }
    }

    /// The entries that `explorer` shows, with the folders of the ones found
    /// below, as `src\mod.rs`.
    fn shown(explorer: &Explorer) -> Vec<String> {
        explorer
            .entries()
            .map(|entry| {
                if entry.folder.is_empty() {
                    entry.name.to_owned()
                } else {
                    format!(r"{}\{}", entry.folder, entry.name)
                }
            })
            .collect()
    }

    /// The entries that `explorer` shows found below, in order.
    fn below(explorer: &Explorer) -> Vec<String> {
        explorer
            .entries()
            .filter(|entry| !entry.folder.is_empty())
            .map(|entry| format!(r"{}\{}", entry.folder, entry.name))
            .collect()
    }

    /// Waits for the thread whose parts come to `receiver` to end: the
    /// sender of its `found` goes with it.
    fn wait_end(receiver: &Receiver<Batch>) {
        loop {
            match receiver.recv_timeout(Duration::from_secs(10)) {
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => panic!("the thread did not end"),
            }
        }
    }

    #[test]
    fn it_finds_the_entries_below_the_folder_by_their_names() {
        let folder = Folder::new("names");
        folder.file("main.rs");
        folder.file(r"a\main.rs");
        folder.file(r"a\b\main.c");
        folder.file(r"c\readme.md");
        let mut explorer = explorer(&folder, "main", false);
        let (_searcher, receiver) = spawn(&explorer, &[], LIMITS);
        let parts = take(&mut explorer, &receiver);
        assert_eq!(parts.last().unwrap().progress, Progress::Done);
        // The one of the folder first, and of the ones below, with the same
        // score, the less deep first.
        assert_eq!(shown(&explorer), ["main.rs", r"a\main.rs", r"a\b\main.c"]);
        // Of the three of the folder and the four below.
        assert_eq!(explorer.filtered(), Some((3, 7)));
        assert_eq!(explorer.progress(), Some(Progress::Done));
        let found: Vec<(u16, Kind)> = parts
            .iter()
            .flat_map(|part| &part.found)
            .map(|found| (found.depth, found.kind))
            .collect();
        assert_eq!(found, [(1, Kind::default()), (2, Kind::default())]);
    }

    #[test]
    fn it_skips_the_folders_to_ignore_without_upper_or_lower_case() {
        let folder = Folder::new("ignore");
        folder.file(r"Target\x.rs");
        folder.file(r"sub\node_modules\y.rs");
        folder.file(r"sub\ÑAME\z.rs");
        folder.file(r"sub\keep.rs");
        let mut explorer = explorer(&folder, "rs", false);
        let (searcher, receiver) = spawn(&explorer, &["target", "Node_Modules", "ñame"], LIMITS);
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\keep.rs"]);
        // Nor does it find them.
        explorer.set_filter("node");
        searcher.filter(explorer.search().unwrap());
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), Vec::<String>::new());
        assert_eq!(explorer.filtered(), Some((0, 3)));
    }

    #[test]
    fn hidden_entries_count_only_if_the_search_counts_them() {
        let folder = Folder::new("hidden");
        folder.file(r"sub\.cache\a.txt");
        folder.hide(r"sub\.cache");
        folder.file(r"sub\.secret.txt");
        folder.hide(r"sub\.secret.txt");
        // Not hidden in a folder of Windows without the attribute, as in one
        // of WSL (ADR 0042).
        folder.file(r"sub\.profile.txt");
        folder.file(r"sub\b.txt");
        let mut explorer = explorer(&folder, "txt", false);
        let (_searcher, receiver) = spawn(&explorer, &[], LIMITS);
        take(&mut explorer, &receiver);
        let mut found = below(&explorer);
        found.sort();
        assert_eq!(found, [r"sub\.profile.txt", r"sub\b.txt"]);
        let mut explorer = self::explorer(&folder, "txt", true);
        let (_searcher, receiver) = spawn(&explorer, &[], LIMITS);
        take(&mut explorer, &receiver);
        let mut found = below(&explorer);
        found.sort();
        assert_eq!(
            found,
            [
                r"sub\.cache\a.txt",
                r"sub\.profile.txt",
                r"sub\.secret.txt",
                r"sub\b.txt"
            ]
        );
    }

    #[test]
    fn in_a_folder_of_wsl_the_names_that_start_with_a_dot_are_hidden_too() {
        // As WSL gives them: without the attribute.
        let mut entries = Entries::default();
        for (name, attributes) in [
            (".bashrc", 0),
            (".cache", FILE_ATTRIBUTE_DIRECTORY),
            ("src", FILE_ATTRIBUTE_DIRECTORY),
            ("a.txt", 0),
        ] {
            let start = entries.units.len();
            entries.units.extend(name.encode_utf16());
            entries.records.push(folders::Record {
                start,
                end: entries.units.len(),
                attributes,
                tag: 0,
            });
        }
        for (linux, show_hidden, kept, walked) in [
            (true, false, &["src", "a.txt"][..], &[r"sub\src"][..]),
            (
                true,
                true,
                &[".bashrc", ".cache", "src", "a.txt"],
                &[r"sub\.cache", r"sub\src"],
            ),
            (
                false,
                false,
                &[".bashrc", ".cache", "src", "a.txt"],
                &[r"sub\.cache", r"sub\src"],
            ),
        ] {
            let walk = Walk {
                folder: r"\\wsl.localhost\Ubuntu\home".to_owned(),
                show_hidden,
                linux,
                ignore: Vec::new(),
                limits: LIMITS,
            };
            let mut store = Store::default();
            store.add_folder("");
            let sub = store.add_folder("sub").unwrap();
            let mut queue = VecDeque::new();
            assert!(!keep(
                &walk, &mut store, sub, 1, "sub", &entries, &mut queue
            ));
            let names: Vec<&str> = store
                .entries
                .iter()
                .map(|entry| store.name(entry))
                .collect();
            assert_eq!(names, kept, "{linux} {show_hidden}");
            let folders: Vec<&str> = queue
                .iter()
                .map(|&(number, _)| store.folder(number))
                .collect();
            assert_eq!(folders, walked, "{linux} {show_hidden}");
        }
    }

    #[test]
    fn it_finds_the_links_but_does_not_walk_them() {
        let folder = Folder::new("links");
        folder.file(r"sub\inside.txt");
        folder.junction("link", "sub");
        folder.junction(r"sub\deep", "sub");
        let mut explorer = explorer(&folder, "inside", false);
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\inside.txt"]);
        explorer.set_filter("deep");
        searcher.filter(explorer.search().unwrap());
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\deep"]);
        let kind = explorer.get(0).unwrap().kind;
        assert!(kind.folder && kind.link);
        assert_eq!(explorer.progress(), Some(Progress::Done));
    }

    #[test]
    fn it_finds_the_folders_in_the_cloud_or_without_a_path_but_does_not_walk_them() {
        let folder = Folder::new("elsewhere");
        // As a folder of OneDrive whose entries are only in the cloud.
        folder.file(r"sub\cloud\x.txt");
        let cloud = wide(folder.0.join(r"sub\cloud").to_str().unwrap());
        // SAFETY: the path ends with a null.
        let offline = unsafe { SetFileAttributesW(cloud.as_ptr(), FILE_ATTRIBUTE_OFFLINE) };
        assert_ne!(offline, FALSE);
        // And one whose name is not valid UTF-16, which has no path.
        let lossy = folder
            .0
            .join("sub")
            .join(OsString::from_wide(&[u16::from(b'x'), 0xD800]));
        fs::create_dir_all(&lossy).unwrap();
        fs::write(lossy.join("x.txt"), b"").unwrap();
        let mut explorer = explorer(&folder, "x", false);
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), ["sub\\x\u{FFFD}"]);
        explorer.set_filter("cloud");
        searcher.filter(explorer.search().unwrap());
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\cloud"]);
    }

    #[test]
    fn it_leaves_out_a_folder_that_it_cannot_read() {
        let folder = Folder::new("locked");
        folder.file(r"locked\alpha.txt");
        folder.file(r"open\alpha.txt");
        folder.lock("locked", true);
        let mut explorer = explorer(&folder, "alpha", false);
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        take(&mut explorer, &receiver);
        folder.lock("locked", false);
        // As a folder with nothing, and the walk goes on: the panel says why
        // when it goes there.
        assert_eq!(below(&explorer), [r"open\alpha.txt"]);
        assert_eq!(explorer.progress(), Some(Progress::Done));
        assert!(searcher.finish(Duration::from_secs(5)));
    }

    #[test]
    fn it_stops_at_its_limits() {
        let folder = Folder::new("limits");
        folder.file(r"d1\d2\d3\f.txt");
        for number in 0..5 {
            folder.file(&format!(r"sub\file{number}.txt"));
        }
        // Two folders down: d3 is found, but not walked.
        let mut explorer = explorer(&folder, "d3", false);
        let depth = Limits { depth: 2, ..LIMITS };
        let (_searcher, receiver) = spawn(&explorer, &[], depth);
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"d1\d2\d3"]);
        assert_eq!(explorer.progress(), Some(Progress::Limited));
        // Three entries below.
        let mut explorer = self::explorer(&folder, "file", false);
        let entries = Limits {
            entries: 3,
            ..LIMITS
        };
        let (_searcher, receiver) = spawn(&explorer, &[], entries);
        let parts = take(&mut explorer, &receiver);
        assert_eq!(parts.last().unwrap().searched, 3);
        assert_eq!(explorer.progress(), Some(Progress::Limited));
        // No time: only the folder itself.
        let mut explorer = self::explorer(&folder, "file", false);
        let time = Limits {
            time: Duration::ZERO,
            ..LIMITS
        };
        let (_searcher, receiver) = spawn(&explorer, &[], time);
        let parts = take(&mut explorer, &receiver);
        assert_eq!(parts.last().unwrap().searched, 0);
        assert_eq!(explorer.progress(), Some(Progress::Limited));
        // Without limits that it reaches, all of it.
        let mut explorer = self::explorer(&folder, "f", false);
        let (_searcher, receiver) = spawn(&explorer, &[], LIMITS);
        let parts = take(&mut explorer, &receiver);
        assert_eq!(parts.last().unwrap().searched, 8);
        assert_eq!(explorer.progress(), Some(Progress::Done));
    }

    #[test]
    fn another_filter_filters_again_what_it_walked() {
        let folder = Folder::new("again");
        folder.file(r"sub\alpha.txt");
        let mut explorer = explorer(&folder, "alpha", false);
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        let first = take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\alpha.txt"]);
        // Made after the walk: the search does not walk again.
        folder.file(r"sub\alpine.txt");
        explorer.set_filter("alp");
        searcher.filter(explorer.search().unwrap());
        let second = take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\alpha.txt"]);
        assert_eq!(
            second.last().unwrap().searched,
            first.last().unwrap().searched
        );
        assert!(searcher.finish(Duration::from_secs(5)));
    }

    #[test]
    fn a_paused_search_walks_on_but_gives_nothing() {
        let folder = Folder::new("pause");
        folder.file(r"sub\alpha.txt");
        folder.file(r"sub\deeper\alpine.txt");
        let mut explorer = explorer(&folder, "alpha", false);
        let mut searches = Searches::default();
        let (sender, receiver) = mpsc::channel();
        // The thread waits after its first part, until the search is paused.
        let (go, wait) = mpsc::channel::<()>();
        let mut first = true;
        let search = explorer.search().unwrap().clone();
        searches
            .search(&search, &[], move |batch| {
                let _ = sender.send(batch);
                if mem::take(&mut first) {
                    let _ = wait.recv();
                }
            })
            .unwrap();
        let part = receiver.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(part.progress, Progress::Searching);
        searches.pause();
        go.send(()).unwrap();
        // Not even the part that says that it ended.
        assert!(receiver.recv_timeout(Duration::from_millis(200)).is_err());
        // What it walked meanwhile is there for the next filter.
        explorer.set_filter("alp");
        let search = explorer.search().unwrap().clone();
        searches.search(&search, &[], |_| {}).unwrap();
        take(&mut explorer, &receiver);
        let mut found = below(&explorer);
        found.sort();
        assert_eq!(found, [r"sub\alpha.txt", r"sub\deeper\alpine.txt"]);
        assert_eq!(explorer.progress(), Some(Progress::Done));
        assert!(searches.finish(Duration::from_secs(5)));
    }

    #[test]
    fn the_searches_of_an_explorer_walk_once_for_each_reading_of_its_folder() {
        let folder = Folder::new("searches");
        folder.file(r"sub\alpha.txt");
        let mut explorer = explorer(&folder, "alpha", false);
        let mut searches = Searches::default();
        let (sender, receiver) = mpsc::channel();
        let found = |sender: &mpsc::Sender<Batch>| {
            let sender = sender.clone();
            move |batch| {
                let _ = sender.send(batch);
            }
        };
        let search = explorer.search().unwrap().clone();
        searches.search(&search, &[], found(&sender)).unwrap();
        take(&mut explorer, &receiver);
        folder.file(r"sub\alpine.txt");
        // Another letter: the same walk.
        explorer.set_filter("alp");
        let search = explorer.search().unwrap().clone();
        searches.search(&search, &[], found(&sender)).unwrap();
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\alpha.txt"]);
        // The folder read again: another walk, which finds the new file.
        let request = explorer.refresh().unwrap();
        let listing = folders::read(&request.folder, &AtomicBool::new(false)).unwrap();
        explorer.listed(request.ticket, Ok(listing));
        let search = explorer.search().unwrap().clone();
        searches.search(&search, &[], found(&sender)).unwrap();
        take(&mut explorer, &receiver);
        let mut found = below(&explorer);
        found.sort();
        assert_eq!(found, [r"sub\alpha.txt", r"sub\alpine.txt"]);
        searches.stop();
        assert!(searches.finish(Duration::from_secs(5)));
    }

    #[test]
    fn a_search_walks_only_its_folder_read_once_with_the_same_hidden_entries() {
        let folder = Folder::new("walks");
        let explorer = explorer(&folder, "a", false);
        let (searcher, _receiver) = spawn(&explorer, &[], LIMITS);
        let search = explorer.search().unwrap().clone();
        // Another filter, the same walk.
        let filter = Search {
            filter: "b".to_owned(),
            ..search.clone()
        };
        assert!(searcher.walks(&filter));
        let below = Search {
            folder: format!(r"{}\sub", search.folder),
            ..search.clone()
        };
        let again = Search {
            reading: search.ticket,
            ..search.clone()
        };
        let hidden = Search {
            show_hidden: true,
            ..search.clone()
        };
        for other in [below, again, hidden] {
            assert!(!searcher.walks(&other), "{other:?}");
        }
    }

    #[test]
    fn a_search_whose_thread_ended_walks_again() {
        let folder = Folder::new("ended");
        folder.file(r"sub\alpha.txt");
        let mut explorer = explorer(&folder, "alpha", false);
        let mut searches = Searches::default();
        let (sender, receiver) = mpsc::channel();
        let found = |sender: &mpsc::Sender<Batch>| {
            let sender = sender.clone();
            move |batch| {
                let _ = sender.send(batch);
            }
        };
        let search = explorer.search().unwrap().clone();
        searches.search(&search, &[], found(&sender)).unwrap();
        take(&mut explorer, &receiver);
        // Its thread ends, as if it had failed.
        if let Some(last) = &searches.last {
            last.cancel();
            while !last.ended() {
                thread::sleep(Duration::from_millis(1));
            }
        }
        explorer.set_filter("alp");
        let search = explorer.search().unwrap().clone();
        searches.search(&search, &[], found(&sender)).unwrap();
        take(&mut explorer, &receiver);
        assert_eq!(below(&explorer), [r"sub\alpha.txt"]);
        assert!(searches.finish(Duration::from_secs(5)));
    }

    #[test]
    fn the_thread_of_a_search_ends_when_it_stops_or_goes() {
        let folder = Folder::new("end");
        folder.file(r"sub\alpha.txt");
        let mut explorer = explorer(&folder, "alpha", false);
        // Stopped, it no longer waits for another filter.
        let mut searches = Searches::default();
        let (sender, receiver) = mpsc::channel();
        let search = explorer.search().unwrap().clone();
        searches
            .search(&search, &[], move |batch| {
                let _ = sender.send(batch);
            })
            .unwrap();
        take(&mut explorer, &receiver);
        searches.stop();
        wait_end(&receiver);
        assert!(searches.finish(Duration::from_secs(5)));
        // Nor once nobody keeps it.
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        drop(searcher);
        wait_end(&receiver);
    }

    #[test]
    fn finishing_says_whether_the_threads_ended_in_time() {
        let folder = Folder::new("late");
        folder.file(r"sub\alpha.txt");
        let explorer = explorer(&folder, "alpha", false);
        let search = explorer.search().unwrap().clone();
        // A thread that waits in its first part, until `go` goes.
        let stuck = || {
            let (sender, receiver) = mpsc::channel();
            let (go, wait) = mpsc::channel::<()>();
            let found = move |batch: Batch| {
                let _ = sender.send(batch);
                let _ = wait.recv();
            };
            (found, receiver, go)
        };
        let (found, receiver, go) = stuck();
        let searcher = Searcher::spawn(&search, &[], found).unwrap();
        receiver.recv_timeout(Duration::from_secs(20)).unwrap();
        assert!(!searcher.finish(Duration::from_millis(50)));
        drop(go);
        wait_end(&receiver);
        // The searches of an explorer wait for the older ones too, which
        // they keep while their threads have not ended.
        let mut searches = Searches::default();
        let (found, receiver, go) = stuck();
        searches.search(&search, &[], found).unwrap();
        receiver.recv_timeout(Duration::from_secs(20)).unwrap();
        let again = Search {
            reading: search.ticket,
            ..search.clone()
        };
        searches.search(&again, &[], |_| {}).unwrap();
        let hidden = Search {
            show_hidden: true,
            ..again
        };
        searches.search(&hidden, &[], |_| {}).unwrap();
        // Time enough for the other two to end.
        assert!(!searches.finish(Duration::from_secs(1)));
        drop(go);
        wait_end(&receiver);
    }

    #[test]
    fn it_gives_the_best_ones_and_counts_all_of_them() {
        let folder = Folder::new("best");
        // More than a chunk, for the filter that comes after the walk.
        let count = CHUNK + 50;
        for number in 0..count {
            folder.file(&format!(r"sub\a{number}.txt"));
        }
        let mut explorer = explorer(&folder, "a", false);
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        let parts = take(&mut explorer, &receiver);
        // It gives only those: each name after them is worse, as they all
        // score the same, and the later ones go after.
        let given: usize = parts.iter().map(|part| part.found.len()).sum();
        assert_eq!(given, KEPT);
        assert_eq!(explorer.len(), KEPT);
        assert_eq!(explorer.filtered(), Some((count, count + 1)));
        // Another filter filters again all that it walked, a chunk at a
        // time, and says that it ended only once it filtered all of it.
        explorer.set_filter("a.");
        let search = explorer.search().unwrap().clone();
        searcher.filter(&search);
        take(&mut explorer, &receiver);
        assert_eq!(explorer.filtered(), Some((count, count + 1)));
        assert_eq!(explorer.progress(), Some(Progress::Done));
        assert!(searcher.finish(Duration::from_secs(5)));
    }

    #[test]
    fn while_it_walks_it_tells_the_counts_every_50_ms() {
        let folder = Folder::new("every");
        let folders = 100;
        for number in 0..folders {
            folder.file(&format!(r"f{number}\x.txt"));
        }
        let mut explorer = explorer(&folder, "zz", false);
        let started = Instant::now();
        let (searcher, receiver) = spawn(&explorer, &[], LIMITS);
        let parts = take(&mut explorer, &receiver);
        let took = started.elapsed();
        assert_eq!(explorer.filtered(), Some((0, 2 * folders)));
        // Not one for each folder: one every EVERY, at most, and the last.
        let most = usize::try_from(took.as_millis() / EVERY.as_millis()).unwrap_or(usize::MAX);
        assert!(
            parts.len() <= most.saturating_add(2),
            "{} parts in {took:?}",
            parts.len()
        );
        assert!(searcher.finish(Duration::from_secs(5)));
    }

    #[test]
    fn the_first_entries_found_go_at_once_also_after_a_part_with_only_counts() {
        let mut explorer = Explorer::new(false);
        let request = explorer.open(r"C:\nowhere");
        explorer.listed(request.ticket, Ok(Listing::new()));
        explorer.set_filter("a");
        let mut filter = Filter::new(explorer.search().unwrap().ticket, "a");
        let mut store = Store::default();
        let root = store.add_folder("").unwrap();
        let mut parts = Vec::new();
        let now = Instant::now();
        // A part with only the counts, which goes now.
        assert!(store.add_entry(root, "b", Kind::default(), 1));
        filter.filter(&store, CHUNK);
        filter.give(&store, Progress::Searching, true, now, &mut |part| {
            parts.push(part);
        });
        // The first entry that matches does not wait for the next part.
        assert!(store.add_entry(root, "a", Kind::default(), 1));
        filter.filter(&store, CHUNK);
        filter.give(&store, Progress::Searching, false, now, &mut |part| {
            parts.push(part);
        });
        let found: Vec<usize> = parts.iter().map(|part| part.found.len()).collect();
        assert_eq!(found, [0, 1]);
    }

    #[test]
    fn the_entries_after_the_first_ones_wait_for_the_next_part() {
        let mut explorer = Explorer::new(false);
        let request = explorer.open(r"C:\nowhere");
        explorer.listed(request.ticket, Ok(Listing::new()));
        explorer.set_filter("a");
        let mut filter = Filter::new(explorer.search().unwrap().ticket, "a");
        let mut store = Store::default();
        let root = store.add_folder("").unwrap();
        let mut parts = Vec::new();
        let now = Instant::now();
        for (name, after) in [("a", 0), ("ab", 10)] {
            assert!(store.add_entry(root, name, Kind::default(), 1));
            filter.filter(&store, CHUNK);
            let at = now + Duration::from_millis(after);
            filter.give(&store, Progress::Searching, false, at, &mut |part| {
                parts.push(part);
            });
        }
        // The first one went at once; the next one waits, EVERY after it.
        assert_eq!(parts.len(), 1);
        filter.give(
            &store,
            Progress::Searching,
            false,
            now + EVERY,
            &mut |part| {
                parts.push(part);
            },
        );
        let found: Vec<usize> = parts.iter().map(|part| part.found.len()).collect();
        assert_eq!(found, [1, 1]);
    }

    #[test]
    fn names_are_the_same_without_upper_or_lower_case() {
        let utf16 = |text: &str| -> Vec<u16> { text.encode_utf16().collect() };
        assert!(same_name(&utf16("node_modules"), &utf16("Node_Modules")));
        assert!(same_name(&utf16("ñame"), &utf16("ÑAME")));
        assert!(!same_name(&utf16("bin"), &utf16("bins")));
        assert!(!same_name(&utf16("obj"), &utf16("ob")));
        assert!(!same_name(&utf16("target"), &utf16("tarjet")));
    }
}
