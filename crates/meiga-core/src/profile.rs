//! The profiles of the tabs (ADR 0022): the shells that meiga finds on the
//! computer, with what the configuration changes, hides or adds, and how a
//! session starts each of them.
//!
//! A profile has a name, which the menu shows and the tab too, until its
//! program gives a title; a command line; and the folder where it starts:
//! the home one, unless the configuration says another. The programs of WSL
//! start in the home folder of Linux: as in Windows Terminal, `wsl.exe`
//! gets the folder as `--cd`, and `~` is the home one.

use crate::config::{Config, Problem};
use crate::environment::Environment;
use crate::language;
use crate::phrase;
use crate::prompt;
use crate::saved::Program;
use crate::shell::{self, Integration};
use crate::term::Folder as ShellFolder;
use crate::wsl::Distribution;

/// The names of the profiles that meiga finds, in the order of the menu.
/// The distributions of WSL, between Command Prompt and Git Bash, have their
/// own names.
pub const POWERSHELL: &str = "PowerShell";
pub const WINDOWS_POWERSHELL: &str = "Windows PowerShell";
pub const COMMAND_PROMPT: &str = "Command Prompt";
pub const GIT_BASH: &str = "Git Bash";

/// The folder where a profile starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Folder {
    /// The home folder: for WSL, the one of Linux; for the other programs,
    /// the one of the user in Windows, `%USERPROFILE%`.
    Home,
    /// A folder of Windows or, for WSL, any that `wsl.exe --cd` takes.
    Path(String),
}

impl Folder {
    /// The folder of a `directory` of the configuration: `~` is the home
    /// one.
    pub fn of(directory: String) -> Self {
        if directory == "~" {
            Self::Home
        } else {
            Self::Path(directory)
        }
    }
}

/// A profile of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    /// The program and its arguments, quoted as the program reads them.
    pub command: String,
    pub folder: Folder,
}

impl Profile {
    /// How a session starts it, with `home` as the home folder of the user,
    /// if Windows gives one, and `system` as the folder of the system, where
    /// `wsl.exe` is. With `integration`, the shell integration, a PowerShell
    /// loads its script (ADR 0033), and cmd gets its `PROMPT` (ADR 0034).
    pub fn launch(&self, home: Option<&str>, system: &str, integration: Integration<'_>) -> Launch {
        let wsl = wsl(&self.command, system).map(|wsl| Wsl {
            home: self.folder == Folder::Home,
            ..wsl
        });
        let command = wsl
            .as_ref()
            .map(|wsl| wsl.command(&wsl_directory(&self.folder)));
        let folder = match (&self.folder, &command) {
            // WSL has the folder in its command line, and starts in the home
            // folder, which no folder of Linux keeps in use.
            (_, Some(_)) | (Folder::Home, None) => home.map(str::to_owned),
            (Folder::Path(path), None) => Some(path.clone()),
        };
        let command = command.unwrap_or_else(|| self.command.clone());
        Launch {
            name: self.name.clone(),
            program: Program::Profile(self.name.clone()),
            integration: integration.arguments(&command),
            prompt: integration.prompt(&command),
            command,
            folder,
            preferred: None,
            wsl,
        }
    }
}

/// What a session runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    /// What its tab shows until the program gives a title.
    pub name: String,
    /// What the user chose: a profile, by its name, or the command line of
    /// meiga, as it gave it, which the copies of the tab keep, also when
    /// they start in another folder, and which the saved session keeps (ADR
    /// 0049).
    pub program: Program,
    /// The program and its arguments, which its tab shows if it cannot
    /// start.
    pub command: String,
    /// The arguments that make it load the shell integration of meiga, after
    /// `command`, if it is PowerShell (ADR 0033).
    pub integration: Option<String>,
    /// The `PROMPT` of the shell integration of meiga, which it gets in its
    /// environment, if it is cmd (ADR 0034).
    pub prompt: Option<String>,
    /// The folder where it starts, or `None` for the one of meiga.
    pub folder: Option<String>,
    /// A folder where it starts instead, if it can start there when the
    /// session starts the program: the last one that the shell of a tab
    /// gave, for its copy or its program when it starts again (ADR 0036).
    /// The writer of the session tries it, and never the window, which a
    /// folder of the network that does not answer would stop for some
    /// seconds.
    pub preferred: Option<String>,
    /// If it is a `wsl.exe` of a profile, which got its folder as `--cd`:
    /// how to start it in another one.
    wsl: Option<Wsl>,
}

impl Launch {
    /// The program of the command line of meiga, `command`, which starts in
    /// the folder of meiga, and whose tab shows its name. With
    /// `integration`, as in [`Profile::launch`].
    pub fn command_line(command: &str, integration: Integration<'_>) -> Self {
        Self {
            name: shell::program_name(command).to_owned(),
            program: Program::Command(command.to_owned()),
            command: command.to_owned(),
            integration: integration.arguments(command),
            prompt: integration.prompt(command),
            folder: None,
            preferred: None,
            wsl: None,
        }
    }

    /// The command line that the session runs: the command, and the
    /// arguments of the shell integration, if it has them.
    pub fn line(&self) -> String {
        match &self.integration {
            Some(arguments) => format!("{} {arguments}", self.command),
            None => self.command.clone(),
        }
    }

    /// Whether it starts in the home folder of Linux: it is a `wsl.exe` of a
    /// profile that starts in the home folder.
    pub fn starts_in_linux_home(&self) -> bool {
        self.wsl.as_ref().is_some_and(|wsl| wsl.home)
    }

