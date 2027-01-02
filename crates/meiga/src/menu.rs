//! A menu over the window, as the user sees it and uses it (ADR 0021): its
//! frame and its entries, drawn over the tab bar and the terminal; the
//! highlight, which follows the pointer and the arrows; and the item that a
//! click, Enter or Space chooses. What goes where, and which items can be
//! highlighted, is `meiga_core::ui::menu`. The text of an item that is the
//! default choice, as the default profile, is bold.
//!
//! While it is open, it gets all the mouse and the keyboard. A button that
//! goes down outside it closes it, and does nothing else; Esc closes it too.
//! An item is chosen when the left or the right button goes up on it, if it
//! went down in the menu, or with Enter or Space while it is highlighted;
//! the menu closes then.
//!
//! Since subphase 6.3, an item can open a submenu on its side, as in
//! Windows (ADR 0046): a click on it, →, Enter or Space open it at once,
//! with its first item highlighted if the keyboard opened it, and the
//! pointer on it opens it after the pause of the menus of Windows. On
//! another item, the pointer closes it after that pause too, unless it comes
//! back first; ← and Esc close it at once, and the item that opened it stays
//! highlighted. The keys go to the submenu once it has a highlight. The
//! items can have a square of colour before their text, and the ones that
//! open a submenu, a chevron after it. In a menu with neighbours, as the
//! menus of the groups, ← and → ask for them when they neither open nor
//! close a submenu, as in a menu bar of Windows; → also does it from the
//! submenu.
//!
//! A menu with more entries than the window has room for scrolls them
//! (subphase 10.1): with the wheel, the lines that Windows says, an item
//! each, or by pages; and with the keyboard, as far as the item that it
//! highlights. The list of a setting opens with the value that it has in
//! view, where the keyboard starts.
//!
//! The menu only draws what changed: all of it when it opens, when it
//! scrolls and when it closes, the submenu when it opens and when it closes,
//! and the items whose highlight changes.

use std::mem;
use std::time::{Duration, Instant};

use meiga_core::color::Rgb;
use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::input::KeyEvent;
use meiga_core::mouse::{Button, WheelRows, WheelTurns};
use meiga_core::shortcut::Chord;
use meiga_core::text::{self, CellChar};
use meiga_core::theme::{self, Ui};
use meiga_core::ui::menu::{Anchor, Entry, Layout, Menu, Neighbour, Step};
use meiga_core::ui::tabbar::Side;
use meiga_render::{Canvas, Font, FontStyle};
use meiga_win::window::DEFAULT_MENU_DELAY;

use crate::tabbar::draw_side_chevron;

/// The virtual-key codes of the keys of a menu.
const VK_RETURN: u16 = 0x0d;
const VK_ESCAPE: u16 = 0x1b;
const VK_SPACE: u16 = 0x20;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;

/// A menu that is open, the first one or a submenu, and where it goes.
struct Level<A> {
    menu: Menu<A>,
    layout: Layout,
}

/// A submenu that is open, and the item of the menu that opened it.
struct Sub<A> {
    parent: usize,
    level: Level<A>,
}

/// One of the two menus that can be open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    First,
    Sub,
}

/// What the pause of the pointer brings: the submenu of the item at this
/// index opens, or the submenu that is open closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Open(usize),
    Close,
}

/// An open menu.
struct Shown<A> {
    first: Level<A>,
    sub: Option<Sub<A>>,
    /// The button that went down in the menu and did not go up yet: the
    /// window captures the mouse meanwhile.
    pressed: Option<Button>,
    /// Whether the pointer moved in the window since the menu opened, or
    /// since it left the window.
    pointer: bool,
    /// What the pause of the pointer brings, and when.
    waiting: Option<(Change, Instant)>,
    /// The scale, the size of the cells and the client area of the window,
    /// for the submenus.
    dpi: u32,
    cell: Size,
    bounds: Rect,
}

impl<A> Shown<A> {
    fn level_mut(&mut self, which: Which) -> Option<&mut Level<A>> {
        match which {
            Which::First => Some(&mut self.first),
            Which::Sub => self.sub.as_mut().map(|sub| &mut sub.level),
        }
    }

    /// The item of the menu that opened the submenu that is open, if one
    /// is.
    fn parent(&self) -> Option<usize> {
        self.sub.as_ref().map(|sub| sub.parent)
    }
}

/// A menu of the window, open or closed, whose items ask for `A`.
pub struct MenuView<A> {
    shown: Option<Shown<A>>,
    /// The areas that changed since the last frame.
    damage: Vec<Rect>,
    /// The cells of a label, kept to avoid an allocation for each one.
    cells: Vec<CellChar>,
    /// How long the pointer waits on an item before it opens or closes a
    /// submenu: until the window says what Windows waits, its default value.
    delay: Duration,
    /// The lines that a notch of the wheel scrolls, or `None` if it scrolls
    /// by pages: until the window says what Windows does, its default value;
    /// and the turns that did not make a line, or a notch, yet.
    wheel_lines: Option<u32>,
    wheel_rows: WheelRows,
    wheel_pages: WheelTurns,
    /// The colours of the window, of its theme (ADR 0054).
    ui: Ui,
}

impl<A: Copy> MenuView<A> {
    /// A closed menu, in the colours of the default theme.
    pub fn new() -> Self {
        Self {
            shown: None,
            damage: Vec::new(),
            cells: Vec::new(),
            delay: DEFAULT_MENU_DELAY,
            wheel_lines: Some(3),
            wheel_rows: WheelRows::new(),
            wheel_pages: WheelTurns::new(),
            ui: theme::DEFAULT.ui,
        }
    }

    /// The pointer waits `delay` on an item before it opens or closes a
    /// submenu: what Windows waits for its menus.
    pub const fn set_delay(&mut self, delay: Duration) {
        self.delay = delay;
    }

    /// A notch of the wheel scrolls `lines`, or a page if there are none:
    /// what Windows says.
    pub const fn set_wheel(&mut self, lines: Option<u32>) {
        self.wheel_lines = lines;
    }

    /// The colours of the window are `ui` from now on: the menu that is
    /// open, and its submenu, are drawn again.
    pub fn set_ui(&mut self, ui: Ui) {
        if mem::replace(&mut self.ui, ui) == ui {
            return;
        }
        let Some(shown) = &self.shown else {
            return;
        };
        let first = shown.first.layout.menu();
        let sub = shown.sub.as_ref().map(|sub| sub.level.layout.menu());
        self.damage(first);
        if let Some(sub) = sub {
            self.damage(sub);
        }
    }

    pub const fn is_open(&self) -> bool {
        self.shown.is_some()
    }

