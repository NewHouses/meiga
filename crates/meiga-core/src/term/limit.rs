//! What the parser reads of the output (subphase 8.7, ADR 0058): each read
//! without the bytes of an OSC beyond its limit, and without the end of a
//! character of UTF-8 that the read leaves incomplete ([`Intake`]).
//!
//! `vte` keeps the whole text of an OSC until it ends, and its memory
//! afterwards: an output that starts one and never ends it, as `ESC ] 0;`
//! and endless bytes, would fill the memory. The bytes of an OSC beyond
//! [`MAX_OSC`] do not reach `vte`, and a `!`, which no base64 has, goes
//! before its end, so that an OSC 52 that was cut copies nothing, rather
//! than a piece of its text.
//!
//! The limit follows `vte` exactly, also where the scanner does not (ADR
//! 0032). `vte` starts an OSC at a `]` right after an ESC, or after an ESC
//! and bytes that do not end the escape: the controls, which it runs, and
//! DEL and the bytes from 0x80, which it ignores, as `ESC \0 ]`; and it ends
//! it at BEL, CAN, SUB or ESC. After any ESC, `vte` is in an escape, and
//! after CAN or SUB, out of any sequence, whatever came before: except
//! after a character split between two of its reads, which `vte` 0.15
//! reads wrongly, and which it therefore never gets. So in a read not
//! longer than the limit, as meiga reads, only two OSCs can go over it: the
//! one that comes from the last read, whose end the limit looks for, and
//! the one that the read leaves open, after its last ESC, CAN or SUB, which
//! it looks for from the end of the read. Both with `memchr`, many bytes at
//! a time. A longer read, it reads ESC by ESC.

use memchr::{memchr, memchr3, memrchr3};

/// The most bytes of the text of an OSC that `vte` gets, from the one after
/// its `]` to the one before its end: 8 MiB, as Ghostty, where the base64 of
/// a text of 6 MiB copied with OSC 52 fits.
pub const MAX_OSC: usize = 8 * 1024 * 1024;

/// What `vte` gets before the end of an OSC that was cut.
const POISON: u8 = b'!';

const BEL: u8 = 0x07;
const CAN: u8 = 0x18;
const SUB: u8 = 0x1a;
const ESC: u8 = 0x1b;

/// Bytes of a read that `vte` does not get: those of an OSC beyond the
/// limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub start: usize,
    pub end: usize,
    /// The OSC ends at `end`, and `vte` gets a `!` before its end.
    pub ends: bool,
}

/// Where `vte` is, for the limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// Out of an OSC, and of an escape that can start one.
    Other,
    /// In an escape: a `]` starts an OSC.
    Escape,
    /// In the text of an OSC, after `len` bytes of it.
    Osc { len: usize },
}

/// What the parser reads of the output.
#[derive(Clone, Debug)]
pub struct Intake {
    limit: OscLimit,
    /// The bytes of the last read that the parser does not get, and what it
    /// gets of a read with them, reused at every read.
    cuts: Vec<Cut>,
    kept: Vec<u8>,
    /// The end of a character that the last read left incomplete, which the
    /// parser gets with the next one.
    waiting: Vec<u8>,
}

impl Default for Intake {
    fn default() -> Self {
        Self::new()
    }
}

impl Intake {
    pub const fn new() -> Self {
        Self::with_max(MAX_OSC)
    }

    /// With a limit other than [`MAX_OSC`], for the tests and the fuzz
    /// target `limit`.
    pub const fn with_max(max: usize) -> Self {
        Self {
            limit: OscLimit::with_max(max),
            cuts: Vec::new(),
            kept: Vec::new(),
            waiting: Vec::new(),
        }
    }

    /// What the parser reads of `bytes`, the next read of the output, and
    /// where the byte `at` of the read, which ends an OSC, is in it. `vte`
    /// 0.15 reads wrongly a character of UTF-8 split between two of its
    /// reads: with the rest of a character of two bytes in the next read,
    /// and then a byte that is not from 0x80 and one that is, it drops that
    /// first one (`Parser::advance_partial_utf8`), as the space of `á é`, or
    /// an ESC, whose sequence it then shows. So the end of a character that a
    /// read leaves incomplete waits for the next.
    pub fn take<'a>(&'a mut self, bytes: &'a [u8], at: Option<usize>) -> (&'a [u8], Option<usize>) {
        self.limit.cut(bytes, &mut self.cuts);
        let mut at = at;
        let input: &[u8] = if self.cuts.is_empty() && self.waiting.is_empty() {
            bytes
        } else {
            let waiting = self.waiting.len();
            at = at.map(|at| waiting + kept_at(&self.cuts, at));
            self.kept.clear();
            self.kept.append(&mut self.waiting);
            keep(bytes, &self.cuts, &mut self.kept);
            &self.kept
        };
        let complete = input.len() - incomplete_end(input);
        self.waiting.extend_from_slice(&input[complete..]);
        (&input[..complete], at)
    }

    /// The end of a character that the reads left incomplete, which waits
    /// for the next one.
    #[cfg(any(test, feature = "fuzzing"))]
    pub fn waiting(&self) -> &[u8] {
        &self.waiting
    }
}

