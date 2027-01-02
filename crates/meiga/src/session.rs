//! The session of a tab: the program that runs in a pseudoconsole, the
//! reader thread that gives its output to the terminal of the tab, and what
//! that thread shares with the window. The writer thread of the session
//! creates the pseudoconsole and the program, so the window never waits for
//! Windows to create them (ADR 0028): if the program cannot start, the
//! reader tells it, as the end of a program.

use std::fmt;
use std::io;
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use meiga_core::color::Palette;
use meiga_core::config::CloseOnExit;
use meiga_core::environment::Environment;
use meiga_core::geometry::GridSize;
use meiga_core::language;
use meiga_core::model::TabId;
use meiga_core::phrase;
use meiga_core::profile::Launch;
use meiga_core::prompt::Shell;
use meiga_core::shell;
use meiga_core::term::{Changes, Folder, IntegratedShell, Mark, Modes, Terminal, Work};
use meiga_core::wsl::Distribution;
use meiga_win::conpty::{self, Command, Input, Output, Pty};
use meiga_win::window::Waker;
use meiga_win::{Error, HWND};

use crate::explorer::Cannot;

/// The window warns of a bell at most once in this time, whatever the tabs
/// that ring it, as Windows Terminal does in each pane
/// (`TerminalWarningBellInterval`); and the reader of a tab drops the bells
/// within it after the last one that it kept (subphase 8.4).
pub const BELL_INTERVAL: Duration = Duration::from_secs(1);

/// `ERROR_DIRECTORY`: the error of Windows when the folder where a program
/// starts is not there, or is not a folder.
const ERROR_DIRECTORY: i32 = 267;

/// The shell of a tab at its prompt, as the explorer writes to it
/// ([`Shared::at_prompt`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtPrompt {
    pub shell: Shell,
    /// Its command line is as the shell left it, empty
    /// ([`Terminal::prompt_untouched`]).
    pub untouched: bool,
    /// How many prompts it ended: one more says that a new one came.
    pub prompts: u64,
    /// The modes of the terminal, with which meiga writes the keys and the
    /// text.
    pub modes: Modes,
}

impl AtPrompt {
    /// Whether a new prompt came after `prompts`, the ones that the shell
    /// had ended, and its command line is untouched: as the command that
    /// waits after Ctrl+C needs to go (subphase 5.5, ADR 0041). Not at the
    /// same prompt, also while the shell has not taken Ctrl+C yet.
    pub const fn new_after(&self, prompts: u64) -> bool {
        self.prompts > prompts && self.untouched
    }
}

/// What the reader thread of the session and the window share, behind a
/// mutex: the terminal, and what the window has been woken up for.
///
/// The reader wakes the window up only if it was not already woken up for
/// the same thing (ADR 0005): for the screen, until the window copies it;
/// for the title and for the clipboard, until the window takes them; for
/// the bell, until the tab is hidden again (ADR 0025), and, for how the
/// bell warns, until the window takes it, and at most once in
/// [`BELL_INTERVAL`], which drops the bells in between (subphase 8.4); and
/// for a synchronized update, until the window knows when it ends. While
/// the window is minimized, or the tab is hidden, the window does not copy
/// the screen, so the output does not wake it up again, except to end a
/// synchronized update in time, and for the title, which the tab bar shows
/// for every tab (ADR 0020), for the folder, which a tab shows while its
/// program gives no title (ADR 0036), and for its work, whose spinner the
/// tab shows (ADR 0068): the window takes the three. When a tab is hidden,
/// the window forgets the screen and the bell, so the first output and the
/// first bell after it wake it up, once: its tab tells them (ADR 0025). What
/// a hidden tab copied to the clipboard waits until the tab is shown, and is
/// dropped then (ADR 0019), also in a synchronized update that its program
/// has not ended yet (ADR 0020). The end of the program, or the failure of a
/// program that could not start, always wakes the window up, once (ADR
/// 0024 and ADR 0028).
pub struct Shared {
    pub terminal: Terminal,
    /// The screen may have changed since the window last copied it or, for
    /// a hidden tab, since it was hidden.
    pub screen_changed: bool,
    /// The title changed since the window last took it.
    pub title_changed: bool,
    /// The shell gave another folder since the window last took it.
    pub folder_changed: bool,
    /// What says whether the tab works changed since the window last asked
    /// with [`Shared::take_work`]: what its programs tell of their work, or
    /// the marks and the title of its shell (ADR 0068).
    pub work_changed: bool,
    /// The program copied text to the clipboard (OSC 52) since the window
    /// last took it.
    pub clipboard_changed: bool,
    /// The program rang the bell since its tab was last hidden, or since it
    /// started.
    pub bell_rang: bool,
    /// The program rang a bell that the window did not take yet with
    /// [`Shared::take_bell`], and that it warns of as `bell` of
    /// `config.toml` says, for each tab (subphase 8.4).
    rung: bool,
    /// When the last bell that the tab kept rang: the ones within
    /// [`BELL_INTERVAL`] after it are dropped (subphase 8.4).
    bell_woke_at: Option<Instant>,
    /// Which tabs close when their program ends, as `close_on_exit` of
    /// `config.toml` says now (subphase 8.4).
    pub close_on_exit: CloseOnExit,
    /// The window knows when the synchronized update that the program has
    /// open ends, and ends it then, even while it is minimized.
    sync_noted: bool,
    /// The program ended, or could not start, and the window has not taken
    /// it yet.
    exit: Option<End>,
    /// The program ended, or could not start: its shell runs no command,
    /// also once the window took the end.
    ended: bool,
}

/// How the program of a session ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// With this exit code.
    Code(u32),
    /// It was still running some seconds after ConPTY closed its output,
    /// which only happens if ConPTY itself fails.
    Unknown,
    /// It could not start: the writer of the session could not create the
    /// pseudoconsole or the program (ADR 0028).
    NotStarted,
}

impl Exit {
    /// Whether it is a clean end: only the exit code 0, as in Windows
    /// Terminal (ADR 0024). An end without an exit code, or a program that
    /// could not start, is not one.
    pub const fn is_clean(self) -> bool {
        matches!(self, Self::Code(0))
    }

    /// Whether it closes its tab with `close_on_exit`, as `closeOnExit` of
    /// Windows Terminal: a clean end, with `graceful`; any end, with
    /// `always`; none, with `never` (subphase 8.4). A program that could not
    /// start never does: its tab tells why.
    pub const fn closes(self, close_on_exit: CloseOnExit) -> bool {
        match close_on_exit {
            CloseOnExit::Graceful => self.is_clean(),
            CloseOnExit::Always => !matches!(self, Self::NotStarted),
            CloseOnExit::Never => false,
        }
    }
}

/// The end of the program of a session, as the window takes it: how it
/// ended, and whether its tab closes, as `close_on_exit` said then
/// (subphase 8.4). A tab that stays shows how it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End {
    pub exit: Exit,
    pub closes: bool,
}

/// A folder that the window takes from the shell of a tab (ADR 0036).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFolder {
    /// The last folder of this computer that the shell gave.
    pub folder: Folder,
    /// The path of the first folder of OSC 7 that the shell gave, where it
    /// started: for a `wsl.exe` that starts in the home folder of Linux,
    /// that one, also if the shell gave others before the window took any.
    pub first_path: Option<String>,
    /// The distribution of WSL that the last mark B of the shell said, where
    /// its folders of Linux are (ADR 0042).
    pub distribution: Option<Distribution>,
}

impl Shared {
    pub const fn new(terminal: Terminal) -> Self {
        Self {
            terminal,
            screen_changed: false,
            title_changed: false,
            folder_changed: false,
            work_changed: false,
            clipboard_changed: false,
            bell_rang: false,
            rung: false,
            bell_woke_at: None,
            close_on_exit: CloseOnExit::Graceful,
            sync_noted: false,
            exit: None,
            ended: false,
        }
    }

    /// Notes that the terminal read output, with `changes`, and says whether
    /// the window has to be woken up for it.
    pub fn note(&mut self, changes: Changes) -> bool {
        let screen = !mem::replace(&mut self.screen_changed, true);
        let others = self.note_others(changes);
        // Until the update ends, the terminal keeps what the program writes,
        // its questions too: the window has to end it in time, even if it
        // does not copy the screen.
        let sync =
            self.terminal.sync_deadline().is_some() && !mem::replace(&mut self.sync_noted, true);
        screen || others || sync
    }

    /// Notes the changes of the title, of the folder, of the work, of the
    /// clipboard and the bell, and says whether the window has to be woken up
    /// for them.
    fn note_others(&mut self, changes: Changes) -> bool {
        let title = changes.title && !mem::replace(&mut self.title_changed, true);
        let folder = changes.folder && !mem::replace(&mut self.folder_changed, true);
        // What a program tells, or else whether the shell runs a command,
        // which its marks say, and in cmd its title.
        let work = (changes.work || changes.shell || changes.title)
            && !mem::replace(&mut self.work_changed, true);
        let clipboard = changes.clipboard && !mem::replace(&mut self.clipboard_changed, true);
        let bell = changes.bell && !mem::replace(&mut self.bell_rang, true);
        let rung = changes.bell && self.ring(Instant::now());
        title || folder || work || clipboard || bell || rung
    }

