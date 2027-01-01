//! Text as cells of a grid: which grapheme clusters take one cell, which
//! take two, and which take none (ADR 0052).
//!
//! A cell names its cluster with a [`Grapheme`]: the character itself, or,
//! for a cluster of several, its number in the table of clusters of its
//! thread, which keeps up to [`MAX_CLUSTERS`] of them. The thread of the
//! window, which copies the screens and draws, empties the table when it is
//! full ([`renew_clusters`]), before a frame; the cells of the clusters of
//! before are then made again. Each time, the clusters get other numbers:
//! one of before never names one of after, not even in a cache.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use unicode_segmentation::UnicodeSegmentation;

use crate::grapheme;

/// The most clusters of several characters that the table of a thread
/// keeps (ADR 0052): with [`MAX_CLUSTER`] characters each, less than 1 MB
/// at most. A program that writes so many different ones does it on
/// purpose.
pub const MAX_CLUSTERS: usize = 4096;

/// The most characters of a cluster that a cell keeps and draws (ADR 0052).
/// After them, a cell of the terminal keeps only the ones that make it
/// wider, two at most, and the last one, or the last two if they are a pair
/// of regional indicators, so that the cluster has the width that ConPTY
/// gives it and joins the next character as ConPTY; none of them is drawn.
pub const MAX_CLUSTER: usize = 32;

/// The first number of a cluster: the ones below are characters.
const FIRST_CLUSTER: u32 = 0x11_0000;

/// How many times the table can be emptied before the numbers of the
/// clusters repeat: as many as fit after [`FIRST_CLUSTER`], with
/// [`MAX_CLUSTERS`] numbers each time.
const GENERATIONS: u32 = (((1 << 32) - FIRST_CLUSTER as u64) / MAX_CLUSTERS as u64) as u32;

/// What a cell shows: a character, or a grapheme cluster of several, by its
/// number in the table of clusters of its thread.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Grapheme(u32);

/// The ellipsis that ends a text that does not fit.
const ELLIPSIS: Grapheme = Grapheme::char('…');

impl Grapheme {
    /// The character `c`, alone.
    pub const fn char(c: char) -> Self {
        Self(c as u32)
    }

    /// The cluster of the characters of `text`, at most its first
    /// [`MAX_CLUSTER`] ones: that character, if it is one, and a space, if
    /// it has none. If the table of clusters is full and does not have it,
    /// its first character, until the table is emptied.
    pub fn new(text: &str) -> Self {
        let mut chars = text.chars();
        let Some(first) = chars.next() else {
            return Self::char(' ');
        };
        if chars.next().is_none() {
            return Self::char(first);
        }
        let end = text
            .char_indices()
            .nth(MAX_CLUSTER)
            .map_or(text.len(), |(at, _)| at);
        CLUSTERS
            .with_borrow_mut(|clusters| clusters.number(&text[..end]))
            .map_or(Self::char(first), Self)
    }

    /// The character, if it is one, and not a cluster of several.
    pub fn as_char(self) -> Option<char> {
        char::from_u32(self.0)
    }

    /// A number that only this grapheme has in its thread: a cluster of
    /// another generation of the table has another one.
    pub const fn id(self) -> u32 {
        self.0
    }

    /// Calls `f` with its characters. A cluster that the table no longer
    /// has, because it was emptied, is the replacement character.
    pub fn with_text<R>(self, f: impl FnOnce(&str) -> R) -> R {
        if let Some(c) = self.as_char() {
            return f(c.encode_utf8(&mut [0; 4]));
        }
        // Out of the table, which `f` can use.
        let text = CLUSTERS.with_borrow(|clusters| clusters.text(self.0));
        f(text.as_deref().unwrap_or("\u{FFFD}"))
    }

    /// Its first character.
    pub fn first(self) -> char {
        match self.as_char() {
            Some(c) => c,
            None => self.with_text(|text| text.chars().next().unwrap_or('\u{FFFD}')),
        }
    }

    /// Adds its characters to `out`.
    pub fn push_to(self, out: &mut String) {
        self.with_text(|text| out.push_str(text));
    }
}

