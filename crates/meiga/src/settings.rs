//! The settings page, as the user sees it and uses it (subphase 10.1, ADR
//! 0066): its sections, the rows of the one that shows, with what changes
//! each of them, and the list of a setting, which is a menu. What the rows
//! are, and what each one writes, is `meiga_core::settings`; where they go,
//! and how they scroll, `meiga_core::ui::settings`.
//!
//! The page writes nothing: it asks the window for what a click or a key
//! changes ([`Asked`]). The window writes it in `config.toml`, takes what the
//! file says then, as after any other change of it, and gives the page what
//! there is now ([`SettingsView::refresh`]), or tells it what went wrong
//! ([`SettingsView::say`]). So the page shows what meiga does, not what the
//! click wanted.
//!
//! While it is open, it gets all the keys. The keyboard is always on a part
//! of the page, which shows once a key is used, until the mouse is. Tab goes
//! to the next one; the arrows up and down, to the one of the next row, or
//! to the next section, which shows at once; and the ones to the sides
//! change a number or the theme, go from a shortcut to the next one, and
//! from the rows to the sections and back. Enter and Space do what a click
//! does, Delete takes a shortcut away, Page Up, Page Down, Home and End
//! scroll the rows, and Esc closes the page.
//!
//! A shortcut changes with its keys: the page waits for them, and takes the
//! first ones that can be a shortcut, whatever they do in meiga; of the
//! others, it says why they cannot. Esc, a click, and going to another
//! window leave the shortcut as it was.
//!
//! The page only draws what changed: the part whose highlight changes, the
//! rows when they scroll, and all of it when it has something else to show.
//!
//! The column of the tabs is beside the page, so the buttons of its width
//! move the page. But nothing in it moves until the pointer leaves that
//! number: the next click goes to the same button (subphase 10.4).

#[cfg(test)]
mod tests;

use std::mem;
use std::time::Instant;

use meiga_core::color::Rgb;
use meiga_core::config::Config;
use meiga_core::config::edit::Edit;
use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::input::KeyEvent;
use meiga_core::mouse::{Button, WheelRows, WheelTurns};
use meiga_core::phrase;
use meiga_core::profile::Profiles;
use meiga_core::settings::{self, Card, Change, Choice, Control, List, Row, Section, Settings};
use meiga_core::shortcut::Chord;
use meiga_core::term::History;
use meiga_core::text::{self, CellChar};
use meiga_core::theme::{self, Ui};
use meiga_core::ui::menu::{Anchor, Entry, Menu};
use meiga_core::ui::settings::{self as page, Content, Item, Layout, Part};
use meiga_render::{Canvas, Font, FontStyle, FontSystem, Ground};

use crate::explorer::push_damage;
use crate::menu::MenuView;
use crate::scrollbar::{ScrollBar, Scrolled};
use crate::tabbar::{draw_diagonals, draw_minimize, draw_plus};
use crate::view::FONT_FAMILIES;

/// The virtual-key codes of the keys of the page.
const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0d;
const VK_ESCAPE: u16 = 0x1b;
const VK_SPACE: u16 = 0x20;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_DELETE: u16 = 0x2e;

/// How much a switch that is on changes under the pointer, of 255.
const TINT: u8 = 40;

/// The settings of meiga at a moment: what the page shows until the window
/// gives it others.
#[derive(Clone)]
pub struct Now {
    pub config: Config,
    pub profiles: Profiles,
    /// The family of the font of the terminal.
    pub font: String,
}

impl Now {
    fn settings(&self) -> Settings<'_> {
        Settings {
            config: &self.config,
            profiles: &self.profiles,
            font: &self.font,
        }
    }
}

/// What the page asks the window for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// To write these changes in `config.toml`, all of them or none.
    Change(Vec<Edit>),
    /// To open that file.
    OpenFile,
}

/// The rows, as the scroll bar moves them: each pixel is one of its rows.
struct Rows<'a>(&'a mut Layout);

impl Rows<'_> {
    fn height(&self) -> i32 {
        i32::try_from(self.0.view().height()).unwrap_or(i32::MAX)
    }

    /// What a page scrolls: what the view shows, but for a line of the
    /// wheel, so that what was at its end stays in sight.
    fn step(&self) -> i32 {
        (self.height() - self.0.wheel_line()).max(1)
    }
}

impl Scrolled for Rows<'_> {
    fn history(&self) -> History {
        let last = self.0.last_offset();
        let pixels = |pixels: i32| usize::try_from(pixels).unwrap_or(0);
        History {
            rows: pixels(last),
            offset: pixels(last - self.0.offset()),
        }
    }

    fn rows(&self) -> u16 {
        u16::try_from(self.height()).unwrap_or(u16::MAX)
    }

    fn page(&mut self, up: bool) -> bool {
        let page = self.step();
        self.0.scroll_by(if up { -page } else { page })
    }

    fn scroll_to(&mut self, offset: usize) {
        let offset = i32::try_from(offset).unwrap_or(i32::MAX);
        self.0.scroll_to(self.0.last_offset() - offset);
    }
}

/// How a part looks under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Rest,
    Hovered,
    Pressed,
}

impl Look {
    /// The background of a part, which is `rest` without the pointer.
    const fn background(self, rest: Rgb, ui: &Ui) -> Rgb {
        match self {
            Self::Rest => rest,
            Self::Hovered => ui.highlight,
            Self::Pressed => ui.pressed,
        }
    }
}

/// The page while it is open.
struct Open {
    now: Now,
    /// The part of the window that the page has, where it is drawn.
    area: Rect,
    /// The rows of the section that shows, and where everything goes: over
    /// that part, or over the one that the page had before, while it waits
    /// for the pointer to leave a number ([`SettingsView::place`]).
    rows: Vec<Row>,
    layout: Layout,
    /// What the page says at its bottom, if it is not empty.
    status: String,
    /// The shortcut that waits for its keys, one or a new one, in the row at
    /// that index.
    waiting: Option<(usize, Item)>,
    /// The key that ended that wait: while it stays down, it does nothing
    /// else.
    captured: Option<u16>,
    /// The part where the keyboard is: the section that shows, the item that
    /// opens the file, or what changes a row, by its [`stops`]. And whether it
    /// shows: since a key was used, until the mouse is.
    focus: Part,
    keyboard: bool,
    bar: ScrollBar,
    /// The part under the pointer, if it does something; and the one where
    /// the left button went down, until it goes up: the window captures the
    /// mouse meanwhile.
    hovered: Option<Part>,
    pressed: Option<Part>,
    /// Where the pointer is, if it is in the window and moved in it since
    /// the page opened.
    pointer: Option<Point>,
    /// The values of the list that is open, in its order.
    choices: Vec<Choice>,
    /// The turns of the wheel that did not make a pixel, or a page, yet.
    wheel_rows: WheelRows,
    wheel_pages: WheelTurns,
}

