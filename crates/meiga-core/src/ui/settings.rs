//! The settings page (subphase 10.1, ADR 0066): where each part of it goes,
//! how far its rows scroll, and what is under a point. What its rows are is
//! in [`crate::settings`].
//!
//! The page goes over the whole terminal, from the bottom of the tab bar to
//! the bottom of the window, with the shape of the settings of Windows
//! Terminal. On the left, a column as wide as its longest text has the title
//! of the page, 40 high at a scale of 100 %; the sections, as the items of a
//! menu, with a mark of 3 by 16 on the left of the one that shows; and, at
//! the bottom, the item that opens the file. After a line of 1 go the rows
//! of that section, 16 from the sides, and at most 640 wide, so that in a
//! wide window a control is not far from its text.
//!
//! A row has its label and, below it, its note, in the lines that they need,
//! with 10 above and below, and a line of 1 between two rows. What changes it
//! goes on its right, in the middle of its height: a switch, or a number
//! between the buttons that lower it and raise it. So does a list, but where
//! the rows are narrower than 448, it goes below the text, 8 from it. The
//! themes always go there, as cards of 56 high, from 136 to 160 wide, as many
//! in each line as fit. The shortcuts of an action are chips of 22 high, in
//! the lines that they need, after the longest label of the section, or below
//! the text too: each one with its ×, then the + that adds another one, and
//! what gives the action the ones of meiga back, if it has others. Their rows
//! have only 5 above and below, since there are many.
//!
//! The rows scroll by pixels, since not all of them are as high, with a
//! scroll bar in the space on their right. What the page has to say, such as
//! a problem with the file, goes in a note at the bottom, below a line, as in
//! the explorer: the rows end above it.

#[cfg(test)]
mod tests;

use std::ops::Range;

use super::explorer::wrap;
use super::{coord, scale};
use crate::geometry::{Point, Rect, Size};
use crate::language;
use crate::settings::{Control, Row, Section};
use crate::shortcut::Chord;
use crate::text;

/// The title of the page, and the item that opens the file.
pub fn title() -> &'static str {
    language::pick("Settings", "Configuración")
}

pub fn file() -> &'static str {
    language::pick("Open config.toml", "Abrir config.toml")
}

/// What the chip of a shortcut says while the page waits for its keys, and
/// the one that gives an action the shortcuts of meiga back.
pub fn press() -> &'static str {
    language::pick("Press the keys\u{2026}", "Preme as teclas\u{2026}")
}

pub fn reset() -> &'static str {
    language::pick("Reset", "Restablecer")
}

