//! The shells that the tabs run (ADR 0022): the profiles, which meiga finds
//! and `config.toml` changes, hides or adds; the default one, which the
//! button + opens; the environment of their programs; and the shell
//! integration of PowerShell (ADR 0033), of cmd (ADR 0034) and of bash in WSL
//! (ADR 0035). And the shortcuts, which `config.toml` changes too (ADR
//! 0023), and the folders that the search of the explorer skips (ADR 0040).
//!
//! meiga reads `%APPDATA%\meiga\config.toml` once, when it starts, and
//! finds the shells then and each time that the menu of the profiles opens,
//! or that a shortcut opens a profile, so that it shows the ones that were
//! installed meanwhile. If the file has problems, the window tells them
//! once it is on the screen; meiga ignores what is wrong, or the whole file
//! if it cannot read it, and goes on.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use meiga_core::config::{self, Appearance, Config, MAX_SIZE, Problem};
use meiga_core::environment::{self, Environment};
use meiga_core::explorer;
use meiga_core::profile::{Launch, Profiles};
use meiga_core::saved::Program;
use meiga_core::shell::{self, Integration};
use meiga_core::shortcut::Shortcuts;
use meiga_win::profiles;

use crate::integration;

/// The most problems that the message box shows: the others are only
/// counted.
const MAX_PROBLEMS: usize = 20;

pub struct Shells {
    config: Config,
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
    /// problems of the configuration, if it has any.
    pub fn load() -> (Self, Option<Report>) {
        let environment = profiles::environment();
        let system = profiles::system_folder()
            .or_else(|| {
                environment
                    .get("SystemRoot")
                    .map(|root| format!(r"{root}\System32"))
            })
            .unwrap_or_else(|| r"C:\Windows\System32".to_owned());
        let (config, mut report) = read_config(&environment);
        let detected = profiles::detect(&environment, &system);
        let (profiles, problems) = Profiles::merge(detected, &config, &environment);
        if let Some(report) = &mut report {
            report.problems.extend(problems);
        } else if !problems.is_empty() {
            report = config_path(&environment).map(|path| Report {
                path,
                problems,
                ignored: false,
            });
        }
        if let Some(report) = &mut report {
            config::sort(&mut report.problems);
        }
        let local = local_folder(&config, &environment);
        let script = install(local.as_deref(), integration::POWERSHELL);
        let bash = install(local.as_deref(), integration::BASH);
        let prompt = cmd_prompt(&config, &environment);
        let shells = Self {
            config,
            block: terminal_environment(&environment, bash.as_deref()).block(),
            home: environment.get("USERPROFILE"),
            environment,
            system,
            script,
            prompt,
            profiles,
        };
        (shells, report)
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
}

/// The problems of the configuration, which meiga tells once its window is
/// on the screen.
#[derive(Debug)]
pub struct Report {
    path: String,
    problems: Vec<Problem>,
    /// Whether meiga ignored the whole file.
    ignored: bool,
}

impl Report {
    /// The text of the message box.
    pub fn text(&self) -> String {
        let mut text = format!("There are errors in {}:\n\n", self.path);
        for problem in self.problems.iter().take(MAX_PROBLEMS) {
            text.push_str(&problem.to_string());
            text.push('\n');
        }
        if let Some(more) = self.problems.len().checked_sub(MAX_PROBLEMS)
            && more > 0
        {
            text.push_str(&format!("…and {more} more\n"));
        }
        text.push('\n');
        text.push_str(if self.ignored {
            "meiga ignored the file, and uses its default values."
        } else {
            "meiga ignored them, and uses its default values instead."
        });
        text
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

/// Reads the configuration file, if there is one. Returns what it says, or
/// the default values, and its problems, if it has any.
fn read_config(environment: &Environment) -> (Config, Option<Report>) {
    let Some(path) = config_path(environment) else {
        return (Config::default(), None);
    };
    let ignored = |problem| Report {
        path: path.clone(),
        problems: vec![problem],
        ignored: true,
    };
    let bytes = match read_file(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return (Config::default(), None);
        }
        Err(error) => {
            let problem = Problem::new(None, format!("could not read the file: {error}"));
            return (Config::default(), Some(ignored(problem)));
        }
    };
    match config::parse(&bytes) {
        Ok((config, problems)) if problems.is_empty() => (config, None),
        Ok((config, problems)) => {
            let report = Report {
                path,
                problems,
                ignored: false,
            };
            (config, Some(report))
        }
        Err(problem) => (Config::default(), Some(ignored(problem))),
    }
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
    use meiga_core::config::Position;
    use meiga_core::profile::{COMMAND_PROMPT, Folder, POWERSHELL, Profile};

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
            ignored: false,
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
            ignored: true,
            ..report
        };
        let text = report.text();
        assert!(text.contains("Line 20, column 3"), "{text}");
        assert!(!text.contains("Line 21, column 3"), "{text}");
        assert!(
            text.ends_with("…and 3 more\n\nmeiga ignored the file, and uses its default values."),
            "{text}"
        );
    }
}
