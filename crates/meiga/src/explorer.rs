//! The panel of the explorer, as the user sees it and uses it (subphase 5.2,
//! ADR 0038): the entries of a folder, over the left of the terminal, below
//! the path of the folder; the filter of its entries (subphase 5.3, ADR
//! 0039), which searches below the folder too (subphase 5.4, ADR 0040); the
//! keys and the mouse that go through them; and the threads that read the
//! folders and search below them. Where each part goes is
//! `meiga_core::ui::explorer`, which entries it shows and where it goes,
//! `meiga_core::explorer`, and how a name matches the filter,
//! `meiga_core::search`.
//!
//! While it is open, it gets the keys that go down, and all the mouse, as
//! the menu (ADR 0021). ↑ and ↓ move the selection, Page Up and Page Down a
//! page, and Home and End to the first and the last entry; → goes into the
//! folder that is selected; ← and Alt+↑ go up, to the folder where it was,
//! or from a root to This PC, which lists the drives and the distributions
//! of WSL; Ctrl+H shows or hides the hidden entries, until meiga ends; and
//! F5 reads the folder again.
//!
//! Enter takes the shell of the tab to the folder that is selected, and
//! writes the path of a file at its prompt; Shift+Enter takes it to the
//! folder that the panel shows; and Ctrl+Enter, or Ctrl+Shift+Enter, opens
//! a tab there, or in the folder of the file (subphase 5.5, ADR 0041). The
//! panel asks it of its window ([`ExplorerView::take_action`]), which closes
//! it once it did it, or tells it why it cannot ([`ExplorerView::cannot`]):
//! a note at its bottom says it, until the next key or click.
//!
//! The letters, the digits, the signs and the space write the filter, in a
//! text field (ADR 0030) whose caret is always at its end, in a row below
//! the path, while it has letters: the entries that match it, from the best
//! one, selected, with their letters that match in the colour of the
//! highlight and in bold, and how many of them there are. Backspace deletes
//! the last character of the filter, Ctrl+Backspace its last word, and with
//! the filter empty, Backspace goes up, as ←; but one that emptied the
//! filter does not, while it repeats, until it goes up. Ctrl+V and
//! Shift+Insert paste in the filter. Esc deletes the filter, and without one
//! closes the panel. Going to another folder, and closing the panel, delete
//! the filter too.
//!
//! From its first letter, the filter searches below the folder too, but not
//! in This PC: a thread walks the folders below, without the ones to ignore,
//! and filters what it walked with each letter (`meiga_win::walk`). The
//! entries that it finds go among the ones of the folder, by their scores,
//! each with its own folder after its name, dimmer, cut on the left with
//! `…` if it does not fit. While it searches, the count ends with `…`, and
//! with `+` if a limit left out folders below; and with no entry that
//! matches yet, the panel says "Searching…". → goes into a folder found
//! below, and on a file found below, to its folder, selecting it there;
//! Enter and a double click do with them what they do with the entries of
//! the folder. Without letters, the search keeps what it walked for
//! the next ones, until the panel goes to another folder, reads it again,
//! shows or hides the hidden entries, or closes.
//!
//! A click selects an entry, and a double click goes into a folder, and on
//! a file does what Enter does; a
//! click on This PC, on the left of the path, goes there, selecting the
//! drive where it was, and one on a part of the path, to its folder; and
//! the wheel scrolls the entries, as the scroll bar on their right, the one
//! of the terminal. A button that goes down outside it closes it, and does
//! nothing else, but not one on the frame of the window, where Windows
//! handles the mouse.
//!
//! Each folder is read on a thread of its own, which wakes the window up
//! with [`WAKE`]. Meanwhile, the panel shows the folder that it showed, or
//! no entries if it just opened in another one, and after 0.3 seconds,
//! without an animation, the path of the new one and "Reading…". A folder
//! that could not be read shows why, as Windows says it, an empty one,
//! "This folder is empty.", and a filter that no entry matches, "No
//! matching entries." Closed, it keeps its folder, its selection and its
//! scroll, for when it opens again in the same folder. When meiga ends, it
//! waits a second at most for the threads that still read or search (ADR
//! 0036).
//!
//! It only draws what changed: all of it when it opens, closes, or shows
//! other entries; the rows whose selection or highlight changes, This PC or
//! the part of the path that the pointer highlights, and the row of the
//! filter when it or its caret change; and the entries when they scroll, or
//! the search finds more.

use std::mem;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::color::Rgb;
use meiga_core::explorer::path::{self, THIS_PC};
use meiga_core::explorer::{
    Batch, Change, Explorer, Kind, Listing, Progress, Request, Search, Ticket,
};
use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::input::{KeyEvent, own_character};
use meiga_core::mouse::{Button, Clicks, WheelRows, WheelTurns};
use meiga_core::profile::Refused;
use meiga_core::term::History;
use meiga_core::text::{self, CellChar};
use meiga_core::theme::{self, Ui};
use meiga_core::ui::explorer::{Header, Layout, Part, Scroll, wrap};
use meiga_core::ui::field::Field;
use meiga_core::wsl::Distribution;
use meiga_render::{Canvas, Font, FontStyle, Ground};
use meiga_win::folders::{self, Readings};
use meiga_win::walk::Searches;
use meiga_win::window::{CaretSettings, MouseSettings, Waker};

use crate::blink;
use crate::scrollbar::{ScrollBar, Scrolled};

/// The number with which a reading or the search wakes the window up: no
/// tab has it, as theirs start at 1.
pub const WAKE: u64 = 0;

/// The most UTF-16 code units of the filter: as many as the longest name of
/// Windows.
pub const FILTER_LIMIT: usize = 255;

/// How long the panel waits for a folder before it says that it reads it.
const READING: Duration = Duration::from_millis(300);
/// How long meiga waits, when it ends, for the threads that still read or
/// search: one that waits for a folder of the network that does not answer
/// can take longer.
const FINISH: Duration = Duration::from_secs(1);

/// The colours are the ones of the window of the theme ([`Ui`]): the ones
/// of the menus, with icons in the yellow of the palette for the folders, as
/// in the Explorer of Windows, and in the grey of the titles of the tabs for
/// the files, and the letters that match the filter in the accent. The
/// hidden entries, the folders of the entries found below, what the panel
/// says instead of the entries, and how many entries match the filter, are
/// dimmer: their colour this much of the way to the background, out of 255.
const DIM: u8 = 112;

/// The colour of the dimmer text, with the colours `ui`.
pub(crate) const fn dim_text(ui: &Ui) -> Rgb {
    ui.text.mix(ui.surface, DIM)
}

/// The colour of the letters that match the filter in the hidden entries.
const fn dim_match(ui: &Ui) -> Rgb {
    ui.matched.mix(ui.surface, DIM)
}

/// What the panel says instead of the entries.
const READING_TEXT: &str = "Reading…";
const EMPTY_TEXT: &str = "This folder is empty.";
const NO_MATCHES_TEXT: &str = "No matching entries.";
const SEARCHING_TEXT: &str = "Searching…";

/// How many cells go between the name of an entry found below the folder
/// and its own folder.
const FOLDER_GAP: usize = 2;

/// The virtual-key codes of the keys of the panel.
const VK_BACK: u16 = 0x08;
const VK_RETURN: u16 = 0x0d;
const VK_MENU: u16 = 0x12;
const VK_ESCAPE: u16 = 0x1b;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_INSERT: u16 = 0x2d;
const VK_H: u16 = 0x48;
const VK_V: u16 = 0x56;
const VK_F5: u16 = 0x74;

/// An answer of the reader: the listing of the folder of a reading, or why
/// it could not be read; or a part of the answer to a search below a
/// folder.
#[derive(Debug)]
pub enum Answer {
    Listed(Ticket, Result<Listing, String>),
    Found(Batch),
}

/// Who reads the folders that the explorer goes to, and searches below
/// them.
pub trait Reader {
    /// Reads the folder of `request`: its answer comes later.
    fn read(&mut self, request: Request);
    /// Searches below a folder what `search` asks for: the parts of its
    /// answer come later.
    fn search(&mut self, search: &Search);
    /// The last search stops filtering, and keeps what it walked of its
    /// folder for the next filter.
    fn pause(&mut self);
    /// Ends the last search, and drops what it walked.
    fn stop(&mut self);
    /// The answers that came since the last call.
    fn answers(&mut self) -> Vec<Answer>;
    /// Cancels the readings and the searches, and waits `timeout` at most
    /// for them to end. Returns whether they all ended.
    fn finish(&mut self, timeout: Duration) -> bool;
    /// The searches skip the folders of `ignore` from the next one on:
    /// `config.toml` changed (subphase 8.4).
    fn set_ignored(&mut self, ignore: Vec<String>);
}

/// The reader of meiga: a thread for each folder, and one for the search
/// below the folder, which wake the window up with [`WAKE`] when an answer
/// is ready.
pub struct Threads {
    readings: Readings,
    searches: Searches,
    /// The names of the folders that the searches skip.
    ignore: Vec<String>,
    /// The names changed since the last search began walking its folder,
    /// which the next one walks again with them.
    ignore_changed: bool,
    sender: Sender<Answer>,
    receiver: Receiver<Answer>,
    waker: Waker,
}

