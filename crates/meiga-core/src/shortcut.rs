//! The keyboard shortcuts (ADR 0023): the keys that meiga takes for itself,
//! and what each one does.
//!
//! A shortcut is a chord, some modifier keys and a key, and an action. meiga
//! has its own, as Windows Terminal and Chrome, and the table `[shortcuts]`
//! of `config.toml` adds, changes or frees them:
//!
//! ```toml
//! [shortcuts]
//! "ctrl+t" = "new_tab"            # another shortcut for an action
//! "ctrl+6" = "none"               # Ctrl+6 reaches the program again
//! "ctrl+shift+u" = "profile_4"
//! ```
//!
//! A chord is written as in Windows Terminal: the modifier keys `ctrl`, `alt`
//! and `shift`, in any order, and a key, joined with `+`, without telling
//! capital letters from small ones. A key is a letter, a digit, `f1` to
//! `f24`, or one of the names of [`NAMES`]. Keys go by their virtual-key
//! code, which says what the key is in the layout of the keyboard, and not by
//! the character that it writes: `ctrl+shift+2` is the same chord with any
//! layout, though the 2 with Shift writes `@` in some and `"` in others.
//!
//! AltGr, which Windows gives as the left Ctrl and the right Alt, writes
//! characters: no shortcut has it, as in Windows Terminal.

use std::fmt;

use crate::input::KeyEvent;
use crate::language;
use crate::phrase;

/// The virtual-key codes that the shortcuts of meiga use.
const VK_TAB: u16 = 0x09;
const VK_SPACE: u16 = 0x20;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_UP: u16 = 0x26;
const VK_DOWN: u16 = 0x28;
const VK_INSERT: u16 = 0x2d;
const VK_DELETE: u16 = 0x2e;
const VK_APPS: u16 = 0x5d;
const VK_NUMPAD0: u16 = 0x60;
const VK_NUMPAD9: u16 = 0x69;
const VK_ADD: u16 = 0x6b;
const VK_SUBTRACT: u16 = 0x6d;
const VK_F1: u16 = 0x70;
const VK_F4: u16 = 0x73;
const VK_F10: u16 = 0x79;
const VK_F24: u16 = 0x87;
const VK_OEM_PLUS: u16 = 0xbb;
const VK_OEM_COMMA: u16 = 0xbc;
const VK_OEM_MINUS: u16 = 0xbd;

/// The names of the keys that are not a letter, a digit nor a function key,
/// with their virtual-key codes: the ones of Windows Terminal, without the
/// keys of the browser. `plus`, `comma`, `minus` and `period` are the keys
/// that write those characters in any layout; the keys of the numeric
/// keypad also have names, from `numpad0` (or `numpad_0`) to `numpad9`.
pub const NAMES: [(&str, u16); 32] = [
    ("enter", 0x0d),
    ("tab", VK_TAB),
    ("space", VK_SPACE),
    ("backspace", 0x08),
    ("menu", VK_APPS),
    ("app", VK_APPS),
    ("insert", VK_INSERT),
    ("delete", VK_DELETE),
    ("home", VK_HOME),
    ("end", VK_END),
    ("pgdn", VK_NEXT),
    ("pagedown", VK_NEXT),
    ("pgup", VK_PRIOR),
    ("pageup", VK_PRIOR),
    ("esc", 0x1b),
    ("escape", 0x1b),
    ("left", 0x25),
    ("right", 0x27),
    ("up", VK_UP),
    ("down", VK_DOWN),
    ("numpad_plus", VK_ADD),
    ("numpad_add", VK_ADD),
    ("numpad_minus", VK_SUBTRACT),
    ("numpad_subtract", VK_SUBTRACT),
    ("numpad_multiply", 0x6a),
    ("numpad_divide", 0x6f),
    ("numpad_period", 0x6e),
    ("numpad_decimal", 0x6e),
    ("plus", VK_OEM_PLUS),
    ("comma", VK_OEM_COMMA),
    ("minus", VK_OEM_MINUS),
    ("period", 0xbe),
];

/// A chord: the modifier keys that are down, and the key that goes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    /// [`Chord::CTRL`], [`Chord::ALT`] and [`Chord::SHIFT`], or none.
    modifiers: u8,
    /// The virtual-key code of the key.
    key: u16,
}

impl Chord {
    pub const CTRL: u8 = 1;
    pub const ALT: u8 = 2;
    pub const SHIFT: u8 = 4;

    pub const fn new(modifiers: u8, key: u16) -> Self {
        Self {
            modifiers: modifiers & (Self::CTRL | Self::ALT | Self::SHIFT),
            key,
        }
    }

    /// The chord of a key that goes down, or `None` if no shortcut can have
    /// it: a character without a key, from an IME or the emoji panel, or a
    /// key with AltGr.
    pub const fn of(event: &KeyEvent) -> Option<Self> {
        let controls = event.controls;
        if event.key == 0 || controls.alt_gr() {
            return None;
        }
        let mut modifiers = 0;
        if controls.ctrl() {
            modifiers |= Self::CTRL;
        }
        if controls.alt() {
            modifiers |= Self::ALT;
        }
        if controls.shift() {
            modifiers |= Self::SHIFT;
        }
        Some(Self::new(modifiers, event.key))
    }

    /// The chord that a key says while the settings page waits for a
    /// shortcut (ADR 0066), or why it cannot be one. `None` says nothing
    /// yet: a modifier key waits for the key that goes with it.
    ///
    /// The page takes fewer chords than `config.toml`: there, whoever writes
    /// `"a" = "new_tab"` knows that no program will get that letter; here, a
    /// key that is pressed by mistake would be lost.
    pub fn pressed(event: &KeyEvent) -> Option<Result<Self, Refusal>> {
        // The modifier keys, the ones of Windows, and the locks.
        let waits = matches!(
            event.key,
            0 | 0x10..=0x12 | 0x14 | 0x5b | 0x5c | 0x90 | 0x91
        );
        if !event.down || waits {
            return None;
        }
        let Some(chord) = Self::of(event) else {
            return Some(Err(Refusal::AltGr));
        };
        if chord.written().is_none() {
            return Some(Err(Refusal::NoName));
        }
        // The keys that shortcuts have without Ctrl nor Alt, in meiga and in
        // Windows Terminal: the function keys, Menu, and, with Shift, the
        // ones that move, insert and delete.
        let is_free = match chord.key {
            VK_APPS | VK_F1..=VK_F24 => true,
            VK_PRIOR..=VK_DOWN | VK_INSERT | VK_DELETE => chord.modifiers & Self::SHIFT != 0,
            _ => false,
        };
        Some(
            if is_free || chord.modifiers & (Self::CTRL | Self::ALT) != 0 {
                Ok(chord)
            } else {
                Err(Refusal::Plain)
            },
        )
    }

