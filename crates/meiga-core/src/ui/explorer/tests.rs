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
    let mut text = String::new();
    for cell in &header.cells {
        cell.push_to(&mut text);
    }
    text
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
    let row = layout.row(2);
    assert_eq!(layout.icon(row), Rect::new(8, 113, 24, 129));
    assert_eq!(layout.name(row, false), Rect::new(30, 109, 379, 133));
    // 349 pixels: 49 cells of 7.
    assert_eq!(layout.columns(349), 49);
    // The buttons, 4 from the strip and 2 apart, and the name before them.
    assert_eq!(layout.tool(row, Tool::Open), Rect::new(363, 111, 383, 131));
    assert_eq!(layout.tool(row, Tool::Enter), layout.tool(row, Tool::Open));
    assert_eq!(layout.tool(row, Tool::Star), Rect::new(341, 111, 361, 131));
    assert_eq!(layout.name(row, true), Rect::new(30, 109, 337, 133));
    // This PC, as the icons of the rows, and the path after it, as their
    // names, before the buttons, which are above theirs.
    assert_eq!(layout.this_pc(), Rect::new(8, 38, 24, 54));
    assert_eq!(layout.this_pc_highlight(), Rect::new(6, 35, 26, 57));
    assert_eq!(layout.header_text(), Rect::new(30, 32, 337, 60));
    // 307 pixels: 43 cells.
    assert_eq!(layout.header_columns(), 43);
    let header = layout.header();
    assert_eq!(layout.tool(header, Tool::Open), Rect::new(363, 36, 383, 56));
    assert_eq!(layout.tool(header, Tool::Star), Rect::new(341, 36, 361, 56));
    assert_eq!(
        layout.crumb(&crumb(3..8, 8)),
        Rect::new(30 + 21 - 2, 35, 30 + 56 + 2, 57)
    );
    // Without the row of the filter.
    assert!(!layout.is_filtering());
    assert_eq!(layout.filter(), Rect::new(0, 61, 399, 61));
    assert_eq!(layout.filter_line(), Rect::new(0, 61, 399, 61));
    // Nor favourites.
    assert_eq!(layout.favorite_rows(), 0);
    assert!(layout.favorites().is_empty());
    assert!(layout.favorites_line().is_empty());
}

#[test]
fn the_favourites_go_above_the_header_up_to_a_third_of_the_panel() {
    let layout = layout().with_favorites(2);
    // Two rows of 24, as the ones of the entries, and a line.
    assert_eq!(layout.favorite_rows(), 2);
    assert_eq!(layout.favorites(), Rect::new(0, 32, 387, 80));
    assert_eq!(layout.favorites_line(), Rect::new(0, 80, 399, 81));
    assert_eq!(layout.favorites_strip(), Rect::new(387, 32, 399, 80));
    let row = layout.favorite_row(1);
    assert_eq!(row, Rect::new(0, 56, 387, 80));
    assert_eq!(layout.icon(row), Rect::new(8, 60, 24, 76));
    assert_eq!(layout.tool(row, Tool::Star), Rect::new(341, 58, 361, 78));
    // The rest is the same, 49 pixels below.
    let down = |rect: Rect| rect.offset(Point::new(0, 49));
    let without = self::layout();
    assert_eq!(layout.panel(), without.panel());
    assert_eq!(layout.header(), down(without.header()));
    assert_eq!(layout.this_pc(), down(without.this_pc()));
    assert_eq!(layout.header_text(), down(without.header_text()));
    assert_eq!(layout.line(), down(without.line()));
    assert_eq!(layout.list(), Rect::new(0, 110, 387, 800));
    // It keeps them with the filter and the note, and they keep them.
    let all = layout.with_filter(true).with_note(1);
    assert_eq!(all.favorites(), layout.favorites());
    assert_eq!(all.filter(), Rect::new(0, 110, 399, 138));
    assert_eq!(
        all.with_favorites(0),
        without.with_filter(true).with_note(1)
    );
    // 768 pixels, without the 29 of the header: 10 rows in a third of 739.
    let many = without.with_favorites(50);
    assert_eq!(many.favorite_rows(), 10);
    assert_eq!(many.favorites(), Rect::new(0, 32, 387, 272));
    assert_eq!(without.with_favorites(10).favorites(), many.favorites());
    // In a panel where not even one fits in its third, none.
    let low = Layout::new(area(1200, 32 + 29 + 71), 96, CELL, STRIP).with_favorites(3);
    assert_eq!(low.favorite_rows(), 0);
    assert!(low.favorites_line().is_empty());
    assert_eq!(low.header(), without.header());
    let enough = Layout::new(area(1200, 32 + 29 + 72), 96, CELL, STRIP).with_favorites(3);
    assert_eq!(enough.favorite_rows(), 1);
}

