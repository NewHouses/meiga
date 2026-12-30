//! The rows of the screen that moved between two copies of the terminal, as
//! when the text scrolls: the renderer moves them, instead of drawing them
//! again (ADR 0060).
//!
//! They are found by their cells, and not by what the program wrote, so they
//! are the same when the output scrolls the screen, when a program such as an
//! editor scrolls a part of it or writes all its rows again some rows higher,
//! and when the user moves the view of the history.

use std::ops::Range;

use super::screen::{Cell, Columns, Cursor, CursorShape};
use crate::text::CellChar;

/// The fewest rows with text that have to move together: moving one costs as
/// much as drawing it.
const MIN_ROWS: usize = 2;

/// The fewest rows that a copy has to have to look for the ones that moved.
/// With fewer, as when a program writes in a row and leaves the cursor in
/// another one, there is little to save, and all the cells of the screen are
/// kept to compare them.
pub(super) const MIN_COPIED: usize = 4;

/// The rows of a screen that moved, all of them as many rows up, or down.
#[derive(Clone, Debug, Default)]
pub struct Moves {
    /// How many rows up the text went, or down if it is negative.
    up: i32,
    /// For each row, the one whose cells it has now: itself, if it did not
    /// change, or the one that moved to it; and none if they are new.
    origins: Vec<Option<u16>>,
    /// The columns to draw of each row, once they have moved.
    stale: Vec<Columns>,
    /// The rows that changed, from the first one to the last one, and the
    /// columns of all of them that did.
    rows: Range<u16>,
    columns: Columns,
    /// How many rows moved.
    moved: usize,
    /// The hashes of the rows, reused at every copy.
    hashes: [Vec<u64>; 2],
    votes: Vec<u16>,
}

/// The part of the screen that scrolled, as a window can scroll it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scrolled {
    pub rows: Range<u16>,
    pub columns: Columns,
    /// How many rows up, or down if it is negative.
    pub up: i32,
}

impl Moves {
    pub(super) const fn new() -> Self {
        Self {
            up: 0,
            origins: Vec::new(),
            stale: Vec::new(),
            rows: 0..0,
            columns: Columns::new(0, 0),
            moved: 0,
            hashes: [const { Vec::new() }; 2],
            votes: Vec::new(),
        }
    }

    /// How many rows up the text went, or down if it is negative: the cells
    /// of a row that moved were in the row that many rows below it.
    pub const fn up(&self) -> i32 {
        self.up
    }

    /// For each row of the screen, the one whose cells it has now: itself,
    /// if it did not change, or the one that moved to it. Each one is there
    /// once at most; the rows whose cells are new have none.
    pub fn origins(&self) -> &[Option<u16>] {
        &self.origins
    }

