//! Runs cmd with the shell integration of meiga (ADR 0034) in the ConPTY of
//! meiga, with the environment that meiga gives it: the marks that its
//! `PROMPT` writes around each prompt, with the folder, and what the
//! terminal of meiga learns from them.
//!
//! Each session is the one of the profile of cmd with `/d`, which leaves out
//! the commands of the AutoRun of the registry, as a test has to, and with
//! the `PROMPT` that meiga makes from the one of the user, or from none. It
//! starts in a folder with quotes, an accent and the characters that cmd
//! reads in its own way: `;`, `$`, `%`, `^`, `(`, `)` and `!`.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::environment;
use meiga_core::geometry::GridSize;
use meiga_core::profile::COMMAND_PROMPT;
use meiga_core::prompt::Shell;
use meiga_core::shell;
use meiga_core::term::{Folder, IntegratedShell, Mark, Terminal};
use meiga_win::conpty::{Command, Conpty, Input, Output, Pty};
use meiga_win::{Error, profiles};

/// How long a test waits for cmd at most, at each step.
const TIMEOUT: Duration = Duration::from_secs(60);

const SIZE: GridSize = GridSize::new(120, 30);

/// The most output that a session can show: no test needs so much.
const MAX_OUTPUT: usize = 1 << 20;

/// The most characters of the output that a failure shows.
const MAX_SHOWN: usize = 20_000;

/// The marks of the prompt, as the `PROMPT` of meiga writes them: B says
/// that cmd wrote it (ADR 0041).
const A: &str = "133;A";
const B: &str = "133;B;meiga=cmd";

