//! The cells of each grapheme cluster that the program writes, as ConPTY
//! measures them in its mode of graphemes (ADR 0052): `alacritty_terminal`
//! measures each character on its own, with `unicode-width`, and puts the
//! ones without width on the cell before.
//!
//! As the console of ConPTY (Windows Terminal, `src/buffer/out/Row.cpp`,
//! `_replaceTextUnicode`), a character joins the cluster of the cell before
//! the cursor, in the same row, if the rules of [`crate::grapheme`] join
//! them: it goes to the characters without width of that cell, and if the
//! cluster grows to two cells, the cluster is written again from its cell,
//! as a wide character. Otherwise it starts a cluster, which takes the
//! cells that ConPTY gives it, also when `alacritty_terminal` would give it
//! others. And as the console writes the text, a run of printable
//! characters at a time ([`Run`]), the ASCII at the start of a run, or of
//! its part in a row, does not look at the cell before.

use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Point};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Term, TermMode};
use alacritty_terminal::vte::ansi::{CharsetIndex, Handler};
use unicode_width::UnicodeWidthChar;

use super::Listener;
use crate::grapheme::{self, Cluster};
use crate::text::MAX_CLUSTER;

/// Characters that `alacritty_terminal` measures as one cell and as two,
/// written in place of one that it would measure otherwise than ConPTY, and
/// replaced by it once written. Not ASCII, which a character set such as
/// the DEC special graphics changes.
const NARROW: char = '\u{c0}';
const WIDE: char = '\u{3000}';

/// DELETE, which ConPTY drops, without a cell, and which ends the run where
/// it comes.
const DELETE: char = '\u{7f}';

/// The run of printable characters that the output is writing, as Windows
/// Terminal writes them in its rows (`AdaptDispatch::_WriteToBuffer`): any
/// other action of the output, and each read, ends it.
#[derive(Debug, Default)]
pub(super) struct Run {
    /// A run goes on: the last action was a character.
    on: bool,
    /// The characters of the run in this row are ASCII: ConPTY writes them
    /// the quick way (`ROW::ReplaceText`), without looking at the cell
    /// before them, and when they fill the row, the run goes on in the next
    /// one.
    ascii: bool,
    /// The character set that maps the characters, which
    /// `alacritty_terminal` keeps to itself.
    charset: CharsetIndex,
}

impl Run {
    /// Ends the run, at an action that is not a character.
    #[inline]
    pub(super) fn end(&mut self) {
        self.on = false;
    }

    /// The character set that maps the characters from now on.
    pub(super) fn set_charset(&mut self, charset: CharsetIndex) {
        self.charset = charset;
    }
}

/// Writes `c` at the cursor, as the console of ConPTY does, in `run`.
#[inline]
pub(super) fn write(term: &mut Term<Listener>, run: &mut Run, c: char) {
    if c == DELETE {
        run.end();
        return;
    }
    let c = term.grid().cursor.charsets[run.charset].map(c);
    let ascii = matches!(c, ' '..='~');
    let pending = term.grid().cursor.input_needs_wrap;
    // A run starts, or goes on in the next row after its ASCII filled this
    // one: its first ASCII characters there go the quick way.
    let starts = !run.on || (pending && run.ascii);
    if starts {
        run.on = true;
        run.ascii = true;
    }
    if run.ascii && ascii {
        // One cell, in ConPTY and in `alacritty_terminal`.
        Handler::input(term, c);
        return;
    }
    run.ascii = false;
    if starts && pending {
        // A run that starts after the last column goes to the next row,
        // where nothing joins.
        put(term, c, Cluster::new(c).cells());
        return;
    }
    // Most characters only join a cluster that ends in a prepended
    // character, and such a cluster starts with one.
    let alone = (ascii || grapheme::joins_only_prepended(c)) && !after_prepended(term);
    if alone || !join(term, c) {
        // After the last column, the run goes on in the next row, its ASCII
        // the quick way again.
        run.ascii = pending && ascii;
        put(term, c, Cluster::new(c).cells());
    }
}

