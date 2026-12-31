//! Runs bash in WSL with the shell integration of meiga (ADR 0035) in the
//! ConPTY of meiga, with the environment that meiga gives it: the marks that
//! `shell-integration\meiga.bash` writes, which the line of its installer
//! loads from `MEIGA_BASH`, as WSL translates it, and what the terminal of
//! meiga learns from them; and how the explorer takes it to the folders of
//! Windows and of its own distribution, through their paths of Windows (ADR
//! 0041 and ADR 0042).
//!
//! Each session runs the first distribution of WSL that meiga finds, with
//! the command line of its profile, in the home folder of Linux, as a tab
//! does. After `--` it runs an interactive bash that reads a file of the
//! test instead of `~/.bashrc`, with the line of the installer: the tests
//! neither read nor change the files of the user, nor their history. The
//! script is in a folder with a quote, spaces and accents, as a name of a
//! user can have. Without WSL, as in CI, or without bash 5.1 or newer, in
//! which the script does nothing, each test says so and passes:
//! `tools\check-bash.ps1` checks the script in the bash of Linux there. The
//! tests suppose that WSL mounts the drives in `/mnt/`, as it does unless
//! `/etc/wsl.conf` says another folder: with another one, or none, they
//! fail.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::environment;
use meiga_core::explorer::path::THIS_PC;
use meiga_core::geometry::GridSize;
use meiga_core::prompt::Shell;
use meiga_core::shell::{self, Integration};
use meiga_core::term::{Folder, IntegratedShell, Mark, Terminal};
use meiga_core::wsl::{self, Distribution};
use meiga_win::conpty::{Command, Conpty, Input, Output, Pty};
use meiga_win::{Error, folders, profiles};

/// The script, as meiga writes it to `%LOCALAPPDATA%\meiga`.
const SCRIPT: &str = include_str!("../../../shell-integration/meiga.bash");

/// The line that the installer of the script adds to `~/.bashrc`.
const LINE: &str = r#"if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga"#;

/// The variable with the file that the bash of a session reads, which WSL
/// translates too.
const RC: &str = "MEIGA_TEST_RC";

/// How long a test waits for WSL at most, at each step: its first session
/// can start the virtual machine.
const TIMEOUT: Duration = Duration::from_secs(90);

const SIZE: GridSize = GridSize::new(120, 30);

/// The most output that a session can show: no test needs so much.
const MAX_OUTPUT: usize = 1 << 20;

/// The most characters of the output that a failure shows.
const MAX_SHOWN: usize = 20_000;

/// The marks of the prompt and of the command, as the script writes them:
/// B says that bash wrote it (ADR 0041), and after this, its distribution
/// and where it mounts the drives ([`b`], ADR 0042); and D without a code,
/// that it ended.
const A: &str = "133;A";
const B: &str = "133;B;meiga=bash";
const C: &str = "133;C";
const D: &str = "133;D";

/// The mark B of a bash of the distribution `name`, which mounts the drives
/// where WSL mounts them by default.
fn b(name: &str) -> String {
    format!("{B};wsl={name};mnt=/mnt/")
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

/// The command line of a tab of the first distribution of WSL that meiga
/// finds, in the home folder of Linux, and after it, the bash of the test,
/// with the name of the distribution; or why there is nothing to check: no
/// WSL, or no bash 5.1 or newer, in which the script does nothing.
fn wsl() -> Result<(String, String), String> {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let home = environment.get("USERPROFILE");
    let profile = profiles::detect(&environment, &system)
        .into_iter()
        .find(|profile| shell::program_name(&profile.command).eq_ignore_ascii_case("wsl"))
        .ok_or("No distribution of WSL")?;
    // The name of a profile of WSL is the one of its distribution.
    let version = process::Command::new(format!(r"{system}\wsl.exe"))
        .args(["-d", &profile.name, "-e", "bash", "-c"])
        .arg("echo $((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]))")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|version| version.trim().parse::<u32>().ok());
    if version.is_none_or(|version| version < 501) {
        return Err(format!("{} has no bash 5.1 or newer", profile.name));
    }
    let launch = profile.launch(home.as_deref(), &system, Integration::default());
    Ok((
        format!(
            r#"{} -- exec bash --noprofile --rcfile "${RC}" -i"#,
            launch.line()
        ),
        profile.name,
    ))
}