impl From<char> for Grapheme {
    fn from(c: char) -> Self {
        Self::char(c)
    }
}

impl fmt::Debug for Grapheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.as_char() {
            Some(c) => write!(f, "{c:?}"),
            None => self.with_text(|text| write!(f, "{text:?}")),
        }
    }
}

/// The clusters of several characters that the cells of a thread name, and
/// how many times the table was emptied.
///
/// The numbers are in a B-tree, and not in a hash map: the programs choose
/// the texts, so they could choose ones whose hashes collide, and the
/// random keys of the standard hash, which protect from that, would make
/// meiga.exe import one more DLL (`bcryptprimitives.dll`).
#[derive(Default)]
struct Clusters {
    texts: Vec<Rc<str>>,
    numbers: BTreeMap<Rc<str>, u32>,
    generation: u32,
}

impl Clusters {
    /// The first number of the clusters of this generation.
    fn first(&self) -> u32 {
        // At most FIRST_CLUSTER + (GENERATIONS - 1) * MAX_CLUSTERS, which
        // leaves room for MAX_CLUSTERS numbers before u32::MAX.
        FIRST_CLUSTER + (self.generation % GENERATIONS) * MAX_CLUSTERS as u32
    }

    /// The number of `text`, which it gets now if the table does not have
    /// it yet, or `None` if the table is full.
    fn number(&mut self, text: &str) -> Option<u32> {
        if let Some(&number) = self.numbers.get(text) {
            return Some(number);
        }
        if self.texts.len() == MAX_CLUSTERS {
            return None;
        }
        // Less than MAX_CLUSTERS, which fits in a u32.
        let number = self.first() + self.texts.len() as u32;
        let text: Rc<str> = text.into();
        self.texts.push(Rc::clone(&text));
        self.numbers.insert(text, number);
        Some(number)
    }

    /// The text of the cluster with `number`, if it is one of this
    /// generation.
    fn text(&self, number: u32) -> Option<Rc<str>> {
        let index = number.checked_sub(self.first())?;
        self.texts.get(index as usize).cloned()
    }
}

thread_local! {
    static CLUSTERS: RefCell<Clusters> = RefCell::default();
}

/// How many times the table of clusters of this thread was emptied: the
/// cells made with another generation name clusters that it no longer has.
pub fn clusters_generation() -> u32 {
    CLUSTERS.with_borrow(|clusters| clusters.generation)
}

/// Whether the table of clusters of this thread is full: a new cluster
/// does not get a number, and is shown as its first character, until the
/// table is emptied.
pub fn clusters_full() -> bool {
    CLUSTERS.with_borrow(|clusters| clusters.texts.len() == MAX_CLUSTERS)
}

/// Empties the table of clusters of this thread if it is full, so that the
/// next clusters get a number. Returns whether it did: the cells that name
/// its clusters have to be made again.
pub fn renew_clusters() -> bool {
    CLUSTERS.with_borrow_mut(|clusters| {
        if clusters.texts.len() < MAX_CLUSTERS {
            return false;
        }
        clusters.texts.clear();
        clusters.numbers.clear();
        clusters.generation = clusters.generation.wrapping_add(1);
        true
    })
}

/// What a cell of the grid shows.
///
/// A cluster that takes two cells, such as most CJK ideographs and emoji,
/// is split in two halves, so that each cell can be drawn on its own: when
/// only one of the two changes, only that one is drawn again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellChar {
    /// Only the background, as a space.
    #[default]
    Blank,
    /// A cluster that takes this cell.
    Narrow(Grapheme),
    /// The left half of a cluster that takes this cell and the next one.
    WideLeft(Grapheme),
    /// The right half of a cluster that takes the previous cell and this
    /// one.
    WideRight(Grapheme),
}

impl CellChar {
    /// The cluster that the cell shows, if it is not blank.
    pub const fn grapheme(self) -> Option<Grapheme> {
        match self {
            CellChar::Blank => None,
            CellChar::Narrow(grapheme)
            | CellChar::WideLeft(grapheme)
            | CellChar::WideRight(grapheme) => Some(grapheme),
        }
    }