    /// Whether a button went down in the menu and did not go up yet.
    pub fn is_pressed(&self) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.pressed.is_some())
    }

    /// Opens `menu`, instead of the one that may be open, at `dpi`, with
    /// text in cells of `cell` pixels, where `anchor` says, inside
    /// `bounds`, with the value that its setting has in view, if it is the
    /// list of one. The keyboard, which opens it with `keyboard`, highlights
    /// that value, or the first item.
    pub fn open(
        &mut self,
        mut menu: Menu<A>,
        dpi: u32,
        cell: Size,
        anchor: Anchor,
        bounds: Rect,
        keyboard: bool,
    ) {
        self.close();
        self.wheel_rows = WheelRows::new();
        self.wheel_pages.reset();
        let mut layout = Layout::new(menu.entries(), dpi, cell, anchor, bounds);
        if keyboard && !menu.hover(menu.current()) {
            menu.step(Step::First);
        }
        if let Some(index) = menu.highlighted().or(menu.current()) {
            layout.reveal(index);
        }
        self.damage(layout.menu());
        self.shown = Some(Shown {
            first: Level { menu, layout },
            sub: None,
            pressed: None,
            pointer: false,
            waiting: None,
            dpi,
            cell,
            bounds,
        });
    }

    /// Closes the menu, if it is open, and its submenu: the next frame
    /// draws what they covered. Returns whether it was open.
    pub fn close(&mut self) -> bool {
        let Some(shown) = self.shown.take() else {
            return false;
        };
        self.damage(shown.first.layout.menu());
        if let Some(sub) = shown.sub {
            self.damage(sub.level.layout.menu());
        }
        true
    }

    /// Whether the menu, or its submenu, covers all of `area`.
    pub fn covers(&self, area: Rect) -> bool {
        self.shown.as_ref().is_some_and(|shown| {
            shown.first.layout.covers(area)
                || shown
                    .sub
                    .as_ref()
                    .is_some_and(|sub| sub.level.layout.covers(area))
        })
    }

    /// The pointer moved to `at`, in the window, at `now`: it highlights
    /// the item under it, if it can be chosen. On an item that opens a
    /// submenu, it opens it after the pause; on another item, it closes the
    /// submenu that is open after it, unless it comes back first; and in
    /// that submenu, or out of the items, the item of that submenu stays
    /// highlighted. Out of the items, nothing waits any more, as in
    /// Windows: the submenu that is open stays. Returns whether it is its
    /// first move since the menu opened, or since it left the window, whose
    /// leave the window has to follow then.
    pub fn moved(&mut self, at: Point, now: Instant) -> bool {
        let delay = self.delay;
        let Some(shown) = &mut self.shown else {
            return false;
        };
        let entered = !mem::replace(&mut shown.pointer, true);
        if let Some(sub) = &shown.sub
            && sub.level.layout.menu().contains_point(at)
        {
            let index = sub.level.layout.entry_at(at);
            let parent = shown.parent();
            shown.waiting = None;
            self.hover(Which::Sub, index);
            // The item of the submenu stays highlighted, also after the
            // pointer crossed others on its way.
            self.hover(Which::First, parent);
            return entered;
        }
        let index = shown.first.layout.entry_at(at);
        let parent = shown.parent();
        let entries = shown.first.menu.entries();
        // An item, also a disabled one, but not a separator.
        let item = index.filter(|&index| {
            entries
                .get(index)
                .is_some_and(|entry| entry.label().is_some())
        });
        let choosable = index.filter(|&index| entries.get(index).is_some_and(Entry::is_enabled));
        let opens = index.filter(|&index| shown.first.menu.submenu(index).is_some());
        // `None`: nothing waits.
        let wanted = match (item, opens, parent) {
            (_, Some(item), Some(parent)) if item == parent => None,
            (_, Some(item), _) => Some(Change::Open(item)),
            (Some(_), None, Some(_)) => Some(Change::Close),
            (_, None, _) => None,
        };
        match wanted {
            Some(change) if shown.waiting.map(|(waiting, _)| waiting) != Some(change) => {
                shown.waiting = now.checked_add(delay).map(|at| (change, at));
            }
            Some(_) => {}
            None => shown.waiting = None,
        }
        self.hover(Which::Sub, None);
        self.hover(Which::First, choosable.or(parent));
        entered
    }

    /// The wheel turned `delta` 120ths of a notch, forward when positive,
    /// with the pointer at `at`, at `now`: the menu under it scrolls its
    /// entries, if they do not fit, the lines that Windows says, an item
    /// each, or by pages, and the pointer is on another item. The submenu of
    /// one that moves closes. Returns the same as [`MenuView::moved`].
    pub fn wheel(&mut self, at: Point, delta: i16, horizontal: bool, now: Instant) -> bool {
        let Some(shown) = &mut self.shown else {
            return false;
        };
        let in_sub = shown
            .sub
            .as_ref()
            .is_some_and(|sub| sub.level.layout.menu().contains_point(at));
        let which = if in_sub { Which::Sub } else { Which::First };
        let Some(level) = shown.level_mut(which) else {
            return false;
        };
        let layout = &mut level.layout;
        if horizontal || !layout.menu().contains_point(at) {
            return false;
        }
        let (turns, step) = match self.wheel_lines {
            Some(lines) => (self.wheel_rows.add(delta, lines), layout.item()),
            None => (self.wheel_pages.add(delta, false), layout.view().height()),
        };
        // Forward goes up.
        let by = i32::try_from(step)
            .unwrap_or(i32::MAX)
            .saturating_mul(turns.saturating_neg());
        if !layout.scroll(by) {
            return false;
        }
        let area = layout.menu();
        self.damage(area);
        if !in_sub {
            self.close_sub();
        }
        self.moved(at, now)
    }

    /// The pointer left the window: nothing waits any more, and only the
    /// item of the submenu that is open, if one is, stays highlighted.
    pub fn left(&mut self) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        shown.pointer = false;
        shown.waiting = None;
        let parent = shown.parent();
        self.hover(Which::Sub, None);
        self.hover(Which::First, parent);
    }

    /// `button` went down at `at`: outside the menu and its submenu, it
    /// closes them, and in them, the left or the right button presses
    /// them.
    pub fn down(&mut self, button: Button, at: Point) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let inside = shown.first.layout.menu().contains_point(at)
            || shown
                .sub
                .as_ref()
                .is_some_and(|sub| sub.level.layout.menu().contains_point(at));
        if !inside {
            self.close();
        } else if shown.pressed.is_none() && button != Button::Middle {
            shown.pressed = Some(button);
        }
    }

    /// `button` went up at `at`. Returns the action of the item under it,
    /// if the button went down in the menu and the item can be chosen: the
    /// menu closes then. On an item that opens a submenu, it opens it at
    /// once.
    pub fn up(&mut self, button: Button, at: Point) -> Option<A> {
        let shown = self.shown.as_mut()?;
        if shown.pressed != Some(button) {
            return None;
        }
        shown.pressed = None;
        if let Some(sub) = &shown.sub
            && sub.level.layout.menu().contains_point(at)
        {
            let chosen = sub
                .level
                .layout
                .entry_at(at)
                .and_then(|index| sub.level.menu.action(index));
            return self.choose(chosen);
        }
        let index = shown.first.layout.entry_at(at);
        if let Some(index) = index.filter(|&index| shown.first.menu.submenu(index).is_some()) {
            shown.waiting = None;
            self.open_sub(index, false);
            return None;
        }
        let chosen = index.and_then(|index| shown.first.menu.action(index));
        self.choose(chosen)
    }

    /// The window no longer gets all the events of the mouse: the press is
    /// taken back.
    pub fn capture_lost(&mut self) {
        if let Some(shown) = &mut self.shown {
            shown.pressed = None;
        }
    }

    /// A key went down: the arrows up and down, Home and End move the
    /// highlight, in the submenu once it has one; →, Enter and Space open
    /// the submenu of the item that is highlighted, and ← and Esc close it;
    /// Esc closes the menu, without a submenu; Enter and Space return the
    /// action of the item that is highlighted, and close the menu; and ← and
    /// →, when they neither open nor close a submenu, return what the
    /// neighbours of the menu ask for, if it has them, and close it. After
    /// those keys, nothing waits for the pointer any more. The other keys
    /// do nothing, also to what waits.
    pub fn key(&mut self, event: &KeyEvent) -> Option<A> {
        let shown = self.shown.as_mut()?;
        let takes = matches!(
            event.key,
            VK_UP
                | VK_DOWN
                | VK_HOME
                | VK_END
                | VK_RIGHT
                | VK_LEFT
                | VK_RETURN
                | VK_SPACE
                | VK_ESCAPE
        );
        if !event.down || !takes {
            return None;
        }
        shown.waiting = None;
        let in_sub = shown
            .sub
            .as_ref()
            .is_some_and(|sub| sub.level.menu.highlighted().is_some());
        let opens = shown
            .first
            .menu
            .highlighted()
            .filter(|&index| shown.first.menu.submenu(index).is_some());
        let step = match event.key {
            VK_UP => Step::Previous,
            VK_DOWN => Step::Next,
            VK_HOME => Step::First,
            VK_END => Step::Last,
            VK_RIGHT => {
                if let (false, Some(index)) = (in_sub, opens) {
                    self.open_sub(index, true);
                    return None;
                }
                let next = shown.first.menu.neighbour(Neighbour::Next);
                return self.choose(next);
            }
            VK_LEFT => {
                if shown.sub.is_some() {
                    self.close_sub();
                    return None;
                }
                let previous = shown.first.menu.neighbour(Neighbour::Previous);
                return self.choose(previous);
            }
            VK_RETURN | VK_SPACE => {
                if in_sub {
                    let chosen = shown.sub.as_ref().and_then(|sub| sub.level.menu.chosen());
                    return self.choose(chosen);
                }
                if let Some(index) = opens {
                    self.open_sub(index, true);
                    return None;
                }
                let chosen = shown.first.menu.chosen();
                return self.choose(chosen);
            }
            VK_ESCAPE => {
                if shown.sub.is_some() {
                    self.close_sub();
                } else {
                    self.close();
                }
                return None;
            }
            _ => return None,
        };
        if in_sub {
            self.step(Which::Sub, step);
        } else {
            self.step(Which::First, step);
            // The highlight left the item of the submenu: it closes.
            if let Some(shown) = &self.shown
                && shown.parent().is_some()
                && shown.parent() != shown.first.menu.highlighted()
            {
                self.close_sub();
            }
        }
        None
    }

    /// Opens or closes the submenu, if the pause of the pointer brings it
    /// at `now`. Returns when to come back: when the pause ends, if it has
    /// not ended.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let shown = self.shown.as_mut()?;
        let (change, at) = shown.waiting?;
        if now < at {
            return Some(at);
        }
        shown.waiting = None;
        match change {
            Change::Open(index) => self.open_sub(index, false),
            Change::Close => self.close_sub(),
        }
        None
    }

    /// Whether some area changed since the last frame.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty()
    }

    /// Whether the pause of the pointer waits to open or to close a
    /// submenu: a frame has to ask for its end, also when nothing changed,
    /// as when the pointer comes onto the item that the keyboard
    /// highlighted.
    pub fn is_waiting(&self) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.waiting.is_some())
    }

    /// Gives `damage` the areas that changed since the last frame.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        for area in self.damage.drain(..) {
            damage(area);
        }
    }

    /// Draws the part of the menu, and of its submenu, that is inside the
    /// clip of `canvas`, with `font`, if it is open.
    pub fn draw(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        let Self {
            shown, cells, ui, ..
        } = self;
        let Some(shown) = shown else {
            return;
        };
        draw_level(canvas, font, cells, &shown.first, ui);
        if let Some(sub) = &shown.sub {
            draw_level(canvas, font, cells, &sub.level, ui);
        }
    }

    /// Opens the submenu of the item at `index` of the menu, instead of the
    /// one that may be open, beside the item, which stays highlighted; with
    /// its first item highlighted if the keyboard opens it. If it is open,
    /// the keyboard highlights its first item.
    fn open_sub(&mut self, index: usize, keyboard: bool) {
        let Some(shown) = &self.shown else {
            return;
        };
        if shown.parent() == Some(index) {
            if keyboard {
                self.step(Which::Sub, Step::First);
            }
            return;
        }
        self.close_sub();
        let Some(shown) = &mut self.shown else {
            return;
        };
        let Some(entries) = shown.first.menu.submenu(index) else {
            return;
        };
        let entries = entries.to_vec();
        let anchor = Anchor::Beside {
            item: shown.first.layout.entry(index),
            menu: shown.first.layout.menu(),
        };
        let layout = Layout::new(&entries, shown.dpi, shown.cell, anchor, shown.bounds);
        let mut menu = Menu::new(entries);
        if keyboard {
            menu.step(Step::First);
        }
        let area = layout.menu();
        shown.sub = Some(Sub {
            parent: index,
            level: Level { menu, layout },
        });
        self.damage(area);
        self.hover(Which::First, Some(index));
    }

    /// Closes the submenu that is open, if one is: the next frame draws
    /// what it covered.
    fn close_sub(&mut self) {
        if let Some(sub) = self.shown.as_mut().and_then(|shown| shown.sub.take()) {
            self.damage(sub.level.layout.menu());
        }
    }

    /// Closes the menu if `action` was chosen, and returns it.
    fn choose(&mut self, action: Option<A>) -> Option<A> {
        if action.is_some() {
            self.close();
        }
        action
    }

    /// Highlights the entry at `index` of `which` menu, if it can be
    /// chosen, and otherwise nothing.
    fn hover(&mut self, which: Which, index: Option<usize>) {
        let Self { shown, damage, .. } = self;
        let Some(level) = shown.as_mut().and_then(|shown| shown.level_mut(which)) else {
            return;
        };
        let old = level.menu.highlighted();
        if level.menu.hover(index) {
            highlight_changed(damage, level, old);
        }
    }

    /// Moves the highlight of `which` menu as the keyboard asks, and brings
    /// it into view.
    fn step(&mut self, which: Which, step: Step) {
        let Self { shown, damage, .. } = self;
        let Some(level) = shown.as_mut().and_then(|shown| shown.level_mut(which)) else {
            return;
        };
        let old = level.menu.highlighted();
        let changed = level.menu.step(step);
        if let Some(index) = level.menu.highlighted()
            && level.layout.reveal(index)
        {
            add_damage(damage, level.layout.menu());
        } else if changed {
            highlight_changed(damage, level, old);
        }
    }

    /// `area` changed: the next frame draws it, unless it draws an area
    /// around it already.
    fn damage(&mut self, area: Rect) {
        add_damage(&mut self.damage, area);
    }
}

