//! The terminal of the tab that the window shows: its copy of the screen,
//! brought up to date from the terminal of the session before each frame,
//! and the drawing of the cells, their lines and the cursor. The view is
//! the same for all the tabs of the window, with its font, its zoom and its
//! scroll bar: when the window shows another tab, it shows its terminal
//! (ADR 0019).

use std::borrow::Cow;
use std::mem;
use std::ops::Range;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use meiga_core::color::{Palette, Rgb};
use meiga_core::geometry::{GridSize, Point, Rect, Size};
use meiga_core::input::{ControlKeys, KeyEncoder, KeyEvent, focus_sequence};
use meiga_core::shortcut::{Action, Chord, Shortcuts};
use meiga_core::term::{
    Cell, CellFlags, Color, Columns, Cursor, CursorShape, Folder, MIN_SIZE, Screen, Scroll,
    Scrolled,
};
use meiga_core::text::{CellChar, Grapheme};
use meiga_core::theme::{self, Gradient, Scheme, Theme, Ui};
use meiga_core::wsl::Distribution;
use meiga_render::{Blending, Canvas, Decorations, Font, FontStyle, FontSystem, Ground};
use meiga_win::conpty::Input;
use meiga_win::event::Event;
use meiga_win::window::{self, CaretSettings, Window};

use crate::frames::{self, Moved};
use crate::mouse::{Context, Mouse, Response};
use crate::session::{End, NewFolder, Shared, lock, store_title};
use crate::tabs::TabAction;
use crate::{blink, clipboard};

/// The font: the first of these families that is installed, at 12 points,
/// as in Windows Terminal, unless `config.toml` asks for another family,
/// which goes before them, or another size (subphase 8.4). The zoom changes
/// its size a point at a time, from 6 to 72 points.
pub const FONT_FAMILIES: [&str; 2] = ["Cascadia Mono", "Consolas"];
pub const FONT_POINTS: u16 = 12;
const MIN_POINTS: u16 = 6;
const MAX_POINTS: u16 = 72;

/// The font of the terminal that `config.toml` asks for (subphase 8.4): a
/// family, if it says one, and a size, before the zoom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontChoice {
    pub family: Option<String>,
    pub size: u16,
}

impl Default for FontChoice {
    fn default() -> Self {
        Self {
            family: None,
            size: FONT_POINTS,
        }
    }
}

impl FontChoice {
    /// The families to look for, in their order: the one of the choice, if
    /// it has one, and then the ones of meiga.
    pub fn families(&self) -> Vec<&str> {
        self.family
            .as_deref()
            .into_iter()
            .chain(FONT_FAMILIES)
            .collect()
    }
}

/// The margin around the grid, on its left, above it and below it, in
/// pixels at a scale of 100 %, as in Windows Terminal, in the colour of the
/// background, whatever the zoom: on its right, the strip of the scroll bar
/// is the margin (ADR 0054).
const MARGIN: u32 = 8;
/// The dots per inch at a scale of 100 %.
const BASE_DPI: u32 = 96;

/// The margin around the grid, in pixels, at `dpi`.
pub fn margin_at(dpi: u32) -> u32 {
    MARGIN.saturating_mul(dpi).saturating_add(BASE_DPI / 2) / BASE_DPI
}

/// The top-left corner of the grid in a view at `dpi`: after the margins
/// on its left and above it.
pub fn grid_origin(dpi: u32) -> Point {
    // A margin is a few dozen pixels.
    let margin = margin_at(dpi) as i32;
    Point::new(margin, margin)
}

/// How far dim text (SGR 2) goes from its colour towards the one of its
/// background: a third of the way, out of 255.
const DIM: u8 = 85;

/// How long the flash of the bell lasts, as the visual bell of xterm
/// (`visualBellDelay`), and how far it takes the view towards the colour of
/// the text: a quarter of the way, out of 255 (subphase 8.4).
const FLASH: Duration = Duration::from_millis(100);
const FLASH_TINT: u8 = 64;

/// Esc, which removes the selection, if there is one, before any shortcut.
const VK_ESCAPE: u16 = 0x1b;

/// Enter and D: when no program runs in the tab, Enter starts it again and
/// Ctrl+D closes the tab.
const VK_RETURN: u16 = 0x0d;
const VK_D: u16 = 0x44;

/// The terminal of the tab that the window shows, as the window shows it.
pub struct TerminalView {
    shared: Arc<Mutex<Shared>>,
    /// Sends to the program the keys, and the answers that the window finds
    /// when it ends a synchronized update, and tells it the size of the
    /// grid. `None` while no program runs in the tab: it did not start, or
    /// it ended without closing its tab (ADR 0024).
    input: Option<Input>,
    /// The fonts of the system, for a new font when the zoom or the scale
    /// changes.
    fonts: FontSystem,
    font: Font,
    /// The font that `config.toml` asks for, and the size of the font now,
    /// with the zoom, in points, and the dots per inch of the window.
    choice: FontChoice,
    points: u16,
    dpi: u32,
    cell: Size,
    /// The size of its area of the window: the client area below the tab
    /// bar.
    client: Size,
    /// The grid of the terminal and of the program.
    grid: GridSize,
    /// The grid that fills the window, while they do not have it: it
    /// changes at most once per frame interval, since they reflow their
    /// text each time. It last changed at `resized_at`.
    wanted: Option<GridSize>,
    resized_at: Option<Instant>,
    /// The whole window has to be drawn again: the font changed.
    redraw: bool,
    screen: Screen,
    caret: Caret,
    mouse: Mouse,
    /// The keys that meiga takes for itself, and what each one does.
    shortcuts: Shortcuts,
    /// The keys that meiga took when they went down: when they go up, the
    /// program does not get them either.
    taken: Vec<DownKey>,
    /// The keys that went down for the program and did not go up yet.
    held: Vec<DownKey>,
    /// The characters of a run of cells, kept to avoid an allocation for
    /// each one.
    run: Vec<CellChar>,
    /// The answers for the program, kept for the same reason.
    answers: Vec<u8>,
    /// Turns the keys into what the program reads.
    encoder: KeyEncoder,
    /// What the program reads for a key, kept for the same reason.
    keys: Vec<u8>,
    /// The colours of the window, of its theme (ADR 0054).
    ui: Ui,
    /// The gradient of the background of the terminal, if `config.toml`
    /// asks for it, and the background of the theme, whose place it takes
    /// while the program does not change the background (subphase 8.3).
    gradient: Option<(Gradient, Rgb)>,
    /// The colours of the gradient for each row of pixels of the view, from
    /// its top, as high as it was last drawn.
    rows: Vec<Rgb>,
    /// The background of the theme, if it is a light one: while the program
    /// does not change it, what was written for a dark one takes a colour
    /// that reads well on it (ADR 0067).
    light: Option<Rgb>,
    /// When the flash of the bell ends, while the view shows it (subphase
    /// 8.4).
    flash: Option<Instant>,
    /// The rows that moved in the last update, if some did (subphase 9.2).
    moved: Moved,
    has_moved: bool,
    /// How many times the output that the last update shows went over the
    /// whole screen.
    screens_passed: usize,
}

/// The terminal of a tab, as the view needs it to show it.
pub struct TabTerminal {
    pub shared: Arc<Mutex<Shared>>,
    /// What sends input to its program, or `None` if no program runs: it
    /// did not start, or it ended without closing its tab.
    pub input: Option<Input>,
}

/// What a wake-up of the tab that the view shows changed, of what the
/// window shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Woken {
    /// The screen changed: a frame has to show it.
    pub screen: bool,
    /// The program changed the title, which the next frame takes.
    pub title: bool,
    /// The shell gave another folder, whose name the next frame takes, for
    /// the title of the window and the label of the tab, if they show it
    /// (ADR 0036).
    pub folder: bool,
    /// What says whether something works in the tab changed: the next frame
    /// asks it again, for its spinner (ADR 0068).
    pub work: bool,
    /// The program ended, like this: the window closes the tab, or forgets
    /// its session.
    pub exit: Option<End>,
    /// The program rang the bell: the window warns as `bell` says
    /// (subphase 8.4).
    pub bell: bool,
}

impl Woken {
    /// Whether a frame has to show or to take what changed.
    pub const fn needs_frame(&self) -> bool {
        self.screen || self.title || self.folder || self.work
    }
}

/// What changed of the tab that the view shows, which a frame takes for the
/// bar and the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    /// Its title may be another one: the program changed it, or the shell
    /// gave another folder (ADR 0036).
    pub title: bool,
    /// What says whether something works in it changed (ADR 0068).
    pub work: bool,
}

impl TerminalView {
    /// The view of the terminal of a tab, drawn with `font`, of `fonts`,
    /// which `choice` asked for, at its size, in an area of `client` pixels
    /// of a window at `dpi`, which takes the keys of `shortcuts`, with the
    /// colours of the window of the default theme.
    pub fn new(
        terminal: TabTerminal,
        fonts: FontSystem,
        font: Font,
        choice: FontChoice,
        dpi: u32,
        client: Size,
        shortcuts: Shortcuts,
    ) -> Self {
        let TabTerminal { shared, input } = terminal;
        let grid = lock(&shared).terminal.size();
        Self {
            shared,
            input,
            fonts,
            cell: font.cell(),
            font,
            points: choice.size,
            choice,
            dpi,
            client,
            grid,
            wanted: None,
            resized_at: None,
            redraw: false,
            screen: Screen::new(),
            caret: Caret::new(dpi, Instant::now()),
            mouse: Mouse::new(dpi, client),
            shortcuts,
            taken: Vec::new(),
            held: Vec::new(),
            run: Vec::new(),
            answers: Vec::new(),
            encoder: KeyEncoder::new(),
            keys: Vec::new(),
            ui: theme::DEFAULT.ui,
            gradient: None,
            rows: Vec::new(),
            light: None,
            flash: None,
            moved: Moved::default(),
            has_moved: false,
            screens_passed: 0,
        }
    }

    /// The theme is `theme` from now on, for what the view takes from it: the
    /// colours of the window; its gradient, if `gradient`, which the default
    /// background of the terminal is, from the top of the view to its bottom,
    /// while the program does not change it (subphase 8.3); and whether it is
    /// light (ADR 0067). The colours of the terminal come from the one of each
    /// tab. If something changed, the next frame draws the whole view again.
    pub fn set_theme(&mut self, theme: &Theme, gradient: bool) {
        let background = theme.palette.background;
        let gradient = gradient.then_some((theme.gradient, background));
        let light = (theme.scheme() == Scheme::Light).then_some(background);
        if (self.ui, self.gradient, self.light) != (theme.ui, gradient, light) {
            (self.ui, self.gradient, self.light) = (theme.ui, gradient, light);
            self.rows.clear();
            self.redraw = true;
        }
    }

    /// The font is the one that `choice` asks for from now on, of `fonts`,
    /// which may have fonts that were installed meanwhile (subphase 8.4), or
    /// without them, of the ones that the view has. The zoom stays, as in
    /// Windows Terminal: 12 points and two more become 14 and two more,
    /// within the sizes of the zoom. The cells change size, and with them the
    /// grid that fills the window, as with the zoom. Returns the family that
    /// the view draws with: the one of the choice, unless it is not
    /// installed.
    pub fn set_font(&mut self, fonts: Option<FontSystem>, choice: FontChoice) -> &str {
        let zoom = i32::from(self.points) - i32::from(self.choice.size);
        // Between 6 and 72.
        self.points = (i32::from(choice.size) + zoom)
            .clamp(i32::from(MIN_POINTS), i32::from(MAX_POINTS)) as u16;
        if let Some(fonts) = fonts {
            self.fonts = fonts;
        }
        self.choice = choice;
        self.new_font();
        self.font.family()
    }

    /// The family of the font that the view draws with.
    pub fn family(&self) -> &str {
        self.font.family()
    }

    /// The text mixes with its background as `blending` says from now on
    /// (ADR 0054): the next frame draws the whole view again, if it changed.
    pub fn set_blending(&mut self, blending: Blending) {
        if blending != self.font.blending() {
            self.font.set_blending(blending);
            self.redraw = true;
        }
    }

    /// meiga draws the box drawing, block and Powerline characters itself
    /// from now on, if `builtin`, or else the font does (subphase 8.4): the
    /// next frame draws the whole view again, if it changed.
    pub fn set_builtin_glyphs(&mut self, builtin: bool) {
        if builtin != self.font.builtin_glyphs() {
            self.font.set_builtin_glyphs(builtin);
            self.redraw = true;
        }
    }

    /// The keys of `shortcuts` are the ones that meiga takes from now on
    /// (subphase 8.4). The keys that it took already, and are down, do not
    /// reach the program when they go up.
    pub fn set_shortcuts(&mut self, shortcuts: Shortcuts) {
        self.shortcuts = shortcuts;
    }

    /// The bell of the tab that the view shows rang at `now`, and `bell`
    /// says `window`: a veil of the colour of the text covers the view for
    /// a moment, as the visual bell of xterm (subphase 8.4).
    pub fn flash(&mut self, now: Instant) {
        self.flash = now.checked_add(FLASH);
        self.redraw = true;
    }