impl Threads {
    pub fn new(waker: Waker, ignore: Vec<String>) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            readings: Readings::default(),
            searches: Searches::default(),
            ignore,
            ignore_changed: false,
            sender,
            receiver,
            waker,
        }
    }
}

impl Reader for Threads {
    fn read(&mut self, request: Request) {
        let ticket = request.ticket;
        let (sender, waker) = (self.sender.clone(), self.waker.clone());
        let reading = folders::spawn(request, move |ticket, answer| {
            // Once the window is gone, nobody takes it.
            let answer = answer.map_err(|error| failure(&error));
            let _ = sender.send(Answer::Listed(ticket, answer));
            waker.wake(WAKE);
        });
        match reading {
            Ok(reading) => self.readings.push(reading),
            // Without its thread, the folder could not be read.
            Err(error) => {
                let _ = self
                    .sender
                    .send(Answer::Listed(ticket, Err(failure(&error))));
                self.waker.wake(WAKE);
            }
        }
    }

    fn search(&mut self, search: &Search) {
        // A search that walked its folder with the names of before does not
        // filter for this one.
        if mem::take(&mut self.ignore_changed) {
            self.searches.stop();
        }
        let (sender, waker) = (self.sender.clone(), self.waker.clone());
        let searched = self.searches.search(search, &self.ignore, move |batch| {
            let _ = sender.send(Answer::Found(batch));
            waker.wake(WAKE);
        });
        // Without its thread, it found nothing below, and says that there
        // may be more.
        if searched.is_err() {
            let _ = self.sender.send(Answer::Found(Batch {
                ticket: search.ticket,
                found: Vec::new(),
                searched: 0,
                matched: 0,
                progress: Progress::Limited,
            }));
            self.waker.wake(WAKE);
        }
    }

    fn pause(&mut self) {
        self.searches.pause();
    }

    fn stop(&mut self) {
        self.searches.stop();
    }

    fn answers(&mut self) -> Vec<Answer> {
        self.receiver.try_iter().collect()
    }

    fn finish(&mut self, timeout: Duration) -> bool {
        let deadline = Instant::now().checked_add(timeout);
        // Cancelled first, the search ends while it waits for the readings.
        self.searches.stop();
        let read = mem::take(&mut self.readings).finish(timeout);
        let left = deadline.map_or(timeout, |deadline| {
            deadline.saturating_duration_since(Instant::now())
        });
        mem::take(&mut self.searches).finish(left) && read
    }

    fn set_ignored(&mut self, ignore: Vec<String>) {
        if ignore != self.ignore {
            self.ignore = ignore;
            self.ignore_changed = true;
        }
    }
}

/// What the panel says of a folder that could not be read: the message of
/// Windows, without the function that failed nor the number of the error.
fn failure(error: &meiga_win::Error) -> String {
    let Some(error) = error.os_error() else {
        return error.to_string();
    };
    let text = error.to_string();
    match text.rfind(" (os error ") {
        Some(end) => text[..end].to_owned(),
        None => text,
    }
}

/// Where a button went down in the panel, until it goes up: the window
/// captures the mouse meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pressed {
    /// On an entry, which it selected.
    Entry,
    /// On This PC, which goes there if it goes up on it.
    ThisPc,
    /// On a part of the path, which goes to its folder if it goes up on it.
    Crumb(usize),
    /// On the scroll bar.
    Strip,
    /// Elsewhere in the panel, where it does nothing.
    Panel,
}

/// The open panel.
struct Open {
    layout: Layout,
    /// The path that the header shows, and what it shows of it.
    path: String,
    header: Header,
    bar: ScrollBar,
    /// The entry, This PC or the part of the path that the pointer
    /// highlights.
    hovered: Option<Part>,
    pressed: Option<Pressed>,
    clicks: Clicks,
    settings: MouseSettings,
    wheel_rows: WheelRows,
    wheel_pages: WheelTurns,
    /// Where the pointer is in the window, once it moved there since the
    /// panel opened, until it leaves it: what it highlights is worked out
    /// again from there when the entries, the path or the panel change.
    pointer: Option<Point>,
    /// The filter, in a field whose caret is always at its end: only the
    /// keys that write or delete at the end go to it.
    field: Field,
    /// How many entries match the filter, as its row says it: empty while
    /// the entries that the panel shows did not pass the filter.
    count: String,
    /// The settings of the caret of the filter, and its width at the scale
    /// of the window.
    caret: CaretSettings,
    thickness: u32,
    /// When the caret started to blink: at the last key or paste that the
    /// filter took, or when the window got the focus.
    since: Instant,
    /// Whether the last frame showed the caret.
    caret_shown: bool,
    /// Why the panel cannot do what the user asked last, which its note
    /// says, until the next key or click.
    note: Option<Cannot>,
}

/// What the panel takes of Windows: the settings of the mouse, and those of
/// the caret of the filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub mouse: MouseSettings,
    pub caret: CaretSettings,
}

/// What a key that the panel took asks of its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyed {
    /// Nothing.
    Nothing,
    /// The text of the clipboard goes to [`ExplorerView::paste`]: Ctrl+V and
    /// Shift+Insert.
    Paste,
}

/// What the panel asks of the tab whose folder it shows, which takes it
/// with [`ExplorerView::take_action`] (subphase 5.5, ADR 0041).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Take the shell of the tab to this folder: Enter on a folder, and
    /// Shift+Enter, to the one that the panel shows.
    GoTo(String),
    /// Write this path at the prompt of the shell, where its cursor is:
    /// Enter, or a double click, on a file.
    Insert(String),
    /// Open a tab with the profile of the tab in this folder, right after
    /// it: Ctrl+Enter on a folder, or in the folder of a file, and
    /// Ctrl+Shift+Enter in the one that the panel shows.
    NewTab(String),
}

/// Why the panel cannot do what the user asked, which its note says until
/// the next key or click ([`ExplorerView::cannot`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cannot {
    /// Shift+Enter in This PC, which is not a folder.
    ThisPc,
    /// The name of the entry is not valid UTF-16, or its path has a control
    /// character, which the shells read as keys, or one that Windows does
    /// not allow in a name, as `"`, which the folder that a shell gave can
    /// have (ADR 0041); or, for a new tab of WSL, its `--cd` would have one
    /// that `wsl.exe` does not take: a control character, also one that WSL
    /// gives as `U+F001` to `U+F01F`, a quote, or a backslash at the end of
    /// its path of Linux (ADR 0042, [`Refused::Name`]).
    Name,
    /// The program of the tab ended.
    Ended,
    /// meiga does not know where the prompt of the shell is, or how to write
    /// to it: a shell without the shell integration, the bash of Git, or
    /// one in another computer.
    Shell,
    /// The shell runs a command.
    Running,
    /// The shell is not at its prompt yet: it shows it, or a command ended.
    NotReady,
    /// A program uses the alternate screen, as the full-screen ones do.
    FullScreen,
    /// The shell has no path for that one: in WSL, one of the network, of
    /// another distribution, or on a drive that it does not mount; and a new
    /// tab of a `wsl.exe` that runs another distribution than the one of its
    /// bash (ADR 0042).
    Path,
    /// After Ctrl+C, no new prompt came in time.
    NotCleared,
}

impl Cannot {
    /// What the note says.
    pub const fn text(self) -> &'static str {
        match self {
            Self::ThisPc => "This PC is not a folder.",
            Self::Name => "meiga cannot write this name.",
            Self::Ended => "The program of this tab ended.",
            Self::Shell => "meiga does not know the prompt of this shell.",
            Self::Running => "A command is running.",
            Self::NotReady => "The shell is not at its prompt yet.",
            Self::FullScreen => "A full-screen program is running.",
            Self::Path => "This shell has no path for it.",
            Self::NotCleared => "The shell did not cancel its command line.",
        }
    }
}

impl From<Refused> for Cannot {
    /// Why a new tab cannot start in a folder ([`Launch::at`]), as the note
    /// says it: meiga cannot write its name, or the shell has no path for
    /// it (ADR 0042).
    ///
    /// [`Launch::at`]: meiga_core::profile::Launch::at
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Name => Self::Name,
            Refused::Path => Self::Path,
        }
    }
}

/// The entries, as the scroll bar scrolls them: `len` entries in `rows`
/// whole rows, from the top of `scroll`.
struct Rows<'a> {
    scroll: &'a mut Scroll,
    rows: usize,
    len: usize,
}

impl Rows<'_> {
    /// The furthest down that the top can go.
    fn last_top(&self) -> usize {
        self.len.saturating_sub(self.rows)
    }
}