    /// Reads a chord written as in Windows Terminal, such as `ctrl+shift+t`.
    /// The blanks around each part do not count.
    pub fn parse(text: &str) -> Result<Self, ChordError> {
        let mut modifiers = 0;
        let mut key = None;
        for part in text.split('+') {
            let part = part.trim();
            if part.is_empty() {
                return Err(ChordError::Empty);
            }
            if part.eq_ignore_ascii_case("ctrl") {
                modifiers |= Self::CTRL;
            } else if part.eq_ignore_ascii_case("alt") {
                modifiers |= Self::ALT;
            } else if part.eq_ignore_ascii_case("shift") {
                modifiers |= Self::SHIFT;
            } else if part.eq_ignore_ascii_case("win") {
                return Err(ChordError::Windows);
            } else {
                let code = key_code(part).ok_or_else(|| ChordError::Unknown(part.to_owned()))?;
                if key.replace(code).is_some() {
                    return Err(ChordError::TwoKeys);
                }
            }
        }
        let key = key.ok_or(ChordError::NoKey)?;
        // Windows closes the window with Alt+F4 and, with Alt+Space, asks
        // the window for its menu, which meiga opens below the bar: they
        // never reach meiga as keys (ADR 0014 and ADR 0027).
        if modifiers & (Self::ALT | Self::CTRL) == Self::ALT && matches!(key, VK_F4 | VK_SPACE) {
            return Err(ChordError::ForWindows);
        }
        Ok(Self::new(modifiers, key))
    }

    /// The chord as `config.toml` writes it, such as `ctrl+shift+t`, which
    /// [`Chord::parse`] reads back; or `None` if the file cannot have it: its
    /// key has no name, or the chord is for Windows.
    pub fn written(self) -> Option<String> {
        let mut text = String::new();
        for (modifier, name) in [
            (Self::CTRL, "ctrl+"),
            (Self::SHIFT, "shift+"),
            (Self::ALT, "alt+"),
        ] {
            if self.modifiers & modifier != 0 {
                text.push_str(name);
            }
        }
        match self.key {
            key @ (0x30..=0x39 | 0x41..=0x5a) => {
                text.push(char::from(key as u8).to_ascii_lowercase());
            }
            key @ VK_F1..=VK_F24 => text.push_str(&format!("f{}", key - VK_F1 + 1)),
            key @ VK_NUMPAD0..=VK_NUMPAD9 => {
                text.push_str(&format!("numpad{}", key - VK_NUMPAD0));
            }
            key => text.push_str(NAMES.iter().find(|&&(_, code)| code == key)?.0),
        }
        (Self::parse(&text) == Ok(self)).then_some(text)
    }
}

/// The names with which a chord shows the keys that are not a letter, a
/// digit, a function key nor a digit of the numeric keypad, in English and in
/// Galician.
const SHOWN: [(u16, &str, &str); 25] = [
    (0x0d, "Enter", "Intro"),
    (VK_TAB, "Tab", "Tab"),
    (VK_SPACE, "Space", "Espazo"),
    (0x08, "Backspace", "Retroceso"),
    (VK_APPS, "Menu", "Menú"),
    (VK_INSERT, "Insert", "Inserir"),
    (VK_DELETE, "Delete", "Supr"),
    (VK_HOME, "Home", "Inicio"),
    (VK_END, "End", "Fin"),
    (VK_NEXT, "PgDn", "AvPáx"),
    (VK_PRIOR, "PgUp", "RePáx"),
    (0x1b, "Esc", "Esc"),
    (0x25, "Left", "Esquerda"),
    (0x27, "Right", "Dereita"),
    (VK_UP, "Up", "Arriba"),
    (VK_DOWN, "Down", "Abaixo"),
    (VK_ADD, "Num +", "Num +"),
    (VK_SUBTRACT, "Num -", "Num -"),
    (0x6a, "Num *", "Num *"),
    (0x6f, "Num /", "Num /"),
    (0x6e, "Num .", "Num ."),
    (VK_OEM_PLUS, "Plus", "Máis"),
    (VK_OEM_COMMA, "Comma", "Coma"),
    (VK_OEM_MINUS, "Minus", "Menos"),
    (0xbe, "Period", "Punto"),
];

impl fmt::Display for Chord {
    /// The chord as Windows Terminal shows it in its menus: its modifier
    /// keys, Ctrl, Shift and Alt in that order (`_FormatOverrideShortcutText`
    /// in `TerminalPage.cpp` of v1.25.3131.0), and its key, joined with `+`,
    /// as `Ctrl+Shift+T`. A key that no chord of `config.toml` can have
    /// shows its virtual-key code.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (modifier, name) in [
            (Self::CTRL, "Ctrl"),
            (Self::SHIFT, language::pick("Shift", "Maiús")),
            (Self::ALT, "Alt"),
        ] {
            if self.modifiers & modifier != 0 {
                write!(f, "{name}+")?;
            }
        }
        match self.key {
            // A letter or a digit, whose code is its capital in ASCII.
            key @ (0x30..=0x39 | 0x41..=0x5a) => write!(f, "{}", char::from(key as u8)),
            key @ VK_F1..=VK_F24 => write!(f, "F{}", key - VK_F1 + 1),
            key @ VK_NUMPAD0..=VK_NUMPAD9 => write!(f, "Num {}", key - VK_NUMPAD0),
            key => match SHOWN.iter().find(|&&(code, ..)| code == key) {
                Some((_, english, galician)) => f.write_str(language::pick(english, galician)),
                None => write!(f, "{key:#04x}"),
            },
        }
    }
}