    /// Notes a bell at `now`, for the window to warn as `bell` of
    /// `config.toml` says, and says whether it wakes the window up for it.
    /// A bell within [`BELL_INTERVAL`] after the last one that the tab kept
    /// is dropped, as Windows Terminal drops the ones within a second after
    /// the one that it warns of (subphase 8.4): no warning comes later. Nor
    /// does a bell wake the window up while it did not take the last one
    /// yet: it warns of them once.
    fn ring(&mut self, now: Instant) -> bool {
        if self.rung
            || self
                .bell_woke_at
                .is_some_and(|at| now.saturating_duration_since(at) < BELL_INTERVAL)
        {
            return false;
        }
        self.rung = true;
        self.bell_woke_at = Some(now);
        true
    }

    /// Whether the program rang a bell that the window did not take yet
    /// (subphase 8.4). From now on, its next bell wakes the window up again,
    /// once a second has passed since the last one did.
    pub fn take_bell(&mut self) -> bool {
        mem::take(&mut self.rung)
    }

    /// As if a second had passed since the last bell that the tab kept: the
    /// next one wakes the window up again.
    #[cfg(test)]
    pub fn let_a_second_pass(&mut self) {
        self.bell_woke_at = self
            .bell_woke_at
            .and_then(|at| at.checked_sub(BELL_INTERVAL));
    }

    /// Ends the synchronized update that the program has open if its time is
    /// up at `now`, as [`Shared::end_sync`] does. Returns when the update
    /// that is still open ends, which the window knows from now on.
    pub fn end_late_sync(&mut self, now: Instant, answers: &mut Vec<u8>) -> Option<Instant> {
        if self
            .terminal
            .sync_deadline()
            .is_some_and(|deadline| deadline <= now)
        {
            self.end_sync(answers);
        }
        let deadline = self.terminal.sync_deadline();
        self.sync_noted = deadline.is_some();
        deadline
    }

    /// Ends the synchronized update that the program has open, if it has
    /// one: what it wrote meanwhile is shown as it is, and its answers go to
    /// `answers`. A title, or text for the clipboard, that it gave meanwhile
    /// waits for the window to take it, and a bell that it rang meanwhile
    /// is noted for its tab (ADR 0025), without waking the window up: the
    /// window is the one that ends the update, or the end of the program,
    /// which wakes it up anyway. None is left open, so the next one that the
    /// program leaves open wakes the window up again.
    pub fn end_sync(&mut self, answers: &mut Vec<u8>) {
        if self.terminal.sync_deadline().is_some() {
            let changes = self.terminal.end_sync();
            if changes.responses {
                self.terminal.take_responses(answers);
            }
            self.note_others(changes);
        }
        self.sync_noted = false;
    }

    /// The terminal takes the colours of `theme`, and keeps the ones that
    /// its program changed (subphase 8.4). If they are others, and the
    /// program wants to know whether the theme is dark or light, that goes
    /// to `answers` (ADR 0067).
    pub fn set_theme(&mut self, theme: &Palette, answers: &mut Vec<u8>) {
        if self.terminal.set_theme(theme.clone()).responses {
            self.terminal.take_responses(answers);
        }
    }

    /// Takes the title of the terminal into `title`, if it changed since the
    /// window last took it. Returns whether it is another one.
    pub fn take_title(&mut self, title: &mut Option<String>) -> bool {
        mem::take(&mut self.title_changed) && store_title(title, self.terminal.title())
    }

    /// The last folder that the shell gave, if it gave another one than
    /// `current`, the one of the tab, or its bash said another distribution
    /// of WSL than `distribution`, the one of the tab (ADR 0042), since the
    /// window last took it, and it is one of this computer (ADR 0036): a
    /// folder of another one, as in a session of SSH, is not taken. With it,
    /// where the shell started, and its distribution.
    pub fn take_folder(
        &mut self,
        current: Option<&Folder>,
        distribution: Option<&Distribution>,
    ) -> Option<NewFolder> {
        if !mem::take(&mut self.folder_changed) {
            return None;
        }
        let shell = self.terminal.shell();
        shell
            .local_folder()
            .filter(|&new| current != Some(new) || distribution != shell.distribution())
            .map(|folder| NewFolder {
                folder: folder.clone(),
                first_path: shell.first_path().map(str::to_owned),
                distribution: shell.distribution().cloned(),
            })
    }

    /// Whether the shell of `command`, the program of the tab, runs a
    /// command (ADR 0036): from C, the start of its output, until D, its
    /// end; or, in cmd, which writes neither, unless its title is its own
    /// ([`Shared::cmd_title_is_own`], ADR 0041): after a B of cmd, in any
    /// tab, as a cmd inside another shell, and in a tab of cmd, after a mark
    /// that says no shell. After a B of PowerShell or bash, which say with C
    /// when a command runs, none, also inside a cmd. A shell that never
    /// wrote a mark has no shell integration: meiga does not know it. A
    /// program that ended runs none, also once the window took its end, as
    /// a hidden tab does before the wake-up of the end acts on it.
    pub fn runs_command(&self, command: &str) -> bool {
        if self.ended {
            return false;
        }
        match self.terminal.shell().mark() {
            None => false,
            Some(Mark::Output) => true,
            Some(Mark::Command(Some(IntegratedShell::Cmd))) => !self.cmd_title_is_own(command),
            Some(Mark::Command(Some(_))) => false,
            Some(_) => shell::is_cmd(command) && !self.cmd_title_is_own(command),
        }
    }

    /// Whether something works in the tab, whose program is `command`, for
    /// the tab to tell it (ADR 0068): while its programs say that they work,
    /// or, if they say nothing, while its shell runs a command, unless it
    /// waits for the user ([`Terminal::work`]). [`Self::runs_command`] takes
    /// for a command any title of cmd but its own, also the one that its
    /// command `title` gave it, which it has at its prompt too: here, only
    /// one that came after the prompt.
    pub fn works(&self, command: &str) -> bool {
        match self.terminal.work() {
            _ if self.ended => false,
            Work::Working => true,
            Work::Resting => false,
            Work::Unknown => {
                self.runs_command(command)
                    && (self.terminal.shell().mark() == Some(Mark::Output)
                        || self.terminal.retitled())
            }
        }
    }

    /// Whether something works in the tab, whose program is `command`, as
    /// [`Self::works`] says, if what says it changed since the window last
    /// asked.
    pub fn take_work(&mut self, command: &str) -> Option<bool> {
        mem::take(&mut self.work_changed).then(|| self.works(command))
    }

    /// Whether the title of a cmd in the tab of `command` is its own, which
    /// says that it runs no command (ADR 0041): the path of the program of
    /// the tab alone, as cmd gives it again after each command, or the one
    /// of its console when it started, which is the same, while it gave
    /// none, as the ConPTY does not send it. While it runs a command, cmd
    /// writes it after that path, also as a cmd inside another shell, and a
    /// program can give another title, as node does, also an empty one.
    fn cmd_title_is_own(&self, command: &str) -> bool {
        match self.terminal.title() {
            Some(title) => shell::program_title(title, command) == Some(""),
            None => !self.terminal.gave_title(),
        }
    }

    /// Takes the text that the program copied to the clipboard (OSC 52), if
    /// it copied some since the window last took it.
    pub fn take_clipboard(&mut self) -> Option<String> {
        mem::take(&mut self.clipboard_changed)
            .then(|| self.terminal.take_clipboard())
            .flatten()
    }

    /// The shell of `command`, the program of the tab, at its prompt, for
    /// the explorer to write to it (subphase 5.5, ADR 0041): the last mark
    /// that it wrote is B, the end of a prompt, which says the shell whose
    /// integration of meiga wrote it, and, for bash, its distribution of WSL
    /// (ADR 0042), and meiga knows how to write to it ([`Shell::at`]).
    /// Otherwise, why it cannot: its program ended, a program uses the
    /// alternate screen, a command runs, the shell never wrote a mark, or a
    /// B that says no shell, or shows its prompt or ended a command, which
    /// is not the prompt yet, or it is one that meiga does not know.
    pub fn at_prompt(&self, command: &str) -> Result<AtPrompt, Cannot> {
        if self.ended {
            return Err(Cannot::Ended);
        }
        let modes = self.terminal.modes();
        if modes.alt_screen {
            return Err(Cannot::FullScreen);
        }
        if self.runs_command(command) {
            return Err(Cannot::Running);
        }
        let shell = self.terminal.shell();
        let integration = match shell.mark() {
            None | Some(Mark::Command(None)) => return Err(Cannot::Shell),
            Some(Mark::Command(Some(integration))) => integration,
            Some(_) => return Err(Cannot::NotReady),
        };
        let kind = Shell::at(integration, shell.distribution()).ok_or(Cannot::Shell)?;
        Ok(AtPrompt {
            shell: kind,
            untouched: self.terminal.prompt_untouched(),
            prompts: shell.prompts(),
            modes,
        })
    }

    /// Notes that the program ended with `exit_code`, or without one, which
    /// the window takes with [`Shared::take_exit`], and whether its tab
    /// closes, as `close_on_exit` says now. If it does not, the terminal
    /// shows how it ended, and what the user can do then (ADR 0024); a tab
    /// that closes shows nothing.
    fn end(&mut self, exit_code: Option<u32>) {
        let exit = exit_code.map_or(Exit::Unknown, Exit::Code);
        let closes = exit.closes(self.close_on_exit);
        if !closes {
            self.tell(&exit_line(exit_code));
        }
        self.exit = Some(End { exit, closes });
        self.ended = true;
    }

