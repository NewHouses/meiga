//! The parts of the interface that meiga draws itself, without Windows: the
//! layouts, which say where each part goes, at the scale of the window, and
//! what is under a point; the text field, which edits a line of text; and
//! the spinner of a tab, which says when it shows and how far it turned.

pub mod explorer;
pub mod field;
pub mod menu;
pub mod settings;
pub mod spinner;
pub mod tabbar;
pub mod titlebar;
pub mod tooltip;

/// The dots per inch at a scale of 100 %, where the sizes of the parts are
/// in pixels.
const BASE_DPI: u32 = 96;

/// `pixels` at a scale of 100 %, at `dpi`: rounded, and at least one.
fn scale(pixels: u32, dpi: u32) -> u32 {
    (pixels.saturating_mul(dpi).saturating_add(BASE_DPI / 2) / BASE_DPI).max(1)
}

/// A coordinate, which a part of the window never reaches the end of.
fn coord(value: u64) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}