/// Why some text is not a chord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChordError {
    /// There is nothing between two `+`, or before or after one.
    Empty,
    /// It has only modifier keys.
    NoKey,
    /// It has more than one key, as `ctrl+a+b`.
    TwoKeys,
    /// This part is not a modifier key nor the name of a key.
    Unknown(String),
    /// It has a Windows key.
    Windows,
    /// It is Alt+F4 or Alt+Space, with Shift or without it.
    ForWindows,
}

impl fmt::Display for ChordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str(language::pick(
                "a part is empty (the key + is `plus`)",
                "unha parte está baleira (a tecla + é `plus`)",
            )),
            Self::NoKey => f.write_str(language::pick(
                "it has no key, only modifier keys",
                "non ten ningunha tecla, só teclas modificadoras",
            )),
            Self::TwoKeys => f.write_str(language::pick(
                "it has more than one key",
                "ten máis dunha tecla",
            )),
            Self::Unknown(part) => write!(f, "`{part}` is not a key"),
            Self::Windows => f.write_str(language::pick(
                "the Windows keys are for Windows",
                "as teclas de Windows son para Windows",
            )),
            Self::ForWindows => f.write_str(language::pick(
                "Alt+F4 and Alt+Space are for Windows",
                "Alt+F4 e Alt+Espazo son para Windows",
            )),
        }
    }
}

/// Why a chord that is pressed in the settings page is not a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It has AltGr, which writes characters.
    AltGr,
    /// `config.toml` cannot write it: its key has no name.
    NoName,
    /// It has neither Ctrl nor Alt, and the programs need its key.
    Plain,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AltGr => language::pick(
                "AltGr writes characters, so no shortcut has it.",
                "AltGr escribe caracteres, así que ningún atallo a leva.",
            ),
            Self::NoName => language::pick(
                "config.toml has no name for that key.",
                "config.toml non ten nome para esa tecla.",
            ),
            Self::Plain => language::pick(
                "The programs need that key: press it with Ctrl or Alt.",
                "Os programas precisan esa tecla: prémea con Ctrl ou Alt.",
            ),
        })
    }
}

/// The virtual-key code of the key named `name`, without telling capital
/// letters from small ones.
fn key_code(name: &str) -> Option<u16> {
    let bytes = name.as_bytes();
    if let [byte] = bytes {
        return match byte.to_ascii_uppercase() {
            byte @ (b'0'..=b'9' | b'A'..=b'Z') => Some(u16::from(byte)),
            _ => None,
        };
    }
    if let Some(number) = strip_prefix_ignore_case(name, "f").and_then(number) {
        return match number {
            1..=24 => Some(VK_F1 + number - 1),
            _ => None,
        };
    }
    if let Some(digit) = strip_prefix_ignore_case(name, "numpad")
        .map(|rest| rest.strip_prefix('_').unwrap_or(rest))
        .and_then(number)
    {
        return match digit {
            0..=9 => Some(VK_NUMPAD0 + digit),
            _ => None,
        };
    }
    NAMES
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(name))
        .map(|&(_, code)| code)
}

/// `text` without `prefix` at its start, if it starts with it, telling no
/// capital letters from small ones.
fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let start = text.get(..prefix.len())?;
    start
        .eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// The number that `digits` writes, if they are only digits, and not too
/// many.
fn number(digits: &str) -> Option<u16> {
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// What a shortcut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Open a tab with the default profile, as the button +.
    NewTab,
    /// Close the tab that is shown.
    CloseTab,
    /// Show the next tab, or the first after the last one.
    NextTab,
    /// Show the previous tab, or the last before the first one.
    PreviousTab,
    /// Show the tab at this place of the bar, from 0: `tab_1` is `Tab(0)`.
    /// If there is no tab there, nothing happens.
    Tab(u16),
    /// Show the last tab.
    LastTab,
    /// Open a tab with the profile at this place of the menu of the
    /// profiles, from 0: `profile_1` is `Profile(0)`.
    Profile(u16),
    /// Open the menu of the profiles, as the button next to +.
    ProfileMenu,
    /// Open the menu of the tab that is shown, below its tab.
    TabMenu,
    /// Rename the tab that is shown, as its menu: its name is edited in its
    /// tab.
    RenameTab,
    /// Duplicate the tab that is shown, as its menu.
    DuplicateTab,
    /// Close all the tabs but the one that is shown, as its menu.
    CloseOtherTabs,
    /// Close the tabs on the right of the one that is shown, as its menu.
    CloseTabsToTheRight,
    /// Open the explorer in the folder of the tab that is shown, or close
    /// it, as the button of the bar with a folder (subphase 5.2).
    Explorer,
    /// Open the menu of the group of the tab that is shown, or of the
    /// nearest group, below its label (subphase 6.3).
    GroupMenu,
    /// Copy the selection, if there is one: without it, the key goes to the
    /// program.
    Copy,
    /// Paste the clipboard.
    Paste,
    /// Move the view of the history a row up, or down, a page up, or down,
    /// or to its start, or to its end. On the alternate screen, which has no
    /// history, the key goes to the program.
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    ScrollToTop,
    ScrollToBottom,
    /// Make the font a point bigger or smaller, or bring it back to its
    /// size.
    ZoomIn,
    ZoomOut,
    ZoomReset,
    /// Go from the dark theme to the light one, or back, as the button of
    /// the bar with a disc half filled (subphase 10.2).
    SwitchMode,
    /// Open the settings page, or close it, as the button of the bar with a
    /// gear (subphase 10.1).
    Settings,
    /// Open `config.toml`, as the menu of the profiles, creating it first
    /// with an example if it is not there (subphase 8.4).
    OpenConfig,
}

