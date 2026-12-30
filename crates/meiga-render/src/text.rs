//! Text in cells: the glyphs of a font, rasterized the first time that they
//! are drawn, and drawn on the canvas with the colours of each cell; the
//! emoji, in their own colours (ADR 0052); and the box drawing, block and
//! Powerline characters, which meiga draws itself (ADR 0053).

#![forbid(unsafe_code)]

use meiga_core::color::Rgb;
use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::grapheme::TEXT_PRESENTATION;
use meiga_core::text::CellChar;

use crate::Error;
use crate::builtin;
use crate::canvas::{Blending, Canvas, Gamma, Ground, Ink, Mixer, Shades, pixel};
use crate::dwrite::{Decorations, FontSystem, Typeface};
use crate::glyphs::{CAPACITY, COLOUR_CAPACITY, GlyphCache, SlotId};

/// How text mixes with its background by default, unless `config.toml`
/// says another gamma or contrast (ADR 0054). With these values, a line of
/// Cascadia Mono at 150 % has the same ink as in Windows Terminal, within
/// 0.5 %, both light text on a dark background and dark text on a light one.
pub const BLENDING: Blending = Blending {
    gamma: 1.5,
    contrast: 0.5,
};

/// How the characters that meiga draws itself mix with their background:
/// in proportion to their coverage, as Windows Terminal draws them, so a
/// medium shade is exactly halfway between the two colours.
const LINEAR: Blending = Blending {
    gamma: 1.0,
    contrast: 0.0,
};

/// The pairs of colours whose shades a font keeps. A screen of a terminal
/// uses a few: when there are more, the oldest pair is computed again if it
/// comes back.
const SHADES: usize = 64;

/// The colours of text that a font keeps for a background that changes from
/// a row of pixels to the next, as a gradient (subphase 8.3): one for each
/// colour, whatever the background.
const INKS: usize = 16;

/// How the glyphs of a cell are drawn: bold, slanted (italic), both or
/// neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontStyle {
    pub bold: bool,
    pub italic: bool,
}

impl FontStyle {
    pub const REGULAR: FontStyle = FontStyle {
        bold: false,
        italic: false,
    };

    /// From 0 to 3: 0 is the regular style, and the others are the place of
    /// its typeface among the styled ones of the font, plus one. It is also
    /// its style in the glyph cache.
    const fn index(self) -> usize {
        self.bold as usize | (self.italic as usize) << 1
    }
}

/// The typeface of a style other than the regular one, created the first
/// time that a cell in that style is drawn.
enum Face {
    NotYet,
    Ready(Typeface),
    /// It could not be created: the cells in that style are drawn with the
    /// regular one.
    Missing,
}

/// A font for the cells of a grid, at a size and a DPI, with its glyph
/// caches.
pub struct Font {
    regular: Typeface,
    /// Bold, italic, and bold and italic.
    styled: [Face; 3],
    /// The glyphs of every style, in the colour of the text.
    glyphs: GlyphCache<u8>,
    /// The glyphs in colour of every style.
    colours: GlyphCache<u32>,
    /// The characters that meiga draws itself, the same in every style,
    /// with room for all of them, so each one is rasterized once.
    builtin: GlyphCache<u8>,
    /// The two cells of the last wide cluster, which are rasterized
    /// together, in grey and in colour.
    wide: Vec<u8>,
    wide_colour: Vec<u32>,
    /// The shades of the last pairs of colours, the most recent last: for
    /// the text, and for the characters that meiga draws itself.
    shades: Vec<(Rgb, Rgb, Box<Shades>)>,
    linear: Vec<(Rgb, Rgb, Box<Shades>)>,
    /// The powers of the shades: of `blending`, and of [`LINEAR`].
    gamma: Box<Gamma>,
    linear_gamma: Box<Gamma>,
    /// How the text mixes with a background that changes from a row of
    /// pixels to the next, made the first time that it is drawn on one, and
    /// the last colours of its text there, the most recent last.
    mixer: Option<Box<Mixer>>,
    inks: Vec<(Rgb, Box<Ink>)>,
    /// For the run of cells that is drawn on such a background, each colour
    /// of its rows of pixels, and which of them each row of its cells has. A
    /// run has one or two: a gradient changes slowly.
    memo: Vec<Memo>,
    memo_rows: Vec<usize>,
    blending: Blending,
    /// Whether meiga draws the box drawing, block and Powerline characters
    /// itself (ADR 0053), or they come from the font, as the others.
    builtin_glyphs: bool,
}

impl Font {
    /// The first of `families` that is installed, at `points` and `dpi`.
    pub fn new(
        system: &FontSystem,
        families: &[&str],
        points: f32,
        dpi: u32,
    ) -> Result<Self, Error> {
        let regular = Typeface::new(system, families, points, dpi)?;
        let glyphs = GlyphCache::new(regular.cell(), CAPACITY);
        let colours = GlyphCache::new(regular.cell(), COLOUR_CAPACITY);
        let builtin = GlyphCache::new(regular.cell(), builtin::COUNT);
        Ok(Self {
            regular,
            styled: [Face::NotYet, Face::NotYet, Face::NotYet],
            glyphs,
            colours,
            builtin,
            wide: Vec::new(),
            wide_colour: Vec::new(),
            shades: Vec::new(),
            linear: Vec::new(),
            gamma: Box::new(Gamma::new(BLENDING)),
            linear_gamma: Box::new(Gamma::new(LINEAR)),
            mixer: None,
            inks: Vec::new(),
            memo: Vec::new(),
            memo_rows: Vec::new(),
            blending: BLENDING,
            builtin_glyphs: true,
        })
    }

