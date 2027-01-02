//! The saving of the session (ADR 0049): meiga keeps its window in
//! `%LOCALAPPDATA%\meiga\session.toml` ([`saved`]), 2 s after the first
//! change that it did not save yet ([`Clock`]), and when the window closes.
//!
//! The window makes the text of the file, in microseconds, and gives it to a
//! thread of its own, which writes it while the window goes on: the window
//! never waits for the disk, but at the end. The thread waits for the texts
//! without waking up, and of the ones that came meanwhile writes only the
//! last. It writes a file of its own next to it, `session.toml.<process>.tmp`,
//! takes it to the disk (`FlushFileBuffers`), and puts it in the place of
//! `session.toml`: whoever reads the file finds the old one or the new one,
//! whole, and the new one is on the disk before it takes the place of the
//! old one, which a rename alone does not do. If it cannot, nothing shows:
//! the old file stays, the file of its own goes, and the next change tries
//! again. A text that is the same as the last one is not written again.
//!
//! When the window closes, the window gives the thread its last text, and
//! stops saving; meiga waits for it before it ends. The same before the
//! session of the user ends (`WM_QUERYENDSESSION`): the programs of the tabs
//! may end meanwhile, and close their tabs. If it ends (`WM_ENDSESSION`),
//! the window waits for the thread, as Windows may end meiga at any moment
//! afterwards; if the end was cancelled, it saves again.
//!
//! Since subphase 7.2, only one meiga keeps the file at a time (ADR 0050):
//! the first one that opens while no other one keeps it, which restores the
//! session in it, before its window opens, and then saves it. Another one
//! that opens meanwhile, with the same file, does neither ([`SessionFile`]).
//! A named mutex of the session of the user says which one keeps it, with
//! the hash of the path of the file in its name; it goes after the last
//! save, and Windows releases it if meiga ends without it.
//!
//! Since subphase 7.3, meiga always opens, whatever the file has (ADR 0051).
//! The one that takes the file deletes first the files of their own that a
//! meiga that ended abruptly left next to it: only it writes them. A file
//! with something wrong goes to a copy next to it,
//! `session.broken-<date>-<time>.toml`, of which the three newest stay, and
//! meiga saves in `session.toml` the session of its window: a new one, when
//! it starts, or the one that it has, when `session` turns on while it runs
//! (subphase 8.4). A file of a later version, of a newer meiga, or one that
//! meiga cannot open nor read, stays as it is: meiga neither restores it nor
//! saves anything in it. A message box tells it once the window is on the
//! screen ([`Trouble`]).

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::iter;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use meiga_core::config::{MAX_SIZE, Problem};
use meiga_core::language;
use meiga_core::phrase;
use meiga_core::saved::{self, Clock, Session, Unreadable};
use meiga_win::lock::Lock;
use meiga_win::time::LocalTime;

/// The copies of a file with something wrong that stay next to it: the
/// newest ones (ADR 0051).
const COPIES: usize = 3;

/// `session.toml`, while this meiga keeps it (ADR 0050): it restored the
/// session in it, and only it saves it.
pub struct SessionFile {
    path: PathBuf,
    /// Held by the thread of the window while this meiga keeps the file:
    /// another meiga finds it taken. It goes after the last save, which the
    /// [`Saver`] waits for when it is dropped.
    _lock: Lock,
}

impl SessionFile {
    /// `session.toml` in the folder of meiga in `local`, the folder of the
    /// local data of the user, as `C:\Users\ana\AppData\Local`, if it is a
    /// whole path, and no other meiga keeps it. `None` otherwise, and if
    /// Windows does not give its lock, as to a meiga that is not elevated
    /// while an elevated one keeps it, whose lock it cannot open: then this
    /// meiga neither restores the session nor saves it. Once it keeps it, it
    /// deletes the files of their own that a meiga that ended abruptly left
    /// next to it, between writing them and putting them in its place
    /// (ADR 0051): only the meiga that keeps the file writes them.
    pub fn take(local: Option<&str>) -> Option<Self> {
        let path = path(local)?;
        let lock = Lock::take(&lock_name(&path)).ok()??;
        remove_leftovers(&path);
        Some(Self { path, _lock: lock })
    }

    /// The session in the file, if there is a file: `None` without it. A
    /// file with something wrong, as another version or more than 1 MiB,
    /// goes to a copy next to it, with the date and the time `now` in its
    /// name, of which the [`COPIES`] newest stay; then meiga goes on as
    /// without one, and saves the session of its window in the file (ADR
    /// 0051). A file of a newer meiga, or that meiga cannot read nor rename,
    /// stays as it is.
    pub fn read(&self, now: LocalTime) -> Result<Option<Session>, Trouble> {
        let bytes = match read_file(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(Trouble::Unreadable(error)),
        };
        match saved::parse(&bytes) {
            Ok(session) => Ok(Some(session)),
            Err(Unreadable::Newer(version)) => Err(Trouble::Newer(version)),
            Err(Unreadable::Broken(problem)) => match keep(&self.path, now) {
                Ok(copy) => Err(Trouble::Broken { problem, copy }),
                Err(error) => Err(Trouble::Kept { problem, error }),
            },
        }
    }

    /// Reads the session in the file at `now`, as [`SessionFile::read`],
    /// when meiga starts, if `starting`, or when `session` of `config.toml`
    /// turns on while it runs (subphase 8.4). Returns the file, if this meiga
    /// saves its session in it: when it could read it, or once a file with
    /// something wrong went to its copy; otherwise the file stays as it is,
    /// and goes, so that another meiga can keep it (ADR 0051). And the
    /// session in it, which meiga restores only when it starts, and why it
    /// was not restored, for the message box.
    pub fn open(
        self,
        now: LocalTime,
        starting: bool,
    ) -> (Option<Self>, Option<Session>, Option<String>) {
        match self.read(now) {
            Ok(session) => (Some(self), session, None),
            Err(trouble) => {
                let text = trouble.text(&self.path, starting);
                (trouble.saves().then_some(self), None, Some(text))
            }
        }
    }
}