    /// The colours of the terminal for its tab on the bar: on the gradient,
    /// the background is the colour of its top, so that the tab looks joined
    /// to the terminal (subphase 8.3).
    pub fn tab_palette(&self) -> Cow<'_, Palette> {
        let palette = self.palette();
        match self.gradient {
            Some((gradient, background)) if palette.background == background => {
                Cow::Owned(Palette {
                    background: gradient.top,
                    ..palette.clone()
                })
            }
            _ => Cow::Borrowed(palette),
        }
    }

    pub const fn is_focused(&self) -> bool {
        self.caret.focused
    }

    /// Whether a button of the mouse is down for the terminal: until it goes
    /// up, the view gets all the events of the mouse.
    pub fn holds_mouse(&self) -> bool {
        self.mouse.is_busy()
    }

    /// The cell of the terminal that the pointer is on, in the pixels of the
    /// view, and the URI of its link, if it has one (subphase 8.5): the
    /// tooltip of the link goes next to that cell.
    pub fn hovered_link(&self) -> Option<(Rect, String)> {
        let cell = self.mouse.pointer()?;
        let link = lock(&self.shared).terminal.link_at(cell)?;
        let origin = grid_origin(self.dpi);
        // The columns and the rows of the grid fit in a u16, and so their
        // pixels in an i32.
        let (width, height) = (self.cell.width as i32, self.cell.height as i32);
        let left = origin.x + i32::from(cell.column) * width;
        let top = origin.y + i32::from(cell.row) * height;
        let area = Rect::new(left, top, left + width, top + height);
        Some((area, link.uri().to_owned()))
    }

    /// The colours of the terminal, as the last update copied them.
    pub const fn palette(&self) -> &Palette {
        self.screen.palette()
    }

    /// The dots per inch for which the view draws.
    pub const fn dpi(&self) -> u32 {
        self.dpi
    }

    /// The size of the cells, in pixels.
    pub const fn cell(&self) -> Size {
        self.cell
    }

    /// The grid that fills the view: the one of a new tab.
    pub fn window_grid(&self) -> GridSize {
        grid_size(
            self.client,
            self.cell,
            self.mouse.bar().width(),
            margin_at(self.dpi),
        )
    }

    /// The reader thread of the tab that the view shows woke the window up:
    /// its title, the folder of its shell, its work, its screen, the
    /// clipboard, or more than one, changed, its program left a synchronized
    /// update open, rang the bell, or ended. The window takes the text for
    /// the clipboard, if it can, and leaves the title, the folder and the
    /// work to the next frame (ADR 0020, ADR 0036 and ADR 0068). The next
    /// update also learns when the synchronized update ends, even with the
    /// window minimized.
    pub fn wake(&self, window: &Window) -> Woken {
        let (clipboard, woken) = {
            let mut shared = lock(&self.shared);
            let woken = Woken {
                screen: shared.screen_changed,
                title: shared.title_changed,
                folder: shared.folder_changed,
                work: shared.work_changed,
                exit: shared.take_exit(),
                bell: shared.take_bell(),
            };
            (shared.take_clipboard(), woken)
        };
        self.copy_for_program(window, clipboard);
        woken
    }

    /// The program of the tab that the view shows ended: from now on, until
    /// the tab shows a new one, Enter starts it again, Ctrl+D closes the tab,
    /// and the other keys that are not shortcuts do nothing (ADR 0024).
    pub fn program_ended(&mut self) {
        self.input = None;
    }

    /// Puts `text`, which the program copied (OSC 52), in the clipboard, if
    /// it can. A program cannot change the clipboard from a window that the
    /// user is not using: the window needs the focus, and to be the
    /// foreground window. If another program keeps the clipboard open, the
    /// text is lost, as in Windows Terminal.
    fn copy_for_program(&self, window: &Window, text: Option<String>) {
        if let Some(text) = text
            && self.is_focused()
            && window.is_foreground()
        {
            let _ = meiga_win::clipboard::write_text(window, &text);
        }
    }

    /// Takes the title of the terminal into `title`, if its program changed
    /// it since the window last took it. Returns whether it is another one.
    pub fn take_title(&self, title: &mut Option<String>) -> bool {
        lock(&self.shared).take_title(title)
    }

    /// The folder that the shell gave since the window last took it, if it
    /// is another one than `current`, or in another distribution of WSL
    /// than `distribution`, and one of this computer (ADR 0036 and ADR 0042).
    pub fn take_folder(
        &self,
        current: Option<&Folder>,
        distribution: Option<&Distribution>,
    ) -> Option<NewFolder> {
        lock(&self.shared).take_folder(current, distribution)
    }

    /// What changed of the tab that the view shows since the window last took
    /// it: each frame asks it first, with the terminal locked only once.
    pub fn pending(&self) -> Pending {
        let shared = lock(&self.shared);
        Pending {
            title: shared.title_changed || shared.folder_changed,
            work: shared.work_changed,
        }
    }

    /// Shows the terminal of another tab, from `now`. What the mouse was
    /// doing with the old one ends, and both programs learn that the focus
    /// moved, if the window has it and they asked. A synchronized update
    /// that the program of the new one left open ends now. The next update
    /// copies all the screen of the new one, once, and gives it the grid
    /// that fills the view, if it changed while the tab was hidden. Its
    /// title goes into `title`; what its program copied to the clipboard
    /// while it was hidden, also in that update, is dropped (ADR 0019 and
    /// ADR 0020). Returns the folder that its shell gave while it was
    /// hidden, if the window did not take it, it is another one than
    /// `folder`, the one of the tab, or in another distribution of WSL than
    /// `distribution`, and it is one of this computer (ADR 0036 and ADR
    /// 0042).
    pub fn show(
        &mut self,
        window: &Window,
        terminal: TabTerminal,
        now: Instant,
        title: &mut Option<String>,
        folder: Option<&Folder>,
        distribution: Option<&Distribution>,
    ) -> Option<NewFolder> {
        let context = Context {
            window,
            shared: &self.shared,
            input: self.input.as_ref(),
            cell: self.cell,
            origin: grid_origin(self.dpi),
        };
        self.mouse.switched(&context);
        // The link under the pointer is one of the terminal that shows: the
        // one that hides forgets it, and the one that shows gets the cell of
        // the pointer, which has not moved, below (subphase 8.5).
        lock(&self.shared).terminal.hover(None);
        let focused = self.caret.focused;
        if focused {
            self.tell_focus(false);
        }
        let TabTerminal { shared, input } = terminal;
        self.shared = shared;
        self.input = input;
        if focused {
            self.tell_focus(true);
        }
        let (grid, folder) = {
            let mut shared = lock(&self.shared);
            // The zoom, or the scale of the window, may have changed the
            // cells while the tab was hidden.
            shared.terminal.set_cell_size(self.cell);
            shared.terminal.hover(self.mouse.pointer());
            // What the program wrote while the tab was hidden counts as
            // hidden, also in a synchronized update that it has not ended
            // yet: the update ends now, and the text that it copied to the
            // clipboard in it is dropped with the rest (ADR 0020).
            shared.end_sync(&mut self.answers);
            shared.title_changed = false;
            store_title(title, shared.terminal.title());
            let folder = shared.take_folder(folder, distribution);
            shared.clipboard_changed = false;
            let _ = shared.terminal.take_clipboard();
            (shared.terminal.size(), folder)
        };
        self.send();
        // The next copy takes the whole screen, in the same memory, and the
        // frame draws the whole window, its margins too.
        self.screen.forget();
        self.redraw = true;
        // A new screen is activity: the cursor blinks again from the start.
        self.caret.since = now;
        // The terminal of a hidden tab keeps its grid. The one that fills
        // the window now goes to it at the next update, without waiting for
        // the frame interval since the last one.
        self.grid = grid;
        self.resized_at = None;
        self.resized(self.client);
        folder
    }

    /// A key went down or up. Esc removes the selection, if there is one,
    /// and the keys of the shortcuts do their actions (ADR 0023): copying
    /// and pasting, the history, the zoom, the menus and the tabs. The rest
    /// go to the program, as the modes that it turned on say, and a key
    /// that goes down removes the selection and brings the view back to the
    /// screen, where the program writes, unless it is a modifier key. A key
    /// that went down for the program is its own until it goes up. While no
    /// program runs, Enter starts it again, Ctrl+D closes the tab, and the
    /// other keys do nothing (ADR 0024).
    pub fn key(&mut self, window: &Window, event: &KeyEvent) -> Response {
        if !event.down {
            // A key that goes up is not down any more, whoever gets it.
            self.held.retain(|held| !held.ended_by(event));
            // A key that meiga took does not reach the program when it goes
            // up either.
            let count = self.taken.len();
            self.taken.retain(|taken| !taken.ended_by(event));
            if self.taken.len() < count {
                return Response::default();
            }
        } else if self.taken.iter().any(|taken| taken.key == event.key) {
            // Nor while it repeats. The shortcuts that go to the next or the
            // previous tab, move the view of the history or zoom do it again
            // while they repeat.
            return match self.action(event) {
                Some(action) if action.repeats() => self.act(window, action).unwrap_or_default(),
                _ => Response::default(),
            };
        }
        // A key that went down for the program repeats and goes up for it,
        // also with the modifier keys pressed meanwhile: with Ctrl pressed
        // while PageDown is held in less, Ctrl+PageDown would show another
        // tab, and less would never get PageDown going up.
        if event.down
            && !self.holds_key(event.key)
            && let Some(response) = self.shortcut(window, event)
        {
            // With a message box, the key goes up in it.
            if !response.dialog {
                self.taken.push(DownKey {
                    shortcut: true,
                    ..DownKey::of(event)
                });
            }
            return response;
        }
        // No program runs in the tab: it ended, or it did not start.
        if self.input.is_none() {
            return self.without_program(event);
        }
        // For the program, which has the key down until it goes up.
        if event.down && event.key != 0 && !self.holds_key(event.key) {
            self.held.push(DownKey::of(event));
        }
        let mut response = Response::default();
        if event.down && !is_modifier(event.key) {
            let mut shared = lock(&self.shared);
            let cleared = shared.terminal.clear_selection();
            let back = shared.terminal.scroll(Scroll::Bottom);
            response.redraw = cleared || back;
        }
        let Some(input) = &self.input else {
            return response;
        };
        let modes = lock(&self.shared).terminal.modes();
        self.keys.clear();
        self.encoder.encode(event, &modes, &mut self.keys);
        input.write(&self.keys);
        response
    }

    /// meiga takes the key of `event`, which went down for something else,
    /// such as a menu: while it repeats, and when it goes up, the program
    /// does not get it either. A character without a key, from an IME or
    /// the emoji panel, comes as key 0, which no key going up follows: it
    /// is not taken.
    pub fn take_key(&mut self, event: &KeyEvent) {
        self.take(event, false);
    }

    /// meiga takes the key of `event` as the key of a shortcut, as the Esc
    /// that puts back a dragged tab or group (subphases 6.4 and 6.5): while
    /// it repeats, the program does not get it, nor a menu, the explorer or
    /// the editing of a name that are open; and when it goes up, the program
    /// does not get it either.
    pub fn take_shortcut_key(&mut self, event: &KeyEvent) {
        self.take(event, true);
    }

    fn take(&mut self, event: &KeyEvent, shortcut: bool) {
        if event.key != 0 && !self.taken.iter().any(|taken| taken.key == event.key) {
            self.taken.push(DownKey {
                shortcut,
                ..DownKey::of(event)
            });
        }
    }

    /// A key, which is not a shortcut, while no program runs in the tab,
    /// because it ended or did not start (ADR 0024): Enter starts it again,
    /// Ctrl+D closes the tab, and the others do nothing. meiga takes the
    /// keys that go down meanwhile, so that a program that starts while one
    /// of them is down does not get it, neither while it repeats nor when it
    /// goes up. A key that went down for the program before it ended does
    /// nothing while it repeats.
    fn without_program(&mut self, event: &KeyEvent) -> Response {
        if !event.down || event.key == 0 || self.holds_key(event.key) {
            return Response::default();
        }
        // Outside a menu, as the key of a shortcut: a menu that opens while
        // it is down does not take its repeats either.
        self.taken.push(DownKey {
            shortcut: true,
            ..DownKey::of(event)
        });
        Response {
            tab: after_the_end(event),
            ..Response::default()
        }
    }

    /// Whether `key` went down for the program and did not go up yet: a
    /// menu that opens meanwhile does not take its repeats, and the program
    /// gets it when it goes up.
    pub fn holds_key(&self, key: u16) -> bool {
        self.held.iter().any(|held| held.key == key)
    }

    /// Whether meiga took `key` outside a menu, for a shortcut, while no
    /// program ran, or to put back a dragged tab or group, and it did not go
    /// up yet: a menu, the explorer or the editing of a name that is open
    /// does not take its repeats either, as the ones of the Space of
    /// Ctrl+Shift+Space, which would choose an item, or of the Esc that put
    /// back a dragged tab or group, which would end the editing.
    pub fn took_for_a_shortcut(&self, key: u16) -> bool {
        self.taken
            .iter()
            .any(|taken| taken.key == key && taken.shortcut)
    }

    /// The keys that are down now, for the program or for meiga: the editing
    /// of a name that opens meanwhile does nothing with their repeats, as
    /// those of the Enter that chose "Rename tab" in a menu, nor does an Esc
    /// among them to a drag that starts meanwhile.
    pub fn keys_down(&self) -> impl Iterator<Item = u16> + '_ {
        self.held.iter().chain(&self.taken).map(|down| down.key)
    }

    /// What a key that goes down does if meiga takes it: Esc removes the
    /// selection, if there is one, and the key of a shortcut does its
    /// action, if it can.
    fn shortcut(&mut self, window: &Window, event: &KeyEvent) -> Option<Response> {
        let controls = event.controls;
        if event.key == VK_ESCAPE
            && !controls.ctrl()
            && !controls.alt()
            && !controls.shift()
            && lock(&self.shared).terminal.clear_selection()
        {
            return Some(Response::REDRAW);
        }
        let action = self.action(event)?;
        self.act(window, action)
    }

    /// The action of the shortcut of a key that goes down, if it has one.
    pub fn action(&self, event: &KeyEvent) -> Option<Action> {
        self.shortcuts.action(Chord::of(event)?)
    }

    /// The shortcuts of meiga, with the ones of `config.toml`, whose chords
    /// the menus show too (subphase 8.3).
    pub const fn shortcuts(&self) -> &Shortcuts {
        &self.shortcuts
    }

    /// Does what `action` asks. Returns `None` if it cannot, and then the
    /// key goes to the program: copying without a selection, and moving the
    /// view of the history on the alternate screen, which has none. The
    /// actions of the tabs go to them.
    fn act(&mut self, window: &Window, action: Action) -> Option<Response> {
        let tab = |action| {
            Some(Response {
                tab: Some(action),
                ..Response::default()
            })
        };
        match action {
            Action::NewTab => tab(TabAction::New),
            Action::CloseTab => tab(TabAction::Close),
            Action::NextTab => tab(TabAction::Next),
            Action::PreviousTab => tab(TabAction::Previous),
            Action::Tab(index) => tab(TabAction::Nth(usize::from(index))),
            Action::LastTab => tab(TabAction::Last),
            Action::Profile(index) => tab(TabAction::Profile(usize::from(index))),
            Action::ProfileMenu => tab(TabAction::ProfileMenu { keyboard: true }),
            Action::TabMenu => tab(TabAction::ActiveMenu),
            Action::RenameTab => tab(TabAction::RenameActive),
            Action::DuplicateTab => tab(TabAction::DuplicateActive),
            Action::CloseOtherTabs => tab(TabAction::CloseAllButActive),
            Action::CloseTabsToTheRight => tab(TabAction::CloseRightOfActive),
            Action::Explorer => tab(TabAction::Explorer),
            Action::GroupMenu => tab(TabAction::ActiveGroupMenu),
            Action::Copy => clipboard::copy(window, &self.shared, true).then_some(Response::REDRAW),
            Action::Paste => {
                let cleared = lock(&self.shared).terminal.clear_selection();
                let pasted = self.input.as_ref().map_or_else(Response::default, |input| {
                    clipboard::paste(window, &self.shared, input)
                });
                Some(Response {
                    redraw: cleared || pasted.redraw,
                    ..pasted
                })
            }
            // The history, as in Windows Terminal: by rows, by pages, or to
            // its ends.
            Action::ScrollUp => self.scroll_history(Scroll::Rows(1)),
            Action::ScrollDown => self.scroll_history(Scroll::Rows(-1)),
            Action::ScrollPageUp => self.scroll_history(Scroll::PageUp),
            Action::ScrollPageDown => self.scroll_history(Scroll::PageDown),
            Action::ScrollToTop => self.scroll_history(Scroll::Top),
            Action::ScrollToBottom => self.scroll_history(Scroll::Bottom),
            Action::ZoomIn => Some(self.zoom(1)),
            Action::ZoomOut => Some(self.zoom(-1)),
            Action::ZoomReset => Some(self.set_points(self.choice.size)),
            Action::SwitchMode => tab(TabAction::SwitchMode),
            Action::Settings => tab(TabAction::Settings),
            Action::OpenConfig => tab(TabAction::OpenConfig),
        }
    }

    /// Moves the view of the history, on the primary screen. On the
    /// alternate one, which has none, the key goes to the program.
    fn scroll_history(&self, scroll: Scroll) -> Option<Response> {
        let mut shared = lock(&self.shared);
        if shared.terminal.modes().alt_screen {
            return None;
        }
        Some(Response {
            redraw: shared.terminal.scroll(scroll),
            ..Response::default()
        })
    }

    /// Makes the font `steps` points bigger, or smaller if they are
    /// negative, from 6 to 72 points.
    fn zoom(&mut self, steps: i32) -> Response {
        let points = i32::from(self.points)
            .saturating_add(steps)
            .clamp(i32::from(MIN_POINTS), i32::from(MAX_POINTS));
        // Between 6 and 72.
        self.set_points(points as u16)
    }

    /// Draws with the font at `points`.
    fn set_points(&mut self, points: u16) -> Response {
        if points == self.points {
            return Response::default();
        }
        self.points = points;
        self.new_font();
        Response::REDRAW
    }

    /// The window moved to a monitor with `dpi`: a font, a scroll bar and
    /// a cursor for it. Its new size, if it changes, comes next, and gives
    /// the grid; if it does not change, the grid is the one of the new
    /// cells in the same window.
    pub fn dpi_changed(&mut self, dpi: u32) {
        if dpi == self.dpi {
            return;
        }
        self.dpi = dpi;
        self.caret.set_dpi(dpi);
        self.mouse.set_dpi(dpi);
        self.new_font();
    }

    /// Makes the font of the choice, of the size and the scale that the view
    /// has now. The cells change size, and with them the grid that fills
    /// the window. If DirectWrite cannot make it, the old one stays.
    fn new_font(&mut self) {
        if let Ok(mut font) = Font::new(
            &self.fonts,
            &self.choice.families(),
            f32::from(self.points),
            self.dpi,
        ) {
            font.set_blending(self.font.blending());
            font.set_builtin_glyphs(self.font.builtin_glyphs());
            self.font = font;
            self.cell = self.font.cell();
            lock(&self.shared).terminal.set_cell_size(self.cell);
        }
        self.redraw = true;
        self.resized(self.client);
    }

    /// The view has `client` pixels of the window now: the grid that fills
    /// them is for the terminal and the program, at most once per frame
    /// interval. On a gradient, another height changes the colour of every
    /// row of pixels: the next frame draws the whole view again.
    pub fn resized(&mut self, client: Size) {
        if client.height != self.client.height && self.gradient.is_some() {
            self.redraw = true;
        }
        self.client = client;
        self.mouse.bar_mut().set_area(Rect::from_size(client));
        let grid = self.window_grid();
        self.wanted = (grid != self.grid).then_some(grid);
    }

    /// The next frame draws the whole window again: the tab bar changed
    /// height, or the column of the tabs width, so the view is at another
    /// place of it.
    pub const fn redraw(&mut self) {
        self.redraw = true;
    }

    /// Gives the grid that fills the window to the terminal and to the
    /// program, if it changed, unless it changed less than a frame interval
    /// before `now`. Returns when it has to, then.
    fn resize_grid(&mut self, now: Instant) -> Option<Instant> {
        let grid = self.wanted?;
        if let Some(due) = self
            .resized_at
            .and_then(|at| at.checked_add(frames::interval()))
            && now < due
        {
            return Some(due);
        }
        self.wanted = None;
        self.resized_at = Some(now);
        self.grid = grid;
        let mut shared = lock(&self.shared);
        shared.terminal.resize(grid);
        // The program learns it with the lock held, so that no output of
        // it reaches the terminal in between. ConPTY does not wait for it.
        // If it fails, the program keeps the old size, and its text may
        // look wrong until the next one.
        if let Some(input) = &self.input {
            let _ = input.resize(grid);
        }
        None
    }

    /// A mouse event of the window. The wheel with Ctrl zooms.
    pub fn mouse(&mut self, window: &Window, event: &Event) -> Response {
        let context = Context {
            window,
            shared: &self.shared,
            input: self.input.as_ref(),
            cell: self.cell,
            origin: grid_origin(self.dpi),
        };
        let mut response = self.mouse.event(&context, event);
        if response.zoom != 0 {
            response.redraw |= self.zoom(response.zoom).redraw;
            response.zoom = 0;
        }
        response
    }

    /// A message box of the view closed. While it was open, the events of
    /// the window did not reach the view: the keys that meiga took, and the
    /// ones that were down for the program, went up in the box, and the
    /// mouse buttons maybe too, so none is followed any more.
    pub fn dialog_closed(&mut self, window: &Window) {
        self.taken.clear();
        self.held.clear();
        let context = Context {
            window,
            shared: &self.shared,
            input: self.input.as_ref(),
            cell: self.cell,
            origin: grid_origin(self.dpi),
        };
        self.mouse.forget_buttons(&context);
    }

    /// A menu takes the mouse: no button of it is followed any more, as
    /// when a message box closes, and the scroll bar loses the pointer.
    pub fn forget_mouse(&mut self, window: &Window) {
        let context = Context {
            window,
            shared: &self.shared,
            input: self.input.as_ref(),
            cell: self.cell,
            origin: grid_origin(self.dpi),
        };
        self.mouse.forget_buttons(&context);
        self.mouse.event(&context, &Event::MouseLeft);
    }

    /// The window gained or lost the focus, at `now`. With it, the cursor
    /// starts blinking again; without it, it is an outline that does not
    /// blink. The next update gives its cells as changed. The program
    /// learns it too, if it asked.
    pub fn focus(&mut self, focused: bool, now: Instant) {
        if focused == self.caret.focused {
            return;
        }
        // The keys that meiga took, and the ones that were down for the
        // program, go up in another window.
        self.taken.clear();
        self.held.clear();
        if focused {
            // The settings can change while meiga runs: for example, when
            // the user connects to the session through Remote Desktop.
            self.caret.read_settings();
            self.mouse.read_settings();
            self.caret.since = now;
        }
        self.caret.focused = focused;
        self.screen.mark_cursor_changed();
        self.tell_focus(focused);
    }

    /// The keys go to the name of a tab or of a group, which is edited, or
    /// not any more, at `now`: meanwhile the cursor looks as without the
    /// focus, and does not blink; and then it blinks again from the start.
    /// The program is not told: the window keeps the focus (ADR 0031).
    pub fn set_editing(&mut self, editing: bool, now: Instant) {
        if editing != self.caret.editing {
            self.caret.editing = editing;
            self.caret.since = now;
            self.screen.mark_cursor_changed();
        }
    }

    /// Tells the program whether the window has the focus, if it asked.
    fn tell_focus(&self, focused: bool) {
        if let Some(input) = &self.input {
            let modes = lock(&self.shared).terminal.modes();
            input.write(focus_sequence(focused, &modes));
        }
    }

    /// Sends the program the answers that ending a synchronized update
    /// gave.
    fn send(&mut self) {
        if !self.answers.is_empty() {
            if let Some(input) = &self.input {
                input.write(&self.answers);
            }
            self.answers.clear();
        }
    }

    /// The pixels of `columns` of `row`, from the top-left corner of the
    /// view.
    fn area(&self, row: u16, columns: Columns) -> Rect {
        cells_area(self.cell, row, columns).offset(grid_origin(self.dpi))
    }

    /// Takes the rows of the screen that moved, in a window where the view
    /// starts at `origin`, and what changed with them, for the frame to move
    /// them ([`TerminalView::take_moved`]). Returns whether some did.
    fn note_moved(&mut self, origin: Point) -> bool {
        let Some(moves) = self.screen.moves() else {
            return false;
        };
        let margin = grid_origin(self.dpi);
        let corner = Point::new(
            margin.x.saturating_add(origin.x),
            margin.y.saturating_add(origin.y),
        );
        let area = |(row, columns)| cells_area(self.cell, row, columns).offset(corner);
        let moved = &mut self.moved;
        moved.clear();
        // The view is inside the window.
        moved.top = corner.y.max(0) as u32;
        moved.height = self.cell.height;
        moved.origins.extend_from_slice(moves.origins());
        moves
            .stale()
            .map(area)
            .for_each(|area| moved.stale.add(area));
        (self.screen.changes().map(area)).for_each(|area| moved.changes.add(area));
        if let Some(Scrolled { rows, columns, up }) = moves.scrolled() {
            // It has one row at least.
            let scrolled = area((rows.start, columns)).union(area((rows.end - 1, columns)));
            let (_, height) = cell_size(self.cell);
            moved.scroll = Some((scrolled, height.saturating_mul(-up)));
            (moves.unscrolled().map(area)).for_each(|area| moved.unscrolled.add(area));
        }
        // The rows move from one side of the window to the other. On the
        // sides of the grid there is only the background, the strip of the
        // scroll bar and, on the left of the view, the column of the tabs, if
        // they are in one: both have to be drawn again.
        let strip = self.mouse.bar().strip().offset(origin);
        let size = self.screen.size();
        let last = area((size.rows.saturating_sub(1), Columns::default()));
        moved.stale.add(strip.intersection(Rect {
            top: corner.y,
            bottom: last.bottom,
            ..strip
        }));
        moved
            .stale
            .add(Rect::new(0, corner.y, origin.x, last.bottom));
        true
    }

    /// How many times the output that the last update shows went over the
    /// whole screen.
    pub const fn screens_passed(&self) -> usize {
        self.screens_passed
    }

    /// The rows that moved in the last update, if some did: gives them to
    /// `moved`, and returns `true`.
    pub fn take_moved(&mut self, moved: &mut Moved) -> bool {
        let has_moved = mem::take(&mut self.has_moved);
        if has_moved {
            mem::swap(moved, &mut self.moved);
        }
        has_moved
    }

    /// Ends at `now` the synchronized update that the program left open, if
    /// its time is up, as [`TerminalView::update`] does, and says whether
    /// the program rang a bell that the window did not take yet, in that
    /// update too: nothing wakes the window up for a bell that it learns as
    /// it ends an update, which it warns of now (subphase 8.4).
    pub fn take_bell(&mut self, now: Instant) -> bool {
        let rang = {
            let mut shared = lock(&self.shared);
            shared.end_late_sync(now, &mut self.answers);
            shared.take_bell()
        };
        self.send();
        rang
    }

    /// Brings the view up to date before a frame, at `now`, in `window`:
    /// gives `damage` the areas that changed, from its top-left corner, or
    /// [`frames::ALL`] when all of it did. Returns when it has to be brought
    /// up to date again, if it has to.
    ///
    /// If the frame can move its rows of text, `origin` is the point of the
    /// window where the view starts: when some of them move, `damage` does
    /// not get what changed in the grid, and
    /// [`TerminalView::take_moved`] gives it. The rows do not move on the
    /// gradient, because their background depends on where they are, nor for
    /// the moment that the flash of the bell is over them.
    pub fn update(
        &mut self,
        window: &Window,
        now: Instant,
        origin: Option<Point>,
        damage: &mut dyn FnMut(Rect),
    ) -> Option<Instant> {
        let origin = origin.filter(|_| self.gradient.is_none() && self.flash.is_none());
        self.screen.follow_moves(origin.is_some());
        let resize = self.resize_grid(now);
        let (sync, clipboard, tick, history) = {
            let mut shared = lock(&self.shared);
            // The view moves on its own while the left button holds the
            // scroll bar, or a selection outside the grid.
            let tick = self.mouse.tick(&mut shared.terminal, now, self.cell);
            // If the program did not end its synchronized update in time, it
            // is shown as it is. The text that it copied for the clipboard
            // meanwhile goes there now, since nothing wakes the window up for
            // it; its title, after the view (ADR 0020).
            let sync = shared.end_late_sync(now, &mut self.answers);
            let clipboard = shared.take_clipboard();
            shared.terminal.copy_damage(&mut self.screen);
            shared.screen_changed = false;
            // A screen has some rows.
            let rows = usize::from(shared.terminal.size().rows.max(1));
            self.screens_passed = shared.terminal.take_scrolled() / rows;
            (sync, clipboard, tick, shared.terminal.history())
        };
        self.send();
        self.copy_for_program(window, clipboard);

        // What the program shows is activity: the cursor blinks again from
        // the start, shown.
        if self.screen.all_changed() || self.screen.changes().next().is_some() {
            self.caret.since = now;
        }
        let (shown, blink) = self.caret.phase(self.screen.cursor(), now);
        if mem::replace(&mut self.caret.shown, shown) != shown {
            self.screen.mark_cursor_changed();
        }

        let rows = self.screen.size().rows;
        if let Some(area) = self.mouse.bar_mut().update(history, rows) {
            damage(area);
        }
        // The flash ends: the view is drawn again without it.
        let flash = self.flash.filter(|&end| now < end);
        if flash.is_none() && self.flash.take().is_some() {
            self.redraw = true;
        }
        self.has_moved = false;
        if mem::take(&mut self.redraw) || self.screen.all_changed() {
            // Also the margins, which have the colour of the background, and
            // the tab bar, whose active tab has it too.
            damage(frames::ALL);
        } else if origin.is_some_and(|origin| self.note_moved(origin)) {
            self.has_moved = true;
        } else {
            for (row, columns) in self.screen.changes() {
                damage(self.area(row, columns));
            }
        }
        self.screen.clear_changes();
        [sync, blink, resize, tick, flash]
            .into_iter()
            .flatten()
            .min()
    }

    /// While the window is minimized: ends at `now` the synchronized update
    /// that the program left open, if its time is up, as
    /// [`TerminalView::update`] does, in `window`. The screen is copied when
    /// the window is restored, and the cursor does not blink in a window
    /// that is not shown. Returns when the update ends.
    pub fn update_hidden(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        let (sync, clipboard) = {
            let mut shared = lock(&self.shared);
            let sync = shared.end_late_sync(now, &mut self.answers);
            (sync, shared.take_clipboard())
        };
        self.send();
        self.copy_for_program(window, clipboard);
        sync
    }

    /// Draws what is inside the clip of `canvas`, whose top-left corner is
    /// the one of the view. On the gradient, each row of pixels of the
    /// default background has its colour, from the top of the view to its
    /// bottom, also in the margins and in the strip of the scroll bar. On
    /// the background of a light theme, the text that would not be read
    /// takes another colour ([`Style::of`]).
    pub fn draw(&mut self, canvas: &mut Canvas<'_>) {
        let origin = grid_origin(self.dpi);
        let Self {
            font,
            cell,
            screen,
            caret,
            run,
            mouse,
            ui,
            gradient,
            rows,
            light,
            flash,
            ..
        } = self;
        let palette = screen.palette();
        let ground = match *gradient {
            Some((gradient, background)) if palette.background == background => {
                let height = canvas.size().height;
                if rows.len() != height as usize {
                    rows.clear();
                    rows.extend((0..height).map(|y| gradient.at(y, height)));
                }
                Ground::Rows {
                    colors: rows,
                    top: 0,
                }
            }
            _ => Ground::Flat(palette.background),
        };
        let size = screen.size();
        let (width, height) = cell_size(*cell);
        let grid = Rect::new(
            0,
            0,
            i32::from(size.columns) * width,
            i32::from(size.rows) * height,
        )
        .offset(origin);
        // The margins, and what the grid leaves of the view, on the default
        // background: above and below the grid, and on its sides.
        let clip = canvas.clip();
        for margin in [
            Rect::new(clip.left, clip.top, clip.right, grid.top),
            Rect::new(clip.left, grid.bottom, clip.right, clip.bottom),
            Rect::new(clip.left, grid.top, grid.left, grid.bottom),
            Rect::new(grid.right, grid.top, clip.right, grid.bottom),
        ] {
            canvas.fill_ground(margin, ground);
        }

        // The cells, from the top-left corner of the grid.
        let mut cells = canvas.region(grid);
        let visible = cells.clip();
        if !visible.is_empty() {
            let paint = Paint {
                palette,
                ground: ground.below(origin.y),
                readable: *light == Some(palette.background),
            };
            // `visible` is inside the grid, so the divisions are not
            // negative.
            let columns =
                (visible.left / width) as usize..((visible.right - 1) / width + 1) as usize;
            for row in visible.top / height..=(visible.bottom - 1) / height {
                let cells_of_row = screen.row(row as u16);
                draw_row(
                    &mut cells,
                    font,
                    run,
                    cells_of_row,
                    columns.clone(),
                    row * height,
                    paint,
                );
            }
            draw_cursor(&mut cells, font, screen, caret, *cell);
        }
        mouse.bar().draw(canvas, ground, ui);
        // The flash of the bell, over all of it.
        if flash.is_some() {
            canvas.tint(canvas.clip(), palette.foreground, FLASH_TINT);
        }
    }
}