impl Scrolled for Rows<'_> {
    fn history(&self) -> History {
        let last = self.last_top();
        History {
            rows: last,
            offset: last - self.scroll.top().min(last),
        }
    }

    fn rows(&self) -> u16 {
        u16::try_from(self.rows).unwrap_or(u16::MAX)
    }

    fn page(&mut self, up: bool) -> bool {
        let page = isize::try_from(self.rows.max(1)).unwrap_or(isize::MAX);
        let delta = if up { -page } else { page };
        self.scroll.by(delta, self.rows, self.len)
    }

    fn scroll_to(&mut self, offset: usize) {
        // The thumb, dragged while the panel shows no entries, leaves their
        // scroll as it was.
        if self.len == 0 {
            return;
        }
        let top = self.last_top().saturating_sub(offset);
        self.scroll.set(top, self.rows, self.len);
    }
}

/// The explorer of the window, with its panel open or closed.
pub struct ExplorerView {
    explorer: Explorer,
    reader: Box<dyn Reader>,
    open: Option<Open>,
    /// Which entries the rows show: it stays while the panel is closed.
    scroll: Scroll,
    /// When the explorer started to wait for a folder, since the last
    /// answer that it took.
    waiting_since: Option<Instant>,
    /// Whether the panel says that it reads a folder, instead of the
    /// entries: it waited long enough.
    waiting: bool,
    /// Whether the panel opened in another folder than the one that the
    /// explorer shows: until its listing comes, it shows no entries.
    fresh: bool,
    /// Whether the window has the focus: without it, the caret of the filter
    /// is not shown.
    focused: bool,
    /// Whether Backspace emptied the filter and did not go up since: until
    /// it does, it does not go up to the folder above while it repeats.
    spent_back: bool,
    /// The ticket of the search below the folder that the reader filters
    /// for the explorer, if any.
    searching: Option<Ticket>,
    /// Whether the reader keeps a walk of the folders below the folder,
    /// also paused, without a filter.
    walking: bool,
    /// What the panel asks of the tab of its folder, until the window takes
    /// it.
    action: Option<Action>,
    /// The areas that changed since the last frame.
    damage: Vec<Rect>,
    /// The cells of a text, where the letters of the filter go in a name,
    /// and which of its cells they take, kept to avoid an allocation for
    /// each one.
    cells: Vec<CellChar>,
    positions: Vec<usize>,
    marked: Vec<bool>,
    /// The colours of the window, of its theme (ADR 0054).
    ui: Ui,
}

impl ExplorerView {
    /// An explorer whose folders `reader` reads, without the hidden entries,
    /// in the colours of the default theme.
    pub fn new(reader: Box<dyn Reader>) -> Self {
        Self {
            explorer: Explorer::new(false),
            reader,
            open: None,
            scroll: Scroll::default(),
            waiting_since: None,
            waiting: false,
            fresh: false,
            focused: true,
            spent_back: false,
            searching: None,
            walking: false,
            action: None,
            damage: Vec::new(),
            cells: Vec::new(),
            positions: Vec::new(),
            marked: Vec::new(),
            ui: theme::DEFAULT.ui,
        }
    }

    /// The colours of the window are `ui` from now on: the panel, if it is
    /// open, is drawn again.
    pub fn set_ui(&mut self, ui: Ui) {
        if mem::replace(&mut self.ui, ui) != ui
            && let Some(panel) = self.open.as_ref().map(|open| open.layout.panel())
        {
            self.damage(panel);
        }
    }

    /// The searches below a folder skip the folders of `ignore` from the
    /// next one on (subphase 8.4).
    pub fn set_ignored(&mut self, ignore: Vec<String>) {
        self.reader.set_ignored(ignore);
    }