/// Why meiga does not restore the session of a file that is there (ADR
/// 0051), which a message box tells once the window is on the screen.
#[derive(Debug)]
pub enum Trouble {
    /// Something in the file is wrong, `problem`: it went to `copy`, next to
    /// it, and the window saves its session in the file, a new one when
    /// meiga starts.
    Broken { problem: Problem, copy: PathBuf },
    /// Something in the file is wrong, `problem`, but meiga could not keep
    /// a copy of it: it stays as it is, and nothing is saved in it.
    Kept { problem: Problem, error: io::Error },
    /// The file is of this version, of a newer meiga: it stays as it is,
    /// and nothing is saved in it.
    Newer(i64),
    /// meiga cannot open the file, or read it: it stays as it is, and
    /// nothing is saved in it.
    Unreadable(io::Error),
}

impl Trouble {
    /// Whether the window saves its session in the file: only once a file
    /// with something wrong went to its copy.
    pub const fn saves(&self) -> bool {
        matches!(self, Self::Broken { .. })
    }

    /// The text of the message box, with `path`, the file: as the one of
    /// the problems of the configuration, which goes before it. With a file
    /// that went to its copy, the window opened a new session, if
    /// `starting`, or, when `session` turned on while meiga ran, saves the
    /// one that it has in the file (subphase 8.4).
    pub fn text(&self, path: &Path, starting: bool) -> String {
        let path = path.display();
        let left = language::pick(
            "left it as it is: it did not restore the session, and saves nothing of this \
                    window in it.",
            "deixouno como está: non restaurou a sesión, e non garda nel nada desta xanela.",
        );
        match self {
            Self::Broken { problem, copy } => {
                let copy = copy
                    .file_name()
                    .unwrap_or(copy.as_os_str())
                    .to_string_lossy();
                let then = if starting {
                    language::pick("opened a new session", "abriu unha sesión nova")
                } else {
                    language::pick(
                        "saves the session of this window in it",
                        "garda nel a sesión desta xanela",
                    )
                };
                phrase!(
                    "There is an error in {path}:\n\n{problem}\n\nmeiga kept the file as {copy}, \
                     next to it, and {then}.",
                    "Hai un erro en {path}:\n\n{problem}\n\nmeiga gardou o ficheiro como {copy}, ao seu lado, e {then}."
                )
            }
            Self::Kept { problem, error } => phrase!(
                "There is an error in {path}:\n\n{problem}\n\nmeiga could not keep a copy of \
                 the file ({error}), so it {left}",
                "Hai un erro en {path}:\n\n{problem}\n\nmeiga non puido gardar unha copia do ficheiro ({error}), así que {left}"
            ),
            Self::Newer(version) => phrase!(
                "{path} is of version {version}, of a newer meiga: this one reads up to version \
                 {}.\n\nmeiga {left}",
                "{path} é da versión {version}, dun meiga máis novo: este le ata a versión {}.\n\nmeiga {left}",
                saved::VERSION
            ),
            Self::Unreadable(error) => {
                phrase!(
                    "meiga could not read {path}: {error}\n\nIt {left}",
                    "meiga non puido ler {path}: {error}\n\nmeiga {left}"
                )
            }
        }
    }
}

/// The contents of the file at `path`, up to a byte more than the largest
/// session, which is enough to know that it is too large.
fn read_file(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Renames the file at `path`, with something wrong, to a copy next to it,
/// `session.broken-<date>-<time>.toml`, with the date and the time `now`,
/// and, if a copy of that second is there, the number after the one of the
/// last of them; and deletes the oldest copies, so that only the [`COPIES`]
/// newest stay. Returns the path of the copy, which is already there
/// although the deleting fails.
fn keep(path: &Path, now: LocalTime) -> io::Result<PathBuf> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let date = format!("{:04}{:02}{:02}", now.year, now.month, now.day);
    let time = format!("{:02}{:02}{:02}", now.hour, now.minute, now.second);
    // After the last copy of the same second, and not in the first name
    // that is free: once the oldest copies of that second went, their names
    // would go before the ones of the copies that stay.
    let after = last_number(folder, &date, &time).saturating_add(1);
    let name = (after..=u64::MAX)
        .map(|number| match number {
            1 => format!("{BROKEN}{date}-{time}.toml"),
            number => format!("{BROKEN}{date}-{time}-{number}.toml"),
        })
        .find(|name| !folder.join(name).exists())
        .ok_or_else(|| io::Error::from(io::ErrorKind::AlreadyExists))?;
    let copy = folder.join(&name);
    fs::rename(path, &copy)?;
    prune(folder, &name);
    Ok(copy)
}

/// The start of the name of a copy of a file with something wrong.
const BROKEN: &str = "session.broken-";