    /// Notes that the program could not start, which the window takes with
    /// [`Shared::take_exit`], as an end that does not close its tab: the
    /// terminal shows `failure`, why, and what the user can do then (ADR
    /// 0024 and ADR 0028).
    fn fail(&mut self, failure: &str) {
        self.tell(failure);
        self.exit = Some(End {
            exit: Exit::NotStarted,
            closes: false,
        });
        self.ended = true;
    }

    /// Shows `failure`, why the program of the tab could not start, and
    /// what the user can do then, when the session tells it at once,
    /// without a reader: the tab knows it already.
    pub fn not_started(&mut self, failure: &str) {
        self.tell(failure);
        self.ended = true;
    }

    /// Shows `line`, how the program ended or why it could not start, as
    /// [`ending`] says, in a row of its own, also when the view shows the
    /// history, below what the program left in a synchronized update, which
    /// the terminal shows first. The program has ended: its answers are
    /// dropped.
    fn tell(&mut self, line: &str) {
        self.end_sync(&mut Vec::new());
        let new_line = !self.terminal.at_empty_row_start();
        let changes = self.terminal.feed(ending(line, new_line).as_bytes());
        self.note(changes);
    }

    /// How the program ended, and whether its tab closes, if it ended since
    /// the window last took it.
    pub fn take_exit(&mut self) -> Option<End> {
        self.exit.take()
    }

    /// Leaves the terminal as a new program expects it, for the session
    /// that starts again in its tab, as [`Terminal::restart`] says. The
    /// title, the folder, the work, the text for the clipboard and the end
    /// that the last program gave, and that the window did not take, are
    /// dropped. The window forgets the screen and the bell too, as when the
    /// tab is hidden: it copies the whole screen when it shows the tab, at
    /// once if the tab is shown, and the first output and the first bell of
    /// the new program wake it up, once, also while the tab is hidden, so
    /// that its tab tells them (ADR 0025).
    pub fn restart(&mut self) {
        self.terminal.restart();
        self.screen_changed = false;
        self.title_changed = false;
        self.folder_changed = false;
        self.work_changed = false;
        self.clipboard_changed = false;
        self.bell_rang = false;
        self.rung = false;
        self.bell_woke_at = None;
        self.sync_noted = false;
        self.exit = None;
        self.ended = false;
    }
}

/// Puts `new` in `title`, in the same memory if it can. Returns whether it
/// is another one.
pub fn store_title(title: &mut Option<String>, new: Option<&str>) -> bool {
    if title.as_deref() == new {
        return false;
    }
    match new {
        Some(new) => {
            let title = title.get_or_insert_with(String::new);
            title.clear();
            title.push_str(new);
        }
        None => *title = None,
    }
    true
}

/// Locks what the reader thread and the window share. Neither of them
/// leaves it half changed if it panics: the window can still show it.
pub fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the reader thread of a session wakes up: the window, with the tab of
/// the session.
pub trait Wake: Clone + Send + 'static {
    fn wake(&self, tab: TabId);

    /// The window that it wakes up, which owns the windows of the consoles
    /// of its sessions (subphase 8.5), if it has one.
    fn window(&self) -> Option<HWND> {
        None
    }
}

impl Wake for Waker {
    fn wake(&self, tab: TabId) {
        Waker::wake(self, tab.get());
    }

    fn window(&self) -> Option<HWND> {
        Some(Waker::window(self))
    }
}

/// Runs what `launch` says in a session of `size`, with the variables of
/// `environment`, an environment block, and the `PROMPT` of `launch`, if it
/// has one (ADR 0034), and gives its output to the terminal of `shared`.
/// Its reader thread wakes `waker` up with the identifier of the tab of the
/// session, `tab`.
///
/// It returns at once: the writer thread of the session creates the
/// pseudoconsole and the program, in the ConPTY next to meiga or else in
/// the one of Windows, which the first writer loads (ADR 0028). If the
/// program cannot start, the reader tells it, as the end of a program, and
/// the terminal shows why: which program, in which folder, and why. Only
/// when the session itself cannot start, for example because Windows cannot
/// give it its threads, it returns that, which the terminal shows with
/// [`Shared::not_started`].
pub fn start<W: Wake>(
    launch: &Launch,
    environment: &[u16],
    size: GridSize,
    shared: &Arc<Mutex<Shared>>,
    waker: &W,
    tab: TabId,
) -> Result<Pty, String> {
    let reader = Reader {
        shared: Arc::clone(shared),
        waker: waker.clone(),
        tab,
        answers: Vec::new(),
        launch: launch.clone(),
    };
    let line = launch.line();
    let with_prompt = launch.prompt.as_deref().map(|prompt| {
        let mut variables = Environment::from_block(environment);
        variables.set(shell::PROMPT, prompt);
        variables.block()
    });
    let command = Command {
        line: &line,
        folder: launch.folder.as_deref(),
        preferred: launch.preferred.as_deref(),
        environment: Some(with_prompt.as_deref().unwrap_or(environment)),
        owner: waker.window(),
    };
    conpty::spawn(&command, size, reader).map_err(|error| failure(launch, &error))
}

/// Why `launch` could not start, because of `error`, as the terminal shows
/// it.
fn failure(launch: &Launch, error: &Error) -> String {
    start_error(
        launch,
        error,
        error.os_error().and_then(io::Error::raw_os_error),
    )
}

/// Why `launch` could not start: which program, in which folder, and
/// `error`, whose code of Windows is `code`. When the folder is not there,
/// a second line says so, as Windows Terminal does. The folder is the
/// preferred one of `launch`, if it has one, unless the writer fell back
/// to its own, which the reader learns first (ADR 0036), and otherwise its
/// own.
fn start_error(launch: &Launch, error: &dyn fmt::Display, code: Option<i32>) -> String {
    let command = &launch.command;
    match launch.preferred.as_ref().or(launch.folder.as_ref()) {
        Some(folder) if code == Some(ERROR_DIRECTORY) => phrase!(
            "[could not start `{command}` in `{folder}`: {error}]\r\n\
             Could not access starting directory \"{folder}\"",
            "[non se puido arrancar `{command}` en `{folder}`: {error}]\r\nNon se puido acceder ao cartafol inicial \"{folder}\""
        ),
        Some(folder) => phrase!(
            "[could not start `{command}` in `{folder}`: {error}]",
            "[non se puido arrancar `{command}` en `{folder}`: {error}]"
        ),
        None => phrase!(
            "[could not start `{command}`: {error}]",
            "[non se puido arrancar `{command}`: {error}]"
        ),
    }
}

/// What the user can do when the program of a tab ended and its tab stays,
/// or could not start, as Windows Terminal says it.
fn hint() -> &'static str {
    language::pick(
        "You can now close this tab with Ctrl+D, or press Enter to restart.",
        "Agora podes pechar esta tab con Ctrl+D, ou premer Intro para reiniciala.",
    )
}

/// Gives the output of the program to the terminal, on the reader thread of
/// the session, and answers the program.
struct Reader<W> {
    shared: Arc<Mutex<Shared>>,
    waker: W,
    /// The tab of the session, which the window learns with each wake-up.
    tab: TabId,
    /// The answers for the program, kept to avoid an allocation each time.
    answers: Vec<u8>,
    /// What the session runs, which the terminal tells if it cannot start.
    launch: Launch,
}

impl<W: Wake> Output for Reader<W> {
    fn received(&mut self, bytes: &[u8], input: &Input) {
        let wake = {
            let mut shared = lock(&self.shared);
            let changes = shared.terminal.feed(bytes);
            if changes.responses {
                shared.terminal.take_responses(&mut self.answers);
            }
            shared.note(changes)
        };
        // Outside the lock: the window never waits for the input pipe.
        if !self.answers.is_empty() {
            input.write(&self.answers);
            self.answers.clear();
        }
        if wake {
            self.waker.wake(self.tab);
        }
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        lock(&self.shared).end(exit_code);
        // Always, also when the window was already woken up for the screen
        // and did not copy it, as in a hidden tab: it closes the tab, or
        // forgets its session. It is the last thing that this thread does.
        self.waker.wake(self.tab);
    }

    fn failed(&mut self, error: Error) {
        let failure = failure(&self.launch, &error);
        lock(&self.shared).fail(&failure);
        // As at the end of a program: the window forgets the session, and
        // the tab tells it.
        self.waker.wake(self.tab);
    }

    fn fell_back(&mut self) {
        // The program could not start in its own folder either, which the
        // failure tells.
        self.launch.preferred = None;
    }
}

/// The line of the end of a program, as Windows Terminal says it, with its
/// exit code, if it has one.
fn exit_line(exit_code: Option<u32>) -> String {
    match exit_code {
        Some(code) => phrase!(
            "[process exited with code {code} (0x{code:08x})]",
            "[o proceso acabou co código {code} (0x{code:08x})]"
        ),
        None => language::pick("[process exited]", "[o proceso acabou]").to_owned(),
    }
}

