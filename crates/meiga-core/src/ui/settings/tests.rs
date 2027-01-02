use super::*;
use crate::config::parse;
use crate::environment::Environment;
use crate::profile::Profiles;
use crate::settings::Settings;

/// The cells of the text of the bar at a scale of 100 %, and at others.
const CELL: Size = Size::new(7, 16);
const SCALES: [(u32, Size); 4] = [
    (96, CELL),
    (120, Size::new(8, 20)),
    (144, Size::new(10, 24)),
    (168, Size::new(12, 28)),
];
/// The strip of the scroll bar at 100 %.
const STRIP: u32 = 12;
/// The page of a window of 1000 by 700, below its bar.
const PAGE: Rect = Rect::new(0, 36, 1000, 700);

/// The rows of `section` with a file with this text.
fn rows(text: &str, section: Section) -> Vec<Row> {
    let (config, problems) = parse(text.as_bytes()).unwrap();
    assert_eq!(problems, []);
    let (profiles, _) = Profiles::merge(Vec::new(), &config, &Environment::default());
    Settings {
        config: &config,
        profiles: &profiles,
        font: "Cascadia Mono",
    }
    .rows(section)
}

/// The page over `page` at 100 % with `rows` in `section`.
fn page_of(page: Rect, section: Section, rows: &[Row]) -> Layout {
    let content = Content {
        section,
        rows,
        waiting: None,
        status: "",
    };
    Layout::new(page, 96, CELL, STRIP, &content)
}

/// The page of [`PAGE`] with `section` of a file with this text.
fn page(text: &str, section: Section) -> Layout {
    page_of(PAGE, section, &rows(text, section))
}

/// Where the row of `action` goes among the ones of the shortcuts.
fn action(rows: &[Row], label: &str) -> usize {
    rows.iter().position(|row| row.label == label).unwrap()
}

fn items(layout: &Layout, index: usize) -> Vec<(Item, Rect)> {
    layout.items(index).collect()
}

#[test]
fn the_column_has_the_title_the_sections_and_the_file() {
    let layout = page("", Section::Appearance);
    // The longest text is the one of the file, with 16 cells.
    assert_eq!(layout.column(), Rect::new(0, 36, 142, 700));
    assert_eq!(layout.divider(), Rect::new(142, 36, 143, 700));
    assert_eq!(layout.title(), Rect::new(15, 36, 127, 76));
    let sections = Section::ALL.map(|section| layout.section(section));
    assert_eq!(
        sections,
        [
            Rect::new(0, 76, 142, 108),
            Rect::new(0, 108, 142, 140),
            Rect::new(0, 140, 142, 172),
            Rect::new(0, 172, 142, 204),
        ]
    );
    let [first, ..] = sections;
    assert_eq!(layout.highlight(first), Rect::new(4, 78, 138, 106));
    assert_eq!(layout.item_text(first), Rect::new(15, 78, 127, 106));
    assert_eq!(layout.mark(first), Rect::new(4, 84, 7, 100));
    // The space below its highlight is the one on its sides.
    assert_eq!(layout.file(), Rect::new(0, 666, 142, 698));
    assert_eq!(layout.highlight(layout.file()), Rect::new(4, 668, 138, 696));
}

#[test]
fn in_a_low_window_the_file_goes_below_the_sections() {
    let layout = page_of(Rect::new(0, 36, 1000, 180), Section::Terminal, &[]);
    let [.., last] = Section::ALL.map(|section| layout.section(section));
    assert_eq!(layout.file().top, last.bottom);
}

