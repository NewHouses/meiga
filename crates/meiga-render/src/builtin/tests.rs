//! The tests of the characters that meiga draws itself.

use super::*;

/// The cells of the font of meiga at the usual scales and zooms, and others
/// with odd and even sides, from the smallest zoom to a big one.
const SIZES: [(u32, u32); 15] = [
    (5, 10),
    (6, 13),
    (7, 15),
    (8, 17),
    (9, 19),
    (10, 20),
    (11, 21),
    (12, 24),
    (13, 25),
    (14, 28),
    (15, 30),
    (16, 33),
    (19, 38),
    (20, 41),
    (31, 62),
];

fn sizes() -> impl Iterator<Item = Size> {
    SIZES
        .iter()
        .map(|&(width, height)| Size::new(width, height))
}

/// Cells wider than high, which no font of meiga gives, where the height
/// limits the arcs, and not the width. In them, the heavy and the double
/// lines do not fit between the top and the bottom edges.
const WIDE: [(u32, u32); 3] = [(24, 9), (30, 12), (40, 13)];

fn all_sizes() -> impl Iterator<Item = Size> {
    sizes().chain(WIDE.iter().map(|&(width, height)| Size::new(width, height)))
}

/// What reaches each edge of the box drawing characters, U+2500 to U+257F,
/// in the order left, right, up and down: nothing (`-`), a light line
/// (`l`), a heavy one (`h`) or a double one (`d`); or `*` for the dashes and
/// the diagonals, which other tests check. From the names of the characters
/// in Unicode, and not from the shapes of Windows Terminal.
const EDGES: [&str; 128] = [
    "ll--", // U+2500 ─ BOX DRAWINGS LIGHT HORIZONTAL
    "hh--", // U+2501 ━ BOX DRAWINGS HEAVY HORIZONTAL
    "--ll", // U+2502 │ BOX DRAWINGS LIGHT VERTICAL
    "--hh", // U+2503 ┃ BOX DRAWINGS HEAVY VERTICAL
    "****", // U+2504 ┄ BOX DRAWINGS LIGHT TRIPLE DASH HORIZONTAL
    "****", // U+2505 ┅ BOX DRAWINGS HEAVY TRIPLE DASH HORIZONTAL
    "****", // U+2506 ┆ BOX DRAWINGS LIGHT TRIPLE DASH VERTICAL
    "****", // U+2507 ┇ BOX DRAWINGS HEAVY TRIPLE DASH VERTICAL
    "****", // U+2508 ┈ BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
    "****", // U+2509 ┉ BOX DRAWINGS HEAVY QUADRUPLE DASH HORIZONTAL
    "****", // U+250A ┊ BOX DRAWINGS LIGHT QUADRUPLE DASH VERTICAL
    "****", // U+250B ┋ BOX DRAWINGS HEAVY QUADRUPLE DASH VERTICAL
    "-l-l", // U+250C ┌ BOX DRAWINGS LIGHT DOWN AND RIGHT
    "-h-l", // U+250D ┍ BOX DRAWINGS DOWN LIGHT AND RIGHT HEAVY
    "-l-h", // U+250E ┎ BOX DRAWINGS DOWN HEAVY AND RIGHT LIGHT
    "-h-h", // U+250F ┏ BOX DRAWINGS HEAVY DOWN AND RIGHT
    "l--l", // U+2510 ┐ BOX DRAWINGS LIGHT DOWN AND LEFT
    "h--l", // U+2511 ┑ BOX DRAWINGS DOWN LIGHT AND LEFT HEAVY
    "l--h", // U+2512 ┒ BOX DRAWINGS DOWN HEAVY AND LEFT LIGHT
    "h--h", // U+2513 ┓ BOX DRAWINGS HEAVY DOWN AND LEFT
    "-ll-", // U+2514 └ BOX DRAWINGS LIGHT UP AND RIGHT
    "-hl-", // U+2515 ┕ BOX DRAWINGS UP LIGHT AND RIGHT HEAVY
    "-lh-", // U+2516 ┖ BOX DRAWINGS UP HEAVY AND RIGHT LIGHT
    "-hh-", // U+2517 ┗ BOX DRAWINGS HEAVY UP AND RIGHT
    "l-l-", // U+2518 ┘ BOX DRAWINGS LIGHT UP AND LEFT
    "h-l-", // U+2519 ┙ BOX DRAWINGS UP LIGHT AND LEFT HEAVY
    "l-h-", // U+251A ┚ BOX DRAWINGS UP HEAVY AND LEFT LIGHT
    "h-h-", // U+251B ┛ BOX DRAWINGS HEAVY UP AND LEFT
    "-lll", // U+251C ├ BOX DRAWINGS LIGHT VERTICAL AND RIGHT
    "-hll", // U+251D ┝ BOX DRAWINGS VERTICAL LIGHT AND RIGHT HEAVY
    "-lhl", // U+251E ┞ BOX DRAWINGS UP HEAVY AND RIGHT DOWN LIGHT
    "-llh", // U+251F ┟ BOX DRAWINGS DOWN HEAVY AND RIGHT UP LIGHT
    "-lhh", // U+2520 ┠ BOX DRAWINGS VERTICAL HEAVY AND RIGHT LIGHT
    "-hhl", // U+2521 ┡ BOX DRAWINGS DOWN LIGHT AND RIGHT UP HEAVY
    "-hlh", // U+2522 ┢ BOX DRAWINGS UP LIGHT AND RIGHT DOWN HEAVY
    "-hhh", // U+2523 ┣ BOX DRAWINGS HEAVY VERTICAL AND RIGHT
    "l-ll", // U+2524 ┤ BOX DRAWINGS LIGHT VERTICAL AND LEFT
    "h-ll", // U+2525 ┥ BOX DRAWINGS VERTICAL LIGHT AND LEFT HEAVY
    "l-hl", // U+2526 ┦ BOX DRAWINGS UP HEAVY AND LEFT DOWN LIGHT
    "l-lh", // U+2527 ┧ BOX DRAWINGS DOWN HEAVY AND LEFT UP LIGHT
    "l-hh", // U+2528 ┨ BOX DRAWINGS VERTICAL HEAVY AND LEFT LIGHT
    "h-hl", // U+2529 ┩ BOX DRAWINGS DOWN LIGHT AND LEFT UP HEAVY
    "h-lh", // U+252A ┪ BOX DRAWINGS UP LIGHT AND LEFT DOWN HEAVY
    "h-hh", // U+252B ┫ BOX DRAWINGS HEAVY VERTICAL AND LEFT
    "ll-l", // U+252C ┬ BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
    "hl-l", // U+252D ┭ BOX DRAWINGS LEFT HEAVY AND RIGHT DOWN LIGHT
    "lh-l", // U+252E ┮ BOX DRAWINGS RIGHT HEAVY AND LEFT DOWN LIGHT
    "hh-l", // U+252F ┯ BOX DRAWINGS DOWN LIGHT AND HORIZONTAL HEAVY
    "ll-h", // U+2530 ┰ BOX DRAWINGS DOWN HEAVY AND HORIZONTAL LIGHT
    "hl-h", // U+2531 ┱ BOX DRAWINGS RIGHT LIGHT AND LEFT DOWN HEAVY
    "lh-h", // U+2532 ┲ BOX DRAWINGS LEFT LIGHT AND RIGHT DOWN HEAVY
    "hh-h", // U+2533 ┳ BOX DRAWINGS HEAVY DOWN AND HORIZONTAL
    "lll-", // U+2534 ┴ BOX DRAWINGS LIGHT UP AND HORIZONTAL
    "hll-", // U+2535 ┵ BOX DRAWINGS LEFT HEAVY AND RIGHT UP LIGHT
    "lhl-", // U+2536 ┶ BOX DRAWINGS RIGHT HEAVY AND LEFT UP LIGHT
    "hhl-", // U+2537 ┷ BOX DRAWINGS UP LIGHT AND HORIZONTAL HEAVY
    "llh-", // U+2538 ┸ BOX DRAWINGS UP HEAVY AND HORIZONTAL LIGHT
    "hlh-", // U+2539 ┹ BOX DRAWINGS RIGHT LIGHT AND LEFT UP HEAVY
    "lhh-", // U+253A ┺ BOX DRAWINGS LEFT LIGHT AND RIGHT UP HEAVY
    "hhh-", // U+253B ┻ BOX DRAWINGS HEAVY UP AND HORIZONTAL
    "llll", // U+253C ┼ BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
    "hlll", // U+253D ┽ BOX DRAWINGS LEFT HEAVY AND RIGHT VERTICAL LIGHT
    "lhll", // U+253E ┾ BOX DRAWINGS RIGHT HEAVY AND LEFT VERTICAL LIGHT
    "hhll", // U+253F ┿ BOX DRAWINGS VERTICAL LIGHT AND HORIZONTAL HEAVY
    "llhl", // U+2540 ╀ BOX DRAWINGS UP HEAVY AND DOWN HORIZONTAL LIGHT
    "lllh", // U+2541 ╁ BOX DRAWINGS DOWN HEAVY AND UP HORIZONTAL LIGHT
    "llhh", // U+2542 ╂ BOX DRAWINGS VERTICAL HEAVY AND HORIZONTAL LIGHT
    "hlhl", // U+2543 ╃ BOX DRAWINGS LEFT UP HEAVY AND RIGHT DOWN LIGHT
    "lhhl", // U+2544 ╄ BOX DRAWINGS RIGHT UP HEAVY AND LEFT DOWN LIGHT
    "hllh", // U+2545 ╅ BOX DRAWINGS LEFT DOWN HEAVY AND RIGHT UP LIGHT
    "lhlh", // U+2546 ╆ BOX DRAWINGS RIGHT DOWN HEAVY AND LEFT UP LIGHT
    "hhhl", // U+2547 ╇ BOX DRAWINGS DOWN LIGHT AND UP HORIZONTAL HEAVY
    "hhlh", // U+2548 ╈ BOX DRAWINGS UP LIGHT AND DOWN HORIZONTAL HEAVY
    "hlhh", // U+2549 ╉ BOX DRAWINGS RIGHT LIGHT AND LEFT VERTICAL HEAVY
    "lhhh", // U+254A ╊ BOX DRAWINGS LEFT LIGHT AND RIGHT VERTICAL HEAVY
    "hhhh", // U+254B ╋ BOX DRAWINGS HEAVY VERTICAL AND HORIZONTAL
    "****", // U+254C ╌ BOX DRAWINGS LIGHT DOUBLE DASH HORIZONTAL
    "****", // U+254D ╍ BOX DRAWINGS HEAVY DOUBLE DASH HORIZONTAL
    "****", // U+254E ╎ BOX DRAWINGS LIGHT DOUBLE DASH VERTICAL
    "****", // U+254F ╏ BOX DRAWINGS HEAVY DOUBLE DASH VERTICAL
    "dd--", // U+2550 ═ BOX DRAWINGS DOUBLE HORIZONTAL
    "--dd", // U+2551 ║ BOX DRAWINGS DOUBLE VERTICAL
    "-d-l", // U+2552 ╒ BOX DRAWINGS DOWN SINGLE AND RIGHT DOUBLE
    "-l-d", // U+2553 ╓ BOX DRAWINGS DOWN DOUBLE AND RIGHT SINGLE
    "-d-d", // U+2554 ╔ BOX DRAWINGS DOUBLE DOWN AND RIGHT
    "d--l", // U+2555 ╕ BOX DRAWINGS DOWN SINGLE AND LEFT DOUBLE
    "l--d", // U+2556 ╖ BOX DRAWINGS DOWN DOUBLE AND LEFT SINGLE
    "d--d", // U+2557 ╗ BOX DRAWINGS DOUBLE DOWN AND LEFT
    "-dl-", // U+2558 ╘ BOX DRAWINGS UP SINGLE AND RIGHT DOUBLE
    "-ld-", // U+2559 ╙ BOX DRAWINGS UP DOUBLE AND RIGHT SINGLE
    "-dd-", // U+255A ╚ BOX DRAWINGS DOUBLE UP AND RIGHT
    "d-l-", // U+255B ╛ BOX DRAWINGS UP SINGLE AND LEFT DOUBLE
    "l-d-", // U+255C ╜ BOX DRAWINGS UP DOUBLE AND LEFT SINGLE
    "d-d-", // U+255D ╝ BOX DRAWINGS DOUBLE UP AND LEFT
    "-dll", // U+255E ╞ BOX DRAWINGS VERTICAL SINGLE AND RIGHT DOUBLE
    "-ldd", // U+255F ╟ BOX DRAWINGS VERTICAL DOUBLE AND RIGHT SINGLE
    "-ddd", // U+2560 ╠ BOX DRAWINGS DOUBLE VERTICAL AND RIGHT
    "d-ll", // U+2561 ╡ BOX DRAWINGS VERTICAL SINGLE AND LEFT DOUBLE
    "l-dd", // U+2562 ╢ BOX DRAWINGS VERTICAL DOUBLE AND LEFT SINGLE
    "d-dd", // U+2563 ╣ BOX DRAWINGS DOUBLE VERTICAL AND LEFT
    "dd-l", // U+2564 ╤ BOX DRAWINGS DOWN SINGLE AND HORIZONTAL DOUBLE
    "ll-d", // U+2565 ╥ BOX DRAWINGS DOWN DOUBLE AND HORIZONTAL SINGLE
    "dd-d", // U+2566 ╦ BOX DRAWINGS DOUBLE DOWN AND HORIZONTAL
    "ddl-", // U+2567 ╧ BOX DRAWINGS UP SINGLE AND HORIZONTAL DOUBLE
    "lld-", // U+2568 ╨ BOX DRAWINGS UP DOUBLE AND HORIZONTAL SINGLE
    "ddd-", // U+2569 ╩ BOX DRAWINGS DOUBLE UP AND HORIZONTAL
    "ddll", // U+256A ╪ BOX DRAWINGS VERTICAL SINGLE AND HORIZONTAL DOUBLE
    "lldd", // U+256B ╫ BOX DRAWINGS VERTICAL DOUBLE AND HORIZONTAL SINGLE
    "dddd", // U+256C ╬ BOX DRAWINGS DOUBLE VERTICAL AND HORIZONTAL
    "-l-l", // U+256D ╭ BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
    "l--l", // U+256E ╮ BOX DRAWINGS LIGHT ARC DOWN AND LEFT
    "l-l-", // U+256F ╯ BOX DRAWINGS LIGHT ARC UP AND LEFT
    "-ll-", // U+2570 ╰ BOX DRAWINGS LIGHT ARC UP AND RIGHT
    "****", // U+2571 ╱ BOX DRAWINGS LIGHT DIAGONAL UPPER RIGHT TO LOWER LEFT
    "****", // U+2572 ╲ BOX DRAWINGS LIGHT DIAGONAL UPPER LEFT TO LOWER RIGHT
    "****", // U+2573 ╳ BOX DRAWINGS LIGHT DIAGONAL CROSS
    "l---", // U+2574 ╴ BOX DRAWINGS LIGHT LEFT
    "--l-", // U+2575 ╵ BOX DRAWINGS LIGHT UP
    "-l--", // U+2576 ╶ BOX DRAWINGS LIGHT RIGHT
    "---l", // U+2577 ╷ BOX DRAWINGS LIGHT DOWN
    "h---", // U+2578 ╸ BOX DRAWINGS HEAVY LEFT
    "--h-", // U+2579 ╹ BOX DRAWINGS HEAVY UP
    "-h--", // U+257A ╺ BOX DRAWINGS HEAVY RIGHT
    "---h", // U+257B ╻ BOX DRAWINGS HEAVY DOWN
    "lh--", // U+257C ╼ BOX DRAWINGS LIGHT LEFT AND HEAVY RIGHT
    "--lh", // U+257D ╽ BOX DRAWINGS LIGHT UP AND HEAVY DOWN
    "hl--", // U+257E ╾ BOX DRAWINGS HEAVY LEFT AND LIGHT RIGHT
    "--hl", // U+257F ╿ BOX DRAWINGS HEAVY UP AND LIGHT DOWN
];