    /// The family that was found.
    pub fn family(&self) -> &str {
        self.regular.family()
    }

    /// Whether meiga draws the box drawing, block and Powerline characters
    /// itself (ADR 0053): yes, unless [`Font::set_builtin_glyphs`] said no.
    pub const fn builtin_glyphs(&self) -> bool {
        self.builtin_glyphs
    }

    /// meiga draws the box drawing, block and Powerline characters itself
    /// from now on, if `builtin`, or else they come from the font, as the
    /// other characters, as `font.builtinGlyphs` of Windows Terminal says
    /// (subphase 8.4). The glyphs of the text are rasterized again: the
    /// cache of the text, which is looked at first, may have the ones of
    /// the font for them.
    pub fn set_builtin_glyphs(&mut self, builtin: bool) {
        if builtin != self.builtin_glyphs {
            self.builtin_glyphs = builtin;
            self.glyphs = GlyphCache::new(self.cell(), CAPACITY);
        }
    }

    /// How its text mixes with the background: [`BLENDING`], unless
    /// [`Font::set_blending`] said another way.
    pub const fn blending(&self) -> Blending {
        self.blending
    }

    /// Its text mixes with the background as `blending` says from now on.
    /// The shades of the text are computed again; the characters that meiga
    /// draws itself keep mixing in proportion to their coverage.
    pub fn set_blending(&mut self, blending: Blending) {
        if blending != self.blending {
            self.blending = blending;
            *self.gamma = Gamma::new(blending);
            self.shades.clear();
            self.mixer = None;
            self.inks.clear();
        }
    }

    /// The size of a cell, in pixels.
    pub const fn cell(&self) -> Size {
        self.regular.cell()
    }

    /// Where the underline and the strikeout go in a cell.
    pub const fn decorations(&self) -> Decorations {
        self.regular.decorations()
    }

    /// How many glyphs are in its caches, in grey and in colour, and of the
    /// characters that meiga draws itself.
    pub fn cached_glyphs(&self) -> usize {
        self.glyphs.len() + self.colours.len() + self.builtin.len()
    }

    /// Draws `cells` in a row, from `at`, the top-left corner of the first
    /// one, in `style`, with the colours `text` and `background`.
    ///
    /// Only the cells inside the clip rectangle of `canvas` are drawn: first
    /// the background of all of them, and then the ink of their glyphs. A
    /// glyph is rasterized the first time that it is drawn. If DirectWrite
    /// cannot rasterize one, it stays blank, and drawing goes on.
    ///
    /// A cluster in two cells is drawn in its own colours, if its font has
    /// them, unless it has VS15 (U+FE0E), which asks for it as text: the
    /// emoji, but not the symbols in one cell, which Unicode shows as text
    /// without VS16 (ADR 0052).
    ///
    /// A cell with one of the box drawing, block or Powerline characters,
    /// alone, is drawn by meiga, and not with the font: the same in every
    /// style, filling its cell, and mixed with the background in proportion
    /// to its coverage (ADR 0053); unless [`Font::set_builtin_glyphs`] said
    /// no.
    pub fn draw(
        &mut self,
        canvas: &mut Canvas<'_>,
        at: Point,
        cells: &[CellChar],
        style: FontStyle,
        text: Rgb,
        background: Rgb,
    ) {
        self.draw_on(canvas, at, cells, style, text, Ground::Flat(background));
    }

