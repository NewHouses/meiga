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
//! Since subphase 7.3, the one that takes the file deletes first the files
//! of their own that a meiga that ended abruptly left next to it: only it
//! writes them (ADR 0051).

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::iter;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use meiga_core::config::MAX_SIZE;
use meiga_core::saved::{self, Clock, Session};
use meiga_win::lock::Lock;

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

    /// The session in the file, if meiga can read it: `None` without the
    /// file, or with a problem in it, as another version or more than 1 MiB
    /// (ADR 0050). Then the window opens as without one, and its first save
    /// writes over it.
    pub fn read(&self) -> Option<Session> {
        let mut bytes = Vec::new();
        File::open(&self.path)
            .ok()?
            .take(MAX_SIZE as u64 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        saved::parse(&bytes).ok()
    }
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

/// Whether `text` is a number in decimal digits, without a sign.
fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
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

/// Writes `text` at `path` through a file of its own next to it, with the
/// identifier of the process of meiga in its name, which goes to the disk
/// and then takes the place of `path`. If it cannot, `path` stays as it was,
/// and the file of its own goes.
fn write(path: &Path, text: &str) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(folder)?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", process::id()));
    let temporary = PathBuf::from(temporary);
    let result = write_new(&temporary, text).and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Writes `text` in a new file at `path`, and takes it to the disk
/// (`FlushFileBuffers`), so that it is whole before it takes the place of
/// the old one.
fn write_new(path: &Path, text: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use meiga_core::saved::{Placement, Program, Tab};

    use super::*;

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
        let path = folder.join("meiga").join(saved::FILE);
        let file = SessionFile::take(folder.to_str()).unwrap();
        // Without the file, none.
        assert_eq!(file.read(), None);
        fs::create_dir_all(folder.join("meiga")).unwrap();
        fs::write(&path, session("cmd").to_toml()).unwrap();
        assert_eq!(file.read(), Some(session("cmd")));
        // With a problem, as a later version, none.
        let other = session("cmd")
            .to_toml()
            .replace("version = 2", "version = 3");
        fs::write(&path, other).unwrap();
        assert_eq!(file.read(), None);
        // 1 MiB, whose last byte counts, with blank lines before the text.
        let text = session("pwsh").to_toml();
        let text = text.trim_end();
        let mut large = vec![b'\n'; MAX_SIZE - text.len()];
        large.extend_from_slice(text.as_bytes());
        fs::write(&path, &large).unwrap();
        assert_eq!(file.read(), Some(session("pwsh")));
        // A byte more is too much.
        large.push(b'\n');
        fs::write(&path, &large).unwrap();
        assert_eq!(file.read(), None);
        // A folder in its place.
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert_eq!(file.read(), None);
        drop(file);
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