    /// What it runs in `folder`, the last folder that its shell gave, if its
    /// program can start there (ADR 0036), with the same arguments of the
    /// shell integration: a program that is not `wsl.exe`, in a folder of
    /// Windows, as its `preferred` one, which the session tries first, and
    /// otherwise in its own; and a `wsl.exe` from `system`, also the program
    /// of the command line of meiga, in a folder of Linux, as `--cd`, which
    /// nobody checks: WSL starts in `/` if it is not there. `None` otherwise,
    /// and for a folder that `wsl.exe` cannot take (`takes`); or one of
    /// `distribution`, where the bash of the tab said that it runs (ADR
    /// 0042), if the `wsl.exe` runs another one, as when that bash runs
    /// inside it. A `wsl.exe` that chooses its folder itself, with `--cd` or
    /// `~`, keeps it.
    pub fn in_folder(
        &self,
        folder: &ShellFolder,
        system: &str,
        distribution: Option<&Distribution>,
    ) -> Option<Self> {
        let wsl = self.wsl.clone().or_else(|| wsl(&self.command, system));
        match (folder, wsl) {
            (ShellFolder::Windows(path), None) => Some(Self {
                preferred: Some(path.clone()),
                ..self.clone()
            }),
            (ShellFolder::Url { path, .. }, Some(wsl))
                if takes(path) && !wsl.runs_another(distribution) =>
            {
                Some(Self {
                    command: wsl.command(path),
                    preferred: None,
                    wsl: Some(Wsl { home: false, ..wsl }),
                    ..self.clone()
                })
            }
            _ => None,
        }
    }

    /// What it runs in `folder`, a folder of Windows that the explorer chose
    /// for a new tab (subphase 5.5), with the same arguments of the shell
    /// integration: a program that is not `wsl.exe` starts there, as its
    /// `preferred` folder, which the session tries first, and otherwise in
    /// its own; a `wsl.exe` from `system` gets it as `--cd`: with
    /// `distribution`, the one of WSL where its bash said that it runs (ADR
    /// 0042), as its path of Linux there; without it, as a folder of
    /// Windows, which WSL takes on a drive and in its own distribution, as
    /// Windows Terminal gives it. A `wsl.exe` that chooses its folder itself,
    /// with `--cd` or `~`, keeps it. Why it cannot ([`Refused`]) otherwise.
    pub fn at(
        &self,
        folder: &str,
        system: &str,
        distribution: Option<&Distribution>,
    ) -> Result<Self, Refused> {
        if folder.is_empty() || !prompt::possible(folder) {
            return Err(Refused::Name);
        }
        Ok(
            match self.wsl.clone().or_else(|| wsl(&self.command, system)) {
                Some(wsl) => {
                    // The paths of a bash of another distribution, started
                    // inside it, are not the ones of the one that it runs.
                    if wsl.runs_another(distribution) {
                        return Err(Refused::Path);
                    }
                    let directory = match distribution {
                        // As a folder of its shell ([`Launch::in_folder`]).
                        Some(distribution) => {
                            let linux = distribution.linux_path(folder).ok_or(Refused::Path)?;
                            if !takes(&linux) {
                                return Err(Refused::Name);
                            }
                            linux
                        }
                        // Nor does a folder of Windows give it a control
                        // character; one backslash at the end, as the one of
                        // a root, would quote the closing quote: two give one.
                        None if folder.chars().any(char::is_control) => {
                            return Err(Refused::Name);
                        }
                        None if folder.ends_with('\\') => format!("{folder}\\"),
                        None => folder.to_owned(),
                    };
                    Self {
                        command: wsl.command(&directory),
                        preferred: None,
                        wsl: Some(Wsl { home: false, ..wsl }),
                        ..self.clone()
                    }
                }
                None => Self {
                    preferred: Some(folder.to_owned()),
                    ..self.clone()
                },
            },
        )
    }
}

/// Why a new tab cannot start in a folder that the explorer chose
/// ([`Launch::at`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// meiga cannot give it the folder: an empty one; one that cannot be a
    /// path of Windows ([`prompt::possible`]), as one that a shell gave with
    /// a quote, which would end the `--cd` and give `wsl.exe` other
    /// arguments (ADR 0041); and, for a `wsl.exe`, one whose `--cd` would
    /// have a control character, or whose path of Linux it cannot take
    /// (`takes`), with the characters that WSL gives as others in Windows
    /// (ADR 0042). A program that starts in the folder takes those.
    Name,
    /// Its program has no path for it: a `wsl.exe` whose distribution has
    /// none, as for a folder of the network or of another distribution,
    /// which WSL would not translate, and whose shell would start in its
    /// home folder; or one that runs another distribution than the one of
    /// its bash, as when that bash runs inside it, whose paths of Linux are
    /// not its own (ADR 0042).
    Path,
}

/// Whether `wsl.exe` takes `path`, a path of Linux, as `--cd "…"`: without
/// a quote, which would end it, a backslash at the end, which would quote
/// the closing quote, nor a control character, which meiga does not put in
/// a command line, as it does not write one at a prompt.
fn takes(path: &str) -> bool {
    !path.contains('"') && !path.ends_with('\\') && !path.chars().any(char::is_control)
}

/// The profiles of the menu, and the default one, which the button + and
/// Ctrl+Shift+T open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profiles {
    /// The visible ones, never empty.
    list: Vec<Profile>,
    default: usize,
}