/// The highlight of `level` moved from `old`: what shows of both items is
/// drawn again.
fn highlight_changed<A: Copy>(damage: &mut Vec<Rect>, level: &Level<A>, old: Option<usize>) {
    let layout = &level.layout;
    for index in [old, level.menu.highlighted()].into_iter().flatten() {
        add_damage(damage, layout.highlight(index).intersection(layout.view()));
    }
}

/// Adds `area` to `damage`, unless an area there has it already.
fn add_damage(damage: &mut Vec<Rect>, area: Rect) {
    if !area.is_empty() && !damage.iter().any(|damage| damage.contains(area)) {
        damage.push(area);
    }
}

/// Draws the part of `level` that is inside the clip of `canvas`, with
/// `font` and the colours `ui`, keeping the cells of a label in `cells`: its
/// frame, the entries that show, its highlight, the squares of colour and the
/// chevrons of its items, and the mark of a menu that scrolls.
fn draw_level<A: Copy>(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    cells: &mut Vec<CellChar>,
    level: &Level<A>,
    ui: &Ui,
) {
    let Level { menu, layout } = level;
    let rect = layout.menu();
    if !canvas.clip().intersects(rect) {
        return;
    }
    // The border, with its corners rounded over what is below the menu,
    // and inside it, the background.
    let (radius, border) = (layout.radius(), layout.border());
    canvas.fill_rounded_over(rect, radius, ui.border);
    // The border is a few pixels.
    let inside = border as i32;
    canvas.fill_rounded(
        Rect::new(
            rect.left + inside,
            rect.top + inside,
            rect.right - inside,
            rect.bottom - inside,
        ),
        radius.saturating_sub(border),
        ui.surface,
        ui.border,
    );
    canvas.fill(layout.mark(), ui.thumb);
    let canvas = &mut canvas.clipped(layout.view());
    let cell = font.cell();
    for (index, entry) in menu.entries().iter().enumerate() {
        if !canvas.clip().intersects(layout.entry(index)) {
            continue;
        }
        let (label, enabled, bold) = match entry {
            Entry::Item {
                label,
                enabled,
                bold,
                ..
            } => (label, *enabled, *bold),
            Entry::Submenu { label, enabled, .. } => (label, *enabled, false),
            Entry::Separator => {
                canvas.fill(layout.line(index), ui.line);
                continue;
            }
        };
        let background = if menu.highlighted() == Some(index) {
            canvas.fill_rounded(
                layout.highlight(index),
                layout.highlight_radius(),
                ui.highlight,
                ui.surface,
            );
            ui.highlight
        } else {
            ui.surface
        };
        let ink = if enabled { ui.text } else { ui.disabled };
        if let Some(color) = entry.color() {
            canvas.fill(layout.swatch(index), color);
        }
        if entry.is_submenu() {
            draw_side_chevron(
                canvas,
                layout.chevron(index),
                layout.stroke(),
                ink,
                Side::Right,
            );
        }
        let dim = if enabled { ui.shortcut } else { ui.disabled };
        let (aside, colors) = (layout.shortcut(index), (dim, background));
        if let Some(chord) = entry.chord() {
            draw_chord(canvas, font, cells, aside, chord, colors);
        } else if let Some(detail) = entry.about() {
            // As much of its end as fits: the part nearest to the item.
            text::fit_end(detail, (aside.width() / cell.width.max(1)) as usize, cells);
            draw_aside(canvas, font, cells, aside, colors);
        }
        let room = layout.text(index);
        if !canvas.clip().intersects(room) {
            continue;
        }
        let columns = room.width() / cell.width.max(1);
        text::fit(label, columns as usize, cells);
        // A cell is a few dozen pixels.
        let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
        font.draw(
            &mut canvas.clipped(room),
            Point::new(room.left, top),
            cells,
            FontStyle {
                bold,
                italic: false,
            },
            ink,
            background,
        );
    }
}

/// Draws `chord` on the right of `room`, with the colours `(ink,
/// background)`, if it fits whole there: a chord cut on its left would say
/// another one.
fn draw_chord(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    cells: &mut Vec<CellChar>,
    room: Rect,
    chord: Chord,
    colors: (Rgb, Rgb),
) {
    let label = chord.to_string();
    text::fit(&label, text::width(&label), cells);
    draw_aside(canvas, font, cells, room, colors);
}

/// Draws `cells` on the right of `room`, in the middle of its height, with the
/// colours `(ink, background)`, if they fit there.
fn draw_aside(
    canvas: &mut Canvas<'_>,
    font: &mut Font,
    cells: &[CellChar],
    room: Rect,
    (ink, background): (Rgb, Rgb),
) {
    let cell = font.cell();
    let width = u32::try_from(cells.len())
        .unwrap_or(u32::MAX)
        .saturating_mul(cell.width);
    if width > room.width() || !canvas.clip().intersects(room) {
        return;
    }
    // A cell, and the room of an item, are a few dozen pixels.
    let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
    font.draw(
        &mut canvas.clipped(room),
        Point::new(room.right - width as i32, top),
        cells,
        FontStyle::REGULAR,
        ink,
        background,
    );
}

#[cfg(test)]
mod tests {
    use meiga_core::input::ControlKeys;
    use meiga_render::{FontSystem, pixel};

    use super::*;
    use crate::view::FONT_FAMILIES;

    /// The colours of the default theme, with which the tests draw, by the
    /// names that they had before the themes.
    const BACKGROUND: Rgb = theme::DEFAULT.ui.surface;
    const BORDER: Rgb = theme::DEFAULT.ui.border;
    const HIGHLIGHT: Rgb = theme::DEFAULT.ui.highlight;
    const LINE: Rgb = theme::DEFAULT.ui.line;
    const TEXT: Rgb = theme::DEFAULT.ui.text;
    const DISABLED: Rgb = theme::DEFAULT.ui.disabled;
    const SHORTCUT: Rgb = theme::DEFAULT.ui.shortcut;

    /// The menu of a tab, with "Close other tabs" disabled, as with a
    /// single tab.
    fn entries() -> Vec<Entry<u8>> {
        vec![
            Entry::item("Duplicate tab", 1, true),
            Entry::Separator,
            Entry::item("Close tab", 2, true),
            Entry::item("Close other tabs", 3, false),
            Entry::item("Close tabs to the right", 4, true),
        ]
    }

    /// A menu with cells of 7 x 16 pixels, at 100 %, opened at (100, 50) of
    /// a window of 800 x 600, as in `meiga_core::ui::menu`: its items are
    /// from y = 53 to 85, 88 to 120, 120 to 152 and 152 to 184, and their
    /// highlights 2 pixels shorter above and below, from x = 105 to 288.
    fn open(keyboard: bool) -> MenuView<u8> {
        open_menu(Menu::new(entries()), keyboard)
    }