/// Follows the OSCs of the output, to cut what goes over the limit.
#[derive(Clone, Debug)]
pub struct OscLimit {
    max: usize,
    state: State,
}

impl Default for OscLimit {
    fn default() -> Self {
        Self::new()
    }
}

impl OscLimit {
    pub const fn new() -> Self {
        Self::with_max(MAX_OSC)
    }

    /// With a limit other than [`MAX_OSC`], for the tests and the fuzz
    /// target `limit`.
    pub const fn with_max(max: usize) -> Self {
        Self {
            max,
            state: State::Other,
        }
    }

    /// Reads the next bytes of the output, and puts in `cuts`, in order,
    /// the ones that `vte` does not get.
    pub fn cut(&mut self, bytes: &[u8], cuts: &mut Vec<Cut>) {
        cuts.clear();
        let short = bytes.len() <= self.max;
        let mut at = self.go_on(bytes, 0, cuts);
        // Out of an OSC and of an escape, until an ESC, a CAN or a SUB.
        while at < bytes.len() {
            let rest = &bytes[at..];
            // In a short read, only the last one can start an OSC that
            // goes over the limit.
            let next = if short {
                memrchr3(ESC, CAN, SUB, rest)
            } else {
                memchr3(ESC, CAN, SUB, rest)
            };
            let Some(next) = next else {
                break;
            };
            let next = at + next;
            self.state = if bytes[next] == ESC {
                State::Escape
            } else {
                State::Other
            };
            at = self.go_on(bytes, next + 1, cuts);
        }
    }

    /// Follows `vte` from `at` while it is in an escape or in an OSC,
    /// cutting what goes over the limit, and returns where it leaves them:
    /// after the byte that ends them, or at the end of `bytes`.
    fn go_on(&mut self, bytes: &[u8], mut at: usize, cuts: &mut Vec<Cut>) -> usize {
        loop {
            match self.state {
                State::Other => return at,
                State::Escape => {
                    let Some(skipped) = bytes[at..]
                        .iter()
                        .position(|&byte| !stays_in_the_escape(byte))
                    else {
                        return bytes.len();
                    };
                    at += skipped;
                    self.state = if bytes[at] == b']' {
                        State::Osc { len: 0 }
                    } else {
                        State::Other
                    };
                    at += 1;
                }
                State::Osc { len } => {
                    if at == bytes.len() {
                        return at;
                    }
                    let rest = &bytes[at..];
                    let end = match memchr3(BEL, CAN, ESC, rest) {
                        Some(end) => Some(memchr(SUB, &rest[..end]).unwrap_or(end)),
                        None => memchr(SUB, rest),
                    };
                    let text = end.unwrap_or(rest.len());
                    let total = len.saturating_add(text);
                    if total > self.max {
                        cuts.push(Cut {
                            start: at + self.max.saturating_sub(len),
                            end: at + text,
                            ends: end.is_some(),
                        });
                    }
                    let Some(end) = end else {
                        self.state = State::Osc { len: total };
                        return bytes.len();
                    };
                    at += end;
                    self.state = if bytes[at] == ESC {
                        State::Escape
                    } else {
                        State::Other
                    };
                    at += 1;
                }
            }
        }
    }
}

/// Whether `vte` stays in an escape after `byte`: a control, which it runs,
/// except CAN and SUB, which end it; DEL and the bytes from 0x80, which it
/// ignores; and ESC, which starts it again.
const fn stays_in_the_escape(byte: u8) -> bool {
    matches!(byte, 0x00..=0x17 | 0x19 | 0x1b..=0x1f | 0x7f..=0xff)
}

/// Adds to `into` what `vte` gets of `bytes`, the read that gave `cuts`:
/// without the bytes of the cuts, and with a `!` before the end of each OSC
/// that was cut.
fn keep(bytes: &[u8], cuts: &[Cut], into: &mut Vec<u8>) {
    let mut from = 0;
    for cut in cuts {
        into.extend_from_slice(&bytes[from..cut.start]);
        if cut.ends {
            into.push(POISON);
        }
        from = cut.end;
    }
    into.extend_from_slice(&bytes[from..]);
}

/// Where the byte `at` of a read, which was not cut, is in what `vte` gets
/// of it ([`keep`]).
fn kept_at(cuts: &[Cut], at: usize) -> usize {
    cuts.iter()
        .take_while(|cut| cut.end <= at)
        .fold(at, |at, cut| {
            at - (cut.end - cut.start) + usize::from(cut.ends)
        })
}

/// How many bytes at the end of `bytes` start a character of UTF-8 that
/// they do not complete, as `vte` reads them: none, or up to 3.
fn incomplete_end(bytes: &[u8]) -> usize {
    let from = bytes.len().saturating_sub(3);
    // The first byte of the last character: not a continuation byte.
    let Some(first) = bytes[from..]
        .iter()
        .rposition(|&byte| !matches!(byte, 0x80..=0xbf))
    else {
        return 0;
    };
    let end = &bytes[from + first..];
    match std::str::from_utf8(end) {
        Err(error) if error.valid_up_to() == 0 && error.error_len().is_none() => end.len(),
        _ => 0,
    }
}

#[cfg(any(test, feature = "fuzzing"))]
pub mod reference;
#[cfg(test)]
mod tests;
