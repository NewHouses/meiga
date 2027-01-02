//! A menu over the window: a list of items, which separators can group, the
//! item that the pointer or the keyboard highlights, and where each part goes
//! (ADR 0021). The first one was the menu of a tab, and the second one, the
//! menu of the profiles (ADR 0022).
//!
//! The sizes are the ones of the menus of WinUI (`MenuFlyout`), which the
//! menu of a tab is in Windows Terminal, as they are with the mouse and the
//! keyboard, in pixels at a scale of 100 %: a border of 1, and 2 more above
//! the first entry and below the last one; items 28 high, with 4 on their
//! sides and 2 above and below them that their highlight does not reach,
//! and their text 11 from the sides of the highlight; and separators, a line
//! of 1 across the menu, with 1 above and below it. The menu is as wide as
//! its longest item, and never wider than the window.
//!
//! A menu opens with its top-left corner where the pointer is, as the menus
//! of Windows, or below a part of the window, from its left side, such as
//! the tab whose menu the keyboard opens. If it does not fit on that side, it
//! goes on the other one, and it does not leave the window: the entries that
//! do not fit in it scroll (subphase 10.1), with a mark on the right that
//! says which ones show, and the pointer highlights and chooses only what
//! shows. The list of the values of a setting opens below it too, at least as
//! wide as it, with the value that it has in view.
//!
//! Only the items that can be chosen are highlighted: the keyboard skips the
//! separators and the disabled items, and goes round from the last item to
//! the first one, and the pointer highlights nothing over them.
//!
//! Since subphase 6.3, an item can open a submenu on its side, as in
//! Windows and Chrome, with a chevron on its right that says so: beside the
//! item, with its first entry level with it, on the right of the menu or,
//! if it does not fit, on its left. An item can also have a square of a
//! colour before its text, as the groups of tabs and their colours: then
//! all the items of its menu leave room for it, so that their texts start
//! at the same place. And a menu can say what ← and → ask for when they
//! neither open nor close a submenu: the menus on each side of it, as in a
//! menu bar of Windows.
//!
//! On the right of an item goes the chord of its shortcut (subphase 8.3) or,
//! if it has none, a detail of it, dimmer too, as the folder where a
//! favourite is (subphase 11.1).

use std::borrow::Cow;

use super::{coord, scale};
use crate::color::Rgb;
use crate::geometry::{Point, Rect, Size};
use crate::shortcut::Chord;
use crate::text;

/// The border, and the space between it and the first and the last entries.
const BORDER: u32 = 1;
const PADDING: u32 = 2;
/// The corners of the menu, rounded as the flyouts of WinUI 3, and the ones
/// of the highlight of an item, as its controls (ADR 0054).
const RADIUS: u32 = 8;
const HIGHLIGHT_RADIUS: u32 = 4;
/// The highlight of an item, the space on its sides and above and below it,
/// and the one between it and the text.
const ITEM: u32 = 28;
const ITEM_SIDE: u32 = 4;
const ITEM_GAP: u32 = 2;
const TEXT_PADDING: u32 = 11;
/// The line of a separator, and the space above and below it.
const LINE: u32 = 1;
const LINE_GAP: u32 = 1;
/// The square of colour before the text of an item, and the space between
/// it and the text.
const SWATCH: u32 = 12;
const SWATCH_GAP: u32 = 8;
/// The room on the right of the text of an item that opens a submenu, and
/// its chevron, in the middle of that room, twice as high as it is wide,
/// drawn with lines as thick as `STROKE`.
const ARROW: u32 = 16;
const CHEVRON: u32 = 4;
const STROKE: u32 = 1;
/// The least space between the text of an item and its shortcut, or its
/// detail, on the right of the item, as in the menus of WinUI 3 (ADR 0054).
const SHORTCUT_GAP: u32 = 24;
/// The mark that says which entries of a long menu show: as wide as the one
/// of the lists of WinUI 3 that nobody points at, in the middle of the space
/// on the right of the highlights, and never shorter than `MARK_LEAST`.
const MARK: u32 = 2;
const MARK_LEAST: u32 = 16;

/// An entry of a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry<A> {
    /// An item, which asks for `action` when it is chosen, if it is
    /// `enabled`, with its text in bold if it is the default choice, a
    /// square of `swatch` before it, if it has a colour, and on its right,
    /// the chord of its `shortcut`, if it has one (subphase 8.3), or else its
    /// `detail` (subphase 11.1).
    Item {
        label: Cow<'static, str>,
        action: A,
        enabled: bool,
        bold: bool,
        swatch: Option<Rgb>,
        shortcut: Option<Chord>,
        detail: Option<String>,
    },
    /// An item that opens a menu of `entries` on its side, if it is
    /// `enabled`, as "Add tab to group" opens the groups (subphase 6.3).
    /// The menus of meiga open one submenu, and no submenu from it: an item
    /// that opens a submenu inside a submenu does nothing.
    Submenu {
        label: Cow<'static, str>,
        entries: Vec<Entry<A>>,
        enabled: bool,
    },
    /// A line between two groups of items.
    Separator,
}

impl<A> Entry<A> {
    /// An item that can be chosen if `enabled`.
    pub fn item(label: impl Into<Cow<'static, str>>, action: A, enabled: bool) -> Self {
        Self::Item {
            label: label.into(),
            action,
            enabled,
            bold: false,
            swatch: None,
            shortcut: None,
            detail: None,
        }
    }

    /// An item that opens a submenu of `entries`, if `enabled`.
    pub fn submenu(label: impl Into<Cow<'static, str>>, entries: Vec<Self>, enabled: bool) -> Self {
        Self::Submenu {
            label: label.into(),
            entries,
            enabled,
        }
    }

    /// The same entry, with its text in bold if it is an item: the default
    /// choice, as the profile that the button + opens, or the colour of a
    /// group.
    #[must_use]
    pub fn bold(mut self) -> Self {
        if let Self::Item { bold, .. } = &mut self {
            *bold = true;
        }
        self
    }

    /// The same entry, with a square of `color` before its text if it is
    /// an item, as a group or a colour of a group.
    #[must_use]
    pub fn swatch(mut self, color: Rgb) -> Self {
        if let Self::Item { swatch, .. } = &mut self {
            *swatch = Some(color);
        }
        self
    }

    /// The same entry, with the chord of its shortcut on its right if it is
    /// an item and `chord` is one, as the one that renames a tab.
    #[must_use]
    pub fn shortcut(mut self, chord: Option<Chord>) -> Self {
        if let Self::Item { shortcut, .. } = &mut self {
            *shortcut = chord;
        }
        self
    }

    /// The same entry, with `text` on its right, dimmer, if it is an item:
    /// what tells it from another one of the same name, as the folder where a
    /// favourite is.
    #[must_use]
    pub fn detail(mut self, text: String) -> Self {
        if let Self::Item { detail, .. } = &mut self {
            *detail = Some(text);
        }
        self
    }

