//! The shells that the tabs run (ADR 0022): the profiles, which meiga finds
//! and `config.toml` changes, hides or adds; the default one, which the
//! button + opens; the environment of their programs; and the shell
//! integration of PowerShell (ADR 0033), of cmd (ADR 0034) and of bash in WSL
//! (ADR 0035). And the rest of the configuration: the shortcuts (ADR 0023),
//! the folders that the search of the explorer skips (ADR 0040) and the
//! favourite ones (ADR 0070), the look (ADR 0054 and ADR 0055), with the dark
//! theme or the light one (ADR 0067), the frames, the end of the programs and
//! the bell.
//!
//! meiga reads `%APPDATA%\meiga\config.toml` when it starts, and again when
//! its window gets the focus back, if the file changed (ADR 0055). It finds
//! the shells then, and each time that the menu of the profiles opens, or
//! that a shortcut opens a profile, so that it shows the ones that were
//! installed meanwhile. If the file has problems, the window tells them once
//! it is on the screen, or once it read the file again; meiga ignores what
//! is wrong, or the whole file if it cannot read it, and goes on: with the
//! default values when it starts, and with the configuration that it had
//! when it reads the file again.
//!
//! The settings page changes that file too (subphase 10.1, ADR 0066), and so
//! do the stars of the explorer (subphase 11.1): only the values that the user
//! changes in them, and the rest stays as it is, with its comments. The new
//! file takes the place of the old one at once, and meiga takes what it says,
//! as when it changes in an editor.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::mem;
use std::path::Path;
use std::time::SystemTime;

use meiga_core::config::edit::{self, Edit};
use meiga_core::config::{self, Appearance, Bell, CloseOnExit, Config, MAX_SIZE, MaxFps, Problem};
use meiga_core::environment::{self, Environment};
use meiga_core::explorer;
use meiga_core::explorer::favorite::Favorites;
use meiga_core::language;
use meiga_core::phrase;
use meiga_core::profile::{Launch, Profiles};
use meiga_core::saved::Program;
use meiga_core::shell::{self, Integration};
use meiga_core::shortcut::Shortcuts;
use meiga_core::theme::{Scheme, Theme};
use meiga_win::{colors, profiles};

use crate::integration;
use crate::saver;

/// The most problems that the message box shows: the others are only
/// counted.
const MAX_PROBLEMS: usize = 20;

pub struct Shells {
    config: Config,
    /// Whether the apps are dark or light in Windows, which meiga follows
    /// with `mode = "system"` (subphase 10.2).
    windows: Scheme,
    /// The configuration file, and what meiga read of it last.
    file: ConfigFile,
    /// The environment of meiga, which the configuration and the folders of
    /// the shells use.
    environment: Environment,
    /// The environment of the programs of the tabs, as an environment
    /// block: the one of meiga, with the variables of a terminal and the
    /// path of the script of bash (ADR 0035).
    block: Vec<u16>,
    /// The home folder of the user, where the profiles start.
    home: Option<String>,
    /// The folder of the system, where `wsl.exe` is.
    system: String,
    /// The path of the shell integration that PowerShell loads, unless the
    /// configuration turns it off, or meiga could not write it.
    script: Option<String>,
    /// The `PROMPT` of the tabs of cmd, unless the configuration turns the
    /// shell integration off, or the one of meiga already writes all the marks
    /// (ADR 0034).
    prompt: Option<String>,
    profiles: Profiles,
}

impl Shells {
    /// Reads the configuration and finds the shells. Returns them, and the
    /// problems of the configuration, if it has any. A file that cannot be
    /// read, or is not TOML, is ignored whole: meiga takes the default
    /// values.
    pub fn load() -> (Self, Option<Report>) {
        let environment = profiles::environment();
        let system = profiles::system_folder()
            .or_else(|| {
                environment
                    .get("SystemRoot")
                    .map(|root| format!(r"{root}\System32"))
            })
            .unwrap_or_else(|| r"C:\Windows\System32".to_owned());
        let mut file = ConfigFile::new(config_path(&environment));
        let (config, mut problems, outcome) = match file.look() {
            Change::Same | Change::Missing => (Config::default(), Vec::new(), Outcome::Took),
            Change::Unreadable(error) => (
                Config::default(),
                vec![unreadable(&error)],
                Outcome::Defaults,
            ),
            Change::Read(bytes) => match config::parse(bytes) {
                Ok((config, problems)) => (config, problems, Outcome::Took),
                Err(problem) => (Config::default(), vec![problem], Outcome::Defaults),
            },
        };
        language::set(config.language);
        let taken = Taken::new(&config, &environment, &system);
        problems.extend(taken.problems);
        let report = file.report(problems, outcome);
        let shells = Self {
            config,
            windows: colors::app_scheme(),
            file,
            block: taken.block,
            home: environment.get("USERPROFILE"),
            environment,
            system,
            script: taken.script,
            prompt: taken.prompt,
            profiles: taken.profiles,
        };
        (shells, report)
    }

    /// Reads the configuration again, if its file changed since meiga last
    /// read it, and finds the shells again with it (subphase 8.4): the window
    /// asks when it gets the focus back. A file that cannot be read, or is
    /// not TOML, is ignored whole, as when meiga starts, but meiga keeps the
    /// configuration that it had, as Windows Terminal does; without the file,
    /// meiga takes the default values. The problems of each version of the
    /// file are told once.
    pub fn reload(&mut self) -> Reload {
        let (config, problems) = match self.file.look() {
            Change::Same => return Reload::Unchanged,
            Change::Missing => (Config::default(), Vec::new()),
            Change::Unreadable(error) => {
                let report = self.file.report(vec![unreadable(&error)], Outcome::Kept);
                return report.map_or(Reload::Unchanged, Reload::Ignored);
            }
            Change::Read(bytes) => match config::parse(bytes) {
                Ok(read) => read,
                Err(problem) => {
                    let report = self.file.report(vec![problem], Outcome::Kept);
                    return report.map_or(Reload::Unchanged, Reload::Ignored);
                }
            },
        };
        let problems = self.take(config, problems);
        Reload::Changed(self.file.report(problems, Outcome::Took))
    }

