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
/// How far the highlight of a part of the path, or of This PC, goes beyond
/// its text or its icon on its sides, and how far it stays from the top and
/// the bottom of the header.
const CRUMB_SIDE: u32 = 2;
const CRUMB_GAP: u32 = 3;

/// How the header calls This PC ([`THIS_PC`]), as Windows does.
pub const THIS_PC_NAME: &str = "This PC";

/// What is under a point of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The icon of This PC, on the left of the header, which goes there.
    ThisPc,
    /// The part of the path at this index of the crumbs of the header.
    Crumb(usize),
    /// The row of the entry at this index, among the ones that the explorer
    /// shows.
    Entry(usize),
    /// The strip of the scroll bar.
    Strip,
    /// The rest of the panel: its border, the lines, the header outside This
    /// PC and the parts of the path, the row of the filter, the rows without
    /// entries, and the note at its bottom.
    Panel,
    /// The window outside the panel.
    Outside,
}

/// Where each part of the panel goes, in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// What it was made from: the part of the window below the tab bar, the
    /// scale, the width of the strip, whether it has the row of the filter,
    /// and how many lines the note has.
    area: Rect,
    dpi: u32,
    strip_width: u32,
    filtering: bool,
    note_lines: usize,
    /// The sizes above, in pixels at the scale of the window.
    row: u32,
    padding: u32,
    icon: u32,
    icon_gap: u32,
    crumb_side: u32,
    crumb_gap: u32,
    note_gap: u32,
    /// The cells of the text.
    cell: Size,
    panel: Rect,
    border: Rect,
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
    /// without the row of the filter, nor a note.
    pub fn new(area: Rect, dpi: u32, cell: Size, strip: u32) -> Self {
        Self::build(area, dpi, cell, strip, false, 0)
    }

    /// The same panel, with the row of the filter if `filtering`, or
    /// without it.
    pub fn with_filter(&self, filtering: bool) -> Self {
        Self::build(
            self.area,
            self.dpi,
            self.cell,
            self.strip_width,
            filtering,
            self.note_lines,
        )
    }

    /// The same panel, with a note of `lines` lines at its bottom, below the
    /// rows, or without one if they are 0: why it cannot do what the user
    /// asked (subphase 5.5).
    pub fn with_note(&self, lines: usize) -> Self {
        Self::build(
            self.area,
            self.dpi,
            self.cell,
            self.strip_width,
            self.filtering,
            lines,
        )
    }

    fn build(
        area: Rect,
        dpi: u32,
        cell: Size,
        strip: u32,
        filtering: bool,
        note_lines: usize,
    ) -> Self {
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
        let header_bottom = below(panel.top, size(HEADER));
        let line_bottom = below(header_bottom, size(LINE));
        let (filter_bottom, filter_line_bottom) = if filtering {
            let filter_bottom = below(line_bottom, size(FILTER));
            (filter_bottom, below(filter_bottom, size(LINE)))
        } else {
            (line_bottom, line_bottom)
        };
        let strip_left = inside.saturating_sub(coord(strip.into())).max(panel.left);
        // The note takes its lines and its gaps from the bottom, and the line
        // above it, but never the room of the filter.
        let (note_top, note_line_top) = if note_lines == 0 {
            (panel.bottom, panel.bottom)
        } else {
            let lines = u32::try_from(note_lines).unwrap_or(u32::MAX);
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
        let header = Rect::new(panel.left, panel.top, inside, header_bottom);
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
            filtering,
            note_lines,
            row: size(ROW),
            padding: size(PADDING),
            icon,
            icon_gap: size(ICON_GAP),
            crumb_side: size(CRUMB_SIDE),
            crumb_gap: size(CRUMB_GAP),
            note_gap: size(NOTE_GAP),
            cell,
            panel,
            border: Rect::new(inside, panel.top, panel.right, panel.bottom),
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
        self.filtering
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
        self.note_lines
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
        let top = i64::from(self.list.top) + place as i64 * i64::from(self.row);
        let top = i32::try_from(top).unwrap_or(i32::MAX);
        Rect::new(
            self.list.left,
            top,
            self.list.right,
            top.saturating_add(coord(self.row.into())),
        )
    }

    /// The icon of the row `place`: a square, in the middle of its height.
    pub fn icon(&self, place: usize) -> Rect {
        let row = self.row(place);
        let left = row.left.saturating_add(coord(self.padding.into()));
        let top = row
            .top
            .saturating_add(coord((self.row.saturating_sub(self.icon) / 2).into()));
        Rect::at(Point::new(left, top), Size::new(self.icon, self.icon))
    }

    /// The room of the name of the row `place`, as high as the row.
    pub fn name(&self, place: usize) -> Rect {
        let row = self.row(place);
        let left = self
            .icon(place)
            .right
            .saturating_add(coord(self.icon_gap.into()));
        let right = row
            .right
            .saturating_sub(coord(self.padding.into()))
            .max(left);
        Rect::new(left, row.top, right, row.bottom)
    }

    /// How many cells the room of a name has.
    pub fn name_columns(&self) -> usize {
        self.columns(self.name(0).width())
    }

    /// The room of the text of the header: after This PC, and inside its
    /// right side.
    pub fn header_text(&self) -> Rect {
        let left = self
            .this_pc
            .right
            .saturating_add(coord(self.icon_gap.into()));
        let right = self
            .header
            .right
            .saturating_sub(coord(self.padding.into()))
            .max(left);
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

    /// What is at `at`, with `header` in the header and the rows showing
    /// `len` entries from the one at `top`.
    pub fn part_at(&self, at: Point, header: &Header, top: usize, len: usize) -> Part {
        if !self.panel.contains_point(at) {
            return Part::Outside;
        }
        if self.strip.contains_point(at) {
            return Part::Strip;
        }
        if self.list.contains_point(at) {
            let place = (at.y - self.list.top) as u32 / self.row;
            let index = top.saturating_add(place as usize);
            return if index < len {
                Part::Entry(index)
            } else {
                Part::Panel
            };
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

    fn columns(&self, pixels: u32) -> usize {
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
            text::fit(THIS_PC_NAME, columns, &mut header.cells);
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
