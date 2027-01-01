//! The terminal: the facade over `alacritty_terminal` (ADR 0003 and ADR
//! 0012). meiga gives it what the program writes, and reads from it what to
//! show and what to answer, in its own types.
//!
//! Only this module uses the types of `alacritty_terminal`: replacing it, or
//! updating it to a version with another API, only changes this module.

mod cluster;
mod handler;
mod keyboard;
mod limit;
mod link;
mod moves;
pub mod recording;
mod resize;
mod scanner;
mod screen;
mod selection;
mod shell_state;
mod title;
mod work;

use std::io::Write;
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::{self, Dimensions, Grid};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::selection::SelectionRange;
use alacritty_terminal::term::cell::{Cell as TermCell, Flags, Hyperlink as CellLink};
use alacritty_terminal::term::{
    self, ClipboardType, Config, LineDamageBounds, Osc52, Term, TermDamage, TermMode,
};
use alacritty_terminal::vte::ansi::{self, CursorStyle, NamedColor, Processor};

/// The check of the limit of an OSC, for the fuzz target `limit`
/// (subphase 8.7, ADR 0058).
#[cfg(feature = "fuzzing")]
pub use limit::reference::check_limit;
pub use limit::{Intake, MAX_OSC};
pub use link::{Link, MAX_ID, MAX_URI};
pub use moves::{Moves, Scrolled};
/// The check of the scanner against vte, for the fuzz target `scanner`
/// (subphase 8.7, ADR 0058).
#[cfg(feature = "fuzzing")]
pub use scanner::reference::{Agreement, agrees_with_vte};
pub use scanner::{Report, Scanner};
pub use screen::{Cell, CellFlags, Color, Columns, Cursor, CursorShape, Screen};
pub use selection::{SelectionKind, Side};
pub use shell_state::{Folder, IntegratedShell, Mark, ShellState};
pub use work::{Status, Work};

use crate::color::{Palette, Rgb};
use crate::geometry::{GridPoint, GridSize, Size};
use crate::text::{self, CellChar, Grapheme};
use crate::theme::Scheme;
use handler::Hooked;
use keyboard::Keyboard;
use title::Titles;
use work::Statuses;

/// Lines of history kept above the screen, which the view can show, unless
/// `history_size` in `config.toml` says otherwise
/// ([`Terminal::set_history_size`]).
pub const SCROLLBACK_LINES: usize = 10_000;

/// The most lines of history that a terminal keeps, as in Alacritty: a row
/// of the history, and the view, still fit in an i32.
pub const MAX_SCROLLBACK_LINES: usize = 100_000;

/// The smallest grid that `alacritty_terminal` supports: a wide character
/// needs two columns.
pub const MIN_SIZE: GridSize =
    GridSize::new(term::MIN_COLUMNS as u16, term::MIN_SCREEN_LINES as u16);

/// The cursor when the program does not choose one: a bar that blinks, as
/// in Windows Terminal.
const DEFAULT_CURSOR: CursorStyle = CursorStyle {
    shape: ansi::CursorShape::Beam,
    blinking: true,
};

/// What leaves the modes, the colours and the cursor as in a new terminal,
/// and moves the primary screen to the history, without the reset (`ESC c`)
/// that erases it too: see [`Terminal::restart`].
const RESTART: &[u8] = concat!(
    // The primary screen, the default colours of the text, and all the
    // screen for the program: the scrolling region, the origin mode, the
    // wrapping, the insert mode and the line feed.
    "\x1b[?1049l\x1b[0m\x1b[r\x1b[?6l\x1b[?7h\x1b[4l\x1b[20l",
    // The keys and the mouse: the cursor keys and the keypad, the reports
    // of the mouse, the focus events, the bracketed paste, the
    // win32-input-mode and the wheel on the alternate screen.
    "\x1b[?1l\x1b>\x1b[?1000;1002;1003;1005;1006l\x1b[?1004l\x1b[?2004l\x1b[?9001l\x1b[?1007h",
    // The reports of the theme.
    "\x1b[?2031l",
    // The characters: the four sets, ASCII, and the first one in use.
    "\x1b(B\x1b)B\x1b*B\x1b+B\x0f",
    // The cursor, with its default style and shown; no hyperlink.
    "\x1b[ q\x1b[?25h\x1b]8;;\x07",
    // The colours of the theme: the palette, the text, the background and
    // the cursor.
    "\x1b]104\x07\x1b]110\x07\x1b]111\x07\x1b]112\x07",
    // What the primary screen shows goes to the history.
    "\x1b[2J",
)
.as_bytes();

/// What happened when the terminal read output, besides changes on the
/// screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// There are answers for the program: [`Terminal::take_responses`].
    pub responses: bool,
    /// The title changed: [`Terminal::title`]. Giving the same one again is
    /// not a change.
    pub title: bool,
    /// The program rang the bell.
    pub bell: bool,
    /// The program copied text to the clipboard (OSC 52):
    /// [`Terminal::take_clipboard`].
    pub clipboard: bool,
    /// The shell said another folder, mark or exit code, or, in the mark B
    /// of bash, another distribution of WSL (ADR 0042):
    /// [`Terminal::shell`]. Saying the same again is not a change.
    pub shell: bool,
    /// Of those, the shell said another folder, or another distribution,
    /// which its folders of Linux are in.
    pub folder: bool,
    /// The programs tell something else of their work: [`Terminal::work`].
    pub work: bool,
}

/// How far to move the view of the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    /// Up, towards older rows, or down, with a negative number, by rows.
    Rows(i32),
    /// Up by a screen.
    PageUp,
    /// Down by a screen.
    PageDown,
    /// To the first row of the history.
    Top,
    /// To the screen, where the program writes.
    Bottom,
}

