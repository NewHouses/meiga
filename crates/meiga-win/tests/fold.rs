//! The table of the filter of the explorer (`meiga_core::search::fold`,
//! subphase 5.3), against the normalization of Windows: each Latin letter
//! that Windows decomposes (NFD) into a letter of ASCII and its marks folds to
//! that letter, in lower case, and the marks are the ones that the filter
//! leaves out.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use meiga_core::search::{fold, is_mark};
use windows_sys::Win32::Globalization::{NormalizationD, NormalizeString};

/// `c` decomposed by Windows (NFD).
fn decomposed(c: char) -> String {
    let mut buffer = [0; 2];
    let source = c.encode_utf16(&mut buffer);
    let mut out = [0_u16; 16];
    // SAFETY: the source and its length are those of `buffer`, and the
    // destination is `out`, with its length.
    let length = unsafe {
        NormalizeString(
            NormalizationD,
            source.as_ptr(),
            source.len() as i32,
            out.as_mut_ptr(),
            out.len() as i32,
        )
    };
    assert!(length > 0, "U+{:04X} could not be decomposed", c as u32);
    String::from_utf16(&out[..length as usize]).unwrap()
}

#[test]
fn the_latin_letters_that_windows_decomposes_fold_to_their_letter() {
    let mut letters = 0;
    for c in ('\u{c0}'..='\u{24f}').chain('\u{1e00}'..='\u{1eff}') {
        let nfd = decomposed(c);
        let mut parts = nfd.chars();
        let Some(base) = parts.next() else {
            continue;
        };
        let marks: Vec<char> = parts.collect();
        if marks.is_empty() || !base.is_ascii_alphabetic() {
            continue;
        }
        assert!(
            marks.iter().all(|&mark| is_mark(mark)),
            "U+{:04X}: {marks:?}",
            c as u32
        );
        assert_eq!(fold(c), base.to_ascii_lowercase(), "U+{:04X}", c as u32);
        letters += 1;
    }
    // The other 75 of the table, with a stroke, a hook or a bar, or dotless,
    // Unicode does not decompose.
    assert_eq!(letters, 488);
}