/// The actions without a number: each one with its name, as `config.toml`
/// writes it, and with its title in English and in Galician, as the settings
/// page shows it (subphase 10.1).
const ACTIONS: [(&str, Action, &str, &str); 27] = [
    ("new_tab", Action::NewTab, "New tab", "Nova tab"),
    ("close_tab", Action::CloseTab, "Close tab", "Pechar a tab"),
    ("next_tab", Action::NextTab, "Next tab", "Tab seguinte"),
    (
        "previous_tab",
        Action::PreviousTab,
        "Previous tab",
        "Tab anterior",
    ),
    ("last_tab", Action::LastTab, "Last tab", "Última tab"),
    (
        "profile_menu",
        Action::ProfileMenu,
        "Menu of the profiles",
        "Menú dos perfís",
    ),
    (
        "tab_menu",
        Action::TabMenu,
        "Menu of the tab",
        "Menú da tab",
    ),
    (
        "rename_tab",
        Action::RenameTab,
        "Rename tab",
        "Renomear a tab",
    ),
    (
        "duplicate_tab",
        Action::DuplicateTab,
        "Duplicate tab",
        "Duplicar a tab",
    ),
    (
        "close_other_tabs",
        Action::CloseOtherTabs,
        "Close other tabs",
        "Pechar as outras tabs",
    ),
    (
        "close_tabs_to_the_right",
        Action::CloseTabsToTheRight,
        "Close tabs to the right",
        "Pechar as tabs da dereita",
    ),
    ("explorer", Action::Explorer, "Explorer", "Explorador"),
    (
        "group_menu",
        Action::GroupMenu,
        "Menu of the group",
        "Menú do grupo",
    ),
    ("copy", Action::Copy, "Copy", "Copiar"),
    ("paste", Action::Paste, "Paste", "Pegar"),
    (
        "scroll_up",
        Action::ScrollUp,
        "Scroll up",
        "Subir unha liña",
    ),
    (
        "scroll_down",
        Action::ScrollDown,
        "Scroll down",
        "Baixar unha liña",
    ),
    (
        "scroll_page_up",
        Action::ScrollPageUp,
        "Scroll up a page",
        "Subir unha páxina",
    ),
    (
        "scroll_page_down",
        Action::ScrollPageDown,
        "Scroll down a page",
        "Baixar unha páxina",
    ),
    (
        "scroll_to_top",
        Action::ScrollToTop,
        "Scroll to the top",
        "Ir ao principio",
    ),
    (
        "scroll_to_bottom",
        Action::ScrollToBottom,
        "Scroll to the bottom",
        "Ir ao final",
    ),
    (
        "zoom_in",
        Action::ZoomIn,
        "Bigger text",
        "Texto máis grande",
    ),
    (
        "zoom_out",
        Action::ZoomOut,
        "Smaller text",
        "Texto máis pequeno",
    ),
    (
        "zoom_reset",
        Action::ZoomReset,
        "Text at its size",
        "Voltar ao tamaño do texto",
    ),
    (
        "switch_mode",
        Action::SwitchMode,
        "Switch between dark and light",
        "Cambiar entre escuro e claro",
    ),
    ("settings", Action::Settings, "Settings", "Configuración"),
    (
        "open_config",
        Action::OpenConfig,
        "Open config.toml",
        "Abrir config.toml",
    ),
];

/// How many tabs and how many profiles have a shortcut of meiga by their
/// place: the 9 is for the last tab.
const TABS: u16 = 8;
const PROFILES: u16 = 9;

/// The name of the action that frees a chord: the key goes to the program.
pub const NONE: &str = "none";

impl Action {
    /// Reads the name of an action, as `config.toml` writes it: `none`, which
    /// frees the chord, is `Ok(None)`.
    pub fn parse(name: &str) -> Result<Option<Self>, ActionError> {
        if name == NONE {
            return Ok(None);
        }
        if let Some((_, action, ..)) = ACTIONS.iter().find(|(known, ..)| *known == name) {
            return Ok(Some(*action));
        }
        let numbered = |prefix: &str, action: fn(u16) -> Self| {
            let digits = name.strip_prefix(prefix)?;
            Some(match number(digits) {
                Some(0) => Err(ActionError::FromOne),
                Some(place) => Ok(Some(action(place - 1))),
                None => Err(ActionError::Unknown),
            })
        };
        numbered("tab_", Self::Tab)
            .or_else(|| numbered("profile_", Self::Profile))
            .unwrap_or(Err(ActionError::Unknown))
    }

    /// Its name, as `config.toml` writes it, which [`Action::parse`] reads
    /// back.
    pub fn name(self) -> String {
        match self {
            Self::Tab(place) => format!("tab_{}", u32::from(place) + 1),
            Self::Profile(place) => format!("profile_{}", u32::from(place) + 1),
            _ => self.known().0.to_owned(),
        }
    }

    /// What it does, as the settings page shows it (subphase 10.1).
    pub fn title(self) -> String {
        match self {
            Self::Tab(place) => format!("Tab {}", u32::from(place) + 1),
            Self::Profile(place) => {
                phrase!(
                    "New tab with profile {}",
                    "Nova tab co perfil {}",
                    u32::from(place) + 1
                )
            }
            _ => self.known().1.to_owned(),
        }
    }

    /// The name and the title of an action without a number.
    fn known(self) -> (&'static str, &'static str) {
        ACTIONS
            .iter()
            .find(|(_, action, ..)| *action == self)
            .map_or(("", ""), |&(name, _, english, galician)| {
                (name, language::pick(english, galician))
            })
    }

    /// All the actions, in the order in which the settings page shows them:
    /// the ones without a number, the tabs that have a shortcut of meiga by
    /// their place, and the profiles that do. The ones of a later place,
    /// which only the file can give a shortcut, are not here.
    pub fn all() -> impl Iterator<Item = Self> {
        ACTIONS
            .iter()
            .map(|&(_, action, ..)| action)
            .chain((0..TABS).map(Self::Tab))
            .chain((0..PROFILES).map(Self::Profile))
    }

    /// Whether it goes on while its key is held down: the next and the
    /// previous tab, the history and the zoom. Opening or closing tabs does
    /// not, nor pasting.
    pub const fn repeats(self) -> bool {
        matches!(
            self,
            Self::NextTab
                | Self::PreviousTab
                | Self::ScrollUp
                | Self::ScrollDown
                | Self::ScrollPageUp
                | Self::ScrollPageDown
                | Self::ScrollToTop
                | Self::ScrollToBottom
                | Self::ZoomIn
                | Self::ZoomOut
        )
    }
}

/// Why a name is not an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    Unknown,
    /// `tab_0` or `profile_0`.
    FromOne,
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unknown => language::pick("is not an action", "non é unha acción"),
            Self::FromOne => language::pick(
                "is not an action: the tabs and the profiles count from 1",
                "non é unha acción: as tabs e os perfís cóntanse desde 1",
            ),
        })
    }
}