impl Open {
    fn look(&self, part: Part) -> Look {
        if self.hovered != Some(part) {
            Look::Rest
        } else if self.pressed == Some(part) {
            Look::Pressed
        } else {
            Look::Hovered
        }
    }

    /// Whether the keyboard shows on `part`.
    fn is_marked(&self, part: Part) -> bool {
        self.keyboard && self.focus == part
    }

    /// Whether the pointer is still on the number that the last click
    /// changed: the next one may go to its buttons too.
    fn is_on_number(&self) -> bool {
        match (self.focus, self.pointer) {
            (Part::Item(row, Item::Less), Some(at)) if !self.keyboard => {
                self.layout.number(row).contains_point(at)
            }
            _ => false,
        }
    }

    /// What is drawn again when the highlight of `part` changes.
    fn highlight(&self, part: Part) -> Rect {
        let layout = &self.layout;
        match part {
            Part::Section(section) => layout.highlight(layout.section(section)),
            Part::File => layout.highlight(layout.file()),
            Part::Item(row, item) => layout
                .item(row, item)
                .map_or(Rect::EMPTY, |room| room.intersection(layout.view())),
            Part::Strip | Part::Page | Part::Outside => Rect::EMPTY,
        }
    }

    /// What is drawn again when the keyboard comes to `part`, or leaves it.
    fn outline(&self, part: Part) -> Rect {
        let layout = &self.layout;
        match part {
            Part::Item(row, item) => {
                let (outline, _) = layout.focus(focused(layout, row, item));
                outline.intersection(layout.view())
            }
            _ => self.highlight(part),
        }
    }

    /// `part`, if the keyboard can be on it, or what is left that is most
    /// like it: the rows changed.
    fn nearest(&self, part: Part, section: Section) -> Part {
        match part {
            Part::File => part,
            Part::Item(row, item) => {
                let row = row.min(self.rows.len().saturating_sub(1));
                let stops = self.rows.get(row).map(stops).unwrap_or_default();
                Part::Item(row, like(item, &stops))
            }
            _ => Part::Section(section),
        }
    }
}

/// The settings page of the window, open or closed.
pub struct SettingsView {
    open: Option<Open>,
    /// The section that shows, or the one that shows when the page opens
    /// again.
    section: Section,
    /// The list of a setting, over the page: its items ask for the value at
    /// their index.
    list: MenuView<usize>,
    /// The areas that changed since the last frame.
    damage: Vec<Rect>,
    /// The cells of a text, kept to avoid an allocation for each one.
    cells: Vec<CellChar>,
    /// The lines that a notch of the wheel scrolls, or `None` if it scrolls
    /// by pages: until the window says what Windows does, its default value.
    wheel_lines: Option<u32>,
    /// The colours of the window, of its theme (ADR 0054).
    ui: Ui,
}

impl SettingsView {
    /// The page, closed, in the colours of the default theme.
    pub fn new() -> Self {
        Self {
            open: None,
            section: Section::Appearance,
            list: MenuView::new(),
            damage: Vec::new(),
            cells: Vec::new(),
            wheel_lines: Some(3),
            ui: theme::DEFAULT.ui,
        }
    }

    /// The colours of the window are `ui` from now on.
    pub fn set_ui(&mut self, ui: Ui) {
        self.list.set_ui(ui);
        if mem::replace(&mut self.ui, ui) != ui {
            self.damage_page();
        }
    }

    /// A notch of the wheel scrolls `lines`, or a page if there are none:
    /// what Windows says.
    pub const fn set_wheel(&mut self, lines: Option<u32>) {
        self.wheel_lines = lines;
        self.list.set_wheel(lines);
    }

    pub const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether a button went down in the page, or in its list, and did not
    /// go up yet.
    pub fn is_pressed(&self) -> bool {
        self.list.is_pressed()
            || self
                .open
                .as_ref()
                .is_some_and(|open| open.pressed.is_some())
    }