#[test]
fn the_row_of_the_filter_goes_between_the_header_and_the_rows() {
    let layout = layout().with_filter(true);
    assert!(layout.is_filtering());
    assert_eq!(layout.header(), Rect::new(0, 32, 399, 60));
    assert_eq!(layout.line(), Rect::new(0, 60, 399, 61));
    assert_eq!(layout.filter(), Rect::new(0, 61, 399, 89));
    assert_eq!(layout.filter_line(), Rect::new(0, 89, 399, 90));
    assert_eq!(layout.list(), Rect::new(0, 90, 387, 800));
    assert_eq!(layout.strip(), Rect::new(387, 90, 399, 800));
    // 710 pixels: 29 whole rows, and part of another one.
    assert_eq!(layout.rows(), 29);
    assert_eq!(layout.drawn_rows(), 30);
    assert_eq!(layout.row(0), Rect::new(0, 90, 387, 114));
    // Its icon and its text where the rows have theirs.
    assert_eq!(layout.filter_icon(), Rect::new(8, 67, 24, 83));
    assert_eq!(layout.filter_text(), Rect::new(30, 61, 391, 89));
    assert_eq!(layout.filter_columns(), 51);
    // Nothing goes anywhere there.
    let header = Header::new(r"C:\Users\ana", layout.header_columns());
    let part = |x, y| layout.part_at(Point::new(x, y), &header, 0, 0, 3);
    assert_eq!(part(40, 70), Part::Panel);
    assert_eq!(part(370, 70), Part::Panel);
    assert_eq!(part(40, 89), Part::Panel);
    assert_eq!(part(40, 90), Part::Entry(0));
    // And back without it.
    assert_eq!(layout.with_filter(false), self::layout());
    assert_eq!(layout.with_filter(true), layout);
    // A window that only has room for the header and the row of the filter.
    let layout = Layout::new(area(1200, 80), 96, CELL, STRIP).with_filter(true);
    assert_eq!(layout.filter(), Rect::new(0, 61, 399, 80));
    assert!(layout.filter_line().is_empty());
    assert!(layout.list().is_empty());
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
    let row = layout.row(1);
    assert_eq!(row, Rect::new(0, 112, 580, 148));
    assert_eq!(layout.icon(row), Rect::new(12, 118, 36, 142));
    assert_eq!(layout.name(row, false), Rect::new(45, 112, 568, 148));
    // Buttons of 30, 6 from the strip and 3 apart.
    assert_eq!(layout.tool(row, Tool::Open), Rect::new(544, 115, 574, 145));
    assert_eq!(layout.tool(row, Tool::Star), Rect::new(511, 115, 541, 145));
    assert_eq!(layout.name(row, true).right, 505);
    assert_eq!(layout.this_pc(), Rect::new(12, 41, 36, 65));
    assert_eq!(layout.header_text().left, 45);
    // And a row of the filter of 42, with a line of 2.
    let layout = layout.with_filter(true);
    assert_eq!(layout.filter(), Rect::new(0, 76, 598, 118));
    assert_eq!(layout.filter_line(), Rect::new(0, 118, 598, 120));
    assert_eq!(layout.filter_icon(), Rect::new(12, 85, 36, 109));
    assert_eq!(layout.filter_text().left, 45);
    assert_eq!(layout.row(0).top, 120);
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
    assert_eq!(layout.name(layout.row(0), false).width(), 0);
    assert_eq!(layout.name(layout.row(0), true).width(), 0);
    assert_eq!(layout.header_columns(), 0);
}

