use super::*;

/// The cells of the bar font, as Cascadia Mono at 9 points, at 100 %.
const CELL: Size = Size::new(7, 16);
const STRIP: u32 = 12;

/// The area below a bar 32 high in a window `width` by `height`.
const fn area(width: i32, height: i32) -> Rect {
    Rect::new(0, 32, width, height)
}

fn layout() -> Layout {
    Layout::new(area(1200, 800), 96, CELL, STRIP)
}

/// The text of the cells of `header`.
fn text_of(header: &Header) -> String {
    header
        .cells
        .iter()
        .filter_map(|cell| match *cell {
            CellChar::Blank => Some(' '),
            CellChar::Narrow(c) | CellChar::WideLeft(c) => Some(c),
            CellChar::WideRight(_) => None,
        })
        .collect()
}

const fn crumb(columns: Range<usize>, folder: usize) -> Crumb {
    Crumb { columns, folder }
}

#[test]
fn the_panel_takes_a_third_of_the_window_between_its_limits() {
    for (width, panel) in [
        (1200, 400),
        (900, 300),
        (600, 240),
        (2400, 480),
        // Narrower than the narrowest panel: the whole window.
        (200, 200),
        (0, 0),
    ] {
        let layout = Layout::new(area(width, 800), 96, CELL, STRIP);
        assert_eq!(layout.panel(), Rect::new(0, 32, panel, 800), "{width}");
    }
    // At 150 %, from 360 to 720.
    for (width, panel) in [(1800, 600), (900, 360), (3000, 720)] {
        let layout = Layout::new(area(width, 1200), 144, CELL, 18);
        assert_eq!(layout.panel().width(), panel, "{width}");
    }
}

#[test]
fn the_header_the_rows_the_strip_and_the_border_have_their_places() {
    let layout = layout();
    assert_eq!(layout.border(), Rect::new(399, 32, 400, 800));
    assert_eq!(layout.header(), Rect::new(0, 32, 399, 60));
    assert_eq!(layout.line(), Rect::new(0, 60, 399, 61));
    assert_eq!(layout.list(), Rect::new(0, 61, 387, 800));
    assert_eq!(layout.strip(), Rect::new(387, 61, 399, 800));
    assert_eq!(layout.cell(), CELL);
    // 739 pixels: 30 whole rows of 24, and part of another one.
    assert_eq!(layout.rows(), 30);
    assert_eq!(layout.drawn_rows(), 31);
    assert_eq!(layout.row(0), Rect::new(0, 61, 387, 85));
    assert_eq!(layout.row(2), Rect::new(0, 109, 387, 133));
    assert_eq!(layout.row(30), Rect::new(0, 781, 387, 805));
    assert_eq!(layout.icon(2), Rect::new(8, 113, 24, 129));
    assert_eq!(layout.name(2), Rect::new(30, 109, 379, 133));
    // 349 pixels: 49 cells of 7.
    assert_eq!(layout.name_columns(), 49);
    assert_eq!(layout.header_text(), Rect::new(8, 32, 391, 60));
    // 383 pixels: 54 cells.
    assert_eq!(layout.header_columns(), 54);
    assert_eq!(
        layout.crumb(&crumb(3..8, 8)),
        Rect::new(8 + 21 - 2, 35, 8 + 56 + 2, 57)
    );
}

#[test]
fn the_sizes_grow_with_the_scale() {
    // At 150 %: a border of 2, a header of 42, a line of 2, rows of 36, and
    // icons of 24, 12 from the left and 9 from the name.
    let layout = Layout::new(area(1800, 1200), 144, Size::new(11, 24), 18);
    assert_eq!(layout.border(), Rect::new(598, 32, 600, 1200));
    assert_eq!(layout.header(), Rect::new(0, 32, 598, 74));
    assert_eq!(layout.line(), Rect::new(0, 74, 598, 76));
    assert_eq!(layout.strip(), Rect::new(580, 76, 598, 1200));
    assert_eq!(layout.row(1), Rect::new(0, 112, 580, 148));
    assert_eq!(layout.icon(1), Rect::new(12, 118, 36, 142));
    assert_eq!(layout.name(1), Rect::new(45, 112, 568, 148));
}