/// The history and the part of it that the view shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct History {
    /// Rows of history above the screen.
    pub rows: usize,
    /// How many rows above the screen the view starts: 0 when it shows the
    /// screen.
    pub offset: usize,
}

/// The modes that the program turned on, which change what meiga sends it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modes {
    /// win32-input-mode (`?9001`): keys as whole key events.
    pub win32_input: bool,
    /// The kitty keyboard protocol, with its flag *disambiguate escape
    /// codes* (`CSI > 1 u` or `CSI = 1 u`): keys that a VT terminal sends the
    /// same can be told apart. It goes before win32-input-mode.
    pub kitty_keyboard: bool,
    /// Focus events (`?1004`): tell the program when the window gains or
    /// loses the focus.
    pub focus_events: bool,
    /// Bracketed paste (`?2004`): mark the start and end of pasted text.
    pub bracketed_paste: bool,
    /// Application cursor keys (`?1`).
    pub app_cursor: bool,
    /// Application keypad (`ESC =`).
    pub app_keypad: bool,
    /// The program wants the clicks of the mouse (`?1000`).
    pub mouse_clicks: bool,
    /// And also the moves while a button is down (`?1002`).
    pub mouse_drag: bool,
    /// And also every move (`?1003`).
    pub mouse_motion: bool,
    /// Mouse reports in the SGR format (`?1006`).
    pub sgr_mouse: bool,
    /// Mouse reports in UTF-8 (`?1005`).
    pub utf8_mouse: bool,
    /// The wheel sends arrow keys on the alternate screen (`?1007`).
    pub alternate_scroll: bool,
    /// The alternate screen is shown (`?1049`), as in full-screen programs.
    pub alt_screen: bool,
    /// The cursor is shown (`?25`).
    pub show_cursor: bool,
    /// Line feed also returns to the first column (LNM, mode 20).
    pub line_feed_new_line: bool,
}

impl Modes {
    /// Whether the program takes the keys or the mouse in a way of its own,
    /// or the whole screen, as an editor, a pager or the shell of another
    /// computer do: it waits for the user. The focus events and
    /// win32-input-mode do not tell it: ConPTY itself asks for them.
    const fn interactive(&self) -> bool {
        self.alt_screen
            || self.bracketed_paste
            || self.app_cursor
            || self.kitty_keyboard
            || self.mouse_clicks
            || self.mouse_drag
            || self.mouse_motion
    }
}

/// The events of `alacritty_terminal`, waiting for the terminal to take
/// them after reading output.
#[derive(Default)]
struct Pending {
    changes: Changes,
    responses: Vec<u8>,
    /// The questions that only the terminal can answer, with where their
    /// answers go among `responses`.
    questions: Vec<(usize, Question)>,
    clipboard: Option<String>,
}

impl Pending {
    /// Adds an answer for the program, after the ones that wait.
    fn respond(&mut self, answer: &str) {
        self.responses.extend_from_slice(answer.as_bytes());
        self.changes.responses = true;
    }
}

/// A question of the program that needs what `alacritty_terminal` does not
/// know.
enum Question {
    /// A colour (OSC 4, 10, 11 or 12 with `?`): its index in the colours of
    /// `alacritty_terminal`, and how to write the answer.
    Color(usize, Arc<dyn Fn(ansi::Rgb) -> String + Send + Sync>),
    /// The size of the text area in pixels (`CSI 14 t`).
    TextAreaSize,
}

/// Receives the events of `alacritty_terminal` while it reads output.
///
/// They arrive through `&self`, so they go to a queue that the terminal
/// shares with it. The terminal moves between threads, so the queue is a
/// `Mutex`, which nobody else locks.
struct Listener(Arc<Mutex<Pending>>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let mut pending = lock(&self.0);
        match event {
            // Answers to the program: device attributes (DA1), status and
            // cursor position (DSR), size in cells…
            Event::PtyWrite(text) => pending.respond(&text),
            // The terminal answers them once the output is read, in the
            // same order: some programs ask the attributes (DA1) after
            // another question, and take an answer to DA1 first as a
            // terminal that does not know the other one.
            Event::ColorRequest(index, answer) => {
                let at = pending.responses.len();
                pending.questions.push((at, Question::Color(index, answer)));
            }
            Event::TextAreaSizeRequest(_) => {
                let at = pending.responses.len();
                pending.questions.push((at, Question::TextAreaSize));
            }
            Event::Bell => pending.changes.bell = true,
            // Windows has no primary selection: only the clipboard.
            Event::ClipboardStore(ClipboardType::Clipboard, text) => {
                pending.clipboard = Some(text);
                pending.changes.clipboard = true;
            }
            // Reading the clipboard is never allowed (Osc52::OnlyCopy). The
            // title does not come from here: the terminal keeps it
            // (ADR 0029). The rest is for the event loop of Alacritty, which
            // meiga does not use.
            _ => {}
        }
    }
}

/// The size of the grid as `alacritty_terminal` asks for it.
struct TermSize(GridSize);

impl Dimensions for TermSize {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        usize::from(self.0.rows)
    }

    fn columns(&self) -> usize {
        usize::from(self.0.columns)
    }
}

