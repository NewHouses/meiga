//! Colours, how well text of one reads on another (ADR 0067), and the
//! palette of a terminal.

/// A colour with 8 bits per channel and no transparency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const WHITE: Self = Self::new(0xff, 0xff, 0xff);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// The colour `amount` of the way from this one to `other`: 0 is this
    /// one, and 255 is `other`.
    pub const fn mix(self, other: Rgb, amount: u8) -> Rgb {
        const fn channel(from: u8, to: u8, amount: u8) -> u8 {
            let (from, to, amount) = (from as u32, to as u32, amount as u32);
            // Rounded to the nearest. The result is between `from` and `to`,
            // so it fits in a byte.
            ((from * (255 - amount) + to * amount + 127) / 255) as u8
        }
        Rgb::new(
            channel(self.r, other.r, amount),
            channel(self.g, other.g, amount),
            channel(self.b, other.b, amount),
        )
    }

    /// How light it looks, as the Web Content Accessibility Guidelines
    /// measure it: from 0, black, to 65535, white.
    pub fn luminance(self) -> u32 {
        let [r, g, b] = [self.r, self.g, self.b].map(|value| u32::from(LIGHT[usize::from(value)]));
        (2126 * r + 7152 * g + 722 * b + 5000) / 10_000
    }

    /// Whether text of this colour reads well on `background`: their
    /// contrast is at least 4.5:1, the one that the guidelines ask for.
    pub fn reads_on(self, background: Self) -> bool {
        let (a, b) = (self.luminance(), background.luminance());
        // The contrast is (lighter + 0.05) / (darker + 0.05).
        2 * (a.max(b) + FLARE) >= 9 * (a.min(b) + FLARE)
    }

    /// The colour of text that a program writes in this one on `background`,
    /// so that it reads well there: this one, if it does; or else, if it is
    /// dark as the background, or light as it, the one of its hue that is as
    /// light as this one is dark, or the other way round; and if that is not
    /// enough, as much of black or of white as it needs. A light yellow on
    /// white becomes a dark one, and a dark blue on black, a light one.
    pub fn readable_on(self, background: Self) -> Self {
        if self.reads_on(background) {
            return self;
        }
        // Towards the end that the background is further from: text of that
        // colour always reads well, with at least 4.58:1.
        let light = background.luminance() < MIDDLE;
        let end = if light { Self::WHITE } else { Self::BLACK };
        // In the space of hue, lightness and saturation, the lightness is
        // the middle of the highest and the lowest channels, and with the
        // opposite one, all of them move the same.
        let high = i32::from(self.r.max(self.g).max(self.b));
        let low = i32::from(self.r.min(self.g).min(self.b));
        let step = 255 - high - low;
        let start = if (step > 0) == light {
            // From 255 - `high` to 255 - `low`: it fits in a byte.
            let channel = |value: u8| (i32::from(value) + step) as u8;
            Self::new(channel(self.r), channel(self.g), channel(self.b))
        } else {
            self
        };
        if start.reads_on(background) {
            return start;
        }
        // The least amount that is enough: `short` is not, and `enough` is.
        let (mut short, mut enough) = (0, 255);
        while enough - short > 1 {
            let middle = short + (enough - short) / 2;
            if start.mix(end, middle).reads_on(background) {
                enough = middle;
            } else {
                short = middle;
            }
        }
        start.mix(end, enough)
    }

    /// The one of `inks` whose text reads better on this colour: the one
    /// with more contrast, or the first one if they have the same.
    pub fn best_of(self, inks: [Self; 2]) -> Self {
        let here = self.luminance() + FLARE;
        let [first, second] = inks.map(|ink| {
            let ink = ink.luminance() + FLARE;
            (u64::from(here.max(ink)), u64::from(here.min(ink)))
        });
        // Each pair is a contrast, its first number over its second one.
        inks[usize::from(second.0 * first.1 > first.0 * second.1)]
    }
}

/// How much light each value of a channel gives: the curve of sRGB, from 0
/// to 65535.
static LIGHT: [u16; 256] = {
    let mut light = [0; 256];
    let mut value = 0;
    while value < light.len() {
        let channel = value as f64 / 255.0;
        let linear = if channel <= 0.040_45 {
            channel / 12.92
        } else {
            // To the power of 2.4: its square by the fifth root of its
            // square, which the method of Newton finds from above.
            let base = (channel + 0.055) / 1.055;
            let square = base * base;
            let mut root = 1.0;
            let mut step = 0;
            while step < 32 {
                root = (4.0 * root + square / (root * root * root * root)) / 5.0;
                step += 1;
            }
            square * root
        };
        light[value] = (linear * 65_535.0 + 0.5) as u16;
        value += 1;
    }
    light
};

/// What the guidelines add to each luminance to compare them, the light
/// that a screen reflects: 0.05, in the units of [`Rgb::luminance`].
const FLARE: u32 = 3277;

/// The luminance from which black has more contrast than white: 0.179.
const MIDDLE: u32 = 11_740;