/// The title, at the top of the column.
const TITLE_HEIGHT: u32 = 40;
/// The highlight of an item of the column, the space on its sides and above
/// and below it, and the one between it and the text: the ones of the menus.
const ITEM: u32 = 28;
const ITEM_SIDE: u32 = 4;
const ITEM_GAP: u32 = 2;
const TEXT_PADDING: u32 = 11;
/// The mark of the section that shows.
const MARK_WIDTH: u32 = 3;
const MARK_HEIGHT: u32 = 16;
/// The lines, and the borders of the boxes.
const LINE: u32 = 1;
/// The space on the sides of the rows, the widest that they are, and the
/// space above the first one, which puts its label level with the title.
const SIDE: u32 = 16;
const MOST: u32 = 640;
const TOP: u32 = 2;
/// Rows narrower than this do not have room for a list on the right of its
/// text, nor for the shortcuts of an action.
const NARROW: u32 = 448;
/// The space above and below what a row has, and in the ones of shortcuts.
const ROW_GAP: u32 = 10;
const KEYS_GAP: u32 = 5;
/// The space between the text of a row and what is on its right, or below.
const CONTROL_GAP: u32 = 16;
const BELOW_GAP: u32 = 8;
/// A switch, and its knob, in the middle of its height and as far from its
/// end.
const SWITCH_WIDTH: u32 = 40;
const SWITCH_HEIGHT: u32 = 20;
const KNOB: u32 = 12;
/// A number, with its two buttons, square, and a list, as high as them.
const BUTTON: u32 = 26;
const NUMBER: u32 = 116;
const LIST: u32 = 200;
/// The space on the sides of the text of a list, and its chevron, twice as
/// wide as it is high.
const LIST_PADDING: u32 = 8;
const CHEVRON: u32 = 4;
/// A card, the space between two of them, and the one between its sides and
/// its text and its colours.
const CARD_LEAST: u32 = 136;
const CARD_MOST: u32 = 160;
const CARD_HEIGHT: u32 = 56;
const CARD_GAP: u32 = 8;
const CARD_PADDING: u32 = 10;
/// A colour of a card, and the space between two.
const SWATCH: u32 = 10;
const SWATCH_GAP: u32 = 6;
/// A chip, the space between two of them, the one between its sides and its
/// text, and the button that takes it away, with the space on its sides.
const CHIP: u32 = 22;
const CHIP_GAP: u32 = 6;
const CHIP_PADDING: u32 = 8;
const CROSS: u32 = 16;
const CROSS_GAP: u32 = 3;
/// The glyph of a button: a plus, a minus or a cross.
const GLYPH: u32 = 9;
/// The space above and below the lines of the note at the bottom.
const NOTE_GAP: u32 = 8;
/// The rounded corners of the highlights, the boxes and the chips.
const RADIUS: u32 = 4;
/// The outline of what the keyboard is on, around it, and how thick it is.
const FOCUS: u32 = 3;
const FOCUS_LINE: u32 = 2;
/// How far a line of the wheel scrolls.
const WHEEL_LINE: u32 = 32;

/// How many colours a card shows.
pub const SWATCHES: usize = 6;

/// What is under a point of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A section of the column.
    Section(Section),
    /// The item of the column that opens the file.
    File,
    /// What does something in the row at this index.
    Item(usize, Item),
    /// The strip of the scroll bar.
    Strip,
    /// The rest of the page.
    Page,
    /// The window outside the page.
    Outside,
}

/// A part of a row that does something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Switch,
    /// The buttons of a number: the one that lowers it, and the one that
    /// raises it.
    Less,
    More,
    List,
    /// The theme at this index.
    Card(usize),
    /// The shortcut at this index, and the × that takes it away.
    Chord(usize),
    Remove(usize),
    /// What adds a shortcut.
    Add,
    /// What gives the action the shortcuts of meiga back.
    Reset,
}

/// What the page has.
#[derive(Clone, Copy, Debug)]
pub struct Content<'a> {
    pub section: Section,
    /// The rows of the section.
    pub rows: &'a [Row],
    /// The shortcut that waits for its keys: a [`Item::Chord`], or
    /// [`Item::Add`] for a new one, in the row at that index.
    pub waiting: Option<(usize, Item)>,
    /// What the page says at its bottom, if it is not empty.
    pub status: &'a str,
}

/// The scale of the window, and the cells of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scale {
    dpi: u32,
    cell: Size,
}

impl Scale {
    /// `pixels` at a scale of 100 %, at the one of the window.
    fn size(self, pixels: u32) -> i32 {
        coord(scale(pixels, self.dpi).into())
    }

    /// How wide `text` is.
    fn width(self, text: &str) -> i32 {
        coord(text::width(text) as u64 * u64::from(self.cell.width))
    }

    /// How high `lines` lines of text are.
    fn lines(self, lines: usize) -> i32 {
        coord(lines as u64 * u64::from(self.cell.height))
    }

    /// The lines that `text` needs in `width` pixels.
    fn wrap(self, text: &str, width: i32) -> Vec<String> {
        let width = u32::try_from(width).unwrap_or(0);
        let columns = width.checked_div(self.cell.width).unwrap_or(0);
        wrap(text, columns as usize)
            .into_iter()
            .map(str::to_owned)
            .collect()
    }
}