    /// Draws `cells` as [`Font::draw`] does, on `ground`: each row of pixels
    /// of their background has its colour, and the ink of their glyphs mixes
    /// with it, as with a background of that colour, within one step of a
    /// channel; the glyphs in colour go over it (subphase 8.3).
    pub fn draw_on(
        &mut self,
        canvas: &mut Canvas<'_>,
        at: Point,
        cells: &[CellChar],
        style: FontStyle,
        text: Rgb,
        ground: Ground<'_>,
    ) {
        let cell = self.cell();
        let (Ok(count), Ok(width), Ok(height)) = (
            i32::try_from(cells.len()),
            i32::try_from(cell.width),
            i32::try_from(cell.height),
        ) else {
            return;
        };
        let row = Rect::new(
            at.x,
            at.y,
            at.x.saturating_add(width.saturating_mul(count)),
            at.y.saturating_add(height),
        );
        let visible = row.intersection(canvas.clip());
        if visible.is_empty() || width == 0 {
            return;
        }
        canvas.fill_ground(visible, ground);

        // The cells that the visible part touches. `visible` is inside the
        // row, so the divisions are not negative.
        let first = ((visible.left - at.x) / width) as usize;
        let last = ((visible.right - 1 - at.x) / width) as usize;
        let Self {
            regular,
            styled,
            glyphs,
            colours,
            builtin,
            wide,
            wide_colour,
            shades,
            linear,
            gamma,
            linear_gamma,
            mixer,
            inks,
            memo,
            memo_rows,
            blending,
            builtin_glyphs,
        } = self;
        let (typeface, style) = typeface_for(regular, styled, style);
        // The shades of the text, and of the characters that meiga draws
        // itself, or the colour of the text on rows of colours, the first
        // time that the row has one of each.
        let (mut text_index, mut linear_index, mut ink_index) = (None, None, None);
        let mut caches = Caches {
            glyphs,
            colours,
            builtin,
            draws_builtin: *builtin_glyphs,
            wide,
            wide_colour,
        };
        for (index, &c) in cells.iter().enumerate().take(last + 1).skip(first) {
            let Some(slot) = slot(&mut caches, typeface, style, c) else {
                continue;
            };
            // `index` is less than `count`, which fits in an i32.
            let x = at.x.saturating_add(width.saturating_mul(index as i32));
            let at = Point::new(x, at.y);
            match (slot, ground) {
                (Slot::Grey(slot), Ground::Flat(background)) => {
                    let index = *text_index
                        .get_or_insert_with(|| shades_index(shades, text, background, gamma));
                    let glyph = caches.glyphs.glyph(slot);
                    canvas.draw_coverage(
                        at,
                        glyph.pixels,
                        cell.width as usize,
                        glyph.ink,
                        &shades[index].2,
                    );
                }
                (Slot::Grey(slot), Ground::Rows { .. }) => {
                    let mixer = &**mixer.get_or_insert_with(|| Box::new(Mixer::new(*blending)));
                    let index = *ink_index.get_or_insert_with(|| {
                        // The colours of the rows of the cells, the first
                        // time that the run needs them.
                        memoize_rows(memo, memo_rows, mixer, ground, at.y, height);
                        ink_index_of(inks, mixer, text)
                    });
                    let ink = &*inks[index].1;
                    let glyph = caches.glyphs.glyph(slot);
                    let top = at.y;
                    canvas.draw_glyph(
                        at,
                        glyph.pixels,
                        cell.width as usize,
                        glyph.ink,
                        |out, coverage, y| {
                            if coverage == 0 {
                                return;
                            }
                            // The ink of a glyph is inside its cell: the row
                            // is one of the rows of the cells.
                            let memo = &mut memo[memo_rows[(y - top) as usize]];
                            let pixel = &mut memo.pixels[usize::from(coverage)];
                            if *pixel == UNSET {
                                *pixel = mixer.mix(ink, memo.light, coverage);
                            }
                            *out = *pixel;
                        },
                    );
                }
                (Slot::Colour(slot), _) => {
                    let glyph = caches.colours.glyph(slot);
                    canvas.draw_colour(at, glyph.pixels, cell.width as usize, glyph.ink);
                }
                (Slot::Builtin(slot), Ground::Flat(background)) => {
                    let index = *linear_index.get_or_insert_with(|| {
                        shades_index(linear, text, background, linear_gamma)
                    });
                    let glyph = caches.builtin.glyph(slot);
                    canvas.draw_coverage(
                        at,
                        glyph.pixels,
                        cell.width as usize,
                        glyph.ink,
                        &linear[index].2,
                    );
                }
                (Slot::Builtin(slot), Ground::Rows { .. }) => {
                    // In proportion to the coverage, as on one colour.
                    let glyph = caches.builtin.glyph(slot);
                    canvas.draw_glyph(
                        at,
                        glyph.pixels,
                        cell.width as usize,
                        glyph.ink,
                        |out, coverage, y| {
                            if coverage != 0 {
                                *out = pixel(ground.at(y).mix(text, coverage));
                            }
                        },
                    );
                }
            }
        }
    }
}
/// The glyph caches of a font, and the room to rasterize a wide cluster.
struct Caches<'a> {
    glyphs: &'a mut GlyphCache<u8>,
    colours: &'a mut GlyphCache<u32>,
    builtin: &'a mut GlyphCache<u8>,
    /// Whether meiga draws the characters of `builtin` itself.
    draws_builtin: bool,
    wide: &'a mut Vec<u8>,
    wide_colour: &'a mut Vec<u32>,
}

/// Where the glyph of a cell is: in the cache of grey glyphs, which take
/// the colour of the text; in the one of the glyphs in colour; or in the one
/// of the characters that meiga draws itself, which also take the colour of
/// the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Grey(SlotId),
    Colour(SlotId),
    Builtin(SlotId),
}

/// The typeface of `style`, created the first time, and its style in the
/// glyph cache: the regular one, if it cannot be created.
fn typeface_for<'a>(
    regular: &'a mut Typeface,
    styled: &'a mut [Face; 3],
    style: FontStyle,
) -> (&'a mut Typeface, u8) {
    let Some(face) = style.index().checked_sub(1).map(|index| &mut styled[index]) else {
        return (regular, 0);
    };
    if matches!(face, Face::NotYet) {
        *face = match regular.styled(style.bold, style.italic) {
            Ok(typeface) => Face::Ready(typeface),
            Err(_) => Face::Missing,
        };
    }
    match face {
        // The index is at most 3.
        Face::Ready(typeface) => (typeface, style.index() as u8),
        Face::NotYet | Face::Missing => (regular, 0),
    }
}

/// Where the shades of `text` on `background` are in `cache`, computed with
/// `gamma` the first time that the pair is used.
fn shades_index(
    cache: &mut Vec<(Rgb, Rgb, Box<Shades>)>,
    text: Rgb,
    background: Rgb,
    gamma: &Gamma,
) -> usize {
    match cache
        .iter()
        .rposition(|&(t, b, _)| t == text && b == background)
    {
        Some(index) => index,
        None => {
            if cache.len() == SHADES {
                cache.remove(0);
            }
            cache.push((
                text,
                background,
                Box::new(Shades::new(text, background, gamma)),
            ));
            cache.len() - 1
        }
    }
}