    /// Its text, if it is an item, or opens a submenu.
    pub fn label(&self) -> Option<&str> {
        match self {
            Self::Item { label, .. } | Self::Submenu { label, .. } => Some(label),
            Self::Separator => None,
        }
    }

    /// The colour of the square before its text, if it has one.
    pub const fn color(&self) -> Option<Rgb> {
        match self {
            Self::Item { swatch, .. } => *swatch,
            Self::Submenu { .. } | Self::Separator => None,
        }
    }

    /// The chord of its shortcut, if it has one.
    pub const fn chord(&self) -> Option<Chord> {
        match self {
            Self::Item { shortcut, .. } => *shortcut,
            Self::Submenu { .. } | Self::Separator => None,
        }
    }

    /// Its detail, if it has one, and no shortcut in its place.
    pub fn about(&self) -> Option<&str> {
        match self {
            Self::Item {
                shortcut: None,
                detail,
                ..
            } => detail.as_deref(),
            _ => None,
        }
    }

    /// Whether it opens a submenu.
    pub const fn is_submenu(&self) -> bool {
        matches!(self, Self::Submenu { .. })
    }

    /// Whether it is an item that can be chosen, or that opens its
    /// submenu.
    pub const fn is_enabled(&self) -> bool {
        matches!(
            self,
            Self::Item { enabled: true, .. } | Self::Submenu { enabled: true, .. }
        )
    }
}

/// Where the keyboard moves the highlight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The next item that can be chosen or, after the last one, the first.
    Next,
    /// The previous one or, before the first one, the last.
    Previous,
    First,
    Last,
}

/// A menu on a side of another one, as in a menu bar: the one on its left,
/// which ← asks for, or the one on its right, which → asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neighbour {
    Previous,
    Next,
}

/// A menu: its entries, and the item that is highlighted, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu<A> {
    entries: Vec<Entry<A>>,
    /// Always an item that can be chosen.
    highlighted: Option<usize>,
    /// What ← and → ask for, the menus on its left and on its right, if
    /// they neither open nor close a submenu.
    neighbours: Option<[A; 2]>,
    /// The item of the value that a setting has now, if the menu is the
    /// list of the ones that it can have.
    current: Option<usize>,
}

impl<A: Copy> Menu<A> {
    /// A menu of `entries`, with nothing highlighted, as when the mouse
    /// opens it.
    pub const fn new(entries: Vec<Entry<A>>) -> Self {
        Self {
            entries,
            highlighted: None,
            neighbours: None,
            current: None,
        }
    }

    /// The same menu, whose ← asks for `previous`, and → for `next`, when
    /// they neither open nor close a submenu.
    #[must_use]
    pub fn with_neighbours(mut self, previous: A, next: A) -> Self {
        self.neighbours = Some([previous, next]);
        self
    }

    /// The same menu, whose item at `index` is the value that a setting has
    /// now: the menu opens with it in view, and the keyboard starts on it
    /// instead of on the first item.
    #[must_use]
    pub const fn with_current(mut self, index: Option<usize>) -> Self {
        self.current = index;
        self
    }

    pub fn entries(&self) -> &[Entry<A>] {
        &self.entries
    }

    /// The entry that is highlighted.
    pub const fn highlighted(&self) -> Option<usize> {
        self.highlighted
    }

    /// The item of the value that a setting has now, if the menu is its
    /// list.
    pub const fn current(&self) -> Option<usize> {
        self.current
    }

    /// Highlights the entry at `index`, if it is an item that can be chosen,
    /// and otherwise nothing: the pointer is over it, or over no item.
    /// Returns whether the highlight changed.
    pub fn hover(&mut self, index: Option<usize>) -> bool {
        let index = index.filter(|&index| self.can_choose(index));
        self.highlight(index)
    }

    /// Moves the highlight as the keyboard asks. Without a highlight, the
    /// next item is the first one, and the previous one, the last. Returns
    /// whether the highlight changed: not if no item can be chosen.
    pub fn step(&mut self, step: Step) -> bool {
        let count = self.entries.len();
        let choosable = |index: &usize| self.can_choose(*index);
        let target = match (step, self.highlighted) {
            (Step::First, _) | (Step::Next, None) => (0..count).find(choosable),
            (Step::Last, _) | (Step::Previous, None) => (0..count).rev().find(choosable),
            (Step::Next, Some(current)) => (current + 1..count).chain(0..=current).find(choosable),
            (Step::Previous, Some(current)) => (0..current)
                .rev()
                .chain((current..count).rev())
                .find(choosable),
        };
        target.is_some() && self.highlight(target)
    }

    /// The action of the item at `index`, if it can be chosen: an item
    /// that opens a submenu has none.
    pub fn action(&self, index: usize) -> Option<A> {
        match self.entries.get(index) {
            Some(Entry::Item {
                action,
                enabled: true,
                ..
            }) => Some(*action),
            _ => None,
        }
    }

    /// The action of the item that is highlighted, if any.
    pub fn chosen(&self) -> Option<A> {
        self.highlighted.and_then(|index| self.action(index))
    }

    /// The entries of the submenu that the item at `index` opens, if it
    /// opens one and can be chosen.
    pub fn submenu(&self, index: usize) -> Option<&[Entry<A>]> {
        match self.entries.get(index) {
            Some(Entry::Submenu {
                entries,
                enabled: true,
                ..
            }) => Some(entries),
            _ => None,
        }
    }

    /// What ← or → asks for, towards `neighbour`, if the menu has
    /// neighbours.
    pub fn neighbour(&self, neighbour: Neighbour) -> Option<A> {
        let [previous, next] = self.neighbours?;
        Some(match neighbour {
            Neighbour::Previous => previous,
            Neighbour::Next => next,
        })
    }

    fn can_choose(&self, index: usize) -> bool {
        self.entries.get(index).is_some_and(Entry::is_enabled)
    }

    fn highlight(&mut self, index: Option<usize>) -> bool {
        let changed = self.highlighted != index;
        self.highlighted = index;
        changed
    }
}

/// Where a menu opens, in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// With its top-left corner at this point: where the pointer was.
    At(Point),
    /// Below this part of the window, from its left side.
    Below(Rect),
    /// Below this part too, and at least as wide as it: the list of the
    /// values of a setting, whose value it shows.
    List(Rect),
    /// Beside `item`, an entry of `menu`, with its first entry level with
    /// it: on the right of `menu`, or on its left if it does not fit there.
    /// A submenu.
    Beside { item: Rect, menu: Rect },
}

