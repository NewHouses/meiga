//! Drawing on pixels in memory.

#![forbid(unsafe_code)]

use meiga_core::color::Rgb;
use meiga_core::geometry::{Point, Rect, Size};

/// A colour as a pixel of the framebuffer, `0x00RRGGBB`: in memory, the bytes
/// blue, green, red and one that is not used.
pub const fn pixel(color: Rgb) -> u32 {
    (color.r as u32) << 16 | (color.g as u32) << 8 | color.b as u32
}

/// `top`, a pixel of colour premultiplied by its opacity, `0xAARRGGBB`, over
/// `below`, another one: what shows of both. Over a pixel of the framebuffer,
/// whose high byte is 0, the opacity of the result is the one of `top`.
pub(crate) const fn over(top: u32, below: u32) -> u32 {
    let through = 255 - (top >> 24);
    let mut out = 0;
    let mut shift = 0;
    while shift < 32 {
        let (high, low) = ((top >> shift) & 0xff, (below >> shift) & 0xff);
        // A premultiplied channel is at most the opacity, so the sum is at
        // most 255, but for the rounding.
        let channel = high + (low * through + 127) / 255;
        out |= if channel > 255 { 255 } else { channel } << shift;
        shift += 8;
    }
    out
}

/// How the coverage of a glyph becomes colour, between the background and the
/// colour of the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blending {
    /// The power to which the two colours are raised before mixing them, in
    /// proportion to the coverage; the mix is raised to its inverse. With 1,
    /// the values of the pixels mix as they are. With more, they mix more as
    /// light does, and the edges get lighter: light text on a dark background
    /// looks heavier, and dark text on a light background thinner.
    pub gamma: f32,
    /// How much the partial coverage of the edges of black text grows before
    /// mixing, from 0 (not at all): the coverage `a` becomes
    /// `a (k + 1) / (a k + 1)`. Lighter text gets proportionally less, and
    /// white text none. It makes up for the gamma, which thins dark text.
    pub contrast: f32,
}

/// The powers of a [`Blending`], which are most of what the shades of a pair
/// of colours cost, computed once for all the pairs (subphase 9.2).
pub(crate) struct Gamma {
    contrast: f32,
    /// Each value of a channel raised to the gamma: its light.
    light: [f32; 256],
    /// The least light whose nearest value is each one: the one halfway
    /// from the value before it. The one of 0 is not used.
    least: [f32; 256],
}

impl Gamma {
    pub(crate) fn new(blending: Blending) -> Self {
        let (gamma, contrast) = valid(blending);
        let light = |value: f32| (value / 255.0).powf(gamma);
        Self {
            contrast,
            light: std::array::from_fn(|value| light(value as f32)),
            least: std::array::from_fn(|value| light((value as f32 - 0.5).max(0.0))),
        }
    }
}

/// The 256 colours between a background and the colour of the text: the
/// colour of a pixel of text with each coverage, from 0 (none: the
/// background) to 255 (all: the colour of the text).
///
/// It is computed once for each pair of colours, so that drawing a pixel of
/// text is reading a table.
#[derive(Clone)]
pub(crate) struct Shades {
    pixels: [u32; 256],
}

impl Shades {
    pub(crate) fn new(text: Rgb, background: Rgb, gamma: &Gamma) -> Self {
        let coverage = coverages(text, gamma.contrast);
        let mut pixels = [0; 256];
        for (shift, text, background) in [
            (16, text.r, background.r),
            (8, text.g, background.g),
            (0, text.b, background.b),
        ] {
            let below = gamma.light[usize::from(background)];
            let rise = gamma.light[usize::from(text)] - below;
            // With more coverage, the light goes only towards the one of the
            // text, and so does its value: it is followed, step by step,
            // instead of raising each light to the inverse of the gamma.
            let mut value = background;
            for (shade, a) in pixels.iter_mut().zip(coverage) {
                let light = below + rise * a;
                if text > background {
                    while value < text && light >= gamma.least[usize::from(value) + 1] {
                        value += 1;
                    }
                } else {
                    while value > text && light < gamma.least[usize::from(value)] {
                        value -= 1;
                    }
                }
                *shade |= u32::from(value) << shift;
            }
        }
        // Exactly the two colours at the ends, without rounding errors.
        pixels[0] = pixel(background);
        pixels[255] = pixel(text);
        Self { pixels }
    }

    /// The pixel of text with `coverage`.
    pub const fn get(&self, coverage: u8) -> u32 {
        self.pixels[coverage as usize]
    }
}

/// How much of a glyph of the colour `text` mixes with its background for
/// each coverage of a pixel. Light text gets lighter edges from the gamma:
/// the `contrast` is for dark text, all of it for black and none for white.
fn coverages(text: Rgb, contrast: f32) -> [f32; 256] {
    let contrast = contrast * (1.0 - lightness(text));
    std::array::from_fn(|coverage| {
        let a = coverage as f32 / 255.0;
        a * (contrast + 1.0) / (a * contrast + 1.0)
    })
}

/// The gamma and the contrast of `blending` that mix: a gamma that is not a
/// positive number mixes as 1, and a contrast that is not a number as 0.
fn valid(blending: Blending) -> (f32, f32) {
    let gamma = if blending.gamma.is_finite() && blending.gamma > 0.0 {
        blending.gamma
    } else {
        1.0
    };
    let contrast = if blending.contrast.is_finite() {
        blending.contrast.max(0.0)
    } else {
        0.0
    };
    (gamma, contrast)
}

/// How bright `color` looks, from 0 (black) to 1 (white).
fn lightness(color: Rgb) -> f32 {
    (0.30 * f32::from(color.r) + 0.59 * f32::from(color.g) + 0.11 * f32::from(color.b)) / 255.0
}

/// What is below a drawing: a colour, or one for each row of pixels, as a
/// gradient (subphase 8.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground<'a> {
    Flat(Rgb),
    /// The row at `y` of the canvas takes `colors[y - top]`; the rows above
    /// the first colour take it, and the rows below the last one, the last.
    Rows {
        colors: &'a [Rgb],
        top: i32,
    },
}

impl Ground<'_> {
    /// The colour of the row at `y`; black for rows without colours.
    pub fn at(self, y: i32) -> Rgb {
        match self {
            Self::Flat(color) => color,
            Self::Rows { colors, top } => {
                let index = usize::try_from(i64::from(y) - i64::from(top)).unwrap_or(0);
                colors
                    .get(index.min(colors.len().saturating_sub(1)))
                    .copied()
                    .unwrap_or(Rgb::new(0, 0, 0))
            }
        }
    }

    /// The same ground for a region of the canvas whose top is `rows` rows
    /// of pixels lower: the row `y` of the region is the row `y + rows` of
    /// the canvas.
    #[must_use]
    pub const fn below(self, rows: i32) -> Self {
        match self {
            Self::Flat(_) => self,
            Self::Rows { colors, top } => Self::Rows {
                colors,
                top: top.saturating_sub(rows),
            },
        }
    }
}

