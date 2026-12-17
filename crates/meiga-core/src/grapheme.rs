//! Grapheme clusters, and how many cells each one takes, as the ConPTY that
//! meiga ships measures them in its mode of graphemes (ADR 0052): the
//! cursor of the terminal has to move as the one of ConPTY, which keeps a
//! screen of its own, or the text goes out of place.
//!
//! The rules and the tables are the ones of Windows Terminal 1.25
//! (`src/types/CodepointWidthDetector.cpp`, `_graphemeNext`), which differ
//! from UAX #29 on purpose: the rules look at two characters at a time,
//! with a state of one bit, so any pictograph joins a ZWJ before it, any
//! regional indicator joins one before it until a pair ends, and any
//! consonant joins an Indic linker before it, whatever comes before the
//! linker. A cluster takes the sum of the widths of its characters, VS16
//! as 2, at most 2.

mod tables;

use tables::{JOIN_RULES, STAGE0, STAGE1, STAGE2, STAGE3};

/// VARIATION SELECTOR-16: the character before it is shown as an emoji,
/// in colour and two cells wide.
pub const EMOJI_PRESENTATION: char = '\u{FE0F}';

/// VARIATION SELECTOR-15: the character before it is shown as text.
pub const TEXT_PRESENTATION: char = '\u{FE0E}';

/// The state of the rules after a character that ends a cluster.
const ENDS: u32 = 3;

/// The properties of a character in the tables: its width in its two high
/// bits, and its class for the rules in its four low bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Props(u8);

impl Props {
    fn of(c: char) -> Self {
        let code = c as usize;
        let s0 = usize::from(STAGE0[code >> 11]);
        let s1 = usize::from(STAGE1[s0 + ((code >> 6) & 31)]);
        let s2 = usize::from(STAGE2[s1 + ((code >> 3) & 7)]);
        Self(STAGE3[s2 + (code & 7)])
    }

    const fn class(self) -> u32 {
        (self.0 & 15) as u32
    }

    /// 0, 1 or 2 cells. The ambiguous characters take one, as ConPTY
    /// measures them without `PSEUDOCONSOLE_AMBIGUOUS_IS_WIDE`.
    const fn width(self) -> u8 {
        match self.0 >> 6 {
            3 => 1,
            width => width,
        }
    }
}

/// The cells that `c` takes on its own: 0, 1 or 2.
pub fn width(c: char) -> u8 {
    Props::of(c).width()
}

/// The width of a cluster of the characters of `text`, already split: the
/// sum of their widths, VS16 as 2, at most 2. The text of the interface,
/// which is split by UAX #29, takes these cells (ADR 0052).
pub fn cluster_width(text: &str) -> u8 {
    text.chars()
        .fold(0u8, |sum, c| sum.saturating_add(added_width(c)))
        .min(2)
}

/// The width that `c` adds to its cluster: its own, or 2 for VS16, which
/// turns the character before it into an emoji.
fn added_width(c: char) -> u8 {
    if c == EMOJI_PRESENTATION { 2 } else { width(c) }
}

/// Whether `c` adds to the width of the cluster that it joins: whether it
/// has width, or is VS16.
pub fn adds_width(c: char) -> bool {
    added_width(c) > 0
}

/// The class of most characters, such as letters, digits, CJK or box
/// drawing, in the rules: only a prepended character joins them.
const OTHER: u32 = 0;

/// The class of the regional indicators: one joins the one before it until
/// a pair ends.
const REGIONAL_INDICATOR: u32 = 3;

/// The class of the prepended characters, such as U+0600: any character but
/// a control joins one before it, and they only join another one.
const PREPEND: u32 = 4;

/// Whether `c` only joins a cluster that ends in a prepended character, as
/// most characters do, such as letters, digits, CJK or box drawing.
pub fn joins_only_prepended(c: char) -> bool {
    Props::of(c).class() == OTHER
}

/// Whether `c` is a prepended character, such as U+0600: a cluster that
/// ends in one starts with one.
pub fn is_prepended(c: char) -> bool {
    Props::of(c).class() == PREPEND
}

