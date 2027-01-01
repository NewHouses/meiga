//! The themes of meiga (ADR 0054): the colours of the terminal, and the ones
//! of the window around it.
//!
//! A theme has the colours of a terminal, as a scheme of Windows Terminal:
//! the 16 named ones, the text, the background, the cursor and the
//! selection; an accent, as the themes of Warp, for what stands out in the
//! window; and a vertical gradient, which the background of the terminal
//! has instead of its colour when `config.toml` asks for it. The colours of
//! the window, from the tab bar to the menus, come from the ones of the
//! terminal ([`Ui::derive`], [`Ui::derive_light`]), except in `lousa`, which
//! keeps the ones that meiga had before it had themes.
//!
//! There are five, by their name in `config.toml`. Four are dark: `fraga`,
//! the one by default, of a dark green with an accent of coral; `noite`,
//! nearly black, with a blue one; `queimada`, of a dark indigo, with a
//! lavender one; and `lousa`, the colours of meiga until subphase 8.3, with
//! the palette of Windows Terminal. The first three share [`PASTEL`]. And
//! one is light (ADR 0067): `clareira`, the glade of that wood, of a green
//! that is nearly white, with an accent of terracotta and the colours of
//! [`INK`]. meiga has a dark theme and a light one at once, and shows one of
//! them ([`Scheme`]).
//!
//! And the own ones of the user, from `[[themes]]` in `config.toml` (ADR
//! 0055): a background and its text, and whatever else of a scheme of
//! Windows Terminal it says; the rest comes as in the themes of meiga, the
//! dark ones or the light one ([`Theme::own`]).

use crate::color::{CAMPBELL, Palette, Rgb};
use crate::model::GroupColor;

/// The 16 colours of `fraga`, `noite` and `queimada`: pastel, as the ones of
/// Warp, but their own. On the backgrounds of those themes, all of them but
/// the two blacks, which the programs use as backgrounds, have a contrast of
/// at least 6:1.
pub const PASTEL: [Rgb; 16] = [
    Rgb::new(0x4f, 0x68, 0x66),
    Rgb::new(0xff, 0x8a, 0x7a),
    Rgb::new(0xa8, 0xec, 0x8c),
    Rgb::new(0xf5, 0xe6, 0xa0),
    Rgb::new(0x8f, 0xc4, 0xff),
    Rgb::new(0xef, 0xa1, 0xee),
    Rgb::new(0x84, 0xdd, 0xd3),
    Rgb::new(0xdf, 0xe7, 0xe5),
    Rgb::new(0x7d, 0x94, 0x92),
    Rgb::new(0xff, 0xb4, 0xa8),
    Rgb::new(0xcd, 0xf7, 0xb5),
    Rgb::new(0xff, 0xf2, 0xc4),
    Rgb::new(0xbc, 0xdb, 0xff),
    Rgb::new(0xf7, 0xc4, 0xf6),
    Rgb::new(0xb5, 0xee, 0xe7),
    Rgb::new(0xff, 0xff, 0xff),
];

/// The 16 colours of `clareira`: the hues of [`PASTEL`], as dark as ink on
/// paper. On the background of that theme, all of them but the two whites,
/// which the programs use as backgrounds, have a contrast of at least 4.7:1,
/// and of 4.6:1 on the bottom of its gradient.
pub const INK: [Rgb; 16] = [
    Rgb::new(0x24, 0x40, 0x3d),
    Rgb::new(0xb8, 0x32, 0x21),
    Rgb::new(0x33, 0x71, 0x18),
    Rgb::new(0x82, 0x5d, 0x00),
    Rgb::new(0x1d, 0x63, 0xb3),
    Rgb::new(0x9e, 0x39, 0x9d),
    Rgb::new(0x0a, 0x70, 0x66),
    Rgb::new(0xc9, 0xd5, 0xd2),
    Rgb::new(0x5b, 0x70, 0x6d),
    Rgb::new(0xc9, 0x37, 0x23),
    Rgb::new(0x38, 0x7c, 0x1a),
    Rgb::new(0x8f, 0x66, 0x00),
    Rgb::new(0x20, 0x6d, 0xc6),
    Rgb::new(0xad, 0x3e, 0xab),
    Rgb::new(0x0b, 0x7a, 0x6f),
    Rgb::new(0xff, 0xff, 0xff),
];

/// Whether a theme is dark or light: what the web, Windows and the programs
/// of a terminal call its colour scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scheme {
    /// Light text on a dark background.
    #[default]
    Dark,
    /// Dark text on a light background.
    Light,
}

impl Scheme {
    /// The one of text of `foreground` on `background`: dark if the
    /// background is darker than the text.
    pub fn of(background: Rgb, foreground: Rgb) -> Self {
        if background.luminance() < foreground.luminance() {
            Self::Dark
        } else {
            Self::Light
        }
    }

