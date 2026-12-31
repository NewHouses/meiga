//! What the program asked for with the kitty keyboard protocol
//! (<https://sw.kovidgoyal.net/kitty/keyboard-protocol/>), with which it can
//! tell apart keys that a VT terminal sends the same, such as Enter and
//! Shift+Enter ([`crate::input`]).
//!
//! The protocol has several enhancements, each one a flag, and a program
//! asks which ones are on to know the ones that the terminal has. meiga only
//! has the first one, *disambiguate escape codes*, and drops the others
//! (ADR 0065).
//!
//! The primary screen and the alternate one have their own flags, so that a
//! full-screen program does not change the ones of the shell. A program can
//! save them and give them back later. It is all kept here, and not in
//! `alacritty_terminal`, which can answer that they are off after a program
//! turned them on.

use alacritty_terminal::vte::ansi::{KeyboardModes, KeyboardModesApplyBehavior};

/// The flags of each screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Keyboard {
    primary: Flags,
    alternate: Flags,
}

impl Keyboard {
    /// The flags of the alternate screen, or of the primary one.
    pub const fn of(&self, alternate: bool) -> Flags {
        if alternate {
            self.alternate
        } else {
            self.primary
        }
    }

    pub const fn of_mut(&mut self, alternate: bool) -> &mut Flags {
        if alternate {
            &mut self.alternate
        } else {
            &mut self.primary
        }
    }

    /// The program left the alternate screen, which has no flags the next
    /// time, as in Windows Terminal: the next full-screen program does not
    /// get the ones of a program that did not give them back.
    pub fn leave_alternate(&mut self) {
        self.alternate = Flags::default();
    }
}

/// The flags of a screen, and the ones that programs saved. As there is only
/// one flag, each time is a bit: the lowest one is the flag in use, and the
/// others, the saved ones, from the last one to the first one. The ones
/// saved 32 times ago are lost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Flags(u32);

impl Flags {
    /// Whether *disambiguate escape codes* is on.
    pub const fn disambiguate(self) -> bool {
        self.0 & 1 != 0
    }

    /// `CSI > flags u`: saves the flags in use, and puts `flags`.
    pub fn push(&mut self, flags: KeyboardModes) {
        self.0 = self.0 << 1 | known(flags);
    }

    /// `CSI < count u`: gives back the flags that were saved `count` times
    /// ago, or none if there were not so many.
    pub fn pop(&mut self, count: u16) {
        self.0 = self.0.checked_shr(count.into()).unwrap_or(0);
    }

    /// `CSI = flags ; behavior u`: changes the flags in use.
    pub fn set(&mut self, flags: KeyboardModes, behavior: KeyboardModesApplyBehavior) {
        let flag = known(flags);
        self.0 = match behavior {
            KeyboardModesApplyBehavior::Replace => self.0 & !1 | flag,
            KeyboardModesApplyBehavior::Union => self.0 | flag,
            KeyboardModesApplyBehavior::Difference => self.0 & !flag,
        };
    }
}

/// The flag of `flags` that meiga has, as a bit.
fn known(flags: KeyboardModes) -> u32 {
    flags.contains(KeyboardModes::DISAMBIGUATE_ESC_CODES).into()
}