/// Where the ink of `text` is in `cache`, made with `mixer` the first time
/// that the colour is used.
fn ink_index_of(cache: &mut Vec<(Rgb, Box<Ink>)>, mixer: &Mixer, text: Rgb) -> usize {
    match cache.iter().rposition(|(color, _)| *color == text) {
        Some(index) => index,
        None => {
            if cache.len() == INKS {
                cache.remove(0);
            }
            cache.push((text, Box::new(mixer.ink(text))));
            cache.len() - 1
        }
    }
}

/// A colour of the rows of a run of cells on a gradient: its light, and the
/// pixels of the text of the run on it with each coverage, made the first
/// time that a glyph needs one.
struct Memo {
    color: Rgb,
    light: [f32; 3],
    pixels: Box<[u32; 256]>,
}

/// A pixel of text on a colour of a row that no glyph needed yet: the pixels
/// of the framebuffer never have the high byte.
const UNSET: u32 = u32::MAX;

/// Prepares `memo` for a run of cells `height` pixels high from `top`, on
/// `ground`: an entry for each colour of its rows, with its light, and
/// without pixels; and in `rows`, the entry of each row. A colour that comes
/// back after another one takes another entry, which costs as little.
fn memoize_rows(
    memo: &mut Vec<Memo>,
    rows: &mut Vec<usize>,
    mixer: &Mixer,
    ground: Ground<'_>,
    top: i32,
    height: i32,
) {
    rows.clear();
    let mut used = 0;
    for y in top..top.saturating_add(height) {
        let color = ground.at(y);
        if used == 0 || memo[used - 1].color != color {
            let light = mixer.light(color);
            match memo.get_mut(used) {
                Some(entry) => {
                    (entry.color, entry.light) = (color, light);
                    entry.pixels.fill(UNSET);
                }
                None => memo.push(Memo {
                    color,
                    light,
                    pixels: Box::new([UNSET; 256]),
                }),
            }
            used += 1;
        }
        rows.push(used - 1);
    }
}

/// The slot of the glyph of `c` in `style`, the style of `typeface`,
/// rasterizing it if it is not in the caches, or `None` for a blank cell.
/// A cluster in two cells goes to the cache of colours if it has colours;
/// a character that meiga draws itself, to its own cache, in every style.
fn slot(caches: &mut Caches<'_>, typeface: &mut Typeface, style: u8, c: CellChar) -> Option<Slot> {
    let (grapheme, columns) = match c {
        CellChar::Blank => return None,
        CellChar::Narrow(grapheme) => (grapheme, 1),
        CellChar::WideLeft(grapheme) | CellChar::WideRight(grapheme) => (grapheme, 2),
    };
    if columns == 2
        && let Some(slot) = caches.colours.find(c, style)
    {
        return Some(Slot::Colour(slot));
    }
    // The glyphs of text first, the most of the cells: the characters that
    // meiga draws itself never go to their cache, and looking for those
    // characters before made every cell of text slower.
    if let Some(slot) = caches.glyphs.find(c, style) {
        return Some(Slot::Grey(slot));
    }
    if columns == 1
        && caches.draws_builtin
        && let Some(drawn) = grapheme.as_char().filter(|&drawn| builtin::draws(drawn))
    {
        let slot = match caches.builtin.find(c, 0) {
            Some(slot) => slot,
            None => {
                let cell = caches.builtin.cell();
                caches.builtin.insert(c, 0, |coverage| {
                    builtin::rasterize(drawn, cell, coverage);
                })
            }
        };
        return Some(Slot::Builtin(slot));
    }
    let (text_presentation, shaped) =
        grapheme.with_text(|text| (text.contains(TEXT_PRESENTATION), typeface.shape(text).ok()));
    let Some(shaped) = shaped else {
        // A cluster that cannot be shaped stays blank, until the cache drops
        // it.
        return Some(Slot::Grey(caches.glyphs.insert(c, style, |_| {})));
    };
    if columns == 1 {
        return Some(Slot::Grey(caches.glyphs.insert(c, style, |coverage| {
            // A glyph that cannot be rasterized stays blank, until the cache
            // drops it.
            let _ = typeface.rasterize(&shaped, 1, coverage);
        })));
    }
    // The two halves are one glyph: it is rasterized once, in two cells,
    // and both halves go to the cache, because the other one is usually
    // drawn right after.
    let area = 2 * caches.glyphs.cell().area() as usize;
    if !text_presentation {
        caches.wide_colour.clear();
        caches.wide_colour.resize(area, 0);
        if let Ok(true) = typeface.rasterize_colour(&shaped, 2, caches.wide_colour) {
            let slot = insert_halves(caches.colours, caches.wide_colour, c, style);
            return Some(Slot::Colour(slot));
        }
    }
    caches.wide.clear();
    caches.wide.resize(area, 0);
    let _ = typeface.rasterize(&shaped, 2, caches.wide);
    Some(Slot::Grey(insert_halves(
        caches.glyphs,
        caches.wide,
        c,
        style,
    )))
}