    /// Changes the configuration file with `edits`, the ones of the settings
    /// page, and takes what it says then (subphase 10.1). The file may have
    /// changed since meiga last read it: its other values count too. Without
    /// a file, meiga creates it first, with the example, as
    /// [`Self::config_to_open`] does. If meiga cannot change it, as when it
    /// is not TOML, the file and the configuration stay as they were, and
    /// the problem tells why. What else is wrong in the file is not told
    /// again: it was when meiga read it.
    pub fn change(&mut self, edits: &[Edit]) -> Result<(), Problem> {
        let path = self.file.path.as_deref().ok_or_else(|| {
            Problem::new(
                None,
                language::pick(
                    "there is no folder of application data to write it in",
                    "non hai un cartafol de datos de aplicacións onde escribilo",
                ),
            )
        })?;
        let bytes = change_file(path, edits)?;
        let (config, problems) = config::parse(&bytes)?;
        // meiga knows what the file has, but not its time: the next look
        // reads it once, and finds the same.
        self.file.last = Last::Read {
            modified: None,
            size: bytes.len() as u64,
            bytes,
        };
        self.take(config, problems);
        Ok(())
    }

    /// Takes `config`, which the file has now, and finds the shells again
    /// with it. Returns `problems`, the ones of the file, and those of its
    /// profiles after them.
    fn take(&mut self, config: Config, mut problems: Vec<Problem>) -> Vec<Problem> {
        language::set(config.language);
        let taken = Taken::new(&config, &self.environment, &self.system);
        problems.extend(taken.problems);
        self.config = config;
        self.profiles = taken.profiles;
        self.script = taken.script;
        self.prompt = taken.prompt;
        self.block = taken.block;
        problems
    }

    /// The configuration that meiga has now, which the settings page shows.
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// `report`, the problems of the configuration that meiga read last, or
    /// none, with `problem` too, in its place among them: a problem that
    /// meiga finds once it uses the configuration, as a font that is not
    /// installed.
    pub fn with_problem(&self, report: Option<Report>, problem: Problem) -> Option<Report> {
        match report {
            Some(mut report) => {
                report.problems.push(problem);
                config::sort(&mut report.problems);
                Some(report)
            }
            None => self.file.report(vec![problem], Outcome::Took),
        }
    }

    /// The path of the configuration file, to open it, once it is there
    /// (subphase 8.4): if it is not, meiga creates it, and its folder, with
    /// the example, whose settings are commented with their default values
    /// (`config::EXAMPLE`). `None` without a folder of application data. If
    /// meiga cannot create it, its path and why.
    pub fn config_to_open(&self) -> Result<Option<&str>, (&str, io::Error)> {
        let Some(path) = self.file.path.as_deref() else {
            return Ok(None);
        };
        create_example(Path::new(path))
            .map(|()| Some(path))
            .map_err(|error| (path, error))
    }

    /// Finds the shells again, which may have been installed or removed
    /// meanwhile. The problems of the configuration were already told.
    pub fn refresh(&mut self) {
        let detected = profiles::detect(&self.environment, &self.system);
        self.profiles = Profiles::merge(detected, &self.config, &self.environment).0;
    }

    pub const fn profiles(&self) -> &Profiles {
        &self.profiles
    }

    /// What a tab of the profile at `index` of the menu runs.
    pub fn launch(&self, index: usize) -> Option<Launch> {
        let profile = self.profiles.list().get(index)?;
        Some(profile.launch(self.home.as_deref(), &self.system, self.integration()))
    }

    /// What a tab of the default profile runs.
    pub fn default_launch(&self) -> Launch {
        self.profiles.default_profile().launch(
            self.home.as_deref(),
            &self.system,
            self.integration(),
        )
    }

    /// What a tab of `command`, the program of the command line of meiga,
    /// runs.
    pub fn command_line(&self, command: &str) -> Launch {
        Launch::command_line(command, self.integration())
    }

    /// What a tab of the saved session runs, whose program was `program`
    /// (ADR 0050): the profile of its name, as the shells are now, or else
    /// the default one, whose tab it is from then on; or the command line of
    /// meiga that it ran.
    pub fn saved_launch(&self, program: &Program) -> Launch {
        match program {
            Program::Profile(name) => self
                .profiles
                .list()
                .iter()
                .find(|profile| profile.name == *name)
                .map_or_else(
                    || self.default_launch(),
                    |profile| {
                        profile.launch(self.home.as_deref(), &self.system, self.integration())
                    },
                ),
            Program::Command(command) => self.command_line(command),
        }
    }

    /// Whether meiga restores the saved session, and saves it: `session =
    /// false` in `config.toml` turns both off (ADR 0050).
    pub const fn session(&self) -> bool {
        self.config.session
    }

    /// Whether a tab shows a ring that turns while something works in it:
    /// `spinner = false` in `config.toml` turns it off (ADR 0068).
    pub const fn spinner(&self) -> bool {
        self.config.spinner
    }

    /// Where the tabs go, in the bar or in a column, as the table `[tabs]` of
    /// `config.toml` says (ADR 0069).
    pub const fn tabs(&self) -> config::Tabs {
        self.config.tabs
    }

    /// The home folder of the user, which the name of a folder shows as `~`
    /// (ADR 0036).
    pub fn home(&self) -> Option<&str> {
        self.home.as_deref()
    }

    /// The folder of the system, where `wsl.exe` is.
    pub fn system(&self) -> &str {
        &self.system
    }

    /// The folder of the local data of the user, `%LOCALAPPDATA%` in the
    /// environment of meiga, where it keeps the saved session (ADR 0049).
    pub fn local_data(&self) -> Option<String> {
        self.environment.get("LOCALAPPDATA")
    }