#[test]
fn what_is_under_a_point() {
    let layout = layout();
    let header = Header::new(r"C:\Users\ana", layout.header_columns());
    let part = |x, y, top, len| layout.part_at(Point::new(x, y), &header, 0, top, len);
    // The rows of the entries, and below the last one, nothing.
    assert_eq!(part(0, 61, 0, 3), Part::Entry(0));
    assert_eq!(part(339, 84, 0, 3), Part::Entry(0));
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
    // This PC, with its highlight, from 6 to 26 and from 35 to 57.
    assert_eq!(part(6, 35, 0, 3), Part::ThisPc);
    assert_eq!(part(25, 56, 0, 3), Part::ThisPc);
    assert_eq!(part(5, 40, 0, 3), Part::Panel);
    assert_eq!(part(26, 40, 0, 3), Part::Panel);
    assert_eq!(part(10, 34, 0, 3), Part::Panel);
    assert_eq!(part(10, 57, 0, 3), Part::Panel);
    // The parts of the path, from the left of its text, 30 pixels in, in
    // cells of 7: `C:\` in 0..3, `Users` in 3..8, `\`, and `ana` in 9..12.
    assert_eq!(part(30, 40, 0, 3), Part::Crumb(0));
    assert_eq!(part(50, 40, 0, 3), Part::Crumb(0));
    assert_eq!(part(51, 32, 0, 3), Part::Crumb(1));
    assert_eq!(part(85, 59, 0, 3), Part::Crumb(1));
    assert_eq!(part(86, 40, 0, 3), Part::Panel);
    assert_eq!(part(93, 40, 0, 3), Part::Crumb(2));
    assert_eq!(part(113, 40, 0, 3), Part::Crumb(2));
    assert_eq!(part(114, 40, 0, 3), Part::Panel);
    assert_eq!(part(29, 40, 0, 3), Part::Panel);
    // Outside: the bar, and the terminal.
    assert_eq!(part(10, 31, 0, 3), Part::Outside);
    assert_eq!(part(400, 100, 0, 3), Part::Outside);
    assert_eq!(part(10, 800, 0, 3), Part::Outside);
    // Without a width of cells, the path has no parts under the pointer.
    let flat = Layout::new(area(1200, 800), 96, Size::new(0, 16), STRIP);
    assert_eq!(
        flat.part_at(Point::new(40, 40), &header, 0, 0, 3),
        Part::Panel
    );
    // In This PC, its icon goes nowhere.
    let header = Header::new(THIS_PC, layout.header_columns());
    assert_eq!(
        layout.part_at(Point::new(10, 40), &header, 0, 0, 3),
        Part::Panel
    );
}

