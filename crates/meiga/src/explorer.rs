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
//! The favourite folders of the user (subphase 11.1, ADR 0070) go above the
//! path, each one with the folder that has it after its name, dimmer: a
//! click on one opens a tab there. The folders have buttons on the right of
//! their rows ([`tools`]), and so has the path for the one that the panel
//! shows: one opens a tab there, as Ctrl+Enter, and the star, as Ctrl+D, or
//! Ctrl+Shift+D for the one that the panel shows, makes the folder a
//! favourite, or takes it out of them, which the window writes in
//! `config.toml`. The star of a favourite always shows, full; the other
//! buttons, only in the row under the pointer and in the one that the keys
//! are on; and the one of a favourite that is not the star goes to its folder
//! in the panel, as →. After a pause, a tooltip says what each one does. ↑
//! from the first entry goes to the favourites, where Enter, Ctrl+Enter and →
//! do what they do in the folders, and ↓ comes back. A favourite that a click
//! on a star adds, or takes away, goes to its place, or away, once the
//! pointer leaves the star: until then, the star stays under it.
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
//! Its colours are the ones of the menus, in the window of the theme
//! ([`Ui`]), with icons in the yellow of the palette for the folders, as in
//! the Explorer of Windows, and in the grey of the titles of the tabs for
//! the files, and the letters that match the filter in the accent. The
//! hidden entries, the folders of the entries found below, what the panel
//! says instead of the entries, and how many entries match the filter, are
//! dimmer ([`Ui::dim`]).
//!
//! It only draws what changed: all of it when it opens, closes, or shows
//! other entries; the rows whose selection or highlight changes, This PC or
//! the part of the path that the pointer highlights, and the row of the
//! filter when it or its caret change; and the entries when they scroll, or
//! the search finds more.

mod tools;

use std::borrow::Cow;
use std::mem;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::color::Rgb;
use meiga_core::explorer::favorite::{self, Favorite, Favorites};
use meiga_core::explorer::path::{self, THIS_PC};
use meiga_core::explorer::{
    Batch, Change, Explorer, Kind, Listing, Progress, Request, Search, Ticket,
};
use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::input::{KeyEvent, own_character};
use meiga_core::language::{self, Language};
use meiga_core::mouse::{Button, Clicks, WheelRows, WheelTurns};
use meiga_core::phrase;
use meiga_core::profile::Refused;
use meiga_core::term::History;
use meiga_core::text::{self, CellChar};
use meiga_core::theme::{self, Ui};
use meiga_core::ui::explorer::{Header, Layout, Part, Scroll, Tool, wrap};
use meiga_core::ui::field::Field;
use meiga_core::ui::tooltip;
use meiga_core::wsl::Distribution;
use meiga_render::{Canvas, Font, FontStyle, Ground};
use meiga_win::folders::{self, Readings};
use meiga_win::walk::Searches;
use meiga_win::window::{CaretSettings, MouseSettings, Waker};

use crate::blink;
use crate::scrollbar::{ScrollBar, Scrolled};
use crate::tooltip::Tooltip;
use tools::Look;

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

/// What the panel says instead of the entries.
fn reading_text() -> &'static str {
    language::pick("Reading…", "Lendo…")
}

fn empty_text() -> &'static str {
    language::pick("This folder is empty.", "Este cartafol está baleiro.")
}

fn no_matches_text() -> &'static str {
    language::pick("No matching entries.", "Ningunha entrada coincide.")
}

fn searching_text() -> &'static str {
    language::pick("Searching…", "Buscando…")
}

/// How many cells go between the name of an entry found below the folder, or
/// of a favourite, and its own folder.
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
const VK_D: u16 = 0x44;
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
    /// On a favourite, or on a button, which does what it does, with the
    /// folder that it had then ([`Open::aim`]), if it goes up on it.
    Part(Part),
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
    /// The favourites that the panel shows, and which ones, if they do not all
    /// fit, which the thumb on their right says.
    listed: Vec<Favorite>,
    favorites_scroll: Scroll,
    favorites_bar: ScrollBar,
    /// The favourite that the keys are on, if they are not on the entry that
    /// is selected.
    chosen: Option<usize>,
    /// The star that the mouse pressed, or what the pointer was on when the
    /// window got the focus, until the pointer leaves it: meanwhile, the panel
    /// shows the favourites of before.
    held: Option<Part>,
    /// The folder of the favourite, or of the button, that is pressed: the
    /// entries under the pointer may change meanwhile.
    aim: Option<String>,
    /// The favourite, the entry, the button, This PC or the part of the path
    /// that the pointer highlights.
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
    note: Option<Cow<'static, str>>,
}