    /// Whether a shortcut waits for its keys: the ones of meiga do nothing
    /// else meanwhile.
    pub fn is_waiting(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.waiting.is_some())
    }

    /// Whether the page covers all of `area`.
    pub fn covers(&self, area: Rect) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.area.contains(area))
    }

    /// Opens the page with the settings that there are `now`, over `area`,
    /// the part of the window below the tab bar, at `dpi`, with text in
    /// cells of `cell` pixels: at the section that it showed the last time.
    pub fn open(&mut self, now: Now, area: Rect, dpi: u32, cell: Size) {
        self.close();
        let rows = now.settings().rows(self.section);
        let content = Content {
            section: self.section,
            rows: &rows,
            waiting: None,
            status: "",
        };
        let layout = Layout::new(area, dpi, cell, ScrollBar::width_at(dpi), &content);
        self.open = Some(Open {
            bar: ScrollBar::new(dpi, layout.strip()),
            now,
            area,
            rows,
            layout,
            status: String::new(),
            waiting: None,
            captured: None,
            focus: Part::Section(self.section),
            keyboard: false,
            hovered: None,
            pressed: None,
            pointer: None,
            choices: Vec::new(),
            wheel_rows: WheelRows::new(),
            wheel_pages: WheelTurns::new(),
        });
        self.damage_page();
        self.update_thumb();
    }

    /// Closes the page, if it is open: the next frame draws what it covered.
    /// Returns whether it was open.
    pub fn close(&mut self) -> bool {
        self.list.close();
        let Some(open) = self.open.take() else {
            return false;
        };
        push_damage(&mut self.damage, open.area);
        true
    }

    /// The page goes over `area` now, at `dpi`, with text in cells of `cell`
    /// pixels: the window changed its size, or its monitor, or the column of
    /// the tabs, its width. Its list closes. If only its left side moves,
    /// and a click on a number did it, all stays where it was until the
    /// pointer leaves that number.
    pub fn place(&mut self, area: Rect, dpi: u32, cell: Size) {
        self.list.close();
        let Some(open) = &mut self.open else {
            return;
        };
        let old = mem::replace(&mut open.area, area);
        push_damage(&mut self.damage, old);
        let layout = &open.layout;
        let page = layout.page();
        let slides = Rect {
            left: page.left,
            ..area
        } == page
            && (layout.dpi(), layout.cell()) == (dpi, cell);
        if slides && open.is_on_number() {
            self.damage_page();
        } else {
            self.lay_out(area, dpi, cell);
        }
    }

    /// The settings are `now`: the page shows them, with the rows and the
    /// keyboard where they were.
    pub fn refresh(&mut self, now: Now) {
        self.list.close();
        let Some(open) = &mut self.open else {
            return;
        };
        open.now = now;
        open.rows = open.now.settings().rows(self.section);
        open.waiting = None;
        open.focus = open.nearest(open.focus, self.section);
        self.lay_out_again();
    }

    /// The page says `text` at its bottom until something else changes, or
    /// nothing if it is empty.
    pub fn say(&mut self, text: String) {
        let Some(open) = &mut self.open else {
            return;
        };
        if open.status != text {
            open.status = text;
            self.lay_out_again();
        }
    }

    /// The window lost the keyboard, or its frame was pressed: the list
    /// closes, and no shortcut waits for its keys any more.
    pub fn blur(&mut self) {
        if self.list.close() {
            self.rehover();
        }
        self.wait(None);
    }

    /// A key went down, or `repeats`, if it was down already: see the
    /// documentation of the module. One that repeats moves, scrolls and
    /// changes a number, but it neither opens nor closes anything. Returns
    /// what the page asks for. Esc closes it.
    pub fn key(&mut self, event: &KeyEvent, repeats: bool) -> Option<Asked> {
        if !event.down {
            return None;
        }
        self.settle();
        let is_new = !repeats;
        if self.list.is_open() {
            let does = matches!(event.key, VK_RETURN | VK_SPACE | VK_ESCAPE);
            let chosen = (is_new || !does).then(|| self.list.key(event)).flatten();
            return self.choose(chosen);
        }
        let open = self.open.as_mut()?;
        if is_new {
            open.captured = None;
        } else if open.captured == Some(event.key) {
            return None;
        }
        if let Some((row, item)) = open.waiting {
            return if is_new {
                self.capture(row, item, event)
            } else {
                None
            };
        }
        if event.controls.ctrl() || event.controls.alt() {
            return None;
        }
        open.focus = open.nearest(open.focus, self.section);
        match event.key {
            VK_ESCAPE if is_new => {
                self.close();
            }
            VK_TAB => self.step(event.controls.shift()),
            VK_UP => self.go_up_or_down(false),
            VK_DOWN => self.go_up_or_down(true),
            VK_LEFT => return self.go_aside(false),
            VK_RIGHT => return self.go_aside(true),
            VK_RETURN | VK_SPACE if is_new => return self.enter(),
            VK_DELETE | VK_BACK if is_new => {
                let Part::Item(row, Item::Chord(index)) = open.focus else {
                    return None;
                };
                return self.activate(row, Item::Remove(index));
            }
            VK_PRIOR | VK_NEXT => {
                if Rows(&mut open.layout).page(event.key == VK_PRIOR) {
                    self.scrolled();
                }
            }
            VK_HOME | VK_END => {
                let last = open.layout.last_offset();
                let offset = if event.key == VK_HOME { 0 } else { last };
                if open.layout.scroll_to(offset) {
                    self.scrolled();
                }
            }
            _ => {}
        }
        None
    }

    /// The pointer moved to `at`, in the window, at `now`: it highlights
    /// what is under it, or drags the thumb of the scroll bar. Returns
    /// whether it is its first move since the page opened, or since it left
    /// the window, whose leave the window has to follow then.
    pub fn moved(&mut self, at: Point, now: Instant) -> bool {
        let Some(open) = &mut self.open else {
            return false;
        };
        let entered = open.pointer.replace(at).is_none();
        if self.list.is_open() {
            self.list.moved(at, now);
            return entered;
        }
        let offset = open.layout.offset();
        if open.pressed == Some(Part::Strip) {
            open.bar.drag(at, &mut Rows(&mut open.layout), now);
        }
        if open.layout.offset() == offset {
            self.rehover();
            self.update_thumb();
        } else {
            self.scrolled();
        }
        entered
    }

    /// The pointer left the window.
    pub fn left(&mut self) {
        self.list.left();
        if let Some(open) = &mut self.open {
            open.pointer = None;
        }
        self.rehover();
        self.update_thumb();
    }

    /// `button` went down at `at`, at `now`: with the list open, on it, or
    /// outside it, which closes it and does nothing else; and otherwise, the
    /// left one presses what is there, and the keyboard goes to it, but does
    /// not show any more.
    pub fn down(&mut self, button: Button, at: Point, now: Instant) {
        if self.list.is_open() {
            self.list.down(button, at);
            self.rehover();
            return;
        }
        let section = self.section;
        let Some(open) = &mut self.open else {
            return;
        };
        if button != Button::Left {
            self.wait(None);
            return;
        }
        if open.pressed.is_some() {
            return;
        }
        let part = open.layout.part_at(at);
        open.pressed = Some(part);
        let focus = match part {
            Part::Section(_) => Part::Section(section),
            Part::Item(row, Item::More) => Part::Item(row, Item::Less),
            Part::Item(row, Item::Remove(index)) => Part::Item(row, Item::Chord(index)),
            Part::File | Part::Item(..) => part,
            Part::Strip | Part::Page | Part::Outside => open.focus,
        };
        let offset = open.layout.offset();
        if part == Part::Strip {
            open.bar.press(at, &mut Rows(&mut open.layout), now);
        }
        let highlight = open.highlight(part);
        push_damage(&mut self.damage, highlight);
        let is_scrolled = open.layout.offset() != offset;
        self.focus_on(focus, false);
        if is_scrolled {
            self.scrolled();
        } else {
            self.update_thumb();
        }
    }

    /// `button` went up at `at`. Returns what the page asks for: on the part
    /// where the left one went down, what it does; and with the list open,
    /// the value under it. A shortcut that waits for its keys stops waiting,
    /// and a click on it does nothing else.
    pub fn up(&mut self, button: Button, at: Point) -> Option<Asked> {
        if self.list.is_open() {
            let chosen = self.list.up(button, at);
            return self.choose(chosen);
        }
        let open = self.open.as_mut()?;
        if button != Button::Left {
            return None;
        }
        let pressed = open.pressed.take()?;
        open.bar.release();
        let highlight = open.highlight(pressed);
        push_damage(&mut self.damage, highlight);
        let is_click = open.layout.part_at(at) == pressed;
        let waited = open.waiting;
        if pressed != Part::Strip {
            self.wait(None);
        }
        self.rehover();
        self.update_thumb();
        match pressed {
            _ if !is_click => None,
            Part::Section(section) => {
                self.show(section);
                None
            }
            Part::File => Some(Asked::OpenFile),
            Part::Item(row, item) if waited != Some((row, item)) => self.activate(row, item),
            _ => None,
        }
    }

    /// The wheel turned `delta` 120ths of a notch, forward when positive,
    /// with the pointer at `at`, at `now`: the rows scroll, wherever it is on
    /// the page, or the list that is open does.
    pub fn wheel(&mut self, at: Point, delta: i16, horizontal: bool, now: Instant) {
        if self.list.is_open() {
            self.list.wheel(at, delta, horizontal, now);
            return;
        }
        let Some(open) = &mut self.open else {
            return;
        };
        if horizontal || !open.layout.page().contains_point(at) {
            return;
        }
        // The pixels that a notch scrolls, so that the turns of less than a
        // notch of a touchpad move the rows smoothly.
        let by = match self.wheel_lines {
            Some(lines) => {
                let line = u32::try_from(open.layout.wheel_line()).unwrap_or(0);
                open.wheel_rows.add(delta, lines.saturating_mul(line))
            }
            None => {
                let page = Rows(&mut open.layout).step();
                open.wheel_pages.add(delta, false).saturating_mul(page)
            }
        };
        // Forward goes up.
        if open.layout.scroll_by(by.saturating_neg()) {
            self.scrolled();
        }
    }

    /// The window no longer gets all the events of the mouse: the press is
    /// taken back.
    pub fn capture_lost(&mut self) {
        self.list.capture_lost();
        let Some(open) = &mut self.open else {
            return;
        };
        open.bar.release();
        if let Some(pressed) = open.pressed.take() {
            let highlight = open.highlight(pressed);
            push_damage(&mut self.damage, highlight);
        }
        self.rehover();
        self.update_thumb();
    }

    /// Brings the page up to date at `now`: while the left button stays down
    /// on the scroll bar, outside its thumb, the rows go on. Returns when to
    /// come back for that.
    pub fn update(&mut self, now: Instant) -> Option<Instant> {
        let open = self.open.as_mut()?;
        let offset = open.layout.offset();
        let next = open.bar.tick(&mut Rows(&mut open.layout), now);
        if open.layout.offset() != offset {
            self.scrolled();
        }
        next
    }

    /// Whether some area changed since the last frame.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty() || self.list.has_damage()
    }

    /// Gives `damage` the areas that changed since the last frame.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        for area in self.damage.drain(..) {
            damage(area);
        }
        self.list.take_damage(damage);
    }

    /// Draws the part of the page that is inside the clip of `canvas`, with
    /// `font`, if it is open, and its list over it.
    pub fn draw(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        let Self {
            open,
            section,
            list,
            cells,
            ui,
            ..
        } = self;
        let Some(open) = open else {
            return;
        };
        let clip = canvas.clip();
        if clip.intersects(open.area) && !list.covers(clip) {
            let mut pen = Pen { font, cells, ui };
            draw_page(&mut canvas.clipped(open.area), &mut pen, open, *section);
        }
        list.draw(canvas, font);
    }

    /// Shows `section`, from its first row, with the keyboard on it.
    fn show(&mut self, section: Section) {
        let Some(open) = &mut self.open else {
            return;
        };
        if section == self.section {
            return;
        }
        self.section = section;
        open.rows = open.now.settings().rows(section);
        open.waiting = None;
        open.status.clear();
        open.focus = Part::Section(section);
        open.layout.scroll_to(0);
        self.lay_out_again();
    }

    /// The keyboard goes to `part`. If a key takes it there, it shows, with
    /// its row in view; if the mouse does, it does not.
    fn focus_on(&mut self, part: Part, keyboard: bool) {
        let Some(open) = &mut self.open else {
            return;
        };
        let old = (open.focus, open.keyboard);
        if old != (part, keyboard) {
            (open.focus, open.keyboard) = (part, keyboard);
            for (part, shows) in [old, (part, keyboard)] {
                if shows {
                    push_damage(&mut self.damage, open.outline(part));
                }
            }
        }
        if keyboard {
            self.bring_into_view();
        }
    }

    /// Scrolls the rows as little as the shortcut that waits for its keys
    /// needs to show, or the part where the keyboard is, if it shows.
    fn bring_into_view(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let part = match (open.waiting, open.focus) {
            (Some(waiting), _) => Some(waiting),
            (None, Part::Item(row, item)) if open.keyboard => Some((row, item)),
            _ => None,
        };
        if let Some((row, item)) = part
            && open.layout.reveal(row, item)
        {
            self.scrolled();
        }
    }

    /// Tab goes to the next part where the keyboard stops, or `back` to the
    /// one before: the section that shows, what changes each row, and the
    /// item that opens the file; and after the last one, to the first one.
    fn step(&mut self, back: bool) {
        let Some(open) = &self.open else {
            return;
        };
        let mut parts = vec![Part::Section(self.section)];
        for (row, content) in open.rows.iter().enumerate() {
            parts.extend(stops(content).into_iter().map(|item| Part::Item(row, item)));
        }
        parts.push(Part::File);
        let now = parts.iter().position(|part| *part == open.focus);
        let step = if back { parts.len() - 1 } else { 1 };
        let next = (now.unwrap_or(0) + step) % parts.len();
        self.focus_on(parts[next], true);
    }

    /// The arrows up and down go to the next row, or `down` to the one
    /// below, at the part that is most like the one where the keyboard is;
    /// and in the column, to the next section, which shows, or to the item
    /// that opens the file.
    fn go_up_or_down(&mut self, down: bool) {
        let Some(open) = &self.open else {
            return;
        };
        let next = |index: usize| {
            if down {
                index.checked_add(1)
            } else {
                index.checked_sub(1)
            }
        };
        let sections = Section::ALL.len();
        let part = match open.focus {
            Part::Item(row, item) => next(row).and_then(|row| {
                let stops = stops(open.rows.get(row)?);
                Some(Part::Item(row, like(item, &stops)))
            }),
            part => {
                let index = Section::ALL
                    .iter()
                    .position(|section| part == Part::Section(*section))
                    .unwrap_or(sections);
                next(index).and_then(|index| {
                    let section = Section::ALL.get(index).copied();
                    let file = (index == sections).then_some(Part::File);
                    section.map(Part::Section).or(file)
                })
            }
        };
        let part = part.unwrap_or(open.focus);
        if let Part::Section(section) = part {
            self.show(section);
        }
        self.focus_on(part, true);
    }

    /// The arrows to the sides change a number, or the theme, and go to the
    /// next shortcut of an action. From the first part of a row, the one to
    /// the left goes to the column, and from there, the one to the right goes
    /// to the rows. Returns what the page asks for.
    fn go_aside(&mut self, right: bool) -> Option<Asked> {
        let open = self.open.as_ref()?;
        let Part::Item(row, item) = open.focus else {
            let part = open.focus;
            if right {
                self.enter_rows();
            } else {
                self.focus_on(part, true);
            }
            return None;
        };
        let next = |index: usize| {
            if right {
                index.checked_add(1)
            } else {
                index.checked_sub(1)
            }
        };
        let (part, change) = match item {
            Item::Less => (
                open.focus,
                Some(if right { Item::More } else { Item::Less }),
            ),
            Item::Card(index) => (open.focus, next(index).map(Item::Card)),
            _ => {
                let stops = open.rows.get(row).map(stops).unwrap_or_default();
                let now = stops.iter().position(|stop| *stop == item).unwrap_or(0);
                let part = match next(now) {
                    None => Part::Section(self.section),
                    Some(next) => Part::Item(row, stops.get(next).copied().unwrap_or(item)),
                };
                (part, None)
            }
        };
        self.focus_on(part, true);
        self.activate(row, change?)
    }

    /// Enter and Space do what a click does, but on a number and on the
    /// themes, which the arrows change; from a section, they go to its rows.
    fn enter(&mut self) -> Option<Asked> {
        let focus = self.open.as_ref()?.focus;
        self.focus_on(focus, true);
        match focus {
            Part::File => Some(Asked::OpenFile),
            Part::Item(_, Item::Less | Item::Card(_)) => None,
            Part::Item(row, item) => self.activate(row, item),
            _ => {
                self.enter_rows();
                None
            }
        }
    }

    /// The keyboard goes from the column to the first row.
    fn enter_rows(&mut self) {
        let first = self.open.as_ref().and_then(|open| open.rows.first());
        if let Some(&item) = first.map(stops).unwrap_or_default().first() {
            self.focus_on(Part::Item(0, item), true);
        }
    }

    /// Does what `item` of the row at `row` does. Returns what the page asks
    /// for: a change; but a list opens, and a shortcut waits for its keys.
    fn activate(&mut self, row: usize, item: Item) -> Option<Asked> {
        let open = self.open.as_ref()?;
        let entries = &open.now.config.shortcuts;
        let edit = match (&open.rows.get(row)?.control, item) {
            (Control::Switch { change, .. }, Item::Switch) => change.clone(),
            (Control::Number { less, .. }, Item::Less) => less.clone()?,
            (Control::Number { more, .. }, Item::More) => more.clone()?,
            (Control::Themes(cards), Item::Card(index)) => {
                let card = cards.get(index).filter(|card| !card.chosen)?;
                card.change.clone()
            }
            (Control::List { list, .. }, Item::List) => {
                let list = *list;
                self.open_list(row, list);
                return None;
            }
            (Control::Keys { .. }, Item::Chord(_) | Item::Add) => {
                self.wait(Some((row, item)));
                return None;
            }
            (Control::Keys { chords, .. }, Item::Remove(index)) => {
                let change = settings::free(entries, *chords.get(index)?);
                return self.change_keys(change);
            }
            (Control::Keys { action, .. }, Item::Reset) => {
                let change = settings::reset(entries, *action);
                return self.change_keys(change);
            }
            _ => return None,
        };
        self.say(String::new());
        Some(Asked::Change(vec![edit]))
    }

    /// Asks for `change`, of the shortcuts, if it changes anything, and says
    /// which ones it takes from other actions.
    fn change_keys(&mut self, change: Change) -> Option<Asked> {
        let taken: Vec<String> = change
            .taken
            .iter()
            .map(|(chord, action)| {
                phrase!(
                    "{chord} was for \u{201c}{}\u{201d}.",
                    "{chord} era para \u{201c}{}\u{201d}.",
                    action.title()
                )
            })
            .collect();
        self.say(taken.join(" "));
        (!change.edits.is_empty()).then_some(Asked::Change(change.edits))
    }

    /// The shortcut `waiting` waits for its keys, or none does.
    fn wait(&mut self, waiting: Option<(usize, Item)>) {
        let Some(open) = &mut self.open else {
            return;
        };
        if open.waiting != waiting {
            open.waiting = waiting;
            open.status.clear();
            self.lay_out_again();
        }
    }

    /// A key went down while `item` of the row at `row` waits for its keys:
    /// it takes the ones that can be a shortcut, and says why the others
    /// cannot. Esc alone leaves it as it was.
    fn capture(&mut self, row: usize, item: Item, event: &KeyEvent) -> Option<Asked> {
        let controls = event.controls;
        let is_escape = event.key == VK_ESCAPE && !controls.ctrl() && !controls.alt();
        let chord = if is_escape {
            None
        } else {
            match Chord::pressed(event)? {
                Ok(chord) => Some(chord),
                Err(refusal) => {
                    self.say(refusal.to_string());
                    return None;
                }
            }
        };
        self.wait(None);
        let open = self.open.as_mut()?;
        open.captured = Some(event.key);
        let Control::Keys { action, chords, .. } = &open.rows.get(row)?.control else {
            return None;
        };
        let old = match item {
            Item::Chord(index) => chords.get(index).copied(),
            _ => None,
        };
        let change = settings::bind(&open.now.config.shortcuts, *action, chord?, old);
        self.change_keys(change)
    }

    /// Opens `list`, the one of the row at `row`, with the value that the
    /// setting has in view.
    fn open_list(&mut self, row: usize, list: List) {
        let Some(open) = &mut self.open else {
            return;
        };
        let Some(room) = open.layout.item(row, Item::List) else {
            return;
        };
        let settings = open.now.settings();
        open.choices = match list {
            List::Font => {
                let (installed, default) = installed_fonts();
                settings.fonts(&installed, default)
            }
            _ => settings.choices(list),
        };
        let entries = open.choices.iter().enumerate().map(|(index, choice)| {
            let entry = Entry::item(choice.label.clone(), index, true);
            if choice.chosen { entry.bold() } else { entry }
        });
        let current = open.choices.iter().position(|choice| choice.chosen);
        let layout = &open.layout;
        self.list.open(
            Menu::new(entries.collect()).with_current(current),
            layout.dpi(),
            layout.cell(),
            Anchor::List(room),
            layout.page(),
            open.keyboard,
        );
        self.rehover();
    }

    /// The value at `chosen` of the list was chosen, if one was. Returns
    /// what the page asks for, if the setting has another one.
    fn choose(&mut self, chosen: Option<usize>) -> Option<Asked> {
        // The list may be closed now.
        self.rehover();
        let choice = self.open.as_ref()?.choices.get(chosen?)?;
        if choice.chosen {
            return None;
        }
        let edit = choice.change.clone();
        self.say(String::new());
        Some(Asked::Change(vec![edit]))
    }

    /// Puts everything where it goes over `page`, at `dpi`, with text in
    /// cells of `cell` pixels, with the same rows in view: the one where the
    /// keyboard is too, unless the user scrolled away from it.
    fn lay_out(&mut self, page: Rect, dpi: u32, cell: Size) {
        let Some(open) = &mut self.open else {
            return;
        };
        let content = Content {
            section: self.section,
            rows: &open.rows,
            waiting: open.waiting,
            status: &open.status,
        };
        let mut layout = Layout::new(page, dpi, cell, ScrollBar::width_at(dpi), &content);
        let old = &open.layout;
        let scrolled = i64::from(old.offset()) * i64::from(dpi) / i64::from(old.dpi().max(1));
        layout.scroll_to(i32::try_from(scrolled).unwrap_or(i32::MAX));
        let follows = open.waiting.is_some()
            || matches!(open.focus, Part::Item(row, _) if old.row(row).intersects(old.view()));
        open.layout = layout;
        open.bar.set_dpi(dpi);
        open.bar.set_area(open.layout.strip());
        self.damage_page();
        if follows {
            self.bring_into_view();
        }
        self.rehover();
        self.update_thumb();
    }

    /// Puts everything where it goes over the part of the window that the
    /// page has now, if it waited for the pointer.
    fn settle(&mut self) {
        if let Some(open) = &self.open {
            let layout = &open.layout;
            if layout.page() != open.area {
                self.lay_out(open.area, layout.dpi(), layout.cell());
            }
        }
    }

    /// Puts everything where it goes again: what the page has changed.
    fn lay_out_again(&mut self) {
        if let Some(open) = &self.open {
            let layout = &open.layout;
            self.lay_out(layout.page(), layout.dpi(), layout.cell());
        }
    }

    /// The rows moved: they are drawn again, and the pointer is on another
    /// part.
    fn scrolled(&mut self) {
        if let Some(open) = &self.open {
            push_damage(&mut self.damage, open.layout.view());
        }
        self.rehover();
        self.update_thumb();
    }

    /// The pointer highlights what is under it, if it is in the window, the
    /// list is closed, and no other part is pressed. If it left the number
    /// for which the page waits, the page goes to its place; but with the
    /// button down it may come back to end its click.
    fn rehover(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let part = open
            .pointer
            .filter(|_| !self.list.is_open())
            .map(|at| open.layout.part_at(at));
        open.bar.hover(part == Some(Part::Strip));
        let hovered = part.filter(|part| {
            matches!(part, Part::Section(_) | Part::File | Part::Item(..))
                && open.pressed.is_none_or(|pressed| pressed == *part)
        });
        let old = mem::replace(&mut open.hovered, hovered);
        if old != hovered {
            for part in [old, hovered].into_iter().flatten() {
                push_damage(&mut self.damage, open.highlight(part));
            }
        }
        if open.pressed.is_none() && !open.is_on_number() {
            self.settle();
        }
    }

    /// Puts the thumb of the scroll bar where the rows are.
    fn update_thumb(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let rows = Rows(&mut open.layout);
        if let Some(area) = open.bar.update(rows.history(), rows.rows()) {
            push_damage(&mut self.damage, area);
        }
    }

    /// The next frame draws all the page.
    fn damage_page(&mut self) {
        if let Some(open) = &self.open {
            push_damage(&mut self.damage, open.area);
        }
    }
}