impl Profiles {
    /// The profiles that meiga found, `detected`, in their order, with what
    /// `config` changes, hides or adds after them, and its `%NAME%`
    /// variables expanded with `environment`. Returns them, and the problems
    /// of the configuration that only show here.
    ///
    /// An entry of the configuration changes or hides the profile with its
    /// name, or adds a profile if it has a command. Without a command nor
    /// a profile of its name, it is ignored, without a problem: the same
    /// file can go to computers without the same shells. The default profile
    /// is the one that the configuration says, if it is visible, and
    /// otherwise PowerShell, Windows PowerShell or the first one. If all of
    /// them are hidden, they are all shown.
    pub fn merge(
        detected: Vec<Profile>,
        config: &Config,
        environment: &Environment,
    ) -> (Self, Vec<Problem>) {
        let mut profiles: Vec<(Profile, bool)> = detected
            .into_iter()
            .map(|profile| (profile, false))
            .collect();
        for entry in &config.profiles {
            let command = entry
                .command
                .as_deref()
                .map(|text| environment.expand(text));
            let folder = entry
                .directory
                .as_deref()
                .map(|text| Folder::of(environment.expand(text)));
            if let Some((profile, hidden)) = profiles
                .iter_mut()
                .find(|(profile, _)| profile.name == entry.name)
            {
                if let Some(command) = command {
                    profile.command = command;
                }
                if let Some(folder) = folder {
                    profile.folder = folder;
                }
                *hidden = entry.hidden;
            } else if let Some(command) = command {
                let name = entry.name.clone();
                let folder = folder.unwrap_or(Folder::Home);
                profiles.push((
                    Profile {
                        name,
                        command,
                        folder,
                    },
                    entry.hidden,
                ));
            }
        }

        let mut problems = Vec::new();
        let mut list: Vec<Profile> = profiles
            .iter()
            .filter(|(_, hidden)| !hidden)
            .map(|(profile, _)| profile.clone())
            .collect();
        if list.is_empty() && !profiles.is_empty() {
            problems.push(Problem::new(
                None,
                language::pick(
                    "all the profiles are hidden, so meiga shows them all",
                    "todos os perfís están agochados, así que meiga móstraos todos",
                ),
            ));
            list = profiles
                .iter()
                .map(|(profile, _)| profile.clone())
                .collect();
        }
        if list.is_empty() {
            // No shell was found: Command Prompt, which every Windows has.
            list.push(Profile {
                name: COMMAND_PROMPT.to_owned(),
                command: "cmd.exe".to_owned(),
                folder: Folder::Home,
            });
        }

        let index_of = |name: &str| list.iter().position(|profile| profile.name == name);
        let chosen = config.default_profile.as_ref().and_then(|setting| {
            let index = index_of(&setting.value);
            if index.is_none() {
                let name = &setting.value;
                let message = if profiles.iter().any(|(profile, _)| profile.name == *name) {
                    phrase!(
                        "the profile `{name}` is hidden, so it cannot be the default one",
                        "o perfil `{name}` está agochado, así que non pode ser o perfil por defecto"
                    )
                } else {
                    let names: Vec<&str> =
                        list.iter().map(|profile| profile.name.as_str()).collect();
                    phrase!(
                        "there is no profile named `{name}`; the profiles are: {}",
                        "non hai ningún perfil que se chame `{name}`; os perfís son: {}",
                        names.join(", ")
                    )
                };
                problems.push(Problem::new(Some(setting.at), message));
            }
            index
        });
        let default = chosen
            .or_else(|| index_of(POWERSHELL))
            .or_else(|| index_of(WINDOWS_POWERSHELL))
            .unwrap_or(0);
        (Self { list, default }, problems)
    }

    /// The profiles of the menu, in its order.
    pub fn list(&self) -> &[Profile] {
        &self.list
    }

    pub const fn default_index(&self) -> usize {
        self.default
    }

    pub fn default_profile(&self) -> &Profile {
        &self.list[self.default]
    }
}

/// A `wsl.exe` whose folder meiga gives as `--cd`, as Windows Terminal does
/// (`MangleStartingDirectoryForWSL`), since WSL can start in a folder of
/// Linux, which `CreateProcessW` cannot: its program and the arguments
/// after it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Wsl {
    program: String,
    arguments: String,
    /// It starts in the home folder of Linux, `~`.
    home: bool,
}

impl Wsl {
    /// Its command line in `directory`, a folder that `wsl.exe --cd` takes.
    fn command(&self, directory: &str) -> String {
        format!(
            r#""{}" --cd "{directory}" {}"#,
            self.program, self.arguments
        )
    }

    /// The distribution that it runs, if its arguments say it, as `-d Ubuntu`
    /// or `--distribution Ubuntu`, before the command of Linux, if any:
    /// without them, the default one of WSL, whose name it does not know.
    fn distribution(&self) -> Option<&str> {
        let mut words = self.arguments.split_whitespace();
        while let Some(word) = words.next() {
            match word {
                "-d" | "--distribution" => return words.next().map(|name| name.trim_matches('"')),
                "--" | "-e" | "--exec" => return None,
                _ => {}
            }
        }
        None
    }

    /// Whether `distribution`, where the bash of its tab said that it runs
    /// (ADR 0042), is not the one that it runs, if its arguments say it: as a
    /// bash of another one started inside it, whose paths of Linux are not
    /// the ones of this one.
    fn runs_another(&self, distribution: Option<&Distribution>) -> bool {
        distribution
            .zip(self.distribution())
            .is_some_and(|(said, runs)| !said.name().eq_ignore_ascii_case(runs))
    }
}

