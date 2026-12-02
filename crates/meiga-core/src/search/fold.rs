//! The letters as the filter compares them: without upper and lower case,
//! and without the marks of the Latin letters (subphase 5.3, ADR 0039).
//!
//! A Latin letter with a mark folds to its base letter, in lower case: the
//! accented ones (`á`, `ê`, `ñ`, `ç`, `ü`, `ő`, `ạ`…), and also the ones with
//! a stroke, a hook or a bar, which Unicode does not decompose (`ø`, `ł`,
//! `đ`, `ħ`, `ƒ`…), as the table of fzf. The other characters fold to their
//! lower case, as Rust gives it. The marks that come apart, after their
//! letter, as in a name written decomposed (NFD, as macOS writes them), do
//! not count.

/// The base letter of each character from U+00C0 to U+024F, from the
/// Latin-1 Supplement to the Latin Extended-B, in lower case; `-` for the
/// characters that are not a Latin letter with a mark. Each line has 16, as
/// the charts of Unicode, from the one in its comment.
///
/// Made from the names of Unicode: a letter called `LATIN SMALL LETTER x
/// WITH …` or `LATIN CAPITAL LETTER x WITH …` folds to `x`, as the dotless
/// `ı` and `ȷ`; but not the digraphs, as `ǅ` (`… D WITH SMALL LETTER Z WITH
/// CARON`), which are two letters. The ones that Unicode decomposes into a
/// letter and its marks are the same that this rule gives: a test of
/// `meiga-win` checks them against the normalization of Windows.
const LATIN: &str = concat!(
    "aaaaaa-ceeeeiiii", // U+00C0
    "-nooooo-ouuuuy--", // U+00D0
    "aaaaaa-ceeeeiiii", // U+00E0
    "-nooooo-ouuuuy-y", // U+00F0
    "aaaaaaccccccccdd", // U+0100
    "ddeeeeeeeeeegggg", // U+0110
    "gggghhhhiiiiiiii", // U+0120
    "ii--jjkk-lllllll", // U+0130
    "lllnnnnnn---oooo", // U+0140
    "oo--rrrrrrssssss", // U+0150
    "ssttttttuuuuuuuu", // U+0160
    "uuuuwwyyyzzzzzz-", // U+0170
    "bbbb---cc-ddd---", // U+0180
    "-ffg---ikkl--nno", // U+0190
    "oo--pp-----ttttu", // U+01A0
    "u-vyyzz---------", // U+01B0
    "-------------aai", // U+01C0
    "ioouuuuuuuuuu-aa", // U+01D0
    "aa--ggggkkoooo--", // U+01E0
    "j---gg--nnaa--oo", // U+01F0
    "aaaaeeeeiiiioooo", // U+0200
    "rrrruuuusstt--hh", // U+0210
    "nd--zzaaeeoooooo", // U+0220
    "ooyylntj--acclts", // U+0230
    "z--b--eejj-qrryy", // U+0240
);

/// The same, from U+1E00 to U+1EFF, the Latin Extended Additional, with the
/// letters of Vietnamese.
const LATIN_ADDITIONAL: &str = concat!(
    "aabbbbbbccdddddd", // U+1E00
    "ddddeeeeeeeeeeff", // U+1E10
    "gghhhhhhhhhhiiii", // U+1E20
    "kkkkkkllllllllmm", // U+1E30
    "mmmmnnnnnnnnoooo", // U+1E40
    "oooopppprrrrrrrr", // U+1E50
    "sssssssssstttttt", // U+1E60
    "ttuuuuuuuuuuvvvv", // U+1E70
    "wwwwwwwwwwxxxxyy", // U+1E80
    "zzzzzzhtwya-----", // U+1E90
    "aaaaaaaaaaaaaaaa", // U+1EA0
    "aaaaaaaaeeeeeeee", // U+1EB0
    "eeeeeeeeiiiioooo", // U+1EC0
    "oooooooooooooooo", // U+1ED0
    "oooouuuuuuuuuuuu", // U+1EE0
    "uuyyyyyyyy----yy", // U+1EF0
);

const _: () = assert!(LATIN.len() == 0x250 - 0xc0);
const _: () = assert!(LATIN_ADDITIONAL.len() == 0x100);

/// Whether `c` is a combining mark of the block Combining Diacritical Marks
/// (U+0300–U+036F): the accents of the Latin, Greek and Cyrillic letters
/// when they come apart, after their letter. They do not count, neither in
/// the filter nor in the names.
pub const fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

/// `c` as the filter compares it: in lower case, and a Latin letter with a
/// mark, its base letter. The lower case goes first: some letters of the
/// tables have their other case out of them, as `Ɓ` and `ɓ`.
pub fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    // Only `İ` has a lower case of more than one character: `i` and a mark.
    let c = c.to_lowercase().next().unwrap_or(c);
    let (table, first) = match c {
        '\u{c0}'..='\u{24f}' => (LATIN, 0xc0),
        '\u{1e00}'..='\u{1eff}' => (LATIN_ADDITIONAL, 0x1e00),
        _ => ("", 0),
    };
    match table.as_bytes().get((c as usize).wrapping_sub(first)) {
        Some(&base) if base != b'-' => char::from(base),
        _ => match c {
            // The lower case of the capitals of the tables that are out of
            // them.
            'ɓ' => 'b',
            'ɗ' => 'd',
            'ɠ' => 'g',
            'ɨ' => 'i',
            'ɲ' => 'n',
            'ɵ' => 'o',
            'ʈ' | 'ⱦ' => 't',
            'ʋ' => 'v',
            'ⱥ' => 'a',
            _ => c,
        },
    }
}