    /// The other one.
    pub const fn other(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// A vertical gradient: the colour of its top row of pixels, and the one of
/// its bottom row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gradient {
    pub top: Rgb,
    pub bottom: Rgb,
}

impl Gradient {
    /// The colour of the row `row` of a gradient of `rows` rows of pixels,
    /// from 0, the top one: the rows in between go in even steps, as near as
    /// 8 bits allow. The rows below the last one have its colour, and a
    /// gradient of one row, the one of the top.
    pub const fn at(self, row: u32, rows: u32) -> Rgb {
        if rows < 2 {
            return self.top;
        }
        let last = rows as u64 - 1;
        let row = if (row as u64) < last {
            row as u64
        } else {
            last
        };
        const fn channel(top: u8, bottom: u8, row: u64, last: u64) -> u8 {
            // Rounded to the nearest; between `top` and `bottom`, so it fits
            // in a byte.
            ((top as u64 * (last - row) + bottom as u64 * row + last / 2) / last) as u8
        }
        Rgb::new(
            channel(self.top.r, self.bottom.r, row, last),
            channel(self.top.g, self.bottom.g, row, last),
            channel(self.top.b, self.bottom.b, row, last),
        )
    }
}

/// The colours of the window around the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ui {
    /// Whether they are dark or light, as their theme: what follows it are
    /// the colours that do not come from the ones of the terminal
    /// ([`Ui::group`]).
    pub scheme: Scheme,
    /// The tab bar, behind its tabs and buttons. The active tab has the
    /// background of the terminal, so that it looks joined to it.
    pub bar: Rgb,
    /// A tab under the pointer.
    pub hovered_tab: Rgb,
    /// The titles of the tabs and the glyphs of the buttons of the bar.
    pub tab_text: Rgb,
    /// The title of a tab under the pointer, and the glyph of a button.
    pub hovered_text: Rgb,
    /// The lines between the tabs.
    pub separator: Rgb,
    /// A button of the bar under the pointer, and pressed: also the arrow of
    /// a button that cannot scroll the tabs.
    pub button_hovered: Rgb,
    pub button_pressed: Rgb,
    /// The indicators of a tab: that its program ended without closing it,
    /// and that it rang the bell.
    pub ended: Rgb,
    pub bell: Rgb,
    /// The menus, the panel of the explorer and the tooltips, behind their
    /// text.
    pub surface: Rgb,
    /// Their borders.
    pub border: Rgb,
    /// An item under the pointer, or that the keys highlight.
    pub highlight: Rgb,
    /// The lines that separate the items, and the parts of the panel.
    pub line: Rgb,
    /// The selected entry of the explorer, and one that the button presses.
    pub selected: Rgb,
    pub pressed: Rgb,
    /// Their text.
    pub text: Rgb,
    /// An item that cannot be chosen.
    pub disabled: Rgb,
    /// The shortcut of an item, on its right.
    pub shortcut: Rgb,
    /// The icons of the folders and of the files of the explorer.
    pub folder: Rgb,
    pub file: Rgb,
    /// The letters that match the filter of the explorer.
    pub matched: Rgb,
    /// The thumb of a scroll bar: thin, wide while the pointer is over its
    /// strip, and dragged.
    pub thumb: Rgb,
    pub wide_thumb: Rgb,
    pub dragged_thumb: Rgb,
}

impl Ui {
    /// The colours of the window of a dark theme, whose terminal has text of
    /// `foreground` on `background`, and the 16 `colors`, with `accent`: the
    /// bar, darker than the terminal, and the menus, lighter, both towards
    /// the text in steps that keep the main texts readable, at least 4.5:1
    /// (ADR 0054). The indicators and the folders take the red and the yellow
    /// of the palette, and the letters that match a filter, the accent.
    pub const fn derive(background: Rgb, foreground: Rgb, accent: Rgb, colors: &[Rgb; 16]) -> Self {
        // The amounts are out of 255: 102 is 40 %.
        let bar = background.mix(Rgb::new(0, 0, 0), 102);
        let surface = background.mix(foreground, 13);
        let tab_text = foreground.mix(bar, 97);
        let highlight = background.mix(foreground, 26);
        let border = background.mix(foreground, 41);
        Self {
            scheme: Scheme::Dark,
            bar,
            hovered_tab: bar.mix(background, 153),
            tab_text,
            hovered_text: foreground.mix(bar, 38),
            separator: bar.mix(foreground, 31),
            button_hovered: bar.mix(foreground, 26),
            button_pressed: bar.mix(foreground, 41),
            ended: colors[1],
            bell: colors[3],
            surface,
            border,
            highlight,
            line: highlight,
            selected: background.mix(foreground, 36),
            pressed: border,
            text: foreground,
            disabled: foreground.mix(surface, 153),
            shortcut: foreground.mix(surface, 89),
            folder: colors[3],
            file: tab_text,
            matched: accent,
            thumb: background.mix(foreground, 64),
            wide_thumb: background.mix(foreground, 89),
            dragged_thumb: background.mix(foreground, 128),
        }
    }

    /// The colours of the window of a light theme, from the same ones as
    /// [`Ui::derive`]: the bar is darker than the terminal here too, now
    /// towards the text, and the menus are lighter, towards white, with what
    /// stands out in them darker. The main texts are readable too, at least
    /// 4.5:1, so some of the steps are others: text in between two light
    /// colours has less room than between two dark ones (ADR 0067).
    pub const fn derive_light(
        background: Rgb,
        foreground: Rgb,
        accent: Rgb,
        colors: &[Rgb; 16],
    ) -> Self {
        let bar = background.mix(foreground, 26);
        let surface = background.mix(Rgb::WHITE, 140);
        let tab_text = foreground.mix(bar, 77);
        let highlight = surface.mix(foreground, 20);
        Self {
            scheme: Scheme::Light,
            bar,
            hovered_tab: bar.mix(background, 153),
            tab_text,
            hovered_text: foreground.mix(bar, 38),
            separator: bar.mix(foreground, 31),
            button_hovered: bar.mix(foreground, 26),
            button_pressed: bar.mix(foreground, 41),
            ended: colors[1],
            bell: colors[3],
            surface,
            border: background.mix(foreground, 56),
            highlight,
            line: highlight,
            selected: surface.mix(foreground, 33),
            pressed: surface.mix(foreground, 41),
            text: foreground,
            disabled: foreground.mix(surface, 140),
            shortcut: foreground.mix(surface, 77),
            folder: colors[3],
            file: tab_text,
            matched: accent,
            thumb: background.mix(foreground, 64),
            wide_thumb: background.mix(foreground, 89),
            dragged_thumb: background.mix(foreground, 128),
        }
    }

    /// `color`, of a text on the surface of the menus, dimmer: what says
    /// less than the text next to it, as the folder of an entry of the
    /// explorer or the note of a setting. In a light theme it goes less of
    /// the way to the surface, to be as easy to read as in a dark one.
    pub const fn dim(&self, color: Rgb) -> Rgb {
        let amount = match self.scheme {
            Scheme::Dark => 112,
            Scheme::Light => 85,
        };
        color.mix(self.surface, amount)
    }