    pub const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether a button went down in the panel and did not go up yet.
    pub fn is_pressed(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.pressed.is_some())
    }

    /// The whole panel, if it is open.
    pub fn panel(&self) -> Option<Rect> {
        self.open.as_ref().map(|open| open.layout.panel())
    }

    /// Whether the panel covers all of `area`.
    pub fn covers(&self, area: Rect) -> bool {
        self.panel().is_some_and(|panel| panel.contains(area))
    }

    /// The distribution of WSL where the shell of the tab of the panel runs,
    /// if it is a bash of WSL (ADR 0042): going to its folders where it
    /// mounts the drives goes to the drives ([`Explorer::set_distribution`]).
    pub fn set_distribution(&mut self, distribution: Option<Distribution>) {
        self.explorer.set_distribution(distribution);
    }

    /// Opens the panel in `folder`, a path of Windows, at `now`, over
    /// `area`, the part of the window below the tab bar, at `dpi`, with text
    /// in cells of `cell` pixels and the mouse as `settings` says. If it
    /// shows that folder already, it reads it again, and keeps its
    /// selection and its scroll; if it goes there already, it waits; and
    /// otherwise, it shows no entries until the ones of that folder come.
    pub fn open(
        &mut self,
        folder: &str,
        area: Rect,
        dpi: u32,
        cell: Size,
        settings: Settings,
        now: Instant,
    ) {
        self.close();
        let folder = path::normalize(folder);
        let shows = self.explorer.folder() == Some(folder.as_str());
        self.fresh = !shows;
        if self.explorer.target() == Some(folder.as_str()) {
            // It shows that folder, or goes there already: it reads it again
            // unless it reads it already.
            if self.explorer.reading().is_none()
                && let Some(request) = self.explorer.refresh()
            {
                self.read(request, now);
            }
        } else if shows {
            // It shows that folder, but goes to another one: it goes back,
            // and keeps its selection and its scroll.
            let selected = self
                .explorer
                .selected_entry()
                .map(|entry| entry.name.to_owned());
            let request = match selected {
                Some(name) => self.explorer.open_at(&folder, &name),
                None => self.explorer.open(&folder),
            };
            self.read(request, now);
        } else {
            self.scroll = Scroll::default();
            let request = self.explorer.open(&folder);
            self.read(request, now);
        }
        // The wait starts with the panel: it says that it reads a folder
        // only after a while, also if it waited for it while it was closed.
        self.waiting = false;
        self.waiting_since = self.explorer.reading().map(|_| now);
        self.spent_back = false;
        let layout = Layout::new(area, dpi, cell, ScrollBar::width_at(dpi));
        self.open = Some(Open {
            layout,
            path: String::new(),
            header: Header::default(),
            bar: ScrollBar::new(dpi, layout.strip()),
            hovered: None,
            pressed: None,
            clicks: Clicks::new(),
            settings: settings.mouse,
            wheel_rows: WheelRows::new(),
            wheel_pages: WheelTurns::new(),
            pointer: None,
            field: Field::new(FILTER_LIMIT),
            count: String::new(),
            caret: settings.caret,
            thickness: blink::thickness(settings.caret, dpi),
            since: now,
            caret_shown: false,
            note: None,
        });
        self.damage(layout.panel());
        self.update_header();
        self.relayout();
        self.reveal();
        self.update_thumb();
    }

    /// Closes the panel, if it is open, without its filter, which ends the
    /// search below its folder: the next frame draws what it covered.
    /// Returns whether it was open.
    pub fn close(&mut self) -> bool {
        match self.open.take() {
            Some(open) => {
                self.explorer.set_filter("");
                self.update_search(false);
                self.spent_back = false;
                self.damage(open.layout.panel());
                true
            }
            None => false,
        }
    }

    /// The part of the window below the tab bar is `area` now, at `dpi`,
    /// with text in cells of `cell` pixels: the panel goes there.
    pub fn place(&mut self, area: Rect, dpi: u32, cell: Size) {
        let Some(open) = &mut self.open else {
            return;
        };
        let old = open.layout.panel();
        open.layout = Layout::new(area, dpi, cell, ScrollBar::width_at(dpi))
            .with_filter(open.layout.is_filtering());
        open.bar.set_dpi(dpi);
        open.bar.set_area(open.layout.strip());
        open.thickness = blink::thickness(open.caret, dpi);
        let new = open.layout.panel();
        self.damage(old);
        self.damage(new);
        self.update_header();
        self.relayout();
        self.reveal();
        self.update_thumb();
        self.rehover();
    }

    /// The settings of Windows are `settings` now.
    pub fn set_settings(&mut self, settings: Settings) {
        if let Some(open) = &mut self.open {
            open.settings = settings.mouse;
            open.caret = settings.caret;
            open.thickness = blink::thickness(settings.caret, open.layout.dpi());
            let row = open.layout.filter();
            self.damage(row);
        }
    }

    /// The window gained or lost the focus, at `now`: with it, the caret of
    /// the filter blinks again from the start; without it, it is not shown.
    /// The keys that were down go up in another window.
    pub fn focus(&mut self, focused: bool, now: Instant) {
        self.spent_back = false;
        if focused == self.focused {
            return;
        }
        self.focused = focused;
        if let Some(open) = &mut self.open {
            open.since = now;
            let row = open.layout.filter();
            self.damage(row);
        }
    }

    /// A key went down or up, at `now`. The ones that go up only matter for
    /// the filter: Backspace, which may go up to the folder above again, and
    /// Alt, which writes the character of the code typed with it on the
    /// numeric keypad.
    pub fn key(&mut self, event: &KeyEvent, now: Instant) -> Keyed {
        if self.open.is_none() {
            return Keyed::Nothing;
        }
        if !event.down {
            if event.key == VK_BACK {
                self.spent_back = false;
            } else if event.key == VK_MENU && event.character != 0 {
                self.edit(event, now);
            }
            return Keyed::Nothing;
        }
        let (alt, ctrl, shift) = (
            event.controls.alt(),
            event.controls.ctrl(),
            event.controls.shift(),
        );
        self.clear_note();
        // A character that is not of its key goes to the filter: the one of
        // a dead key that does not join with Backspace, Enter, Tab or Esc,
        // which Windows writes with them. The key comes next, with its own
        // character.
        if event.character != 0 && !own_character(event.key, event.character) {
            self.edit(event, now);
            return Keyed::Nothing;
        }
        let page = self.page();
        let filtered = self
            .open
            .as_ref()
            .is_some_and(|open| !open.field.text().is_empty());
        match event.key {
            VK_ESCAPE if filtered => {
                if let Some(open) = &mut self.open {
                    open.field.set_text("");
                }
                self.filter_edited(now);
            }
            VK_ESCAPE => {
                self.close();
            }
            VK_UP if alt => self.go_up(now),
            VK_UP => self.select_by(-1),
            VK_DOWN => self.select_by(1),
            VK_PRIOR => self.select_by(-page),
            VK_NEXT => self.select_by(page),
            VK_HOME => self.select_with(Explorer::select_first),
            VK_END => self.select_with(Explorer::select_last),
            VK_RIGHT => self.enter(now),
            // Not with Alt, nor with AltGr, which is Ctrl+Alt for Windows:
            // then it does nothing, as the filter does not take Enter.
            VK_RETURN if !alt => self.accept(ctrl, shift),
            // Alt+Backspace and Alt+Shift+Backspace, which undo and redo in
            // a text field, do nothing with the filter, which has no
            // history, as Ctrl+Z.
            VK_BACK if filtered && alt => {}
            VK_BACK if filtered => {
                self.edit(event, now);
                self.spent_back = self
                    .open
                    .as_ref()
                    .is_some_and(|open| open.field.text().is_empty());
            }
            VK_LEFT => self.go_up(now),
            VK_BACK if !self.spent_back => self.go_up(now),
            // The one that emptied the filter, while it repeats.
            VK_BACK => {}
            VK_H if ctrl && !alt => self.toggle_hidden(),
            VK_F5 => self.refresh(now),
            VK_V if ctrl && !alt => return Keyed::Paste,
            VK_INSERT if shift && !ctrl && !alt => return Keyed::Paste,
            // The keys that write a character, also with AltGr, which is
            // Ctrl+Alt for Windows; the field leaves out the control
            // characters, and the ones with Alt alone.
            _ if event.character != 0 && (!ctrl || alt) => self.edit(event, now),
            _ => {}
        }
        self.relayout();
        self.update_thumb();
        Keyed::Nothing
    }

    /// Pastes `text`, the text of the clipboard, at the end of the filter,
    /// at `now`: in a line, as much as fits.
    pub fn paste(&mut self, text: &str, now: Instant) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.field.paste(text);
        self.filter_edited(now);
    }

    /// Takes what the panel asks of the tab of its folder, if a key or a
    /// double click asked something since it was last taken.
    pub fn take_action(&mut self) -> Option<Action> {
        self.action.take()
    }

    /// Says in the note, at the bottom of the panel, why it cannot do what
    /// the user asked, until the next key or click.
    pub fn cannot(&mut self, why: Cannot) {
        if let Some(open) = &mut self.open {
            open.note = Some(why);
            self.relayout();
            self.reveal();
            self.update_thumb();
        }
    }

    /// The pointer moved to `at`, in the window, at `now`: it highlights
    /// the entry or the part of the path under it, or drags the thumb of
    /// the scroll bar. Returns whether it is its first move since the panel
    /// opened, or since it left the window, whose leave the window has to
    /// follow then.
    pub fn moved(&mut self, at: Point, now: Instant) -> bool {
        let part = self.part_at(at);
        let len = self.shown_len();
        let Self {
            open: Some(open),
            scroll,
            damage,
            ..
        } = self
        else {
            return false;
        };
        let entered = open.pointer.replace(at).is_none();
        if open.pressed == Some(Pressed::Strip) {
            let top = scroll.top();
            let rows = open.layout.rows();
            open.bar.drag(at, &mut Rows { scroll, rows, len }, now);
            if scroll.top() != top {
                push_damage(damage, open.layout.list());
            }
        } else {
            open.bar.hover(part == Part::Strip);
            let hovered = highlighted(part, open.pressed);
            self.hover(hovered);
        }
        self.update_thumb();
        entered
    }

    /// The pointer left the window.
    pub fn left(&mut self) {
        if let Some(open) = &mut self.open {
            open.pointer = None;
            open.bar.hover(false);
        }
        self.hover(None);
        self.update_thumb();
    }

    /// `button` went down at `at`, at `now`: outside the panel, it closes
    /// it; in it, it takes the note away, and the left button selects an
    /// entry, and with a double click goes into it if it is a folder, or
    /// writes its path if it is a file, presses a part of the path, or the
    /// scroll bar.
    pub fn down(&mut self, button: Button, at: Point, now: Instant) {
        let part = self.part_at(at);
        if part == Part::Outside {
            self.close();
            return;
        }
        self.clear_note();
        let Some(open) = &mut self.open else {
            return;
        };
        if open.pressed.is_some() || button != Button::Left {
            return;
        }
        let count = open.clicks.press(button, at, now, &open.settings.clicks);
        // A double click goes into the entry that its first click selected:
        // that click may have scrolled it into view, and put another entry,
        // or none, under the pointer.
        let double = count == 2 && open.layout.list().contains_point(at);
        if !matches!(part, Part::Entry(_)) {
            open.clicks.reset();
        }
        let pressed = match part {
            _ if double => {
                self.open_entry(now);
                Pressed::Entry
            }
            Part::Entry(index) => {
                self.select_with(|explorer| explorer.select(index));
                Pressed::Entry
            }
            Part::ThisPc => Pressed::ThisPc,
            Part::Crumb(index) => Pressed::Crumb(index),
            Part::Strip => {
                self.press_strip(at, now);
                Pressed::Strip
            }
            Part::Panel | Part::Outside => Pressed::Panel,
        };
        if let Some(open) = &mut self.open {
            open.pressed = Some(pressed);
        }
        self.hover(highlighted(part, Some(pressed)));
        // This PC, or the part of the path, looks pressed now, also if it was
        // highlighted.
        match pressed {
            Pressed::ThisPc => self.damage_part(Part::ThisPc),
            Pressed::Crumb(index) => self.damage_part(Part::Crumb(index)),
            _ => {}
        }
        // A double click may have gone into a folder, without the filter.
        self.relayout();
        self.update_thumb();
    }

    /// `button` went up at `at`, at `now`: after a press on This PC or on a
    /// part of the path, it goes to its folder if it goes up on it.
    pub fn up(&mut self, button: Button, at: Point, now: Instant) {
        let part = self.part_at(at);
        let Some(open) = &mut self.open else {
            return;
        };
        if button != Button::Left {
            return;
        }
        let Some(pressed) = open.pressed.take() else {
            return;
        };
        if pressed == Pressed::Strip {
            open.bar.release();
            open.bar.hover(part == Part::Strip);
        }
        match pressed {
            Pressed::ThisPc => {
                self.damage_part(Part::ThisPc);
                if part == Part::ThisPc {
                    self.go_to_this_pc(now);
                }
            }
            Pressed::Crumb(index) => {
                self.damage_part(Part::Crumb(index));
                if part == Part::Crumb(index) {
                    self.go_to_crumb(index, now);
                }
            }
            _ => {}
        }
        // Without the filter, if it went to another folder; and the pointer
        // highlights again what is under it, in the path that the header may
        // show now.
        self.relayout();
        let part = self.part_at(at);
        self.hover(highlighted(part, None));
        self.update_thumb();
    }

    /// The wheel turned `delta` 120ths of a notch, forward when positive,
    /// with the pointer at `at`: on the panel, it scrolls its entries, the
    /// lines that Windows says, or by pages.
    pub fn wheel(&mut self, at: Point, delta: i16, horizontal: bool) {
        let Some(open) = &mut self.open else {
            return;
        };
        if horizontal || !open.layout.panel().contains_point(at) {
            return;
        }
        let rows = open.layout.rows();
        let lines = match open.settings.wheel_lines {
            Some(lines) => open.wheel_rows.add(delta, lines),
            None => open
                .wheel_pages
                .add(delta, false)
                .saturating_mul(i32::try_from(rows.max(1)).unwrap_or(i32::MAX)),
        };
        // Forward goes up.
        self.scroll_by(-isize::try_from(lines).unwrap_or(0));
        self.update_thumb();
    }

    /// The window no longer gets all the events of the mouse: the press is
    /// taken back.
    pub fn capture_lost(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.bar.release();
        match open.pressed.take() {
            Some(Pressed::ThisPc) => self.damage_part(Part::ThisPc),
            Some(Pressed::Crumb(index)) => self.damage_part(Part::Crumb(index)),
            _ => {}
        }
        self.rehover();
        self.update_thumb();
    }

    /// A reading or the search woke the window up: the explorer takes the
    /// answers that came. Returns whether a frame has to show them.
    pub fn woke(&mut self) -> bool {
        let selected = self.explorer.selected();
        let progress = self.explorer.progress();
        let (mut listed, mut found, mut counted) = (false, false, false);
        for answer in self.reader.answers() {
            match answer {
                Answer::Listed(ticket, answer) => {
                    let before = self.explorer.folder().map(str::to_owned);
                    if !self.explorer.listed(ticket, answer) {
                        continue;
                    }
                    listed = true;
                    self.fresh = false;
                    // A folder that it did not show starts at its first
                    // entries.
                    if self.explorer.folder() != before.as_deref() {
                        self.scroll = Scroll::default();
                    }
                }
                Answer::Found(batch) => match self.explorer.found(batch) {
                    Change::Entries => found = true,
                    Change::Counts => counted = true,
                    Change::Nothing => {}
                },
            }
        }
        if listed {
            if self.explorer.reading().is_none() {
                self.waiting_since = None;
                self.waiting = false;
            }
            // Another listing, another search, or none.
            self.update_search(false);
            if let Some(panel) = self.panel() {
                self.damage(panel);
            }
            self.update_header();
        } else if !found && !counted {
            return false;
        } else if let Some(open) = &self.open
            && (found || (self.explorer.is_empty() && self.explorer.progress() != progress))
        {
            // The entries found below, or the message that says that it
            // searches, which the end of the search changes; the counts go
            // in the row of the filter, which `relayout` follows.
            let list = open.layout.list();
            self.damage(list);
        }
        self.relayout();
        // Among the ones found below, the selection scrolls into view only
        // if it goes to another place: not while the wheel or the scroll
        // bar took it out of view.
        if listed || self.explorer.selected() != selected {
            self.reveal();
        }
        self.update_thumb();
        self.rehover();
        self.is_open()
    }

    /// Brings the panel up to date at `now`: its header is made again if the
    /// table of clusters was emptied, it says that it reads a folder once it
    /// waited long enough, the scroll bar goes on by pages while its button
    /// stays down outside its thumb, the thumb follows the entries, and the
    /// caret of the filter blinks. Returns when to come back.
    pub fn update(&mut self, now: Instant) -> Option<Instant> {
        let mut next = None;
        // The table of clusters was emptied before this frame: the cells of
        // the header name clusters that it no longer has.
        if self
            .open
            .as_ref()
            .is_some_and(|open| open.header.generation != text::clusters_generation())
        {
            self.update_header();
        }
        if let Some(since) = self.waiting_since
            && !self.waiting
        {
            let due = since.checked_add(READING).unwrap_or(since);
            if now >= due {
                self.waiting = true;
                if let Some(panel) = self.panel() {
                    self.damage(panel);
                }
                self.update_header();
            } else {
                next = Some(due);
            }
        }
        let len = self.shown_len();
        let Self {
            open: Some(open),
            scroll,
            damage,
            ..
        } = self
        else {
            return next;
        };
        let top = scroll.top();
        let rows = open.layout.rows();
        let repeat = open.bar.tick(&mut Rows { scroll, rows, len }, now);
        if scroll.top() != top {
            push_damage(damage, open.layout.list());
        }
        self.update_thumb();
        let caret = self.update_caret(now);
        next.into_iter().chain(repeat).chain(caret).min()
    }

    /// Whether some area changed since the last frame.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty()
    }

    /// Whether a frame has to come: an area changed, or the open panel
    /// waits for a folder, and the frame says when to tell that it reads it.
    pub fn wants_frame(&self) -> bool {
        self.has_damage() || (self.is_open() && self.waiting_since.is_some() && !self.waiting)
    }

    /// Gives `damage` the areas that changed since the last frame.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        for area in self.damage.drain(..) {
            damage(area);
        }
    }

    /// Draws the part of the panel that is inside the clip of `canvas`,
    /// with `font`, if it is open.
    pub fn draw(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        let Self {
            explorer,
            open,
            scroll,
            waiting,
            fresh,
            cells,
            positions,
            marked,
            ui,
            ..
        } = self;
        let ui = &*ui;
        let Some(open) = open else {
            return;
        };
        let layout = &open.layout;
        if !canvas.clip().intersects(layout.panel()) {
            return;
        }
        let panel = layout.panel();
        let border = layout.border();
        canvas.fill(
            Rect {
                right: border.left,
                ..panel
            },
            ui.surface,
        );
        canvas.fill(border, ui.border);
        draw_header(canvas, font, open, cells, ui);
        canvas.fill(layout.line(), ui.line);
        if layout.is_filtering() {
            draw_filter(canvas, font, open, cells, ui);
            canvas.fill(layout.filter_line(), ui.line);
        }
        if let Some(why) = open.note {
            draw_note(canvas, font, layout, why, cells, ui);
        }
        let message = if *waiting {
            Some(READING_TEXT)
        } else if *fresh {
            // Nothing yet of the folder where it opened.
            return open.bar.draw(canvas, Ground::Flat(ui.surface), ui);
        } else if let Some(failure) = explorer.failure() {
            Some(failure)
        } else if explorer.listing().is_some() && explorer.total() == 0 {
            Some(EMPTY_TEXT)
        } else if explorer.listing().is_some() && explorer.is_empty() {
            // Until the search below the folder ends, something may match.
            if explorer.progress() == Some(Progress::Searching) {
                Some(SEARCHING_TEXT)
            } else {
                Some(NO_MATCHES_TEXT)
            }
        } else {
            None
        };
        if let Some(message) = message {
            draw_message(canvas, font, layout, message, cells, ui);
        } else {
            let this_pc = explorer.folder() == Some(THIS_PC);
            let columns = layout.name_columns();
            for place in 0..layout.drawn_rows() {
                let index = scroll.top() + place;
                let row = layout.row(place).intersection(layout.list());
                if index >= explorer.len() {
                    break;
                }
                if !canvas.clip().intersects(row) {
                    continue;
                }
                let filtered = explorer.positions(index, positions);
                let Some(entry) = explorer.get(index) else {
                    break;
                };
                let background = if explorer.selected() == Some(index) {
                    ui.selected
                } else if open.hovered == Some(Part::Entry(index)) {
                    ui.highlight
                } else {
                    ui.surface
                };
                let mut canvas = canvas.clipped(row);
                canvas.fill(row, background);
                draw_icon(
                    &mut canvas,
                    layout.icon(place),
                    entry.kind,
                    this_pc,
                    background,
                    ui,
                );
                let room = layout.name(place);
                text::fit(entry.name, columns, cells);
                // The cells of the letters that match the filter: all but
                // the ellipsis of a name that does not fit.
                marked.clear();
                if filtered {
                    let cut = usize::from(text::width(entry.name) > columns);
                    marked.extend(
                        text::offsets(entry.name)
                            .take(cells.len().saturating_sub(cut))
                            .map(|offset| positions.binary_search(&offset).is_ok()),
                    );
                }
                let (color, highlight) = if entry.kind.hidden {
                    (dim_text(ui), dim_match(ui))
                } else {
                    (ui.text, ui.matched)
                };
                draw_marked(
                    &mut canvas,
                    font,
                    room,
                    cells,
                    marked,
                    [color, highlight],
                    background,
                );
                // The folder of an entry found below, dimmer, after its name:
                // as much of its end as fits, the part nearest to it.
                let used = cells.len() + FOLDER_GAP;
                if !entry.folder.is_empty() && used < columns {
                    text::fit_end(entry.folder, columns - used, cells);
                    let left = i64::from(room.left) + used as i64 * i64::from(layout.cell().width);
                    let folder = Rect {
                        left: i32::try_from(left).unwrap_or(room.right),
                        ..room
                    };
                    draw_text(&mut canvas, font, folder, cells, dim_text(ui), background);
                }
            }
        }
        open.bar.draw(canvas, Ground::Flat(ui.surface), ui);
    }

    /// Cancels the readings and the search, and waits a second at most for
    /// their threads: meiga ends. Returns whether they all ended.
    pub fn finish(&mut self) -> bool {
        self.reader.finish(FINISH)
    }

    /// How many entries the rows show: none while the panel says that it
    /// reads a folder, or waits for the first one since it opened.
    fn shown_len(&self) -> usize {
        if self.hides_entries() {
            0
        } else {
            self.explorer.len()
        }
    }

    /// Whether the panel shows no entries: it says that it reads a folder,
    /// or waits for the first one since it opened.
    const fn hides_entries(&self) -> bool {
        self.waiting || self.fresh
    }

    /// The entries of a page: the whole rows, but one, that stays in view.
    fn page(&self) -> isize {
        let rows = self.open.as_ref().map_or(1, |open| open.layout.rows());
        isize::try_from(rows.saturating_sub(1).max(1)).unwrap_or(1)
    }

    /// What is at `at`, in the window.
    fn part_at(&self, at: Point) -> Part {
        let Some(open) = &self.open else {
            return Part::Outside;
        };
        open.layout
            .part_at(at, &open.header, self.scroll.top(), self.shown_len())
    }

    /// Asks `reader` for the folder of `request`, at `now`: the panel says
    /// that it reads it if it waits too long, counting from the first
    /// request since the last answer. While it shows no entries, its header
    /// follows the folder that it goes to. The search below a folder that it
    /// leaves ends, and so does the walk that a search without letters
    /// kept; one with letters goes on until the new listing comes.
    fn read(&mut self, request: Request, now: Instant) {
        self.waiting_since.get_or_insert(now);
        self.reader.read(request);
        self.update_search(false);
        self.update_header();
    }

    /// The reader searches below the folder what the explorer asks for, if
    /// it asks for another search. Without one, the last one ends, and what
    /// it walked with it; or if `keep`, as when the filter loses its last
    /// letter, it only stops filtering, and keeps what it walked for the
    /// next letters.
    fn update_search(&mut self, keep: bool) {
        match self.explorer.search() {
            Some(search) => {
                if self.searching != Some(search.ticket) {
                    self.searching = Some(search.ticket);
                    self.walking = true;
                    self.reader.search(search);
                }
            }
            None if keep => {
                if self.searching.take().is_some() {
                    self.reader.pause();
                }
            }
            None => {
                self.searching = None;
                if mem::take(&mut self.walking) {
                    self.reader.stop();
                }
            }
        }
    }

    /// The left button went down at `at`, at `now`, on the scroll bar.
    fn press_strip(&mut self, at: Point, now: Instant) {
        let len = self.shown_len();
        let Self {
            open: Some(open),
            scroll,
            damage,
            ..
        } = self
        else {
            return;
        };
        let top = scroll.top();
        let rows = open.layout.rows();
        open.bar.press(at, &mut Rows { scroll, rows, len }, now);
        if scroll.top() != top {
            push_damage(damage, open.layout.list());
        }
    }

    /// The thumb of the scroll bar follows the entries, and how it looks
    /// the pointer: it is drawn again if it changed.
    fn update_thumb(&mut self) {
        let len = self.shown_len();
        let Self {
            open: Some(open),
            scroll,
            damage,
            ..
        } = self
        else {
            return;
        };
        let rows = open.layout.rows();
        let history = Rows { scroll, rows, len }.history();
        if let Some(area) = open
            .bar
            .update(history, u16::try_from(rows).unwrap_or(u16::MAX))
        {
            push_damage(damage, area);
        }
    }

    /// Moves the selection `delta` entries down, or up.
    fn select_by(&mut self, delta: isize) {
        self.select_with(|explorer| explorer.select_by(delta));
    }

    /// Gives `event` to the field of the filter, at `now`.
    fn edit(&mut self, event: &KeyEvent, now: Instant) {
        if let Some(open) = &mut self.open {
            open.field.key(event);
        }
        self.filter_edited(now);
    }

    /// The field of the filter may have changed, at `now`: if it did, its
    /// caret blinks again from the start, and its row is drawn again; if
    /// its text changed, the explorer filters its entries with it, and the
    /// selected one comes into view, and the search below the folder
    /// follows it; and the row of the filter, its count and the scroll bar
    /// follow, also after a key that goes up, as Alt with the character of
    /// its code.
    fn filter_edited(&mut self, now: Instant) {
        let Some(open) = &mut self.open else {
            return;
        };
        let changes = open.field.take_changes();
        if !changes.shown && !changes.text {
            return;
        }
        open.since = now;
        push_damage(&mut self.damage, open.layout.filter());
        if changes.text {
            if self.explorer.set_filter(open.field.text()) {
                push_damage(&mut self.damage, open.layout.list());
                self.reveal();
            }
            self.update_search(true);
        }
        self.relayout();
        self.update_thumb();
    }

    /// Brings the row of the filter, and the note, up to date: the field
    /// follows the filter of the explorer, which going to another folder
    /// deletes; the row is there while the filter has letters, with the
    /// rows of the entries below it; and it says how many entries match the
    /// filter, if the ones that it shows passed it, with `…` while the
    /// search below the folder goes on, and `+` if a limit stopped it. The
    /// note, at the bottom, has the lines of its text.
    fn relayout(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        if open.field.text() != self.explorer.filter() {
            open.field.set_text(self.explorer.filter());
        }
        let filtering = !open.field.text().is_empty();
        let note_lines = open.note.map_or(0, |why| {
            wrap(why.text(), open.layout.note_columns()).len().max(1)
        });
        let moved =
            open.layout.is_filtering() != filtering || open.layout.note_lines() != note_lines;
        if moved {
            open.layout = open.layout.with_filter(filtering).with_note(note_lines);
            open.bar.set_area(open.layout.strip());
            push_damage(&mut self.damage, open.layout.panel());
        }
        // While it searches below the folder, the count goes on; and a limit
        // may have left out more.
        let more = match self.explorer.progress() {
            Some(Progress::Searching) => "…",
            Some(Progress::Limited) => "+",
            Some(Progress::Done) | None => "",
        };
        let count = self
            .explorer
            .filtered()
            .map_or_else(String::new, |(matching, total)| {
                format!("{matching} of {total}{more}")
            });
        if count != open.count {
            open.count = count;
            push_damage(&mut self.damage, open.layout.filter());
        }
        // The count, and a cell between it and the filter.
        let used = match open.count.as_str() {
            "" => 0,
            count => text::width(count) + 1,
        };
        open.field
            .set_columns(open.layout.filter_columns().saturating_sub(used));
        if open.field.take_changes().shown {
            push_damage(&mut self.damage, open.layout.filter());
        }
        if moved {
            self.reveal();
            self.update_thumb();
            self.rehover();
        }
    }

    /// The caret of the filter blinks at `now`, while the filter has
    /// letters and the window has the focus: its row is drawn again when it
    /// shows or hides. Returns when it changes next.
    fn update_caret(&mut self, now: Instant) -> Option<Instant> {
        let open = self.open.as_mut()?;
        let filtering = open.layout.is_filtering();
        let (shown, next) = if filtering {
            blink::phase(&open.caret, self.focused, open.since, now)
        } else {
            (false, None)
        };
        let shown = shown && filtering && self.focused;
        if shown != open.caret_shown {
            open.caret_shown = shown;
            push_damage(&mut self.damage, open.layout.filter());
        }
        next
    }

    /// Moves the selection with `select`, unless the panel shows no
    /// entries: the rows that change are drawn again, and the selected
    /// entry comes into view.
    fn select_with(&mut self, select: impl FnOnce(&mut Explorer) -> bool) {
        if self.hides_entries() {
            return;
        }
        let old = self.explorer.selected();
        if select(&mut self.explorer) {
            let new = self.explorer.selected();
            for index in [old, new].into_iter().flatten() {
                self.damage_part(Part::Entry(index));
            }
            self.reveal();
        }
    }

    /// Goes into the folder that is selected, unless the panel shows no
    /// entries: it would be one that it does not show.
    fn enter(&mut self, now: Instant) {
        if self.hides_entries() {
            return;
        }
        if let Some(request) = self.explorer.enter() {
            self.read(request, now);
        }
    }

    /// Asks the tab of the folder for what Enter does (subphase 5.5), unless
    /// the panel shows no entries, while it reads a folder, which is not
    /// sure yet: with Shift, on the folder that the panel shows, also one
    /// that it could not read, and otherwise on the entry that is selected.
    /// On a folder, it takes the shell of the tab there, and on a file it
    /// writes its path at its prompt; with Ctrl, it opens a tab in the
    /// folder, or in the one of the file. This PC is not a folder, and the
    /// path of a name that is not valid UTF-16 cannot be written: the note
    /// says it.
    fn accept(&mut self, new_tab: bool, shown: bool) {
        if self.hides_entries() {
            return;
        }
        let action = if shown {
            match self.explorer.folder() {
                None => return,
                Some(THIS_PC) => return self.cannot(Cannot::ThisPc),
                Some(folder) if new_tab => Action::NewTab(folder.to_owned()),
                Some(folder) => Action::GoTo(folder.to_owned()),
            }
        } else {
            let Some(folder) = self
                .explorer
                .selected_entry()
                .map(|entry| entry.kind.folder)
            else {
                return;
            };
            let Some(path) = self.explorer.selected_path() else {
                return self.cannot(Cannot::Name);
            };
            match (folder, new_tab) {
                (true, false) => Action::GoTo(path),
                (true, true) => Action::NewTab(path),
                (false, false) => Action::Insert(path),
                (false, true) => match path::parent(&path) {
                    Some((parent, _)) => Action::NewTab(parent.to_owned()),
                    None => return,
                },
            }
        };
        self.action = Some(action);
    }

    /// What a double click does on the entry that is selected, as in the
    /// Explorer: it goes into a folder, as →, and writes the path of a file
    /// at the prompt, as Enter.
    fn open_entry(&mut self, now: Instant) {
        let file = self
            .explorer
            .selected_entry()
            .is_some_and(|entry| !entry.kind.folder);
        if file {
            self.accept(false, false);
        } else {
            self.enter(now);
        }
    }

    /// Takes the note away, if the panel has one.
    fn clear_note(&mut self) {
        if let Some(open) = &mut self.open
            && open.note.take().is_some()
        {
            self.relayout();
            self.update_thumb();
        }
    }

    /// Goes up, to the folder where it is, or to This PC.
    fn go_up(&mut self, now: Instant) {
        if let Some(request) = self.explorer.parent() {
            self.read(request, now);
        }
    }

    /// Reads the folder again.
    fn refresh(&mut self, now: Instant) {
        if let Some(request) = self.explorer.refresh() {
            self.read(request, now);
        }
    }

    /// Goes to This PC, selecting there the drive where it was.
    fn go_to_this_pc(&mut self, now: Instant) {
        if let Some(request) = self.explorer.this_pc() {
            self.read(request, now);
        }
    }

    /// Goes to the folder of the part of the path at `index`, selecting the
    /// folder after it on the path. The last part is the folder that the
    /// header shows: it goes nowhere.
    fn go_to_crumb(&mut self, index: usize, now: Instant) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(crumb) = open.header.crumbs.get(index) else {
            return;
        };
        let (folder, rest) = open.path.split_at(crumb.folder);
        let Some(name) = rest
            .trim_start_matches('\\')
            .split('\\')
            .next()
            .filter(|name| !name.is_empty())
        else {
            return;
        };
        let request = self.explorer.open_at(folder, name);
        self.read(request, now);
    }

    /// Shows the hidden entries, or hides them: the search below the folder
    /// walks it again with them, or without them.
    fn toggle_hidden(&mut self) {
        let show = !self.explorer.show_hidden();
        let progress = self.explorer.progress();
        let changed = self.explorer.set_show_hidden(show);
        self.update_search(false);
        // Without entries, the message says whether it searches again.
        let searching = self.explorer.is_empty() && self.explorer.progress() != progress;
        if (changed || searching)
            && let Some(open) = &self.open
        {
            let list = open.layout.list();
            self.damage(list);
            self.reveal();
        }
    }

    /// Scrolls the entries `delta` rows down, or up, unless the panel shows
    /// none: their scroll stays for when it shows them again. The pointer
    /// highlights the entry that comes under it.
    fn scroll_by(&mut self, delta: isize) {
        if self.hides_entries() {
            return;
        }
        let len = self.shown_len();
        let Some(open) = &self.open else {
            return;
        };
        if self.scroll.by(delta, open.layout.rows(), len) {
            let list = open.layout.list();
            self.damage(list);
            self.rehover();
        }
    }

    /// Scrolls as little as it takes for the selected entry to be in a
    /// whole row, and keeps the rows inside the entries; unless the panel
    /// shows none, whose scroll stays. The pointer highlights the entry that
    /// comes under it.
    fn reveal(&mut self) {
        if self.hides_entries() {
            return;
        }
        let len = self.shown_len();
        let Some(open) = &self.open else {
            return;
        };
        let rows = open.layout.rows();
        let moved = self.scroll.set(self.scroll.top(), rows, len);
        let revealed = self
            .explorer
            .selected()
            .is_some_and(|selected| self.scroll.reveal(selected, rows, len));
        if moved || revealed {
            let list = open.layout.list();
            self.damage(list);
            self.rehover();
        }
    }

    /// The header shows the folder that the panel shows or, while it shows
    /// no entries, the one that it goes to: it is drawn again if that, or
    /// its room, changed.
    fn update_header(&mut self) {
        let shown = if self.hides_entries() {
            None
        } else {
            self.explorer.folder()
        };
        let path = shown.or(self.explorer.target()).unwrap_or_default();
        let Some(open) = &mut self.open else {
            return;
        };
        let header = Header::new(path, open.layout.header_columns());
        if open.path == path && open.header == header {
            return;
        }
        // A part of the path that is pressed stays so where its folder is in
        // the new header, if it is there: the button that goes up on it goes
        // to that folder, and nowhere else. This PC stays pressed while it
        // goes somewhere.
        match open.pressed {
            Some(Pressed::Crumb(index)) => {
                let folder = open
                    .header
                    .crumbs
                    .get(index)
                    .and_then(|crumb| open.path.get(..crumb.folder));
                let moved = folder.and_then(|folder| {
                    header
                        .crumbs
                        .iter()
                        .position(|crumb| path.get(..crumb.folder) == Some(folder))
                });
                open.pressed = Some(moved.map_or(Pressed::Panel, Pressed::Crumb));
            }
            Some(Pressed::ThisPc) if !header.this_pc => open.pressed = Some(Pressed::Panel),
            _ => {}
        }
        open.path = path.to_owned();
        open.header = header;
        let area = open.layout.header();
        self.damage(area);
        self.rehover();
    }

    /// The pointer highlights again what is under it, if it is in the
    /// window: the entries, the path or the panel changed.
    fn rehover(&mut self) {
        let hovered = self.open.as_ref().and_then(|open| {
            let at = open.pointer?;
            highlighted(self.part_at(at), open.pressed)
        });
        self.hover(hovered);
    }

    /// The pointer highlights `hovered` now, an entry or a part of the
    /// path, or nothing: both are drawn again.
    fn hover(&mut self, hovered: Option<Part>) {
        let Some(open) = &mut self.open else {
            return;
        };
        let old = mem::replace(&mut open.hovered, hovered);
        if old != hovered {
            for part in [old, hovered].into_iter().flatten() {
                self.damage_part(part);
            }
        }
    }

    /// The row of an entry, or the highlight of a part of the path, changed:
    /// the next frame draws it, if it is in view.
    fn damage_part(&mut self, part: Part) {
        let Some(open) = &self.open else {
            return;
        };
        let area = match part {
            Part::Entry(index) => {
                let Some(place) = index.checked_sub(self.scroll.top()) else {
                    return;
                };
                if place >= open.layout.drawn_rows() {
                    return;
                }
                open.layout.row(place).intersection(open.layout.list())
            }
            Part::ThisPc => open.layout.this_pc_highlight(),
            Part::Crumb(index) => match open.header.crumbs.get(index) {
                Some(crumb) => open.layout.crumb(crumb),
                None => return,
            },
            _ => return,
        };
        self.damage(area);
    }

    /// `area` changed: the next frame draws it, unless it draws an area
    /// around it already.
    fn damage(&mut self, area: Rect) {
        push_damage(&mut self.damage, area);
    }
}