#[test]
fn the_rows_go_after_the_column_up_to_their_widest() {
    let layout = page("", Section::Appearance);
    assert_eq!(layout.view(), Rect::new(143, 36, 1000, 700));
    assert_eq!(layout.strip(), Rect::new(988, 36, 1000, 700));
    assert_eq!(layout.rows(), 0..10);
    // From 16 after the line, and 640 wide.
    assert_eq!(layout.row(0), Rect::new(159, 38, 799, 84));
    for index in 1..10 {
        let (above, room) = (layout.row(index - 1), layout.row(index));
        assert_eq!(room.top, above.bottom);
        assert_eq!((room.left, room.right), (159, 799));
        let line = Rect {
            bottom: room.top + 1,
            ..room
        };
        assert_eq!(layout.line(index), line);
    }
    // Nothing goes above the first one, nor a line.
    assert_eq!(layout.intro().0, [""; 0]);
    assert!(layout.line(0).is_empty());

    // In a narrower window they reach the space on the right, where the bar
    // goes, which is wider than the strip.
    let window = Rect::new(0, 36, 700, 700);
    let narrow = page_of(window, Section::Appearance, &rows("", Section::Appearance));
    assert_eq!((narrow.row(0).left, narrow.row(0).right), (159, 684));
    // A strip that is wider than that space takes the room that it needs.
    let content = Content {
        section: Section::Appearance,
        rows: &rows("", Section::Appearance),
        waiting: None,
        status: "",
    };
    let wide = Layout::new(window, 96, CELL, 20, &content);
    assert_eq!(wide.row(0).right, 680);
    assert_eq!(wide.strip().left, 680);
}

#[test]
fn the_themes_go_below_their_text_in_cards() {
    let layout = page("", Section::Appearance);
    let (label, note, at) = layout.text(2);
    assert_eq!(label, ["Dark theme"]);
    assert_eq!(
        note,
        ["The ones of your own go in config.toml, as [[themes]]."]
    );
    assert_eq!(at, Rect::new(159, 148, 799, 180));
    let card = |index, left, top| {
        let room = Rect::new(left, top, left + 154, top + 56);
        (Item::Card(index), room)
    };
    assert_eq!(
        items(&layout, 2),
        [
            card(0, 159, 188),
            card(1, 321, 188),
            card(2, 483, 188),
            card(3, 645, 188)
        ]
    );
    // The ones of the light mode are as wide, though there is only one.
    assert_eq!(layout.text(3).0, ["Light theme"]);
    assert_eq!(items(&layout, 3), [card(0, 159, 305)]);

    let room = Rect::new(159, 188, 313, 244);
    assert_eq!(layout.card_name(room), Rect::new(169, 196, 303, 212));
    let swatches = layout.swatches(room);
    assert_eq!(swatches[0], Rect::new(169, 224, 179, 234));
    assert_eq!(swatches[1], Rect::new(185, 224, 195, 234));
    assert_eq!(swatches[5], Rect::new(249, 224, 259, 234));
}

#[test]
fn the_cards_take_the_lines_that_they_need() {
    let own = |name: &str| {
        format!(
            "[[themes]]\nname = \"{name}\"\nbackground = \"#101010\"\nforeground = \"#f0f0f0\"\n"
        )
    };
    let text = [own("one"), own("two")].concat();
    let rows = rows(&text, Section::Appearance);
    let layout = page_of(PAGE, Section::Appearance, &rows);
    let at = |item| layout.item(2, item).unwrap();
    // The fifth and the sixth ones go below the first two, 8 from them.
    assert_eq!(
        at(Item::Card(4)),
        at(Item::Card(0)).offset(Point::new(0, 64))
    );
    assert_eq!(
        at(Item::Card(5)),
        at(Item::Card(1)).offset(Point::new(0, 64))
    );
    assert_eq!(layout.item(2, Item::Card(6)), None);
    assert_eq!(layout.row(2).bottom, at(Item::Card(5)).bottom + 10);

    // They are never wider than 160, nor narrower than 136 if there is room
    // for one.
    for (width, columns, card) in [
        (454, 1, 160),
        (455, 2, 136),
        (598, 2, 160),
        (599, 3, 136),
        (742, 3, 160),
        (743, 4, 136),
        (1000, 4, 154),
    ] {
        let window = Rect::new(0, 36, width, 700);
        let layout = page_of(window, Section::Appearance, &rows);
        let first = layout.item(2, Item::Card(0)).unwrap();
        let in_line = layout
            .items(2)
            .filter(|(_, room)| room.top == first.top)
            .count();
        assert_eq!((in_line, first.width()), (columns, card), "{width}");
    }
}

