//! The panel of the explorer (subphase 5.2, ADR 0038): where each part of it
//! goes, at the scale of the window; which entries its rows show; what is
//! under a point; and what its header shows of the path of its folder.
//!
//! The panel goes over the terminal, without moving it, on the left of the
//! window, from the bottom of the tab bar to the bottom of the window, as the
//! explorer of Visual Studio Code and of Zed: a third of the window wide,
//! from 240 to 480 pixels at a scale of 100 %, or the whole window if it is
//! narrower, with a border of 1 on its right, as the menus. On top goes the
//! header, 28 high, with This PC and the path of its folder, and a line of 1
//! below it; while the filter has letters (subphase 5.3, ADR 0039), a row of
//! 28 with the filter, and another line; then the rows of the entries, 24
//! high (the ones of the lists of Visual Studio Code are 22), each with an
//! icon of 16 and the name, 8 from the sides of the row and 6 apart; and on
//! the right of the rows, the strip of the scroll bar. A row is highlighted
//! whole. The filter has its icon and its text where the rows have theirs.
//! While the panel says why it cannot do what the user asked (subphase 5.5,
//! ADR 0041), its note goes at the bottom, with a line of 1 above it, in as
//! many lines of text as it needs, with 4 above and below them: the rows and
//! the strip end above it, but the note never takes the room of the filter.
//!
//! The favourite folders (subphase 11.1, ADR 0070), if there are any, go
//! above the header, in rows as the ones of the entries, with a line of 1
//! below them: all of them or, if they would take more than a third of the
//! panel without its header, as many as fit in it, and the others scroll. The
//! header and the rows have buttons on their right ([`Tool`]), one below
//! another: squares of 20, 2 apart and 4 from the strip, where the text of a
//! row that shows them ends before them. The pointer is on a button anywhere
//! in the height of its row.
//!
//! The rows show the entries from the one at the top of the scroll on: the
//! whole rows that fit, and part of the next one, which counts as not shown.
//!
//! The header starts with This PC, an icon of 16 as the one of the drives
//! there, which goes to it (since subphase 5.3); then it shows the whole
//! path if it fits; if not, the last parts that fit after an ellipsis, as
//! `…\repos\meiga`; and if not even the last one fits, only that one, cut
//! with an ellipsis at its end. Each part that it shows goes to its folder:
//! the root with its `\`, and each name without the `\` before it, which
//! goes nowhere. This PC itself is only its name, and its icon goes
//! nowhere.

use std::mem;
use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use super::{coord, scale};
use crate::explorer::path::{self, THIS_PC};
use crate::geometry::{Point, Rect, Size};
use crate::language;
use crate::text::{self, CellChar};

/// The narrowest and the widest panel, and the part of the window that it
/// takes between them.
const MIN_WIDTH: u32 = 240;
const MAX_WIDTH: u32 = 480;
const PART: u32 = 3;
/// The border on the right of the panel.
const BORDER: u32 = 1;
/// The header, with the path, and the line below it.
const HEADER: u32 = 28;
const LINE: u32 = 1;
/// The row of the filter, with another line below it.
const FILTER: u32 = 28;
/// The part of the panel, without its header, that the rows of the
/// favourites take at most.
const FAVORITES_PART: u32 = 3;
/// The space above and below the lines of the note, at the bottom of the
/// panel, with a line above it.
const NOTE_GAP: u32 = 4;
/// A row; the space on the left of its icon and on the right of its name,
/// which the header and the row of the filter also have on their sides; the
/// icon, as the one of This PC and the one of the filter; and the space
/// between the icon and the name.
const ROW: u32 = 24;
const PADDING: u32 = 8;
const ICON: u32 = 16;
const ICON_GAP: u32 = 6;
/// The square of a button of the header or of a row; the space between two of
/// them; and the one on the right of the last one, and on the left of the
/// first one, before the text.
const TOOL: u32 = 20;
const TOOL_GAP: u32 = 2;
const TOOL_SIDE: u32 = 4;
/// How far the highlight of a part of the path, or of This PC, goes beyond
/// its text or its icon on its sides, and how far it stays from the top and
/// the bottom of the header.
const CRUMB_SIDE: u32 = 2;
const CRUMB_GAP: u32 = 3;