/// A terminal: the screen, its history, and the state that the program
/// changes with control sequences.
pub struct Terminal {
    term: Term<Listener>,
    /// The primary screen, set aside while the alternate one is shown if the
    /// size changed: it gets the new size when the program goes back to it.
    primary: Option<Grid<TermCell>>,
    /// The scrolling region starts below the first row of the screen
    /// ([`Hooked`]).
    region_below_top: bool,
    /// win32-input-mode is on ([`Hooked`]).
    win32_input: bool,
    /// What the program asked for with the kitty keyboard protocol
    /// ([`Hooked`]).
    keyboard: Keyboard,
    /// The program wants to know when the theme changes ([`Hooked`]).
    scheme_reports: bool,
    parser: Processor,
    /// Finds what the shell says in the output, before the parser.
    scanner: Scanner,
    /// What the parser reads of the output.
    intake: Intake,
    pending: Arc<Mutex<Pending>>,
    size: GridSize,
    titles: Titles,
    /// What the shell said last.
    shell: ShellState,
    /// What the programs said of their work ([`Hooked`]).
    statuses: Statuses,
    /// What they told when the terminal last took its changes
    /// ([`Terminal::work`]).
    told: Work,
    /// Where the command line of the last prompt starts: the cursor at its
    /// mark B, with the rows that the history had then. `None` before the
    /// first prompt, and when the rows moved since in another way than
    /// with what the program wrote: a new size, or a new start.
    prompt_start: Option<(usize, Point)>,
    /// The program wrote a character or a new line after that mark
    /// ([`Hooked`]).
    written_after_prompt: bool,
    /// The run of characters that the output is writing, which ends at each
    /// read, as in Windows Terminal ([`cluster::Run`]).
    run: cluster::Run,
    /// The colours of the theme, which the program can change.
    theme: Palette,
    /// The size of a cell in pixels, or 0 × 0 while it is not known.
    cell: Size,
    /// The damaged rows, reused at every copy.
    damaged: Vec<LineDamageBounds>,
    /// The selection that the screen shows, as the last copy left it:
    /// `alacritty_terminal` does not damage the cells of the selection when
    /// it changes.
    shown_selection: Option<SelectionRange>,
    /// The cell of the view that the pointer is on, if it is on the grid
    /// ([`Terminal::hover`]).
    pointer: Option<GridPoint>,
    /// The link that the screen shows underlined whole, the one of the cell
    /// of the pointer, as the last copy left it.
    shown_link: Option<CellLink>,
    /// The most lines of history that it keeps
    /// ([`Terminal::set_history_size`]).
    history_size: usize,
    /// How many rows went out of the top of the screen since they were last
    /// taken ([`Terminal::take_scrolled`]).
    scrolled: usize,
}

// The reader thread of a tab feeds its terminal, and the window thread copies
// from it: it has to be able to go from one thread to another.
const _: () = {
    const fn send<T: Send>() {}
    send::<Terminal>();
};

impl Terminal {
    /// A terminal of `size`, with at least [`MIN_SIZE`], and the colours of
    /// meiga.
    pub fn new(size: GridSize) -> Self {
        let size = at_least_min_size(size);
        let pending = Arc::new(Mutex::new(Pending::default()));
        Self {
            term: Term::new(
                config(SCROLLBACK_LINES),
                &TermSize(size),
                Listener(Arc::clone(&pending)),
            ),
            primary: None,
            region_below_top: false,
            win32_input: false,
            keyboard: Keyboard::default(),
            scheme_reports: false,
            parser: Processor::new(),
            scanner: Scanner::new(),
            intake: Intake::new(),
            pending,
            size,
            titles: Titles::default(),
            shell: ShellState::default(),
            statuses: Statuses::default(),
            told: Work::default(),
            prompt_start: None,
            written_after_prompt: false,
            run: cluster::Run::default(),
            theme: Palette::default(),
            cell: Size::new(0, 0),
            damaged: Vec::new(),
            shown_selection: None,
            pointer: None,
            shown_link: None,
            history_size: SCROLLBACK_LINES,
            scrolled: 0,
        }
    }

    pub const fn size(&self) -> GridSize {
        self.size
    }

    /// Keeps at most `lines` lines of history, up to
    /// [`MAX_SCROLLBACK_LINES`] (`history_size` in `config.toml`, subphase
    /// 8.6). With fewer than it has, the oldest ones go, and so does their
    /// memory when more than 1 000 rows are left over: `alacritty_terminal`
    /// keeps fewer for the next ones. The view stays inside the history, and
    /// every row is copied again. The primary screen gets it also while the
    /// alternate one is shown, which has no history.
    pub fn set_history_size(&mut self, lines: usize) {
        let lines = lines.min(MAX_SCROLLBACK_LINES);
        if lines == self.history_size {
            return;
        }
        if lines < self.history_size {
            // Rows of the history can go: the selection goes too, which can
            // be on them, and the place of the command line of the prompt.
            self.term.selection = None;
            self.prompt_start = None;
        }
        self.history_size = lines;
        // The primary screen, or the one that takes its place while the
        // alternate one is shown and a resize set it aside.
        self.term.set_options(config(lines));
        if let Some(primary) = &mut self.primary {
            primary.update_history(lines);
        }
    }

    /// Changes the colours of the theme. The ones that the program changed
    /// keep its colour. If they are others, and the program wants to know
    /// (`?2031`), there is an answer for it, which says whether the theme is
    /// dark or light (ADR 0067): from it, the program knows that it has to
    /// ask for the colours that it uses again.
    pub fn set_theme(&mut self, theme: Palette) -> Changes {
        let other = theme != self.theme;
        self.theme = theme;
        if other && self.scheme_reports {
            lock(&self.pending).respond(scheme_report(&self.theme));
        }
        self.take_changes()
    }

    /// Gives the size of a cell in pixels, with which the terminal answers
    /// the programs that ask for the size of the text area in pixels (`CSI
    /// 14 t`). Until it has it, it does not answer them.
    pub fn set_cell_size(&mut self, cell: Size) {
        self.cell = cell;
    }