impl Drop for ExplorerView {
    fn drop(&mut self) {
        self.finish();
    }
}

/// What the pointer on `part` highlights while `pressed` is down: an entry,
/// This PC or a part of the path while no button is down; and while one is,
/// only This PC or the part of the path that it pressed, which looks so only
/// while the pointer is on it, as the buttons of the bar.
fn highlighted(part: Part, pressed: Option<Pressed>) -> Option<Part> {
    match (part, pressed) {
        (Part::Entry(_) | Part::ThisPc | Part::Crumb(_), None)
        | (Part::ThisPc, Some(Pressed::ThisPc)) => Some(part),
        (Part::Crumb(index), Some(Pressed::Crumb(pressed))) if index == pressed => Some(part),
        _ => None,
    }
}

/// Adds `area` to `damage`, unless an area there has it already, without
/// the ones that it has.
pub(crate) fn push_damage(damage: &mut Vec<Rect>, area: Rect) {
    if area.is_empty() || damage.iter().any(|other| other.contains(area)) {
        return;
    }
    damage.retain(|other| !area.contains(*other));
    damage.push(area);
}

/// Draws the header of `open`: This PC, and the path, with This PC or the
/// part of the path that the pointer highlights or presses.
fn draw_header(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    open: &Open,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    let layout = &open.layout;
    let this_pc = match (open.hovered, open.pressed) {
        (Some(Part::ThisPc), Some(Pressed::ThisPc)) => ui.pressed,
        (Some(Part::ThisPc), None) => ui.highlight,
        _ => ui.surface,
    };
    if this_pc != ui.surface {
        canvas.fill(layout.this_pc_highlight(), this_pc);
    }
    draw_icon(canvas, layout.this_pc(), Kind::default(), true, this_pc, ui);
    let room = layout.header_text();
    let highlighted = match (open.hovered, open.pressed) {
        (Some(Part::Crumb(index)), Some(Pressed::Crumb(pressed))) if index == pressed => {
            Some((index, ui.pressed))
        }
        (Some(Part::Crumb(index)), None) => Some((index, ui.highlight)),
        _ => None,
    };
    let crumb =
        highlighted.and_then(|(index, color)| Some((open.header.crumbs.get(index)?, color)));
    cells.clear();
    cells.extend_from_slice(&open.header.cells);
    draw_text(canvas, font, room, cells, ui.text, ui.surface);
    let Some((crumb, color)) = crumb else {
        return;
    };
    // The highlight is a little wider than its part: the text in it, also
    // the one beside the part, goes again on it.
    let highlight = layout.crumb(crumb);
    canvas.fill(highlight, color);
    draw_text(
        &mut canvas.clipped(highlight),
        font,
        room,
        cells,
        ui.text,
        color,
    );
}