    /// The colour of the groups of tabs of `color`: the one that it has in
    /// Chrome, which has a palette for its dark frames (ADR 0045) and
    /// another one for the light ones (ADR 0067). Its light yellow can hardly
    /// be told from a light bar: this one is the one of its outlines.
    pub const fn group(&self, color: GroupColor) -> Rgb {
        let [dark, light] = match color {
            GroupColor::Blue => [0xa8_bc_ff, 0x43_6b_d7],
            GroupColor::Purple => [0xcb_93_ff, 0x9d_39_f3],
            GroupColor::Pink => [0xff_96_de, 0xc8_09_a8],
            GroupColor::Red => [0xff_92_8b, 0xdb_1b_2b],
            GroupColor::Orange => [0xff_b3_79, 0xff_94_36],
            GroupColor::Yellow => [0xff_dd_7a, 0xea_ab_00],
            GroupColor::Green => [0x87_eb_84, 0x18_81_29],
            GroupColor::Cyan => [0x88_e3_eb, 0x00_7b_83],
        };
        let [_, r, g, b] = match self.scheme {
            Scheme::Dark => u32::to_be_bytes(dark),
            Scheme::Light => u32::to_be_bytes(light),
        };
        Rgb::new(r, g, b)
    }
}

/// A theme: the colours of the terminal, and of the window around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// The colours of the terminal, which its programs can change.
    pub palette: Palette,
    /// What stands out in the window: the letters that match the filter of
    /// the explorer, and the cursor, in the themes whose cursor has no
    /// other colour.
    pub accent: Rgb,
    /// The background of the terminal, when it is a gradient.
    pub gradient: Gradient,
    /// The colours of the window around the terminal.
    pub ui: Ui,
}

impl Theme {
    /// A dark theme of text `foreground` on `background`, with `accent`, the
    /// pastel palette and `gradient`: the cursor has the colour of the
    /// accent, and the selection is a fifth of the way from the background
    /// to the text, which keeps its colour.
    const fn dark(background: Rgb, foreground: Rgb, accent: Rgb, gradient: Gradient) -> Self {
        Self {
            palette: Palette::new(
                PASTEL,
                foreground,
                background,
                accent,
                background.mix(foreground, 51),
            ),
            accent,
            gradient,
            ui: Ui::derive(background, foreground, accent, &PASTEL),
        }
    }

    /// A light theme, with [`INK`] in the place of the pastel palette; the
    /// rest, as in the dark ones.
    const fn light(background: Rgb, foreground: Rgb, accent: Rgb, gradient: Gradient) -> Self {
        Self {
            palette: Palette::new(
                INK,
                foreground,
                background,
                accent,
                background.mix(foreground, 51),
            ),
            accent,
            gradient,
            ui: Ui::derive_light(background, foreground, accent, &INK),
        }
    }

    /// Whether it is dark or light.
    pub const fn scheme(&self) -> Scheme {
        self.ui.scheme
    }

    /// An own theme of the user, with `colors`: what they do not say comes
    /// as in the themes of meiga, the dark ones or the light one, as its
    /// background and its text are ([`Scheme::of`]). The 16 colours, from
    /// [`PASTEL`] or from [`INK`]; the accent, the blue of the palette; the
    /// cursor, the accent; the selection, a fifth of the way from the
    /// background to the text; and the gradient, from the background, as the
    /// ones of the themes of meiga come from theirs ([`gradient_of`]). The
    /// colours of the window come from the ones of the terminal
    /// ([`Ui::derive`], [`Ui::derive_light`]).
    pub fn own(colors: &Colors) -> Self {
        let (background, foreground) = (colors.background, colors.foreground);
        let scheme = Scheme::of(background, foreground);
        let mut named = match scheme {
            Scheme::Dark => PASTEL,
            Scheme::Light => INK,
        };
        for (color, own) in named.iter_mut().zip(colors.named) {
            if let Some(own) = own {
                *color = own;
            }
        }
        let accent = colors.accent.unwrap_or(named[BLUE]);
        Self {
            palette: Palette::new(
                named,
                foreground,
                background,
                colors.cursor.unwrap_or(accent),
                colors
                    .selection
                    .unwrap_or_else(|| background.mix(foreground, 51)),
            ),
            accent,
            gradient: colors.gradient.unwrap_or_else(|| gradient_of(background)),
            ui: match scheme {
                Scheme::Dark => Ui::derive(background, foreground, accent, &named),
                Scheme::Light => Ui::derive_light(background, foreground, accent, &named),
            },
        }
    }
}

/// The names of the 16 colours of a theme in `config.toml`, in their order:
/// the ones of the schemes of Windows Terminal, so that one of them can be
/// copied.
pub const COLOR_NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "purple",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightPurple",
    "brightCyan",
    "brightWhite",
];

/// Where the blue is among the 16 colours.
const BLUE: usize = 4;

/// Other names of two of the 16 colours, which the schemes of Windows
/// Terminal take too (microsoft/terminal#11456): `magenta` for `purple`, and
/// `brightMagenta` for `brightPurple`.
pub const COLOR_ALIASES: [(&str, usize); 2] = [("magenta", 5), ("brightMagenta", 13)];

/// Where the colour of `name` is among the 16: by its name in the schemes
/// of Windows Terminal ([`COLOR_NAMES`]), or by its other name
/// ([`COLOR_ALIASES`]).
pub fn color_index(name: &str) -> Option<usize> {
    COLOR_NAMES
        .iter()
        .position(|&color| color == name)
        .or_else(|| {
            COLOR_ALIASES
                .iter()
                .find(|&&(alias, _)| alias == name)
                .map(|&(_, index)| index)
        })
}