/// The 16 colours of Campbell, the scheme of Windows Terminal by default and
/// of the console of Windows since Windows 10: black, red, green, yellow,
/// blue, magenta, cyan and white, and their bright versions.
pub const CAMPBELL: [Rgb; 16] = [
    Rgb::new(0x0c, 0x0c, 0x0c),
    Rgb::new(0xc5, 0x0f, 0x1f),
    Rgb::new(0x13, 0xa1, 0x0e),
    Rgb::new(0xc1, 0x9c, 0x00),
    Rgb::new(0x00, 0x37, 0xda),
    Rgb::new(0x88, 0x17, 0x98),
    Rgb::new(0x3a, 0x96, 0xdd),
    Rgb::new(0xcc, 0xcc, 0xcc),
    Rgb::new(0x76, 0x76, 0x76),
    Rgb::new(0xe7, 0x48, 0x56),
    Rgb::new(0x16, 0xc6, 0x0c),
    Rgb::new(0xf9, 0xf1, 0xa5),
    Rgb::new(0x3b, 0x78, 0xff),
    Rgb::new(0xb4, 0x00, 0x9e),
    Rgb::new(0x61, 0xd6, 0xd6),
    Rgb::new(0xf2, 0xf2, 0xf2),
];

/// The levels of each component in the cube of the 256 colours of xterm.
const CUBE_LEVELS: [u8; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];

/// The colours of a terminal: the 256 that the programs choose by number,
/// the ones that the text, the background and the cursor have when the
/// program does not choose, and the one of the background of the selection.
/// The ones of a theme ([`crate::theme`]); by default, of the default one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// 0–15 are the named colours, 16–231 a cube of 6 × 6 × 6 and 232–255
    /// greys, from dark to light.
    pub colors: [Rgb; 256],
    pub foreground: Rgb,
    pub background: Rgb,
    pub cursor: Rgb,
    /// The background of the selected cells. The programs cannot change it.
    pub selection: Rgb,
}

impl Palette {
    /// The palette of xterm with the 16 colours `named`.
    pub const fn new(
        named: [Rgb; 16],
        foreground: Rgb,
        background: Rgb,
        cursor: Rgb,
        selection: Rgb,
    ) -> Self {
        let mut colors = [Rgb::new(0, 0, 0); 256];
        let mut index = 0;
        while index < 256 {
            colors[index] = match index {
                0..16 => named[index],
                16..232 => {
                    let cube = index - 16;
                    Rgb::new(
                        CUBE_LEVELS[cube / 36],
                        CUBE_LEVELS[cube / 6 % 6],
                        CUBE_LEVELS[cube % 6],
                    )
                }
                // 8, 18… 238: less than 256.
                _ => {
                    let grey = (8 + 10 * (index - 232)) as u8;
                    Rgb::new(grey, grey, grey)
                }
            };
            index += 1;
        }
        Self {
            colors,
            foreground,
            background,
            cursor,
            selection,
        }
    }
}

