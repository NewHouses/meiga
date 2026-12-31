//! The keys in the kitty keyboard protocol
//! (<https://sw.kovidgoyal.net/kitty/keyboard-protocol/>), with its flag
//! *disambiguate escape codes*, for the programs that ask for it
//! ([`Modes::kitty_keyboard`], ADR 0065).
//!
//! What a key writes goes as text, as in a VT terminal. The other keys, and
//! the ones that write text with Ctrl or Alt, go as `ESC [ code ; m u`, with
//! a code for each key and `m` for the modifier keys, or with the sequence
//! that they already have in a VT terminal: no two keys send the same.
//! Enter, Tab and Backspace without modifier keys still send their control
//! code, so that the user can write a command in the shell if a program ends
//! without turning the protocol off.

use super::{
    ControlKeys, KeyEncoder, KeyEvent, own_character, push_cursor_key, push_numbered_key,
    push_tilde_key, vk,
};
use crate::term::Modes;

const TAB: u16 = 9;
const ENTER: u16 = 13;
const ESCAPE: u16 = 27;
const BACKSPACE: u16 = 127;

impl KeyEncoder {
    /// What goes when the key of `event` goes down once.
    pub(super) fn push_kitty(
        &mut self,
        event: &KeyEvent,
        high_surrogate: Option<u16>,
        modes: &Modes,
        out: &mut Vec<u8>,
    ) {
        let controls = event.controls;
        if writes_text(event) {
            let text = KeyEvent {
                controls: ControlKeys::empty(),
                ..*event
            };
            self.push_vt_character(&text, high_surrogate, out);
            return;
        }
        let (alt, ctrl) = (controls.alt(), controls.ctrl());
        let modifiers = controls.parameter();
        match event.key {
            // With Alt, they are the code of a character, which Alt writes
            // when it goes up.
            vk::NUMPAD0..=vk::NUMPAD9 if alt && !ctrl => {}
            // The 5 of the numeric keypad without Num Lock.
            vk::CLEAR => push_cursor_key(out, b'E', modifiers, false),
            // F3 has a number: `ESC [ R` is also how a terminal says where
            // the cursor is.
            vk::F3 => push_tilde_key(out, 13, modifiers),
            vk::F1..=vk::F4 => {
                let last = b'P' + (event.key - vk::F1) as u8;
                push_cursor_key(out, last, modifiers, false);
            }
            key => match code(key, controls.contains(ControlKeys::ENHANCED)) {
                Some(TAB | ENTER | BACKSPACE) if modifiers == 1 => {
                    self.push_vt(event, high_surrogate, modes, out);
                }
                Some(code) => push_numbered_key(out, code, modifiers, b'u'),
                // The arrows and the other keys with a sequence in a VT
                // terminal, always the one with `ESC [`, and what has no
                // code, such as a character without a key.
                None if event.unshifted == 0 => {
                    let modes = Modes {
                        app_cursor: false,
                        ..*modes
                    };
                    self.push_vt(event, high_surrogate, &modes, out);
                }
                // A key that writes nothing alone or with AltGr, such as a
                // dead key, whose character goes with the next key.
                None if event.character == 0 && (!alt && !ctrl || controls.alt_gr()) => {}
                None => push_numbered_key(out, event.unshifted, modifiers, b'u'),
            },
        }
    }
}

/// Whether the program gets what `event` writes, as text, and not its key:
/// not with Ctrl or Alt, but with both of them, which are AltGr, if they
/// write something. A character that is not of the key ([`own_character`]),
/// or that comes without one, is always text.
fn writes_text(event: &KeyEvent) -> bool {
    let unit = event.character;
    if unit < 0x20 || unit == 0x7f {
        return false;
    }
    let (alt, ctrl) = (event.controls.alt(), event.controls.ctrl());
    !alt && !ctrl
        || alt && ctrl && unit != u16::from(b' ')
        || matches!(event.key, 0 | vk::PACKET)
        || !own_character(event.key, unit)
}

