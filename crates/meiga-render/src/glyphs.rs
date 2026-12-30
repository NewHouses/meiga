//! The glyph caches: the pixels of each glyph, rasterized once, in slots of
//! the size of a cell. One keeps the coverage of the glyphs of text, a byte
//! for each pixel, and another one the glyphs in colour, four.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::mem;

use meiga_core::geometry::{Rect, Size};
use meiga_core::text::CellChar;

/// The slots of a cache, unless it is created with another capacity. At
/// 150 % (cells of 14 × 28 pixels), 8192 slots are 3.2 MB, but the memory
/// grows only with the glyphs that are used: a few hundred in a usual
/// screen, which uses many fewer different characters than cells. The big
/// output of the performance scenarios, which has text in Chinese, Japanese
/// and Korean, needs 5065: with fewer slots, each glyph takes the place of
/// one that comes back later (subphase 9.2).
pub const CAPACITY: usize = 8192;

/// The slots of the cache of the glyphs in colour, two for each emoji: four
/// bytes per pixel, so 1024 slots are also 1.6 MB at 150 %. A screen shows
/// a few different emoji.
pub const COLOUR_CAPACITY: usize = 1024;

/// A glyph in the cache.
#[derive(Clone, Copy, Debug)]
pub struct Glyph<'a, P> {
    /// The pixels of the cell, row after row: for text, the coverage of
    /// each one, from 0 (none) to 255 (all).
    pub pixels: &'a [P],
    /// The part of the cell that has ink, which is the only part to draw.
    /// It is empty for a glyph without ink, such as a space.
    pub ink: Rect,
}

/// The place of a glyph in the cache. It is valid until the next insertion,
/// which can give its slot to another glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotId(u32);

/// The pixels of the glyphs already rasterized, each in a slot of the size
/// of a cell: `P` is a byte of coverage, for the glyphs of text, or a
/// premultiplied `0xAARRGGBB`, for the ones in colour. A pixel of
/// `P::default()` has no ink.
///
/// A cluster that takes two cells uses two slots, one for each half, so
/// every slot has the same size and every cell is drawn the same way. When
/// the cache is full, a new glyph takes the slot of one that was not used
/// recently, chosen with the clock algorithm ("second chance"): each slot
/// has a mark that finding it sets, and the clock hand goes round the slots,
/// removing the marks, until it finds one without the mark. Finding a glyph
/// costs a lookup in a hash table, and nothing else.
pub struct GlyphCache<P> {
    cell: Size,
    /// The pixels of a slot: the ones of a cell.
    slot_len: usize,
    /// The pixels of all the slots, one after the other.
    pixels: Vec<P>,
    slots: Vec<Slot>,
    /// The slot of each glyph, by [`key`].
    index: HashMap<u64, u32, BuildHasherDefault<KeyHasher>>,
    capacity: usize,
    /// The next slot that the clock looks at when the cache is full.
    hand: usize,
}

struct Slot {
    key: u64,
    ink: Rect,
    /// Whether it was used since the clock hand last passed.
    used: bool,
}

impl<P: Copy + Default + PartialEq> GlyphCache<P> {
    /// An empty cache for cells of `cell`, with room for `capacity` slots
    /// (at least two, the halves of a wide cluster).
    pub fn new(cell: Size, capacity: usize) -> Self {
        Self {
            cell,
            slot_len: cell.width as usize * cell.height as usize,
            pixels: Vec::new(),
            slots: Vec::new(),
            index: HashMap::default(),
            capacity: capacity.max(2),
            hand: 0,
        }
    }

    pub const fn cell(&self) -> Size {
        self.cell
    }

    /// How many glyphs it holds.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// The slot of `glyph` in `style`, if it is in the cache. Marks it as
    /// used, so that the next insertions keep it.
    pub fn find(&mut self, glyph: CellChar, style: u8) -> Option<SlotId> {
        let slot = *self.index.get(&key(glyph, style))?;
        self.slots[slot as usize].used = true;
        Some(SlotId(slot))
    }

    /// Puts `glyph` in `style` in the cache, with the pixels that
    /// `rasterize` writes in its slot: a cell without ink, row after row.
    pub fn insert(
        &mut self,
        glyph: CellChar,
        style: u8,
        rasterize: impl FnOnce(&mut [P]),
    ) -> SlotId {
        let key = key(glyph, style);
        let slot = match self.index.get(&key) {
            Some(&slot) => slot as usize,
            None => self.free_slot(),
        };
        let pixels = &mut self.pixels[slot * self.slot_len..][..self.slot_len];
        pixels.fill(P::default());
        rasterize(pixels);
        self.slots[slot] = Slot {
            key,
            ink: ink(pixels, self.cell.width as usize),
            used: true,
        };
        self.index.insert(key, slot as u32);
        SlotId(slot as u32)
    }