/// `command`, if it is `wsl.exe` from `system`, which meiga starts in a
/// folder with `--cd`. `None` for other programs, and for a `wsl.exe` that
/// already has `--cd`, or `~` as an argument, which starts in the home
/// folder.
fn wsl(command: &str, system: &str) -> Option<Wsl> {
    // The program ends at the first space or quote after its first
    // character, which can be the opening quote.
    let start = usize::from(command.starts_with('"'));
    let end = command
        .get(1..)?
        .find([' ', '"'])
        .map_or(command.len(), |at| at + 1);
    let program = command.get(start..end)?;
    let (parent, file) = match program.rsplit_once(['\\', '/']) {
        Some((parent, file)) => (Some(parent), file),
        None => (None, program),
    };
    if !file.eq_ignore_ascii_case("wsl") && !file.eq_ignore_ascii_case("wsl.exe") {
        return None;
    }
    // Another program with that name.
    if parent.is_some_and(|parent| !parent.eq_ignore_ascii_case(system)) {
        return None;
    }
    let arguments = command.get(end + 1..).unwrap_or_default();
    if arguments.contains("--cd") {
        return None;
    }
    if let Some(tilde) = arguments.find('~')
        && arguments[tilde + 1..]
            .chars()
            .next()
            .is_none_or(|c| c == ' ')
    {
        return None;
    }
    Some(Wsl {
        program: program.to_owned(),
        arguments: arguments.to_owned(),
        home: false,
    })
}