/// Draws `message` instead of the entries, in lines from the first row.
fn draw_message(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    layout: &Layout,
    message: &str,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    let left = layout.icon(0).left;
    let right = layout.name(0).right;
    let columns = ((right - left).max(0) as u32 / layout.cell().width.max(1)) as usize;
    for (place, line) in wrap(message, columns).into_iter().enumerate() {
        let row = layout.row(place);
        let room = Rect { left, right, ..row }.intersection(layout.list());
        if room.is_empty() {
            break;
        }
        cells.clear();
        cells.extend(text::cells(line));
        draw_text(canvas, font, room, cells, dim_text(ui), ui.surface);
    }
}

/// Draws the note of the panel, `why`, at its bottom, below its line, in
/// as many lines as it needs.
fn draw_note(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    layout: &Layout,
    why: Cannot,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    canvas.fill(layout.note_line(), ui.line);
    for (place, line) in wrap(why.text(), layout.note_columns())
        .into_iter()
        .enumerate()
    {
        let room = layout.note_text(place).intersection(layout.note());
        cells.clear();
        cells.extend(text::cells(line));
        draw_text(canvas, font, room, cells, ui.text, ui.surface);
    }
}

/// Draws `cells` in `room`, from its left side, in the middle of its height.
fn draw_text(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    room: Rect,
    cells: &[CellChar],
    color: Rgb,
    background: Rgb,
) {
    draw_marked(canvas, font, room, cells, &[], [color, color], background);
}