/// How the header calls This PC ([`THIS_PC`]), as Windows does.
pub fn this_pc_name() -> &'static str {
    language::pick("This PC", "Este PC")
}

/// A button on the right of the header or of a row, for its folder (subphase
/// 11.1, ADR 0070).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// The star, which makes the folder a favourite, or takes it out of them.
    Star,
    /// It opens a tab in the folder: in the header and in the entries, where a
    /// click on the row selects it.
    Open,
    /// It shows the folder in the panel: in the favourites, where a click on
    /// the row opens a tab.
    Enter,
}

impl Tool {
    /// Its place, from the right.
    const fn place(self) -> u32 {
        match self {
            Self::Open | Self::Enter => 0,
            Self::Star => 1,
        }
    }
}

/// What is under a point of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The row of the favourite at this index, outside its buttons.
    Favorite(usize),
    /// A button of the row of the favourite at this index.
    FavoriteTool(usize, Tool),
    /// The icon of This PC, on the left of the header, which goes there.
    ThisPc,
    /// The part of the path at this index of the crumbs of the header.
    Crumb(usize),
    /// A button of the header, for the folder of its path.
    HeaderTool(Tool),
    /// The row of the entry at this index, among the ones that the explorer
    /// shows, outside its buttons.
    Entry(usize),
    /// A button of the row of the entry at this index. Only the folders have
    /// buttons, but the layout does not know which entries are: it says it of
    /// the files too.
    EntryTool(usize, Tool),
    /// The strip of the scroll bar.
    Strip,
    /// The rest of the panel: its border, the lines, the header outside This
    /// PC, the parts of the path and the buttons, the row of the filter, the
    /// rows without entries, and the note at its bottom.
    Panel,
    /// The window outside the panel.
    Outside,
}

/// What the panel has besides its header and its rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Extras {
    /// How many favourites there are.
    favorites: usize,
    /// Whether it has the row of the filter.
    filtering: bool,
    /// How many lines the note has.
    note_lines: usize,
}

/// Where each part of the panel goes, in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// What it was made from: the part of the window below the tab bar, the
    /// scale, the width of the strip, and what else it has.
    area: Rect,
    dpi: u32,
    strip_width: u32,
    extras: Extras,
    /// The sizes above, in pixels at the scale of the window.
    row: u32,
    padding: u32,
    icon: u32,
    icon_gap: u32,
    tool: u32,
    tool_gap: u32,
    tool_side: u32,
    crumb_side: u32,
    crumb_gap: u32,
    note_gap: u32,
    /// The cells of the text.
    cell: Size,
    panel: Rect,
    border: Rect,
    /// The rows of the favourites that show, without the strip, and the line
    /// below them: empty without favourites.
    favorites: Rect,
    favorites_line: Rect,
    header: Rect,
    line: Rect,
    this_pc: Rect,
    /// The row of the filter and the line below it: empty without it.
    filter: Rect,
    filter_line: Rect,
    /// Where the rows go, without the strip.
    list: Rect,
    strip: Rect,
    /// The line above the note, and the note, at the bottom: empty without
    /// it.
    note_line: Rect,
    note: Rect,
}

impl Layout {
    /// The panel at `dpi`, whose text has cells of `cell` pixels, over
    /// `area`, the part of the window below the tab bar, with a strip
    /// `strip` pixels wide on the right of its rows for the scroll bar; and
    /// without favourites, the row of the filter, nor a note.
    pub fn new(area: Rect, dpi: u32, cell: Size, strip: u32) -> Self {
        Self::build(area, dpi, cell, strip, Extras::default())
    }

    /// The same panel, with `count` favourites above its header, or without
    /// them if they are 0 (subphase 11.1).
    pub fn with_favorites(&self, count: usize) -> Self {
        self.with(Extras {
            favorites: count,
            ..self.extras
        })
    }

    /// The same panel, with the row of the filter if `filtering`, or
    /// without it.
    pub fn with_filter(&self, filtering: bool) -> Self {
        self.with(Extras {
            filtering,
            ..self.extras
        })
    }

    /// The same panel, with a note of `lines` lines at its bottom, below the
    /// rows, or without one if they are 0: why it cannot do what the user
    /// asked (subphase 5.5).
    pub fn with_note(&self, lines: usize) -> Self {
        self.with(Extras {
            note_lines: lines,
            ..self.extras
        })
    }