/// Whether `c` is a regional indicator: two of them make a flag.
pub fn is_regional_indicator(c: char) -> bool {
    Props::of(c).class() == REGIONAL_INDICATOR
}

/// A grapheme cluster measured one character at a time, as the text
/// arrives: what the rules need of its last character, and the sum of the
/// widths of all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cluster {
    last: Props,
    /// The state of the rules after the last character: 0 or 1.
    state: u32,
    /// The sum of the widths of its characters, which stops growing at 255.
    sum: u8,
}

impl Cluster {
    /// The cluster that starts with `c`.
    pub fn new(c: char) -> Self {
        Self {
            last: Props::of(c),
            state: 0,
            sum: added_width(c),
        }
    }

    /// Adds `c` to the cluster, if the rules join it to the character
    /// before. Returns whether they do: if not, `c` starts another cluster,
    /// and this one does not change.
    pub fn push(&mut self, c: char) -> bool {
        let next = Props::of(c);
        let rules = JOIN_RULES[self.state as usize][self.last.class() as usize];
        let state = (rules >> (2 * next.class())) & 3;
        if state == ENDS {
            return false;
        }
        self.last = next;
        self.state = state;
        self.sum = self.sum.saturating_add(added_width(c));
        true
    }

    /// Adds `c` to the cluster also if the rules do not join it to the
    /// character before: it joined the cluster when it came, after
    /// characters that its cell does not keep ([`crate::term`]).
    pub fn add(&mut self, c: char) {
        if !self.push(c) {
            self.last = Props::of(c);
            self.state = 0;
            self.sum = self.sum.saturating_add(added_width(c));
        }
    }