/// The coverage of `c` in a cell of `cell`.
fn coverage(c: char, cell: Size) -> Vec<u8> {
    let mut coverage = vec![0; cell.area() as usize];
    assert!(rasterize(c, cell, &mut coverage), "U+{:04X}", c as u32);
    coverage
}

/// The coverage of the column `x`, from the top.
fn column(coverage: &[u8], cell: Size, x: u32) -> Vec<u8> {
    (0..cell.height)
        .map(|y| coverage[(y * cell.width + x) as usize])
        .collect()
}

/// The coverage of the row `y`, from the left.
fn row(coverage: &[u8], cell: Size, y: u32) -> Vec<u8> {
    coverage[(y * cell.width) as usize..][..cell.width as usize].to_vec()
}

/// The same coverage, seen in a mirror: from right to left.
fn mirrored(coverage: &[u8], cell: Size) -> Vec<u8> {
    coverage
        .chunks_exact(cell.width as usize)
        .flat_map(|row| row.iter().rev().copied())
        .collect()
}

/// The same coverage, upside down.
fn flipped(coverage: &[u8], cell: Size) -> Vec<u8> {
    coverage
        .chunks_exact(cell.width as usize)
        .rev()
        .flatten()
        .copied()
        .collect()
}

/// Whether `a` and `b` differ by at most `by` in every pixel.
fn close(a: &[u8], b: &[u8], by: u8) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(&a, &b)| a.abs_diff(b) <= by)
}