impl Default for Palette {
    fn default() -> Self {
        crate::theme::DEFAULT.palette
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_has_the_256_colours_of_xterm() {
        let (text, background, cursor, selection) = (
            Rgb::new(1, 2, 3),
            Rgb::new(4, 5, 6),
            Rgb::new(7, 8, 9),
            Rgb::new(10, 11, 12),
        );
        let palette = Palette::new(CAMPBELL, text, background, cursor, selection);
        assert_eq!(palette.colors[..16], CAMPBELL);
        // The corners of the cube, and a colour inside it: 16 + 36 × 1 +
        // 6 × 2 + 3.
        assert_eq!(palette.colors[16], Rgb::new(0, 0, 0));
        assert_eq!(palette.colors[67], Rgb::new(0x5f, 0x87, 0xaf));
        assert_eq!(palette.colors[231], Rgb::new(0xff, 0xff, 0xff));
        assert_eq!(palette.colors[232], Rgb::new(8, 8, 8));
        assert_eq!(palette.colors[255], Rgb::new(238, 238, 238));
        assert_eq!(
            (
                palette.foreground,
                palette.background,
                palette.cursor,
                palette.selection
            ),
            (text, background, cursor, selection)
        );
        assert_eq!(Palette::default(), crate::theme::FRAGA.palette);
    }

    fn rgb(value: u32) -> Rgb {
        Rgb::new((value >> 16) as u8, (value >> 8) as u8, value as u8)
    }

    /// The luminance from 0 to 1, and the contrast, as the guidelines
    /// define them.
    fn exact(color: Rgb) -> f64 {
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

    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let (a, b) = (exact(a), exact(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_luminance_is_the_one_of_the_guidelines() {
        // The darkest values of a channel are linear, up to 10, and the
        // others follow the curve of sRGB.
        for value in 0..=255 {
            for color in [
                Rgb::new(value, value, value),
                Rgb::new(value, 0, 0),
                Rgb::new(0, value, 0),
                Rgb::new(0, 0, value),
            ] {
                let error = f64::from(color.luminance()) - exact(color) * 65_535.0;
                assert!(error.abs() <= 1.0, "{color:?}: {error}");
            }
        }
        assert_eq!(
            (Rgb::BLACK.luminance(), Rgb::WHITE.luminance()),
            (0, 65_535)
        );
        // Green looks lighter than blue of the same value.
        assert!(rgb(0x00ff00).luminance() > rgb(0x0000ff).luminance());
    }

    #[test]
    fn text_reads_well_from_a_contrast_of_4_5() {
        // The greys on white around the limit, which designers know by
        // heart: #767676 has 4.54:1, and #777777, 4.48:1.
        assert!(rgb(0x767676).reads_on(Rgb::WHITE));
        assert!(!rgb(0x777777).reads_on(Rgb::WHITE));
        assert!(Rgb::WHITE.reads_on(rgb(0x767676)));
        // And on black: #757575 has 4.56:1, and #747474, 4.49:1.
        assert!(rgb(0x757575).reads_on(Rgb::BLACK));
        assert!(!rgb(0x747474).reads_on(Rgb::BLACK));
        assert!(!Rgb::BLACK.reads_on(Rgb::BLACK));
    }

    #[test]
    fn a_colour_that_reads_badly_becomes_one_of_its_hue_that_reads_well() {
        let paper = rgb(0xf2f8f5);
        for (color, background, expected) in [
            // One that reads well stays as it is.
            (0x17312f, paper, 0x17312f),
            (0xb83221, paper, 0xb83221),
            // The light ones on paper become as dark as they are light: the
            // white and the yellow of PowerShell, white itself, and a light
            // blue.
            (0xcccccc, paper, 0x333333),
            (0xf9f1a5, paper, 0x5a5206),
            (0xffffff, paper, 0x000000),
            (0xbcdbff, paper, 0x001f43),
            // And the dark ones on a dark background, light.
            (0x17312f, rgb(0x1d63b3), 0xcee8e6),
            (0x0c0c0c, rgb(0x0037da), 0xf3f3f3),
            // One in the middle is as light as it is dark: it goes towards
            // black, or white, only what it needs.
            (0x808080, paper, 0x717171),
            (0x808080, rgb(0x202020), 0x878787),
            // And on the first background where black has more contrast than
            // white, towards black.
            (0x808080, rgb(0x43825b), 0x030303),
            // One that is on the good side already goes on from there, and
            // not from the other one.
            (0xb83221, rgb(0xc6d0cd), 0xa32c1d),
            (0x5b8cff, rgb(0x1f3d3a), 0x749eff),
        ] {
            let color = rgb(color);
            let readable = color.readable_on(background);
            assert_eq!(readable, rgb(expected), "{color:?} on {background:?}");
        }
    }

    #[test]
    fn every_text_reads_well_on_every_background() {
        // A few values of each channel, as text and as background: what
        // comes out reads well, as the definition of the guidelines says,
        // without the rounding of the integers; and it is only another
        // colour if the first one did not.
        let levels = [0x00, 0x33, 0x5f, 0x80, 0xa7, 0xd7, 0xff];
        let colors: Vec<Rgb> = levels
            .iter()
            .flat_map(|&r| levels.iter().map(move |&g| (r, g)))
            .flat_map(|(r, g)| levels.iter().map(move |&b| Rgb::new(r, g, b)))
            .collect();
        for &background in &colors {
            for &color in &colors {
                let readable = color.readable_on(background);
                let after = contrast(readable, background);
                assert!(after >= 4.499, "{color:?} on {background:?}: {after}");
                let before = contrast(color, background);
                assert_eq!(
                    readable == color,
                    color.reads_on(background),
                    "{color:?} on {background:?}"
                );
                assert!(before < 4.501 || readable == color);
            }
        }
    }

    #[test]
    fn the_best_ink_is_the_one_with_more_contrast() {
        let (dark, white) = (rgb(0x202124), Rgb::WHITE);
        for (background, best) in [
            (0xffdd7a, dark),
            (0xa8bcff, dark),
            (0xff9436, dark),
            (0x436bd7, white),
            (0xdb1b2b, white),
            (0x000000, white),
            (0xffffff, dark),
        ] {
            let background = rgb(background);
            assert_eq!(background.best_of([dark, white]), best, "{background:?}");
            assert_eq!(background.best_of([white, dark]), best, "{background:?}");
        }
        // With the same contrast, as two that are as light, the first one.
        let (red, blue) = (rgb(0x010000), rgb(0x000003));
        assert_eq!(red.luminance(), blue.luminance());
        assert_eq!(Rgb::WHITE.best_of([red, blue]), red);
        assert_eq!(Rgb::WHITE.best_of([blue, red]), blue);
    }

    #[test]
    fn mixing_goes_from_one_colour_to_the_other() {
        let (black, white) = (Rgb::BLACK, Rgb::WHITE);
        assert_eq!(black.mix(white, 0), black);
        assert_eq!(black.mix(white, 255), white);
        assert_eq!(black.mix(white, 85), Rgb::new(85, 85, 85));
        assert_eq!(white.mix(black, 85), Rgb::new(170, 170, 170));
        assert_eq!(
            Rgb::new(10, 200, 30).mix(Rgb::new(20, 100, 30), 128),
            Rgb::new(15, 150, 30)
        );
    }
}