#[test]
fn the_buttons_are_as_high_as_their_rows_and_go_to_the_strip() {
    let layout = layout().with_favorites(2);
    let header = Header::new(r"C:\Users\ana", layout.header_columns());
    let part = |x, y| layout.part_at(Point::new(x, y), &header, 3, 5, 7);
    // From the middle of the gap between them, in the whole height of the
    // rows: of the favourites, from the fourth one, which shows first; of the
    // header; and of the entries, from the sixth one, which shows first.
    for (top, bottom, row, star, last) in [
        (
            32,
            55,
            Part::Favorite(3),
            Part::FavoriteTool(3, Tool::Star),
            Part::FavoriteTool(3, Tool::Enter),
        ),
        (
            56,
            79,
            Part::Favorite(4),
            Part::FavoriteTool(4, Tool::Star),
            Part::FavoriteTool(4, Tool::Enter),
        ),
        (
            81,
            108,
            Part::Panel,
            Part::HeaderTool(Tool::Star),
            Part::HeaderTool(Tool::Open),
        ),
        (
            110,
            133,
            Part::Entry(5),
            Part::EntryTool(5, Tool::Star),
            Part::EntryTool(5, Tool::Open),
        ),
        (
            134,
            157,
            Part::Entry(6),
            Part::EntryTool(6, Tool::Star),
            Part::EntryTool(6, Tool::Open),
        ),
    ] {
        for y in [top, bottom] {
            assert_eq!(part(339, y), row, "{y}");
            assert_eq!(part(340, y), star, "{y}");
            assert_eq!(part(361, y), star, "{y}");
            assert_eq!(part(362, y), last, "{y}");
            assert_eq!(part(386, y), last, "{y}");
        }
    }
    // Not in the lines, in the rows without entries, nor on the right of the
    // favourites and of the header, where the entries have their strip.
    for (x, y) in [(370, 80), (370, 109), (370, 158), (390, 40), (390, 90)] {
        assert_eq!(part(x, y), Part::Panel, "{x}, {y}");
    }
    // This PC is not a folder: it has none, but its drives do.
    let header = Header::new(THIS_PC, layout.header_columns());
    let part = |x, y| layout.part_at(Point::new(x, y), &header, 0, 0, 7);
    assert_eq!(part(370, 90), Part::Panel);
    assert_eq!(part(345, 90), Part::Panel);
    assert_eq!(part(370, 110), Part::EntryTool(0, Tool::Open));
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
    assert!(!header.this_pc);
    assert_eq!(text_of(&Header::new(THIS_PC, 4)), "Thi…");
    // Everywhere else, This PC goes there.
    assert!(Header::new(r"C:\", 20).this_pc);
    assert!(Header::new(r"\\server\share\", 0).this_pc);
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
    // By grapheme clusters, with the cells of the terminal: never between
    // a letter and its accent, nor inside an emoji.
    assert_eq!(
        wrap("e\u{301}e\u{301}e\u{301}", 2),
        ["e\u{301}e\u{301}", "e\u{301}"]
    );
    assert_eq!(wrap("a\u{2764}\u{FE0F}", 2), ["a", "\u{2764}\u{FE0F}"]);
    let thumb = "\u{1F44D}\u{1F3FD}";
    assert_eq!(wrap(&format!("{thumb}{thumb}"), 3), [thumb, thumb]);
    assert_eq!(wrap(thumb, 1), [thumb]);
}

#[test]
fn a_note_goes_at_the_bottom_and_the_rows_end_above_it() {
    let layout = layout().with_note(2);
    // Two lines of 16, with 4 above and below them, and the line above.
    assert_eq!(layout.note_lines(), 2);
    assert_eq!(layout.note(), Rect::new(0, 760, 399, 800));
    assert_eq!(layout.note_line(), Rect::new(0, 759, 399, 760));
    assert_eq!(layout.list(), Rect::new(0, 61, 387, 759));
    assert_eq!(layout.strip(), Rect::new(387, 61, 399, 759));
    // 698 pixels: 29 whole rows.
    assert_eq!(layout.rows(), 29);
    assert_eq!(layout.note_text(0), Rect::new(8, 764, 391, 780));
    assert_eq!(layout.note_text(1), Rect::new(8, 780, 391, 796));
    // 383 pixels: 54 cells of 7.
    assert_eq!(layout.note_columns(), 54);
    // The note has nothing to point at.
    let header = Header::new(r"C:\x", layout.header_columns());
    assert_eq!(
        layout.part_at(Point::new(100, 770), &header, 0, 0, 100),
        Part::Panel
    );
    // The filter keeps the note, and the note the filter.
    let both = layout.with_filter(true);
    assert_eq!(both.note(), layout.note());
    assert_eq!(both.with_note(0), self::layout().with_filter(true));
    assert_eq!(layout.with_note(0), self::layout());
    // In a panel too short, the note never takes the room of the filter.
    let short = Layout::new(area(1200, 120), 96, CELL, STRIP)
        .with_filter(true)
        .with_note(3);
    assert_eq!(short.filter(), Rect::new(0, 61, 399, 89));
    assert_eq!(short.note(), Rect::new(0, 90, 399, 120));
    assert_eq!(short.list().height(), 0);
}
