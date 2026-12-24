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
//! goes on the other one, and it does not leave the window: one higher than
//! the window is cut at the bottom, and the pointer highlights and chooses
//! nothing in what is cut.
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
/// The least space between the text of an item and its shortcut, on the
/// right of the item, as in the menus of WinUI 3 (ADR 0054).
const SHORTCUT_GAP: u32 = 24;

/// An entry of a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry<A> {
    /// An item, which asks for `action` when it is chosen, if it is
    /// `enabled`, with its text in bold if it is the default choice, a
    /// square of `swatch` before it, if it has a colour, and on its right,
    /// the chord of its `shortcut`, if it has one (subphase 8.3).
    Item {
        label: Cow<'static, str>,
        action: A,
        enabled: bool,
        bold: bool,
        swatch: Option<Rgb>,
        shortcut: Option<Chord>,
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
}

impl<A: Copy> Menu<A> {
    /// A menu of `entries`, with nothing highlighted, as when the mouse
    /// opens it.
    pub const fn new(entries: Vec<Entry<A>>) -> Self {
        Self {
            entries,
            highlighted: None,
            neighbours: None,
        }
    }

    /// The same menu, whose ← asks for `previous`, and → for `next`, when
    /// they neither open nor close a submenu.
    #[must_use]
    pub fn with_neighbours(mut self, previous: A, next: A) -> Self {
        self.neighbours = Some([previous, next]);
        self
    }

    pub fn entries(&self) -> &[Entry<A>] {
        &self.entries
    }

    /// The entry that is highlighted.
    pub const fn highlighted(&self) -> Option<usize> {
        self.highlighted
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
    /// shortcut, if one of them has one, its gap included, and otherwise
    /// none: the chords go on the right of that room, before the one of
    /// the chevrons.
    shortcuts: u32,
    shortcut_gap: u32,
    /// The whole menu.
    menu: Rect,
    /// The client area of the window, which cuts the menu if it is higher.
    bounds: Rect,
    /// The room of each entry: across the menu, inside its border.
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
            .filter_map(Entry::chord)
            .map(|chord| text::width(&chord.to_string()))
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
        let width = u32::try_from(needed.saturating_add(shortcuts.into()))
            .unwrap_or(u32::MAX)
            .min(bounds.width());
        // In a window too narrow for the whole menu, the chords give up their
        // room before the text does.
        let shortcuts = shortcuts
            .min(u32::try_from(u64::from(width).saturating_sub(needed)).unwrap_or(u32::MAX));
        let room = |entry: &Entry<A>| match entry {
            Entry::Item { .. } | Entry::Submenu { .. } => item,
            Entry::Separator => separator,
        };
        let height = entries
            .iter()
            .fold(2 * (border + padding), |height, entry| {
                height.saturating_add(room(entry))
            });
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
            menu,
            bounds,
            entries,
        }
    }

    /// The whole menu.
    pub const fn menu(&self) -> Rect {
        self.menu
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

    /// The room of the entry at `index`: across the menu, inside its border.
    /// The pointer is on an item anywhere in its room.
    pub fn entry(&self, index: usize) -> Rect {
        self.entries.get(index).copied().unwrap_or(Rect::EMPTY)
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

    /// The room for the chord of the shortcut of the item at `index`, if the
    /// menu leaves it: after the text and its gap, and before the room for
    /// a chevron. The chord goes on its right.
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
    /// entry or below the last one, nor out of the window, where a menu
    /// higher than it is cut.
    pub fn entry_at(&self, at: Point) -> Option<usize> {
        if !self.bounds.contains_point(at) {
            return None;
        }
        self.entries.iter().position(|room| room.contains_point(at))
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
        Anchor::Below(part) => (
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
        // One higher than the window: from its top, cut at the bottom.
        let bounds = Rect::new(0, 0, 800, 100);
        let short = Layout::new(
            &entries(),
            96,
            Size::new(7, 16),
            Anchor::At(Point::new(40, 10)),
            bounds,
        );
        assert_eq!(short.menu(), Rect::new(40, 0, 233, 137));
        // Only what the window shows takes the pointer: Close other tabs,
        // which it cuts, above its bottom side, and not Close tabs to the
        // right, below it.
        assert_eq!(short.entry_at(Point::new(100, 99)), Some(3));
        assert_eq!(short.entry_at(Point::new(100, 100)), None);
        assert_eq!(short.entry_at(Point::new(100, 120)), None);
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