#[test]
fn a_control_goes_on_the_right_in_the_middle_of_its_row() {
    let layout = page("", Section::Appearance);
    // A switch, next to two lines of text.
    let (label, note, at) = layout.text(4);
    assert_eq!((label.len(), note.len()), (1, 1));
    assert_eq!(layout.row(4), Rect::new(159, 371, 799, 424));
    assert_eq!(at, Rect::new(159, 382, 743, 414));
    let switch = Rect::new(759, 388, 799, 408);
    assert_eq!(items(&layout, 4), [(Item::Switch, switch)]);
    assert_eq!(layout.knob(switch, false), Rect::new(763, 392, 775, 404));
    assert_eq!(layout.knob(switch, true), Rect::new(783, 392, 795, 404));

    // A list.
    let list = Rect::new(599, 438, 799, 464);
    assert_eq!(items(&layout, 5), [(Item::List, list)]);
    assert_eq!(layout.chevron(list), Rect::new(783, 449, 791, 453));
    assert_eq!(layout.list_text(list), Rect::new(607, 438, 775, 464));

    // A number, between its two buttons.
    let (less, more) = (Rect::new(683, 491, 709, 517), Rect::new(773, 491, 799, 517));
    assert_eq!(items(&layout, 6), [(Item::Less, less), (Item::More, more)]);
    assert_eq!(layout.number(6), Rect::new(683, 491, 799, 517));
    assert_eq!(layout.glyph(less), Rect::new(691, 499, 700, 508));
}

#[test]
fn a_control_higher_than_its_text_leaves_it_in_the_middle() {
    let row = Row {
        label: "Font size".to_owned(),
        note: "",
        control: Control::Number {
            text: "12 pt".to_owned(),
            less: None,
            more: None,
        },
    };
    let layout = page_of(PAGE, Section::Appearance, &[row]);
    assert_eq!(layout.number(0), Rect::new(683, 48, 799, 74));
    assert_eq!(layout.text(0).2, Rect::new(159, 53, 667, 69));
    assert_eq!(layout.row(0).bottom, 84);
}

#[test]
fn a_shortcut_is_a_chip_with_its_cross() {
    let rows = rows("", Section::Shortcuts);
    let layout = page_of(PAGE, Section::Shortcuts, &rows);
    // What the section says of its rows goes above them.
    let (intro, at) = layout.intro();
    assert_eq!(intro.len(), 2);
    assert_eq!(at, Rect::new(159, 48, 799, 80));
    assert_eq!(layout.row(0).top, 90);
    assert_eq!(layout.line(0), Rect::new(159, 90, 799, 91));

    let widest = rows.iter().map(|row| text::width(&row.label)).max();
    let labels = coord(widest.unwrap() as u64 * 7);
    let start = 159 + labels + 16;
    let new_tab = action(&rows, "New tab");
    assert_eq!(new_tab, 0);
    // «Ctrl+Shift+T», 12 cells: 8 + 84 + 3 + 16 + 3.
    let chip = Rect::new(start, 96, start + 114, 118);
    let cross = Rect::new(start + 95, 99, start + 111, 115);
    let add = Rect::new(start + 120, 96, start + 142, 118);
    assert_eq!(
        items(&layout, new_tab),
        [
            (Item::Chord(0), chip),
            (Item::Remove(0), cross),
            (Item::Add, add),
        ]
    );
    assert_eq!(
        layout.chip_text(chip, Some(cross)),
        Rect::new(start + 8, 96, start + 92, 118)
    );
    assert_eq!(
        layout.chip_text(add, None),
        Rect::new(start + 128, 96, start + 134, 118)
    );
    assert_eq!(
        layout.glyph(cross),
        Rect::new(start + 98, 102, start + 107, 111)
    );
    // The label goes level with them, and their row is lower than the others.
    let (label, note, at) = layout.text(new_tab);
    assert_eq!((label, note.len()), (&["New tab".to_owned()][..], 0));
    assert_eq!(at, Rect::new(159, 99, 159 + labels, 115));
    assert_eq!(layout.row(new_tab), Rect::new(159, 90, 799, 123));
}