    pub fn glyph(&self, slot: SlotId) -> Glyph<'_, P> {
        let slot = slot.0 as usize;
        Glyph {
            pixels: &self.pixels[slot * self.slot_len..][..self.slot_len],
            ink: self.slots[slot].ink,
        }
    }

    /// A slot for a new glyph: a new one while there is room, and then the
    /// first one without the mark after the clock hand.
    fn free_slot(&mut self) -> usize {
        if self.slots.len() < self.capacity {
            self.slots.push(Slot {
                key: 0,
                ink: Rect::EMPTY,
                used: false,
            });
            self.pixels
                .resize(self.pixels.len() + self.slot_len, P::default());
            return self.slots.len() - 1;
        }
        // It ends in at most two rounds: the first one removes every mark.
        loop {
            let slot = self.hand;
            self.hand = (slot + 1) % self.slots.len();
            if !mem::take(&mut self.slots[slot].used) {
                self.index.remove(&self.slots[slot].key);
                return slot;
            }
        }
    }
}

/// The key of a glyph in the index: the number of its cluster
/// ([`Grapheme::id`](meiga_core::text::Grapheme::id)); its style, from 0
/// to 3, in the next two bits; and, in the two low bits, which cell it is.
/// The number has 32 bits, so it fits in 36.
fn key(glyph: CellChar, style: u8) -> u64 {
    let (grapheme, cell) = match glyph {
        CellChar::Blank => return 0,
        CellChar::Narrow(grapheme) => (grapheme, 1),
        CellChar::WideLeft(grapheme) => (grapheme, 2),
        CellChar::WideRight(grapheme) => (grapheme, 3),
    };
    u64::from(grapheme.id()) << 4 | u64::from(style & 3) << 2 | cell
}

/// The smallest rectangle with all the pixels that have ink, in rows of
/// `width` pixels.
fn ink<P: Copy + Default + PartialEq>(pixels: &[P], width: usize) -> Rect {
    let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
    let blank = P::default();
    for (y, row) in pixels.chunks_exact(width.max(1)).enumerate() {
        if let Some(first) = row.iter().position(|&p| p != blank) {
            let last = row.iter().rposition(|&p| p != blank).unwrap_or(first);
            left = left.min(first);
            right = right.max(last + 1);
            top = top.min(y);
            bottom = y + 1;
        }
    }
    if top == usize::MAX {
        return Rect::EMPTY;
    }
    // A cell is much smaller than i32::MAX pixels.
    Rect::new(left as i32, top as i32, right as i32, bottom as i32)
}

