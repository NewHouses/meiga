//! CPU renderer of meiga.
//!
//! Composes in a framebuffer only what changed, and presents in the window
//! only the rectangles that changed. Text is drawn from caches of glyphs,
//! in grey and in colour, which DirectWrite shapes and rasterizes once; the
//! box drawing, block and Powerline characters, from a cache of the ones
//! that meiga draws itself, the first time, to fill their cells exactly.
//!
//! The `unsafe` code of the crate is in `gdi.rs`, which calls GDI, and in
//! `dwrite.rs`, which calls DirectWrite. Every block explains why it is
//! sound in a `// SAFETY:` comment. The other modules forbid it.

mod builtin;
mod canvas;
mod dwrite;
mod error;
mod gdi;
mod glyphs;
mod text;

pub use canvas::{Blending, Canvas, Ground, Shades, pixel};
pub use dwrite::{Decorations, FontSystem, Line};
pub use error::Error;
pub use gdi::{Fit, Surface, WindowDc};
pub use text::{BLENDING, Font, FontStyle};