/// How text mixes with a background that changes from a row of pixels to the
/// next, as [`Shades`] mixes it with one colour, but without a table for each
/// pair of colours: the powers of the gamma are in tables for every value of
/// a channel and for every light, fine enough that its colours are the ones
/// of `Shades`, within one step of a channel (subphase 8.3).
pub(crate) struct Mixer {
    contrast: f32,
    /// Each value of a channel raised to the gamma: its light.
    light: [f32; 256],
    /// The value of a channel for each light, raised to the inverse of the
    /// gamma, by its bits as an `f32` from `DARKEST`: its exponent and the 8
    /// high bits of its mantissa, which keep each step within 1/512 of it.
    value: Box<[u8]>,
}

/// The text of a [`Mixer`]: its pixel, the light of its channels, and, for
/// each coverage of a glyph, how much of it mixes, with the contrast of its
/// colour.
pub(crate) struct Ink {
    pixel: u32,
    light: [f32; 3],
    coverage: [f32; 256],
}

/// The bits of the least light that a [`Mixer`] tells from black, 2^-24:
/// with a gamma of 1, it is about 1/65 800 of a step of a channel. The bits
/// of the lights are in the tables from here, without the 15 low ones of the
/// mantissa.
const DARKEST: u32 = 0x3380_0000;
const STEP_BITS: u32 = 15;
/// The place of the light 1 in the table of a [`Mixer`].
const LIGHTEST: usize = ((0x3f80_0000 - DARKEST) >> STEP_BITS) as usize;

impl Mixer {
    pub(crate) fn new(blending: Blending) -> Self {
        let (gamma, contrast) = valid(blending);
        let light = std::array::from_fn(|value| (value as f32 / 255.0).powf(gamma));
        let value = (0..=LIGHTEST)
            .map(|index| {
                // The middle of the lights of each place.
                let bits = DARKEST + ((index as u32) << STEP_BITS) + (1 << (STEP_BITS - 1));
                let light = f32::from_bits(bits).min(1.0);
                // Inside 0..=1, so the conversion neither saturates nor wraps.
                (light.powf(1.0 / gamma) * 255.0).round() as u8
            })
            .collect();
        Self {
            contrast,
            light,
            value,
        }
    }

    /// The text of colour `text`.
    pub(crate) fn ink(&self, text: Rgb) -> Ink {
        Ink {
            pixel: pixel(text),
            light: self.light(text),
            coverage: coverages(text, self.contrast),
        }
    }

    /// The light of the channels of `color`.
    pub(crate) fn light(&self, color: Rgb) -> [f32; 3] {
        [color.r, color.g, color.b].map(|value| self.light[usize::from(value)])
    }

    /// The pixel of `ink` with `coverage` on a background whose channels have
    /// the light `background`; with all of it, exactly the colour of the
    /// text.
    pub(crate) fn mix(&self, ink: &Ink, background: [f32; 3], coverage: u8) -> u32 {
        if coverage == 255 {
            return ink.pixel;
        }
        let a = ink.coverage[usize::from(coverage)];
        let channel = |index: usize| {
            let below = background[index];
            let light = below + (ink.light[index] - below) * a;
            // A light that is not positive is black, and the light is at most
            // 1: the place is in the table.
            let bits = if light > 0.0 { light.to_bits() } else { 0 };
            let place = (bits.saturating_sub(DARKEST) >> STEP_BITS) as usize;
            u32::from(self.value[place.min(LIGHTEST)])
        };
        channel(0) << 16 | channel(1) << 8 | channel(2)
    }
}
/// Pixels in memory, row after row, to draw on.
///
/// Every drawing is cut to the clip rectangle, which is never outside the
/// canvas, so no drawing can write outside it.
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    /// Pixels from the start of a row to the start of the next one. It can be
    /// more than the width, when the memory is bigger than what is in use.
    stride: usize,
    /// The row of the memory where each row of the canvas is, unless they
    /// are in their order, from the first pixel ([`Canvas::with_rows`]).
    rows: Option<&'a [u32]>,
    /// The pixels of each row of the memory before the canvas, if it has
    /// `rows`.
    left: usize,
    size: Size,
    clip: Rect,
}

impl<'a> Canvas<'a> {
    /// A canvas of `size`, whose rows start every `stride` pixels in
    /// `pixels`. Returns `None` if the rows do not fit in `pixels`.
    pub fn new(pixels: &'a mut [u32], size: Size, stride: usize) -> Option<Self> {
        let width = usize::try_from(size.width).ok()?;
        let height = usize::try_from(size.height).ok()?;
        if width > stride || i32::try_from(size.width.max(size.height)).is_err() {
            return None;
        }
        // The last row only needs `width` pixels.
        let needed = match height {
            0 => 0,
            _ => stride.checked_mul(height - 1)?.checked_add(width)?,
        };
        if pixels.len() < needed {
            return None;
        }
        Some(Self {
            pixels,
            stride,
            rows: None,
            left: 0,
            size,
            clip: Rect::from_size(size),
        })
    }

    /// The same canvas, with each of its rows in the row of the memory that
    /// `rows` says, instead of all of them in their order: moving rows of it
    /// is then changing `rows`, without touching their pixels (subphase
    /// 9.2). Returns `None` if `rows` does not have all the rows, or if one
    /// does not fit in the pixels.
    pub(crate) fn with_rows(self, rows: &'a [u32]) -> Option<Self> {
        let width = self.size.width as usize;
        let last = rows.iter().max().map_or(0, |&row| row as usize);
        let needed = last.checked_mul(self.stride)?.checked_add(width)?;
        if rows.len() != self.size.height as usize
            || (!rows.is_empty() && self.pixels.len() < needed)
        {
            return None;
        }
        Some(Self {
            rows: Some(rows),
            ..self
        })
    }