    fn with(&self, extras: Extras) -> Self {
        Self::build(self.area, self.dpi, self.cell, self.strip_width, extras)
    }

    fn build(area: Rect, dpi: u32, cell: Size, strip: u32, extras: Extras) -> Self {
        let size = |pixels| scale(pixels, dpi);
        let width = (area.width() / PART)
            .clamp(size(MIN_WIDTH), size(MAX_WIDTH))
            .min(area.width());
        let panel = Rect::new(
            area.left,
            area.top,
            area.left.saturating_add(coord(width.into())),
            area.bottom,
        );
        let inside = panel
            .right
            .saturating_sub(coord(size(BORDER).into()))
            .max(panel.left);
        let below = |top: i32, height: u32| {
            top.saturating_add(coord(height.into()))
                .min(panel.bottom)
                .max(top)
        };
        // The favourites, in whole rows.
        let row = size(ROW);
        let fit = panel.height().saturating_sub(size(HEADER) + size(LINE)) / FAVORITES_PART / row;
        // At most as many as rows fit in the window.
        let shown = extras.favorites.min(fit as usize) as u32;
        let favorites_bottom = below(panel.top, shown * row);
        let header_top = if shown == 0 {
            favorites_bottom
        } else {
            below(favorites_bottom, size(LINE))
        };
        let header_bottom = below(header_top, size(HEADER));
        let line_bottom = below(header_bottom, size(LINE));
        let (filter_bottom, filter_line_bottom) = if extras.filtering {
            let filter_bottom = below(line_bottom, size(FILTER));
            (filter_bottom, below(filter_bottom, size(LINE)))
        } else {
            (line_bottom, line_bottom)
        };
        let strip_left = inside.saturating_sub(coord(strip.into())).max(panel.left);
        // The note takes its lines and its gaps from the bottom, and the line
        // above it, but never the room of the filter.
        let (note_top, note_line_top) = if extras.note_lines == 0 {
            (panel.bottom, panel.bottom)
        } else {
            let lines = u32::try_from(extras.note_lines).unwrap_or(u32::MAX);
            let height = cell
                .height
                .saturating_mul(lines)
                .saturating_add(size(NOTE_GAP).saturating_mul(2));
            let note_top = panel
                .bottom
                .saturating_sub(coord(height.into()))
                .max(filter_line_bottom);
            let line_top = note_top
                .saturating_sub(coord(size(LINE).into()))
                .max(filter_line_bottom);
            (note_top, line_top)
        };
        let header = Rect::new(panel.left, header_top, inside, header_bottom);
        let icon = size(ICON);
        let this_pc = Rect::at(
            Point::new(
                header.left.saturating_add(coord(size(PADDING).into())),
                header
                    .top
                    .saturating_add(coord((header.height().saturating_sub(icon) / 2).into())),
            ),
            Size::new(icon, icon),
        );
        Self {
            area,
            dpi,
            strip_width: strip,
            extras,
            row,
            padding: size(PADDING),
            icon,
            icon_gap: size(ICON_GAP),
            tool: size(TOOL),
            tool_gap: size(TOOL_GAP),
            tool_side: size(TOOL_SIDE),
            crumb_side: size(CRUMB_SIDE),
            crumb_gap: size(CRUMB_GAP),
            note_gap: size(NOTE_GAP),
            cell,
            panel,
            border: Rect::new(inside, panel.top, panel.right, panel.bottom),
            favorites: Rect::new(panel.left, panel.top, strip_left, favorites_bottom),
            favorites_line: Rect::new(panel.left, favorites_bottom, inside, header_top),
            header,
            line: Rect::new(panel.left, header_bottom, inside, line_bottom),
            this_pc,
            filter: Rect::new(panel.left, line_bottom, inside, filter_bottom),
            filter_line: Rect::new(panel.left, filter_bottom, inside, filter_line_bottom),
            list: Rect::new(panel.left, filter_line_bottom, strip_left, note_line_top),
            strip: Rect::new(strip_left, filter_line_bottom, inside, note_line_top),
            note_line: Rect::new(panel.left, note_line_top, inside, note_top),
            note: Rect::new(panel.left, note_top, inside, panel.bottom),
        }
    }