    fn open_menu(menu: Menu<u8>, keyboard: bool) -> MenuView<u8> {
        let mut view = MenuView::new();
        view.open(
            menu,
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(100, 50)),
            Rect::new(0, 0, 800, 600),
            keyboard,
        );
        view
    }

    const MENU: Rect = Rect::new(100, 50, 293, 187);
    const FIRST: Rect = Rect::new(105, 55, 288, 83);
    const SECOND: Rect = Rect::new(105, 90, 288, 118);

    fn damage(view: &mut MenuView<u8>) -> Vec<Rect> {
        let mut areas = Vec::new();
        view.take_damage(&mut |area| areas.push(area));
        areas
    }

    fn key(key: u16) -> KeyEvent {
        KeyEvent {
            key,
            scan: 0,
            character: 0,
            unshifted: 0,
            down: true,
            controls: ControlKeys::empty(),
            repeat: 1,
        }
    }

    #[test]
    fn it_draws_all_of_it_when_it_opens_and_closes_and_only_the_highlights_between() {
        let now = Instant::now();
        let mut view = open(false);
        assert!(view.is_open());
        assert_eq!(damage(&mut view), [MENU]);
        // The first move in the window, onto the first item: the window
        // follows the leave of the pointer from now on.
        assert!(view.moved(Point::new(150, 60), now));
        assert_eq!(damage(&mut view), [FIRST]);
        assert!(!view.moved(Point::new(160, 70), now));
        assert!(!view.has_damage());
        // Onto the second item: both are drawn again.
        view.moved(Point::new(150, 100), now);
        assert_eq!(damage(&mut view), [FIRST, SECOND]);
        // The disabled item highlights nothing, and outside the menu
        // neither.
        view.moved(Point::new(150, 130), now);
        assert_eq!(damage(&mut view), [SECOND]);
        assert!(!view.moved(Point::new(500, 130), now));
        assert!(!view.has_damage());
        // The pointer leaves the window, and comes back.
        view.moved(Point::new(150, 60), now);
        damage(&mut view);
        view.left();
        assert_eq!(damage(&mut view), [FIRST]);
        assert!(view.moved(Point::new(500, 130), now));
        // Without submenus, nothing waits.
        assert_eq!(view.tick(now), None);
        assert!(view.close());
        assert!(!view.close());
        assert_eq!(damage(&mut view), [MENU]);
        assert!(!view.is_open());
        // An area inside one that the next frame draws already is not
        // added: the highlights of a menu that has just opened.
        let mut view = open(true);
        view.key(&key(VK_DOWN));
        assert_eq!(damage(&mut view), [MENU]);
    }

    #[test]
    fn a_button_that_goes_down_and_up_in_the_menu_chooses_the_item_under_it() {
        let mut view = open(false);
        view.down(Button::Left, Point::new(150, 100));
        assert!(view.is_pressed());
        // It goes up on another item: that one, and the menu closes.
        assert_eq!(view.up(Button::Left, Point::new(150, 160)), Some(4));
        assert!(!view.is_open());
        assert!(!view.is_pressed());

        // The right button too, but not on a disabled item, nor when
        // another button goes up.
        let mut view = open(false);
        view.down(Button::Right, Point::new(150, 130));
        assert_eq!(view.up(Button::Left, Point::new(150, 130)), None);
        assert!(view.is_pressed());
        assert_eq!(view.up(Button::Right, Point::new(150, 130)), None);
        assert!(!view.is_pressed());
        // A button that went down before the menu opened chooses nothing.
        assert_eq!(view.up(Button::Left, Point::new(150, 60)), None);
        // The middle button presses nothing.
        view.down(Button::Middle, Point::new(150, 60));
        assert!(!view.is_pressed());
        // Losing the mouse takes the press back.
        view.down(Button::Left, Point::new(150, 60));
        view.capture_lost();
        assert!(!view.is_pressed());
        assert_eq!(view.up(Button::Left, Point::new(150, 60)), None);
        assert!(view.is_open());
        view.down(Button::Right, Point::new(150, 60));
        assert_eq!(view.up(Button::Right, Point::new(150, 60)), Some(1));
    }

    #[test]
    fn a_button_that_goes_down_outside_closes_it() {
        let mut view = open(false);
        damage(&mut view);
        view.down(Button::Left, Point::new(99, 60));
        assert!(!view.is_open());
        assert!(!view.is_pressed());
        assert_eq!(damage(&mut view), [MENU]);
        // Its border is the menu.
        let mut view = open(false);
        view.down(Button::Right, Point::new(100, 50));
        assert!(view.is_open());
        // Closed, it takes nothing.
        let mut view = MenuView::<u8>::new();
        view.down(Button::Left, Point::new(150, 60));
        assert_eq!(view.up(Button::Left, Point::new(150, 60)), None);
        assert_eq!(view.key(&key(VK_RETURN)), None);
        assert_eq!(view.tick(Instant::now()), None);
        view.left();
        assert!(!view.moved(Point::new(150, 60), Instant::now()));
        assert!(!view.has_damage());
    }

    #[test]
    fn the_keyboard_moves_the_highlight_and_chooses() {
        // Opened with the keyboard, its first item is highlighted.
        let mut view = open(true);
        damage(&mut view);
        assert_eq!(view.key(&key(VK_DOWN)), None);
        assert_eq!(damage(&mut view), [FIRST, SECOND]);
        // Down skips the disabled item; Home goes to the first item, and Up
        // from it, round, to the last one.
        view.key(&key(VK_DOWN));
        view.key(&key(VK_HOME));
        view.key(&key(VK_UP));
        assert_eq!(view.key(&key(VK_SPACE)), Some(4));
        assert!(!view.is_open());

        let mut view = open(true);
        view.key(&key(VK_END));
        view.key(&key(VK_UP));
        // The other keys, and the ones that go up, do nothing; nor do the
        // arrows to the sides, without a submenu nor neighbours.
        assert_eq!(view.key(&key(0x41)), None);
        let up = KeyEvent {
            down: false,
            ..key(VK_RETURN)
        };
        assert_eq!(view.key(&up), None);
        assert_eq!(view.key(&key(VK_LEFT)), None);
        assert_eq!(view.key(&key(VK_RIGHT)), None);
        assert!(view.is_open());
        assert_eq!(view.key(&key(VK_RETURN)), Some(2));

        // Opened with the mouse, Enter chooses nothing until an item is
        // highlighted, and Esc closes it.
        let mut view = open(false);
        assert_eq!(view.key(&key(VK_RETURN)), None);
        assert!(view.is_open());
        assert_eq!(view.key(&key(VK_ESCAPE)), None);
        assert!(!view.is_open());
    }

    #[test]
    fn it_covers_only_the_areas_inside_it() {
        let view = open(false);
        assert!(view.covers(SECOND));
        assert!(view.covers(Rect::new(108, 50, 285, 187)));
        assert!(!view.covers(Rect::new(99, 55, 288, 83)));
        assert!(!MenuView::<u8>::new().covers(SECOND));
        // Through the squares of its rounded corners, 8 pixels on each side,
        // what is below shows: it covers neither the whole menu nor its
        // first item.
        assert!(!view.covers(MENU));
        assert!(!view.covers(FIRST));
    }

    /// A menu of 20 items at (100, 0) of a window 200 pixels high, where 6
    /// and part of the seventh fit: they are 32 pixels high from y = 3, and
    /// the view ends at y = 197. The value of its setting is the item 10.
    fn long(keyboard: bool) -> MenuView<u8> {
        let entries = (0..20)
            .map(|index| Entry::item(format!("Font {index}"), index, true))
            .collect::<Vec<_>>();
        let mut view = MenuView::new();
        view.open(
            Menu::new(entries).with_current(Some(10)),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(100, 0)),
            Rect::new(0, 0, 800, 200),
            keyboard,
        );
        view
    }

    /// The whole of that menu, 7 cells and 32 pixels wide.
    const LONG: Rect = Rect::new(100, 0, 181, 200);

    #[test]
    fn the_list_of_a_setting_opens_with_its_value_in_view() {
        // The value is the last item that shows: from y = 165 to 197.
        let mut view = long(false);
        assert_eq!(damage(&mut view), [LONG]);
        view.down(Button::Left, Point::new(150, 180));
        assert_eq!(view.up(Button::Left, Point::new(150, 180)), Some(10));
        // Opened with the mouse, nothing is highlighted, and the keyboard
        // starts from the first item.
        let mut view = long(false);
        assert_eq!(view.key(&key(VK_RETURN)), None);
        view.key(&key(VK_DOWN));
        assert_eq!(view.key(&key(VK_RETURN)), Some(0));
        // Opened with the keyboard, it is highlighted.
        let mut view = long(true);
        assert_eq!(view.key(&key(VK_SPACE)), Some(10));
        let mut view = long(true);
        view.key(&key(VK_UP));
        assert_eq!(view.key(&key(VK_SPACE)), Some(9));
        // If it cannot be chosen, the first item is, in view.
        let entries = (0..20)
            .map(|index| Entry::item("Mono", index, index < 5))
            .collect::<Vec<_>>();
        let mut view = MenuView::new();
        view.open(
            Menu::new(entries).with_current(Some(19)),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(100, 0)),
            Rect::new(0, 0, 800, 200),
            true,
        );
        view.down(Button::Left, Point::new(130, 20));
        assert_eq!(view.up(Button::Left, Point::new(130, 20)), Some(0));
    }

    #[test]
    fn the_keyboard_scrolls_a_long_menu_as_far_as_its_highlight() {
        let mut view = long(true);
        damage(&mut view);
        // Up, inside the view: only both items are drawn again.
        view.key(&key(VK_UP));
        assert_eq!(
            damage(&mut view),
            [Rect::new(105, 167, 176, 195), Rect::new(105, 135, 176, 163)]
        );
        // Down to the last item that shows, and past it: the menu scrolls.
        view.key(&key(VK_DOWN));
        damage(&mut view);
        view.key(&key(VK_DOWN));
        assert_eq!(damage(&mut view), [LONG]);
        assert_eq!(view.key(&key(VK_RETURN)), Some(11));

        // Home and End go to the first and the last items, and past them it
        // goes round.
        let mut view = long(true);
        view.key(&key(VK_HOME));
        view.down(Button::Left, Point::new(150, 10));
        view.key(&key(VK_UP));
        assert_eq!(view.up(Button::Left, Point::new(150, 190)), Some(19));

        // An item that is cut shows whole, also if the pointer highlighted
        // it already: the wheel left 2 pixels of the first one.
        let mut view = long(false);
        view.wheel(Point::new(150, 4), 160, false, Instant::now());
        damage(&mut view);
        view.key(&key(VK_HOME));
        assert_eq!(damage(&mut view), [LONG]);
        view.key(&key(VK_HOME));
        assert!(!view.has_damage());
        assert_eq!(view.key(&key(VK_RETURN)), Some(0));
    }

    #[test]
    fn the_wheel_scrolls_a_long_menu() {
        let now = Instant::now();
        let at = Point::new(150, 10);
        let mut view = long(false);
        damage(&mut view);
        // The first item that shows is the fifth one, cut: the view starts
        // at 158. A notch forward goes up three items, and the pointer is on
        // another one, for the first time.
        assert!(view.wheel(at, 120, false, now));
        assert_eq!(damage(&mut view), [LONG]);
        assert_eq!(view.key(&key(VK_RETURN)), Some(2));

        let mut view = long(false);
        view.moved(at, now);
        damage(&mut view);
        // Less than a line, sideways, or out of the menu, nothing.
        assert!(!view.wheel(at, -30, false, now));
        assert!(!view.wheel(at, -120, true, now));
        assert!(!view.wheel(Point::new(300, 10), -120, false, now));
        assert!(!view.has_damage());
        // With the 30 before, a line: and as far as the last item.
        assert!(!view.wheel(at, -10, false, now));
        assert_eq!(damage(&mut view), [LONG]);
        view.wheel(at, -1200, false, now);
        view.down(Button::Left, Point::new(150, 190));
        assert_eq!(view.up(Button::Left, Point::new(150, 190)), Some(19));

        // By pages: 194 pixels.
        let mut view = long(false);
        view.set_wheel(None);
        view.wheel(at, -119, false, now);
        view.wheel(at, -1, false, now);
        assert_eq!(view.key(&key(VK_RETURN)), Some(11));
        // Another menu starts again.
        let mut view = long(false);
        view.wheel(at, -30, false, now);
        view.open(
            Menu::new(vec![Entry::item("Mono", 1, true); 9]),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(100, 0)),
            Rect::new(0, 0, 800, 200),
            false,
        );
        damage(&mut view);
        view.wheel(at, -10, false, now);
        assert!(!view.has_damage());
        // One that fits does not scroll, and a closed one takes nothing.
        let mut view = open(false);
        damage(&mut view);
        assert!(!view.wheel(Point::new(150, 60), -120, false, now));
        assert!(!view.has_damage());
        assert!(!MenuView::<u8>::new().wheel(at, -120, false, now));
    }

    const BLUE: Rgb = Rgb::new(0xa8, 0xbc, 0xff);
    const PURPLE: Rgb = Rgb::new(0xcb, 0x93, 0xff);

    /// A menu of a group: "Rename group", "Colour", which opens the colours,
    /// a separator, "Ungroup", and "Close group", disabled. At (100, 50), it
    /// is 132 wide: its items are from y = 53 to 85, 85 to 117, 120 to 152
    /// and 152 to 184, and its colours open on its right, from x = 232, its
    /// first one level with "Colour".
    fn group() -> Menu<u8> {
        Menu::new(vec![
            Entry::item("Rename group", 1, true),
            Entry::submenu(
                "Colour",
                vec![
                    Entry::item("Blue", 10, true).swatch(BLUE).bold(),
                    Entry::item("Purple", 11, true).swatch(PURPLE),
                ],
                true,
            ),
            Entry::Separator,
            Entry::item("Ungroup", 2, true),
            Entry::item("Close group", 3, false),
        ])
    }

    const GROUP_MENU: Rect = Rect::new(100, 50, 232, 187);
    const RENAME: Rect = Rect::new(105, 55, 227, 83);
    const COLOUR: Rect = Rect::new(105, 87, 227, 115);
    const UNGROUP: Rect = Rect::new(105, 122, 227, 150);
    /// The colours: 94 wide, from y = 82, their items from 85 to 117 and
    /// 117 to 149.
    const COLOURS: Rect = Rect::new(232, 82, 326, 152);
    const BLUE_ITEM: Rect = Rect::new(237, 87, 321, 115);
    const PURPLE_ITEM: Rect = Rect::new(237, 119, 321, 147);
    /// The item Blue without the squares of the rounded corners of the
    /// colours, 8 pixels on each side, which they do not cover: what they
    /// cover while they are open.
    const BLUE_INSIDE: Rect = Rect::new(240, 90, 318, 115);

    #[test]
    fn the_keyboard_opens_a_submenu_beside_its_item_and_chooses_in_it() {
        let mut view = open_menu(group(), true);
        assert_eq!(damage(&mut view), [GROUP_MENU]);
        view.key(&key(VK_DOWN));
        damage(&mut view);
        // →: the colours, with the first one highlighted, and the keys go
        // to them.
        assert_eq!(view.key(&key(VK_RIGHT)), None);
        assert_eq!(damage(&mut view), [COLOURS]);
        assert!(view.covers(BLUE_INSIDE));
        view.key(&key(VK_DOWN));
        assert_eq!(damage(&mut view), [BLUE_ITEM, PURPLE_ITEM]);
        // ←: back to "Colour", which stays highlighted.
        assert_eq!(view.key(&key(VK_LEFT)), None);
        assert_eq!(damage(&mut view), [COLOURS]);
        assert!(!view.covers(BLUE_INSIDE));
        // Enter opens them again, and chooses in them.
        assert_eq!(view.key(&key(VK_RETURN)), None);
        assert_eq!(damage(&mut view), [COLOURS]);
        view.key(&key(VK_END));
        assert_eq!(view.key(&key(VK_SPACE)), Some(11));
        assert!(!view.is_open());
        assert_eq!(
            damage(&mut view),
            [BLUE_ITEM, PURPLE_ITEM, GROUP_MENU, COLOURS]
        );

        // Esc closes the submenu first, and then the menu.
        let mut view = open_menu(group(), true);
        view.key(&key(VK_DOWN));
        view.key(&key(VK_SPACE));
        assert_eq!(view.key(&key(VK_ESCAPE)), None);
        assert!(view.is_open());
        assert!(!view.covers(BLUE_INSIDE));
        assert_eq!(view.key(&key(VK_ESCAPE)), None);
        assert!(!view.is_open());

        // A submenu that the pointer opened, without a highlight: the keys
        // move in the menu, and moving away from "Colour" closes it.
        let mut view = open_menu(group(), true);
        view.key(&key(VK_DOWN));
        let click = |view: &mut MenuView<u8>| {
            view.down(Button::Left, Point::new(150, 100));
            view.up(Button::Left, Point::new(150, 100));
        };
        damage(&mut view);
        click(&mut view);
        assert_eq!(damage(&mut view), [COLOURS]);
        view.key(&key(VK_DOWN));
        assert_eq!(damage(&mut view), [COLOUR, UNGROUP, COLOURS]);
        assert!(!view.covers(BLUE_INSIDE));
        // → on it highlights its first item, and the keys go to it, round.
        view.key(&key(VK_UP));
        click(&mut view);
        damage(&mut view);
        view.key(&key(VK_RIGHT));
        assert_eq!(damage(&mut view), [BLUE_ITEM]);
        view.key(&key(VK_DOWN));
        view.key(&key(VK_DOWN));
        assert!(view.covers(BLUE_INSIDE));
        assert_eq!(view.key(&key(VK_RETURN)), Some(10));
    }

    #[test]
    fn the_pointer_opens_and_closes_a_submenu_after_the_pause() {
        let now = Instant::now();
        let later = |ms| now + Duration::from_millis(ms);
        let mut view = open_menu(group(), false);
        view.set_delay(Duration::from_millis(400));
        damage(&mut view);
        // On "Colour": it opens once the pause ends, and the item stays
        // highlighted.
        view.moved(Point::new(150, 100), now);
        assert_eq!(damage(&mut view), [COLOUR]);
        assert_eq!(view.tick(later(100)), Some(later(400)));
        // Moving on the item does not wait again.
        view.moved(Point::new(160, 101), later(200));
        assert_eq!(view.tick(later(399)), Some(later(400)));
        assert!(!view.has_damage());
        assert_eq!(view.tick(later(400)), None);
        assert_eq!(damage(&mut view), [COLOURS]);
        assert_eq!(view.tick(later(500)), None);
        // In the colours: the pointer highlights there, and "Colour" stays.
        view.moved(Point::new(250, 130), later(600));
        assert_eq!(damage(&mut view), [PURPLE_ITEM]);
        // On another item of the menu: the colours close after the pause,
        // unless the pointer comes back first.
        view.moved(Point::new(150, 60), later(700));
        assert_eq!(damage(&mut view), [PURPLE_ITEM, COLOUR, RENAME]);
        assert_eq!(view.tick(later(800)), Some(later(1100)));
        view.moved(Point::new(150, 100), later(900));
        assert_eq!(view.tick(later(1100)), None);
        assert!(view.covers(BLUE_INSIDE));
        // Over the separator, out of the items: nothing changes, and
        // "Colour" stays highlighted.
        damage(&mut view);
        view.moved(Point::new(150, 119), later(1200));
        assert_eq!(view.tick(later(1300)), None);
        assert!(!view.has_damage());
        view.moved(Point::new(150, 130), later(1400));
        assert_eq!(view.tick(later(1799)), Some(later(1800)));
        assert_eq!(view.tick(later(1800)), None);
        assert!(!view.covers(BLUE_INSIDE));
        assert_eq!(damage(&mut view), [COLOUR, UNGROUP, COLOURS]);

        // On "Colour" and away before the pause: nothing opens.
        let mut view = open_menu(group(), false);
        view.moved(Point::new(150, 100), now);
        view.moved(Point::new(150, 130), later(100));
        assert_eq!(view.tick(later(500)), None);
        assert!(!view.covers(BLUE_INSIDE));
        // Without a pause, at the next frame; and the keys stop the waiting.
        view.set_delay(Duration::ZERO);
        view.moved(Point::new(150, 100), later(600));
        view.key(&key(VK_HOME));
        assert_eq!(view.tick(later(600)), None);
        assert!(!view.covers(BLUE_INSIDE));
        view.moved(Point::new(150, 101), later(700));
        assert_eq!(view.tick(later(700)), None);
        assert!(view.covers(BLUE_INSIDE));
        // Leaving the window stops it too, and leaves only "Colour"
        // highlighted.
        view.moved(Point::new(250, 100), later(800));
        view.moved(Point::new(150, 60), later(900));
        damage(&mut view);
        view.left();
        assert_eq!(damage(&mut view), [RENAME, COLOUR]);
        assert_eq!(view.tick(later(2000)), None);
        assert!(view.covers(BLUE_INSIDE));
        // A key that the menu does not take, as Shift or a letter, leaves
        // what waits.
        const VK_SHIFT: u16 = 0x10;
        let mut view = open_menu(group(), false);
        view.set_delay(Duration::from_millis(400));
        view.moved(Point::new(150, 100), now);
        view.key(&key(VK_SHIFT));
        view.key(&key(u16::from(b'X')));
        assert_eq!(view.tick(later(400)), None);
        assert!(view.covers(BLUE_INSIDE));
        // On "Colour", which the keyboard highlighted: the pointer draws
        // nothing, but the pause waits, and the window has to come back for
        // its end.
        let mut view = open_menu(group(), true);
        view.set_delay(Duration::from_millis(400));
        view.key(&key(VK_DOWN));
        damage(&mut view);
        assert!(!view.is_waiting());
        view.moved(Point::new(150, 100), now);
        assert!(!view.has_damage());
        assert!(view.is_waiting());
        assert_eq!(view.tick(later(400)), None);
        assert!(view.covers(BLUE_INSIDE));
        assert!(!view.is_waiting());
        // On its way from "Colour" to the colours over "Ungroup", the
        // pointer leaves "Colour" highlighted once it is in them: ← closes
        // them, and Enter opens them again.
        let mut view = open_menu(group(), false);
        view.set_delay(Duration::from_millis(400));
        view.moved(Point::new(150, 100), now);
        assert_eq!(view.tick(later(400)), None);
        view.moved(Point::new(150, 130), later(500));
        view.moved(Point::new(250, 100), later(600));
        assert!(!view.is_waiting());
        assert_eq!(view.key(&key(VK_LEFT)), None);
        assert_eq!(view.key(&key(VK_RETURN)), None);
        assert!(view.covers(BLUE_INSIDE));
    }

    #[test]
    fn the_pointer_goes_from_a_submenu_to_another_after_the_pause() {
        let now = Instant::now();
        let later = |ms| now + Duration::from_millis(ms);
        // Two items with submenus, from y = 53 to 85 and 85 to 117, in a
        // menu 90 wide: their submenus open from x = 190, the first one
        // from y = 50 to 88, and the second one from 82 to 120.
        let mut view = open_menu(
            Menu::new(vec![
                Entry::submenu("Colour", vec![Entry::item("Blue", 10, true)], true),
                Entry::submenu("Move", vec![Entry::item("Left", 20, true)], true),
            ]),
            false,
        );
        view.set_delay(Duration::from_millis(400));
        let first = Rect::new(200, 55, 240, 60);
        let second = Rect::new(200, 110, 240, 115);
        view.moved(Point::new(120, 60), now);
        assert_eq!(view.tick(later(400)), None);
        assert!(view.covers(first));
        // On the other one: its submenu opens after the pause, instead of
        // the first one.
        view.moved(Point::new(120, 100), later(500));
        assert_eq!(view.tick(later(600)), Some(later(900)));
        assert!(view.covers(first));
        assert_eq!(view.tick(later(900)), None);
        assert!(view.covers(second));
        assert!(!view.covers(first));
        // On the first one again, and out of the menu before the pause:
        // nothing waits, and the second one stays open.
        view.moved(Point::new(120, 60), later(1000));
        assert!(view.is_waiting());
        view.moved(Point::new(50, 60), later(1100));
        assert!(!view.is_waiting());
        assert_eq!(view.tick(later(1400)), None);
        assert!(view.covers(second));
        assert!(!view.covers(first));
    }

    #[test]
    fn out_of_the_items_nothing_waits_and_the_submenu_stays_open() {
        let now = Instant::now();
        let later = |ms| now + Duration::from_millis(ms);
        // The colours open, and the pointer goes on to "Rename group", which
        // would close them after the pause; but it leaves the items first,
        // over the separator: they stay open, with "Colour" highlighted.
        let mut view = open_menu(group(), false);
        view.set_delay(Duration::from_millis(400));
        view.moved(Point::new(150, 100), now);
        assert_eq!(view.tick(later(400)), None);
        view.moved(Point::new(150, 60), later(500));
        assert!(view.is_waiting());
        damage(&mut view);
        view.moved(Point::new(150, 119), later(600));
        assert!(!view.is_waiting());
        assert_eq!(damage(&mut view), [RENAME, COLOUR]);
        assert_eq!(view.tick(later(2000)), None);
        assert!(view.covers(BLUE_INSIDE));
        // So out of the menu, below it.
        view.moved(Point::new(150, 60), later(2100));
        view.moved(Point::new(150, 300), later(2200));
        assert!(!view.is_waiting());
        assert_eq!(view.tick(later(3000)), None);
        assert!(view.covers(BLUE_INSIDE));
    }

    #[test]
    fn a_click_opens_a_submenu_at_once_and_chooses_in_it() {
        let mut view = open_menu(group(), false);
        damage(&mut view);
        view.down(Button::Left, Point::new(150, 100));
        assert_eq!(view.up(Button::Left, Point::new(150, 100)), None);
        assert!(view.covers(BLUE_INSIDE));
        assert_eq!(damage(&mut view), [COLOURS, COLOUR]);
        // Again: it stays open.
        view.down(Button::Left, Point::new(150, 100));
        assert_eq!(view.up(Button::Left, Point::new(150, 100)), None);
        assert!(view.covers(BLUE_INSIDE));
        // A button in the colours presses the menu, and chooses there.
        view.down(Button::Right, Point::new(250, 100));
        assert!(view.is_pressed());
        assert_eq!(view.up(Button::Right, Point::new(250, 130)), Some(11));
        assert!(!view.is_open());
        assert_eq!(damage(&mut view), [GROUP_MENU, COLOURS]);
        // Outside both, it closes them.
        let mut view = open_menu(group(), true);
        view.key(&key(VK_DOWN));
        view.key(&key(VK_RIGHT));
        view.down(Button::Left, Point::new(400, 100));
        assert!(!view.is_open());
    }

    #[test]
    fn a_menu_with_neighbours_asks_for_them_with_the_side_arrows() {
        let menu = |keyboard| open_menu(group().with_neighbours(20, 21), keyboard);
        let mut view = menu(true);
        assert_eq!(view.key(&key(VK_LEFT)), Some(20));
        assert!(!view.is_open());
        let mut view = menu(true);
        assert_eq!(view.key(&key(VK_RIGHT)), Some(21));
        assert!(!view.is_open());
        // On "Colour", → opens the colours, and from them, → asks for the
        // next menu; ← closes them first.
        let mut view = menu(true);
        view.key(&key(VK_DOWN));
        assert_eq!(view.key(&key(VK_RIGHT)), None);
        assert_eq!(view.key(&key(VK_LEFT)), None);
        assert!(view.is_open());
        assert_eq!(view.key(&key(VK_LEFT)), Some(20));
        let mut view = menu(true);
        view.key(&key(VK_DOWN));
        view.key(&key(VK_RIGHT));
        assert_eq!(view.key(&key(VK_RIGHT)), Some(21));
        assert!(!view.is_open());
        // Opened by the pointer, without a highlight in it, → highlights
        // its first item instead.
        let mut view = menu(false);
        view.down(Button::Left, Point::new(150, 100));
        view.up(Button::Left, Point::new(150, 100));
        assert_eq!(view.key(&key(VK_RIGHT)), None);
        assert_eq!(view.key(&key(VK_RETURN)), Some(10));
    }

    #[test]
    fn it_covers_the_areas_inside_its_submenu_too() {
        let mut view = open_menu(group(), true);
        view.key(&key(VK_DOWN));
        view.key(&key(VK_RIGHT));
        // Without the squares of their rounded corners.
        assert!(view.covers(Rect::new(240, 82, 318, 152)));
        assert!(view.covers(Rect::new(108, 50, 224, 187)));
        assert!(!view.covers(COLOURS));
        assert!(!view.covers(GROUP_MENU));
        // Across both, it covers it with neither.
        assert!(!view.covers(Rect::new(200, 90, 300, 100)));
    }

    #[test]
    fn it_takes_the_colours_of_another_theme() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let mut view = MenuView::new();
        let ui = theme::LOUSA.ui;
        // Closed, there is nothing to draw again.
        view.set_ui(ui);
        let mut areas = Vec::new();
        view.take_damage(&mut |area| areas.push(area));
        assert!(areas.is_empty());
        view.set_ui(theme::DEFAULT.ui);
        view.open(
            Menu::new(entries()),
            96,
            font.cell(),
            Anchor::At(Point::new(10, 10)),
            Rect::new(0, 0, 400, 300),
            true,
        );
        view.take_damage(&mut |_| {});
        view.set_ui(ui);
        view.take_damage(&mut |area| areas.push(area));
        let layout = view.shown.as_ref().unwrap().first.layout.clone();
        assert_eq!(areas, [layout.menu()]);
        let size = Size::new(400, 300);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        view.draw(&mut canvas, &mut font);
        let at = |x: i32, y: i32| pixels[y as usize * 400 + x as usize];
        assert_eq!(at(18, 10), pixel(ui.border));
        assert_eq!(at(20, 12), pixel(ui.surface));
        assert_eq!(at(20, 20), pixel(ui.highlight));
        assert_eq!(at(11, 46), pixel(ui.line));
        assert!(text_in(&pixels, 400, layout.text(0), ui.text, ui.highlight));
        assert!(text_in(
            &pixels,
            400,
            layout.text(3),
            ui.disabled,
            ui.surface
        ));
    }

    #[test]
    fn it_draws_its_border_its_highlight_and_its_text() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let mut view = MenuView::new();
        view.open(
            Menu::new(entries()),
            96,
            font.cell(),
            Anchor::At(Point::new(10, 10)),
            Rect::new(0, 0, 400, 300),
            true,
        );
        let layout = view.shown.as_ref().unwrap().first.layout.clone();
        let size = Size::new(400, 300);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        view.draw(&mut canvas, &mut font);
        let at = |x: i32, y: i32| pixels[y as usize * 400 + x as usize];
        let menu = layout.menu();
        assert_eq!((menu.left, menu.top, menu.height()), (10, 10, 137));
        // The border, the background above the first item, and the first
        // item, highlighted, beside its text.
        assert_eq!(at(18, 10), pixel(BORDER));
        assert_eq!(at(menu.right - 9, menu.bottom - 1), pixel(BORDER));
        assert_eq!(at(20, 12), pixel(BACKGROUND));
        assert_eq!(at(20, 20), pixel(HIGHLIGHT));
        // The corners of the menu, rounded to 8 pixels, leave what is below
        // them, here nothing, and the edge of each one mixes the border with
        // it; and the ones of the highlight, rounded to 4, leave the
        // background.
        assert_eq!(at(10, 10), 0);
        assert_eq!(at(menu.right - 1, menu.bottom - 1), 0);
        assert!(![0, pixel(BORDER)].contains(&at(14, 10)));
        assert_eq!(at(15, 15), pixel(BACKGROUND));
        assert!(![pixel(BACKGROUND), pixel(HIGHLIGHT)].contains(&at(16, 15)));
        // The border all around, in the middle of each side, and the
        // background inside it.
        let (middle_x, middle_y) = ((menu.left + menu.right) / 2, (menu.top + menu.bottom) / 2);
        assert_eq!(at(menu.left, middle_y), pixel(BORDER));
        assert_eq!(at(menu.right - 1, middle_y), pixel(BORDER));
        assert_eq!(at(middle_x, menu.top), pixel(BORDER));
        assert_eq!(at(middle_x, menu.bottom - 1), pixel(BORDER));
        assert_eq!(at(menu.left + 1, middle_y), pixel(BACKGROUND));
        assert_eq!(at(menu.right - 2, middle_y), pixel(BACKGROUND));
        // The line of the separator, from border to border.
        assert_eq!(layout.line(1), Rect::new(11, 46, menu.right - 1, 47));
        assert_eq!(at(11, 46), pixel(LINE));
        assert_eq!(at(11, 45), pixel(BACKGROUND));
        // Nothing outside the menu.
        assert_eq!(at(9, 10), 0);
        assert_eq!(at(menu.right, 10), 0);
        // The text of the items, in their colours: the first one on the
        // highlight, and the disabled one dimmer.
        assert!(text_in(&pixels, 400, layout.text(0), TEXT, HIGHLIGHT));
        assert!(text_in(&pixels, 400, layout.text(2), TEXT, BACKGROUND));
        assert!(!text_in(&pixels, 400, layout.text(2), DISABLED, BACKGROUND));
        assert!(text_in(&pixels, 400, layout.text(3), DISABLED, BACKGROUND));
    }

    #[test]
    fn a_long_menu_draws_what_shows_and_the_mark_that_says_which_part_it_is() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let mut view = long(true);
        let size = Size::new(400, 200);
        let mut frame = |view: &mut MenuView<u8>| {
            let mut pixels = vec![0; size.area() as usize];
            let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
            view.draw(&mut canvas, &mut font);
            pixels
        };
        // The value is the last item that shows, highlighted as far as 2
        // pixels before the end of the view; and the item 4, cut, does not
        // reach the padding nor the border above the view.
        let pixels = frame(&mut view);
        let at = |pixels: &[u32], x: i32, y: i32| pixels[y as usize * 400 + x as usize];
        assert_eq!(at(&pixels, 110, 180), pixel(HIGHLIGHT));
        assert_eq!(at(&pixels, 110, 196), pixel(BACKGROUND));
        assert_eq!(at(&pixels, 110, 199), pixel(BORDER));
        assert_eq!(at(&pixels, 110, 0), pixel(BORDER));
        for y in [1, 2, 197, 198] {
            assert!((116..165).all(|x| at(&pixels, x, y) == pixel(BACKGROUND)));
        }
        // The mark, 194 * 194 / 640 pixels high: at 158 of the 446 that the
        // entries scroll, its top is 48 below the one of the view.
        let thumb = pixel(theme::DEFAULT.ui.thumb);
        let mark = |pixels: &[u32]| {
            (0..200)
                .filter(|&y| at(pixels, 177, y) == thumb && at(pixels, 178, y) == thumb)
                .collect::<Vec<_>>()
        };
        assert_eq!(mark(&pixels), (51..109).collect::<Vec<_>>());
        assert_ne!(at(&pixels, 176, 60), thumb);
        assert_ne!(at(&pixels, 179, 60), thumb);
        view.key(&key(VK_HOME));
        assert_eq!(mark(&frame(&mut view)), (3..61).collect::<Vec<_>>());
        // One that fits has no mark.
        let pixels = frame(&mut open(false));
        assert!(!pixels.contains(&thumb));
    }

    #[test]
    fn the_wheel_closes_the_submenu_of_an_item_that_moves() {
        let now = Instant::now();
        // "Colour" and its colours, in a window where the menu has 74 pixels
        // of its 131, and the submenu fits.
        let mut view = MenuView::new();
        view.open(
            group(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(100, 0)),
            Rect::new(0, 0, 800, 80),
            true,
        );
        view.key(&key(VK_DOWN));
        view.key(&key(VK_RIGHT));
        let colours = Rect::new(240, 20, 280, 40);
        assert!(view.covers(colours));
        damage(&mut view);
        // On the submenu, which fits, it does nothing.
        view.wheel(Point::new(250, 30), -120, false, now);
        assert!(view.covers(colours));
        assert!(!view.has_damage());
        // On the menu, it scrolls it, and the submenu closes.
        view.wheel(Point::new(150, 10), -120, false, now);
        assert!(!view.covers(colours));
        assert_eq!(
            damage(&mut view),
            [Rect::new(100, 0, 232, 80), Rect::new(232, 0, 326, 70)]
        );
        // A submenu that does not fit scrolls, and stays open.
        let groups = (0..9)
            .map(|index| Entry::item("Group", index, true))
            .collect::<Vec<_>>();
        let mut view = MenuView::new();
        view.open(
            Menu::new(vec![Entry::submenu("Add tab to group", groups, true)]),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 800, 100),
            true,
        );
        view.key(&key(VK_RIGHT));
        let at = Point::new(190, 90);
        view.wheel(at, -1200, false, now);
        view.down(Button::Left, at);
        assert_eq!(view.up(Button::Left, at), Some(8));
    }

    #[test]
    fn it_writes_the_text_of_its_items_in_their_middle_cut_to_their_room() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        // A window narrower than the menu, which cuts it, and with it the
        // text of its longest item, "Close tabs to the right".
        let size = Size::new(150, 300);
        let mut view = MenuView::new();
        view.open(
            Menu::new(entries()),
            96,
            cell,
            Anchor::At(Point::new(0, 10)),
            Rect::from_size(size),
            true,
        );
        let layout = view.shown.as_ref().unwrap().first.layout.clone();
        assert_eq!(layout.menu().width(), 150);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 150).unwrap();
        view.draw(&mut canvas, &mut font);
        // Each text as the font writes it from the left of its room, in the
        // middle of its height, with as many cells as fit: the first item
        // on its highlight, and the last one cut, with "…".
        for (index, label, background) in [
            (0, "Duplicate tab", HIGHLIGHT),
            (4, "Close tabs to the right", BACKGROUND),
        ] {
            let room = layout.text(index);
            let columns = (room.width() / cell.width) as usize;
            let mut cells = Vec::new();
            text::fit(label, columns, &mut cells);
            let mut expected = vec![0; size.area() as usize];
            let mut canvas = Canvas::new(&mut expected, size, 150).unwrap();
            canvas.fill(room, background);
            let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
            font.draw(
                &mut canvas.clipped(room),
                Point::new(room.left, top),
                &cells,
                FontStyle::REGULAR,
                TEXT,
                background,
            );
            let same = (room.top..room.bottom).all(|y| {
                (room.left..room.right).all(|x| {
                    let at = y as usize * 150 + x as usize;
                    pixels[at] == expected[at]
                })
            });
            assert!(same, "the text of {label:?}");
        }
        // The last one does not fit whole.
        assert!(layout.text(4).width() / cell.width < 23);
    }

    /// The menu of a tab with the chords of its shortcuts, the disabled item
    /// with one too.
    fn with_shortcuts() -> Menu<u8> {
        let ctrl_shift = |key: u8| Some(Chord::new(Chord::CTRL | Chord::SHIFT, key.into()));
        let mut entries = entries();
        for (index, key) in [(0, b'D'), (2, b'W'), (3, b'O')] {
            entries[index] = entries[index].clone().shortcut(ctrl_shift(key));
        }
        Menu::new(entries)
    }

    #[test]
    fn it_writes_the_shortcuts_dimmer_on_the_right_of_their_items() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let size = Size::new(500, 300);
        let mut view = MenuView::new();
        view.open(
            with_shortcuts(),
            96,
            cell,
            Anchor::At(Point::new(10, 10)),
            Rect::from_size(size),
            true,
        );
        let layout = view.shown.as_ref().unwrap().first.layout.clone();
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 500).unwrap();
        view.draw(&mut canvas, &mut font);
        // The chord of the first item as the font writes it on the right of
        // its room, in the middle of its height, on the highlight.
        let room = layout.shortcut(0);
        let width = 12 * cell.width;
        assert!(room.width() >= width);
        let mut cells = Vec::new();
        text::fit("Ctrl+Shift+D", 12, &mut cells);
        let mut expected = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut expected, size, 500).unwrap();
        canvas.fill(room, HIGHLIGHT);
        let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
        font.draw(
            &mut canvas.clipped(room),
            Point::new(room.right - width as i32, top),
            &cells,
            FontStyle::REGULAR,
            SHORTCUT,
            HIGHLIGHT,
        );
        let same = (room.top..room.bottom).all(|y| {
            (room.left..room.right).all(|x| {
                let at = y as usize * 500 + x as usize;
                pixels[at] == expected[at]
            })
        });
        assert!(same, "the chord of the first item");
        // Dimmer than the texts, and as the text of a disabled item.
        assert!(text_in(
            &pixels,
            500,
            layout.shortcut(2),
            SHORTCUT,
            BACKGROUND
        ));
        assert!(text_in(&pixels, 500, layout.text(2), TEXT, BACKGROUND));
        assert!(!text_in(&pixels, 500, layout.text(2), SHORTCUT, BACKGROUND));
        assert!(text_in(
            &pixels,
            500,
            layout.shortcut(3),
            DISABLED,
            BACKGROUND
        ));
        // Nothing for an item without a shortcut.
        let empty = layout.shortcut(4);
        assert!(!empty.is_empty());
        assert!(!text_in(&pixels, 500, empty, SHORTCUT, BACKGROUND));
    }

    #[test]
    fn a_shortcut_that_does_not_fit_whole_is_not_written() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let open = |width: u32| {
            let mut view = MenuView::new();
            view.open(
                with_shortcuts(),
                96,
                cell,
                Anchor::At(Point::new(0, 0)),
                Rect::new(0, 0, width as i32, 300),
                false,
            );
            view
        };
        // A window a pixel narrower than the menu: the chords have a pixel
        // less than they need.
        let width = open(1000)
            .shown
            .as_ref()
            .unwrap()
            .first
            .layout
            .menu()
            .width()
            - 1;
        let mut view = open(width);
        let layout = view.shown.as_ref().unwrap().first.layout.clone();
        assert_eq!(layout.shortcut(2).width(), 12 * cell.width - 1);
        let size = Size::new(width, 300);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, width as usize).unwrap();
        view.draw(&mut canvas, &mut font);
        let room = layout.shortcut(2);
        let blank = (room.top..room.bottom).all(|y| {
            (room.left..room.right)
                .all(|x| pixels[y as usize * width as usize + x as usize] == pixel(BACKGROUND))
        });
        assert!(blank);
        assert!(text_in(
            &pixels,
            width as usize,
            layout.text(2),
            TEXT,
            BACKGROUND
        ));
    }

    #[test]
    fn a_detail_that_does_not_fit_loses_its_start() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let menu = |enabled| {
            Menu::new(vec![
                Entry::item("meiga", 1, enabled).detail(r"~\source\repos".to_owned()),
            ])
        };
        // What the menu shows in the room of the detail, and what it has to
        // show there: these cells, on its right, in this colour.
        let mut check = |width: u32, enabled: bool, shown: &str, ink: Rgb| {
            let size = Size::new(width, 60);
            let bounds = Rect::from_size(size);
            let mut view = MenuView::new();
            let anchor = Anchor::At(Point::new(0, 0));
            view.open(menu(enabled), 96, cell, anchor, bounds, false);
            let layout = view.shown.as_ref().unwrap().first.layout.clone();
            let room = layout.shortcut(0);
            let mut pixels = vec![0; size.area() as usize];
            let mut canvas = Canvas::new(&mut pixels, size, width as usize).unwrap();
            view.draw(&mut canvas, &mut font);
            let mut expected = vec![0; size.area() as usize];
            let mut canvas = Canvas::new(&mut expected, size, width as usize).unwrap();
            canvas.fill(room, BACKGROUND);
            let cells: Vec<CellChar> = text::cells(shown).collect();
            let left = room.right - cells.len() as i32 * cell.width as i32;
            let top = room.top + (room.height() as i32 - cell.height as i32) / 2;
            font.draw(
                &mut canvas.clipped(room),
                Point::new(left, top),
                &cells,
                FontStyle::REGULAR,
                ink,
                BACKGROUND,
            );
            assert!(!room.is_empty(), "{width}");
            for y in room.top..room.bottom {
                let row = (y as u32 * width) as usize;
                let (from, to) = (row + room.left as usize, row + room.right as usize);
                assert_eq!(pixels[from..to], expected[from..to], "{shown}, {y}");
            }
        };
        // All of it: 19 cells, 15 on each side, the border and the gap.
        let whole = 19 * cell.width + 32 + 24;
        check(whole, true, r"~\source\repos", SHORTCUT);
        check(whole + 50, false, r"~\source\repos", DISABLED);
        // The end of it, in the cells that fit.
        check(whole - 1, true, r"…source\repos", SHORTCUT);
        check(whole - 7 * cell.width, true, r"…\repos", SHORTCUT);
    }

    #[test]
    fn the_text_of_a_bold_item_is_bold() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let mut view = MenuView::new();
        view.open(
            Menu::new(vec![
                Entry::item("PowerShell", 1, true),
                Entry::item("PowerShell", 2, true).bold(),
            ]),
            96,
            font.cell(),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 200, 100),
            false,
        );
        let layout = view.shown.as_ref().unwrap().first.layout.clone();
        let size = Size::new(200, 100);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 200).unwrap();
        view.draw(&mut canvas, &mut font);
        // How far its pixels are from the background, in all.
        let ink = |area: Rect| -> u32 {
            let [_, r, g, b] = pixel(BACKGROUND).to_be_bytes();
            (area.top..area.bottom)
                .flat_map(|y| (area.left..area.right).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let [_, pr, pg, pb] = pixels[y as usize * 200 + x as usize].to_be_bytes();
                    u32::from(pr.abs_diff(r))
                        + u32::from(pg.abs_diff(g))
                        + u32::from(pb.abs_diff(b))
                })
                .sum()
        };
        let (regular, bold) = (ink(layout.text(0)), ink(layout.text(1)));
        assert!(regular > 0);
        assert!(
            bold > regular * 11 / 10,
            "{bold} is not much more than {regular}"
        );
    }

    /// Whether `area` of `pixels`, `width` wide, has only text of `text`
    /// on `background`, with some ink.
    fn text_in(pixels: &[u32], width: usize, area: Rect, text: Rgb, background: Rgb) -> bool {
        let channels = |color: Rgb| [color.r, color.g, color.b];
        let (text, background_channels) = (channels(text), channels(background));
        let mut ink = false;
        for y in area.top..area.bottom {
            for x in area.left..area.right {
                let value = pixels[y as usize * width + x as usize];
                let [_, r, g, b] = value.to_be_bytes();
                let between = [r, g, b]
                    .iter()
                    .zip(text.iter().zip(&background_channels))
                    .all(|(&c, (&t, &b))| (t.min(b)..=t.max(b)).contains(&c));
                if !between {
                    return false;
                }
                ink |= value != pixel(background);
            }
        }
        ink
    }

    #[test]
    fn it_draws_the_chevrons_of_its_submenus_and_the_squares_of_their_colours() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let mut view = MenuView::new();
        view.open(
            group(),
            96,
            font.cell(),
            Anchor::At(Point::new(10, 10)),
            Rect::new(0, 0, 400, 300),
            true,
        );
        view.key(&key(VK_DOWN));
        view.key(&key(VK_RIGHT));
        let shown = view.shown.as_ref().unwrap();
        let (first, sub) = (
            shown.first.layout.clone(),
            shown.sub.as_ref().unwrap().level.layout.clone(),
        );
        let size = Size::new(400, 300);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        view.draw(&mut canvas, &mut font);
        let at = |x: i32, y: i32| pixels[y as usize * 400 + x as usize];
        // The chevron of "Colour", on its highlight, in the colour of the
        // text: its first step at its top-left corner, and its tip in the
        // middle of its right side; and none after "Rename group".
        let chevron = first.chevron(1);
        assert_eq!(at(chevron.left, chevron.top), pixel(TEXT));
        assert_eq!(at(chevron.right - 1, chevron.top + 3), pixel(TEXT));
        assert_eq!(at(chevron.right - 1, chevron.top), pixel(HIGHLIGHT));
        let none = first.chevron(0);
        assert_eq!(at(none.left, none.top), pixel(BACKGROUND));
        // The submenu, beside it, with a square of each colour before its
        // name: the bold one, Blue, highlighted.
        assert_eq!(sub.menu().left, first.menu().right);
        let blue = sub.swatch(0);
        assert_eq!(at(blue.left, blue.top), pixel(BLUE));
        assert_eq!(at(blue.right - 1, blue.bottom - 1), pixel(BLUE));
        assert_eq!(at(blue.left - 1, blue.top), pixel(HIGHLIGHT));
        let purple = sub.swatch(1);
        assert_eq!(at(purple.left, purple.top), pixel(PURPLE));
        assert_eq!(at(purple.left - 1, purple.top), pixel(BACKGROUND));
        assert!(text_in(&pixels, 400, sub.text(0), TEXT, HIGHLIGHT));
        assert!(text_in(&pixels, 400, sub.text(1), TEXT, BACKGROUND));
        // A disabled one has its chevron dimmer.
        let mut view = MenuView::new();
        view.open(
            Menu::new(vec![Entry::submenu(
                "Add tab to group",
                Vec::<Entry<u8>>::new(),
                false,
            )]),
            96,
            font.cell(),
            Anchor::At(Point::new(10, 10)),
            Rect::new(0, 0, 400, 300),
            false,
        );
        let chevron = view.shown.as_ref().unwrap().first.layout.chevron(0);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        view.draw(&mut canvas, &mut font);
        assert_eq!(
            pixels[chevron.top as usize * 400 + chevron.left as usize],
            pixel(DISABLED)
        );
    }
}