/// Where the cell is whose cluster the character at the cursor may join:
/// the one before the cursor, in the same row, or the left half of a wide
/// character before its right half.
///
/// After the last column, the cursor stays on the last cell, and that is
/// the cell before the next character of the run: ConPTY measures a cluster
/// whole before it writes it, so a character of the same run joins the
/// cluster of the last column. [`write`] sends to the next row one that
/// starts a run, or that comes after ASCII that filled the row, as ConPTY.
#[inline]
fn before_cursor(grid: &Grid<Cell>) -> Option<Point> {
    let cursor = grid.cursor.point;
    let mut column = if grid.cursor.input_needs_wrap {
        cursor.column.0
    } else {
        cursor.column.0.checked_sub(1)?
    };
    let row = &grid[cursor.line];
    if column > 0
        && row[Column(column)].flags.contains(Flags::WIDE_CHAR_SPACER)
        && row[Column(column - 1)].flags.contains(Flags::WIDE_CHAR)
    {
        column -= 1;
    }
    Some(Point::new(cursor.line, Column(column)))
}

/// Whether the cluster of the cell [`before_cursor`] starts with a
/// prepended character, such as U+0600: only such a cluster can end in
/// one, as a prepended character only joins another one.
#[inline]
fn after_prepended(term: &Term<Listener>) -> bool {
    let grid = term.grid();
    before_cursor(grid).is_some_and(|point| {
        let c = grid[point].c;
        !c.is_ascii() && grapheme::is_prepended(c)
    })
}

/// Adds `c` to the cluster of the cell [`before_cursor`], if the rules
/// join them, and moves the cursor after the cluster. Returns whether they
/// do.
fn join(term: &mut Term<Listener>, c: char) -> bool {
    let grid = term.grid();
    let Some(start) = before_cursor(grid) else {
        return false;
    };
    let cell = &grid[start];
    // A tab is blank in the console.
    let base = if cell.c == '\t' { ' ' } else { cell.c };
    let mut cluster = Cluster::new(base);
    let joined = cell.zerowidth().unwrap_or_default();
    for &before in joined {
        cluster.add(before);
    }
    if !cluster.push(c) {
        return false;
    }
    let wide = cell.flags.contains(Flags::WIDE_CHAR);
    let replaced = replaces_last(base, joined, c);
    if cluster.cells() == 2 && !wide {
        widen(term, start, replaced, c);
    } else {
        let target = &mut term.grid_mut()[start];
        if replaced {
            let mut kept = target.zerowidth().unwrap_or_default().to_vec();
            kept.pop();
            kept.push(c);
            set_joined(target, &kept);
        } else {
            target.push_zerowidth(c);
        }
        let cells = usize::from(cluster.cells());
        place_after(term, start, cells);
    }
    true
}

/// Whether `c`, which joins the cluster of a cell, takes the place of the
/// last one of `joined`, the characters that the cell keeps after its
/// `base`.
///
/// Up to the limit, a cell keeps all of them. Past it, only the ones that
/// make a narrow cluster wider, two at most, as the second one makes it
/// wide, and the last one, which takes the place of the one before it if
/// that one did not make the cluster wider, unless both are regional
/// indicators, a pair: so the cluster, measured again from its cell as the
/// next character comes, has the width that ConPTY gives it, and joins it
/// as ConPTY, which looks at the character before it, and, after a pair of
/// regional indicators, at the state of its rules.
fn replaces_last(base: char, joined: &[char], c: char) -> bool {
    let Some((&last, before)) = joined.split_last() else {
        return false;
    };
    if before.len() < MAX_CLUSTER - 1
        || (grapheme::is_regional_indicator(last) && grapheme::is_regional_indicator(c))
    {
        return false;
    }
    let mut cluster = Cluster::new(base);
    for &c in before {
        cluster.add(c);
    }
    cluster.cells() == 2 || !grapheme::adds_width(last)
}

/// Puts `joined` as the characters of `cell` after its first one, which
/// keeps its colour of the underlines and its hyperlink.
fn set_joined(cell: &mut Cell, joined: &[char]) {
    let (underline, hyperlink) = (cell.underline_color(), cell.hyperlink());
    cell.extra = None;
    for &c in joined {
        cell.push_zerowidth(c);
    }
    cell.set_underline_color(underline);
    cell.set_hyperlink(hyperlink);
}