/// The grid of cells of `cell` pixels that fills a client area of `client`
/// pixels, without the strip of the scroll bar, of `bar` pixels, on its
/// right, and the margins of `margin` pixels on its left, above it and below
/// it: at least the smallest one of the terminal.
pub fn grid_size(client: Size, cell: Size, bar: u32, margin: u32) -> GridSize {
    let cells = |pixels: u32, cell: u32| u16::try_from(pixels / cell.max(1)).unwrap_or(u16::MAX);
    GridSize::new(
        cells(
            client.width.saturating_sub(bar).saturating_sub(margin),
            cell.width,
        )
        .max(MIN_SIZE.columns),
        cells(
            client.height.saturating_sub(margin.saturating_mul(2)),
            cell.height,
        )
        .max(MIN_SIZE.rows),
    )
}

/// The pixels of `columns` of `row` in a grid of `cell`, from its top-left
/// corner.
fn cells_area(cell: Size, row: u16, columns: Columns) -> Rect {
    let (width, height) = cell_size(cell);
    Rect::new(
        i32::from(columns.start) * width,
        i32::from(row) * height,
        i32::from(columns.end) * width,
        (i32::from(row) + 1) * height,
    )
}

/// The width and the height of `cell`, as coordinates. A cell is a few
/// dozen pixels.
fn cell_size(cell: Size) -> (i32, i32) {
    (cell.width as i32, cell.height as i32)
}