/// Where the keyboard stops in `row`: the two buttons of a number are one,
/// and so are the themes, at the one that is chosen.
fn stops(row: &Row) -> Vec<Item> {
    match &row.control {
        Control::Switch { .. } => vec![Item::Switch],
        Control::Number { .. } => vec![Item::Less],
        Control::List { .. } => vec![Item::List],
        Control::Themes(cards) => {
            let chosen = cards.iter().position(|card| card.chosen);
            vec![Item::Card(chosen.unwrap_or(0))]
        }
        Control::Keys {
            chords, changed, ..
        } => (0..chords.len())
            .map(Item::Chord)
            .chain([Item::Add])
            .chain(changed.then_some(Item::Reset))
            .collect(),
    }
}

/// The one of `stops` that is most like `item`, of another row, or of the
/// same one before it changed: the last shortcut, if there are fewer, and
/// what adds one, if there are none or nothing to go back to.
fn like(item: Item, stops: &[Item]) -> Item {
    let mut same = stops.iter().filter(|stop| match item {
        _ if stops.contains(&item) => **stop == item,
        Item::Chord(_) => matches!(stop, Item::Chord(_)),
        Item::Reset => **stop == Item::Add,
        _ => false,
    });
    same.next_back().or(stops.first()).copied().unwrap_or(item)
}

