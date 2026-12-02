//! Finding the entries of a folder by typing a few letters of their names
//! (subphase 5.3, ADR 0039).
//!
//! A name matches a filter if it has the letters of the filter in their
//! order, with anything between them, as in the fuzzy finders, such as fzf:
//! `cfg` matches `config.toml`. Neither upper and lower case count, nor the
//! marks of the Latin letters ([`fold`]): `cancion` matches `canción`, and
//! `canción` matches `cancion`. A space is a letter as any other.
//!
//! Each name that matches has a score, which is the best of all the ways in
//! which the letters of the filter can go on the letters of the name. Each
//! letter adds [`MATCH`] points, and a bonus for where it goes:
//!
//! - on a space, and after a space or at the start of the name, but for a
//!   sign: [`BONUS_START`];
//! - on another sign, such as `.`, `_`, `-` or `(`, also at the start of the
//!   name, or after one: [`BONUS_SIGN`];
//! - on an upper-case letter after a lower-case one (camelCase), or on a
//!   digit after a letter: [`BONUS_CAMEL`];
//! - right after the letter before it: the highest bonus of its run of
//!   letters, and at least [`BONUS_RUN`]. A run that starts a word goes on
//!   counting as its start: `fol` scores more in `folders` than in `Foto
//!   lol`.
//!
//! The first letter of the filter counts its bonus twice. Each gap between
//! two letters takes points away: [`GAP_START`] for its first character, and
//! [`GAP_EXTENSION`] for each one after it. The characters before the first
//! letter and after the last one take nothing. These are the rules of fzf,
//! with its numbers; but in a run, fzf keeps the bonus of its first letter,
//! or of a later start of a word, and this keeps the highest one.
//!
//! The best way is found by dynamic programming, as fzf (in its version 2),
//! the command palette of Windows Terminal, Zed and Helix do, in time
//! proportional to the letters of the filter times those of the name: for
//! each letter of the filter, each letter of the name where it can go, and
//! the highest bonus of the run that ends there, the best score of the
//! letters up to it. Only the names that have the letters of the filter in
//! order get that far, after a pass that only checks it; and each letter of
//! the filter only goes from the first letter of the name where it can go to
//! the last one.

mod fold;
#[cfg(test)]
mod tests;

pub use self::fold::{fold, is_mark};

/// The points of each letter of the filter, wherever it goes.
pub const MATCH: i32 = 16;
/// The points of the first character of a gap between two letters, and of
/// each one after it.
pub const GAP_START: i32 = -3;
pub const GAP_EXTENSION: i32 = -1;
/// The bonus of a letter on a space, and after a space or at the start of
/// the name, but for a sign.
pub const BONUS_START: i32 = 10;
/// The bonus of a letter on another sign, also at the start of the name, or
/// after one.
pub const BONUS_SIGN: i32 = 8;
/// The bonus of an upper-case letter after a lower-case one, or of a digit
/// after a letter.
pub const BONUS_CAMEL: i32 = 7;
/// The least bonus of a letter right after the letter before it.
pub const BONUS_RUN: i32 = 4;
/// How many times the first letter of the filter counts its bonus.
pub const FIRST_TIMES: i32 = 2;

/// The bonuses that a run of letters can have, from the lowest one: the
/// level of a run is its place here.
const LEVELS: [i32; 4] = [BONUS_RUN, BONUS_CAMEL, BONUS_SIGN, BONUS_START];

/// A score that no way reaches: no letter of the filter goes there. Adding
/// the points of a name to it leaves it far below any score.
const NONE: i32 = i32::MIN / 4;

/// What a character of a name is, for the bonus of the one after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Space,
    Sign,
    Lower,
    Upper,
    Digit,
}

/// What `c` is: a letter, in upper or lower case (or without case, as the
/// ideographs, which count as lower case), a digit, a space or another
/// sign.
fn class(c: char) -> Class {
    match c {
        'a'..='z' => Class::Lower,
        'A'..='Z' => Class::Upper,
        '0'..='9' => Class::Digit,
        ' ' => Class::Space,
        _ if c.is_ascii() => Class::Sign,
        _ if c.is_alphanumeric() => {
            if c.to_lowercase().next() == Some(c) {
                Class::Lower
            } else {
                Class::Upper
            }
        }
        _ if c.is_whitespace() => Class::Space,
        _ => Class::Sign,
    }
}

/// The bonus of a letter of a name that is `current`, after one that is
/// `previous`: the start of the name is after a space.
fn bonus(previous: Class, current: Class) -> i32 {
    match (previous, current) {
        (_, Class::Space) => BONUS_START,
        (_, Class::Sign) => BONUS_SIGN,
        (Class::Space, _) => BONUS_START,
        (Class::Sign, _) => BONUS_SIGN,
        (Class::Lower, Class::Upper) | (Class::Lower | Class::Upper, Class::Digit) => BONUS_CAMEL,
        _ => 0,
    }
}

/// The level of a run whose highest bonus is `bonus`.
fn level(bonus: i32) -> usize {
    LEVELS
        .iter()
        .rposition(|&level| level <= bonus)
        .unwrap_or(0)
}