/// Where a row goes, from the top of the rows: all of it scrolls.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    /// All its room, from the line above it to the one of the next row.
    room: Rect,
    /// The line above it: empty in the first one.
    line: Rect,
    /// The lines of its label and of its note, one below the other in `text`.
    label: Vec<String>,
    note: Vec<String>,
    text: Rect,
    /// What does something in it, and where: a button inside another part,
    /// such as the × of a shortcut, goes after it.
    items: Vec<(Item, Rect)>,
}

/// Where each part of the page goes, in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    at: Scale,
    page: Rect,
    column: Rect,
    divider: Rect,
    /// Where the rows show, with the space on their sides.
    view: Rect,
    strip: Rect,
    /// What goes above the rows, and scrolls with them, in lines.
    intro: Vec<String>,
    intro_text: Rect,
    rows: Vec<Place>,
    /// How high all that scrolls is, and how far it is scrolled.
    height: i32,
    offset: i32,
    /// The line above the note at the bottom, and the note: empty without
    /// it.
    status: Vec<String>,
    status_line: Rect,
    status_text: Rect,
}

impl Layout {
    /// The page with `content` over `page`, the part of the window below the
    /// tab bar, at `dpi`, whose text has cells of `cell` pixels, with a strip
    /// `strip` pixels wide on its right for the scroll bar, and not scrolled.
    pub fn new(page: Rect, dpi: u32, cell: Size, strip: u32, content: &Content<'_>) -> Self {
        let at = Scale { dpi, cell };
        let line = at.size(LINE);
        let widest = Section::ALL
            .map(Section::title)
            .into_iter()
            .chain([title(), file()])
            .map(|text| at.width(text))
            .max()
            .unwrap_or(0);
        let sides = 2 * (at.size(ITEM_SIDE) + at.size(TEXT_PADDING));
        let column = Rect {
            right: (page.left + widest + sides).min(page.right),
            ..page
        };
        let divider = Rect {
            left: column.right,
            right: (column.right + line).min(page.right),
            ..page
        };

        // The strip goes in the space on the right of the rows.
        let (side, strip) = (at.size(SIDE), coord(strip.into()));
        let left = divider.right + side;
        let right = (page.right - side.max(strip))
            .min(left + at.size(MOST))
            .max(left);

        let status = at.wrap(content.status, right - left);
        let (line_top, text_top) = if status.is_empty() {
            (page.bottom, page.bottom)
        } else {
            let height = at.lines(status.len()) + 2 * at.size(NOTE_GAP);
            let top = (page.bottom - height).max(page.top);
            ((top - line).max(page.top), top)
        };

        let gap = at.size(ROW_GAP);
        let mut top = at.size(TOP);
        let intro = at.wrap(content.section.note(), right - left);
        let intro_text = Rect::new(left, top + gap, right, top + gap + at.lines(intro.len()));
        if !intro.is_empty() {
            top = intro_text.bottom + gap;
        }
        // The shortcuts of all the actions start at the same place, which a
        // long label does not take beyond the half.
        let labels = content
            .rows
            .iter()
            .filter(|row| matches!(row.control, Control::Keys { .. }))
            .map(|row| at.width(&row.label))
            .max()
            .unwrap_or(0)
            .min((right - left) / 2);
        let rows: Vec<Place> = content
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let line = if index == 0 && intro.is_empty() {
                    Rect::EMPTY
                } else {
                    Rect::new(left, top, right, top + line)
                };
                let waiting = content
                    .waiting
                    .and_then(|(waiting, item)| (waiting == index).then_some(item));
                let place = Place::new(at, row, line, (left, right), top, labels, waiting);
                top = place.room.bottom;
                place
            })
            .collect();
        Self {
            at,
            page,
            column,
            divider,
            view: Rect::new(divider.right, page.top, page.right, line_top),
            strip: Rect::new(
                (page.right - strip).max(divider.right),
                page.top,
                page.right,
                line_top,
            ),
            intro,
            intro_text,
            rows,
            height: top,
            offset: 0,
            status,
            status_line: Rect::new(divider.right, line_top, page.right, text_top),
            status_text: Rect::new(left, text_top + at.size(NOTE_GAP), right, page.bottom),
        }
    }

    /// The whole page.
    pub const fn page(&self) -> Rect {
        self.page
    }

    pub const fn dpi(&self) -> u32 {
        self.at.dpi
    }

    /// The cells of its text.
    pub const fn cell(&self) -> Size {
        self.at.cell
    }

    /// The column on the left, with the sections.
    pub const fn column(&self) -> Rect {
        self.column
    }

    /// The line on the right of the column.
    pub const fn divider(&self) -> Rect {
        self.divider
    }

    /// The room of the title, as wide as the text of the items.
    pub fn title(&self) -> Rect {
        let side = self.at.size(ITEM_SIDE) + self.at.size(TEXT_PADDING);
        Rect::new(
            self.column.left + side,
            self.column.top,
            self.column.right - side,
            self.column.top + self.at.size(TITLE_HEIGHT),
        )
    }

    /// The room of `section` in the column, across it: the pointer is on it
    /// anywhere there.
    pub fn section(&self, section: Section) -> Rect {
        let index = Section::ALL
            .iter()
            .position(|known| *known == section)
            .unwrap_or(0);
        self.column_item(self.title().bottom + coord(index as u64) * self.item_room())
    }

    /// The room of the item that opens the file, at the bottom of the
    /// column, or below the sections if the window is too low for that.
    pub fn file(&self) -> Rect {
        let sections = coord(Section::ALL.len() as u64) * self.item_room();
        let below = self.title().bottom + sections;
        let gap = self.at.size(ITEM_SIDE) - self.at.size(ITEM_GAP);
        self.column_item((self.column.bottom - gap - self.item_room()).max(below))
    }

    /// The highlight of an item of the column, whose room is `room`.
    pub fn highlight(&self, room: Rect) -> Rect {
        let (side, gap) = (self.at.size(ITEM_SIDE), self.at.size(ITEM_GAP));
        inset(room, side, gap)
    }

    /// Where the text of an item of the column goes, whose room is `room`.
    pub fn item_text(&self, room: Rect) -> Rect {
        inset(self.highlight(room), self.at.size(TEXT_PADDING), 0)
    }

    /// The mark of the section that shows, whose room is `room`: on the left
    /// side of its highlight.
    pub fn mark(&self, room: Rect) -> Rect {
        let highlight = self.highlight(room);
        let size = Size::new(
            scale(MARK_WIDTH, self.at.dpi),
            scale(MARK_HEIGHT, self.at.dpi),
        );
        let mark = middle(highlight, size);
        mark.offset(Point::new(highlight.left - mark.left, 0))
    }

    /// Where the rows show.
    pub const fn view(&self) -> Rect {
        self.view
    }

    /// The strip of the scroll bar, on the right of the view.
    pub const fn strip(&self) -> Rect {
        self.strip
    }

    /// The lines of what goes above the rows, and where the first one goes.
    pub fn intro(&self) -> (&[String], Rect) {
        (&self.intro, self.shown(self.intro_text))
    }

    /// The rows that the view shows, also in part.
    pub fn rows(&self) -> Range<usize> {
        let shows = |place: &Place| self.shown(place.room).intersects(self.view);
        let first = self.rows.iter().position(shows).unwrap_or(0);
        let len = self.rows[first..].iter().take_while(|row| shows(row));
        first..first + len.count()
    }

    /// The room of the row at `index`: also out of the view.
    pub fn row(&self, index: usize) -> Rect {
        self.rows
            .get(index)
            .map_or(Rect::EMPTY, |place| self.shown(place.room))
    }

    /// The line above the row at `index`: empty in the first one.
    pub fn line(&self, index: usize) -> Rect {
        self.rows
            .get(index)
            .map_or(Rect::EMPTY, |place| self.shown(place.line))
    }

    /// The lines of the label of the row at `index`, the ones of its note,
    /// which go below them, and where the first one goes.
    pub fn text(&self, index: usize) -> (&[String], &[String], Rect) {
        self.rows
            .get(index)
            .map_or((&[], &[], Rect::EMPTY), |place| {
                (&place.label, &place.note, self.shown(place.text))
            })
    }

    /// What does something in the row at `index`, and where: in the order in
    /// which it is drawn.
    pub fn items(&self, index: usize) -> impl Iterator<Item = (Item, Rect)> + '_ {
        self.rows
            .get(index)
            .into_iter()
            .flat_map(|place| &place.items)
            .map(|&(item, room)| (item, self.shown(room)))
    }

    /// Where `item` of the row at `index` is, if the row has it.
    pub fn item(&self, index: usize, item: Item) -> Option<Rect> {
        self.items(index)
            .find(|(known, _)| *known == item)
            .map(|(_, room)| room)
    }

    /// The box of the number of the row at `index`, with its buttons.
    pub fn number(&self, index: usize) -> Rect {
        self.items(index)
            .map(|(_, room)| room)
            .reduce(Rect::union)
            .unwrap_or(Rect::EMPTY)
    }

    /// The knob of a switch in `room`, on its right if it is `on`.
    pub fn knob(&self, room: Rect, on: bool) -> Rect {
        let side = scale(KNOB, self.at.dpi);
        let knob = middle(room, Size::new(side, side));
        let far = knob.top - room.top;
        let left = if on {
            room.right - far - coord(side.into())
        } else {
            room.left + far
        };
        knob.offset(Point::new(left - knob.left, 0))
    }

    /// The text of a list in `room`: before its chevron.
    pub fn list_text(&self, room: Rect) -> Rect {
        let padding = self.at.size(LIST_PADDING);
        let left = room.left + padding;
        Rect {
            left,
            right: (self.chevron(room).left - padding).max(left),
            ..room
        }
    }

    /// The chevron of a list in `room`, on its right, twice as wide as it is
    /// high.
    pub fn chevron(&self, room: Rect) -> Rect {
        let height = scale(CHEVRON, self.at.dpi);
        let chevron = middle(room, Size::new(2 * height, height));
        let right = room.right - self.at.size(LIST_PADDING);
        chevron.offset(Point::new(right - chevron.right, 0))
    }

    /// The name of a card in `room`, a line of text at its top.
    pub fn card_name(&self, room: Rect) -> Rect {
        let padding = self.at.size(CARD_PADDING);
        let (left, top) = (room.left + padding, room.top + padding * 4 / 5);
        Rect::new(
            left,
            top,
            (room.right - padding).max(left),
            top + self.at.lines(1),
        )
    }

    /// The colours of a card in `room`, at its bottom.
    pub fn swatches(&self, room: Rect) -> [Rect; SWATCHES] {
        let (side, padding) = (self.at.size(SWATCH), self.at.size(CARD_PADDING));
        let step = side + self.at.size(SWATCH_GAP);
        let top = room.bottom - padding - side;
        let mut left = room.left + padding;
        [(); SWATCHES].map(|()| {
            let swatch = Rect::new(left, top, left + side, top + side);
            left += step;
            swatch
        })
    }

    /// The text of a chip in `room`: after its padding, up to its ×, if it
    /// has one, which is in `cross`, and otherwise up to its other padding.
    pub fn chip_text(&self, room: Rect, cross: Option<Rect>) -> Rect {
        let padding = self.at.size(CHIP_PADDING);
        let left = room.left + padding;
        let right = cross.map_or(room.right - padding, |cross| {
            cross.left - self.at.size(CROSS_GAP)
        });
        Rect {
            left,
            right: right.max(left),
            ..room
        }
    }

    /// The glyph of a button in `room`: a square in its middle, with a side
    /// that a line of [`Layout::stroke`] can cross in the middle.
    pub fn glyph(&self, room: Rect) -> Rect {
        let side = scale(GLYPH, self.at.dpi);
        let side = side - (side + self.stroke()) % 2;
        middle(room, Size::new(side, side))
    }

    /// How thick the glyphs, the lines and the borders of the boxes are.
    pub fn stroke(&self) -> u32 {
        scale(LINE, self.at.dpi)
    }

    /// The radius of the rounded corners of the highlights and the boxes.
    pub fn radius(&self) -> u32 {
        scale(RADIUS, self.at.dpi)
    }

    /// The outline of `room`, where the keyboard is, around it, and how thick
    /// it is.
    pub fn focus(&self, room: Rect) -> (Rect, u32) {
        let around = -self.at.size(FOCUS);
        (inset(room, around, around), scale(FOCUS_LINE, self.at.dpi))
    }

    /// The line above the note at the bottom: empty without it.
    pub const fn status_line(&self) -> Rect {
        self.status_line
    }

    /// The lines of the note at the bottom, and where the first one goes.
    pub fn status(&self) -> (&[String], Rect) {
        (&self.status, self.status_text)
    }

    /// How far a line of the wheel scrolls.
    pub fn wheel_line(&self) -> i32 {
        self.at.size(WHEEL_LINE)
    }

    /// How far the rows are scrolled.
    pub const fn offset(&self) -> i32 {
        self.offset
    }

    /// How far they can scroll: 0 if all of them fit in the view.
    pub fn last_offset(&self) -> i32 {
        (self.height - coord(self.view.height().into())).max(0)
    }

    /// Scrolls the rows to `offset`, as far as they go. Returns whether they
    /// moved.
    pub fn scroll_to(&mut self, offset: i32) -> bool {
        let old = self.offset;
        self.offset = offset.clamp(0, self.last_offset());
        self.offset != old
    }

    /// Scrolls the rows `by` pixels, down if it is positive. Returns whether
    /// they moved.
    pub fn scroll_by(&mut self, by: i32) -> bool {
        self.scroll_to(self.offset.saturating_add(by))
    }

    /// Scrolls as little as the row at `index` needs to show whole, or, if
    /// the view is lower than it, `item` of it. The first one comes with what
    /// goes above it. Returns whether the rows moved.
    pub fn reveal(&mut self, index: usize, item: Item) -> bool {
        let Some(place) = self.rows.get(index) else {
            return false;
        };
        let height = coord(self.view.height().into());
        let mut room = place.room;
        if index == 0 {
            room.top = 0;
        }
        if room.bottom - room.top > height {
            let item = place.items.iter().find(|(known, _)| *known == item);
            room = item.map_or(place.room, |&(_, room)| room);
        }
        self.scroll_to(self.offset.max(room.bottom - height).min(room.top))
    }

    /// What is at `at`.
    pub fn part_at(&self, at: Point) -> Part {
        if !self.page.contains_point(at) {
            return Part::Outside;
        }
        if self.column.contains_point(at) {
            let section = Section::ALL
                .into_iter()
                .find(|&section| self.section(section).contains_point(at));
            return match section {
                Some(section) => Part::Section(section),
                None if self.file().contains_point(at) => Part::File,
                None => Part::Page,
            };
        }
        if self.strip.contains_point(at) {
            return Part::Strip;
        }
        if !self.view.contains_point(at) {
            return Part::Page;
        }
        self.rows()
            .find(|&index| self.row(index).contains_point(at))
            .and_then(|index| {
                // The last one there is the one on top.
                self.items(index)
                    .filter(|(_, room)| room.contains_point(at))
                    .last()
                    .map(|(item, _)| Part::Item(index, item))
            })
            .unwrap_or(Part::Page)
    }

    /// `room`, from the top of the rows, in the window now.
    fn shown(&self, room: Rect) -> Rect {
        room.offset(Point::new(0, self.view.top - self.offset))
    }

    /// How high the room of an item of the column is.
    fn item_room(&self) -> i32 {
        self.at.size(ITEM) + 2 * self.at.size(ITEM_GAP)
    }

    /// The room of an item of the column, from `top`.
    fn column_item(&self, top: i32) -> Rect {
        Rect {
            top,
            bottom: top + self.item_room(),
            ..self.column
        }
    }
}

