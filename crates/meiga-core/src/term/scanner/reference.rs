//! What `vte` reads in an output, to check the scanner against it: in its
//! tests, and, with the feature `fuzzing`, in the fuzz target `scanner`
//! (subphase 8.7, ADR 0058).

use alacritty_terminal::vte::{Parser, Perform};

use super::{ESC, Kind, Report, Scanner, said};

/// What vte reads in an output: the OSCs that it ends, with their
/// parameters, as the scanner has to see them.
#[derive(Default)]
struct Reference {
    found: Vec<Report>,
    /// An OSC had the 16 parameters that vte keeps at most: the text after
    /// them is not in them.
    cut: bool,
}

impl Perform for Reference {
    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        if params.len() == 16 {
            self.cut = true;
        }
        let kind = match params.first().copied() {
            Some(b"7") => Kind::Url,
            Some(b"9") => Kind::ConEmu,
            Some(b"133") => Kind::Mark,
            Some(b"7501") => Kind::Status,
            _ => return,
        };
        // An OSC with only its number has no text.
        if params.len() < 2 {
            return;
        }
        // What the text says is read as the scanner reads it: what is
        // compared is where the OSCs are, and what their text is.
        let text = params[1..].join(&b';');
        said(kind, &text, |report| self.found.push(report));
    }
}

/// The bytes after an ESC that do not end the escape in vte: the controls,
/// which it runs, except CAN, SUB and ESC, and DEL and the bytes from 0x80,
/// which it ignores. The scanner misses an OSC after them.
const fn stays_in_the_escape(byte: u8) -> bool {
    matches!(byte, 0x00..=0x17 | 0x19 | 0x1c..=0x1f | 0x7f..=0xff)
}

/// What [`agrees_with_vte`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Agreement {
    /// The scanner found what vte read.
    Same,
    /// An OSC had more parameters than vte keeps: nothing to compare.
    Skipped,
    /// They differ: what each one found.
    Differs {
        scanner: Vec<Report>,
        vte: Vec<Report>,
    },
}

/// Whether the scanner, reading `output` in parts of `sizes`, one after the
/// other and again from the first, finds what vte reads in it. Out of what
/// it misses, the byte after an ESC that does not end the escape becomes an
/// `x`. Sizes of 0 count as 1; no sizes, as the whole output in one read.
pub fn agrees_with_vte(output: &[u8], sizes: &[usize]) -> Agreement {
    let mut output = output.to_vec();
    for at in 1..output.len() {
        if output[at - 1] == ESC && stays_in_the_escape(output[at]) {
            output[at] = b'x';
        }
    }
    let mut reference = Reference::default();
    Parser::new().advance(&mut reference, &output);
    if reference.cut {
        return Agreement::Skipped;
    }
    let mut scanner = Scanner::new();
    let mut found = Vec::new();
    let mut rest = output.as_slice();
    let whole = [output.len()];
    let sizes = if sizes.is_empty() { &whole[..] } else { sizes };
    for &size in sizes.iter().cycle() {
        if rest.is_empty() {
            break;
        }
        let (piece, after) = rest.split_at(size.clamp(1, rest.len()));
        scanner.scan(piece, |report, _| found.push(report));
        rest = after;
    }
    if found == reference.found {
        Agreement::Same
    } else {
        Agreement::Differs {
            scanner: found,
            vte: reference.found,
        }
    }
}