/// The points of a gap of `length` characters, at least one.
fn gap(length: usize) -> i32 {
    let extension = i32::try_from(length - 1).unwrap_or(i32::MAX / 2);
    GAP_START + GAP_EXTENSION * extension
}

/// The letters of a filter, as it compares them: folded ([`fold`]), and
/// without the marks that come apart ([`is_mark`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    letters: Vec<char>,
}

impl Query {
    /// The query of the filter `filter`.
    pub fn new(filter: &str) -> Self {
        Self {
            letters: filter.chars().filter(|&c| !is_mark(c)).map(fold).collect(),
        }
    }

    /// Whether it has no letters: it matches every name, with a score of
    /// 0. A filter of only marks has none.
    pub fn is_empty(&self) -> bool {
        self.letters.is_empty()
    }

    /// Whether `name` has its letters in order: it matches, with some
    /// score.
    pub fn matches(&self, name: &str) -> bool {
        let mut letters = self.letters.iter();
        let mut next = letters.next();
        for c in name.chars() {
            let Some(&letter) = next else {
                break;
            };
            if !is_mark(c) && fold(c) == letter {
                next = letters.next();
            }
        }
        next.is_none()
    }
}

/// Scores names for a query, and finds where its letters go in them. It
/// keeps the memory that it needs from one name to the next.
#[derive(Clone, Debug, Default)]
pub struct Matcher {
    /// Of the name: its characters that are not marks, folded; the bonus of
    /// each one; and where each one starts in the name, in bytes.
    letters: Vec<char>,
    bonuses: Vec<i32>,
    offsets: Vec<usize>,
    /// Of each letter of the query: the first and the last letter of the
    /// name where it can go.
    first: Vec<usize>,
    last: Vec<usize>,
    /// The best scores of the rows of the query that it keeps (two, or all
    /// of them to find the way back): in each row, for each letter of the
    /// name and each level of the run that ends there.
    scores: Vec<i32>,
}

/// Beyond this many scores, the memory of a [`Matcher`] that found where
/// the letters go is given back: only a very long filter on a very long
/// name needs it.
const KEEP_SCORES: usize = 1 << 16;

impl Matcher {
    pub fn new() -> Self {
        Self::default()
    }

    /// The score of `name` for `query`, if it matches: the higher, the
    /// better.
    pub fn score(&mut self, query: &Query, name: &str) -> Option<i32> {
        let letters = &query.letters;
        if letters.is_empty() {
            return Some(0);
        }
        if !query.matches(name) {
            return None;
        }
        self.prepare(letters, name);
        self.fill(letters, false);
        self.best((letters.len() - 1) % 2)
            .map(|(score, _, _)| score)
    }

    /// The score of `name` for `query`, if it matches, as
    /// [`Matcher::score`]; and in `positions`, instead of what it had, where
    /// the letters of the query go in `name`, as the byte offsets of their
    /// characters, in order: those of one of the best ways, the one that
    /// ends first, with its runs as long and its gaps as short as they can
    /// be, from its end.
    pub fn positions(
        &mut self,
        query: &Query,
        name: &str,
        positions: &mut Vec<usize>,
    ) -> Option<i32> {
        positions.clear();
        let letters = &query.letters;
        if letters.is_empty() {
            return Some(0);
        }
        if !query.matches(name) {
            return None;
        }
        self.prepare(letters, name);
        self.fill(letters, true);
        let found = self
            .best(letters.len() - 1)
            .and_then(|(score, end, level)| {
                self.trace(letters, end, level, positions)?;
                Some(score)
            });
        if self.scores.capacity() > KEEP_SCORES {
            self.scores = Vec::new();
        }
        found
    }

    /// Takes the letters of `name`, which has those of `query` in order,
    /// and where each letter of the query can go: from the first place
    /// where the letters before it leave it, to the last one where the ones
    /// after it still fit.
    fn prepare(&mut self, query: &[char], name: &str) {
        self.letters.clear();
        self.bonuses.clear();
        self.offsets.clear();
        let mut previous = Class::Space;
        for (at, c) in name.char_indices() {
            if is_mark(c) {
                continue;
            }
            let current = class(c);
            self.letters.push(fold(c));
            self.bonuses.push(bonus(previous, current));
            self.offsets.push(at);
            previous = current;
        }
        self.first.clear();
        let mut at = 0;
        for &letter in query {
            while self.letters.get(at).is_some_and(|&c| c != letter) {
                at += 1;
            }
            self.first.push(at);
            at += 1;
        }
        self.last.clear();
        self.last.resize(query.len(), 0);
        let mut end = self.letters.len();
        for (index, &letter) in query.iter().enumerate().rev() {
            end = self.letters[..end]
                .iter()
                .rposition(|&c| c == letter)
                .unwrap_or(0);
            self.last[index] = end;
        }
    }

    /// The index in `scores` of the letter `at` of the name, at `level`, in
    /// the row `row`.
    fn index(&self, row: usize, at: usize, level: usize) -> usize {
        (row * self.letters.len() + at) * LEVELS.len() + level
    }

