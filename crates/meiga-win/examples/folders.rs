//! Tries the explorer of meiga by hand, in the console: the model of
//! `meiga_core::explorer`, which the panel of the window draws too (subphase
//! 5.2), with the folders that `meiga_win::folders` reads, each one on a
//! thread of its own, in the order of the Explorer of Windows, the folders
//! first.
//!
//! ```text
//! cargo run -p meiga-win --release --example folders -- [folder]
//! ```
//!
//! It starts in `folder`, or in the current folder. The arrows, Page Up,
//! Page Down, Home and End move the selection; → and Enter open the folder
//! that is selected; ← and Backspace go up, to the folder that it is in, or
//! from a root to This PC, which lists the drives; Ctrl+H shows or hides
//! the hidden entries; F5 reads the folder again; and Esc, or Ctrl+C, ends.
//! The first line says the folder, and the second, how many entries it has,
//! and how long it took from the request to the sorted listing; or what it
//! reads, or why it could not. A folder ends with `\`, a link has `->` after
//! it, and a hidden entry is dim.
//!
//! It is not called `explorer`: an antivirus may watch a program called
//! `explorer.exe`, the name of the Explorer of Windows, more closely, and
//! where it did, in subphase 5.1, the first listing of the example took
//! hundreds of times longer with that name than with this one.

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::mem;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path;
use std::process::ExitCode;
use std::ptr;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::explorer::path::THIS_PC;
use meiga_core::explorer::{Explorer, Listing, Request, Ticket};
use meiga_core::text::{self, CellChar};
use meiga_win::folders::{self, Readings};
use windows_sys::Win32::Foundation::{FALSE, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{
    CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT,
    ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    ENABLE_WINDOW_INPUT, GetConsoleMode, GetConsoleScreenBufferInfo, GetStdHandle, INPUT_RECORD,
    KEY_EVENT, LEFT_CTRL_PRESSED, RIGHT_CTRL_PRESSED, ReadConsoleInputW, STD_INPUT_HANDLE,
    STD_OUTPUT_HANDLE, SetConsoleMode, WINDOW_BUFFER_SIZE_EVENT,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects,
};

const USAGE: &str = "Usage: cargo run -p meiga-win --release --example folders -- [folder]";

/// The exit code when the command line is wrong, as in meiga.
const USAGE_ERROR: u8 = 2;

/// The keys of the example.
const VK_BACK: u16 = 0x08;
const VK_RETURN: u16 = 0x0d;
const VK_ESCAPE: u16 = 0x1b;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_C: u16 = 0x43;
const VK_H: u16 = 0x48;
const VK_F5: u16 = 0x74;

/// How long the example waits, when it ends, for the threads that still
/// read: a folder of the network that does not answer may keep one longer.
const FINISH: Duration = Duration::from_secs(1);

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let folder = args.next();
    if args.next().is_some() {
        eprintln!("{USAGE}");
        return ExitCode::from(USAGE_ERROR);
    }
    match run(folder.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(folder: Option<&str>) -> Result<(), Box<dyn Error>> {
    let start = match folder {
        Some(folder) => path::absolute(folder)?,
        None => env::current_dir()?,
    };
    let start = start
        .to_str()
        .ok_or("The explorer only goes to folders whose path is valid Unicode.")?
        .to_owned();
    let console = Console::open()?;
    let mut answers = Answers::new()?;
    let mut explorer = Explorer::new(false);
    let mut took = None;
    let mut top = 0;
    let request = explorer.open(&start);
    answers.read(request)?;
    let mut out = io::stdout().lock();
    // The alternate screen, as a program of a whole screen, and no cursor.
    write!(out, "\x1b[?1049h\x1b[?25l")?;
    let result = (|| -> Result<(), Box<dyn Error>> {
        loop {
            let (width, height) = console.size();
            let rows = height.saturating_sub(3).max(1);
            let page = isize::try_from(rows.saturating_sub(1).max(1)).unwrap_or(1);
            top = scrolled(top, explorer.selected(), rows, explorer.len());
            draw(&mut out, &explorer, took, top, width, rows)?;
            match console.next(answers.event())? {
                Input::Answers => answers.take(&mut explorer, &mut took),
                Input::Resized => {}
                Input::Key { key, control } => {
                    let request = match key {
                        VK_UP => {
                            explorer.select_by(-1);
                            None
                        }
                        VK_DOWN => {
                            explorer.select_by(1);
                            None
                        }
                        VK_PRIOR => {
                            explorer.select_by(-page);
                            None
                        }
                        VK_NEXT => {
                            explorer.select_by(page);
                            None
                        }
                        VK_HOME => {
                            explorer.select_first();
                            None
                        }
                        VK_END => {
                            explorer.select_last();
                            None
                        }
                        VK_RIGHT | VK_RETURN => explorer.enter(),
                        VK_LEFT | VK_BACK => explorer.parent(),
                        VK_F5 => explorer.refresh(),
                        VK_H if control => {
                            explorer.set_show_hidden(!explorer.show_hidden());
                            None
                        }
                        VK_ESCAPE => return Ok(()),
                        VK_C if control => return Ok(()),
                        _ => None,
                    };
                    if let Some(request) = request {
                        answers.read(request)?;
                    }
                }
            }
        }
    })();
    write!(out, "\x1b[?25h\x1b[?1049l")?;
    out.flush()?;
    if !answers.finish() {
        eprintln!("A folder was still being read.");
    }
    result
}

/// An answer of a thread that reads a folder, with the time from the request
/// to the sorted listing.
type Answer = (Ticket, Result<Listing, meiga_win::Error>, Duration);

/// The answers of the threads that read the folders.
struct Answers {
    sender: Sender<Answer>,
    receiver: Receiver<Answer>,
    /// Set when an answer comes, to wake the example up.
    event: Arc<OwnedHandle>,
    /// The reading of the last request, and the ones before it, cancelled,
    /// until their threads end.
    readings: Readings,
}

impl Answers {
    fn new() -> io::Result<Self> {
        // SAFETY: an event that resets itself, not set, without a name.
        let event = unsafe { CreateEventW(ptr::null(), FALSE, FALSE, ptr::null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        let (sender, receiver) = mpsc::channel();
        Ok(Self {
            sender,
            receiver,
            // SAFETY: CreateEventW has just made it, and nothing else owns
            // it.
            event: Arc::new(unsafe { OwnedHandle::from_raw_handle(event) }),
            readings: Readings::default(),
        })
    }

    fn event(&self) -> HANDLE {
        self.event.as_raw_handle()
    }

    /// Reads the folder of `request` on a thread of its own, and cancels the
    /// reading before it.
    fn read(&mut self, request: Request) -> Result<(), meiga_win::Error> {
        let sender = self.sender.clone();
        let event = Arc::clone(&self.event);
        let asked = Instant::now();
        let reading = folders::spawn(request, move |ticket, answer| {
            let _ = sender.send((ticket, answer, asked.elapsed()));
            // SAFETY: the event stays open while the Arc holds it.
            unsafe { SetEvent(event.as_raw_handle()) };
        })?;
        self.readings.push(reading);
        Ok(())
    }

    /// Gives the explorer the answers that came: only the one that it
    /// waits for counts.
    fn take(&self, explorer: &mut Explorer, took: &mut Option<Duration>) {
        for (ticket, answer, time) in self.receiver.try_iter() {
            if explorer.listed(ticket, answer.map_err(|error| error.to_string())) {
                *took = Some(time);
            }
        }
    }

    /// Cancels the readings that are not over, and waits a while for all
    /// their threads. Returns whether they ended.
    fn finish(&mut self) -> bool {
        mem::take(&mut self.readings).finish(FINISH)
    }
}

/// The first row of the entries to show: the one that shows the selection,
/// without empty rows at the end while there are entries above.
fn scrolled(top: usize, selected: Option<usize>, rows: usize, entries: usize) -> usize {
    let Some(selected) = selected else {
        return 0;
    };
    let top = top.min(entries.saturating_sub(rows));
    if selected < top {
        selected
    } else if selected >= top + rows {
        selected + 1 - rows
    } else {
        top
    }
}

/// How the example names `folder`, a path of the explorer: This PC, which
/// lists the drives, by that name.
fn place(folder: &str) -> &str {
    if folder == THIS_PC { "This PC" } else { folder }
}

fn draw(
    out: &mut impl Write,
    explorer: &Explorer,
    took: Option<Duration>,
    top: usize,
    width: usize,
    rows: usize,
) -> io::Result<()> {
    let mut cells = Vec::new();
    write!(out, "\x1b[H\x1b[1m")?;
    line(out, explorer.target().map_or("", place), width, &mut cells)?;
    write!(out, "\x1b[0m")?;
    let second = if let Some(reading) = explorer.reading() {
        format!("Reading {}…", place(&reading.folder))
    } else if let Some(failure) = explorer.failure() {
        format!("It could not be read: {failure}")
    } else {
        let all = explorer.listing().map_or(0, Listing::len);
        let hidden = explorer.listing().map_or(0, |listing| {
            listing.iter().filter(|entry| entry.kind.hidden).count()
        });
        let entries = if all == 1 { "entry" } else { "entries" };
        let shown = if explorer.show_hidden() {
            "shown"
        } else {
            "not shown"
        };
        let took = took.map_or_else(String::new, |took| {
            format!(", read and sorted in {:.2} ms", took.as_secs_f64() * 1000.0)
        });
        format!("{all} {entries} ({hidden} hidden, {shown}){took}")
    };
    line(out, &second, width, &mut cells)?;
    for row in 0..rows {
        let index = top + row;
        match explorer.get(index) {
            Some(entry) => {
                let mut name = entry.name.to_owned();
                // The roots of the drives of This PC already end with it.
                if entry.kind.folder && !name.ends_with('\\') {
                    name.push('\\');
                }
                if entry.kind.link {
                    name.push_str(" ->");
                }
                let selected = explorer.selected() == Some(index);
                let style = match (selected, entry.kind.hidden) {
                    (true, _) => "\x1b[7m",
                    (false, true) => "\x1b[2m",
                    (false, false) => "",
                };
                write!(out, "{style}")?;
                line(out, &format!(" {name}"), width, &mut cells)?;
                write!(out, "\x1b[0m")?;
            }
            None => line(out, "", width, &mut cells)?,
        }
    }
    write!(out, "\x1b[2m")?;
    // 78 columns, which fit in the 80 of a console: the header of the
    // example says what each key does.
    let keys = "↑↓ PgUp PgDn Home End  →/Enter: open  ←/Backspace: up  Ctrl+H: hidden  F5  Esc";
    text::fit(keys, width.saturating_sub(1), &mut cells);
    for cell in &cells {
        write_cell(out, *cell)?;
    }
    write!(out, "\x1b[0m\x1b[K\x1b[J")?;
    out.flush()
}

/// Writes `text`, cut to fit in `width` columns, and clears the rest of the
/// line.
fn line(
    out: &mut impl Write,
    text: &str,
    width: usize,
    cells: &mut Vec<CellChar>,
) -> io::Result<()> {
    // The last column stays empty: the console goes to the next line if the
    // text reaches it.
    text::fit(text, width.saturating_sub(1), cells);
    for cell in cells.iter() {
        write_cell(out, *cell)?;
    }
    write!(out, "\x1b[K\r\n")
}

fn write_cell(out: &mut impl Write, cell: CellChar) -> io::Result<()> {
    match cell {
        CellChar::Blank => write!(out, " "),
        CellChar::Narrow(c) | CellChar::WideLeft(c) => write!(out, "{c}"),
        CellChar::WideRight(_) => Ok(()),
    }
}

/// What woke the example up.
enum Input {
    /// An answer of a thread that reads a folder.
    Answers,
    /// A key that went down, and whether Ctrl was down.
    Key { key: u16, control: bool },
    /// The console changed its size.
    Resized,
}

/// The console of the example, with its keys as events, and its modes as
/// they were when it ends.
struct Console {
    input: HANDLE,
    output: HANDLE,
    modes: Option<(CONSOLE_MODE, CONSOLE_MODE)>,
}

impl Console {
    fn open() -> io::Result<Self> {
        // SAFETY: GetStdHandle has no preconditions.
        let (input, output) = unsafe {
            (
                GetStdHandle(STD_INPUT_HANDLE),
                GetStdHandle(STD_OUTPUT_HANDLE),
            )
        };
        let mut console = Self {
            input,
            output,
            modes: None,
        };
        let (mut input_mode, mut output_mode) = (0, 0);
        // SAFETY: GetConsoleMode fails for a handle that is not of a
        // console, and the modes are valid to write.
        let console_handles = unsafe {
            GetConsoleMode(input, &mut input_mode) != 0
                && GetConsoleMode(output, &mut output_mode) != 0
        };
        if !console_handles {
            return Err(io::Error::other(
                "The example needs a console: run it in one, without redirecting its input or its \
                 output.",
            ));
        }
        console.modes = Some((input_mode, output_mode));
        // The keys one by one, as events, and the changes of size.
        let keys = (input_mode
            & !(ENABLE_PROCESSED_INPUT
                | ENABLE_LINE_INPUT
                | ENABLE_ECHO_INPUT
                | ENABLE_VIRTUAL_TERMINAL_INPUT))
            | ENABLE_WINDOW_INPUT;
        // SAFETY: both handles are of the console, as GetConsoleMode said.
        let set = unsafe {
            SetConsoleMode(input, keys) != 0
                && SetConsoleMode(output, output_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
        };
        if !set {
            return Err(io::Error::last_os_error());
        }
        Ok(console)
    }

    /// The columns and the rows of the window of the console, or 80 by 25
    /// if it does not say.
    fn size(&self) -> (usize, usize) {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        // SAFETY: the handle is the output of the console, and `info` is
        // valid to write.
        if unsafe { GetConsoleScreenBufferInfo(self.output, &mut info) } == 0 {
            return (80, 25);
        }
        let window = info.srWindow;
        let columns = i32::from(window.Right) - i32::from(window.Left) + 1;
        let rows = i32::from(window.Bottom) - i32::from(window.Top) + 1;
        (
            usize::try_from(columns).unwrap_or(80),
            usize::try_from(rows).unwrap_or(25),
        )
    }

    /// The next key that goes down, the next answer, or the next change of
    /// size, whichever comes first.
    fn next(&self, answers: HANDLE) -> io::Result<Input> {
        let handles = [self.input, answers];
        loop {
            // SAFETY: both handles stay open while the example runs.
            let woken = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), FALSE, INFINITE) };
            if woken == WAIT_OBJECT_0 + 1 {
                return Ok(Input::Answers);
            }
            if woken != WAIT_OBJECT_0 {
                return Err(io::Error::last_os_error());
            }
            let mut record = INPUT_RECORD::default();
            let mut read = 0;
            // SAFETY: the record has room for one event, and `read` is valid
            // to write.
            if unsafe { ReadConsoleInputW(self.input, &mut record, 1, &mut read) } == 0 {
                return Err(io::Error::last_os_error());
            }
            if read == 1 && u32::from(record.EventType) == WINDOW_BUFFER_SIZE_EVENT {
                return Ok(Input::Resized);
            }
            if read == 1 && u32::from(record.EventType) == KEY_EVENT {
                // SAFETY: the record is of a key, so its union holds a
                // KEY_EVENT_RECORD.
                let key = unsafe { record.Event.KeyEvent };
                if key.bKeyDown != 0 {
                    return Ok(Input::Key {
                        key: key.wVirtualKeyCode,
                        control: key.dwControlKeyState & (LEFT_CTRL_PRESSED | RIGHT_CTRL_PRESSED)
                            != 0,
                    });
                }
            }
        }
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        if let Some((input, output)) = self.modes {
            // SAFETY: both handles are of the console, as GetConsoleMode
            // said when it gave these modes.
            unsafe {
                SetConsoleMode(self.input, input);
                SetConsoleMode(self.output, output);
            }
        }
    }
}