#[test]
fn the_shortcuts_of_an_action_take_the_lines_that_they_need() {
    let text = "[shortcuts]\n\"Ctrl+Alt+1\" = \"new_tab\"\n\"Ctrl+Alt+2\" = \"new_tab\"\n\
                \"Ctrl+Alt+3\" = \"new_tab\"\n\"Ctrl+Alt+4\" = \"new_tab\"\n";
    let rows = rows(text, Section::Shortcuts);
    let layout = page_of(PAGE, Section::Shortcuts, &rows);
    let new_tab = action(&rows, "New tab");
    let shown: Vec<(Item, Point, u32)> = layout
        .items(new_tab)
        .filter(|(item, _)| !matches!(item, Item::Remove(_)))
        .map(|(item, room)| (item, Point::new(room.left, room.top), room.width()))
        .collect();
    let (left, top) = (shown[0].1.x, shown[0].1.y);
    // The ones of the file go first, and then what goes back to the ones of
    // meiga, at the end.
    assert!(matches!(shown.last(), Some((Item::Reset, _, 51))));
    for (index, (_, at, width)) in shown.iter().enumerate() {
        let end = at.x + coord((*width).into());
        assert!(end <= 799, "{index}");
        let Some((_, next, wide)) = shown.get(index + 1) else {
            continue;
        };
        if next.y == at.y {
            assert_eq!(next.x, end + 6, "{index}");
        } else {
            assert_eq!((next.x, next.y), (left, at.y + 28), "{index}");
            assert!(end + 6 + coord((*wide).into()) > 799, "{index}");
        }
    }
    let lines = (shown.last().unwrap().1.y - top) / 28 + 1;
    assert_eq!(lines, 2);
    // The label stays with the first one.
    assert_eq!(layout.text(new_tab).2.top, top + 3);
    assert_eq!(layout.row(new_tab).bottom, top + 28 + 22 + 5);
}

#[test]
fn a_shortcut_goes_to_the_next_line_only_if_it_does_not_fit() {
    let rows = rows("", Section::Shortcuts);
    let Control::Keys { chords, .. } = &rows[action(&rows, "New tab")].control else {
        panic!("{:?}", rows[0]);
    };
    let at = Scale {
        dpi: 96,
        cell: CELL,
    };
    // «Ctrl+Shift+T», of 114 pixels, and the +, of 22, with 6 between them.
    for (room, expected) in [
        (142, [Rect::new(0, 0, 114, 22), Rect::new(120, 0, 142, 22)]),
        (141, [Rect::new(0, 0, 114, 22), Rect::new(0, 28, 22, 50)]),
        // The first one has nothing to gain in the next line: it loses what
        // does not fit.
        (113, [Rect::new(0, 0, 113, 22), Rect::new(0, 28, 22, 50)]),
    ] {
        let items = chips(at, chords, false, None, (0, room), 0);
        let [(Item::Chord(0), chord), _, (Item::Add, add)] = items[..] else {
            panic!("{items:?}");
        };
        assert_eq!([chord, add], expected, "{room}");
    }
}

#[test]
fn the_shortcut_that_waits_for_its_keys_says_so() {
    let rows = rows("", Section::Shortcuts);
    let row = action(&rows, "New tab");
    let waits = |item| {
        let content = Content {
            section: Section::Shortcuts,
            rows: &rows,
            waiting: Some((row, item)),
            status: "",
        };
        items(&Layout::new(PAGE, 96, CELL, STRIP, &content), row)
    };
    let before = items(&page_of(PAGE, Section::Shortcuts, &rows), row);
    let press = 15 * 7 + 16;
    // In the place of the one that changes, without its ×.
    let [(Item::Chord(0), chip), (Item::Add, _)] = waits(Item::Chord(0))[..] else {
        panic!("{:?}", waits(Item::Chord(0)));
    };
    assert_eq!((chip.left, chip.width()), (before[0].1.left, press));
    // In the one of the +, for a new one.
    let [first, cross, (Item::Add, chip)] = waits(Item::Add)[..] else {
        panic!("{:?}", waits(Item::Add));
    };
    assert_eq!([first, cross], before[..2]);
    assert_eq!((chip.left, chip.width()), (before[2].1.left, press));
    // Another row is as it was.
    let content = Content {
        section: Section::Shortcuts,
        rows: &rows,
        waiting: Some((row, Item::Add)),
        status: "",
    };
    let layout = Layout::new(PAGE, 96, CELL, STRIP, &content);
    let other = page_of(PAGE, Section::Shortcuts, &rows);
    assert_eq!(items(&layout, row + 1), items(&other, row + 1));
}