#[test]
fn a_window_lower_than_the_header_has_no_rows() {
    let layout = Layout::new(area(1200, 50), 96, CELL, STRIP);
    assert_eq!(layout.header(), Rect::new(0, 32, 399, 50));
    assert!(layout.line().is_empty());
    assert!(layout.list().is_empty());
    assert_eq!(layout.rows(), 0);
    assert_eq!(layout.drawn_rows(), 0);
    // And a window narrower than the strip has no room for the names.
    let layout = Layout::new(area(10, 800), 96, CELL, STRIP);
    assert_eq!(layout.list().width(), 0);
    assert_eq!(layout.name_columns(), 0);
    assert_eq!(layout.header_columns(), 0);
}

#[test]
fn what_is_under_a_point() {
    let layout = layout();
    let header = Header::new(r"C:\Users\ana", layout.header_columns());
    let part = |x, y, top, len| layout.part_at(Point::new(x, y), &header, top, len);
    // The rows of the entries, and below the last one, nothing.
    assert_eq!(part(0, 61, 0, 3), Part::Entry(0));
    assert_eq!(part(386, 84, 0, 3), Part::Entry(0));
    assert_eq!(part(10, 85, 0, 3), Part::Entry(1));
    assert_eq!(part(10, 132, 0, 3), Part::Entry(2));
    assert_eq!(part(10, 133, 0, 3), Part::Panel);
    // From the top of the scroll, also in the row cut at the bottom.
    assert_eq!(part(10, 61, 5, 40), Part::Entry(5));
    assert_eq!(part(10, 799, 5, 40), Part::Entry(35));
    assert_eq!(part(387, 100, 0, 3), Part::Strip);
    assert_eq!(part(398, 799, 0, 3), Part::Strip);
    // The border and the line.
    assert_eq!(part(399, 100, 0, 3), Part::Panel);
    assert_eq!(part(10, 60, 0, 3), Part::Panel);
    // The parts of the path, from the left of its text, 8 pixels in, in
    // cells of 7: `C:\` in 0..3, `Users` in 3..8, `\`, and `ana` in 9..12.
    assert_eq!(part(8, 40, 0, 3), Part::Crumb(0));
    assert_eq!(part(28, 40, 0, 3), Part::Crumb(0));
    assert_eq!(part(29, 32, 0, 3), Part::Crumb(1));
    assert_eq!(part(63, 59, 0, 3), Part::Crumb(1));
    assert_eq!(part(64, 40, 0, 3), Part::Panel);
    assert_eq!(part(71, 40, 0, 3), Part::Crumb(2));
    assert_eq!(part(91, 40, 0, 3), Part::Crumb(2));
    assert_eq!(part(92, 40, 0, 3), Part::Panel);
    assert_eq!(part(7, 40, 0, 3), Part::Panel);
    // Outside: the bar, and the terminal.
    assert_eq!(part(10, 31, 0, 3), Part::Outside);
    assert_eq!(part(400, 100, 0, 3), Part::Outside);
    assert_eq!(part(10, 800, 0, 3), Part::Outside);
    // Without a width of cells, the path has no parts under the pointer.
    let flat = Layout::new(area(1200, 800), 96, Size::new(0, 16), STRIP);
    assert_eq!(flat.part_at(Point::new(20, 40), &header, 0, 3), Part::Panel);
}