    /// What to draw once the rows have moved, with its columns: the rows
    /// whose cells are new, whole, and the cells where the cursor was, which
    /// moved with their row, and where it is.
    pub fn stale(&self) -> impl Iterator<Item = (u16, Columns)> + '_ {
        (0..)
            .zip(&self.stale)
            .filter(|(_, columns)| !columns.is_empty())
            .map(|(row, &columns)| (row, columns))
    }

    /// What a window that shows the screen of before can scroll, if it is
    /// worth it: the rows from the first one that changed to the last one.
    /// After it, some of them are still to be shown
    /// ([`Screen::unscrolled`](super::Screen::unscrolled)).
    pub fn scrolled(&self) -> Option<Scrolled> {
        // Scrolling the window moves all the rows, also the ones that have to
        // be shown again after it: with fewer than half of them in their
        // place, showing all of them at once costs less.
        (2 * self.moved >= self.rows.len()).then(|| Scrolled {
            rows: self.rows.clone(),
            columns: self.columns,
            up: self.up,
        })
    }

    /// The columns of `row` that a window that scrolled as
    /// [`Moves::scrolled`] says does not show yet, if `changed` are the ones
    /// that changed.
    pub(super) fn unscrolled(&self, row: u16, changed: Columns) -> Columns {
        if !self.rows.contains(&row) {
            return changed;
        }
        let row = usize::from(row);
        let came = self.origins[row].is_some_and(|from| {
            // Neither is beyond the rows of a screen.
            i32::from(from) - row as i32 == self.up
        });
        if came {
            self.stale[row]
        } else {
            // The window scrolled its cells away, or others over them.
            changed.union(self.columns)
        }
    }

    /// The columns of `row` have to be drawn, once the rows have moved.
    pub(super) fn mark(&mut self, row: u16, columns: Columns) {
        if let Some(stale) = self.stale.get_mut(usize::from(row)) {
            *stale = stale.union(columns);
        }
    }

    /// Finds the rows that moved from `before` to `now`, two screens of rows
    /// of `columns` cells, among the ones that changed, `changed`: the ones
    /// that have the cells that another one had, as many rows up as most of
    /// them. `cursor` is the one of `before`, whose cells were drawn with it.
    ///
    /// Returns whether it found enough of them.
    pub(super) fn find(
        &mut self,
        before: &[Cell],
        now: &[Cell],
        columns: u16,
        changed: &[Columns],
        cursor: Cursor,
    ) -> bool {
        self.moved = 0;
        let has_changed = |row: usize| changed.get(row).is_some_and(|c| !c.is_empty());
        if (0..changed.len()).filter(|&row| has_changed(row)).count() < MIN_ROWS {
            return false;
        }
        let width = usize::from(columns);
        let row_of = |cells: &'_ [Cell], row: usize| -> Range<usize> {
            let start = row * width;
            debug_assert!(start + width <= cells.len());
            start..start + width
        };

        // Each pair of rows with the same text votes for how far it is: most
        // of the ones that moved agree, and a row that is repeated in the
        // text votes for some other places too.
        let blank = hash(&[]);
        for (hashes, cells) in self.hashes.iter_mut().zip([before, now]) {
            hashes.clear();
            hashes.extend((0..changed.len()).map(|row| {
                if has_changed(row) {
                    hash(&cells[row_of(cells, row)])
                } else {
                    blank
                }
            }));
        }
        let [old, new] = &self.hashes;
        self.votes.clear();
        self.votes.resize(2 * changed.len(), 0);
        for (row, new) in new.iter().enumerate().filter(|&(_, &new)| new != blank) {
            for (from, _) in old.iter().enumerate().filter(|&(_, old)| old == new) {
                self.votes[changed.len() + from - row] += 1;
            }
        }
        // As few rows as possible, if two of them have as many votes. The
        // rows that did not move changed: nothing voted for 0, but rows with
        // the same text and other colours.
        let far = |place: usize| place.abs_diff(changed.len());
        let best = (0..self.votes.len())
            .filter(|&place| place != changed.len())
            .max_by_key(|&place| (self.votes[place], usize::MAX - far(place)));
        let Some(best) = best.filter(|&best| usize::from(self.votes[best]) >= MIN_ROWS) else {
            return false;
        };
        // A screen has fewer rows than u16::MAX.
        self.up = best as i32 - changed.len() as i32;

        // The cells decide: the hash was only of the text.
        self.origins.clear();
        self.stale.clear();
        let mut text = 0;
        for row in 0..changed.len() {
            let from = usize::try_from(row as i32 + self.up).unwrap_or(usize::MAX);
            let origin = if !has_changed(row) {
                Some(row)
            } else if has_changed(from) && before[row_of(before, from)] == now[row_of(now, row)] {
                self.moved += 1;
                text += usize::from(self.hashes[1][row] != blank);
                Some(from)
            } else {
                None
            };
            self.origins.push(origin.map(|row| row as u16));
            self.stale.push(match origin {
                Some(from) if from != row && from == usize::from(cursor.row) => {
                    cursor_cells(cursor, columns)
                }
                Some(_) => Columns::default(),
                None => Columns::new(0, columns),
            });
        }
        if text < MIN_ROWS {
            return false;
        }
        // Some row changed.
        let first = (0..changed.len()).find(|&row| has_changed(row));
        let last = (0..changed.len()).rfind(|&row| has_changed(row));
        self.rows = first.unwrap_or_default() as u16..last.unwrap_or_default() as u16 + 1;
        self.columns = changed
            .iter()
            .fold(Columns::default(), |all, &columns| all.union(columns));
        true
    }
}