    /// Adds what the cell shows to `out`: a space, if it is blank, and the
    /// characters of a wide cluster with its left half.
    pub fn push_to(self, out: &mut String) {
        match self {
            CellChar::Blank => out.push(' '),
            CellChar::Narrow(grapheme) | CellChar::WideLeft(grapheme) => grapheme.push_to(out),
            CellChar::WideRight(_) => {}
        }
    }
}

/// The cells of a grapheme cluster of the interface: the ones that the
/// terminal gives it ([`grapheme::cluster_width`]), or none for a control
/// character, which is not shown.
fn cluster_cells(cluster: &str) -> u8 {
    if cluster.starts_with(char::is_control) {
        0
    } else {
        grapheme::cluster_width(cluster)
    }
}

/// The cells of `text`, one after the other.
///
/// The text is split in grapheme clusters by UAX #29, as the caret of a
/// text field moves (ADR 0030), and each cluster takes the cells that the
/// terminal gives it ([`grapheme::cluster_width`]): one, two, or none, as a
/// combining accent at the start; and a control character, none, as it is
/// not shown.
pub fn cells(text: &str) -> impl Iterator<Item = CellChar> + '_ {
    text.graphemes(true).flat_map(|cluster| {
        let (first, second) = match cluster_cells(cluster) {
            1 if cluster == " " => (Some(CellChar::Blank), None),
            1 => (Some(CellChar::Narrow(Grapheme::new(cluster))), None),
            2 => {
                let grapheme = Grapheme::new(cluster);
                (
                    Some(CellChar::WideLeft(grapheme)),
                    Some(CellChar::WideRight(grapheme)),
                )
            }
            _ => (None, None),
        };
        first.into_iter().chain(second)
    })
}

/// How many cells `text` takes, as [`cells`] gives them.
pub fn width(text: &str) -> usize {
    text.graphemes(true)
        .map(|cluster| usize::from(cluster_cells(cluster)))
        .sum()
}

/// The byte offset in `text` of the cluster of each of its cells, as
/// [`cells`] gives them: twice for a cluster that takes two cells, and never
/// for one that takes none.
pub fn offsets(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.grapheme_indices(true)
        .flat_map(|(at, cluster)| std::iter::repeat_n(at, usize::from(cluster_cells(cluster))))
}

/// Puts in `out` the cells of `text` that fit in `columns`: all of them, if
/// they fit, and otherwise the first ones and an ellipsis (`…`) in the last
/// cell. A wide cluster whose two halves do not both fit before the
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
        out.push(CellChar::Narrow(ELLIPSIS));
    }
}

/// Puts in `out` the cells of `text` that fit in `columns`, from its end:
/// all of them, if they fit, and otherwise an ellipsis (`…`) in the first
/// cell and the last ones, as a path whose start does not fit. A wide
/// cluster whose two halves do not both fit after the ellipsis is left out.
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
    out.insert(0, CellChar::Narrow(ELLIPSIS));
}

/// Puts in `out` the cells of `path` that fit in `columns`: all of them, if
/// they fit, and otherwise an ellipsis (`…`) and the last parts of the path
/// that fit, whole, as `…\src\meiga`; or, if not even the last one does, only
/// that one, as [`fit`] cuts it: `meiga-tab…`.
pub fn fit_path(path: &str, columns: usize, out: &mut Vec<CellChar>) {
    if width(path) <= columns {
        fit(path, columns, out);
        return;
    }
    let mut left = columns.saturating_sub(1);
    let mut whole = None;
    for (at, cluster) in path.grapheme_indices(true).rev() {
        let Some(rest) = left.checked_sub(cluster_cells(cluster).into()) else {
            break;
        };
        left = rest;
        if matches!(cluster, "\\" | "/") {
            whole = Some(&path[at..]);
        }
    }
    match whole {
        Some(parts) => {
            out.clear();
            out.push(CellChar::Narrow(ELLIPSIS));
            out.extend(cells(parts));
        }
        None => fit(
            path.rsplit(['\\', '/']).next().unwrap_or(path),
            columns,
            out,
        ),
    }
}