/// Puts in `cache` the two halves of the glyph of a wide cluster, whose
/// cells are side by side in `wide`; the one of `c` last, as the slot of
/// the last insertion is the one that stays valid.
fn insert_halves<P: Copy + Default + PartialEq>(
    cache: &mut GlyphCache<P>,
    wide: &[P],
    c: CellChar,
    style: u8,
) -> SlotId {
    let width = cache.cell().width as usize;
    let half = |right: bool| {
        move |pixels: &mut [P]| {
            let rows = wide.chunks_exact(2 * width);
            for (row, out) in rows.zip(pixels.chunks_exact_mut(width)) {
                out.copy_from_slice(&row[usize::from(right) * width..][..width]);
            }
        }
    };
    let (other, right) = match c {
        CellChar::WideRight(grapheme) => (CellChar::WideLeft(grapheme), true),
        CellChar::WideLeft(grapheme) => (CellChar::WideRight(grapheme), false),
        CellChar::Blank | CellChar::Narrow(_) => (c, false),
    };
    cache.insert(other, style, half(!right));
    cache.insert(c, style, half(right))
}

#[cfg(test)]
mod tests {
    use meiga_core::text::cells;

    use super::*;
    use crate::canvas::pixel;

    const TEXT: Rgb = Rgb::new(0xff, 0xff, 0xff);
    const BACKGROUND: Rgb = Rgb::new(0x10, 0x20, 0x30);

    fn font() -> Font {
        let system = FontSystem::new().unwrap();
        Font::new(&system, &["Cascadia Mono", "Consolas"], 12.0, 96).unwrap()
    }

    /// The pixels of a canvas of `size` after `draw`.
    fn draw(size: Size, draw: impl FnOnce(&mut Canvas<'_>)) -> Vec<u32> {
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, size.width as usize).unwrap();
        draw(&mut canvas);
        pixels
    }

    #[test]
    fn a_row_paints_its_background_and_the_ink_of_its_glyphs() {
        let mut font = font();
        let cell = font.cell();
        let size = Size::new(cell.width * 4, cell.height);
        let row: Vec<CellChar> = cells("a b").collect();
        let pixels = draw(size, |canvas| {
            font.draw(
                canvas,
                Point::new(0, 0),
                &row,
                FontStyle::REGULAR,
                TEXT,
                BACKGROUND,
            );
        });
        // Three cells: the fourth one keeps its pixels.
        let at = |x: u32, y: u32| pixels[(y * size.width + x) as usize];
        let cell_pixels = |n: u32| -> Vec<u32> {
            (0..cell.height)
                .flat_map(|y| (n * cell.width..(n + 1) * cell.width).map(move |x| at(x, y)))
                .collect()
        };
        assert!(cell_pixels(3).iter().all(|&p| p == 0));
        // The blank cell is only background; the others have ink.
        assert!(cell_pixels(1).iter().all(|&p| p == pixel(BACKGROUND)));
        for n in [0, 2] {
            assert!(cell_pixels(n).contains(&pixel(TEXT)));
        }
        assert_eq!(font.cached_glyphs(), 2);
    }

    #[test]
    fn only_the_cells_inside_the_clip_are_drawn_and_rasterized() {
        let mut font = font();
        let cell = font.cell();
        let size = Size::new(cell.width * 10, cell.height);
        let row: Vec<CellChar> = cells("abcdefghij").collect();
        // The clip covers the end of the third cell and the fourth one.
        let clip = Rect::new(
            3 * cell.width as i32 - 1,
            0,
            4 * cell.width as i32,
            cell.height as i32,
        );
        let pixels = draw(size, |canvas| {
            font.draw(
                &mut canvas.clipped(clip),
                Point::new(0, 0),
                &row,
                FontStyle::REGULAR,
                TEXT,
                BACKGROUND,
            );
        });
        assert_eq!(font.cached_glyphs(), 2);
        for (index, &pixel) in pixels.iter().enumerate() {
            let x = (index as u32 % size.width) as i32;
            let inside = x >= clip.left && x < clip.right;
            assert_eq!(pixel != 0, inside, "pixel {x}");
        }
    }

    #[test]
    fn a_wide_character_is_rasterized_once_for_both_cells() {
        let mut font = font();
        let cell = font.cell();
        let size = Size::new(cell.width * 2, cell.height);
        let row: Vec<CellChar> = cells("中").collect();
        // Only the right half is drawn, but both are cached.
        let right = Rect::new(
            cell.width as i32,
            0,
            2 * cell.width as i32,
            cell.height as i32,
        );
        draw(size, |canvas| {
            font.draw(
                &mut canvas.clipped(right),
                Point::new(0, 0),
                &row,
                FontStyle::REGULAR,
                TEXT,
                BACKGROUND,
            );
        });
        assert_eq!(font.cached_glyphs(), 2);
        let pixels = draw(size, |canvas| {
            font.draw(
                canvas,
                Point::new(0, 0),
                &row,
                FontStyle::REGULAR,
                TEXT,
                BACKGROUND,
            );
        });
        assert_eq!(font.cached_glyphs(), 2);
        let inked = |range: std::ops::Range<u32>| {
            pixels.iter().enumerate().any(|(index, &p)| {
                range.contains(&(index as u32 % size.width)) && p != pixel(BACKGROUND)
            })
        };
        assert!(inked(0..cell.width) && inked(cell.width..2 * cell.width));
        // Each cell has its half of the glyph, from the cache.
        let half = |right: bool| -> Vec<u32> {
            let width = cell.width as usize;
            pixels
                .chunks_exact(size.width as usize)
                .flat_map(|row| row[usize::from(right) * width..][..width].to_vec())
                .collect()
        };
        assert_ne!(half(false), half(true));
    }

