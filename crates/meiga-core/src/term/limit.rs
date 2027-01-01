//! What the parser reads of the output (subphase 8.7, ADR 0058): each read
//! without the bytes of an OSC beyond its limit, without the end of a
//! character of UTF-8 that the read leaves incomplete, and, since the 10.2,
//! with the question of the colour scheme also as `vte` passes it on
//! ([`Intake`]).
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
//!
//! A program asks whether the theme is dark or light with `CSI ? 996 n`
//! (ADR 0067), and `vte` 0.15 only passes on the questions without a `?`:
//! this one, it drops. So it also gets it without the `?`, right after,
//! which reaches the handler in its place among the other questions of the
//! program, also in a synchronized update. An ESC ends whatever came before
//! it, so those bytes are that question wherever they are.

use memchr::memmem::Finder;
use memchr::{memchr, memchr3, memrchr, memrchr3};

/// The most bytes of the text of an OSC that `vte` gets, from the one after
/// its `]` to the one before its end: 8 MiB, as Ghostty, where the base64 of
/// a text of 6 MiB copied with OSC 52 fits.
pub const MAX_OSC: usize = 8 * 1024 * 1024;

/// What `vte` gets before the end of an OSC that was cut.
const POISON: &[u8] = b"!";

/// The question of the colour scheme, as the programs write it, and as
/// `vte` passes it on. Only its first byte is an ESC.
const QUESTION: &[u8] = b"\x1b[?996n";
const PASSED_ON: &[u8] = b"\x1b[996n";

/// How many `?` of something else a read can have before the intake looks
/// for the whole question instead ([`Questions::next_end`]).
const OTHER_MARKS: usize = 16;

const BEL: u8 = 0x07;
const CAN: u8 = 0x18;
const SUB: u8 = 0x1a;
const ESC: u8 = 0x1b;

/// Bytes of a read, or none, in whose place `vte` gets others, or none:
/// those of an OSC beyond the limit, or where a question ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patch {
    pub start: usize,
    pub end: usize,
    /// What `vte` gets there: a `!`, if the OSC ends at `end`, or the
    /// question as it passes it on.
    pub with: &'static [u8],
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
    questions: Questions,
    /// What the parser gets of the last read in another way, and what it
    /// gets of a read with that, reused at every read.
    patches: Vec<Patch>,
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
    pub fn new() -> Self {
        Self::with_max(MAX_OSC)
    }

    /// With a limit other than [`MAX_OSC`], for the tests and the fuzz
    /// target `limit`.
    pub fn with_max(max: usize) -> Self {
        Self {
            limit: OscLimit::with_max(max),
            questions: Questions::new(),
            patches: Vec::new(),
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
        self.limit.cut(bytes, &mut self.patches);
        self.questions.find(bytes, &mut self.patches);
        let mut at = at;
        let input: &[u8] = if self.patches.is_empty() && self.waiting.is_empty() {
            bytes
        } else {
            let waiting = self.waiting.len();
            at = at.map(|at| waiting + kept_at(&self.patches, at));
            self.kept.clear();
            self.kept.append(&mut self.waiting);
            keep(bytes, &self.patches, &mut self.kept);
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

    /// Reads the next bytes of the output, and leaves in `cuts`, in order,
    /// only the ones that `vte` does not get.
    pub fn cut(&mut self, bytes: &[u8], cuts: &mut Vec<Patch>) {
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
    fn go_on(&mut self, bytes: &[u8], mut at: usize, cuts: &mut Vec<Patch>) -> usize {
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
                        cuts.push(Patch {
                            start: at + self.max.saturating_sub(len),
                            end: at + text,
                            with: if end.is_some() { POISON } else { &[] },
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

/// Finds the questions of the colour scheme, also split between reads.
#[derive(Clone, Debug)]
struct Questions {
    finder: Finder<'static>,
    /// How many of the first bytes of one the last read ended with.
    started: usize,
}

impl Questions {
    fn new() -> Self {
        Self {
            finder: Finder::new(QUESTION),
            started: 0,
        }
    }

    /// Reads the next bytes of the output, and adds to `patches`, the cuts of
    /// the limit, in order, where `vte` gets each question again. A cut has
    /// no ESC, so none has a question, nor a part of one.
    fn find(&mut self, bytes: &[u8], patches: &mut Vec<Patch>) {
        let mut from = 0;
        if self.started > 0 {
            let rest = &QUESTION[self.started..];
            if bytes.len() < rest.len() && rest.starts_with(bytes) {
                self.started += bytes.len();
                return;
            }
            if bytes.starts_with(rest) {
                from = rest.len();
                pass_on(from, patches);
            }
        }
        let mut others = 0;
        while let Some(end) = self.next_end(bytes, from, &mut others) {
            from = end;
            pass_on(from, patches);
        }
        // The last ESC, if it starts one that the read leaves incomplete.
        let end = &bytes[bytes.len().saturating_sub(QUESTION.len() - 1).max(from)..];
        self.started = match memrchr(ESC, end) {
            Some(at) if QUESTION.starts_with(&end[at..]) => end.len() - at,
            _ => 0,
        };
    }

    /// Where the next question of `bytes`, from `from`, ends. `memchr` finds
    /// its `?` four times as fast as `memmem` finds all of it, and `?` is
    /// rare in most output; after [`OTHER_MARKS`] of them that are of
    /// something else, as in a text of questions, the rest goes to `memmem`.
    /// `others` counts them.
    #[inline]
    fn next_end(&self, bytes: &[u8], mut from: usize, others: &mut usize) -> Option<usize> {
        while *others < OTHER_MARKS {
            let mark = from + memchr(b'?', &bytes[from..])?;
            if let Some(start) = mark.checked_sub(2)
                && bytes[start..].starts_with(QUESTION)
            {
                return Some(start + QUESTION.len());
            }
            *others += 1;
            from = mark + 1;
        }
        let start = from + self.finder.find(&bytes[from..])?;
        Some(start + QUESTION.len())
    }
}

/// Adds to `patches`, in order, the question that ends at `at`, which `vte`
/// gets again there.
fn pass_on(at: usize, patches: &mut Vec<Patch>) {
    let index = patches.partition_point(|patch| patch.end <= at);
    patches.insert(
        index,
        Patch {
            start: at,
            end: at,
            with: PASSED_ON,
        },
    );
}

/// Adds to `into` what `vte` gets of `bytes`, the read that gave `patches`.
fn keep(bytes: &[u8], patches: &[Patch], into: &mut Vec<u8>) {
    let mut from = 0;
    for patch in patches {
        into.extend_from_slice(&bytes[from..patch.start]);
        into.extend_from_slice(patch.with);
        from = patch.end;
    }
    into.extend_from_slice(&bytes[from..]);
}

/// Where the byte `at` of a read, which is in no patch, is in what `vte`
/// gets of it ([`keep`]).
fn kept_at(patches: &[Patch], at: usize) -> usize {
    patches
        .iter()
        .take_while(|patch| patch.end <= at)
        .fold(at, |at, patch| {
            at - (patch.end - patch.start) + patch.with.len()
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