/// Whether `key` is only a modifier or a lock key, or Print Screen: they do
/// not remove the selection.
const fn is_modifier(key: u16) -> bool {
    matches!(
        key,
        // Shift, Ctrl, Alt, Caps Lock, Print Screen, the Windows keys, Num
        // Lock, Scroll Lock, and the left and right Shift, Ctrl and Alt.
        0x10..=0x12 | 0x14 | 0x2c | 0x5b | 0x5c | 0x90 | 0x91 | 0xa0..=0xa5
    )
}

/// What a key that goes down, and that no shortcut takes, does when no
/// program runs in the tab, because it ended or did not start, as in Windows
/// Terminal (ADR 0024): Enter, also with Shift, starts it again, and Ctrl+D,
/// also with Shift, closes the tab. With Alt, or AltGr, neither. The
/// shortcuts go first: by default, Ctrl+Shift+D duplicates the tab.
fn after_the_end(event: &KeyEvent) -> Option<TabAction> {
    let controls = event.controls;
    if controls.alt() {
        return None;
    }
    match event.key {
        VK_RETURN if !controls.ctrl() => Some(TabAction::RestartActive),
        VK_D if controls.ctrl() => Some(TabAction::Close),
        _ => None,
    }
}

/// A key that went down, in the lists of the view: its virtual-key code,
/// its place on the keyboard, and whether meiga took it outside a menu.
#[derive(Clone, Copy, Debug)]
struct DownKey {
    key: u16,
    /// The scan code, with 0x100 for the extended keys, or 0 if the event
    /// has none, as some messages that other programs post.
    place: u16,
    /// A shortcut took it, or meiga while no program ran or to put back a
    /// dragged tab or group, and not a menu: a menu, the explorer and the
    /// editing of a name do not take its repeats.
    shortcut: bool,
}

impl DownKey {
    fn of(event: &KeyEvent) -> Self {
        let place = match event.scan {
            0 => 0,
            scan if event.controls.contains(ControlKeys::ENHANCED) => scan | 0x100,
            scan => scan,
        };
        Self {
            key: event.key,
            place,
            shortcut: false,
        }
    }

    /// Whether `up`, a key that goes up, ends this one: it is the same key,
    /// or it is in the same place. A character without a key waiting for
    /// it, as the second one of a dead key and a key that do not join, has
    /// the key of its scan code, which may not be the one that goes up:
    /// with Num Lock on, ´ and the 2 of the keypad write ´2, and the 2
    /// comes with the key Down.
    fn ended_by(self, up: &KeyEvent) -> bool {
        let up = Self::of(up);
        self.key == up.key || (up.place != 0 && self.place == up.place)
    }
}

/// How a cell is drawn.
struct Style {
    font: FontStyle,
    text: Rgb,
    background: Rgb,
    /// Its background is the default one of the terminal: the program did
    /// not choose it, nor is the cell inverse or selected.
    default_background: bool,
    /// The colour of the underlines.
    underline: Rgb,
    /// The text is not drawn (SGR 8), nor its lines, only the background.
    hidden: bool,
    /// Text of its colours is not of the one that the program chose, but of
    /// another that reads well, while a drawing ([`is_drawing`]) is.
    adjusted: bool,
}

impl Style {
    /// How `cell` is drawn with the colours of `palette`. If `readable`, its
    /// text takes the colour that it needs to read well on its background
    /// ([`Rgb::readable_on`]), unless they were chosen for each other
    /// ([`go_together`]), or it is not text but a drawing.
    fn of(cell: &Cell, palette: &Palette, readable: bool) -> Self {
        let flags = cell.flags;
        let mut text = cell.fg.rgb(palette, palette.foreground);
        let mut background = cell.bg.rgb(palette, palette.background);
        let default_background = cell.bg == Color::Default
            && !flags.contains(CellFlags::INVERSE)
            && !flags.contains(CellFlags::SELECTED);
        if flags.contains(CellFlags::INVERSE) {
            mem::swap(&mut text, &mut background);
        }
        let mut adjusted = false;
        if readable && !go_together(cell) {
            let under = if flags.contains(CellFlags::SELECTED) {
                palette.selection
            } else {
                background
            };
            let read = text.readable_on(under);
            adjusted = read != text;
            if !is_drawing(cell) {
                text = read;
            }
        }
        if flags.contains(CellFlags::DIM) {
            text = text.mix(background, DIM);
        }
        // The selected text keeps its colour.
        if flags.contains(CellFlags::SELECTED) {
            background = palette.selection;
        }
        // As in Windows Terminal: the colour that the program gives the
        // underlines (SGR 58), as it is, without inverse nor dim; and
        // without one, the colour of the text (ADR 0052).
        let underline = match cell.underline {
            Color::Default => text,
            color => color.rgb(palette, palette.foreground),
        };
        Self {
            font: FontStyle {
                bold: flags.contains(CellFlags::BOLD),
                italic: flags.contains(CellFlags::ITALIC),
            },
            text,
            background,
            default_background,
            underline,
            hidden: flags.contains(CellFlags::HIDDEN),
            adjusted,
        }
    }
}