    #[test]
    fn each_style_has_its_glyphs() {
        let mut font = font();
        let cell = font.cell();
        let size = Size::new(cell.width, cell.height);
        let row = [CellChar::Narrow('M'.into())];
        let ink = |pixels: &[u32]| pixels.iter().filter(|&&p| p != pixel(BACKGROUND)).count();
        let mut draw_in = |style| {
            draw(size, |canvas| {
                font.draw(canvas, Point::new(0, 0), &row, style, TEXT, BACKGROUND);
            })
        };
        let regular = draw_in(FontStyle::REGULAR);
        let bold = draw_in(FontStyle {
            bold: true,
            italic: false,
        });
        let italic = draw_in(FontStyle {
            bold: false,
            italic: true,
        });
        assert!(ink(&bold) > ink(&regular));
        assert_ne!(italic, regular);
        assert_eq!(font.cached_glyphs(), 3);
        assert_eq!(font.decorations(), font.regular.decorations());
    }

    #[test]
    fn the_shades_of_the_oldest_pair_are_dropped_first() {
        let mut cache = Vec::new();
        let gamma = Gamma::new(BLENDING);
        for value in 0..=SHADES as u8 {
            shades_index(&mut cache, Rgb::new(value, 0, 0), BACKGROUND, &gamma);
        }
        assert_eq!(cache.len(), SHADES);
        assert_eq!(cache[0].0, Rgb::new(1, 0, 0));
        let index = shades_index(&mut cache, Rgb::new(5, 0, 0), BACKGROUND, &gamma);
        assert_eq!(cache[index].2.get(255), pixel(Rgb::new(5, 0, 0)));
        assert_eq!(cache.len(), SHADES);
    }

    /// A colour for each row of pixels of a cell, from the top of the
    /// gradient of Fraga to near its bottom, a step of each channel at each
    /// row.
    fn gradient(cell: Size) -> Vec<Rgb> {
        (0..cell.height as u8)
            .map(|y| Rgb::new(0x17 - y / 2, 0x4a - y, 0x4a - y))
            .collect()
    }

    #[test]
    fn on_rows_of_colours_each_row_is_as_on_its_colour() {
        // Text, a box drawing character and a block, which meiga draws
        // itself, and an emoji, in its colours; with the gamma and the
        // contrast of meiga, and with others.
        for blending in [
            BLENDING,
            Blending {
                gamma: 2.2,
                contrast: 1.0,
            },
        ] {
            let mut font = font();
            font.set_blending(blending);
            let cell = font.cell();
            let row: Vec<CellChar> = cells("Ag\u{2500}\u{2592}\u{1F600}").collect();
            let size = Size::new(cell.width * row.len() as u32, cell.height);
            let colors = gradient(cell);
            let ground = Ground::Rows {
                colors: &colors,
                top: 0,
            };
            let rows = draw(size, |canvas| {
                font.draw_on(
                    canvas,
                    Point::new(0, 0),
                    &row,
                    FontStyle::REGULAR,
                    TEXT,
                    ground,
                );
            });
            let width = size.width as usize;
            for (y, &color) in colors.iter().enumerate() {
                let flat = draw(size, |canvas| {
                    font.draw(
                        canvas,
                        Point::new(0, 0),
                        &row,
                        FontStyle::REGULAR,
                        TEXT,
                        color,
                    );
                });
                let line = |pixels: &[u32]| pixels[y * width..(y + 1) * width].to_vec();
                for (x, (a, b)) in line(&flat).into_iter().zip(line(&rows)).enumerate() {
                    // The background, exactly; the ink, within a step.
                    if a == pixel(color) {
                        assert_eq!(b, a, "({x}, {y})");
                    }
                    for shift in [0, 8, 16] {
                        let (a, b) = ((a >> shift) & 0xff, (b >> shift) & 0xff);
                        assert!(a.abs_diff(b) <= 1, "{blending:?} ({x}, {y}): {a} and {b}");
                    }
                }
            }
            assert!(has_colour(&rows, 64));
        }
    }

    #[test]
    fn text_on_rows_of_colours_lower_in_the_canvas_is_as_at_its_top() {
        // The same text on the same colours, at the top of a canvas of two
        // rows of cells, and in its second row.
        let mut font = font();
        let cell = font.cell();
        let row: Vec<CellChar> = cells("Ag\u{2500}").collect();
        let colors = gradient(cell);
        let size = Size::new(cell.width * row.len() as u32, 2 * cell.height);
        let mut draw_at = |top: i32| {
            draw(size, |canvas| {
                font.draw_on(
                    canvas,
                    Point::new(0, top),
                    &row,
                    FontStyle::REGULAR,
                    TEXT,
                    Ground::Rows {
                        colors: &colors,
                        top,
                    },
                );
            })
        };
        let first = draw_at(0);
        let second = draw_at(cell.height as i32);
        let half = first.len() / 2;
        assert_eq!(first[..half], second[half..]);
        assert!(second[..half].iter().all(|&value| value == 0));
    }