#[test]
fn where_the_rows_are_narrow_the_controls_go_below_the_text() {
    // The narrowest window with a bar.
    let window = Rect::new(0, 36, 459, 700);
    let layout = page_of(window, Section::Terminal, &rows("", Section::Terminal));
    let room = layout.row(0);
    assert_eq!((room.left, room.right), (159, 443));
    let (.., text) = layout.text(0);
    let list = layout.item(0, Item::List).unwrap();
    assert_eq!(list, Rect::new(159, text.bottom + 8, 359, text.bottom + 34));
    assert_eq!(room.bottom, list.bottom + 10);
    // A switch still has room on the right, though its text needs more lines.
    let switch = layout.item(1, Item::Switch).unwrap();
    assert_eq!((switch.left, switch.right), (403, 443));
    let (label, note, text) = layout.text(1);
    assert_eq!(text.right, 387);
    assert_eq!((label.len(), note.len()), (2, 2));

    let rows = rows("", Section::Shortcuts);
    let layout = page_of(window, Section::Shortcuts, &rows);
    let (.., text) = layout.text(0);
    let chip = layout.item(0, Item::Chord(0)).unwrap();
    assert_eq!((chip.left, chip.top), (159, text.bottom + 8));

    // The narrowest rows with room on the right.
    for (width, beside) in [(622, false), (623, true)] {
        let window = Rect::new(0, 36, width, 700);
        let layout = page_of(window, Section::Shortcuts, &rows);
        let (.., text) = layout.text(0);
        let chip = layout.item(0, Item::Chord(0)).unwrap();
        assert_eq!(chip.left > text.right, beside, "{width}");
        assert_eq!(chip.top < text.bottom, beside, "{width}");
    }
}

#[test]
fn a_long_label_does_not_take_more_than_half_of_the_row() {
    let mut rows = rows("", Section::Shortcuts);
    rows[1].label = "An action whose title needs a lot of room to say what it does".to_owned();
    let layout = page_of(PAGE, Section::Shortcuts, &rows);
    let (label, _, text) = layout.text(1);
    assert_eq!((label.len(), text.width()), (2, 320));
    assert_eq!(layout.item(1, Item::Chord(0)).unwrap().left, 159 + 320 + 16);
    // Its row is as high as it needs.
    assert_eq!(layout.row(1).bottom, text.bottom + 5);
}

#[test]
fn what_the_page_says_goes_at_the_bottom_and_the_rows_end_above_it() {
    let rows = rows("", Section::Appearance);
    let status = "Line 3 of config.toml has something that meiga does not understand: \
                  change it there, and the page will follow.";
    let content = Content {
        section: Section::Appearance,
        rows: &rows,
        waiting: None,
        status,
    };
    let layout = Layout::new(PAGE, 96, CELL, STRIP, &content);
    let (lines, at) = layout.status();
    assert_eq!(lines.join(" "), status);
    assert_eq!(lines.len(), 2);
    assert_eq!(at, Rect::new(159, 660, 799, 700));
    assert_eq!(layout.status_line(), Rect::new(143, 651, 1000, 652));
    assert_eq!(layout.view(), Rect::new(143, 36, 1000, 651));
    assert_eq!(layout.strip().bottom, 651);
    assert_eq!(layout.part_at(Point::new(300, 660)), Part::Page);
    // The column is as it was.
    assert_eq!(layout.column(), Rect::new(0, 36, 142, 700));

    let without = page("", Section::Appearance);
    assert_eq!(without.status().0, [""; 0]);
    assert!(without.status_line().is_empty());
}