    /// The colours with which the cells are drawn: the ones of the theme,
    /// except those that the program changed (OSC 4, 10, 11 and 12).
    pub fn palette(&self) -> Palette {
        let mut palette = self.theme.clone();
        let colors = self.term.colors();
        for (index, color) in palette.colors.iter_mut().enumerate() {
            if let Some(changed) = colors[index] {
                *color = rgb(changed);
            }
        }
        for (name, color) in [
            (NamedColor::Foreground, &mut palette.foreground),
            (NamedColor::Background, &mut palette.background),
            (NamedColor::Cursor, &mut palette.cursor),
        ] {
            if let Some(changed) = colors[name] {
                *color = rgb(changed);
            }
        }
        palette
    }

    /// Reads what the program wrote. Where the last mark B of the read
    /// ends, the cursor is where the command line of the prompt starts. A
    /// read ends the run of characters before it, as in Windows Terminal.
    /// The bytes of an OSC beyond [`MAX_OSC`] do not reach the parser, nor
    /// the end of a character that the read leaves incomplete, which goes
    /// with the next read, and the question of whether the theme is dark or
    /// light reaches it also in another way ([`Intake`]).
    pub fn feed(&mut self, bytes: &[u8]) -> Changes {
        self.run.end();
        let (shell, statuses) = (&mut self.shell, &mut self.statuses);
        let mut prompt_end = None;
        self.scanner.scan(bytes, |report, end| {
            match report {
                // Before the answers of the parser, which reads the output
                // afterwards: a program asks the attributes (DA1) after it.
                Report::Status(Status::Question) => lock(&self.pending).respond(work::ANSWER),
                Report::Status(status) => return statuses.apply(status),
                // The programs that said something of their work ended.
                Report::Mark(Mark::Prompt) => statuses.clear(),
                Report::Mark(Mark::Command(_)) => prompt_end = Some(end),
                _ => {}
            }
            shell.apply(report);
        });
        let (bytes, prompt_end) = self.intake.take(bytes, prompt_end);
        let mut hooked = Hooked {
            term: &mut self.term,
            primary: &mut self.primary,
            region_below_top: &mut self.region_below_top,
            titles: &mut self.titles,
            statuses: &mut self.statuses,
            win32_input: &mut self.win32_input,
            keyboard: &mut self.keyboard,
            scheme_reports: &mut self.scheme_reports,
            theme: &self.theme,
            pending: &self.pending,
            written: &mut self.written_after_prompt,
            run: &mut self.run,
            history_size: self.history_size,
            scrolled: &mut self.scrolled,
        };
        match prompt_end {
            Some(end) => {
                self.parser.advance(&mut hooked, &bytes[..end]);
                // In a synchronized update, the parser keeps the output for
                // later, and the cursor is not there yet.
                self.prompt_start =
                    self.parser
                        .sync_timeout()
                        .sync_timeout()
                        .is_none()
                        .then(|| {
                            let grid = hooked.term.grid();
                            (grid.history_size(), grid.cursor.point)
                        });
                *hooked.written = false;
                hooked.titles.prompt();
                self.parser.advance(&mut hooked, &bytes[end..]);
            }
            None => self.parser.advance(&mut hooked, bytes),
        }
        self.take_changes()
    }

    /// How many rows the line feeds of the output scrolled out of the top of
    /// the screen since this was last asked: with more than the ones of the
    /// screen, nothing that it had then is still there. It is only an
    /// estimate: a line that wraps is not counted, and a line feed below a
    /// scrolling region, which does nothing, is.
    pub fn take_scrolled(&mut self) -> usize {
        mem::take(&mut self.scrolled)
    }

    /// Moves the answers for the program to the end of `into`, to send them
    /// to it.
    pub fn take_responses(&mut self, into: &mut Vec<u8>) {
        into.append(&mut lock(&self.pending).responses);
    }

    /// The text that the program last copied to the clipboard.
    pub fn take_clipboard(&mut self) -> Option<String> {
        lock(&self.pending).clipboard.take()
    }

    /// The title that the program gave, if it gave one.
    pub fn title(&self) -> Option<&str> {
        self.titles.current()
    }

    /// Whether the program gave a title, also an empty one: until then, its
    /// console keeps the one with which it started, the path of the
    /// program, which the ConPTY does not send (ADR 0041).
    pub const fn gave_title(&self) -> bool {
        self.titles.given()
    }

    /// Whether the title changed since the last prompt of the shell, at its
    /// mark B, or since the program started. cmd, which has no mark for a
    /// command that runs, adds it to its title, and puts back the one that
    /// it had before its next prompt.
    pub const fn retitled(&self) -> bool {
        self.titles.since_prompt()
    }

    /// What the shell said last: its folder, its last mark, the exit code of
    /// the last command, and the distribution of WSL of its bash.
    pub const fn shell(&self) -> &ShellState {
        &self.shell
    }

    /// What the programs tell of their work, for the tab to show that they
    /// work (subphase 10.3, ADR 0068): what they say, with OSC 7501 or OSC
    /// 9;4, since the last prompt of the shell; without it, one that waits
    /// for the user, as its modes tell ([`Modes::interactive`]), does not
    /// work.
    pub fn work(&self) -> Work {
        match self.statuses.work() {
            Work::Unknown if self.modes().interactive() => Work::Resting,
            work => work,
        }
    }

    /// Whether the command line of the last prompt is as the shell left it,
    /// empty: since its mark B, the program wrote no character nor new line,
    /// and the cursor stayed there, as it does not when the user types, or
    /// the shell writes. Not before the first prompt, nor after a new size,
    /// whose rows can be others, until the next prompt.
    pub fn prompt_untouched(&self) -> bool {
        !self.written_after_prompt
            && self.prompt_start.is_some_and(|(history, cursor)| {
                let grid = self.term.grid();
                grid.history_size() == history && grid.cursor.point == cursor
            })
    }