    /// What the shell integration gives the shells.
    fn integration(&self) -> Integration<'_> {
        Integration {
            script: self.script.as_deref(),
            prompt: self.prompt.as_deref(),
        }
    }

    /// The environment block of the programs of the tabs.
    pub fn environment(&self) -> &[u16] {
        &self.block
    }

    /// The shortcuts of meiga, with the ones of the configuration over
    /// them.
    pub fn shortcuts(&self) -> Shortcuts {
        Shortcuts::new(&self.config.shortcuts)
    }

    /// The look of meiga that the configuration says (ADR 0054 and ADR
    /// 0055).
    pub const fn appearance(&self) -> &Appearance {
        &self.config.appearance
    }

    /// Whether meiga is dark or light now: what the configuration says, or
    /// what Windows says for its apps, if meiga follows it (subphase 10.2,
    /// ADR 0067).
    pub const fn scheme(&self) -> Scheme {
        self.config.appearance.mode.scheme(self.windows)
    }

    /// The theme of meiga now: the dark one of the configuration, or the
    /// light one.
    pub const fn theme(&self) -> &Theme {
        self.config.appearance.theme_of(self.scheme())
    }

    /// The apps are `windows`, dark or light, in Windows from now on. Returns
    /// whether the theme of meiga is another one then, because it follows
    /// Windows.
    pub fn take_windows(&mut self, windows: Scheme) -> bool {
        let before = self.scheme();
        self.windows = windows;
        self.scheme() != before
    }

    /// The names of the folders that the search of the explorer skips: the
    /// ones of the configuration, or else the usual ones.
    pub fn ignored(&self) -> Vec<String> {
        self.config.explorer_ignore.clone().unwrap_or_else(|| {
            explorer::IGNORED
                .iter()
                .map(|&name| name.to_owned())
                .collect()
        })
    }

    /// The favourite folders of the configuration, with its variables and the
    /// home folder in their places (ADR 0070).
    pub fn favorites(&self) -> Favorites {
        let texts = &self.config.explorer_favorites;
        Favorites::new(texts, self.home.as_deref(), &self.environment)
    }

    /// How many frames per second meiga draws at most (ADR 0017).
    pub const fn max_fps(&self) -> MaxFps {
        self.config.max_fps
    }

    /// Which tabs close when their program ends (ADR 0024).
    pub const fn close_on_exit(&self) -> CloseOnExit {
        self.config.close_on_exit
    }

    /// How the bell of a tab warns.
    pub const fn bell(&self) -> Bell {
        self.config.bell
    }

    /// How many lines of history each tab keeps (subphase 8.6).
    pub const fn history_size(&self) -> usize {
        self.config.history_size
    }
}

/// What meiga found when it read the configuration file again (subphase
/// 8.4).
#[derive(Debug)]
pub enum Reload {
    /// The file did not change since meiga last read it.
    Unchanged,
    /// The configuration may be another one: meiga takes what the file says
    /// now, or the default values without the file, but what is wrong,
    /// which the report tells, if there is something.
    Changed(Option<Report>),
    /// The file changed, but meiga could not read it, or it is not TOML:
    /// meiga keeps the configuration that it had, and the report tells why.
    Ignored(Report),
}

/// The problems of the configuration, which meiga tells once its window is
/// on the screen, or when it reads the file again.
#[derive(Debug)]
pub struct Report {
    path: String,
    problems: Vec<Problem>,
    outcome: Outcome,
}

/// What meiga did with a file that has problems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    /// It took what the file says, without what is wrong, which has its
    /// default value.
    Took,
    /// It ignored the whole file, and takes the default values: when it
    /// starts.
    Defaults,
    /// It ignored the whole file, and keeps the configuration that it had:
    /// when it reads the file again.
    Kept,
}

impl Report {
    /// The text of the message box.
    pub fn text(&self) -> String {
        let mut text = phrase!(
            "There are errors in {}:\n\n",
            "Hai erros en {}:\n\n",
            self.path
        );
        for problem in self.problems.iter().take(MAX_PROBLEMS) {
            text.push_str(&problem.to_string());
            text.push('\n');
        }
        if let Some(more) = self.problems.len().checked_sub(MAX_PROBLEMS)
            && more > 0
        {
            text.push_str(&phrase!("…and {more} more\n", "…e {more} máis\n"));
        }
        text.push('\n');
        text.push_str(match self.outcome {
            Outcome::Took => language::pick(
                "meiga ignored them, and uses its default values instead.",
                "meiga ignorounos, e usa os seus valores por defecto no seu lugar.",
            ),
            Outcome::Defaults => language::pick(
                "meiga ignored the file, and uses its default values.",
                "meiga ignorou o ficheiro, e usa os seus valores por defecto.",
            ),
            Outcome::Kept => language::pick(
                "meiga ignored the file, and keeps the configuration it had.",
                "meiga ignorou o ficheiro, e conserva a configuración que tiña.",
            ),
        });
        text
    }
}

/// The configuration file, and what meiga found in it the last time that it
/// looked: when the window gets the focus back, meiga reads it again only if
/// it changed (subphase 8.4).
struct ConfigFile {
    /// Where it is, if the user has a folder of application data.
    path: Option<String>,
    last: Last,
}

/// What meiga found in the configuration file the last time that it looked.
#[derive(Debug, PartialEq, Eq)]
enum Last {
    /// It did not look yet.
    Nothing,
    /// There was no file, or no folder for it.
    Missing,
    /// There was a file that it could not read.
    Unreadable,
    /// There was a file with `bytes`, written at `modified`, if Windows gave
    /// the time, of `size` bytes.
    Read {
        modified: Option<SystemTime>,
        size: u64,
        bytes: Vec<u8>,
    },
}

/// What the configuration file has now, after the last time that meiga
/// looked.
#[derive(Debug)]
enum Change<'a> {
    /// The same: the same time and size, or else the same bytes.
    Same,
    /// No file, after another thing.
    Missing,
    /// A file that cannot be read, because of this, after another thing.
    Unreadable(io::Error),
    /// A file with these bytes, after another thing.
    Read(&'a [u8]),
}

impl ConfigFile {
    const fn new(path: Option<String>) -> Self {
        Self {
            path,
            last: Last::Nothing,
        }
    }