/// Writes the cluster of one cell at `start` again, as a wide character,
/// with `c` added to it, in the place of its last character if `replaced`
/// ([`replaces_last`]): it takes two cells from there, or goes to the next
/// row if it does not fit at the end of this one, as any wide character.
///
/// Both cells take the colours and the styles of the cluster, which a
/// character that joins it does not change, as when it does not make it
/// wider; Windows Terminal draws it with them too, those of its first
/// column.
fn widen(term: &mut Term<Listener>, start: Point, replaced: bool, c: char) {
    let cell = term.grid()[start].clone();
    let insert = term.mode().contains(TermMode::INSERT);
    let grid = term.grid_mut();
    grid.cursor.point = start;
    grid.cursor.input_needs_wrap = false;
    // In insert mode, the wide character moves what follows two cells to
    // the right: without the cell that it replaces, one.
    if insert {
        Handler::delete_chars(term, 1);
    }
    // Written with the template of the cursor, as any wide character, so
    // that what writing it clears, as a row that scrolls in, takes the
    // colours of now.
    let Some(at) = put_in_place_of(term, cell.c, WIDE) else {
        return;
    };
    let grid = term.grid_mut();
    restyle(&mut grid[Point::new(at.line, at.column + 1)], &cell);
    let target = &mut grid[at];
    restyle(target, &cell);
    let joined = cell.zerowidth().unwrap_or_default();
    for &before in &joined[..joined.len() - usize::from(replaced)] {
        target.push_zerowidth(before);
    }
    target.push_zerowidth(c);
}

/// Gives `target` the colours, the styles, the colour of the underlines and
/// the hyperlink of `cell`, and keeps its place: whether it is wide or the
/// spacer of a wide one, and whether its row wraps.
fn restyle(target: &mut Cell, cell: &Cell) {
    let place = Flags::WIDE_CHAR
        | Flags::WIDE_CHAR_SPACER
        | Flags::LEADING_WIDE_CHAR_SPACER
        | Flags::WRAPLINE;
    target.fg = cell.fg;
    target.bg = cell.bg;
    target.flags = (target.flags & place) | cell.flags.difference(place);
    target.set_underline_color(cell.underline_color());
    target.set_hyperlink(cell.hyperlink());
}

/// Moves the cursor after the cluster of `cells` cells that starts at
/// `start`, as ConPTY: after the last column, it stays there, and the next
/// character goes to the next row.
fn place_after(term: &mut Term<Listener>, start: Point, cells: usize) {
    let columns = term.columns();
    let grid = term.grid_mut();
    let end = start.column.0 + cells;
    if end < columns {
        grid.cursor.point = Point::new(start.line, Column(end));
        grid.cursor.input_needs_wrap = false;
    } else {
        grid.cursor.point = Point::new(start.line, Column(columns - 1));
        grid.cursor.input_needs_wrap = true;
    }
}

/// Writes `c` as a cluster of `cells` cells.
fn put(term: &mut Term<Listener>, c: char, cells: u8) {
    if c.width() == Some(usize::from(cells)) {
        Handler::input(term, c);
    } else {
        let stand_in = if cells == 2 { WIDE } else { NARROW };
        put_in_place_of(term, c, stand_in);
    }
}

/// Writes `stand_in` at the cursor, as `alacritty_terminal` writes any
/// character, and puts `c` in its cell. Returns where, unless it was not
/// written: a wide character at the end of a row, without autowrap.
fn put_in_place_of(term: &mut Term<Listener>, c: char, stand_in: char) -> Option<Point> {
    Handler::input(term, stand_in);
    let cells = stand_in.width().unwrap_or(1);
    let grid = term.grid_mut();
    let cursor = grid.cursor.point;
    // After the last column, the cursor stays on the last cell of the
    // character.
    let back = if grid.cursor.input_needs_wrap {
        cells - 1
    } else {
        cells
    };
    let at = Point::new(cursor.line, Column(cursor.column.0.checked_sub(back)?));
    let cell = &mut grid[at];
    if cell.c != stand_in {
        return None;
    }
    cell.c = c;
    Some(at)
}