/// The folder of a profile as `wsl.exe --cd` takes it.
fn wsl_directory(folder: &Folder) -> String {
    match folder {
        Folder::Home => "~".to_owned(),
        // `wsl.exe --cd` takes these as folders of Linux.
        Folder::Path(path) if path.starts_with("//wsl$") || path.starts_with("//wsl.localhost") => {
            path.replace('/', "\\")
        }
        Folder::Path(path) => path.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Position, ProfileEntry, Setting};

    const SYSTEM: &str = r"C:\WINDOWS\system32";
    const HOME: Option<&str> = Some(r"C:\Users\ana");

    /// The shell integration, with the script of PowerShell and a `PROMPT`.
    const ON: Integration<'static> = Integration {
        script: Some(r"C:\Users\ana\AppData\Local\meiga\meiga.ps1"),
        prompt: Some("$P$G!"),
    };

    /// Without the shell integration.
    const OFF: Integration<'static> = Integration {
        script: None,
        prompt: None,
    };

    fn profile(name: &str, command: &str) -> Profile {
        Profile {
            name: name.to_owned(),
            command: command.to_owned(),
            folder: Folder::Home,
        }
    }

    /// The profiles of a computer with all the shells.
    fn detected() -> Vec<Profile> {
        vec![
            profile(POWERSHELL, r#""C:\Program Files\PowerShell\7\pwsh.exe""#),
            profile(
                WINDOWS_POWERSHELL,
                r"C:\WINDOWS\system32\WindowsPowerShell\v1.0\powershell.exe",
            ),
            profile(COMMAND_PROMPT, r"C:\WINDOWS\system32\cmd.exe"),
            profile("Ubuntu", r"C:\WINDOWS\system32\wsl.exe -d Ubuntu"),
            profile(GIT_BASH, r#""C:\Program Files\Git\bin\bash.exe" -i -l"#),
        ]
    }

    fn entry(name: &str) -> ProfileEntry {
        ProfileEntry {
            name: name.to_owned(),
            command: None,
            directory: None,
            hidden: false,
        }
    }

    fn names(profiles: &Profiles) -> Vec<&str> {
        profiles
            .list()
            .iter()
            .map(|profile| profile.name.as_str())
            .collect()
    }

    fn default_named(name: &str) -> Option<Setting<String>> {
        Some(Setting {
            value: name.to_owned(),
            at: Position {
                line: 1,
                column: 19,
            },
        })
    }

    fn environment() -> Environment {
        let mut environment = Environment::default();
        environment.set("USERPROFILE", r"C:\Users\ana");
        environment
    }

    #[test]
    fn without_a_configuration_powershell_is_the_default() {
        let (profiles, problems) =
            Profiles::merge(detected(), &Config::default(), &Environment::default());
        assert!(problems.is_empty());
        assert_eq!(profiles.list(), detected());
        assert_eq!(profiles.default_profile().name, POWERSHELL);
        // Without PowerShell, Windows PowerShell; without both, the first.
        let without = detected()[1..].to_vec();
        let (profiles, _) = Profiles::merge(without, &Config::default(), &Environment::default());
        assert_eq!(profiles.default_index(), 0);
        let without = detected()[2..].to_vec();
        let (profiles, _) = Profiles::merge(without, &Config::default(), &Environment::default());
        assert_eq!(profiles.default_profile().name, COMMAND_PROMPT);
        // Without any shell, Command Prompt.
        let (profiles, _) =
            Profiles::merge(Vec::new(), &Config::default(), &Environment::default());
        assert_eq!(profiles.list(), [profile(COMMAND_PROMPT, "cmd.exe")]);
    }

    #[test]
    fn the_configuration_changes_hides_and_adds_profiles() {
        let config = Config {
            default_profile: default_named("Build"),
            profiles: vec![
                ProfileEntry {
                    hidden: true,
                    ..entry(COMMAND_PROMPT)
                },
                ProfileEntry {
                    directory: Some(r"%USERPROFILE%\src".to_owned()),
                    ..entry("Ubuntu")
                },
                ProfileEntry {
                    command: Some(r"pwsh -File %USERPROFILE%\build.ps1".to_owned()),
                    ..entry("Build")
                },
                ProfileEntry {
                    command: Some("pwsh -NoProfile".to_owned()),
                    directory: Some("~".to_owned()),
                    ..entry(POWERSHELL)
                },
                // Neither a command nor a profile of its name: another
                // computer has it.
                ProfileEntry {
                    hidden: true,
                    ..entry("Debian")
                },
            ],
            ..Config::default()
        };
        let (profiles, problems) = Profiles::merge(detected(), &config, &environment());
        assert!(problems.is_empty());
        assert_eq!(
            names(&profiles),
            [POWERSHELL, WINDOWS_POWERSHELL, "Ubuntu", GIT_BASH, "Build"]
        );
        assert_eq!(profiles.list()[0], profile(POWERSHELL, "pwsh -NoProfile"));
        assert_eq!(
            profiles.list()[2].folder,
            Folder::Path(r"C:\Users\ana\src".to_owned())
        );
        assert_eq!(
            profiles.list()[4],
            profile("Build", r"pwsh -File C:\Users\ana\build.ps1")
        );
        assert_eq!(profiles.default_profile().name, "Build");
    }

    #[test]
    fn a_default_profile_that_is_hidden_or_not_there_is_a_problem() {
        let messages = |name: &str| {
            let config = Config {
                default_profile: default_named(name),
                profiles: vec![ProfileEntry {
                    hidden: true,
                    ..entry(COMMAND_PROMPT)
                }],
                ..Config::default()
            };
            // Without PowerShell, the default one is Windows PowerShell.
            let (profiles, problems) =
                Profiles::merge(detected()[1..].to_vec(), &config, &environment());
            assert_eq!(profiles.default_profile().name, WINDOWS_POWERSHELL);
            problems.iter().map(ToString::to_string).collect::<Vec<_>>()
        };
        assert_eq!(
            messages(COMMAND_PROMPT),
            [
                "Line 1, column 19: the profile `Command Prompt` is hidden, so it cannot be the default one"
            ]
        );
        // Names distinguish case.
        assert_eq!(
            messages("ubuntu"),
            ["Line 1, column 19: there is no profile named `ubuntu`; \
                 the profiles are: Windows PowerShell, Ubuntu, Git Bash"]
        );
    }

    #[test]
    fn if_all_the_profiles_are_hidden_they_are_all_shown() {
        let config = Config {
            default_profile: None,
            profiles: detected()
                .iter()
                .map(|profile| ProfileEntry {
                    hidden: true,
                    ..entry(&profile.name)
                })
                .collect(),
            ..Config::default()
        };
        let (profiles, problems) = Profiles::merge(detected(), &config, &environment());
        assert_eq!(
            problems.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["all the profiles are hidden, so meiga shows them all"]
        );
        assert_eq!(profiles.list(), detected());
        assert_eq!(profiles.default_profile().name, POWERSHELL);
    }

    #[test]
    fn profiles_start_in_the_home_folder_or_in_theirs() {
        let launch = profile(COMMAND_PROMPT, "cmd.exe").launch(HOME, SYSTEM, OFF);
        assert_eq!(
            launch,
            Launch {
                name: COMMAND_PROMPT.to_owned(),
                program: Program::Profile(COMMAND_PROMPT.to_owned()),
                command: "cmd.exe".to_owned(),
                integration: None,
                prompt: None,
                folder: HOME.map(str::to_owned),
                preferred: None,
                wsl: None,
            }
        );
        let src = Profile {
            folder: Folder::Path(r"C:\src".to_owned()),
            ..profile("src", "cmd.exe")
        };
        assert_eq!(
            src.launch(HOME, SYSTEM, OFF).folder.as_deref(),
            Some(r"C:\src")
        );
        assert_eq!(
            profile("x", "cmd.exe").launch(None, SYSTEM, OFF).folder,
            None
        );
        // The program of the command line of meiga starts in its folder.
        assert_eq!(
            Launch::command_line(r#""C:\tools\my app.exe" -x"#, OFF),
            Launch {
                name: "my app".to_owned(),
                program: Program::Command(r#""C:\tools\my app.exe" -x"#.to_owned()),
                command: r#""C:\tools\my app.exe" -x"#.to_owned(),
                integration: None,
                prompt: None,
                folder: None,
                preferred: None,
                wsl: None,
            }
        );
    }

    #[test]
    fn wsl_gets_its_folder_as_cd_as_in_windows_terminal() {
        let wsl = |command: &str, folder: Folder| {
            Profile {
                folder,
                ..profile("wsl", command)
            }
            .launch(HOME, SYSTEM, OFF)
        };
        let launch = wsl(r"C:\WINDOWS\system32\wsl.exe -d Ubuntu", Folder::Home);
        assert_eq!(
            launch.command,
            r#""C:\WINDOWS\system32\wsl.exe" --cd "~" -d Ubuntu"#
        );
        assert_eq!(launch.folder.as_deref(), HOME);
        // Without a folder, and quoted, in another case.
        assert_eq!(
            wsl("wsl", Folder::Path(r"C:\src".to_owned())).command,
            r#""wsl" --cd "C:\src" "#
        );
        assert_eq!(
            wsl(r#""c:\windows\SYSTEM32\WSL.EXE" -e bash"#, Folder::Home).command,
            r#""c:\windows\SYSTEM32\WSL.EXE" --cd "~"  -e bash"#
        );
        assert_eq!(
            wsl("wsl.exe", Folder::Path("//wsl$/Ubuntu/home".to_owned())).command,
            r#""wsl.exe" --cd "\\wsl$\Ubuntu\home" "#
        );
        // What stays as it is: other programs, a wsl.exe from another
        // folder, and one with a folder already.
        for command in [
            "cmd.exe /c wsl.exe",
            r"C:\tools\wsl.exe -d Ubuntu",
            "wsl --cd /tmp",
            "wsl ~",
            "wsl ~ -d Ubuntu",
        ] {
            let launch = wsl(command, Folder::Home);
            assert_eq!(launch.command, command);
            assert_eq!(launch.folder.as_deref(), HOME);
        }
        let launch = wsl("wsl --cd /tmp", Folder::Path(r"C:\src".to_owned()));
        assert_eq!(launch.folder.as_deref(), Some(r"C:\src"));
        // A ~ inside an argument is not the home folder.
        assert_eq!(
            wsl("wsl ls ~/src", Folder::Home).command,
            r#""wsl" --cd "~" ls ~/src"#
        );
    }

    #[test]
    fn a_launch_keeps_what_the_user_chose_also_in_another_folder() {
        let windows = ShellFolder::Windows(r"C:\src".to_owned());
        let linux = ShellFolder::Url {
            host: "ana-pc".to_owned(),
            path: "/tmp".to_owned(),
        };
        let pwsh = detected()[0].launch(HOME, SYSTEM, ON);
        assert_eq!(pwsh.program, Program::Profile(POWERSHELL.to_owned()));
        let copy = pwsh.in_folder(&windows, SYSTEM, None).unwrap();
        assert_eq!(copy.program, pwsh.program);
        assert_eq!(
            pwsh.at(r"C:\src", SYSTEM, None).unwrap().program,
            pwsh.program
        );
        // The command line of meiga keeps the one that it gave, although a
        // wsl.exe takes another folder in its own.
        let line = Launch::command_line("wsl -d Debian", OFF);
        let copy = line.in_folder(&linux, SYSTEM, None).unwrap();
        assert_ne!(copy.command, line.command);
        assert_eq!(copy.program, Program::Command("wsl -d Debian".to_owned()));
        let there = line.at(r"C:\src", SYSTEM, None).unwrap();
        assert_ne!(there.command, line.command);
        assert_eq!(there.program, copy.program);
    }

    #[test]
    fn a_copy_starts_in_the_folder_of_its_shell_if_its_program_can() {
        let windows = |path: &str| ShellFolder::Windows(path.to_owned());
        let linux = |path: &str| ShellFolder::Url {
            host: "ana-pc".to_owned(),
            path: path.to_owned(),
        };
        // PowerShell and cmd: the folder of Windows, which the session
        // prefers if the program can start there, and otherwise the one of
        // the profile, with the shell integration.
        let pwsh = detected()[0].launch(HOME, SYSTEM, ON);
        let copy = pwsh
            .in_folder(&windows(r"C:\src\á b"), SYSTEM, None)
            .unwrap();
        assert_eq!(
            copy,
            Launch {
                preferred: Some(r"C:\src\á b".to_owned()),
                ..pwsh.clone()
            }
        );
        assert_eq!(copy.folder.as_deref(), HOME);
        let cmd = detected()[2].launch(HOME, SYSTEM, ON);
        let copy = cmd.in_folder(&windows(r"C:\x"), SYSTEM, None).unwrap();
        assert_eq!(copy.prompt.as_deref(), Some("$P$G!"));
        assert_eq!(copy.preferred.as_deref(), Some(r"C:\x"));
        // One of Linux: none.
        assert_eq!(cmd.in_folder(&linux("/tmp"), SYSTEM, None), None);

        // WSL: the folder of Linux as --cd, which nobody checks, and the
        // home folder of Windows, as its profile.
        let ubuntu = detected()[3].launch(HOME, SYSTEM, ON);
        assert!(ubuntu.starts_in_linux_home());
        let copy = ubuntu
            .in_folder(&linux("/tmp/á b'c;d"), SYSTEM, None)
            .unwrap();
        assert_eq!(
            copy.command,
            r#""C:\WINDOWS\system32\wsl.exe" --cd "/tmp/á b'c;d" -d Ubuntu"#
        );
        assert_eq!(
            (copy.folder.as_deref(), copy.preferred.as_deref()),
            (HOME, None)
        );
        assert!(!copy.starts_in_linux_home());
        // A copy of the copy too.
        let again = copy.in_folder(&linux("/srv"), SYSTEM, None).unwrap();
        assert_eq!(
            again.command,
            r#""C:\WINDOWS\system32\wsl.exe" --cd "/srv" -d Ubuntu"#
        );
        // What wsl.exe cannot take, also a control character, and a folder of
        // Windows: none.
        for folder in [
            linux("/tmp/a\"b"),
            linux(r"/tmp/a\"),
            linux("/tmp/a\tb"),
            windows(r"C:\x"),
        ] {
            assert_eq!(ubuntu.in_folder(&folder, SYSTEM, None), None, "{folder:?}");
        }
        // The folder of a bash of the same distribution, as its mark B says
        // it (ADR 0042), in any case; and none of a bash of another one,
        // started inside it, whose paths are not the ones of this one.
        let said = |name| Distribution::new(name, Some("/mnt/"));
        for name in ["Ubuntu", "ubuntu"] {
            assert_eq!(
                ubuntu.in_folder(&linux("/srv"), SYSTEM, said(name).as_ref()),
                ubuntu.in_folder(&linux("/srv"), SYSTEM, None),
                "{name}"
            );
        }
        assert_eq!(
            ubuntu.in_folder(&linux("/srv"), SYSTEM, said("Debian").as_ref()),
            None
        );
        // A profile of WSL in a folder of its own does not start in the
        // home one of Linux.
        let src = Profile {
            folder: Folder::Path(r"C:\src".to_owned()),
            ..detected()[3].clone()
        };
        assert!(!src.launch(HOME, SYSTEM, OFF).starts_in_linux_home());

        // The program of the command line of meiga, unless it chooses its
        // folder itself, or is another program; without the distribution in
        // its arguments, the one that its bash says.
        let line = Launch::command_line("wsl -d Debian", OFF);
        assert!(!line.starts_in_linux_home());
        assert_eq!(
            line.in_folder(&linux("/x"), SYSTEM, None).unwrap().command,
            r#""wsl" --cd "/x" -d Debian"#
        );
        assert_eq!(
            line.in_folder(&linux("/x"), SYSTEM, said("Ubuntu").as_ref()),
            None
        );
        let plain = Launch::command_line("wsl", OFF);
        assert_eq!(
            plain
                .in_folder(&linux("/x"), SYSTEM, said("Debian").as_ref())
                .map(|copy| copy.command),
            Some(r#""wsl" --cd "/x" "#.to_owned())
        );
        for command in ["wsl ~", "wsl --cd /y", r"C:\tools\wsl.exe"] {
            assert_eq!(
                Launch::command_line(command, OFF).in_folder(&linux("/x"), SYSTEM, None),
                None,
                "{command}"
            );
        }
    }

    #[test]
    fn the_distribution_of_a_wsl_exe_is_the_one_of_its_arguments() {
        let runs = |command| {
            super::wsl(command, SYSTEM)
                .unwrap()
                .distribution()
                .map(str::to_owned)
        };
        assert_eq!(runs("wsl -d Ubuntu").as_deref(), Some("Ubuntu"));
        assert_eq!(
            runs("wsl.exe --distribution Debian -u root").as_deref(),
            Some("Debian")
        );
        assert_eq!(
            runs(r#"wsl -d "Ubuntu-24.04""#).as_deref(),
            Some("Ubuntu-24.04")
        );
        // Without it, the default one; and the ones of the command of Linux,
        // after -- or -e, are not its own.
        for command in [
            "wsl",
            "wsl -u root",
            "wsl -- ls -d x",
            "wsl -e grep -d x",
            "wsl -d",
        ] {
            assert_eq!(runs(command), None, "{command}");
        }
    }

    #[test]
    fn a_tab_of_the_explorer_starts_in_its_folder_also_in_wsl() {
        // PowerShell and cmd, as their preferred folder, with the shell
        // integration, also with a distribution, which only WSL takes.
        let ubuntu_wsl = Distribution::new("Ubuntu", Some("/mnt/")).unwrap();
        let pwsh = detected()[0].launch(HOME, SYSTEM, ON);
        for distribution in [None, Some(&ubuntu_wsl)] {
            assert_eq!(
                pwsh.at(r"D:\a b\ñ", SYSTEM, distribution),
                Ok(Launch {
                    preferred: Some(r"D:\a b\ñ".to_owned()),
                    ..pwsh.clone()
                })
            );
        }
        let cmd = detected()[2].launch(HOME, SYSTEM, ON);
        let tab = cmd.at(r"C:\x", SYSTEM, None).unwrap();
        assert_eq!(tab.prompt.as_deref(), Some("$P$G!"));
        // WSL takes the folder of Windows as --cd, a root with its backslash
        // twice, and no longer starts in the home folder of Linux, nor in a
        // folder of Windows that its tab had.
        let ubuntu = Launch {
            preferred: Some(r"C:\before".to_owned()),
            ..detected()[3].launch(HOME, SYSTEM, ON)
        };
        let tab = ubuntu.at(r"D:\a b\Bob's", SYSTEM, None).unwrap();
        assert_eq!(
            tab.command,
            r#""C:\WINDOWS\system32\wsl.exe" --cd "D:\a b\Bob's" -d Ubuntu"#
        );
        assert_eq!(
            (tab.folder.as_deref(), tab.preferred.as_deref()),
            (HOME, None)
        );
        assert!(!tab.starts_in_linux_home());
        assert_eq!(
            ubuntu.at(r"C:\", SYSTEM, None).unwrap().command,
            r#""C:\WINDOWS\system32\wsl.exe" --cd "C:\\" -d Ubuntu"#
        );
        // With the distribution where its bash runs, the path of Linux in it,
        // also on a drive. Without a path in it, for one of another
        // distribution or of the network; and one that the --cd would not
        // take, with a quote, a backslash at the end or a control character,
        // which meiga cannot write.
        let at = |folder| {
            ubuntu
                .at(folder, SYSTEM, Some(&ubuntu_wsl))
                .map(|tab| tab.command)
        };
        assert_eq!(
            at(r"\\wsl.localhost\Ubuntu\home\ana").as_deref(),
            Ok(r#""C:\WINDOWS\system32\wsl.exe" --cd "/home/ana" -d Ubuntu"#)
        );
        assert_eq!(
            at("C:\\a b\\x\u{F03A}y").as_deref(),
            Ok(r#""C:\WINDOWS\system32\wsl.exe" --cd "/mnt/c/a b/x:y" -d Ubuntu"#)
        );
        for folder in [r"\\wsl.localhost\Debian\home", r"\\server\share"] {
            assert_eq!(at(folder), Err(Refused::Path), "{folder}");
        }
        for folder in [
            "\\\\wsl.localhost\\Ubuntu\\a\u{F022}b",
            "\\\\wsl.localhost\\Ubuntu\\a\u{F05C}",
            "\\\\wsl.localhost\\Ubuntu\\a\u{F009}b",
        ] {
            assert_eq!(at(folder), Err(Refused::Name), "{folder}");
        }
        // Nor, in a tab of Ubuntu, a bash of Debian started inside it, whose
        // paths are not the ones of Ubuntu, also on a drive.
        let debian = Distribution::new("Debian", Some("/mnt/")).unwrap();
        for folder in [r"\\wsl.localhost\Debian\home", r"C:\x"] {
            assert_eq!(
                ubuntu.at(folder, SYSTEM, Some(&debian)),
                Err(Refused::Path),
                "{folder}"
            );
        }
        // A wsl.exe that chooses its folder itself keeps it.
        let fixed = Launch::command_line("wsl --cd /tmp", OFF);
        assert_eq!(
            fixed.at(r"D:\src", SYSTEM, None).unwrap().command,
            "wsl --cd /tmp"
        );
        // A folder that a shell gave, and that cannot be one, as with the
        // quote that would end --cd, nor an empty one. With a control
        // character, which Windows allows from DEL on, a program starts in
        // it, and the --cd of WSL does not take it.
        for launch in [&pwsh, &cmd, &ubuntu] {
            for folder in [r#"C:\x" -e calc.exe ""#, r"C:\a|b", ""] {
                assert_eq!(
                    launch.at(folder, SYSTEM, None),
                    Err(Refused::Name),
                    "{folder}"
                );
            }
        }
        for folder in ["C:\\a\u{7f}b", "C:\\a\u{85}b"] {
            for launch in [&pwsh, &cmd] {
                assert_eq!(
                    launch
                        .at(folder, SYSTEM, None)
                        .unwrap()
                        .preferred
                        .as_deref(),
                    Some(folder)
                );
            }
            assert_eq!(
                ubuntu.at(folder, SYSTEM, None),
                Err(Refused::Name),
                "{folder}"
            );
        }
    }

    #[test]
    fn a_powershell_loads_the_shell_integration_and_its_tab_shows_its_command() {
        const LOAD: &str =
            r#"-NoExit -Command "try { . 'C:\Users\ana\AppData\Local\meiga\meiga.ps1' } catch {}""#;
        for profile in detected().iter().take(2) {
            let launch = profile.launch(HOME, SYSTEM, ON);
            assert_eq!(launch.command, profile.command);
            assert_eq!(launch.integration.as_deref(), Some(LOAD));
            assert_eq!(launch.prompt, None);
            assert_eq!(launch.line(), format!("{} {LOAD}", profile.command));
            // Without the path of the script, nothing.
            let without = Integration { script: None, ..ON };
            let launch = profile.launch(HOME, SYSTEM, without);
            assert_eq!(launch.integration, None);
            assert_eq!(launch.line(), profile.command);
        }
        for profile in detected().iter().skip(2) {
            let launch = profile.launch(HOME, SYSTEM, ON);
            assert_eq!(launch.integration, None, "{}", profile.name);
            assert_eq!(launch.line(), launch.command);
        }
        // The program of the command line of meiga too.
        let launch = Launch::command_line("pwsh -NoLogo", ON);
        assert_eq!(launch.line(), format!("pwsh -NoLogo {LOAD}"));
        assert_eq!(Launch::command_line("pwsh -NoLogo", OFF).integration, None);
        assert_eq!(
            Launch::command_line("pwsh -File x.ps1", ON).integration,
            None
        );
    }

    #[test]
    fn cmd_gets_the_prompt_of_the_shell_integration_with_its_command_line_as_it_is() {
        let launches: Vec<Launch> = detected()
            .iter()
            .map(|profile| profile.launch(HOME, SYSTEM, ON))
            .collect();
        let prompts: Vec<Option<&str>> = launches
            .iter()
            .map(|launch| launch.prompt.as_deref())
            .collect();
        assert_eq!(prompts, [None, None, Some("$P$G!"), None, None]);
        assert_eq!(launches[2].line(), r"C:\WINDOWS\system32\cmd.exe");
        // Without the shell integration, or without its PROMPT, nothing.
        let cmd = &detected()[2];
        assert_eq!(cmd.launch(HOME, SYSTEM, OFF).prompt, None);
        let without = Integration { prompt: None, ..ON };
        assert_eq!(cmd.launch(HOME, SYSTEM, without).prompt, None);
        // The program of the command line of meiga too, with any arguments.
        let launch = Launch::command_line("cmd /k vcvars64.bat", ON);
        assert_eq!(launch.prompt.as_deref(), Some("$P$G!"));
        assert_eq!(launch.line(), "cmd /k vcvars64.bat");
        assert_eq!(Launch::command_line("cmd", OFF).prompt, None);
    }
}
