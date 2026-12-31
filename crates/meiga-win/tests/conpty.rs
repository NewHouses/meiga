//! Runs real programs in pseudoconsoles: in the ConPTY of meiga, which
//! tools\fetch-conpty.ps1 extracts to <target>\conpty, and in the one of
//! Windows.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::mem;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Stdio};
use std::ptr;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use meiga_core::geometry::GridSize;
use meiga_core::input::{ControlKeys, KeyEncoder, KeyEvent};
use meiga_core::term::{Screen, Terminal};
use meiga_core::text::CellChar;
use meiga_win::conpty::{self, Command, Conpty, Input, Output, Priority, Pty, Source};
use meiga_win::{Error, profiles};
use windows_sys::Win32::Foundation::{HANDLE, HWND, TRUE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{
    CONSOLE_SCREEN_BUFFER_INFO, CTRL_CLOSE_EVENT, ENABLE_PROCESSED_OUTPUT,
    ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, ENHANCED_KEY,
    GetConsoleMode, GetConsoleScreenBufferInfo, GetConsoleWindow, GetStdHandle, LEFT_CTRL_PRESSED,
    RIGHT_ALT_PRESSED, ReadConsoleW, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler,
    SetConsoleMode,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
    QueryInformationJobObject, SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetThreadPriority, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW,
    THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL, WaitForSingleObject,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_ESCAPE, VK_MENU, VK_OEM_5, VK_RETURN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GW_OWNER, GetWindow, WS_OVERLAPPED,
};
use windows_sys::core::BOOL;

/// How long a test waits for a session at most. A session that gets stuck
/// while it closes ends 10 s after the last of its programs ended.
const TIMEOUT: Duration = Duration::from_secs(60);

/// `STATUS_CONTROL_C_EXIT`: the exit code of a console program whose console
/// closes.
const CONSOLE_CLOSED: u32 = 0xC000_013A;

/// The exit code of a program that the session ends: because it had not
/// finished connecting when the session closed, or because it did not end by
/// itself after the pseudoconsole closed.
const KILLED: u32 = 1;

/// `STATUS_DLL_INIT_FAILED`: the exit code of a console program whose
/// console ends before the program has connected to it.
const NOT_CONNECTED: u32 = 0xC000_0142;

/// `ERROR_FILE_NOT_FOUND` and `ERROR_DIRECTORY`: the errors of
/// CreateProcessW when the program, or the folder where it starts, are not
/// there.
const FILE_NOT_FOUND: i32 = 2;
const NOT_A_FOLDER: i32 = 267;

/// The ConPTY that tools\fetch-conpty.ps1 extracts to <target>\conpty: a
/// folder above this test program, which runs from <target>\debug\deps.
fn bundled() -> Conpty {
    let exe = std::env::current_exe().unwrap();
    let folder = exe
        .ancestors()
        .map(|folder| folder.join("conpty"))
        .find(|folder| folder.join("conpty.dll").is_file())
        .expect("the ConPTY of meiga is not in the target folder: run tools\\fetch-conpty.ps1");
    Conpty::bundled(&folder).unwrap()
}

enum Event {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
    FellBack,
}

/// How a session ended.
#[derive(Debug)]
enum End {
    /// The program ended, with this exit code, if there is one.
    Ended(Option<u32>),
    /// The program could not start.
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

    fn fell_back(&mut self) {
        let _ = self.0.send(Event::FellBack);
    }
}

/// Like [`Channel`], but it also types a line on the reader thread when
/// the program first shows something, as a terminal answers a question.
struct Answering {
    channel: Channel,
    line: Option<&'static [u8]>,
}

impl Output for Answering {
    fn received(&mut self, bytes: &[u8], input: &Input) {
        if let Some(line) = self.line.take() {
            input.write(line);
        }
        self.channel.received(bytes, input);
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        self.channel.ended(exit_code);
    }

    fn failed(&mut self, error: Error) {
        self.channel.failed(error);
    }
}

/// Like [`Channel`], but what the program shows goes first to a terminal of
/// meiga, whose answers go to the program, as in a tab.
struct Tab {
    channel: Channel,
    terminal: Arc<Mutex<Terminal>>,
}

impl Output for Tab {
    fn received(&mut self, bytes: &[u8], input: &Input) {
        let mut answers = Vec::new();
        let mut terminal = self.terminal.lock().unwrap();
        terminal.feed(bytes);
        terminal.take_responses(&mut answers);
        drop(terminal);
        if !answers.is_empty() {
            input.write(&answers);
        }
        self.channel.received(bytes, input);
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        self.channel.ended(exit_code);
    }

    fn failed(&mut self, error: Error) {
        self.channel.failed(error);
    }
}

/// What a session has shown.
struct Transcript {
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The writer started the program in its folder, because it could not
    /// start it in the preferred one, and it could not start there either.
    fell_back: bool,
}

impl Transcript {
    /// Waits for the next event and keeps its output. Returns how the
    /// session ended, when it ends.
    fn next(&mut self, deadline: Instant) -> Option<End> {
        let timeout = deadline.saturating_duration_since(Instant::now());
        match self.events.recv_timeout(timeout) {
            Ok(Event::Received(bytes)) => {
                self.output.extend(bytes);
                None
            }
            Ok(Event::FellBack) => {
                self.fell_back = true;
                None
            }
            Ok(Event::Ended(exit_code)) => Some(End::Ended(exit_code)),
            Ok(Event::Failed(error)) => Some(End::Failed(error)),
            Err(error) => panic!("{error} after {TIMEOUT:?}; it showed {:?}", self.text()),
        }
    }

    /// Waits until the output contains `text`.
    fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + TIMEOUT;
        while !self.text().contains(text) {
            if let Some(end) = self.next(deadline) {
                panic!(
                    "it ended ({end:?}) before showing {text:?}: {:?}",
                    self.text()
                );
            }
        }
    }

    /// Waits until the session ends.
    fn wait_for_any_end(&mut self) -> End {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(end) = self.next(deadline) {
                return end;
            }
        }
    }

    /// Waits until the session ends, and returns the exit code of the
    /// program.
    fn wait_for_end(&mut self) -> Option<u32> {
        match self.wait_for_any_end() {
            End::Ended(exit_code) => exit_code,
            End::Failed(error) => panic!("the program could not start: {error}"),
        }
    }

    /// Waits until the session tells that its program could not start, and
    /// returns why.
    fn wait_for_failure(&mut self) -> Error {
        match self.wait_for_any_end() {
            End::Failed(error) => error,
            End::Ended(exit_code) => panic!(
                "the program started and ended ({exit_code:?}): {:?}",
                self.text()
            ),
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.output).into_owned()
    }
}

/// Waits until the writer of the session of `pty` has started its program,
/// without sleeping, so that the test can close the session right after.
fn wait_for_program(pty: &Pty) {
    let deadline = Instant::now() + TIMEOUT;
    while pty.process_id().is_none() {
        assert!(Instant::now() < deadline, "the program did not start");
        thread::yield_now();
    }
}

fn spawn(conpty: &Conpty, command_line: &str) -> (Pty, Transcript) {
    spawn_command(conpty, &Command::new(command_line))
}

fn spawn_command(conpty: &Conpty, command: &Command<'_>) -> (Pty, Transcript) {
    spawn_sized(conpty, command, GridSize::new(80, 25))
}

fn spawn_sized(conpty: &Conpty, command: &Command<'_>, size: GridSize) -> (Pty, Transcript) {
    let (sender, events) = mpsc::channel();
    let pty = conpty.spawn(command, size, Channel(sender)).unwrap();
    let transcript = Transcript {
        events,
        output: Vec::new(),
        fell_back: false,
    };
    (pty, transcript)
}