    /// The cells that it takes in the console of ConPTY: the sum of the
    /// widths of its characters, at most 2, and at least one, which every
    /// cluster takes there, also one of characters without width, such as a
    /// combining accent alone.
    pub fn cells(&self) -> u8 {
        self.sum.clamp(1, 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts of the clusters of `text`, as the terminal splits the text
    /// that it gets, and the cells of each one.
    fn measure(text: &str) -> Vec<(&str, u8)> {
        let mut clusters = Vec::new();
        let mut chars = text.char_indices().peekable();
        while let Some((start, first)) = chars.next() {
            let mut cluster = Cluster::new(first);
            let mut end = start + first.len_utf8();
            while let Some(&(at, c)) = chars.peek()
                && cluster.push(c)
            {
                end = at + c.len_utf8();
                chars.next();
            }
            clusters.push((&text[start..end], cluster.cells()));
        }
        clusters
    }

    #[test]
    fn each_cluster_takes_the_cells_that_conpty_gives_it() {
        // Measured with the ConPTY that meiga ships, in its mode of
        // graphemes: the column of the cursor after each one.
        let samples = [
            ("\u{1F44D}", 2),
            ("\u{1F44D}\u{1F3FD}", 2),
            ("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}", 2),
            ("\u{1F1EC}\u{1F1F1}", 2),
            ("\u{2764}", 1),
            ("\u{2764}\u{FE0F}", 2),
            ("\u{26A0}\u{FE0F}", 2),
            ("e\u{301}", 1),
            ("a\u{200D}\u{1F6D1}", 2),
            ("\u{261D}\u{1F3FD}", 2),
            ("\u{4E2D}", 2),
            ("a", 1),
        ];
        for (text, cells) in samples {
            assert_eq!(measure(text), [(text, cells)], "{text:?}");
        }
        // Two flags are two clusters, and a zero width space a cluster of
        // its own, which takes a cell.
        let flags = "\u{1F1EC}\u{1F1F1}\u{1F1EA}\u{1F1F8}";
        assert_eq!(measure(flags), [(&flags[..8], 2), (&flags[8..], 2)]);
        assert_eq!(measure("\u{200B}x"), [("\u{200B}", 1), ("x", 1)]);
    }

    #[test]
    fn a_cluster_without_width_still_takes_a_cell_of_the_console() {
        assert_eq!(cluster_width("\u{301}"), 0);
        assert_eq!(Cluster::new('\u{301}').cells(), 1);
        let mut space = Cluster::new(' ');
        assert!(space.push('\u{301}'));
        assert_eq!((cluster_width(" \u{301}"), space.cells()), (1, 1));
    }

    #[test]
    fn the_width_of_a_cluster_is_the_sum_of_its_characters_at_most_two() {
        assert_eq!(cluster_width("e\u{301}"), 1);
        assert_eq!(cluster_width("\u{2764}"), 1);
        // VS16 counts as 2.
        assert_eq!(cluster_width("\u{2764}\u{FE0F}"), 2);
        assert_eq!(cluster_width("\u{4E2D}\u{301}"), 2);
        assert_eq!(
            cluster_width("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}"),
            2
        );
        assert_eq!(cluster_width(""), 0);
    }

    #[test]
    fn a_character_that_does_not_join_leaves_the_cluster_as_it_was() {
        let mut cluster = Cluster::new('a');
        let before = cluster;
        assert!(!cluster.push('b'));
        assert_eq!(cluster, before);
        // The regional indicators join in pairs.
        let mut flag = Cluster::new('\u{1F1EC}');
        assert!(flag.push('\u{1F1F1}'));
        assert!(!flag.push('\u{1F1EA}'));
        assert_eq!(flag.cells(), 2);
    }

    #[test]
    fn the_widths_are_the_ones_of_the_tables() {
        assert_eq!(width('a'), 1);
        assert_eq!(width('\u{4E2D}'), 2);
        assert_eq!(width('\u{1F600}'), 2);
        assert_eq!(width('\u{301}'), 0);
        assert_eq!(width('\u{200D}'), 0);
        assert_eq!(width(EMOJI_PRESENTATION), 0);
        // Ambiguous: one cell, as outside the CJK contexts.
        assert_eq!(width('\u{2192}'), 1);
        assert_eq!(width('\u{10FFFF}'), 1);
    }

    #[test]
    fn two_ascii_characters_never_join() {
        // The terminal skips the rules for them.
        for a in ' '..='~' {
            for b in ' '..='~' {
                assert!(!Cluster::new(a).push(b), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn most_characters_only_join_a_prepended_one_which_only_joins_another_one() {
        // The terminal skips the rules for them after any other cluster.
        for state in JOIN_RULES {
            for (class, rules) in (0..).zip(state) {
                for next in [OTHER, PREPEND] {
                    let joins = (rules >> (2 * next)) & 3 != ENDS;
                    assert_eq!(joins, class == PREPEND || class >= 14, "{class} {next}");
                }
            }
        }
        // No character has the classes 14 and 15, which only fill the
        // tables.
        for c in '\0'..=char::MAX {
            assert!(Props::of(c).class() < 14, "{c:?}");
        }
    }

    #[test]
    fn the_classes_that_the_terminal_looks_at() {
        for c in ['a', '\u{E9}', '\u{4E2D}', '\u{2500}', '\u{2588}'] {
            assert!(joins_only_prepended(c), "{c:?}");
        }
        let others = ['\u{301}', '\u{200D}', '\u{2764}', '\u{1F1E6}', '\u{600}'];
        for c in others.into_iter().chain(['\u{915}', '\u{94D}', '\u{1100}']) {
            assert!(!joins_only_prepended(c), "{c:?}");
        }
        assert!(is_prepended('\u{600}') && is_prepended('\u{D4E}'));
        assert!(!is_prepended('a') && !is_prepended('\u{301}'));
        assert!(is_regional_indicator('\u{1F1E6}') && is_regional_indicator('\u{1F1FF}'));
        assert!(!is_regional_indicator('\u{1F1E5}') && !is_regional_indicator('\u{1F200}'));
    }

    #[test]
    fn the_rules_only_give_the_two_states_or_the_end() {
        // Another state would read a row that the rules do not have.
        for rules in JOIN_RULES.iter().flatten() {
            for class in 0..16 {
                assert_ne!((rules >> (2 * class)) & 3, 2, "{rules:#034b}");
            }
        }
    }

    #[test]
    fn every_character_has_properties() {
        let mut widths = [0usize; 3];
        for c in (0..=0x10FFFF).filter_map(char::from_u32) {
            widths[usize::from(width(c))] += 1;
        }
        assert!(widths.iter().all(|&count| count > 0), "{widths:?}");
    }
}