    pub fn modes(&self) -> Modes {
        let mode = *self.term.mode();
        let alt_screen = mode.contains(TermMode::ALT_SCREEN);
        Modes {
            win32_input: self.win32_input,
            kitty_keyboard: self.keyboard.of(alt_screen).disambiguate(),
            focus_events: mode.contains(TermMode::FOCUS_IN_OUT),
            bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
            app_cursor: mode.contains(TermMode::APP_CURSOR),
            app_keypad: mode.contains(TermMode::APP_KEYPAD),
            mouse_clicks: mode.contains(TermMode::MOUSE_REPORT_CLICK),
            mouse_drag: mode.contains(TermMode::MOUSE_DRAG),
            mouse_motion: mode.contains(TermMode::MOUSE_MOTION),
            sgr_mouse: mode.contains(TermMode::SGR_MOUSE),
            utf8_mouse: mode.contains(TermMode::UTF8_MOUSE),
            alternate_scroll: mode.contains(TermMode::ALTERNATE_SCROLL),
            alt_screen,
            show_cursor: mode.contains(TermMode::SHOW_CURSOR),
            line_feed_new_line: mode.contains(TermMode::LINE_FEED_NEW_LINE),
        }
    }

    /// Changes the size of the grid, with at least [`MIN_SIZE`]. On the
    /// primary screen, the text moves where ConPTY moves it, so that the
    /// program writes on the right rows. On the alternate one, the primary
    /// screen gets the new size when the program goes back to it, as in
    /// ConPTY. The selection goes away, and the scrolling region is the whole
    /// screen again.
    pub fn resize(&mut self, size: GridSize) {
        let size = at_least_min_size(size);
        if size == self.size {
            return;
        }
        self.size = size;
        self.prompt_start = None;
        self.region_below_top = false;
        if self.term.mode().contains(TermMode::ALT_SCREEN) {
            if self.primary.is_none() {
                self.primary = Some(resize::set_aside_primary(&mut self.term));
            }
            // Neither ConPTY nor alacritty_terminal reflow the alternate
            // screen.
            self.term.resize(TermSize(size));
            self.term.selection = None;
            resize::fit_rows(self.term.grid_mut(), size.columns.into());
            resize::drop_spare_rows(&mut self.term);
        } else {
            resize::resize(&mut self.term, size);
        }
    }

    /// Moves the view of the history, at most to its first row, or to the
    /// screen. Returns whether it moved.
    pub fn scroll(&mut self, scroll: Scroll) -> bool {
        let before = self.term.grid().display_offset();
        self.term.scroll_display(match scroll {
            Scroll::Rows(rows) => grid::Scroll::Delta(rows),
            Scroll::PageUp => grid::Scroll::PageUp,
            Scroll::PageDown => grid::Scroll::PageDown,
            Scroll::Top => grid::Scroll::Top,
            Scroll::Bottom => grid::Scroll::Bottom,
        });
        self.term.grid().display_offset() != before
    }

    /// Moves the view to `offset` rows above the screen, at most to the first
    /// row of the history. Returns whether it moved.
    pub fn scroll_to(&mut self, offset: usize) -> bool {
        let before = self.term.grid().display_offset();
        let offset = offset.min(self.term.grid().history_size());
        // Both fit in an i32: the history has at most MAX_SCROLLBACK_LINES
        // rows.
        self.scroll(Scroll::Rows(offset as i32 - before as i32))
    }

    /// The history, and where the view is.
    pub fn history(&self) -> History {
        let grid = self.term.grid();
        History {
            rows: grid.history_size(),
            offset: grid.display_offset(),
        }
    }

    /// When the synchronized update that the program started (`?2026`) has
    /// to be shown, even if the program does not end it. Until then, the
    /// output after it does not reach the screen.
    pub fn sync_deadline(&self) -> Option<Instant> {
        self.parser.sync_timeout().sync_timeout()
    }

    /// Shows the output of the synchronized update that is waiting. It is
    /// for when its deadline passes: the terminal does not have a timer.
    pub fn end_sync(&mut self) -> Changes {
        self.run.end();
        let mut hooked = Hooked {
            term: &mut self.term,
            primary: &mut self.primary,
            region_below_top: &mut self.region_below_top,
            titles: &mut self.titles,
            statuses: &mut self.statuses,
            win32_input: &mut self.win32_input,
            keyboard: &mut self.keyboard,
            scheme_reports: &mut self.scheme_reports,
            theme: &self.theme,
            pending: &self.pending,
            written: &mut self.written_after_prompt,
            run: &mut self.run,
            history_size: self.history_size,
            scrolled: &mut self.scrolled,
        };
        self.parser.stop_sync(&mut hooked);
        self.take_changes()
    }