#[test]
fn the_rows_scroll_as_far_as_they_go() {
    let rows = rows("", Section::Shortcuts);
    let mut layout = page_of(PAGE, Section::Shortcuts, &rows);
    let top = layout.row(0);
    let last = layout.last_offset();
    assert!(last > 0);
    assert!(!layout.scroll_by(-10));
    assert!(layout.scroll_by(32));
    assert_eq!(layout.offset(), 32);
    assert_eq!(layout.row(0), top.offset(Point::new(0, -32)));
    assert_eq!(layout.intro().1.top, 48 - 32);
    let chip = layout.item(0, Item::Chord(0)).unwrap();
    assert_eq!(chip.top, 96 - 32);

    // At the end, the last one ends with the view.
    assert!(layout.scroll_by(i32::MAX));
    assert_eq!(layout.offset(), last);
    assert_eq!(layout.row(rows.len() - 1).bottom, 700);
    assert_eq!(layout.rows().end, rows.len());
    assert!(layout.rows().start > 0);
    assert!(!layout.scroll_to(last + 1));
    assert!(layout.scroll_to(-5));
    assert_eq!(layout.offset(), 0);

    // The rows of the view are the ones that show, also in part.
    layout.scroll_to(100);
    let shown = layout.rows();
    for index in 0..rows.len() {
        let is_in_view = layout.row(index).intersects(layout.view());
        assert_eq!(shown.contains(&index), is_in_view, "{index}");
    }

    // What fits does not scroll.
    let mut fits = page("", Section::Appearance);
    assert_eq!(fits.last_offset(), 0);
    assert!(!fits.scroll_by(1));
}

#[test]
fn a_row_shows_whole_when_the_keyboard_goes_to_it() {
    let rows = rows("", Section::Shortcuts);
    let mut layout = page_of(PAGE, Section::Shortcuts, &rows);
    let view = layout.view();
    let last = rows.len() - 1;
    // One that shows does not move.
    assert!(!layout.reveal(3, Item::Add));
    // From above and from below, only what it needs.
    assert!(layout.reveal(last, Item::Add));
    assert_eq!(layout.row(last).bottom, view.bottom);
    assert!(layout.reveal(10, Item::Add));
    assert_eq!(layout.row(10).top, view.top);
    // The first one comes with what goes above it.
    assert!(layout.reveal(0, Item::Add));
    assert_eq!(layout.offset(), 0);
    // There is no such row.
    assert!(!layout.reveal(rows.len(), Item::Add));

    // In a view lower than the row, what matters is the part.
    let window = Rect::new(0, 36, 1000, 76);
    let rows = super::tests::rows("", Section::Appearance);
    let mut layout = page_of(window, Section::Appearance, &rows);
    assert!(layout.reveal(2, Item::Card(2)));
    let card = layout.item(2, Item::Card(2)).unwrap();
    assert_eq!(card.top, layout.view().top);
    assert!(layout.reveal(4, Item::Switch));
    let switch = layout.item(4, Item::Switch).unwrap();
    assert!(layout.view().contains(switch));
    // The part that it says: in a narrow page, the last card goes below the
    // first ones.
    let window = Rect::new(0, 36, 500, 112);
    let mut layout = page_of(window, Section::Appearance, &rows);
    assert!(layout.reveal(2, Item::Card(3)));
    let [first, last] = [0, 3].map(|card| layout.item(2, Item::Card(card)).unwrap());
    assert!(last.top >= first.bottom);
    assert!(layout.view().contains(last));

    // One that is just as high as the view shows whole.
    let height = layout.row(7).height() as i32;
    let window = Rect::new(0, 36, 500, 36 + height);
    let mut layout = page_of(window, Section::Appearance, &rows);
    assert!(layout.reveal(7, Item::Less));
    assert_eq!(layout.row(7).top, layout.view().top);
    assert_eq!(layout.row(7).bottom, layout.view().bottom);
}