/// What an own theme says of its colours, from `[[themes]]` in
/// `config.toml`: its background and its text, and, if it says them, the
/// others ([`Theme::own`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub background: Rgb,
    pub foreground: Rgb,
    /// `cursorColor`.
    pub cursor: Option<Rgb>,
    /// `selectionBackground`.
    pub selection: Option<Rgb>,
    pub accent: Option<Rgb>,
    /// The 16 colours, in the order of [`COLOR_NAMES`].
    pub named: [Option<Rgb>; 16],
    pub gradient: Option<Gradient>,
}

impl Colors {
    /// A theme of text `foreground` on `background` that says nothing else.
    pub const fn new(background: Rgb, foreground: Rgb) -> Self {
        Self {
            background,
            foreground,
            cursor: None,
            selection: None,
            accent: None,
            named: [None; 16],
            gradient: None,
        }
    }
}

/// The gradient of a theme of `background`: lighter at the top and darker
/// at the bottom, as the one of `fraga` from its background, by the same
/// steps of hue, lightness and saturation; the ones of `noite`, `queimada`,
/// `lousa` and `clareira` came from theirs so.
pub fn gradient_of(background: Rgb) -> Gradient {
    let base = hls(FRAGA.palette.background);
    let (hue, lightness, saturation) = hls(background);
    let step = |color: Rgb| {
        let (h, l, s) = hls(color);
        from_hls(
            hue + h - base.0,
            (lightness + l - base.1).clamp(0.0, 1.0),
            (saturation + s - base.2).clamp(0.0, 1.0),
        )
    };
    Gradient {
        top: step(FRAGA.gradient.top),
        bottom: step(FRAGA.gradient.bottom),
    }
}

