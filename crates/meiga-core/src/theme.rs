//! The themes of meiga (ADR 0054): the colours of the terminal, and the ones
//! of the window around it.
//!
//! A theme has the colours of a terminal, as a scheme of Windows Terminal:
//! the 16 named ones, the text, the background, the cursor and the
//! selection; an accent, as the themes of Warp, for what stands out in the
//! window; and a vertical gradient, which the background of the terminal
//! has instead of its colour when `config.toml` asks for it. The colours of
//! the window, from the tab bar to the menus, come from the ones of the
//! terminal ([`Ui::derive`]), except in `lousa`, which keeps the ones that
//! meiga had before it had themes.
//!
//! There are four, by their name in `config.toml`: `fraga`, the one by
//! default, of a dark green with an accent of coral; `noite`, nearly black,
//! with a blue one; `queimada`, of a dark indigo, with a lavender one; and
//! `lousa`, the colours of meiga until subphase 8.3, with the palette of
//! Windows Terminal. The first three share [`PASTEL`].
//!
//! And the own ones of the user, from `[[themes]]` in `config.toml` (ADR
//! 0055): a dark background and its text, and whatever else of a scheme of
//! Windows Terminal it says; the rest comes as in the themes of meiga
//! ([`Theme::own`]).

use crate::color::{CAMPBELL, Palette, Rgb};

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

    /// An own theme of the user, with `colors`: what they do not
    /// say comes as in the dark themes of meiga. The 16 colours, from
    /// [`PASTEL`]; the accent, the blue of the palette; the cursor, the
    /// accent; the selection, a fifth of the way from the background to the
    /// text; and the gradient, from the background, as the ones of the
    /// themes of meiga come from theirs ([`gradient_of`]). The colours of
    /// the window come from the ones of the terminal ([`Ui::derive`]), which
    /// is for dark themes ([`is_dark`]).
    pub fn own(colors: &Colors) -> Self {
        let (background, foreground) = (colors.background, colors.foreground);
        let mut named = PASTEL;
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
            ui: Ui::derive(background, foreground, accent, &named),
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
/// steps of hue, lightness and saturation; the ones of `noite`, `queimada`
/// and `lousa` came from theirs so.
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

/// How light `color` looks, as the Web Content Accessibility Guidelines
/// measure it: from 0, black, to 1, white.
pub fn luminance(color: Rgb) -> f64 {
    let linear = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// Whether a theme of text `foreground` on `background` is dark: its
/// background is darker than its text, as the colours of the window that
/// meiga derives need ([`Ui::derive`]).
pub fn is_dark(background: Rgb, foreground: Rgb) -> bool {
    luminance(background) < luminance(foreground)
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

/// The themes, by their name in `config.toml`, the one by default first.
pub static THEMES: [(&str, &Theme); 4] = [
    ("fraga", &FRAGA),
    ("noite", &NOITE),
    ("queimada", &QUEIMADA),
    ("lousa", &LOUSA),
];

/// The theme by default, and its name.
pub const DEFAULT: Theme = FRAGA;
pub const DEFAULT_NAME: &str = "fraga";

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
        let (a, b) = (luminance(a), luminance(b));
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
    fn a_theme_is_dark_when_its_background_is_darker_than_its_text() {
        for (name, theme) in THEMES {
            assert!(
                is_dark(theme.palette.background, theme.palette.foreground),
                "{name}"
            );
        }
        assert!(!is_dark(rgb(0xfdf6e3), rgb(0x657b83)));
        assert!(!is_dark(rgb(0x808080), rgb(0x808080)));
        // Green looks lighter than blue of the same value.
        assert!(is_dark(rgb(0x0000ff), rgb(0x00ff00)));
        assert!(!is_dark(rgb(0x00ff00), rgb(0x0000ff)));
        assert_eq!(luminance(rgb(0x000000)), 0.0);
        assert!((luminance(rgb(0xffffff)) - 1.0).abs() < 1e-12);
        // The darkest values of a channel are linear, and the others follow
        // the curve of sRGB.
        assert!((luminance(rgb(0x0a0a0a)) - 0.003_035_27).abs() < 1e-8);
        assert!((luminance(rgb(0x808080)) - 0.215_860_50).abs() < 1e-8);
    }

    #[test]
    fn the_themes_have_their_names_in_any_case() {
        assert_eq!(named("fraga"), Some(&FRAGA));
        assert_eq!(named("NOITE"), Some(&NOITE));
        assert_eq!(named("Queimada"), Some(&QUEIMADA));
        assert_eq!(named("lousa"), Some(&LOUSA));
        assert_eq!(named("willow_dream"), None);
        assert_eq!(named(""), None);
        assert_eq!(named(" fraga"), None);
        assert_eq!(DEFAULT, FRAGA);
        assert_eq!(THEMES[0], (DEFAULT_NAME, &DEFAULT));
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
