//! What the shell of a tab says about itself (ADR 0007 and ADR 0032): its
//! folder, and where it is between its prompt and the output of a command,
//! with the exit code of the last one; and, for a bash of WSL, its
//! distribution (ADR 0042). The scanner finds it in the output
//! ([`super::scanner`]), and the terminal keeps it here, until a new program
//! starts in the tab.

use std::mem;

use super::scanner::Report;
use crate::wsl::Distribution;

/// The folder of the shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Folder {
    /// A path of Windows, from OSC 9;9, as PowerShell and cmd give it.
    Windows(String),
    /// A URL with the computer and the path, from OSC 7, as the shells of
    /// Linux give it: in WSL, the path is one of Linux. The computer can be
    /// another one, as in a session of SSH.
    Url { host: String, path: String },
}

impl Folder {
    /// The name that a tab shows for the folder while its program gives no
    /// title (ADR 0036): the last part of its path, or `~` if it is `home`,
    /// the home folder, of Windows for a path of Windows and of Linux for a
    /// URL. A root keeps its path: `C:\` and `/`; and of a network folder,
    /// `\\server\share`, the share. Windows does not distinguish upper and
    /// lower case: here, only in the letters of ASCII, without the tables of
    /// Unicode, which would make meiga 7.5 KB bigger. A separator at the end
    /// does not count.
    pub fn name<'a>(&'a self, home: Option<&str>) -> &'a str {
        if home.and_then(|home| self.after(home)) == Some("") {
            return "~";
        }
        let path = self.trimmed();
        match self {
            // A root.
            Self::Windows(_) if path.ends_with(['\\', '/', ':']) => path,
            Self::Windows(_) => path.rsplit(['\\', '/']).next().unwrap_or(path),
            Self::Url { .. } if path == "/" => path,
            Self::Url { .. } => path.rsplit('/').next().unwrap_or(path),
        }
    }

    /// The whole path of the folder, as a tab shows it below its title
    /// (subphase 10.4), from `~` if it is `home` or is in it, as
    /// [`Folder::name`] compares them: `~\src\meiga`. A separator at the end
    /// does not count here either, but for a root.
    pub fn path(&self, home: Option<&str>) -> String {
        match home.and_then(|home| self.after(home)) {
            Some(rest) => format!("~{rest}"),
            None => self.trimmed().to_owned(),
        }
    }

    /// Its path without the separators at its end, or whole, if it is a
    /// root: a drive, as `C:` or `C:\`, also as `\\?\C:\`, or `/`.
    fn trimmed(&self) -> &str {
        match self {
            Self::Windows(path) => match path.trim_end_matches(['\\', '/']) {
                trimmed if trimmed.is_empty() || trimmed.ends_with(':') => path,
                trimmed => trimmed,
            },
            Self::Url { path, .. } => match path.trim_end_matches('/') {
                "" => "/",
                trimmed => trimmed,
            },
        }
    }

    /// What its path has after the one of `home`, if it is in it, from its
    /// separator; or nothing, if it is that one.
    fn after(&self, home: &str) -> Option<&str> {
        let rest = match self {
            Self::Windows(path) => {
                let path = path.trim_end_matches(['\\', '/']);
                let home = home.trim_end_matches(['\\', '/']);
                let start = path.get(..home.len())?;
                if !start.eq_ignore_ascii_case(home) {
                    return None;
                }
                &path[home.len()..]
            }
            Self::Url { path, .. } => path
                .trim_end_matches('/')
                .strip_prefix(home.trim_end_matches('/'))?,
        };
        (rest.is_empty() || rest.starts_with(['\\', '/'])).then_some(rest)
    }
}

/// The marks of OSC 133, which the shell writes around its prompt and the
/// commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// A: the prompt starts.
    Prompt,
    /// B: the prompt ends, and the command that is typed starts; with the
    /// shell whose integration of meiga wrote it, if it says it.
    Command(Option<IntegratedShell>),
    /// C: the command runs, and its output starts.
    Output,
    /// D: the command ended, with its exit code, if the shell gave one.
    Done(Option<i32>),
}

/// The shell whose integration of meiga wrote a mark B, as it says in it, in
/// its option `meiga=` (ADR 0041): the shell that reads what is typed after
/// it, also inside another one. Another B, as the one of the recipe of
/// Windows Terminal, says no shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegratedShell {
    /// `meiga=powershell`: PowerShell 7 or Windows PowerShell, with
    /// `shell-integration/meiga.ps1` (ADR 0033).
    PowerShell,
    /// `meiga=cmd`: cmd, with the `PROMPT` of meiga (ADR 0034).
    Cmd,
    /// `meiga=bash`: bash, with `shell-integration/meiga.bash` (ADR 0035).
    Bash,
}