/// What the outline of the keyboard goes around when it is on `item` of the
/// row at `row`: the whole box, if it is a number.
fn focused(layout: &Layout, row: usize, item: Item) -> Rect {
    match item {
        Item::Less => layout.number(row),
        _ => layout.item(row, item).unwrap_or(Rect::EMPTY),
    }
}

/// The fonts of the computer whose characters have the same width, with the
/// ones installed while meiga runs, and the one of them that meiga takes if
/// the file says none. It takes 20 ms, and 100 ms the first time.
fn installed_fonts() -> (Vec<String>, &'static str) {
    let fonts = FontSystem::with_new_fonts()
        .map(|fonts| fonts.monospaced_families())
        .unwrap_or_default();
    let default = FONT_FAMILIES
        .into_iter()
        .find(|name| fonts.iter().any(|font| font.eq_ignore_ascii_case(name)))
        .unwrap_or_default();
    (fonts, default)
}

/// How a text is written: in `color`, on `behind`, which the canvas has
/// there already.
#[derive(Clone, Copy)]
struct Ink {
    color: Rgb,
    behind: Rgb,
    bold: bool,
}

impl Ink {
    const fn new(color: Rgb, behind: Rgb) -> Self {
        Self {
            color,
            behind,
            bold: false,
        }
    }