    /// Leaves the terminal as a new program expects it, for the session
    /// that starts again in its tab (ADR 0024): the primary screen goes to
    /// the history, above a clean screen with the cursor at its top-left
    /// corner, as with `ESC [ 2 J`, and the modes, the colours, the cursor
    /// and the tab stops are the ones of a new terminal, as after the reset
    /// of Windows Terminal that keeps the text. What the last program left
    /// on the alternate screen is dropped, as when a program leaves it. The
    /// history stays, and the view goes back to the screen. As in a new tab,
    /// there is no title, nor titles saved (ADR 0029), nor anything that the
    /// shell said (ADR 0032), or the programs of their work (ADR 0068).
    ///
    /// ConPTY starts with a clean screen and its cursor at the top-left
    /// corner: the terminal is then like the one of ConPTY, as in a new tab.
    pub fn restart(&mut self) {
        // What the last program left in a synchronized update is shown
        // first. It has ended: its answers are dropped.
        if self.sync_deadline().is_some() {
            self.end_sync();
        }
        self.feed(RESTART);
        // A tab stop every 8 columns, from the first one: alacritty_terminal
        // ignores DECST8C (`CSI ? 5 W`).
        let mut tabs = Vec::with_capacity(8 * (usize::from(self.size.columns) / 8 + 1) + 8);
        tabs.extend_from_slice(b"\x1b[3g");
        for column in (1..=self.size.columns).step_by(8) {
            let _ = write!(tabs, "\x1b[{column}G\x1bH");
        }
        // Then the cursor at the top-left corner, which is also the one that
        // `ESC 8` restores until the program saves another one.
        tabs.extend_from_slice(b"\x1b[H\x1b7");
        self.feed(&tabs);
        self.scroll(Scroll::Bottom);
        // Also what the last program saved of the keyboard, which no
        // sequence drops whole.
        self.keyboard = Keyboard::default();
        self.titles = Titles::default();
        self.shell = ShellState::default();
        self.statuses = Statuses::default();
        self.told = Work::default();
        self.prompt_start = None;
        let mut pending = lock(&self.pending);
        pending.responses.clear();
        pending.clipboard = None;
    }

    /// Whether a line written at the cursor has a row of its own: the cursor
    /// is at the start of an empty row, without text nor colours, as an
    /// erased one, and the row above does not wrap into it. The view does
    /// not matter: it can show the history, and not the cursor.
    pub fn at_empty_row_start(&self) -> bool {
        let grid = self.term.grid();
        let point = grid.cursor.point;
        if point.column.0 != 0 || !grid[point.line].is_clear() {
            return false;
        }
        let above = Line(point.line.0 - 1);
        above < grid.topmost_line()
            || !grid[above][grid.last_column()]
                .flags
                .contains(Flags::WRAPLINE)
    }

    /// Copies to `screen` the rows that changed since the last copy, the
    /// cursor and the palette, and adds to the changes of `screen` the cells
    /// that are now different. When the cursor moves, or changes its shape,
    /// the changes also have its cells, where it was and where it is, if it
    /// is drawn: the renderer draws it over them. When the palette changes,
    /// every cell changes. The cells of the selection have
    /// [`CellFlags::SELECTED`]. The cells with a link have a dotted
    /// underline, unless they have one of their own, and the ones of the
    /// link that the pointer is on, a straight one ([`Terminal::hover`]):
    /// when that link changes, every row is copied again, since its cells
    /// can be anywhere. When the table of clusters was emptied since the
    /// last copy, every row is copied again too, with the clusters in the
    /// new one. If the renderer can move rows ([`Screen::follow_moves`]),
    /// `screen` looks for the ones that moved ([`Screen::moves`]).
    pub fn copy_damage(&mut self, screen: &mut Screen) {
        let renewed = screen.set_generation(text::clusters_generation());
        let resized = screen.size() != self.size;
        if resized {
            screen.resize(self.size);
        }
        let hovered = self.hovered_link();
        self.damaged.clear();
        let full = match self.term.damage() {
            TermDamage::Full => true,
            TermDamage::Partial(lines) => {
                self.damaged.extend(lines);
                resized || renewed || hovered != self.shown_link
            }
        };
        let selection = self.selection_range();
        let grid = self.term.grid();
        let link = hovered.as_ref();
        let looks = screen.start_copy(full || self.damaged.len() >= moves::MIN_COPIED);
        if full {
            for row in 0..self.size.rows {
                copy_row(grid, screen, row, selection.as_ref(), link);
            }
        } else {
            // alacritty_terminal damages the cells that it writes, but not
            // always others of the same row that change with them, like the
            // other half of a wide character: the whole row is compared.
            for damage in &self.damaged {
                match u16::try_from(damage.line) {
                    Ok(row) if row < self.size.rows => {
                        copy_row(grid, screen, row, selection.as_ref(), link);
                    }
                    _ => {}
                }
            }
            // Nor does it damage the cells of the selection when the
            // selection changes. When it moves with the text, everything is
            // damaged.
            if selection != self.shown_selection {
                let display_offset = grid.display_offset();
                for range in [&self.shown_selection, &selection].into_iter().flatten() {
                    for row in selection::shown_rows(range, display_offset, self.size.rows) {
                        copy_row(grid, screen, row, selection.as_ref(), link);
                    }
                }
            }
        }
        self.shown_selection = selection;
        self.shown_link = hovered;
        if looks {
            screen.find_moves();
        }
        let cursor = self.cursor();
        if cursor != screen.cursor() {
            screen.mark_cursor_changed();
            screen.set_cursor(cursor);
            screen.mark_cursor_changed();
        } else if screen.moves().is_some() {
            screen.mark_cursor_over_moved();
        }
        // When a colour changes, alacritty_terminal damages every row, but
        // the cells keep the index of their colour, so they compare equal:
        // the palette is compared on its own.
        screen.set_palette(&self.palette());
        self.term.reset_damage();
    }