    /// Looks at the file, and says what it has now, after the last time. A
    /// file with the same time of modification and the same size as the last
    /// time is not read again; another one is, and is the same if its bytes
    /// are, as when an editor saves it without changes.
    fn look(&mut self) -> Change<'_> {
        let Some(path) = self.path.as_deref() else {
            return match mem::replace(&mut self.last, Last::Missing) {
                Last::Missing => Change::Same,
                _ => Change::Missing,
            };
        };
        let found = match fs::metadata(path) {
            Ok(metadata) => {
                let (modified, size) = (metadata.modified().ok(), metadata.len());
                if let Last::Read {
                    modified: last_modified,
                    size: last_size,
                    ..
                } = &self.last
                    && modified.is_some()
                    && (*last_modified, *last_size) == (modified, size)
                {
                    return Change::Same;
                }
                read_file(path).map(|bytes| Last::Read {
                    modified,
                    size,
                    bytes,
                })
            }
            Err(error) => Err(error),
        };
        let found = match found {
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Last::Missing,
            Err(error) => {
                return match mem::replace(&mut self.last, Last::Unreadable) {
                    Last::Unreadable => Change::Same,
                    _ => Change::Unreadable(error),
                };
            }
        };
        let same = match (&self.last, &found) {
            (Last::Missing, Last::Missing) => true,
            (Last::Read { bytes: last, .. }, Last::Read { bytes, .. }) => last == bytes,
            _ => false,
        };
        self.last = found;
        match &self.last {
            _ if same => Change::Same,
            Last::Read { bytes, .. } => Change::Read(bytes),
            _ => Change::Missing,
        }
    }

    /// The report of `problems`, which meiga found in the file, after which
    /// it did what `outcome` says, if there are any, and the file has a
    /// path.
    fn report(&self, mut problems: Vec<Problem>, outcome: Outcome) -> Option<Report> {
        if problems.is_empty() {
            return None;
        }
        config::sort(&mut problems);
        Some(Report {
            path: self.path.clone()?,
            problems,
            outcome,
        })
    }
}

/// The problem of a configuration file that cannot be read, because of
/// `error`.
fn unreadable(error: &io::Error) -> Problem {
    Problem::new(
        None,
        phrase!(
            "could not read the file: {error}",
            "non se puido ler o ficheiro: {error}"
        ),
    )
}

/// What the shells take from a configuration: the profiles, with the
/// problems of its entries; the shell integration, unless it turns it off;
/// and the environment of the programs of the tabs.
struct Taken {
    profiles: Profiles,
    problems: Vec<Problem>,
    script: Option<String>,
    prompt: Option<String>,
    block: Vec<u16>,
}

impl Taken {
    /// What the shells take from `config`, with `environment`, the one of
    /// meiga, and `system`, the folder of the system, where they find the
    /// shells.
    fn new(config: &Config, environment: &Environment, system: &str) -> Self {
        let detected = profiles::detect(environment, system);
        let (profiles, problems) = Profiles::merge(detected, config, environment);
        let local = local_folder(config, environment);
        let script = install(local.as_deref(), integration::POWERSHELL);
        let bash = install(local.as_deref(), integration::BASH);
        Self {
            profiles,
            problems,
            script,
            prompt: cmd_prompt(config, environment),
            block: terminal_environment(environment, bash.as_deref()).block(),
        }
    }
}

/// The folder of the local data of the user, from `environment`, the one of
/// meiga, where meiga writes the scripts of the shell integration, unless
/// `config` turns it off.
fn local_folder(config: &Config, environment: &Environment) -> Option<String> {
    config
        .shell_integration
        .then(|| environment.get("LOCALAPPDATA"))
        .flatten()
}

/// Writes `script` to `local`, if there is a folder of the local data of the
/// user. Returns its path, if the shells have a script to load there.
fn install(local: Option<&str>, script: integration::Script) -> Option<String> {
    local
        .and_then(|local| integration::path(local, script))
        .filter(|path| integration::install(Path::new(path), script))
}

/// The environment of the programs of the tabs: `environment`, the one of
/// meiga, with the variables of a terminal and `MEIGA_BASH`, the path of the
/// script of bash, if there is one (ADR 0035).
fn terminal_environment(environment: &Environment, bash: Option<&str>) -> Environment {
    let mut terminal = environment.clone();
    environment::prepare(&mut terminal, env!("CARGO_PKG_VERSION"));
    environment::share_bash_script(&mut terminal, bash);
    terminal
}

/// The `PROMPT` of the tabs of cmd (ADR 0034): the one of `environment`, the
/// environment of meiga, with the marks that it does not write yet, unless
/// `config` turns the shell integration off.
fn cmd_prompt(config: &Config, environment: &Environment) -> Option<String> {
    config
        .shell_integration
        .then(|| shell::cmd_prompt(environment.get(shell::PROMPT).as_deref()))
        .flatten()
}

/// The path of the configuration file, if the user has a folder of
/// application data.
fn config_path(environment: &Environment) -> Option<String> {
    environment
        .get("APPDATA")
        .map(|folder| format!(r"{folder}\meiga\config.toml"))
}