    const fn bold(self, bold: bool) -> Self {
        Self { bold, ..self }
    }
}

/// What writes the texts of the page: the font, the cells of a text, and the
/// colours of the window.
struct Pen<'a> {
    font: &'a mut Font,
    cells: &'a mut Vec<CellChar>,
    ui: &'a Ui,
}

impl Pen<'_> {
    /// Writes `text` from the left of `room`, in the middle of its height,
    /// as much of it as fits.
    fn write(&mut self, canvas: &mut Canvas<'_>, room: Rect, text: &str, ink: Ink) {
        if !canvas.clip().intersects(room) {
            return;
        }
        let cell = self.font.cell();
        let columns = room.width() / cell.width.max(1);
        text::fit(text, columns as usize, self.cells);
        // A cell, and the room of a text, are a few dozen pixels high.
        let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
        self.font.draw(
            &mut canvas.clipped(room),
            Point::new(room.left, top),
            self.cells,
            FontStyle {
                bold: ink.bold,
                italic: false,
            },
            ink.color,
            ink.behind,
        );
    }

    /// Writes `text` in the middle of `room`, as much of it as fits.
    fn write_centred(&mut self, canvas: &mut Canvas<'_>, room: Rect, text: &str, ink: Ink) {
        // The texts of the page are a few hundred pixels wide.
        let width = text::width(text) as i32 * self.font.cell().width as i32;
        let spare = (room.width() as i32 - width).max(0);
        let left = room.left + spare / 2;
        self.write(canvas, Rect { left, ..room }, text, ink);
    }

    /// Writes `lines` one below the other, from the top of `room`. Returns
    /// the room that they leave below them.
    fn write_lines(
        &mut self,
        canvas: &mut Canvas<'_>,
        mut room: Rect,
        lines: &[String],
        ink: Ink,
    ) -> Rect {
        for text in lines {
            let bottom = room.top + self.font.cell().height as i32;
            self.write(canvas, Rect { bottom, ..room }, text, ink);
            room.top = bottom;
        }
        room
    }
}