    /// A canvas without pixels, on which nothing is drawn.
    pub fn empty() -> Canvas<'static> {
        Canvas {
            pixels: Default::default(),
            stride: 0,
            rows: None,
            left: 0,
            size: Size::default(),
            clip: Rect::EMPTY,
        }
    }

    /// Where the row `y` of the canvas starts in the pixels.
    #[inline]
    fn row(&self, y: usize) -> usize {
        match self.rows {
            Some(rows) => rows[y] as usize * self.stride + self.left,
            None => y * self.stride,
        }
    }

    pub const fn size(&self) -> Size {
        self.size
    }

    /// The rectangle outside which nothing is drawn.
    pub const fn clip(&self) -> Rect {
        self.clip
    }

    /// The same pixels, with the drawings cut to `rect` too.
    pub fn clipped(&mut self, rect: Rect) -> Canvas<'_> {
        Canvas {
            pixels: &mut *self.pixels,
            clip: self.clip.intersection(rect),
            ..*self
        }
    }

    /// The pixels of `rect` that are in the canvas, as a canvas of their
    /// own: what is drawn at (0, 0) goes to their top-left corner. Its clip
    /// is the part of this clip that is in them.
    pub fn region(&mut self, rect: Rect) -> Canvas<'_> {
        let area = rect.intersection(Rect::from_size(self.size));
        if area.is_empty() {
            return Canvas::empty();
        }
        // The area is inside the canvas: its coordinates are not negative.
        // With a table of rows, its own is a part of it, on the same pixels;
        // without one, its rows fit in the pixels after its first one, as
        // the rows of the canvas fit in all of them.
        let (left, top) = (area.left as usize, area.top as usize);
        let corner = Point::new(-area.left, -area.top);
        let (pixels, rows, left) = match self.rows {
            Some(rows) => (
                &mut *self.pixels,
                Some(&rows[top..area.bottom as usize]),
                self.left + left,
            ),
            None => (&mut self.pixels[top * self.stride + left..], None, 0),
        };
        Canvas {
            pixels,
            stride: self.stride,
            rows,
            left,
            size: area.size(),
            clip: self.clip.intersection(area).offset(corner),
        }
    }

    /// Fills `rect` with `color`.
    pub fn fill(&mut self, rect: Rect, color: Rgb) {
        let area = rect.intersection(self.clip);
        if area.is_empty() {
            return;
        }
        let value = pixel(color);
        // The clip is inside the canvas, so the coordinates are not negative.
        let (left, right) = (area.left as usize, area.right as usize);
        for y in area.top as usize..area.bottom as usize {
            let row = self.row(y);
            self.pixels[row + left..row + right].fill(value);
        }
    }

    /// Fills `rect` with `ground`: each row of pixels with its colour.
    pub fn fill_ground(&mut self, rect: Rect, ground: Ground<'_>) {
        if let Ground::Flat(color) = ground {
            self.fill(rect, color);
            return;
        }
        let area = rect.intersection(self.clip);
        for y in area.top..area.bottom {
            self.fill(
                Rect {
                    top: y,
                    bottom: y + 1,
                    ..area
                },
                ground.at(y),
            );
        }
    }

    /// Draws the border of `rect`, `thickness` pixels wide, inside it.
    pub fn outline(&mut self, rect: Rect, thickness: u32, color: Rgb) {
        for side in rect.border(thickness) {
            self.fill(side, color);
        }
    }

    /// Makes the pixels of `rect` opaque, with an alpha of 255, without
    /// changing their colour: where the frame of DWM goes into the client
    /// area of the window (`DwmExtendFrameIntoClientArea`), DWM shows the
    /// pixels with an alpha of 0, which every drawing leaves, as glass, and
    /// the opaque ones as they are (subphase 8.6). Elsewhere, DWM ignores
    /// the alpha.
    pub fn opaque(&mut self, rect: Rect) {
        let area = rect.intersection(self.clip);
        if area.is_empty() {
            return;
        }
        // The clip is inside the canvas, so the coordinates are not negative.
        let (left, right) = (area.left as usize, area.right as usize);
        for y in area.top as usize..area.bottom as usize {
            let row = self.row(y);
            for value in &mut self.pixels[row + left..row + right] {
                *value |= 0xFF00_0000;
            }
        }
    }

    /// Takes every pixel of `rect` `amount` of the way, out of 255, from the
    /// colour that it has to `color`: a veil over what is drawn there, as
    /// the flash of the bell (subphase 8.4).
    pub fn tint(&mut self, rect: Rect, color: Rgb, amount: u8) {
        let area = rect.intersection(self.clip);
        if area.is_empty() || amount == 0 {
            return;
        }
        // The clip is inside the canvas, so the coordinates are not negative.
        let (left, right) = (area.left as usize, area.right as usize);
        for y in area.top as usize..area.bottom as usize {
            let row = self.row(y);
            for value in &mut self.pixels[row + left..row + right] {
                let below = Rgb::new((*value >> 16) as u8, (*value >> 8) as u8, *value as u8);
                *value = pixel(below.mix(color, amount));
            }
        }
    }

    /// Fills `rect` with `color`, with its corners rounded to `radius`
    /// pixels, or to half of its shorter side, if that is less. The pixels
    /// on the edge of each corner mix `color` with `background`, which they
    /// must already have, by how much of each one the rounded rectangle
    /// covers, so that the edge looks smooth: as much as the circle of the
    /// corner goes past the middle of the pixel, plus a half. The pixels
    /// outside it stay as they are.
    pub fn fill_rounded(&mut self, rect: Rect, radius: u32, color: Rgb, background: Rgb) {
        self.rounded(rect, radius, color, Some(background), true);
    }

    /// Fills `rect` with `color` as [`Canvas::fill_rounded`] does, but only
    /// with its top corners rounded: the bottom ones stay square, as the
    /// ones of a tab joined to what is below it.
    pub fn fill_rounded_top(&mut self, rect: Rect, radius: u32, color: Rgb, background: Rgb) {
        self.rounded(rect, radius, color, Some(background), false);
    }

    /// Fills `rect` with `color` as [`Canvas::fill_rounded`] does, over what
    /// the canvas has: the pixels on the edge of each corner mix `color`
    /// with the ones that they have, by the same coverage. Drawn twice on
    /// the same pixels, the edges get darker: what is below has to be drawn
    /// again first.
    pub fn fill_rounded_over(&mut self, rect: Rect, radius: u32, color: Rgb) {
        self.rounded(rect, radius, color, None, true);
    }

    /// Fills `rect` with `color`, with its top corners rounded to `radius`,
    /// and its bottom ones too if `bottom`, mixing the pixels on their edges
    /// with `background`, or without it with the ones that they have.
    fn rounded(
        &mut self,
        rect: Rect,
        radius: u32,
        color: Rgb,
        background: Option<Rgb>,
        bottom: bool,
    ) {
        let radius = radius.min(rect.width() / 2).min(rect.height() / 2);
        if radius == 0 {
            self.fill(rect, color);
            return;
        }
        // A corner is a few pixels.
        let side = radius as i32;
        self.fill(
            Rect::new(rect.left + side, rect.top, rect.right - side, rect.bottom),
            color,
        );
        let sides_bottom = if bottom {
            rect.bottom - side
        } else {
            rect.bottom
        };
        for (left, right) in [
            (rect.left, rect.left + side),
            (rect.right - side, rect.right),
        ] {
            self.fill(Rect::new(left, rect.top + side, right, sides_bottom), color);
        }
        let radius = radius as f32;
        for y in 0..side {
            for x in 0..side {
                // From the centre of the circle, `radius` pixels from both
                // sides of the corner, to the middle of the pixel.
                let (across, down) = (radius - x as f32 - 0.5, radius - y as f32 - 0.5);
                let coverage = (radius + 0.5 - across.hypot(down)).clamp(0.0, 1.0);
                // Between 0 and 255.
                let amount = (coverage * 255.0).round() as u8;
                if amount == 0 {
                    continue;
                }
                let corners = [
                    (rect.left + x, rect.top + y),
                    (rect.right - 1 - x, rect.top + y),
                    (rect.left + x, rect.bottom - 1 - y),
                    (rect.right - 1 - x, rect.bottom - 1 - y),
                ];
                let count = if bottom { 4 } else { 2 };
                for &(column, row) in &corners[..count] {
                    self.mix_pixel(column, row, color, amount, background);
                }
            }
        }
    }

    /// Paints the pixel at (`x`, `y`), if it is inside the clip, `amount`
    /// of the way, out of 255, from `background` to `color`, or without it
    /// from the colour that it has.
    fn mix_pixel(&mut self, x: i32, y: i32, color: Rgb, amount: u8, background: Option<Rgb>) {
        if !self.clip.contains_point(Point::new(x, y)) {
            return;
        }
        // The clip is inside the canvas, so the coordinates are not negative.
        let index = self.row(y as usize) + x as usize;
        let below = background.unwrap_or_else(|| {
            let value = self.pixels[index];
            Rgb::new((value >> 16) as u8, (value >> 8) as u8, value as u8)
        });
        self.pixels[index] = pixel(below.mix(color, amount));
    }

    /// Draws the coverage of a glyph whose cell has its top-left corner at
    /// `at`. `coverage` has rows of `width` bytes, and only its rectangle
    /// `ink` is drawn: each pixel with coverage takes its colour from
    /// `shades`, and the others stay as they are, so they must already be
    /// the background of `shades`. If `ink` is not inside `coverage`,
    /// nothing is drawn.
    pub(crate) fn draw_coverage(
        &mut self,
        at: Point,
        coverage: &[u8],
        width: usize,
        ink: Rect,
        shades: &Shades,
    ) {
        self.draw_glyph(at, coverage, width, ink, |pixel, c, _| {
            if c != 0 {
                *pixel = shades.get(c);
            }
        });
    }

    /// Draws a glyph in colour whose cell has its top-left corner at `at`,
    /// over what the canvas has. `pixels` has rows of `width` pixels,
    /// premultiplied `0xAARRGGBB`, and only its rectangle `ink` is drawn. If
    /// `ink` is not inside `pixels`, nothing is drawn.
    pub fn draw_colour(&mut self, at: Point, pixels: &[u32], width: usize, ink: Rect) {
        self.draw_glyph(at, pixels, width, ink, |pixel, colour, _| {
            if colour != 0 {
                *pixel = over(colour, *pixel) & 0x00ff_ffff;
            }
        });
    }

    /// Calls `paint` with each pixel of the canvas under the rectangle
    /// `ink` of a glyph whose cell has its top-left corner at `at`, inside
    /// the clip, the pixel of the glyph there, and the row of the canvas.
    /// `glyph` has rows of `width` pixels. If `ink` is not inside `glyph`,
    /// it does nothing.
    pub(crate) fn draw_glyph<P: Copy>(
        &mut self,
        at: Point,
        glyph: &[P],
        width: usize,
        ink: Rect,
        mut paint: impl FnMut(&mut u32, P, i32),
    ) {
        let rows = glyph.len().checked_div(width).unwrap_or(0);
        let (Ok(columns), Ok(rows)) = (i32::try_from(width), i32::try_from(rows)) else {
            return;
        };
        if ink.is_empty() || !Rect::new(0, 0, columns, rows).contains(ink) {
            return;
        }
        let area = ink.offset(at).intersection(self.clip);
        if area.is_empty() {
            return;
        }
        // The area is inside the clip, so inside the canvas, and inside the
        // ink moved to `at`, so `x - at.x` and `y - at.y` are inside the
        // glyph: none of the differences is negative.
        let (from, to) = ((area.left - at.x) as usize, (area.right - at.x) as usize);
        for y in area.top..area.bottom {
            let source = (y - at.y) as usize * width;
            let target = self.row(y as usize);
            let row = &glyph[source + from..source + to];
            let pixels =
                &mut self.pixels[target + area.left as usize..target + area.right as usize];
            for (pixel, &value) in pixels.iter_mut().zip(row) {
                paint(pixel, value, y);
            }
        }
    }

    /// The pixel at (`x`, `y`), or `None` outside the canvas.
    pub fn get(&self, x: u32, y: u32) -> Option<u32> {
        if x >= self.size.width || y >= self.size.height {
            return None;
        }
        // Inside the canvas, whose rows fit in the pixels.
        self.pixels.get(self.row(y as usize) + x as usize).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(0xff, 0, 0);
    const BLUE: Rgb = Rgb::new(0, 0, 0xff);

    #[test]
    fn pixels_are_red_green_blue_from_the_high_byte() {
        assert_eq!(pixel(Rgb::new(0x12, 0x34, 0x56)), 0x0012_3456);
    }

    #[test]
    fn rows_must_fit_in_the_memory() {
        let mut pixels = [0; 30];
        assert!(Canvas::new(&mut pixels, Size::new(10, 3), 10).is_some());
        assert!(Canvas::new(&mut pixels, Size::new(8, 3), 11).is_some());
        assert!(Canvas::new(&mut pixels, Size::new(10, 4), 10).is_none());
        assert!(Canvas::new(&mut pixels, Size::new(11, 2), 10).is_none());
    }

    #[test]
    fn fill_is_cut_to_the_canvas_and_respects_the_stride() {
        let mut pixels = [0; 6 * 4];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 6).unwrap();
        canvas.fill(Rect::new(-5, 2, 100, 100), RED);
        assert_eq!(canvas.get(0, 1), Some(0));
        assert_eq!(canvas.get(0, 2), Some(pixel(RED)));
        assert_eq!(canvas.get(3, 3), Some(pixel(RED)));
        assert_eq!(canvas.get(4, 3), None);
        // The two pixels after each row belong to nobody: they stay as they
        // were.
        assert_eq!(pixels[2 * 6 + 4..2 * 6 + 6], [0, 0]);
        assert_eq!(pixels[3 * 6..3 * 6 + 4], [pixel(RED); 4]);
    }

    #[test]
    fn clipped_canvases_only_draw_inside_the_clip() {
        let mut pixels = [0; 10 * 10];
        let mut canvas = Canvas::new(&mut pixels, Size::new(10, 10), 10).unwrap();
        let mut clipped = canvas.clipped(Rect::new(2, 2, 5, 5));
        assert_eq!(clipped.clip(), Rect::new(2, 2, 5, 5));
        clipped.fill(Rect::new(0, 0, 10, 10), BLUE);
        let mut twice = clipped.clipped(Rect::new(4, 4, 20, 20));
        assert_eq!(twice.clip(), Rect::new(4, 4, 5, 5));
        twice.fill(Rect::new(0, 0, 10, 10), RED);
        let painted = pixels.iter().filter(|&&p| p != 0).count();
        assert_eq!(painted, 9);
        assert_eq!(pixels[4 * 10 + 4], pixel(RED));
        assert_eq!(pixels[2 * 10 + 2], pixel(BLUE));
    }

    #[test]
    fn regions_draw_from_their_own_corner_and_keep_the_clip() {
        let mut pixels = [0; 6 * 5];
        let mut canvas = Canvas::new(&mut pixels, Size::new(5, 5), 6).unwrap();
        let mut clipped = canvas.clipped(Rect::new(0, 0, 5, 4));
        // Columns 1 to 3, from row 2 to the bottom, of which the clip keeps
        // two rows.
        let mut region = clipped.region(Rect::new(1, 2, 4, 10));
        assert_eq!(region.size(), Size::new(3, 3));
        assert_eq!(region.clip(), Rect::new(0, 0, 3, 2));
        region.fill(Rect::new(-1, 0, 100, 100), RED);
        assert_eq!(region.get(0, 0), Some(pixel(RED)));
        assert_eq!(region.get(2, 2), Some(0));
        assert_eq!(region.get(3, 0), None);
        assert_eq!(canvas.get(1, 2), Some(pixel(RED)));
        assert_eq!(canvas.get(3, 3), Some(pixel(RED)));
        assert_eq!(canvas.get(0, 2), Some(0));
        assert_eq!(canvas.get(4, 3), Some(0));
        assert_eq!(canvas.get(1, 4), Some(0));
        let mut outside = canvas.region(Rect::new(0, 7, 5, 9));
        assert_eq!(outside.size(), Size::default());
        outside.fill(Rect::new(0, 0, 10, 10), BLUE);
        assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), 6);
    }

    #[test]
    fn a_canvas_with_its_rows_in_another_order_draws_the_same() {
        // Everything that a canvas draws, in a clip, in a region and in a
        // region of it.
        fn draw(canvas: &mut Canvas<'_>) {
            let green = Rgb::new(0x20, 0xc0, 0x40);
            canvas.fill(Rect::new(-3, 1, 7, 9), BLUE);
            let colors = [RED, BLUE, green, WHITE, BLACK];
            let ground = Ground::Rows {
                colors: &colors,
                top: 2,
            };
            let mut clipped = canvas.clipped(Rect::new(1, 0, 11, 8));
            clipped.fill_ground(Rect::new(6, 2, 20, 20), ground);
            clipped.outline(Rect::new(2, 2, 9, 7), 1, WHITE);
            clipped.fill_rounded_over(Rect::new(3, 1, 10, 9), 3, green);
            clipped.tint(Rect::new(0, 3, 12, 5), RED, 90);
            let mut region = clipped.region(Rect::new(2, 1, 12, 9));
            region.opaque(Rect::new(1, 1, 4, 3));
            region.fill_rounded(Rect::new(4, 2, 9, 7), 2, RED, BLACK);
            let coverage = [255, 0, 51, 0, 128, 255];
            let mut inner = region.region(Rect::new(1, 2, 10, 8));
            inner.draw_coverage(
                Point::new(1, 1),
                &coverage,
                3,
                Rect::new(0, 0, 3, 2),
                &shades(WHITE, BLUE, LINEAR),
            );
            let colours = [0xffff_0000, 0x8000_4000, 0, 0xff00_00ff];
            inner.draw_colour(Point::new(5, 3), &colours, 2, Rect::new(0, 0, 2, 2));
        }
        let size = Size::new(12, 10);
        let mut straight = [0; 12 * 10];
        draw(&mut Canvas::new(&mut straight, size, 12).unwrap());
        // In rows of 15 pixels of a memory of 13: some of them, and the last
        // three pixels of each one, belong to nobody.
        let rows = [4, 3, 0, 9, 11, 5, 6, 12, 2, 1];
        let mut pixels = [0x0012_3456; 15 * 13];
        let mut canvas = Canvas::new(&mut pixels, size, 15)
            .and_then(|canvas| canvas.with_rows(&rows))
            .unwrap();
        canvas.fill(Rect::new(0, 0, 12, 10), BLACK);
        draw(&mut canvas);
        for y in 0..10 {
            for x in 0..12 {
                let wanted = Some(straight[(y * 12 + x) as usize]);
                assert_eq!(canvas.get(x, y), wanted, "({x}, {y})");
            }
        }
        assert!(straight.iter().filter(|&&value| value != 0).count() > 60);
        for (index, &value) in pixels.iter().enumerate() {
            let (row, x) = (index / 15, index % 15);
            let used = x < 12 && rows.contains(&(row as u32));
            assert!(used || value == 0x0012_3456, "({x}, {row})");
        }
    }

    #[test]
    fn the_rows_of_a_canvas_must_be_its_rows_and_fit() {
        let mut pixels = [0; 10 * 4 - 2];
        let mut fits = |rows: &[u32]| {
            Canvas::new(&mut pixels, Size::new(8, 3), 10)
                .and_then(|canvas| canvas.with_rows(rows))
                .is_some()
        };
        assert!(fits(&[3, 0, 2]));
        assert!(!fits(&[3, 0]));
        assert!(!fits(&[3, 0, 2, 1]));
        assert!(!fits(&[4, 0, 2]));
        assert!(!fits(&[u32::MAX, 0, 2]));
        // Without rows, there is nothing to draw.
        let empty = Canvas::empty().with_rows(&[]).unwrap();
        assert_eq!(empty.get(0, 0), None);
    }

    #[test]
    fn outline_draws_only_the_border() {
        let mut pixels = [0; 6 * 6];
        let mut canvas = Canvas::new(&mut pixels, Size::new(6, 6), 6).unwrap();
        canvas.outline(Rect::new(1, 1, 5, 5), 1, RED);
        assert_eq!(canvas.get(1, 1), Some(pixel(RED)));
        assert_eq!(canvas.get(4, 2), Some(pixel(RED)));
        assert_eq!(canvas.get(2, 2), Some(0));
        assert_eq!(canvas.get(0, 0), Some(0));
        assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), 12);
    }

    #[test]
    fn a_tint_veils_what_is_in_its_rectangle_inside_the_clip() {
        let mut pixels = [0; 6 * 4];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 6).unwrap();
        let (below, veil) = (Rgb::new(0x20, 0x80, 0xc0), Rgb::new(0xf0, 0x40, 0x10));
        canvas.fill(Rect::new(0, 0, 4, 2), below);
        let mut clipped = canvas.clipped(Rect::new(0, 1, 4, 4));
        clipped.tint(Rect::new(1, 0, 3, 10), veil, 51);
        // A fifth of the way to the veil, inside the clip, from the left side
        // of the rectangle to the right one.
        assert_eq!(canvas.get(1, 0), Some(pixel(below)));
        assert_eq!(canvas.get(0, 1), Some(pixel(below)));
        assert_eq!(canvas.get(1, 1), Some(pixel(below.mix(veil, 51))));
        assert_eq!(
            canvas.get(2, 3),
            Some(pixel(Rgb::new(0, 0, 0).mix(veil, 51)))
        );
        assert_eq!(canvas.get(3, 1), Some(pixel(below)));
        // The pixels after each row belong to nobody.
        assert_eq!(pixels[6 + 4..6 + 6], [0, 0]);
        // Nothing of the way is nothing.
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 6).unwrap();
        canvas.tint(Rect::new(0, 0, 4, 4), veil, 0);
        assert_eq!(canvas.get(0, 0), Some(pixel(below)));
    }

    #[test]
    fn an_empty_canvas_draws_nothing() {
        let mut canvas = Canvas::empty();
        canvas.fill(Rect::new(0, 0, 10, 10), RED);
        assert_eq!(canvas.get(0, 0), None);
    }

    #[test]
    fn opaque_pixels_keep_their_colour_inside_the_clip() {
        let mut pixels = [0; 6 * 3];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 3), 6).unwrap();
        canvas.fill(Rect::new(0, 0, 4, 3), RED);
        canvas
            .clipped(Rect::new(0, 1, 4, 3))
            .opaque(Rect::new(1, 0, 3, 10));
        assert_eq!(canvas.get(1, 0), Some(pixel(RED)));
        assert_eq!(canvas.get(0, 1), Some(pixel(RED)));
        assert_eq!(canvas.get(1, 1), Some(0xFF00_0000 | pixel(RED)));
        assert_eq!(canvas.get(2, 2), Some(0xFF00_0000 | pixel(RED)));
        assert_eq!(canvas.get(0, 2), Some(pixel(RED)));
        assert_eq!(canvas.get(3, 1), Some(pixel(RED)));
        // A fill leaves them as before, transparent for DWM.
        canvas.fill(Rect::new(1, 1, 2, 2), RED);
        assert_eq!(canvas.get(1, 1), Some(pixel(RED)));
        // The pixels after each row belong to nobody.
        assert_eq!(pixels[6 + 4..6 + 6], [0, 0]);
    }

    /// A grey with this value in its three channels: white over black with
    /// that much of it.
    const fn grey(value: u8) -> u32 {
        pixel(Rgb::new(value, value, value))
    }

    #[test]
    fn rounded_corners_mix_the_colour_with_the_background_on_their_edge() {
        // The circle of radius 3 leaves out the pixel of each corner, and
        // covers 0.58 and 0.95 of the next ones, on both of its sides: 149
        // and 242 of 255. The other pixels are all white, also the sides
        // between the corners, and nothing is drawn out of the rectangle.
        let mut pixels = [0; 16 * 8];
        let mut canvas = Canvas::new(&mut pixels, Size::new(16, 8), 16).unwrap();
        canvas.fill_rounded(Rect::new(6, 0, 16, 8), 3, WHITE, BLACK);
        let (o, w) = (0, pixel(WHITE));
        let (a, b) = (grey(149), grey(242));
        #[rustfmt::skip]
        let expected = [
            o, o, o, o, o, o, o, a, b, w, w, w, w, b, a, o,
            o, o, o, o, o, o, a, w, w, w, w, w, w, w, w, a,
            o, o, o, o, o, o, b, w, w, w, w, w, w, w, w, b,
            o, o, o, o, o, o, w, w, w, w, w, w, w, w, w, w,
            o, o, o, o, o, o, w, w, w, w, w, w, w, w, w, w,
            o, o, o, o, o, o, b, w, w, w, w, w, w, w, w, b,
            o, o, o, o, o, o, a, w, w, w, w, w, w, w, w, a,
            o, o, o, o, o, o, o, a, b, w, w, w, w, b, a, o,
        ];
        assert_eq!(pixels, expected);
    }

    #[test]
    fn rounded_corners_fit_in_the_rectangle_and_its_clip() {
        // A radius beyond half of the shorter side is that half: 2 in a
        // square of 4, whose corners are partly covered, and no pixel stays
        // as it was.
        let mut pixels = [0; 4 * 4];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 4).unwrap();
        canvas.fill_rounded(Rect::new(0, 0, 4, 4), 10, WHITE, BLACK);
        assert_eq!(canvas.get(0, 0), Some(grey(97)));
        assert_eq!(canvas.get(1, 0), Some(grey(234)));
        assert_eq!(canvas.get(1, 1), Some(pixel(WHITE)));
        assert!(pixels.iter().all(|&p| p != 0));
        // Also when the shorter side is the width, or the height: 2, and not
        // 4, which would leave the corners as they were.
        for size in [Size::new(4, 8), Size::new(8, 4)] {
            let mut pixels = [0; 4 * 8];
            let mut canvas = Canvas::new(&mut pixels, size, size.width as usize).unwrap();
            let rect = Rect::new(0, 0, size.width as i32, size.height as i32);
            canvas.fill_rounded(rect, 10, WHITE, BLACK);
            let (right, bottom) = (size.width - 1, size.height - 1);
            for (x, y) in [(0, 0), (right, 0), (0, bottom), (right, bottom)] {
                assert_eq!(canvas.get(x, y), Some(grey(97)), "{size:?}: ({x}, {y})");
            }
            assert!(pixels.iter().all(|&p| p != 0), "{size:?}");
        }
        // An odd side keeps its middle column whole.
        let mut pixels = [0; 5 * 5];
        let mut canvas = Canvas::new(&mut pixels, Size::new(5, 5), 5).unwrap();
        canvas.fill_rounded(Rect::new(0, 0, 5, 5), 2, WHITE, BLACK);
        assert_eq!(canvas.get(2, 0), Some(pixel(WHITE)));
        assert_eq!(canvas.get(2, 4), Some(pixel(WHITE)));
        assert_eq!(canvas.get(0, 2), Some(pixel(WHITE)));
        assert_eq!(canvas.get(0, 0), Some(grey(97)));
        // Without a radius, a plain rectangle.
        let mut pixels = [0; 3 * 3];
        let mut canvas = Canvas::new(&mut pixels, Size::new(3, 3), 3).unwrap();
        canvas.fill_rounded(Rect::new(0, 0, 3, 3), 0, RED, BLACK);
        assert!(pixels.iter().all(|&p| p == pixel(RED)));
        // Cut to the clip, also the corners.
        let mut pixels = [0; 10 * 6];
        let mut canvas = Canvas::new(&mut pixels, Size::new(10, 6), 10).unwrap();
        let mut clipped = canvas.clipped(Rect::new(0, 0, 2, 6));
        clipped.fill_rounded(Rect::new(0, 0, 10, 6), 3, WHITE, BLACK);
        assert_eq!(canvas.get(1, 0), Some(grey(149)));
        assert_eq!(canvas.get(2, 0), Some(0));
        assert_eq!(canvas.get(8, 0), Some(0));
        assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), 10);
    }

    #[test]
    fn only_the_top_corners_of_a_tab_are_rounded() {
        let mut pixels = [0; 10 * 8];
        let mut canvas = Canvas::new(&mut pixels, Size::new(10, 8), 10).unwrap();
        canvas.fill_rounded_top(Rect::new(0, 0, 10, 8), 3, WHITE, BLACK);
        // On the top, as with all of them: the circle of radius 3 leaves
        // out the pixel of each corner, and covers 0.58 and 0.95 of the next
        // ones.
        for (x, y, value) in [
            (0, 0, 0),
            (1, 0, 149),
            (2, 0, 242),
            (0, 1, 149),
            (0, 2, 242),
        ] {
            assert_eq!(canvas.get(x, y), Some(grey(value)), "({x}, {y})");
            assert_eq!(canvas.get(9 - x, y), Some(grey(value)), "({}, {y})", 9 - x);
        }
        // From the fourth row down, all of it, also the corners below.
        assert!((3..8).all(|y| (0..10).all(|x| canvas.get(x, y) == Some(pixel(WHITE)))));
    }

    #[test]
    fn corners_over_the_canvas_mix_with_what_it_has() {
        // A white rectangle over teal, with all three channels, on the left
        // and blue on the right: the edge of each corner mixes with its side.
        const TEAL: Rgb = Rgb::new(0x10, 0x80, 0x70);
        let mut pixels = [0; 16 * 8];
        let mut canvas = Canvas::new(&mut pixels, Size::new(16, 8), 16).unwrap();
        canvas.fill(Rect::new(0, 0, 8, 8), TEAL);
        canvas.fill(Rect::new(8, 0, 16, 8), BLUE);
        canvas.fill_rounded_over(Rect::new(0, 0, 16, 8), 3, WHITE);
        for (x, y, below, amount) in [
            (0, 0, TEAL, 0),
            (1, 0, TEAL, 149),
            (0, 2, TEAL, 242),
            (14, 0, BLUE, 149),
            (15, 7, BLUE, 0),
            (13, 7, BLUE, 242),
        ] {
            assert_eq!(
                canvas.get(x, y),
                Some(pixel(below.mix(WHITE, amount))),
                "({x}, {y})"
            );
        }
        assert_eq!(canvas.get(7, 4), Some(pixel(WHITE)));
        // Only inside the clip.
        let mut clipped = canvas.clipped(Rect::new(0, 0, 1, 8));
        clipped.fill(Rect::new(0, 0, 16, 8), RED);
        clipped.fill_rounded_over(Rect::new(0, 0, 16, 8), 3, BLUE);
        assert_eq!(canvas.get(0, 0), Some(pixel(RED)));
        assert_eq!(canvas.get(0, 1), Some(pixel(RED.mix(BLUE, 149))));
        assert_eq!(canvas.get(1, 0), Some(pixel(TEAL.mix(WHITE, 149))));
    }

    const LINEAR: Blending = Blending {
        gamma: 1.0,
        contrast: 0.0,
    };
    const WHITE: Rgb = Rgb::new(0xff, 0xff, 0xff);
    const BLACK: Rgb = Rgb::new(0, 0, 0);

    fn shades(text: Rgb, background: Rgb, blending: Blending) -> Shades {
        Shades::new(text, background, &Gamma::new(blending))
    }

    /// The shade of `text` on `background` with `coverage`, as `Blending`
    /// says it, with the powers of its three channels.
    fn by_powers(text: Rgb, background: Rgb, blending: Blending, coverage: u8) -> [u8; 3] {
        let (gamma, contrast) = valid(blending);
        let contrast = contrast * (1.0 - lightness(text));
        let a = f32::from(coverage) / 255.0;
        let a = a * (contrast + 1.0) / (a * contrast + 1.0);
        let light = |value: u8| (f32::from(value) / 255.0).powf(gamma);
        [
            (text.r, background.r),
            (text.g, background.g),
            (text.b, background.b),
        ]
        .map(|(text, background)| {
            let below = light(background);
            let mixed = below + (light(text) - below) * a;
            (mixed.powf(1.0 / gamma) * 255.0).round() as u8
        })
    }

    /// How many channels of the shades are not the ones of `by_powers`, among
    /// all of them, for every `step`th value of the text and the background.
    /// They are at most one step away: the light of such a pixel is halfway
    /// between two values, but for the last bits of the powers.
    fn differences(blending: Blending, step: usize) -> (u32, u32) {
        let gamma = Gamma::new(blending);
        let (mut different, mut all) = (0, 0);
        for text in (0..=255).step_by(step) {
            // Three pairs of values at once, one in each channel, with texts
            // of every lightness.
            let text = Rgb::new(text, text.wrapping_add(85), text.wrapping_add(170));
            for background in (0..=255).step_by(step) {
                let background = Rgb::new(
                    background,
                    background.wrapping_mul(3),
                    background.wrapping_add(128),
                );
                let shades = Shades::new(text, background, &gamma);
                for coverage in 1..=254 {
                    let powers = by_powers(text, background, blending, coverage);
                    let [_, r, g, b] = shades.get(coverage).to_be_bytes();
                    for (value, power) in [r, g, b].into_iter().zip(powers) {
                        let far = value.abs_diff(power);
                        assert!(
                            far <= 1,
                            "{blending:?} {text:?} on {background:?}, {coverage}: {value}, {power}"
                        );
                        different += u32::from(far);
                        all += 1;
                    }
                }
            }
        }
        (different, all)
    }

    #[test]
    fn the_shades_are_the_ones_of_the_powers() {
        // The characters that meiga draws itself mix as they are: exactly.
        assert_eq!(differences(LINEAR, 13).0, 0);
        for (gamma, contrast) in [(1.5, 0.5), (2.2, 1.0), (1.0, 0.5), (0.5, 0.0), (1.8, 0.0)] {
            let (different, all) = differences(Blending { gamma, contrast }, 13);
            assert!(
                different <= all / 100_000,
                "{gamma} {contrast}: {different}"
            );
        }
    }

    #[test]
    fn shades_go_from_the_background_to_the_text() {
        let shades = shades(WHITE, BLUE, LINEAR);
        assert_eq!(shades.get(0), pixel(BLUE));
        assert_eq!(shades.get(255), pixel(WHITE));
        assert_eq!(shades.get(51), pixel(Rgb::new(51, 51, 0xff)));
    }

    #[test]
    fn gamma_lightens_the_edges_and_contrast_darkens_those_of_dark_text() {
        let shade = |text, background, blending| shades(text, background, blending).get(128) & 0xff;
        let gamma = Blending {
            gamma: 2.0,
            ..LINEAR
        };
        let contrast = Blending {
            contrast: 1.0,
            ..LINEAR
        };
        // Light text: the gamma makes it heavier, and the contrast does not
        // touch white.
        assert_eq!(shade(WHITE, BLACK, LINEAR), 128);
        assert!(shade(WHITE, BLACK, gamma) > 128);
        assert_eq!(shade(WHITE, BLACK, contrast), 128);
        // Dark text: the gamma makes it thinner, and the contrast heavier.
        assert_eq!(shade(BLACK, WHITE, LINEAR), 127);
        assert!(shade(BLACK, WHITE, gamma) > 127);
        assert!(shade(BLACK, WHITE, contrast) < 127);
        // Values that make no sense mix as linear ones: a gamma that is not
        // a positive number, and a contrast that is not a number, or is
        // negative.
        for (gamma, contrast) in [
            (f32::NAN, -3.0),
            (0.0, 0.0),
            (-1.0, 0.0),
            (f32::INFINITY, 0.0),
            (1.0, f32::NAN),
            (1.0, f32::INFINITY),
        ] {
            let nonsense = Blending { gamma, contrast };
            assert_eq!(shade(BLACK, WHITE, nonsense), 127, "{nonsense:?}");
        }
    }

    #[test]
    fn the_mixer_mixes_as_the_shades_within_a_step() {
        let blendings = [
            LINEAR,
            Blending {
                gamma: 1.5,
                contrast: 0.5,
            },
            Blending {
                gamma: 2.2,
                contrast: 1.0,
            },
            Blending {
                gamma: 1.0,
                contrast: 0.5,
            },
            Blending {
                gamma: f32::NAN,
                contrast: -3.0,
            },
        ];
        // Black, white, the pure ones, a dark grey, and the background, the
        // text, the ends of the gradient and the red of Fraga.
        let colors = [
            BLACK,
            WHITE,
            RED,
            BLUE,
            Rgb::new(1, 2, 3),
            Rgb::new(200, 100, 50),
            Rgb::new(0x0f, 0x2f, 0x2d),
            Rgb::new(0xee, 0xf5, 0xf3),
            Rgb::new(0x17, 0x4a, 0x4a),
            Rgb::new(0x07, 0x28, 0x23),
            Rgb::new(0xff, 0x8a, 0x7a),
        ];
        for blending in blendings {
            let (mixer, gamma) = (Mixer::new(blending), Gamma::new(blending));
            for text in colors {
                let ink = mixer.ink(text);
                for background in colors {
                    let shades = Shades::new(text, background, &gamma);
                    let light = mixer.light(background);
                    for coverage in 1..=254 {
                        let (a, b) = (shades.get(coverage), mixer.mix(&ink, light, coverage));
                        for shift in [0, 8, 16] {
                            let (a, b) = ((a >> shift) & 0xff, (b >> shift) & 0xff);
                            assert!(
                                a.abs_diff(b) <= 1,
                                "{blending:?} {text:?} on {background:?}, {coverage}: {a} and {b}"
                            );
                        }
                    }
                    // All of the coverage: exactly the text.
                    assert_eq!(mixer.mix(&ink, light, 255), pixel(text));
                }
            }
        }
    }

    #[test]
    fn a_ground_of_rows_gives_each_row_its_colour() {
        let colors = [RED, BLUE, WHITE];
        let rows = Ground::Rows {
            colors: &colors,
            top: 2,
        };
        assert_eq!(
            [2, 3, 4].map(|y| rows.at(y)),
            [RED, BLUE, WHITE],
            "from its top"
        );
        // Above the first one and below the last one, theirs.
        assert_eq!([1, i32::MIN].map(|y| rows.at(y)), [RED; 2]);
        assert_eq!([5, i32::MAX].map(|y| rows.at(y)), [WHITE; 2]);
        assert_eq!(Ground::Flat(BLUE).at(7), BLUE);
        assert_eq!(
            Ground::Rows {
                colors: &[],
                top: 0
            }
            .at(0),
            BLACK
        );
        // In a region of the canvas 3 rows lower.
        let below = rows.below(3);
        assert_eq!([-1, 0].map(|y| below.at(y)), [RED, BLUE]);
        assert_eq!(Ground::Flat(RED).below(3), Ground::Flat(RED));
    }

    #[test]
    fn a_ground_fills_each_row_with_its_colour_inside_the_clip() {
        let mut pixels = [0; 4 * 4];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 4).unwrap();
        let colors = [RED, BLUE, WHITE, BLACK];
        let rows = Ground::Rows {
            colors: &colors,
            top: 0,
        };
        canvas
            .clipped(Rect::new(1, 0, 4, 3))
            .fill_ground(Rect::new(0, 1, 3, 10), rows);
        let row = |y: usize| &pixels[y * 4..y * 4 + 4];
        assert_eq!(row(0), [0; 4]);
        assert_eq!(row(1), [0, pixel(BLUE), pixel(BLUE), 0]);
        assert_eq!(row(2), [0, pixel(WHITE), pixel(WHITE), 0]);
        assert_eq!(row(3), [0; 4]);
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 4).unwrap();
        canvas.fill_ground(Rect::new(0, 3, 4, 4), Ground::Flat(RED));
        assert_eq!(&pixels[12..], [pixel(RED); 4]);
    }

    #[test]
    fn coverage_paints_only_the_pixels_with_ink_inside_the_clip() {
        let mut pixels = [0; 8 * 4];
        let mut canvas = Canvas::new(&mut pixels, Size::new(8, 4), 8).unwrap();
        let shades = shades(WHITE, BLACK, LINEAR);
        // A cell of 3 × 2 with coverage in three pixels.
        let coverage = [255, 0, 51, 0, 0, 255];
        canvas.draw_coverage(
            Point::new(2, 1),
            &coverage,
            3,
            Rect::new(0, 0, 3, 2),
            &shades,
        );
        assert_eq!(canvas.get(2, 1), Some(pixel(WHITE)));
        assert_eq!(canvas.get(3, 1), Some(0));
        assert_eq!(canvas.get(4, 1), Some(pixel(Rgb::new(51, 51, 51))));
        assert_eq!(canvas.get(4, 2), Some(pixel(WHITE)));

        // Cut by the clip, and by the edge of the canvas.
        let mut clipped = canvas.clipped(Rect::new(0, 0, 8, 2));
        clipped.draw_coverage(
            Point::new(6, 1),
            &coverage,
            3,
            Rect::new(0, 0, 3, 2),
            &shades,
        );
        assert_eq!(canvas.get(6, 1), Some(pixel(WHITE)));
        assert_eq!(canvas.get(6, 2), Some(0));
        assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), 4);
    }

    #[test]
    fn coverage_outside_its_rows_draws_nothing() {
        let mut pixels = [0; 4 * 4];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 4), 4).unwrap();
        let shades = shades(WHITE, BLACK, LINEAR);
        let coverage = [255; 4];
        for ink in [Rect::new(0, 0, 2, 3), Rect::new(0, 0, 3, 2)] {
            canvas.draw_coverage(Point::new(0, 0), &coverage, 2, ink, &shades);
        }
        canvas.draw_coverage(
            Point::new(0, 0),
            &coverage,
            0,
            Rect::new(0, 0, 1, 1),
            &shades,
        );
        assert!(pixels.iter().all(|&p| p == 0));
    }

    #[test]
    fn a_colour_goes_over_what_is_below_by_its_opacity() {
        // Opaque: only the top one; transparent: only the one below.
        assert_eq!(over(0xff12_3456, 0xff65_4321), 0xff12_3456);
        assert_eq!(over(0, 0xff65_4321), 0xff65_4321);
        // Red at half its opacity over opaque blue: half of each.
        assert_eq!(over(0x8080_0000, 0xff00_00ff), 0xff80_007f);
        // Two layers at half: three quarters.
        assert_eq!(over(0x8000_8000, 0x8000_8000) >> 24, 0xc0);
        // Over a pixel of the framebuffer, without opacity of its own.
        assert_eq!(over(0x8080_0000, 0x0000_00ff) >> 24, 0x80);
    }

    #[test]
    fn colour_goes_over_the_pixels_with_ink_inside_the_clip() {
        let background = Rgb::new(0x10, 0x20, 0x30);
        let mut pixels = [pixel(background); 6 * 2];
        let mut canvas = Canvas::new(&mut pixels, Size::new(6, 2), 6).unwrap();
        // Opaque red, red at half its opacity, and nothing.
        let glyph = [0xffff_0000, 0x8040_0000, 0];
        canvas.draw_colour(Point::new(1, 0), &glyph, 3, Rect::new(0, 0, 3, 1));
        assert_eq!(canvas.get(1, 0), Some(0x00ff_0000));
        assert_eq!(canvas.get(2, 0), Some(0x0048_1018));
        assert_eq!(canvas.get(3, 0), Some(pixel(background)));
        // Cut by the clip, and nothing outside its rows.
        let mut clipped = canvas.clipped(Rect::new(0, 1, 5, 2));
        clipped.draw_colour(Point::new(4, 1), &glyph, 3, Rect::new(0, 0, 3, 1));
        clipped.draw_colour(Point::new(0, 1), &glyph, 3, Rect::new(0, 0, 3, 2));
        assert_eq!(canvas.get(4, 1), Some(0x00ff_0000));
        assert_eq!(canvas.get(5, 1), Some(pixel(background)));
        assert_eq!(canvas.get(0, 1), Some(pixel(background)));
    }

    #[test]
    fn the_ink_of_a_glyph_goes_to_its_place_in_the_cell() {
        let background = Rgb::new(0x10, 0x20, 0x30);
        let mut pixels = [pixel(background); 4 * 2];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 2), 4).unwrap();
        // The ink of the glyph is only in the last two pixels of its second
        // row.
        let glyph = [0, 0, 0, 0, 0xffff_0000, 0x8040_0000];
        canvas.draw_colour(Point::new(1, 0), &glyph, 3, Rect::new(1, 1, 3, 2));
        assert_eq!(canvas.get(2, 1), Some(0x00ff_0000));
        assert_eq!(canvas.get(3, 1), Some(0x0048_1018));
        for (x, y) in [(1, 1), (2, 0), (3, 0)] {
            assert_eq!(canvas.get(x, y), Some(pixel(background)), "{x}, {y}");
        }
    }
}