/// A shortcut of `config.toml`: a chord, and its action, or `None` if the
/// chord is free, and its key goes to the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub chord: Chord,
    pub action: Option<Action>,
}

/// The shortcuts of the window: an action for each chord that meiga takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcuts {
    list: Vec<(Chord, Action)>,
}

impl Default for Shortcuts {
    /// The shortcuts of meiga, without a file.
    fn default() -> Self {
        Self { list: defaults() }
    }
}

impl Shortcuts {
    /// The shortcuts of meiga with the ones of `entries` over them: an entry
    /// with an action gives it to its chord, and one without frees it.
    pub fn new(entries: &[Entry]) -> Self {
        let mut list = defaults();
        for entry in entries {
            list.retain(|(chord, _)| *chord != entry.chord);
            if let Some(action) = entry.action {
                list.push((entry.chord, action));
            }
        }
        Self { list }
    }

    /// The action of `chord`, if meiga takes it.
    pub fn action(&self, chord: Chord) -> Option<Action> {
        self.list
            .iter()
            .find(|(known, _)| *known == chord)
            .map(|&(_, action)| action)
    }

    /// All the chords that meiga takes, and their actions.
    pub fn list(&self) -> &[(Chord, Action)] {
        &self.list
    }

    /// The first chord that does `action`, if one does: the one that the
    /// menus and the tooltips show. The chords of meiga go first, unless
    /// `config.toml` freed them or gave them another action; then the ones
    /// of the file, in its order.
    pub fn chord_of(&self, action: Action) -> Option<Chord> {
        self.list
            .iter()
            .find(|&&(_, known)| known == action)
            .map(|&(chord, _)| chord)
    }
}