    /// Where the cursor is now, and how the program wants it.
    pub fn cursor(&self) -> Cursor {
        let style = self.term.cursor_style();
        let shape = if self.term.mode().contains(TermMode::SHOW_CURSOR) {
            match style.shape {
                ansi::CursorShape::Block => CursorShape::Block,
                ansi::CursorShape::Underline => CursorShape::Underline,
                ansi::CursorShape::Beam => CursorShape::Beam,
                ansi::CursorShape::HollowBlock => CursorShape::HollowBlock,
                ansi::CursorShape::Hidden => CursorShape::Hidden,
            }
        } else {
            CursorShape::Hidden
        };
        // Not from renderable_content(): on a right half in the first column,
        // left alone when deleting characters, it subtracts below zero.
        let grid = self.term.grid();
        let mut point = grid.cursor.point;
        // On the right half of a wide character, it is drawn over all of it,
        // from its left half, as copy_row shows them.
        if point.column.0 > 0
            && grid[point].flags.contains(Flags::WIDE_CHAR_SPACER)
            && grid[point.line][point.column - 1]
                .flags
                .contains(Flags::WIDE_CHAR)
        {
            point.column -= 1;
        }
        let point = term::point_to_viewport(grid.display_offset(), point);
        match point.and_then(|point| {
            Some((
                u16::try_from(point.line).ok()?,
                u16::try_from(point.column.0).ok()?,
            ))
        }) {
            Some((row, column)) if row < self.size.rows => Cursor {
                row,
                column,
                shape,
                blinking: style.blinking,
            },
            // Above or below what is shown.
            _ => Cursor {
                shape: CursorShape::Hidden,
                blinking: style.blinking,
                ..Cursor::default()
            },
        }
    }

    fn take_changes(&mut self) -> Changes {
        let mut pending = lock(&self.pending);
        if !pending.questions.is_empty() {
            let palette = self.palette();
            let questions = mem::take(&mut pending.questions);
            let responses = mem::take(&mut pending.responses);
            let mut answered = Vec::with_capacity(responses.len() + 32 * questions.len());
            let mut from = 0;
            for (at, question) in &questions {
                // The positions only grow, and the answers only went to the
                // end while the output was read.
                let at = (*at).clamp(from, responses.len());
                answered.extend_from_slice(&responses[from..at]);
                from = at;
                if let Some(answer) = self.answer(question, &palette) {
                    answered.extend_from_slice(answer.as_bytes());
                    pending.changes.responses = true;
                }
            }
            answered.extend_from_slice(&responses[from..]);
            pending.responses = answered;
        }
        let changes = mem::take(&mut pending.changes);
        let work = self.work();
        Changes {
            title: self.titles.take_changed(),
            shell: self.shell.take_changed(),
            folder: self.shell.take_folder_changed(),
            work: mem::replace(&mut self.told, work) != work,
            ..changes
        }
    }

    /// The answer to `question`, with the colours of `palette`, or `None`
    /// if the terminal does not know it.
    fn answer(&self, question: &Question, palette: &Palette) -> Option<String> {
        match question {
            Question::Color(index, answer) => {
                let color = match *index {
                    index @ 0..256 => palette.colors[index],
                    index if index == NamedColor::Foreground as usize => palette.foreground,
                    index if index == NamedColor::Background as usize => palette.background,
                    index if index == NamedColor::Cursor as usize => palette.cursor,
                    _ => return None,
                };
                Some(answer(ansi::Rgb {
                    r: color.r,
                    g: color.g,
                    b: color.b,
                }))
            }
            // As alacritty_terminal writes it, but without its multiplication
            // of 16-bit numbers, which can overflow.
            Question::TextAreaSize => (!self.cell.is_empty()).then(|| {
                let height = u64::from(self.size.rows) * u64::from(self.cell.height);
                let width = u64::from(self.size.columns) * u64::from(self.cell.width);
                format!("\x1b[4;{height};{width}t")
            }),
        }
    }
}

fn rgb(color: ansi::Rgb) -> Rgb {
    Rgb::new(color.r, color.g, color.b)
}

/// What tells a program whether `theme` is dark or light: `CSI ? 997 ; 1 n`
/// or `CSI ? 997 ; 2 n`. It is the theme's, also if the program changed the
/// background: one that has its own colours asks it to choose them.
fn scheme_report(theme: &Palette) -> &'static str {
    match Scheme::of(theme.background, theme.foreground) {
        Scheme::Dark => "\x1b[?997;1n",
        Scheme::Light => "\x1b[?997;2n",
    }
}

fn lock(pending: &Mutex<Pending>) -> MutexGuard<'_, Pending> {
    // A panic while it was locked cannot leave the queue half changed.
    pending.lock().unwrap_or_else(PoisonError::into_inner)
}

fn at_least_min_size(size: GridSize) -> GridSize {
    GridSize::new(
        size.columns.max(MIN_SIZE.columns),
        size.rows.max(MIN_SIZE.rows),
    )
}

/// What `alacritty_terminal` takes from meiga, with `history` lines of
/// history.
fn config(history: usize) -> Config {
    Config {
        scrolling_history: history,
        default_cursor_style: DEFAULT_CURSOR,
        osc52: Osc52::OnlyCopy,
        // Its flags are kept in `keyboard` instead.
        kitty_keyboard: false,
        semantic_escape_chars: selection::WORD_DELIMITERS.to_owned(),
        ..Config::default()
    }
}