/// The runs of pixels with ink of `line`: where each one starts and ends.
fn spans(line: &[u8]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut start = None;
    for (index, &value) in line.iter().chain(&[0]).enumerate() {
        match (value != 0, start) {
            (true, None) => start = Some(index as u32),
            (false, Some(first)) => {
                out.push((first, index as u32));
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The characters that meiga draws itself.
fn drawn() -> impl Iterator<Item = char> {
    (0x2500..=0x259F)
        .chain(0xE0B0..=0xE0BF)
        .chain(0x1_FB00..=0x1_FB94)
        .filter_map(char::from_u32)
        .filter(|&c| draws(c))
}

/// The light line of a cell of `width` pixels.
fn light(width: u32) -> u32 {
    (width as f32 / 6.0).round().max(1.0) as u32
}

/// A position of the cell that is `fraction` of `size`, rounded, as the
/// shapes are.
fn at(fraction: f32, size: u32) -> u32 {
    (fraction * size as f32).round() as u32
}

#[test]
fn meiga_draws_the_box_drawing_powerline_and_legacy_computing_characters() {
    for code in (0x2500..=0x259F)
        .chain(0xE0B0..=0xE0BF)
        .chain(0x1_FB00..=0x1_FB94)
    {
        let c = char::from_u32(code).unwrap();
        assert_eq!(draws(c), code != 0x1_FB93, "U+{code:04X}");
    }
    for c in [
        '\u{24FF}',
        '\u{25A0}',
        '\u{E0AF}',
        '\u{E0C0}',
        '\u{1FAFF}',
        '\u{1FB95}',
        'a',
        ' ',
        // The braille and the icons of Powerline are the ones of the font.
        '\u{2800}',
        '\u{28FF}',
        '\u{E0A0}',
        '\u{E0A3}',
    ] {
        assert!(!draws(c), "U+{:04X}", c as u32);
    }
    assert_eq!(drawn().count(), COUNT);
    assert_eq!(COUNT, 324);
}

#[test]
fn every_character_has_ink_in_its_cell_at_every_size() {
    for cell in sizes() {
        for c in drawn() {
            // An eighth of a cell narrower than 8 pixels can round to no
            // pixel, as in Windows Terminal: the vertical ones from the
            // second to the seventh.
            if cell.width < 8 && ('\u{1FB70}'..='\u{1FB75}').contains(&c) {
                continue;
            }
            let coverage = coverage(c, cell);
            assert!(
                coverage.iter().any(|&value| value != 0),
                "U+{:04X} in {cell:?}",
                c as u32
            );
        }
    }
}

#[test]
fn what_meiga_does_not_draw_or_does_not_fit_writes_nothing() {
    let cell = Size::new(9, 19);
    let mut coverage = vec![7; cell.area() as usize];
    assert!(!rasterize('a', cell, &mut coverage));
    assert!(!rasterize('\u{1FB93}', cell, &mut coverage));
    // Room for a row less than the cell.
    let mut short = vec![7; (cell.area() - u64::from(cell.width)) as usize];
    assert!(!rasterize('\u{2588}', cell, &mut short));
    assert!(!rasterize('\u{2588}', Size::new(0, 19), &mut coverage));
    assert!(coverage.iter().chain(&short).all(|&value| value == 7));
}

#[test]
fn the_lines_are_a_sixth_of_the_cell_thick_on_whole_pixels() {
    for cell in sizes() {
        let light = light(cell.width);
        for (c, thickness) in [('\u{2500}', light), ('\u{2501}', 2 * light)] {
            let coverage = coverage(c, cell);
            let full: Vec<u32> = (0..cell.height)
                .filter(|&y| row(&coverage, cell, y).iter().all(|&value| value == 255))
                .collect();
            let top = (cell.height as f32 / 2.0 - thickness as f32 / 2.0).round() as u32;
            assert_eq!(
                full,
                (top..top + thickness).collect::<Vec<_>>(),
                "{c} in {cell:?}"
            );
            assert_eq!(
                coverage.iter().filter(|&&value| value != 0).count() as u32,
                thickness * cell.width,
                "{c} in {cell:?}"
            );
        }
        for (c, thickness) in [('\u{2502}', light), ('\u{2503}', 2 * light)] {
            let coverage = coverage(c, cell);
            let full: Vec<u32> = (0..cell.width)
                .filter(|&x| column(&coverage, cell, x).iter().all(|&value| value == 255))
                .collect();
            let left = (cell.width as f32 / 2.0 - thickness as f32 / 2.0).round() as u32;
            assert_eq!(
                full,
                (left..left + thickness).collect::<Vec<_>>(),
                "{c} in {cell:?}"
            );
        }
    }
}

#[test]
fn every_box_drawing_character_meets_its_neighbours_with_the_lines_that_its_name_says() {
    for cell in sizes() {
        let (right, bottom) = (cell.width - 1, cell.height - 1);
        let across = |c: char| column(&coverage(c, cell), cell, 0);
        let down = |c: char| row(&coverage(c, cell), cell, 0);
        let horizontal = [
            ('-', vec![0; cell.height as usize]),
            ('l', across('\u{2500}')),
            ('h', across('\u{2501}')),
            ('d', across('\u{2550}')),
        ];
        let vertical = [
            ('-', vec![0; cell.width as usize]),
            ('l', down('\u{2502}')),
            ('h', down('\u{2503}')),
            ('d', down('\u{2551}')),
        ];
        let line = |lines: &[(char, Vec<u8>)], kind: char| {
            lines.iter().find(|(k, _)| *k == kind).unwrap().1.clone()
        };
        for (offset, &edges) in EDGES.iter().enumerate() {
            if edges == "****" {
                continue;
            }
            let c = char::from_u32(0x2500 + offset as u32).unwrap();
            let coverage = coverage(c, cell);
            let kinds: Vec<char> = edges.chars().collect();
            let found = [
                column(&coverage, cell, 0),
                column(&coverage, cell, right),
                row(&coverage, cell, 0),
                row(&coverage, cell, bottom),
            ];
            let wanted = [
                line(&horizontal, kinds[0]),
                line(&horizontal, kinds[1]),
                line(&vertical, kinds[2]),
                line(&vertical, kinds[3]),
            ];
            // The arcs end their curve on the edge, straight: in the last
            // pixel, the curve is still a little off the line, by 20 of 255
            // at most, in the smallest cell.
            let by = if ('\u{256D}'..='\u{2570}').contains(&c) {
                20
            } else {
                0
            };
            for (side, (found, wanted)) in ["left", "right", "top", "bottom"]
                .iter()
                .zip(found.iter().zip(&wanted))
            {
                assert!(
                    close(found, wanted, by),
                    "{c} (U+{:04X}) in {cell:?}, {side}: {found:?}, not {wanted:?}",
                    c as u32
                );
            }
        }
    }
}

#[test]
fn the_box_drawing_lines_and_the_blocks_are_sharp() {
    for cell in sizes() {
        for c in ('\u{2500}'..='\u{259F}').filter(|c| {
            // The arcs and the diagonals are smooth, and the shades, uniform.
            !('\u{256D}'..='\u{2573}').contains(c) && !('\u{2591}'..='\u{2593}').contains(c)
        }) {
            let coverage = coverage(c, cell);
            assert!(
                coverage.iter().all(|&value| value == 0 || value == 255),
                "{c} (U+{:04X}) in {cell:?}",
                c as u32
            );
        }
    }
}

#[test]
fn the_dashes_are_where_windows_terminal_puts_them() {
    let thirds = [
        (0.0, 2.0 / 9.0),
        (3.0 / 9.0, 5.0 / 9.0),
        (6.0 / 9.0, 8.0 / 9.0),
    ];
    let quarters = [
        (0.0, 2.0 / 12.0),
        (3.0 / 12.0, 5.0 / 12.0),
        (6.0 / 12.0, 8.0 / 12.0),
        (9.0 / 12.0, 11.0 / 12.0),
    ];
    let halves = [(0.0, 2.0 / 6.0), (3.0 / 6.0, 5.0 / 6.0)];
    // A gap needs a cell wide enough for a whole pixel between two dashes.
    for cell in sizes().filter(|cell| cell.width >= 12) {
        let light = light(cell.width);
        let (middle_y, middle_x) = (
            (cell.height as f32 / 2.0 - light as f32 / 2.0).round() as u32,
            (cell.width as f32 / 2.0 - light as f32 / 2.0).round() as u32,
        );
        let wanted = |dashes: &[(f32, f32)], size: u32| -> Vec<(u32, u32)> {
            dashes
                .iter()
                .map(|&(start, end)| (at(start, size), at(end, size)))
                .collect()
        };
        for (c, dashes) in [
            ('\u{2504}', &thirds[..]),
            ('\u{2505}', &thirds[..]),
            ('\u{2508}', &quarters[..]),
            ('\u{2509}', &quarters[..]),
            ('\u{254C}', &halves[..]),
            ('\u{254D}', &halves[..]),
        ] {
            let line = row(&coverage(c, cell), cell, middle_y);
            assert_eq!(spans(&line), wanted(dashes, cell.width), "{c} in {cell:?}");
        }
        for (c, dashes) in [
            ('\u{2506}', &thirds[..]),
            ('\u{2507}', &thirds[..]),
            ('\u{250A}', &quarters[..]),
            ('\u{250B}', &quarters[..]),
            ('\u{254E}', &halves[..]),
            ('\u{254F}', &halves[..]),
        ] {
            let line = column(&coverage(c, cell), cell, middle_x);
            assert_eq!(spans(&line), wanted(dashes, cell.height), "{c} in {cell:?}");
        }
    }
}

#[test]
fn the_diagonals_go_from_corner_to_corner() {
    for cell in sizes() {
        let (right, bottom) = (cell.width - 1, cell.height - 1);
        let pixel = |coverage: &[u8], x: u32, y: u32| coverage[(y * cell.width + x) as usize];
        let rising = coverage('\u{2571}', cell);
        let falling = coverage('\u{2572}', cell);
        let cross = coverage('\u{2573}', cell);
        for (coverage, inked, blank) in [
            (
                &rising,
                [(0, bottom), (right, 0)],
                [(0, 0), (right, bottom)],
            ),
            (
                &falling,
                [(0, 0), (right, bottom)],
                [(0, bottom), (right, 0)],
            ),
        ] {
            for (x, y) in inked {
                assert!(pixel(coverage, x, y) >= 128, "({x}, {y}) in {cell:?}");
            }
            for (x, y) in blank {
                assert_eq!(pixel(coverage, x, y), 0, "({x}, {y}) in {cell:?}");
            }
        }
        for index in 0..cross.len() {
            assert!(
                cross[index] >= rising[index].max(falling[index]),
                "{cell:?}"
            );
        }
        assert_eq!(falling, mirrored(&rising, cell), "{cell:?}");
    }
}

/// Asserts that each pixel of the cell is covered by exactly one of `parts`.
fn assert_partition(parts: &[char], cell: Size) {
    let coverages: Vec<Vec<u8>> = parts.iter().map(|&c| coverage(c, cell)).collect();
    for index in 0..cell.area() as usize {
        let values: Vec<u8> = coverages.iter().map(|coverage| coverage[index]).collect();
        assert!(
            values.iter().all(|&value| value == 0 || value == 255)
                && values.iter().filter(|&&value| value == 255).count() == 1,
            "{parts:?} in {cell:?}, pixel {index}: {values:?}"
        );
    }
}

#[test]
fn the_halves_the_quarters_and_the_eighths_of_a_block_share_their_edges() {
    for cell in sizes() {
        // Upper and lower half, left and right half.
        assert_partition(&['\u{2580}', '\u{2584}'], cell);
        assert_partition(&['\u{258C}', '\u{2590}'], cell);
        // An eighth and the seven others, both ways.
        assert_partition(&['\u{2594}', '\u{2587}'], cell);
        assert_partition(&['\u{2595}', '\u{2589}'], cell);
        assert_partition(&['\u{258F}', '\u{1FB8B}'], cell);
        assert_partition(&['\u{2582}', '\u{1FB85}'], cell);
        // The four quadrants.
        assert_partition(&['\u{2598}', '\u{259D}', '\u{2596}', '\u{2597}'], cell);
        // Each column of eighths, from the left and from the top.
        let mut columns = vec!['\u{258F}'];
        columns.extend('\u{1FB70}'..='\u{1FB75}');
        columns.push('\u{2595}');
        assert_partition(&columns, cell);
        let mut rows = vec!['\u{2594}'];
        rows.extend('\u{1FB76}'..='\u{1FB7B}');
        rows.push('\u{2581}');
        assert_partition(&rows, cell);
        // The lower eighths grow from the bottom, to the full block.
        let mut previous = 0;
        for c in '\u{2581}'..='\u{2588}' {
            let coverage = coverage(c, cell);
            let full = (0..cell.height)
                .filter(|&y| row(&coverage, cell, y).iter().all(|&value| value == 255))
                .count();
            assert!(full > previous || cell.height < 8, "{c} in {cell:?}");
            assert!(
                (cell.height as usize - full..cell.height as usize).all(|y| row(
                    &coverage, cell, y as u32
                )
                .iter()
                .all(|&value| value == 255)),
                "{c} in {cell:?}"
            );
            previous = full;
        }
        assert_eq!(previous, cell.height as usize);
    }
}

#[test]
fn the_quadrants_together_are_the_union_of_their_parts() {
    let (upper_left, upper_right, lower_left, lower_right) =
        ('\u{2598}', '\u{259D}', '\u{2596}', '\u{2597}');
    for cell in sizes() {
        for (c, parts) in [
            ('\u{2599}', vec![upper_left, lower_left, lower_right]),
            ('\u{259A}', vec![upper_left, lower_right]),
            ('\u{259B}', vec![upper_left, upper_right, lower_left]),
            ('\u{259C}', vec![upper_left, upper_right, lower_right]),
            ('\u{259E}', vec![upper_right, lower_left]),
            ('\u{259F}', vec![upper_right, lower_left, lower_right]),
            (
                '\u{2588}',
                vec![upper_left, upper_right, lower_left, lower_right],
            ),
        ] {
            let parts: Vec<Vec<u8>> = parts.iter().map(|&part| coverage(part, cell)).collect();
            let union: Vec<u8> = (0..cell.area() as usize)
                .map(|index| parts.iter().map(|part| part[index]).max().unwrap())
                .collect();
            assert_eq!(coverage(c, cell), union, "{c} in {cell:?}");
        }
    }
}

#[test]
fn the_sextants_are_the_parts_of_a_grid_of_two_by_three() {
    for cell in sizes() {
        let (w, h) = (cell.width, cell.height);
        let columns = [0, at(1.0 / 2.0, w), w];
        let rows = [0, at(3.0 / 9.0, h), at(6.0 / 9.0, h), h];
        // Their numbers in Unicode skip the left and the right halves,
        // which are U+258C and U+2590.
        let mut code = 0x1_FB00;
        for bits in 1..63_u32 {
            if bits == 0b01_0101 || bits == 0b10_1010 {
                continue;
            }
            let c = char::from_u32(code).unwrap();
            code += 1;
            let coverage = coverage(c, cell);
            for y in 0..h {
                for x in 0..w {
                    let column = usize::from(x >= columns[1]);
                    let row = (1..3).filter(|&index| y >= rows[index]).count();
                    let part = row * 2 + column;
                    let wanted = if bits & (1 << part) != 0 { 255 } else { 0 };
                    assert_eq!(
                        coverage[(y * w + x) as usize],
                        wanted,
                        "U+{:04X} (sextants {bits:06b}) in {cell:?} at ({x}, {y})",
                        c as u32
                    );
                }
            }
        }
        assert_eq!(code, 0x1_FB3C);
    }
}

#[test]
fn the_shades_are_uniform_and_mix_a_quarter_a_half_or_three_quarters() {
    for cell in sizes() {
        for (c, value) in [
            ('\u{2591}', 64),
            ('\u{2592}', 128),
            ('\u{2593}', 191),
            ('\u{1FB90}', 128),
        ] {
            assert!(
                coverage(c, cell).iter().all(|&v| v == value),
                "{c} in {cell:?}"
            );
        }
        let half = at(1.0 / 2.0, cell.height);
        let upper_block = coverage('\u{1FB91}', cell);
        for y in 0..cell.height {
            let wanted = if y < half { 255 } else { 128 };
            assert!(
                row(&upper_block, cell, y).iter().all(|&v| v == wanted),
                "{cell:?}, row {y}"
            );
        }
        // Left and right halves, of shade and of block.
        let left = coverage('\u{1FB8C}', cell);
        let middle = at(1.0 / 2.0, cell.width);
        for x in 0..cell.width {
            let wanted = if x < middle { 128 } else { 0 };
            assert!(
                column(&left, cell, x).iter().all(|&v| v == wanted),
                "{cell:?}, column {x}"
            );
        }
    }
}

#[test]
fn the_powerline_triangles_and_half_circles_reach_the_edges_of_the_cell() {
    for cell in sizes() {
        let (right, bottom) = (cell.width - 1, cell.height - 1);
        let middle = at(1.0 / 2.0, cell.height);
        for c in ['\u{E0B0}', '\u{E0B4}'] {
            let coverage = coverage(c, cell);
            // The whole height of the left edge, but for the antialiased
            // corners of the triangle.
            let left = column(&coverage, cell, 0);
            assert!(
                left[1..bottom as usize].iter().all(|&v| v >= 192),
                "{c} in {cell:?}: {left:?}"
            );
            // The point, or the round end, on the middle of the right edge.
            let edge = column(&coverage, cell, right);
            assert!(
                edge[middle as usize - 1..=middle as usize]
                    .iter()
                    .any(|&v| v > 0),
                "{c} in {cell:?}: {edge:?}"
            );
            assert_eq!((edge[0], edge[bottom as usize]), (0, 0), "{c} in {cell:?}");
        }
        // The outlines touch the corners of the left edge and the middle of
        // the right one, and leave the middle of the left edge blank.
        for c in ['\u{E0B1}', '\u{E0B5}'] {
            let coverage = coverage(c, cell);
            let left = column(&coverage, cell, 0);
            assert!(
                left[0] > 0 && left[bottom as usize] > 0,
                "{c} in {cell:?}: {left:?}"
            );
            assert_eq!(left[middle as usize], 0, "{c} in {cell:?}: {left:?}");
            let edge = column(&coverage, cell, right);
            assert!(
                edge[middle as usize - 1..=middle as usize]
                    .iter()
                    .any(|&v| v > 0),
                "{c} in {cell:?}: {edge:?}"
            );
        }
    }
}

#[test]
fn the_powerline_separators_mirror_each_other() {
    for cell in sizes() {
        for (c, mirror) in [
            ('\u{E0B0}', '\u{E0B2}'),
            ('\u{E0B1}', '\u{E0B3}'),
            ('\u{E0B4}', '\u{E0B6}'),
            ('\u{E0B5}', '\u{E0B7}'),
            ('\u{E0B8}', '\u{E0BA}'),
            ('\u{E0BC}', '\u{E0BE}'),
            ('\u{E0B9}', '\u{E0BB}'),
        ] {
            // The point of the outlined triangles is half a light line in
            // from the edge, rounded away from 0, as in Windows Terminal:
            // with an odd light line, the one that points left is a pixel
            // shorter.
            if c == '\u{E0B1}' && light(cell.width) % 2 == 1 {
                continue;
            }
            let found = mirrored(&coverage(c, cell), cell);
            assert!(
                close(&found, &coverage(mirror, cell), 1),
                "U+{:04X} and U+{:04X} in {cell:?}",
                c as u32,
                mirror as u32
            );
        }
        for (c, flip) in [('\u{E0B8}', '\u{E0BC}'), ('\u{E0BA}', '\u{E0BE}')] {
            let found = flipped(&coverage(c, cell), cell);
            assert!(
                close(&found, &coverage(flip, cell), 1),
                "U+{:04X} and U+{:04X} in {cell:?}",
                c as u32,
                flip as u32
            );
        }
        // With an even height, the middle is between two rows.
        if cell.height % 2 == 0 {
            for c in '\u{E0B0}'..='\u{E0B7}' {
                let coverage = coverage(c, cell);
                assert!(
                    close(&flipped(&coverage, cell), &coverage, 1),
                    "U+{:04X} in {cell:?}",
                    c as u32
                );
            }
        }
        // The two slashes of each kind are the same.
        assert_eq!(coverage('\u{E0B9}', cell), coverage('\u{E0BF}', cell));
        assert_eq!(coverage('\u{E0BB}', cell), coverage('\u{E0BD}', cell));
    }
}

#[test]
fn an_outline_thicker_than_its_half_circle_fills_it() {
    // Cells wider than high, where half the height is less than a light
    // line: the outlined half circles have no inside left.
    for cell in [Size::new(40, 13), Size::new(30, 9)] {
        assert!(cell.height < 2 * light(cell.width), "{cell:?}");
        for (outline, filled) in [('\u{E0B5}', '\u{E0B4}'), ('\u{E0B7}', '\u{E0B6}')] {
            assert_eq!(
                coverage(outline, cell),
                coverage(filled, cell),
                "U+{:04X} in {cell:?}",
                outline as u32
            );
        }
    }
}

#[test]
fn the_powerline_corners_fill_half_the_cell() {
    for cell in sizes() {
        let (right, bottom) = (cell.width - 1, cell.height - 1);
        let pixel = |coverage: &[u8], x: u32, y: u32| coverage[(y * cell.width + x) as usize];
        for (c, full, blank) in [
            ('\u{E0B8}', (0, bottom), (right, 0)),
            ('\u{E0BA}', (right, bottom), (0, 0)),
            ('\u{E0BC}', (0, 0), (right, bottom)),
            ('\u{E0BE}', (right, 0), (0, bottom)),
        ] {
            let coverage = coverage(c, cell);
            assert_eq!(pixel(&coverage, full.0, full.1), 255, "{c} in {cell:?}");
            assert_eq!(pixel(&coverage, blank.0, blank.1), 0, "{c} in {cell:?}");
            let ink: u64 = coverage.iter().map(|&v| u64::from(v)).sum();
            let half = cell.area() * 255 / 2;
            assert!(
                ink.abs_diff(half) <= cell.area() * 255 / 20,
                "{c} in {cell:?}: {ink} of {half}"
            );
        }
    }
}

/// A mask of `width` × `height` pixels without ink.
fn mask(width: usize, height: usize) -> Mask {
    Mask {
        width,
        height,
        coverage: vec![0.0; width * height],
    }
}

/// The coverage of `mask`, from 0 to 255, as `rasterize` writes it.
fn bytes(mask: &Mask) -> Vec<u8> {
    mask.coverage
        .iter()
        .map(|&value| (value.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect()
}

#[test]
fn a_shape_covers_what_is_below_it_as_direct2d_draws_one_over_another() {
    let mut mask = mask(1, 1);
    mask.add(0, 0, 0.5);
    mask.add(0, 0, 0.5);
    assert_eq!(mask.coverage, [0.75]);
    mask.add(0, 0, 1.0);
    assert_eq!(mask.coverage, [1.0]);
}

#[test]
fn a_rectangle_covers_the_exact_part_of_each_pixel() {
    // From the middle of the first pixel to a quarter into the third, at a
    // half.
    let mut first = mask(3, 2);
    first.rect(0.5, 0.0, 2.25, 1.0, 0.5);
    assert_eq!(first.coverage, [0.25, 0.5, 0.125, 0.0, 0.0, 0.0]);
    // With its corners the other way round, and out of the cell: cut to it.
    let mut second = mask(2, 2);
    second.rect(5.0, 1.5, -1.0, 0.5, 1.0);
    assert_eq!(second.coverage, [0.5, 0.5, 0.5, 0.5]);
}

#[test]
fn a_polygon_covers_the_exact_area_of_each_pixel_also_when_concave() {
    // Half of a square of 2 × 2 pixels.
    let mut triangle = mask(2, 2);
    polygon(&mut triangle, &[(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)]);
    assert_eq!(triangle.coverage, [1.0, 0.5, 0.5, 0.0]);
    // A square of 3 × 3 with a notch from its left edge to its middle, as
    // U+1FB68.
    let mut notched = mask(3, 3);
    polygon(
        &mut notched,
        &[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0), (1.5, 1.5)],
    );
    let wanted = [0.5, 1.0, 1.0, 0.0, 0.75, 1.0, 0.5, 1.0, 1.0];
    for (index, (&found, wanted)) in notched.coverage.iter().zip(wanted).enumerate() {
        assert!(
            (found - wanted).abs() < 1e-6,
            "pixel {index}: {found}, not {wanted}"
        );
    }
}

#[test]
fn the_outlined_triangles_of_powerline_are_lines_with_pointed_joins() {
    for cell in sizes() {
        let (w, h) = (cell.width as f32, cell.height as f32);
        let light = light(cell.width) as f32;
        let half = light / 2.0;
        // The point, half a line in from the edge, and the two corners of
        // the other edge.
        let middle = (h / 2.0).round();
        for (c, path) in [
            (
                '\u{E0B1}',
                [(0.0, 0.0), ((w - half).round(), middle), (0.0, h)],
            ),
            ('\u{E0B3}', [(w, 0.0), (half.round(), middle), (w, h)]),
        ] {
            // The outline, from the lines half a line away from each
            // segment, and where those of a side cross, solved apart.
            let normal = |a: Point, b: Point| {
                let length = (b.0 - a.0).hypot(b.1 - a.1);
                (-(b.1 - a.1) / length, (b.0 - a.0) / length)
            };
            let away = |point: Point, n: Point, side: f32| {
                (point.0 + side * n.0 * half, point.1 + side * n.1 * half)
            };
            let cross = |p: Point, d: Point, q: Point, e: Point| {
                let t = ((q.0 - p.0) * e.1 - (q.1 - p.1) * e.0) / (d.0 * e.1 - d.1 * e.0);
                (p.0 + t * d.0, p.1 + t * d.1)
            };
            let (n1, n2) = (normal(path[0], path[1]), normal(path[1], path[2]));
            let d1 = (path[1].0 - path[0].0, path[1].1 - path[0].1);
            let d2 = (path[2].0 - path[1].0, path[2].1 - path[1].1);
            let mut outline = Vec::new();
            for side in [1.0, -1.0] {
                let first = away(path[0], n1, side);
                let point = cross(first, d1, away(path[1], n2, side), d2);
                outline.extend([first, point, away(path[2], n2, side)]);
            }
            // Back along the other side.
            outline[3..].reverse();
            let mut wanted = mask(cell.width as usize, cell.height as usize);
            polygon(&mut wanted, &outline);
            assert!(
                close(&coverage(c, cell), &bytes(&wanted), 1),
                "U+{:04X} in {cell:?}",
                c as u32
            );
        }
    }
}

#[test]
fn the_arcs_are_quarters_of_a_circle_that_end_straight_on_the_edges() {
    for cell in all_sizes() {
        let (w, h) = (cell.width as f32, cell.height as f32);
        let light = light(cell.width) as f32;
        let half = light / 2.0;
        // Where the lines are, rounded on their edges as the lines are.
        let first = |size: f32| (size / 2.0 - half).round() + half;
        let last = |size: f32| (size / 2.0 + half).round() - half;
        // The radius of Windows Terminal, at most the room to the edges.
        let largest = (light * 5.0).min(w.min(h) * 0.5);
        for (c, corner, rightwards, downwards) in [
            ('\u{256D}', (first(w), first(h)), true, true),
            ('\u{256E}', (last(w), first(h)), false, true),
            ('\u{256F}', (last(w), last(h)), false, false),
            ('\u{2570}', (first(w), last(h)), true, false),
        ] {
            let room_x = if rightwards { w - corner.0 } else { corner.0 };
            let room_y = if downwards { h - corner.1 } else { corner.1 };
            let radius = largest.min(room_x).min(room_y);
            let centre = (
                corner.0 + if rightwards { radius } else { -radius },
                corner.1 + if downwards { radius } else { -radius },
            );
            let coverage = coverage(c, cell);
            let mut checked = 0;
            for y in 0..cell.height {
                for x in 0..cell.width {
                    // Only the pixels inside the quarter of the circle,
                    // between the corner and the centre, where the line is
                    // the circle and nothing else.
                    let across = if rightwards {
                        (x + 1) as f32 <= centre.0
                    } else {
                        x as f32 >= centre.0
                    };
                    let along = if downwards {
                        (y + 1) as f32 <= centre.1
                    } else {
                        y as f32 >= centre.1
                    };
                    if !(across && along) {
                        continue;
                    }
                    // As many of its 8 × 8 samples, at the middle of their
                    // squares, as are half a line from the circle at most.
                    let mut on = 0;
                    for sy in 0..8 {
                        for sx in 0..8 {
                            let px = x as f32 + (sx as f32 + 0.5) / 8.0;
                            let py = y as f32 + (sy as f32 + 0.5) / 8.0;
                            let off = (px - centre.0).hypot(py - centre.1) - radius;
                            on += u32::from(off.abs() <= half);
                        }
                    }
                    let wanted = (on as f32 / 64.0 * 255.0).round() as u8;
                    assert_eq!(
                        coverage[(y * cell.width + x) as usize],
                        wanted,
                        "{c} in {cell:?} at ({x}, {y})"
                    );
                    checked += 1;
                }
            }
            assert!(checked > 0, "{c} in {cell:?}");
        }
    }
}

/// How many separate lines `coverage` has: pixels with half of their ink
/// or more, side by side or one above the other.
fn components(coverage: &[u8], cell: Size) -> usize {
    let (w, h) = (cell.width as usize, cell.height as usize);
    let mut seen = vec![false; w * h];
    let mut count = 0;
    for start in 0..w * h {
        if seen[start] || coverage[start] < 128 {
            continue;
        }
        count += 1;
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(index) = stack.pop() {
            let (x, y) = (index % w, index / w);
            let mut next = Vec::new();
            if x > 0 {
                next.push(index - 1);
            }
            if x + 1 < w {
                next.push(index + 1);
            }
            if y > 0 {
                next.push(index - w);
            }
            if y + 1 < h {
                next.push(index + w);
            }
            for other in next {
                if !seen[other] && coverage[other] >= 128 {
                    seen[other] = true;
                    stack.push(other);
                }
            }
        }
    }
    count
}

#[test]
fn the_double_lines_keep_their_gap_in_their_corners_and_crosses() {
    // How many separate lines each one has: a single line that crosses a
    // double one joins its two lines.
    let lines = [
        ('\u{2550}', 2),
        ('\u{2551}', 2),
        ('\u{2552}', 1),
        ('\u{2553}', 1),
        ('\u{2554}', 2),
        ('\u{2555}', 1),
        ('\u{2556}', 1),
        ('\u{2557}', 2),
        ('\u{2558}', 1),
        ('\u{2559}', 1),
        ('\u{255A}', 2),
        ('\u{255B}', 1),
        ('\u{255C}', 1),
        ('\u{255D}', 2),
        ('\u{255E}', 1),
        ('\u{255F}', 2),
        ('\u{2560}', 3),
        ('\u{2561}', 1),
        ('\u{2562}', 2),
        ('\u{2563}', 3),
        ('\u{2564}', 2),
        ('\u{2565}', 1),
        ('\u{2566}', 3),
        ('\u{2567}', 2),
        ('\u{2568}', 1),
        ('\u{2569}', 3),
        ('\u{256A}', 1),
        ('\u{256B}', 1),
        ('\u{256C}', 4),
    ];
    for cell in sizes() {
        for (c, count) in lines {
            assert_eq!(
                components(&coverage(c, cell), cell),
                count,
                "{c} in {cell:?}"
            );
        }
    }
}

#[test]
fn the_corners_are_their_two_half_lines_and_the_square_where_they_meet() {
    // The half lines, from an edge to the middle, and the whole lines.
    let half_line = |direction: usize, kind: char| match (direction, kind) {
        (0, 'l') => '\u{2574}',
        (1, 'l') => '\u{2576}',
        (2, 'l') => '\u{2575}',
        (3, 'l') => '\u{2577}',
        (0, 'h') => '\u{2578}',
        (1, 'h') => '\u{257A}',
        (2, 'h') => '\u{2579}',
        (3, 'h') => '\u{257B}',
        _ => unreachable!(),
    };
    let whole = |direction: usize, kind: char| match (direction < 2, kind) {
        (true, 'l') => '\u{2500}',
        (true, 'h') => '\u{2501}',
        (false, 'l') => '\u{2502}',
        (false, 'h') => '\u{2503}',
        _ => unreachable!(),
    };
    for cell in sizes() {
        for code in 0x250C..=0x251B {
            let c = char::from_u32(code).unwrap();
            let edges: Vec<char> = EDGES[(code - 0x2500) as usize].chars().collect();
            // One arm across, to the left or to the right, and one up or
            // down.
            let across = if edges[0] != '-' { 0 } else { 1 };
            let down = if edges[2] != '-' { 2 } else { 3 };
            let arms = [across, down].map(|direction| {
                let kind = edges[direction];
                (
                    coverage(half_line(direction, kind), cell),
                    coverage(whole(direction, kind), cell),
                )
            });
            let wanted: Vec<u8> = (0..cell.area() as usize)
                .map(|index| {
                    let square = arms[0].1[index].min(arms[1].1[index]);
                    arms[0].0[index].max(arms[1].0[index]).max(square)
                })
                .collect();
            assert_eq!(coverage(c, cell), wanted, "{c} (U+{code:04X}) in {cell:?}");
        }
    }
}