/// The border of a box: how thick it is, its colour, and how round its
/// corners are.
#[derive(Clone, Copy)]
struct Border {
    thick: u32,
    color: Rgb,
    radius: u32,
}

/// Draws a box in `room`, with `border`, of `inside`, on `behind`.
fn draw_box(canvas: &mut Canvas<'_>, room: Rect, border: Border, inside: Rgb, behind: Rgb) {
    let Border {
        thick,
        color,
        radius,
    } = border;
    canvas.fill_rounded(room, radius, color, behind);
    let room = without_border(room, thick);
    canvas.fill_rounded(room, radius.saturating_sub(thick), inside, color);
}

/// `room` without `thick` pixels on each side.
const fn without_border(room: Rect, thick: u32) -> Rect {
    // A border is a few pixels.
    let thick = thick as i32;
    Rect::new(
        room.left + thick,
        room.top + thick,
        room.right - thick,
        room.bottom - thick,
    )
}

/// Draws the page that is `open`, which shows `section`.
fn draw_page(canvas: &mut Canvas<'_>, pen: &mut Pen<'_>, open: &Open, section: Section) {
    let (layout, ui) = (&open.layout, pen.ui);
    let ink = Ink::new(ui.text, ui.surface);
    canvas.fill(open.area, ui.surface);
    draw_column(canvas, pen, open, section);
    canvas.fill(layout.divider(), ui.line);

    let view = &mut canvas.clipped(layout.view());
    let (intro, room) = layout.intro();
    pen.write_lines(view, room, intro, Ink::new(ui.dim(ui.text), ui.surface));
    for index in layout.rows() {
        draw_row(view, pen, open, index);
    }
    open.bar.draw(view, Ground::Flat(ui.surface), ui);

    canvas.fill(layout.status_line(), ui.line);
    let (status, room) = layout.status();
    pen.write_lines(canvas, room, status, ink);
}

/// Draws the column: the title, the sections, with `section`, the one that
/// shows, marked, and the item that opens the file.
fn draw_column(canvas: &mut Canvas<'_>, pen: &mut Pen<'_>, open: &Open, section: Section) {
    let (layout, ui) = (&open.layout, pen.ui);
    if !canvas.clip().intersects(layout.column()) {
        return;
    }
    let title = Ink::new(ui.text, ui.surface).bold(true);
    pen.write(canvas, layout.title(), page::title(), title);
    let sections = Section::ALL
        .map(|section| {
            let room = layout.section(section);
            (Part::Section(section), room, section.title())
        })
        .into_iter()
        .chain([(Part::File, layout.file(), page::file())]);
    for (part, room, text) in sections {
        let shows = part == Part::Section(section);
        let behind = match open.look(part) {
            Look::Rest | Look::Hovered if shows => ui.selected,
            look => look.background(ui.surface, ui),
        };
        let highlight = layout.highlight(room);
        if open.is_marked(part) {
            // There is no room for the outline around it.
            let (_, thick) = layout.focus(highlight);
            let border = Border {
                thick,
                color: ui.matched,
                radius: layout.radius(),
            };
            draw_box(canvas, highlight, border, behind, ui.surface);
        } else if behind != ui.surface {
            canvas.fill_rounded(highlight, layout.radius(), behind, ui.surface);
        }
        if shows {
            canvas.fill(layout.mark(room), ui.matched);
        }
        let ink = Ink::new(ui.text, behind);
        pen.write(canvas, layout.item_text(room), text, ink);
    }
}

/// Draws the row at `index`: the line above it, its label, its note, and
/// what changes it, with the outline of the keyboard, if it is there.
fn draw_row(canvas: &mut Canvas<'_>, pen: &mut Pen<'_>, open: &Open, index: usize) {
    let (layout, ui) = (&open.layout, pen.ui);
    let Some(row) = open.rows.get(index) else {
        return;
    };
    canvas.fill(layout.line(index), ui.line);
    let (label, note, room) = layout.text(index);
    let below = pen.write_lines(canvas, room, label, Ink::new(ui.text, ui.surface));
    let ink = Ink::new(ui.dim(ui.text), ui.surface);
    pen.write_lines(canvas, below, note, ink);

    // The shortcut that waits for its keys has its own outline.
    if let Part::Item(focus, item) = open.focus
        && focus == index
        && open.keyboard
        && open.waiting != Some((index, item))
    {
        let room = focused(layout, index, item);
        let (outline, thick) = layout.focus(room);
        // A few pixels around it; and a switch is round.
        let around = (room.left - outline.left) as u32;
        let radius = match item {
            Item::Switch => outline.height(),
            _ => layout.radius() + around,
        };
        let border = Border {
            thick,
            color: ui.matched,
            radius,
        };
        draw_box(canvas, outline, border, ui.surface, ui.surface);
    }

    let look = |item| open.look(Part::Item(index, item));
    match &row.control {
        Control::Switch { on, .. } => {
            if let Some(room) = layout.item(index, Item::Switch) {
                draw_switch(canvas, layout, room, *on, look(Item::Switch), ui);
            }
        }
        Control::Number { text, less, more } => {
            let enabled = (less.is_some(), more.is_some());
            draw_number(canvas, pen, open, index, text, enabled);
        }
        Control::List { chosen, .. } => {
            if let Some(room) = layout.item(index, Item::List) {
                let behind = look(Item::List).background(ui.surface, ui);
                draw_box(canvas, room, edge(layout, ui), behind, ui.surface);
                let ink = Ink::new(ui.text, behind);
                pen.write(canvas, layout.list_text(room), chosen, ink);
                let chevron = layout.chevron(room);
                draw_diagonals(canvas, chevron, layout.stroke(), ui.shortcut);
            }
        }
        Control::Themes(cards) => {
            for (item, room) in layout.items(index) {
                if let Item::Card(card) = item
                    && let Some(card) = cards.get(card)
                {
                    draw_card(canvas, pen, layout, room, card, look(item));
                }
            }
        }
        Control::Keys { chords, .. } => draw_keys(canvas, pen, open, index, chords),
    }
}