/// The folders of a session, which go away with it: the one of the test,
/// with the script, and the file that its bash reads.
struct Folders {
    root: String,
    script: String,
    rc: String,
}

impl Folders {
    fn new(test: &str) -> Self {
        let root = env::temp_dir().join(format!("meiga-wsl-{}-{test}", process::id()));
        let _ = fs::remove_dir_all(&root);
        let local = root.join("Local O'Brien ‘á’");
        fs::create_dir_all(local.join("meiga")).unwrap();
        let script = local.join(r"meiga\meiga.bash");
        fs::write(&script, SCRIPT).unwrap();
        // Without history, in /tmp, with a prompt without the folder.
        let rc = root.join("bashrc");
        fs::write(
            &rc,
            format!("unset HISTFILE\ncd /tmp\nPS1='\\$ '\n{LINE}\n"),
        )
        .unwrap();
        let text = |path: &Path| path.to_str().unwrap().to_owned();
        Self {
            root: text(&root),
            script: text(&script),
            rc: text(&rc),
        }
    }

    /// The environment of the tabs of meiga, with the script of bash, or
    /// without it, as when the configuration turns the shell integration
    /// off; and the file of the test.
    fn environment(&self, integration: bool) -> Vec<u16> {
        let mut environment = profiles::environment();
        environment::prepare(&mut environment, env!("CARGO_PKG_VERSION"));
        environment::share_bash_script(&mut environment, integration.then_some(&*self.script));
        environment.set(RC, &self.rc);
        let wslenv = environment.get("WSLENV").unwrap_or_default();
        environment.set("WSLENV", &format!("{wslenv}:{RC}/p"));
        environment.block()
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

/// A bash in WSL in the ConPTY of meiga, and what it has shown.
struct Session {
    pty: Pty,
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The exit code of WSL, once it ended.
    ended: Option<Option<u32>>,
}

impl Session {
    /// Runs `line` with `environment`, an environment block.
    fn start(line: &str, environment: &[u16]) -> Self {
        let command = Command {
            line,
            folder: None,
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

    /// Waits until `ready` says that bash has shown `what`.
    fn wait(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !ready(self) {
            let failed = |session: &Self, why: &str| -> ! {
                let output = String::from_utf8_lossy(&session.output);
                let shown: String = output.chars().take(MAX_SHOWN).collect();
                panic!("{why} while waiting for {what}; WSL showed {shown:?}")
            };
            if self.ended.is_some() {
                failed(self, "WSL ended");
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                failed(self, "time passed");
            }
            if self.output.len() > MAX_OUTPUT {
                failed(self, "WSL wrote too much");
            }
            match self.events.recv_timeout(left) {
                Ok(Event::Received(bytes)) => self.output.extend(bytes),
                Ok(Event::Ended(code)) => self.ended = Some(code),
                Ok(Event::Failed(error)) => failed(self, &format!("WSL failed: {error}")),
                Err(_) => failed(self, "time passed"),
            }
        }
    }

    /// Waits until bash has shown `count` prompts in all, by their marks B.
    fn prompts(&mut self, count: usize) {
        self.wait(&format!("{count} prompts"), |session| {
            session
                .marks()
                .iter()
                .filter(|mark| mark.split(';').take(3).eq(B.split(';')))
                .count()
                >= count
        });
    }

    /// Types `line` and Enter, and waits for the prompt after it, the
    /// prompt number `count`.
    fn run(&mut self, line: &str, count: usize) {
        self.write(&format!("{line}\r"));
        self.prompts(count);
    }

    /// Waits for the end of the session, and returns its exit code.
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
/// OSC 133 and OSC 7 say, as `133;A` or `7;file://ana-pc/tmp`.
fn marks(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]")
        .skip(1)
        .map(|osc| osc.split(['\x07', '\x1b']).next().unwrap_or_default())
        .filter(|osc| osc.starts_with("133;") || osc.starts_with("7;"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn bash_in_wsl_tells_the_terminal_its_folder_and_where_its_prompts_and_commands_are() {
    let (line, name) = match wsl() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("marks");
    let mut session = Session::start(&line, &folders.environment(true));
    session.prompts(1);
    let start = session.marks();
    let Some(Folder::Url { host, path }) = session.terminal().shell().folder().cloned() else {
        panic!("bash did not tell its folder: {start:?}");
    };
    assert_eq!(path, "/tmp");
    assert!(!host.is_empty());
    // Its distribution, where WSL mounts the drives by default.
    assert_eq!(
        session.terminal().shell().distribution(),
        Distribution::new(&name, Some("/mnt/")).as_ref()
    );
    let url = start[0].strip_suffix("/tmp").unwrap().to_owned();
    // A folder with a space, an accent and a percent sign.
    let folder = format!("/tmp/meiga wsl {}/á b%c", process::id());
    session.run(&format!(r#"mkdir -p "{folder}" && cd "$_""#), 2);
    let terminal = session.terminal();
    assert_eq!(
        terminal.shell().folder(),
        Some(&Folder::Url {
            host: host.clone(),
            path: folder.clone()
        })
    );
    assert_eq!(terminal.shell().exit_code(), Some(0));
    session.run("false", 3);
    let terminal = session.terminal();
    assert_eq!(terminal.shell().exit_code(), Some(1));
    assert_eq!(
        terminal.shell().mark(),
        Some(Mark::Command(Some(IntegratedShell::Bash)))
    );
    // Ctrl+C on a line that does not run: neither C nor D.
    session.write("echo partial");
    session.write("\x03");
    session.prompts(4);
    session.run(
        &format!(r#"cd /tmp && rm -rf "/tmp/meiga wsl {}""#, process::id()),
        5,
    );
    session.write("exit 3\r");
    assert_eq!(session.end(), Some(3));
    let encoded = format!("/tmp/meiga%20wsl%20{}/%C3%A1%20b%25c", process::id());
    let at = |path: &str| [format!("{url}{path}"), A.to_owned(), b(&name)];
    let ran = |code: i32, path: &str| {
        [
            vec![C.to_owned(), format!("133;D;{code}")],
            at(path).to_vec(),
        ]
        .concat()
    };
    assert_eq!(
        session.marks(),
        [
            at("/tmp").to_vec(),
            ran(0, &encoded),
            ran(1, &encoded),
            at(&encoded).to_vec(),
            ran(0, "/tmp"),
            // exit runs as a command, and bash says that it ended.
            vec![C.to_owned(), D.to_owned()],
        ]
        .concat()
    );
}

#[test]
fn bash_says_that_it_ended_also_with_ctrl_d() {
    let (line, name) = match wsl() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("ctrl-d");
    let mut session = Session::start(&line, &folders.environment(true));
    session.prompts(1);
    session.write("\x04");
    session.end();
    // Ctrl+D runs no command, nor PS0, so no C: D comes right after the B
    // of the last prompt, which no longer says that bash reads (ADR 0041).
    let marks = session.marks();
    assert_eq!(marks[marks.len() - 2..], [b(&name), D.to_owned()]);
    assert_eq!(session.terminal().shell().mark(), Some(Mark::Done(None)));
}

#[test]
fn each_prompt_turns_off_the_kitty_keyboard_protocol_that_a_program_left_on() {
    let (line, _) = match wsl() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("keyboard");
    let mut session = Session::start(&line, &folders.environment(true));
    session.prompts(1);
    session.run(r"printf '\e[=1u'", 2);
    let output = String::from_utf8_lossy(&session.output).into_owned();
    let (_, after) = output.split_once("\x1b[=1u").unwrap();
    assert!(after.contains("\x1b[=0u"), "{output:?}");
    assert!(!session.terminal().modes().kitty_keyboard);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
}

#[test]
fn without_meiga_bash_the_line_of_the_installer_does_nothing() {
    let (line, _) = match wsl() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("off");
    let mut session = Session::start(&line, &folders.environment(false));
    session.write("echo \"ready $((40 + 2))\"\r");
    session.wait("its answer", |session| {
        String::from_utf8_lossy(&session.output).contains("ready 42")
    });
    session.write("exit 5\r");
    assert_eq!(session.end(), Some(5));
    assert_eq!(session.marks(), Vec::<String>::new());
    assert_eq!(session.terminal().shell().folder(), None);
}

/// Where WSL mounts `path`, a path of Windows on a drive: as `/mnt/c/a`.
fn mounted(path: &str) -> String {
    let (drive, rest) = path.split_at(2);
    format!(
        "/mnt/{}{}",
        drive[..1].to_ascii_lowercase(),
        rest.replace('\\', "/")
    )
}

#[test]
fn the_explorer_takes_bash_in_wsl_to_any_folder_of_windows() {
    let (line, _) = match wsl() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("explorer");
    // Names that bash reads in its own way without the quotes.
    let paths: Vec<String> = ["a b", "ñandú ü", "Bob's", "$HOME `x`", "!&;(){}%#~="]
        .iter()
        .map(|name| {
            let path = Path::new(&folders.root).join(name);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("f.txt"), "x").unwrap();
            path.to_str().unwrap().to_owned()
        })
        .collect();
    let mut session = Session::start(&line, &folders.environment(true));
    session.prompts(1);
    // Nothing typed yet: the command line is as bash left it.
    assert!(session.terminal().prompt_untouched());
    // The shell that its B says, in its distribution.
    let shell = Shell::at(
        IntegratedShell::Bash,
        session.terminal().shell().distribution(),
    )
    .unwrap();
    let mut count = 1;
    for path in &paths {
        count += 1;
        session.run(&shell.go_to(path).unwrap(), count);
        let terminal = session.terminal();
        let folder = terminal.shell().folder();
        assert!(
            matches!(folder, Some(Folder::Url { path: linux, .. }) if *linux == mounted(path)),
            "{path}: {folder:?}"
        );
        assert!(terminal.prompt_untouched(), "{path}");
    }
    // Typed text touches it; Ctrl+C cancels it, and the new prompt is
    // untouched again.
    session.write("abc");
    session.wait("abc", |session| {
        let output = String::from_utf8_lossy(&session.output);
        output
            .rsplit_once("\x1b]133;B")
            .is_some_and(|(_, after)| after.contains("abc"))
    });
    assert!(!session.terminal().prompt_untouched());
    session.write("\x03");
    count += 1;
    session.prompts(count);
    assert!(session.terminal().prompt_untouched());
    // Each path between its quotes is the same path: bash finds all the
    // files.
    let files: Vec<String> = paths
        .iter()
        .map(|path| {
            let file = Path::new(path).join("f.txt");
            shell.quote(file.to_str().unwrap()).unwrap()
        })
        .collect();
    count += 1;
    session.run(
        &format!(
            "n=0; for f in {}; do [ -f \"$f\" ] && n=$((n + 1)); done; echo \"found $n\"",
            files.join(" ")
        ),
        count,
    );
    let output = String::from_utf8_lossy(&session.output);
    assert!(
        output.contains(&format!("found {}", paths.len())),
        "{files:?}: {output:?}"
    );
    session.write("exit 3\r");
    assert_eq!(session.end(), Some(3));
}

/// Names of folders of Linux that Windows does not allow, or that the
/// shells read in their own way, and their names in Windows, as WSL gives
/// them through its share (ADR 0042).
const LINUX_NAMES: [(&str, &str); 5] = [
    ("a:b", "a\u{F03A}b"),
    ("it's \"q\"", "it's \u{F022}q\u{F022}"),
    ("back\\slash", "back\u{F05C}slash"),
    ("x*?<>|", "x\u{F02A}\u{F03F}\u{F03C}\u{F03E}\u{F07C}"),
    ("ñ á $HOME `x`", "ñ á $HOME `x`"),
];

/// A folder of Linux, made through the share of its distribution, which
/// goes away with what is in it.
struct LinuxFolder(String);

impl Drop for LinuxFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_explorer_takes_bash_in_wsl_to_its_own_folders_by_their_paths_of_windows() {
    let (line, name) = match wsl() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("linux");
    let distribution = Distribution::new(&name, Some("/mnt/")).unwrap();
    // Made from Windows, through the share of the distribution, as the
    // panel goes there. In /var/tmp: systemd empties /tmp when it starts,
    // which the first session of a distribution does, also when the share
    // started the distribution, and wrote there, before.
    let linux_root = format!("/var/tmp/meiga-wsl-{}-linux", process::id());
    let root = LinuxFolder(distribution.windows_path(&linux_root));
    // Without what a run with the same number of process left.
    let _ = fs::remove_dir_all(&root.0);
    let paths: Vec<(String, String)> = LINUX_NAMES
        .iter()
        .map(|(linux, windows)| {
            let path = format!(r"{}\{windows}", root.0);
            fs::create_dir_all(&path).unwrap();
            fs::write(format!(r"{path}\f.txt"), "x").unwrap();
            (format!("{linux_root}/{linux}"), path)
        })
        .collect();
    fs::write(format!(r"{}\.hidden", root.0), "x").unwrap();
    // The panel reads it there, with the names that start with a dot hidden.
    let listing = folders::read(&root.0, &AtomicBool::new(false)).unwrap();
    for (_, windows) in LINUX_NAMES {
        assert!(listing.position(windows).is_some(), "{windows}");
    }
    let dot = listing.get(listing.position(".hidden").unwrap()).unwrap();
    assert!(dot.kind.hidden);
    // This PC has its root.
    let this_pc = folders::read(THIS_PC, &AtomicBool::new(false)).unwrap();
    assert!(this_pc.position(&wsl::root(&name)).is_some(), "{name}");
    let mut session = Session::start(&line, &folders.environment(true));
    session.prompts(1);
    let shell = Shell::at(
        IntegratedShell::Bash,
        session.terminal().shell().distribution(),
    )
    .unwrap();
    assert_eq!(shell, Shell::Wsl(distribution.clone()));
    let folder = |session: &Session| match session.terminal().shell().folder() {
        Some(Folder::Url { path, .. }) => path.clone(),
        other => panic!("not a folder of Linux: {other:?}"),
    };
    let mut count = 1;
    for (linux, windows) in &paths {
        count += 1;
        session.run(&shell.go_to(windows).unwrap(), count);
        assert_eq!(folder(&session), *linux, "{windows}");
        assert_eq!(distribution.windows_path(linux), *windows);
    }
    // Also through \\wsl$, the share of before.
    count += 1;
    let old = root.0.replacen(r"\\wsl.localhost\", r"\\wsl$\", 1);
    session.run(&shell.go_to(&old).unwrap(), count);
    assert_eq!(folder(&session), linux_root);
    // Each file between its quotes: bash finds them all.
    let files: Vec<String> = paths
        .iter()
        .map(|(_, windows)| shell.quote(&format!(r"{windows}\f.txt")).unwrap())
        .collect();
    count += 1;
    session.run(
        &format!(
            "n=0; for f in {}; do [ -f \"$f\" ] && n=$((n + 1)); done; echo \"found $n\"",
            files.join(" ")
        ),
        count,
    );
    let output = String::from_utf8_lossy(&session.output);
    assert!(
        output.contains(&format!("found {}", paths.len())),
        "{files:?}: {output:?}"
    );
    // Below a link of Linux, which Windows does not follow through the
    // share, bash gives its folder without the link; and the share gives it
    // as a link, not a folder, which the explorer does not go into.
    count += 1;
    session.run(
        &format!("ln -s '{linux_root}/a:b' {linux_root}/link && cd {linux_root}/link"),
        count,
    );
    assert_eq!(folder(&session), format!("{linux_root}/a:b"));
    let listing = folders::read(&root.0, &AtomicBool::new(false)).unwrap();
    let link = listing.get(listing.position("link").unwrap()).unwrap();
    assert!(link.kind.link && !link.kind.folder, "{:?}", link.kind);
    session.write("exit\r");
    session.end();
}