    /// The part of the window where it goes, on its left: below the tab bar.
    pub const fn area(&self) -> Rect {
        self.area
    }

    /// The whole panel.
    pub const fn panel(&self) -> Rect {
        self.panel
    }

    /// The scale that it has.
    pub const fn dpi(&self) -> u32 {
        self.dpi
    }

    /// The border on its right.
    pub const fn border(&self) -> Rect {
        self.border
    }

    /// The rows of the favourites that show, without the strip: empty without
    /// favourites.
    pub const fn favorites(&self) -> Rect {
        self.favorites
    }

    /// The line below the favourites: empty without them.
    pub const fn favorites_line(&self) -> Rect {
        self.favorites_line
    }

    /// The strip on the right of the favourites, where the thumb that says
    /// which ones show goes, if they do not all fit.
    pub const fn favorites_strip(&self) -> Rect {
        Rect {
            left: self.strip.left,
            right: self.strip.right,
            ..self.favorites
        }
    }

    /// How many rows the favourites have: as many as them, or the ones that
    /// fit.
    pub const fn favorite_rows(&self) -> usize {
        (self.favorites.height() / self.row) as usize
    }

    /// The row of the favourite `place` rows below the first one that shows.
    pub fn favorite_row(&self, place: usize) -> Rect {
        self.row_below(self.favorites.top, place)
    }

    /// The header, with the path.
    pub const fn header(&self) -> Rect {
        self.header
    }

    /// The line below the header.
    pub const fn line(&self) -> Rect {
        self.line
    }

    /// Whether it has the row of the filter.
    pub const fn is_filtering(&self) -> bool {
        self.extras.filtering
    }

    /// The row of the filter, below the line of the header: empty without
    /// it.
    pub const fn filter(&self) -> Rect {
        self.filter
    }

    /// The line below the row of the filter: empty without it.
    pub const fn filter_line(&self) -> Rect {
        self.filter_line
    }

    /// The icon of the filter, a magnifying glass: a square on the left of
    /// its row, in the middle of its height, where the rows have theirs.
    pub fn filter_icon(&self) -> Rect {
        let left = self.filter.left.saturating_add(coord(self.padding.into()));
        let top = self.filter.top.saturating_add(coord(
            (self.filter.height().saturating_sub(self.icon) / 2).into(),
        ));
        Rect::at(Point::new(left, top), Size::new(self.icon, self.icon))
    }

    /// The room of the text of the filter, as high as its row, where the
    /// rows have their names.
    pub fn filter_text(&self) -> Rect {
        let left = self
            .filter_icon()
            .right
            .saturating_add(coord(self.icon_gap.into()));
        let right = self
            .filter
            .right
            .saturating_sub(coord(self.padding.into()))
            .max(left);
        Rect::new(left, self.filter.top, right, self.filter.bottom)
    }

    /// How many cells the text of the filter has.
    pub fn filter_columns(&self) -> usize {
        self.columns(self.filter_text().width())
    }

    /// The icon of This PC, on the left of the header.
    pub const fn this_pc(&self) -> Rect {
        self.this_pc
    }

    /// The highlight of This PC: its icon, a little wider, and as high as
    /// the highlight of a part of the path.
    pub fn this_pc_highlight(&self) -> Rect {
        let (side, gap) = (coord(self.crumb_side.into()), coord(self.crumb_gap.into()));
        Rect::new(
            self.this_pc.left.saturating_sub(side),
            self.header.top.saturating_add(gap),
            self.this_pc.right.saturating_add(side),
            self.header.bottom.saturating_sub(gap),
        )
    }

    /// Where the rows go, without the strip.
    pub const fn list(&self) -> Rect {
        self.list
    }

    /// The strip of the scroll bar, on the right of the rows.
    pub const fn strip(&self) -> Rect {
        self.strip
    }

    /// How many lines the note has: 0 without one.
    pub const fn note_lines(&self) -> usize {
        self.extras.note_lines
    }

    /// The line above the note: empty without it.
    pub const fn note_line(&self) -> Rect {
        self.note_line
    }

    /// The note, at the bottom of the panel: empty without it.
    pub const fn note(&self) -> Rect {
        self.note
    }