impl Place {
    /// Where `row` goes, from `top`, with `line` above it, between `sides`,
    /// its left and its right ones: the shortcuts of an action go after
    /// `labels` pixels for its label, with the chip of the one that is
    /// `waiting` for its keys, if one is.
    fn new(
        at: Scale,
        row: &Row,
        line: Rect,
        sides: (i32, i32),
        top: i32,
        labels: i32,
        waiting: Option<Item>,
    ) -> Self {
        let (left, right) = sides;
        let gap = at.size(match row.control {
            Control::Keys { .. } => KEYS_GAP,
            _ => ROW_GAP,
        });
        let is_narrow = right - left < at.size(NARROW);
        let start = top + coord(line.height().into()) + gap;
        let beside = at.size(CONTROL_GAP);

        // How wide the text is, and where the control starts, if it is not
        // below the text.
        let on_the_right = |width: u32| {
            let from = (right - at.size(width)).max(left);
            (from - beside - left, Some(from))
        };
        let (width, from) = match row.control {
            Control::Switch { .. } => on_the_right(SWITCH_WIDTH),
            Control::Number { .. } => on_the_right(NUMBER),
            Control::List { .. } if !is_narrow => on_the_right(LIST),
            Control::Keys { .. } if !is_narrow => (labels, Some(left + labels + beside)),
            Control::List { .. } | Control::Themes(_) | Control::Keys { .. } => {
                (right - left, None)
            }
        };
        let width = width.max(0);
        let label = at.wrap(&row.label, width);
        let note = at.wrap(row.note, width);
        let height = at.lines(label.len() + note.len());
        let text = Rect::new(left, start, left + width, start + height);

        let control = |left: i32, top: i32| match &row.control {
            Control::Switch { .. } => {
                let bottom = top + at.size(SWITCH_HEIGHT);
                vec![(Item::Switch, Rect::new(left, top, right, bottom))]
            }
            Control::Number { .. } => {
                let side = at.size(BUTTON);
                let bottom = top + side;
                vec![
                    (Item::Less, Rect::new(left, top, left + side, bottom)),
                    (Item::More, Rect::new(right - side, top, right, bottom)),
                ]
            }
            Control::List { .. } => {
                let right = (left + at.size(LIST)).min(right);
                let bottom = top + at.size(BUTTON);
                vec![(Item::List, Rect::new(left, top, right, bottom))]
            }
            Control::Themes(themes) => cards(at, themes.len(), (left, right), top),
            Control::Keys {
                chords, changed, ..
            } => chips(at, chords, *changed, waiting, (left, right), top),
        };
        let bottom = |items: &[(Item, Rect)]| {
            let bottoms = items.iter().map(|(_, room)| room.bottom);
            bottoms.max().unwrap_or(start)
        };
        let (text, items) = match from {
            None => (text, control(left, text.bottom + at.size(BELOW_GAP))),
            Some(from) => {
                let items = control(from, start);
                // The label of an action goes level with the first line of
                // its shortcuts; the rest, both in the middle.
                let high = match row.control {
                    Control::Keys { .. } => at.size(CHIP),
                    _ => bottom(&items) - start,
                };
                let spare = high - height;
                let down = |by: i32| Point::new(0, by.max(0) / 2);
                let items = items
                    .into_iter()
                    .map(|(item, room)| match row.control {
                        Control::Keys { .. } => (item, room),
                        _ => (item, room.offset(down(-spare))),
                    })
                    .collect();
                (text.offset(down(spare)), items)
            }
        };
        let end = bottom(&items).max(text.bottom) + gap;
        Self {
            room: Rect::new(left, top, right, end),
            line,
            label,
            note,
            text,
            items,
        }
    }
}