/// What the shell said last.
#[derive(Clone, Debug, Default)]
pub struct ShellState {
    folder: Option<Folder>,
    mark: Option<Mark>,
    exit_code: Option<i32>,
    /// The computer of the first folder of OSC 7 that the program gave: the
    /// one where its shell runs, as the tab starts it. A shell that reaches
    /// another one, as SSH does, gives folders of that one afterwards.
    first_host: Option<String>,
    /// The path of that first folder: where the shell started.
    first_path: Option<String>,
    /// How many prompts the shell ended, with the mark B, also the same mark
    /// again: one more says that a new prompt came.
    prompts: u64,
    /// The distribution of WSL that the last mark B said, of a bash of WSL
    /// with the shell integration of meiga.
    distribution: Option<Distribution>,
    /// The distribution that the scanner gave for the mark B that comes
    /// right after it.
    next_distribution: Option<Distribution>,
    /// Something changed since the terminal last took its changes.
    changed: bool,
    /// The folder changed since the terminal last took its changes, or the
    /// distribution where its path of Linux is.
    folder_changed: bool,
}

impl ShellState {
    /// The last folder that the shell gave.
    pub const fn folder(&self) -> Option<&Folder> {
        self.folder.as_ref()
    }

    /// The path of the first folder of OSC 7 that the program gave, where
    /// its shell started: for a `wsl.exe` that starts in the home folder of
    /// Linux, that one (ADR 0036). Later folders do not change it, also if
    /// they come before anybody asks.
    pub fn first_path(&self) -> Option<&str> {
        self.first_path.as_deref()
    }

    /// The last folder that the shell gave, if it is one of this computer,
    /// where a tab can start a program (ADR 0036): a path of Windows, or a
    /// URL of the computer of the first one, or without a computer, or of
    /// `localhost`. A computer is the same in upper or lower case.
    pub fn local_folder(&self) -> Option<&Folder> {
        self.folder.as_ref().filter(|folder| match folder {
            Folder::Windows(_) => true,
            Folder::Url { host, .. } => {
                host.is_empty()
                    || host.eq_ignore_ascii_case("localhost")
                    || self
                        .first_host
                        .as_deref()
                        .is_some_and(|first| first.eq_ignore_ascii_case(host))
            }
        })
    }

    /// The last mark that the shell wrote.
    pub const fn mark(&self) -> Option<Mark> {
        self.mark
    }

    /// How many prompts the shell ended, with the mark B: when the number
    /// goes up, a new prompt came, also if the last mark already was B, as
    /// after Ctrl+C on a command line.
    pub const fn prompts(&self) -> u64 {
        self.prompts
    }

    /// The distribution of WSL where the shell runs, as the last mark B
    /// said, if it is a bash of WSL with the shell integration of meiga (ADR
    /// 0042): its folders of Linux are in it. A B of another shell, or of a
    /// bash that does not say it, says none.
    pub const fn distribution(&self) -> Option<&Distribution> {
        self.distribution.as_ref()
    }

    /// The exit code of the last command that ended (D), if the shell gave
    /// it. It stays while the next prompt is shown and a new command runs.
    pub const fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    /// Takes what the shell said. Saying the same again is not a change; nor
    /// is a distribution, until the mark B that it comes before.
    pub(super) fn apply(&mut self, report: Report) {
        match report {
            Report::Folder(folder) => {
                if let Folder::Url { host, path } = &folder
                    && self.first_host.is_none()
                {
                    self.first_host = Some(host.clone());
                    self.first_path = Some(path.clone());
                }
                if self.folder.as_ref() != Some(&folder) {
                    self.folder = Some(folder);
                    self.changed = true;
                    self.folder_changed = true;
                }
            }
            Report::Distribution(distribution) => self.next_distribution = Some(distribution),
            Report::Mark(mark) => {
                if matches!(mark, Mark::Command(_)) {
                    self.prompts += 1;
                    let distribution = self.next_distribution.take();
                    if self.distribution != distribution {
                        self.distribution = distribution;
                        self.changed = true;
                        self.folder_changed = true;
                    }
                }
                if self.mark != Some(mark) {
                    self.mark = Some(mark);
                    self.changed = true;
                }
                if let Mark::Done(code) = mark
                    && self.exit_code != code
                {
                    self.exit_code = code;
                    self.changed = true;
                }
            }
            // Not of the shell: the terminal keeps it ([`super::work`]).
            Report::Status(_) => {}
        }
    }

    /// Whether something changed since the last time that this was asked.
    pub(super) fn take_changed(&mut self) -> bool {
        mem::take(&mut self.changed)
    }

    /// Whether the folder changed since the last time that this was asked,
    /// also by another distribution of WSL, which its folders of Linux are
    /// in.
    pub(super) fn take_folder_changed(&mut self) -> bool {
        mem::take(&mut self.folder_changed)
    }
}
