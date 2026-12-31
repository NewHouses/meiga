//! Fonts with DirectWrite: the font of the cells, the size of a cell, and
//! the glyphs of each grapheme cluster, shaped, and rasterized in grey or in
//! colour.
//!
//! DirectWrite is a COM API, which the `windows` crate wraps: its methods
//! check the HRESULT and manage the reference counts, but calling them is
//! still `unsafe`, and every block explains why it is sound.

use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};
use std::ptr;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

use meiga_core::geometry::{Rect, Size};
use meiga_core::grapheme::EMOJI_PRESENTATION;
use windows::Win32::Foundation::{E_FAIL, RECT};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_COLOR_F, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_METRICS, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE, DWRITE_FONT_STYLE_ITALIC, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_GLYPH_METRICS, DWRITE_GLYPH_OFFSET,
    DWRITE_GLYPH_RUN, DWRITE_GRID_FIT_MODE, DWRITE_GRID_FIT_MODE_ENABLED, DWRITE_LINE_BREAKPOINT,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_READING_DIRECTION,
    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT, DWRITE_RENDERING_MODE,
    DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, DWRITE_SCRIPT_ANALYSIS,
    DWRITE_SHAPING_GLYPH_PROPERTIES, DWRITE_SHAPING_TEXT_PROPERTIES,
    DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE, DWRITE_TEXTURE_ALIASED_1x1, DWriteCreateFactory,
    IDWriteFactory2, IDWriteFont, IDWriteFont2, IDWriteFont3, IDWriteFontCollection,
    IDWriteFontFace, IDWriteFontFallback, IDWriteGlyphRunAnalysis, IDWriteNumberSubstitution,
    IDWriteTextAnalysisSink, IDWriteTextAnalysisSink_Impl, IDWriteTextAnalysisSource,
    IDWriteTextAnalysisSource_Impl, IDWriteTextAnalyzer,
};
use windows::core::{BOOL, HRESULT, HSTRING, Interface, PCWSTR, w};
use windows_core::{OutRef, Ref, implement};

use crate::Error;
use crate::canvas::over;

/// The longest locale name, with its null: `LOCALE_NAME_MAX_LENGTH`.
const LOCALE_NAME_MAX_LENGTH: usize = 85;

/// The font of the emoji in colour of Windows, since Windows 8.1.
const EMOJI_FAMILY: &str = "Segoe UI Emoji";

/// The faces that a [`FontSystem`] keeps of the fonts that the fallback
/// chooses: more than the fonts of the text of a screen, in its four styles.
const MAX_FACES: usize = 32;

/// DirectWrite and the fonts of the system, shared by every `Typeface`.
///
/// Creating it reads the list of fonts of the system, which takes about
/// 1.5 ms, so it is done once.
#[derive(Clone)]
pub struct FontSystem {
    factory: IDWriteFactory2,
    collection: IDWriteFontCollection,
    /// The font fallback of the system: which installed font has a
    /// character that the font of the cells lacks.
    fallback: IDWriteFontFallback,
    /// What shapes the text: its scripts, and its glyphs in a font.
    analyzer: IDWriteTextAnalyzer,
    /// The family of the emoji of Windows, which the fallback tries first
    /// for a cluster with VS16.
    emoji: HSTRING,
    /// The locale of the user, with its null. The fallback uses it to choose
    /// among fonts, for example for the CJK ideographs, which Chinese and
    /// Japanese draw differently.
    locale: Rc<[u16]>,
    /// The last fonts that the fallback chose for the first time, in that
    /// order, with their faces ([`FontSystem::fallback_face`]).
    faces: Rc<RefCell<Vec<FallbackFace>>>,
}

/// A font that the fallback chose.
struct FallbackFace {
    font: IDWriteFont3,
    face: IDWriteFontFace,
    /// Whether it has glyphs in colour.
    colour: bool,
}

impl FontSystem {
    pub fn new() -> Result<Self, Error> {
        Self::with_fonts(false)
    }

    /// As [`FontSystem::new`], with the fonts installed while meiga runs,
    /// which DirectWrite looks for now: for a font that `config.toml` asks
    /// for again (subphase 8.4).
    pub fn with_new_fonts() -> Result<Self, Error> {
        Self::with_fonts(true)
    }

    /// DirectWrite with the fonts of the system: with the ones installed
    /// while the program runs, if `installed`, which takes longer.
    fn with_fonts(installed: bool) -> Result<Self, Error> {
        // SAFETY: DWriteCreateFactory has no preconditions. The shared
        // factory is the one of the process, with its caches.
        let factory: IDWriteFactory2 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
            .map_err(|error| Error::com("DWriteCreateFactory", error))?;
        let mut collection = None;
        // SAFETY: `collection` receives the collection. The flag says
        // whether to look for fonts installed while the program runs.
        unsafe { factory.GetSystemFontCollection(&mut collection, installed) }
            .map_err(|error| Error::com("IDWriteFactory::GetSystemFontCollection", error))?;
        let collection = collection.ok_or_else(|| {
            Error::com(
                "IDWriteFactory::GetSystemFontCollection",
                windows_core::Error::from_hresult(E_FAIL),
            )
        })?;
        // SAFETY: GetSystemFontFallback has no parameters.
        let fallback = unsafe { factory.GetSystemFontFallback() }
            .map_err(|error| Error::com("IDWriteFactory2::GetSystemFontFallback", error))?;
        // SAFETY: CreateTextAnalyzer has no parameters.
        let analyzer = unsafe { factory.CreateTextAnalyzer() }
            .map_err(|error| Error::com("IDWriteFactory::CreateTextAnalyzer", error))?;
        Ok(Self {
            factory,
            collection,
            fallback,
            analyzer,
            emoji: HSTRING::from(EMOJI_FAMILY),
            locale: user_locale(),
            faces: Rc::default(),
        })
    }

    /// The installed families that the cells can have, in no order: the
    /// ones whose characters advance the same, with letters among them.
    /// Reading a font of each family takes some time, so this is only for
    /// the list of the settings page (subphase 10.1).
    pub fn monospaced_families(&self) -> Vec<String> {
        // SAFETY: GetFontFamilyCount has no parameters.
        let count = unsafe { self.collection.GetFontFamilyCount() };
        (0..count)
            .filter_map(|index| monospaced_family(&self.collection, index))
            .collect()
    }

    /// The face of `font`, which the fallback chose, and whether it has
    /// glyphs in colour. The face is the same one each time: DirectWrite
    /// reads the tables with which it shapes the text of a face (OpenType)
    /// the first time that it needs them, and forgets them with the face, so
    /// with a new one for each character it read them again each time, most
    /// of what a glyph of another font cost (subphase 9.2).
    fn fallback_face(&self, font: &IDWriteFont) -> Result<(IDWriteFontFace, bool), Error> {
        let mut faces = self.faces.borrow_mut();
        // SAFETY: Equals only compares both fonts, which are valid.
        let known = |known: &&FallbackFace| unsafe { known.font.Equals(font) }.as_bool();
        if let Some(known) = faces.iter().find(known) {
            return Ok((known.face.clone(), known.colour));
        }
        // SAFETY: CreateFontFace has no parameters.
        let face = unsafe { font.CreateFontFace() }
            .map_err(|error| Error::com("IDWriteFont::CreateFontFace", error))?;
        let colour = is_colour(font);
        // Every font is an IDWriteFont3 since Windows 10. If one were not,
        // it would only cost a new face each time.
        if let Ok(font) = font.cast() {
            // The oldest one goes away. If the text still uses it, it comes
            // back with a new face, which is only read again once.
            if faces.len() == MAX_FACES {
                faces.remove(0);
            }
            faces.push(FallbackFace {
                font,
                face: face.clone(),
                colour,
            });
        }
        Ok((face, colour))
    }
}