/// The marks of a prompt in each of `paths`, one after the other: A, the
/// folder and B.
fn prompts(paths: &[&str]) -> Vec<String> {
    paths
        .iter()
        .flat_map(|path| [A.to_owned(), format!("9;9;\"{path}\""), B.to_owned()])
        .collect()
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

/// The command line of the profile of cmd that meiga finds, with `/d`.
fn cmd() -> String {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let profile = profiles::detect(&environment, &system)
        .into_iter()
        .find(|profile| profile.name == COMMAND_PROMPT)
        .unwrap();
    format!("{} /d", profile.command)
}

/// The environment of the tabs of cmd: the one of the tabs of meiga, with
/// `user` as the `PROMPT` of the user, or without one, and then the `PROMPT`
/// that meiga gives cmd from it, if it gives one.
fn environment(user: Option<&str>) -> Vec<u16> {
    let mut environment = profiles::environment();
    environment::prepare(&mut environment, env!("CARGO_PKG_VERSION"));
    match user {
        Some(prompt) => environment.set(shell::PROMPT, prompt),
        None => environment.remove(shell::PROMPT),
    }
    if let Some(prompt) = shell::cmd_prompt(user) {
        environment.set(shell::PROMPT, &prompt);
    }
    environment.block()
}

/// `folder` with the long names of its folders, as cmd shows it: the
/// temporary folder can have a short one, as in CI (`RUNNER~1`).
fn long(folder: &Path) -> PathBuf {
    let canonical = fs::canonicalize(folder).unwrap();
    let text = canonical.to_str().unwrap();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
}

/// The folders of a session, which go away with it: the one of the test,
/// and the one where cmd starts, inside it, with its folder `sub`.
struct Folders {
    root: String,
    start: String,
    sub: String,
}

impl Folders {
    fn new(test: &str) -> Self {
        let root = env::temp_dir().join(format!("meiga-cmd-{}-{test}", process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let root = long(&root);
        let start = root.join("start ‘á’ a;b $c %d% ^e (f) !g!");
        fs::create_dir_all(start.join("sub")).unwrap();
        let text = |path: &Path| path.to_str().unwrap().to_owned();
        Self {
            sub: text(&start.join("sub")),
            start: text(&start),
            root: text(&root),
        }
    }

    /// Writes the batch file `name` in the folder where cmd starts.
    fn batch(&self, name: &str, lines: &str) {
        fs::write(Path::new(&self.start).join(name), lines).unwrap();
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

/// A cmd in the ConPTY of meiga, and what it has shown.
struct Session {
    pty: Pty,
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The exit code of cmd, once it ended.
    ended: Option<Option<u32>>,
}

impl Session {
    /// Runs cmd in `folder`, with `environment`, an environment block.
    fn start(folder: &str, environment: &[u16]) -> Self {
        let line = cmd();
        let command = Command {
            line: &line,
            folder: Some(folder),
            preferred: None,
            environment: Some(environment),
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

    /// Waits until `ready` says that cmd has shown `what`.
    fn wait(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !ready(self) {
            let failed = |session: &Self, why: &str| -> ! {
                let output = String::from_utf8_lossy(&session.output);
                let shown: String = output.chars().take(MAX_SHOWN).collect();
                panic!("{why} while waiting for {what}; cmd showed {shown:?}")
            };
            if self.ended.is_some() {
                failed(self, "cmd ended");
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                failed(self, "time passed");
            }
            if self.output.len() > MAX_OUTPUT {
                failed(self, "cmd wrote too much");
            }
            match self.events.recv_timeout(left) {
                Ok(Event::Received(bytes)) => self.output.extend(bytes),
                Ok(Event::Ended(code)) => self.ended = Some(code),
                Ok(Event::Failed(error)) => failed(self, &format!("cmd failed: {error}")),
                Err(_) => failed(self, "time passed"),
            }
        }
    }

    /// Waits until cmd has shown `count` prompts in all, by their marks B.
    fn prompts(&mut self, count: usize) {
        self.wait(&format!("{count} prompts"), |session| {
            session.marks().iter().filter(|mark| *mark == B).count() >= count
        });
    }

    /// Types `line` and Enter, and waits for the prompt after it, the
    /// prompt number `count`.
    fn run(&mut self, line: &str, count: usize) {
        self.write(&format!("{line}\r"));
        self.prompts(count);
    }

    /// Waits for the end of cmd, and returns its exit code.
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
/// OSC 133 and OSC 9;9 say, as `133;A` or `9;9;"C:\a"`.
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

/// The text of each prompt in `output`, between its marks A and B, with
/// `\n` between its lines.
fn prompt_texts(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]133;A")
        .skip(1)
        .filter_map(|part| part.split_once("\x1b]133;B"))
        .map(|(prompt, _)| visible(prompt.as_bytes()).replace('\r', ""))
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
fn the_folder_follows_cd_pushd_and_popd_and_the_marks_follow_the_prompts() {
    let folders = Folders::new("cd");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    session.run("cd sub", 2);
    session.run("cd ..", 3);
    session.run("pushd ..", 4);
    session.run("popd", 5);
    session.run(r"cd \", 6);
    // An empty line, and a program that fails: neither C nor D, which cmd
    // cannot tell.
    session.run("", 7);
    session.run("cmd /d /c exit 3", 8);
    session.write("exit\r");
    // cmd ends with the code of the last command, as without the marks.
    assert_eq!(session.end(), Some(3));
    let drive = &folders.start[..3];
    assert_eq!(drive.get(1..), Some(r":\"));
    let (start, sub, root) = (&*folders.start, &*folders.sub, &*folders.root);
    assert_eq!(
        session.marks(),
        prompts(&[start, sub, start, root, start, drive, drive, drive])
    );
    // What cmd showed: its prompt, as without the marks.
    assert_eq!(
        prompt_texts(&session.output)[..3],
        [format!("{start}>"), format!("{sub}>"), format!("{start}>")]
    );
    let terminal = session.terminal();
    let shell = terminal.shell();
    assert_eq!(shell.folder(), Some(&Folder::Windows(drive.to_owned())));
    assert_eq!(
        shell.mark(),
        Some(Mark::Command(Some(IntegratedShell::Cmd)))
    );
    assert_eq!(shell.exit_code(), None);
}

#[test]
fn the_prompt_of_the_user_shows_as_it_was_between_the_marks() {
    let folders = Folders::new("user");
    let (start, sub) = (folders.start.as_str(), folders.sub.as_str());
    let meiga = shell::cmd_prompt(None).unwrap();
    for (user, shown) in [
        // In two lines.
        ("$P$_$G", format!("{start}\n>")),
        // With colours, a $ and spaces.
        ("$E[32m$P$E[0m $$ ", format!("{start} $ ")),
        // The one of meiga, in a meiga started from a tab of cmd, which
        // meiga leaves as it is: the marks once.
        (&*meiga, format!("{start}>")),
    ] {
        let mut session = Session::start(start, &environment(Some(user)));
        session.prompts(1);
        session.run("cd sub", 2);
        session.write("exit\r");
        assert_eq!(session.end(), Some(0), "{user}");
        assert_eq!(session.marks(), prompts(&[start, sub]), "{user}");
        assert_eq!(prompt_texts(&session.output)[0], shown, "{user}");
    }
}

#[test]
fn a_prompt_with_the_folder_of_windows_terminal_gets_only_the_marks_of_the_prompt() {
    // The recipe of Windows Terminal for the folder, which its tutorial
    // saves with setx: the folder without quotes, and only once. meiga takes
    // it whole, also with its `;`.
    let folders = Folders::new("wt");
    let (start, sub) = (&*folders.start, &*folders.sub);
    let mut session = Session::start(start, &environment(Some(r"$e]9;9;$P$e\$P$G")));
    session.prompts(1);
    session.run("cd sub", 2);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let prompt = |path: &str| [A.to_owned(), format!("9;9;{path}"), B.to_owned()];
    assert_eq!(session.marks(), [prompt(start), prompt(sub)].concat());
    assert_eq!(
        session.terminal().shell().folder(),
        Some(&Folder::Windows(folders.sub.clone()))
    );
}

#[test]
fn each_prompt_turns_off_the_kitty_keyboard_protocol_that_a_program_left_on() {
    let folders = Folders::new("keyboard");
    folders.batch("dies.bat", "@echo \x1b[=1u\r\n");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    session.run(r".\dies.bat", 2);
    let output = String::from_utf8_lossy(&session.output).into_owned();
    let (_, after) = output.split_once("\x1b[=1u").unwrap();
    assert!(after.contains("\x1b[=0u\x1b]133;A"), "{output:?}");
    assert!(!session.terminal().modes().kitty_keyboard);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
}

#[test]
fn a_script_that_adds_to_the_prompt_keeps_the_marks() {
    // As activate.bat of a virtual environment of Python does, with the
    // quotes of `set "NAME=value"`, which end at the last one of the line.
    let folders = Folders::new("venv");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    session.run(r#"set "PROMPT=(venv) %PROMPT%""#, 2);
    session.run("cd sub", 3);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let (start, sub) = (&*folders.start, &*folders.sub);
    assert_eq!(session.marks(), prompts(&[start, start, sub]));
    // Its text goes before the mark A, and shows as it is.
    let shown = visible(&session.output);
    assert!(shown.contains(&format!("(venv) {sub}>")), "{shown}");
}

#[test]
fn a_cmd_inside_the_tab_tells_its_folder_with_the_same_prompt() {
    let folders = Folders::new("nested");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    // It gets the PROMPT in its environment.
    session.run("cmd /d", 2);
    session.run("cd sub", 3);
    // Back in the first one, which stayed in its folder.
    session.run("exit", 4);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let (start, sub) = (&*folders.start, &*folders.sub);
    assert_eq!(session.marks(), prompts(&[start, start, sub, start]));
    assert_eq!(
        session.terminal().shell().folder(),
        Some(&Folder::Windows(folders.start.clone()))
    );
}

#[test]
fn a_batch_with_echo_on_shows_the_prompt_before_each_line_and_one_with_echo_off_does_not() {
    let folders = Folders::new("batch");
    folders.batch("on.bat", "echo ola\r\ncd sub\r\n");
    folders.batch("off.bat", "@echo off\r\necho adeus\r\ncd ..\r\n");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    // With echo on, cmd shows the prompt before each line, also its
    // marks; and the folder follows the batch.
    session.run(r".\on.bat", 4);
    // With echo off, no prompt until the batch ends.
    session.run(r"..\off.bat", 5);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let (start, sub) = (&*folders.start, &*folders.sub);
    assert_eq!(session.marks(), prompts(&[start, start, start, sub, start]));
    let shown = visible(&session.output);
    let lines: Vec<&str> = shown.lines().map(str::trim_end).collect();
    assert!(
        lines.contains(&"ola") && lines.contains(&"adeus"),
        "{shown}"
    );
}

/// Waits until cmd shows `text` after its last prompt.
fn wait_typed(session: &mut Session, text: &str) {
    session.wait(text, |session| {
        let output = String::from_utf8_lossy(&session.output);
        output
            .rsplit_once("\x1b]133;B")
            .is_some_and(|(_, after)| visible(after.as_bytes()).contains(text))
    });
}

#[test]
fn the_explorer_takes_cmd_to_any_folder_and_writes_any_path() {
    let folders = Folders::new("explorer");
    // Names that cmd reads in its own way: its variables, which it expands
    // also between quotes, and its signs.
    let paths: Vec<String> = [
        "a b",
        "ñandú ü",
        "Bob's",
        "100%",
        "%PATH%",
        "%%",
        "a&b^c",
        "(x) !y! ;z",
    ]
    .iter()
    .map(|name| {
        let path = Path::new(&folders.root).join(name);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("f.txt"), "x").unwrap();
        path.to_str().unwrap().to_owned()
    })
    .collect();
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    // Nothing typed yet: the command line is as cmd left it.
    assert!(session.terminal().prompt_untouched());
    // At its prompt, the title of the console is the path of cmd alone, or
    // the one with which it started, which the ConPTY does not send: it
    // says that cmd runs no command (ADR 0041), also after each one.
    let line = cmd();
    let own_title = |session: &Session| {
        let terminal = session.terminal();
        match terminal.title() {
            Some(title) => shell::program_title(title, &line) == Some(""),
            None => !terminal.gave_title(),
        }
    };
    assert!(own_title(&session));
    // While a command runs, cmd says it in its title.
    session.write("ping -n 3 127.0.0.1 >nul\r");
    session.wait("the title of the command", |session| !own_title(session));
    session.prompts(2);
    session.wait("the own title of cmd", own_title);
    let mut count = 2;
    let drive = folders.root[..3].to_owned();
    for path in paths.iter().chain([&drive]) {
        count += 1;
        session.run(&Shell::Cmd.go_to(path).unwrap(), count);
        let terminal = session.terminal();
        assert_eq!(
            terminal.shell().folder(),
            Some(&Folder::Windows(path.clone()))
        );
        assert!(terminal.prompt_untouched(), "{path}");
        session.wait("the own title of cmd", own_title);
    }
    // A folder of the network, with a letter of drive, while the computer
    // lets the user read its own disk through it.
    let share = r"\\localhost\C$\Windows";
    if fs::metadata(share).is_ok() {
        count += 1;
        session.run(&Shell::Cmd.go_to(share).unwrap(), count);
        let folder = session.terminal().shell().folder().cloned();
        let Some(Folder::Windows(mapped)) = folder else {
            panic!("pushd went nowhere: {folder:?}");
        };
        assert!(mapped.ends_with(r":\Windows"), "{mapped}");
        count += 1;
        session.run("popd", count);
    }
    // Typed text touches it; Ctrl+C cancels it, and the new prompt is
    // untouched again.
    session.write("abc");
    wait_typed(&mut session, "abc");
    assert!(!session.terminal().prompt_untouched());
    session.write("\x03");
    count += 1;
    session.prompts(count);
    assert!(session.terminal().prompt_untouched());
    // Each path between its quotes is the same path: `ver` shows the
    // version of Windows only if it is there.
    let version = "Microsoft Windows [";
    let before = visible(&session.output).matches(version).count();
    for path in &paths {
        let file = Path::new(path).join("f.txt");
        let quoted = Shell::Cmd.quote(file.to_str().unwrap()).unwrap();
        count += 1;
        session.run(&format!("if exist {quoted} ver"), count);
    }
    session.write("exit\r");
    session.end();
    let shown = visible(&session.output);
    assert_eq!(
        shown.matches(version).count() - before,
        paths.len(),
        "{shown}"
    );
}
