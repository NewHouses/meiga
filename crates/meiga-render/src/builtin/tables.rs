//! The shapes of the characters that meiga draws itself (ADR 0053), copied
//! from Windows Terminal v1.25.3131.0, `src/renderer/atlas/BuiltinGlyphs.cpp`,
//! lines 139 to 1766: up to four shapes for each character, with
//! the corners of each one as fractions of the cell, some moved by halves of
//! the light line.
//!
//! Copyright (c) Microsoft Corporation. Licensed under the MIT license (see
//! THIRD-PARTY-NOTICES.txt).

use super::Pos::*;
use super::Shape::*;
use super::{Instruction, i};

/// U+2500 to U+259F: the box drawing characters and the block elements.
#[rustfmt::skip]
pub(super) static BOX_DRAWING: [&[Instruction]; 160] = [
    // U+2500 ─ BOX DRAWINGS LIGHT HORIZONTAL
    &[i(LightLine, P0, P1_2, P1, P1_2)],
    // U+2501 ━ BOX DRAWINGS HEAVY HORIZONTAL
    &[i(HeavyLine, P0, P1_2, P1, P1_2)],
    // U+2502 │ BOX DRAWINGS LIGHT VERTICAL
    &[i(LightLine, P1_2, P0, P1_2, P1)],
    // U+2503 ┃ BOX DRAWINGS HEAVY VERTICAL
    &[i(HeavyLine, P1_2, P0, P1_2, P1)],
    // U+2504 ┄ BOX DRAWINGS LIGHT TRIPLE DASH HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P2_9, P1_2),
        i(LightLine, P3_9, P1_2, P5_9, P1_2),
        i(LightLine, P6_9, P1_2, P8_9, P1_2),
    ],
    // U+2505 ┅ BOX DRAWINGS HEAVY TRIPLE DASH HORIZONTAL
    &[
        i(HeavyLine, P0, P1_2, P2_9, P1_2),
        i(HeavyLine, P3_9, P1_2, P5_9, P1_2),
        i(HeavyLine, P6_9, P1_2, P8_9, P1_2),
    ],
    // U+2506 ┆ BOX DRAWINGS LIGHT TRIPLE DASH VERTICAL
    &[
        i(LightLine, P1_2, P0, P1_2, P2_9),
        i(LightLine, P1_2, P3_9, P1_2, P5_9),
        i(LightLine, P1_2, P6_9, P1_2, P8_9),
    ],
    // U+2507 ┇ BOX DRAWINGS HEAVY TRIPLE DASH VERTICAL
    &[
        i(HeavyLine, P1_2, P0, P1_2, P2_9),
        i(HeavyLine, P1_2, P3_9, P1_2, P5_9),
        i(HeavyLine, P1_2, P6_9, P1_2, P8_9),
    ],
    // U+2508 ┈ BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P2_12, P1_2),
        i(LightLine, P3_12, P1_2, P5_12, P1_2),
        i(LightLine, P6_12, P1_2, P8_12, P1_2),
        i(LightLine, P9_12, P1_2, P11_12, P1_2),
    ],
    // U+2509 ┉ BOX DRAWINGS HEAVY QUADRUPLE DASH HORIZONTAL
    &[
        i(HeavyLine, P0, P1_2, P2_12, P1_2),
        i(HeavyLine, P3_12, P1_2, P5_12, P1_2),
        i(HeavyLine, P6_12, P1_2, P8_12, P1_2),
        i(HeavyLine, P9_12, P1_2, P11_12, P1_2),
    ],
    // U+250A ┊ BOX DRAWINGS LIGHT QUADRUPLE DASH VERTICAL
    &[
        i(LightLine, P1_2, P0, P1_2, P2_12),
        i(LightLine, P1_2, P3_12, P1_2, P5_12),
        i(LightLine, P1_2, P6_12, P1_2, P8_12),
        i(LightLine, P1_2, P9_12, P1_2, P11_12),
    ],
    // U+250B ┋ BOX DRAWINGS HEAVY QUADRUPLE DASH VERTICAL
    &[
        i(HeavyLine, P1_2, P0, P1_2, P2_12),
        i(HeavyLine, P1_2, P3_12, P1_2, P5_12),
        i(HeavyLine, P1_2, P6_12, P1_2, P8_12),
        i(HeavyLine, P1_2, P9_12, P1_2, P11_12),
    ],
    // U+250C ┌ BOX DRAWINGS LIGHT DOWN AND RIGHT
    &[
        i(LightLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+250D ┍ BOX DRAWINGS DOWN LIGHT AND RIGHT HEAVY
    &[
        i(HeavyLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+250E ┎ BOX DRAWINGS DOWN HEAVY AND RIGHT LIGHT
    &[
        i(LightLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+250F ┏ BOX DRAWINGS HEAVY DOWN AND RIGHT
    &[
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2510 ┐ BOX DRAWINGS LIGHT DOWN AND LEFT
    &[
        i(LightLine, P0, P1_2, P1_2Add0_5, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2511 ┑ BOX DRAWINGS DOWN LIGHT AND LEFT HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2Add0_5, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2512 ┒ BOX DRAWINGS DOWN HEAVY AND LEFT LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2Add1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2513 ┓ BOX DRAWINGS HEAVY DOWN AND LEFT
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2514 └ BOX DRAWINGS LIGHT UP AND RIGHT
    &[
        i(LightLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2515 ┕ BOX DRAWINGS UP LIGHT AND RIGHT HEAVY
    &[
        i(HeavyLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2516 ┖ BOX DRAWINGS UP HEAVY AND RIGHT LIGHT
    &[
        i(LightLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2517 ┗ BOX DRAWINGS HEAVY UP AND RIGHT
    &[
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2518 ┘ BOX DRAWINGS LIGHT UP AND LEFT
    &[
        i(LightLine, P0, P1_2, P1_2Add0_5, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2519 ┙ BOX DRAWINGS UP LIGHT AND LEFT HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2Add0_5, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+251A ┚ BOX DRAWINGS UP HEAVY AND LEFT LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2Add1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+251B ┛ BOX DRAWINGS HEAVY UP AND LEFT
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+251C ├ BOX DRAWINGS LIGHT VERTICAL AND RIGHT
    &[
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+251D ┝ BOX DRAWINGS VERTICAL LIGHT AND RIGHT HEAVY
    &[
        i(HeavyLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+251E ┞ BOX DRAWINGS UP HEAVY AND RIGHT DOWN LIGHT
    &[
        i(LightLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+251F ┟ BOX DRAWINGS DOWN HEAVY AND RIGHT UP LIGHT
    &[
        i(LightLine, P1_2Sub1, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2520 ┠ BOX DRAWINGS VERTICAL HEAVY AND RIGHT LIGHT
    &[
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+2521 ┡ BOX DRAWINGS DOWN LIGHT AND RIGHT UP HEAVY
    &[
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2522 ┢ BOX DRAWINGS UP LIGHT AND RIGHT DOWN HEAVY
    &[
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2523 ┣ BOX DRAWINGS HEAVY VERTICAL AND RIGHT
    &[
        i(HeavyLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+2524 ┤ BOX DRAWINGS LIGHT VERTICAL AND LEFT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+2525 ┥ BOX DRAWINGS VERTICAL LIGHT AND LEFT HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+2526 ┦ BOX DRAWINGS UP HEAVY AND LEFT DOWN LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2Add1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2527 ┧ BOX DRAWINGS DOWN HEAVY AND LEFT UP LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2Add1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2528 ┨ BOX DRAWINGS VERTICAL HEAVY AND LEFT LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+2529 ┩ BOX DRAWINGS DOWN LIGHT AND LEFT UP HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+252A ┪ BOX DRAWINGS UP LIGHT AND LEFT DOWN HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+252B ┫ BOX DRAWINGS HEAVY VERTICAL AND LEFT
    &[
        i(HeavyLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+252C ┬ BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+252D ┭ BOX DRAWINGS LEFT HEAVY AND RIGHT DOWN LIGHT
    &[
        i(HeavyLine, P0, P1_2, P1_2Add0_5, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+252E ┮ BOX DRAWINGS RIGHT HEAVY AND LEFT DOWN LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+252F ┯ BOX DRAWINGS DOWN LIGHT AND HORIZONTAL HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2530 ┰ BOX DRAWINGS DOWN HEAVY AND HORIZONTAL LIGHT
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2531 ┱ BOX DRAWINGS RIGHT LIGHT AND LEFT DOWN HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2532 ┲ BOX DRAWINGS LEFT LIGHT AND RIGHT DOWN HEAVY
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2533 ┳ BOX DRAWINGS HEAVY DOWN AND HORIZONTAL
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2534 ┴ BOX DRAWINGS LIGHT UP AND HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2535 ┵ BOX DRAWINGS LEFT HEAVY AND RIGHT UP LIGHT
    &[
        i(HeavyLine, P0, P1_2, P1_2Add0_5, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2536 ┶ BOX DRAWINGS RIGHT HEAVY AND LEFT UP LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2Sub0_5, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2537 ┷ BOX DRAWINGS UP LIGHT AND HORIZONTAL HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2538 ┸ BOX DRAWINGS UP HEAVY AND HORIZONTAL LIGHT
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+2539 ┹ BOX DRAWINGS RIGHT LIGHT AND LEFT UP HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+253A ┺ BOX DRAWINGS LEFT LIGHT AND RIGHT UP HEAVY
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+253B ┻ BOX DRAWINGS HEAVY UP AND HORIZONTAL
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
    ],
    // U+253C ┼ BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+253D ┽ BOX DRAWINGS LEFT HEAVY AND RIGHT VERTICAL LIGHT
    &[
        i(HeavyLine, P0, P1_2, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+253E ┾ BOX DRAWINGS RIGHT HEAVY AND LEFT VERTICAL LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+253F ┿ BOX DRAWINGS VERTICAL LIGHT AND HORIZONTAL HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+2540 ╀ BOX DRAWINGS UP HEAVY AND DOWN HORIZONTAL LIGHT
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2541 ╁ BOX DRAWINGS DOWN HEAVY AND UP HORIZONTAL LIGHT
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2542 ╂ BOX DRAWINGS VERTICAL HEAVY AND HORIZONTAL LIGHT
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+2543 ╃ BOX DRAWINGS LEFT UP HEAVY AND RIGHT DOWN LIGHT
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2544 ╄ BOX DRAWINGS RIGHT UP HEAVY AND LEFT DOWN LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2545 ╅ BOX DRAWINGS LEFT DOWN HEAVY AND RIGHT UP LIGHT
    &[
        i(HeavyLine, P0, P1_2, P1_2Add1, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2546 ╆ BOX DRAWINGS RIGHT DOWN HEAVY AND LEFT UP LIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2Sub1, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2547 ╇ BOX DRAWINGS DOWN LIGHT AND UP HORIZONTAL HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2548 ╈ BOX DRAWINGS UP LIGHT AND DOWN HORIZONTAL HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2549 ╉ BOX DRAWINGS RIGHT LIGHT AND LEFT VERTICAL HEAVY
    &[
        i(HeavyLine, P0, P1_2, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+254A ╊ BOX DRAWINGS LEFT LIGHT AND RIGHT VERTICAL HEAVY
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+254B ╋ BOX DRAWINGS HEAVY VERTICAL AND HORIZONTAL
    &[
        i(HeavyLine, P0, P1_2, P1, P1_2),
        i(HeavyLine, P1_2, P0, P1_2, P1),
    ],
    // U+254C ╌ BOX DRAWINGS LIGHT DOUBLE DASH HORIZONTAL
    &[
        i(LightLine, P0, P1_2, P2_6, P1_2),
        i(LightLine, P3_6, P1_2, P5_6, P1_2),
    ],
    // U+254D ╍ BOX DRAWINGS HEAVY DOUBLE DASH HORIZONTAL
    &[
        i(HeavyLine, P0, P1_2, P2_6, P1_2),
        i(HeavyLine, P3_6, P1_2, P5_6, P1_2),
    ],
    // U+254E ╎ BOX DRAWINGS LIGHT DOUBLE DASH VERTICAL
    &[
        i(LightLine, P1_2, P0, P1_2, P2_6),
        i(LightLine, P1_2, P3_6, P1_2, P5_6),
    ],
    // U+254F ╏ BOX DRAWINGS HEAVY DOUBLE DASH VERTICAL
    &[
        i(HeavyLine, P1_2, P0, P1_2, P2_6),
        i(HeavyLine, P1_2, P3_6, P1_2, P5_6),
    ],
    // U+2550 ═ BOX DRAWINGS DOUBLE HORIZONTAL
    &[
        i(LightLine, P0, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1, P1_2Add1),
    ],
    // U+2551 ║ BOX DRAWINGS DOUBLE VERTICAL
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1),
    ],
    // U+2552 ╒ BOX DRAWINGS DOWN SINGLE AND RIGHT DOUBLE
    &[
        i(LightLine, P1_2Sub0_5, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P1_2Sub0_5, P1_2Add1, P1, P1_2Add1),
        i(LightLine, P1_2, P1_2Sub1, P1_2, P1),
    ],
    // U+2553 ╓ BOX DRAWINGS DOWN DOUBLE AND RIGHT SINGLE
    &[
        i(LightLine, P1_2Sub1, P1_2Sub0_5, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P1_2Sub0_5, P1_2Add1, P1),
        i(LightLine, P1_2Sub1, P1_2, P1, P1_2),
    ],
    // U+2554 ╔ BOX DRAWINGS DOUBLE DOWN AND RIGHT
    &[
        i(EmptyRect, P1_2Sub1, P1_2Sub1, Max, Max),
        i(EmptyRect, P1_2Add1, P1_2Add1, Max, Max),
    ],
    // U+2555 ╕ BOX DRAWINGS DOWN SINGLE AND LEFT DOUBLE
    &[
        i(LightLine, P0, P1_2Sub1, P1_2Add0_5, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1_2Add0_5, P1_2Add1),
        i(LightLine, P1_2, P1_2Sub1, P1_2, P1),
    ],
    // U+2556 ╖ BOX DRAWINGS DOWN DOUBLE AND LEFT SINGLE
    &[
        i(LightLine, P1_2Sub1, P1_2Sub0_5, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P1_2Sub0_5, P1_2Add1, P1),
        i(LightLine, P0, P1_2, P1_2Add1, P1_2),
    ],
    // U+2557 ╗ BOX DRAWINGS DOUBLE DOWN AND LEFT
    &[
        i(EmptyRect, Min, P1_2Sub1, P1_2Add1, Max),
        i(EmptyRect, Min, P1_2Add1, P1_2Sub1, Max),
    ],
    // U+2558 ╘ BOX DRAWINGS UP SINGLE AND RIGHT DOUBLE
    &[
        i(LightLine, P1_2Sub0_5, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P1_2Sub0_5, P1_2Add1, P1, P1_2Add1),
        i(LightLine, P1_2, P0, P1_2, P1_2Add1),
    ],
    // U+2559 ╙ BOX DRAWINGS UP DOUBLE AND RIGHT SINGLE
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1_2Add0_5),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1_2Add0_5),
        i(LightLine, P1_2Sub1, P1_2, P1, P1_2),
    ],
    // U+255A ╚ BOX DRAWINGS DOUBLE UP AND RIGHT
    &[
        i(EmptyRect, P1_2Sub1, Min, Max, P1_2Add1),
        i(EmptyRect, P1_2Add1, Min, Max, P1_2Sub1),
    ],
    // U+255B ╛ BOX DRAWINGS UP SINGLE AND LEFT DOUBLE
    &[
        i(LightLine, P0, P1_2Sub1, P1_2Add0_5, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1_2Add0_5, P1_2Add1),
        i(LightLine, P1_2, P0, P1_2, P1_2Add1),
    ],
    // U+255C ╜ BOX DRAWINGS UP DOUBLE AND LEFT SINGLE
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1_2Add0_5),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1_2Add0_5),
        i(LightLine, P0, P1_2, P1_2Add1, P1_2),
    ],
    // U+255D ╝ BOX DRAWINGS DOUBLE UP AND LEFT
    &[
        i(EmptyRect, Min, Min, P1_2Add1, P1_2Add1),
        i(EmptyRect, Min, Min, P1_2Sub1, P1_2Sub1),
    ],
    // U+255E ╞ BOX DRAWINGS VERTICAL SINGLE AND RIGHT DOUBLE
    &[
        i(LightLine, P1_2, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P1_2, P1_2Add1, P1, P1_2Add1),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+255F ╟ BOX DRAWINGS VERTICAL DOUBLE AND RIGHT SINGLE
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1),
        i(LightLine, P1_2Add1, P1_2, P1, P1_2),
    ],
    // U+2560 ╠ BOX DRAWINGS DOUBLE VERTICAL AND RIGHT
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1),
        i(EmptyRect, P1_2Add1, Min, Max, P1_2Sub1),
        i(EmptyRect, P1_2Add1, P1_2Add1, Max, Max),
    ],
    // U+2561 ╡ BOX DRAWINGS VERTICAL SINGLE AND LEFT DOUBLE
    &[
        i(LightLine, P0, P1_2Sub1, P1_2, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1_2, P1_2Add1),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+2562 ╢ BOX DRAWINGS VERTICAL DOUBLE AND LEFT SINGLE
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1),
        i(LightLine, P0, P1_2, P1_2Sub1, P1_2),
    ],
    // U+2563 ╣ BOX DRAWINGS DOUBLE VERTICAL AND LEFT
    &[
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1),
        i(EmptyRect, Min, Min, P1_2Sub1, P1_2Sub1),
        i(EmptyRect, Min, P1_2Add1, P1_2Sub1, Max),
    ],
    // U+2564 ╤ BOX DRAWINGS DOWN SINGLE AND HORIZONTAL DOUBLE
    &[
        i(LightLine, P0, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1, P1_2Add1),
        i(LightLine, P1_2, P1_2Add1, P1_2, P1),
    ],
    // U+2565 ╥ BOX DRAWINGS DOWN DOUBLE AND HORIZONTAL SINGLE
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2Sub1, P1_2, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P1_2, P1_2Add1, P1),
    ],
    // U+2566 ╦ BOX DRAWINGS DOUBLE DOWN AND HORIZONTAL
    &[
        i(LightLine, P0, P1_2Sub1, P1, P1_2Sub1),
        i(EmptyRect, Min, P1_2Add1, P1_2Sub1, Max),
        i(EmptyRect, P1_2Add1, P1_2Add1, Max, Max),
    ],
    // U+2567 ╧ BOX DRAWINGS UP SINGLE AND HORIZONTAL DOUBLE
    &[
        i(LightLine, P0, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1, P1_2Add1),
        i(LightLine, P1_2, P0, P1_2, P1_2Sub1),
    ],
    // U+2568 ╨ BOX DRAWINGS UP DOUBLE AND HORIZONTAL SINGLE
    &[
        i(LightLine, P0, P1_2, P1, P1_2),
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1_2),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1_2),
    ],
    // U+2569 ╩ BOX DRAWINGS DOUBLE UP AND HORIZONTAL
    &[
        i(LightLine, P0, P1_2Add1, P1, P1_2Add1),
        i(EmptyRect, Min, Min, P1_2Sub1, P1_2Sub1),
        i(EmptyRect, P1_2Add1, Min, Max, P1_2Sub1),
    ],
    // U+256A ╪ BOX DRAWINGS VERTICAL SINGLE AND HORIZONTAL DOUBLE
    &[
        i(LightLine, P0, P1_2Sub1, P1, P1_2Sub1),
        i(LightLine, P0, P1_2Add1, P1, P1_2Add1),
        i(LightLine, P1_2, P0, P1_2, P1),
    ],
    // U+256B ╫ BOX DRAWINGS VERTICAL DOUBLE AND HORIZONTAL SINGLE
    &[
        i(LightLine, P1_2Sub1, P0, P1_2Sub1, P1),
        i(LightLine, P1_2Add1, P0, P1_2Add1, P1),
        i(LightLine, P0, P1_2, P1, P1_2),
    ],
    // U+256C ╬ BOX DRAWINGS DOUBLE VERTICAL AND HORIZONTAL
    &[
        i(EmptyRect, Min, Min, P1_2Sub1, P1_2Sub1),
        i(EmptyRect, P1_2Add1, Min, Max, P1_2Sub1),
        i(EmptyRect, Min, P1_2Add1, P1_2Sub1, Max),
        i(EmptyRect, P1_2Add1, P1_2Add1, Max, Max),
    ],
    // U+256D ╭ BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
    &[i(RoundRect, P1_2, P1_2, Max, Max)],
    // U+256E ╮ BOX DRAWINGS LIGHT ARC DOWN AND LEFT
    &[i(RoundRect, Min, P1_2, P1_2, Max)],
    // U+256F ╯ BOX DRAWINGS LIGHT ARC UP AND LEFT
    &[i(RoundRect, Min, Min, P1_2, P1_2)],
    // U+2570 ╰ BOX DRAWINGS LIGHT ARC UP AND RIGHT
    &[i(RoundRect, P1_2, Min, Max, P1_2)],
    // U+2571 ╱ BOX DRAWINGS LIGHT DIAGONAL UPPER RIGHT TO LOWER LEFT
    &[i(LightLine, P0, P1, P1, P0)],
    // U+2572 ╲ BOX DRAWINGS LIGHT DIAGONAL UPPER LEFT TO LOWER RIGHT
    &[i(LightLine, P0, P0, P1, P1)],
    // U+2573 ╳ BOX DRAWINGS LIGHT DIAGONAL CROSS
    &[
        i(LightLine, P0, P1, P1, P0),
        i(LightLine, P0, P0, P1, P1),
    ],
    // U+2574 ╴ BOX DRAWINGS LIGHT LEFT
    &[i(LightLine, P0, P1_2, P1_2, P1_2)],
    // U+2575 ╵ BOX DRAWINGS LIGHT UP
    &[i(LightLine, P1_2, P0, P1_2, P1_2)],
    // U+2576 ╶ BOX DRAWINGS LIGHT RIGHT
    &[i(LightLine, P1_2, P1_2, P1, P1_2)],
    // U+2577 ╷ BOX DRAWINGS LIGHT DOWN
    &[i(LightLine, P1_2, P1_2, P1_2, P1)],
    // U+2578 ╸ BOX DRAWINGS HEAVY LEFT
    &[i(HeavyLine, P0, P1_2, P1_2, P1_2)],
    // U+2579 ╹ BOX DRAWINGS HEAVY UP
    &[i(HeavyLine, P1_2, P0, P1_2, P1_2)],
    // U+257A ╺ BOX DRAWINGS HEAVY RIGHT
    &[i(HeavyLine, P1_2, P1_2, P1, P1_2)],
    // U+257B ╻ BOX DRAWINGS HEAVY DOWN
    &[i(HeavyLine, P1_2, P1_2, P1_2, P1)],
    // U+257C ╼ BOX DRAWINGS LIGHT LEFT AND HEAVY RIGHT
    &[
        i(LightLine, P0, P1_2, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1, P1_2),
    ],
    // U+257D ╽ BOX DRAWINGS LIGHT UP AND HEAVY DOWN
    &[
        i(LightLine, P1_2, P0, P1_2, P1_2),
        i(HeavyLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+257E ╾ BOX DRAWINGS HEAVY LEFT AND LIGHT RIGHT
    &[
        i(HeavyLine, P0, P1_2, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1, P1_2),
    ],
    // U+257F ╿ BOX DRAWINGS HEAVY UP AND LIGHT DOWN
    &[
        i(HeavyLine, P1_2, P0, P1_2, P1_2),
        i(LightLine, P1_2, P1_2, P1_2, P1),
    ],
    // U+2580 ▀ UPPER HALF BLOCK
    &[i(Filled100, P0, P0, P1, P1_2)],
    // U+2581 ▁ LOWER ONE EIGHTH BLOCK
    &[i(Filled100, P0, P7_8, P1, P1)],
    // U+2582 ▂ LOWER ONE QUARTER BLOCK
    &[i(Filled100, P0, P3_4, P1, P1)],
    // U+2583 ▃ LOWER THREE EIGHTHS BLOCK
    &[i(Filled100, P0, P5_8, P1, P1)],
    // U+2584 ▄ LOWER HALF BLOCK
    &[i(Filled100, P0, P1_2, P1, P1)],
    // U+2585 ▅ LOWER FIVE EIGHTHS BLOCK
    &[i(Filled100, P0, P3_8, P1, P1)],
    // U+2586 ▆ LOWER THREE QUARTERS BLOCK
    &[i(Filled100, P0, P1_4, P1, P1)],
    // U+2587 ▇ LOWER SEVEN EIGHTHS BLOCK
    &[i(Filled100, P0, P1_8, P1, P1)],
    // U+2588 █ FULL BLOCK
    &[i(Filled100, P0, P0, P1, P1)],
    // U+2589 ▉ LEFT SEVEN EIGHTHS BLOCK
    &[i(Filled100, P0, P0, P7_8, P1)],
    // U+258A ▊ LEFT THREE QUARTERS BLOCK
    &[i(Filled100, P0, P0, P3_4, P1)],
    // U+258B ▋ LEFT FIVE EIGHTHS BLOCK
    &[i(Filled100, P0, P0, P5_8, P1)],
    // U+258C ▌ LEFT HALF BLOCK
    &[i(Filled100, P0, P0, P1_2, P1)],
    // U+258D ▍ LEFT THREE EIGHTHS BLOCK
    &[i(Filled100, P0, P0, P3_8, P1)],
    // U+258E ▎ LEFT ONE QUARTER BLOCK
    &[i(Filled100, P0, P0, P1_4, P1)],
    // U+258F ▏ LEFT ONE EIGHTH BLOCK
    &[i(Filled100, P0, P0, P1_8, P1)],
    // U+2590 ▐ RIGHT HALF BLOCK
    &[i(Filled100, P1_2, P0, P1, P1)],
    // U+2591 ░ LIGHT SHADE
    &[i(Filled25, P0, P0, P1, P1)],
    // U+2592 ▒ MEDIUM SHADE
    &[i(Filled50, P0, P0, P1, P1)],
    // U+2593 ▓ DARK SHADE
    &[i(Filled75, P0, P0, P1, P1)],
    // U+2594 ▔ UPPER ONE EIGHTH BLOCK
    &[i(Filled100, P0, P0, P1, P1_8)],
    // U+2595 ▕ RIGHT ONE EIGHTH BLOCK
    &[i(Filled100, P7_8, P0, P1, P1)],
    // U+2596 ▖ QUADRANT LOWER LEFT
    &[i(Filled100, P0, P1_2, P1_2, P1)],
    // U+2597 ▗ QUADRANT LOWER RIGHT
    &[i(Filled100, P1_2, P1_2, P1, P1)],
    // U+2598 ▘ QUADRANT UPPER LEFT
    &[i(Filled100, P0, P0, P1_2, P1_2)],
    // U+2599 ▙ QUADRANT UPPER LEFT AND LOWER LEFT AND LOWER RIGHT
    &[
        i(Filled100, P0, P0, P1_2, P1),
        i(Filled100, P1_2, P1_2, P1, P1),
    ],
    // U+259A ▚ QUADRANT UPPER LEFT AND LOWER RIGHT
    &[
        i(Filled100, P0, P0, P1_2, P1_2),
        i(Filled100, P1_2, P1_2, P1, P1),
    ],
    // U+259B ▛ QUADRANT UPPER LEFT AND UPPER RIGHT AND LOWER LEFT
    &[
        i(Filled100, P0, P0, P1_2, P1),
        i(Filled100, P1_2, P0, P1, P1_2),
    ],
    // U+259C ▜ QUADRANT UPPER LEFT AND UPPER RIGHT AND LOWER RIGHT
    &[
        i(Filled100, P0, P0, P1_2, P1_2),
        i(Filled100, P1_2, P0, P1, P1),
    ],
    // U+259D ▝ QUADRANT UPPER RIGHT
    &[i(Filled100, P1_2, P0, P1, P1_2)],
    // U+259E ▞ QUADRANT UPPER RIGHT AND LOWER LEFT
    &[
        i(Filled100, P0, P1_2, P1_2, P1),
        i(Filled100, P1_2, P0, P1, P1_2),
    ],
    // U+259F ▟ QUADRANT UPPER RIGHT AND LOWER LEFT AND LOWER RIGHT
    &[
        i(Filled100, P0, P1_2, P1_2, P1),
        i(Filled100, P1_2, P0, P1, P1),
    ],
];

/// U+E0B0 to U+E0BF: the separators of Powerline.
#[rustfmt::skip]
pub(super) static POWERLINE: [&[Instruction]; 16] = [
    // U+E0B0 Right triangle solid
    &[
        i(FilledPath, P0, P0, P1, P1_2),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+E0B1 Right triangle line
    &[
        i(LinePath, P0, P0, P1Sub0_5, P1_2),
        i(LinePath, P0, P1, Min, Min),
    ],
    // U+E0B2 Left triangle solid
    &[
        i(FilledPath, P1, P0, P0, P1_2),
        i(FilledPath, P1, P1, Min, Min),
    ],
    // U+E0B3 Left triangle line
    &[
        i(LinePath, P1, P0, P0Add0_5, P1_2),
        i(LinePath, P1, P1, Min, Min),
    ],
    // U+E0B4 Right semi-circle solid
    &[i(FilledEllipse, P0, P1_2, P1, P1_2)],
    // U+E0B5 Right semi-circle line
    &[i(EmptyEllipse, P0, P1_2, P1Sub0_5, P1_2Sub0_5)],
    // U+E0B6 Left semi-circle solid
    &[i(FilledEllipse, P1, P1_2, P1, P1_2)],
    // U+E0B7 Left semi-circle line
    &[i(EmptyEllipse, P1, P1_2, P1Sub0_5, P1_2Sub0_5)],
    // U+E0B8 Lower left triangle
    &[
        i(FilledPath, P0, P0, P0, P1),
        i(FilledPath, P1, P1, Min, Min),
    ],
    // U+E0B9 Backslash separator
    &[i(LightLine, P0, P0, P1, P1)],
    // U+E0BA Lower right triangle
    &[
        i(FilledPath, P0, P1, P1, P1),
        i(FilledPath, P1, P0, Min, Min),
    ],
    // U+E0BB Forward slash separator
    &[i(LightLine, P0, P1, P1, P0)],
    // U+E0BC Upper left triangle
    &[
        i(FilledPath, P0, P1, P0, P0),
        i(FilledPath, P1, P0, Min, Min),
    ],
    // U+E0BD Forward slash separator
    &[i(LightLine, P0, P1, P1, P0)],
    // U+E0BE Upper right triangle
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, Min, Min),
    ],
    // U+E0BF Backslash separator
    &[i(LightLine, P0, P0, P1, P1)],
];

/// U+1FB00 to U+1FB94: the sextants, the wedges and the eighths of the legacy computing symbols.
#[rustfmt::skip]
pub(super) static LEGACY_COMPUTING: [&[Instruction]; 149] = [
    // U+1FB00 '🬀' BLOCK SEXTANT-1
    &[i(Filled100, P0, P0, P1_2, P3_9)],
    // U+1FB01 '🬁' BLOCK SEXTANT-2
    &[i(Filled100, P1_2, P0, P1, P3_9)],
    // U+1FB02 '🬂' BLOCK SEXTANT-12
    &[
        i(Filled100, P0, P0, P1, P3_9), // Top Horizontal 1/3
    ],
    // U+1FB03 '🬃' BLOCK SEXTANT-3
    &[i(Filled100, P0, P3_9, P1_2, P6_9)],
    // U+1FB04 '🬄' BLOCK SEXTANT-13
    &[
        i(Filled100, P0, P0, P1_2, P6_9), // Top Left Vertical 2/3
    ],
    // U+1FB05 '🬅' BLOCK SEXTANT-23
    &[
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P0, P3_9, P1_2, P6_9),
    ],
    // U+1FB06 '🬆' BLOCK SEXTANT-123
    &[
        i(Filled100, P0, P0, P1_2, P6_9), // Top Left Vertical 2/3
        i(Filled100, P1_2, P0, P1, P3_9),
    ],
    // U+1FB07 '🬇' BLOCK SEXTANT-4
    &[i(Filled100, P1_2, P3_9, P1, P6_9)],
    // U+1FB08 '🬈' BLOCK SEXTANT-14
    &[
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P1_2, P3_9, P1, P6_9),
    ],
    // U+1FB09 '🬉' BLOCK SEXTANT-24
    &[
        i(Filled100, P1_2, P0, P1, P6_9), // Top Right Vertical 2/3
    ],
    // U+1FB0A '🬊' BLOCK SEXTANT-124
    &[
        i(Filled100, P1_2, P0, P1, P6_9), // Top Right Vertical 2/3
        i(Filled100, P0, P0, P1_2, P3_9),
    ],
    // U+1FB0B '🬋' BLOCK SEXTANT-34
    &[
        i(Filled100, P0, P3_9, P1, P6_9), // Middle Horizontal 1/3
    ],
    // U+1FB0C '🬌' BLOCK SEXTANT-134
    &[
        i(Filled100, P0, P0, P1_2, P6_9), // Top Left Vertical 2/3
        i(Filled100, P1_2, P3_9, P1, P6_9),
    ],
    // U+1FB0D '🬍' BLOCK SEXTANT-234
    &[
        i(Filled100, P1_2, P0, P1, P6_9), // Top Right Vertical 2/3
        i(Filled100, P0, P3_9, P1_2, P6_9),
    ],
    // U+1FB0E '🬎' BLOCK SEXTANT-1234
    &[
        i(Filled100, P0, P0, P1, P6_9), // Top 2/3
    ],
    // U+1FB0F '🬏' BLOCK SEXTANT-5
    &[i(Filled100, P0, P6_9, P1_2, P1)],
    // U+1FB10 '🬐' BLOCK SEXTANT-15
    &[
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB11 '🬑' BLOCK SEXTANT-25
    &[
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB12 '🬒' BLOCK SEXTANT-125
    &[
        i(Filled100, P0, P0, P1, P3_9), // Top Horizontal 1/3
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB13 '🬓' BLOCK SEXTANT-35
    &[
        i(Filled100, P0, P3_9, P1_2, P1), // Bottom Left Vertical 2/3
    ],
    // U+1FB14 '🬔' BLOCK SEXTANT-235
    &[
        i(Filled100, P0, P3_9, P1_2, P1), // Bottom Left Vertical 2/3
        i(Filled100, P1_2, P0, P1, P3_9),
    ],
    // U+1FB15 '🬕' BLOCK SEXTANT-1235
    &[
        i(Filled100, P0, P0, P1_2, P1), // Left Half
        i(Filled100, P1_2, P0, P1, P3_9),
    ],
    // U+1FB16 '🬖' BLOCK SEXTANT-45
    &[
        i(Filled100, P1_2, P3_9, P1, P6_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB17 '🬗' BLOCK SEXTANT-145
    &[
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P1_2, P3_9, P1, P6_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB18 '🬘' BLOCK SEXTANT-245
    &[
        i(Filled100, P1_2, P0, P1, P6_9), // Top Right Vertical 2/3
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB19 '🬙' BLOCK SEXTANT-1245
    &[
        i(Filled100, P1_2, P0, P1, P6_9), // Top Right Vertical 2/3
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB1A '🬚' BLOCK SEXTANT-345
    &[
        i(Filled100, P0, P3_9, P1_2, P1), // Bottom Left Vertical 2/3
        i(Filled100, P1_2, P3_9, P1, P6_9),
    ],
    // U+1FB1B '🬛' BLOCK SEXTANT-1345
    &[
        i(Filled100, P0, P0, P1_2, P1), // Left Half
        i(Filled100, P1_2, P3_9, P1, P6_9),
    ],
    // U+1FB1C '🬜' BLOCK SEXTANT-2345
    &[
        i(Filled100, P1_2, P0, P1, P6_9), // Top Right Vertical 2/3
        i(Filled100, P0, P3_9, P1_2, P1), // Bottom Left Vertical 2/3
    ],
    // U+1FB1D '🬝' BLOCK SEXTANT-12345
    &[
        i(Filled100, P0, P0, P1, P6_9), // Top 2/3
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB1E '🬞' BLOCK SEXTANT-6
    &[i(Filled100, P1_2, P6_9, P1, P1)],
    // U+1FB1F '🬟' BLOCK SEXTANT-16
    &[
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB20 '🬠' BLOCK SEXTANT-26
    &[
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB21 '🬡' BLOCK SEXTANT-126
    &[
        i(Filled100, P0, P0, P1, P3_9), // Top Horizontal 1/3
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB22 '🬢' BLOCK SEXTANT-36
    &[
        i(Filled100, P0, P3_9, P1_2, P6_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB23 '🬣' BLOCK SEXTANT-136
    &[
        i(Filled100, P0, P0, P1_2, P6_9), // Top Left Vertical 2/3
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB24 '🬤' BLOCK SEXTANT-236
    &[
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P0, P3_9, P1_2, P6_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB25 '🬥' BLOCK SEXTANT-1236
    &[
        i(Filled100, P0, P0, P1_2, P6_9), // Top Left Vertical 2/3
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB26 '🬦' BLOCK SEXTANT-46
    &[
        i(Filled100, P1_2, P3_9, P1, P1), // Bottom Right Vertical 2/3
    ],
    // U+1FB27 '🬧' BLOCK SEXTANT-146
    &[
        i(Filled100, P1_2, P3_9, P1, P1), // Bottom Right Vertical 2/3
        i(Filled100, P0, P0, P1_2, P3_9),
    ],
    // U+1FB28 '🬨' BLOCK SEXTANT-1246
    &[
        i(Filled100, P1_2, P0, P1, P1), // Right Half
        i(Filled100, P0, P0, P1_2, P3_9),
    ],
    // U+1FB29 '🬩' BLOCK SEXTANT-346
    &[
        i(Filled100, P1_2, P3_9, P1, P1), // Bottom Right Vertical 2/3
        i(Filled100, P0, P3_9, P1_2, P6_9),
    ],
    // U+1FB2A '🬪' BLOCK SEXTANT-1346
    &[
        i(Filled100, P0, P0, P1_2, P6_9), // Top Left Vertical 2/3
        i(Filled100, P1_2, P3_9, P1, P1), // Bottom Right Vertical 2/3
    ],
    // U+1FB2B '🬫' BLOCK SEXTANT-2346
    &[
        i(Filled100, P1_2, P0, P1, P1), // Right Half
        i(Filled100, P0, P3_9, P1_2, P6_9),
    ],
    // U+1FB2C '🬬' BLOCK SEXTANT-12346
    &[
        i(Filled100, P0, P0, P1, P6_9), // Top 2/3
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB2D '🬭' BLOCK SEXTANT-56
    &[
        i(Filled100, P0, P6_9, P1, P1), // Bottom Horizontal 1/3
    ],
    // U+1FB2E '🬮' BLOCK SEXTANT-156
    &[
        i(Filled100, P0, P6_9, P1, P1), // Bottom Horizontal 1/3
        i(Filled100, P0, P0, P1_2, P3_9),
    ],
    // U+1FB2F '🬯' BLOCK SEXTANT-256
    &[
        i(Filled100, P0, P6_9, P1, P1), // Bottom Horizontal 1/3
        i(Filled100, P1_2, P0, P1, P3_9),
    ],
    // U+1FB30 '🬰' BLOCK SEXTANT-1256
    &[
        i(Filled100, P0, P0, P1, P3_9), // Top Horizontal 1/3
        i(Filled100, P0, P6_9, P1, P1), // Bottom Horizontal 1/3
    ],
    // U+1FB31 '🬱' BLOCK SEXTANT-356
    &[
        i(Filled100, P0, P3_9, P1_2, P1), // Bottom Left Vertical 2/3
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB32 '🬲' BLOCK SEXTANT-1356
    &[
        i(Filled100, P0, P0, P1_2, P1), // Left Half
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB33 '🬳' BLOCK SEXTANT-2356
    &[
        i(Filled100, P0, P3_9, P1_2, P1), // Bottom Left Vertical 2/3
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB34 '🬴' BLOCK SEXTANT-12356
    &[
        i(Filled100, P0, P0, P1_2, P1), // Left Half
        i(Filled100, P1_2, P0, P1, P3_9),
        i(Filled100, P1_2, P6_9, P1, P1),
    ],
    // U+1FB35 '🬵' BLOCK SEXTANT-456
    &[
        i(Filled100, P1_2, P3_9, P1, P1), // Bottom Right Vertical 2/3
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB36 '🬶' BLOCK SEXTANT-1456
    &[
        i(Filled100, P1_2, P3_9, P1, P1), // Bottom Right Vertical 2/3
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB37 '🬷' BLOCK SEXTANT-2456
    &[
        i(Filled100, P1_2, P0, P1, P1), // Right Half
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB38 '🬸' BLOCK SEXTANT-12456
    &[
        i(Filled100, P1_2, P0, P1, P1), // Right Half
        i(Filled100, P0, P0, P1_2, P3_9),
        i(Filled100, P0, P6_9, P1_2, P1),
    ],
    // U+1FB39 '🬹' BLOCK SEXTANT-3456
    &[
        i(Filled100, P0, P3_9, P1, P1), // Bottom 2/3
    ],
    // U+1FB3A '🬺' BLOCK SEXTANT-13456
    &[
        i(Filled100, P0, P3_9, P1, P1), // Bottom 2/3
        i(Filled100, P0, P0, P1_2, P3_9),
    ],
    // U+1FB3B '🬻' BLOCK SEXTANT-23456
    &[
        i(Filled100, P0, P3_9, P1, P1), // Bottom 2/3
        i(Filled100, P1_2, P0, P1, P3_9),
    ],
    // U+1FB3C '🬼' LOWER LEFT BLOCK DIAGONAL LOWER MIDDLE LEFT TO LOWER CENTRE
    &[
        i(FilledPath, P0, P6_9, P1_2, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB3D '🬽' LOWER LEFT BLOCK DIAGONAL LOWER MIDDLE LEFT TO LOWER RIGHT
    &[
        i(FilledPath, P0, P6_9, P1, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB3E '🬾' LOWER LEFT BLOCK DIAGONAL UPPER MIDDLE LEFT TO LOWER CENTRE
    &[
        i(FilledPath, P0, P3_9, P1_2, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB3F '🬿' LOWER LEFT BLOCK DIAGONAL UPPER MIDDLE LEFT TO LOWER RIGHT
    &[
        i(FilledPath, P0, P3_9, P1, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB40 '🭀' LOWER LEFT BLOCK DIAGONAL UPPER LEFT TO LOWER CENTRE
    &[
        i(FilledPath, P0, P0, P1_2, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB41 '🭁' LOWER RIGHT BLOCK DIAGONAL UPPER MIDDLE LEFT TO UPPER CENTRE
    &[
        i(FilledPath, P1_2, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P1),
        i(FilledPath, P0, P3_9, Min, Min),
    ],
    // U+1FB42 '🭂' LOWER RIGHT BLOCK DIAGONAL UPPER MIDDLE LEFT TO UPPER RIGHT
    &[
        i(FilledPath, P1, P0, P1, P1),
        i(FilledPath, P0, P1, P0, P3_9),
    ],
    // U+1FB43 '🭃' LOWER RIGHT BLOCK DIAGONAL LOWER MIDDLE LEFT TO UPPER CENTRE
    &[
        i(FilledPath, P1_2, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P1),
        i(FilledPath, P0, P6_9, Min, Min),
    ],
    // U+1FB44 '🭄' LOWER RIGHT BLOCK DIAGONAL LOWER MIDDLE LEFT TO UPPER RIGHT
    &[
        i(FilledPath, P1, P0, P1, P1),
        i(FilledPath, P0, P1, P0, P6_9),
    ],
    // U+1FB45 '🭅' LOWER RIGHT BLOCK DIAGONAL LOWER LEFT TO UPPER CENTRE
    &[
        i(FilledPath, P1_2, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P1),
    ],
    // U+1FB46 '🭆' LOWER RIGHT BLOCK DIAGONAL LOWER MIDDLE LEFT TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P1, P3_9, P1, P1),
        i(FilledPath, P0, P1, P0, P6_9),
    ],
    // U+1FB47 '🭇' LOWER RIGHT BLOCK DIAGONAL LOWER CENTRE TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P1, P6_9, P1, P1),
        i(FilledPath, P1_2, P1, Min, Min),
    ],
    // U+1FB48 '🭈' LOWER RIGHT BLOCK DIAGONAL LOWER LEFT TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P1, P6_9, P1, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB49 '🭉' LOWER RIGHT BLOCK DIAGONAL LOWER CENTRE TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P1, P3_9, P1, P1),
        i(FilledPath, P1_2, P1, Min, Min),
    ],
    // U+1FB4A '🭊' LOWER RIGHT BLOCK DIAGONAL LOWER LEFT TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P1, P3_9, P1, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB4B '🭋' LOWER RIGHT BLOCK DIAGONAL LOWER CENTRE TO UPPER RIGHT
    &[
        i(FilledPath, P1, P0, P1, P1),
        i(FilledPath, P1_2, P1, Min, Min),
    ],
    // U+1FB4C '🭌' LOWER LEFT BLOCK DIAGONAL UPPER CENTRE TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1_2, P0),
        i(FilledPath, P1, P3_9, P1, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB4D '🭍' LOWER LEFT BLOCK DIAGONAL UPPER LEFT TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P3_9),
        i(FilledPath, P1, P1, P0, P1),
    ],
    // U+1FB4E '🭎' LOWER LEFT BLOCK DIAGONAL UPPER CENTRE TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1_2, P0),
        i(FilledPath, P1, P6_9, P1, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB4F '🭏' LOWER LEFT BLOCK DIAGONAL UPPER LEFT TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P6_9),
        i(FilledPath, P1, P1, P0, P1),
    ],
    // U+1FB50 '🭐' LOWER LEFT BLOCK DIAGONAL UPPER CENTRE TO LOWER RIGHT
    &[
        i(FilledPath, P0, P0, P1_2, P0),
        i(FilledPath, P1, P1, P0, P1),
    ],
    // U+1FB51 '🭑' LOWER LEFT BLOCK DIAGONAL UPPER MIDDLE LEFT TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P3_9, P1, P6_9),
        i(FilledPath, P1, P1, P0, P1),
    ],
    // U+1FB52 '🭒' UPPER RIGHT BLOCK DIAGONAL LOWER MIDDLE LEFT TO LOWER CENTRE
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P1_2, P1),
        i(FilledPath, P0, P6_9, Min, Min),
    ],
    // U+1FB53 '🭓' UPPER RIGHT BLOCK DIAGONAL LOWER MIDDLE LEFT TO LOWER RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P6_9),
    ],
    // U+1FB54 '🭔' UPPER RIGHT BLOCK DIAGONAL UPPER MIDDLE LEFT TO LOWER CENTRE
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P1_2, P1),
        i(FilledPath, P0, P3_9, Min, Min),
    ],
    // U+1FB55 '🭕' UPPER RIGHT BLOCK DIAGONAL UPPER MIDDLE LEFT TO LOWER RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P3_9),
    ],
    // U+1FB56 '🭖' UPPER RIGHT BLOCK DIAGONAL UPPER LEFT TO LOWER CENTRE
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P1_2, P1),
    ],
    // U+1FB57 '🭗' UPPER LEFT BLOCK DIAGONAL UPPER MIDDLE LEFT TO UPPER CENTRE
    &[
        i(FilledPath, P0, P0, P1_2, P0),
        i(FilledPath, P0, P3_9, Min, Min),
    ],
    // U+1FB58 '🭘' UPPER LEFT BLOCK DIAGONAL UPPER MIDDLE LEFT TO UPPER RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P0, P3_9, Min, Min),
    ],
    // U+1FB59 '🭙' UPPER LEFT BLOCK DIAGONAL LOWER MIDDLE LEFT TO UPPER CENTRE
    &[
        i(FilledPath, P0, P0, P1_2, P0),
        i(FilledPath, P0, P6_9, Min, Min),
    ],
    // U+1FB5A '🭚' UPPER LEFT BLOCK DIAGONAL LOWER MIDDLE LEFT TO UPPER RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P0, P6_9, Min, Min),
    ],
    // U+1FB5B '🭛' UPPER LEFT BLOCK DIAGONAL LOWER LEFT TO UPPER CENTRE
    &[
        i(FilledPath, P0, P0, P1_2, P0),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB5C '🭜' UPPER LEFT BLOCK DIAGONAL LOWER MIDDLE LEFT TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P3_9, P0, P6_9),
    ],
    // U+1FB5D '🭝' UPPER LEFT BLOCK DIAGONAL LOWER CENTRE TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P6_9, P1_2, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB5E '🭞' UPPER LEFT BLOCK DIAGONAL LOWER LEFT TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P6_9, P0, P1),
    ],
    // U+1FB5F '🭟' UPPER LEFT BLOCK DIAGONAL LOWER CENTRE TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P3_9, P1_2, P1),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB60 '🭠' UPPER LEFT BLOCK DIAGONAL LOWER LEFT TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P3_9, P0, P1),
    ],
    // U+1FB61 '🭡' UPPER LEFT BLOCK DIAGONAL LOWER CENTRE TO UPPER RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1_2, P1, P0, P1),
    ],
    // U+1FB62 '🭢' UPPER RIGHT BLOCK DIAGONAL UPPER CENTRE TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P1_2, P0, P1, P0),
        i(FilledPath, P1, P3_9, Min, Min),
    ],
    // U+1FB63 '🭣' UPPER RIGHT BLOCK DIAGONAL UPPER LEFT TO UPPER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P3_9, Min, Min),
    ],
    // U+1FB64 '🭤' UPPER RIGHT BLOCK DIAGONAL UPPER CENTRE TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P1_2, P0, P1, P0),
        i(FilledPath, P1, P6_9, Min, Min),
    ],
    // U+1FB65 '🭥' UPPER RIGHT BLOCK DIAGONAL UPPER LEFT TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P6_9, Min, Min),
    ],
    // U+1FB66 '🭦' UPPER RIGHT BLOCK DIAGONAL UPPER CENTRE TO LOWER RIGHT
    &[
        i(FilledPath, P1_2, P0, P1, P0),
        i(FilledPath, P1, P1, Min, Min),
    ],
    // U+1FB67 '🭧' UPPER RIGHT BLOCK DIAGONAL UPPER MIDDLE LEFT TO LOWER MIDDLE RIGHT
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P6_9, P0, P3_9),
    ],
    // U+1FB68 '🭨' UPPER AND RIGHT AND LOWER TRIANGULAR THREE QUARTERS BLOCK
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1, P1, P0, P1),
        i(FilledPath, P1_2, P1_2, Min, Min),
    ],
    // U+1FB69 '🭩' LEFT AND LOWER AND RIGHT TRIANGULAR THREE QUARTERS BLOCK
    &[
        i(FilledPath, P0, P0, P0, P1),
        i(FilledPath, P1, P1, P1, P0),
        i(FilledPath, P1_2, P1_2, Min, Min),
    ],
    // U+1FB6A '🭪' UPPER AND LEFT AND LOWER TRIANGULAR THREE QUARTERS BLOCK
    &[
        i(FilledPath, P1, P0, P0, P0),
        i(FilledPath, P0, P1, P1, P1),
        i(FilledPath, P1_2, P1_2, Min, Min),
    ],
    // U+1FB6B '🭫' LEFT AND UPPER AND RIGHT TRIANGULAR THREE QUARTERS BLOCK
    &[
        i(FilledPath, P0, P1, P0, P0),
        i(FilledPath, P1, P0, P1, P1),
        i(FilledPath, P1_2, P1_2, Min, Min),
    ],
    // U+1FB6C '🭬' LEFT TRIANGULAR ONE QUARTER BLOCK
    &[
        i(FilledPath, P0, P0, P1_2, P1_2),
        i(FilledPath, P0, P1, Min, Min),
    ],
    // U+1FB6D '🭭' UPPER TRIANGULAR ONE QUARTER BLOCK
    &[
        i(FilledPath, P0, P0, P1, P0),
        i(FilledPath, P1_2, P1_2, Min, Min),
    ],
    // U+1FB6E '🭮' RIGHT TRIANGULAR ONE QUARTER BLOCK
    &[
        i(FilledPath, P1, P0, P1_2, P1_2),
        i(FilledPath, P1, P1, Min, Min),
    ],
    // U+1FB6F '🭯' LOWER TRIANGULAR ONE QUARTER BLOCK
    &[
        i(FilledPath, P0, P1, P1_2, P1_2),
        i(FilledPath, P1, P1, Min, Min),
    ],
    // U+1FB70 '🭰' VERTICAL ONE EIGHTH BLOCK-2
    &[i(Filled100, P1_8, P0, P1_4, P1)],
    // U+1FB71 '🭱' VERTICAL ONE EIGHTH BLOCK-3
    &[i(Filled100, P1_4, P0, P3_8, P1)],
    // U+1FB72 '🭲' VERTICAL ONE EIGHTH BLOCK-4
    &[i(Filled100, P3_8, P0, P1_2, P1)],
    // U+1FB73 '🭳' VERTICAL ONE EIGHTH BLOCK-5
    &[i(Filled100, P1_2, P0, P5_8, P1)],
    // U+1FB74 '🭴' VERTICAL ONE EIGHTH BLOCK-6
    &[i(Filled100, P5_8, P0, P3_4, P1)],
    // U+1FB75 '🭵' VERTICAL ONE EIGHTH BLOCK-7
    &[i(Filled100, P3_4, P0, P7_8, P1)],
    // U+1FB76 '🭶' HORIZONTAL ONE EIGHTH BLOCK-2
    &[i(Filled100, P0, P1_8, P1, P1_4)],
    // U+1FB77 '🭷' HORIZONTAL ONE EIGHTH BLOCK-3
    &[i(Filled100, P0, P1_4, P1, P3_8)],
    // U+1FB78 '🭸' HORIZONTAL ONE EIGHTH BLOCK-4
    &[i(Filled100, P0, P3_8, P1, P1_2)],
    // U+1FB79 '🭹' HORIZONTAL ONE EIGHTH BLOCK-5
    &[i(Filled100, P0, P1_2, P1, P5_8)],
    // U+1FB7A '🭺' HORIZONTAL ONE EIGHTH BLOCK-6
    &[i(Filled100, P0, P5_8, P1, P3_4)],
    // U+1FB7B '🭻' HORIZONTAL ONE EIGHTH BLOCK-7
    &[i(Filled100, P0, P3_4, P1, P7_8)],
    // U+1FB7C '🭼' LEFT AND LOWER ONE EIGHTH BLOCK
    &[
        i(Filled100, P0, P0, P1_8, P1),
        i(Filled100, P1_8, P7_8, P1, P1),
    ],
    // U+1FB7D '🭽' LEFT AND UPPER ONE EIGHTH BLOCK
    &[
        i(Filled100, P0, P0, P1_8, P1),
        i(Filled100, P1_8, P0, P1, P1_8),
    ],
    // U+1FB7E '🭾' RIGHT AND UPPER ONE EIGHTH BLOCK
    &[
        i(Filled100, P7_8, P0, P1, P1),
        i(Filled100, P0, P0, P7_8, P1_8),
    ],
    // U+1FB7F '🭿' RIGHT AND LOWER ONE EIGHTH BLOCK
    &[
        i(Filled100, P7_8, P0, P1, P1),
        i(Filled100, P0, P7_8, P7_8, P1),
    ],
    // U+1FB80 '🮀' UPPER AND LOWER ONE EIGHTH BLOCK
    &[
        i(Filled100, P0, P0, P1, P1_8),
        i(Filled100, P0, P7_8, P1, P1),
    ],
    // U+1FB81 '🮁' HORIZONTAL ONE EIGHTH BLOCK-1358
    &[
        i(Filled100, P0, P0, P1, P1_8),
        i(Filled100, P0, P1_4, P1, P3_8),
        i(Filled100, P0, P1_2, P1, P5_8),
        i(Filled100, P0, P7_8, P1, P1),
    ],
    // U+1FB82 '🮂' UPPER ONE QUARTER BLOCK
    &[i(Filled100, P0, P0, P1, P1_4)],
    // U+1FB83 '🮃' UPPER THREE EIGHTHS BLOCK
    &[i(Filled100, P0, P0, P1, P3_8)],
    // U+1FB84 '🮄' UPPER FIVE EIGHTHS BLOCK
    &[i(Filled100, P0, P0, P1, P5_8)],
    // U+1FB85 '🮅' UPPER THREE QUARTERS BLOCK
    &[i(Filled100, P0, P0, P1, P3_4)],
    // U+1FB86 '🮆' UPPER SEVEN EIGHTHS BLOCK
    &[i(Filled100, P0, P0, P1, P7_8)],
    // U+1FB87 '🮇' RIGHT ONE QUARTER BLOCK
    &[i(Filled100, P3_4, P0, P1, P1)],
    // U+1FB88 '🮈' RIGHT THREE EIGHTHS BLOCK
    &[i(Filled100, P5_8, P0, P1, P1)],
    // U+1FB89 '🮉' RIGHT FIVE EIGHTHS BLOCK
    &[i(Filled100, P3_8, P0, P1, P1)],
    // U+1FB8A '🮊' RIGHT THREE QUARTERS BLOCK
    &[i(Filled100, P1_4, P0, P1, P1)],
    // U+1FB8B '🮋' RIGHT SEVEN EIGHTHS BLOCK
    &[i(Filled100, P1_8, P0, P1, P1)],
    // U+1FB8C '🮌' LEFT HALF MEDIUM SHADE
    &[i(Filled50, P0, P0, P1_2, P1)],
    // U+1FB8D '🮍' RIGHT HALF MEDIUM SHADE
    &[i(Filled50, P1_2, P0, P1, P1)],
    // U+1FB8E '🮎' UPPER HALF MEDIUM SHADE
    &[i(Filled50, P0, P0, P1, P1_2)],
    // U+1FB8F '🮏' LOWER HALF MEDIUM SHADE
    &[i(Filled50, P0, P1_2, P1, P1)],
    // U+1FB90 '🮐' INVERSE MEDIUM SHADE
    &[i(Inverted50, P0, P0, P1, P1)],
    // U+1FB91 '🮑' UPPER HALF BLOCK AND LOWER HALF INVERSE MEDIUM SHADE
    &[
        i(Filled100, P0, P0, P1, P1_2),
        i(Inverted50, P0, P1_2, P1, P1),
    ],
    // U+1FB92 '🮒' UPPER HALF INVERSE MEDIUM SHADE AND LOWER HALF BLOCK
    &[
        i(Inverted50, P0, P0, P1, P1_2),
        i(Filled100, P0, P1_2, P1, P1),
    ],
    // U+1FB93 [RESERVED]
    &[], // It has not been assigned a rendition.
    // U+1FB94 '🮔' LEFT HALF INVERSE MEDIUM SHADE AND RIGHT HALF BLOCK
    &[
        i(Inverted50, P0, P0, P1_2, P1),
        i(Filled100, P1_2, P0, P1, P1),
    ],
];
