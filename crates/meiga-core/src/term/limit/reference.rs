//! A model of the limit, which reads the output byte by byte, and the check
//! of what the parser reads ([`Intake`]) against it and against `vte`: in
//! its tests, and, with the feature `fuzzing`, in the fuzz target `limit`
//! (subphase 8.7, ADR 0058).

use alacritty_terminal::vte::{Params, Parser, Perform};

use super::{BEL, CAN, ESC, Intake, PASSED_ON, POISON, QUESTION, SUB, stays_in_the_escape};

/// Where `vte` is, for the model.
#[derive(Clone, Copy)]
enum State {
    Other,
    Escape,
    Osc { len: usize },
}

/// What `vte` gets of `output` with the limit `max`, read byte by byte, with
/// each question of the colour scheme twice, the second time as `vte`
/// passes it on.
fn model(output: &[u8], max: usize) -> Vec<u8> {
    let mut kept = Vec::with_capacity(output.len());
    let mut state = State::Other;
    for (at, &byte) in output.iter().enumerate() {
        state = match state {
            State::Other => {
                kept.push(byte);
                if byte == ESC {
                    State::Escape
                } else {
                    State::Other
                }
            }
            State::Escape => {
                kept.push(byte);
                match byte {
                    b']' => State::Osc { len: 0 },
                    _ if stays_in_the_escape(byte) => State::Escape,
                    _ => State::Other,
                }
            }
            State::Osc { len } => match byte {
                BEL | CAN | SUB | ESC => {
                    if len > max {
                        kept.extend_from_slice(POISON);
                    }
                    kept.push(byte);
                    if byte == ESC {
                        State::Escape
                    } else {
                        State::Other
                    }
                }
                _ => {
                    if len < max {
                        kept.push(byte);
                    }
                    State::Osc { len: len + 1 }
                }
            },
        };
        if output[..=at].ends_with(QUESTION) {
            kept.extend_from_slice(PASSED_ON);
        }
    }
    kept
}

/// What `vte` does with an output, call by call.
#[derive(Debug, PartialEq, Eq)]
enum Event {
    Print(char),
    Execute(u8),
    Hook(Vec<Vec<u16>>, Vec<u8>, bool, char),
    Put(u8),
    Unhook,
    Osc(Vec<Vec<u8>>, bool),
    Csi(Vec<Vec<u16>>, Vec<u8>, bool, char),
    Esc(Vec<u8>, bool, u8),
}

#[derive(Default)]
struct Events(Vec<Event>);

fn params_of(params: &Params) -> Vec<Vec<u16>> {
    params.iter().map(<[u16]>::to_vec).collect()
}

impl Perform for Events {
    fn print(&mut self, c: char) {
        self.0.push(Event::Print(c));
    }

    fn execute(&mut self, byte: u8) {
        self.0.push(Event::Execute(byte));
    }

    fn hook(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char) {
        let event = Event::Hook(params_of(params), intermediates.to_vec(), ignore, action);
        self.0.push(event);
    }

    fn put(&mut self, byte: u8) {
        self.0.push(Event::Put(byte));
    }

    fn unhook(&mut self) {
        self.0.push(Event::Unhook);
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], bell_terminated: bool) {
        let params = params.iter().map(|param| param.to_vec()).collect();
        self.0.push(Event::Osc(params, bell_terminated));
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char) {
        let event = Event::Csi(params_of(params), intermediates.to_vec(), ignore, action);
        self.0.push(event);
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], ignore: bool, byte: u8) {
        self.0
            .push(Event::Esc(intermediates.to_vec(), ignore, byte));
    }
}

/// Checks what the parser reads of `output` with the limit `max`, read in
/// parts of `sizes`, one after the other and again from the first: what it
/// gets in all, and what still waits, is what the model gives; `vte`,
/// reading it in those parts, does the same as reading it all at once; and
/// it reads no OSC longer than `max` and the `!`. Sizes of 0 count as 1; no
/// sizes, as the whole output in one read. The error says what differs.
pub fn check_limit(output: &[u8], sizes: &[usize], max: usize) -> Result<(), String> {
    let mut intake = Intake::with_max(max);
    let mut got = Vec::with_capacity(output.len());
    let mut in_parts = Events::default();
    let mut parser = Parser::new();
    let mut rest = output;
    let whole = [output.len()];
    let sizes = if sizes.is_empty() { &whole[..] } else { sizes };
    for &size in sizes.iter().cycle() {
        if rest.is_empty() {
            break;
        }
        let (piece, after) = rest.split_at(size.clamp(1, rest.len()));
        let (input, _) = intake.take(piece, None);
        got.extend_from_slice(input);
        parser.advance(&mut in_parts, input);
        rest = after;
    }
    let expected = model(output, max);
    let waiting = intake.waiting();
    if [&got[..], waiting].concat() != expected {
        return Err(format!(
            "the parser got {got:?}, with {waiting:?} waiting, and the model gives {expected:?}"
        ));
    }
    let mut at_once = Events::default();
    let mut parser = Parser::new();
    parser.advance(&mut at_once, &got);
    if in_parts.0 != at_once.0 {
        return Err(format!(
            "vte did {:?} in parts, and {:?} at once",
            in_parts.0, at_once.0
        ));
    }
    // An OSC that the output leaves open.
    parser.advance(&mut at_once, &[BEL]);
    let longest = at_once
        .0
        .iter()
        .filter_map(|event| match event {
            Event::Osc(params, _) => Some(
                params
                    .iter()
                    .map(|param| param.len() + 1)
                    .sum::<usize>()
                    .saturating_sub(1),
            ),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    if longest > max + 1 {
        return Err(format!("vte read an OSC of {longest} bytes"));
    }
    Ok(())
}