    #[test]
    fn a_font_keeps_the_colours_of_its_text_on_rows_until_its_blending_changes() {
        let mut font = font();
        let cell = font.cell();
        let colors = gradient(cell);
        let ground = Ground::Rows {
            colors: &colors,
            top: 0,
        };
        let row: Vec<CellChar> = cells("ab").collect();
        let size = Size::new(cell.width * 2, cell.height);
        let draw_in = |font: &mut Font, text: Rgb| {
            draw(size, |canvas| {
                font.draw_on(
                    canvas,
                    Point::new(0, 0),
                    &row,
                    FontStyle::REGULAR,
                    text,
                    ground,
                );
            })
        };
        let first = draw_in(&mut font, TEXT);
        assert!(font.mixer.is_some());
        for value in 0..=INKS as u8 {
            draw_in(&mut font, Rgb::new(value, 0, 0));
        }
        assert_eq!(font.inks.len(), INKS);
        assert_eq!(font.inks[0].0, Rgb::new(1, 0, 0));
        assert_eq!(draw_in(&mut font, TEXT), first);
        // Another gamma makes them again.
        font.set_blending(LINEAR);
        assert!(font.mixer.is_none() && font.inks.is_empty());
        assert_ne!(draw_in(&mut font, TEXT), first);
        // On one colour, it needs none of them.
        let mut font = self::font();
        drawn(&mut font, "ab");
        assert!(font.mixer.is_none() && font.inks.is_empty());
    }

    /// Draws `text` from the left of a canvas as wide as its cells, with
    /// the colours of the tests, and returns its pixels.
    fn drawn(font: &mut Font, text: &str) -> Vec<u32> {
        let cell = font.cell();
        let row: Vec<CellChar> = cells(text).collect();
        let size = Size::new(cell.width * row.len() as u32, cell.height);
        draw(size, |canvas| {
            font.draw(
                canvas,
                Point::new(0, 0),
                &row,
                FontStyle::REGULAR,
                TEXT,
                BACKGROUND,
            );
        })
    }

    /// Whether some pixel is redder than blue by more than `by`: the shades
    /// between the white text and the dark blue background never are.
    fn has_colour(pixels: &[u32], by: u32) -> bool {
        pixels
            .iter()
            .any(|&value| (value >> 16 & 0xff) > (value & 0xff) + by)
    }

    #[test]
    fn an_emoji_in_two_cells_is_drawn_in_its_colours() {
        let mut font = font();
        let pixels = drawn(&mut font, "\u{1F600}");
        assert!(has_colour(&pixels, 64));
        assert_eq!(font.cached_glyphs(), 2);
        // Found in the cache of colours the next time.
        assert_eq!(drawn(&mut font, "\u{1F600}"), pixels);
        assert_eq!(font.cached_glyphs(), 2);
    }

    #[test]
    fn with_vs15_an_emoji_is_drawn_as_text() {
        let mut font = font();
        let pixels = drawn(&mut font, "\u{1F600}\u{FE0E}");
        assert!(pixels.iter().any(|&value| value != pixel(BACKGROUND)));
        assert!(!has_colour(&pixels, 0));
    }

    #[test]
    fn a_symbol_in_one_cell_is_drawn_as_text_and_with_vs16_in_colour() {
        let mut font = font();
        let warning = drawn(&mut font, "\u{26A0}");
        assert_eq!(warning.len(), font.cell().area() as usize);
        assert!(warning.iter().any(|&value| value != pixel(BACKGROUND)));
        assert!(!has_colour(&warning, 0));
        let emoji = drawn(&mut font, "\u{26A0}\u{FE0F}");
        assert_eq!(emoji.len(), 2 * font.cell().area() as usize);
        assert!(has_colour(&emoji, 64));
    }

    /// Draws `text` in `style` from the left of a canvas as wide as its
    /// cells, with the colours of the tests, and returns its pixels.
    fn drawn_in(font: &mut Font, text: &str, style: FontStyle) -> Vec<u32> {
        let cell = font.cell();
        let row: Vec<CellChar> = cells(text).collect();
        let size = Size::new(cell.width * row.len() as u32, cell.height);
        draw(size, |canvas| {
            font.draw(canvas, Point::new(0, 0), &row, style, TEXT, BACKGROUND);
        })
    }

    #[test]
    fn another_blending_mixes_the_text_another_way() {
        let mut font = font();
        assert_eq!(font.blending(), BLENDING);
        let before = drawn(&mut font, "ab");
        // Linear, the edges of light text on a dark background are darker:
        // the text looks thinner than with the gamma (ADR 0010).
        font.set_blending(LINEAR);
        assert_eq!(font.blending(), LINEAR);
        let linear = drawn(&mut font, "ab");
        assert_ne!(linear, before);
        let luminance = |pixels: &[u32]| -> u64 {
            pixels
                .iter()
                .map(|&value| u64::from(value >> 8 & 0xff))
                .sum()
        };
        assert!(luminance(&linear) < luminance(&before));
        // The same glyphs and the same blending again: the same pixels.
        font.set_blending(BLENDING);
        assert_eq!(drawn(&mut font, "ab"), before);
        // The characters that meiga draws itself do not change.
        font.set_blending(LINEAR);
        let shade = drawn(&mut font, "\u{2592}");
        font.set_blending(BLENDING);
        assert_eq!(drawn(&mut font, "\u{2592}"), shade);
    }