/// Where each part of a menu goes, in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The sizes above, in pixels at the scale of the window.
    border: u32,
    radius: u32,
    highlight_radius: u32,
    item_side: u32,
    item_gap: u32,
    text_padding: u32,
    line: u32,
    line_gap: u32,
    swatch: u32,
    chevron: u32,
    stroke: u32,
    /// The room that the items leave before their text for a square of
    /// colour, if one of them has it, and otherwise none.
    swatches: u32,
    /// The room that the items leave after their text for the chevron of a
    /// submenu, if one of them opens one, and otherwise none.
    arrows: u32,
    /// The room that the items leave after their text for the chord of a
    /// shortcut, or for a detail, if one of them has one, its gap included,
    /// and otherwise none: they go on the right of that room, before the one
    /// of the chevrons.
    shortcuts: u32,
    shortcut_gap: u32,
    mark: u32,
    mark_least: u32,
    /// How high the room of an item is.
    item: u32,
    /// The whole menu.
    menu: Rect,
    /// Where its entries show: across the menu, inside its border and
    /// between its paddings.
    view: Rect,
    /// How high all the entries are, and how far they are scrolled, in
    /// pixels: none if all of them fit in the view.
    content: i32,
    scrolled: i32,
    /// The room of each entry before they scroll: across the view.
    entries: Vec<Rect>,
}

impl Layout {
    /// The menu of `entries` at `dpi`, whose text has cells of `cell`
    /// pixels, where `anchor` says, inside `bounds`: the client area of the
    /// window.
    pub fn new<A>(
        entries: &[Entry<A>],
        dpi: u32,
        cell: Size,
        anchor: Anchor,
        bounds: Rect,
    ) -> Self {
        let size = |pixels| scale(pixels, dpi);
        let (border, padding, item_side, item_gap) =
            (size(BORDER), size(PADDING), size(ITEM_SIDE), size(ITEM_GAP));
        let (text_padding, line, line_gap) = (size(TEXT_PADDING), size(LINE), size(LINE_GAP));
        let (swatch, chevron, stroke) = (size(SWATCH), size(CHEVRON), size(STROKE));
        let item = size(ITEM) + 2 * item_gap;
        let separator = line + 2 * line_gap;
        let swatches = if entries.iter().any(|entry| entry.color().is_some()) {
            swatch + size(SWATCH_GAP)
        } else {
            0
        };
        let arrows = if entries.iter().any(Entry::is_submenu) {
            size(ARROW)
        } else {
            0
        };
        let shortcut_gap = size(SHORTCUT_GAP);
        let shortcuts = entries
            .iter()
            .filter_map(|entry| match entry.chord() {
                Some(chord) => Some(text::width(&chord.to_string())),
                None => entry.about().map(text::width),
            })
            .max()
            .map_or(0, |columns| {
                let cells = u64::from(cell.width).saturating_mul(columns as u64);
                u32::try_from(cells)
                    .unwrap_or(u32::MAX)
                    .saturating_add(shortcut_gap)
            });

        let columns = entries
            .iter()
            .filter_map(Entry::label)
            .map(text::width)
            .max()
            .unwrap_or(0);
        let text = u64::from(cell.width).saturating_mul(columns as u64);
        let chrome =
            2 * u64::from(border + item_side + text_padding) + u64::from(swatches + arrows);
        let needed = text.saturating_add(chrome);
        let least = match anchor {
            Anchor::List(part) => part.width(),
            Anchor::At(_) | Anchor::Below(_) | Anchor::Beside { .. } => 0,
        };
        let width = u32::try_from(needed.saturating_add(shortcuts.into()))
            .unwrap_or(u32::MAX)
            .max(least)
            .min(bounds.width());
        // In a window too narrow for the whole menu, the chords and the
        // details give up their room before the text does.
        let shortcuts = shortcuts
            .min(u32::try_from(u64::from(width).saturating_sub(needed)).unwrap_or(u32::MAX));
        let room = |entry: &Entry<A>| match entry {
            Entry::Item { .. } | Entry::Submenu { .. } => item,
            Entry::Separator => separator,
        };
        let content = entries
            .iter()
            .map(|entry| u64::from(room(entry)))
            .sum::<u64>();
        let height = u32::try_from(content.saturating_add((2 * (border + padding)).into()))
            .unwrap_or(u32::MAX)
            .min(bounds.height());
        let lead = coord((border + padding).into());
        let menu = Rect::at(
            place(anchor, Size::new(width, height), bounds, lead),
            Size::new(width, height),
        );

        let (left, right) = (
            menu.left + coord(border.into()),
            menu.right - coord(border.into()),
        );
        let mut top = menu.top + lead;
        let view = Rect::new(left, top, right, (menu.bottom - lead).max(top));
        let entries = entries
            .iter()
            .map(|entry| {
                let height = coord(room(entry).into());
                let room = Rect::new(left, top, right, top.saturating_add(height));
                top = room.bottom;
                room
            })
            .collect();
        Self {
            border,
            radius: size(RADIUS),
            highlight_radius: size(HIGHLIGHT_RADIUS),
            item_side,
            item_gap,
            text_padding,
            line,
            line_gap,
            swatch,
            chevron,
            stroke,
            swatches,
            arrows,
            shortcuts,
            shortcut_gap,
            mark: size(MARK),
            mark_least: size(MARK_LEAST),
            item,
            menu,
            view,
            content: coord(content),
            scrolled: 0,
            entries,
        }
    }

    /// The whole menu.
    pub const fn menu(&self) -> Rect {
        self.menu
    }

    /// Where its entries show: the ones that scrolled out of it do not.
    pub const fn view(&self) -> Rect {
        self.view
    }

    /// How high the room of an item is: what a line of the wheel scrolls.
    pub const fn item(&self) -> u32 {
        self.item
    }

    /// Scrolls the entries `by` pixels, down if it is positive, as far as
    /// they go. Returns whether they moved: never if all of them fit.
    pub fn scroll(&mut self, by: i32) -> bool {
        self.scroll_to(self.scrolled.saturating_add(by))
    }

    /// Scrolls the entries as little as the one at `index` needs to show
    /// whole. Returns whether they moved.
    pub fn reveal(&mut self, index: usize) -> bool {
        let Some(room) = self.entries.get(index) else {
            return false;
        };
        let (top, bottom) = (room.top - self.view.top, room.bottom - self.view.bottom);
        // In a view lower than an entry, its top.
        self.scroll_to(self.scrolled.max(bottom).min(top))
    }

    fn scroll_to(&mut self, scrolled: i32) -> bool {
        let old = self.scrolled;
        let most = self
            .content
            .saturating_sub(coord(self.view.height().into()));
        self.scrolled = scrolled.clamp(0, most.max(0));
        self.scrolled != old
    }

