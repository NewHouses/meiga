//! Text as cells of a grid: which characters take one cell, which take two,
//! and which take none.

use unicode_width::UnicodeWidthChar;

/// What a cell of the grid shows.
///
/// A character that takes two cells, such as most CJK ideographs, is split
/// in two halves, so that each cell can be drawn on its own: when only one of
/// the two changes, only that one is drawn again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellChar {
    /// Only the background, as a space.
    #[default]
    Blank,
    /// A character that takes this cell.
    Narrow(char),
    /// The left half of a character that takes this cell and the next one.
    WideLeft(char),
    /// The right half of a character that takes the previous cell and this
    /// one.
    WideRight(char),
}

/// The cells of `text`, one after the other.
///
/// The width of each character is the one that `unicode-width` gives, which
/// is the one that `alacritty_terminal` uses for the grid of the terminal.
/// Control characters and the characters without width (such as combining
/// accents) take no cell: joining them to the previous character, as part of
/// a grapheme, comes in subphase 8.1. Precomposed letters, such as `á`, are a
/// single character.
pub fn cells(text: &str) -> impl Iterator<Item = CellChar> + '_ {
    text.chars().flat_map(|c| {
        let (first, second) = match c.width() {
            Some(1) if c == ' ' => (Some(CellChar::Blank), None),
            Some(1) => (Some(CellChar::Narrow(c)), None),
            Some(2) => (Some(CellChar::WideLeft(c)), Some(CellChar::WideRight(c))),
            _ => (None, None),
        };
        first.into_iter().chain(second)
    })
}

/// How many cells `text` takes.
pub fn width(text: &str) -> usize {
    cells(text).count()
}

/// The byte offset in `text` of the character of each of its cells, as
/// [`cells`] gives them: twice for a character that takes two cells, and
/// never for one that takes none.
pub fn offsets(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.char_indices()
        .flat_map(|(at, c)| std::iter::repeat_n(at, c.width().unwrap_or_default()))
}

/// Puts in `out` the cells of `text` that fit in `columns`: all of them, if
/// they fit, and otherwise the first ones and an ellipsis (`…`) in the last
/// cell. A wide character whose two halves do not both fit before the
/// ellipsis is left out.
pub fn fit(text: &str, columns: usize, out: &mut Vec<CellChar>) {
    out.clear();
    out.extend(cells(text).take(columns.saturating_add(1)));
    if out.len() <= columns {
        return;
    }
    out.truncate(columns.saturating_sub(1));
    if matches!(out.last(), Some(CellChar::WideLeft(_))) {
        out.pop();
    }
    if columns > 0 {
        out.push(CellChar::Narrow('…'));
    }
}

/// Puts in `out` the cells of `text` that fit in `columns`, from its end:
/// all of them, if they fit, and otherwise an ellipsis (`…`) in the first
/// cell and the last ones, as a path whose start does not fit. A wide
/// character whose two halves do not both fit after the ellipsis is left
/// out.
pub fn fit_end(text: &str, columns: usize, out: &mut Vec<CellChar>) {
    out.clear();
    out.extend(cells(text));
    if out.len() <= columns {
        return;
    }
    if columns == 0 {
        out.clear();
        return;
    }
    let mut start = out.len() - (columns - 1);
    if matches!(out.get(start), Some(CellChar::WideRight(_))) {
        start += 1;
    }
    out.drain(..start);
    out.insert(0, CellChar::Narrow('…'));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(text: &str) -> Vec<CellChar> {
        cells(text).collect()
    }

    #[test]
    fn letters_take_one_cell_and_spaces_are_blank() {
        assert_eq!(
            layout("a ñ€"),
            [
                CellChar::Narrow('a'),
                CellChar::Blank,
                CellChar::Narrow('ñ'),
                CellChar::Narrow('€'),
            ]
        );
    }

    #[test]
    fn wide_characters_take_two_cells() {
        assert_eq!(
            layout("中a😀"),
            [
                CellChar::WideLeft('中'),
                CellChar::WideRight('中'),
                CellChar::Narrow('a'),
                CellChar::WideLeft('😀'),
                CellChar::WideRight('😀'),
            ]
        );
        assert_eq!(width("日本語 abc"), 10);
    }

    #[test]
    fn control_and_zero_width_characters_take_no_cell() {
        // "e" followed by a combining acute accent, a tab and a zero-width
        // space.
        assert_eq!(
            layout("e\u{301}\t\u{200b}x"),
            [CellChar::Narrow('e'), CellChar::Narrow('x'),]
        );
        assert_eq!(width(""), 0);
    }

    #[test]
    fn each_cell_has_the_offset_of_its_character() {
        assert_eq!(offsets("a 中b").collect::<Vec<_>>(), [0, 1, 2, 2, 5]);
        assert_eq!(offsets("e\u{301}\t\u{200b}x").collect::<Vec<_>>(), [0, 7]);
        for text in ["a 中b", "e\u{301}x", "😀z", ""] {
            assert_eq!(offsets(text).count(), cells(text).count(), "{text}");
        }
    }

    fn fitted(text: &str, columns: usize) -> Vec<CellChar> {
        let mut out = vec![CellChar::Narrow('z')];
        fit(text, columns, &mut out);
        out
    }

    #[test]
    fn text_that_fits_keeps_all_its_cells() {
        assert_eq!(fitted("pwsh", 4), layout("pwsh"));
        assert_eq!(fitted("pwsh", 10), layout("pwsh"));
        assert_eq!(fitted("", 3), []);
    }

    #[test]
    fn longer_text_ends_with_an_ellipsis_in_its_last_cell() {
        assert_eq!(fitted("meiga-tabs", 5), layout("meig…"));
        assert_eq!(fitted("ab", 1), layout("…"));
        assert_eq!(fitted("ab", 0), []);
        // A wide character that would lose its right half is left out.
        assert_eq!(fitted("a中文", 4), layout("a中…"));
        assert_eq!(fitted("a中文", 3), layout("a…"));
    }

    fn fitted_end(text: &str, columns: usize) -> Vec<CellChar> {
        let mut out = vec![CellChar::Narrow('z')];
        fit_end(text, columns, &mut out);
        out
    }

    #[test]
    fn longer_text_keeps_its_end_after_an_ellipsis_in_its_first_cell() {
        assert_eq!(fitted_end(r"src\explorer", 12), layout(r"src\explorer"));
        assert_eq!(fitted_end(r"src\explorer", 20), layout(r"src\explorer"));
        assert_eq!(fitted_end(r"src\explorer", 9), layout("…explorer"));
        assert_eq!(fitted_end("ab", 1), layout("…"));
        assert_eq!(fitted_end("ab", 0), []);
        assert_eq!(fitted_end("", 3), []);
        // A wide character that would lose its left half is left out.
        assert_eq!(fitted_end("中文a", 4), layout("…文a"));
        assert_eq!(fitted_end("中文a", 3), layout("…a"));
    }
}