/// The columns of the cells that `cursor` is drawn over, if it is, in rows of
/// `columns`: two, in case it is over a wide character.
pub(super) fn cursor_cells(cursor: Cursor, columns: u16) -> Columns {
    if cursor.shape == CursorShape::Hidden {
        return Columns::default();
    }
    Columns::new(cursor.column, cursor.column.saturating_add(2).min(columns))
}

/// The hash of the text of a row, without the blank cells at its end: a
/// multiplication for each cell, as in the Fx hash of the Rust compiler. It
/// is not safe against text that somebody chooses, and does not need it: the
/// rows with the same hash are compared before they are moved.
fn hash(cells: &[Cell]) -> u64 {
    let end = cells
        .iter()
        .rposition(|cell| cell.char != CellChar::Blank)
        .map_or(0, |last| last + 1);
    cells[..end].iter().fold(end as u64, |hash, cell| {
        let char = match cell.char {
            CellChar::Blank => 0,
            CellChar::Narrow(grapheme) => 1 << 32 | u64::from(grapheme.id()),
            CellChar::WideLeft(grapheme) => 2 << 32 | u64::from(grapheme.id()),
            CellChar::WideRight(grapheme) => 3 << 32 | u64::from(grapheme.id()),
        };
        (hash.rotate_left(5) ^ char).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Rgb;
    use crate::geometry::GridSize;
    use crate::term::{Color, Screen, Scroll, Terminal};

    /// A screen of the lines of `text`, of `columns` cells.
    fn cells(text: &str, columns: usize) -> Vec<Cell> {
        text.lines()
            .flat_map(|line| {
                let mut chars = crate::text::cells(line);
                (0..columns).map(move |_| Cell {
                    char: chars.next().unwrap_or_default(),
                    ..Cell::default()
                })
            })
            .collect()
    }

    const CURSOR: Cursor = Cursor {
        row: 0,
        column: 0,
        shape: CursorShape::Hidden,
        blinking: false,
    };

    /// The rows that moved from `before` to `now`, of 8 columns.
    fn find(before: &str, now: &str, cursor: Cursor) -> Option<Moves> {
        let (before, now) = (cells(before, 8), cells(now, 8));
        let changed: Vec<Columns> = before
            .chunks(8)
            .zip(now.chunks(8))
            .map(|(before, now)| {
                let differs = |&column: &usize| before[column] != now[column];
                let first = (0..8).find(differs);
                let last = (0..8).rfind(differs);
                match (first, last) {
                    (Some(first), Some(last)) => Columns::new(first as u16, last as u16 + 1),
                    _ => Columns::default(),
                }
            })
            .collect();
        let mut moves = Moves::new();
        moves
            .find(&before, &now, 8, &changed, cursor)
            .then_some(moves)
    }

    const ALL: Columns = Columns::new(0, 8);

    #[test]
    fn the_text_that_scrolls_moves_and_its_last_row_is_new() {
        let moves = find("one\ntwo\nthree\nfour", "two\nthree\nfour\nfive", CURSOR).unwrap();
        assert_eq!(moves.up(), 1);
        assert_eq!(moves.origins(), [Some(1), Some(2), Some(3), None]);
        assert_eq!(moves.stale().collect::<Vec<_>>(), [(3, ALL)]);
        // The window scrolls the columns that change, and shows the new row.
        let scrolled = moves.scrolled().unwrap();
        assert_eq!((scrolled.rows, scrolled.up), (0..4, 1));
        assert_eq!(scrolled.columns, Columns::new(0, 5));
        let whole = Columns::new(0, 5);
        let left: Vec<_> = (0..4).map(|row| moves.unscrolled(row, whole)).collect();
        assert_eq!(
            left,
            [
                Columns::default(),
                Columns::default(),
                Columns::default(),
                whole
            ]
        );
    }

    #[test]
    fn the_text_that_goes_down_moves_too() {
        // Two rows, as with the view of the history, of the same length.
        let moves = find("c1\nd2\ne3\nf4", "a5\nb6\nc1\nd2", CURSOR).unwrap();
        assert_eq!(moves.up(), -2);
        assert_eq!(moves.origins(), [None, None, Some(0), Some(1)]);
        assert_eq!(moves.scrolled().unwrap().up, -2);
    }

    #[test]
    fn the_rows_that_do_not_change_stay_where_they_are() {
        // The text of a program over its last rows, which stay, with a blank
        // row between them.
        let moves = find(
            "title\none\ntwo\nthree\n\n> input\nstatus",
            "title\ntwo\nthree\nfour\n\n> input\nstatus",
            CURSOR,
        )
        .unwrap();
        assert_eq!(
            moves.origins(),
            [Some(0), Some(2), Some(3), None, Some(4), Some(5), Some(6)]
        );
        assert_eq!(moves.stale().collect::<Vec<_>>(), [(3, ALL)]);
        assert_eq!(moves.scrolled().unwrap().rows, 1..4);
        // Out of the rows that scrolled, only what changed since then.
        assert_eq!(moves.unscrolled(5, Columns::default()), Columns::default());
        let cursor = Columns::new(2, 4);
        assert_eq!(moves.unscrolled(5, cursor), cursor);
    }

    #[test]
    fn a_blank_row_among_the_ones_that_scroll_has_to_be_shown_again() {
        // The third row is blank before and now: it does not change, but the
        // window scrolls the text of the fourth one over it.
        let moves = find("a\nb\n\nd\n\nf\ng", "b\n\n\n\nf\ng\nh", CURSOR);
        let moves = moves.unwrap();
        assert_eq!(moves.up(), 1);
        assert_eq!(moves.origins()[2], Some(2));
        let whole = Columns::new(0, 1);
        assert_eq!(moves.unscrolled(2, Columns::default()), whole);
        // And so has one that changed, but does not come from that far: the
        // fourth one is blank now, and the fifth one was too.
        assert_eq!(moves.origins()[3], Some(4));
        assert_eq!(moves.unscrolled(3, whole), Columns::default());
    }

    #[test]
    fn the_cursor_of_before_goes_with_its_row() {
        let cursor = Cursor {
            row: 2,
            column: 5,
            shape: CursorShape::Block,
            blinking: true,
        };
        let moves = find("one\ntwo\nthree\nfour", "two\nthree\nfour\nfive", cursor).unwrap();
        assert_eq!(
            moves.stale().collect::<Vec<_>>(),
            [(1, Columns::new(5, 7)), (3, ALL)]
        );
        assert_eq!(moves.unscrolled(1, Columns::new(0, 5)), Columns::new(5, 7));
        // At the end of the row, it has one cell; and none if it is hidden.
        let last = Cursor {
            column: 7,
            ..cursor
        };
        let moves = find("one\ntwo\nthree\nfour", "two\nthree\nfour\nfive", last).unwrap();
        assert_eq!(moves.stale().next(), Some((1, Columns::new(7, 8))));
        // A row that stays keeps its cursor: only its changes say if it goes.
        let first = Cursor { row: 0, ..cursor };
        let moves = find("top\none\ntwo\nthree", "top\ntwo\nthree\nfour", first).unwrap();
        assert_eq!(moves.stale().collect::<Vec<_>>(), [(3, ALL)]);
    }

    #[test]
    fn without_two_rows_of_text_that_move_together_there_are_none() {
        assert!(find("one\ntwo\nthree", "one\ntwo\nthree", CURSOR).is_none());
        assert!(find("one\ntwo\nthree", "one\ntwo\nfour", CURSOR).is_none());
        assert!(find("one\ntwo\nthree", "four\nfive\nsix", CURSOR).is_none());
        // One row of text, and the blank ones above and below it.
        assert!(find("a\n\nb\n\nc", "\nb\n\nd\ne", CURSOR).is_none());
        // Two rows, each to its own place.
        assert!(find("one\ntwo\n\n\n", "\n\none\n\ntwo", CURSOR).is_none());
    }

    #[test]
    fn the_nearest_of_two_places_wins() {
        // The text repeats every three rows: its two rows can have gone up
        // one or four.
        let moves = find("a\nb\nc\na\nb\nc", "b\nc\n1\n2\n3\n4", CURSOR).unwrap();
        assert_eq!(moves.up(), 1);
        assert_eq!(moves.origins()[..2], [Some(1), Some(2)]);
        // Down, two or five.
        let moves = find("a\nb\nc\na\nb\nc", "1\n2\n3\n4\n5\na", CURSOR);
        assert!(moves.is_none());
        let moves = find("b\nc\na\nb\nc\na\nx", "1\n2\n3\n4\n5\nb\nc", CURSOR).unwrap();
        assert_eq!(moves.up(), -2);
    }

    #[test]
    fn a_window_does_not_scroll_for_a_few_rows() {
        // Three of nine rows moved: showing all of them costs less.
        let moves = find(
            "a\nb\nc\nd\ne\nf\ng\nh\ni",
            "b\nc\nd\n1\n2\n3\n4\n5\n6",
            CURSOR,
        )
        .unwrap();
        assert_eq!(moves.origins().iter().flatten().count(), 3);
        assert_eq!(moves.scrolled(), None);
    }

    #[test]
    fn rows_with_the_same_text_and_other_colours_do_not_move() {
        let before = cells("one\ntwo\nthree", 8);
        let mut now = cells("two\nthree\nfour", 8);
        let changed = [ALL; 3];
        let mut moves = Moves::new();
        assert!(moves.find(&before, &now, 8, &changed, CURSOR));
        now[8].fg = Color::Rgb(Rgb::new(1, 2, 3));
        assert!(!moves.find(&before, &now, 8, &changed, CURSOR));
        // Of three rows, the other two move.
        let before = cells("one\ntwo\nthree\nfour", 8);
        let mut now = cells("two\nthree\nfour\nfive", 8);
        now[8].fg = Color::Rgb(Rgb::new(1, 2, 3));
        assert!(moves.find(&before, &now, 8, &[ALL; 4], CURSOR));
        assert_eq!(moves.origins(), [Some(1), None, Some(3), None]);
        assert_eq!(
            moves.stale().map(|(row, _)| row).collect::<Vec<_>>(),
            [1, 3]
        );
    }

    /// A cell as it is drawn: with the cursor over it, or without it.
    type Drawn = (Cell, Option<CursorShape>);

    fn drawn(screen: &Screen, row: u16, column: usize) -> Drawn {
        let cursor = screen.cursor();
        let cells = screen.row(row);
        let at = usize::from(cursor.column);
        let wide = matches!(cells.get(at).map(|c| c.char), Some(CellChar::WideLeft(_)));
        let under = row == cursor.row && (column == at || (wide && column == at + 1));
        let shape = (under && cursor.shape != CursorShape::Hidden).then_some(cursor.shape);
        (cells[column], shape)
    }

    /// A renderer of cells, instead of pixels: its memory, in which each row
    /// of the screen is where `rows` says, and its window.
    #[derive(Default)]
    struct Renderer {
        memory: Vec<Vec<Drawn>>,
        rows: Vec<usize>,
        window: Vec<Vec<Drawn>>,
        moved: usize,
        scrolled: usize,
    }

    impl Renderer {
        /// Draws and shows the changes of `screen`, moving the rows that
        /// moved, and checks that all of it is as when all of it is drawn.
        fn frame(&mut self, screen: &mut Screen, what: &str) {
            let size = screen.size();
            let columns = usize::from(size.columns);
            if screen.all_changed() {
                let blank = vec![(Cell::default(), None); columns];
                self.memory = vec![blank.clone(); usize::from(size.rows)];
                self.window = self.memory.clone();
                self.rows = (0..usize::from(size.rows)).collect();
            }
            let mut shown: Vec<_> = screen.changes().collect();
            let mut stale = shown.clone();
            if let Some(moves) = screen.moves() {
                self.moved += 1;
                stale = moves.stale().collect();
                let before = self.rows.clone();
                let taken: Vec<_> = moves.origins().iter().flatten().collect();
                let mut free = (0..size.rows).filter(|row| !taken.contains(&row));
                for (row, origin) in self.rows.iter_mut().zip(moves.origins()) {
                    let from = origin.unwrap_or_else(|| free.next().unwrap());
                    *row = before[usize::from(from)];
                }
                if let Some(Scrolled { rows, columns, up }) = moves.scrolled() {
                    self.scrolled += 1;
                    shown = screen.unscrolled().collect();
                    let before = self.window.clone();
                    let columns = usize::from(columns.start)..usize::from(columns.end);
                    for row in rows.clone() {
                        let from = i32::from(row) + up;
                        if (i32::from(rows.start)..i32::from(rows.end)).contains(&from) {
                            self.window[usize::from(row)][columns.clone()]
                                .copy_from_slice(&before[from as usize][columns.clone()]);
                        }
                    }
                }
            }
            for (row, columns) in stale {
                let columns = usize::from(columns.start)..usize::from(columns.end);
                let cells: Vec<_> = (columns.clone()).map(|c| drawn(screen, row, c)).collect();
                self.memory[self.rows[usize::from(row)]][columns].copy_from_slice(&cells);
            }
            for (row, columns) in shown {
                let columns = usize::from(columns.start)..usize::from(columns.end);
                self.window[usize::from(row)][columns.clone()]
                    .copy_from_slice(&self.memory[self.rows[usize::from(row)]][columns]);
            }
            screen.clear_changes();
            for row in 0..size.rows {
                let wanted: Vec<_> = (0..columns).map(|c| drawn(screen, row, c)).collect();
                let at = usize::from(row);
                assert_eq!(
                    self.memory[self.rows[at]], wanted,
                    "memory, row {row}: {what}"
                );
                assert_eq!(self.window[at], wanted, "window, row {row}: {what}");
            }
        }
    }

    /// Numbers that look random, always the same ones for a seed.
    struct Random(u64);

    impl Random {
        fn below(&mut self, limit: u32) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 32) as u32 % limit
        }

        fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
            of[self.below(of.len() as u32) as usize]
        }
    }

    /// Something that a program writes: mostly lines, and what editors and
    /// other programs of the whole screen use.
    fn output(random: &mut Random) -> String {
        let words = [
            "one",
            "two",
            "three",
            "a longer one",
            "",
            "中文 wide",
            "\x1b[31mred\x1b[m",
            "\x1b[44mblue\x1b[m",
            "e\u{301}",
            "────",
        ];
        let line = |random: &mut Random| {
            let count = random.below(4);
            let words: Vec<_> = (0..count).map(|_| random.pick(&words)).collect();
            words.join(" ")
        };
        let row = 1 + random.below(9);
        let count = 1 + random.below(4);
        match random.below(24) {
            0..=8 => (0..count).map(|_| line(random) + "\r\n").collect(),
            9 => format!("\x1b[{row};{}H{}", 1 + random.below(18), line(random)),
            10 => format!("\x1b[{count}A"),
            11 => format!("\x1b[{count}S"),
            12 => format!("\x1b[{count}T"),
            13 => format!("\x1b[{row}H\x1b[{count}L"),
            14 => format!("\x1b[{row}H\x1b[{count}M"),
            15 => format!("\x1b[{row};{}r", (row + count).min(9)),
            16 => "\x1b[r\x1b[9H".into(),
            17 => random
                .pick(&["\x1b[2J\x1b[H", "\x1b[K", "\x1b[J", "\x1bM"])
                .into(),
            18 => random
                .pick(&["\x1b[?25l", "\x1b[?25h", "\x1b[4 q", "\x1b[2 q"])
                .into(),
            19 => random.pick(&["\x1b[?1049h", "\x1b[?1049l"]).into(),
            20 => random
                .pick(&["\x1b]4;1;#123456\x07", "\x1b]104\x07"])
                .into(),
            // All the rows again, some rows higher, as a program that does
            // not scroll its text.
            21 | 22 => {
                let from = random.below(5);
                let rows = (from..from + 7).map(|n| format!("line {n}\x1b[K\r\n"));
                format!("\x1b[H{}", rows.collect::<String>())
            }
            _ => line(random),
        }
    }

    #[test]
    fn moving_the_rows_gives_the_same_as_drawing_all_of_them() {
        let (mut frames, mut moved, mut scrolled) = (0, 0, 0);
        for seed in 1..=80 {
            let mut random = Random(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
            let mut terminal = Terminal::new(GridSize::new(20, 9));
            let mut screen = Screen::new();
            screen.follow_moves(true);
            let mut renderer = Renderer::default();
            for frame in 0..60 {
                let mut what = format!("seed {seed}, frame {frame}");
                for _ in 0..random.below(3) {
                    let output = output(&mut random);
                    what += &format!(" {output:?}");
                    terminal.feed(output.as_bytes());
                }
                match random.below(12) {
                    0 | 1 => {
                        let rows = random.below(9) as i32 - 4;
                        what += &format!(" view {rows}");
                        terminal.scroll(Scroll::Rows(rows));
                    }
                    2 => {
                        terminal.scroll(Scroll::Bottom);
                    }
                    3 if random.below(4) == 0 => {
                        let size = GridSize::new(12 + random.below(10) as u16, 9);
                        what += &format!(" {size:?}");
                        terminal.resize(size);
                    }
                    _ => {}
                }
                terminal.copy_damage(&mut screen);
                if random.below(6) == 0 {
                    // The cursor blinks.
                    screen.mark_cursor_changed();
                }
                if random.below(10) == 0 {
                    // Another copy before the frame.
                    let output = output(&mut random);
                    what += &format!(" and {output:?}");
                    terminal.feed(output.as_bytes());
                    terminal.copy_damage(&mut screen);
                }
                renderer.frame(&mut screen, &what);
                frames += 1;
            }
            moved += renderer.moved;
            scrolled += renderer.scrolled;
        }
        // It is not for lack of rows that move.
        assert!(
            moved > frames / 8 && scrolled > frames / 12,
            "{moved} and {scrolled} of {frames}"
        );
    }

    #[test]
    fn the_rows_that_a_program_writes_again_move_from_four_on() {
        let mut terminal = Terminal::new(GridSize::new(20, 6));
        let mut screen = Screen::new();
        screen.follow_moves(true);
        terminal.feed(b"1\r\n2\r\n3\r\n4\r\n5\x1b[H");
        terminal.copy_damage(&mut screen);
        screen.clear_changes();
        // Three rows, each with the text of the one below it.
        terminal.feed(b"\x1b[H2\x1b[K\r\n3\x1b[K\r\n4\x1b[K");
        terminal.copy_damage(&mut screen);
        assert!(screen.moves().is_none() && screen.changes().count() == 3);
        screen.clear_changes();
        // Four, the last of them blank.
        terminal.feed(b"\x1b[H3\x1b[K\r\n4\x1b[K\r\n5\x1b[K\r\n\x1b[K");
        terminal.copy_damage(&mut screen);
        assert_eq!(screen.moves().map(Moves::up), Some(1));
    }

    #[test]
    fn a_screen_looks_for_moves_only_if_it_is_told_to() {
        let mut terminal = Terminal::new(GridSize::new(20, 4));
        let mut screen = Screen::new();
        terminal.feed(b"one\r\ntwo\r\nthree\r\nfour");
        terminal.copy_damage(&mut screen);
        screen.clear_changes();
        terminal.feed(b"\r\nfive");
        terminal.copy_damage(&mut screen);
        assert!(screen.moves().is_none() && screen.changes().count() == 4);
        // What is not drawn yet does not move.
        screen.follow_moves(true);
        terminal.feed(b"\r\nsix");
        terminal.copy_damage(&mut screen);
        assert!(screen.moves().is_none());
        screen.clear_changes();
        terminal.feed(b"\r\nseven");
        terminal.copy_damage(&mut screen);
        assert_eq!(screen.moves().map(Moves::up), Some(1));
        // Nor does anything when all of it changes, as with the palette.
        terminal.feed(b"\x1b]4;1;#123456\x07");
        terminal.copy_damage(&mut screen);
        assert!(screen.moves().is_none() && screen.all_changed());
        screen.clear_changes();
        assert!(screen.moves().is_none());
    }
}