/// The cards of `count` themes between `sides`, from `top`: as many in each
/// line as fit, all of them as wide.
fn cards(at: Scale, count: usize, sides: (i32, i32), top: i32) -> Vec<(Item, Rect)> {
    let (left, right) = sides;
    let (gap, height) = (at.size(CARD_GAP), at.size(CARD_HEIGHT));
    let room = right - left + gap;
    let columns = (room / (at.size(CARD_LEAST) + gap)).max(1);
    let width = (room / columns - gap).min(at.size(CARD_MOST)).max(0);
    (0..count)
        .map(|index| {
            let place = coord(index as u64);
            let left = left + place % columns * (width + gap);
            let top = top + place / columns * (height + gap);
            (
                Item::Card(index),
                Rect::new(left, top, left + width, top + height),
            )
        })
        .collect()
}

/// The chips of `chords` between `sides`, from `top`: each one with its ×,
/// but the one that is `waiting` for its keys, which has only the text that
/// says so; the + that adds one, which has it too if it is the one that
/// waits; and what gives the action the ones of meiga back, if it `changed`.
fn chips(
    at: Scale,
    chords: &[Chord],
    changed: bool,
    waiting: Option<Item>,
    sides: (i32, i32),
    top: i32,
) -> Vec<(Item, Rect)> {
    let (left, right) = sides;
    let (height, padding) = (at.size(CHIP), at.size(CHIP_PADDING));
    let (cross, cross_gap) = (at.size(CROSS), at.size(CROSS_GAP));
    let press = at.width(press()) + 2 * padding;
    let (mut x, mut y) = (left, top);
    let mut chip = |width: i32| {
        if x > left && x + width > right {
            x = left;
            y += height + at.size(CHIP_GAP);
        }
        let chip = Rect::new(x, y, (x + width).min(right), y + height);
        x += width + at.size(CHIP_GAP);
        chip
    };
    let mut items = Vec::with_capacity(2 * chords.len() + 2);
    for (index, chord) in chords.iter().enumerate() {
        let item = Item::Chord(index);
        if waiting == Some(item) {
            items.push((item, chip(press)));
            continue;
        }
        let text = at.width(&chord.to_string());
        let room = chip(padding + text + cross_gap + cross + cross_gap);
        let right = room.right - cross_gap;
        let top = room.top + (height - cross) / 2;
        items.push((item, room));
        items.push((
            Item::Remove(index),
            Rect::new(right - cross, top, right, top + cross),
        ));
    }
    let add = if waiting == Some(Item::Add) {
        press
    } else {
        height
    };
    items.push((Item::Add, chip(add)));
    if changed {
        items.push((Item::Reset, chip(at.width(reset()) + 2 * padding)));
    }
    items
}

/// `room` without `side` pixels on its sides, nor `gap` above and below.
const fn inset(room: Rect, side: i32, gap: i32) -> Rect {
    Rect::new(
        room.left + side,
        room.top + gap,
        room.right - side,
        room.bottom - gap,
    )
}

/// A part of `size` in the middle of `room`.
fn middle(room: Rect, size: Size) -> Rect {
    let half = |room: u32, part: u32| coord((room.saturating_sub(part) / 2).into());
    Rect::at(
        Point::new(
            room.left + half(room.width(), size.width),
            room.top + half(room.height(), size.height),
        ),
        size,
    )
}