/// Creates the configuration file at `path`, and its folder, with the
/// example, if it is not there: a file that is there stays as it is.
fn create_example(path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    match File::options().write(true).create_new(true).open(path) {
        Ok(mut file) => file.write_all(config::EXAMPLE.as_bytes()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// Changes the configuration file at `path` with `edits`, and returns what it
/// has then: if it is not there, meiga creates it first, with the example.
/// The new file takes the place of the old one at once ([`saver::write`]):
/// another meiga, or an editor, finds one of the two, whole. If `path` is a
/// link, as with the configurations that a user keeps in a repository, it
/// stays as one, and the file that changes is the one that it points to.
fn change_file(path: &str, edits: &[Edit]) -> Result<Vec<u8>, Problem> {
    let failed = |what: &str, error: io::Error| {
        Problem::new(
            None,
            phrase!(
                "could not {what} the file: {error}",
                "non se puido {what} o ficheiro: {error}"
            ),
        )
    };
    let link = Path::new(path);
    create_example(link).map_err(|error| failed(language::pick("create", "crear"), error))?;
    let bytes = read_file(path).map_err(|error| unreadable(&error))?;
    let changed = edit::apply(&bytes, edits)?;
    if changed != bytes {
        let file = fs::canonicalize(link).unwrap_or_else(|_| link.to_owned());
        saver::write(&file, &changed)
            .map_err(|error| failed(language::pick("write", "escribir"), error))?;
    }
    Ok(changed)
}

/// The contents of the file at `path`, up to a byte more than the largest
/// configuration, which is enough to know that it is too large.
fn read_file(path: &str) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;

    use meiga_core::config::edit::{Effect, Place};
    use meiga_core::config::{Mode, Position};
    use meiga_core::explorer::favorite::Favorite;
    use meiga_core::profile::{COMMAND_PROMPT, Folder, POWERSHELL, Profile};
    use meiga_core::theme;

    use super::*;

    #[test]
    fn the_prompt_of_cmd_comes_from_the_environment_of_meiga_unless_the_integration_is_off() {
        let on = Config::default();
        let mut environment = Environment::default();
        assert_eq!(cmd_prompt(&on, &environment), shell::cmd_prompt(None));
        // Its name does not distinguish upper and lower case.
        environment.set("Prompt", "$P$_$G");
        let wrapped = shell::cmd_prompt(Some("$P$_$G"));
        assert_ne!(wrapped, shell::cmd_prompt(None));
        assert_eq!(cmd_prompt(&on, &environment), wrapped);
        let off = Config {
            shell_integration: false,
            ..Config::default()
        };
        assert_eq!(cmd_prompt(&off, &environment), None);
    }

    #[test]
    fn the_tabs_of_each_shell_get_its_shell_integration_however_they_open() {
        let profile = |name: &str, command: &str| Profile {
            name: name.to_owned(),
            command: command.to_owned(),
            folder: Folder::Home,
        };
        let detected = vec![
            profile(POWERSHELL, "pwsh.exe"),
            profile(COMMAND_PROMPT, r"C:\WINDOWS\system32\cmd.exe"),
        ];
        let config = Config::default();
        let environment = Environment::default();
        let shells = Shells {
            profiles: Profiles::merge(detected, &config, &environment).0,
            config,
            windows: Scheme::Dark,
            file: ConfigFile::new(None),
            environment,
            block: Vec::new(),
            home: Some(r"C:\Users\ana".to_owned()),
            system: r"C:\WINDOWS\system32".to_owned(),
            script: Some(r"C:\Users\ana\AppData\Local\meiga\meiga.ps1".to_owned()),
            prompt: Some("$P$G!".to_owned()),
        };
        let load = shell::powershell_integration(
            "pwsh.exe",
            r"C:\Users\ana\AppData\Local\meiga\meiga.ps1",
        );
        assert!(load.is_some());
        // From the menu, or with a shortcut.
        let pwsh = shells.launch(0).unwrap();
        assert_eq!((&pwsh.integration, &pwsh.prompt), (&load, &None));
        let cmd = shells.launch(1).unwrap();
        assert_eq!(
            (cmd.integration.as_deref(), cmd.prompt.as_deref()),
            (None, Some("$P$G!"))
        );
        assert_eq!(shells.launch(2), None);
        // The default profile, and the program of the command line of meiga.
        assert_eq!(shells.default_launch(), pwsh);
        let line = shells.command_line("cmd /k vcvars64.bat");
        assert_eq!(line.prompt.as_deref(), Some("$P$G!"));
        assert_eq!(shells.command_line("pwsh.exe").integration, load);
        // A copy of a `wsl.exe` of the folder of the system, on the command
        // line, goes to the folder of its shell (ADR 0036).
        let wsl = shells.command_line(r"C:\WINDOWS\system32\wsl.exe -d Ubuntu");
        let srv = meiga_core::term::Folder::Url {
            host: "ana-pc".to_owned(),
            path: "/srv".to_owned(),
        };
        assert_eq!(
            wsl.in_folder(&srv, shells.system(), None)
                .map(|copy| copy.command),
            Some(r#""C:\WINDOWS\system32\wsl.exe" --cd "/srv" -d Ubuntu"#.to_owned())
        );
    }

    #[test]
    fn a_tab_of_the_saved_session_runs_its_profile_or_else_the_default_one() {
        let profile = |name: &str, command: &str| Profile {
            name: name.to_owned(),
            command: command.to_owned(),
            folder: Folder::Home,
        };
        let detected = vec![
            profile(POWERSHELL, "pwsh.exe"),
            profile(COMMAND_PROMPT, r"C:\WINDOWS\system32\cmd.exe"),
        ];
        let config = Config::default();
        let environment = Environment::default();
        let shells = Shells {
            profiles: Profiles::merge(detected, &config, &environment).0,
            config,
            windows: Scheme::Dark,
            file: ConfigFile::new(None),
            environment,
            block: Vec::new(),
            home: Some(r"C:\Users\ana".to_owned()),
            system: r"C:\WINDOWS\system32".to_owned(),
            script: Some(r"C:\Users\ana\AppData\Local\meiga\meiga.ps1".to_owned()),
            prompt: Some("$P$G!".to_owned()),
        };
        // Its profile, by its name, as the shells are now: not the first one.
        let cmd = shells.saved_launch(&Program::Profile(COMMAND_PROMPT.to_owned()));
        assert_eq!(Some(&cmd), shells.launch(1).as_ref());
        assert_eq!(cmd.prompt.as_deref(), Some("$P$G!"));
        // A profile that is not there any more, also one whose name has
        // another case, since the names are exact, as in the configuration:
        // the default one, which the tab keeps from then on.
        for gone in ["Ubuntu", "command prompt"] {
            let launch = shells.saved_launch(&Program::Profile(gone.to_owned()));
            assert_eq!(launch, shells.default_launch(), "{gone}");
            assert_eq!(launch.program, Program::Profile(POWERSHELL.to_owned()));
        }
        // The command line of meiga, with its shell integration.
        let line = "cmd /k vcvars64.bat";
        let saved = shells.saved_launch(&Program::Command(line.to_owned()));
        assert_eq!(saved, shells.command_line(line));
        assert_eq!(saved.prompt.as_deref(), Some("$P$G!"));
    }

    #[test]
    fn the_search_of_the_explorer_skips_the_folders_of_the_configuration_or_the_usual_ones() {
        let shells = |config: Config| {
            let environment = Environment::default();
            Shells {
                profiles: Profiles::merge(Vec::new(), &config, &environment).0,
                config,
                windows: Scheme::Dark,
                file: ConfigFile::new(None),
                environment,
                block: Vec::new(),
                home: None,
                system: String::new(),
                script: None,
                prompt: None,
            }
        };
        assert_eq!(shells(Config::default()).ignored(), explorer::IGNORED);
        let config = Config {
            explorer_ignore: Some(vec!["dist".to_owned()]),
            ..Config::default()
        };
        assert_eq!(shells(config).ignored(), ["dist"]);
    }

    #[test]
    fn the_favourites_have_the_variables_and_the_home_folder_of_meiga() {
        let mut environment = Environment::default();
        environment.set("SRC", r"D:\src");
        let shells = Shells {
            config: Config {
                explorer_favorites: vec![r"~\docs".to_owned(), r"%SRC%\x".to_owned()],
                ..Config::default()
            },
            environment,
            home: Some(r"C:\h".to_owned()),
            ..reading(Path::new("config.toml"))
        };
        let favorites = shells.favorites();
        let paths: Vec<&str> = favorites.list().iter().map(Favorite::path).collect();
        assert_eq!(paths, [r"C:\h\docs", r"D:\src\x"]);
    }

    #[test]
    fn the_theme_is_the_one_of_the_mode_or_follows_windows() {
        let shells = |mode| {
            let config = Config {
                appearance: Appearance {
                    mode,
                    theme: theme::NOITE,
                    ..Appearance::default()
                },
                ..Config::default()
            };
            let environment = Environment::default();
            Shells {
                profiles: Profiles::merge(Vec::new(), &config, &environment).0,
                config,
                windows: Scheme::Dark,
                file: ConfigFile::new(None),
                environment,
                block: Vec::new(),
                home: None,
                system: String::new(),
                script: None,
                prompt: None,
            }
        };
        let (dark, light) = (&theme::NOITE, &theme::CLAREIRA);
        // Dark or light, whatever Windows says.
        for (mode, theme) in [(Mode::Dark, dark), (Mode::Light, light)] {
            let mut shells = shells(mode);
            for windows in [Scheme::Dark, Scheme::Light, Scheme::Dark] {
                assert!(!shells.take_windows(windows), "{mode:?} {windows:?}");
                assert_eq!(shells.theme(), theme, "{mode:?} {windows:?}");
            }
            assert_eq!(shells.scheme(), theme.scheme());
        }
        // As Windows: the theme changes with it, and only then.
        let mut shells = shells(Mode::System);
        assert_eq!((shells.scheme(), shells.theme()), (Scheme::Dark, dark));
        assert!(!shells.take_windows(Scheme::Dark));
        assert!(shells.take_windows(Scheme::Light));
        assert_eq!((shells.scheme(), shells.theme()), (Scheme::Light, light));
        assert!(!shells.take_windows(Scheme::Light));
        assert!(shells.take_windows(Scheme::Dark));
        assert_eq!(shells.theme(), dark);
    }

    #[test]
    fn the_tabs_get_the_script_of_bash_unless_the_integration_is_off() {
        let local = std::env::temp_dir().join(format!(
            "meiga-shells-{}-Local O'Brien Ó",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&local);
        let mut environment = Environment::default();
        environment.set("LOCALAPPDATA", local.to_str().unwrap());
        // The one of another meiga, whose tab started this one.
        environment.set("MEIGA_BASH", r"C:\old\meiga.bash");
        let off = Config {
            shell_integration: false,
            ..Config::default()
        };
        assert_eq!(local_folder(&off, &environment), None);
        assert_eq!(install(None, integration::BASH), None);
        let on = Config::default();
        let folder = local_folder(&on, &environment);
        assert_eq!(folder.as_deref(), local.to_str());
        let bash = install(folder.as_deref(), integration::BASH).unwrap();
        assert_eq!(
            std::fs::read_to_string(&bash).unwrap(),
            integration::BASH.text
        );
        let tabs = terminal_environment(&environment, Some(&bash));
        assert_eq!(tabs.get("MEIGA_BASH"), Some(bash));
        assert_eq!(
            tabs.get("WSLENV").as_deref(),
            Some("TERM_PROGRAM:TERM_PROGRAM_VERSION:COLORTERM:MEIGA_BASH/p")
        );
        assert_eq!(tabs.get("TERM_PROGRAM").as_deref(), Some("meiga"));
        // Off, the tabs do not get the one that meiga got either; meiga
        // keeps its own environment as it was.
        let tabs = terminal_environment(&environment, None);
        assert_eq!(tabs.get("MEIGA_BASH"), None);
        assert_eq!(
            tabs.get("WSLENV").as_deref(),
            Some("TERM_PROGRAM:TERM_PROGRAM_VERSION:COLORTERM")
        );
        assert_eq!(
            environment.get("MEIGA_BASH").as_deref(),
            Some(r"C:\old\meiga.bash")
        );
        std::fs::remove_dir_all(&local).unwrap();
    }

    #[test]
    fn the_report_says_where_each_problem_is_and_what_meiga_did() {
        let problem =
            |line| Problem::new(Some(Position { line, column: 3 }), "unknown key `colour`");
        let report = Report {
            path: r"C:\Users\ana\AppData\Roaming\meiga\config.toml".to_owned(),
            problems: vec![
                problem(2),
                Problem::new(None, "all the profiles are hidden"),
            ],
            outcome: Outcome::Took,
        };
        assert_eq!(
            report.text(),
            "There are errors in C:\\Users\\ana\\AppData\\Roaming\\meiga\\config.toml:\n\n\
             Line 2, column 3: unknown key `colour`\n\
             all the profiles are hidden\n\n\
             meiga ignored them, and uses its default values instead."
        );
        // Only the first ones, and how many more.
        let report = Report {
            problems: (1..=23).map(problem).collect(),
            outcome: Outcome::Defaults,
            ..report
        };
        let text = report.text();
        assert!(text.contains("Line 20, column 3"), "{text}");
        assert!(!text.contains("Line 21, column 3"), "{text}");
        assert!(
            text.ends_with("…and 3 more\n\nmeiga ignored the file, and uses its default values."),
            "{text}"
        );
        // When it reads the file again, it keeps what it had.
        let report = Report {
            problems: vec![Problem::new(None, "the file is not UTF-8 text")],
            outcome: Outcome::Kept,
            ..report
        };
        assert!(
            report.text().ends_with(
                "the file is not UTF-8 text\n\n\
                 meiga ignored the file, and keeps the configuration it had."
            ),
            "{}",
            report.text()
        );
    }

    #[test]
    fn a_problem_found_later_goes_in_its_place_or_in_a_report_of_its_own() {
        let path = r"C:\Users\ana\AppData\Roaming\meiga\config.toml";
        let shells = Shells {
            profiles: Profiles::merge(Vec::new(), &Config::default(), &Environment::default()).0,
            config: Config::default(),
            windows: Scheme::Dark,
            file: ConfigFile::new(Some(path.to_owned())),
            environment: Environment::default(),
            block: Vec::new(),
            home: None,
            system: String::new(),
            script: None,
            prompt: None,
        };
        let at = |line| Some(Position { line, column: 8 });
        let font = Problem::new(
            at(3),
            "`Fira Code` is not installed: meiga uses Cascadia Mono",
        );
        let report = shells.with_problem(None, font.clone()).unwrap();
        assert_eq!(
            (report.path.as_str(), &report.problems[..], report.outcome),
            (path, std::slice::from_ref(&font), Outcome::Took)
        );
        let report = Report {
            path: path.to_owned(),
            problems: vec![
                Problem::new(at(5), "unknown key `x`"),
                Problem::new(at(1), "unknown key `y`"),
            ],
            outcome: Outcome::Took,
        };
        let report = shells.with_problem(Some(report), font.clone()).unwrap();
        let lines: Vec<_> = report.problems.iter().map(|problem| problem.at).collect();
        assert_eq!(lines, [at(1), at(3), at(5)]);
        // Without a folder for the file, nothing can be told of it.
        let shells = Shells {
            file: ConfigFile::new(None),
            ..shells
        };
        assert!(shells.with_problem(None, font).is_none());
    }

    #[test]
    fn the_file_is_read_again_only_when_it_changes() {
        let folder = std::env::temp_dir().join(format!("meiga-config-file-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("config.toml");
        let mut file = ConfigFile::new(Some(path.to_str().unwrap().to_owned()));
        let bytes = |change: Change<'_>| match change {
            Change::Read(bytes) => Some(String::from_utf8(bytes.to_vec()).unwrap()),
            other => panic!("{other:?}"),
        };
        // Without the file: once.
        assert!(matches!(file.look(), Change::Missing));
        assert!(matches!(file.look(), Change::Same));
        let at = |seconds: u64| {
            let time =
                SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + seconds);
            File::options()
                .write(true)
                .open(&path)
                .and_then(|file| file.set_modified(time))
                .unwrap();
        };
        fs::write(&path, "session = false\n").unwrap();
        at(0);
        assert_eq!(bytes(file.look()).as_deref(), Some("session = false\n"));
        assert!(matches!(file.look(), Change::Same));
        // The same bytes, saved again later, are the same; others are not,
        // also of the same size.
        at(2);
        assert!(matches!(file.look(), Change::Same));
        fs::write(&path, "session = true \n").unwrap();
        at(4);
        assert_eq!(bytes(file.look()).as_deref(), Some("session = true \n"));
        // The same time and size are enough: the file is not read.
        fs::write(&path, "session = false\n").unwrap();
        at(4);
        assert!(matches!(file.look(), Change::Same));
        at(6);
        assert_eq!(bytes(file.look()).as_deref(), Some("session = false\n"));
        // A file that cannot be read, once, as a folder in its place.
        fs::remove_file(&path).unwrap();
        assert!(matches!(file.look(), Change::Missing));
        fs::create_dir(&path).unwrap();
        assert!(matches!(file.look(), Change::Unreadable(_)));
        assert!(matches!(file.look(), Change::Same));
        fs::remove_dir(&path).unwrap();
        assert!(matches!(file.look(), Change::Missing));
        fs::write(&path, "").unwrap();
        assert_eq!(bytes(file.look()).as_deref(), Some(""));
        // Without a folder of application data, there is never a file.
        let mut none = ConfigFile::new(None);
        assert!(matches!(none.look(), Change::Missing));
        assert!(matches!(none.look(), Change::Same));
        fs::remove_dir_all(&folder).unwrap();
    }

    /// Shells that read their configuration at `path`, which do not find
    /// shells of their own: the ones of Windows.
    fn reading(path: &Path) -> Shells {
        let config = Config::default();
        let environment = Environment::default();
        Shells {
            profiles: Profiles::merge(Vec::new(), &config, &environment).0,
            config,
            windows: Scheme::Dark,
            file: ConfigFile::new(Some(path.to_str().unwrap().to_owned())),
            environment,
            block: Vec::new(),
            home: None,
            system: r"C:\Windows\System32".to_owned(),
            script: None,
            prompt: None,
        }
    }

    /// Writes `text` at `path`, as written `seconds` after a moment.
    fn write_at(path: &Path, text: &str, seconds: u64) {
        fs::write(path, text).unwrap();
        let time = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + seconds);
        File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(time))
            .unwrap();
    }

    #[test]
    fn a_new_configuration_is_taken_and_a_broken_one_keeps_the_last_one() {
        let folder =
            std::env::temp_dir().join(format!("meiga-config-reload-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("config.toml");
        let mut shells = reading(&path);
        write_at(&path, "session = false\nmax_fps = 30\nspinner = false\n", 0);
        assert!(matches!(shells.reload(), Reload::Changed(None)));
        assert_eq!(
            (shells.session(), shells.max_fps(), shells.spinner()),
            (false, MaxFps::Thirty, false)
        );
        assert!(matches!(shells.reload(), Reload::Unchanged));
        // Not TOML: the configuration of before stays, and the box says it
        // once.
        write_at(&path, "session = \n", 2);
        let Reload::Ignored(report) = shells.reload() else {
            panic!("not ignored");
        };
        assert_eq!(report.outcome, Outcome::Kept);
        assert_eq!(
            (shells.session(), shells.max_fps()),
            (false, MaxFps::Thirty)
        );
        assert!(matches!(shells.reload(), Reload::Unchanged));
        // A wrong value has its default value, and the rest is taken.
        write_at(&path, "max_fps = 45\nbell = \"all\"\n", 4);
        let Reload::Changed(Some(report)) = shells.reload() else {
            panic!("no problems");
        };
        assert_eq!(report.outcome, Outcome::Took);
        assert_eq!(
            report.problems,
            [Problem::new(
                Some(Position {
                    line: 1,
                    column: 11
                }),
                "`max_fps` has to be \"auto\", 30 or 60, not 45"
            )]
        );
        assert_eq!(
            (shells.session(), shells.max_fps(), shells.bell()),
            (true, MaxFps::Auto, Bell::ALL)
        );
        assert!(shells.spinner());
        // Without the file, the default values.
        fs::remove_file(&path).unwrap();
        assert!(matches!(shells.reload(), Reload::Changed(None)));
        assert_eq!(shells.bell(), Bell::TASKBAR);
        assert!(matches!(shells.reload(), Reload::Unchanged));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn opening_the_configuration_creates_it_with_the_example() {
        let folder = std::env::temp_dir().join(format!("meiga-config-open-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        // The folder of meiga is created too.
        let path = folder.join("meiga").join("config.toml");
        let shells = reading(&path);
        assert_eq!(shells.config_to_open().unwrap(), path.to_str());
        assert_eq!(fs::read_to_string(&path).unwrap(), config::EXAMPLE);
        // A file that is there stays as it is.
        fs::write(&path, "session = false\n").unwrap();
        assert_eq!(shells.config_to_open().unwrap(), path.to_str());
        assert_eq!(fs::read_to_string(&path).unwrap(), "session = false\n");
        // A folder that cannot be created: a file in its place.
        let blocked = folder.join("file");
        fs::write(&blocked, "").unwrap();
        let shells = reading(&blocked.join("config.toml"));
        let (at, _) = shells.config_to_open().unwrap_err();
        assert!(at.ends_with(r"file\config.toml"), "{at}");
        // A file that cannot be created in a folder that is there: only a
        // file that is there already is fine.
        let shells = reading(&folder.join("meiga").join("config<.toml"));
        let (_, error) = shells.config_to_open().unwrap_err();
        assert_ne!(error.kind(), io::ErrorKind::AlreadyExists, "{error}");
        // Without a folder of application data, there is nothing to open.
        let shells = Shells {
            file: ConfigFile::new(None),
            ..shells
        };
        assert_eq!(shells.config_to_open().unwrap(), None);
        fs::remove_dir_all(&folder).unwrap();
    }

    /// The change that gives `value` to `key`, one of the first keys of the
    /// file.
    fn edit(key: &'static str, value: &str) -> Edit {
        Edit {
            place: Place::Root(key),
            effect: Effect::Set(value.to_owned()),
        }
    }

    #[test]
    fn a_change_of_the_settings_page_keeps_the_rest_of_the_file_and_meiga_takes_it() {
        let folder =
            std::env::temp_dir().join(format!("meiga-config-change-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        // Without a file, nor its folder, the example is there first.
        let path = folder.join("meiga").join("config.toml");
        let mut shells = reading(&path);
        shells.change(&[edit("max_fps", "30")]).unwrap();
        assert_eq!(shells.max_fps(), MaxFps::Thirty);
        assert_eq!(shells.config().max_fps, MaxFps::Thirty);
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text.replacen("\nmax_fps = 30", "", 1), config::EXAMPLE);
        // meiga already has what it wrote.
        assert!(matches!(shells.reload(), Reload::Unchanged));
        assert!(matches!(shells.reload(), Reload::Unchanged));
        // What someone else wrote since then stays, and meiga takes it too,
        // but it does not tell again what is wrong in it.
        write_at(
            &path,
            "# Mine.\nsession = false # Why not.\nmax_fps = 60\nbell = 3\n",
            0,
        );
        shells.change(&[edit("max_fps", "30")]).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "# Mine.\nsession = false # Why not.\nmax_fps = 30\nbell = 3\n"
        );
        assert_eq!(
            (shells.session(), shells.max_fps(), shells.bell()),
            (false, MaxFps::Thirty, Bell::TASKBAR)
        );
        assert!(matches!(shells.reload(), Reload::Unchanged));
        // A change that leaves the file as it is does not write it.
        write_at(&path, "max_fps = 30\n", 2);
        let written = fs::metadata(&path).unwrap().modified().unwrap();
        shells.change(&[edit("max_fps", "30")]).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), written);
        assert!(shells.session());
        // Nothing of meiga stays next to the file.
        assert_eq!(fs::read_dir(folder.join("meiga")).unwrap().count(), 1);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_file_that_the_settings_page_cannot_change_stays_as_it_was() {
        let folder =
            std::env::temp_dir().join(format!("meiga-config-refused-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("config.toml");
        let mut shells = reading(&path);
        write_at(&path, "max_fps = 30\n", 0);
        assert!(matches!(shells.reload(), Reload::Changed(None)));
        // It is not TOML: the problem says where.
        write_at(&path, "session = \n", 2);
        let problem = shells.change(&[edit("max_fps", "60")]).unwrap_err();
        assert!(
            problem.to_string().starts_with("Line 1, column 11: "),
            "{problem}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "session = \n");
        assert_eq!(shells.max_fps(), MaxFps::Thirty);
        // It is read-only.
        write_at(&path, "max_fps = 30 # Mine.\n", 4);
        let writable = fs::metadata(&path).unwrap().permissions();
        let mut read_only = writable.clone();
        read_only.set_readonly(true);
        fs::set_permissions(&path, read_only).unwrap();
        let problem = shells.change(&[edit("max_fps", "60")]).unwrap_err();
        fs::set_permissions(&path, writable).unwrap();
        assert!(
            problem
                .to_string()
                .starts_with("could not write the file: "),
            "{problem}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "max_fps = 30 # Mine.\n");
        assert_eq!(shells.max_fps(), MaxFps::Thirty);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        // Another program has it open only for itself.
        let alone = File::options().read(true).share_mode(0).open(&path);
        let problem = shells.change(&[edit("max_fps", "60")]).unwrap_err();
        drop(alone.unwrap());
        assert!(
            problem.to_string().starts_with("could not read the file: "),
            "{problem}"
        );
        // A file is in the place of its folder.
        let mut shells = reading(&path.join("config.toml"));
        let problem = shells.change(&[edit("max_fps", "60")]).unwrap_err();
        assert!(
            problem
                .to_string()
                .starts_with("could not create the file: "),
            "{problem}"
        );
        // Without a folder of application data, there is nowhere to write it.
        let mut shells = Shells {
            file: ConfigFile::new(None),
            ..shells
        };
        assert_eq!(
            shells.change(&[edit("max_fps", "60")]),
            Err(Problem::new(
                None,
                "there is no folder of application data to write it in"
            ))
        );
        assert_eq!(shells.max_fps(), MaxFps::Auto);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_configuration_that_is_a_link_stays_as_one_when_the_settings_page_changes_it() {
        let folder = std::env::temp_dir().join(format!("meiga-config-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("mine")).unwrap();
        let file = folder.join("mine").join("meiga.toml");
        fs::write(&file, "max_fps = 60\n").unwrap();
        let link = folder.join("config.toml");
        // Windows only lets administrators create them, and everyone in the
        // developer mode.
        if std::os::windows::fs::symlink_file(&file, &link).is_ok() {
            let mut shells = reading(&link);
            shells.change(&[edit("max_fps", "30")]).unwrap();
            assert_eq!(shells.max_fps(), MaxFps::Thirty);
            assert_eq!(fs::read_to_string(&file).unwrap(), "max_fps = 30\n");
            assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}