/// Draws `cells` in `room`, from its left side, in the middle of its height:
/// in the first of `colors`, and the ones that `marked` says, the letters
/// that match the filter, in bold and in the second one. A cell without a
/// place in `marked` is not marked.
fn draw_marked(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    room: Rect,
    cells: &[CellChar],
    marked: &[bool],
    colors: [Rgb; 2],
    background: Rgb,
) {
    if !canvas.clip().intersects(room) {
        return;
    }
    let cell = font.cell();
    // A cell is a few dozen pixels.
    let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
    let is_marked = |index: usize| marked.get(index).copied().unwrap_or(false);
    let mut canvas = canvas.clipped(room);
    let mut start = 0;
    // In runs of cells that are marked, or not; the two halves of a wide
    // character, the same.
    while start < cells.len() {
        let mark = is_marked(start);
        let end = (start..cells.len())
            .find(|&index| is_marked(index) != mark)
            .unwrap_or(cells.len());
        let left = i64::from(room.left) + start as i64 * i64::from(cell.width);
        let style = FontStyle {
            bold: mark,
            ..FontStyle::REGULAR
        };
        font.draw(
            &mut canvas,
            Point::new(i32::try_from(left).unwrap_or(i32::MAX), top),
            &cells[start..end],
            style,
            colors[usize::from(mark)],
            background,
        );
        start = end;
    }
}