#[test]
fn the_header_shows_the_whole_path_if_it_fits() {
    let header = Header::new(r"C:\Users\ana", 12);
    assert_eq!(text_of(&header), r"C:\Users\ana");
    assert_eq!(
        header.crumbs,
        [crumb(0..3, 3), crumb(3..8, 8), crumb(9..12, 12)]
    );
    let header = Header::new(r"\\server\share\docs", 40);
    assert_eq!(text_of(&header), r"\\server\share\docs");
    assert_eq!(header.crumbs, [crumb(0..15, 15), crumb(15..19, 19)]);
    // A root.
    let header = Header::new(r"D:\", 40);
    assert_eq!(header.crumbs, [crumb(0..3, 3)]);
    // Wide characters take two cells.
    let header = Header::new(r"C:\日本\語", 40);
    assert_eq!(
        header.crumbs,
        [crumb(0..3, 3), crumb(3..7, 9), crumb(8..10, 13)]
    );
}

#[test]
fn a_long_path_shows_the_last_parts_that_fit() {
    let path = r"C:\Users\ana\source\repos\meiga";
    // 31 cells: with 20, `…\` and the last three parts.
    let header = Header::new(path, 20);
    assert_eq!(text_of(&header), r"…\source\repos\meiga");
    assert_eq!(
        header.crumbs,
        [crumb(2..8, 19), crumb(9..14, 25), crumb(15..20, 31)]
    );
    assert_eq!(&path[..header.crumbs[0].folder], r"C:\Users\ana\source");
    // With one less, the last two.
    assert_eq!(text_of(&Header::new(path, 19)), r"…\repos\meiga");
    assert_eq!(
        text_of(&Header::new(path, 30)),
        r"…\Users\ana\source\repos\meiga"
    );
    // If not even the last one fits after `…\`, only that one, cut.
    let header = Header::new(r"C:\a\averyveryverylongname", 10);
    assert_eq!(text_of(&header), "averyvery…");
    assert_eq!(header.crumbs, [crumb(0..10, 26)]);
    let header = Header::new(r"\\server\share\", 8);
    assert_eq!(text_of(&header), r"\\serve…");
    assert_eq!(header.crumbs, [crumb(0..8, 15)]);
    // Without room, nothing.
    let header = Header::new(r"C:\a", 0);
    assert!(header.cells.is_empty());
}

#[test]
fn this_pc_is_its_name_without_parts() {
    let header = Header::new(THIS_PC, 20);
    assert_eq!(text_of(&header), "This PC");
    assert!(header.crumbs.is_empty());
    assert_eq!(text_of(&Header::new(THIS_PC, 4)), "Thi…");
}

#[test]
fn the_scroll_stays_inside_the_entries() {
    let mut scroll = Scroll::default();
    // 10 whole rows and 25 entries: from 0 to 15.
    assert!(!scroll.set(0, 10, 25));
    assert!(scroll.set(20, 10, 25));
    assert_eq!(scroll.top(), 15);
    assert!(scroll.by(-4, 10, 25));
    assert_eq!(scroll.top(), 11);
    assert!(scroll.by(3, 10, 25));
    assert_eq!(scroll.top(), 14);
    assert!(scroll.by(-100, 10, 25));
    assert_eq!(scroll.top(), 0);
    assert!(!scroll.by(-1, 10, 25));
    // Fewer entries than rows: always from the first one.
    assert!(!scroll.set(3, 10, 5));
    assert!(scroll.set(15, 10, 25));
    assert!(scroll.set(15, 30, 25));
    assert_eq!(scroll.top(), 0);
}

#[test]
fn revealing_an_entry_moves_as_little_as_it_takes() {
    let mut scroll = Scroll::default();
    // In view: it stays.
    assert!(!scroll.reveal(0, 10, 25));
    assert!(!scroll.reveal(9, 10, 25));
    // Below: it goes to the last whole row.
    assert!(scroll.reveal(10, 10, 25));
    assert_eq!(scroll.top(), 1);
    assert!(scroll.reveal(24, 10, 25));
    assert_eq!(scroll.top(), 15);
    // Above: to the first one.
    assert!(scroll.reveal(3, 10, 25));
    assert_eq!(scroll.top(), 3);
    // Without whole rows, it stays.
    assert!(!scroll.reveal(20, 0, 25));
}

#[test]
fn messages_break_at_the_spaces() {
    assert_eq!(
        wrap("Access is denied. (os error 5)", 12),
        ["Access is", "denied. (os", "error 5)"]
    );
    assert_eq!(wrap("Access is denied.", 17), ["Access is denied."]);
    // A word longer than a line breaks where it has to.
    assert_eq!(wrap("abcdefghij kl", 4), ["abcd", "efgh", "ij", "kl"]);
    // Without the spaces at the ends and where it breaks.
    assert_eq!(wrap("  a  b  ", 3), ["a", "b"]);
    assert_eq!(wrap("ab cd", 2), ["ab", "cd"]);
    assert!(wrap("", 10).is_empty());
    assert!(wrap("   ", 10).is_empty());
    // Wide characters take two cells, and each line has a character at
    // least.
    assert_eq!(wrap("日本語", 4), ["日本", "語"]);
    assert_eq!(wrap("日本", 1), ["日", "本"]);
    assert_eq!(wrap("ab", 0), ["a", "b"]);
}