/// The code of a key that does not write text, or of one of the numeric
/// keypad, which has its own codes, also for the keys that the rest of the
/// keyboard has too. Those are the extended ones (`enhanced`), except Enter,
/// which is extended on the keypad.
fn code(key: u16, enhanced: bool) -> Option<u16> {
    Some(match key {
        vk::TAB => TAB,
        vk::RETURN if enhanced => 57414,
        vk::RETURN => ENTER,
        vk::ESCAPE => ESCAPE,
        vk::BACK => BACKSPACE,
        vk::PAUSE => 57362,
        vk::APPS => 57363,
        vk::F13..=vk::F24 => 57376 + (key - vk::F13),
        vk::NUMPAD0..=vk::NUMPAD9 => 57399 + (key - vk::NUMPAD0),
        vk::DECIMAL => 57409,
        vk::DIVIDE => 57410,
        vk::MULTIPLY => 57411,
        vk::SUBTRACT => 57412,
        vk::ADD => 57413,
        vk::SEPARATOR => 57416,
        vk::LEFT if !enhanced => 57417,
        vk::RIGHT if !enhanced => 57418,
        vk::UP if !enhanced => 57419,
        vk::DOWN if !enhanced => 57420,
        vk::PRIOR if !enhanced => 57421,
        vk::NEXT if !enhanced => 57422,
        vk::HOME if !enhanced => 57423,
        vk::END if !enhanced => 57424,
        vk::INSERT if !enhanced => 57425,
        vk::DELETE if !enhanced => 57426,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const NONE: ControlKeys = ControlKeys::empty();
    const SHIFT: ControlKeys = ControlKeys::SHIFT;
    const ALT: ControlKeys = ControlKeys::LEFT_ALT;
    const CTRL: ControlKeys = ControlKeys::LEFT_CTRL;
    const ENHANCED: ControlKeys = ControlKeys::ENHANCED;
    const NUM_LOCK: ControlKeys = ControlKeys::NUM_LOCK;

    /// AltGr: Windows adds a left Ctrl to the right Alt.
    fn alt_gr() -> ControlKeys {
        CTRL | ControlKeys::RIGHT_ALT
    }

    fn unit(character: char) -> u16 {
        u16::try_from(character).unwrap()
    }

    /// A key that writes `character`, or `\0`, and `unshifted` alone.
    fn text(key: u16, unshifted: char, character: char, controls: ControlKeys) -> KeyEvent {
        KeyEvent {
            key,
            scan: 0,
            character: unit(character),
            unshifted: unit(unshifted),
            down: true,
            controls,
            repeat: 1,
        }
    }

    /// A key that writes no text.
    fn key(key: u16, controls: ControlKeys) -> KeyEvent {
        text(key, '\0', '\0', controls)
    }

    fn encode(events: &[KeyEvent], modes: Modes) -> String {
        let modes = Modes {
            kitty_keyboard: true,
            ..modes
        };
        let mut encoder = KeyEncoder::new();
        let mut out = Vec::new();
        for event in events {
            encoder.encode(event, &modes, &mut out);
        }
        String::from_utf8(out).unwrap()
    }

    /// What the program reads while win32-input-mode, which the ConPTY turns
    /// on, stays on.
    fn kitty(events: &[KeyEvent]) -> String {
        let modes = Modes {
            win32_input: true,
            ..Modes::default()
        };
        encode(events, modes)
    }

    #[test]
    fn enter_tab_and_backspace_only_have_a_code_with_modifier_keys() {
        assert_eq!(kitty(&[text(0x0d, '\0', '\r', NONE)]), "\r");
        assert_eq!(kitty(&[text(0x0d, '\0', '\r', SHIFT)]), "\x1b[13;2u");
        assert_eq!(kitty(&[text(0x0d, '\0', '\r', ALT)]), "\x1b[13;3u");
        assert_eq!(kitty(&[text(0x0d, '\0', '\n', CTRL)]), "\x1b[13;5u");
        let line_feed = Modes {
            line_feed_new_line: true,
            ..Modes::default()
        };
        assert_eq!(encode(&[text(0x0d, '\0', '\r', NONE)], line_feed), "\r\n");
        assert_eq!(kitty(&[text(0x09, '\0', '\t', NONE)]), "\t");
        assert_eq!(kitty(&[text(0x09, '\0', '\t', SHIFT)]), "\x1b[9;2u");
        assert_eq!(kitty(&[key(0x09, CTRL)]), "\x1b[9;5u");
        assert_eq!(kitty(&[text(0x08, '\0', '\x08', NONE)]), "\x7f");
        assert_eq!(kitty(&[text(0x08, '\0', '\x7f', CTRL)]), "\x1b[127;5u");
        // Esc always has it: a program does not have to wait to know that
        // it is not the start of a sequence.
        assert_eq!(kitty(&[text(0x1b, '\0', '\x1b', NONE)]), "\x1b[27u");
        assert_eq!(kitty(&[text(0x1b, '\0', '\x1b', ALT)]), "\x1b[27;3u");
    }

    #[test]
    fn what_a_key_writes_goes_as_text() {
        assert_eq!(kitty(&[text(0x41, 'a', 'a', NONE)]), "a");
        assert_eq!(kitty(&[text(0x41, 'a', 'A', SHIFT)]), "A");
        assert_eq!(kitty(&[text(0xc0, 'ñ', 'ñ', NONE)]), "ñ");
        assert_eq!(kitty(&[text(0x20, ' ', ' ', NONE)]), " ");
        assert_eq!(kitty(&[text(0x20, ' ', ' ', SHIFT)]), " ");
        // AltGr, also as Ctrl+Alt.
        assert_eq!(kitty(&[text(0x32, '2', '@', alt_gr())]), "@");
        assert_eq!(kitty(&[text(0x45, 'e', '€', CTRL | ALT)]), "€");
        // The numeric keypad.
        assert_eq!(kitty(&[text(0x67, '7', '7', NUM_LOCK)]), "7");
        assert_eq!(kitty(&[text(0x6b, '+', '+', NONE)]), "+");
        // Only when the key goes down.
        let up = KeyEvent {
            down: false,
            ..text(0x41, 'a', 'a', NONE)
        };
        assert_eq!(kitty(&[up]), "");
        let repeated = KeyEvent {
            repeat: 3,
            ..text(0x41, 'a', 'a', NONE)
        };
        assert_eq!(kitty(&[repeated]), "aaa");
    }

    #[test]
    fn a_dead_key_writes_with_the_next_key() {
        let dead = text(0xde, '´', '\0', NONE);
        assert_eq!(kitty(&[dead, text(0x41, 'a', 'á', NONE)]), "á");
        // ´ and Enter do not join: Windows writes ´ with Enter, and then
        // the \r alone, with the key of its scan code.
        let enter = [
            dead,
            text(0x0d, '\0', '´', NONE),
            text(0x0d, '\0', '\r', NONE),
        ];
        assert_eq!(kitty(&enter), "´\r");
        // The ~ of the Spanish layout, with AltGr.
        let tilde = text(0x34, '4', '\0', alt_gr());
        assert_eq!(kitty(&[tilde, text(0x4e, 'n', 'ñ', NONE)]), "ñ");
        // With Ctrl or Alt it is a key as the others.
        assert_eq!(kitty(&[text(0xde, '´', '\0', CTRL)]), "\x1b[180;5u");
    }

    #[test]
    fn characters_without_a_key_are_text() {
        // 😀 is U+1F600: D83D DE00 in UTF-16. A program sends its halves as
        // two keys, and an IME sends characters without one.
        let half = |unit, controls| KeyEvent {
            character: unit,
            ..key(0xe7, controls)
        };
        assert_eq!(kitty(&[half(0xd83d, NONE), half(0xde00, NONE)]), "😀");
        assert_eq!(kitty(&[half(0xd83d, CTRL), half(0xde00, CTRL)]), "😀");
        // A half without the other one is lost.
        let a = text(0x41, 'a', 'a', NONE);
        assert_eq!(kitty(&[half(0xd83d, NONE), a, half(0xde00, NONE)]), "a");
        let left = key(0x25, ENHANCED);
        assert_eq!(
            kitty(&[half(0xd83d, NONE), left, half(0xde00, NONE)]),
            "\x1b[D"
        );
        assert_eq!(kitty(&[text(0, '\0', '中', NONE)]), "中");
        assert_eq!(kitty(&[text(0, '\0', '中', ALT)]), "中");
        assert_eq!(kitty(&[text(0, '\0', '\r', NONE)]), "\r");
        // A key whose character has no code of its own, with Alt: as in a
        // VT terminal.
        let emoji = |unit| KeyEvent {
            character: unit,
            ..key(0xba, ALT)
        };
        assert_eq!(kitty(&[emoji(0xd83d), emoji(0xde00)]), "\x1b😀");
    }

    #[test]
    fn the_character_of_an_alt_code_goes_when_alt_goes_up() {
        // Alt+0225 writes á. The keys of the numeric keypad write nothing.
        let digit = |digit: u16| text(0x60 + digit, '0', '\0', ALT | NUM_LOCK);
        let alt_up = KeyEvent {
            down: false,
            ..text(0x12, '\0', 'á', NUM_LOCK)
        };
        let typed = [
            key(0x12, ALT | NUM_LOCK),
            digit(0),
            digit(2),
            digit(2),
            digit(5),
            alt_up,
        ];
        assert_eq!(kitty(&typed), "á");
        // With Ctrl, they are keys.
        assert_eq!(kitty(&[text(0x62, '2', '\0', CTRL | ALT)]), "\x1b[57401;7u");
    }

    #[test]
    fn with_ctrl_or_alt_a_key_has_the_code_of_what_it_writes_alone() {
        assert_eq!(kitty(&[text(0x43, 'c', '\x03', CTRL)]), "\x1b[99;5u");
        let right = ControlKeys::RIGHT_CTRL | SHIFT;
        assert_eq!(kitty(&[text(0x43, 'c', '\x03', right)]), "\x1b[99;6u");
        assert_eq!(kitty(&[text(0x41, 'a', 'a', ALT)]), "\x1b[97;3u");
        assert_eq!(kitty(&[text(0x41, 'a', 'A', ALT | SHIFT)]), "\x1b[97;4u");
        assert_eq!(kitty(&[text(0xc0, 'ñ', '\0', CTRL)]), "\x1b[241;5u");
        assert_eq!(kitty(&[text(0x32, '2', '\0', CTRL)]), "\x1b[50;5u");
        // Ctrl+Space is a key, also with Alt; and Ctrl+Alt+A, which writes
        // nothing in the layout or its control code.
        assert_eq!(kitty(&[text(0x20, ' ', ' ', CTRL)]), "\x1b[32;5u");
        assert_eq!(kitty(&[text(0x20, ' ', ' ', CTRL | ALT)]), "\x1b[32;7u");
        assert_eq!(kitty(&[text(0x41, 'a', '\0', CTRL | ALT)]), "\x1b[97;7u");
        assert_eq!(kitty(&[text(0x41, 'a', '\x01', alt_gr())]), "\x1b[97;7u");
        // Ctrl+Break still ends a program.
        assert_eq!(kitty(&[text(0x03, '\0', '\x03', CTRL)]), "\x03");
    }

    #[test]
    fn the_keys_with_a_sequence_in_a_vt_terminal_keep_it() {
        let application = Modes {
            app_cursor: true,
            ..Modes::default()
        };
        for (code, last) in [
            (0x26, 'A'),
            (0x28, 'B'),
            (0x27, 'C'),
            (0x25, 'D'),
            (0x23, 'F'),
            (0x24, 'H'),
        ] {
            let alone = format!("\x1b[{last}");
            assert_eq!(kitty(&[key(code, ENHANCED)]), alone);
            // Also in the application cursor mode.
            assert_eq!(encode(&[key(code, ENHANCED)], application), alone);
            assert_eq!(
                kitty(&[key(code, ENHANCED | CTRL)]),
                format!("\x1b[1;5{last}")
            );
        }
        for (code, number) in [
            (0x2d, 2),
            (0x2e, 3),
            (0x21, 5),
            (0x22, 6),
            // F3 is the only one that is not as in a VT terminal, among F1
            // to F4 below.
            (0x72, 13),
            (0x74, 15),
            (0x7b, 24),
        ] {
            assert_eq!(kitty(&[key(code, ENHANCED)]), format!("\x1b[{number}~"));
            assert_eq!(
                kitty(&[key(code, ENHANCED | SHIFT)]),
                format!("\x1b[{number};2~")
            );
        }
        for (code, last) in [(0x70, 'P'), (0x71, 'Q'), (0x73, 'S')] {
            assert_eq!(kitty(&[key(code, NONE)]), format!("\x1b[{last}"));
            assert_eq!(kitty(&[key(code, ALT)]), format!("\x1b[1;3{last}"));
        }
    }

    #[test]
    fn other_keys_have_the_codes_of_the_protocol() {
        assert_eq!(kitty(&[key(0x13, NONE)]), "\x1b[57362u");
        assert_eq!(kitty(&[key(0x5d, ENHANCED)]), "\x1b[57363u");
        assert_eq!(kitty(&[key(0x7c, NONE)]), "\x1b[57376u");
        assert_eq!(kitty(&[key(0x87, SHIFT)]), "\x1b[57387;2u");
        // The modifier keys, the lock ones and the ones for the volume say
        // nothing alone.
        for code in [0x10, 0x11, 0x12, 0x14, 0x90, 0x91, 0xad, 0xae] {
            assert_eq!(kitty(&[key(code, NONE)]), "");
            assert_eq!(kitty(&[key(code, CTRL)]), "");
        }
    }

    #[test]
    fn the_numeric_keypad_has_its_own_codes() {
        // Its Enter is an extended key, and its arrows and the others
        // without Num Lock are not.
        let enter = text(0x0d, '\0', '\r', ENHANCED);
        assert_eq!(kitty(&[enter]), "\x1b[57414u");
        assert_eq!(
            kitty(&[KeyEvent {
                controls: ENHANCED | SHIFT,
                ..enter
            }]),
            "\x1b[57414;2u"
        );
        for (code, number) in [
            (0x25, 57417),
            (0x27, 57418),
            (0x26, 57419),
            (0x28, 57420),
            (0x21, 57421),
            (0x22, 57422),
            (0x24, 57423),
            (0x23, 57424),
            (0x2d, 57425),
            (0x2e, 57426),
        ] {
            assert_eq!(kitty(&[key(code, NONE)]), format!("\x1b[{number}u"));
            assert_eq!(kitty(&[key(code, CTRL)]), format!("\x1b[{number};5u"));
        }
        assert_eq!(kitty(&[key(0x0c, NONE)]), "\x1b[E");
        assert_eq!(kitty(&[key(0x0c, SHIFT)]), "\x1b[1;2E");
        // The ones that write text, with Ctrl, which writes nothing.
        for (code, alone, number) in [
            (0x60, '0', 57399),
            (0x69, '9', 57408),
            (0x6e, '.', 57409),
            (0x6f, '/', 57410),
            (0x6a, '*', 57411),
            (0x6d, '-', 57412),
            (0x6b, '+', 57413),
            (0x6c, ',', 57416),
        ] {
            assert_eq!(
                kitty(&[text(code, alone, '\0', CTRL)]),
                format!("\x1b[{number};5u")
            );
        }
    }

    #[test]
    fn no_two_keys_send_the_same() {
        // The keys that write text: Space, the digits, the letters and the
        // ones of the numeric keypad.
        let texts = (0x60..=0x6f)
            .zip("0123456789*+,-./".chars())
            .chain(
                [0x20]
                    .into_iter()
                    .chain(0x30..=0x39)
                    .chain(0x41..=0x5a)
                    .map(|code| (code, char::from(code as u8).to_ascii_lowercase())),
            )
            .map(|(code, alone)| text(code, alone, '\0', NONE));
        // The others, except Ctrl+Break, which is always the same.
        let others = (1..=0xfe)
            .filter(|key| !matches!(key, 0x03 | 0x20 | 0x30..=0x39 | 0x41..=0x5a | 0x60..=0x6f))
            .flat_map(|code| [key(code, NONE), key(code, ENHANCED)]);
        let mut sent = HashMap::new();
        for event in texts.chain(others) {
            for controls in [
                NONE,
                SHIFT,
                ALT,
                CTRL,
                SHIFT | ALT,
                SHIFT | CTRL,
                ALT | CTRL,
                SHIFT | ALT | CTRL,
            ] {
                let bytes = kitty(&[KeyEvent {
                    controls: event.controls | controls,
                    ..event
                }]);
                if bytes.is_empty() {
                    continue;
                }
                // An extended key without its own code is the same key.
                let pressed = (event.key, controls);
                let other = sent.insert(bytes.clone(), pressed);
                assert!(
                    other.is_none_or(|other| other == pressed),
                    "{other:x?} and {pressed:x?} send {bytes:?}"
                );
            }
        }
        // The ones with a sequence are there.
        assert_eq!(sent["\x1b[13;2u"], (0x0d, SHIFT));
        assert_eq!(sent["\x1b[1;8A"], (0x26, SHIFT | ALT | CTRL));
        assert_eq!(sent["\x1b[32;5u"], (0x20, CTRL));
    }
}