/// What the terminal shows when the program ends and its tab stays, or
/// cannot start, as Windows Terminal: `line`, how it ended or why it did not
/// start, in a row of its own if `new_line`, with the default colours and
/// characters, and below it what the user can do then. What the program, or
/// ConPTY, left does not change how it reads. The screen is erased from the
/// row of the line to its end (`ESC [ J`), unlike Windows Terminal: what
/// the program left below the cursor, as a full-screen program that ends at
/// once, does not mix with them, and the insert mode only moves blank
/// cells. The line-drawing characters are turned off, and the wrapping on;
/// and a link that the program left open (OSC 8) ends, unlike Windows
/// Terminal, so the line and the hint are not part of it (subphase 8.5).
/// A scrolling region goes back to the whole screen, between `ESC 7` and
/// `ESC 8`, which keep the cursor where the program left it: below a
/// region, the last row does not scroll, and the hint would cover the line.
/// The cursor is hidden: nothing can be typed any more. The ConPTY does not
/// turn off the mouse nor the bracketed paste of a program that ends: they
/// are turned off, so that the mouse selects text again.
fn ending(line: &str, new_line: bool) -> String {
    const READABLE: &str = "\x1b[0m\x1b(B\x0f\x1b[?7h\x1b]8;;\x1b\\\x1b7\x1b[r\x1b8";
    const RESET: &str = "\x1b[?1000;1002;1003;1005;1006;2004l\x1b[?25l";
    let hint = hint();
    let place = if new_line { "\r\n\x1b[J" } else { "\x1b[J" };
    format!("{READABLE}{place}{line}\r\n{hint}{RESET}")
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use meiga_core::geometry::GridPoint;
    use meiga_core::shell::Integration;
    use meiga_core::term::{CursorShape, Screen, Scroll};
    use meiga_core::theme;

    use super::*;

    #[test]
    fn the_window_is_woken_up_once_until_it_takes_what_changed() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        let title = Changes {
            title: true,
            ..Changes::default()
        };
        assert!(shared.note(Changes::default()));
        assert!(!shared.note(Changes::default()));
        // The title is something else.
        assert!(shared.note(title));
        assert!(!shared.note(title));
        // Once the window copies the screen, the output wakes it up again.
        shared.screen_changed = false;
        assert!(shared.note(title));
        shared.title_changed = false;
        assert!(shared.note(title));
    }

    #[test]
    fn the_window_is_woken_up_once_until_it_asks_whether_the_tab_works() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(20, 2)));
        // The window does not take the screen, nor the title, in this test.
        shared.screen_changed = true;
        shared.title_changed = true;
        assert_eq!(shared.take_work("pwsh"), None);
        // What a program says of its work, a mode that says that it waits,
        // the marks of the shell, and the title, which says in cmd whether it
        // runs a command; not the output.
        for output in [
            &b"\x1b]7501;state=working\x07"[..],
            b"\x1b]7501;state=clear\x07",
            b"\x1b[?1049h",
            b"\x1b]133;A\x07",
            b"\x1b]133;C\x07",
            b"\x1b]0;npm run dev\x07",
        ] {
            let changes = shared.terminal.feed(output);
            assert!(shared.note(changes), "{output:?}");
            assert!(!shared.note(changes), "{output:?}");
            assert!(shared.take_work("pwsh").is_some(), "{output:?}");
            assert_eq!(shared.take_work("pwsh"), None, "{output:?}");
            let changes = shared.terminal.feed(b"x");
            assert!(!shared.note(changes), "{output:?}");
        }
        // A new program forgets what the last one said, and the window did
        // not take.
        let changes = shared.terminal.feed(b"\x1b]7501;state=working\x07");
        assert!(shared.note(changes));
        shared.restart();
        assert_eq!(shared.take_work("pwsh"), None);
        assert!(!shared.works("pwsh"));
    }

    #[test]
    fn the_window_takes_the_folders_of_this_computer_once_they_change() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(20, 2)));
        // The window does not copy the screen, nor asks whether the tab
        // works, in this test.
        shared.screen_changed = true;
        shared.work_changed = true;
        assert_eq!(shared.take_folder(None, None), None);
        let taken = |folder: &Folder, first_path: Option<&str>| {
            Some(NewFolder {
                folder: folder.clone(),
                first_path: first_path.map(str::to_owned),
                distribution: None,
            })
        };
        // Another folder wakes the window up, once, until it takes it; a
        // mark does not.
        let changes = shared.terminal.feed(b"\x1b]133;A\x07");
        assert!(!shared.note(changes));
        let changes = shared.terminal.feed(b"\x1b]9;9;C:\\x\x07");
        assert!(shared.note(changes));
        let changes = shared.terminal.feed(b"\x1b]9;9;C:\\y\x07");
        assert!(!shared.note(changes));
        let windows = Folder::Windows("C:\\y".to_owned());
        assert_eq!(shared.take_folder(None, None), taken(&windows, None));
        assert_eq!(shared.take_folder(None, None), None);
        // The one of the tab again is no other one.
        let changes = shared
            .terminal
            .feed(b"\x1b]9;9;C:\\z\x07\x1b]9;9;C:\\y\x07");
        assert!(shared.note(changes));
        assert_eq!(shared.take_folder(Some(&windows), None), None);
        // A folder of another computer, as after ssh, wakes it up, but the
        // window does not take it. Where the shell started is its first
        // folder of OSC 7, also if another one came before the window took
        // it.
        let src = Folder::Url {
            host: "ana-pc".to_owned(),
            path: "/home/ana/src".to_owned(),
        };
        let changes = shared
            .terminal
            .feed(b"\x1b]7;file://ana-pc/home/ana\x07\x1b]7;file://ana-pc/home/ana/src\x07");
        assert!(shared.note(changes));
        assert_eq!(
            shared.take_folder(Some(&windows), None),
            taken(&src, Some("/home/ana"))
        );
        // The distribution of WSL that its B says comes with it: the same
        // folder in another one is another folder (ADR 0042).
        let changes = shared
            .terminal
            .feed(b"\x1b]133;B;meiga=bash;wsl=Ubuntu;mnt=/mnt/\x07");
        assert!(shared.note(changes));
        let ubuntu = Distribution::new("Ubuntu", Some("/mnt/"));
        assert_eq!(
            shared.take_folder(Some(&src), None),
            Some(NewFolder {
                distribution: ubuntu.clone(),
                ..taken(&src, Some("/home/ana")).unwrap()
            })
        );
        let changes = shared
            .terminal
            .feed(b"\x1b]133;B;meiga=bash;wsl=Ubuntu;mnt=/mnt/\x07");
        assert!(!shared.note(changes));
        assert_eq!(shared.take_folder(Some(&src), ubuntu.as_ref()), None);
        let changes = shared.terminal.feed(b"\x1b]7;file://server/srv\x07");
        assert!(shared.note(changes));
        assert_eq!(shared.take_folder(Some(&src), ubuntu.as_ref()), None);
        // A new program forgets what the last one did not take.
        let changes = shared.terminal.feed(b"\x1b]7;file://ana-pc/tmp\x07");
        assert!(shared.note(changes));
        shared.restart();
        assert_eq!(shared.take_folder(Some(&src), None), None);
    }

    #[test]
    fn a_command_runs_from_its_start_to_its_end_and_in_cmd_unless_its_title_is_its_own() {
        const PWSH: &str = "pwsh";
        const CMD: &str = r"C:\WINDOWS\system32\cmd.exe";
        let mut shared = Shared::new(Terminal::new(GridSize::new(40, 2)));
        // Without marks, meiga does not know it, whatever the title says.
        shared
            .terminal
            .feed(b"\x1b]0;C:\\WINDOWS\\system32\\cmd.exe - ping x\x07");
        assert!(!shared.runs_command(CMD));
        for (output, runs) in [
            (&b"\x1b]133;A\x07"[..], false),
            (b"\x1b]133;B;meiga=powershell\x07", false),
            (b"\x1b]133;C\x07", true),
            (b"\x1b]133;D;1\x07", false),
            (b"\x1b]133;C\x07\x1b]133;D\x07", false),
        ] {
            shared.terminal.feed(output);
            assert_eq!(shared.runs_command(PWSH), runs, "{output:?}");
        }
        // cmd, unless its title is its own: not while it says the command
        // after its path, nor with the title of a program or of the user,
        // also an empty one.
        shared
            .terminal
            .feed(b"\x1b]133;A\x07\x1b]133;B;meiga=cmd\x07");
        assert!(shared.runs_command(CMD));
        let titled = |shared: &mut Shared, title: &[u8]| {
            shared
                .terminal
                .feed(&[&b"\x1b]0;"[..], title, &b"\x07"[..]].concat());
        };
        for (title, runs) in [
            (&b"C:\\WINDOWS\\system32\\cmd.exe"[..], false),
            (b"Administrator: C:\\WINDOWS\\system32\\cmd.exe", false),
            (b"npm run dev", true),
            (b"title of the user", true),
            (b"", true),
        ] {
            titled(&mut shared, title);
            assert_eq!(shared.runs_command(CMD), runs, "{title:?}");
        }
        // Also a cmd inside another shell, whose console has the path of
        // the program of the tab as its title.
        for (title, runs) in [
            (&b"C:\\Program Files\\PowerShell\\7\\pwsh.exe"[..], false),
            (
                b"C:\\Program Files\\PowerShell\\7\\pwsh.exe - npm run dev",
                true,
            ),
            (b"npm run dev", true),
        ] {
            titled(&mut shared, title);
            assert_eq!(shared.runs_command(PWSH), runs, "{title:?}");
        }
        // After a B of PowerShell or bash, inside a cmd, their C says it,
        // whatever the title of cmd says; after a B that says no shell, in a
        // tab of cmd, its title.
        titled(&mut shared, b"C:\\WINDOWS\\system32\\cmd.exe - wsl");
        for b in [
            &b"\x1b]133;B;meiga=bash\x07"[..],
            b"\x1b]133;B;meiga=powershell\x07",
        ] {
            shared.terminal.feed(b);
            assert!(!shared.runs_command(CMD), "{b:?}");
        }
        shared.terminal.feed(b"\x1b]133;B\x07");
        assert!(shared.runs_command(CMD));
        assert!(!shared.runs_command(PWSH));
        // The one with which its console started, while it gave none: the
        // ConPTY does not send it.
        let mut fresh = Shared::new(Terminal::new(GridSize::new(40, 2)));
        fresh
            .terminal
            .feed(b"\x1b]133;A\x07\x1b]9;9;\"C:\\x\"\x07C:\\x>\x1b]133;B;meiga=cmd\x07");
        assert!(!fresh.runs_command(CMD));
        // Once the program ended, whatever its shell said last, also once
        // the window took the end.
        shared.terminal.feed(b"\x1b]133;C\x07");
        assert!(shared.runs_command(PWSH));
        shared.end(Some(0));
        assert!(!shared.runs_command(PWSH));
        assert_eq!(shared.take_exit().map(|end| end.exit), Some(Exit::Code(0)));
        assert!(!shared.runs_command(PWSH));
        // A new program can run commands again.
        shared.restart();
        shared.terminal.feed(b"\x1b]133;C\x07");
        assert!(shared.runs_command(PWSH));
    }

    #[test]
    fn a_tab_works_while_its_programs_say_so_or_its_shell_runs_a_command_that_says_nothing() {
        const PWSH: &str = "pwsh";
        const CMD: &str = r"C:\WINDOWS\system32\cmd.exe";
        let mut shared = Shared::new(Terminal::new(GridSize::new(40, 2)));
        // Nothing says it.
        assert!(!shared.works(PWSH));
        for (output, works) in [
            (&b"\x1b]133;A\x07\x1b]133;B;meiga=powershell\x07"[..], false),
            (b"\x1b]133;C\x07", true),
            // It takes the whole screen, and waits for the user.
            (b"\x1b[?1049h", false),
            // Until it says that it works, and that it ended.
            (b"\x1b]7501;state=working\x07", true),
            (b"\x1b]7501;state=idle\x07", false),
            // It lets the screen go, but it said that it does nothing.
            (b"\x1b[?1049l", false),
            (b"\x1b]7501;state=clear\x07", true),
            (b"\x1b]133;D\x07", false),
            // A program says it also without a command of the shell, as one
            // that runs on a server.
            (b"\x1b]9;4;3\x07", true),
            // The prompt ends what the programs said.
            (b"\x1b]133;A\x07", false),
        ] {
            shared.terminal.feed(output);
            assert_eq!(shared.works(PWSH), works, "{output:?}");
        }
        // In cmd, the title says whether it runs a command.
        shared
            .terminal
            .feed(b"\x1b]133;B;meiga=cmd\x07\x1b]0;C:\\WINDOWS\\system32\\cmd.exe\x07");
        assert!(!shared.works(CMD));
        shared
            .terminal
            .feed(b"\x1b]0;C:\\WINDOWS\\system32\\cmd.exe - ping x\x07");
        assert!(shared.works(CMD));
        // With a title that the user gave it, which it has at its prompt
        // too, also inside another shell, from its next title to its next
        // prompt, for which the title comes back first.
        for (output, works) in [
            (
                &b"\x1b]0;mine\x07\x1b]133;A\x07\x1b]133;B;meiga=cmd\x07"[..],
                false,
            ),
            (b"ping x\r\n\x1b]0;mine - ping x\x07", true),
            (b"\x1b]0;mine\x07", true),
            (b"\x1b]133;A\x07\x1b]133;B;meiga=cmd\x07", false),
            (
                b"\x1b]133;A\x07\x1b]133;B;meiga=cmd\x07\x1b]0;npm run dev\x07",
                true,
            ),
        ] {
            shared.terminal.feed(output);
            for command in [CMD, PWSH] {
                assert!(shared.runs_command(command), "{output:?}");
                assert_eq!(shared.works(command), works, "{command}, {output:?}");
            }
        }
        // A program that ended does nothing, whatever it said last.
        shared.terminal.feed(b"\x1b]7501;state=working\x07");
        assert!(shared.works(PWSH));
        shared.end(Some(0));
        assert!(!shared.works(PWSH));
    }

    #[test]
    fn the_explorer_writes_only_to_a_shell_that_meiga_knows_at_its_prompt() {
        const PWSH: &str = "pwsh";
        const CMD: &str = r"C:\WINDOWS\system32\cmd.exe";
        const GIT_BASH: &str = r#""C:\Program Files\Git\bin\bash.exe" -i -l"#;
        let at =
            |shared: &Shared, command| shared.at_prompt(command).map(|at| (at.shell, at.untouched));
        let mut shared = Shared::new(Terminal::new(GridSize::new(40, 4)));
        // Without marks, or with a B that says no shell, as the one of the
        // recipe of Windows Terminal, meiga does not know the shell.
        assert_eq!(at(&shared, PWSH), Err(Cannot::Shell));
        shared
            .terminal
            .feed(b"\x1b]133;A\x07\x1b]9;9;\"C:\\x\"\x07PS> \x1b]133;B\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::Shell));
        // At its prompt, after B, the shell that B says, whatever the program
        // of the tab: also a cmd inside a tab of PowerShell.
        shared
            .terminal
            .feed(b"\x1b]133;A\x07\x1b]9;9;\"C:\\x\"\x07PS> \x1b]133;B;meiga=powershell\x07");
        assert_eq!(at(&shared, PWSH), Ok((Shell::PowerShell, true)));
        assert_eq!(at(&shared, GIT_BASH), Ok((Shell::PowerShell, true)));
        let prompts = shared.at_prompt(PWSH).unwrap().prompts;
        // What the user types touches the command line.
        shared.terminal.feed(b"dir");
        assert_eq!(at(&shared, PWSH), Ok((Shell::PowerShell, false)));
        // A command runs, and in it a program on the alternate screen.
        shared.terminal.feed(b"\x1b]133;C\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::Running));
        shared.terminal.feed(b"\x1b[?1049h");
        assert_eq!(at(&shared, PWSH), Err(Cannot::FullScreen));
        shared.terminal.feed(b"\x1b[?1049l");
        // The command ended, and the prompt starts: not yet.
        shared.terminal.feed(b"\x1b]133;D;0\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::NotReady));
        shared.terminal.feed(b"\x1b]133;A\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::NotReady));
        shared.terminal.feed(b"C:\\x>\x1b]133;B;meiga=cmd\x07");
        let again = shared.at_prompt(PWSH).unwrap();
        assert_eq!(
            (again.shell, again.prompts, again.untouched),
            (Shell::Cmd, prompts + 1, true)
        );
        // That cmd, inside a tab of PowerShell, while it runs a program.
        shared
            .terminal
            .feed(b"\x1b]0;C:\\Program Files\\PowerShell\\7\\pwsh.exe - npm run dev\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::Running));
        // A PowerShell that gives its folder with OSC 7, as oh-my-posh can,
        // is not one of WSL.
        shared
            .terminal
            .feed(b"\x1b]7;file://ANA-PC/C:/x\x07PS> \x1b]133;B;meiga=powershell\x07");
        assert_eq!(at(&shared, PWSH), Ok((Shell::PowerShell, true)));
        // cmd, while its title says the command that it runs, or another
        // program gives one; not with its own.
        shared
            .terminal
            .feed(b"\x1b]0;C:\\WINDOWS\\system32\\cmd.exe\x07C:\\x>\x1b]133;B;meiga=cmd\x07");
        assert_eq!(at(&shared, CMD), Ok((Shell::Cmd, true)));
        shared
            .terminal
            .feed(b"\x1b]0;C:\\WINDOWS\\system32\\cmd.exe - ping x\x07");
        assert_eq!(at(&shared, CMD), Err(Cannot::Running));
        shared.terminal.feed(b"\x1b]0;npm run dev\x07");
        assert_eq!(at(&shared, CMD), Err(Cannot::Running));
        shared
            .terminal
            .feed(b"\x1b]0;C:\\WINDOWS\\system32\\cmd.exe\x07");
        assert_eq!(at(&shared, CMD), Ok((Shell::Cmd, true)));
        // bash of WSL, in any tab, as its B says, with its distribution (ADR
        // 0042), also with another computer; but not one whose B does not say
        // it, as in another computer, nor one whose B says no shell.
        let ubuntu = Shell::Wsl(Distribution::new("Ubuntu", Some("/mnt/")).unwrap());
        shared.terminal.feed(
            b"\x1b]7;file://ubuntu-box/home/ana\x07\x1b]133;A\x07$ \x1b]133;B;meiga=bash;wsl=Ubuntu;mnt=/mnt/\x07",
        );
        assert_eq!(at(&shared, PWSH), Ok((ubuntu.clone(), true)));
        shared
            .terminal
            .feed(b"\x1b]0;C:\\WINDOWS\\system32\\cmd.exe - wsl\x07");
        assert_eq!(at(&shared, CMD), Ok((ubuntu, true)));
        shared
            .terminal
            .feed(b"\x1b]7;file://server/srv\x07\x1b]133;A\x07$ \x1b]133;B;meiga=bash\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::Shell));
        shared
            .terminal
            .feed(b"\x1b]7;file://ANA-PC/home/ana\x07\x1b]133;A\x07$ \x1b]133;B\x07");
        assert_eq!(at(&shared, PWSH), Err(Cannot::Shell));
        // Once the program ended.
        shared.end(Some(1));
        assert_eq!(at(&shared, PWSH), Err(Cannot::Ended));
    }

    #[test]
    fn the_command_that_waits_goes_at_a_new_prompt_with_its_line_untouched() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(40, 4)));
        let at = |shared: &Shared| shared.at_prompt("pwsh").unwrap();
        shared
            .terminal
            .feed(b"\x1b]133;A\x07PS> \x1b]133;B;meiga=powershell\x07");
        let before = at(&shared).prompts;
        // Not at the same prompt, untouched or not, as before the shell
        // takes Ctrl+C.
        assert!(!at(&shared).new_after(before));
        shared.terminal.feed(b"abc");
        assert!(!at(&shared).new_after(before));
        // At the next one, until the user types.
        shared
            .terminal
            .feed(b"^C\r\n\x1b]133;A\x07PS> \x1b]133;B;meiga=powershell\x07");
        assert!(at(&shared).new_after(before));
        shared.terminal.feed(b"x");
        assert!(!at(&shared).new_after(before));
    }

    #[test]
    fn a_synchronized_update_wakes_the_window_once_and_ends_at_its_deadline() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        // The window was woken up for the screen and did not copy it, as
        // while it is minimized.
        shared.screen_changed = true;
        let changes = shared.terminal.feed(b"\x1b[?2026h\x1b]0;sync\x07\x1b[c");
        assert!(!changes.title && !changes.responses);
        assert!(shared.note(changes));
        assert!(!shared.note(Changes::default()));

        let deadline = shared.terminal.sync_deadline().unwrap();
        let mut answers = Vec::new();
        let early = deadline - Duration::from_millis(1);
        assert_eq!(shared.end_late_sync(early, &mut answers), Some(deadline));
        assert!(answers.is_empty());
        // At its deadline, the title and the answer to the question come
        // out, and there is nothing left to wait for. The title waits for
        // the window, which ended the update.
        assert_eq!(shared.end_late_sync(deadline, &mut answers), None);
        assert_eq!(answers, b"\x1b[?6c");
        assert_eq!(shared.terminal.title(), Some("sync"));
        assert!(shared.title_changed);

        // The next update wakes the window up again.
        let changes = shared.terminal.feed(b"\x1b[?2026h");
        assert!(shared.note(changes));
    }

    #[test]
    fn a_synchronized_update_can_end_before_its_deadline() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        shared.screen_changed = true;
        let changes = shared.terminal.feed(b"\x1b[?2026h\x1b]52;c;b2xh\x07\x1b[c");
        assert!(!changes.clipboard && !changes.responses);
        assert!(shared.note(changes));
        // As when its tab is shown: the text for the clipboard and the
        // answer to the question come out now, and the window, which ended
        // the update, takes the text.
        let mut answers = Vec::new();
        shared.end_sync(&mut answers);
        assert_eq!(answers, b"\x1b[?6c");
        assert_eq!(shared.terminal.sync_deadline(), None);
        assert_eq!(shared.take_clipboard().as_deref(), Some("ola"));
        // The next update wakes the window up again.
        let changes = shared.terminal.feed(b"\x1b[?2026h");
        assert!(shared.note(changes));
    }

    #[test]
    fn a_program_learns_whether_a_new_theme_is_light_if_it_wants_to_know() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        let (light, dark) = (&theme::CLAREIRA.palette, &theme::NOITE.palette);
        let mut answers = Vec::new();
        shared.set_theme(light, &mut answers);
        assert_eq!(shared.terminal.palette().background, light.background);
        assert!(answers.is_empty());
        let changes = shared.terminal.feed(b"\x1b[?2031h");
        assert!(!changes.responses);
        shared.set_theme(dark, &mut answers);
        assert_eq!(answers, b"\x1b[?997;1n");
        // With the colours that it has, there is nothing to tell.
        answers.clear();
        shared.set_theme(dark, &mut answers);
        assert!(answers.is_empty());
        shared.set_theme(light, &mut answers);
        assert_eq!(answers, b"\x1b[?997;2n");
    }

    #[test]
    fn the_end_of_the_program_is_on_a_row_of_its_own_with_what_to_do_and_without_the_cursor() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(70, 4)));
        shared.screen_changed = false;
        shared.terminal.feed(b"\x1b[31mola\x1b[?1002;1006;2004h");
        shared.end(Some(0xC000_013A));
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(0), "ola");
        assert_eq!(
            screen.row_text(1),
            "[process exited with code 3221225786 (0xc000013a)]"
        );
        assert_eq!(screen.row_text(2), hint());
        assert_eq!(screen.row(1)[0].fg, meiga_core::term::Color::Default);
        assert_eq!(screen.cursor().shape, CursorShape::Hidden);
        // The mouse selects text again.
        let modes = shared.terminal.modes();
        assert!(!modes.mouse_drag && !modes.sgr_mouse && !modes.bracketed_paste);
        // The window takes the end once.
        assert!(shared.screen_changed);
        assert_eq!(
            shared.take_exit().map(|end| end.exit),
            Some(Exit::Code(0xC000_013A))
        );
        assert_eq!(shared.take_exit(), None);

        assert_eq!(
            ending(&exit_line(Some(3)), false),
            "\x1b[0m\x1b(B\x0f\x1b[?7h\x1b]8;;\x1b\\\x1b7\x1b[r\x1b8\x1b[J\
             [process exited with code 3 (0x00000003)]\r\n\
             You can now close this tab with Ctrl+D, or press Enter to restart.\
             \x1b[?1000;1002;1003;1005;1006;2004l\x1b[?25l"
        );
        assert_eq!(
            ending(&exit_line(None), true),
            "\x1b[0m\x1b(B\x0f\x1b[?7h\x1b]8;;\x1b\\\x1b7\x1b[r\x1b8\r\n\x1b[J[process exited]\r\n\
             You can now close this tab with Ctrl+D, or press Enter to restart.\
             \x1b[?1000;1002;1003;1005;1006;2004l\x1b[?25l"
        );
    }

    #[test]
    fn the_end_goes_below_what_the_program_left_in_a_synchronized_update() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(70, 4)));
        // Until the update ends, the cursor seems to be at the start of an
        // empty row, and the question waits for its answer.
        shared.terminal.feed(b"ola\r\n\x1b[?2026hadeus\x1b[c");
        shared.end(Some(1));
        assert_eq!(shared.terminal.sync_deadline(), None);
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(1), "adeus");
        assert_eq!(
            screen.row_text(2),
            "[process exited with code 1 (0x00000001)]"
        );
        assert_eq!(screen.row_text(3), hint());
        // Nobody answers a program that has ended.
        let mut answers = Vec::new();
        shared.terminal.take_responses(&mut answers);
        assert!(answers.is_empty());
    }

    #[test]
    fn the_end_reads_well_whatever_the_program_left() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(30, 6)));
        // Rows with text below the cursor, longer than the line and the end
        // of the hint, the line-drawing characters in the two sets, the
        // second one in use, the insert mode, no wrapping, and a scrolling
        // region of the first two rows, with the cursor at the end of the
        // second one: a new line there would scroll the region.
        shared.terminal.feed(
            b"ola\r\nabc\r\nabcdefghijklmnopqrstuvwxyz\r\n\r\n\r\n0123456789\
              \x1b[1;2r\x1b[2;4H\x1b(0\x1b)0\x0e\x1b[4h\x1b[?7l",
        );
        shared.end(None);
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        let rows: Vec<String> = (0..6).map(|row| screen.row_text(row)).collect();
        assert_eq!(
            rows,
            [
                "ola",
                "abc",
                "[process exited]",
                &hint()[..30],
                &hint()[30..60],
                &hint()[60..]
            ]
        );
    }

    #[test]
    fn the_end_is_not_part_of_a_link_that_the_program_left_open() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(30, 6)));
        shared
            .terminal
            .feed(b"\x1b]8;;https://example.com\x1b\\link");
        shared.end(None);
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(1), "[process exited]");
        let link = |column, row| {
            shared
                .terminal
                .link_at(GridPoint::new(column, row))
                .map(|link| link.uri().to_owned())
        };
        assert_eq!(link(3, 0), Some("https://example.com".to_owned()));
        for row in 1..6 {
            for column in 0..30 {
                assert_eq!(link(column, row), None, "{column}, {row}");
            }
        }
    }

    #[test]
    fn close_on_exit_says_which_ends_close_their_tab_which_shows_nothing() {
        assert!(Exit::Code(0).is_clean());
        let ends = [
            Exit::Code(0),
            Exit::Code(1),
            Exit::Code(0xC000_013A),
            Exit::Unknown,
            Exit::NotStarted,
        ];
        for exit in &ends[1..] {
            assert!(!exit.is_clean(), "{exit:?}");
        }
        let closing = |close_on_exit| ends.map(|exit| exit.closes(close_on_exit));
        assert_eq!(
            closing(CloseOnExit::Graceful),
            [true, false, false, false, false]
        );
        assert_eq!(
            closing(CloseOnExit::Always),
            [true, true, true, true, false]
        );
        assert_eq!(closing(CloseOnExit::Never), [false; 5]);
        // A tab that closes shows nothing; one that stays, how it ended.
        for (close_on_exit, code, closes, line) in [
            (CloseOnExit::Graceful, Some(0), true, ""),
            (
                CloseOnExit::Graceful,
                Some(1),
                false,
                "[process exited with code 1 (0x00000001)]",
            ),
            (CloseOnExit::Always, Some(1), true, ""),
            (CloseOnExit::Always, None, true, ""),
            (
                CloseOnExit::Never,
                Some(0),
                false,
                "[process exited with code 0 (0x00000000)]",
            ),
        ] {
            let mut shared = Shared::new(Terminal::new(GridSize::new(70, 3)));
            shared.close_on_exit = close_on_exit;
            shared.terminal.feed(b"ola");
            shared.end(code);
            let mut screen = Screen::new();
            shared.terminal.copy_damage(&mut screen);
            let what = format!("{close_on_exit:?} {code:?}");
            assert_eq!(screen.row_text(0), "ola", "{what}");
            assert_eq!(screen.row_text(1), line, "{what}");
            let exit = code.map_or(Exit::Unknown, Exit::Code);
            assert_eq!(shared.take_exit(), Some(End { exit, closes }), "{what}");
        }
    }

    #[test]
    fn the_end_is_on_a_row_of_its_own_also_with_the_view_in_the_history() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(70, 3)));
        shared.terminal.feed(b"1\r\n2\r\n3\r\n4\r\nprompt>");
        shared.terminal.scroll(Scroll::Top);
        shared.end(None);
        shared.terminal.scroll(Scroll::Bottom);
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(0), "prompt>");
        assert_eq!(screen.row_text(1), "[process exited]");
        assert_eq!(screen.row_text(2), hint());
    }

    #[test]
    fn a_program_that_cannot_start_tells_why_and_its_folder_if_it_is_not_there() {
        let mut launch = Launch::command_line("non-existent", Integration::default());
        let error = "CreateProcessW failed";
        assert_eq!(
            start_error(&launch, &error, Some(2)),
            "[could not start `non-existent`: CreateProcessW failed]"
        );
        // Without a folder of its own, the folder of meiga is there.
        assert_eq!(
            start_error(&launch, &error, Some(ERROR_DIRECTORY)),
            "[could not start `non-existent`: CreateProcessW failed]"
        );
        launch.folder = Some(r"C:\non-existent".to_owned());
        assert_eq!(
            start_error(&launch, &error, None),
            r"[could not start `non-existent` in `C:\non-existent`: CreateProcessW failed]"
        );
        assert_eq!(
            start_error(&launch, &error, Some(2)),
            r"[could not start `non-existent` in `C:\non-existent`: CreateProcessW failed]"
        );
        // ERROR_DIRECTORY: the folder is not there, as Windows Terminal says.
        assert_eq!(
            start_error(&launch, &error, Some(ERROR_DIRECTORY)),
            "[could not start `non-existent` in `C:\\non-existent`: CreateProcessW failed]\r\n\
             Could not access starting directory \"C:\\non-existent\""
        );
        // A copy in the folder of its shell, which the program got, and its
        // own one, once the writer fell back to it (ADR 0036).
        launch.preferred = Some(r"C:\shell".to_owned());
        assert_eq!(
            start_error(&launch, &error, Some(2)),
            r"[could not start `non-existent` in `C:\shell`: CreateProcessW failed]"
        );
        let mut reader = Reader {
            shared: Arc::new(Mutex::new(Shared::new(Terminal::new(GridSize::new(80, 5))))),
            waker: Woken::default(),
            tab: TabId::from_raw(1),
            answers: Vec::new(),
            launch,
        };
        reader.fell_back();
        assert_eq!(reader.launch.preferred, None);
        assert_eq!(
            start_error(&reader.launch, &error, Some(2)),
            r"[could not start `non-existent` in `C:\non-existent`: CreateProcessW failed]"
        );
    }

    #[test]
    fn a_failure_is_on_a_row_of_its_own_with_what_to_do_and_the_window_takes_it() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(80, 5)));
        // What ConPTY may have written before the program failed: a mode,
        // and a question that waits in a synchronized update.
        shared
            .terminal
            .feed(b"\x1b[?2004h\x1b[31mola\x1b[?2026h\x1b[c");
        shared.screen_changed = false;
        shared.fail("[could not start `x` in `C:\\y`: why]\r\nCould not access starting directory \"C:\\y\"");
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(0), "ola");
        assert_eq!(screen.row_text(1), "[could not start `x` in `C:\\y`: why]");
        assert_eq!(
            screen.row_text(2),
            "Could not access starting directory \"C:\\y\""
        );
        assert_eq!(screen.row_text(3), hint());
        assert_eq!(screen.row(1)[0].fg, meiga_core::term::Color::Default);
        assert_eq!(screen.cursor().shape, CursorShape::Hidden);
        assert!(!shared.terminal.modes().bracketed_paste);
        // Nobody answers a program that did not start.
        let mut answers = Vec::new();
        shared.terminal.take_responses(&mut answers);
        assert!(answers.is_empty());
        // The window takes it once, as an end that is not clean.
        assert!(shared.screen_changed);
        assert_eq!(
            shared.take_exit(),
            Some(End {
                exit: Exit::NotStarted,
                closes: false
            })
        );
        assert_eq!(shared.take_exit(), None);
    }

    #[test]
    fn a_session_that_cannot_start_shows_it_without_an_end_for_the_window() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(70, 3)));
        shared.not_started("[could not start `x`: why]");
        let mut screen = Screen::new();
        shared.terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(0), "[could not start `x`: why]");
        assert_eq!(screen.row_text(1), hint());
        assert_eq!(screen.cursor().shape, CursorShape::Hidden);
        // The tab knows it: it has no session.
        assert_eq!(shared.take_exit(), None);
    }

    #[test]
    fn a_restart_drops_what_the_last_program_left() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(70, 3)));
        shared.screen_changed = true;
        let changes = shared
            .terminal
            .feed(b"\x1b]0;vello\x07\x1b]52;c;b2xh\x07\x07\x1b[?2026h");
        assert!(shared.note(changes));
        shared.end(Some(1));
        // The end already forgot the update; the restart forgets it too,
        // whatever led to it.
        shared.sync_noted = true;
        shared.restart();
        assert!(!shared.title_changed && !shared.clipboard_changed && !shared.sync_noted);
        assert_eq!(shared.take_exit(), None);
        assert_eq!(shared.take_clipboard(), None);
        assert_eq!(shared.terminal.title(), None);
        // The window copies the whole screen when it shows the tab: the
        // first output of the new program, and its first bell, wake the
        // window up again, as the next synchronized update.
        assert!(!shared.screen_changed && !shared.bell_rang);
        let changes = shared.terminal.feed(b"\x07");
        assert!(changes.bell);
        assert!(shared.note(changes));
        assert!(shared.screen_changed && shared.bell_rang);
        let changes = shared.terminal.feed(b"\x1b[?2026h");
        assert!(shared.note(changes));
    }

    #[test]
    fn the_indicator_of_the_bell_stays_until_the_tab_is_hidden_again() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        // The window was woken up for the screen and did not copy it, as
        // while the tab is hidden.
        shared.screen_changed = true;
        let bell = shared.terminal.feed(b"\x07");
        assert!(bell.bell);
        assert!(shared.note(bell));
        // The next bell does not wake it up again until the window takes the
        // last one (the next test).
        assert!(!shared.note(bell));
        // Copying the screen does not take the indicator away: only hiding
        // the tab again.
        shared.screen_changed = false;
        shared.note(Changes::default());
        assert!(shared.bell_rang);
        assert!(!shared.note(bell));
        shared.bell_rang = false;
        assert!(shared.note(bell));
        // A bell in a synchronized update that the window ends rings then,
        // without waking it up: the window learns it there.
        shared.bell_rang = false;
        let changes = shared.terminal.feed(b"\x1b[?2026h\x07");
        assert!(!changes.bell);
        assert!(shared.note(changes));
        shared.end_sync(&mut Vec::new());
        assert!(shared.bell_rang);
    }

    #[test]
    fn a_bell_wakes_the_window_up_once_it_took_the_last_one_at_most_once_a_second() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        // The tab keeps its indicator: only the bell for the window to warn,
        // as `bell` says, wakes it up.
        shared.bell_rang = true;
        let bell = shared.terminal.feed(b"\x07");
        assert!(shared.note_others(bell));
        // Not again until the window takes it, which warns of both once.
        assert!(!shared.note_others(bell));
        assert!(shared.take_bell());
        assert!(!shared.take_bell());
        // Nor within a second: the bell is dropped, as in Windows Terminal,
        // and the window does not learn it later.
        assert!(!shared.note_others(bell));
        assert!(!shared.take_bell());
        // A second after the last bell that it kept, it wakes the window up
        // again.
        shared.let_a_second_pass();
        assert!(shared.note_others(bell));
        assert!(shared.take_bell());
        // Just then, and not before.
        let at = shared.bell_woke_at.expect("the bell woke it up");
        assert!(!shared.ring(at + BELL_INTERVAL / 2));
        assert!(!shared.take_bell());
        assert!(shared.ring(at + BELL_INTERVAL));
        // Nor does the output wake it up for a bell that it did not ring.
        assert!(!shared.note_others(Changes::default()));
        // A new program starts without one, and its first bell wakes it up.
        shared.restart();
        assert!(!shared.take_bell());
        shared.bell_rang = true;
        assert!(shared.note_others(bell));
    }

    #[test]
    fn the_clipboard_of_the_program_wakes_the_window_once() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        shared.screen_changed = true;
        let changes = shared.terminal.feed(b"\x1b]52;c;b2xh\x07");
        assert!(changes.clipboard);
        assert!(shared.note(changes));
        assert!(!shared.note(changes));
        assert!(shared.clipboard_changed);
        assert_eq!(shared.take_clipboard().as_deref(), Some("ola"));
        assert!(!shared.clipboard_changed);
        assert_eq!(shared.take_clipboard(), None);
    }

    #[test]
    fn the_title_is_taken_once_and_only_another_one_counts() {
        let mut shared = Shared::new(Terminal::new(GridSize::new(10, 2)));
        let mut title = None;
        assert!(!shared.take_title(&mut title));
        let changes = shared.terminal.feed(b"\x1b]0;ola\x07");
        assert!(shared.note(changes));
        assert!(shared.take_title(&mut title));
        assert_eq!(title.as_deref(), Some("ola"));
        assert!(!shared.title_changed);
        assert!(!shared.take_title(&mut title));
        // The same title again is not a change: nothing to take.
        let changes = shared.terminal.feed(b"\x1b]0;ola\x07");
        assert!(!changes.title);
        shared.note(changes);
        assert!(!shared.title_changed);
        assert!(!shared.take_title(&mut title));
        // Another one and back before the window takes it: it changed, but
        // it is not another one.
        let changes = shared.terminal.feed(b"\x1b]0;adeus\x07\x1b]0;ola\x07");
        shared.note(changes);
        assert!(shared.title_changed);
        assert!(!shared.take_title(&mut title));
        assert!(!shared.title_changed);
        assert_eq!(title.as_deref(), Some("ola"));
        // An empty title is no title.
        let changes = shared.terminal.feed(b"\x1b]0;\x07");
        shared.note(changes);
        assert!(shared.take_title(&mut title));
        assert_eq!(title, None);
    }

    /// Notes the tabs that the readers woke the window up for.
    #[derive(Clone, Default)]
    struct Woken(Arc<Mutex<Vec<TabId>>>);

    impl Wake for Woken {
        fn wake(&self, tab: TabId) {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(tab);
        }
    }

    impl Woken {
        /// Whether a reader woke the window up, and only for the tab 7.
        fn only_for_7(&self) -> bool {
            let woken = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            !woken.is_empty() && woken.iter().all(|&tab| tab == TabId::from_raw(7))
        }
    }

    /// Runs `launch` in the session of the tab 7, with a terminal of 200 x 6,
    /// which wakes `woken` up, and waits until the window would learn how it
    /// ended. Returns that, the rows of the terminal, and the session.
    fn run(launch: &Launch, woken: &Woken) -> (Exit, Vec<String>, Pty) {
        let size = GridSize::new(200, 6);
        let shared = Arc::new(Mutex::new(Shared::new(Terminal::new(size))));
        let environment = meiga_win::profiles::environment().block();
        let pty = start(
            launch,
            &environment,
            size,
            &shared,
            woken,
            TabId::from_raw(7),
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        let exit = loop {
            if let Some(end) = lock(&shared).take_exit() {
                break end.exit;
            }
            assert!(Instant::now() < deadline, "the session did not end");
            std::thread::sleep(Duration::from_millis(10));
        };
        let mut screen = Screen::new();
        lock(&shared).terminal.copy_damage(&mut screen);
        let rows = (0..6).map(|row| screen.row_text(row)).collect();
        (exit, rows, pty)
    }

    #[test]
    fn the_reader_gives_the_output_to_the_terminal_and_tells_the_end() {
        let woken = Woken::default();
        let launch = Launch::command_line("cmd /d /c echo ola& exit 3", Integration::default());
        let (exit, rows, pty) = run(&launch, &woken);
        assert_eq!(exit, Exit::Code(3));
        let ola = rows.iter().position(|row| row == "ola");
        let end = rows
            .iter()
            .position(|row| row == "[process exited with code 3 (0x00000003)]");
        assert!(ola.is_some() && ola < end, "{rows:?}");
        assert!(pty.process_id().is_some());
        assert!(woken.only_for_7());
    }

    #[test]
    fn the_session_runs_the_arguments_of_the_shell_integration_after_the_command() {
        let woken = Woken::default();
        let mut launch = Launch::command_line("cmd /d /c echo", Integration::default());
        launch.integration = Some("loaded& exit 4".to_owned());
        let (exit, rows, _pty) = run(&launch, &woken);
        assert_eq!(exit, Exit::Code(4));
        assert!(rows.iter().any(|row| row == "loaded"), "{rows:?}");
    }

    #[test]
    fn the_session_gives_cmd_the_prompt_of_the_shell_integration_in_its_environment() {
        let woken = Woken::default();
        let integration = Integration {
            script: None,
            prompt: Some("$P$G meiga"),
        };
        let line = "cmd /d /c echo [%PROMPT%] [%SystemRoot%]& exit 5";
        let launch = Launch::command_line(line, integration);
        let (exit, rows, _pty) = run(&launch, &woken);
        assert_eq!(exit, Exit::Code(5));
        // With the other variables.
        let root = meiga_win::profiles::environment()
            .get("SystemRoot")
            .unwrap();
        let shown = format!("[$P$G meiga] [{root}]");
        assert!(rows.contains(&shown), "{rows:?}");
    }

    /// An output that drops what the session sends.
    struct Dropped;

    impl Output for Dropped {
        fn received(&mut self, _bytes: &[u8], _input: &Input) {}
        fn ended(&mut self, _exit_code: Option<u32>) {}
        fn failed(&mut self, _error: Error) {}
    }

    #[test]
    fn the_reader_answers_the_program_and_wakes_the_window_once_for_the_screen() {
        // What another session sends, given to the reader by hand, with the
        // input of a session whose program waits for a line.
        let size = GridSize::new(80, 5);
        let pty = conpty::spawn(&Command::new("cmd /d /c set /p M="), size, Dropped).unwrap();
        let input = pty.input();
        let shared = Arc::new(Mutex::new(Shared::new(Terminal::new(size))));
        let woken = Woken::default();
        let mut reader = Reader {
            shared: Arc::clone(&shared),
            waker: woken.clone(),
            tab: TabId::from_raw(7),
            answers: Vec::new(),
            launch: Launch::command_line("cmd /d /c set /p M=", Integration::default()),
        };
        // A question, the attributes of the terminal, which the reader
        // answers at once, and then more text, which does not wake the
        // window up again until it copies the screen.
        reader.received(b"ola\x1b[c", &input);
        assert!(reader.answers.is_empty());
        reader.received(b" meiga", &input);
        assert!(woken.only_for_7());
        assert_eq!(
            woken.0.lock().unwrap_or_else(PoisonError::into_inner).len(),
            1
        );
        let mut screen = Screen::new();
        lock(&shared).terminal.copy_damage(&mut screen);
        assert_eq!(screen.row_text(0), "ola meiga");
        // Nothing waits for an answer any more.
        let mut answers = Vec::new();
        lock(&shared).terminal.take_responses(&mut answers);
        assert!(answers.is_empty());
    }

    #[test]
    fn a_program_that_cannot_start_is_told_by_the_reader_with_its_folder() {
        let woken = Woken::default();
        let mut launch = Launch::command_line("cmd /d /c exit", Integration::default());
        launch.folder = Some(r"C:\meiga\no such folder".to_owned());
        let (exit, rows, pty) = run(&launch, &woken);
        assert_eq!(exit, Exit::NotStarted);
        let first = rows
            .iter()
            .position(|row| row.starts_with("[could not start "))
            .unwrap_or_else(|| panic!("{rows:?}"));
        assert!(
            rows[first].starts_with(
                r"[could not start `cmd /d /c exit` in `C:\meiga\no such folder`: CreateProcessW failed: "
            ),
            "{rows:?}"
        );
        assert_eq!(
            rows[first + 1],
            r#"Could not access starting directory "C:\meiga\no such folder""#
        );
        assert_eq!(rows[first + 2], hint());
        assert_eq!(pty.process_id(), None);
        assert!(woken.only_for_7());
    }
}