/// Whether the colours of the text and of the background of `cell` were
/// chosen for each other: the ones of the theme, or the ones that the
/// program gave, if both are the same with any theme. In the selection,
/// which has a background of its own, only the text of the theme is.
fn go_together(cell: &Cell) -> bool {
    let selected = cell.flags.contains(CellFlags::SELECTED);
    match (cell.fg, cell.bg) {
        // Inverse, the text has the colour of the background.
        (Color::Default, Color::Default) => !selected || !cell.flags.contains(CellFlags::INVERSE),
        (text, background) => !selected && is_exact(text) && is_exact(background),
    }
}

/// Whether `color` is the same one with any theme: one given by its
/// components, or of the cube or the greys of the palette.
const fn is_exact(color: Color) -> bool {
    matches!(color, Color::Rgb(_) | Color::Indexed(16..))
}

/// Whether `cell` has a drawing, whose colour has to be the one of what is
/// next to it, and not one that reads well: a separator of Powerline, which
/// goes from a background to another; or the blocks, of which the programs
/// make images, unless they have the colour of the text, or one of the 16
/// named ones on the default background, as a progress bar.
fn is_drawing(cell: &Cell) -> bool {
    match cell.char.grapheme().map(Grapheme::first) {
        Some('\u{e0b0}'..='\u{e0bf}') => true,
        Some('\u{2580}'..='\u{259f}' | '\u{1fb00}'..='\u{1fb94}') => {
            let written = match cell.fg {
                Color::Default => true,
                color => !is_exact(color) && cell.bg == Color::Default,
            };
            !written || cell.flags.contains(CellFlags::INVERSE)
        }
        _ => false,
    }
}

/// What the cells of a row are drawn with: the colours of the terminal; the
/// ground of the cells whose background is the default one, which is a
/// gradient while the view has one (subphase 8.3); and whether the text
/// changes to read well ([`Style::of`]), as on a light theme (ADR 0067).
#[derive(Clone, Copy)]
struct Paint<'a> {
    palette: &'a Palette,
    ground: Ground<'a>,
    readable: bool,
}

/// Draws `columns` of the row of `cells` whose top is at `top`: in runs of
/// cells with the same colours, also of the underlines, and styles, each
/// with one call to the font.
fn draw_row(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    run: &mut Vec<CellChar>,
    cells: &[Cell],
    columns: Range<usize>,
    top: i32,
    paint: Paint<'_>,
) {
    let (width, height) = cell_size(font.cell());
    let end = columns.end.min(cells.len());
    let mut start = columns.start;
    while start < end {
        let first = &cells[start];
        let style = Style::of(first, paint.palette, paint.readable);
        let drawing = is_drawing(first);
        let same = |cell: &Cell| {
            cell.fg == first.fg
                && cell.bg == first.bg
                && cell.underline == first.underline
                && cell.flags == first.flags
                && (!style.adjusted || is_drawing(cell) == drawing)
        };
        let stop = cells[start + 1..end]
            .iter()
            .position(|cell| !same(cell))
            .map_or(end, |count| start + 1 + count);
        run.clear();
        if style.hidden {
            run.resize(stop - start, CellChar::Blank);
        } else {
            run.extend(cells[start..stop].iter().map(|cell| cell.char));
        }
        // The columns of a row fit in a u16, and so their pixels in an i32.
        let left = start as i32 * width;
        let ground = if style.default_background {
            paint.ground
        } else {
            Ground::Flat(style.background)
        };
        font.draw_on(
            canvas,
            Point::new(left, top),
            run,
            style.font,
            style.text,
            ground,
        );
        if !style.hidden {
            let area = Rect::new(left, top, stop as i32 * width, top + height);
            draw_lines(
                canvas,
                first.flags,
                area,
                font.decorations(),
                [style.underline, style.text],
                font.cell(),
            );
        }
        start = stop;
    }
}

/// Draws the lines of the cells of `area` with `flags`: the underlines, in
/// the first of `colors`, and the strikeout, in the second one.
fn draw_lines(
    canvas: &mut Canvas<'_>,
    flags: CellFlags,
    area: Rect,
    decorations: Decorations,
    colors: [Rgb; 2],
    cell: Size,
) {
    let Decorations {
        underline,
        strikeout,
    } = decorations;
    let [color, strikeout_color] = colors;
    // A cell is a few dozen pixels.
    let thickness = underline.thickness as i32;
    let line = |canvas: &mut Canvas<'_>, top: u32, height: u32, color: Rgb| {
        let top = area.top + top as i32;
        canvas.fill(
            Rect::new(area.left, top, area.right, top + height as i32),
            color,
        );
    };
    if flags.contains(CellFlags::UNDERLINE) {
        line(canvas, underline.top, underline.thickness, color);
    }
    if flags.contains(CellFlags::DOUBLE_UNDERLINE) {
        // Two lines with a gap as thick as them, higher if they do not fit.
        let top = underline
            .top
            .min(cell.height.saturating_sub(3 * underline.thickness));
        line(canvas, top, underline.thickness, color);
        line(
            canvas,
            top + 2 * underline.thickness,
            underline.thickness,
            color,
        );
    }
    let top = area.top + underline.top as i32;
    if flags.contains(CellFlags::DOTTED_UNDERLINE) {
        // Dots as long as the line is thick, with gaps as long, at the same
        // places of the row however much of it a frame draws: from the left
        // of the window, not of the area.
        let period = 2 * thickness;
        let first = area.left - area.left.rem_euclid(period);
        for left in (first..area.right).step_by(period as usize) {
            let dot = Rect::new(
                left.max(area.left),
                top,
                (left + thickness).min(area.right),
                top + thickness,
            );
            canvas.fill(dot, color);
        }
    }
    if flags.contains(CellFlags::DASHED_UNDERLINE) {
        // A dash in the middle of each cell, two thirds of its width.
        let width = cell.width as i32;
        let dash = (width * 2 / 3).max(1);
        for left in (area.left..area.right).step_by(width.max(1) as usize) {
            let left = left + (width - dash) / 2;
            canvas.fill(Rect::new(left, top, left + dash, top + thickness), color);
        }
    }
    if flags.contains(CellFlags::UNDERCURL) {
        // A zigzag with a period of a cell, as high as the space below the
        // underline allows.
        let period = (cell.width as i32).max(4);
        let height = (cell.height as i32 / 8).max(thickness);
        let top = top.min(area.top + cell.height as i32 - height - thickness);
        let half = period / 2;
        for x in area.left..area.right {
            let phase = x.rem_euclid(period);
            let rise = if phase < half { phase } else { period - phase };
            let y = top + rise * height / half;
            canvas.fill(Rect::new(x, y, x + 1, y + thickness), color);
        }
    }
    if flags.contains(CellFlags::STRIKEOUT) {
        line(canvas, strikeout.top, strikeout.thickness, strikeout_color);
    }
}

/// Draws the cursor, if it is shown, over the cells that are already drawn.
fn draw_cursor(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    screen: &Screen,
    caret: &Caret,
    cell: Size,
) {
    let cursor = screen.cursor();
    if cursor.shape == CursorShape::Hidden || !caret.shown {
        return;
    }
    let cells = screen.row(cursor.row);
    let column = usize::from(cursor.column);
    let Some(under) = cells.get(column) else {
        return;
    };
    // Over a wide character, it takes its two cells.
    let wide = matches!(under.char, CellChar::WideLeft(_));
    let (width, height) = cell_size(cell);
    let (x, y) = (
        i32::from(cursor.column) * width,
        i32::from(cursor.row) * height,
    );
    let area = Rect::new(x, y, x + if wide { 2 * width } else { width }, y + height);
    if !area.intersects(canvas.clip()) {
        return;
    }
    let palette = screen.palette();
    let color = palette.cursor;
    let thickness = caret.thickness as i32;
    let shape = if caret.focused && !caret.editing {
        cursor.shape
    } else {
        CursorShape::HollowBlock
    };
    // Neither is thicker than the cells under it, which are what is drawn
    // again when it goes.
    match shape {
        CursorShape::Beam => {
            let right = area.right.min(x + thickness);
            canvas.fill(Rect { right, ..area }, color);
        }
        CursorShape::Underline => {
            let top = area.top.max(area.bottom - thickness);
            canvas.fill(Rect { top, ..area }, color);
        }
        CursorShape::HollowBlock => canvas.outline(area, caret.thickness, color),
        CursorShape::Block => {
            // The cells under it, with the colour of their background on the
            // one of the cursor.
            let style = Style::of(under, palette, false);
            let count = if wide { 2 } else { 1 };
            let mut chars = [CellChar::Blank; 2];
            if !style.hidden {
                for (char, cell) in chars.iter_mut().zip(&cells[column..]) {
                    *char = cell.char;
                }
            }
            font.draw(
                canvas,
                Point::new(x, y),
                &chars[..count],
                style.font,
                style.background,
                color,
            );
        }
        CursorShape::Hidden => {}
    }
}

/// How the cursor looks and blinks.
struct Caret {
    settings: CaretSettings,
    dpi: u32,
    /// The thickness of the bar, of the underline and of the outline, in
    /// pixels: the width of the caret of Windows, at the scale of the window.
    thickness: u32,
    focused: bool,
    /// Whether the keys go to the name of a tab or of a group, which is
    /// edited: the cursor looks then as without the focus, and does not
    /// blink (ADR 0031).
    editing: bool,
    /// When it started to blink: at the last activity. It stops after the
    /// timeout of the caret, shown.
    since: Instant,
    /// Whether it is drawn now: not in the hidden half of a blink.
    shown: bool,
}

impl Caret {
    fn new(dpi: u32, now: Instant) -> Self {
        let settings = window::caret_settings();
        Self {
            settings,
            dpi,
            thickness: blink::thickness(settings, dpi),
            focused: false,
            editing: false,
            since: now,
            shown: true,
        }
    }

    fn read_settings(&mut self) {
        self.settings = window::caret_settings();
        self.thickness = blink::thickness(self.settings, self.dpi);
    }

    fn set_dpi(&mut self, dpi: u32) {
        self.dpi = dpi;
        self.thickness = blink::thickness(self.settings, dpi);
    }

