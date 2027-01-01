//! Runs PowerShell 7 and Windows PowerShell with the shell integration of
//! meiga (ADR 0033) in the ConPTY of meiga, with the command line that meiga
//! gives them: the marks that `shell-integration\meiga.ps1` writes around
//! the prompts and the commands, with the folder, and what the terminal of
//! meiga learns from them.
//!
//! Each session is the one of a profile `pwsh -NoLogo -NoProfile`, or the
//! same with Windows PowerShell, with a few commands before the script, as
//! a profile of the user runs them: PSReadLine keeps its history in a file
//! of the test, without reading or changing the one of the user, and shows
//! no predictions. The script is in a folder with quotes, spaces and
//! accents, as the one of a user can be, and so is the folder where
//! PowerShell starts. Without PowerShell 7, only Windows PowerShell runs.
//!
//! The last test only starts a program of the Microsoft Store, without the
//! script, while another one of its package runs (ADR 0011). It is not with
//! the ones of `conpty.rs` because one more session, at the same time, makes
//! those that measure times fail more.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::environment;
use meiga_core::geometry::GridSize;
use meiga_core::profile::{POWERSHELL, WINDOWS_POWERSHELL};
use meiga_core::prompt::Shell;
use meiga_core::shell;
use meiga_core::term::{Folder, Mark, Terminal};
use meiga_win::conpty::{Command, Conpty, Input, Output, Pty};
use meiga_win::{Error, profiles};
use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;

/// The script, as meiga writes it.
const SCRIPT: &str = include_str!("../../../shell-integration/meiga.ps1");

/// How long a test waits for PowerShell at most, at each step.
const TIMEOUT: Duration = Duration::from_secs(60);

const SIZE: GridSize = GridSize::new(120, 30);

/// The most output that a session can show: no test needs so much, and a
/// PowerShell that writes errors without end would be waited for each time
/// that it writes.
const MAX_OUTPUT: usize = 1 << 20;

/// The most characters of the output that a failure shows.
const MAX_SHOWN: usize = 20_000;

/// The marks of the prompt and of the command, as the script writes them:
/// B says that PowerShell wrote it (ADR 0041).
const A: &str = "133;A";
const B: &str = "133;B;meiga=powershell";
const C: &str = "133;C";

/// The mark of the end of a command, with its exit code.
fn done(code: i32) -> String {
    format!("133;D;{code}")
}

/// The mark of the folder of PowerShell.
fn folder(path: &str) -> String {
    format!("9;9;\"{path}\"")
}

/// The marks of a prompt in `path`.
fn prompt(path: &str) -> Vec<String> {
    vec![A.to_owned(), folder(path), B.to_owned()]
}

/// The marks of a command that ended with `code`, and of the prompt after
/// it, in `path`.
fn command(code: i32, path: &str) -> Vec<String> {
    [vec![C.to_owned(), done(code)], prompt(path)].concat()
}

/// The ConPTY that tools\fetch-conpty.ps1 extracts to <target>\conpty: a
/// folder above this test program, which runs from <target>\debug\deps.
fn bundled() -> Conpty {
    let exe = env::current_exe().unwrap();
    let folder = exe
        .ancestors()
        .map(|folder| folder.join("conpty"))
        .find(|folder| folder.join("conpty.dll").is_file())
        .expect("the ConPTY of meiga is not in the target folder: run tools\\fetch-conpty.ps1");
    Conpty::bundled(&folder).unwrap()
}

/// The PowerShells that meiga finds, as their profiles: the name and the
/// program.
fn powershells() -> Vec<(String, String)> {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let found: Vec<(String, String)> = profiles::detect(&environment, &system)
        .into_iter()
        .filter(|profile| [POWERSHELL, WINDOWS_POWERSHELL].contains(&profile.name.as_str()))
        .map(|profile| (profile.name, profile.command))
        .collect();
    assert!(
        found.iter().any(|(name, _)| name == WINDOWS_POWERSHELL),
        "{found:?}"
    );
    found
}

/// The environment of the tabs of meiga, without the modules of the
/// PowerShell that runs the tests, which Windows PowerShell would load
/// instead of its own, and without the telemetry and the search for updates
/// of PowerShell 7.
fn environment() -> Vec<u16> {
    let mut environment = profiles::environment();
    environment::prepare(&mut environment, env!("CARGO_PKG_VERSION"));
    environment.remove("PSModulePath");
    environment.set("POWERSHELL_TELEMETRY_OPTOUT", "1");
    environment.set("POWERSHELL_UPDATECHECK", "Off");
    environment.block()
}