    /// How many cells a line of the note has: as many as fit between the
    /// sides of the panel, where the rows have their icons and their names.
    pub fn note_columns(&self) -> usize {
        self.columns(
            self.note
                .width()
                .saturating_sub(self.padding.saturating_mul(2)),
        )
    }

    /// The room of the line `place` of the note, as high as a cell.
    pub fn note_text(&self, place: usize) -> Rect {
        let top = i64::from(self.note.top)
            + i64::from(self.note_gap)
            + place as i64 * i64::from(self.cell.height);
        let top = i32::try_from(top).unwrap_or(i32::MAX);
        let padding = coord(self.padding.into());
        Rect::new(
            self.note.left.saturating_add(padding),
            top,
            self.note.right.saturating_sub(padding).max(self.note.left),
            top.saturating_add(coord(self.cell.height.into())),
        )
    }

    pub const fn cell(&self) -> Size {
        self.cell
    }

    /// How many whole rows fit: the ones that a page has.
    pub const fn rows(&self) -> usize {
        (self.list.height() / self.row) as usize
    }

    /// How many rows the list draws: the whole ones and, if there is room,
    /// part of the next one.
    pub const fn drawn_rows(&self) -> usize {
        self.list.height().div_ceil(self.row) as usize
    }

    /// The row `place` rows below the top of the list, which may go beyond
    /// its bottom.
    pub fn row(&self, place: usize) -> Rect {
        self.row_below(self.list.top, place)
    }

    /// The row `place` rows below `top`.
    fn row_below(&self, top: i32, place: usize) -> Rect {
        let top = i64::from(top) + place as i64 * i64::from(self.row);
        let top = i32::try_from(top).unwrap_or(i32::MAX);
        Rect::new(
            self.list.left,
            top,
            self.list.right,
            top.saturating_add(coord(self.row.into())),
        )
    }

    /// The icon of `row`, of an entry or of a favourite: a square, in the
    /// middle of its height.
    pub fn icon(&self, row: Rect) -> Rect {
        let left = row.left.saturating_add(coord(self.padding.into()));
        let top = row
            .top
            .saturating_add(coord((self.row.saturating_sub(self.icon) / 2).into()));
        Rect::at(Point::new(left, top), Size::new(self.icon, self.icon))
    }

    /// The room of the name of `row`, as high as the row: to its right side
    /// or, with `tools`, to its buttons.
    pub fn name(&self, row: Rect, tools: bool) -> Rect {
        let left = self
            .icon(row)
            .right
            .saturating_add(coord(self.icon_gap.into()));
        let right = if tools {
            self.before_tools(row)
        } else {
            row.right.saturating_sub(coord(self.padding.into()))
        };
        Rect::new(left, row.top, right.max(left), row.bottom)
    }

    /// The square of `tool`, a button of `row`, the one of an entry or of a
    /// favourite, or the header, in the middle of its height: in the rows and
    /// in the header, one below another.
    pub fn tool(&self, row: Rect, tool: Tool) -> Rect {
        let after = self.tool_side + tool.place() * (self.tool + self.tool_gap);
        let right = self.list.right.saturating_sub(coord(after.into()));
        let top = row
            .top
            .saturating_add(coord((row.height().saturating_sub(self.tool) / 2).into()));
        let side = coord(self.tool.into());
        Rect::new(
            right.saturating_sub(side),
            top,
            right,
            top.saturating_add(side),
        )
    }

    /// Where the text of `row`, or of the header, ends, before its buttons.
    fn before_tools(&self, row: Rect) -> i32 {
        let first = self.tool(row, Tool::Star);
        first.left.saturating_sub(coord(self.tool_side.into()))
    }

    /// The button of a row, or of the header, at `x`, if there is one: `last`
    /// is the one on its right side. Each one starts in the middle of the gap
    /// before it, and the last one goes to the strip.
    fn tool_at(&self, x: i32, last: Tool) -> Option<Tool> {
        let from_right = u32::try_from(self.list.right.checked_sub(x)?.checked_sub(1)?).ok()?;
        let side = self.tool_side.saturating_sub(self.tool_gap / 2);
        [last, Tool::Star]
            .into_iter()
            .find(|tool| from_right < side + (tool.place() + 1) * (self.tool + self.tool_gap))
    }