/// The locale of the user, such as `gl-ES`, with its null, or `en-US` if
/// Windows does not give it.
fn user_locale() -> Rc<[u16]> {
    let mut name = [0; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: the buffer has room for the longest name and its null.
    let len = unsafe { GetUserDefaultLocaleName(&mut name) };
    match usize::try_from(len) {
        // The length includes the null.
        Ok(len @ 2..=LOCALE_NAME_MAX_LENGTH) => name[..len].into(),
        _ => "en-US\0".encode_utf16().collect(),
    }
}

/// A line that crosses the cells, such as the underline: where its top is,
/// in pixels from the top of a cell, and how thick it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub top: u32,
    pub thickness: u32,
}

/// Where the lines of the text go in a cell, as the font says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decorations {
    pub underline: Line,
    pub strikeout: Line,
}

/// A font for the cells of a grid, at a size and a DPI: the size of a cell,
/// where its baseline is, and the coverage of its glyphs.
pub struct Typeface {
    system: FontSystem,
    /// The family that was found, among the ones that were asked for.
    family: String,
    family_name: HSTRING,
    /// How bold and how slanted it is, which the fallback also uses.
    weight: DWRITE_FONT_WEIGHT,
    style: DWRITE_FONT_STYLE,
    face: IDWriteFontFace,
    /// The size of the em square, in pixels.
    em: f32,
    cell: Size,
    /// The distance from the top of a cell to the baseline, in pixels.
    baseline: f32,
    decorations: Decorations,
    /// The texture of the last glyph, kept to rasterize the next one without
    /// allocating memory.
    texture: Vec<u8>,
}

impl Typeface {
    /// The first of `families` that is installed, at `points` and `dpi`, of
    /// normal weight and upright.
    pub fn new(
        system: &FontSystem,
        families: &[&str],
        points: f32,
        dpi: u32,
    ) -> Result<Self, Error> {
        let (weight, style) = (DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL);
        let Some((family, face)) = families
            .iter()
            .find_map(|&name| find(system, name, weight, style))
        else {
            return Err(Error::no_font(families));
        };
        let em = points * dpi as f32 / 72.0;
        let metrics = font_metrics(&face);
        let units = em / f32::from(metrics.designUnitsPerEm.max(1));
        let ascent = f32::from(metrics.ascent) * units;
        let descent = f32::from(metrics.descent) * units;
        let half_gap = f32::from(metrics.lineGap) * units / 2.0;
        // The baseline is rounded first, so that what goes below it, the
        // descent, also fits in the cell.
        let baseline = (ascent + half_gap).round();
        let height = (baseline + descent + half_gap).round();
        // In a monospaced font, every character advances the same.
        let advance = glyph_index(&face, '0')
            .and_then(|glyph| advance(&face, glyph, em))
            .unwrap_or(em / 2.0);
        // Both are small positive numbers, so the conversions are exact.
        let cell = Size::new(advance.round().max(1.0) as u32, height.max(1.0) as u32);
        let decorations = decorations(&metrics, units, baseline, cell);
        Ok(Self {
            system: system.clone(),
            family_name: HSTRING::from(family.as_str()),
            family,
            weight,
            style,
            face,
            em,
            cell,
            baseline,
            decorations,
            texture: Vec::new(),
        })
    }

    /// The same family, bold or slanted (italic), in the same cells, with
    /// the same baseline. If the family does not have that style,
    /// DirectWrite simulates it: it thickens the outlines, or slants them.
    pub fn styled(&self, bold: bool, italic: bool) -> Result<Self, Error> {
        let weight = if bold {
            DWRITE_FONT_WEIGHT_BOLD
        } else {
            DWRITE_FONT_WEIGHT_NORMAL
        };
        let style = if italic {
            DWRITE_FONT_STYLE_ITALIC
        } else {
            DWRITE_FONT_STYLE_NORMAL
        };
        let (_, face) = find(&self.system, &self.family, weight, style)
            .ok_or_else(|| Error::no_font(&[self.family.as_str()]))?;
        Ok(Self {
            system: self.system.clone(),
            family: self.family.clone(),
            family_name: self.family_name.clone(),
            weight,
            style,
            face,
            em: self.em,
            cell: self.cell,
            baseline: self.baseline,
            decorations: self.decorations,
            texture: Vec::new(),
        })
    }

    pub fn family(&self) -> &str {
        &self.family
    }

    pub const fn cell(&self) -> Size {
        self.cell
    }

    pub const fn decorations(&self) -> Decorations {
        self.decorations
    }

    /// The glyphs of `text`, a grapheme cluster: in the font of the cells,
    /// if it has all its characters, and otherwise in the fonts that the
    /// fallback of the system chooses for them; for the characters that no
    /// font has, the glyph of the missing characters of the font of the
    /// cells. With VS16 (U+FE0F), which asks for an emoji, the fallback
    /// tries the font of the emoji first, also for the characters that the
    /// font of the cells has, such as the digit of a keycap.
    pub fn shape(&self, text: &str) -> Result<Shaped, Error> {
        // One character of the font of the cells: its glyph, as it is.
        let mut chars = text.chars();
        if let (Some(c), None) = (chars.next(), chars.next())
            && let Some(glyph) = glyph_index(&self.face, c)
        {
            let advance = advance(&self.face, glyph, self.em).unwrap_or(0.0);
            return Ok(Shaped {
                runs: vec![Run {
                    face: self.face.clone(),
                    em: self.em,
                    x: 0.0,
                    glyphs: vec![glyph],
                    advances: vec![advance],
                    offsets: vec![DWRITE_GLYPH_OFFSET::default()],
                }],
                advance,
                fallback: false,
                colour: false,
            });
        }
        let units: Vec<u16> = text.encode_utf16().collect();
        let len = u32::try_from(units.len())
            .map_err(|_| Error::too_big("IDWriteTextAnalyzer::AnalyzeScript"))?;
        let emoji = text.contains(EMOJI_PRESENTATION);
        let primary = !emoji && text.chars().all(|c| glyph_index(&self.face, c).is_some());
        let family = if emoji {
            &self.system.emoji
        } else {
            &self.family_name
        };
        let source: IDWriteTextAnalysisSource = Text {
            text: units.clone(),
            locale: self.system.locale.to_vec(),
        }
        .into();
        let mut shaped = Shaped {
            runs: Vec::new(),
            advance: 0.0,
            fallback: false,
            colour: false,
        };
        let mut position = 0;
        while position < len {
            let rest = len - position;
            let (mapped, face, em) = if primary {
                (rest, self.face.clone(), self.em)
            } else {
                let (mut mapped, mut font, mut scale) = (0, None, 1.0);
                // SAFETY: the source, the collection and the name are valid
                // during the call, and the three out parameters receive the
                // result.
                unsafe {
                    self.system.fallback.MapCharacters(
                        &source,
                        position,
                        rest,
                        &self.system.collection,
                        family,
                        self.weight,
                        self.style,
                        DWRITE_FONT_STRETCH_NORMAL,
                        &mut mapped,
                        &mut font,
                        &mut scale,
                    )
                }
                .map_err(|error| Error::com("IDWriteFontFallback::MapCharacters", error))?;
                let mapped = mapped.clamp(1, rest);
                match font {
                    Some(font) => {
                        let (face, colour) = self.system.fallback_face(&font)?;
                        shaped.fallback = true;
                        shaped.colour |= colour;
                        let scale = if scale.is_finite() && scale > 0.0 {
                            scale
                        } else {
                            1.0
                        };
                        (mapped, face, self.em * scale)
                    }
                    // No font has them: the glyph of the missing characters.
                    None => (mapped, self.face.clone(), self.em),
                }
            };
            for (start, length, script) in self.scripts(&source, position, mapped)? {
                let end = start.saturating_add(length).min(len);
                let Some(text) = units.get(start as usize..end as usize) else {
                    continue;
                };
                let mut run = self.run(text, &face, em, &script)?;
                run.x = shaped.advance;
                shaped.advance += run.advances.iter().sum::<f32>();
                shaped.runs.push(run);
            }
            position += mapped;
        }
        Ok(shaped)
    }