    /// The best score at the letter `at` of the name in the row `row`, of
    /// any level.
    fn best_at(&self, row: usize, at: usize) -> i32 {
        let start = self.index(row, at, 0);
        self.scores[start..start + LEVELS.len()]
            .iter()
            .copied()
            .max()
            .unwrap_or(NONE)
    }

    /// Fills the scores of `query` on the name: of all its rows if
    /// `keep_all`, to find the way back, and otherwise of the last two.
    fn fill(&mut self, query: &[char], keep_all: bool) {
        let rows = if keep_all { query.len() } else { 2 };
        let width = self.letters.len() * LEVELS.len();
        self.scores.clear();
        self.scores.resize(rows * width, NONE);
        for (index, &letter) in query.iter().enumerate() {
            let row = if keep_all { index } else { index % 2 };
            let previous = index.checked_sub(1).map(|before| {
                let row = if keep_all { before } else { before % 2 };
                (row, self.first[before])
            });
            if !keep_all && index >= 2 {
                self.scores[row * width..(row + 1) * width].fill(NONE);
            }
            let (low, high) = (self.first[index], self.last[index]);
            // A gap ends at a letter two or more after the first one where
            // the letter before can go.
            let start = previous.map_or(low, |(_, first)| low.min(first + 2));
            // The best score of the row before at a letter before this one,
            // and of the gap after it up to this one.
            let mut after_gap = NONE;
            for at in start..=high {
                if let Some((before, first)) = previous
                    && at >= first + 2
                {
                    let from = self.best_at(before, at - 2);
                    after_gap = (after_gap + GAP_EXTENSION).max(from + GAP_START);
                }
                if at < low || self.letters[at] != letter {
                    continue;
                }
                let bonus = self.bonuses[at];
                let Some((before, _)) = previous else {
                    let slot = self.index(row, at, level(bonus));
                    self.scores[slot] = MATCH + FIRST_TIMES * bonus;
                    continue;
                };
                // A run that starts after a gap.
                let slot = self.index(row, at, level(bonus));
                self.scores[slot] = self.scores[slot].max(after_gap + MATCH + bonus);
                // The run of the letter before goes on here.
                if at == 0 {
                    continue;
                }
                for from in 0..LEVELS.len() {
                    let score = self.scores[self.index(before, at - 1, from)];
                    if score <= NONE / 2 {
                        continue;
                    }
                    let to = from.max(level(bonus));
                    let slot = self.index(row, at, to);
                    self.scores[slot] = self.scores[slot].max(score + MATCH + LEVELS[to]);
                }
            }
        }
    }

    /// The best score in the row `row`, the last one of the query: the
    /// score, the letter of the name where it ends, the leftmost one of the
    /// best ones, and the level of its run.
    fn best(&self, row: usize) -> Option<(i32, usize, usize)> {
        let index = self.last.len().checked_sub(1)?;
        let mut best: Option<(i32, usize, usize)> = None;
        for at in self.first[index]..=self.last[index] {
            for level in 0..LEVELS.len() {
                let score = self.scores[self.index(row, at, level)];
                if score > NONE / 2 && best.is_none_or(|(top, _, _)| score > top) {
                    best = Some((score, at, level));
                }
            }
        }
        best
    }

    /// Goes back from the last letter of `query`, at the letter `end` of
    /// the name and in a run of the level `level_at_end`, through the scores
    /// of all the rows, and puts in `positions` the byte offsets of the
    /// letters where the query goes. A run that goes on is taken before a
    /// gap, and a gap as short as it can be.
    fn trace(
        &self,
        query: &[char],
        end: usize,
        level_at_end: usize,
        positions: &mut Vec<usize>,
    ) -> Option<()> {
        positions.clear();
        positions.resize(query.len(), 0);
        let (mut at, mut run) = (end, level_at_end);
        let mut score = self.scores[self.index(query.len() - 1, at, run)];
        for row in (0..query.len()).rev() {
            positions[row] = self.offsets[at];
            if row == 0 {
                break;
            }
            let bonus = self.bonuses[at];
            let mut next = None;
            if at > 0 {
                next = (0..LEVELS.len()).find_map(|from| {
                    let before = self.scores[self.index(row - 1, at - 1, from)];
                    (before > NONE / 2
                        && from.max(level(bonus)) == run
                        && before + MATCH + LEVELS[run] == score)
                        .then_some((at - 1, from, before))
                });
            }
            if next.is_none() && run == level(bonus) {
                let low = self.first[row - 1];
                next = (low..at.saturating_sub(1)).rev().find_map(|from_at| {
                    (0..LEVELS.len()).find_map(|from| {
                        let before = self.scores[self.index(row - 1, from_at, from)];
                        (before > NONE / 2
                            && before + gap(at - from_at - 1) + MATCH + bonus == score)
                            .then_some((from_at, from, before))
                    })
                });
            }
            (at, run, score) = next?;
        }
        Some(())
    }
}