/// `path` in single quotes for PowerShell: each of its single quotes twice,
/// also the typographic ones.
fn single_quoted(path: &str) -> String {
    let mut quoted = String::from("'");
    for c in path.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            quoted.push(c);
        }
        quoted.push(c);
    }
    quoted.push('\'');
    quoted
}

/// The folders of a session, which go away with it: the one of the test,
/// with the history of PSReadLine; the script, in a folder with quotes and
/// spaces; and the folder where PowerShell starts, with quotes and accents.
struct Folders {
    root: String,
    script: String,
    start: String,
    history: String,
}

/// `folder` with the long names of its folders, as PowerShell shows it: the
/// temporary folder can have a short one, as in CI (`RUNNER~1`).
fn long(folder: &Path) -> PathBuf {
    let canonical = fs::canonicalize(folder).unwrap();
    let text = canonical.to_str().unwrap();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
}

impl Folders {
    fn new(test: &str, name: &str) -> Self {
        let version = if name == POWERSHELL { 7 } else { 5 };
        let root = env::temp_dir().join(format!("meiga-ps-{}-{test}-{version}", process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let root = long(&root);
        let script = root.join(r"O'Brien ’local’\meiga\meiga.ps1");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, SCRIPT).unwrap();
        let start = root.join("start ‘á’ $c");
        fs::create_dir_all(&start).unwrap();
        let text = |path: &Path| path.to_str().unwrap().to_owned();
        Self {
            history: text(&root.join("history.txt")),
            script: text(&script),
            start: text(&start),
            root: text(&root),
        }
    }

    /// The command line that meiga gives to a profile `<program> -NoLogo
    /// -NoProfile`, with the script, and with `setup` before it, inside the
    /// quotes of -Command, as a profile of the user runs it. `options` go
    /// before the arguments of the shell integration.
    fn command_line(&self, program: &str, options: &str, setup: &str) -> String {
        let profile = format!("{program} -NoLogo -NoProfile");
        let integration = shell::powershell_integration(&profile, &self.script).unwrap();
        let setup = self.setup(setup);
        let arguments = integration.replacen("-Command \"", &format!("-Command \"{setup}"), 1);
        assert_ne!(arguments, integration);
        format!("{profile} {options} {arguments}")
    }

    /// The same command line without the script.
    fn plain_line(&self, program: &str, options: &str) -> String {
        self.plain_line_with(program, options, "")
    }

    /// The same command line without the script, with `setup`.
    fn plain_line_with(&self, program: &str, options: &str, setup: &str) -> String {
        let setup = self.setup(setup);
        format!("{program} -NoLogo -NoProfile {options} -NoExit -Command \"{setup}\"")
    }

    /// The commands before the script: the history of PSReadLine in the
    /// file of the test, without predictions, which PSReadLine 2.0 does not
    /// have, and then `more`. Without quotes, as they go inside the ones of
    /// -Command.
    fn setup(&self, more: &str) -> String {
        let setup = format!(
            "try {{ Set-PSReadLineOption -HistorySavePath '{}' }} catch {{}}; \
             try {{ Set-PSReadLineOption -PredictionSource None }} catch {{}}; {more}",
            self.history
        );
        assert!(!setup.contains('"'), "{setup}");
        setup
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

enum Event {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
}

/// Sends what the session shows to the test.
struct Channel(Sender<Event>);

impl Output for Channel {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        let _ = self.0.send(Event::Received(bytes.to_vec()));
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        let _ = self.0.send(Event::Ended(exit_code));
    }

    fn failed(&mut self, error: Error) {
        let _ = self.0.send(Event::Failed(error));
    }
}

/// A PowerShell in the ConPTY of meiga, and what it has shown.
struct Session {
    pty: Pty,
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The exit code of PowerShell, once it ended.
    ended: Option<Option<u32>>,
}

impl Session {
    /// Runs `line` in `folder`, with the environment of the tabs of meiga.
    fn start(line: &str, folder: &str) -> Self {
        let block = environment();
        let command = Command {
            line,
            folder: Some(folder),
            preferred: None,
            environment: Some(&block),
            owner: None,
        };
        let (sender, events) = mpsc::channel();
        let pty = bundled().spawn(&command, SIZE, Channel(sender)).unwrap();
        Self {
            pty,
            events,
            output: Vec::new(),
            ended: None,
        }
    }

    fn write(&self, text: &str) {
        self.pty.write(text.as_bytes());
    }

    /// Waits until `ready` says that PowerShell has shown `what`.
    fn wait(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !ready(self) {
            let failed = |session: &Self, why: &str| -> ! {
                let output = String::from_utf8_lossy(&session.output);
                let shown: String = output.chars().take(MAX_SHOWN).collect();
                panic!("{why} while waiting for {what}; PowerShell showed {shown:?}")
            };
            if self.ended.is_some() {
                failed(self, "PowerShell ended");
            }
            // Also when PowerShell does not stop writing.
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                failed(self, "time passed");
            }
            if self.output.len() > MAX_OUTPUT {
                failed(self, "PowerShell wrote too much");
            }
            match self.events.recv_timeout(left) {
                Ok(Event::Received(bytes)) => self.output.extend(bytes),
                Ok(Event::Ended(code)) => self.ended = Some(code),
                Ok(Event::Failed(error)) => failed(self, &format!("PowerShell failed: {error}")),
                Err(_) => failed(self, "time passed"),
            }
        }
    }

    /// Waits until PowerShell has shown `count` prompts in all, by their
    /// marks B.
    fn prompts(&mut self, count: usize) {
        self.wait(&format!("{count} prompts"), |session| {
            session.marks().iter().filter(|mark| *mark == B).count() >= count
        });
    }

    /// Waits until PowerShell has shown `text` after the last mark B.
    fn typed(&mut self, text: &str) {
        self.wait(text, |session| {
            let output = String::from_utf8_lossy(&session.output);
            let after = output
                .rsplit_once("\x1b]133;B")
                .map_or("", |(_, after)| after);
            visible(after.as_bytes()).contains(text)
        });
    }

    /// Waits for the end of PowerShell, and returns its exit code.
    fn end(&mut self) -> Option<u32> {
        self.wait("its end", |session| session.ended.is_some());
        self.ended.unwrap()
    }

    fn marks(&self) -> Vec<String> {
        marks(&self.output)
    }

    /// What the terminal of meiga learns from the session.
    fn terminal(&self) -> Terminal {
        let mut terminal = Terminal::new(SIZE);
        terminal.feed(&self.output);
        terminal
    }
}

/// The marks of the shell integration in `output`, in their order: what
/// OSC 133 and OSC 9;9 say, as `133;D;3` or `9;9;"C:\a"`.
fn marks(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]")
        .skip(1)
        .map(|osc| osc.split(['\x07', '\x1b']).next().unwrap_or_default())
        .filter(|osc| osc.starts_with("133;") || osc.starts_with("9;9;"))
        .map(str::to_owned)
        .collect()
}