/// The number of the last copy in `folder` of the date `date` and the time
/// `time`, or 0 without one.
fn last_number(folder: &Path, date: &str, time: &str) -> u64 {
    let Ok(entries) = fs::read_dir(folder) else {
        return 0;
    };
    entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter_map(|name| match order(&name) {
            Some((of, at, number)) if of == date && at == time => Some(number),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

/// Deletes the oldest copies in `folder` of files with something wrong, so
/// that only the [`COPIES`] newest stay: `new`, the one just made, and the
/// newest of the others. The new one stays also if the clock went back, as
/// when the summer time ends, and then its name goes before theirs.
fn prune(folder: &Path, new: &str) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut copies: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name != new && order(name).is_some())
        .collect();
    copies.sort_by(|a, b| order(a).cmp(&order(b)));
    for old in copies.iter().rev().skip(COPIES - 1) {
        let _ = fs::remove_file(folder.join(old));
    }
}

/// The date, the time and the number of the copy of a file with something
/// wrong whose name is `name`, if it is one that meiga makes,
/// `session.broken-<date>-<time>[-<number>].toml`, with 1 as the number
/// without it: the order of the copies. Only those copies are deleted.
fn order(name: &str) -> Option<(&str, &str, u64)> {
    let mut parts = name.strip_prefix(BROKEN)?.strip_suffix(".toml")?.split('-');
    let date = parts
        .next()
        .filter(|date| date.len() == 8 && digits(date))?;
    let time = parts
        .next()
        .filter(|time| time.len() == 6 && digits(time))?;
    let number = match parts.next() {
        None => 1,
        Some(number) if digits(number) => number.parse().ok()?,
        Some(_) => return None,
    };
    parts.next().is_none().then_some((date, time, number))
}

/// Whether `text` is a number in decimal digits, without a sign.
fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Deletes the files of their own, `session.toml.<process>.tmp`, that meigas
/// that ended abruptly left next to `path` (ADR 0051).
fn remove_leftovers(path: &Path) {
    let (Some(folder), Some(file)) = (path.parent(), path.file_name()) else {
        return;
    };
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let start = format!("{}.", file.to_string_lossy());
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let leftover = name
            .strip_prefix(&start)
            .and_then(|rest| rest.strip_suffix(".tmp"))
            .is_some_and(digits);
        if leftover {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// `session.toml` in the folder of meiga in `local`, the folder of the local
/// data of the user, if it is a whole path: never in a folder that depends on
/// the one of meiga.
fn path(local: Option<&str>) -> Option<PathBuf> {
    local
        .map(Path::new)
        .filter(|local| local.is_absolute())
        .map(|local| local.join("meiga").join(saved::FILE))
}

/// The name of the lock of the file at `path`, which cannot have a
/// backslash: the hash of the path in lower case, since the paths of Windows
/// do not distinguish upper and lower case.
fn lock_name(path: &Path) -> String {
    let path = path.to_string_lossy().to_lowercase();
    format!("meiga-session-{:016x}", fnv1a(path.as_bytes()))
}

/// The hash FNV-1a of 64 bits of `bytes`, which every build of meiga gives
/// the same, unlike the hasher of the standard library, whose algorithm may
/// change.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// What saves the session of the window.
pub struct Saver {
    /// The file, while this meiga keeps it, or `None`: then nothing is
    /// saved, as without a folder of the local data of the user, while
    /// another meiga keeps the file, or with `session = false` in
    /// `config.toml`.
    file: Option<SessionFile>,
    clock: Clock,
    /// The last text that the thread got: the next one is not written if it
    /// is the same.
    last: Option<String>,
    /// The thread that writes, from the first text on.
    writer: Option<Writer>,
    /// Whether it saves nothing more: the window closed, or the session of
    /// the user is ending.
    stopped: bool,
}

/// The thread that writes the texts, and where they go to it.
struct Writer {
    texts: Sender<String>,
    thread: JoinHandle<()>,
}

impl Saver {
    /// What saves the session in `file`, if this meiga keeps it; without it,
    /// nothing is saved.
    pub fn new(file: Option<SessionFile>) -> Self {
        Self {
            file,
            clock: Clock::default(),
            last: None,
            writer: None,
            stopped: false,
        }
    }

    /// Something may have changed at `now`. Returns when the save is due, if
    /// it was not due before: the window has to wake up then.
    pub fn changed(&mut self, now: Instant) -> Option<Instant> {
        if self.stopped || self.file.is_none() {
            return None;
        }
        let waiting = self.clock.due().is_some();
        self.clock.changed(now);
        if waiting { None } else { self.clock.due() }
    }

    /// When the save is due, if something changed since the last one.
    pub const fn due(&self) -> Option<Instant> {
        if self.stopped { None } else { self.clock.due() }
    }

    /// Whether the save is due at `now`: then the window gives the session
    /// to [`Saver::save`].
    pub fn take(&mut self, now: Instant) -> bool {
        !self.stopped && self.clock.take(now)
    }

    /// Gives the thread the text of `session`, unless it is the same as the
    /// last one.
    pub fn save(&mut self, session: &Session) {
        if !self.stopped {
            self.send(session.to_toml());
        }
    }

    /// Gives the thread the last text, the one of `session`, if there is
    /// one, and saves nothing more until [`Saver::resume`]: the changes that
    /// it did not save yet go in that text, and nothing is due meanwhile.
    pub fn stop(&mut self, session: Option<&Session>) {
        if self.stopped {
            return;
        }
        if let Some(session) = session {
            self.send(session.to_toml());
        }
        self.stopped = true;
        self.clock = Clock::default();
    }

    /// Saves again, after [`Saver::stop`]: the end of the session of the user
    /// was cancelled. Something may have changed meanwhile, at `now`: returns
    /// when the save is due, if it was not due before, as [`Saver::changed`].
    pub fn resume(&mut self, now: Instant) -> Option<Instant> {
        self.stopped = false;
        self.changed(now)
    }

    /// Saves in `file` from now on, or in none (subphase 8.4): `session` of
    /// `config.toml` changed while meiga runs. The thread writes first what
    /// it got, in the file of before, which goes then, and another meiga can
    /// keep; the next change saves in the new one, if there is one.
    pub fn set_file(&mut self, file: Option<SessionFile>) {
        self.finish();
        self.file = file;
        self.last = None;
        self.clock = Clock::default();
    }

    /// Waits until the thread writes what it got, and ends it. The next text
    /// starts another one.
    pub fn finish(&mut self) {
        if let Some(Writer { texts, thread }) = self.writer.take() {
            drop(texts);
            // A thread that panicked wrote nothing more: nothing to do.
            let _ = thread.join();
        }
    }

    fn send(&mut self, text: String) {
        let Some(file) = &self.file else {
            return;
        };
        if self.last.as_ref() == Some(&text) {
            return;
        }
        if self.writer.is_none() {
            self.writer = Writer::start(file.path.clone());
        }
        if let Some(writer) = &self.writer
            && writer.texts.send(text.clone()).is_ok()
        {
            self.last = Some(text);
        }
    }
}

impl Drop for Saver {
    /// meiga waits for the last text before it ends. Then the file, which
    /// goes after it, lets another meiga keep it (ADR 0050).
    fn drop(&mut self) {
        self.finish();
    }
}

impl Writer {
    /// The thread that writes the texts at `path`, or `None` if Windows
    /// cannot start it: the next text tries again.
    fn start(path: PathBuf) -> Option<Self> {
        let (texts, received) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("meiga session".to_owned())
            .spawn(move || write_each(&path, &received))
            .ok()?;
        Some(Self { texts, thread })
    }
}

/// Writes at `path` each text that comes, until the window sends no more:
/// of the ones that came meanwhile, only the last. Without a word if it
/// cannot: the next text tries again.
fn write_each(path: &Path, texts: &Receiver<String>) {
    for text in latest(texts) {
        let _ = write(path, &text);
    }
}

/// Each text that comes, until the window sends no more, waiting for it: of
/// the ones that came meanwhile, only the last.
fn latest(texts: &Receiver<String>) -> impl Iterator<Item = String> + '_ {
    iter::from_fn(|| {
        let mut text = texts.recv().ok()?;
        while let Ok(newer) = texts.try_recv() {
            text = newer;
        }
        Some(text)
    })
}

/// Writes `contents` at `path` through a file of its own next to it, with
/// the identifier of the process of meiga in its name, which goes to the disk
/// and then takes the place of `path`. If it cannot, as with a file that is
/// read-only or that another program keeps open, `path` stays as it was, and
/// the file of its own goes. The settings page writes `config.toml` this way
/// too (ADR 0066).
pub(crate) fn write(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(folder)?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", process::id()));
    let temporary = PathBuf::from(temporary);
    let result =
        write_new(&temporary, contents.as_ref()).and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Writes `contents` in a new file at `path`, and takes it to the disk
/// (`FlushFileBuffers`), so that it is whole before it takes the place of
/// the old one.
fn write_new(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::Duration;

    use meiga_core::saved::{Placement, Program, Tab};

    use super::*;

    /// Another program that opens a file with it lets others read it, but
    /// neither write it nor rename it.
    const FILE_SHARE_READ: u32 = 1;

    /// A folder of its own for each test, empty.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("meiga-saver-{}-{name}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The names of the files in `folder`.
    fn files(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// A session with a tab of `profile`.
    fn session(profile: &str) -> Session {
        Session {
            window: Placement {
                x: 10,
                y: 20,
                width: 800,
                height: 600,
                dpi: None,
                maximized: false,
            },
            groups: Vec::new(),
            tabs: vec![Tab {
                program: Program::Profile(profile.to_owned()),
                name: None,
                folder: None,
                home: None,
                group: None,
            }],
            active: Some(0),
        }
    }

    /// A moment of 7 March 2026, for the names of the copies.
    const fn at(hour: u16, minute: u16, second: u16) -> LocalTime {
        LocalTime {
            year: 2026,
            month: 3,
            day: 7,
            hour,
            minute,
            second,
        }
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    /// What saves the session in `folder`, as its local data, which no other
    /// meiga keeps.
    fn saver_in(folder: &Path) -> Saver {
        Saver::new(Some(SessionFile::take(folder.to_str()).unwrap()))
    }

    /// Whether another meiga could keep the file in `local`, its local data,
    /// now: the lock is recursive for the thread that holds it, so another
    /// thread tries.
    fn free_elsewhere(local: &Path) -> bool {
        let local = local.to_owned();
        thread::spawn(move || SessionFile::take(local.to_str()).is_some())
            .join()
            .unwrap()
    }

    #[test]
    fn the_session_goes_in_the_folder_of_meiga_in_the_local_data() {
        assert_eq!(
            path(Some(r"C:\Users\ana\AppData\Local")).as_deref(),
            Some(Path::new(r"C:\Users\ana\AppData\Local\meiga\session.toml"))
        );
        // Never in a folder that depends on the one of meiga.
        for local in [
            None,
            Some(""),
            Some("Local"),
            Some(r"\Users\ana"),
            Some("C:Local"),
        ] {
            assert_eq!(path(local), None, "{local:?}");
            assert!(SessionFile::take(local).is_none(), "{local:?}");
        }
    }

    #[test]
    fn only_one_meiga_keeps_the_file_at_a_time() {
        let folder = folder("kept");
        let kept = SessionFile::take(folder.to_str()).expect("nobody keeps it");
        assert!(!free_elsewhere(&folder));
        // Also with its path in another case, which is the same file.
        let upper = PathBuf::from(folder.to_str().unwrap().to_uppercase());
        assert!(!free_elsewhere(&upper));
        // Another folder is another file.
        assert!(free_elsewhere(&folder.join("other")));
        // Once this meiga ends, the next one keeps it.
        drop(kept);
        assert!(free_elsewhere(&folder));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_lock_has_the_hash_of_the_path_in_lower_case() {
        // The vectors of FNV-1a of 64 bits.
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
        let path = Path::new(r"C:\Users\Ana\AppData\Local\meiga\session.toml");
        let lower = r"c:\users\ana\appdata\local\meiga\session.toml";
        assert_eq!(
            lock_name(path),
            format!("meiga-session-{:016x}", fnv1a(lower.as_bytes()))
        );
        assert_eq!(lock_name(path), lock_name(Path::new(lower)));
        assert_ne!(
            lock_name(path),
            lock_name(Path::new(r"C:\Users\Bea\AppData\Local\meiga\session.toml"))
        );
    }

    #[test]
    fn the_session_is_read_if_meiga_can_read_the_file() {
        let folder = folder("read");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        assert_eq!(file.path, path);
        // Without the file, none.
        assert!(matches!(file.read(at(9, 5, 2)), Ok(None)));
        fs::create_dir_all(&meiga).unwrap();
        fs::write(&path, session("cmd").to_toml()).unwrap();
        assert_eq!(file.read(at(9, 5, 2)).unwrap(), Some(session("cmd")));
        // Also of version 1, of an older meiga.
        let older = session("cmd")
            .to_toml()
            .replace("version = 2", "version = 1");
        fs::write(&path, older).unwrap();
        assert_eq!(file.read(at(9, 5, 2)).unwrap(), Some(session("cmd")));
        // 1 MiB, whose last byte counts, with blank lines before the text.
        let text = session("pwsh").to_toml();
        let text = text.trim_end();
        let mut large = vec![b'\n'; MAX_SIZE - text.len()];
        large.extend_from_slice(text.as_bytes());
        fs::write(&path, &large).unwrap();
        assert_eq!(file.read(at(9, 5, 2)).unwrap(), Some(session("pwsh")));
        // The file stays, for the window to save its session in it.
        assert_eq!(files(&meiga), [saved::FILE]);
        drop(file);
        let _ = fs::remove_dir_all(&folder);
    }

    /// What `file` reads, which has to be a file with something wrong, that
    /// went to a copy: its problem, and the name of the copy.
    fn broken(file: &SessionFile, now: LocalTime) -> (String, String) {
        let trouble = file.read(now).unwrap_err();
        let Trouble::Broken { problem, copy } = &trouble else {
            panic!("{trouble:?}")
        };
        assert!(trouble.saves());
        assert_eq!(copy.parent(), file.path.parent());
        let name = copy.file_name().unwrap().to_string_lossy().into_owned();
        (problem.to_string(), name)
    }

    #[test]
    fn a_file_with_something_wrong_goes_to_a_copy_next_to_it() {
        let folder = folder("broken");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        fs::create_dir_all(&meiga).unwrap();
        // The copy has the bytes of the file, which goes.
        let text = session("cmd")
            .to_toml()
            .replace("version = 2", "version = 0");
        fs::write(&path, &text).unwrap();
        assert_eq!(
            broken(&file, at(9, 5, 2)),
            (
                "Line 1, column 11: `version` has to be from 1 to 2, not 0".to_owned(),
                "session.broken-20260307-090502.toml".to_owned()
            )
        );
        assert_eq!(
            read(&meiga.join("session.broken-20260307-090502.toml")),
            text
        );
        assert!(!path.exists());
        // At the same time, the copy has a number. 1 MiB and a byte more is
        // too much, also of blank lines.
        let large = vec![b'\n'; MAX_SIZE + 1];
        fs::write(&path, &large).unwrap();
        assert_eq!(
            broken(&file, at(9, 5, 2)),
            (
                "the file has more than 1 MiB".to_owned(),
                "session.broken-20260307-090502-2.toml".to_owned()
            )
        );
        assert_eq!(
            fs::read(meiga.join("session.broken-20260307-090502-2.toml")).unwrap(),
            large
        );
        // Bytes that are not UTF-8, and an empty file, later.
        fs::write(&path, b"version = 2\n\xff").unwrap();
        assert_eq!(
            broken(&file, at(12, 0, 0)),
            (
                "Line 2, column 1: the file is not UTF-8 text".to_owned(),
                "session.broken-20260307-120000.toml".to_owned()
            )
        );
        fs::write(&path, b"").unwrap();
        assert_eq!(
            broken(&file, at(23, 59, 59)).1,
            "session.broken-20260307-235959.toml"
        );
        assert_eq!(read(&meiga.join("session.broken-20260307-235959.toml")), "");
        // The three newest copies stay: the first one went.
        assert_eq!(
            files(&meiga),
            [
                "session.broken-20260307-090502-2.toml",
                "session.broken-20260307-120000.toml",
                "session.broken-20260307-235959.toml",
            ]
        );
        drop(file);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn only_the_three_newest_copies_stay() {
        let folder = folder("copies");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        fs::create_dir_all(&meiga).unwrap();
        // Files with names like the ones of the copies, which meiga does not
        // make: they stay, as old as they seem.
        let alike = [
            "session.broken-.toml",
            "session.broken-notes.toml",
            "session.broken-2026030-090502.toml",
            "session.broken-20260307-0905020.toml",
            "session.broken-20260307-09050a.toml",
            "session.broken-20260307-090502-.toml",
            "session.broken-20260307-090502-+2.toml",
            "session.broken-20260307-090502-2-3.toml",
            "session.broken-20260307-090502.toml.bak",
            "session.broken-20260307.toml",
            "session-broken-20260307-090502.toml",
        ];
        for name in alike {
            fs::write(meiga.join(name), name).unwrap();
        }
        let copies = || {
            files(&meiga)
                .into_iter()
                .filter(|name| !alike.contains(&name.as_str()))
                .collect::<Vec<_>>()
        };
        let break_at = |now| {
            fs::write(&path, "wrong").unwrap();
            broken(&file, now).1
        };
        assert_eq!(break_at(at(9, 5, 2)), "session.broken-20260307-090502.toml");
        assert_eq!(
            break_at(at(9, 5, 2)),
            "session.broken-20260307-090502-2.toml"
        );
        assert_eq!(break_at(at(9, 5, 3)), "session.broken-20260307-090503.toml");
        assert_eq!(
            copies(),
            [
                "session.broken-20260307-090502-2.toml",
                "session.broken-20260307-090502.toml",
                "session.broken-20260307-090503.toml",
            ]
        );
        // The oldest one goes.
        assert_eq!(
            break_at(at(10, 0, 0)),
            "session.broken-20260307-100000.toml"
        );
        assert_eq!(
            copies(),
            [
                "session.broken-20260307-090502-2.toml",
                "session.broken-20260307-090503.toml",
                "session.broken-20260307-100000.toml",
            ]
        );
        // The clock went back: the new one stays, with the two newest of the
        // others.
        assert_eq!(break_at(at(8, 0, 0)), "session.broken-20260307-080000.toml");
        assert_eq!(
            copies(),
            [
                "session.broken-20260307-080000.toml",
                "session.broken-20260307-090503.toml",
                "session.broken-20260307-100000.toml",
            ]
        );
        // By their numbers, after their dates and times: the copy 10 of a
        // time goes after the copy 9, and after the one without a number;
        // and the new one, after the last one of its time, the 10.
        for name in ["110000", "110000-2", "110000-9", "110000-10"] {
            fs::write(
                meiga.join(format!("session.broken-20260307-{name}.toml")),
                "",
            )
            .unwrap();
        }
        assert_eq!(
            break_at(at(11, 0, 0)),
            "session.broken-20260307-110000-11.toml"
        );
        assert_eq!(
            copies(),
            [
                "session.broken-20260307-110000-10.toml",
                "session.broken-20260307-110000-11.toml",
                "session.broken-20260307-110000-9.toml",
            ]
        );
        // The ones that meiga does not make stay as they were.
        for name in alike {
            assert_eq!(read(&meiga.join(name)), name);
        }
        drop(file);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_copies_of_one_second_keep_the_order_in_which_they_were_made() {
        let folder = folder("second");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        fs::create_dir_all(&meiga).unwrap();
        // Five in the same second, as when meiga starts fast: once the first
        // ones went, a new one does not take their names, which would go
        // before the ones of the copies that stay.
        let names: Vec<String> = (1..=5)
            .map(|number| {
                fs::write(&path, format!("wrong {number}")).unwrap();
                broken(&file, at(9, 5, 2)).1
            })
            .collect();
        assert_eq!(
            names,
            [
                "session.broken-20260307-090502.toml",
                "session.broken-20260307-090502-2.toml",
                "session.broken-20260307-090502-3.toml",
                "session.broken-20260307-090502-4.toml",
                "session.broken-20260307-090502-5.toml",
            ]
        );
        assert_eq!(
            files(&meiga),
            [
                "session.broken-20260307-090502-3.toml",
                "session.broken-20260307-090502-4.toml",
                "session.broken-20260307-090502-5.toml",
            ]
        );
        assert_eq!(
            read(&meiga.join("session.broken-20260307-090502-5.toml")),
            "wrong 5"
        );
        drop(file);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_that_cannot_go_to_a_copy_stays_as_it_is() {
        let folder = folder("held");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        fs::create_dir_all(&meiga).unwrap();
        fs::write(&path, "wrong").unwrap();
        // Another program has it open: it lets read it, but not rename it.
        let open = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&path)
            .unwrap();
        let trouble = file.read(at(9, 5, 2)).unwrap_err();
        let Trouble::Kept { problem, error } = &trouble else {
            panic!("{trouble:?}")
        };
        assert_eq!(
            problem.to_string(),
            "Line 1, column 6: key with no value, expected `=`"
        );
        assert_eq!(error.raw_os_error(), Some(32), "{error}");
        assert!(!trouble.saves());
        drop(open);
        assert_eq!(read(&path), "wrong");
        assert_eq!(files(&meiga), [saved::FILE]);
        drop(file);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_of_a_newer_meiga_or_that_meiga_cannot_read_stays_as_it_is() {
        let folder = folder("newer");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        fs::create_dir_all(&meiga).unwrap();
        // A later version, with keys that this meiga does not know.
        let newer = format!(
            "{}\n[window.tiles]\nleft = 1\n",
            session("cmd")
                .to_toml()
                .replace("version = 2", "version = 3")
        );
        fs::write(&path, &newer).unwrap();
        let trouble = file.read(at(9, 5, 2)).unwrap_err();
        assert!(matches!(trouble, Trouble::Newer(3)), "{trouble:?}");
        assert!(!trouble.saves());
        assert_eq!(read(&path), newer);
        assert_eq!(files(&meiga), [saved::FILE]);
        // A folder in its place.
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        let trouble = file.read(at(9, 5, 2)).unwrap_err();
        let Trouble::Unreadable(error) = &trouble else {
            panic!("{trouble:?}")
        };
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
        assert!(!trouble.saves());
        assert!(path.is_dir());
        assert_eq!(files(&meiga), [saved::FILE]);
        drop(file);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn meiga_keeps_the_file_only_while_it_can_save_its_session_in_it() {
        let folder = folder("open");
        let meiga = folder.join("meiga");
        let path = meiga.join(saved::FILE);
        let take = || SessionFile::take(folder.to_str()).unwrap();
        // Without the file, or with a session that meiga reads, it keeps it.
        let (file, restored, trouble) = take().open(at(9, 5, 2), true);
        assert!(file.is_some() && restored.is_none() && trouble.is_none());
        drop(file);
        fs::create_dir_all(&meiga).unwrap();
        fs::write(&path, session("cmd").to_toml()).unwrap();
        let (file, restored, trouble) = take().open(at(9, 5, 2), true);
        assert!(file.is_some() && trouble.is_none());
        assert_eq!(restored, Some(session("cmd")));
        assert!(!free_elsewhere(&folder));
        drop(file);
        // A file with something wrong goes to its copy: meiga keeps the
        // file, and the message box says so, here when `session` turns on
        // while meiga runs.
        fs::write(&path, "wrong").unwrap();
        let (file, restored, trouble) = take().open(at(9, 5, 2), false);
        assert!(file.is_some() && restored.is_none());
        let trouble = trouble.unwrap();
        assert!(
            trouble.ends_with("and saves the session of this window in it."),
            "{trouble}"
        );
        drop(file);
        // The file of a newer meiga stays as it is, and goes: another meiga
        // can keep it.
        let newer = session("cmd")
            .to_toml()
            .replace("version = 2", "version = 3");
        fs::write(&path, &newer).unwrap();
        let (file, restored, trouble) = take().open(at(9, 5, 3), true);
        assert!(file.is_none() && restored.is_none());
        let trouble = trouble.unwrap();
        assert!(trouble.contains("of a newer meiga"), "{trouble}");
        assert!(free_elsewhere(&folder));
        assert_eq!(read(&path), newer);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_files_that_a_meiga_left_go_once_another_one_keeps_the_file() {
        let folder = folder("leftovers");
        let meiga = folder.join("meiga");
        fs::create_dir_all(&meiga).unwrap();
        let left = ["session.toml.1234.tmp", "session.toml.7.tmp"];
        let others = [
            "session.toml",
            "session.toml.tmp",
            "session.toml..tmp",
            "session.toml.12a.tmp",
            "session.toml.-12.tmp",
            "session.toml.1234.tmp.bak",
            "session.toml1234.tmp",
            "config.toml.1234.tmp",
            "session.broken-20260307-090502.toml",
        ];
        for name in left.iter().chain(&others) {
            fs::write(meiga.join(name), name).unwrap();
        }
        let kept = SessionFile::take(folder.to_str()).unwrap();
        let mut expected = others.map(str::to_owned).to_vec();
        expected.sort();
        assert_eq!(files(&meiga), expected);
        // Another meiga that opens meanwhile does not keep the file: it
        // leaves the files of this one.
        fs::write(meiga.join("session.toml.99.tmp"), "").unwrap();
        assert!(!free_elsewhere(&folder));
        assert!(meiga.join("session.toml.99.tmp").exists());
        drop(kept);
        assert!(free_elsewhere(&folder));
        assert!(!meiga.join("session.toml.99.tmp").exists());
        assert_eq!(files(&meiga), expected);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_message_box_tells_why_the_session_was_not_restored() {
        let path = Path::new(r"C:\Users\ana\AppData\Local\meiga\session.toml");
        let problem = || Problem::new(None, "`version` is missing");
        let left = "left it as it is: it did not restore the session, and saves nothing of this \
                    window in it.";
        let broken = Trouble::Broken {
            problem: problem(),
            copy: path.with_file_name("session.broken-20260307-090502.toml"),
        };
        assert_eq!(
            broken.text(path, true),
            "There is an error in C:\\Users\\ana\\AppData\\Local\\meiga\\session.toml:\n\n\
             `version` is missing\n\n\
             meiga kept the file as session.broken-20260307-090502.toml, next to it, and opened \
             a new session."
        );
        // When `session` turns on while meiga runs, its window stays.
        assert!(
            broken.text(path, false).ends_with(
                "meiga kept the file as session.broken-20260307-090502.toml, next to it, and \
                 saves the session of this window in it."
            ),
            "{}",
            broken.text(path, false)
        );
        let kept = Trouble::Kept {
            problem: problem(),
            error: io::Error::from(io::ErrorKind::PermissionDenied),
        };
        assert_eq!(
            kept.text(path, true),
            format!(
                "There is an error in C:\\Users\\ana\\AppData\\Local\\meiga\\session.toml:\n\n\
                 `version` is missing\n\n\
                 meiga could not keep a copy of the file (permission denied), so it {left}"
            )
        );
        assert_eq!(
            Trouble::Newer(3).text(path, true),
            format!(
                "C:\\Users\\ana\\AppData\\Local\\meiga\\session.toml is of version 3, of a newer \
                 meiga: this one reads up to version 2.\n\nmeiga {left}"
            )
        );
        let unreadable = Trouble::Unreadable(io::Error::from(io::ErrorKind::PermissionDenied));
        assert_eq!(
            unreadable.text(path, true),
            format!(
                "meiga could not read C:\\Users\\ana\\AppData\\Local\\meiga\\session.toml: \
                 permission denied\n\nIt {left}"
            )
        );
        // Only a file that went to its copy takes the session of the window.
        assert!(broken.saves());
        for trouble in [kept, Trouble::Newer(3), unreadable] {
            assert!(!trouble.saves(), "{trouble:?}");
        }
    }

    #[test]
    fn a_file_of_its_own_takes_the_place_of_the_old_one() {
        let folder = folder("write");
        let path = folder.join("meiga").join(saved::FILE);
        // The folder of meiga too, if it is not there.
        write(&path, "one").unwrap();
        assert_eq!(read(&path), "one");
        write(&path, "two").unwrap();
        assert_eq!(read(&path), "two");
        // Nothing else stays.
        assert_eq!(files(&folder.join("meiga")), [saved::FILE]);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_that_cannot_take_the_place_leaves_the_old_one_and_goes() {
        let folder = folder("refused");
        // A folder where the file goes, which a file cannot replace.
        let path = folder.join(saved::FILE);
        fs::create_dir_all(path.join("inside")).unwrap();
        assert!(write(&path, "text").is_err());
        assert!(path.join("inside").is_dir());
        assert_eq!(files(&folder), [saved::FILE]);
        // A folder that cannot be made: there is a file in its place.
        let blocked = folder.join("blocked");
        fs::write(&blocked, "file").unwrap();
        assert!(write(&blocked.join(saved::FILE), "text").is_err());
        assert_eq!(read(&blocked), "file");
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_saver_saves_when_the_clock_says_and_waits_for_it_at_the_end() {
        let folder = folder("saver");
        let path = folder.join("meiga").join(saved::FILE);
        let mut saver = saver_in(&folder);
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // The first change says when the save is due; the next ones, nothing.
        assert_eq!(saver.due(), None);
        assert_eq!(saver.changed(at(0)), Some(at(2_000)));
        assert_eq!(saver.changed(at(500)), None);
        assert_eq!(saver.due(), Some(at(2_000)));
        assert!(!saver.take(at(1_999)));
        assert!(saver.take(at(2_000)));
        assert_eq!(saver.due(), None);
        saver.save(&session("cmd"));
        saver.finish();
        assert_eq!(read(&path), session("cmd").to_toml());
        // The same text is not written again: the file that someone changed
        // meanwhile stays.
        fs::write(&path, "changed").unwrap();
        saver.save(&session("cmd"));
        saver.finish();
        assert_eq!(read(&path), "changed");
        // Another one is, by a new thread.
        saver.save(&session("pwsh"));
        saver.finish();
        assert_eq!(read(&path), session("pwsh").to_toml());
        // Several texts at once: the last one stays.
        for profile in ["a", "b", "c"] {
            saver.save(&session(profile));
        }
        drop(saver);
        assert_eq!(read(&path), session("c").to_toml());
        assert_eq!(files(&folder.join("meiga")), [saved::FILE]);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn once_stopped_the_saver_saves_nothing_more() {
        let folder = folder("stopped");
        let path = folder.join("meiga").join(saved::FILE);
        let mut saver = saver_in(&folder);
        let now = Instant::now();
        assert_eq!(saver.changed(now), Some(now + Clock::DELAY));
        saver.stop(Some(&session("last")));
        assert_eq!(saver.due(), None);
        assert_eq!(saver.changed(now), None);
        assert!(!saver.take(now + Clock::DELAY));
        saver.save(&session("after"));
        saver.stop(Some(&session("again")));
        drop(saver);
        assert_eq!(read(&path), session("last").to_toml());
        // Without a last text, nothing is written.
        let mut saver = saver_in(&folder);
        fs::remove_file(&path).unwrap();
        saver.stop(None);
        drop(saver);
        assert!(!path.exists());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_saver_saves_again_once_the_end_of_the_session_is_cancelled() {
        let folder = folder("resumed");
        let path = folder.join("meiga").join(saved::FILE);
        let mut saver = saver_in(&folder);
        let now = Instant::now();
        saver.stop(Some(&session("asked")));
        saver.finish();
        assert_eq!(read(&path), session("asked").to_toml());
        // Something may have changed meanwhile: the save is due again.
        assert_eq!(saver.resume(now), Some(now + Clock::DELAY));
        assert_eq!(saver.due(), Some(now + Clock::DELAY));
        assert!(saver.take(now + Clock::DELAY));
        // The same text as before is not written again.
        fs::write(&path, "changed").unwrap();
        saver.save(&session("asked"));
        saver.finish();
        assert_eq!(read(&path), "changed");
        saver.save(&session("later"));
        drop(saver);
        assert_eq!(read(&path), session("later").to_toml());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_change_before_the_stop_does_not_hide_the_save_after_the_resume() {
        let folder = folder("pending");
        let path = folder.join("meiga").join(saved::FILE);
        let mut saver = saver_in(&folder);
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // A change, and then the end of the session of the user, before the
        // save was due: the window gives the last text.
        assert_eq!(saver.changed(at(0)), Some(at(2_000)));
        saver.stop(Some(&session("asked")));
        assert!(!saver.take(at(2_000)));
        saver.finish();
        assert_eq!(read(&path), session("asked").to_toml());
        // The end was cancelled later: the save is due 2 s after the resume,
        // and the window has to wake up then.
        assert_eq!(saver.resume(at(5_000)), Some(at(7_000)));
        assert_eq!(saver.due(), Some(at(7_000)));
        assert!(!saver.take(at(6_999)));
        assert!(saver.take(at(7_000)));
        saver.save(&session("resumed"));
        drop(saver);
        assert_eq!(read(&path), session("resumed").to_toml());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn of_the_texts_that_came_meanwhile_only_the_last_one_is_written() {
        let (texts, received) = mpsc::channel();
        let mut chosen = latest(&received);
        for text in ["a", "b", "c"] {
            texts.send(text.to_owned()).unwrap();
        }
        assert_eq!(chosen.next().as_deref(), Some("c"));
        texts.send("d".to_owned()).unwrap();
        assert_eq!(chosen.next().as_deref(), Some("d"));
        // Once the window sends no more, the thread ends.
        drop(texts);
        assert_eq!(chosen.next(), None);
    }

    #[test]
    fn without_a_folder_nothing_is_saved() {
        let mut saver = Saver::new(None);
        assert_eq!(saver.changed(Instant::now()), None);
        assert_eq!(saver.due(), None);
        saver.save(&session("cmd"));
        saver.stop(Some(&session("cmd")));
        assert!(saver.writer.is_none());
    }
}