    /// Whether `cursor` is shown at `now`, and when that changes next, while
    /// it blinks. It only blinks if Windows allows it, if the window has the
    /// focus, if no name is edited and if the program did not ask for a
    /// steady cursor, and only until the timeout of the caret after the last
    /// activity.
    fn phase(&self, cursor: Cursor, now: Instant) -> (bool, Option<Instant>) {
        let blinks =
            self.focused && !self.editing && cursor.blinking && cursor.shape != CursorShape::Hidden;
        blink::phase(&self.settings, blinks, self.since, now)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use meiga_core::color::Rgb;
    use meiga_core::term::Terminal;
    use meiga_render::{Line, pixel};

    use super::*;

    /// The text and the background of the default palette, with which the
    /// tests draw.
    const FOREGROUND: Rgb = meiga_core::theme::DEFAULT.palette.foreground;
    const BACKGROUND: Rgb = meiga_core::theme::DEFAULT.palette.background;

    fn caret(blink: Option<Duration>) -> (Caret, Instant) {
        let now = Instant::now();
        let caret = Caret {
            settings: CaretSettings {
                blink,
                timeout: Duration::from_millis(5000),
                width: 1,
            },
            dpi: 96,
            thickness: 1,
            focused: true,
            editing: false,
            since: now,
            shown: true,
        };
        (caret, now)
    }

    const BAR: Cursor = Cursor {
        row: 0,
        column: 0,
        shape: CursorShape::Beam,
        blinking: true,
    };

    #[test]
    fn the_cursor_blinks_until_the_timeout_and_stays_shown() {
        let (caret, start) = caret(Some(Duration::from_millis(500)));
        let at = |ms| start + Duration::from_millis(ms);
        assert_eq!(caret.phase(BAR, at(0)), (true, Some(at(500))));
        assert_eq!(caret.phase(BAR, at(499)), (true, Some(at(500))));
        assert_eq!(caret.phase(BAR, at(500)), (false, Some(at(1000))));
        assert_eq!(caret.phase(BAR, at(1200)), (true, Some(at(1500))));
        assert_eq!(caret.phase(BAR, at(1700)), (false, Some(at(2000))));
        // The last change is the end, when it is shown for good.
        assert_eq!(caret.phase(BAR, at(4800)), (false, Some(at(5000))));
        assert_eq!(caret.phase(BAR, at(5000)), (true, None));
        assert_eq!(caret.phase(BAR, at(60_000)), (true, None));
    }

    #[test]
    fn the_cursor_does_not_blink_unless_everything_allows_it() {
        let (caret, now) = caret(Some(Duration::from_millis(500)));
        let steady = Cursor {
            blinking: false,
            ..BAR
        };
        assert_eq!(caret.phase(steady, now), (true, None));
        let hidden = Cursor {
            shape: CursorShape::Hidden,
            ..BAR
        };
        assert_eq!(caret.phase(hidden, now), (true, None));
        // Windows does not allow it, for example through Remote Desktop.
        let (still, now) = self::caret(None);
        assert_eq!(still.phase(BAR, now), (true, None));
        // Without the focus.
        let (mut unfocused, now) = self::caret(Some(Duration::from_millis(500)));
        unfocused.focused = false;
        assert_eq!(unfocused.phase(BAR, now), (true, None));
        // While the name of a tab is edited, whose caret blinks instead.
        let (mut editing, now) = self::caret(Some(Duration::from_millis(500)));
        editing.editing = true;
        assert_eq!(editing.phase(BAR, now), (true, None));
    }

    #[test]
    fn the_cursor_looks_as_without_the_focus_while_a_name_is_edited() {
        // A steady bar at the start of a row of four cells of 9 × 19 pixels.
        let mut terminal = Terminal::new(GridSize::new(4, 1));
        terminal.feed(b"\x1b[6 q");
        let mut screen = Screen::new();
        terminal.copy_damage(&mut screen);
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let mut draw = |caret: &Caret| {
            let mut pixels = vec![0; 36 * 19];
            let mut canvas = Canvas::new(&mut pixels, Size::new(36, 19), 36).unwrap();
            draw_cursor(&mut canvas, &mut font, &screen, caret, Size::new(9, 19));
            pixels
        };
        let at = |pixels: &[u32], x: usize, y: usize| pixels[y * 36 + x];
        let cursor = pixel(Palette::default().cursor);
        // With the focus, the bar, one pixel wide, on the left of the cell.
        let (mut caret, _) = caret(None);
        let bar = draw(&caret);
        assert_eq!((at(&bar, 0, 0), at(&bar, 0, 18)), (cursor, cursor));
        assert_eq!((at(&bar, 1, 0), at(&bar, 8, 18)), (0, 0));
        // While a name is edited, the outline of the cell, as without the
        // focus.
        caret.editing = true;
        let outline = draw(&caret);
        assert_eq!((at(&outline, 8, 0), at(&outline, 8, 18)), (cursor, cursor));
        assert_eq!(at(&outline, 4, 9), 0);
        caret.editing = false;
        caret.focused = false;
        assert_eq!(draw(&caret), outline);
    }

    #[test]
    fn the_cursor_is_as_thick_as_the_caret_but_stays_in_its_cell() {
        // A bar and an underline, 2 pixels thick and 30, in the second column
        // of the second of two rows, in cells of 9 × 19.
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let (mut caret, _) = caret(None);
        let cell = Rect::new(9, 19, 18, 38);
        for (shape, thickness, drawn) in [
            ("\x1b[6 q", 2, Rect::new(9, 19, 11, 38)),
            ("\x1b[4 q", 2, Rect::new(9, 36, 18, 38)),
            ("\x1b[6 q", 30, cell),
            ("\x1b[4 q", 30, cell),
        ] {
            caret.thickness = thickness;
            let mut terminal = Terminal::new(GridSize::new(4, 2));
            terminal.feed(format!("{shape}\x1b[2;2H").as_bytes());
            let mut screen = Screen::new();
            terminal.copy_damage(&mut screen);
            let mut pixels = vec![0; 36 * 38];
            let mut canvas = Canvas::new(&mut pixels, Size::new(36, 38), 36).unwrap();
            draw_cursor(&mut canvas, &mut font, &screen, &caret, Size::new(9, 19));
            for (index, &value) in pixels.iter().enumerate() {
                let at = Point::new(index as i32 % 36, index as i32 / 36);
                let wanted = drawn.contains_point(at);
                assert_eq!(value != 0, wanted, "{shape:?} {thickness} {at:?}");
            }
        }
    }

    #[test]
    fn the_cursor_is_as_wide_as_the_caret_at_the_scale_of_the_window() {
        let (mut caret, _) = caret(None);
        caret.set_dpi(192);
        assert_eq!((caret.dpi, caret.thickness), (192, 2));
        // The settings of Windows now, at that scale.
        caret.thickness = 99;
        caret.read_settings();
        assert_eq!(caret.settings, window::caret_settings());
        assert_eq!(caret.thickness, blink::thickness(caret.settings, 192));
    }

    #[test]
    fn the_grid_leaves_the_margins_and_the_strip_of_the_scroll_bar() {
        // At 100 %: 8 pixels on the left, above and below the grid, and the
        // strip of 12 on its right, with cells of 9 × 19: 1000 - 8 - 12 is
        // 108 columns and 8 pixels, and 600 - 16, 30 rows and 14.
        assert_eq!((margin_at(96), grid_origin(96)), (8, Point::new(8, 8)));
        let cell = Size::new(9, 19);
        assert_eq!(
            grid_size(Size::new(1000, 600), cell, 12, 8),
            GridSize::new(108, 30)
        );
        // The margins follow the scale, but not the zoom; a scale of its own,
        // as 110 % (106 dpi), rounds to the nearest pixel: 8.83 is 9.
        assert_eq!([120, 144, 168, 192].map(margin_at), [10, 12, 14, 16]);
        assert_eq!(margin_at(106), 9);
        // Without room, the smallest grid of the terminal.
        assert_eq!(grid_size(Size::new(10, 10), cell, 12, 8), MIN_SIZE);
    }

    #[test]
    fn the_grid_starts_after_the_margins() {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed("\u{2588}".as_bytes());
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let (width, height) = (cell.width, cell.height);
        let client = Size::new(8 + 4 * width + 12, 8 + 2 * height + 8);
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts,
            font,
            FontChoice::default(),
            96,
            client,
            Shortcuts::new(&[]),
        );
        assert_eq!(view.window_grid(), GridSize::new(4, 2));
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        let mut pixels = vec![0; client.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, client, client.width as usize).unwrap();
        view.draw(&mut canvas);
        let at = |x: u32, y: u32| pixels[(y * client.width + x) as usize];
        let (background, text) = (pixel(BACKGROUND), pixel(FOREGROUND));
        // The margins above and on the left, and the block of the first
        // cell, from (8, 8).
        assert_eq!(at(0, 0), background);
        assert_eq!(at(7, 8), background);
        assert_eq!(at(8, 7), background);
        assert_eq!(at(8, 8), text);
        assert_eq!(at(7 + width, 7 + height), text);
        // Below it, the empty cell of the second row, and the margin below
        // the grid; on the right, the strip of the scroll bar.
        assert_eq!(at(8, 8 + height), background);
        assert_eq!(at(8, 8 + 2 * height), background);
        assert_eq!(at(client.width - 1, 8), background);
        // The frames draw the cells where they are.
        let (w, h) = (width as i32, height as i32);
        assert_eq!(
            view.area(1, Columns::new(2, 3)),
            Rect::new(8 + 2 * w, 8 + h, 8 + 3 * w, 8 + 2 * h)
        );
    }

    #[test]
    fn the_rows_that_moved_are_given_in_pixels_of_the_window() {
        // Five rows, in a view that starts at the row of pixels 30 of the
        // window, as below the tab bar.
        let mut terminal = Terminal::new(GridSize::new(20, 5));
        terminal.feed(b"\x1b[?25lone\r\ntwo\r\nthree\r\nfour\r\nfive");
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let client = Size::new(8 + 20 * cell.width + 12, 8 + 5 * cell.height + 8);
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts,
            font,
            FontChoice::default(),
            96,
            client,
            Shortcuts::new(&[]),
        );
        view.screen.follow_moves(true);
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        assert!(!view.note_moved(Point::new(0, 30)));
        view.screen.clear_changes();

        lock(&view.shared).terminal.feed(b"\r\nsix");
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        assert!(view.note_moved(Point::new(0, 30)));
        let (w, h) = (cell.width as i32, cell.height as i32);
        let rows = |rows: Range<i32>, columns: i32| {
            Rect::new(8, 38 + rows.start * h, 8 + columns * w, 38 + rows.end * h)
        };
        assert_eq!((view.moved.top, view.moved.height), (38, cell.height));
        let up = [Some(1), Some(2), Some(3), Some(4), None];
        assert_eq!(view.moved.origins, up);
        // The new row is drawn, and the strip of the scroll bar, beside the
        // rows. The window scrolls as far as the longest text goes.
        let right = client.width as i32;
        let strip = Rect::new(right - 12, 38, right, 38 + 5 * h);
        assert_eq!(view.moved.stale.rects(), [rows(4..5, 20), strip]);
        assert_eq!(view.moved.scroll, Some((rows(0..5, 5), -h)));
        assert_eq!(view.moved.unscrolled.rects(), [rows(4..5, 5)]);
        view.screen.clear_changes();

        // The view goes up in the history, so the rows go down, and nothing is
        // left of before.
        lock(&view.shared).terminal.scroll(Scroll::Rows(1));
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        assert!(view.note_moved(Point::new(0, 30)));
        let down = [None, Some(0), Some(1), Some(2), Some(3)];
        assert_eq!(view.moved.origins, down);
        assert_eq!(view.moved.stale.rects(), [rows(0..1, 20), strip]);
        assert_eq!(view.moved.scroll, Some((rows(0..5, 5), h)));
        assert_eq!(view.moved.unscrolled.rects(), [rows(0..1, 5)]);
        view.screen.clear_changes();