#[test]
fn the_bundled_conpty_runs_a_program_and_reads_what_it_shows() {
    let conpty = bundled();
    assert!(matches!(conpty.source(), Source::Bundled(_)));
    let (_pty, mut transcript) = spawn(&conpty, "cmd /c echo ola");
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("ola\r\n"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_conpty_of_windows_runs_a_program_and_reads_what_it_shows() {
    let conpty = Conpty::system();
    assert_eq!(conpty.source(), &Source::System);
    let (_pty, mut transcript) = spawn(&conpty, "cmd /c echo ola");
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("ola\r\n"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn a_program_starts_in_its_folder_with_its_environment() {
    // A short folder, which a line of the terminal holds.
    let folder = profiles::system_folder().unwrap();
    let mut environment = profiles::environment();
    environment.set("MEIGA_CHECK", "ola meiga");
    environment.remove("COMPUTERNAME");
    let block = environment.block();
    let command = Command {
        line: "cmd /d /c \"cd & echo [%MEIGA_CHECK%] [%COMPUTERNAME%]\"",
        folder: Some(&folder),
        preferred: None,
        environment: Some(&block),
        owner: None,
    };
    let (_pty, mut transcript) = spawn_command(&bundled(), &command);
    assert_eq!(transcript.wait_for_end(), Some(0));
    let text = transcript.text();
    // cmd writes the folder as the disk has it: C:\Windows\System32 for
    // C:\WINDOWS\system32.
    let line = format!("{folder}\r\n").to_lowercase();
    assert!(text.to_lowercase().contains(&line), "{text:?}");
    // cmd leaves a variable that is not there as it is.
    assert!(text.contains("[ola meiga] [%COMPUTERNAME%]"), "{text:?}");
}

#[test]
fn a_program_does_not_start_in_a_folder_that_is_not_there() {
    let command = Command {
        folder: Some(r"C:\meiga\no such folder"),
        ..Command::new("cmd /c exit")
    };
    // The session starts at once, and its writer tells, through the reader,
    // why the program did not start.
    let (pty, mut transcript) = spawn_command(&bundled(), &command);
    let error = transcript.wait_for_failure();
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(NOT_A_FOLDER),
        "{error}"
    );
    assert!(
        error.to_string().starts_with("CreateProcessW failed: "),
        "{error}"
    );
    assert_eq!(pty.process_id(), None);
    // What is written to it, and its size, do nothing.
    pty.write(b"ola\r");
    pty.resize(GridSize::new(100, 30)).unwrap();
}

#[test]
fn a_program_starts_in_its_preferred_folder_if_it_is_there_and_otherwise_in_its_own() {
    // Short folders, which a line of the terminal holds: cmd writes them as
    // the disk has them, so they are compared in lower case.
    let system = profiles::system_folder().unwrap();
    let windows = Path::new(&system)
        .parent()
        .and_then(Path::to_str)
        .unwrap()
        .to_owned();
    let started_in = |preferred: &str, folder: Option<&str>| {
        let command = Command {
            folder,
            preferred: Some(preferred),
            ..Command::new("cmd /d /c cd")
        };
        let (_pty, mut transcript) = spawn_command(&bundled(), &command);
        let end = transcript.wait_for_any_end();
        (end, transcript.text().to_lowercase(), transcript.fell_back)
    };
    let (end, text, fell_back) = started_in(&windows, Some(&system));
    assert!(matches!(end, End::Ended(Some(0))), "{end:?}");
    assert!(
        text.contains(&format!("{windows}\r\n").to_lowercase()),
        "{text:?}"
    );
    assert!(!fell_back);
    // Not there: in its own, without telling it.
    let (end, text, fell_back) = started_in(r"C:\meiga\no such folder", Some(&system));
    assert!(matches!(end, End::Ended(Some(0))), "{end:?}");
    assert!(
        text.contains(&format!("{system}\r\n").to_lowercase()),
        "{text:?}"
    );
    assert!(!fell_back);
    // There, but longer than MAX_PATH, which CreateProcessW does not take for
    // the folder of a program: in its own too, without telling it.
    let top = std::env::temp_dir().join(format!("meiga-long-{}", std::process::id()));
    let long = top
        .join("a".repeat(100))
        .join("b".repeat(100))
        .join("c".repeat(100));
    std::fs::create_dir_all(&long).unwrap();
    let (end, text, fell_back) = started_in(long.to_str().unwrap(), Some(&system));
    let _ = std::fs::remove_dir_all(&top);
    assert!(matches!(end, End::Ended(Some(0))), "{end:?}");
    assert!(
        text.contains(&format!("{system}\r\n").to_lowercase()),
        "{text:?}"
    );
    assert!(!fell_back);
    // Nor its own: the output learns it first, and then why.
    let (end, _, fell_back) = started_in(r"C:\meiga\no such folder", Some(r"C:\meiga\nor this"));
    let End::Failed(error) = end else {
        panic!("the program started: {end:?}");
    };
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(NOT_A_FOLDER),
        "{error}"
    );
    assert!(fell_back);
}

#[test]
fn a_program_that_is_not_there_does_not_start() {
    let (pty, mut transcript) = spawn(&bundled(), "meiga-there-is-no-such-program-ola");
    let error = transcript.wait_for_failure();
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(FILE_NOT_FOUND),
        "{error}"
    );
    assert_eq!(pty.process_id(), None);
}

#[test]
fn what_is_written_before_the_program_starts_reaches_it() {
    // The writer creates the program after spawn returns: the line waits for
    // it, as what the user types in a tab that opens. cmd reads it and shows
    // it twice: "olaola" only comes from cmd.
    let (pty, mut transcript) = spawn(&bundled(), "cmd /d /v:on /c \"set /p M=& echo !M!!M!\"");
    pty.write(b"ola\r");
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("olaola"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_size_given_before_the_program_starts_is_the_one_that_it_gets() {
    // As when the window changes size while a tab opens.
    let (pty, mut transcript) = spawn(
        &bundled(),
        "powershell -NoProfile -Command \"'size=' + [Console]::WindowWidth + 'x' + [Console]::WindowHeight\"",
    );
    pty.resize(GridSize::new(123, 37)).unwrap();
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("size=123x37"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_process_of_the_program_is_known_once_it_starts() {
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    transcript.wait_for(">");
    // The program may write before the writer notes it, right after Windows
    // creates it.
    wait_for_program(&pty);
    let id = pty.process_id().expect("the program has started");
    assert_eq!(image_name(id).as_deref(), Some("cmd.exe"));
    drop(pty);
    assert_eq!(transcript.wait_for_end(), Some(CONSOLE_CLOSED));
}

#[test]
fn the_conpty_next_to_the_executable_runs_programs() {
    // This test program has no conpty.dll next to it: the writer of the first
    // session loads the ConPTY of Windows.
    let (sender, events) = mpsc::channel();
    let _pty = conpty::spawn(
        &Command::new("cmd /c echo ola"),
        GridSize::new(80, 25),
        Channel(sender),
    )
    .unwrap();
    let mut transcript = Transcript {
        events,
        output: Vec::new(),
        fell_back: false,
    };
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("ola\r\n"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn a_bundled_conpty_needs_its_two_files_and_its_functions() {
    // In the temporary folder of the target, which cargo gives integration
    // tests: a library that this process loads stays there until it exits,
    // so each run leaves its folder, and removes the ones of earlier runs.
    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for entry in fs::read_dir(temporary).into_iter().flatten().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("conpty-files-")
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
    let folder = temporary.join(format!("conpty-files-{}", process::id()));
    fs::create_dir_all(&folder).unwrap();
    let error_of = |folder: &Path| match Conpty::bundled(folder) {
        Ok(_) => panic!("{} has a ConPTY", folder.display()),
        Err(error) => error,
    };
    // Without conpty.dll, and then without OpenConsole.exe.
    for missing in ["conpty.dll", "OpenConsole.exe"] {
        let error = error_of(&folder);
        assert_eq!(
            error.os_error().map(io::Error::kind),
            Some(io::ErrorKind::NotFound),
            "{error}"
        );
        assert!(
            error
                .to_string()
                .contains(&format!("{missing} does not exist")),
            "{error}"
        );
        fs::write(folder.join(missing), b"not a program").unwrap();
    }
    // Both are there, but conpty.dll is not a library: ERROR_BAD_EXE_FORMAT.
    let error = error_of(&folder);
    assert!(
        error.to_string().starts_with("LoadLibraryExW failed: "),
        "{error}"
    );
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(193),
        "{error}"
    );
    // A library of Windows, without the functions of ConPTY:
    // ERROR_PROC_NOT_FOUND.
    let library = PathBuf::from(profiles::system_folder().unwrap()).join("version.dll");
    fs::copy(library, folder.join("conpty.dll")).unwrap();
    let error = error_of(&folder);
    assert!(
        error.to_string().starts_with("GetProcAddress failed: "),
        "{error}"
    );
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(127),
        "{error}"
    );
}

/// The file name of the program of the process `id`, if it is still there.
fn image_name(id: u32) -> Option<String> {
    // SAFETY: it asks only for the right to read the name, and does not let
    // new processes inherit the handle. It returns null if it fails.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id) };
    if handle.is_null() {
        return None;
    }
    // SAFETY: OpenProcess has just opened it, and nothing else owns it.
    let process = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut name = vec![0_u16; 32_768];
    let mut length = name.len() as u32;
    // SAFETY: the buffer has `length` characters, and the handle has the
    // right to read the name.
    let read = unsafe {
        QueryFullProcessImageNameW(
            process.as_raw_handle(),
            PROCESS_NAME_WIN32,
            name.as_mut_ptr(),
            &mut length,
        )
    };
    if read == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(name.get(..length as usize)?);
    path.rsplit('\\').next().map(str::to_lowercase)
}

#[test]
fn the_session_tells_the_exit_code_of_the_program() {
    let (_pty, mut transcript) = spawn(&bundled(), "cmd /c exit 7");
    assert_eq!(transcript.wait_for_end(), Some(7));
}

#[test]
fn what_is_written_reaches_the_program() {
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    transcript.wait_for(">");
    // "olaola" is not in what is written: only cmd can show it.
    pty.write(b"set M=ola\r");
    pty.write(b"echo %M%%M%\r");
    pty.write(b"exit 5\r");
    assert_eq!(transcript.wait_for_end(), Some(5));
    assert!(
        transcript.text().contains("olaola"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_reader_thread_can_answer_the_program() {
    let (sender, events) = mpsc::channel();
    let output = Answering {
        channel: Channel(sender),
        line: Some(b"ola\r"),
    };
    // cmd reads a line and shows it twice: "olaola" only comes from cmd.
    let _pty = bundled()
        .spawn(
            &Command::new("cmd /d /v:on /c \"set /p M=& echo !M!!M!\""),
            GridSize::new(80, 25),
            output,
        )
        .unwrap();
    let mut transcript = Transcript {
        events,
        output: Vec::new(),
        fell_back: false,
    };
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("olaola"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_program_gets_the_new_size() {
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    transcript.wait_for(">");
    pty.resize(GridSize::new(123, 37)).unwrap();
    // Windows PowerShell shows the size of the console after a mark that the
    // line that runs it does not have. The output of mode, in the language
    // of Windows, has other numbers, such as the code page 437.
    pty.write(
        b"powershell -NoProfile -Command \"'size=' + [Console]::WindowWidth + 'x' + [Console]::WindowHeight\"\r",
    );
    transcript.wait_for("size=123x37");
    pty.write(b"exit 3\r");
    assert_eq!(transcript.wait_for_end(), Some(3));
    // Once the session ends, it does nothing.
    pty.resize(GridSize::new(80, 25)).unwrap();
}

/// What [`titler`] writes: the sequences of the title that the terminal of
/// meiga follows, or ignores, and a reset (ADR 0029).
const TITLES: &str =
    "\x1b]0;un\x07\x1b]2;dous\x1b\\\x1b[22t\x1b]1;icona\x07\x1b]21;dec\x1b\\\x1b[23t\x1bc";

#[test]
fn the_conpty_passes_the_titles_of_the_program_unchanged() {
    let (_pty, mut transcript) = spawn_helper(&bundled(), "titler");
    transcript.wait_for("titler-done");
    let text = transcript.text();
    // Whole, in order, and with nothing in between: a title that ConPTY gave
    // by itself would change the one of the tab. After the reset, ConPTY
    // turns on again the modes that it needs, without a title.
    let expected = format!("{TITLES}\x1b[?1004h\x1b[?9001htitler-done");
    assert!(text.contains(&expected), "{expected:?} is not in {text:?}");
}

/// What [`marker`] writes: what a shell says about itself, its folder and
/// the marks around its prompt and its commands, which the scanner of meiga
/// reads (ADR 0032).
const SHELL: &str = concat!(
    "\x1b]133;D;0\x07\x1b]133;A\x07\x1b]9;9;\"C:\\x y\"\x1b\\PS C:\\x y> \x1b]133;B\x07",
    "\x1b]133;C\x07\x1b]7;file://ana-pc/C:/x%20y\x1b\\\x1b]133;D;3221225477\x07",
);

#[test]
fn the_conpty_passes_what_the_shell_says_unchanged() {
    let (_pty, mut transcript) = spawn_helper(&bundled(), "marker");
    transcript.wait_for("marker-done");
    let text = transcript.text();
    // Whole, in order, and with nothing in between.
    let expected = format!("{SHELL}marker-done");
    assert!(text.contains(&expected), "{expected:?} is not in {text:?}");
}

/// What [`measurer`] writes, each one in a row of its own, after its number,
/// or at the start of the next row, if it starts with a line break: grapheme
/// clusters of every kind, which the ConPTY of meiga measures by graphemes
/// (ADR 0052).
fn clusters() -> Vec<String> {
    let accents: String = std::iter::repeat_n('\u{301}', 40).collect();
    let mut clusters: Vec<String> = [
        "abc",
        // CJK, fullwidth and ambiguous.
        "\u{4E2D}\u{6587}",
        "\u{FF21}",
        "\u{B1}\u{B0}",
        // Emoji, with skin tones, joined, flags, and alone.
        "\u{1F600}",
        "\u{1F44D}\u{1F3FD}",
        "\u{261D}\u{1F3FD}",
        "\u{1F3FD}",
        "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
        "\u{1F3F3}\u{FE0F}\u{200D}\u{1F308}",
        "\u{1F469}\u{1F3FF}\u{200D}\u{1F4BB}",
        "\u{1F1EC}\u{1F1F1}",
        "\u{1F1EC}\u{1F1F1}\u{1F1EA}\u{1F1F8}",
        "\u{1F1EC}\u{1F1F1}\u{1F1EA}",
        "x\u{1F44D}\u{1F3FD}y",
        // As text and as emoji.
        "\u{2764}",
        "\u{2764}\u{FE0F}",
        "\u{26A0}\u{FE0F}",
        "\u{1F600}\u{FE0E}",
        "\u{A9}\u{FE0F}",
        "#\u{FE0F}",
        "1\u{FE0F}\u{20E3}",
        // Combining marks, also after a wide character and at the start.
        "e\u{301}",
        "a\u{301}\u{323}\u{30A}",
        "e\u{323}\u{302}",
        "\u{4E2D}\u{301}",
        "\u{301}",
        // Characters without width.
        "\u{200B}x",
        "\u{FEFF}a",
        "\u{200D}",
        "a\u{200D}\u{1F6D1}",
        // Hangul in jamo, a Devanagari conjunct, and Thai.
        "\u{1100}\u{1161}\u{11A8}",
        "\u{915}\u{94D}\u{937}\u{93F}",
        "\u{E01}\u{E33}",
        // Prepended characters, which any character joins, also a wide
        // one; and an Indic linker, which only a consonant joins.
        "\u{600}a",
        "\u{D4E}\u{D4E}a",
        "\u{600}\u{4E2D}",
        "\u{4E2D}\u{94D}a",
        // ASCII that starts a run, after a sequence, does not look at the
        // cell before; another character does. And DEL takes no cell, and
        // SUB is ␦, in a run of its own, which joins a prepended character.
        "ab\u{600}\x1b[31mc\x1b[0m",
        "\u{2764}\x1b[32m\u{FE0F}\x1b[0m",
        "ab\x7Fc",
        "ab\x1Ac",
        "\u{600}\x1Ab",
    ]
    .map(str::to_owned)
    .to_vec();
    // Longer than what a cell keeps: after the limit, the characters that
    // make it wider still count, also as the next one joins it, and the
    // ones that join the next one, a ZWJ and a virama, still join it, as a
    // pair of regional indicators ends a flag; and one that starts a row,
    // without a cell before it.
    clusters.push(format!("e{accents}"));
    clusters.push(format!("\u{2764}{accents}\u{FE0F}"));
    clusters.push(format!("\u{2764}{accents}\u{FE0F}\u{301}"));
    clusters.push(format!("e{accents}\u{903}\u{301}"));
    clusters.push(format!("\r\n\u{301}{accents}\u{903}\u{903}"));
    clusters.push(format!("e{accents}\u{200D}\u{1F6D1}"));
    clusters.push(format!("\u{2764}{accents}\u{FE0F}\u{200D}\u{1F6D1}"));
    clusters.push(format!("e{accents}\u{94D}\u{915}\u{94D}\u{915}"));
    clusters.push(format!("e{accents}{}", "\u{200D}\u{1F6D1}".repeat(20)));
    let flags = "\u{1F1E6}\u{1F1E7}\u{1F1E8}";
    clusters.push(format!("\u{D4E}\u{D4E}{}{flags}", "\u{600}".repeat(30)));
    clusters.push(format!("{}\u{D4E}\u{D4E}{flags}", "\u{600}".repeat(32)));
    clusters
}

#[test]
fn each_cluster_takes_in_meiga_the_cells_that_the_conpty_gives_it() {
    let clusters = clusters();
    let breaks = clusters
        .iter()
        .filter(|cluster| cluster.starts_with("\r\n"))
        .count();
    let rows = u16::try_from(clusters.len() + breaks).unwrap() + 12;
    let size = GridSize::new(100, rows);
    let (_pty, mut transcript) = spawn_helper_sized(&bundled(), "measurer", size);
    transcript.wait_for("measurer-done");
    let text = transcript.text();
    let measured: Vec<usize> = text
        .split("measured:")
        .nth(1)
        .and_then(|rest| rest.split(['\r', '\n']).next())
        .unwrap_or_else(|| panic!("no columns in {text:?}"))
        .split(',')
        .map(|column| column.parse().unwrap())
        .collect();
    assert_eq!(measured.len(), clusters.len());
    // The terminal of meiga, with what ConPTY wrote.
    let mut terminal = Terminal::new(size);
    terminal.feed(&transcript.output);
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    let shown: Vec<String> = (0..rows).map(|row| screen.row_text(row)).collect();
    for (index, (cluster, &column)) in clusters.iter().zip(&measured).enumerate() {
        // The first one is in the row where the test runner says that it
        // runs the helper, after what it says: in ASCII, one cell for each
        // byte.
        let number = format!("{index:02}:");
        let (mut row, mut start) = shown
            .iter()
            .enumerate()
            .find_map(|(row, text)| Some((row, text.find(&number)? + number.len())))
            .unwrap_or_else(|| panic!("{number} is not on the screen: {shown:?}"));
        if cluster.starts_with("\r\n") {
            (row, start) = (row + 1, 0);
        }
        let cells = screen.row(u16::try_from(row).unwrap());
        // The X after the cluster, where ConPTY had the cursor, and no blank
        // cell between them: ConPTY and meiga gave it the same cells.
        assert_eq!(
            cells.get(column).map(|cell| cell.char),
            Some(CellChar::Narrow('X'.into())),
            "{cluster:?} ends in column {column} for ConPTY, and meiga shows {:?}",
            shown[row]
        );
        assert!(
            cells[start..column]
                .iter()
                .all(|cell| cell.char != CellChar::Blank),
            "{cluster:?} ends in column {column} for ConPTY, and meiga shows {:?}",
            shown[row]
        );
    }
}

/// A key event in win32-input-mode, as meiga writes it to ConPTY:
/// `ESC [ Vk ; Sc ; Uc ; Kd ; Cs ; Rc _` (ADR 0014).
fn key(key: u16, scan: u16, character: char, down: bool, controls: u32) -> String {
    let (character, down) = (u32::from(character), u8::from(down));
    format!("\x1b[{key};{scan};{character};{down};{controls};1_")
}

/// The modifier keys of AltGr, which Windows gives as the left Ctrl and the
/// right Alt.
const ALT_GR: u32 = LEFT_CTRL_PRESSED | RIGHT_ALT_PRESSED;

#[test]
fn a_ctrl_held_before_altgr_gives_its_control_character_to_a_program_that_reads_vt() {
    let (pty, mut transcript) = spawn_helper(&bundled(), "listener");
    transcript.wait_for("listener-ready");
    // AltGr goes down as the left Ctrl and the right Alt, at once. On the
    // Spanish keyboard, the key º writes \ with AltGr.
    let alt_gr_down = key(VK_CONTROL, 0x1d, '\0', true, LEFT_CTRL_PRESSED)
        + &key(VK_MENU, 0x38, '\0', true, ALT_GR | ENHANCED_KEY);
    let backslash =
        key(VK_OEM_5, 0x29, '\\', true, ALT_GR) + &key(VK_OEM_5, 0x29, '\\', false, ALT_GR);
    let alt_gr_up = key(VK_MENU, 0x38, '\0', false, LEFT_CTRL_PRESSED | ENHANCED_KEY)
        + &key(VK_CONTROL, 0x1d, '\0', false, 0);
    // The left Ctrl, held before AltGr: ConPTY takes it as a Ctrl of its own,
    // and sends Ctrl+\. It takes it as the one of AltGr if it went down less
    // than 50 ms before the right Alt, so the pause is long, for a slow
    // machine.
    pty.write(key(VK_CONTROL, 0x1d, '\0', true, LEFT_CTRL_PRESSED).as_bytes());
    thread::sleep(Duration::from_secs(1));
    pty.write(format!("{alt_gr_down}{backslash}{alt_gr_up}").as_bytes());
    // AltGr alone writes \.
    pty.write(format!("{alt_gr_down}{backslash}{alt_gr_up}").as_bytes());
    let q = u16::from(b'Q');
    pty.write((key(q, 0x10, 'q', true, 0) + &key(q, 0x10, 'q', false, 0)).as_bytes());
    transcript.wait_for("listener-done");
    let text = transcript.text();
    assert!(text.contains("read:1c 5c 71"), "{text:?}");
}

#[test]
fn a_program_that_asks_for_the_kitty_keyboard_protocol_tells_shift_enter_from_enter() {
    let size = GridSize::new(200, 25);
    let terminal = Arc::new(Mutex::new(Terminal::new(size)));
    let (sender, events) = mpsc::channel();
    let output = Tab {
        channel: Channel(sender),
        terminal: Arc::clone(&terminal),
    };
    let pty = with_helper("asker", None, |command| {
        bundled().spawn(command, size, output).unwrap()
    });
    let mut transcript = Transcript {
        events,
        output: Vec::new(),
        fell_back: false,
    };
    transcript.wait_for("asker-ready");
    // The program has it on, and ConPTY its own win32-input-mode, in which a
    // program that reads VT gets the same for both keys.
    let modes = terminal.lock().unwrap().modes();
    assert!(modes.kitty_keyboard && modes.win32_input, "{modes:?}");
    let mut encoder = KeyEncoder::new();
    let mut keys = Vec::new();
    for (key, character, unshifted, controls) in [
        (VK_RETURN, '\r', '\0', ControlKeys::empty()),
        (VK_RETURN, '\r', '\0', ControlKeys::SHIFT),
        (VK_RETURN, '\r', '\0', ControlKeys::LEFT_ALT),
        (VK_RETURN, '\n', '\0', ControlKeys::LEFT_CTRL),
        (VK_ESCAPE, '\x1b', '\0', ControlKeys::empty()),
        (u16::from(b'C'), '\x03', 'c', ControlKeys::LEFT_CTRL),
        (u16::from(b'Q'), 'q', 'q', ControlKeys::empty()),
    ] {
        for down in [true, false] {
            let event = KeyEvent {
                key,
                scan: 0,
                character: u32::from(character) as u16,
                unshifted: u32::from(unshifted) as u16,
                down,
                controls,
                repeat: 1,
            };
            encoder.encode(&event, &modes, &mut keys);
        }
    }
    pty.write(&keys);
    transcript.wait_for("asker-done");
    let text = transcript.text();
    // ConPTY passes the questions and the answers, and the keys, unchanged.
    assert!(
        text.contains(r#"answers:"\u{1b}[?0u\u{1b}[?1u""#),
        "{text:?}"
    );
    assert!(
        text.contains(r#"read:"\r\u{1b}[13;2u\u{1b}[13;3u\u{1b}[13;5u\u{1b}[27u\u{1b}[99;5uq""#),
        "{text:?}"
    );
    let modes = terminal.lock().unwrap().modes();
    assert!(!modes.kitty_keyboard && modes.win32_input, "{modes:?}");
}

#[test]
fn a_line_whose_reading_started_in_the_alternate_screen_is_read_in_the_main_one() {
    let (pty, mut transcript) = spawn_helper(&bundled(), "liner");
    transcript.wait_for("liner-ready");
    pty.write(b"meiga\r");
    transcript.wait_for("liner-done");
    let text = transcript.text();
    assert!(text.contains(r#"read:"meiga\r\n""#), "{text:?}");
}

/// A window of this test, which is never shown: a window of meiga.
struct HiddenWindow(HWND);

impl HiddenWindow {
    fn new() -> Self {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: the class is a null-terminated name of a class of Windows,
        // and the rest of the arguments may be null or zero.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                ptr::null(),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            )
        };
        assert!(!window.is_null(), "{}", io::Error::last_os_error());
        Self(window)
    }
}

impl Drop for HiddenWindow {
    fn drop(&mut self) {
        // SAFETY: this thread created the window, and destroys it once.
        unsafe { DestroyWindow(self.0) };
    }
}

#[test]
fn the_window_of_the_console_has_the_owner_of_the_command() {
    let window = HiddenWindow::new();
    let (_pty, mut transcript) =
        spawn_helper_owned(&bundled(), "owner", GridSize::new(80, 25), Some(window.0));
    transcript.wait_for("owner-done");
    let text = transcript.text();
    assert!(
        text.contains(&format!("owner:{:x}", window.0 as usize)),
        "{text:?}"
    );
}

/// Sends with each block of output the priority of the reader thread, which
/// it reads on that thread, as it gives the block.
struct Priorities(Sender<(i32, Vec<u8>)>);

impl Output for Priorities {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        // SAFETY: GetCurrentThread returns a pseudo handle of this thread,
        // which GetThreadPriority can read.
        let priority = unsafe { GetThreadPriority(GetCurrentThread()) };
        let _ = self.0.send((priority, bytes.to_vec()));
    }

    fn ended(&mut self, _exit_code: Option<u32>) {}

    fn failed(&mut self, error: Error) {
        panic!("the program could not start: {error}");
    }
}

#[test]
fn the_priority_given_before_the_program_starts_is_the_one_of_its_output() {
    // The reader starts with the session, before the writer starts the
    // program: a tab that is hidden at once, as one that restarts while it
    // is hidden, gets the lower priority from its first output.
    let (sender, blocks) = mpsc::channel();
    let pty = bundled()
        .spawn(
            &Command::new("cmd /d /c echo priority-0"),
            GridSize::new(80, 25),
            Priorities(sender),
        )
        .unwrap();
    pty.set_reader_priority(Priority::BelowNormal).unwrap();
    let mut output = Vec::new();
    let mut priorities = Vec::new();
    while !String::from_utf8_lossy(&output).contains("priority-0") {
        let (priority, block) = blocks.recv_timeout(TIMEOUT).unwrap();
        priorities.push(priority);
        output.extend(block);
    }
    assert!(
        priorities
            .iter()
            .all(|&priority| priority == THREAD_PRIORITY_BELOW_NORMAL),
        "{priorities:?}"
    );
}

#[test]
fn the_priority_of_the_reader_changes_while_the_session_runs() {
    let (sender, blocks) = mpsc::channel();
    let pty = bundled()
        .spawn(
            &Command::new("cmd /k"),
            GridSize::new(80, 25),
            Priorities(sender),
        )
        .unwrap();
    // The priority of the block that brings `text`, which the program writes
    // after the line that is typed now. The words are not in the folder
    // that the prompt shows, which comes before.
    let typed = |line: &[u8], text: &str| {
        pty.write(line);
        let mut output = Vec::new();
        loop {
            let (priority, block) = blocks.recv_timeout(TIMEOUT).unwrap();
            output.extend(block);
            if String::from_utf8_lossy(&output).contains(text) {
                return priority;
            }
        }
    };
    assert_eq!(
        typed(b"echo priority-1\r", "priority-1"),
        THREAD_PRIORITY_NORMAL
    );
    pty.set_reader_priority(Priority::BelowNormal).unwrap();
    assert_eq!(
        typed(b"echo priority-2\r", "priority-2"),
        THREAD_PRIORITY_BELOW_NORMAL
    );
    pty.set_reader_priority(Priority::Normal).unwrap();
    assert_eq!(
        typed(b"echo priority-3\r", "priority-3"),
        THREAD_PRIORITY_NORMAL
    );
    drop(pty);
    // Once the session has ended, it does nothing: the reader thread, whose
    // last step tells that the session ended, is ending or has ended, and
    // SetThreadPriority does nothing on a thread that has ended.
    let (pty, mut transcript) = spawn(&bundled(), "cmd /c exit 4");
    assert_eq!(transcript.wait_for_end(), Some(4));
    pty.set_reader_priority(Priority::BelowNormal).unwrap();
}

#[test]
fn dropping_a_session_closes_it_without_waiting() {
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    transcript.wait_for(">");
    let dropping = Instant::now();
    drop(pty);
    let dropped = dropping.elapsed();
    assert!(dropped < Duration::from_millis(100), "{dropped:?}");
    // cmd ends because its console closes, not because it is killed.
    assert_eq!(transcript.wait_for_end(), Some(CONSOLE_CLOSED));
}

#[test]
fn a_session_of_the_conpty_of_windows_ends_soon_after_it_is_closed() {
    // The ConPTY of Windows 10 and of Windows Server 2022 never writes
    // `ESC [ ? 9001 h`, by which the bundled one tells that the program
    // connects; but it writes nothing until it connects, and its first
    // output tells it. Without that, closing a session would wait for it a
    // second (subphase 8.6).
    let (pty, mut transcript) = spawn(&Conpty::system(), "cmd /k");
    transcript.wait_for(">");
    // That output may already have the prompt, but it only tells that the
    // program connects: with more, the program runs, and gets the close.
    pty.write(b"echo ola\r");
    transcript.wait_for("ola");
    let closing = Instant::now();
    drop(pty);
    assert_eq!(transcript.wait_for_end(), Some(CONSOLE_CLOSED));
    let ended = closing.elapsed();
    assert!(ended < Duration::from_millis(500), "{ended:?}");
}

#[test]
fn a_session_dropped_while_its_program_starts_ends_too() {
    // When the pseudoconsole closes while the program is still connecting
    // to it, the program can wait for ever, and the session ends it, or it
    // can fail by itself. The session closes as soon as the writer has
    // created the program.
    let started = Instant::now();
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    wait_for_program(&pty);
    drop(pty);
    let exit_code = transcript.wait_for_end();
    assert!(
        matches!(exit_code, Some(CONSOLE_CLOSED | KILLED | NOT_CONNECTED)),
        "{exit_code:?} after {:?}",
        started.elapsed()
    );
}

#[test]
fn sessions_dropped_as_their_program_connects_end_at_once() {
    // A program that is still starting does not react to a close, which
    // ConPTY sends only once: it would go on, and the session would get
    // stuck for 10 s. So the session ends a program that has just connected,
    // and has written nothing yet, instead of closing its console. findstr
    // waits for its input without writing anything, not even a title.
    let conpty = bundled();
    let sessions: Vec<_> = (0..20)
        .map(|index| {
            let conpty = conpty.clone();
            thread::spawn(move || {
                let started = Instant::now();
                let (pty, mut transcript) = spawn(&conpty, "findstr meiga");
                transcript.wait_for("\x1b[?9001h");
                thread::sleep(Duration::from_millis(2 * index));
                drop(pty);
                let dropped = Instant::now();
                let exit_code = transcript.wait_for_end();
                (exit_code, dropped - started, dropped.elapsed())
            })
        })
        .collect();
    for session in sessions {
        let (exit_code, open, elapsed) = session.join().unwrap();
        // On a very busy machine, the drop can come a second after the
        // program connected: then it gets the close, as any other, and it
        // could still be starting.
        let late = open > Duration::from_millis(900);
        assert!(
            late || exit_code == Some(KILLED) && elapsed < Duration::from_secs(5),
            "{exit_code:?} {elapsed:?} after the drop, {open:?} after it started"
        );
    }
}

#[test]
fn sessions_dropped_as_soon_as_they_start_end_too() {
    // Closed before the writer creates the pseudoconsole, while it creates it,
    // or while the program starts: the session ends in each case, without a
    // program, or with the program that started and ended. As many tabs that
    // open and close at once, the sessions start at the same time.
    let conpty = bundled();
    let sessions: Vec<_> = (0..20_u64)
        .map(|index| {
            let conpty = conpty.clone();
            thread::spawn(move || {
                let (pty, mut transcript) = spawn(&conpty, "cmd /k");
                thread::sleep(Duration::from_millis(index % 4));
                drop(pty);
                transcript.wait_for_any_end()
            })
        })
        .collect();
    for session in sessions {
        let end = session.join().unwrap();
        assert!(
            matches!(
                end,
                End::Ended(None | Some(CONSOLE_CLOSED | KILLED | NOT_CONNECTED))
            ),
            "{end:?}"
        );
    }
}

#[test]
fn sessions_dropped_while_the_shell_of_a_launcher_starts_end_too() {
    // The same can happen to a program that the program of the session has
    // just started, here the cmd /k of cmd /c: the session has to end it
    // too. The launcher writes something first: until then, the session ends
    // its programs at once. The moment is narrow, so many sessions close,
    // each at a different moment after that. One that gets stuck ends after
    // some seconds.
    let conpty = bundled();
    let sessions: Vec<_> = (0..20)
        .map(|index| {
            let conpty = conpty.clone();
            thread::spawn(move || {
                let started = Instant::now();
                let (pty, mut transcript) = spawn(&conpty, "cmd /c echo launcher& cmd /k");
                transcript.wait_for("launcher");
                thread::sleep(Duration::from_millis(2 * index));
                drop(pty);
                (transcript.wait_for_end(), started.elapsed())
            })
        })
        .collect();
    for session in sessions {
        let (exit_code, elapsed) = session.join().unwrap();
        assert!(
            matches!(exit_code, Some(CONSOLE_CLOSED | KILLED | NOT_CONNECTED)),
            "{exit_code:?} after {elapsed:?}"
        );
    }
}

#[test]
fn a_session_whose_programs_keep_ending_is_not_ended_by_the_writer() {
    // Windows asks the three programs to end one at a time, and each takes
    // 4 s: the session takes 12 s to end, longer than the 10 s that the
    // writer waits for a program to end, but one ends every 4 s.
    let (pty, mut transcript) = spawn_helper(&bundled(), "slow");
    for index in 0..3 {
        transcript.wait_for(&format!("slow-ready-{index}"));
    }
    let closing = Instant::now();
    drop(pty);
    let exit_code = transcript.wait_for_end();
    let elapsed = closing.elapsed();
    // The writer did not end it: its console did, as it asked.
    assert_eq!(exit_code, Some(CONSOLE_CLOSED), "after {elapsed:?}");
    assert!(elapsed >= Duration::from_secs(11), "{elapsed:?}");
}

#[test]
fn the_sessions_that_were_closed_end_before_the_process_exits() {
    // Another process closes two sessions that are starting, waits for them,
    // and checks that the program of the one that had started has ended;
    // then it closes a session that gets stuck and another one, waits for
    // them, and exits. The job of the test counts its programs, and those of
    // its sessions, which are in it too: it ends the ones left only when it
    // is dropped, after the test has counted them.
    let job = Job::new();
    let mut exiter = process::Command::new(env::current_exe().unwrap())
        .args(HELPER_ARGUMENTS)
        .env(HELPER, "exiter")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    job.add(&exiter);
    writeln!(exiter.stdin.take().unwrap(), "go").unwrap();
    let lines = lines_of(BufReader::new(exiter.stdout.take().unwrap()));
    let deadline = Instant::now() + TIMEOUT;
    let mut output = Vec::new();
    let waited = loop {
        let line = lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|error| panic!("{error}; the helper wrote {output:?}"));
        // The test runner writes the name of the test before it, on the same
        // line.
        if let Some(ms) = line
            .rsplit_once("waited ")
            .and_then(|(_, line)| line.strip_suffix(" ms"))
        {
            break Duration::from_millis(ms.parse().unwrap());
        }
        output.push(line);
    };
    let status = loop {
        if let Some(status) = exiter.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "the helper did not exit");
        thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success(), "{status}");
    // Its consoles end a moment after their programs.
    let deadline = Instant::now() + Duration::from_secs(5);
    while job.running() > 0 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(job.running(), 0, "programs left after it waited {waited:?}");
    // The stuck session ended 10 s after its last program, once it started
    // the one that got stuck. The writer used to see that only when it
    // looked again, after 20 s.
    assert!(
        (Duration::from_secs(10)..Duration::from_secs(17)).contains(&waited),
        "{waited:?}"
    );
}

/// The variable that makes this test program run one of the programs of
/// [`helper`], instead of the tests.
const HELPER: &str = "MEIGA_TEST_HELPER";

/// The arguments of the test runner that run only [`helper`], with what it
/// writes in sight.
const HELPER_ARGUMENTS: [&str; 5] = [
    "--exact",
    "helper",
    "--ignored",
    "--nocapture",
    "--test-threads=1",
];

/// The variable that tells a slow helper which one it is: the first one
/// starts the other two.
const SLOW: &str = "MEIGA_TEST_SLOW";

/// How long a slow helper takes to handle `CTRL_CLOSE_EVENT`: less than the
/// 5 s that Windows gives each program.
const SLOW_CLOSE: Duration = Duration::from_secs(4);

/// The programs that some tests run, from this same test program, with
/// [`HELPER`] set to their role. The test runner runs it only with
/// `--ignored`, and then, without [`HELPER`], it does nothing.
#[test]
#[ignore = "a program that other tests run"]
fn helper() {
    match env::var(HELPER).as_deref() {
        Ok("closer") => closer(),
        Ok("slow") => slow(),
        Ok("exiter") => exiter(),
        Ok("titler") => titler(),
        Ok("marker") => marker(),
        Ok("measurer") => measurer(),
        Ok("listener") => listener(),
        Ok("asker") => asker(),
        Ok("liner") => liner(),
        Ok("owner") => owner(),
        _ => {}
    }
}

/// Runs `role` of [`helper`] in a session.
fn spawn_helper(conpty: &Conpty, role: &str) -> (Pty, Transcript) {
    spawn_helper_sized(conpty, role, GridSize::new(80, 25))
}

/// Runs `role` of [`helper`] in a session of `size`.
fn spawn_helper_sized(conpty: &Conpty, role: &str, size: GridSize) -> (Pty, Transcript) {
    spawn_helper_owned(conpty, role, size, None)
}

/// Runs `role` of [`helper`] in a session of `size`, whose console has the
/// window `owner`, if there is one.
fn spawn_helper_owned(
    conpty: &Conpty,
    role: &str,
    size: GridSize,
    owner: Option<HWND>,
) -> (Pty, Transcript) {
    with_helper(role, owner, |command| spawn_sized(conpty, command, size))
}

/// Gives `run` the command that runs `role` of [`helper`], with the window
/// `owner` for its console, if there is one.
fn with_helper<T>(role: &str, owner: Option<HWND>, run: impl FnOnce(&Command<'_>) -> T) -> T {
    let mut environment = profiles::environment();
    environment.set(HELPER, role);
    let block = environment.block();
    let exe = env::current_exe().unwrap();
    let line = format!("\"{}\" {}", exe.display(), HELPER_ARGUMENTS.join(" "));
    run(&Command {
        line: &line,
        folder: None,
        preferred: None,
        environment: Some(&block),
        owner,
    })
}

/// A program that, when its console closes, starts another one in it, as
/// the shell of a tab can start one when the tab closes, such as the git of
/// its prompt. The session gets stuck: the new program connects to the
/// console while ConPTY closes it (ADR 0011 and ADR 0026).
fn closer() {
    // SAFETY: the handler is a function, which lives as long as the
    // process.
    unsafe { SetConsoleCtrlHandler(Some(start_on_close), TRUE) };
    println!("closer-ready");
    loop {
        thread::park();
    }
}

unsafe extern "system" fn start_on_close(event: u32) -> BOOL {
    if event == CTRL_CLOSE_EVENT {
        let _ = process::Command::new("cmd")
            .raw_arg("/d /c ping -n 30 127.0.0.1 >nul")
            .spawn();
        // So that it starts before this program ends.
        thread::sleep(Duration::from_millis(500));
    }
    TRUE
}

/// A program that takes [`SLOW_CLOSE`] to handle `CTRL_CLOSE_EVENT`. The
/// first one starts two more in its console, and waits for them: they end
/// first, as Windows asks the newest programs first.
fn slow() {
    // SAFETY: as in `closer`.
    unsafe { SetConsoleCtrlHandler(Some(wait_on_close), TRUE) };
    let index = env::var(SLOW).unwrap_or_else(|_| "0".to_owned());
    let mut others = Vec::new();
    if index == "0" {
        for index in 1..=2 {
            let other = process::Command::new(env::current_exe().unwrap())
                .args(HELPER_ARGUMENTS)
                .env(SLOW, index.to_string())
                .spawn()
                .unwrap();
            others.push(other);
        }
    }
    println!("slow-ready-{index}");
    for mut other in others {
        let _ = other.wait();
    }
    loop {
        thread::park();
    }
}

unsafe extern "system" fn wait_on_close(event: u32) -> BOOL {
    if event == CTRL_CLOSE_EVENT {
        thread::sleep(SLOW_CLOSE);
    }
    TRUE
}

/// A program that writes [`TITLES`] as the programs that write control
/// sequences do: with the processing of virtual terminal sequences turned
/// on, which ConPTY needs to pass them to the terminal.
fn titler() {
    write_sequences(TITLES);
    println!("titler-done");
}

/// A program that writes [`SHELL`], as [`titler`].
fn marker() {
    write_sequences(SHELL);
    println!("marker-done");
}

/// A program that writes [`clusters`], each one in a row of its own after
/// its number, and then the column where its console had the cursor after
/// each one: the cells that ConPTY gives them, from the start of the row.
fn measurer() {
    write_sequences("");
    let columns: Vec<String> = clusters()
        .iter()
        .enumerate()
        .map(|(index, cluster)| {
            // In one write: ConPTY measures each run of its text, between
            // the sequences, whole.
            print!("{index:02}:{cluster}");
            io::stdout().flush().unwrap();
            let column = cursor_column();
            print!("X\r\n");
            column.to_string()
        })
        .collect();
    println!("measured:{}", columns.join(","));
    println!("measurer-done");
}

/// The column of the cursor of the console of this program.
fn cursor_column() -> i16 {
    // SAFETY: the handle of the output of this process, which is the
    // console of its session, and the information that the call writes.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut information: CONSOLE_SCREEN_BUFFER_INFO = mem::zeroed();
        assert_ne!(GetConsoleScreenBufferInfo(output, &mut information), 0);
        information.dwCursorPosition.X
    }
}

/// A program that reads its input as virtual terminal sequences, as the
/// programs of WSL do, and then writes the code of each UTF-16 unit that it
/// read, until a q.
fn listener() {
    let input = raw_input();
    println!("listener-ready");
    let codes: Vec<String> = read_until(input, 'q')
        .iter()
        .map(|unit| format!("{unit:02x}"))
        .collect();
    println!("read:{}", codes.join(" "));
    println!("listener-done");
}

/// A program that reads its input as [`listener`], with the kitty keyboard
/// protocol: it asks the terminal for its flags, turns on the one of the
/// keys that need a code of their own, and asks again, as Copilot CLI does.
/// It writes the answers, and what it reads until a q, and turns it off.
fn asker() {
    let input = raw_input();
    let write = |sequences: &str| {
        write_sequences(sequences);
        io::stdout().flush().unwrap();
    };
    write("\x1b[?u");
    let mut answers = read_until(input, 'u');
    write("\x1b[=1;1u\x1b[?u");
    answers.extend(read_until(input, 'u'));
    println!("asker-ready");
    let read = read_until(input, 'q');
    write("\x1b[=0;1u");
    println!("answers:{:?}", String::from_utf16_lossy(&answers));
    println!("read:{:?}", String::from_utf16_lossy(&read));
    println!("asker-done");
}

/// The input of this program, in raw mode: only as virtual terminal
/// sequences, without line input, echo or processed input.
fn raw_input() -> HANDLE {
    // SAFETY: the handle of the input of this process, which is the console
    // of its session, and the mode that the call sets.
    unsafe {
        let input = GetStdHandle(STD_INPUT_HANDLE);
        assert_ne!(SetConsoleMode(input, ENABLE_VIRTUAL_TERMINAL_INPUT), 0);
        input
    }
}

/// The UTF-16 units that `input` gives, up to the ones of the read that
/// brings `last`.
fn read_until(input: HANDLE, last: char) -> Vec<u16> {
    let mut units = Vec::new();
    let mut buffer = [0_u16; 64];
    while !units.contains(&(u32::from(last) as u16)) {
        let mut read = 0;
        // SAFETY: the buffer has room for the units that the call says, and
        // the call writes how many it read.
        let ok = unsafe {
            ReadConsoleW(
                input,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
                ptr::null(),
            )
        };
        assert_ne!(ok, 0, "{}", io::Error::last_os_error());
        units.extend_from_slice(&buffer[..read as usize]);
    }
    units
}

/// A program that starts to read a line in the alternate screen, and leaves
/// it before the line comes, as when a program that waits for a line opens an
/// editor in the same console: the read has to go on in the main screen. It
/// writes what it read.
fn liner() {
    let screen = |sequence: &str| {
        write_sequences(sequence);
        io::stdout().flush().unwrap();
    };
    screen("\x1b[?1049h");
    let reader = thread::spawn(|| {
        let mut buffer = [0_u16; 64];
        let mut read = 0;
        // Not with the standard library, which reads again, without a word,
        // if the console cancels the read.
        // SAFETY: the handle of the input of this process, which is the
        // console of its session; the buffer has room for the units that the
        // call says, and the call writes how many it read.
        let ok = unsafe {
            ReadConsoleW(
                GetStdHandle(STD_INPUT_HANDLE),
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
                ptr::null(),
            )
        };
        assert_ne!(ok, 0, "{}", io::Error::last_os_error());
        String::from_utf16_lossy(&buffer[..read as usize])
    });
    // Until the read starts: nothing tells when.
    thread::sleep(Duration::from_secs(1));
    screen("\x1b[?1049l");
    println!("liner-ready");
    println!("read:{:?}", reader.join().unwrap());
    println!("liner-done");
}

/// A program that writes the owner of the window of its console, the one
/// that `GetConsoleWindow` gives it, once it has one, or 0 after 10 s:
/// ConPTY gives it on its own, after the program may have started.
fn owner() {
    // SAFETY: GetConsoleWindow takes nothing, and GetWindow only reads the
    // window that it gets.
    let owner = || unsafe { GetWindow(GetConsoleWindow(), GW_OWNER) } as usize;
    let start = Instant::now();
    let mut found = owner();
    while found == 0 && start.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(20));
        found = owner();
    }
    println!("owner:{found:x}");
    println!("owner-done");
}

/// Writes `text` with the processing of virtual terminal sequences turned
/// on.
fn write_sequences(text: &str) {
    // SAFETY: the handle of the output of this process, which is the
    // console of its session, and a mode that the call writes.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        assert_ne!(GetConsoleMode(output, &mut mode), 0);
        let mode = mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        assert_ne!(SetConsoleMode(output, mode), 0);
    }
    print!("{text}");
}

/// A process that closes two sessions that are starting, waits for them,
/// and checks that the program of the one that had started has ended:
/// without the wait for its writer, it would still be starting (ADR 0026 and
/// ADR 0028). Then it closes a session that gets stuck and one that ends at
/// once, waits for them, tells how long it waited, and exits.
fn exiter() {
    // The test says go once this process is in its job.
    let mut go = String::new();
    io::stdin().read_line(&mut go).unwrap();
    let conpty = bundled();
    // The program of one has just started, and connects to its console; the
    // writer of the other one may not even have created its pseudoconsole.
    let (starting, _) = spawn(&conpty, "cmd /k");
    wait_for_program(&starting);
    let program = open_to_wait(starting.process_id().unwrap());
    let (unborn, _) = spawn(&conpty, "cmd /k");
    let closing = Instant::now();
    drop(starting);
    drop(unborn);
    meiga_win::conpty::wait_for_closed_sessions();
    let waited = closing.elapsed();
    // The writer ends the programs of a session closed before its program
    // connected, or just as it did, once the reader sees it connect, and
    // then waits for them to end.
    // SAFETY: the handle is valid while `program` exists; the call only
    // looks at it.
    let ended = unsafe { WaitForSingleObject(program.as_raw_handle(), 0) } == WAIT_OBJECT_0;
    assert!(
        ended,
        "the program of a session closed as it started was still running once the wait ended, \
         {waited:?} after the close"
    );
    let (stuck, mut transcript) = spawn_helper(&conpty, "closer");
    transcript.wait_for("closer-ready");
    let (quick, mut transcript) = spawn(&conpty, "cmd /k");
    transcript.wait_for(">");
    let closing = Instant::now();
    // The writer of the quick one comes after the one of the stuck one,
    // which has to stay while it runs.
    drop(stuck);
    drop(quick);
    meiga_win::conpty::wait_for_closed_sessions();
    println!("waited {} ms", closing.elapsed().as_millis());
}

/// A handle to wait for the end of the process `id`.
fn open_to_wait(id: u32) -> OwnedHandle {
    // SAFETY: it asks only for the right to wait for it, and does not let
    // new processes inherit the handle. It returns null if it fails.
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, id) };
    assert!(!handle.is_null(), "{}", io::Error::last_os_error());
    // SAFETY: OpenProcess has just opened it, and nothing else owns it.
    unsafe { OwnedHandle::from_raw_handle(handle) }
}

/// The lines that `reader` reads, on another thread.
fn lines_of(reader: impl BufRead + Send + 'static) -> Receiver<String> {
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

/// A job for the programs of a test, which ends those still running when it
/// is dropped, also if the test fails.
struct Job(OwnedHandle);

impl Job {
    fn new() -> Self {
        // SAFETY: no security attributes and no name. It returns null if it
        // fails.
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        assert!(!handle.is_null(), "{}", io::Error::last_os_error());
        // SAFETY: CreateJobObjectW has just created it, and nothing else owns
        // it.
        let job = Self(unsafe { OwnedHandle::from_raw_handle(handle) });
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: the job is valid, and the information is the structure of
        // its class, with its size.
        let set = unsafe {
            SetInformationJobObject(
                job.0.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                ptr::from_ref(&limits).cast(),
                mem::size_of_val(&limits) as u32,
            )
        };
        assert_ne!(set, 0, "{}", io::Error::last_os_error());
        job
    }

    fn add(&self, child: &Child) {
        // SAFETY: both handles are valid while `self` and `child` exist.
        let added =
            unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle()) };
        assert_ne!(added, 0, "{}", io::Error::last_os_error());
    }

    /// How many programs of the job are running.
    fn running(&self) -> u32 {
        let mut information = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: the job is valid, and the information is the structure of
        // its class, with its size.
        let queried = unsafe {
            QueryInformationJobObject(
                self.0.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                ptr::from_mut(&mut information).cast(),
                mem::size_of_val(&information) as u32,
                ptr::null_mut(),
            )
        };
        assert_ne!(queried, 0, "{}", io::Error::last_os_error());
        information.ActiveProcesses
    }
}