/// The shortcuts of meiga: the ones of Windows Terminal for the tabs, the
/// profiles, the menus, copying and pasting, the history, the zoom, its
/// settings and its file of settings, which opens `config.toml`; the ones of
/// Chrome to show a tab by its place, the last one, the previous one and the
/// next one; Ctrl+Shift+R, which renames the tab that is shown;
/// Ctrl+Shift+E, which opens the explorer, as in Visual Studio Code;
/// Ctrl+Shift+G, which opens the menu of a group of tabs; and Ctrl+Shift+L,
/// which goes from dark to light, or back. Ctrl+T and Ctrl+W go to the
/// program.
fn defaults() -> Vec<(Chord, Action)> {
    const CTRL: u8 = Chord::CTRL;
    const SHIFT: u8 = Chord::SHIFT;
    let key = |modifiers, key: u8| Chord::new(modifiers, u16::from(key));
    let mut list = vec![
        (key(CTRL | SHIFT, b'T'), Action::NewTab),
        (key(CTRL | SHIFT, b'W'), Action::CloseTab),
        (Chord::new(CTRL, VK_TAB), Action::NextTab),
        (Chord::new(CTRL | SHIFT, VK_TAB), Action::PreviousTab),
        (Chord::new(CTRL, VK_NEXT), Action::NextTab),
        (Chord::new(CTRL, VK_PRIOR), Action::PreviousTab),
        (key(CTRL, b'9'), Action::LastTab),
        (Chord::new(CTRL | SHIFT, VK_SPACE), Action::ProfileMenu),
        (Chord::new(0, VK_APPS), Action::TabMenu),
        (Chord::new(SHIFT, VK_APPS), Action::TabMenu),
        (Chord::new(SHIFT, VK_F10), Action::TabMenu),
        (key(CTRL | SHIFT, b'R'), Action::RenameTab),
        (key(CTRL | SHIFT, b'D'), Action::DuplicateTab),
        (key(CTRL | SHIFT, b'E'), Action::Explorer),
        (key(CTRL | SHIFT, b'G'), Action::GroupMenu),
        (key(CTRL, b'C'), Action::Copy),
        (key(CTRL | SHIFT, b'C'), Action::Copy),
        (key(CTRL, b'V'), Action::Paste),
        (key(CTRL | SHIFT, b'V'), Action::Paste),
        (Chord::new(CTRL | SHIFT, VK_UP), Action::ScrollUp),
        (Chord::new(CTRL | SHIFT, VK_DOWN), Action::ScrollDown),
        (Chord::new(SHIFT, VK_PRIOR), Action::ScrollPageUp),
        (Chord::new(CTRL | SHIFT, VK_PRIOR), Action::ScrollPageUp),
        (Chord::new(SHIFT, VK_NEXT), Action::ScrollPageDown),
        (Chord::new(CTRL | SHIFT, VK_NEXT), Action::ScrollPageDown),
        (Chord::new(CTRL | SHIFT, VK_HOME), Action::ScrollToTop),
        (Chord::new(CTRL | SHIFT, VK_END), Action::ScrollToBottom),
        (Chord::new(CTRL, VK_OEM_PLUS), Action::ZoomIn),
        (Chord::new(CTRL, VK_ADD), Action::ZoomIn),
        (Chord::new(CTRL, VK_OEM_MINUS), Action::ZoomOut),
        (Chord::new(CTRL, VK_SUBTRACT), Action::ZoomOut),
        (key(CTRL, b'0'), Action::ZoomReset),
        (Chord::new(CTRL, VK_NUMPAD0), Action::ZoomReset),
        (key(CTRL | SHIFT, b'L'), Action::SwitchMode),
        (Chord::new(CTRL, VK_OEM_COMMA), Action::Settings),
        (Chord::new(CTRL | SHIFT, VK_OEM_COMMA), Action::OpenConfig),
    ];
    let digit = |modifiers, place| Chord::new(modifiers, u16::from(b'1') + place);
    list.extend((0..TABS).map(|place| (digit(CTRL, place), Action::Tab(place))));
    list.extend((0..PROFILES).map(|place| (digit(CTRL | SHIFT, place), Action::Profile(place))));
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::ControlKeys;

    const CTRL: u8 = Chord::CTRL;
    const ALT: u8 = Chord::ALT;
    const SHIFT: u8 = Chord::SHIFT;

    fn chord(text: &str) -> Chord {
        Chord::parse(text).unwrap()
    }

    fn event(key: u16, controls: ControlKeys) -> KeyEvent {
        KeyEvent {
            key,
            scan: 0,
            character: 0,
            unshifted: 0,
            down: true,
            controls,
            repeat: 1,
        }
    }

    #[test]
    fn chords_are_written_as_in_windows_terminal() {
        assert_eq!(chord("ctrl+shift+t"), Chord::new(CTRL | SHIFT, 0x54));
        // In any order, with capital letters and blanks.
        assert_eq!(chord("Shift + CTRL + T"), chord("ctrl+shift+t"));
        // A modifier key twice is the same.
        assert_eq!(chord("ctrl+ctrl+t"), chord("ctrl+t"));
        assert_eq!(chord("alt+shift+1"), Chord::new(ALT | SHIFT, 0x31));
        assert_eq!(chord("f1"), Chord::new(0, 0x70));
        assert_eq!(chord("ctrl+F24"), Chord::new(CTRL, 0x87));
        assert_eq!(chord("numpad7"), chord("numpad_7"));
        assert_eq!(chord("numpad_7"), Chord::new(0, 0x67));
        assert_eq!(chord("ctrl+pgup"), chord("ctrl+PageUp"));
        assert_eq!(chord("menu"), chord("app"));
        assert_eq!(chord("ctrl+plus"), Chord::new(CTRL, VK_OEM_PLUS));
        assert_eq!(chord("ctrl+numpad_add"), chord("ctrl+numpad_plus"));
        // Alt+F4 with Ctrl is not the one of Windows.
        assert_eq!(chord("ctrl+alt+f4"), Chord::new(CTRL | ALT, VK_F4));
        for (name, code) in NAMES {
            assert_eq!(chord(&name.to_ascii_uppercase()), Chord::new(0, code));
        }
    }

    #[test]
    fn chords_show_as_in_the_menus_of_windows_terminal() {
        let shown = |text: &str| chord(text).to_string();
        // The modifier keys in the same order, whatever the text says.
        assert_eq!(shown("shift+ctrl+t"), "Ctrl+Shift+T");
        assert_eq!(shown("shift+alt+ctrl+w"), "Ctrl+Shift+Alt+W");
        assert_eq!(shown("ctrl+shift+1"), "Ctrl+Shift+1");
        assert_eq!(shown("ctrl+shift+space"), "Ctrl+Shift+Space");
        assert_eq!(shown("f1"), "F1");
        assert_eq!(shown("alt+f24"), "Alt+F24");
        assert_eq!(shown("ctrl+numpad_0"), "Ctrl+Num 0");
        assert_eq!(shown("numpad9"), "Num 9");
        assert_eq!(shown("ctrl+plus"), "Ctrl+Plus");
        assert_eq!(shown("ctrl+numpad_add"), "Ctrl+Num +");
        assert_eq!(shown("shift+pgup"), "Shift+PgUp");
        assert_eq!(shown("app"), "Menu");
        // Each name, and a code that no name has.
        for (name, code) in NAMES {
            assert!(SHOWN.iter().any(|&(shown, ..)| shown == code), "{name}");
        }
        assert_eq!(Chord::new(CTRL, 0xe2).to_string(), "Ctrl+0xe2");
    }

    #[test]
    fn a_chord_that_is_pressed_is_a_shortcut_that_the_file_can_write() {
        const NONE: ControlKeys = ControlKeys::empty();
        const LEFT: ControlKeys = ControlKeys::LEFT_CTRL;
        let pressed = |key: u16, controls| Chord::pressed(&event(key, controls));
        let shift = ControlKeys::SHIFT;
        let alt = ControlKeys::LEFT_ALT;
        assert_eq!(pressed(0x54, LEFT), Some(Ok(chord("ctrl+t"))));
        assert_eq!(pressed(0x54, LEFT | alt), Some(Ok(chord("ctrl+alt+t"))));
        assert_eq!(pressed(0x54, alt | shift), Some(Ok(chord("alt+shift+t"))));
        // The keys that programs do without: with nothing, or with Shift.
        for (key, controls, text) in [
            (VK_F1, NONE, "f1"),
            (VK_F24, shift, "shift+f24"),
            (VK_APPS, NONE, "menu"),
            (VK_INSERT, shift, "shift+insert"),
            (VK_PRIOR, shift, "shift+pgup"),
            (VK_DOWN, shift, "shift+down"),
            (VK_DELETE, shift, "shift+delete"),
        ] {
            assert_eq!(pressed(key, controls), Some(Ok(chord(text))));
        }
        // The ones that they need: letters, Enter, Esc, the arrows.
        for (key, controls) in [
            (0x54, NONE),
            (0x54, shift),
            (0x0d, shift),
            (0x1b, shift),
            (VK_TAB, shift),
            (VK_PRIOR, NONE),
            (VK_DOWN, NONE),
            (VK_INSERT, NONE),
            (VK_DELETE, NONE),
            (VK_ADD, NONE),
        ] {
            assert_eq!(
                pressed(key, controls),
                Some(Err(Refusal::Plain)),
                "{key:#x}"
            );
        }
        // A key without a name, such as ñ, whatever it goes with; the ones
        // for Windows; and AltGr.
        assert_eq!(pressed(0xc0, NONE), Some(Err(Refusal::NoName)));
        assert_eq!(pressed(0xc0, LEFT), Some(Err(Refusal::NoName)));
        assert_eq!(pressed(VK_F4, alt), Some(Err(Refusal::NoName)));
        let alt_gr = LEFT | ControlKeys::RIGHT_ALT;
        assert_eq!(pressed(0x32, alt_gr), Some(Err(Refusal::AltGr)));
        // What the page says of each one.
        for (refusal, text) in [
            (
                Refusal::AltGr,
                "AltGr writes characters, so no shortcut has it.",
            ),
            (Refusal::NoName, "config.toml has no name for that key."),
            (
                Refusal::Plain,
                "The programs need that key: press it with Ctrl or Alt.",
            ),
        ] {
            assert_eq!(refusal.to_string(), text);
        }
        // Nothing yet: the modifier keys on their own, the locks, a
        // character without a key, and a key that goes up.
        for key in [0, 0x10, 0x11, 0x12, 0x14, 0x5b, 0x5c, 0x90, 0x91] {
            assert_eq!(pressed(key, LEFT), None, "{key:#x}");
        }
        let up = KeyEvent {
            down: false,
            ..event(0x54, LEFT)
        };
        assert_eq!(Chord::pressed(&up), None);
    }

    #[test]
    fn wrong_chords_say_why() {
        let error = |text: &str| Chord::parse(text).unwrap_err();
        assert_eq!(error(""), ChordError::Empty);
        assert_eq!(error("ctrl+"), ChordError::Empty);
        assert_eq!(error("ctrl++"), ChordError::Empty);
        assert_eq!(error("ctrl+shift"), ChordError::NoKey);
        assert_eq!(error("ctrl+a+b"), ChordError::TwoKeys);
        assert_eq!(
            error("ctrl+hyper+t"),
            ChordError::Unknown("hyper".to_owned())
        );
        assert_eq!(error("ctrl+ñ"), ChordError::Unknown("ñ".to_owned()));
        assert_eq!(error("f0"), ChordError::Unknown("f0".to_owned()));
        assert_eq!(error("f25"), ChordError::Unknown("f25".to_owned()));
        assert_eq!(
            error("numpad10"),
            ChordError::Unknown("numpad10".to_owned())
        );
        // Numbers that do not fit next to the first code are not keys either.
        assert_eq!(error("f65535"), ChordError::Unknown("f65535".to_owned()));
        assert_eq!(
            error("numpad65535"),
            ChordError::Unknown("numpad65535".to_owned())
        );
        assert_eq!(error("win+e"), ChordError::Windows);
        assert_eq!(error("alt+f4"), ChordError::ForWindows);
        assert_eq!(error("alt+shift+space"), ChordError::ForWindows);
        assert_eq!(error("ctrl+hyper+t").to_string(), "`hyper` is not a key");
    }

    #[test]
    fn a_key_that_goes_down_has_the_chord_of_its_modifier_keys_but_altgr_none() {
        let left_ctrl = ControlKeys::LEFT_CTRL;
        let right_alt = ControlKeys::RIGHT_ALT;
        assert_eq!(
            Chord::of(&event(
                0x54,
                left_ctrl | ControlKeys::SHIFT | ControlKeys::NUM_LOCK
            )),
            Some(chord("ctrl+shift+t"))
        );
        assert_eq!(
            Chord::of(&event(
                0x31,
                ControlKeys::RIGHT_CTRL | ControlKeys::LEFT_ALT
            )),
            Some(chord("ctrl+alt+1"))
        );
        // AltGr, with Shift or without it.
        assert_eq!(Chord::of(&event(0x31, left_ctrl | right_alt)), None);
        assert_eq!(
            Chord::of(&event(0x31, left_ctrl | right_alt | ControlKeys::SHIFT)),
            None
        );
        // Both Ctrl and the right Alt are not only AltGr.
        assert_eq!(
            Chord::of(&event(
                0x31,
                left_ctrl | ControlKeys::RIGHT_CTRL | right_alt
            )),
            Some(chord("ctrl+alt+1"))
        );
        // A character without a key.
        assert_eq!(Chord::of(&event(0, ControlKeys::empty())), None);
    }

    #[test]
    fn actions_are_read_by_their_names() {
        assert_eq!(Action::parse("none"), Ok(None));
        assert_eq!(Action::parse("new_tab"), Ok(Some(Action::NewTab)));
        assert_eq!(Action::parse("tab_1"), Ok(Some(Action::Tab(0))));
        assert_eq!(Action::parse("tab_12"), Ok(Some(Action::Tab(11))));
        assert_eq!(Action::parse("profile_9"), Ok(Some(Action::Profile(8))));
        assert_eq!(Action::parse("tab_0"), Err(ActionError::FromOne));
        assert_eq!(Action::parse("profile_0"), Err(ActionError::FromOne));
        for wrong in [
            "tab_",
            "tab_+1",
            "tab_x",
            "tab_99999",
            "New_Tab",
            "None",
            "",
        ] {
            assert_eq!(Action::parse(wrong), Err(ActionError::Unknown), "{wrong}");
        }
        for (name, action, ..) in ACTIONS {
            assert_eq!(Action::parse(name), Ok(Some(action)));
        }
    }

    #[test]
    fn each_action_says_its_name_and_what_it_does() {
        let actions: Vec<Action> = Action::all().collect();
        for (index, action) in actions.iter().enumerate() {
            assert_eq!(Action::parse(&action.name()), Ok(Some(*action)));
            assert!(!action.title().is_empty(), "{action:?}");
            // Each one once, and with a title of its own.
            for other in &actions[index + 1..] {
                assert_ne!(other, action);
                assert_ne!(other.title(), action.title());
            }
        }
        // All the ones with a shortcut of meiga are there.
        for (_, action) in Shortcuts::default().list() {
            assert!(actions.contains(action), "{action:?}");
        }
        assert_eq!(
            Action::CloseTabsToTheRight.name(),
            "close_tabs_to_the_right"
        );
        assert_eq!(
            Action::CloseTabsToTheRight.title(),
            "Close tabs to the right"
        );
        // The numbers count from 1, also the ones of a later place.
        assert_eq!(Action::Tab(0).name(), "tab_1");
        assert_eq!(Action::Tab(11).title(), "Tab 12");
        assert_eq!(Action::Profile(8).name(), "profile_9");
        assert_eq!(Action::Profile(1).title(), "New tab with profile 2");
        assert_eq!(Action::Tab(u16::MAX).name(), "tab_65536");
    }

    #[test]
    fn the_shortcuts_of_meiga_leave_ctrl_t_and_ctrl_w_to_the_program() {
        let shortcuts = Shortcuts::default();
        let action = |text| shortcuts.action(chord(text));
        assert_eq!(action("ctrl+shift+t"), Some(Action::NewTab));
        assert_eq!(action("ctrl+shift+w"), Some(Action::CloseTab));
        assert_eq!(action("ctrl+t"), None);
        assert_eq!(action("ctrl+w"), None);
        assert_eq!(action("ctrl+tab"), Some(Action::NextTab));
        assert_eq!(action("ctrl+shift+tab"), Some(Action::PreviousTab));
        assert_eq!(action("ctrl+pagedown"), Some(Action::NextTab));
        assert_eq!(action("ctrl+pageup"), Some(Action::PreviousTab));
        assert_eq!(action("ctrl+1"), Some(Action::Tab(0)));
        assert_eq!(action("ctrl+8"), Some(Action::Tab(7)));
        assert_eq!(action("ctrl+9"), Some(Action::LastTab));
        assert_eq!(action("ctrl+shift+1"), Some(Action::Profile(0)));
        assert_eq!(action("ctrl+shift+9"), Some(Action::Profile(8)));
        assert_eq!(action("ctrl+alt+1"), None);
        assert_eq!(action("ctrl+shift+d"), Some(Action::DuplicateTab));
        assert_eq!(action("ctrl+shift+r"), Some(Action::RenameTab));
        assert_eq!(action("ctrl+r"), None);
        assert_eq!(action("ctrl+shift+e"), Some(Action::Explorer));
        assert_eq!(action("ctrl+e"), None);
        assert_eq!(action("ctrl+shift+g"), Some(Action::GroupMenu));
        assert_eq!(action("ctrl+g"), None);
        assert_eq!(action("ctrl+shift+l"), Some(Action::SwitchMode));
        assert_eq!(action("ctrl+l"), None);
        assert_eq!(action("ctrl+shift+space"), Some(Action::ProfileMenu));
        assert_eq!(action("menu"), Some(Action::TabMenu));
        assert_eq!(action("shift+menu"), Some(Action::TabMenu));
        assert_eq!(action("shift+f10"), Some(Action::TabMenu));
        assert_eq!(action("f10"), None);
        assert_eq!(action("ctrl+c"), Some(Action::Copy));
        assert_eq!(action("ctrl+shift+v"), Some(Action::Paste));
        assert_eq!(action("shift+insert"), None);
        assert_eq!(action("shift+pageup"), Some(Action::ScrollPageUp));
        assert_eq!(action("ctrl+shift+pagedown"), Some(Action::ScrollPageDown));
        assert_eq!(action("ctrl+shift+home"), Some(Action::ScrollToTop));
        assert_eq!(action("ctrl+numpad_minus"), Some(Action::ZoomOut));
        assert_eq!(action("ctrl+numpad0"), Some(Action::ZoomReset));
        assert_eq!(action("ctrl+shift+plus"), None);
        // The ones of Windows Terminal for its settings, and for their file.
        assert_eq!(action("ctrl+comma"), Some(Action::Settings));
        assert_eq!(action("ctrl+shift+comma"), Some(Action::OpenConfig));
        // One action for each chord.
        let list = shortcuts.list();
        for (index, (chord, _)) in list.iter().enumerate() {
            assert!(!list[index + 1..].iter().any(|(other, _)| other == chord));
        }
    }

    #[test]
    fn the_file_adds_changes_and_frees_shortcuts() {
        let entry = |text, action| Entry {
            chord: chord(text),
            action,
        };
        let shortcuts = Shortcuts::new(&[
            entry("ctrl+t", Some(Action::NewTab)),
            entry("ctrl+6", None),
            entry("ctrl+shift+w", Some(Action::CloseOtherTabs)),
            entry("ctrl+alt+x", None),
        ]);
        let action = |text| shortcuts.action(chord(text));
        assert_eq!(action("ctrl+t"), Some(Action::NewTab));
        assert_eq!(action("ctrl+shift+t"), Some(Action::NewTab));
        assert_eq!(action("ctrl+6"), None);
        assert_eq!(action("ctrl+5"), Some(Action::Tab(4)));
        assert_eq!(action("ctrl+shift+w"), Some(Action::CloseOtherTabs));
        assert_eq!(action("ctrl+alt+x"), None);
        assert_eq!(shortcuts.list().len(), Shortcuts::default().list().len());
    }

    #[test]
    fn the_menus_show_the_first_chord_of_an_action() {
        let defaults = Shortcuts::default();
        let shown = |shortcuts: &Shortcuts, action| {
            shortcuts.chord_of(action).map(|chord| chord.to_string())
        };
        assert_eq!(
            shown(&defaults, Action::CloseTab).as_deref(),
            Some("Ctrl+Shift+W")
        );
        assert_eq!(
            shown(&defaults, Action::RenameTab).as_deref(),
            Some("Ctrl+Shift+R")
        );
        assert_eq!(
            shown(&defaults, Action::Profile(8)).as_deref(),
            Some("Ctrl+Shift+9")
        );
        assert_eq!(shown(&defaults, Action::Copy).as_deref(), Some("Ctrl+C"));
        assert_eq!(
            shown(&defaults, Action::OpenConfig).as_deref(),
            Some("Ctrl+Shift+Comma")
        );
        assert_eq!(
            shown(&defaults, Action::Settings).as_deref(),
            Some("Ctrl+Comma")
        );
        assert_eq!(defaults.chord_of(Action::CloseOtherTabs), None);
        // A chord of the file after the ones of meiga; and the ones that it
        // frees, or gives to another action, no longer show.
        let entry = |text, action| Entry {
            chord: chord(text),
            action,
        };
        let shortcuts = Shortcuts::new(&[
            entry("ctrl+alt+t", Some(Action::NewTab)),
            entry("ctrl+shift+w", None),
            entry("ctrl+w", Some(Action::CloseTab)),
            entry("ctrl+shift+r", Some(Action::CloseOtherTabs)),
        ]);
        assert_eq!(
            shown(&shortcuts, Action::NewTab).as_deref(),
            Some("Ctrl+Shift+T")
        );
        assert_eq!(
            shown(&shortcuts, Action::CloseTab).as_deref(),
            Some("Ctrl+W")
        );
        assert_eq!(
            shown(&shortcuts, Action::CloseOtherTabs).as_deref(),
            Some("Ctrl+Shift+R")
        );
        assert_eq!(shortcuts.chord_of(Action::RenameTab), None);
    }

    #[test]
    fn only_moving_between_tabs_the_history_and_the_zoom_repeat() {
        let repeating = [
            "next_tab",
            "previous_tab",
            "scroll_up",
            "scroll_down",
            "scroll_page_up",
            "scroll_page_down",
            "scroll_to_top",
            "scroll_to_bottom",
            "zoom_in",
            "zoom_out",
        ];
        for (name, action, ..) in ACTIONS {
            assert_eq!(action.repeats(), repeating.contains(&name), "{name}");
        }
        assert!(!Action::Tab(0).repeats());
        assert!(!Action::Profile(0).repeats());
    }
}