        // Beside a column of tabs of 200 pixels, which the rows take with
        // them, as they move from one side of the window to the other: what
        // is beside them there is drawn again.
        lock(&view.shared).terminal.scroll(Scroll::Rows(-1));
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        assert!(view.note_moved(Point::new(200, 30)));
        let beside = |area: Rect| area.offset(Point::new(200, 0));
        let column = Rect::new(0, 38, 200, 38 + 5 * h);
        assert_eq!(
            view.moved.stale.rects(),
            [beside(rows(4..5, 20)), beside(strip), column]
        );
        assert_eq!(view.moved.scroll, Some((beside(rows(0..5, 5)), -h)));
    }

    #[test]
    fn a_frame_draws_the_cells_of_its_area_also_from_the_middle_of_a_row() {
        // Three rows of red, green and blue cells, without the cursor.
        let mut terminal = Terminal::new(GridSize::new(4, 3));
        terminal.feed(b"\x1b[?25l\x1b[41m    \r\n\x1b[42m    \r\n\x1b[44m    \x1b[0m");
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let height = font.cell().height;
        let client = Size::new(8 + 4 * font.cell().width + 12, 8 + 3 * height + 8);
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts,
            font,
            FontChoice::default(),
            96,
            client,
            Shortcuts::new(&[]),
        );
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        let palette = view.palette().clone();
        let [red, green, blue] = [1, 2, 4].map(|index| pixel(palette.colors[index]));
        // The first column of the grid, at `y`.
        let at = |pixels: &[u32], y: u32| pixels[(y * client.width + 8) as usize];
        let mut pixels = vec![0; client.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, client, client.width as usize).unwrap();
        view.draw(&mut canvas);
        let middle = |row: u32| 8 + row * height + height / 2;
        assert_eq!(
            [0, 1, 2].map(|row| at(&pixels, middle(row))),
            [red, green, blue]
        );
        // A frame whose area starts 3 pixels into the second row, and ends 2
        // pixels into the third one, draws their cells there, and nothing
        // else.
        pixels.fill(0);
        let mut canvas = Canvas::new(&mut pixels, client, client.width as usize).unwrap();
        let area = Rect::new(
            0,
            (8 + height + 3) as i32,
            client.width as i32,
            (8 + 2 * height + 2) as i32,
        );
        view.draw(&mut canvas.clipped(area));
        assert_eq!(at(&pixels, 8 + height + 3), green);
        assert_eq!(at(&pixels, 8 + 2 * height + 1), blue);
        assert_eq!(at(&pixels, 8 + height + 2), 0);
        assert_eq!(at(&pixels, 8 + 2 * height + 2), 0);
    }

    #[test]
    fn new_colours_or_a_new_scale_draw_the_whole_view_again() {
        let terminal = Terminal::new(GridSize::new(4, 2));
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let blending = meiga_render::Blending {
            gamma: 2.2,
            contrast: 1.0,
        };
        font.set_blending(blending);
        let cell = font.cell();
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts,
            font,
            FontChoice::default(),
            96,
            Size::new(400, 300),
            Shortcuts::new(&[]),
        );
        // Other colours of the window, once.
        view.redraw = false;
        view.set_theme(&theme::NOITE, false);
        assert!(view.redraw);
        view.redraw = false;
        view.set_theme(&theme::NOITE, false);
        assert!(!view.redraw);
        // A new scale: a font for it, bigger, with the same gamma and
        // contrast.
        view.dpi_changed(144);
        assert!(view.redraw);
        assert!(view.cell().height > cell.height);
        assert_eq!(view.font.blending(), blending);
    }

    #[test]
    fn a_new_font_of_the_configuration_keeps_the_zoom() {
        let terminal = Terminal::new(GridSize::new(4, 2));
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let meiga = font.family().to_owned();
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts.clone(),
            font,
            FontChoice::default(),
            96,
            Size::new(400, 300),
            Shortcuts::new(&[]),
        );
        let blending = meiga_render::Blending {
            gamma: 2.2,
            contrast: 1.0,
        };
        view.set_blending(blending);
        view.set_builtin_glyphs(false);
        view.zoom(2);
        assert_eq!(view.points, 14);
        // 12 points and two more become 10 and two more, with the same
        // gamma and contrast, and the font drawing every character.
        let consolas = FontChoice {
            family: Some("Consolas".to_owned()),
            size: 10,
        };
        view.redraw = false;
        assert_eq!(view.set_font(Some(fonts.clone()), consolas), "Consolas");
        assert_eq!((view.points, view.family()), (12, "Consolas"));
        assert!(view.redraw);
        assert_eq!(view.font.blending(), blending);
        assert!(!view.font.builtin_glyphs());
        // Within the sizes of the zoom.
        view.zoom(100);
        let big = FontChoice {
            family: None,
            size: 70,
        };
        view.set_font(None, big);
        assert_eq!(view.points, 72);
        view.zoom(-100);
        view.set_font(Some(fonts.clone()), FontChoice::default());
        assert_eq!(view.points, 6);
        // A family that is not installed: the ones of meiga.
        let missing = FontChoice {
            family: Some("No Font of meiga".to_owned()),
            size: 12,
        };
        assert_eq!(view.set_font(Some(fonts), missing), meiga);
        // The look changes once.
        let changes: [fn(&mut TerminalView); 2] = [
            |view| view.set_blending(meiga_render::BLENDING),
            |view| view.set_builtin_glyphs(true),
        ];
        for change in changes {
            view.redraw = false;
            change(&mut view);
            assert!(view.redraw);
            view.redraw = false;
            change(&mut view);
            assert!(!view.redraw);
        }
    }

    #[test]
    fn on_the_gradient_each_row_of_the_default_background_has_its_colour() {
        // A blank cell, a blue one and an inverse one; and an empty row.
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(b" \x1b[44m \x1b[0;7m \x1b[0m");
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let (width, height) = (cell.width, cell.height);
        let client = Size::new(8 + 4 * width + 12, 8 + 2 * height + 8);
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts,
            font,
            FontChoice::default(),
            96,
            client,
            Shortcuts::new(&[]),
        );
        let gradient = theme::DEFAULT.gradient;
        view.set_theme(&theme::DEFAULT, true);
        lock(&view.shared).terminal.copy_damage(&mut view.screen);
        let mut pixels = vec![0; client.area() as usize];
        let mut draw = |view: &mut TerminalView| {
            let mut canvas = Canvas::new(&mut pixels, client, client.width as usize).unwrap();
            view.draw(&mut canvas);
            pixels.clone()
        };
        let drawn = draw(&mut view);
        let at = |x: u32, y: u32| drawn[(y * client.width + x) as usize];
        let row = |y: u32| pixel(gradient.at(y, client.height));
        // From the top of the view to its bottom: the margins, the strip of
        // the scroll bar, the blank cells and the empty row.
        assert_eq!(at(0, 0), pixel(gradient.top));
        assert_eq!(at(0, client.height - 1), pixel(gradient.bottom));
        assert_eq!(at(3, 8 + height), row(8 + height));
        assert_eq!(at(client.width - 1, 20), row(20));
        for y in [8, 8 + height - 1, 8 + height, 8 + 2 * height - 1] {
            assert_eq!(at(8, y), row(y), "{y}");
        }
        // The cursor is in the fourth cell of the first row.
        for y in [8 + height, 8 + 2 * height - 1] {
            assert_eq!(at(8 + 3 * width, y), row(y), "{y}");
        }
        // The colours of the program, as they are.
        let palette = view.palette().clone();
        assert_eq!(at(8 + width, 8), pixel(palette.colors[4]));
        assert_eq!(at(8 + width, 7 + height), pixel(palette.colors[4]));
        assert_eq!(at(8 + 2 * width, 8), pixel(FOREGROUND));
        // The tab of the terminal on the bar is joined to its top.
        assert_eq!(view.tab_palette().background, gradient.top);
        assert_eq!(view.tab_palette().foreground, FOREGROUND);
        // Another gradient draws the whole view again, in its colours.
        let noite = Theme {
            gradient: theme::NOITE.gradient,
            ..theme::DEFAULT.clone()
        };
        view.redraw = false;
        view.set_theme(&noite, true);
        assert!(view.redraw);
        assert_eq!(draw(&mut view)[0], pixel(noite.gradient.top));
        view.set_theme(&theme::DEFAULT, true);
        // Once the program changes the background, it is a colour, also for
        // the tab.
        let other = Rgb::new(0x10, 0x20, 0x30);
        {
            let mut shared = lock(&view.shared);
            shared.terminal.feed(b"\x1b]11;rgb:10/20/30\x07");
            shared.terminal.copy_damage(&mut view.screen);
        }
        let drawn = draw(&mut view);
        assert_eq!(drawn[0], pixel(other));
        assert_eq!(drawn[drawn.len() - 1], pixel(other));
        assert_eq!(view.tab_palette().background, other);
        // Another height draws the whole view again, with the gradient; and
        // without it, the tab has the background of the terminal.
        view.redraw = false;
        view.resized(Size::new(client.width, client.height + 1));
        assert!(view.redraw);
        view.set_theme(&theme::DEFAULT, false);
        view.redraw = false;
        view.resized(client);
        assert!(!view.redraw);
        assert!(matches!(view.tab_palette(), Cow::Borrowed(_)));
    }

    #[test]
    fn a_dotted_underline_keeps_its_dots_when_a_frame_draws_part_of_it() {
        // Four cells of 9 × 19 pixels, as at a scale of 100 %.
        let cell = Size::new(9, 19);
        let size = Size::new(36, 19);
        for thickness in [1, 2] {
            let decorations = Decorations {
                underline: Line { top: 15, thickness },
                strikeout: Line { top: 9, thickness },
            };
            let draw = |area: Rect| {
                let mut pixels = vec![0; 36 * 19];
                let mut canvas = Canvas::new(&mut pixels, size, 36).unwrap();
                let flags = CellFlags::DOTTED_UNDERLINE;
                let colors = [FOREGROUND, FOREGROUND];
                draw_lines(&mut canvas, flags, area, decorations, colors, cell);
                pixels[15 * 36..16 * 36].to_vec()
            };
            let whole = draw(Rect::new(0, 0, 36, 19));
            let dots: Vec<bool> = whole.iter().map(|&p| p == pixel(FOREGROUND)).collect();
            let expected: Vec<bool> = (0..36).map(|x| x % (2 * thickness) < thickness).collect();
            assert_eq!(dots, expected, "thickness {thickness}");
            // A frame that draws only the second and the third cell, which
            // start at an odd pixel, draws the same dots there.
            let part = draw(Rect::new(9, 0, 27, 19));
            assert_eq!(part[9..27], whole[9..27], "thickness {thickness}");
            assert!(part[..9].iter().chain(&part[27..]).all(|&p| p == 0));
        }
    }

    #[test]
    fn styles_give_the_colours_of_the_text_and_its_background() {
        let palette = Palette::default();
        let cell = |fg, bg, flags| Cell {
            char: CellChar::Narrow('a'.into()),
            fg,
            bg,
            underline: Color::Default,
            flags,
        };
        let plain = Style::of(
            &cell(Color::Default, Color::Default, CellFlags::empty()),
            &palette,
            false,
        );
        assert_eq!((plain.text, plain.background), (FOREGROUND, BACKGROUND));
        assert_eq!(plain.underline, FOREGROUND);
        assert_eq!(plain.font, FontStyle::REGULAR);
        assert!(plain.default_background);
        // Selected, its background is the one of the selection.
        let selected = Style::of(
            &cell(Color::Default, Color::Default, CellFlags::SELECTED),
            &palette,
            false,
        );
        assert_eq!(selected.background, palette.selection);
        assert!(!selected.default_background);

        let red = palette.colors[1];
        let inverse = Style::of(
            &cell(
                Color::Indexed(1),
                Color::Default,
                CellFlags::INVERSE | CellFlags::BOLD,
            ),
            &palette,
            false,
        );
        assert_eq!((inverse.text, inverse.background), (BACKGROUND, red));
        assert_eq!(inverse.underline, BACKGROUND);
        assert!(inverse.font.bold && !inverse.font.italic);
        assert!(!inverse.default_background);

        let rgb = Rgb::new(10, 20, 30);
        let dim = Style::of(
            &cell(
                Color::Rgb(rgb),
                Color::Indexed(15),
                CellFlags::DIM | CellFlags::HIDDEN,
            ),
            &palette,
            false,
        );
        assert_eq!(dim.text, rgb.mix(palette.colors[15], DIM));
        assert_eq!(dim.underline, dim.text);
        assert_eq!(dim.background, palette.colors[15]);
        assert!(dim.hidden);
        assert!(!dim.default_background);

        // An underline of its own colour, as it is, without inverse nor dim.
        let own = Style::of(
            &Cell {
                underline: Color::Indexed(2),
                ..cell(
                    Color::Default,
                    Color::Default,
                    CellFlags::INVERSE | CellFlags::DIM | CellFlags::UNDERCURL,
                )
            },
            &palette,
            false,
        );
        assert_eq!(own.underline, palette.colors[2]);
    }

    /// A cell with `c`, of text `fg` on `bg` with `flags`.
    fn cell_of(c: char, fg: Color, bg: Color, flags: CellFlags) -> Cell {
        Cell {
            char: CellChar::Narrow(c.into()),
            fg,
            bg,
            underline: Color::Default,
            flags,
        }
    }

    #[test]
    fn the_text_that_a_light_theme_would_hide_takes_a_colour_that_reads_well() {
        // The paper of the theme, and a text of the theme that does not read
        // well on it, as one of the user can have.
        let light = Palette {
            foreground: Rgb::new(0x93, 0xa1, 0xa1),
            ..theme::CLAREIRA.palette.clone()
        };
        let (paper, selection) = (light.background, light.selection);
        let plain = CellFlags::empty();
        let style = |fg, bg, flags| Style::of(&cell_of('a', fg, bg, flags), &light, true);
        let grey = |level| Rgb::new(level, level, level);

        // The white of the palette and a light colour of the program, on the
        // default background; the text of the theme on a dark one of the
        // program; and the white, inverse: it is the background, and the
        // text, the paper.
        let [white, pale] = [light.colors[7], grey(0xe6)];
        for (fg, bg, flags, text, under) in [
            (Color::Indexed(7), Color::Default, plain, white, paper),
            (Color::Rgb(pale), Color::Default, plain, pale, paper),
            (
                Color::Default,
                Color::Rgb(grey(0x66)),
                plain,
                light.foreground,
                grey(0x66),
            ),
            (
                Color::Indexed(7),
                Color::Default,
                CellFlags::INVERSE,
                paper,
                white,
            ),
            // Selected, on the colour of the selection: also two colours of
            // the program, and the text of the theme if it is inverse.
            (
                Color::Rgb(grey(0xff)),
                Color::Rgb(grey(0x00)),
                CellFlags::SELECTED,
                grey(0xff),
                selection,
            ),
            (
                Color::Default,
                Color::Default,
                CellFlags::SELECTED | CellFlags::INVERSE,
                paper,
                selection,
            ),
        ] {
            let what = format!("{fg:?} on {bg:?}, {flags:?}");
            let style = style(fg, bg, flags);
            assert!(!text.reads_on(under), "{what}");
            assert_eq!(style.background, under, "{what}");
            assert_eq!(style.text, text.readable_on(under), "{what}");
            assert!(style.text.reads_on(under) && style.adjusted, "{what}");
            // The lines go with the text.
            assert_eq!(style.underline, style.text, "{what}");
        }

        // What reads well already is as it was, and what was chosen to go
        // together too, however little it reads: the text of the theme on its
        // background, also selected or inverse, and two colours of the
        // program.
        let blue = light.colors[4];
        for (fg, bg, flags, text) in [
            (Color::Indexed(4), Color::Default, plain, blue),
            (Color::Default, Color::Default, plain, light.foreground),
            (
                Color::Default,
                Color::Default,
                CellFlags::SELECTED,
                light.foreground,
            ),
            (Color::Default, Color::Default, CellFlags::INVERSE, paper),
            (Color::Rgb(pale), Color::Indexed(16 + 215), plain, pale),
        ] {
            let what = format!("{fg:?} on {bg:?}, {flags:?}");
            let style = style(fg, bg, flags);
            assert_eq!(style.text, text, "{what}");
            assert!(!style.adjusted, "{what}");
        }

        // Dim text is dim after that, and an underline of its own colour
        // keeps it.
        let cell = Cell {
            underline: Color::Indexed(15),
            ..cell_of('a', Color::Indexed(7), Color::Default, CellFlags::DIM)
        };
        let dim = Style::of(&cell, &light, true);
        assert_eq!(dim.text, white.readable_on(paper).mix(paper, DIM));
        assert_eq!(dim.underline, light.colors[15]);
        // And none of this without `readable`.
        let same = Style::of(&cell, &light, false);
        assert_eq!(same.text, white.mix(paper, DIM));
        assert!(!same.adjusted);
    }

    #[test]
    fn the_drawings_keep_their_colour_where_the_text_changes() {
        let palette = &theme::CLAREIRA.palette;
        let (plain, inverse) = (CellFlags::empty(), CellFlags::INVERSE);
        let pale = Color::Rgb(Rgb::new(0xe6, 0xe6, 0xe6));
        let dark = Color::Rgb(Rgb::new(0x20, 0x20, 0x20));
        let (white, none) = (Color::Indexed(7), Color::Default);
        for (chars, fg, bg, flags, keeps) in [
            // The separators of Powerline, always, and the blocks of an image.
            ("\u{e0b0}\u{e0bf}", white, none, plain, true),
            (
                "\u{2580}\u{259f}\u{1fb00}\u{1fb94}",
                pale,
                none,
                plain,
                true,
            ),
            ("\u{2588}", white, Color::Indexed(3), plain, true),
            ("\u{2588}", white, none, inverse, true),
            // A bar of one of the 16 colours, or of the one of the text; and
            // the lines of a box, which are as thin as letters.
            ("\u{2588}", white, none, plain, false),
            ("\u{2588}", none, dark, plain, false),
            ("\u{2500}\u{257f}\u{e0c0}\u{e0af}", pale, none, plain, false),
            ("\u{25a0}\u{1fb95}a", pale, none, plain, false),
        ] {
            for c in chars.chars() {
                let cell = cell_of(c, fg, bg, flags);
                let style = Style::of(&cell, palette, true);
                let before = Style::of(&cell, palette, false);
                let what = format!("{c:?}, {fg:?} on {bg:?}, {flags:?}");
                assert!(style.adjusted, "{what}");
                assert_eq!(style.text == before.text, keeps, "{what}");
            }
        }
    }

    #[test]
    fn a_double_underline_has_two_lines_with_a_gap_as_thick_as_them() {
        // A cell of 9 × 19 pixels, as at a scale of 100 %.
        let cell = Size::new(9, 19);
        for (top, thickness, first, second) in [
            (15, 1, 15, 17),
            // Too low for the second one: both go higher, so that it fits.
            (17, 1, 16, 18),
            (16, 2, 13, 17),
        ] {
            let decorations = Decorations {
                underline: Line { top, thickness },
                strikeout: Line { top: 9, thickness },
            };
            let mut pixels = vec![0; 9 * 19];
            let mut canvas = Canvas::new(&mut pixels, cell, 9).unwrap();
            let flags = CellFlags::DOUBLE_UNDERLINE;
            let area = Rect::new(0, 0, 9, 19);
            let colors = [FOREGROUND, FOREGROUND];
            draw_lines(&mut canvas, flags, area, decorations, colors, cell);
            let rows: Vec<u32> = (0..19)
                .filter(|&y| pixels[y as usize * 9] == pixel(FOREGROUND))
                .collect();
            let expected: Vec<u32> = (first..first + thickness)
                .chain(second..second + thickness)
                .collect();
            assert_eq!(rows, expected, "top {top}, thickness {thickness}");
        }
    }

    #[test]
    fn a_run_of_cells_ends_where_their_colours_or_their_styles_change() {
        // Three red cells; green; green on blue; and the same, inverse.
        let mut terminal = Terminal::new(GridSize::new(6, 1));
        terminal.feed(b"\x1b[31mMMM\x1b[32mM\x1b[44mM\x1b[7mM");
        let mut screen = Screen::new();
        terminal.copy_damage(&mut screen);
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let width = 6 * cell.width;
        let mut pixels = vec![0; (width * cell.height) as usize];
        let size = Size::new(width, cell.height);
        let mut canvas = Canvas::new(&mut pixels, size, width as usize).unwrap();
        let mut run = Vec::new();
        let palette = screen.palette();
        draw_row(
            &mut canvas,
            &mut font,
            &mut run,
            screen.row(0),
            0..6,
            0,
            Paint {
                palette,
                ground: Ground::Flat(palette.background),
                readable: false,
            },
        );
        let [red, green, blue] = [1, 2, 4].map(|index| pixel(palette.colors[index]));
        // The pixels of the cell at `column`, and its top-left corner.
        let cell_pixels = |column: u32| -> Vec<u32> {
            (0..cell.height)
                .flat_map(|y| {
                    let start = (y * width + column * cell.width) as usize;
                    pixels[start..start + cell.width as usize].to_vec()
                })
                .collect()
        };
        assert!((0..3).all(|column| cell_pixels(column).contains(&red)));
        assert!(cell_pixels(3).contains(&green) && !cell_pixels(3).contains(&red));
        assert_eq!(cell_pixels(4)[0], blue);
        assert_eq!(cell_pixels(5)[0], green);
    }

    #[test]
    fn a_run_of_cells_ends_where_a_drawing_keeps_the_colour_that_the_text_changes() {
        // Two letters, two blocks and a letter of the same light colour.
        let mut terminal = Terminal::new(GridSize::new(5, 1));
        terminal.feed("\x1b[38;2;230;230;230mMM\u{2588}\u{2588}M".as_bytes());
        let _ = terminal.set_theme(theme::CLAREIRA.palette.clone());
        let mut screen = Screen::new();
        terminal.copy_damage(&mut screen);
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let width = 5 * cell.width;
        let palette = screen.palette();
        let light = Rgb::new(230, 230, 230);
        let [light, dark] = [light, light.readable_on(palette.background)].map(pixel);
        let mut draw = |readable: bool| -> Vec<Vec<u32>> {
            let mut pixels = vec![0; (width * cell.height) as usize];
            let size = Size::new(width, cell.height);
            let mut canvas = Canvas::new(&mut pixels, size, width as usize).unwrap();
            let paint = Paint {
                palette,
                ground: Ground::Flat(palette.background),
                readable,
            };
            let run = &mut Vec::new();
            draw_row(&mut canvas, &mut font, run, screen.row(0), 0..5, 0, paint);
            // The pixels of each cell.
            (0..5)
                .map(|column| {
                    (0..cell.height)
                        .flat_map(|y| {
                            let start = (y * width + column * cell.width) as usize;
                            pixels[start..start + cell.width as usize].to_vec()
                        })
                        .collect()
                })
                .collect()
        };
        let cells = draw(true);
        for column in [0, 1, 4] {
            assert!(cells[column].contains(&dark), "{column}");
            assert!(!cells[column].contains(&light), "{column}");
        }
        for column in [2, 3] {
            assert!(cells[column].iter().all(|&p| p == light), "{column}");
        }
        // Without `readable`, all of them have the same colour.
        let cells = draw(false);
        assert!(cells.iter().all(|cell| cell.contains(&light)));
        assert!(!cells.concat().contains(&dark));
    }

    #[test]
    fn the_text_changes_only_on_the_background_of_a_light_theme() {
        // A light text on the default background.
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(b"\x1b[?25l\x1b[97mMMMM");
        let shared = Arc::new(Mutex::new(Shared::new(terminal)));
        let fonts = FontSystem::new().unwrap();
        let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let client = Size::new(8 + 4 * cell.width + 12, 8 + 2 * cell.height + 8);
        let mut view = TerminalView::new(
            TabTerminal {
                shared,
                input: None,
            },
            fonts,
            font,
            FontChoice::default(),
            96,
            client,
            Shortcuts::new(&[]),
        );
        // Whether the view draws the text in `color`, after the program
        // wrote `output`, with the colours of `theme`.
        let mut shows = |theme: &Theme, gradient: bool, output: &[u8], color: Rgb| {
            {
                let mut shared = lock(&view.shared);
                let _ = shared.terminal.set_theme(theme.palette.clone());
                shared.terminal.feed(output);
                shared.terminal.copy_damage(&mut view.screen);
            }
            view.set_theme(theme, gradient);
            let mut pixels = vec![0; client.area() as usize];
            let mut canvas = Canvas::new(&mut pixels, client, client.width as usize).unwrap();
            view.draw(&mut canvas);
            pixels.contains(&pixel(color))
        };
        let (dark, light) = (&theme::DEFAULT, &theme::DEFAULT_LIGHT);
        let white = Rgb::WHITE;
        let ink = white.readable_on(light.palette.background);
        assert!(shows(dark, false, b"", white));
        assert!(!shows(light, false, b"", white));
        assert!(shows(light, false, b"", ink));
        assert!(shows(light, true, b"", ink));
        // Once the program has a background of its own, its colours are the
        // ones that it chose, until it puts back the one of the theme.
        let other = b"\x1b]11;rgb:f0/f0/f0\x07";
        assert!(shows(light, false, other, white));
        assert!(!shows(light, false, b"", ink));
        assert!(shows(light, false, b"\x1b]111\x07", ink));
        // And as before with a dark theme again.
        assert!(shows(dark, true, b"", white));
        assert!(!shows(dark, true, b"", ink));
    }

    #[test]
    fn underlines_take_their_own_colour_and_the_strikeout_the_one_of_the_text() {
        // Underlined in red; in green, which is all that changes; in the
        // colour of the text, with inverse; and only struck out, with the
        // red of the underlines.
        let mut terminal = Terminal::new(GridSize::new(4, 1));
        terminal.feed(b"\x1b[4;58;2;255;0;0ma\x1b[58;2;0;255;0mb\x1b[7;59mc");
        terminal.feed(b"\x1b[27;24;9;58;2;255;0;0md");
        let mut screen = Screen::new();
        terminal.copy_damage(&mut screen);
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
        let cell = font.cell();
        let width = 4 * cell.width;
        let mut pixels = vec![0; (width * cell.height) as usize];
        let size = Size::new(width, cell.height);
        let mut canvas = Canvas::new(&mut pixels, size, width as usize).unwrap();
        let mut run = Vec::new();
        let palette = screen.palette();
        draw_row(
            &mut canvas,
            &mut font,
            &mut run,
            screen.row(0),
            0..4,
            0,
            Paint {
                palette,
                ground: Ground::Flat(palette.background),
                readable: false,
            },
        );
        let Decorations {
            underline,
            strikeout,
        } = font.decorations();
        // The middle of the cell at `column`, in the row `y`.
        let at = |column: u32, y: u32| {
            pixels[(y * width + column * cell.width + cell.width / 2) as usize]
        };
        let (red, green) = (Rgb::new(255, 0, 0), Rgb::new(0, 255, 0));
        assert_eq!(at(0, underline.top), pixel(red));
        assert_eq!(at(1, underline.top), pixel(green));
        assert_eq!(at(2, underline.top), pixel(BACKGROUND));
        assert_eq!(at(3, strikeout.top), pixel(FOREGROUND));
        assert_ne!(at(3, underline.top), pixel(red));
    }

    #[test]
    fn a_key_that_goes_up_ends_the_ones_with_its_key_or_in_its_place() {
        let event = |key, scan, controls, down| KeyEvent {
            key,
            scan,
            character: 0,
            unshifted: 0,
            down,
            controls,
            repeat: 1,
        };
        let keypad = ControlKeys::NUM_LOCK;
        let extended = ControlKeys::NUM_LOCK | ControlKeys::ENHANCED;
        // With Num Lock on, ´ and the 2 of the keypad write ´2: the ´ comes
        // with the key of the 2, and the 2 alone, with the key of its scan
        // code, Down. The 2 goes up with its own key, and ends both.
        let two = DownKey::of(&event(0x62, 0x50, keypad, true));
        let alone = DownKey::of(&event(0x28, 0x50, keypad, true));
        let two_up = event(0x62, 0x50, keypad, false);
        assert!(two.ended_by(&two_up) && alone.ended_by(&two_up));
        // The arrow Down has the same scan code, but it is an extended key,
        // somewhere else: the 2 does not end it, and its key ends both Downs.
        let arrow = DownKey::of(&event(0x28, 0x50, extended, true));
        let arrow_up = event(0x28, 0x50, extended, false);
        assert!(!arrow.ended_by(&two_up) && !two.ended_by(&arrow_up));
        assert!(arrow.ended_by(&arrow_up) && alone.ended_by(&arrow_up));
        // Without a scan code, as in some messages that other programs post,
        // only the key counts.
        let posted = DownKey::of(&event(0x28, 0, extended, true));
        assert!(!posted.ended_by(&event(0x26, 0, extended, false)));
        assert!(posted.ended_by(&event(0x28, 0, extended, false)));
    }

    #[test]
    fn without_a_program_enter_starts_it_again_and_ctrl_d_closes_the_tab() {
        let key = |key, controls| KeyEvent {
            key,
            scan: 0,
            character: 0,
            unshifted: 0,
            down: true,
            controls,
            repeat: 1,
        };
        let restart = Some(TabAction::RestartActive);
        let close = Some(TabAction::Close);
        // Enter, also with Shift, and the one of the keypad, an extended key.
        assert_eq!(
            after_the_end(&key(VK_RETURN, ControlKeys::empty())),
            restart
        );
        assert_eq!(after_the_end(&key(VK_RETURN, ControlKeys::SHIFT)), restart);
        assert_eq!(
            after_the_end(&key(VK_RETURN, ControlKeys::ENHANCED)),
            restart
        );
        // Ctrl+D, with either Ctrl, also with Shift.
        assert_eq!(after_the_end(&key(VK_D, ControlKeys::LEFT_CTRL)), close);
        let right = ControlKeys::RIGHT_CTRL | ControlKeys::SHIFT;
        assert_eq!(after_the_end(&key(VK_D, right)), close);
        // Neither with Alt, nor with AltGr, the left Ctrl and the right Alt.
        assert_eq!(after_the_end(&key(VK_RETURN, ControlKeys::LEFT_ALT)), None);
        let alt_gr = ControlKeys::LEFT_CTRL | ControlKeys::RIGHT_ALT;
        assert_eq!(after_the_end(&key(VK_D, alt_gr)), None);
        let ctrl_alt = ControlKeys::LEFT_CTRL | ControlKeys::LEFT_ALT;
        assert_eq!(after_the_end(&key(VK_D, ctrl_alt)), None);
        // Ctrl+Enter, which writes a line feed, D without Ctrl, and a
        // character without a key do nothing.
        assert_eq!(after_the_end(&key(VK_RETURN, ControlKeys::LEFT_CTRL)), None);
        assert_eq!(after_the_end(&key(VK_D, ControlKeys::empty())), None);
        assert_eq!(after_the_end(&key(VK_D, ControlKeys::SHIFT)), None);
        assert_eq!(after_the_end(&key(0, ControlKeys::LEFT_CTRL)), None);
    }
}