    /// The mark that says which entries show, if they do not fit: on the
    /// right of their highlights, as high, in the view, as the view in all
    /// the entries, and as far from its top as they are scrolled.
    pub fn mark(&self) -> Rect {
        let view = i64::from(self.view.height());
        let content = i64::from(self.content);
        if content <= view {
            return Rect::EMPTY;
        }
        let length = (view * view / content)
            .max(self.mark_least.into())
            .min(view);
        let top = (view - length) * i64::from(self.scrolled) / (content - view);
        // Both are at most as high as the window.
        let (length, top) = (length as i32, self.view.top + top as i32);
        let gap = coord((self.item_side.saturating_sub(self.mark) / 2).into());
        let right = self.view.right - gap;
        Rect::new(right - coord(self.mark.into()), top, right, top + length)
    }

    /// Whether the menu covers all of `area`: what is below the menu shows
    /// through the squares of its rounded corners.
    pub fn covers(&self, area: Rect) -> bool {
        let menu = self.menu;
        let side = coord(self.radius.into());
        menu.contains(area)
            && [
                Rect::new(menu.left, menu.top, menu.left + side, menu.top + side),
                Rect::new(menu.right - side, menu.top, menu.right, menu.top + side),
                Rect::new(menu.left, menu.bottom - side, menu.left + side, menu.bottom),
                Rect::new(
                    menu.right - side,
                    menu.bottom - side,
                    menu.right,
                    menu.bottom,
                ),
            ]
            .iter()
            .all(|corner| !corner.intersects(area))
    }

    /// How thick its border is.
    pub const fn border(&self) -> u32 {
        self.border
    }

    /// The radius of its rounded corners.
    pub const fn radius(&self) -> u32 {
        self.radius
    }

    /// The radius of the rounded corners of the highlight of an item.
    pub const fn highlight_radius(&self) -> u32 {
        self.highlight_radius
    }

    /// How thick the lines of the chevron of a submenu are.
    pub const fn stroke(&self) -> u32 {
        self.stroke
    }

    /// The room of the entry at `index`: across the menu, inside its border,
    /// and, if the entries scroll, also out of the view, or only partly in
    /// it. The pointer is on an item anywhere in the part that shows.
    pub fn entry(&self, index: usize) -> Rect {
        self.entries
            .get(index)
            .map_or(Rect::EMPTY, |room| room.offset(self.shift()))
    }

    /// The highlight of the item at `index`.
    pub fn highlight(&self, index: usize) -> Rect {
        inset(self.entry(index), self.item_side, self.item_gap)
    }

    /// The room for the text of the item at `index`: after the room for a
    /// square of colour, and before the rooms for a shortcut and for a
    /// chevron, if the menu leaves them.
    pub fn text(&self, index: usize) -> Rect {
        let room = self.inner(index);
        let left = room.left + coord(self.swatches.into());
        let right = room.right - coord(self.arrows.into()) - coord(self.shortcuts.into());
        if left >= right {
            return Rect::EMPTY;
        }
        Rect {
            left,
            right,
            ..room
        }
    }

    /// The room for the chord of the shortcut of the item at `index`, or for
    /// its detail, if the menu leaves it: after the text and its gap, and
    /// before the room for a chevron. They go on its right.
    pub fn shortcut(&self, index: usize) -> Rect {
        if self.shortcuts == 0 {
            return Rect::EMPTY;
        }
        let room = self.inner(index);
        let right = room.right - coord(self.arrows.into());
        let left =
            (right - coord(self.shortcuts.into()) + coord(self.shortcut_gap.into())).max(room.left);
        if left >= right {
            return Rect::EMPTY;
        }
        Rect {
            left,
            right,
            ..room
        }
    }

    /// The square of colour of the item at `index`, if the menu leaves room
    /// for one: before its text, in the middle of its height.
    pub fn swatch(&self, index: usize) -> Rect {
        let room = self.inner(index);
        if self.swatches == 0 {
            return Rect::EMPTY;
        }
        let side = coord(self.swatch.into());
        let top = room.top + (room.height() as i32 - side) / 2;
        Rect::new(room.left, top, room.left + side, top + side).intersection(room)
    }

    /// The chevron of the item at `index`, if the menu leaves room for
    /// one: in the middle of the room after its text, twice as high as it
    /// is wide.
    pub fn chevron(&self, index: usize) -> Rect {
        let room = self.inner(index);
        if self.arrows == 0 {
            return Rect::EMPTY;
        }
        let arrows = coord(self.arrows.into());
        let (width, height) = (coord(self.chevron.into()), coord((2 * self.chevron).into()));
        let left = room.right - (arrows + width) / 2;
        let top = room.top + (room.height() as i32 - height) / 2;
        Rect::new(left, top, left + width, top + height).intersection(room)
    }

    /// The line of the separator at `index`.
    pub fn line(&self, index: usize) -> Rect {
        let room = self.entry(index);
        let top = room.top + coord(self.line_gap.into());
        Rect::new(room.left, top, room.right, top + coord(self.line.into()))
    }

    /// The entry at `at`, if any: not on the border, nor above the first
    /// entry that shows or below the last one.
    pub fn entry_at(&self, at: Point) -> Option<usize> {
        if !self.view.contains_point(at) {
            return None;
        }
        let shift = self.shift();
        self.entries
            .iter()
            .position(|room| room.offset(shift).contains_point(at))
    }

    /// How far the entries are from where they were before they scrolled.
    const fn shift(&self) -> Point {
        Point::new(0, -self.scrolled)
    }

    /// The highlight of the item at `index` without its paddings, where its
    /// square of colour, its text and its chevron go.
    fn inner(&self, index: usize) -> Rect {
        inset(self.highlight(index), self.text_padding, 0)
    }
}

/// The top-left corner of a menu of `size` where `anchor` says, inside
/// `bounds`: on the other side if it does not fit on that one, and, if it
/// does not fit on either, as far as it can without leaving them. Beside an
/// item, the first entry of the menu, `lead` pixels below its top, is level
/// with it; on the other side, its last one.
fn place(anchor: Anchor, size: Size, bounds: Rect, lead: i32) -> Point {
    let (width, height) = (coord(size.width.into()), coord(size.height.into()));
    let (x, y, other_x, other_y) = match anchor {
        Anchor::At(at) => (
            at.x,
            at.y,
            at.x.saturating_sub(width),
            at.y.saturating_sub(height),
        ),
        Anchor::Below(part) | Anchor::List(part) => (
            part.left,
            part.bottom,
            part.right.saturating_sub(width),
            part.top.saturating_sub(height),
        ),
        Anchor::Beside { item, menu } => (
            menu.right,
            item.top.saturating_sub(lead),
            menu.left.saturating_sub(width),
            item.bottom.saturating_add(lead).saturating_sub(height),
        ),
    };
    let x = if x.saturating_add(width) > bounds.right {
        other_x
    } else {
        x
    };
    let y = if y.saturating_add(height) > bounds.bottom {
        other_y
    } else {
        y
    };
    Point::new(
        x.min(bounds.right.saturating_sub(width)).max(bounds.left),
        y.min(bounds.bottom.saturating_sub(height)).max(bounds.top),
    )
}