    /// The room of the text of the header: after This PC, and before its
    /// buttons.
    pub fn header_text(&self) -> Rect {
        let left = self
            .this_pc
            .right
            .saturating_add(coord(self.icon_gap.into()));
        let right = self.before_tools(self.header).max(left);
        Rect::new(left, self.header.top, right, self.header.bottom)
    }

    /// How many cells the text of the header has.
    pub fn header_columns(&self) -> usize {
        self.columns(self.header_text().width())
    }

    /// The highlight of `crumb`, a part of the path of the header: its text,
    /// a little wider, and a little lower than the header.
    pub fn crumb(&self, crumb: &Crumb) -> Rect {
        let text = self.header_text();
        let x = |column: usize| {
            let x = i64::from(text.left) + column as i64 * i64::from(self.cell.width);
            i32::try_from(x).unwrap_or(i32::MAX)
        };
        let (side, gap) = (coord(self.crumb_side.into()), coord(self.crumb_gap.into()));
        Rect::new(
            x(crumb.columns.start).saturating_sub(side),
            self.header.top.saturating_add(gap),
            x(crumb.columns.end).saturating_add(side),
            self.header.bottom.saturating_sub(gap),
        )
    }

    /// What is at `at`, with `header` in the header, the favourites showing
    /// from the one at `favorite`, and the rows showing `len` entries from the
    /// one at `top`. This PC, which is not a folder, has no buttons.
    pub fn part_at(
        &self,
        at: Point,
        header: &Header,
        favorite: usize,
        top: usize,
        len: usize,
    ) -> Part {
        if !self.panel.contains_point(at) {
            return Part::Outside;
        }
        if self.strip.contains_point(at) {
            return Part::Strip;
        }
        let index_in = |area: Rect, first: usize| {
            first.saturating_add(((at.y - area.top) as u32 / self.row) as usize)
        };
        if self.favorites.contains_point(at) {
            let index = index_in(self.favorites, favorite);
            return match self.tool_at(at.x, Tool::Enter) {
                Some(tool) => Part::FavoriteTool(index, tool),
                None => Part::Favorite(index),
            };
        }
        if self.list.contains_point(at) {
            let index = index_in(self.list, top);
            return match self.tool_at(at.x, Tool::Open) {
                _ if index >= len => Part::Panel,
                Some(tool) => Part::EntryTool(index, tool),
                None => Part::Entry(index),
            };
        }
        if header.this_pc
            && self.header.contains_point(at)
            && let Some(tool) = self.tool_at(at.x, Tool::Open)
        {
            return Part::HeaderTool(tool);
        }
        let text = self.header_text();
        if header.this_pc && self.this_pc_highlight().contains_point(at) {
            return Part::ThisPc;
        }
        if text.contains_point(at) && self.cell.width > 0 {
            let column = ((at.x - text.left) as u32 / self.cell.width) as usize;
            if let Some(index) = header
                .crumbs
                .iter()
                .position(|crumb| crumb.columns.contains(&column))
            {
                return Part::Crumb(index);
            }
        }
        Part::Panel
    }

    /// How many cells fit in `pixels`.
    pub fn columns(&self, pixels: u32) -> usize {
        pixels.checked_div(self.cell.width).unwrap_or(0) as usize
    }
}

/// A part of the path that the header shows, which goes to its folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crumb {
    /// Its cells, from the left of the text of the header.
    pub columns: Range<usize>,
    /// The length of the path of its folder, in bytes: up to the end of its
    /// root, with its `\`, or of its name.
    pub folder: usize,
}

/// What the header shows of the path of a folder: the cells of its text,
/// and its parts, from left to right; and whether This PC, on its left,
/// goes somewhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Header {
    pub cells: Vec<CellChar>,
    pub crumbs: Vec<Crumb>,
    /// Whether This PC goes there: not if the path is This PC.
    pub this_pc: bool,
    /// The generation of the table of clusters of the cells
    /// ([`text::clusters_generation`]): once it is emptied, the header has
    /// to be made again.
    pub generation: u32,
}