#[test]
fn the_pointer_is_on_what_it_can_press() {
    let rows = rows("", Section::Shortcuts);
    let mut layout = page_of(PAGE, Section::Shortcuts, &rows);
    layout.scroll_to(100);
    let middle = |room: Rect| {
        Point::new(
            i32::midpoint(room.left, room.right),
            i32::midpoint(room.top, room.bottom),
        )
    };
    for section in Section::ALL {
        let room = layout.section(section);
        // Anywhere across the column.
        for at in [
            Point::new(room.left, room.top),
            Point::new(room.right - 1, room.bottom - 1),
        ] {
            assert_eq!(layout.part_at(at), Part::Section(section));
        }
    }
    assert_eq!(layout.part_at(middle(layout.file())), Part::File);
    assert_eq!(layout.part_at(middle(layout.title())), Part::Page);
    assert_eq!(layout.part_at(middle(layout.divider())), Part::Page);
    assert_eq!(layout.part_at(middle(layout.strip())), Part::Strip);
    assert_eq!(layout.part_at(Point::new(500, 35)), Part::Outside);
    assert_eq!(layout.part_at(Point::new(1000, 300)), Part::Outside);

    let index = layout.rows().start + 2;
    let (_, _, text) = layout.text(index);
    assert_eq!(layout.part_at(middle(text)), Part::Page);
    let [(chord, chip), (remove, cross), (add, plus), ..] = items(&layout, index)[..] else {
        panic!("{:?}", items(&layout, index));
    };
    // The × is on top of its shortcut.
    assert_eq!(layout.part_at(middle(cross)), Part::Item(index, remove));
    assert_eq!(layout.part_at(middle(chip)), Part::Item(index, chord));
    let edge = Point::new(chip.right - 1, chip.top);
    assert_eq!(layout.part_at(edge), Part::Item(index, chord));
    assert_eq!(layout.part_at(middle(plus)), Part::Item(index, add));
    let between = Point::new(chip.right, chip.top);
    assert_eq!(layout.part_at(between), Part::Page);

    // What scrolled out of the view is not under the bar nor under the note.
    let content = Content {
        section: Section::Shortcuts,
        rows: &rows,
        waiting: None,
        status: "Something",
    };
    let mut layout = Layout::new(PAGE, 96, CELL, STRIP, &content);
    let below = layout.view().bottom + 5;
    for offset in 0..60 {
        layout.scroll_to(offset);
        for x in (143..988).step_by(10) {
            assert_eq!(layout.part_at(Point::new(x, below)), Part::Page);
            assert_eq!(layout.part_at(Point::new(x, 35)), Part::Outside);
        }
    }
}

#[test]
fn the_parts_grow_with_the_scale() {
    let rows = rows("", Section::Shortcuts);
    let content = Content {
        section: Section::Shortcuts,
        rows: &rows,
        waiting: None,
        status: "",
    };
    let page = Rect::new(0, 54, 1500, 1050);
    let layout = Layout::new(page, 144, Size::new(10, 24), 18, &content);
    assert_eq!((layout.dpi(), layout.cell()), (144, Size::new(10, 24)));
    assert_eq!(layout.page(), page);
    assert_eq!(layout.column().width(), 160 + 2 * (6 + 17));
    assert_eq!(layout.section(Section::Appearance).height(), 42 + 2 * 3);
    // As far from the bottom of the column as from its side.
    let file = layout.highlight(layout.file());
    assert_eq!((file.left, file.bottom), (6, 1050 - 6));
    assert_eq!((layout.stroke(), layout.radius()), (2, 6));
    assert_eq!(layout.wheel_line(), 48);
    let room = Rect::new(100, 100, 200, 140);
    assert_eq!(layout.focus(room), (Rect::new(95, 95, 205, 145), 3));
    // The side of a glyph and its line are both even, or both odd: at 115 %
    // it is a pixel smaller than its 10.
    assert_eq!(layout.glyph(room).size(), Size::new(14, 14));
    let layout = Layout::new(page, 110, Size::new(8, 18), 14, &content);
    assert_eq!(layout.stroke(), 1);
    assert_eq!(layout.glyph(room).size(), Size::new(9, 9));
}