/// `rect` without `x` pixels on its sides, and `y` above and below.
fn inset(rect: Rect, x: u32, y: u32) -> Rect {
    let (x, y) = (coord(x.into()), coord(y.into()));
    let inner = Rect::new(rect.left + x, rect.top + y, rect.right - x, rect.bottom - y);
    if inner.is_empty() { Rect::EMPTY } else { inner }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The entries of the menu of a tab until subphase 2.7, without
    /// Restart tab, and with "Close other tabs" disabled: a disabled item
    /// between two that can be chosen.
    fn entries() -> Vec<Entry<u8>> {
        vec![
            Entry::item("Duplicate tab", 1, true),
            Entry::Separator,
            Entry::item("Close tab", 2, true),
            Entry::item("Close other tabs", 3, false),
            Entry::item("Close tabs to the right", 4, true),
        ]
    }

    /// Cells of 7 x 16 pixels, at 100 %, in a window of 800 x 600.
    fn layout(anchor: Anchor) -> Layout {
        Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            anchor,
            Rect::new(0, 0, 800, 600),
        )
    }

    #[test]
    fn the_menu_is_as_wide_as_its_longest_item_and_as_high_as_its_entries() {
        let layout = layout(Anchor::At(Point::new(100, 50)));
        // 23 cells of 7, 11 and 4 on each side, and the border: 193. Four
        // items of 2 + 28 + 2, a separator of 1 + 1 + 1, and 1 + 2 above
        // and below: 137.
        assert_eq!(layout.menu(), Rect::new(100, 50, 293, 187));
        assert_eq!(layout.border(), 1);
        assert_eq!(layout.entry(0), Rect::new(101, 53, 292, 85));
        assert_eq!(layout.entry(1), Rect::new(101, 85, 292, 88));
        assert_eq!(layout.entry(2), Rect::new(101, 88, 292, 120));
        assert_eq!(layout.entry(4), Rect::new(101, 152, 292, 184));
        assert_eq!(layout.entry(5), Rect::EMPTY);
        assert_eq!(layout.highlight(0), Rect::new(105, 55, 288, 83));
        assert_eq!(layout.text(0), Rect::new(116, 55, 277, 83));
        assert_eq!(layout.line(1), Rect::new(101, 86, 292, 87));
    }

    #[test]
    fn its_rounded_corners_do_not_cover_what_is_below() {
        let layout = layout(Anchor::At(Point::new(100, 50)));
        assert_eq!((layout.radius(), layout.highlight_radius()), (8, 4));
        // The menu goes from (100, 50) to (293, 187): the squares of its
        // corners, 8 pixels on each side, do not cover what is below, and
        // the rest does.
        assert!(layout.covers(Rect::new(108, 50, 285, 187)));
        assert!(layout.covers(Rect::new(100, 58, 293, 179)));
        assert!(layout.covers(layout.highlight(2)));
        for corner in [
            Rect::new(100, 50, 101, 51),
            Rect::new(292, 50, 293, 51),
            Rect::new(107, 186, 108, 187),
            Rect::new(285, 179, 286, 180),
        ] {
            assert!(!layout.covers(corner), "{corner:?}");
        }
        // Nor what goes out of the menu, nor the highlight of the first item,
        // which reaches the square of a corner.
        assert!(!layout.covers(Rect::new(150, 49, 160, 60)));
        assert!(!layout.covers(layout.highlight(0)));
    }

    #[test]
    fn the_pointer_is_on_an_item_anywhere_in_its_room() {
        let layout = layout(Anchor::At(Point::new(100, 50)));
        let at = |x, y| layout.entry_at(Point::new(x, y));
        assert_eq!(at(101, 53), Some(0));
        // Beside and below its highlight.
        assert_eq!(at(102, 84), Some(0));
        assert_eq!(at(200, 86), Some(1));
        assert_eq!(at(291, 183), Some(4));
        // The border, and the space above the first entry.
        assert_eq!(at(100, 60), None);
        assert_eq!(at(200, 52), None);
        assert_eq!(at(200, 185), None);
        assert_eq!(at(99, 60), None);
    }

    #[test]
    fn a_menu_that_does_not_fit_goes_to_the_other_side_and_stays_in_the_window() {
        // On the right and at the bottom: its right and bottom sides at the
        // pointer.
        assert_eq!(
            layout(Anchor::At(Point::new(700, 500))).menu(),
            Rect::new(507, 363, 700, 500)
        );
        // Not on either side: inside the window, from its top-left corner.
        let bounds = Rect::new(0, 0, 250, 150);
        let narrow = Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(120, 100)),
            bounds,
        );
        assert_eq!(narrow.menu(), Rect::new(0, 0, 193, 137));
        // A window narrower than the menu: as wide as it.
        let bounds = Rect::new(0, 0, 150, 600);
        let cut = Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(40, 10)),
            bounds,
        );
        assert_eq!(cut.menu(), Rect::new(0, 10, 150, 147));
        assert_eq!(cut.text(0), Rect::new(16, 15, 134, 43));
        assert_eq!(cut.mark(), Rect::EMPTY);
    }

    /// The menu of the tests in a window 100 pixels high, where its entries,
    /// 131 pixels high, have 94: from y = 3 to 97.
    fn short() -> Layout {
        Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(40, 10)),
            Rect::new(0, 0, 800, 100),
        )
    }

    #[test]
    fn a_menu_higher_than_the_window_scrolls_what_does_not_fit() {
        let mut short = short();
        // As high as the window, from its top.
        assert_eq!(short.menu(), Rect::new(40, 0, 233, 100));
        assert_eq!(short.view(), Rect::new(41, 3, 232, 97));
        assert_eq!(short.item(), 32);
        // Only what shows takes the pointer: Close other tabs, whose bottom
        // is out, and not Close tabs to the right, all of it out; nor the
        // padding and the border, over them.
        assert_eq!(short.entry(3), Rect::new(41, 70, 232, 102));
        assert_eq!(short.entry_at(Point::new(100, 96)), Some(3));
        assert_eq!(short.entry_at(Point::new(100, 97)), None);
        assert_eq!(short.entry_at(Point::new(100, 120)), None);
        // It scrolls as far as its last entry, and back to the first one.
        assert!(short.scroll(10));
        assert_eq!(short.entry(0), Rect::new(41, -7, 232, 25));
        assert_eq!(short.highlight(0), Rect::new(45, -5, 228, 23));
        assert_eq!(short.entry_at(Point::new(100, 3)), Some(0));
        assert_eq!(short.entry_at(Point::new(100, 2)), None);
        assert!(short.scroll(i32::MAX));
        assert_eq!(short.entry(4), Rect::new(41, 65, 232, 97));
        assert_eq!(short.entry_at(Point::new(100, 96)), Some(4));
        assert!(!short.scroll(1));
        assert!(short.scroll(i32::MIN));
        assert_eq!(short.entry(0), Rect::new(41, 3, 232, 35));
        assert!(!short.scroll(-1));
        // One that fits does not scroll.
        let mut whole = layout(Anchor::At(Point::new(100, 50)));
        assert_eq!(whole.view(), Rect::new(101, 53, 292, 184));
        assert!(!whole.scroll(10));
        assert!(!whole.reveal(4));
        assert_eq!(whole.mark(), Rect::EMPTY);
    }

    #[test]
    fn a_long_menu_scrolls_as_little_as_an_item_needs_to_show_whole() {
        let mut short = short();
        assert!(!short.reveal(0));
        assert!(!short.reveal(2));
        // Close other tabs lacks 5 pixels, and the last one, 32 more.
        assert!(short.reveal(3));
        assert_eq!(short.entry(3), Rect::new(41, 65, 232, 97));
        assert!(short.reveal(4));
        assert_eq!(short.entry(4), Rect::new(41, 65, 232, 97));
        // The ones that show do not move it, and an entry that the menu does
        // not have neither.
        assert!(!short.reveal(3));
        assert!(!short.reveal(5));
        // Up, from its top.
        assert!(short.reveal(2));
        assert_eq!(short.entry(2), Rect::new(41, 3, 232, 35));
        assert!(short.reveal(0));
        assert_eq!(short.entry(0), Rect::new(41, 3, 232, 35));

        // In a window lower than an item, the top of the item.
        let mut low = Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(40, 10)),
            Rect::new(0, 0, 800, 20),
        );
        assert_eq!(low.view(), Rect::new(41, 3, 232, 17));
        assert!(low.reveal(4));
        assert_eq!(low.entry(4), Rect::new(41, 3, 232, 35));
        // And in one without room for any, nothing shows.
        let none = Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(40, 0)),
            Rect::new(0, 0, 800, 4),
        );
        assert!(none.view().is_empty());
        assert_eq!(none.entry_at(Point::new(100, 3)), None);
    }

    #[test]
    fn the_mark_of_a_long_menu_says_which_part_of_it_shows() {
        let mut short = short();
        // 2 pixels wide, 1 from the border; as high as 94 / 131 of the view.
        assert_eq!(short.mark(), Rect::new(229, 3, 231, 70));
        short.scroll(i32::MAX);
        assert_eq!(short.mark(), Rect::new(229, 30, 231, 97));
        short.scroll(-18);
        assert_eq!(short.mark(), Rect::new(229, 16, 231, 83));
        // It is never too short to be seen.
        let many = (0..100)
            .map(|index| Entry::item("Font", index, true))
            .collect::<Vec<_>>();
        let mut long = Layout::new(
            &many,
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 800, 100),
        );
        assert_eq!(long.mark().height(), 16);
        long.reveal(99);
        assert_eq!(long.mark().bottom, 97);
    }

    #[test]
    fn the_list_of_a_setting_is_as_wide_as_it() {
        let setting = Rect::new(500, 60, 700, 86);
        assert_eq!(
            layout(Anchor::List(setting)).menu(),
            Rect::new(500, 86, 700, 223)
        );
        // Wider, if one of its values needs it: up to the right side of the
        // setting, if it does not fit from its left one.
        let setting = Rect::new(650, 560, 790, 586);
        assert_eq!(
            layout(Anchor::List(setting)).menu(),
            Rect::new(597, 423, 790, 560)
        );
        // And never wider than the window.
        let bounds = Rect::new(0, 0, 150, 600);
        let narrow = Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::List(Rect::new(0, 60, 400, 86)),
            bounds,
        );
        assert_eq!(narrow.menu(), Rect::new(0, 86, 150, 223));
    }

    #[test]
    fn the_list_of_a_setting_knows_the_value_that_it_has() {
        assert_eq!(Menu::new(entries()).current(), None);
        let menu = Menu::new(entries()).with_current(Some(2));
        assert_eq!(menu.current(), Some(2));
        // It says it, and highlights nothing.
        assert_eq!(menu.highlighted(), None);
    }

    #[test]
    fn below_a_part_of_the_window_from_its_left_side() {
        let tab = Rect::new(244, 4, 484, 32);
        assert_eq!(
            layout(Anchor::Below(tab)).menu(),
            Rect::new(244, 32, 437, 169)
        );
        // Near the right side of the window: up to the right side of the
        // part.
        let tab = Rect::new(700, 4, 790, 32);
        assert_eq!(
            layout(Anchor::Below(tab)).menu(),
            Rect::new(597, 32, 790, 169)
        );
    }

    #[test]
    fn the_sizes_follow_the_scale() {
        // Cells of 11 x 25, at 150 %: 23 x 11 + 2 x (17 + 6) + 2 x 2 wide,
        // and 2 x (2 + 3) + 4 x (42 + 2 x 3) + (2 + 2 x 2) high.
        let layout = Layout::new(
            &entries(),
            144,
            Size::new(11, 25),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 1920, 1080),
        );
        assert_eq!(layout.menu(), Rect::new(0, 0, 303, 208));
        assert_eq!(layout.border(), 2);
        assert_eq!((layout.radius(), layout.highlight_radius()), (12, 6));
        assert_eq!(layout.entry(0), Rect::new(2, 5, 301, 53));
        assert_eq!(layout.highlight(0), Rect::new(8, 8, 295, 50));
        assert_eq!(layout.line(1), Rect::new(2, 55, 301, 57));
    }

    #[test]
    fn the_keyboard_skips_what_cannot_be_chosen_and_goes_round() {
        let mut menu = Menu::new(entries());
        assert_eq!(menu.highlighted(), None);
        assert!(menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(0));
        // Over the separator.
        assert!(menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(2));
        // Over the disabled item.
        assert!(menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(4));
        assert!(menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(0));
        assert!(menu.step(Step::Previous));
        assert_eq!(menu.highlighted(), Some(4));
        assert!(menu.step(Step::Previous));
        assert_eq!(menu.highlighted(), Some(2));
        assert!(menu.step(Step::First));
        assert_eq!(menu.highlighted(), Some(0));
        assert!(!menu.step(Step::First));
        assert!(menu.step(Step::Last));
        assert_eq!(menu.chosen(), Some(4));
        // Without a highlight, the previous item is the last one.
        menu.hover(None);
        assert!(menu.step(Step::Previous));
        assert_eq!(menu.highlighted(), Some(4));
    }

    #[test]
    fn the_pointer_only_highlights_what_can_be_chosen() {
        let mut menu = Menu::new(entries());
        assert!(menu.hover(Some(2)));
        assert_eq!(menu.chosen(), Some(2));
        assert!(!menu.hover(Some(2)));
        // The separator, the disabled item, and outside the entries.
        assert!(menu.hover(Some(1)));
        assert_eq!(menu.highlighted(), None);
        assert!(!menu.hover(Some(3)));
        assert!(!menu.hover(Some(9)));
        assert_eq!(menu.chosen(), None);
        assert_eq!(menu.action(3), None);
        assert_eq!(menu.action(4), Some(4));
    }

    #[test]
    fn a_menu_without_items_to_choose_highlights_nothing() {
        let mut menu = Menu::new(vec![
            Entry::item("Close other tabs", 3, false),
            Entry::Separator,
        ]);
        assert!(!menu.step(Step::Next));
        assert!(!menu.step(Step::Last));
        assert_eq!(menu.highlighted(), None);
        assert_eq!(menu.entries()[0].label(), Some("Close other tabs"));
        assert_eq!(menu.entries()[1].label(), None);
    }

    const BLUE: Rgb = Rgb::new(0xa8, 0xbc, 0xff);
    const PURPLE: Rgb = Rgb::new(0xcb, 0x93, 0xff);

    /// A menu of a group: an item, one that opens the colours, a separator
    /// and another item.
    fn group_entries() -> Vec<Entry<u8>> {
        vec![
            Entry::item("Rename group", 1, true),
            Entry::submenu("Colour", colours(), true),
            Entry::Separator,
            Entry::item("Ungroup", 2, true),
        ]
    }

    /// The colours, the one of the group in bold.
    fn colours() -> Vec<Entry<u8>> {
        vec![
            Entry::item("Blue", 10, true).swatch(BLUE).bold(),
            Entry::item("Purple", 11, true).swatch(PURPLE),
        ]
    }

    fn at_100(entries: &[Entry<u8>], anchor: Anchor) -> Layout {
        Layout::new(
            entries,
            96,
            Size::new(7, 16),
            anchor,
            Rect::new(0, 0, 800, 600),
        )
    }

    #[test]
    fn an_item_with_a_submenu_has_a_chevron_after_its_text() {
        let layout = at_100(&group_entries(), Anchor::At(Point::new(100, 50)));
        // 12 cells of 7, 11 and 4 on each side, the border, and 16 for the
        // chevrons: 132. Three items of 32, a separator of 3, and 3 above
        // and below: 105.
        assert_eq!(layout.menu(), Rect::new(100, 50, 232, 155));
        // Every item leaves the room of the chevron, as the menu has one,
        // and none for a square of colour.
        assert_eq!(layout.text(0), Rect::new(116, 55, 200, 83));
        assert_eq!(layout.text(1), Rect::new(116, 87, 200, 115));
        assert_eq!(layout.swatch(1), Rect::EMPTY);
        // 4 wide and 8 high, in the middle of the 16 after the text.
        assert_eq!(layout.chevron(1), Rect::new(206, 97, 210, 105));
        assert_eq!(layout.stroke(), 1);
        // A menu without submenus leaves no room for them.
        let plain = layout_with(&entries());
        assert_eq!(plain.chevron(0), Rect::EMPTY);
        assert_eq!(plain.text(0), Rect::new(116, 55, 277, 83));
    }

    fn layout_with(entries: &[Entry<u8>]) -> Layout {
        at_100(entries, Anchor::At(Point::new(100, 50)))
    }

    /// The entries of `entries()`, the first two items with the chords of
    /// their shortcuts.
    fn with_shortcuts() -> Vec<Entry<u8>> {
        let mut entries = entries();
        entries[0] = entries[0].clone().shortcut(Some(ctrl_shift(b'D')));
        entries[2] = entries[2].clone().shortcut(Some(ctrl_shift(b'W')));
        entries
    }

    fn ctrl_shift(key: u8) -> Chord {
        Chord::new(Chord::CTRL | Chord::SHIFT, key.into())
    }

    #[test]
    fn the_shortcuts_go_on_the_right_of_the_texts() {
        let layout = layout_with(&with_shortcuts());
        // The 23 cells of the longest text, and the 12 of "Ctrl+Shift+D"
        // after a gap of 24: 301 wide. The texts keep their room, and the
        // chords take the one after it, on the left of the padding.
        assert_eq!(layout.menu(), Rect::new(100, 50, 401, 187));
        assert_eq!(layout.text(0), Rect::new(116, 55, 277, 83));
        assert_eq!(layout.shortcut(0), Rect::new(301, 55, 385, 83));
        // Every item, with a chord or without it, and no separator.
        assert_eq!(layout.shortcut(3), Rect::new(301, 122, 385, 150));
        assert_eq!(layout.shortcut(1), Rect::EMPTY);
        // A menu without shortcuts leaves no room for them.
        let plain = layout_with(&entries());
        assert_eq!(plain.shortcut(0), Rect::EMPTY);
        assert_eq!(plain.menu().width(), 193);
        // Before the chevrons, if the menu has submenus too.
        let mut group = group_entries();
        group[0] = group[0].clone().shortcut(Some(ctrl_shift(b'R')));
        let group = layout_with(&group);
        assert_eq!(group.menu(), Rect::new(100, 50, 340, 155));
        assert_eq!(group.text(0), Rect::new(116, 55, 200, 83));
        assert_eq!(group.shortcut(0), Rect::new(224, 55, 308, 83));
        assert_eq!(group.chevron(1), Rect::new(314, 97, 318, 105));
        // At 150 %: a gap of 36.
        let scaled = Layout::new(
            &with_shortcuts(),
            144,
            Size::new(11, 25),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 1920, 1080),
        );
        assert_eq!(scaled.shortcut(0).left - scaled.text(0).right, 36);
        assert_eq!(scaled.shortcut(0).width(), 12 * 11);
    }

    #[test]
    fn a_detail_goes_where_the_shortcuts_go() {
        let mut entries = with_shortcuts();
        entries[3] = entries[3].clone().detail(r"~\source\repos".to_owned());
        assert_eq!(entries[3].about(), Some(r"~\source\repos"));
        // The 14 cells of the detail, 2 more than the ones of the chords.
        let layout = layout_with(&entries);
        assert_eq!(layout.menu(), Rect::new(100, 50, 415, 187));
        assert_eq!(layout.text(3), Rect::new(116, 122, 277, 150));
        assert_eq!(layout.shortcut(3), Rect::new(301, 122, 399, 150));
        assert_eq!(layout.shortcut(0), Rect::new(301, 55, 399, 83));
        // A shortcut goes before the detail, and only the items have one.
        let both = entries[3].clone().shortcut(Some(ctrl_shift(b'O')));
        assert_eq!(both.about(), None);
        assert_eq!(both.chord(), Some(ctrl_shift(b'O')));
        let line = Entry::<u8>::Separator.detail("x".to_owned());
        assert_eq!(line, Entry::Separator);
        assert_eq!(line.about(), None);
    }

    #[test]
    fn in_a_narrow_window_the_shortcuts_give_up_their_room_first() {
        let narrow = |width| {
            Layout::new(
                &with_shortcuts(),
                96,
                Size::new(7, 16),
                Anchor::At(Point::new(0, 0)),
                Rect::new(0, 0, width, 600),
            )
        };
        // 40 pixels fewer than the 301 of the menu: the texts keep their
        // 161, and the chords have 44 of their 84.
        let layout = narrow(261);
        assert_eq!(layout.menu().width(), 261);
        assert_eq!(layout.text(0), Rect::new(16, 5, 177, 33));
        assert_eq!(layout.shortcut(0), Rect::new(201, 5, 245, 33));
        // Without room for the gap, there is none for the chords; and then
        // the texts give up theirs.
        let layout = narrow(200);
        assert_eq!(layout.shortcut(0), Rect::EMPTY);
        assert_eq!(layout.text(0), Rect::new(16, 5, 177, 33));
        let layout = narrow(150);
        assert_eq!(layout.shortcut(0), Rect::EMPTY);
        assert_eq!(layout.text(0), Rect::new(16, 5, 134, 33));
    }

    #[test]
    fn items_with_colours_have_their_squares_before_their_texts() {
        let menu = layout_with(&group_entries());
        let submenu = at_100(
            &colours(),
            Anchor::Beside {
                item: menu.entry(1),
                menu: menu.menu(),
            },
        );
        // 6 cells, 2 x (1 + 4 + 11), and 12 + 8 for the squares: 94 wide;
        // on the right of the menu, with its first entry level with the
        // item of the colours.
        assert_eq!(submenu.menu(), Rect::new(232, 82, 326, 152));
        assert_eq!(submenu.entry(0).top, menu.entry(1).top);
        // A square of 12 in the middle of the height, and the text after it
        // and the gap.
        assert_eq!(submenu.swatch(0), Rect::new(248, 95, 260, 107));
        assert_eq!(submenu.text(0), Rect::new(268, 87, 310, 115));
        assert_eq!(submenu.swatch(1), Rect::new(248, 127, 260, 139));
        assert_eq!(submenu.chevron(0), Rect::EMPTY);
        // At 150 %: a square of 18, a gap of 12, and lines of 2.
        let scaled = Layout::new(
            &colours(),
            144,
            Size::new(11, 25),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 1920, 1080),
        );
        let swatch = scaled.swatch(0);
        assert_eq!((swatch.width(), swatch.height()), (18, 18));
        assert_eq!(scaled.text(0).left, swatch.right + 12);
        assert_eq!(scaled.stroke(), 2);
        // In a window too narrow for the square and the paddings, there is
        // no room for the text.
        let narrow = Layout::new(
            &colours(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(0, 0)),
            Rect::new(0, 0, 40, 600),
        );
        assert_eq!(narrow.menu().width(), 40);
        assert_eq!(narrow.text(0), Rect::EMPTY);
    }

    #[test]
    fn a_submenu_goes_on_the_left_or_higher_when_it_does_not_fit() {
        // A menu near the right side of the window: the submenu goes on its
        // left.
        let menu = Rect::new(600, 50, 790, 155);
        let item = Rect::new(601, 85, 789, 117);
        let left = at_100(&colours(), Anchor::Beside { item, menu });
        assert_eq!(left.menu(), Rect::new(506, 82, 600, 152));
        // An item near the bottom: its last entry level with the item.
        let menu = Rect::new(100, 400, 232, 575);
        let item = Rect::new(101, 540, 231, 572);
        let higher = at_100(&colours(), Anchor::Beside { item, menu });
        assert_eq!(higher.menu(), Rect::new(232, 505, 326, 575));
        assert_eq!(higher.entry(1).bottom, item.bottom);
        // Higher than the window: from its top, cut at the bottom.
        let low = Layout::new(
            &colours(),
            96,
            Size::new(7, 16),
            Anchor::Beside { item, menu },
            Rect::new(0, 0, 800, 50),
        );
        assert_eq!(low.menu().top, 0);
    }

    #[test]
    fn an_item_with_a_submenu_is_highlighted_but_has_no_action() {
        let mut menu = Menu::new(group_entries());
        assert!(menu.step(Step::Next));
        assert!(menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(1));
        assert_eq!(menu.chosen(), None);
        assert_eq!(menu.action(1), None);
        assert_eq!(menu.submenu(1), Some(colours().as_slice()));
        // Over the separator.
        assert!(menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(3));
        assert_eq!(menu.submenu(3), None);
        assert!(menu.hover(Some(1)));
        assert_eq!(menu.highlighted(), Some(1));
        // A disabled one: not highlighted, nor opened.
        let mut menu = Menu::new(vec![
            Entry::item("Add tab to new group", 1, true),
            Entry::submenu("Add tab to group", Vec::new(), false),
        ]);
        assert!(!menu.hover(Some(1)));
        assert_eq!(menu.submenu(1), None);
        assert!(menu.step(Step::Next));
        assert!(!menu.step(Step::Next));
        assert_eq!(menu.highlighted(), Some(0));
    }

    #[test]
    fn only_items_take_bold_text_and_squares_of_colour() {
        let item = Entry::item("Blue", 1, true).swatch(BLUE).bold();
        assert_eq!(item.color(), Some(BLUE));
        assert!(matches!(item, Entry::Item { bold: true, .. }));
        assert!(!item.is_submenu());
        let submenu = Entry::submenu("Colour", colours(), true)
            .swatch(BLUE)
            .bold();
        assert_eq!(submenu.color(), None);
        assert_eq!(submenu, Entry::submenu("Colour", colours(), true));
        assert_eq!(submenu.label(), Some("Colour"));
        assert!(submenu.is_submenu() && submenu.is_enabled());
        assert!(!Entry::submenu("Colour", colours(), false).is_enabled());
        let separator: Entry<u8> = Entry::Separator.swatch(BLUE).bold();
        assert_eq!(separator, Entry::Separator);
        assert_eq!(separator.color(), None);
        // And the chords of shortcuts.
        let chord = ctrl_shift(b'R');
        let item = Entry::item("Rename tab", 1, true).shortcut(Some(chord));
        assert_eq!(item.chord(), Some(chord));
        assert_eq!(item.clone().shortcut(None).chord(), None);
        assert_eq!(Entry::item("Rename tab", 1, true).chord(), None);
        let submenu = Entry::submenu("Colour", colours(), true).shortcut(Some(chord));
        assert_eq!(submenu.chord(), None);
        assert_eq!(Entry::<u8>::Separator.shortcut(Some(chord)).chord(), None);
    }

    #[test]
    fn a_menu_with_neighbours_says_what_the_arrows_ask_for() {
        let menu = Menu::new(entries());
        assert_eq!(menu.neighbour(Neighbour::Previous), None);
        assert_eq!(menu.neighbour(Neighbour::Next), None);
        let menu = menu.with_neighbours(7, 8);
        assert_eq!(menu.neighbour(Neighbour::Previous), Some(7));
        assert_eq!(menu.neighbour(Neighbour::Next), Some(8));
    }
}