impl Header {
    /// What the header shows of `path`, a path of the explorer, in
    /// `columns` cells.
    pub fn new(path: &str, columns: usize) -> Self {
        let mut header = Self {
            this_pc: path != THIS_PC,
            generation: text::clusters_generation(),
            ..Self::default()
        };
        if path == THIS_PC {
            text::fit(this_pc_name(), columns, &mut header.cells);
            return header;
        }
        // The text of each part, as bytes of the path; the root keeps its
        // `\`, and the path of the folder of each part ends with its text.
        let root = path::root_len(path);
        let mut parts: Vec<Range<usize>> = Vec::new();
        if root > 0 {
            parts.push(0..root);
        }
        let mut start = root;
        for name in path[root..].split('\\') {
            if !name.is_empty() {
                parts.push(start..start + name.len());
            }
            start += name.len() + 1;
        }
        let Some(last) = parts.last().cloned() else {
            return header;
        };
        // The first part that it shows, and what goes before it.
        let ellipsis = "…\\";
        let (first, before) = if text::width(path) <= columns {
            (0, "")
        } else if let Some(first) = (1..parts.len()).find(|&first| {
            text::width(ellipsis) + text::width(&path[parts[first].start..]) <= columns
        }) {
            (first, ellipsis)
        } else {
            // Not even the last one: only that one, cut at its end.
            text::fit(&path[last.clone()], columns, &mut header.cells);
            header.crumbs.push(Crumb {
                columns: 0..header.cells.len(),
                folder: last.end,
            });
            return header;
        };
        header.cells.extend(text::cells(before));
        let from = parts[first].start;
        header.cells.extend(text::cells(&path[from..]));
        let offset = text::width(before);
        header.crumbs = parts[first..]
            .iter()
            .map(|part| Crumb {
                columns: offset + text::width(&path[from..part.start])
                    ..offset + text::width(&path[from..part.end]),
                folder: part.end,
            })
            .collect();
        header
    }
}

/// Which entries the rows show: the one at the top, and the ones after it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scroll {
    top: usize,
}

impl Scroll {
    /// The entry at the top.
    pub const fn top(self) -> usize {
        self.top
    }

    /// Shows the entries from the one at `top`, as far down as `rows`
    /// whole rows of `len` entries go: the last ones fill the rows. Returns
    /// whether it moved.
    pub fn set(&mut self, top: usize, rows: usize, len: usize) -> bool {
        let top = top.min(len.saturating_sub(rows));
        mem::replace(&mut self.top, top) != top
    }

    /// Moves `delta` rows down, or up if it is negative.
    pub fn by(&mut self, delta: isize, rows: usize, len: usize) -> bool {
        self.set(self.top.saturating_add_signed(delta), rows, len)
    }

    /// Moves as little as it takes for the entry at `index` to be in a
    /// whole row.
    pub fn reveal(&mut self, index: usize, rows: usize, len: usize) -> bool {
        let top = if index < self.top {
            index
        } else if rows > 0 && index >= self.top.saturating_add(rows) {
            index + 1 - rows
        } else {
            self.top
        };
        self.set(top, rows, len)
    }
}

/// `text` in lines of `columns` cells at most, as [`text::cells`] gives
/// them, broken at the spaces, and a word that does not fit in a line
/// wherever it has to, between two grapheme clusters, with a cluster at
/// least in each line; without the spaces where it breaks.
pub fn wrap(text: &str, columns: usize) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = text.trim_matches(' ');
    while !rest.is_empty() {
        let mut width = 0;
        let mut end = rest.len();
        let mut space = None;
        for (at, cluster) in rest.grapheme_indices(true) {
            let cells = text::width(cluster);
            if width + cells > columns {
                end = at;
                break;
            }
            if cluster == " " {
                space = Some(at);
            }
            width += cells;
        }
        if end == rest.len() {
            lines.push(rest);
            break;
        }
        let cut = if rest[end..].starts_with(' ') {
            end
        } else {
            match space {
                Some(space) if space > 0 => space,
                // The first cluster, at least.
                _ => end.max(rest.graphemes(true).next().map_or(1, str::len)),
            }
        };
        lines.push(rest[..cut].trim_end_matches(' '));
        rest = rest[cut..].trim_start_matches(' ');
    }
    lines
}

#[cfg(test)]
mod tests;