/// The border of the boxes of a number, of a list and of a theme.
fn edge(layout: &Layout, ui: &Ui) -> Border {
    Border {
        thick: layout.stroke(),
        color: ui.border,
        radius: layout.radius(),
    }
}

/// Draws a switch in `room`: full of colour if it is `on`, and otherwise only
/// its outline.
fn draw_switch(
    canvas: &mut Canvas<'_>,
    layout: &Layout,
    room: Rect,
    on: bool,
    look: Look,
    ui: &Ui,
) {
    let radius = room.height();
    let (inside, knob) = if on {
        let inside = match look {
            Look::Rest => ui.matched,
            Look::Hovered => ui.matched.mix(ui.text, TINT),
            Look::Pressed => ui.matched.mix(ui.surface, TINT),
        };
        canvas.fill_rounded(room, radius, inside, ui.surface);
        (inside, ui.surface)
    } else {
        let inside = look.background(ui.surface, ui);
        let border = Border {
            color: ui.shortcut,
            radius,
            ..edge(layout, ui)
        };
        draw_box(canvas, room, border, inside, ui.surface);
        (inside, ui.shortcut)
    };
    canvas.fill_rounded(layout.knob(room, on), radius, knob, inside);
}

/// Draws the number of the row at `index`, `text`, between its buttons, the
/// ones that are `enabled` to lower it and to raise it: at an end of its
/// range, one is not.
fn draw_number(
    canvas: &mut Canvas<'_>,
    pen: &mut Pen<'_>,
    open: &Open,
    index: usize,
    text: &str,
    enabled: (bool, bool),
) {
    let (layout, ui) = (&open.layout, pen.ui);
    let room = layout.number(index);
    let border = edge(layout, ui);
    draw_box(canvas, room, border, ui.surface, ui.surface);
    let mut between = room;
    for (item, enabled) in [(Item::Less, enabled.0), (Item::More, enabled.1)] {
        let Some(button) = layout.item(index, item) else {
            continue;
        };
        let look = open.look(Part::Item(index, item));
        let behind = if enabled {
            look.background(ui.surface, ui)
        } else {
            ui.surface
        };
        if behind != ui.surface {
            // Inside the border, and as far again from it.
            let room = without_border(button, 2 * border.thick);
            canvas.fill_rounded(room, border.radius - border.thick, behind, ui.surface);
        }
        let color = if enabled { ui.text } else { ui.disabled };
        let glyph = layout.glyph(button);
        if item == Item::Less {
            between.left = button.right;
            draw_minimize(canvas, glyph, layout.stroke(), color);
        } else {
            between.right = button.left;
            draw_plus(canvas, glyph, layout.stroke(), color);
        }
    }
    pen.write_centred(canvas, between, text, Ink::new(ui.text, ui.surface));
}

/// Draws the theme `card` in `room`, with its own colours: its name, in the
/// one of its text, on its background, its accent, and five of the terminal.
fn draw_card(
    canvas: &mut Canvas<'_>,
    pen: &mut Pen<'_>,
    layout: &Layout,
    room: Rect,
    card: &Card,
    look: Look,
) {
    if !canvas.clip().intersects(room) {
        return;
    }
    let ui = pen.ui;
    let (palette, edge) = (&card.theme.palette, edge(layout, ui));
    let border = match look {
        _ if card.chosen => Border {
            thick: 2 * edge.thick,
            color: ui.matched,
            ..edge
        },
        Look::Rest => edge,
        Look::Hovered | Look::Pressed => Border {
            color: ui.shortcut,
            ..edge
        },
    };
    let behind = palette.background;
    draw_box(canvas, room, border, behind, ui.surface);
    let ink = Ink::new(palette.foreground, behind).bold(card.chosen);
    pen.write(canvas, layout.card_name(room), &card.name, ink);
    let colors = [card.theme.accent].into_iter();
    let colors = colors.chain(palette.colors.into_iter().skip(1));
    for (swatch, color) in layout.swatches(room).into_iter().zip(colors) {
        canvas.fill_rounded(swatch, swatch.height(), color, behind);
    }
}

/// Draws the shortcuts of the row at `index`, `chords`, each one with its ×,
/// and what adds one and goes back to the ones of meiga; and the one that
/// waits for its keys, with what it waits for.
fn draw_keys(
    canvas: &mut Canvas<'_>,
    pen: &mut Pen<'_>,
    open: &Open,
    index: usize,
    chords: &[Chord],
) {
    let (layout, ui) = (&open.layout, pen.ui);
    let (radius, stroke) = (layout.radius(), layout.stroke());
    let look = |item| open.look(Part::Item(index, item));
    // The background of a shortcut, and of the button that adds one.
    let chip = |item| match look(item) {
        Look::Rest => ui.highlight,
        Look::Hovered => ui.selected,
        Look::Pressed => ui.pressed,
    };
    // A glyph is brighter under the pointer.
    let color = |item| match look(item) {
        Look::Rest => ui.shortcut,
        Look::Hovered | Look::Pressed => ui.text,
    };
    for (item, room) in layout.items(index) {
        if !canvas.clip().intersects(room) {
            continue;
        }
        if open.waiting == Some((index, item)) {
            let border = Border {
                color: ui.matched,
                ..edge(layout, ui)
            };
            draw_box(canvas, room, border, ui.surface, ui.surface);
            let ink = Ink::new(ui.text, ui.surface);
            pen.write_centred(canvas, room, page::press(), ink);
            continue;
        }
        match item {
            Item::Chord(chord) => {
                let behind = chip(item);
                canvas.fill_rounded(room, radius, behind, ui.surface);
                let text = chords.get(chord).map(Chord::to_string).unwrap_or_default();
                let cross = layout.item(index, Item::Remove(chord));
                let ink = Ink::new(ui.text, behind);
                pen.write(canvas, layout.chip_text(room, cross), &text, ink);
            }
            Item::Remove(chord) => {
                let behind = chip(Item::Chord(chord));
                if look(item) != Look::Rest {
                    canvas.fill_rounded(room, radius, chip(item), behind);
                }
                draw_diagonals(canvas, layout.glyph(room), stroke, color(item));
            }
            Item::Add => {
                canvas.fill_rounded(room, radius, chip(item), ui.surface);
                draw_plus(canvas, layout.glyph(room), stroke, color(item));
            }
            Item::Reset => {
                let behind = look(item).background(ui.surface, ui);
                canvas.fill_rounded(room, radius, behind, ui.surface);
                let ink = Ink::new(color(item), behind);
                pen.write_centred(canvas, room, page::reset(), ink);
            }
            _ => {}
        }
    }
}