/// The hue, the lightness and the saturation of `color`, from 0 to 1, as
/// `colorsys.rgb_to_hls` of Python gives them.
fn hls(color: Rgb) -> (f64, f64, f64) {
    let [r, g, b] = [color.r, color.g, color.b].map(|value| f64::from(value) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let lightness = (max + min) / 2.0;
    if max == min {
        return (0.0, lightness, 0.0);
    }
    let range = max - min;
    let saturation = if lightness <= 0.5 {
        range / (max + min)
    } else {
        range / (2.0 - max - min)
    };
    let [rc, gc, bc] = [r, g, b].map(|value| (max - value) / range);
    let hue = if r == max {
        bc - gc
    } else if g == max {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    ((hue / 6.0).rem_euclid(1.0), lightness, saturation)
}

/// The colour of `hue`, `lightness` and `saturation`, as
/// `colorsys.hls_to_rgb` of Python gives it, rounded to 8 bits.
fn from_hls(hue: f64, lightness: f64, saturation: f64) -> Rgb {
    let byte = |value: f64| (value * 255.0).round().clamp(0.0, 255.0) as u8;
    if saturation == 0.0 {
        let grey = byte(lightness);
        return Rgb::new(grey, grey, grey);
    }
    let high = if lightness <= 0.5 {
        lightness * (1.0 + saturation)
    } else {
        lightness + saturation - lightness * saturation
    };
    let low = 2.0 * lightness - high;
    let channel = |hue: f64| {
        let hue = hue.rem_euclid(1.0);
        if hue < 1.0 / 6.0 {
            low + (high - low) * hue * 6.0
        } else if hue < 0.5 {
            high
        } else if hue < 2.0 / 3.0 {
            low + (high - low) * (2.0 / 3.0 - hue) * 6.0
        } else {
            low
        }
    };
    Rgb::new(
        byte(channel(hue + 1.0 / 3.0)),
        byte(channel(hue)),
        byte(channel(hue - 1.0 / 3.0)),
    )
}

/// The theme by default: a dark green, as the forests of Galicia, which
/// recalls Willow Dream of Warp without its gradient, and an accent of coral.
pub const FRAGA: Theme = Theme::dark(
    Rgb::new(0x0f, 0x2f, 0x2d),
    Rgb::new(0xee, 0xf5, 0xf3),
    Rgb::new(0xf0, 0x90, 0x7e),
    Gradient {
        top: Rgb::new(0x17, 0x4a, 0x4a),
        bottom: Rgb::new(0x07, 0x28, 0x23),
    },
);

/// Nearly black, as Warp Dark, with an accent of sky blue.
pub const NOITE: Theme = Theme::dark(
    Rgb::new(0x11, 0x13, 0x17),
    Rgb::new(0xf2, 0xf3, 0xf5),
    Rgb::new(0x4c, 0xb9, 0xff),
    Gradient {
        top: Rgb::new(0x20, 0x23, 0x2b),
        bottom: Rgb::new(0x08, 0x0c, 0x11),
    },
);

/// A dark indigo, with an accent of lavender, as the flames of a queimada.
pub const QUEIMADA: Theme = Theme::dark(
    Rgb::new(0x16, 0x14, 0x2b),
    Rgb::new(0xef, 0xed, 0xfb),
    Rgb::new(0x8e, 0xa8, 0xff),
    Gradient {
        top: Rgb::new(0x24, 0x1f, 0x43),
        bottom: Rgb::new(0x0b, 0x0b, 0x25),
    },
);

/// The colours of meiga before it had themes, of slate: the palette of
/// Windows Terminal, the selection of Visual Studio Code, and a cursor of
/// the colour of the text. Its window keeps its colours too, which are not
/// derived; only the shortcuts of the menus, which it did not have, are.
/// The accent is the blue with which the explorer showed the letters that
/// match its filter.
pub const LOUSA: Theme = {
    let background = Rgb::new(0x16, 0x18, 0x1d);
    let foreground = Rgb::new(0xd4, 0xd7, 0xdd);
    let surface = Rgb::new(0x1c, 0x1f, 0x25);
    let accent = Rgb::new(0x2a, 0xaa, 0xff);
    Theme {
        palette: Palette::new(
            CAMPBELL,
            foreground,
            background,
            foreground,
            Rgb::new(0x26, 0x4f, 0x78),
        ),
        accent,
        gradient: Gradient {
            top: Rgb::new(0x25, 0x28, 0x31),
            bottom: Rgb::new(0x0c, 0x11, 0x18),
        },
        ui: Ui {
            scheme: Scheme::Dark,
            bar: Rgb::new(0x0e, 0x10, 0x14),
            hovered_tab: surface,
            tab_text: Rgb::new(0x9a, 0xa0, 0xaa),
            hovered_text: Rgb::new(0xc9, 0xcd, 0xd4),
            separator: Rgb::new(0x2b, 0x2f, 0x37),
            button_hovered: Rgb::new(0x2b, 0x2f, 0x37),
            button_pressed: Rgb::new(0x3a, 0x3f, 0x49),
            ended: Rgb::new(0xe7, 0x48, 0x56),
            bell: Rgb::new(0xe5, 0xc0, 0x7b),
            surface,
            border: Rgb::new(0x3a, 0x3f, 0x49),
            highlight: Rgb::new(0x2b, 0x2f, 0x37),
            line: Rgb::new(0x2b, 0x2f, 0x37),
            selected: Rgb::new(0x37, 0x3c, 0x47),
            pressed: Rgb::new(0x3a, 0x3f, 0x49),
            text: foreground,
            disabled: Rgb::new(0x5c, 0x62, 0x6d),
            shortcut: foreground.mix(surface, 89),
            folder: Rgb::new(0xdc, 0xb6, 0x7a),
            file: Rgb::new(0x9a, 0xa0, 0xaa),
            matched: accent,
            thumb: Rgb::new(0x4e, 0x53, 0x5c),
            wide_thumb: Rgb::new(0x6e, 0x74, 0x7f),
            dragged_thumb: Rgb::new(0x8e, 0x94, 0x9f),
        },
    }
};

/// The light theme: the green of `fraga` nearly white, as a glade of that
/// wood in the sun, with its dark green as the text, and an accent of
/// terracotta, its coral as dark as paper needs.
pub const CLAREIRA: Theme = Theme::light(
    Rgb::new(0xf2, 0xf8, 0xf5),
    Rgb::new(0x17, 0x31, 0x2f),
    Rgb::new(0xaf, 0x3d, 0x28),
    Gradient {
        top: Rgb::WHITE,
        bottom: Rgb::new(0xe5, 0xf6, 0xec),
    },
);

/// The themes, by their name in `config.toml`, the one by default first.
pub static THEMES: [(&str, &Theme); 5] = [
    ("fraga", &FRAGA),
    ("noite", &NOITE),
    ("queimada", &QUEIMADA),
    ("lousa", &LOUSA),
    ("clareira", &CLAREIRA),
];

/// The theme by default, and its name.
pub const DEFAULT: Theme = FRAGA;
pub const DEFAULT_NAME: &str = "fraga";

/// The light theme by default, and its name.
pub const DEFAULT_LIGHT: Theme = CLAREIRA;
pub const DEFAULT_LIGHT_NAME: &str = "clareira";

/// The theme of meiga called `name`, with its letters in any case.
pub fn named(name: &str) -> Option<&'static Theme> {
    THEMES
        .iter()
        .find(|(theme, _)| theme.eq_ignore_ascii_case(name))
        .map(|&(_, theme)| theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The contrast between two colours, as the Web Content Accessibility
    /// Guidelines measure it: from 1:1 to 21:1.
    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let [a, b] = [a, b].map(|color| f64::from(color.luminance()) / 65_535.0);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn rgb(value: u32) -> Rgb {
        Rgb::new((value >> 16) as u8, (value >> 8) as u8, value as u8)
    }

    #[test]
    fn the_hue_the_lightness_and_the_saturation_are_the_ones_of_python() {
        // As `colorsys.rgb_to_hls` gives them: a red, a green and a blue
        // that lead, a grey, a light colour and a dark one. And back, the
        // same colour, as `colorsys.hls_to_rgb` gives it.
        for (color, expected) in [
            (
                0xc5_0f_1f,
                (0.985_347_985_348, 0.415_686_274_510, 0.858_490_566_038),
            ),
            (0x13_a1_0e, (0.327_664_399_093, 0.343_137_254_902, 0.84)),
            (0x3b_78_ff, (0.614_795_918_367, 0.615_686_274_510, 1.0)),
            (0x80_80_80, (0.0, 0.501_960_784_314, 0.0)),
            (
                0xf2_a0_b0,
                (0.967_479_674_797, 0.788_235_294_118, 0.759_259_259_259),
            ),
            (
                0x0f_2f_2d,
                (0.489_583_333_333, 0.121_568_627_451, 0.516_129_032_258),
            ),
        ] {
            let (hue, lightness, saturation) = hls(rgb(color));
            for (got, want) in [
                (hue, expected.0),
                (lightness, expected.1),
                (saturation, expected.2),
            ] {
                assert!((got - want).abs() < 1e-9, "{color:06x}: {got} != {want}");
            }
            assert_eq!(
                from_hls(hue, lightness, saturation),
                rgb(color),
                "{color:06x}"
            );
        }
    }

    #[test]
    fn the_gradient_of_a_background_is_the_one_of_its_theme() {
        for (name, theme) in THEMES {
            assert_eq!(
                gradient_of(theme.palette.background),
                theme.gradient,
                "{name}"
            );
        }
        // Black only gets lighter at the top, and white, darker at the
        // bottom.
        let black = gradient_of(Rgb::new(0, 0, 0));
        assert_eq!(black.bottom, Rgb::new(0, 0, 0));
        assert!(
            [black.top.r, black.top.g, black.top.b]
                .iter()
                .all(|&channel| (1..0x20).contains(&channel))
        );
        let white = gradient_of(Rgb::new(0xff, 0xff, 0xff));
        assert_eq!(white.top, Rgb::new(0xff, 0xff, 0xff));
        assert!(white.bottom.r < 0xff);
    }

    #[test]
    fn an_own_theme_takes_what_it_does_not_say_from_the_themes_of_meiga() {
        let (background, foreground) = (rgb(0x002b36), rgb(0xeee8d5));
        let colors = Colors::new(background, foreground);
        let theme = Theme::own(&colors);
        let palette = &theme.palette;
        assert_eq!(palette.colors[..16], PASTEL);
        assert_eq!(
            (palette.background, palette.foreground),
            (background, foreground)
        );
        assert_eq!(theme.accent, PASTEL[BLUE]);
        assert_eq!(palette.cursor, PASTEL[BLUE]);
        assert_eq!(palette.selection, background.mix(foreground, 51));
        assert_eq!(theme.gradient, gradient_of(background));
        assert_eq!(
            theme.ui,
            Ui::derive(background, foreground, PASTEL[BLUE], &PASTEL)
        );
        // The cube and the greys of xterm.
        assert_eq!(palette.colors[16..], FRAGA.palette.colors[16..]);
    }

    #[test]
    fn an_own_theme_keeps_every_colour_that_it_says() {
        let mut named = [None; 16];
        for (index, color) in named.iter_mut().enumerate() {
            *color = Some(Rgb::new(index as u8, 0x10, 0x20));
        }
        let gradient = Gradient {
            top: rgb(0x303030),
            bottom: rgb(0x101010),
        };
        let colors = Colors {
            cursor: Some(rgb(0xff0000)),
            selection: Some(rgb(0x0000ff)),
            accent: Some(rgb(0x00ff00)),
            named,
            gradient: Some(gradient),
            ..Colors::new(rgb(0x202020), rgb(0xe0e0e0))
        };
        let theme = Theme::own(&colors);
        let expected: Vec<_> = named.iter().map(|color| color.unwrap()).collect();
        assert_eq!(theme.palette.colors[..16], expected[..]);
        assert_eq!(
            (theme.palette.cursor, theme.palette.selection, theme.accent),
            (rgb(0xff0000), rgb(0x0000ff), rgb(0x00ff00))
        );
        assert_eq!(theme.gradient, gradient);
        // The indicators and the folders take its red and its yellow.
        assert_eq!(
            (theme.ui.ended, theme.ui.bell, theme.ui.matched),
            (
                Rgb::new(1, 0x10, 0x20),
                Rgb::new(3, 0x10, 0x20),
                rgb(0x00ff00)
            )
        );
        // Without an accent, the one of its blue, which is the cursor too.
        let colors = Colors {
            accent: None,
            cursor: None,
            ..colors
        };
        let theme = Theme::own(&colors);
        assert_eq!(theme.accent, Rgb::new(4, 0x10, 0x20));
        assert_eq!(theme.palette.cursor, Rgb::new(4, 0x10, 0x20));
    }

    #[test]
    fn an_own_light_theme_takes_it_from_the_light_theme_of_meiga() {
        // The background and the text of Solarized Light, and its red.
        let (background, foreground) = (rgb(0xfdf6e3), rgb(0x657b83));
        let mut colors = Colors::new(background, foreground);
        colors.named[1] = Some(rgb(0xdc322f));
        let theme = Theme::own(&colors);
        let mut named = INK;
        named[1] = rgb(0xdc322f);
        let palette = &theme.palette;
        assert_eq!(palette.colors[..16], named);
        assert_eq!([theme.accent, palette.cursor], [INK[BLUE]; 2]);
        assert_eq!(palette.selection, background.mix(foreground, 51));
        assert_eq!(theme.gradient, gradient_of(background));
        assert_eq!(
            theme.ui,
            Ui::derive_light(background, foreground, INK[BLUE], &named)
        );
        assert_eq!(theme.ui.ended, rgb(0xdc322f));
    }

    #[test]
    fn a_theme_is_dark_when_its_background_is_darker_than_its_text() {
        for (name, theme) in THEMES {
            let palette = &theme.palette;
            let scheme = Scheme::of(palette.background, palette.foreground);
            assert_eq!(theme.scheme(), scheme, "{name}");
            assert_eq!(scheme == Scheme::Light, name == "clareira");
        }
        for (background, foreground, scheme) in [
            (0xfdf6e3, 0x657b83, Scheme::Light),
            (0x002b36, 0x839496, Scheme::Dark),
            // Green looks lighter than blue of the same value.
            (0x0000ff, 0x00ff00, Scheme::Dark),
            (0x00ff00, 0x0000ff, Scheme::Light),
            (0x808080, 0x808080, Scheme::Light),
        ] {
            let (background, foreground) = (rgb(background), rgb(foreground));
            assert_eq!(
                Scheme::of(background, foreground),
                scheme,
                "{foreground:?} on {background:?}"
            );
            let theme = Theme::own(&Colors::new(background, foreground));
            assert_eq!(theme.scheme(), scheme);
        }
        assert_eq!(Scheme::default(), Scheme::Dark);
        assert_eq!(
            [Scheme::Dark, Scheme::Light].map(Scheme::other),
            [Scheme::Light, Scheme::Dark]
        );
    }

    #[test]
    fn the_themes_have_their_names_in_any_case() {
        assert_eq!(named("fraga"), Some(&FRAGA));
        assert_eq!(named("NOITE"), Some(&NOITE));
        assert_eq!(named("Queimada"), Some(&QUEIMADA));
        assert_eq!(named("lousa"), Some(&LOUSA));
        assert_eq!(named("Clareira"), Some(&CLAREIRA));
        assert_eq!(named("willow_dream"), None);
        assert_eq!(named(""), None);
        assert_eq!(named(" fraga"), None);
        assert_eq!(THEMES[0], (DEFAULT_NAME, &DEFAULT));
        assert_eq!(THEMES[4], (DEFAULT_LIGHT_NAME, &DEFAULT_LIGHT));
        assert_eq!((DEFAULT, DEFAULT_LIGHT), (FRAGA, CLAREIRA));
    }

    #[test]
    fn the_dark_themes_take_their_colours_from_the_text_and_the_background() {
        for (name, theme, background, foreground, accent) in [
            ("fraga", &FRAGA, 0x0f2f2d, 0xeef5f3, 0xf0907e),
            ("noite", &NOITE, 0x111317, 0xf2f3f5, 0x4cb9ff),
            ("queimada", &QUEIMADA, 0x16142b, 0xefedfb, 0x8ea8ff),
        ] {
            let rgb = |value: u32| Rgb::new((value >> 16) as u8, (value >> 8) as u8, value as u8);
            let (background, foreground, accent) = (rgb(background), rgb(foreground), rgb(accent));
            let palette = &theme.palette;
            assert_eq!(palette.colors[..16], PASTEL, "{name}");
            assert_eq!(
                (palette.background, palette.foreground, palette.cursor),
                (background, foreground, accent),
                "{name}"
            );
            assert_eq!(palette.selection, background.mix(foreground, 51));
            assert_eq!(theme.accent, accent);
            assert_eq!(
                theme.ui,
                Ui::derive(background, foreground, accent, &PASTEL)
            );
            // The cube and the greys of xterm, as in every palette.
            assert_eq!(
                palette.colors[16..],
                Palette::new(CAMPBELL, foreground, background, accent, accent).colors[16..]
            );
        }
    }

    #[test]
    fn the_window_of_a_dark_theme_comes_from_its_terminal() {
        let ui = &FRAGA.ui;
        assert_eq!(ui.bar, Rgb::new(0x09, 0x1c, 0x1b));
        assert_eq!(ui.hovered_tab, Rgb::new(0x0d, 0x27, 0x26));
        assert_eq!(ui.tab_text, Rgb::new(0x97, 0xa2, 0xa1));
        assert_eq!(ui.surface, Rgb::new(0x1a, 0x39, 0x37));
        assert_eq!(ui.border, Rgb::new(0x33, 0x4f, 0x4d));
        assert_eq!(ui.highlight, Rgb::new(0x26, 0x43, 0x41));
        assert_eq!(ui.shortcut, Rgb::new(0xa4, 0xb3, 0xb1));
        assert_eq!(ui.disabled, Rgb::new(0x6f, 0x84, 0x82));
        assert_eq!(FRAGA.palette.selection, Rgb::new(0x3c, 0x57, 0x55));
        // The same colour in several places.
        assert_eq!(
            (ui.line, ui.pressed, ui.file),
            (ui.highlight, ui.border, ui.tab_text)
        );
        assert_eq!(
            (ui.text, ui.matched),
            (FRAGA.palette.foreground, FRAGA.accent)
        );
        assert_eq!(
            (ui.ended, ui.bell, ui.folder),
            (PASTEL[1], PASTEL[3], PASTEL[3])
        );
        assert_eq!(ui.dim(ui.text), Rgb::new(0x91, 0xa2, 0xa0));
        assert_eq!(ui.dim(ui.matched), Rgb::new(0x92, 0x6a, 0x5f));
    }

    #[test]
    fn the_window_of_the_light_theme_comes_from_its_terminal() {
        let (theme, ui) = (&CLAREIRA, &CLAREIRA.ui);
        let (background, foreground) = (rgb(0xf2f8f5), rgb(0x17312f));
        let accent = rgb(0xaf3d28);
        let palette = &theme.palette;
        assert_eq!(palette.colors[..16], INK);
        assert_eq!(
            [palette.background, palette.foreground, palette.cursor],
            [background, foreground, accent]
        );
        assert_eq!(palette.selection, rgb(0xc6d0cd));
        assert_eq!(theme.accent, accent);
        assert_eq!(*ui, Ui::derive_light(background, foreground, accent, &INK));
        for (what, color, expected) in [
            ("bar", ui.bar, 0xdce4e1),
            ("hovered tab", ui.hovered_tab, 0xe9f0ed),
            ("title", ui.tab_text, 0x526765),
            ("hovered title", ui.hovered_text, 0x344c4a),
            ("separator", ui.separator, 0xc4cecb),
            ("hovered button", ui.button_hovered, 0xc8d2cf),
            ("pressed button", ui.button_pressed, 0xbcc7c4),
            ("surface", ui.surface, 0xf9fcfa),
            ("border", ui.border, 0xc2ccca),
            ("highlight", ui.highlight, 0xe7ecea),
            ("selected", ui.selected, 0xdce2e0),
            ("pressed", ui.pressed, 0xd5dbd9),
            ("disabled", ui.disabled, 0x93a09e),
            ("shortcut", ui.shortcut, 0x5b6e6c),
            ("thumb", ui.thumb, 0xbbc6c3),
            ("wide thumb", ui.wide_thumb, 0xa6b3b0),
            ("dragged thumb", ui.dragged_thumb, 0x849492),
        ] {
            assert_eq!(color, rgb(expected), "{what}");
        }
        // The same colour in several places.
        assert_eq!(
            [ui.line, ui.file, ui.text, ui.matched],
            [ui.highlight, ui.tab_text, foreground, accent]
        );
        assert_eq!([ui.ended, ui.bell, ui.folder], [INK[1], INK[3], INK[3]]);
        assert_eq!(
            [ui.text, ui.matched].map(|color| ui.dim(color)),
            [rgb(0x627573), rgb(0xc87d6e)]
        );
    }

    #[test]
    fn the_groups_have_the_colours_of_chrome_for_its_dark_and_light_frames() {
        let colors = |ui: Ui| GroupColor::ALL.map(|color| ui.group(color));
        let dark = [
            0xa8bcff, 0xcb93ff, 0xff96de, 0xff928b, 0xffb379, 0xffdd7a, 0x87eb84, 0x88e3eb,
        ];
        let light = [
            0x436bd7, 0x9d39f3, 0xc809a8, 0xdb1b2b, 0xff9436, 0xeaab00, 0x188129, 0x007b83,
        ];
        for (name, theme) in &THEMES[..4] {
            assert_eq!(colors(theme.ui), dark.map(rgb), "{name}");
        }
        assert_eq!(colors(CLAREIRA.ui), light.map(rgb));
    }

    #[test]
    fn lousa_keeps_the_colours_of_meiga_before_its_themes() {
        let palette = &LOUSA.palette;
        assert_eq!(palette.colors[..16], CAMPBELL);
        assert_eq!(
            (
                palette.foreground,
                palette.background,
                palette.cursor,
                palette.selection
            ),
            (
                Rgb::new(0xd4, 0xd7, 0xdd),
                Rgb::new(0x16, 0x18, 0x1d),
                Rgb::new(0xd4, 0xd7, 0xdd),
                Rgb::new(0x26, 0x4f, 0x78)
            )
        );
        let ui = &LOUSA.ui;
        assert_eq!(
            [
                ui.bar,
                ui.hovered_tab,
                ui.tab_text,
                ui.hovered_text,
                ui.separator
            ],
            [
                Rgb::new(0x0e, 0x10, 0x14),
                Rgb::new(0x1c, 0x1f, 0x25),
                Rgb::new(0x9a, 0xa0, 0xaa),
                Rgb::new(0xc9, 0xcd, 0xd4),
                Rgb::new(0x2b, 0x2f, 0x37)
            ]
        );
        assert_eq!(
            [
                ui.surface,
                ui.border,
                ui.highlight,
                ui.selected,
                ui.disabled
            ],
            [
                Rgb::new(0x1c, 0x1f, 0x25),
                Rgb::new(0x3a, 0x3f, 0x49),
                Rgb::new(0x2b, 0x2f, 0x37),
                Rgb::new(0x37, 0x3c, 0x47),
                Rgb::new(0x5c, 0x62, 0x6d)
            ]
        );
        assert_eq!(
            [ui.ended, ui.bell, ui.folder, ui.matched, ui.thumb],
            [
                Rgb::new(0xe7, 0x48, 0x56),
                Rgb::new(0xe5, 0xc0, 0x7b),
                Rgb::new(0xdc, 0xb6, 0x7a),
                Rgb::new(0x2a, 0xaa, 0xff),
                Rgb::new(0x4e, 0x53, 0x5c)
            ]
        );
        // The shortcuts, which meiga did not show before, as in the other
        // themes.
        assert_eq!(ui.shortcut, Rgb::new(0x94, 0x97, 0x9d));
    }

    #[test]
    fn the_text_of_every_theme_is_readable() {
        for (name, theme) in THEMES {
            let (ui, palette) = (&theme.ui, &theme.palette);
            for (what, text, background) in [
                ("text", palette.foreground, palette.background),
                ("selected text", palette.foreground, palette.selection),
                ("title", ui.tab_text, ui.bar),
                ("hovered title", ui.hovered_text, ui.hovered_tab),
                ("item", ui.text, ui.surface),
                ("highlighted item", ui.text, ui.highlight),
                ("selected entry", ui.text, ui.selected),
                ("shortcut", ui.shortcut, ui.surface),
                ("highlighted shortcut", ui.shortcut, ui.highlight),
                ("file", ui.file, ui.surface),
                ("match", ui.matched, ui.surface),
                ("highlighted match", ui.matched, ui.highlight),
                ("dim text", ui.dim(ui.text), ui.surface),
            ] {
                let contrast = contrast(text, background);
                assert!(contrast >= 4.5, "{name} {what}: {contrast:.2}");
            }
        }
        // And the colours of the programs, but the two blacks, on the
        // backgrounds of the pastel palette.
        for (name, theme) in &THEMES[..3] {
            for (index, &color) in PASTEL.iter().enumerate() {
                let contrast = contrast(color, theme.palette.background);
                assert!(
                    index % 8 == 0 || contrast >= 6.0,
                    "{name} {index}: {contrast:.2}"
                );
            }
        }
        // And the ones of the light theme, but the two whites, also where
        // its gradient is the darkest: none of them needs to change to be
        // read on it.
        let bottom = CLAREIRA.gradient.bottom;
        for background in [CLAREIRA.palette.background, bottom] {
            for (index, &color) in INK.iter().enumerate() {
                let contrast = contrast(color, background);
                assert!(
                    index % 8 == 7 || contrast >= 4.5 && color.reads_on(background),
                    "{index}: {contrast:.2}"
                );
            }
        }
    }

    #[test]
    fn a_gradient_goes_from_its_top_to_its_bottom() {
        let gradient = FRAGA.gradient;
        let (top, bottom) = (gradient.top, gradient.bottom);
        assert_eq!(gradient.at(0, 1000), top);
        assert_eq!(gradient.at(999, 1000), bottom);
        assert_eq!(gradient.at(1000, 1000), bottom);
        assert_eq!(gradient.at(u32::MAX, u32::MAX), bottom);
        assert_eq!(gradient.at(1, 3), Rgb::new(0x0f, 0x39, 0x37));
        assert_eq!(gradient.at(50, 101), Rgb::new(0x0f, 0x39, 0x37));
        assert_eq!(gradient.at(333, 1000), Rgb::new(0x12, 0x3f, 0x3d));
        // One row, or none: the top; two rows, the top and the bottom.
        assert_eq!(gradient.at(0, 1), top);
        assert_eq!(gradient.at(5, 0), top);
        assert_eq!([0, 1].map(|row| gradient.at(row, 2)), [top, bottom]);
        // Each channel only goes one way.
        let mut previous = top;
        for row in 1..1000 {
            let color = gradient.at(row, 1000);
            assert!(color.r <= previous.r && color.g <= previous.g && color.b <= previous.b);
            previous = color;
        }
    }
}