/// What the panel takes of Windows: the settings of the mouse, those of the
/// caret of the filter, and how long the pointer stays on a button before its
/// tooltip shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub mouse: MouseSettings,
    pub caret: CaretSettings,
    pub hover: Duration,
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
    /// Ctrl+Shift+Enter in the one that the panel shows; their buttons; and a
    /// click on a favourite (subphase 11.1).
    NewTab(String),
    /// Make this folder a favourite, or take it out of them: its star, and
    /// Ctrl+D or Ctrl+Shift+D (subphase 11.1). The panel stays open.
    Star(String),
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
    pub fn text(self) -> &'static str {
        match self {
            Self::ThisPc => {
                language::pick("This PC is not a folder.", "Este PC non é un cartafol.")
            }
            Self::Name => language::pick(
                "meiga cannot write this name.",
                "meiga non pode escribir este nome.",
            ),
            Self::Ended => language::pick(
                "The program of this tab ended.",
                "O programa desta tab acabou.",
            ),
            Self::Shell => language::pick(
                "meiga does not know the prompt of this shell.",
                "meiga non coñece o prompt deste shell.",
            ),
            Self::Running => {
                language::pick("A command is running.", "Estase a executar un comando.")
            }
            Self::NotReady => language::pick(
                "The shell is not at its prompt yet.",
                "O shell aínda non está no seu prompt.",
            ),
            Self::FullScreen => language::pick(
                "A full-screen program is running.",
                "Estase a executar un programa a pantalla completa.",
            ),
            Self::Path => language::pick(
                "This shell has no path for it.",
                "Este shell non ten unha ruta para el.",
            ),
            Self::NotCleared => language::pick(
                "The shell did not cancel its command line.",
                "O shell non cancelou a súa liña de ordes.",
            ),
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
    /// The favourite folders, as `config.toml` has them.
    favorites: Favorites,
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
    /// Whether Ctrl+D pressed a star and did not go up since: until it does,
    /// it does not press it again while it repeats.
    spent_star: bool,
    /// The ticket of the search below the folder that the reader filters
    /// for the explorer, if any.
    searching: Option<Ticket>,
    /// Whether the reader keeps a walk of the folders below the folder,
    /// also paused, without a filter.
    walking: bool,
    /// What the panel asks of the tab of its folder, until the window takes
    /// it.
    action: Option<Action>,
    /// The tooltip of the button, or of the favourite, that the pointer is on.
    tip: Tooltip<Part>,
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
    /// The language of the texts that it keeps.
    language: Language,
}

impl ExplorerView {
    /// An explorer whose folders `reader` reads, without the hidden entries,
    /// in the colours of the default theme.
    pub fn new(reader: Box<dyn Reader>) -> Self {
        Self {
            explorer: Explorer::new(false),
            reader,
            favorites: Favorites::default(),
            open: None,
            scroll: Scroll::default(),
            waiting_since: None,
            waiting: false,
            fresh: false,
            focused: true,
            spent_back: false,
            spent_star: false,
            searching: None,
            walking: false,
            action: None,
            tip: Tooltip::new(),
            damage: Vec::new(),
            cells: Vec::new(),
            positions: Vec::new(),
            marked: Vec::new(),
            ui: theme::DEFAULT.ui,
            language: language::current(),
        }
    }

    /// The texts of the panel, if it is open, are in the language of now: it
    /// keeps some of them, and is drawn again, without the note that it had
    /// in the other one (ADR 0072).
    pub fn retranslate(&mut self) {
        let now = language::current();
        if mem::replace(&mut self.language, now) != now
            && let Some(open) = &mut self.open
        {
            open.note = None;
            let panel = open.layout.panel();
            self.tip.dismiss();
            self.update_header();
            self.relayout();
            self.damage(panel);
        }
    }