/// The text of each prompt in `output`, between its marks A and B.
fn prompt_texts(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]133;A")
        .skip(1)
        .filter_map(|part| part.split_once("\x1b]133;B"))
        .map(|(prompt, _)| visible(prompt.as_bytes()).trim().to_owned())
        .collect()
}

/// What each command showed in `output`, between its marks C and D.
fn command_outputs(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]133;C")
        .skip(1)
        .filter_map(|part| part.split_once("\x1b]133;D"))
        .map(|(shown, _)| visible(shown.as_bytes()).trim().to_owned())
        .collect()
}

/// The text of `output` without its control sequences: CSI, OSC and the
/// other escapes, and the control characters but the line breaks.
fn visible(output: &[u8]) -> String {
    let output = String::from_utf8_lossy(output);
    let mut text = String::new();
    let mut chars = output.chars();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                // Parameters, and a final character from @ to ~.
                Some('[') => {
                    let _ = chars.by_ref().find(|c| ('@'..='~').contains(c));
                }
                // Up to BEL or ST.
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\r' | '\n' => text.push(c),
            c if c.is_control() => {}
            c => text.push(c),
        }
    }
    text
}

#[test]
fn the_marks_follow_the_prompts_and_the_commands() {
    for (name, program) in powershells() {
        let folders = Folders::new("marks", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cd ..\r");
        session.prompts(2);
        session.write("cmd /c exit 3\r");
        session.prompts(3);
        // An error of PowerShell, and a program that fails after it.
        session.write("Get-Item nope\r");
        session.prompts(4);
        session.write("cmd /c exit 4\r");
        session.prompts(5);
        session.write("$x = 1\r");
        session.prompts(6);
        // An empty line, Ctrl+L, and a line that Ctrl+C cancels, run
        // nothing: their prompts come without the marks of a command.
        session.write("\r");
        session.prompts(7);
        session.write("\x0c");
        session.prompts(8);
        session.write("abc");
        session.typed("abc");
        session.write("\x03");
        session.prompts(9);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let (start, root) = (&folders.start, &folders.root);
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(0, root),
                command(3, root),
                command(-1, root),
                command(4, root),
                command(0, root),
                prompt(root),
                prompt(root),
                prompt(root),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        // The default prompt of PowerShell, as it was.
        let texts = prompt_texts(&session.output);
        assert_eq!(texts[0], format!("PS {start}>"), "{name}");
        assert_eq!(texts[1], format!("PS {root}>"), "{name}");
        let terminal = session.terminal();
        let shell = terminal.shell();
        assert_eq!(
            shell.folder(),
            Some(&Folder::Windows(root.clone())),
            "{name}"
        );
        assert_eq!(shell.mark(), Some(Mark::Output), "{name}");
        assert_eq!(shell.exit_code(), Some(0), "{name}");
    }
}

#[test]
fn the_prompt_of_the_user_keeps_its_status_and_its_strict_mode() {
    for (name, program) in powershells() {
        let folders = Folders::new("user", &name);
        // A prompt that runs a program, as one that asks git for the
        // branch, which changes $LASTEXITCODE.
        let setup = "Set-StrictMode -Version Latest; function prompt { $text = '[' + $? + '|' + \
                     $ExecutionContext.SessionState.PSVariable.GetValue('LASTEXITCODE', '-') + \
                     '] PS> '; cmd /c exit 5; $text };";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        session.write("Get-Item nope\r");
        session.prompts(3);
        session.write("$x = 1\r");
        session.prompts(4);
        // The strict mode of the user, which the script does not change.
        session.write("$notSet\r");
        session.prompts(5);
        session.write("$LASTEXITCODE\r");
        session.prompts(6);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        assert_eq!(
            prompt_texts(&session.output),
            [
                "[True|-] PS>",
                "[False|3] PS>",
                "[False|3] PS>",
                "[True|3] PS>",
                "[False|3] PS>",
                "[True|3] PS>",
            ],
            "{name}"
        );
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(3, start),
                command(-1, start),
                command(0, start),
                command(-1, start),
                command(0, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        // The user still has the $LASTEXITCODE of its last command, and not
        // the one of the program of its prompt.
        assert_eq!(command_outputs(&session.output)[4], "3", "{name}");
    }
}

#[test]
fn each_prompt_turns_off_the_kitty_keyboard_protocol_that_a_program_left_on() {
    for (name, program) in powershells() {
        let folders = Folders::new("keyboard", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("[Console]::Write([char]27 + '[=1u')\r");
        session.prompts(2);
        let output = String::from_utf8_lossy(&session.output).into_owned();
        let (_, after) = output.split_once("\x1b[=1u").unwrap();
        assert!(after.contains("\x1b[=0u"), "{name}: {output:?}");
        assert!(!session.terminal().modes().kitty_keyboard, "{name}");
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
    }
}

#[test]
fn the_script_loads_once() {
    for (name, program) in powershells() {
        let folders = Folders::new("twice", &name);
        let setup = format!(". {};", single_quoted(&folders.script));
        let line = folders.command_line(&program, "", &setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [prompt(start), command(3, start), vec![C.to_owned()]].concat(),
            "{name}"
        );
    }
}

#[test]
fn an_exit_code_that_powershell_7_turns_into_an_error_stays_the_exit_code() {
    for (name, program) in powershells() {
        let folders = Folders::new("native", &name);
        // Windows PowerShell does not know it, and ignores it.
        let setup = "$PSNativeCommandUseErrorActionPreference = $true;";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [prompt(start), command(3, start), vec![C.to_owned()]].concat(),
            "{name}"
        );
    }
}

#[test]
fn errors_that_stop_a_command_and_lines_that_do_not_parse_are_errors() {
    for (name, program) in powershells() {
        let folders = Folders::new("stop", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        // An error that stops the command leaves an exception in $Error,
        // and not the record of an error.
        session.write("Get-Item nope -ErrorAction Stop\r");
        session.prompts(2);
        session.write("cmd /c exit 3\r");
        session.prompts(3);
        // A line that does not parse, after a program that failed and after
        // a command that went well, which leaves $? as it was.
        session.write("ls )\r");
        session.prompts(4);
        session.write("$x = 1\r");
        session.prompts(5);
        session.write("ls )\r");
        session.prompts(6);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(-1, start),
                command(3, start),
                command(-1, start),
                command(0, start),
                command(-1, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        // The default prompt of PowerShell after each of them.
        let texts = prompt_texts(&session.output);
        assert!(
            texts.iter().all(|text| *text == format!("PS {start}>")),
            "{name}: {texts:?}"
        );
    }
}

#[test]
fn a_command_that_fails_without_an_error_after_a_program_that_went_well_is_an_error() {
    for (name, program) in powershells() {
        let folders = Folders::new("ignored", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 0\r");
        session.prompts(2);
        // An error that the command ignores leaves $? false, and nothing in
        // $Error; $LASTEXITCODE is still the 0 of the program before.
        session.write("Get-Item nope -ErrorAction Ignore\r");
        session.prompts(3);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(0, start),
                command(-1, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
    }
}

#[test]
fn a_profile_that_stops_at_each_error_keeps_its_prompt_and_its_codes() {
    for (name, program) in powershells() {
        let folders = Folders::new("profile", &name);
        // Windows PowerShell does not know the second one, and ignores it.
        let setup =
            "$ErrorActionPreference = 'Stop'; $PSNativeCommandUseErrorActionPreference = $true;";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("Get-Item nope\r");
        session.prompts(2);
        session.write("cmd /c exit 3\r");
        session.prompts(3);
        session.write("$x = 1\r");
        session.prompts(4);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(-1, start),
                command(3, start),
                command(0, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        let texts = prompt_texts(&session.output);
        assert!(
            texts.iter().all(|text| *text == format!("PS {start}>")),
            "{name}: {texts:?}"
        );
    }
}
#[test]
fn an_execution_policy_without_scripts_leaves_powershell_as_it_was() {
    for (name, program) in powershells() {
        let folders = Folders::new("policy", &name);
        let prompt = format!("PS {}>", folders.start);
        // What PowerShell shows before its first prompt with that policy,
        // without the script and with it: PowerShell 7, for example, cannot
        // load PSReadLine, and says so.
        let mut before = Vec::new();
        for line in [
            folders.plain_line(&program, "-ExecutionPolicy Restricted"),
            folders.command_line(&program, "-ExecutionPolicy Restricted", ""),
        ] {
            let mut session = Session::start(&line, &folders.start);
            session.wait(&prompt, |session| {
                visible(&session.output).contains(&prompt)
            });
            session.write("cmd /c exit 3\r");
            session.wait("the second prompt", |session| {
                visible(&session.output).matches(&prompt).count() >= 2
            });
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {line}");
            assert_eq!(session.marks(), Vec::<String>::new(), "{name}: {line}");
            let text = visible(&session.output);
            before.push(text[..text.find(&prompt).unwrap()].to_owned());
        }
        assert_eq!(before[0], before[1], "{name}");
    }
}
#[test]
fn psreadline_marks_the_errors_of_a_line_in_the_prompt_as_without_the_script() {
    for (name, program) in powershells() {
        // The prompt of PowerShell, without commands, and one with them.
        for (setup, expected) in [
            ("", "> "),
            ("function prompt { (Get-Location).Path + '! ' };", ""),
        ] {
            let folders = Folders::new("prompttext", &name);
            let mut said = Vec::new();
            for line in [
                folders.plain_line_with(&program, "", setup),
                folders.command_line(&program, "", setup),
            ] {
                let mut session = Session::start(&line, &folders.start);
                session.wait("the prompt", |session| {
                    visible(&session.output).trim_end().ends_with(['>', '!'])
                });
                // The text that PSReadLine turns red while the line has an
                // error, which it takes from the prompt.
                session.write(
                    "'Prompt' + 'Text=[' + ((Get-PSReadLineOption).PromptText -join '|') + ']'\r",
                );
                session.wait("PromptText", |session| {
                    visible(&session.output).contains("PromptText=[")
                });
                session.write("exit 7\r");
                assert_eq!(session.end(), Some(7), "{name}: {line}");
                let text = visible(&session.output);
                let start = text.find("PromptText=[").unwrap() + "PromptText=[".len();
                said.push(text[start..start + text[start..].find(']').unwrap()].to_owned());
            }
            assert_eq!(said, [expected, expected], "{name}: {setup}");
        }
    }
}

#[test]
fn psreadline_reads_the_first_line_after_a_prompt_without_commands_that_fails() {
    for (name, program) in powershells() {
        // Also in a profile that stops at each error.
        for stop in ["", "$ErrorActionPreference = 'Stop';"] {
            let folders = Folders::new("failing", &name);
            let setup = format!("{stop} function prompt {{ 'PS ' + 1 / $null + '> ' }};");
            let line = folders.command_line(&program, "", &setup);
            let mut session = Session::start(&line, &folders.start);
            // What PowerShell shows when the prompt fails.
            session.wait("PS>", |session| visible(&session.output).contains("PS>"));
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {stop}");
            // PSReadLine keeps in its history the lines that it reads.
            let history = fs::read_to_string(&folders.history).unwrap_or_default();
            assert_eq!(
                history.lines().collect::<Vec<_>>(),
                ["exit 7"],
                "{name}: {stop}"
            );
        }
    }
}

#[test]
fn the_debugger_marks_the_prompt_of_powershell_as_without_the_script() {
    for (name, program) in powershells() {
        // Only the prompt of PowerShell: not one of the user.
        for (setup, normal, stopped) in [
            ("", "PS {start}>", "[DBG]: PS {start}>>"),
            ("function prompt { 'mine> ' };", "mine>", "mine>"),
        ] {
            let folders = Folders::new("debugger", &name);
            let line = folders.command_line(&program, "", setup);
            let mut session = Session::start(&line, &folders.start);
            session.prompts(1);
            // Windows PowerShell only stops in a script block.
            session.write("& { Wait-Debugger; 1 }\r");
            session.prompts(2);
            session.write("c\r");
            session.prompts(3);
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}");
            let start = &folders.start;
            let normal = normal.replace("{start}", start);
            let stopped = stopped.replace("{start}", start);
            assert_eq!(
                prompt_texts(&session.output),
                [normal.clone(), stopped, normal],
                "{name}: {setup}"
            );
        }
    }
}
#[test]
fn a_constrained_language_leaves_powershell_as_it_was() {
    for (name, program) in powershells() {
        let folders = Folders::new("constrained", &name);
        let setup = "$ExecutionContext.SessionState.LanguageMode = 'ConstrainedLanguage';";
        let prompt = format!("PS {}>", folders.start);
        // What PowerShell shows before its first prompt, without the script
        // and with it.
        let mut before = Vec::new();
        for line in [
            folders.plain_line_with(&program, "", setup),
            folders.command_line(&program, "", setup),
        ] {
            let mut session = Session::start(&line, &folders.start);
            session.wait(&prompt, |session| {
                visible(&session.output).contains(&prompt)
            });
            session.write("cmd /c exit 3\r");
            session.wait("the second prompt", |session| {
                visible(&session.output).matches(&prompt).count() >= 2
            });
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {line}");
            assert_eq!(session.marks(), Vec::<String>::new(), "{name}: {line}");
            let text = visible(&session.output);
            before.push(text[..text.find(&prompt).unwrap()].to_owned());
        }
        assert_eq!(before[0], before[1], "{name}");
    }
}
#[test]
fn without_psreadline_only_the_prompts_have_marks() {
    for (name, program) in powershells() {
        let folders = Folders::new("noreadline", &name);
        // Without the errors of the commands before the script, as the one
        // of -PredictionSource in Windows PowerShell.
        let setup = "Remove-Module PSReadLine; $Error.Clear();";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        // The script leaves no error of its own in $Error.
        session.write("'Errors: ' + $Error.Count\r");
        session.prompts(3);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [prompt(start), prompt(start), prompt(start)].concat(),
            "{name}"
        );
        assert!(visible(&session.output).contains("Errors: 0"), "{name}");
    }
}

#[test]
fn the_console_reads_the_lines_itself_if_the_reader_of_psreadline_fails() {
    for (name, program) in powershells() {
        // A reader that fails each time, as PSReadLine can: with a method
        // that throws, as PSReadLine, and with an error of its own.
        for setup in [
            "function PSConsoleHostReadLine { [IO.File]::ReadAllText('') };",
            "function PSConsoleHostReadLine { throw 'meiga' };",
        ] {
            let folders = Folders::new("reader", &name);
            let line = folders.command_line(&program, "", setup);
            let mut session = Session::start(&line, &folders.start);
            session.prompts(1);
            session.write("cmd /c exit 3\r");
            session.prompts(2);
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {setup}");
            // As without PSReadLine: only the prompts have marks.
            let start = &folders.start;
            assert_eq!(
                session.marks(),
                [prompt(start), prompt(start)].concat(),
                "{name}: {setup}"
            );
        }
    }
}

#[test]
fn the_explorer_takes_powershell_to_any_folder_and_writes_any_path() {
    for (name, program) in powershells() {
        let folders = Folders::new("explorer", &name);
        // Names that PowerShell would read in other ways without the quotes,
        // also the typographic ones, which it reads as '.
        let paths: Vec<String> = [
            "a b",
            "ñandú ü",
            "Bob's",
            "‘x’ ‚y‛",
            "[1]",
            "$HOME",
            "`n",
            "%PATH%",
            "!&;(){}@#,",
        ]
        .iter()
        .map(|name| {
            let path = Path::new(&folders.root).join(name);
            fs::create_dir(&path).unwrap();
            fs::write(path.join("f.txt"), "x").unwrap();
            path.to_str().unwrap().to_owned()
        })
        .collect();
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        // Nothing typed yet: the command line is as PowerShell left it.
        assert!(session.terminal().prompt_untouched(), "{name}");
        let mut count = 1;
        for path in &paths {
            let command = Shell::PowerShell.go_to(path).unwrap();
            session.write(&format!("{command}\r"));
            count += 1;
            session.prompts(count);
            let terminal = session.terminal();
            assert_eq!(
                terminal.shell().folder(),
                Some(&Folder::Windows(path.clone())),
                "{name}"
            );
            assert!(terminal.prompt_untouched(), "{name} {path}");
        }
        // Typed text touches it; Ctrl+C cancels it, and the new prompt is
        // untouched again.
        session.write("abc");
        session.typed("abc");
        assert!(!session.terminal().prompt_untouched(), "{name}");
        session.write("\x03");
        count += 1;
        session.prompts(count);
        assert!(session.terminal().prompt_untouched(), "{name}");
        // Each path between its quotes is the same path.
        for path in &paths {
            let file = Path::new(path).join("f.txt");
            let quoted = Shell::PowerShell.quote(file.to_str().unwrap()).unwrap();
            session.write(&format!("Test-Path -LiteralPath {quoted}\r"));
            count += 1;
            session.prompts(count);
        }
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let outputs = command_outputs(&session.output);
        let tested = &outputs[outputs.len() - paths.len()..];
        assert!(
            tested.iter().all(|shown| shown == "True"),
            "{name}: {tested:?}"
        );
    }
}

/// A program of the Microsoft Store that says its version, by its alias, or
/// `None` if there is none: PowerShell, or winget, which Windows 11 brings.
fn store_program() -> Option<PathBuf> {
    let aliases = PathBuf::from(env::var_os("LOCALAPPDATA")?).join(r"Microsoft\WindowsApps");
    [
        r"Microsoft.PowerShell_8wekyb3d8bbwe\pwsh.exe",
        r"Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\winget.exe",
    ]
    .into_iter()
    .map(|alias| aliases.join(alias))
    // An alias is a link that only Windows can open.
    .find(|alias| alias.symlink_metadata().is_ok())
}

/// A process that never runs, and that ends when it is dropped, also if the
/// test fails.
struct Suspended(Child);

impl Suspended {
    fn new(program: &Path) -> Self {
        let process = process::Command::new(program)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_SUSPENDED)
            .spawn()
            .unwrap();
        Self(process)
    }
}

impl Drop for Suspended {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_program_of_the_store_starts_while_another_one_of_its_package_runs() {
    // As PowerShell in a second tab. Windows puts the programs of a package
    // in a job that they share, which has to fit with the one of the session.
    // Without any, as CI may be, the test says so and passes.
    let Some(program) = store_program() else {
        println!("No program of the Microsoft Store");
        return;
    };
    // It only keeps the job of the package.
    let _other = Suspended::new(&program);
    let line = format!("\"{}\" --version", program.display());
    let mut session = Session::start(&line, &profiles::system_folder().unwrap());
    assert_eq!(session.end(), Some(0));
}