/// Draws the row of the filter of `open`: the magnifying glass, the filter
/// with its caret, if it is shown, and on the right, how many entries match
/// it.
fn draw_filter(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    open: &Open,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    let layout = &open.layout;
    let row = layout.filter();
    if !canvas.clip().intersects(row) {
        return;
    }
    draw_glass(canvas, layout.filter_icon(), ui.file);
    let room = layout.filter_text();
    let shown = open.field.show(cells);
    draw_text(canvas, font, room, cells, ui.text, ui.surface);
    let cell = layout.cell();
    if open.caret_shown {
        // On the left side of its cell, as high as the text.
        let left = i64::from(room.left) + shown.caret as i64 * i64::from(cell.width);
        let left = i32::try_from(left).unwrap_or(i32::MAX);
        let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
        let caret = Rect::new(
            left,
            top,
            left.saturating_add(i32::try_from(open.thickness).unwrap_or(1)),
            top.saturating_add(i32::try_from(cell.height).unwrap_or(0)),
        );
        canvas.fill(caret.intersection(row), ui.text);
    }
    if !open.count.is_empty() {
        cells.clear();
        cells.extend(text::cells(&open.count));
        let width = i64::try_from(cells.len()).unwrap_or(0) * i64::from(cell.width);
        let left = (i64::from(room.right) - width).max(i64::from(room.left));
        let count = Rect {
            left: i32::try_from(left).unwrap_or(room.left),
            ..room
        };
        draw_text(canvas, font, count, cells, dim_text(ui), ui.surface);
    }
}

/// Draws a magnifying glass in the square `icon`, in `color`: a ring on its
/// top left, and a handle down to its bottom right corner.
fn draw_glass(canvas: &mut Canvas<'_>, icon: Rect, color: Rgb) {
    // An icon is a few dozen pixels, as its sixteenths.
    let side = icon.width() as i32;
    if side == 0 {
        return;
    }
    for y in 0..side {
        for x in 0..side {
            // The middle of the pixel, in 32nds of the icon.
            let (u, v) = ((2 * x + 1) * 16 / side, (2 * y + 1) * 16 / side);
            // The ring: from 6 to 9 32nds around (13, 13), squared.
            let ring = (u - 13).pow(2) + (v - 13).pow(2);
            let on_ring = (36..=81).contains(&ring);
            // The handle: along the diagonal, from 20 to 30.
            let on_handle = (20..=30).contains(&u) && (u - v).abs() <= 2;
            if on_ring || on_handle {
                canvas.fill(
                    Rect::new(
                        icon.left + x,
                        icon.top + y,
                        icon.left + x + 1,
                        icon.top + y + 1,
                    ),
                    color,
                );
            }
        }
    }
}

/// Draws the icon of an entry of `kind` in the square `icon`, on
/// `background`: a drive in This PC, and otherwise a folder or a page, with
/// an arrow for a link, dimmer if it is hidden.
fn draw_icon(
    canvas: &mut Canvas<'_>,
    icon: Rect,
    kind: Kind,
    this_pc: bool,
    background: Rgb,
    ui: &Ui,
) {
    // An icon is a few dozen pixels.
    let side = icon.width() as i32;
    let stroke = (side / 16).max(1);
    let at = |sixteenths: i32| sixteenths * side / 16;
    let rect = |left, top, right, bottom| {
        Rect::new(
            icon.left + at(left),
            icon.top + at(top),
            icon.left + at(right),
            icon.top + at(bottom),
        )
    };
    let dim = |color: Rgb| {
        if kind.hidden {
            color.mix(background, 128)
        } else {
            color
        }
    };
    if this_pc {
        // A drive: a flat box, with a light on its right.
        let color = dim(ui.file);
        canvas.outline(rect(1, 4, 15, 12), stroke as u32, color);
        canvas.fill(rect(11, 7, 13, 9), color);
    } else if kind.folder {
        // A folder: a tab on the top left, and the body.
        let color = dim(ui.folder);
        canvas.fill(rect(1, 2, 7, 4), color);
        canvas.fill(rect(1, 4, 15, 14), color);
    } else {
        // A page, with its top right corner folded.
        let color = dim(ui.file);
        let page = rect(3, 1, 13, 15);
        let fold = at(4);
        canvas.fill(
            Rect {
                right: page.left + stroke,
                ..page
            },
            color,
        );
        canvas.fill(
            Rect {
                top: page.bottom - stroke,
                ..page
            },
            color,
        );
        canvas.fill(
            Rect::new(page.left, page.top, page.right - fold, page.top + stroke),
            color,
        );
        canvas.fill(
            Rect::new(
                page.right - stroke,
                page.top + fold,
                page.right,
                page.bottom,
            ),
            color,
        );
        for step in 0..fold {
            let (x, y) = (page.right - fold + step, page.top + step);
            canvas.fill(Rect::new(x, y, x + stroke, y + stroke), color);
        }
    }
    if kind.link {
        // An arrow up and to the right, in a box on the bottom left corner.
        let color = dim(ui.text);
        let arrow = rect(0, 8, 8, 16);
        canvas.fill(arrow, background);
        canvas.outline(arrow, stroke as u32, color);
        let inner = at(2);
        let (left, bottom) = (arrow.left + inner, arrow.bottom - inner);
        let (right, top) = (arrow.right - inner, arrow.top + inner);
        for step in 0..(right - left - stroke).max(0) {
            let (x, y) = (left + step, bottom - stroke - step);
            canvas.fill(Rect::new(x, y, x + stroke, y + stroke), color);
        }
        let head = at(3);
        canvas.fill(Rect::new(right - head, top, right, top + stroke), color);
        canvas.fill(Rect::new(right - stroke, top, right, top + head), color);
    }
}

#[cfg(test)]
mod tests;