/// The hash of the index: a multiplication, as in the Fx hash of the Rust
/// compiler. The keys are small numbers that nobody outside meiga chooses,
/// so they need neither the protection against collisions of the standard
/// hash (SipHash) nor its cost.
#[derive(Default)]
struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(u64::from(byte));
        }
    }

    fn write_u32(&mut self, value: u32) {
        self.write_u64(u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use meiga_core::text::Grapheme;

    use super::*;

    const CELL: Size = Size::new(4, 3);

    /// Rasterizes a glyph with coverage 200 at the pixel (`x`, `y`).
    fn dot(x: usize, y: usize) -> impl FnOnce(&mut [u8]) {
        move |coverage| coverage[y * CELL.width as usize + x] = 200
    }

    #[test]
    fn a_glyph_is_rasterized_once_and_found_after() {
        let mut cache = GlyphCache::<u8>::new(CELL, 8);
        let a = CellChar::Narrow('a'.into());
        assert_eq!(cache.find(a, 0), None);
        let slot = cache.insert(a, 0, |coverage| {
            assert_eq!(coverage, [0; 12]);
            coverage[5] = 255;
            coverage[11] = 7;
        });
        assert_eq!(cache.find(a, 0), Some(slot));
        let glyph = cache.glyph(slot);
        assert_eq!(glyph.pixels[5], 255);
        assert_eq!(glyph.ink, Rect::new(1, 1, 4, 3));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn a_glyph_without_ink_has_an_empty_ink_box() {
        let mut cache = GlyphCache::<u8>::new(CELL, 8);
        let slot = cache.insert(CellChar::Narrow('\u{a0}'.into()), 0, |_| {});
        assert!(cache.glyph(slot).ink.is_empty());
    }

    #[test]
    fn each_half_of_a_wide_character_has_its_slot() {
        let mut cache = GlyphCache::<u8>::new(CELL, 8);
        let left = cache.insert(CellChar::WideLeft('中'.into()), 0, dot(0, 0));
        let right = cache.insert(CellChar::WideRight('中'.into()), 0, dot(3, 2));
        assert_ne!(left, right);
        assert_eq!(cache.glyph(left).ink, Rect::new(0, 0, 1, 1));
        assert_eq!(cache.glyph(right).ink, Rect::new(3, 2, 4, 3));
        assert_eq!(cache.find(CellChar::Narrow('中'.into()), 0), None);
    }

    #[test]
    fn each_style_of_a_character_has_its_slot() {
        let mut cache = GlyphCache::<u8>::new(CELL, 8);
        let a = CellChar::Narrow('a'.into());
        let regular = cache.insert(a, 0, dot(0, 0));
        let bold = cache.insert(a, 1, dot(1, 1));
        assert_ne!(regular, bold);
        assert_eq!(cache.find(a, 0), Some(regular));
        assert_eq!(cache.find(a, 1), Some(bold));
        assert_eq!(cache.find(a, 3), None);
        assert_eq!(cache.glyph(bold).ink, Rect::new(1, 1, 2, 2));
    }

    #[test]
    fn each_cluster_has_its_slot() {
        let mut cache = GlyphCache::<u8>::new(CELL, 8);
        let letter = CellChar::Narrow('e'.into());
        let accented = CellChar::Narrow(Grapheme::new("e\u{301}"));
        let plain = cache.insert(letter, 0, dot(0, 0));
        let cluster = cache.insert(accented, 0, dot(1, 1));
        assert_ne!(plain, cluster);
        assert_eq!(cache.find(letter, 0), Some(plain));
        assert_eq!(cache.find(accented, 0), Some(cluster));
        assert_eq!(cache.glyph(cluster).ink, Rect::new(1, 1, 2, 2));
    }

    #[test]
    fn the_cache_of_colours_keeps_a_pixel_in_four_bytes() {
        let mut cache = GlyphCache::<u32>::new(CELL, 8);
        let face = CellChar::WideLeft('\u{1F600}'.into());
        let slot = cache.insert(face, 0, |pixels| {
            assert_eq!(pixels, [0; 12]);
            pixels[6] = 0x8040_0000;
        });
        assert_eq!(cache.find(face, 0), Some(slot));
        let glyph = cache.glyph(slot);
        assert_eq!(glyph.pixels[6], 0x8040_0000);
        assert_eq!(glyph.ink, Rect::new(2, 1, 3, 2));
    }

    #[test]
    fn inserting_again_reuses_the_slot() {
        let mut cache = GlyphCache::<u8>::new(CELL, 8);
        let first = cache.insert(CellChar::Narrow('x'.into()), 0, dot(0, 0));
        let again = cache.insert(CellChar::Narrow('x'.into()), 0, dot(1, 1));
        assert_eq!(first, again);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.glyph(again).ink, Rect::new(1, 1, 2, 2));
    }

    #[test]
    fn when_it_is_full_a_glyph_used_since_the_last_round_stays() {
        let mut cache = GlyphCache::<u8>::new(CELL, 3);
        for c in ['a', 'b', 'c'] {
            cache.insert(CellChar::Narrow(c.into()), 0, dot(0, 0));
        }
        // All three are marked: the first round removes the marks, and the
        // second one takes the slot of 'a'.
        cache.insert(CellChar::Narrow('d'.into()), 0, dot(0, 0));
        assert_eq!(cache.find(CellChar::Narrow('a'.into()), 0), None);
        // 'b' is used again, 'c' is not: 'e' takes the slot of 'c'.
        assert!(cache.find(CellChar::Narrow('b'.into()), 0).is_some());
        cache.insert(CellChar::Narrow('e'.into()), 0, dot(0, 0));
        assert!(cache.find(CellChar::Narrow('b'.into()), 0).is_some());
        assert_eq!(cache.find(CellChar::Narrow('c'.into()), 0), None);
        assert!(cache.find(CellChar::Narrow('d'.into()), 0).is_some());
        assert!(cache.find(CellChar::Narrow('e'.into()), 0).is_some());
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn a_reused_slot_is_cleared_first() {
        let mut cache = GlyphCache::<u8>::new(CELL, 2);
        cache.insert(CellChar::Narrow('a'.into()), 0, |coverage| {
            coverage.fill(255)
        });
        cache.insert(CellChar::Narrow('b'.into()), 0, dot(0, 0));
        let c = cache.insert(CellChar::Narrow('c'.into()), 0, |coverage| {
            assert_eq!(coverage, [0; 12]);
        });
        assert!(cache.glyph(c).ink.is_empty());
    }
}