/// Copies the shown `row`, and adds to the changes of `screen` the cells that
/// are different. The cells of `selection` have [`CellFlags::SELECTED`]. A
/// cell with a link has a dotted underline, unless it has one of its own; a
/// cell of `hovered`, the link that the pointer is on, a straight one
/// instead, as in Windows Terminal (subphase 8.5).
fn copy_row(
    grid: &Grid<TermCell>,
    screen: &mut Screen,
    row: u16,
    selection: Option<&SelectionRange>,
    hovered: Option<&CellLink>,
) {
    let point = term::viewport_to_point(
        grid.display_offset(),
        Point::new(usize::from(row), Column(0)),
    );
    let sources = &grid[point.line][..];
    let columns = screen.size().columns;
    let selected = selection.map_or(Columns::default(), |range| {
        selected_cells(range, point.line, sources, columns)
    });
    let mut changed = Columns::default();
    // The cluster of the cell before, if it is the left half of a wide one.
    let mut wide = None;
    // The text of a cluster of several characters, kept for the row.
    let mut text = String::new();
    let cells = screen.cells_mut(row, Columns::new(0, columns));
    for ((cell, source), column) in cells.iter_mut().zip(sources).zip(0..columns) {
        let char = if source.flags.contains(Flags::WIDE_CHAR_SPACER) {
            // Deleting or inserting characters can separate the halves.
            wide.map_or(CellChar::Blank, CellChar::WideRight)
        } else if source.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) {
            CellChar::Blank
        } else {
            let grapheme = grapheme(source, &mut text);
            if source.flags.contains(Flags::WIDE_CHAR) {
                CellChar::WideLeft(grapheme)
            } else if grapheme == Grapheme::char(' ') {
                CellChar::Blank
            } else {
                CellChar::Narrow(grapheme)
            }
        };
        wide = match char {
            CellChar::WideLeft(grapheme) => Some(grapheme),
            _ => None,
        };
        let mut flags = flags(source.flags);
        if selected.contains(column) {
            flags = flags | CellFlags::SELECTED;
        }
        if let Some(link) = source.hyperlink() {
            flags = link_underline(flags, hovered == Some(&link));
        }
        let new = Cell {
            char,
            fg: color(source.fg),
            bg: color(source.bg),
            underline: source.underline_color().map_or(Color::Default, color),
            flags,
        };
        if *cell != new {
            *cell = new;
            if changed.is_empty() {
                changed.start = column;
            }
            changed.end = column + 1;
        }
    }
    screen.mark_changed(row, changed);
}

/// The underlines of a cell with a link, whose styles are `flags`: a
/// straight one if the pointer is on its link, `hovered`; otherwise its own,
/// if it has one, or a dotted one.
fn link_underline(flags: CellFlags, hovered: bool) -> CellFlags {
    if hovered {
        flags.without(CellFlags::UNDERLINES) | CellFlags::UNDERLINE
    } else if flags.intersects(CellFlags::UNDERLINES) {
        flags
    } else {
        flags | CellFlags::DOTTED_UNDERLINE
    }
}

/// The cluster of `source`: its character and the ones without width that
/// joined it ([`cluster`]), put together in `text`. A tab, which
/// `alacritty_terminal` keeps in the cell where it started, is a space, as
/// in the console of ConPTY.
fn grapheme(source: &TermCell, text: &mut String) -> Grapheme {
    let c = if source.c == '\t' { ' ' } else { source.c };
    match source.zerowidth() {
        Some(joined) if !joined.is_empty() => {
            text.clear();
            text.push(c);
            text.extend(joined);
            Grapheme::new(text)
        }
        _ => Grapheme::char(c),
    }
}

/// The columns of the row of the grid at `line`, with the cells `sources`,
/// that `range` selects: a wide character is selected whole if one of its
/// halves is.
fn selected_cells(
    range: &SelectionRange,
    line: Line,
    sources: &[TermCell],
    columns: u16,
) -> Columns {
    let mut selected = selection::selected_columns(range, line, columns);
    if selected.is_empty() {
        return selected;
    }
    let flags_at = |column: u16| {
        sources
            .get(usize::from(column))
            .map_or(Flags::empty(), |cell| cell.flags)
    };
    if selected.start > 0 && flags_at(selected.start).contains(Flags::WIDE_CHAR_SPACER) {
        selected.start -= 1;
    }
    if selected.end < columns && flags_at(selected.end - 1).contains(Flags::WIDE_CHAR) {
        selected.end += 1;
    }
    selected
}

fn color(color: ansi::Color) -> Color {
    match color {
        // The 16 named colours are the first 16 of the palette. The rest are
        // the default colours, `Foreground` and `Background`, and others that
        // only the renderer of Alacritty uses (the cursor, the dim ones…),
        // which no sequence gives to a cell.
        ansi::Color::Named(named) => match u8::try_from(named as usize) {
            Ok(index @ 0..16) => Color::Indexed(index),
            _ => Color::Default,
        },
        ansi::Color::Indexed(index) => Color::Indexed(index),
        ansi::Color::Spec(spec) => Color::Rgb(rgb(spec)),
    }
}

fn flags(flags: Flags) -> CellFlags {
    const MAP: [(Flags, CellFlags); 11] = [
        (Flags::BOLD, CellFlags::BOLD),
        (Flags::DIM, CellFlags::DIM),
        (Flags::ITALIC, CellFlags::ITALIC),
        (Flags::UNDERLINE, CellFlags::UNDERLINE),
        (Flags::DOUBLE_UNDERLINE, CellFlags::DOUBLE_UNDERLINE),
        (Flags::UNDERCURL, CellFlags::UNDERCURL),
        (Flags::DOTTED_UNDERLINE, CellFlags::DOTTED_UNDERLINE),
        (Flags::DASHED_UNDERLINE, CellFlags::DASHED_UNDERLINE),
        (Flags::STRIKEOUT, CellFlags::STRIKEOUT),
        (Flags::INVERSE, CellFlags::INVERSE),
        (Flags::HIDDEN, CellFlags::HIDDEN),
    ];
    MAP.iter()
        .filter(|(from, _)| flags.contains(*from))
        .fold(CellFlags::empty(), |all, &(_, to)| all | to)
}

#[cfg(test)]
mod tests;
