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

use std::fs::{self, File};
use std::io::{self, Write};
use std::iter;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use meiga_core::saved::{self, Clock, Session};

/// What saves the session of the window.
pub struct Saver {
    /// `%LOCALAPPDATA%\meiga\session.toml`, or `None` without a folder of the
    /// local data of the user: then nothing is saved.
    path: Option<PathBuf>,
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
    /// What saves the session in the folder of meiga in `local`, the folder
    /// of the local data of the user, as `C:\Users\ana\AppData\Local`, if it
    /// is a whole path; without it, nothing is saved.
    pub fn new(local: Option<&str>) -> Self {
        let path = local
            .map(Path::new)
            .filter(|local| local.is_absolute())
            .map(|local| local.join("meiga").join(saved::FILE));
        Self {
            path,
            clock: Clock::default(),
            last: None,
            writer: None,
            stopped: false,
        }
    }

    /// Something may have changed at `now`. Returns when the save is due, if
    /// it was not due before: the window has to wake up then.
    pub fn changed(&mut self, now: Instant) -> Option<Instant> {
        if self.stopped || self.path.is_none() {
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
        let Some(path) = &self.path else {
            return;
        };
        if self.last.as_ref() == Some(&text) {
            return;
        }
        if self.writer.is_none() {
            self.writer = Writer::start(path.clone());
        }
        if let Some(writer) = &self.writer
            && writer.texts.send(text.clone()).is_ok()
        {
            self.last = Some(text);
        }
    }
}

impl Drop for Saver {
    /// meiga waits for the last text before it ends.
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
                maximized: false,
            },
            groups: Vec::new(),
            tabs: vec![Tab {
                program: Program::Profile(profile.to_owned()),
                name: None,
                folder: None,
                group: None,
            }],
            active: Some(0),
        }
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn the_session_goes_in_the_folder_of_meiga_in_the_local_data() {
        let saver = Saver::new(Some(r"C:\Users\ana\AppData\Local"));
        assert_eq!(
            saver.path.as_deref(),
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
            assert_eq!(Saver::new(local).path, None, "{local:?}");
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
        let mut saver = Saver::new(folder.to_str());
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
        let mut saver = Saver::new(folder.to_str());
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
        let mut saver = Saver::new(folder.to_str());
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
        let mut saver = Saver::new(folder.to_str());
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
        let mut saver = Saver::new(folder.to_str());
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