    /// The runs of one script of the text of `source`, `len` units from
    /// `position`: where each one starts, how long it is, and its script.
    fn scripts(
        &self,
        source: &IDWriteTextAnalysisSource,
        position: u32,
        len: u32,
    ) -> Result<Vec<(u32, u32, DWRITE_SCRIPT_ANALYSIS)>, Error> {
        let scripts = Scripts::default();
        let sink: IDWriteTextAnalysisSink = ScriptSink {
            scripts: Arc::clone(&scripts),
        }
        .into();
        // SAFETY: the source and the sink are valid during the call.
        unsafe {
            self.system
                .analyzer
                .AnalyzeScript(source, position, len, &sink)
        }
        .map_err(|error| Error::com("IDWriteTextAnalyzer::AnalyzeScript", error))?;
        let runs = mem::take(&mut *scripts.lock().unwrap_or_else(PoisonError::into_inner));
        Ok(runs)
    }

    /// The glyphs of `text`, of one `script`, in `face` at `em` pixels, from
    /// the origin of the run.
    fn run(
        &self,
        text: &[u16],
        face: &IDWriteFontFace,
        em: f32,
        script: &DWRITE_SCRIPT_ANALYSIS,
    ) -> Result<Run, Error> {
        let len = text.len();
        // The room that the documentation of GetGlyphs advises, more than a
        // cluster needs.
        let max = 3 * len / 2 + 16;
        let (Ok(len32), Ok(max32)) = (u32::try_from(len), u32::try_from(max)) else {
            return Err(Error::too_big("IDWriteTextAnalyzer::GetGlyphs"));
        };
        let mut clusters = vec![0; len];
        let mut text_props = vec![DWRITE_SHAPING_TEXT_PROPERTIES::default(); len];
        let mut glyphs = vec![0; max];
        let mut glyph_props = vec![DWRITE_SHAPING_GLYPH_PROPERTIES::default(); max];
        let mut count = 0;
        let locale = PCWSTR(self.system.locale.as_ptr());
        // SAFETY: the text has `len` units, and the locale ends in a null;
        // the arrays have room for `len` units and `max` glyphs, and `count`
        // receives how many glyphs there are. The text is horizontal, from
        // left to right, without number substitution nor features.
        unsafe {
            self.system.analyzer.GetGlyphs(
                PCWSTR(text.as_ptr()),
                len32,
                face,
                false,
                false,
                script,
                locale,
                None::<&IDWriteNumberSubstitution>,
                None,
                None,
                0,
                max32,
                clusters.as_mut_ptr(),
                text_props.as_mut_ptr(),
                glyphs.as_mut_ptr(),
                glyph_props.as_mut_ptr(),
                &mut count,
            )
        }
        .map_err(|error| Error::com("IDWriteTextAnalyzer::GetGlyphs", error))?;
        let count = (count as usize).min(max);
        glyphs.truncate(count);
        glyph_props.truncate(count);
        let mut advances = vec![0.0; count];
        let mut offsets = vec![DWRITE_GLYPH_OFFSET::default(); count];
        // SAFETY: the text, the clusters, the properties and the glyphs are
        // the ones of GetGlyphs, with `count` glyphs, and the two out arrays
        // have room for them.
        unsafe {
            self.system.analyzer.GetGlyphPlacements(
                PCWSTR(text.as_ptr()),
                clusters.as_ptr(),
                text_props.as_mut_ptr(),
                len32,
                glyphs.as_ptr(),
                glyph_props.as_ptr(),
                count as u32,
                face,
                em,
                false,
                false,
                script,
                locale,
                None,
                None,
                0,
                advances.as_mut_ptr(),
                offsets.as_mut_ptr(),
            )
        }
        .map_err(|error| Error::com("IDWriteTextAnalyzer::GetGlyphPlacements", error))?;
        Ok(Run {
            face: face.clone(),
            em,
            x: 0.0,
            glyphs,
            advances,
            offsets,
        })
    }

    /// Rasterizes `shaped` in a box of `columns` cells, 1 or 2, and writes its
    /// coverage in `coverage`: rows of the width of the box, as many as the
    /// height of a cell.
    ///
    /// The glyphs are centred in the box when they advance a different
    /// width, and what goes outside it is cut; but if the fallback chose
    /// their fonts, and they do not fit, they are made smaller until they
    /// fit, and centred (ADR 0052).
    pub fn rasterize(
        &mut self,
        shaped: &Shaped,
        columns: u32,
        coverage: &mut [u8],
    ) -> Result<(), Error> {
        let size = self.box_size(columns);
        if coverage.len() < size.area() as usize {
            return Ok(());
        }
        let place = self.place(shaped, size)?;
        for run in &shaped.runs {
            let analysis = self.analysis(run, place)?;
            self.paint(&analysis, size, |index, c| {
                coverage[index] = coverage[index].max(c);
            })?;
        }
        Ok(())
    }