    /// The colours of the window are `ui` from now on: the panel, if it is
    /// open, is drawn again.
    pub fn set_ui(&mut self, ui: Ui) {
        self.tip.set_ui(ui);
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

    /// The favourite folders are `favorites` from now on, as `config.toml`
    /// says. The open panel shows them at once, or, if the mouse pressed a
    /// star or the window just got the focus, once the pointer leaves what it
    /// is on; but the stars tell it now.
    pub fn set_favorites(&mut self, favorites: Favorites) {
        if self.favorites == favorites {
            return;
        }
        self.favorites = favorites;
        let Some(open) = &self.open else {
            return;
        };
        let (panel, held) = (open.layout.panel(), open.held.is_some());
        self.damage(panel);
        if !held {
            self.list_favorites();
        }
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
        self.spent_star = false;
        let listed = self.favorites.list().to_vec();
        let layout =
            Layout::new(area, dpi, cell, ScrollBar::width_at(dpi)).with_favorites(listed.len());
        self.tip.set_delay(settings.hover);
        self.open = Some(Open {
            layout,
            path: String::new(),
            header: Header::default(),
            bar: ScrollBar::new(dpi, layout.strip()),
            listed,
            favorites_scroll: Scroll::default(),
            favorites_bar: ScrollBar::new(dpi, layout.favorites_strip()),
            chosen: None,
            held: None,
            aim: None,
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
                self.tip.hover(None);
                self.damage(open.layout.panel());
                true
            }
            None => false,
        }
    }

    /// The part of the window below the tab bar is `area` now, at `dpi`,
    /// with text in cells of `cell` pixels: the panel goes there, with the
    /// selected entry in view. If it was there already, as when the
    /// configuration changes, the entries stay where the wheel left them.
    pub fn place(&mut self, area: Rect, dpi: u32, cell: Size) {
        let Some(open) = &mut self.open else {
            return;
        };
        let old = open.layout;
        let new = Layout::new(area, dpi, cell, ScrollBar::width_at(dpi))
            .with_favorites(open.listed.len())
            .with_filter(old.is_filtering())
            .with_note(old.note_lines());
        if new == old {
            return;
        }
        open.layout = new;
        open.bar.set_dpi(dpi);
        open.bar.set_area(new.strip());
        open.favorites_bar.set_dpi(dpi);
        open.favorites_bar.set_area(new.favorites_strip());
        open.thickness = blink::thickness(open.caret, dpi);
        self.damage(old.panel());
        self.damage(new.panel());
        self.update_header();
        self.relayout();
        self.reveal();
        self.fit_favorites();
        self.update_thumb();
        self.rehover();
    }

    /// The settings of Windows are `settings` now.
    pub fn set_settings(&mut self, settings: Settings) {
        self.tip.set_delay(settings.hover);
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
        self.spent_star = false;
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

    /// A key went down or up, at `now`. Few of the ones that go up matter:
    /// Backspace, which may go up to the folder above again; D, which may
    /// press a star again; and Alt, which writes in the filter the character of
    /// the code typed with it on the numeric keypad.
    pub fn key(&mut self, event: &KeyEvent, now: Instant) -> Keyed {
        if self.open.is_none() {
            return Keyed::Nothing;
        }
        if !event.down {
            match event.key {
                VK_BACK => self.spent_back = false,
                VK_D => self.spent_star = false,
                VK_MENU if event.character != 0 => self.edit(event, now),
                _ => {}
            }
            return Keyed::Nothing;
        }
        let (alt, ctrl, shift) = (
            event.controls.alt(),
            event.controls.ctrl(),
            event.controls.shift(),
        );
        self.clear_note();
        self.release_star();
        self.tip.dismiss();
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
            VK_UP => self.step_up(),
            VK_DOWN => self.step_down(),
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
            VK_D if ctrl && !alt => {
                if !mem::replace(&mut self.spent_star, true) {
                    self.star_selected(shift);
                }
            }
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
        self.say(why.text());
    }

    /// Says `text` in the note, at the bottom of the panel, until the next
    /// key or click: why it cannot do what the user asked.
    pub fn say(&mut self, text: impl Into<Cow<'static, str>>) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.note = Some(text.into());
        self.relayout();
        // Also in the place of another one with as many lines.
        if let Some(note) = self.open.as_ref().map(|open| open.layout.note()) {
            self.damage(note);
        }
    }

    /// The window got the focus, perhaps with a click, which comes next: the
    /// favourites that changed meanwhile wait, as after a star, until the
    /// pointer leaves what it is on.
    pub fn hold(&mut self) {
        if let Some(open) = &mut self.open {
            open.held = open.held.or(open.hovered);
        }
    }

    /// The pointer moved to `at`, in the window, at `now`: it highlights
    /// the entry or the part of the path under it, or drags the thumb of
    /// the scroll bar. Returns whether it is its first move since the panel
    /// opened, or since it left the window, whose leave the window has to
    /// follow then.
    pub fn moved(&mut self, at: Point, now: Instant) -> bool {
        let mut part = self.part_at(at);
        let held = self.open.as_ref().and_then(|open| open.held);
        if held.is_some_and(|held| held != part) {
            self.release_star();
            part = self.part_at(at);
        }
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
            self.tip.moved();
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
        self.release_star();
        self.hover(None);
        self.update_thumb();
    }

    /// `button` went down at `at`, at `now`: outside the panel, it closes
    /// it; in it, it takes the note away, and the left button selects an
    /// entry, and with a double click goes into it if it is a folder, or
    /// writes its path if it is a file, presses a favourite, a button, a part
    /// of the path, or the scroll bar. Without the note, the rows may move: for
    /// the button of one, it goes when the one of the mouse goes up.
    pub fn down(&mut self, button: Button, at: Point, now: Instant) {
        let part = self.part_at(at);
        if part == Part::Outside {
            self.close();
            return;
        }
        if button != Button::Left || !matches!(part, Part::EntryTool(..)) {
            self.clear_note();
        }
        self.tip.dismiss();
        let aim = self.folder_of(part);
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
            Part::Favorite(_)
            | Part::FavoriteTool(..)
            | Part::HeaderTool(_)
            | Part::EntryTool(..) => {
                open.aim = aim;
                Pressed::Part(part)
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
        // What is pressed looks so now, also if it was highlighted.
        self.damage_pressed(pressed);
        // A double click may have gone into a folder, without the filter.
        self.relayout();
        self.update_thumb();
    }

    /// `button` went up at `at`, at `now`: after a press on This PC or on a
    /// part of the path, it goes to its folder if it goes up on it; and after
    /// one on a favourite, or on a button, it does what it does.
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
        let aim = open.aim.take();
        if pressed == Pressed::Strip {
            open.bar.release();
            open.bar.hover(part == Part::Strip);
        }
        self.damage_pressed(pressed);
        if matches!(pressed, Pressed::Part(_)) {
            self.clear_note();
        }
        match pressed {
            Pressed::ThisPc if part == Part::ThisPc => self.go_to_this_pc(now),
            Pressed::Crumb(index) if part == Part::Crumb(index) => self.go_to_crumb(index, now),
            Pressed::Part(pressed) if part == pressed => {
                if let Some(folder) = aim {
                    self.click(part, folder, now);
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
    /// with the pointer at `at`: on the panel, it scrolls its entries, or on
    /// the favourites, them, the lines that Windows says, or by pages.
    pub fn wheel(&mut self, at: Point, delta: i16, horizontal: bool) {
        let Some(open) = &mut self.open else {
            return;
        };
        if horizontal || !open.layout.panel().contains_point(at) {
            return;
        }
        let layout = &open.layout;
        let favorites = layout.favorites().union(layout.favorites_strip());
        let on_favorites = favorites.contains_point(at);
        let rows = if on_favorites {
            layout.favorite_rows()
        } else {
            layout.rows()
        };
        let lines = match open.settings.wheel_lines {
            Some(lines) => open.wheel_rows.add(delta, lines),
            None => open
                .wheel_pages
                .add(delta, false)
                .saturating_mul(i32::try_from(rows.max(1)).unwrap_or(i32::MAX)),
        };
        // Forward goes up.
        let delta = -isize::try_from(lines).unwrap_or(0);
        if on_favorites {
            self.scroll_favorites(|scroll, rows, len| scroll.by(delta, rows, len));
        } else {
            self.scroll_by(delta);
        }
        self.update_thumb();
    }

    /// The window no longer gets all the events of the mouse: the press is
    /// taken back.
    pub fn capture_lost(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.bar.release();
        open.aim = None;
        if let Some(pressed) = open.pressed.take() {
            self.damage_pressed(pressed);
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
    /// stays down outside its thumb, the thumb follows the entries, the caret
    /// of the filter blinks, and the tooltip of what the pointer is on shows
    /// after its pause. Returns when to come back.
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
        let tip = self.update_tip(now);
        next.into_iter().chain(repeat).chain(caret).chain(tip).min()
    }

    /// Whether some area changed since the last frame.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty() || self.tip.has_damage()
    }

    /// Whether a frame has to come: an area changed, or the open panel
    /// waits for a folder, and the frame says when to tell that it reads it;
    /// or the pointer came onto what has a tooltip, whose pause the frame
    /// starts.
    pub fn wants_frame(&self) -> bool {
        self.has_damage()
            || (self.is_open() && self.waiting_since.is_some() && !self.waiting)
            || self.tip.wants_frame()
    }

    /// Gives `damage` the areas that changed since the last frame, also the
    /// ones of its tooltip, which may go out of the panel.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        for area in self.damage.drain(..) {
            damage(area);
        }
        self.tip.take_damage(damage);
    }

    /// Draws the part of the panel, and of its tooltip, that is inside the
    /// clip of `canvas`, with `font`, if it is open.
    pub fn draw(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        self.draw_panel(canvas, font);
        self.tip.draw(canvas, font);
    }

    fn draw_panel(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        let Self {
            explorer,
            favorites,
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
        draw_favorites(canvas, font, open, favorites, cells, ui);
        canvas.fill(layout.favorites_line(), ui.line);
        draw_header(canvas, font, open, favorites, cells, ui);
        canvas.fill(layout.line(), ui.line);
        if layout.is_filtering() {
            draw_filter(canvas, font, open, cells, ui);
            canvas.fill(layout.filter_line(), ui.line);
        }
        if let Some(note) = &open.note {
            draw_note(canvas, font, layout, note, cells, ui);
        }
        let message = if *waiting {
            Some(reading_text())
        } else if *fresh {
            // Nothing yet of the folder where it opened.
            return open.bar.draw(canvas, Ground::Flat(ui.surface), ui);
        } else if let Some(failure) = explorer.failure() {
            Some(failure)
        } else if explorer.listing().is_some() && explorer.total() == 0 {
            Some(empty_text())
        } else if explorer.listing().is_some() && explorer.is_empty() {
            // Until the search below the folder ends, something may match.
            if explorer.progress() == Some(Progress::Searching) {
                Some(searching_text())
            } else {
                Some(no_matches_text())
            }
        } else {
            None
        };
        if let Some(message) = message {
            draw_message(canvas, font, layout, message, cells, ui);
        } else {
            let this_pc = explorer.folder() == Some(THIS_PC);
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
                let selected = explorer.selected() == Some(index) && open.chosen.is_none();
                let hovered = matches!(
                    open.hovered,
                    Some(Part::Entry(at) | Part::EntryTool(at, _)) if at == index
                );
                let background = if selected {
                    ui.selected
                } else if hovered {
                    ui.highlight
                } else {
                    ui.surface
                };
                let has_tools = has_tools(entry.kind);
                let path = has_tools.then(|| explorer.path_of(index)).flatten();
                let starred = path.is_some_and(|path| favorites.has(&path));
                let tools = has_tools && (selected || hovered);
                let mut canvas = canvas.clipped(row);
                canvas.fill(row, background);
                let row = layout.row(place);
                draw_icon(
                    &mut canvas,
                    layout.icon(row),
                    entry.kind,
                    this_pc,
                    background,
                    ui,
                );
                for tool in [Tool::Star, Tool::Open] {
                    if tools || starred && tool == Tool::Star {
                        let look = open.look(Part::EntryTool(index, tool), starred);
                        let square = layout.tool(row, tool);
                        tools::draw(&mut canvas, square, tool, look, background, ui);
                    }
                }
                let room = layout.name(row, tools || starred);
                let columns = layout.columns(room.width());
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
                    (ui.dim(ui.text), ui.dim(ui.matched))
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
                let folder = entry.folder;
                draw_folder(&mut canvas, font, room, folder, cells, background, ui);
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

    /// What is at `at`, in the window: only the folders have buttons.
    fn part_at(&self, at: Point) -> Part {
        let Some(open) = &self.open else {
            return Part::Outside;
        };
        let favorite = open.favorites_scroll.top();
        let (top, len) = (self.scroll.top(), self.shown_len());
        let part = open.layout.part_at(at, &open.header, favorite, top, len);
        let has_tools = |index| {
            let entry = self.explorer.get(index);
            entry.is_some_and(|entry| has_tools(entry.kind))
        };
        match part {
            Part::EntryTool(index, _) if !has_tools(index) => Part::Entry(index),
            _ => part,
        }
    }

    /// The folder of `part`, a favourite or a button: for the ones of the
    /// header, the one of the path that it shows.
    fn folder_of(&self, part: Part) -> Option<String> {
        let open = self.open.as_ref()?;
        match part {
            Part::Favorite(index) | Part::FavoriteTool(index, _) => {
                let favorite = open.listed.get(index)?;
                Some(favorite.path().to_owned())
            }
            Part::HeaderTool(_) => Some(open.path.clone()),
            Part::EntryTool(index, _) => self.explorer.path_of(index),
            _ => None,
        }
    }

    /// Where `part` goes in the window, if it is one that the pointer
    /// highlights: a favourite, an entry, or one of their buttons, what shows
    /// of its row; and a button of the header, This PC or a part of the path,
    /// its highlight.
    fn area_of(&self, part: Part) -> Option<Rect> {
        let open = self.open.as_ref()?;
        let layout = &open.layout;
        match part {
            Part::Favorite(index) | Part::FavoriteTool(index, _) => {
                let place = index.checked_sub(open.favorites_scroll.top())?;
                Some(layout.favorite_row(place).intersection(layout.favorites()))
            }
            Part::Entry(index) | Part::EntryTool(index, _) => {
                let place = index.checked_sub(self.scroll.top())?;
                Some(layout.row(place).intersection(layout.list()))
            }
            Part::HeaderTool(tool) => Some(layout.tool(layout.header(), tool)),
            Part::ThisPc => Some(layout.this_pc_highlight()),
            Part::Crumb(index) => {
                let crumb = open.header.crumbs.get(index)?;
                Some(layout.crumb(crumb))
            }
            Part::Strip | Part::Panel | Part::Outside => None,
        }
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
        // The keys go to the entries of the folder.
        self.choose(None);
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
    /// the pointer: it is drawn again if it changed; and so is the one of the
    /// favourites, which only says which ones show.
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
        let favorites = Rows {
            scroll: &mut open.favorites_scroll,
            rows: open.layout.favorite_rows(),
            len: open.listed.len(),
        };
        let (history, rows) = (favorites.history(), favorites.rows());
        if let Some(area) = open.favorites_bar.update(history, rows) {
            push_damage(damage, area);
        }
    }

    /// Moves the selection `delta` entries down, or up.
    fn select_by(&mut self, delta: isize) {
        self.select_with(|explorer| explorer.select_by(delta));
    }

    /// ↑: the entry above the one that is selected or, from the first one, or
    /// without entries, the last favourite; and from a favourite, the one
    /// above it, if there is one.
    fn step_up(&mut self) {
        let Some(open) = &self.open else {
            return;
        };
        let last = match open.layout.favorite_rows() {
            0 => None,
            _ => open.listed.len().checked_sub(1),
        };
        let first = self.hides_entries() || self.explorer.selected().is_none_or(|at| at == 0);
        match open.chosen {
            Some(index) => self.choose(Some(index.saturating_sub(1))),
            None if first && last.is_some() => self.choose(last),
            None => self.select_by(-1),
        }
    }

    /// ↓: the entry below the one that is selected; and from a favourite, the
    /// one below it or, from the last one, the entry that is selected.
    fn step_down(&mut self) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(index) = open.chosen else {
            return self.select_by(1);
        };
        let next = Some(index + 1).filter(|&next| next < open.listed.len());
        self.choose(next);
        if next.is_none() {
            // The wheel may have taken it out of view.
            self.reveal();
        }
    }

    /// The keys are on `favorite` from now on, which comes into view, or with
    /// none, on the entry that is selected: the rows that change are drawn
    /// again.
    fn choose(&mut self, favorite: Option<usize>) {
        let Some(open) = &mut self.open else {
            return;
        };
        let old = mem::replace(&mut open.chosen, favorite);
        if old == favorite {
            return;
        }
        for index in [old, favorite].into_iter().flatten() {
            self.damage_part(Part::Favorite(index));
        }
        if let (None, Some(_)) | (Some(_), None) = (old, favorite)
            && let Some(selected) = self.explorer.selected()
        {
            self.damage_part(Part::Entry(selected));
        }
        if let Some(index) = favorite {
            self.scroll_favorites(|scroll, rows, len| scroll.reveal(index, rows, len));
        }
    }

    /// The path of the favourite that the keys are on, if they are on one.
    fn chosen_path(&self) -> Option<String> {
        let open = self.open.as_ref()?;
        let favorite = open.listed.get(open.chosen?)?;
        Some(favorite.path().to_owned())
    }

    /// Scrolls the favourites with `scroll`, which gets how many rows they
    /// have and how many of them there are: the pointer highlights the one that
    /// comes under it.
    fn scroll_favorites(&mut self, scroll: impl FnOnce(&mut Scroll, usize, usize) -> bool) {
        let Some(open) = &mut self.open else {
            return;
        };
        let (rows, len) = (open.layout.favorite_rows(), open.listed.len());
        if scroll(&mut open.favorites_scroll, rows, len) {
            let favorites = open.layout.favorites();
            self.damage(favorites);
            self.rehover();
        }
    }

    /// The pointer left the star that the mouse pressed, or what it was on
    /// when the window got the focus, or a key went down: the panel shows the
    /// favourites that there are now.
    fn release_star(&mut self) {
        if self.open.as_ref().is_some_and(|open| open.held.is_some()) {
            self.list_favorites();
        }
    }

    /// The panel shows the favourites that there are now. If the keys were on
    /// one, they stay on it or, if it is not there any more, in its place.
    fn list_favorites(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.held = None;
        let new = self.favorites.list();
        if open.listed == new {
            return;
        }
        let old = mem::replace(&mut open.listed, new.to_vec());
        open.chosen = open.chosen.and_then(|index| {
            let path = old.get(index)?.path();
            let place = new.iter().position(|favorite| favorite.path() == path);
            place.or(Some(index.min(new.len().checked_sub(1)?)))
        });
        let panel = open.layout.panel();
        self.damage(panel);
        self.relayout();
        self.fit_favorites();
        self.update_thumb();
        self.rehover();
    }

    /// The favourites fill their rows, after they or the panel changed, with
    /// the one that the keys are on in view; in a panel without room for any,
    /// the keys go back to the entries.
    fn fit_favorites(&mut self) {
        let Some(open) = &self.open else {
            return;
        };
        let chosen = open.chosen;
        if open.layout.favorite_rows() == 0 {
            self.choose(None);
        }
        self.scroll_favorites(|scroll, rows, len| match chosen {
            Some(index) => scroll.reveal(index, rows, len),
            None => scroll.set(scroll.top(), rows, len),
        });
    }

    /// The tooltip of what the pointer is on shows at `now`, if its pause
    /// ended; or if it shows, it says what there is under the pointer now.
    /// Returns when to come back, if it waits.
    fn update_tip(&mut self, now: Instant) -> Option<Instant> {
        let content = self.tip_of(self.tip.part()?);
        if self.tip.is_shown() {
            self.tip.refresh(|_| content);
            return None;
        }
        self.tip.tick(now, |_| content)
    }

    /// What the tooltip of `part` says, and where it goes: next to the button,
    /// or to the row of a favourite, which opens a tab in its folder.
    fn tip_of(&self, part: Part) -> Option<(String, tooltip::Layout)> {
        let layout = &self.open.as_ref()?.layout;
        let (area, folder) = (self.area_of(part)?, self.folder_of(part)?);
        let (at, text) = match part {
            Part::Favorite(_) => (
                layout.name(area, true),
                phrase!("New tab in {folder}", "Nova tab en {folder}"),
            ),
            _ => {
                let text = tools::tip(part, self.favorites.has(&folder))?;
                let at = match part {
                    Part::FavoriteTool(_, tool) | Part::EntryTool(_, tool) => {
                        layout.tool(area, tool)
                    }
                    _ => area,
                };
                (at, text.to_owned())
            }
        };
        let (columns, dpi, cell) = (text::width(&text), layout.dpi(), layout.cell());
        let tip = tooltip::Layout::near(columns, 1, dpi, cell, at, layout.area());
        Some((text, tip))
    }

    /// Does what a click on `part`, a favourite or a button, does with its
    /// folder, `folder`, at `now`: a favourite, and the button with a prompt,
    /// open a tab there; a star makes it a favourite, or takes it out of them;
    /// and the other button goes there.
    fn click(&mut self, part: Part, folder: String, now: Instant) {
        match part {
            Part::Favorite(_) | Part::HeaderTool(Tool::Open) | Part::EntryTool(_, Tool::Open) => {
                self.action = Some(Action::NewTab(folder))
            }
            Part::HeaderTool(Tool::Star)
            | Part::EntryTool(_, Tool::Star)
            | Part::FavoriteTool(_, Tool::Star) => {
                self.star(folder);
                if let Some(open) = &mut self.open {
                    open.held = Some(part);
                }
            }
            Part::FavoriteTool(_, Tool::Enter) => self.go_to(&folder, now),
            _ => {}
        }
    }

    /// Asks the window to make `folder` a favourite, or to take it out of
    /// them. The note says it if it cannot be one: a folder that a shell gave
    /// may have a character that no path has.
    fn star(&mut self, folder: String) {
        if favorite::is_path(&folder) {
            self.action = Some(Action::Star(folder));
        } else {
            self.cannot(Cannot::Name);
        }
    }

    /// Ctrl+D: the star of the folder where Ctrl+Enter opens a tab; or with
    /// `shown`, Ctrl+Shift+D, the one of the folder that the panel shows.
    fn star_selected(&mut self, shown: bool) {
        match self.folder_for_keys(shown) {
            Some(Ok(folder)) => self.star(folder),
            Some(Err(why)) => self.cannot(why),
            None => {}
        }
    }

    /// The folder where Ctrl+Enter opens a tab, and whose star Ctrl+D presses:
    /// the favourite that the keys are on, or the entry that is selected, or
    /// for a file, its folder; or with `shown`, as with Shift, the one that
    /// the panel shows, also one that it could not read. This PC is not a
    /// folder, and the path of a name that is not valid UTF-16 cannot be
    /// written. None while the panel shows no entries, as while it reads a
    /// folder, which is not sure yet, but for a favourite.
    fn folder_for_keys(&self, shown: bool) -> Option<Result<String, Cannot>> {
        if !shown && let Some(folder) = self.chosen_path() {
            return Some(Ok(folder));
        }
        if self.hides_entries() {
            return None;
        }
        if shown {
            return Some(match self.explorer.folder()? {
                THIS_PC => Err(Cannot::ThisPc),
                folder => Ok(folder.to_owned()),
            });
        }
        let entry = self.explorer.selected_entry()?;
        let Some(path) = self.explorer.selected_path() else {
            return Some(Err(Cannot::Name));
        };
        if entry.kind.folder {
            return Some(Ok(path));
        }
        let (parent, _) = path::parent(&path)?;
        Some(Ok(parent.to_owned()))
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
            // The keys go to the best entry.
            self.choose(None);
            let Some(open) = &self.open else {
                return;
            };
            if self.explorer.set_filter(open.field.text()) {
                push_damage(&mut self.damage, open.layout.list());
                self.reveal();
            }
            self.update_search(true);
        }
        self.relayout();
        self.update_thumb();
        self.rehover();
    }

    /// Brings the row of the filter, and the note, up to date: the field
    /// follows the filter of the explorer, which going to another folder
    /// deletes; the row is there while the filter has letters, with the
    /// rows of the entries below it; and it says how many entries match the
    /// filter, if the ones that it shows passed it, with `…` while the
    /// search below the folder goes on, and `+` if a limit stopped it. The
    /// note, at the bottom, has the lines of its text, and the favourites, at
    /// the top, a row each. If the rows of the entries change, the selected one
    /// stays in view, unless the wheel or the scroll bar took it out of it.
    fn relayout(&mut self) {
        let in_view = self.is_selected_in_view();
        let Some(open) = &mut self.open else {
            return;
        };
        if open.field.text() != self.explorer.filter() {
            open.field.set_text(self.explorer.filter());
        }
        let filtering = !open.field.text().is_empty();
        let note_lines = open.note.as_deref().map_or(0, |note| {
            wrap(note, open.layout.note_columns()).len().max(1)
        });
        let layout = open
            .layout
            .with_favorites(open.listed.len())
            .with_filter(filtering)
            .with_note(note_lines);
        let moved = layout != open.layout;
        if moved {
            open.layout = layout;
            open.bar.set_area(layout.strip());
            open.favorites_bar.set_area(layout.favorites_strip());
            push_damage(&mut self.damage, layout.panel());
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
                phrase!("{matching} of {total}{more}", "{matching} de {total}{more}")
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
            if in_view {
                self.reveal();
            } else {
                self.scroll_by(0);
            }
            self.update_thumb();
            self.rehover();
        }
    }

    /// Whether the selected entry is in a whole row.
    fn is_selected_in_view(&self) -> bool {
        let rows = self.open.as_ref().map_or(0, |open| open.layout.rows());
        let shown = self.scroll.top()..self.scroll.top() + rows;
        let selected = self.explorer.selected();
        selected.is_some_and(|selected| shown.contains(&selected))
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
        // From a favourite, the keys come back to the entries.
        self.choose(None);
        let old = self.explorer.selected();
        if select(&mut self.explorer) {
            let new = self.explorer.selected();
            for index in [old, new].into_iter().flatten() {
                self.damage_part(Part::Entry(index));
            }
            self.reveal();
        }
    }

    /// Goes to the favourite that the keys are on, or into the folder that is
    /// selected, unless the panel shows no entries: it would be one that it
    /// does not show.
    fn enter(&mut self, now: Instant) {
        if let Some(folder) = self.chosen_path() {
            self.go_to(&folder, now);
            return;
        }
        if self.hides_entries() {
            return;
        }
        if let Some(request) = self.explorer.enter() {
            self.read(request, now);
        }
    }

    /// Asks the tab of the folder for what Enter does (subphase 5.5), on the
    /// folder that the keys are on or, with Shift, on the one that the panel
    /// shows ([`Self::folder_for_keys`]): it takes the shell of the tab there
    /// or, with Ctrl, opens a tab there; and on a file, it writes its path at
    /// the prompt or, with Ctrl, opens a tab in its folder. If it cannot, the
    /// note says why.
    fn accept(&mut self, new_tab: bool, shown: bool) {
        let action = match self.folder_for_keys(shown) {
            None => return,
            Some(Err(why)) => return self.cannot(why),
            Some(Ok(folder)) if new_tab => Action::NewTab(folder),
            Some(Ok(folder)) if shown || !self.is_on_file() => Action::GoTo(folder),
            Some(Ok(_)) => match self.explorer.selected_path() {
                Some(path) => Action::Insert(path),
                None => return,
            },
        };
        self.action = Some(action);
    }

    /// Whether the keys are on a file, and not on a favourite nor a folder.
    fn is_on_file(&self) -> bool {
        let entry = self.explorer.selected_entry();
        self.chosen_path().is_none() && entry.is_some_and(|entry| !entry.kind.folder)
    }

    /// What a double click does on the entry that is selected, as in the
    /// Explorer: it goes into a folder, as →, and writes the path of a file
    /// at the prompt, as Enter.
    fn open_entry(&mut self, now: Instant) {
        if self.is_on_file() {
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

    /// Goes to `folder`, the one of a favourite.
    fn go_to(&mut self, folder: &str, now: Instant) {
        let request = self.explorer.open(folder);
        self.read(request, now);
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
            self.rehover();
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

    /// The pointer highlights `hovered` now, as an entry or a part of the
    /// path, or nothing: both are drawn again. Its tooltip, if it has one,
    /// waits for the pause of the pointer.
    fn hover(&mut self, hovered: Option<Part>) {
        let has_tip =
            |part: &Part| matches!(part, Part::Favorite(_)) || tools::tip(*part, false).is_some();
        self.tip.hover(hovered.filter(has_tip));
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

    /// The row of a favourite or of an entry, a button of the header, or the
    /// highlight of a part of the path, changed: the next frame draws it, if
    /// it is in view.
    fn damage_part(&mut self, part: Part) {
        if let Some(area) = self.area_of(part) {
            self.damage(area);
        }
    }

    /// What `pressed` says looks pressed from now on, or no longer.
    fn damage_pressed(&mut self, pressed: Pressed) {
        match pressed {
            Pressed::ThisPc => self.damage_part(Part::ThisPc),
            Pressed::Crumb(index) => self.damage_part(Part::Crumb(index)),
            Pressed::Part(part) => self.damage_part(part),
            Pressed::Entry | Pressed::Strip | Pressed::Panel => {}
        }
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

impl Open {
    /// How the button of `part` looks, whose folder is a favourite if
    /// `starred`.
    fn look(&self, part: Part, starred: bool) -> Look {
        let hovered = self.hovered == Some(part);
        Look {
            hovered,
            pressed: hovered && self.pressed == Some(Pressed::Part(part)),
            starred,
        }
    }
}

/// Whether an entry of `kind` has buttons: if it is a folder whose path can be
/// written.
const fn has_tools(kind: Kind) -> bool {
    kind.folder && !kind.lossy
}

/// What the pointer on `part` highlights while `pressed` is down: a favourite,
/// an entry, a button, This PC or a part of the path while no button of the
/// mouse is down; and while one is, only what it pressed, unless it is an
/// entry, and only while the pointer is on it, as the buttons of the bar.
fn highlighted(part: Part, pressed: Option<Pressed>) -> Option<Part> {
    let highlights = match pressed {
        None => !matches!(part, Part::Strip | Part::Panel | Part::Outside),
        Some(Pressed::ThisPc) => part == Part::ThisPc,
        Some(Pressed::Crumb(index)) => part == Part::Crumb(index),
        Some(Pressed::Part(pressed)) => part == pressed,
        Some(Pressed::Entry | Pressed::Strip | Pressed::Panel) => false,
    };
    highlights.then_some(part)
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

/// Draws the favourites that `open` shows: each one as an entry, with the
/// folder that has it after its name, dimmer, and its star, which is full
/// while it is one of `favorites`; and in the row under the pointer, or that
/// the keys are on, the button that goes to it.
fn draw_favorites(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    open: &Open,
    favorites: &Favorites,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    let layout = &open.layout;
    let first = open.favorites_scroll.top();
    let shown = open.listed.iter().enumerate().skip(first);
    for (place, (index, favorite)) in shown.take(layout.favorite_rows()).enumerate() {
        let row = layout.favorite_row(place);
        if !canvas.clip().intersects(row) {
            continue;
        }
        let hovered = matches!(
            open.hovered,
            Some(Part::Favorite(at) | Part::FavoriteTool(at, _)) if at == index
        );
        let chosen = open.chosen == Some(index);
        let background = if open.look(Part::Favorite(index), false).pressed {
            ui.pressed
        } else if chosen {
            ui.selected
        } else if hovered {
            ui.highlight
        } else {
            ui.surface
        };
        let mut canvas = canvas.clipped(row);
        canvas.fill(row, background);
        let kind = Kind {
            folder: true,
            ..Kind::default()
        };
        let drive = path::is_root(favorite.path());
        draw_icon(&mut canvas, layout.icon(row), kind, drive, background, ui);
        for tool in [Tool::Star, Tool::Enter] {
            if tool == Tool::Star || chosen || hovered {
                let starred = favorites.has(favorite.path());
                let look = open.look(Part::FavoriteTool(index, tool), starred);
                let square = layout.tool(row, tool);
                tools::draw(&mut canvas, square, tool, look, background, ui);
            }
        }
        let room = layout.name(row, true);
        text::fit(favorite.name(), layout.columns(room.width()), cells);
        draw_text(&mut canvas, font, room, cells, ui.text, background);
        let folder = favorite.parent();
        draw_folder(&mut canvas, font, room, folder, cells, background, ui);
    }
    open.favorites_bar
        .draw(canvas, Ground::Flat(ui.surface), ui);
}

/// Draws `folder`, the one of an entry found below or of a favourite, dimmer,
/// after its name, whose cells `cells` has, in `room`: as much of its end as
/// fits, the part nearest to it.
fn draw_folder(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    room: Rect,
    folder: &str,
    cells: &mut Vec<CellChar>,
    background: Rgb,
    ui: &Ui,
) {
    let width = font.cell().width;
    let columns = room.width().checked_div(width).unwrap_or(0) as usize;
    let used = cells.len() + FOLDER_GAP;
    if folder.is_empty() || used >= columns {
        return;
    }
    text::fit_end(folder, columns - used, cells);
    let left = i64::from(room.left) + used as i64 * i64::from(width);
    let room = Rect {
        left: i32::try_from(left).unwrap_or(room.right),
        ..room
    };
    draw_text(canvas, font, room, cells, ui.dim(ui.text), background);
}

/// Draws the header of `open`: This PC, the path, with This PC or the part of
/// the path that the pointer highlights or presses, and its buttons, with the
/// star full if the folder is one of `favorites`; but This PC, which is not a
/// folder, has none.
fn draw_header(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    open: &Open,
    favorites: &Favorites,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    let layout = &open.layout;
    if open.header.this_pc {
        let starred = favorites.has(&open.path);
        for tool in [Tool::Star, Tool::Open] {
            let look = open.look(Part::HeaderTool(tool), starred);
            let square = layout.tool(layout.header(), tool);
            tools::draw(canvas, square, tool, look, ui.surface, ui);
        }
    }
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
    let first = layout.row(0);
    let left = layout.icon(first).left;
    let right = layout.name(first, false).right;
    let columns = ((right - left).max(0) as u32 / layout.cell().width.max(1)) as usize;
    for (place, line) in wrap(message, columns).into_iter().enumerate() {
        let row = layout.row(place);
        let room = Rect { left, right, ..row }.intersection(layout.list());
        if room.is_empty() {
            break;
        }
        cells.clear();
        cells.extend(text::cells(line));
        draw_text(canvas, font, room, cells, ui.dim(ui.text), ui.surface);
    }
}

/// Draws the note of the panel, which says `note`, at its bottom, below its
/// line, in as many lines as it needs.
fn draw_note(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    layout: &Layout,
    note: &str,
    cells: &mut Vec<CellChar>,
    ui: &Ui,
) {
    canvas.fill(layout.note_line(), ui.line);
    for (place, line) in wrap(note, layout.note_columns()).into_iter().enumerate() {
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
        draw_text(canvas, font, count, cells, ui.dim(ui.text), ui.surface);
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