    #[test]
    fn a_full_block_fills_its_cells_with_the_colour_of_the_text() {
        let mut font = font();
        // The block of the font leaves its last row lighter.
        let pixels = drawn(&mut font, "\u{2588}\u{2588}");
        assert!(pixels.iter().all(|&value| value == pixel(TEXT)));
    }

    #[test]
    fn a_medium_shade_is_halfway_between_the_two_colours() {
        let mut font = font();
        let pixels = drawn(&mut font, "\u{2592}");
        // In proportion to its coverage, 128 of 255, without the gamma and
        // the contrast of the text.
        let half = |text: u8, background: u8| {
            let (text, background) = (f32::from(text), f32::from(background));
            (background + (text - background) * 128.0 / 255.0).round() as u8
        };
        let wanted = pixel(Rgb::new(
            half(TEXT.r, BACKGROUND.r),
            half(TEXT.g, BACKGROUND.g),
            half(TEXT.b, BACKGROUND.b),
        ));
        assert!(pixels.iter().all(|&value| value == wanted));
        assert_ne!(Shades::new(TEXT, BACKGROUND, &font.gamma).get(128), wanted);
    }

    #[test]
    fn bold_and_italic_draw_the_same_characters_that_meiga_draws() {
        let mut font = font();
        let text = "\u{253C}\u{2593}\u{E0B0}";
        let regular = drawn_in(&mut font, text, FontStyle::REGULAR);
        for (bold, italic) in [(true, false), (false, true), (true, true)] {
            let style = FontStyle { bold, italic };
            assert_eq!(drawn_in(&mut font, text, style), regular, "{style:?}");
        }
        assert_eq!(font.cached_glyphs(), 3);
    }

    #[test]
    fn the_separators_of_powerline_are_drawn_although_the_font_lacks_them() {
        let mut font = font();
        let cell = font.cell();
        let pixels = drawn(&mut font, "\u{E0B0}");
        let at = |x: u32, y: u32| pixels[(y * cell.width + x) as usize];
        // The whole left edge, where the glyph of the missing characters of
        // the font has no ink, and nothing at the corners of the right one.
        for y in 2..cell.height - 2 {
            assert_eq!(at(0, y), pixel(TEXT), "row {y}");
        }
        assert_eq!(at(cell.width - 1, 0), pixel(BACKGROUND));
        assert_eq!(at(cell.width - 1, cell.height - 1), pixel(BACKGROUND));
    }

    #[test]
    fn a_box_drawing_character_with_an_accent_is_drawn_with_the_font() {
        let mut font = font();
        let alone = drawn(&mut font, "\u{2500}");
        let accented = drawn(&mut font, "\u{2500}\u{301}");
        // The line of the font, with its antialiased edges, and not the one
        // that meiga draws: Cascadia Mono puts the accent of a box drawing
        // character above the cell, where it is cut.
        assert_ne!(accented, alone);
        assert_eq!(font.cached_glyphs(), 2);
    }

    #[test]
    fn the_characters_that_meiga_draws_stay_in_their_cache() {
        let mut font = font();
        let all: String = ('\u{2500}'..='\u{259F}')
            .chain('\u{E0B0}'..='\u{E0BF}')
            .chain('\u{1FB00}'..='\u{1FB94}')
            .filter(|&c| builtin::draws(c))
            .collect();
        let first = drawn(&mut font, &all);
        assert_eq!(font.cached_glyphs(), builtin::COUNT);
        assert_eq!(drawn(&mut font, &all), first);
        assert_eq!(font.cached_glyphs(), builtin::COUNT);
    }

    #[test]
    fn without_the_builtin_glyphs_the_font_draws_those_characters() {
        let mut font = font();
        assert!(font.builtin_glyphs());
        let builtin = drawn(&mut font, "\u{2500}\u{2588}");
        assert_eq!((font.glyphs.len(), font.builtin.len()), (0, 2));
        font.set_builtin_glyphs(false);
        assert!(!font.builtin_glyphs());
        // The line and the block of the font, with its antialiased edges:
        // other pixels, from the cache of the text.
        let from_font = drawn(&mut font, "\u{2500}\u{2588}");
        assert_ne!(from_font, builtin);
        assert_eq!(font.glyphs.len(), 2);
        // Back, meiga draws them again: the glyphs of the font for them go.
        font.set_builtin_glyphs(true);
        assert_eq!(font.glyphs.len(), 0);
        assert_eq!(drawn(&mut font, "\u{2500}\u{2588}"), builtin);
        assert_eq!(font.glyphs.len(), 0);
        // The same again changes nothing.
        drawn(&mut font, "a");
        font.set_builtin_glyphs(true);
        assert_eq!(font.glyphs.len(), 1);
    }

    #[test]
    fn a_row_only_of_characters_that_meiga_draws_needs_no_shades_of_text() {
        let mut font = font();
        // A run for each cell, as in an image of blocks in true colour.
        drawn(&mut font, "\u{2588}\u{2592}");
        assert!(font.shades.is_empty());
        assert_eq!(font.linear.len(), 1);
        drawn(&mut font, "a\u{2588}");
        assert_eq!((font.shades.len(), font.linear.len()), (1, 1));
    }
}