    /// Rasterizes `shaped` in colour, in a box of `columns` cells placed as
    /// [`rasterize`](Self::rasterize) places it, if its fonts have its
    /// glyphs in layers of colour (the COLR table, version 0): each layer in
    /// its colour, over the ones below, in `pixels`, premultiplied
    /// `0xAARRGGBB`. Returns whether they have: if not, or if a layer takes
    /// the colour of the text, it is drawn as text, and what it wrote in
    /// `pixels` is not a glyph.
    pub fn rasterize_colour(
        &mut self,
        shaped: &Shaped,
        columns: u32,
        pixels: &mut [u32],
    ) -> Result<bool, Error> {
        let size = self.box_size(columns);
        if !shaped.colour || pixels.len() < size.area() as usize {
            return Ok(false);
        }
        let place = self.place(shaped, size)?;
        for run in &shaped.runs {
            let x = place.x + run.x * place.scale;
            let painted = with_run(run, place.scale, |glyph_run| {
                self.paint_layers(glyph_run, x, place.y, size, pixels)
            })?;
            if !painted {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Paints in `pixels`, a box of `size`, the layers of colour of
    /// `glyph_run`, with its origin at (`x`, `y`). Returns whether it has
    /// them, all of them with a colour of the font.
    fn paint_layers(
        &mut self,
        glyph_run: &DWRITE_GLYPH_RUN,
        x: f32,
        y: f32,
        size: Size,
        pixels: &mut [u32],
    ) -> Result<bool, Error> {
        let function = "IDWriteFactory2::TranslateColorGlyphRun";
        // SAFETY: the glyph run is valid while the layers are read, which is
        // inside this function. No transform, and the first palette of the
        // font.
        let translated = unsafe {
            self.system.factory.TranslateColorGlyphRun(
                x,
                y,
                glyph_run,
                None,
                DWRITE_MEASURING_MODE_NATURAL,
                None,
                0,
            )
        };
        let layers = match translated {
            Ok(layers) => layers,
            Err(error) if error.code() == DWRITE_E_NOCOLOR => return Ok(false),
            Err(error) => return Err(Error::com(function, error)),
        };
        let (mode, grid_fit) = rendering();
        // SAFETY: MoveNext has no parameters.
        while unsafe { layers.MoveNext() }
            .map_err(|error| Error::com("IDWriteColorGlyphRunEnumerator::MoveNext", error))?
            .as_bool()
        {
            let function = "IDWriteColorGlyphRunEnumerator::GetCurrentRun";
            // SAFETY: after MoveNext gives TRUE, GetCurrentRun gives a run that
            // is valid until the next MoveNext, while the enumerator lives,
            // and not null when it succeeds.
            let layer = unsafe { layers.GetCurrentRun() }
                .map_err(|error| Error::com(function, error))
                .and_then(|layer| {
                    // SAFETY: as above.
                    unsafe { layer.as_ref() }.ok_or_else(|| {
                        Error::com(function, windows_core::Error::from_hresult(E_FAIL))
                    })
                })?;
            if layer.paletteIndex == FOREGROUND {
                return Ok(false);
            }
            // SAFETY: the glyph run of the layer is valid until the next
            // MoveNext. No transform: the em size is in pixels.
            let analysis = unsafe {
                self.system.factory.CreateGlyphRunAnalysis(
                    &layer.glyphRun,
                    None,
                    mode,
                    DWRITE_MEASURING_MODE_NATURAL,
                    grid_fit,
                    DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE,
                    layer.baselineOriginX,
                    layer.baselineOriginY,
                )
            }
            .map_err(|error| Error::com("IDWriteFactory2::CreateGlyphRunAnalysis", error))?;
            let colour = layer.runColor;
            self.paint(&analysis, size, |index, c| {
                pixels[index] = over(tint(&colour, c), pixels[index]);
            })?;
        }
        Ok(true)
    }
    /// The size of a box of `columns` cells.
    const fn box_size(&self, columns: u32) -> Size {
        Size::new(self.cell.width.saturating_mul(columns), self.cell.height)
    }

    /// Where the glyphs of `shaped` go in a box of `size`: centred by their
    /// advance, on the baseline; or, if the fallback chose their fonts and
    /// they do not fit, smaller, with their ink centred.
    fn place(&self, shaped: &Shaped, size: Size) -> Result<Place, Error> {
        let natural = Place {
            x: ((size.width as f32 - shaped.advance) / 2.0).round(),
            y: self.baseline,
            scale: 1.0,
        };
        if !shaped.fallback {
            return Ok(natural);
        }
        let mut ink = self.ink(shaped, natural)?;
        if ink.is_empty() || Rect::from_size(size).contains(ink) {
            return Ok(natural);
        }
        // Twice at most: with the outlines fitted to the pixels, smaller
        // glyphs do not shrink exactly in proportion.
        let mut scale = 1.0_f32;
        for _ in 0..2 {
            let fit = (size.width as f32 / ink.width() as f32)
                .min(size.height as f32 / ink.height() as f32);
            scale *= fit.min(1.0);
            ink = self.ink(
                shaped,
                Place {
                    x: 0.0,
                    y: 0.0,
                    scale,
                },
            )?;
            if ink.width() <= size.width && ink.height() <= size.height {
                break;
            }
        }
        // Whole pixels, so that the outlines stay fitted to them.
        let centre = |room: u32, ink: u32, start: i32| {
            ((i64::from(room) - i64::from(ink)) / 2 - i64::from(start)) as f32
        };
        Ok(Place {
            x: centre(size.width, ink.width(), ink.left),
            y: centre(size.height, ink.height(), ink.top),
            scale,
        })
    }

    /// The pixels that the glyphs of `shaped` cover at `place`.
    fn ink(&self, shaped: &Shaped, place: Place) -> Result<Rect, Error> {
        let mut ink = Rect::EMPTY;
        for run in &shaped.runs {
            ink = ink.union(texture_bounds(&self.analysis(run, place)?)?);
        }
        Ok(ink)
    }

    /// The analysis of the glyphs of `run` at `place`, which rasterizes them.
    fn analysis(&self, run: &Run, place: Place) -> Result<IDWriteGlyphRunAnalysis, Error> {
        let (mode, grid_fit) = rendering();
        with_run(run, place.scale, |glyph_run| {
            // SAFETY: the glyph run is valid during the call. No transform:
            // the em size is in pixels.
            unsafe {
                self.system.factory.CreateGlyphRunAnalysis(
                    glyph_run,
                    None,
                    mode,
                    DWRITE_MEASURING_MODE_NATURAL,
                    grid_fit,
                    DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE,
                    place.x + run.x * place.scale,
                    place.y,
                )
            }
        })
        .map_err(|error| Error::com("IDWriteFactory2::CreateGlyphRunAnalysis", error))
    }

    /// Calls `put` with the place in a box of `size`, row after row, and the
    /// coverage of each pixel of the glyphs of `analysis` that is in the box
    /// and has some.
    fn paint(
        &mut self,
        analysis: &IDWriteGlyphRunAnalysis,
        size: Size,
        mut put: impl FnMut(usize, u8),
    ) -> Result<(), Error> {
        let bounds = texture_bounds(analysis)?;
        let visible = bounds.intersection(Rect::from_size(size));
        if visible.is_empty() {
            return Ok(());
        }
        self.texture.clear();
        self.texture.resize(bounds.area() as usize, 0);
        let texture_bounds = RECT {
            left: bounds.left,
            top: bounds.top,
            right: bounds.right,
            bottom: bounds.bottom,
        };
        // SAFETY: the texture has one byte for each pixel of the bounds.
        unsafe {
            analysis.CreateAlphaTexture(
                DWRITE_TEXTURE_ALIASED_1x1,
                &texture_bounds,
                &mut self.texture,
            )
        }
        .map_err(|error| Error::com("IDWriteGlyphRunAnalysis::CreateAlphaTexture", error))?;
        // The visible part is inside both the texture and the box, so the
        // differences are not negative.
        let (texture_width, width) = (bounds.width() as usize, size.width as usize);
        for y in visible.top..visible.bottom {
            let source = (y - bounds.top) as usize * texture_width;
            let target = y as usize * width;
            for x in visible.left..visible.right {
                let c = self.texture[source + (x - bounds.left) as usize];
                if c != 0 {
                    put(target + x as usize, c);
                }
            }
        }
        Ok(())
    }
}

/// The glyphs of a grapheme cluster, as DirectWrite shapes it
/// ([`Typeface::shape`]).
pub struct Shaped {
    /// One or more, one after the other, from the origin of the cluster.
    runs: Vec<Run>,
    /// How far all of them advance, in pixels.
    advance: f32,
    /// Whether the fallback chose their fonts: the font of the cells lacks
    /// some of its characters, or it is an emoji with VS16.
    fallback: bool,
    /// Whether some of their fonts has glyphs in colour.
    colour: bool,
}

/// Glyphs of one font and one script, one after the other.
struct Run {
    face: IDWriteFontFace,
    /// The size of the em square, in pixels.
    em: f32,
    /// Where it starts, from the origin of the cluster, in pixels.
    x: f32,
    glyphs: Vec<u16>,
    advances: Vec<f32>,
    offsets: Vec<DWRITE_GLYPH_OFFSET>,
}

/// Where the glyphs of a cluster go in their box: the origin of the first
/// one, on the baseline, and how many times their size.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    x: f32,
    y: f32,
    scale: f32,
}

/// The palette index of a layer of colour that takes the colour of the text.
const FOREGROUND: u16 = 0xffff;

/// `DWRITE_E_NOCOLOR`: the glyphs have no colour.
const DWRITE_E_NOCOLOR: HRESULT = HRESULT(0x8898_500C_u32 as i32);

/// Calls `f` with the glyph run of `run`, `scale` times its size.
fn with_run<R>(run: &Run, scale: f32, f: impl FnOnce(&DWRITE_GLYPH_RUN) -> R) -> R {
    let advances: Vec<f32> = run.advances.iter().map(|advance| advance * scale).collect();
    let offsets: Vec<DWRITE_GLYPH_OFFSET> = run
        .offsets
        .iter()
        .map(|offset| DWRITE_GLYPH_OFFSET {
            advanceOffset: offset.advanceOffset * scale,
            ascenderOffset: offset.ascenderOffset * scale,
        })
        .collect();
    let glyph_run = DWRITE_GLYPH_RUN {
        fontFace: ManuallyDrop::new(Some(run.face.clone())),
        fontEmSize: run.em * scale,
        // The glyphs of a cluster are a few.
        glyphCount: run.glyphs.len() as u32,
        glyphIndices: run.glyphs.as_ptr(),
        glyphAdvances: advances.as_ptr(),
        glyphOffsets: offsets.as_ptr(),
        isSideways: BOOL(0),
        bidiLevel: 0,
    };
    let result = f(&glyph_run);
    // The run held a reference to the face, which ManuallyDrop does not
    // release by itself.
    drop(ManuallyDrop::into_inner(glyph_run.fontFace));
    result
}

/// The pixels that the glyphs of `analysis` cover, from the top-left corner
/// of their box.
fn texture_bounds(analysis: &IDWriteGlyphRunAnalysis) -> Result<Rect, Error> {
    // With grayscale antialiasing, the "aliased" texture holds one byte of
    // coverage per pixel, from 0 to 255.
    // SAFETY: GetAlphaTextureBounds only takes the texture type.
    let bounds = unsafe { analysis.GetAlphaTextureBounds(DWRITE_TEXTURE_ALIASED_1x1) }
        .map_err(|error| Error::com("IDWriteGlyphRunAnalysis::GetAlphaTextureBounds", error))?;
    Ok(Rect::new(
        bounds.left,
        bounds.top,
        bounds.right,
        bounds.bottom,
    ))
}

/// The pixel of a layer of `colour` with `coverage`: premultiplied
/// `0xAARRGGBB`.
fn tint(colour: &DWRITE_COLOR_F, coverage: u8) -> u32 {
    let opacity = colour.a.clamp(0.0, 1.0) * f32::from(coverage) / 255.0;
    // Between 0 and 255.
    let byte = |value: f32| (value.clamp(0.0, 1.0) * opacity * 255.0).round() as u32;
    byte(1.0) << 24 | byte(colour.r) << 16 | byte(colour.g) << 8 | byte(colour.b)
}

/// Whether `font` has glyphs in colour.
fn is_colour(font: &IDWriteFont) -> bool {
    font.cast::<IDWriteFont2>()
        // SAFETY: IsColorFont has no parameters.
        .is_ok_and(|font| unsafe { font.IsColorFont() }.as_bool())
}
/// How DirectWrite rasterizes the glyphs: antialiasing in both directions,
/// and the outlines fitted to the pixel grid (hinting), as the font says.
fn rendering() -> (DWRITE_RENDERING_MODE, DWRITE_GRID_FIT_MODE) {
    (
        DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
        DWRITE_GRID_FIT_MODE_ENABLED,
    )
}

/// The family `name` and its face that is closest to `weight` and `style`,
/// with normal width, if the family is installed. The face simulates what
/// the family lacks: a bold that it does not have, or a slant.
fn find(
    system: &FontSystem,
    name: &str,
    weight: DWRITE_FONT_WEIGHT,
    style: DWRITE_FONT_STYLE,
) -> Option<(String, IDWriteFontFace)> {
    let (mut index, mut exists) = (0, BOOL(0));
    // SAFETY: the name is valid during the call, and the two out parameters
    // receive the result.
    unsafe {
        system
            .collection
            .FindFamilyName(&HSTRING::from(name), &mut index, &mut exists)
    }
    .ok()?;
    if !exists.as_bool() {
        return None;
    }
    // SAFETY: `index` is the one that FindFamilyName returned.
    let family = unsafe { system.collection.GetFontFamily(index) }.ok()?;
    // SAFETY: GetFirstMatchingFont only takes the three properties.
    let font =
        unsafe { family.GetFirstMatchingFont(weight, DWRITE_FONT_STRETCH_NORMAL, style) }.ok()?;
    // SAFETY: CreateFontFace has no parameters. The face has the
    // simulations of the font.
    let face = unsafe { font.CreateFontFace() }.ok()?;
    Some((name.to_owned(), face))
}

/// The name of the family at `index` of `collection`, which has it, if the
/// cells can have its font: if it is monospaced, and has letters, which the
/// fonts of icons lack.
fn monospaced_family(collection: &IDWriteFontCollection, index: u32) -> Option<String> {
    // SAFETY: the collection says whether it has a family at `index`.
    let family = unsafe { collection.GetFontFamily(index) }.ok()?;
    // SAFETY: GetFirstMatchingFont only takes the three properties.
    let font = unsafe {
        family.GetFirstMatchingFont(
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
        )
    }
    .ok()?;
    // Every font is one since Windows 10.
    let font: IDWriteFont3 = font.cast().ok()?;
    // SAFETY: IsMonospacedFont has no parameters, and HasCharacter takes
    // any code point.
    let has_cells =
        unsafe { font.IsMonospacedFont().as_bool() && font.HasCharacter('a'.into()).as_bool() };
    if !has_cells {
        return None;
    }
    // SAFETY: GetFamilyNames has no parameters.
    let names = unsafe { family.GetFamilyNames() }.ok()?;
    let (mut index, mut exists) = (0, BOOL(0));
    // SAFETY: the locale is a text with its null, and the two out
    // parameters receive the result.
    unsafe { names.FindLocaleName(w!("en-us"), &mut index, &mut exists) }.ok()?;
    // Without a name in English, the first one that it has.
    let index = if exists.as_bool() { index } else { 0 };
    // SAFETY: `index` is the one of a name.
    let length = unsafe { names.GetStringLength(index) }.ok()?;
    let length = usize::try_from(length).ok()?;
    let mut name = vec![0; length + 1];
    // SAFETY: the buffer has room for the name and its null.
    unsafe { names.GetString(index, &mut name) }.ok()?;
    String::from_utf16(&name[..length]).ok()
}

/// Where the underline and the strikeout go in a cell of `cell` pixels, with
/// the baseline at `baseline`, from the `metrics` of the font in its units,
/// `units` pixels each. Both have at least one pixel, and stay in the cell.
fn decorations(
    metrics: &DWRITE_FONT_METRICS,
    units: f32,
    baseline: f32,
    cell: Size,
) -> Decorations {
    // The positions are of the top of each line, up from the baseline, as
    // in the tables of OpenType: the underline is below it, so negative.
    let line = |position: i16, thickness: u16| {
        let thickness = (f32::from(thickness) * units).round().max(1.0);
        let top = (baseline - f32::from(position) * units).round().max(0.0);
        // A cell is a few dozen pixels, so the conversions are exact.
        let thickness = (thickness as u32).min(cell.height);
        Line {
            top: (top as u32).min(cell.height - thickness),
            thickness,
        }
    };
    Decorations {
        underline: line(metrics.underlinePosition, metrics.underlineThickness),
        strikeout: line(
            metrics.strikethroughPosition,
            metrics.strikethroughThickness,
        ),
    }
}

fn font_metrics(face: &IDWriteFontFace) -> DWRITE_FONT_METRICS {
    let mut metrics = DWRITE_FONT_METRICS::default();
    // SAFETY: `metrics` receives the metrics.
    unsafe { face.GetMetrics(&mut metrics) };
    metrics
}

/// The glyph of `c` in `face`, or `None` if the face does not have it.
fn glyph_index(face: &IDWriteFontFace, c: char) -> Option<u16> {
    let code_point = u32::from(c);
    let mut glyph = 0;
    // SAFETY: one code point in, one glyph index out.
    unsafe { face.GetGlyphIndices(&code_point, 1, &mut glyph) }.ok()?;
    (glyph != 0).then_some(glyph)
}

/// How far `glyph` advances at `em` pixels per em.
fn advance(face: &IDWriteFontFace, glyph: u16, em: f32) -> Option<f32> {
    let mut metrics = DWRITE_GLYPH_METRICS::default();
    // SAFETY: one glyph index in, its metrics out. FALSE: horizontal text.
    unsafe { face.GetDesignGlyphMetrics(&glyph, 1, &mut metrics, false) }.ok()?;
    let units = f32::from(font_metrics(face).designUnitsPerEm.max(1));
    Some(metrics.advanceWidth as f32 * em / units)
}

/// The text of a cluster, which the font fallback and the analysis of its
/// scripts read: DirectWrite asks for it through the COM interface
/// `IDWriteTextAnalysisSource`.
#[implement(IDWriteTextAnalysisSource)]
struct Text {
    /// In UTF-16.
    text: Vec<u16>,
    /// The locale, with its null.
    locale: Vec<u16>,
}

impl Text {
    /// How many units it has: a cluster has a few.
    fn len(&self) -> u32 {
        u32::try_from(self.text.len()).unwrap_or(u32::MAX)
    }
}

impl IDWriteTextAnalysisSource_Impl for Text_Impl {
    fn GetTextAtPosition(
        &self,
        position: u32,
        text: *mut *mut u16,
        len: *mut u32,
    ) -> windows_core::Result<()> {
        let rest = self.len().saturating_sub(position);
        // SAFETY: DirectWrite passes two valid out parameters. The text lives
        // as long as this object, which DirectWrite holds while it reads it,
        // and it only reads it: the mutable pointer is how the binding
        // spells `WCHAR const**`.
        unsafe {
            *text = if rest == 0 {
                ptr::null_mut()
            } else {
                self.text.as_ptr().add(position as usize).cast_mut()
            };
            *len = rest;
        }
        Ok(())
    }

    fn GetTextBeforePosition(
        &self,
        position: u32,
        text: *mut *mut u16,
        len: *mut u32,
    ) -> windows_core::Result<()> {
        let before = if position <= self.len() { position } else { 0 };
        // SAFETY: as in GetTextAtPosition.
        unsafe {
            *text = if before == 0 {
                ptr::null_mut()
            } else {
                self.text.as_ptr().cast_mut()
            };
            *len = before;
        }
        Ok(())
    }

    fn GetParagraphReadingDirection(&self) -> DWRITE_READING_DIRECTION {
        DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
    }

    fn GetLocaleName(
        &self,
        position: u32,
        len: *mut u32,
        locale: *mut *mut u16,
    ) -> windows_core::Result<()> {
        // SAFETY: as in GetTextAtPosition: the whole text has the same
        // locale.
        unsafe {
            *len = self.len().saturating_sub(position);
            *locale = self.locale.as_ptr().cast_mut();
        }
        Ok(())
    }

    fn GetNumberSubstitution(
        &self,
        position: u32,
        len: *mut u32,
        substitution: OutRef<'_, IDWriteNumberSubstitution>,
    ) -> windows_core::Result<()> {
        // SAFETY: DirectWrite passes a valid out parameter.
        unsafe { *len = self.len().saturating_sub(position) };
        // No substitution: digits are drawn as they are.
        substitution.write(None)
    }
}

/// The runs of one script of a text: where each one starts, how long it
/// is, and its script.
type Scripts = Arc<Mutex<Vec<(u32, u32, DWRITE_SCRIPT_ANALYSIS)>>>;

/// What the analysis of the scripts of a text gives them to: DirectWrite
/// calls it through the COM interface `IDWriteTextAnalysisSink`. It keeps
/// the scripts, and nothing else.
#[implement(IDWriteTextAnalysisSink)]
struct ScriptSink {
    scripts: Scripts,
}

impl IDWriteTextAnalysisSink_Impl for ScriptSink_Impl {
    fn SetScriptAnalysis(
        &self,
        position: u32,
        len: u32,
        script: *const DWRITE_SCRIPT_ANALYSIS,
    ) -> windows_core::Result<()> {
        // SAFETY: DirectWrite passes a valid analysis, or none.
        if let Some(&script) = unsafe { script.as_ref() } {
            self.scripts
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((position, len, script));
        }
        Ok(())
    }

    fn SetLineBreakpoints(
        &self,
        _: u32,
        _: u32,
        _: *const DWRITE_LINE_BREAKPOINT,
    ) -> windows_core::Result<()> {
        Ok(())
    }

    fn SetBidiLevel(&self, _: u32, _: u32, _: u8, _: u8) -> windows_core::Result<()> {
        Ok(())
    }

    fn SetNumberSubstitution(
        &self,
        _: u32,
        _: u32,
        _: Ref<'_, IDWriteNumberSubstitution>,
    ) -> windows_core::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAMILIES: [&str; 2] = ["Cascadia Mono", "Consolas"];

    fn typeface(dpi: u32) -> Typeface {
        Typeface::new(&FontSystem::new().unwrap(), &FAMILIES, 12.0, dpi).unwrap()
    }

    /// Shapes `text` and rasterizes it in `columns` cells, and returns its
    /// coverage.
    fn coverage(typeface: &mut Typeface, text: &str, columns: u32) -> Vec<u8> {
        let cell = typeface.cell();
        let mut coverage = vec![0; (cell.area() * u64::from(columns)) as usize];
        let shaped = typeface.shape(text).unwrap();
        typeface.rasterize(&shaped, columns, &mut coverage).unwrap();
        coverage
    }

    /// The columns of the box that have ink.
    fn inked_columns(coverage: &[u8], width: usize) -> Vec<usize> {
        (0..width)
            .filter(|&x| coverage.chunks_exact(width).any(|row| row[x] != 0))
            .collect()
    }

    #[test]
    fn the_cell_grows_with_the_dpi() {
        let sizes: Vec<Size> = [96, 120, 144].map(|dpi| typeface(dpi).cell()).to_vec();
        for pair in sizes.windows(2) {
            assert!(pair[1].width >= pair[0].width && pair[1].height > pair[0].height);
        }
        // Monospaced fonts are taller than wide.
        assert!(
            sizes
                .iter()
                .all(|size| size.height > size.width && size.width > 0)
        );
    }

    #[test]
    fn a_missing_font_is_an_error() {
        let system = FontSystem::new().unwrap();
        let error = Typeface::new(&system, &["No Such Font 1.3"], 12.0, 96)
            .err()
            .unwrap();
        assert_eq!(
            error.to_string(),
            "None of these fonts is installed: No Such Font 1.3."
        );
        assert!(FAMILIES.contains(&typeface(96).family()));
    }

    #[test]
    fn the_monospaced_families_are_fonts_that_the_cells_can_have() {
        let system = FontSystem::new().unwrap();
        let families = system.monospaced_families();
        // The ones that every Windows has, and not the ones of its texts,
        // nor the ones of its icons.
        for family in ["Consolas", "Courier New"] {
            assert!(families.iter().any(|name| name == family), "{family}");
        }
        for family in ["Arial", "Segoe UI", "Segoe MDL2 Assets", "Marlett"] {
            assert!(!families.iter().any(|name| name == family), "{family}");
        }
        // Each one once, with a name that finds it again, whose letters are
        // as wide as its digits.
        for (index, family) in families.iter().enumerate() {
            assert!(!families[..index].contains(family), "{family}");
            let typeface = Typeface::new(&system, &[family], 12.0, 96).unwrap();
            assert_eq!(typeface.family(), family);
            let advance = |c| {
                let glyph = glyph_index(&typeface.face, c).unwrap();
                advance(&typeface.face, glyph, typeface.em).unwrap()
            };
            assert!((advance('i') - advance('M')).abs() < 0.01, "{family}");
        }
    }

    #[test]
    fn letters_have_grayscale_ink_inside_their_cell() {
        let mut typeface = typeface(96);
        let width = typeface.cell().width as usize;
        let m = coverage(&mut typeface, "M", 1);
        assert!(m.contains(&255));
        assert!(m.iter().any(|&c| c != 0 && c != 255), "no antialiasing");
        // 'M' spans most of its cell; '|' only the middle.
        assert!(inked_columns(&m, width).len() >= width / 2);
        let bar = coverage(&mut typeface, "|", 1);
        assert!(inked_columns(&bar, width).len() <= 3);
        // A space has no ink.
        assert!(coverage(&mut typeface, " ", 1).iter().all(|&c| c == 0));
    }

    #[test]
    fn descenders_go_below_the_baseline_and_stay_in_the_cell() {
        let mut typeface = typeface(144);
        let width = typeface.cell().width as usize;
        let baseline = typeface.baseline as usize;
        let rows_with_ink = |coverage: &[u8]| -> Vec<usize> {
            coverage
                .chunks_exact(width)
                .enumerate()
                .filter(|(_, row)| row.iter().any(|&c| c != 0))
                .map(|(y, _)| y)
                .collect()
        };
        let x = rows_with_ink(&coverage(&mut typeface, "x", 1));
        let g = rows_with_ink(&coverage(&mut typeface, "g", 1));
        assert!(x.iter().all(|&y| y <= baseline));
        assert!(g.iter().any(|&y| y > baseline + 1));
        assert!(g.last().unwrap() < &(typeface.cell().height as usize));
    }

    #[test]
    fn wide_characters_fill_both_cells_with_the_fallback_font() {
        let mut typeface = typeface(120);
        let width = typeface.cell().width as usize;
        // The font of the cells has no ideographs: the fallback finds one
        // that has them, and it is centred in the two cells.
        assert_eq!(glyph_index(&typeface.face, '中'), None);
        let ideograph = coverage(&mut typeface, "中", 2);
        let columns = inked_columns(&ideograph, 2 * width);
        assert!(columns.first().unwrap() < &width && columns.last().unwrap() >= &width);
    }

    /// The faces of the runs of `text`, and where each of its glyphs is.
    fn shape(typeface: &Typeface, text: &str) -> (Vec<IDWriteFontFace>, String) {
        let shaped = typeface.shape(text).unwrap();
        let runs: Vec<_> = shaped
            .runs
            .iter()
            .map(|run| (run.em, run.x, &run.glyphs, &run.advances, &run.offsets))
            .collect();
        let glyphs = format!("{runs:?} {} {}", shaped.advance, shaped.colour);
        (
            shaped.runs.into_iter().map(|run| run.face).collect(),
            glyphs,
        )
    }

    #[test]
    fn the_fallback_uses_the_same_face_of_a_font_each_time() {
        let typeface = typeface(120);
        let (first, _) = shape(&typeface, "\u{4E2D}");
        let (second, _) = shape(&typeface, "\u{6587}");
        assert_eq!(first, second);
        assert_eq!(typeface.system.faces.borrow().len(), 1);
        // Bold, it is another font, or the same one, thickened: another face,
        // which does not take the place of the first one.
        let bold = typeface.styled(true, false).unwrap();
        let (heavy, _) = shape(&bold, "\u{4E2D}");
        assert_ne!(first, heavy);
        assert_eq!(shape(&bold, "\u{6587}").0, heavy);
        assert_eq!(shape(&typeface, "\u{4E2D}").0, first);
        assert_eq!(typeface.system.faces.borrow().len(), 2);
    }

    #[test]
    fn a_face_that_was_used_shapes_as_a_new_one() {
        // Ideographs, kana, hangul, symbols and emoji, alone and in clusters,
        // and what the font of the cells has.
        let texts = [
            "\u{4E2D}",
            "\u{8A9E}",
            "\u{9AA8}",
            "\u{3042}",
            "\u{30AC}",
            "\u{D55C}",
            "\u{AC00}",
            "\u{26A0}",
            "\u{2714}",
            "\u{23FA}",
            "\u{0E01}\u{0E49}",
            "\u{0915}\u{093F}",
            "\u{05E9}\u{05C1}",
            "\u{1F600}",
            "\u{1F44D}\u{1F3FD}",
            "\u{2764}\u{FE0F}",
            "1\u{FE0F}\u{20E3}",
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
            "e\u{301}",
            "M",
        ];
        let kept = typeface(144);
        for _ in 0..2 {
            for text in texts {
                assert_eq!(
                    shape(&kept, text).1,
                    shape(&typeface(144), text).1,
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn the_faces_that_it_keeps_have_a_limit() {
        let regular = typeface(96);
        let styles = [(false, false), (true, false), (false, true), (true, true)]
            .map(|(bold, italic)| regular.styled(bold, italic).unwrap());
        // A character of each block of the basic plane, in each style: more
        // fonts than it keeps.
        for start in (0x0900..0xd800).step_by(0x40) {
            let text = char::from_u32(start + 5).unwrap().to_string();
            for typeface in &styles {
                typeface.shape(&text).unwrap();
                assert!(typeface.system.faces.borrow().len() <= MAX_FACES);
            }
        }
        // The last one is still there.
        let (face, _) = shape(&regular, "\u{4E2D}");
        assert!(
            regular
                .system
                .faces
                .borrow()
                .iter()
                .any(|kept| kept.face == face[0])
        );
    }

    #[test]
    fn a_character_that_no_font_has_draws_the_missing_glyph() {
        let mut typeface = typeface(96);
        // A noncharacter, which no font has.
        let missing = coverage(&mut typeface, "\u{fdd0}", 1);
        assert!(missing.iter().any(|&c| c != 0));
    }

    #[test]
    fn bold_and_italic_change_the_glyphs_but_not_the_cells() {
        let mut regular = typeface(144);
        let mut bold = regular.styled(true, false).unwrap();
        let mut italic = regular.styled(false, true).unwrap();
        assert_eq!(bold.cell(), regular.cell());
        assert_eq!(italic.cell(), regular.cell());
        assert_eq!(bold.decorations(), regular.decorations());

        let ink = |coverage: &[u8]| coverage.iter().map(|&c| u32::from(c)).sum::<u32>();
        let m = ink(&coverage(&mut regular, "M", 1));
        assert!(ink(&coverage(&mut bold, "M", 1)) > m * 11 / 10);

        // An italic I leans to the right: the middle of its ink is further
        // right in its top row than in its bottom row.
        let width = regular.cell().width as usize;
        let middles = |coverage: &[u8]| -> Vec<f32> {
            coverage
                .chunks_exact(width)
                .filter_map(|row| {
                    let ink: u32 = row.iter().map(|&c| u32::from(c)).sum();
                    let moment: u32 = (0..).zip(row).map(|(x, &c)| x * u32::from(c)).sum();
                    (ink > 0).then_some(moment as f32 / ink as f32)
                })
                .collect()
        };
        let upright = middles(&coverage(&mut regular, "I", 1));
        let (top, bottom) = (upright[0], upright[upright.len() - 1]);
        assert!((top - bottom).abs() < 1.0, "{upright:?}");
        let slanted = middles(&coverage(&mut italic, "I", 1));
        let (top, bottom) = (slanted[0], slanted[slanted.len() - 1]);
        assert!(top > bottom + 1.0, "{slanted:?}");
    }

    #[test]
    fn the_underline_goes_below_the_baseline_and_the_strikeout_above() {
        for dpi in [96, 120, 144] {
            let typeface = typeface(dpi);
            let Decorations {
                underline,
                strikeout,
            } = typeface.decorations();
            let baseline = typeface.baseline as u32;
            assert!(underline.thickness >= 1 && strikeout.thickness >= 1);
            assert!(underline.top >= baseline, "{dpi}: {underline:?}");
            assert!(underline.top + underline.thickness <= typeface.cell().height);
            assert!(strikeout.top > 0 && strikeout.top + strikeout.thickness <= baseline);
        }
    }

    /// The rows of a box of `width` pixels that have ink.
    fn inked_rows(coverage: &[u8], width: usize) -> Vec<usize> {
        coverage
            .chunks_exact(width)
            .enumerate()
            .filter(|(_, row)| row.iter().any(|&c| c != 0))
            .map(|(y, _)| y)
            .collect()
    }

    #[test]
    fn a_cluster_of_the_font_of_the_cells_keeps_its_accent_over_its_letter() {
        let mut typeface = typeface(144);
        let shaped = typeface.shape("e\u{301}").unwrap();
        assert!(!shaped.fallback && !shaped.colour);
        let width = typeface.cell().width as usize;
        let letter = inked_rows(&coverage(&mut typeface, "e", 1), width);
        let accented = inked_rows(&coverage(&mut typeface, "e\u{301}", 1), width);
        assert!(accented.first() < letter.first(), "{accented:?} {letter:?}");
        assert_eq!(accented.last(), letter.last());
    }

    #[test]
    fn a_cluster_is_drawn_where_its_first_character_is() {
        let mut typeface = typeface(144);
        let width = typeface.cell().width as usize;
        let letter = coverage(&mut typeface, "e", 1);
        let accented = coverage(&mut typeface, "e\u{301}", 1);
        // The lower half of the e, which the accent does not reach.
        let rows = inked_rows(&letter, width);
        let lower = rows[rows.len() / 2] * width..(rows[rows.len() - 1] + 1) * width;
        assert_eq!(accented[lower.clone()], letter[lower]);
    }

    #[test]
    fn a_cluster_of_the_most_characters_that_a_cell_draws_is_shaped_whole() {
        let typeface = typeface(96);
        let accents: String =
            std::iter::repeat_n('\u{301}', meiga_core::text::MAX_CLUSTER - 1).collect();
        let shaped = typeface.shape(&format!("e{accents}")).unwrap();
        let glyphs: usize = shaped.runs.iter().map(|run| run.glyphs.len()).sum();
        assert!(glyphs >= accents.chars().count(), "{glyphs}");
    }

    #[test]
    fn a_symbol_of_another_font_that_does_not_fit_shrinks_to_its_cell() {
        let mut typeface = typeface(96);
        let cell = typeface.cell();
        // ⚠ without VS16 takes one cell, and the fonts that have it draw it
        // wider.
        let shaped = typeface.shape("\u{26A0}").unwrap();
        assert!(shaped.fallback);
        let natural = Place {
            x: 0.0,
            y: typeface.baseline,
            scale: 1.0,
        };
        let wide = typeface.ink(&shaped, natural).unwrap();
        assert!(wide.width() > cell.width, "{wide:?}");
        let place = typeface.place(&shaped, cell).unwrap();
        assert!(place.scale < 1.0, "{place:?}");
        let ink = typeface.ink(&shaped, place).unwrap();
        assert!(Rect::from_size(cell).contains(ink), "{ink:?} in {cell:?}");
        // Centred.
        let (left, right) = (ink.left, cell.width as i32 - ink.right);
        let (top, bottom) = (ink.top, cell.height as i32 - ink.bottom);
        assert!((left - right).abs() <= 1, "{ink:?}");
        assert!((top - bottom).abs() <= 1, "{ink:?}");
        let symbol = coverage(&mut typeface, "\u{26A0}", 1);
        assert!(symbol.iter().any(|&c| c != 0));
    }

    #[test]
    fn the_symbols_of_another_font_fit_their_cell_at_every_scale() {
        for dpi in [96, 120, 144, 168, 192, 240, 288] {
            let typeface = typeface(dpi);
            let cell = typeface.cell();
            for text in [
                "\u{26A0}", "\u{2764}", "\u{2139}", "\u{2600}", "\u{270F}", "\u{23FA}",
            ] {
                let shaped = typeface.shape(text).unwrap();
                let place = typeface.place(&shaped, cell).unwrap();
                let ink = typeface.ink(&shaped, place).unwrap();
                assert!(
                    Rect::from_size(cell).contains(ink),
                    "{text} at {dpi}: {ink:?} in {cell:?}"
                );
            }
        }
    }

    #[test]
    fn a_glyph_of_another_font_that_fits_stays_on_the_baseline() {
        let typeface = typeface(120);
        let cell = typeface.cell();
        let size = Size::new(2 * cell.width, cell.height);
        for text in ["\u{4E2D}", "\u{1F600}"] {
            let shaped = typeface.shape(text).unwrap();
            assert!(shaped.fallback, "{text}");
            // At the size of the font of the cells.
            assert!(
                shaped.runs.iter().all(|run| run.em == typeface.em),
                "{text}"
            );
            let place = typeface.place(&shaped, size).unwrap();
            assert_eq!((place.y, place.scale), (typeface.baseline, 1.0), "{text}");
            // Centred by its advance, which leaves as much room on each side.
            let ink = typeface.ink(&shaped, place).unwrap();
            assert!(Rect::from_size(size).contains(ink), "{text}: {ink:?}");
            let (left, right) = (ink.left, size.width as i32 - ink.right);
            assert!((left - right).abs() <= 2, "{text}: {ink:?} in {size:?}");
        }
    }

    #[test]
    fn an_emoji_is_rasterized_in_its_colours_in_its_two_cells() {
        let mut typeface = typeface(120);
        let cell = typeface.cell();
        let width = 2 * cell.width as usize;
        let shaped = typeface.shape("\u{1F600}").unwrap();
        assert!(shaped.fallback && shaped.colour);
        let mut pixels = vec![0; 2 * cell.area() as usize];
        assert!(typeface.rasterize_colour(&shaped, 2, &mut pixels).unwrap());
        let opaque: std::collections::HashSet<u32> = pixels
            .iter()
            .copied()
            .filter(|pixel| pixel >> 24 == 0xff)
            .collect();
        assert!(opaque.len() >= 3, "{opaque:x?}");
        let inked = |range: std::ops::Range<usize>| {
            pixels
                .chunks_exact(width)
                .any(|row| row[range.clone()].iter().any(|&pixel| pixel != 0))
        };
        assert!(inked(0..width / 2) && inked(width / 2..width));
        // Centred, as its glyph in grey, a little bigger, is.
        let alpha: Vec<u8> = pixels.iter().map(|&pixel| (pixel >> 24) as u8).collect();
        let grey = coverage(&mut typeface, "\u{1F600}", 2);
        let middle = |inked: Vec<usize>| inked[0] + inked[inked.len() - 1];
        let columns = inked_columns(&alpha, width);
        assert_eq!(middle(columns.clone()), middle(inked_columns(&grey, width)));
        let (left, right) = (columns[0], width - 1 - columns[columns.len() - 1]);
        assert!(left.abs_diff(right) <= 1, "{columns:?}");
        assert_eq!(
            middle(inked_rows(&alpha, width)),
            middle(inked_rows(&grey, width))
        );
        // A box smaller than its cells is left as it is.
        let mut small = vec![0; 2 * cell.area() as usize - 1];
        assert!(!typeface.rasterize_colour(&shaped, 2, &mut small).unwrap());
        assert!(small.iter().all(|&pixel| pixel == 0));
    }

    #[test]
    fn a_thumb_with_a_skin_tone_is_one_glyph_in_colour() {
        let mut typeface = typeface(96);
        let cell = typeface.cell();
        let shaped = typeface.shape("\u{1F44D}\u{1F3FD}").unwrap();
        let glyphs: usize = shaped.runs.iter().map(|run| run.glyphs.len()).sum();
        assert_eq!(glyphs, 1);
        let mut pixels = vec![0; 2 * cell.area() as usize];
        assert!(typeface.rasterize_colour(&shaped, 2, &mut pixels).unwrap());
    }

    #[test]
    fn a_keycap_takes_its_digit_from_the_font_of_the_emoji() {
        let mut typeface = typeface(96);
        let cell = typeface.cell();
        // The font of the cells has the digit, but not the keycap.
        let shaped = typeface.shape("1\u{FE0F}\u{20E3}").unwrap();
        assert!(shaped.colour);
        let glyphs: usize = shaped.runs.iter().map(|run| run.glyphs.len()).sum();
        assert_eq!(glyphs, 1);
        let mut pixels = vec![0; 2 * cell.area() as usize];
        assert!(typeface.rasterize_colour(&shaped, 2, &mut pixels).unwrap());
    }

    #[test]
    fn glyphs_without_colours_are_not_rasterized_in_colour() {
        let mut typeface = typeface(96);
        let cell = typeface.cell();
        let mut pixels = vec![0; 2 * cell.area() as usize];
        for text in ["M", "\u{4E2D}", "e\u{301}"] {
            let shaped = typeface.shape(text).unwrap();
            assert!(!shaped.colour, "{text}");
            assert!(
                !typeface.rasterize_colour(&shaped, 2, &mut pixels).unwrap(),
                "{text}"
            );
        }
        // The font of the emoji has colours, but not for its #.
        let shaped = typeface.shape("#\u{FE0F}").unwrap();
        assert!(shaped.colour);
        assert!(!typeface.rasterize_colour(&shaped, 2, &mut pixels).unwrap());
    }

    #[test]
    fn a_layer_paints_its_colour_premultiplied_by_its_coverage() {
        let orange = DWRITE_COLOR_F {
            r: 1.0,
            g: 0.5,
            b: 0.0,
            a: 1.0,
        };
        assert_eq!(tint(&orange, 255), 0xffff_8000);
        assert_eq!(tint(&orange, 102), 0x6666_3300);
        assert_eq!(tint(&orange, 0), 0);
        let faint = DWRITE_COLOR_F { a: 0.5, ..orange };
        assert_eq!(tint(&faint, 255), 0x8080_4000);
    }
}