/// `text` in `columns` cells at most, from its end: all of it, if it fits,
/// and otherwise an ellipsis (`…`) and its last clusters, as [`fit_end`]
/// puts them in cells: as the end of the name of a host, which says whose
/// it is. A wide cluster that does not fit after the ellipsis is left out.
pub fn elide_start(text: &str, columns: usize) -> String {
    if width(text) <= columns {
        return text.to_owned();
    }
    let Some(mut left) = columns.checked_sub(1) else {
        return String::new();
    };
    let mut start = text.len();
    for (at, cluster) in text.grapheme_indices(true).rev() {
        let cells = usize::from(cluster_cells(cluster));
        if cells > left {
            break;
        }
        left -= cells;
        start = at;
    }
    format!("…{}", &text[start..])
}

/// `text`, cut to its first `limit` grapheme clusters, the last of them an
/// ellipsis (`…`), if it has more.
pub fn elide(text: &str, limit: usize) -> String {
    let clusters = text.graphemes(true);
    if clusters.clone().nth(limit).is_none() {
        return text.to_owned();
    }
    clusters
        .take(limit.saturating_sub(1))
        .chain(["…"])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(text: &str) -> Vec<CellChar> {
        cells(text).collect()
    }

    fn text_of(cells: &[CellChar]) -> String {
        let mut text = String::new();
        for cell in cells {
            cell.push_to(&mut text);
        }
        text
    }

    fn narrow(c: char) -> CellChar {
        CellChar::Narrow(c.into())
    }

    fn is_cluster(grapheme: Grapheme) -> bool {
        grapheme.as_char().is_none()
    }

    #[test]
    fn letters_take_one_cell_and_spaces_are_blank() {
        assert_eq!(
            layout("a ñ€"),
            [narrow('a'), CellChar::Blank, narrow('ñ'), narrow('€')]
        );
    }

    #[test]
    fn wide_characters_take_two_cells() {
        let ideograph = Grapheme::char('中');
        let face = Grapheme::char('😀');
        assert_eq!(
            layout("中a😀"),
            [
                CellChar::WideLeft(ideograph),
                CellChar::WideRight(ideograph),
                narrow('a'),
                CellChar::WideLeft(face),
                CellChar::WideRight(face),
            ]
        );
        assert_eq!(width("日本語 abc"), 10);
    }

    #[test]
    fn a_cluster_of_several_characters_takes_its_cells_together() {
        // "e" and a combining acute accent; a thumb with a skin tone; a
        // family; a heart with VS16; and a flag.
        let text = "e\u{301}\u{1F44D}\u{1F3FD}\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{2764}\u{FE0F}\u{1F1EC}\u{1F1F1}";
        let cells = layout(text);
        assert_eq!(cells.len(), 9);
        assert!(matches!(cells[0], CellChar::Narrow(grapheme) if is_cluster(grapheme)));
        for pair in cells[1..].chunks(2) {
            let [CellChar::WideLeft(left), CellChar::WideRight(right)] = pair else {
                panic!("{pair:?}");
            };
            assert_eq!(left, right);
            assert!(is_cluster(*left));
        }
        assert_eq!(text_of(&cells), text);
        assert_eq!(width(text), 9);
        assert_eq!(cells[1].grapheme().map(Grapheme::first), Some('\u{1F44D}'));
    }

    #[test]
    fn control_characters_and_lone_accents_take_no_cell() {
        // A combining accent at the start, a tab and a zero-width space.
        assert_eq!(layout("\u{301}\t\u{200b}x"), [narrow('x')]);
        assert_eq!(width(""), 0);
        // A combining accent after a space shows on it.
        let cells = layout(" \u{301}");
        assert_eq!(cells.len(), 1);
        assert_eq!(text_of(&cells), " \u{301}");
    }

    #[test]
    fn each_cell_has_the_offset_of_its_cluster() {
        assert_eq!(offsets("a 中b").collect::<Vec<_>>(), [0, 1, 2, 2, 5]);
        assert_eq!(offsets("e\u{301}\t\u{200b}x").collect::<Vec<_>>(), [0, 7]);
        for text in ["a 中b", "e\u{301}x", "😀z", "\u{1F44D}\u{1F3FD}", ""] {
            assert_eq!(offsets(text).count(), cells(text).count(), "{text}");
            assert_eq!(width(text), cells(text).count(), "{text}");
        }
    }

    #[test]
    fn the_same_cluster_gets_the_same_number() {
        let first = Grapheme::new("e\u{301}");
        assert_eq!(Grapheme::new("e\u{301}"), first);
        assert_ne!(Grapheme::new("a\u{301}"), first);
        assert_eq!(Grapheme::new("a"), Grapheme::char('a'));
        assert_eq!(Grapheme::new(""), Grapheme::char(' '));
        assert_eq!(format!("{first:?}"), format!("{:?}", "e\u{301}"));
        assert_eq!(format!("{:?}", Grapheme::char('a')), "'a'");
        assert_eq!(first.as_char(), None);
        assert_eq!(Grapheme::char('a').as_char(), Some('a'));
        // A character is its own number, and a cluster has one that no
        // character has.
        assert_eq!(Grapheme::char('a').id(), u32::from('a'));
        assert_eq!(Grapheme::new("e\u{301}").id(), first.id());
        assert_ne!(Grapheme::new("a\u{301}").id(), first.id());
        assert!(first.id() > u32::from(char::MAX));
    }

    #[test]
    fn each_generation_of_the_table_has_its_numbers_until_they_repeat() {
        let first = |generation| {
            Clusters {
                generation,
                ..Clusters::default()
            }
            .first()
        };
        assert_eq!(first(0), FIRST_CLUSTER);
        assert_eq!(first(1), FIRST_CLUSTER + MAX_CLUSTERS as u32);
        // The last one before they repeat takes the numbers up to u32::MAX.
        let last = u64::from(first(GENERATIONS - 1)) + MAX_CLUSTERS as u64 - 1;
        assert_eq!(last, u64::from(u32::MAX));
        assert_eq!(first(GENERATIONS), FIRST_CLUSTER);
        // The count of generations goes back to 0 after u32::MAX.
        assert!(first(u32::MAX) >= FIRST_CLUSTER);
    }

    #[test]
    fn a_cluster_keeps_its_first_characters() {
        let accents: String = std::iter::repeat_n('\u{301}', 40).collect();
        let grapheme = Grapheme::new(&format!("e{accents}"));
        grapheme.with_text(|text| assert_eq!(text.chars().count(), MAX_CLUSTER));
    }

    #[test]
    fn the_text_of_a_cluster_can_make_another_one() {
        let accented = Grapheme::new("e\u{301}");
        let longer = accented.with_text(|text| Grapheme::new(&format!("{text}\u{323}")));
        assert_eq!(longer, Grapheme::new("e\u{301}\u{323}"));
        assert_eq!(longer.first(), 'e');
    }

    #[test]
    fn a_full_table_gives_the_first_character_until_it_is_emptied() {
        // On a thread of its own, with a table of its own.
        std::thread::spawn(|| {
            assert!(!renew_clusters());
            assert!(!clusters_full());
            let kept = Grapheme::new("e\u{301}");
            for n in 1..MAX_CLUSTERS {
                let text = format!("{}\u{301}", char::from_u32(0x4E00 + n as u32).unwrap());
                assert!(is_cluster(Grapheme::new(&text)));
            }
            // Full: a new one is its first character, and the ones that it
            // has keep their number.
            assert!(clusters_full());
            assert_eq!(Grapheme::new("o\u{301}"), Grapheme::char('o'));
            assert_eq!(Grapheme::new("e\u{301}"), kept);
            let generation = clusters_generation();
            assert!(renew_clusters());
            assert_eq!(clusters_generation(), generation + 1);
            assert!(!clusters_full());
            // The clusters of before are gone, and the new ones get a number.
            assert_eq!(kept.first(), '\u{FFFD}');
            assert!(is_cluster(Grapheme::new("o\u{301}")));
            assert!(!renew_clusters());
        })
        .join()
        .unwrap();
    }

    fn fitted(text: &str, columns: usize) -> Vec<CellChar> {
        let mut out = vec![narrow('z')];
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
        // A cluster is cut whole.
        assert_eq!(fitted("ae\u{301}\u{301}b", 2), layout("a…"));
        assert_eq!(fitted("a\u{1F44D}\u{1F3FD}b", 3), layout("a…"));
    }

    #[test]
    fn text_longer_than_the_limit_ends_in_an_ellipsis() {
        assert_eq!(elide("abc", 3), "abc");
        assert_eq!(elide("abcd", 3), "ab…");
        assert_eq!(elide("ñandú", 5), "ñandú");
        assert_eq!(elide("ñandús", 5), "ñand…");
        assert_eq!(elide("", 30), "");
        assert_eq!(elide("ab", 0), "…");
        // By clusters, not characters.
        let thumb = "\u{1F44D}\u{1F3FD}";
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        assert_eq!(
            elide(&format!("a{family}{thumb}"), 3),
            format!("a{family}{thumb}")
        );
        assert_eq!(
            elide(&format!("{thumb}{thumb}{thumb}"), 2),
            format!("{thumb}…")
        );
        assert_eq!(elide("e\u{301}e\u{301}e\u{301}", 2), "e\u{301}…");
    }

    fn fitted_end(text: &str, columns: usize) -> Vec<CellChar> {
        let mut out = vec![narrow('z')];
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

    #[test]
    fn a_path_that_does_not_fit_keeps_its_last_parts_whole() {
        let fitted = |path: &str, columns| {
            let mut out = vec![narrow('z')];
            fit_path(path, columns, &mut out);
            text_of(&out)
        };
        let path = r"C:\src\meiga\crates";
        assert_eq!(fitted(path, 19), path);
        assert_eq!(fitted(path, 30), path);
        assert_eq!(fitted(path, 18), r"…\src\meiga\crates");
        assert_eq!(fitted(path, 17), r"…\meiga\crates");
        assert_eq!(fitted(path, 14), r"…\meiga\crates");
        assert_eq!(fitted(path, 13), r"…\crates");
        assert_eq!(fitted(path, 8), r"…\crates");
        // Only the last part, and then it is cut too.
        assert_eq!(fitted(path, 7), "crates");
        assert_eq!(fitted(path, 6), "crates");
        assert_eq!(fitted(path, 5), "crat…");
        assert_eq!(fitted(path, 1), "…");
        assert_eq!(fitted(path, 0), "");
        assert_eq!(fitted("", 3), "");
        assert_eq!(fitted("meiga", 3), "me…");
        // A path of Linux, and letters that take two cells.
        assert_eq!(fitted("~/src/meiga/docs", 12), "…/meiga/docs");
        assert_eq!(fitted("~/src/日本/中文", 11), "…/日本/中文");
        assert_eq!(fitted("~/src/日本/中文", 10), "…/中文");
        assert_eq!(fitted("~/src/日本/中文", 5), "中文");
        assert_eq!(fitted("~/src/日本/中文", 3), "中…");
    }

    #[test]
    fn a_text_cut_from_its_start_keeps_its_end_as_fit_end_does() {
        assert_eq!(elide_start("example.com", 11), "example.com");
        assert_eq!(elide_start("example.com", 30), "example.com");
        assert_eq!(elide_start("a.b.evil.example", 8), "…example");
        assert_eq!(elide_start("ab", 1), "…");
        assert_eq!(elide_start("ab", 0), "");
        assert_eq!(elide_start("", 3), "");
        // A wide cluster that does not fit after the ellipsis is left out.
        assert_eq!(elide_start("中文a", 4), "…文a");
        assert_eq!(elide_start("中文a", 3), "…a");
        assert_eq!(elide_start("日本.jp", 5), "….jp");
        for (text, columns) in [(r"src\explorer", 9), ("中文a", 4), ("中文a", 3)] {
            assert_eq!(
                layout(&elide_start(text, columns)),
                fitted_end(text, columns),
                "{text} in {columns}"
            );
        }
    }
}