/// The parts of a page at every scale, in windows of several sizes, stay in
/// their room and do not touch each other.
#[test]
fn the_parts_of_every_page_stay_in_their_room() {
    let own = "[appearance]\nsize = 72\n[shortcuts]\n\"Ctrl+Alt+Shift+Backspace\" = \"new_tab\"\n\
               \"Ctrl+Alt+Shift+PageDown\" = \"new_tab\"\n\"Ctrl+Alt+Shift+PageUp\" = \"new_tab\"\n";
    for (dpi, cell) in SCALES {
        let strip = scale(STRIP, dpi);
        let narrowest = scale(459, dpi);
        for width in [narrowest, narrowest + 1, 700, 777, 900, 1200, 2560] {
            if width < narrowest {
                continue;
            }
            for (section, status) in [
                (Section::Appearance, ""),
                (Section::Tabs, ""),
                (Section::Terminal, "Something is wrong"),
                (Section::Shortcuts, ""),
            ] {
                let rows = rows(own, section);
                for waiting in [None, Some((0, Item::Add)), Some((0, Item::Chord(1)))] {
                    let content = Content {
                        section,
                        rows: &rows,
                        waiting,
                        status,
                    };
                    let page = Rect::new(0, 45, width.try_into().unwrap(), 800);
                    let mut layout = Layout::new(page, dpi, cell, strip, &content);
                    let which = format!("{dpi} {width} {section:?} {waiting:?}");
                    check(&layout, rows.len(), &which);
                    layout.scroll_by(i32::MAX);
                    check(&layout, rows.len(), &which);
                }
            }
        }
    }
}

fn check(layout: &Layout, rows: usize, which: &str) {
    let (view, strip) = (layout.view(), layout.strip());
    assert!(layout.page().contains(view.union(strip)), "{which}");
    assert!(!layout.column().intersects(view), "{which}");
    assert_eq!(layout.divider().right, view.left, "{which}");
    for index in 0..rows {
        let row = layout.row(index);
        assert!(view.left <= row.left && row.right <= strip.left, "{which}");
        if index > 0 {
            assert_eq!(row.top, layout.row(index - 1).bottom, "{which}");
        }
        let (label, note, text) = layout.text(index);
        let widest = label.iter().chain(note).map(|line| text::width(line)).max();
        let widest = widest.unwrap() * layout.cell().width as usize;
        assert!(widest <= text.width() as usize, "{which} {label:?}");
        let lines = label.len() + note.len();
        assert_eq!(
            text.height() as usize,
            lines * layout.cell().height as usize,
            "{which} {label:?}"
        );
        assert!(row.contains(text), "{which} {label:?}");
        let items = items(layout, index);
        for (place, &(item, room)) in items.iter().enumerate() {
            assert!(!room.is_empty(), "{which} {item:?}");
            assert!(row.contains(room), "{which} {label:?} {item:?}");
            assert!(!room.intersects(text), "{which} {label:?} {item:?}");
            assert!(!room.intersects(layout.line(index)), "{which} {item:?}");
            for &(other, there) in &items[place + 1..] {
                let is_inside = matches!((item, other), (Item::Chord(chord), Item::Remove(cross)) if chord == cross);
                if is_inside {
                    assert!(room.contains(there), "{which} {item:?} {other:?}");
                } else {
                    assert!(!room.intersects(there), "{which} {item:?} {other:?}");
                }
            }
        }
    }
}

#[test]
fn a_window_without_room_has_a_page_all_the_same() {
    let rows = rows("", Section::Shortcuts);
    let content = Content {
        section: Section::Shortcuts,
        rows: &rows,
        waiting: Some((0, Item::Add)),
        status: "Something is wrong",
    };
    for size in [Size::new(0, 0), Size::new(1, 1), Size::new(150, 20)] {
        for cell in [Size::new(0, 0), CELL] {
            let page = Rect::from_size(size);
            let mut layout = Layout::new(page, 96, cell, STRIP, &content);
            assert!(page.contains(layout.column()));
            assert!(page.contains(layout.view()));
            assert!(page.contains(layout.strip()));
            layout.scroll_by(1000);
            layout.reveal(5, Item::Add);
            assert_eq!(layout.part_at(Point::new(-1, 0)), Part::Outside);
            layout.part_at(Point::new(0, 0));
        }
    }
}
