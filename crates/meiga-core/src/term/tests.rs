use super::*;
use crate::geometry::GridPoint;
use crate::wsl::Distribution;

fn copy(terminal: &mut Terminal) -> Screen {
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    screen
}

fn responses(terminal: &mut Terminal) -> Vec<u8> {
    let mut responses = Vec::new();
    terminal.take_responses(&mut responses);
    responses
}

const fn narrow(char: char) -> Cell {
    Cell {
        char: CellChar::Narrow(Grapheme::char(char)),
        fg: Color::Default,
        bg: Color::Default,
        underline: Color::Default,
        flags: CellFlags::empty(),
    }
}

#[test]
fn the_output_reaches_the_screen() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert_eq!(terminal.feed(b"ola\r\nmundo"), Changes::default());
    let screen = copy(&mut terminal);
    assert_eq!(screen.size(), GridSize::new(10, 3));
    assert!(screen.all_changed());
    assert_eq!(
        screen.row(0)[..4],
        [narrow('o'), narrow('l'), narrow('a'), Cell::default()]
    );
    assert_eq!(screen.row_text(1), "mundo");
    assert_eq!(screen.row_text(2), "");
    // A bar that blinks, unless the program chooses another cursor.
    let cursor = Cursor {
        row: 1,
        column: 5,
        shape: CursorShape::Beam,
        blinking: true,
    };
    assert_eq!(screen.cursor(), cursor);
    assert_eq!(screen.palette(), &Palette::default());
}

#[test]
fn only_what_changed_is_copied_again() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"ola\r\nmundo");
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    screen.clear_changes();

    // Without output, nothing.
    terminal.copy_damage(&mut screen);
    assert!(!screen.all_changed());
    assert_eq!(screen.changes().count(), 0);

    terminal.feed(b"\x1b[3;1Hxy");
    terminal.copy_damage(&mut screen);
    assert!(!screen.all_changed());
    // Where the cursor was, and the new text with the cursor after it.
    assert_eq!(
        screen.changes().collect::<Vec<_>>(),
        [(1, Columns::new(5, 7)), (2, Columns::new(0, 4))]
    );
    assert_eq!(screen.row_text(1), "mundo");
    assert_eq!(screen.row_text(2), "xy");
    assert_eq!((screen.cursor().row, screen.cursor().column), (2, 2));
}

#[test]
fn a_forgotten_screen_takes_all_of_another_terminal() {
    let mut first = Terminal::new(GridSize::new(10, 3));
    let mut second = Terminal::new(GridSize::new(10, 3));
    first.feed(b"uno\r\ndous");
    second.feed(b"tres");
    let mut screen = Screen::new();
    first.copy_damage(&mut screen);
    // The second terminal was already copied elsewhere, as a tab that was
    // shown before: nothing changed in it since then.
    second.copy_damage(&mut Screen::new());
    screen.clear_changes();

    // Without forgetting it, the screen keeps the rows of the first one.
    second.copy_damage(&mut screen);
    assert_eq!(screen.row_text(1), "dous");
    screen.clear_changes();

    screen.forget();
    second.copy_damage(&mut screen);
    assert!(screen.all_changed());
    assert_eq!(screen.size(), GridSize::new(10, 3));
    assert_eq!(screen.row_text(0), "tres");
    assert_eq!(screen.row_text(1), "");
    assert_eq!((screen.cursor().row, screen.cursor().column), (0, 4));
}

#[test]
fn the_program_gets_its_answers() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let answers = Changes {
        responses: true,
        ..Changes::default()
    };
    // Device attributes (DA1), status (DSR 5), cursor position (DSR 6) and
    // size in cells.
    assert_eq!(terminal.feed(b"\x1b[c"), answers);
    assert_eq!(terminal.feed(b"\x1b[5n"), answers);
    assert_eq!(terminal.feed(b"\x1b[2;3H\x1b[6n\x1b[18t"), answers);
    assert_eq!(
        responses(&mut terminal),
        b"\x1b[?6c\x1b[0n\x1b[2;3R\x1b[8;3;10t"
    );
    assert_eq!(responses(&mut terminal), b"");
    // The secondary attributes (DA2), with the version of
    // alacritty_terminal, 0.26.0.
    assert_eq!(terminal.feed(b"\x1b[>c"), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[>0;2600;1c");
    // The size in pixels, only once the terminal knows the size of a cell:
    // 3 rows of 20 pixels and 10 columns of 9.
    assert_eq!(terminal.feed(b"\x1b[14t"), Changes::default());
    assert_eq!(responses(&mut terminal), b"");
    terminal.set_cell_size(Size::new(9, 20));
    assert_eq!(terminal.feed(b"\x1b[14t"), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[4;60;90t");
}

#[test]
fn questions_about_colours_are_answered_with_the_palette() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    // A colour of the palette (OSC 4), the text (10), the background (11)
    // and the cursor (12), each with the end that the question used: BEL or
    // ST. By default, the colours of the default theme, fraga, whose cursor
    // has the colour of its accent.
    terminal.feed(b"\x1b]4;1;?\x07\x1b]10;?\x1b\\\x1b]11;?\x07\x1b]12;?\x07");
    assert_eq!(
        String::from_utf8(responses(&mut terminal)).unwrap(),
        "\x1b]4;1;rgb:ffff/8a8a/7a7a\x07\
         \x1b]10;rgb:eeee/f5f5/f3f3\x1b\\\
         \x1b]11;rgb:0f0f/2f2f/2d2d\x07\
         \x1b]12;rgb:f0f0/9090/7e7e\x07"
    );
    // With the colours that the program changed, and in the order of the
    // questions: the attributes (DA1) after the colour.
    terminal.feed(b"\x1b]11;#ffffff\x07\x1b[c\x1b]11;?\x07\x1b[c");
    assert_eq!(
        String::from_utf8(responses(&mut terminal)).unwrap(),
        "\x1b[?6c\x1b]11;rgb:ffff/ffff/ffff\x07\x1b[?6c"
    );
    // And with the theme: another one, lousa, with a colour changed.
    let mut theme = crate::theme::LOUSA.palette;
    theme.colors[1] = Rgb::new(1, 2, 3);
    terminal.set_theme(theme);
    terminal.feed(b"\x1b]4;1;?\x07\x1b]10;?\x07");
    assert_eq!(
        responses(&mut terminal),
        b"\x1b]4;1;rgb:0101/0202/0303\x07\x1b]10;rgb:d4d4/d7d7/dddd\x07"
    );
}

/// The theme is the light one, and then the dark one again.
fn light_and_dark() -> [Palette; 2] {
    [
        crate::theme::CLAREIRA.palette.clone(),
        crate::theme::FRAGA.palette.clone(),
    ]
}

#[test]
fn a_program_can_ask_whether_the_theme_is_dark_or_light() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let answers = Changes {
        responses: true,
        ..Changes::default()
    };
    assert_eq!(terminal.feed(b"\x1b[?996n"), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[?997;1n");
    let [light, dark] = light_and_dark();
    terminal.set_theme(light);
    // In the order of the questions, and also split between two reads. The
    // background that the program chose does not change what the theme is.
    terminal.feed(b"\x1b]11;#000000\x07\x1b[c\x1b[?996n\x1b]11;?\x07\x1b[?99");
    terminal.feed(b"6n\x1b[c");
    assert_eq!(
        String::from_utf8(responses(&mut terminal)).unwrap(),
        "\x1b[?6c\x1b[?997;2n\x1b]11;rgb:0000/0000/0000\x07\x1b[?997;2n\x1b[?6c"
    );
    terminal.set_theme(dark);
    terminal.feed(b"\x1b[?996n");
    assert_eq!(responses(&mut terminal), b"\x1b[?997;1n");
    // The status and the place of the cursor are still answered, and the
    // question leaves nothing on the screen.
    terminal.feed(b"ab\x1b[5n\x1b[6n");
    assert_eq!(responses(&mut terminal), b"\x1b[0n\x1b[1;3R");
    assert_eq!(texts(&mut terminal), ["ab", "", ""]);
}

#[test]
fn a_program_that_wants_to_know_learns_that_the_theme_changed() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let [light, dark] = light_and_dark();
    let answers = Changes {
        responses: true,
        ..Changes::default()
    };
    // Not if it did not say so.
    assert_eq!(terminal.set_theme(light.clone()), Changes::default());
    assert_eq!(terminal.feed(b"\x1b[?2031h"), Changes::default());
    assert_eq!(terminal.set_theme(dark.clone()), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[?997;1n");
    assert_eq!(terminal.set_theme(light.clone()), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[?997;2n");
    // The same colours are not a change; others of a light theme are.
    assert_eq!(terminal.set_theme(light.clone()), Changes::default());
    let mut other = light;
    other.colors[1] = Rgb::new(1, 2, 3);
    assert_eq!(terminal.set_theme(other), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[?997;2n");
    // Until it does not want to.
    terminal.feed(b"\x1b[?2031l");
    assert_eq!(terminal.set_theme(dark), Changes::default());
    assert_eq!(responses(&mut terminal), b"");
}

#[test]
fn the_reports_of_the_theme_are_a_mode_that_a_program_can_ask_for() {
    let asked = |terminal: &mut Terminal, output: &[u8]| {
        terminal.feed(output);
        terminal.feed(b"\x1b[?2031$p");
        String::from_utf8(responses(terminal)).unwrap()
    };
    let (on, off) = ("\x1b[?2031;1$y", "\x1b[?2031;2$y");
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert_eq!(asked(&mut terminal, b""), off);
    assert_eq!(asked(&mut terminal, b"\x1b[?2031h"), on);
    // The other modes do not touch it, and have their answers.
    assert_eq!(asked(&mut terminal, b"\x1b[?9001h\x1b[?9001l"), on);
    assert_eq!(
        asked(&mut terminal, b"\x1b[?2004h\x1b[?2004$p\x1b[?2030$p"),
        format!("\x1b[?2004;1$y\x1b[?2030;0$y{on}")
    );
    assert_eq!(asked(&mut terminal, b"\x1b[?2031l"), off);
    // A reset, and another program in the same tab, start without it.
    assert_eq!(asked(&mut terminal, b"\x1b[?2031h\x1bc"), off);
    assert_eq!(asked(&mut terminal, b"\x1b[?2031h"), on);
    terminal.restart();
    assert_eq!(asked(&mut terminal, b""), off);
}

#[test]
fn in_a_synchronized_update_the_scheme_is_answered_when_the_update_is_shown() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let asked = b"\x1b[?2026h\x1b[?2031h\x1b[?996n\x1b[c";
    assert_eq!(terminal.feed(asked), Changes::default());
    let [light, _] = light_and_dark();
    assert_eq!(terminal.set_theme(light), Changes::default());
    terminal.end_sync();
    assert_eq!(responses(&mut terminal), b"\x1b[?997;2n\x1b[?6c");
}

#[test]
fn a_change_of_the_palette_changes_every_cell() {
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed(b"\x1b[31mab");
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    screen.clear_changes();

    // The cells keep the index of their colour, which now is another one.
    terminal.feed(b"\x1b]4;1;rgb:ff/00/00\x07");
    terminal.copy_damage(&mut screen);
    assert!(screen.all_changed());
    assert_eq!(screen.palette().colors[1], Rgb::new(0xff, 0, 0));
    assert_eq!(screen.row(0)[0].fg, Color::Indexed(1));
    screen.clear_changes();

    // Back to the colour of the theme.
    terminal.feed(b"\x1b]104;1\x07");
    terminal.copy_damage(&mut screen);
    assert!(screen.all_changed());
    assert_eq!(screen.palette(), &Palette::default());
    screen.clear_changes();

    // The colour of the cursor only changes the cells of the cursor.
    terminal.feed(b"\x1b]12;#00ff00\x07");
    terminal.copy_damage(&mut screen);
    assert!(!screen.all_changed());
    assert_eq!(
        screen.changes().collect::<Vec<_>>(),
        [(0, Columns::new(2, 4))]
    );
    assert_eq!(screen.palette().cursor, Rgb::new(0, 0xff, 0));
    screen.clear_changes();

    terminal.copy_damage(&mut screen);
    assert_eq!(screen.changes().count(), 0);
}

#[test]
fn the_title_and_the_bell() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let title = Changes {
        title: true,
        ..Changes::default()
    };
    assert_eq!(terminal.title(), None);
    assert_eq!(terminal.feed(b"\x1b]0;meiga\x07"), title);
    assert_eq!(terminal.title(), Some("meiga"));
    assert_eq!(terminal.feed(b"\x1b]2;  pwsh  \x1b\\"), title);
    assert_eq!(terminal.title(), Some("pwsh"));
    // Saved and restored (XTWINOPS 22 and 23).
    assert_eq!(terminal.feed(b"\x1b[22t\x1b]0;vim\x07"), title);
    assert_eq!(terminal.title(), Some("vim"));
    assert_eq!(terminal.feed(b"\x1b[23t"), title);
    assert_eq!(terminal.title(), Some("pwsh"));
    assert_eq!(terminal.feed(b"\x1b[23t"), Changes::default());
    // An empty title is no title.
    assert_eq!(terminal.feed(b"\x1b]0;\x07"), title);
    assert_eq!(terminal.title(), None);

    let bell = Changes {
        bell: true,
        ..Changes::default()
    };
    assert_eq!(terminal.feed(b"\x07"), bell);
    assert_eq!(terminal.feed(b"ola"), Changes::default());
}

fn title_changed() -> Changes {
    Changes {
        title: true,
        ..Changes::default()
    }
}

#[test]
fn the_same_title_again_is_not_a_change() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    // No title, and an empty one: the same.
    assert_eq!(
        terminal.feed(b"\x1b]0;\x07\x1b]2;   \x07"),
        Changes::default()
    );
    assert_eq!(terminal.feed(b"\x1b]0;pwsh\x07"), title_changed());
    assert_eq!(
        terminal.feed(b"\x1b]2;pwsh\x07\x1b]0; pwsh \x07"),
        Changes::default()
    );
    // Another one and back in the same read: it changed, though it ends the
    // same.
    assert_eq!(
        terminal.feed(b"\x1b]0;vim\x07\x1b]0;pwsh\x07"),
        title_changed()
    );
    assert_eq!(terminal.title(), Some("pwsh"));
}

#[test]
fn a_reset_keeps_the_title_and_the_saved_ones() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b]0;pwsh\x07\x1b[22t\x1b]0;vim\x07");
    assert_eq!(terminal.feed(b"\x1bc"), Changes::default());
    assert_eq!(terminal.title(), Some("vim"));
    // Saved after the reset, and given again: the same one.
    assert_eq!(terminal.feed(b"\x1b[22t\x1b]0;less\x07"), title_changed());
    assert_eq!(terminal.feed(b"\x1b[23t"), title_changed());
    assert_eq!(terminal.title(), Some("vim"));
    // And the one saved before the reset.
    assert_eq!(terminal.feed(b"\x1b[23t"), title_changed());
    assert_eq!(terminal.title(), Some("pwsh"));
    assert_eq!(terminal.feed(b"\x1b[23t"), Changes::default());

    // Also on the alternate screen, with the primary one set aside by a
    // resize, and inside a synchronized update.
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b]0;top\x07\x1b[?1049h");
    terminal.resize(GridSize::new(12, 4));
    assert_eq!(
        terminal.feed(b"\x1b[?2026h\x1b[22t\x1bc\x1b]0;full\x07"),
        Changes::default()
    );
    assert_eq!(terminal.title(), Some("top"));
    // The reset leaves the alternate screen, which told that the program
    // waits.
    let changes = Changes {
        work: true,
        ..title_changed()
    };
    assert_eq!(terminal.end_sync(), changes);
    assert_eq!(terminal.title(), Some("full"));
    assert!(!terminal.modes().alt_screen);
    assert_eq!(terminal.feed(b"\x1b[23t"), title_changed());
    assert_eq!(terminal.title(), Some("top"));
}

#[test]
fn a_restart_forgets_the_title_and_the_saved_ones() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b]0;pwsh\x07\x1b[22t\x1b]0;vim\x07\x1b[22t");
    // A title in a synchronized update that the program left open: the
    // restart shows the update first.
    terminal.feed(b"\x1b[?2026h\x1b]0;late\x07");
    terminal.restart();
    assert_eq!(terminal.title(), None);
    // Nothing saved, as in a new terminal.
    assert_eq!(terminal.feed(b"\x1b[23t"), Changes::default());
    assert_eq!(terminal.title(), None);
    // The title of the new program is a change, also if the last one gave
    // it.
    assert_eq!(terminal.feed(b"\x1b]0;vim\x07"), title_changed());
}

#[test]
fn the_program_gave_a_title_also_an_empty_one_until_a_restart() {
    // Until then, its console keeps the one with which it started, which
    // the ConPTY does not send (ADR 0041).
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert!(!terminal.gave_title());
    terminal.feed(b"\x1b]1;icon\x07");
    assert!(!terminal.gave_title());
    terminal.feed(b"\x1b]0;\x07");
    assert_eq!(terminal.title(), None);
    assert!(terminal.gave_title());
    terminal.restart();
    assert!(!terminal.gave_title());
}

#[test]
fn a_title_counts_as_new_until_the_next_prompt() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert!(!terminal.retitled());
    for (output, retitled) in [
        (&b"\x1b]0;mine - ping\x07"[..], true),
        // cmd gives back the one that it had, and then shows its prompt.
        (b"\x1b]0;mine\x07", true),
        (b"\x1b]133;A\x07", true),
        (b"C:\\>\x1b]133;B\x07", false),
        (b"\x1b]0;mine\x07", false),
        // All in a read: only what comes after the prompt.
        (b"\x1b]0;other\x07\x1b]133;B\x07", false),
        (b"\x1b]133;B\x07\x1b]0;other - ping\x07", true),
    ] {
        terminal.feed(output);
        assert_eq!(terminal.retitled(), retitled, "{output:?}");
    }
    terminal.restart();
    assert!(!terminal.retitled());
}

#[test]
fn a_title_longer_than_1000_characters_is_ignored() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b]0;pwsh\x07");
    let longer = format!("\x1b]0;{}\x07", "x".repeat(1001));
    assert_eq!(terminal.feed(longer.as_bytes()), Changes::default());
    assert_eq!(terminal.title(), Some("pwsh"));
    // Ignored, it is not saved either: the one that stayed is.
    terminal.feed(longer.as_bytes());
    terminal.feed(b"\x1b[22t");
    terminal.feed(b"\x1b]0;vim\x07");
    terminal.feed(b"\x1b[23t");
    assert_eq!(terminal.title(), Some("pwsh"));
    // 1000 UTF-16 code units, which vte gives without the spaces at their
    // ends, split between reads, as they can come from ConPTY.
    let fits = "😀".repeat(500);
    let output = format!("\x1b]2;  {fits}  \x1b\\");
    let (first, second) = output.as_bytes().split_at(700);
    assert_eq!(terminal.feed(first), Changes::default());
    assert_eq!(terminal.feed(second), title_changed());
    assert_eq!(terminal.title(), Some(&*fits));
    let longer = format!("\x1b]2;{fits}x\x1b\\");
    assert_eq!(terminal.feed(longer.as_bytes()), Changes::default());
    assert_eq!(terminal.title(), Some(&*fits));
}

#[test]
fn the_program_saves_at_most_10_titles() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    for n in 0..=10 {
        terminal.feed(format!("\x1b]0;{n}\x07\x1b[22t").as_bytes());
    }
    terminal.feed(b"\x1b]0;last\x07");
    for n in (1..=10).rev() {
        assert_eq!(terminal.feed(b"\x1b[23t"), title_changed());
        assert_eq!(terminal.title(), Some(&*n.to_string()));
    }
    // The first one went away.
    assert_eq!(terminal.feed(b"\x1b[23t"), Changes::default());
    assert_eq!(terminal.title(), Some("1"));
}

#[test]
fn saving_no_title_gives_back_no_title() {
    // The tab shows the name of its profile again.
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert_eq!(terminal.feed(b"\x1b[22t\x1b]0;vim\x07"), title_changed());
    assert_eq!(terminal.feed(b"\x1b[23t"), title_changed());
    assert_eq!(terminal.title(), None);
}

#[test]
fn osc_1_and_21_do_not_change_the_title() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b]0;pwsh\x07");
    assert_eq!(
        terminal.feed(b"\x1b]1;icon\x07\x1b]21;dec\x1b\\"),
        Changes::default()
    );
    assert_eq!(terminal.title(), Some("pwsh"));
}

#[test]
fn osc_52_only_copies() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let copied = Changes {
        clipboard: true,
        ..Changes::default()
    };
    // "b2xh" is "ola" in base64.
    assert_eq!(terminal.feed(b"\x1b]52;c;b2xh\x07"), copied);
    assert_eq!(terminal.take_clipboard().as_deref(), Some("ola"));
    assert_eq!(terminal.take_clipboard(), None);
    // Reading the clipboard, the primary selection, and text that is not
    // base64.
    for request in [
        &b"\x1b]52;c;?\x07"[..],
        b"\x1b]52;p;b2xh\x07",
        b"\x1b]52;c;!!\x07",
    ] {
        assert_eq!(terminal.feed(request), Changes::default());
    }
    assert_eq!(responses(&mut terminal), b"");
    assert_eq!(terminal.take_clipboard(), None);
}

#[test]
fn an_osc_52_longer_than_the_limit_copies_nothing() {
    // "b2xh" is "ola" in base64: as many as fit in the limit, 8 MiB, with
    // "52;;", which copies to the clipboard, and one more, in reads of 64
    // KiB, as the reader thread reads. The limit is written here, and not
    // as MAX_OSC, so that the test says it. What fits of the longer one is
    // base64 too: without the `!`, it would copy a piece of the text.
    let fit = (8 * 1024 * 1024 - b"52;;".len()) / 4;
    for (count, copied) in [(fit, true), (fit + 1, false)] {
        let mut terminal = Terminal::new(GridSize::new(10, 3));
        let output = format!("\x1b]52;;{}\x07ok", "b2xh".repeat(count));
        for read in output.as_bytes().chunks(64 * 1024) {
            terminal.feed(read);
        }
        let text = terminal.take_clipboard();
        assert_eq!(text.map(|text| text.len()), copied.then_some(3 * count));
        // What follows it reaches the screen.
        assert_eq!(copy(&mut terminal).row_text(0), "ok");
    }
}

#[test]
fn a_read_with_an_osc_beyond_the_limit_keeps_where_the_prompt_ends() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let output = format!("\x1b]0;{}\x07$ \x1b]133;B\x07", "x".repeat(MAX_OSC));
    terminal.feed(output.as_bytes());
    assert!(terminal.prompt_untouched());
    assert_eq!(terminal.cursor().column, 2);
}

#[test]
fn nothing_after_a_character_split_between_two_reads_is_lost() {
    // vte 0.15, with the end of a character of two bytes in the next read,
    // dropped what followed it until a byte from 0x80: the space of "á é",
    // and the ESC of an OSC, whose text it showed.
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\xc3");
    terminal.feed(b"\xa1 \xc3\xa9");
    assert_eq!(copy(&mut terminal).row_text(0), "á é");
    terminal.feed(b"\r\n\xc3");
    terminal.feed(b"\xa9\x1b\xc3\x87]0;t\x07");
    assert_eq!(terminal.title(), Some("t"));
    assert_eq!(copy(&mut terminal).row_text(1), "é");
}

#[test]
fn the_modes_follow_the_program() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let defaults = Modes {
        show_cursor: true,
        alternate_scroll: true,
        ..Modes::default()
    };
    assert_eq!(terminal.modes(), defaults);

    terminal.feed(b"\x1b[?9001h\x1b[?1004h\x1b[?2004h\x1b[?1h\x1b=\x1b[?1002h\x1b[?1006h");
    terminal.feed(b"\x1b[?1049h\x1b[?25l\x1b[20h\x1b[?1007l\x1b[=1u");
    let modes = Modes {
        win32_input: true,
        kitty_keyboard: true,
        focus_events: true,
        bracketed_paste: true,
        app_cursor: true,
        app_keypad: true,
        mouse_clicks: false,
        mouse_drag: true,
        mouse_motion: false,
        sgr_mouse: true,
        utf8_mouse: false,
        alternate_scroll: false,
        alt_screen: true,
        show_cursor: false,
        line_feed_new_line: true,
    };
    assert_eq!(terminal.modes(), modes);

    // The mouse modes, and their encodings, exclude each other.
    terminal.feed(b"\x1b[?1000h\x1b[?1005h");
    let mouse = |terminal: &Terminal| {
        let modes = terminal.modes();
        [
            modes.mouse_clicks,
            modes.mouse_drag,
            modes.mouse_motion,
            modes.sgr_mouse,
            modes.utf8_mouse,
        ]
    };
    assert_eq!(mouse(&terminal), [true, false, false, false, true]);
    terminal.feed(b"\x1b[?1003h");
    assert_eq!(mouse(&terminal), [false, false, true, false, true]);

    terminal.feed(b"\x1b[?9001l\x1b[?1004l");
    assert!(!terminal.modes().win32_input);
    assert!(!terminal.modes().focus_events);

    // A reset (RIS) leaves them as at the start.
    terminal.feed(b"\x1b[?9001h\x1bc");
    assert_eq!(terminal.modes(), defaults);
}

/// Whether win32-input-mode is on after `parts`, read one after the other.
fn win32_input_after(parts: &[&[u8]]) -> bool {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    for part in parts {
        terminal.feed(part);
    }
    terminal.modes().win32_input
}

#[test]
fn win32_input_mode_follows_its_sequences_also_split() {
    // What ConPTY writes when it starts.
    let start = b"\x1b[1t\x1b[c\x1b[?1004h\x1b[?9001h\x1b[?25l";
    for at in 0..=start.len() {
        let (first, second) = start.split_at(at);
        assert!(win32_input_after(&[first, second]), "split at {at}");
    }
    let one_by_one: Vec<&[u8]> = start.chunks(1).collect();
    assert!(win32_input_after(&one_by_one));
    // Among other modes, on and off.
    assert!(win32_input_after(&[b"\x1b[?1004;9001h"]));
    assert!(!win32_input_after(&[b"\x1b[?1004;9001h\x1b[?9001;1004l"]));
    assert!(!win32_input_after(&[b"\x1b[?1004h"]));
}

#[test]
fn only_a_private_set_or_reset_changes_win32_input_mode() {
    // Without ?, with another marker, with another intermediate, and with
    // another final byte.
    for output in [
        &b"\x1b[9001h"[..],
        b"\x1b[>9001h",
        b"\x1b[?9001$h",
        b"\x1b[??9001h",
        b"\x1b[?9001p",
    ] {
        assert!(!win32_input_after(&[output]), "{output:?}");
    }
    // Only the first number of a parameter is a mode.
    assert!(win32_input_after(&[b"\x1b[?9001:1h"]));
    assert!(!win32_input_after(&[b"\x1b[?1:9001h"]));
    // vte ignores a sequence with more than 32 numbers.
    let fits = format!("\x1b[?{}9001h", "1;".repeat(31));
    assert!(win32_input_after(&[fits.as_bytes()]));
    let too_many = format!("\x1b[?{}9001h", "1;".repeat(32));
    assert!(!win32_input_after(&[too_many.as_bytes()]));
}

#[test]
fn controls_cancel_or_restart_the_sequence_of_win32_input_mode() {
    // CAN cancels it; ESC starts another one; a line feed is executed, and
    // the sequence goes on.
    assert!(!win32_input_after(&[b"\x1b[?90\x1801h"]));
    assert!(win32_input_after(&[b"\x1b[?90\x1b[?9001h"]));
    assert!(win32_input_after(&[b"\x1b[?90\n01h"]));
    // An OSC ends at an ESC, which starts the sequence.
    assert!(win32_input_after(&[b"\x1b]0;title\x1b[?9001h"]));
    // vte ignores the bytes over 0x7e after an ESC: the next one chooses
    // the sequence.
    assert!(win32_input_after(&[b"\x1b\x80[?9001h"]));
}

#[test]
fn a_reset_turns_win32_input_mode_off_in_the_order_of_the_output() {
    assert!(!win32_input_after(&[b"\x1b[?9001h", b"\x1bc"]));
    assert!(!win32_input_after(&[b"\x1b[?9001h\x1bc"]));
    // As ConPTY writes it after a reset.
    assert!(win32_input_after(&[b"\x1bc\x1b[?1004h\x1b[?9001h"]));
    // ESC ( c designates a character set: it is not a reset. After bytes
    // that vte ignores, ESC c is one.
    assert!(win32_input_after(&[b"\x1b[?9001h", b"\x1b(c"]));
    assert!(!win32_input_after(&[
        b"\x1b[?9001h",
        "\x1b\u{e1}c".as_bytes()
    ]));
}

#[test]
fn in_a_synchronized_update_win32_input_mode_changes_when_the_update_is_shown() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b[?9001h\x1b[?2026h\x1b[?9001l");
    assert!(terminal.modes().win32_input);
    terminal.end_sync();
    assert!(!terminal.modes().win32_input);
    // Or when the program ends it.
    terminal.feed(b"\x1b[?2026h\x1b[?9001h");
    assert!(!terminal.modes().win32_input);
    terminal.feed(b"\x1b[?2026l");
    assert!(terminal.modes().win32_input);
}

/// Feeds `output`, and says whether the program has the kitty keyboard
/// protocol then, which is also what `CSI ? u` answers.
fn kitty_after(terminal: &mut Terminal, output: &[u8]) -> bool {
    terminal.feed(output);
    responses(terminal);
    let on = terminal.modes().kitty_keyboard;
    terminal.feed(b"\x1b[?u");
    let answer: &[u8] = if on { b"\x1b[?1u" } else { b"\x1b[?0u" };
    assert_eq!(responses(terminal), answer, "after {output:?}");
    on
}

#[test]
fn a_program_learns_that_the_terminal_has_the_kitty_keyboard_protocol() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let answers = Changes {
        responses: true,
        ..Changes::default()
    };
    // A terminal without it only answers the device attributes (DA1), which
    // the program asks for after it.
    assert_eq!(terminal.feed(b"\x1b[?u\x1b[c"), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[?0u\x1b[?6c");
    // What Copilot CLI writes when it starts, and when it ends. The keys are
    // its own meanwhile, which also tells that it waits for the user.
    let answers = Changes {
        work: true,
        ..answers
    };
    assert_eq!(terminal.feed(b"\x1b[=1;1u\x1b[?u"), answers);
    assert_eq!(responses(&mut terminal), b"\x1b[?1u");
    assert!(terminal.modes().kitty_keyboard);
    assert_eq!(terminal.feed(b"\x1b[=0;1u"), work_changed());
    assert!(!terminal.modes().kitty_keyboard);
}

#[test]
fn only_the_first_flag_of_the_kitty_keyboard_protocol_is_there() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    // Replace, add, also when it is on, and take away; each one also with the
    // other flags, which change nothing.
    for (output, on) in [
        (&b"\x1b[=1u"[..], true),
        (b"\x1b[=30;3u", true),
        (b"\x1b[=30;2u", true),
        (b"\x1b[=1;2u", true),
        (b"\x1b[=31;3u", false),
        (b"\x1b[=30;2u", false),
        (b"\x1b[=0;2u", false),
        (b"\x1b[=31;2u", true),
        (b"\x1b[=30u", false),
        (b"\x1b[>31u", true),
        (b"\x1b[>30u", false),
        (b"\x1b[>1u", true),
        (b"\x1b[>u", false),
    ] {
        assert_eq!(kitty_after(&mut terminal, output), on, "after {output:?}");
    }
}

#[test]
fn programs_save_and_give_back_the_flags_of_the_keyboard() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert!(kitty_after(&mut terminal, b"\x1b[>1u"));
    // A change of the flags in use leaves the saved ones.
    assert!(!kitty_after(&mut terminal, b"\x1b[>1u\x1b[=0u"));
    assert!(kitty_after(&mut terminal, b"\x1b[<u"));
    assert!(!kitty_after(&mut terminal, b"\x1b[<1u"));
    // Several at once, and more than the saved ones.
    assert!(!kitty_after(&mut terminal, b"\x1b[=1u\x1b[>u\x1b[>u"));
    assert!(kitty_after(&mut terminal, b"\x1b[>u\x1b[<2u\x1b[<u"));
    assert!(!kitty_after(&mut terminal, b"\x1b[<u"));
    assert!(!kitty_after(&mut terminal, b"\x1b[>1u\x1b[>1u\x1b[<9u"));
    assert!(!kitty_after(&mut terminal, b"\x1b[>1u\x1b[<65535u"));

    // The last 31 ones are kept.
    let push = |times| b"\x1b[>u".repeat(times);
    terminal.feed(b"\x1b[=1u");
    assert!(!kitty_after(&mut terminal, &push(31)));
    assert!(!kitty_after(&mut terminal, b"\x1b[<30u"));
    assert!(kitty_after(&mut terminal, b"\x1b[<u"));
    terminal.feed(&push(32));
    assert!(!kitty_after(&mut terminal, b"\x1b[<32u"));
}

#[test]
fn the_alternate_screen_has_its_own_flags_of_the_keyboard() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert!(kitty_after(&mut terminal, b"\x1b[>1u"));
    assert!(!kitty_after(&mut terminal, b"\x1b[?1049h"));
    assert!(kitty_after(&mut terminal, b"\x1b[>1u\x1b[>1u"));
    // The ones of the primary screen are as they were, and the ones of the
    // alternate one are gone, also the saved ones.
    assert!(kitty_after(&mut terminal, b"\x1b[?1049l"));
    assert!(!kitty_after(&mut terminal, b"\x1b[<u"));
    assert!(!kitty_after(&mut terminal, b"\x1b[?1049h"));
    assert!(!kitty_after(&mut terminal, b"\x1b[<u"));
    // On the primary screen, ?1049l only gives the cursor back.
    terminal.feed(b"\x1b[?1049l\x1b[=1u");
    assert!(kitty_after(&mut terminal, b"\x1b[?1049l"));
}

#[test]
fn a_reset_and_another_program_start_without_flags_of_the_keyboard() {
    let on = b"\x1b[>1u\x1b[>1u";
    for screen in [&b""[..], b"\x1b[?1049h"] {
        let mut terminal = Terminal::new(GridSize::new(10, 3));
        terminal.feed(screen);
        assert!(kitty_after(&mut terminal, on));
        assert!(!kitty_after(&mut terminal, b"\x1bc"));
        assert!(!kitty_after(&mut terminal, b"\x1b[<u"));

        terminal.feed(screen);
        assert!(kitty_after(&mut terminal, on));
        terminal.restart();
        assert!(!kitty_after(&mut terminal, b""));
        assert!(!kitty_after(&mut terminal, b"\x1b[<u"));
    }
}

#[test]
fn in_a_synchronized_update_the_keyboard_changes_when_the_update_is_shown() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b[?2026h\x1b[=1u\x1b[?u");
    assert!(!terminal.modes().kitty_keyboard);
    assert_eq!(responses(&mut terminal), b"");
    let answers = Changes {
        responses: true,
        ..work_changed()
    };
    assert_eq!(terminal.end_sync(), answers);
    assert!(terminal.modes().kitty_keyboard);
    assert_eq!(responses(&mut terminal), b"\x1b[?1u");
}

fn shell_changed() -> Changes {
    Changes {
        shell: true,
        ..Changes::default()
    }
}

/// The shell said another folder.
fn folder_changed() -> Changes {
    Changes {
        folder: true,
        ..shell_changed()
    }
}

#[test]
fn the_shell_says_its_folder_its_marks_and_the_exit_code() {
    let mut terminal = Terminal::new(GridSize::new(20, 3));
    assert_eq!(terminal.shell().folder(), None);
    assert_eq!(terminal.shell().mark(), None);
    assert_eq!(terminal.shell().exit_code(), None);

    assert_eq!(terminal.feed(b"\x1b]9;9;\"C:\\x\"\x1b\\"), folder_changed());
    let windows = Folder::Windows("C:\\x".to_owned());
    assert_eq!(terminal.shell().folder(), Some(&windows));
    // The same folder again is not a change, also without the quotes.
    assert_eq!(terminal.feed(b"\x1b]9;9;C:\\x\x07"), Changes::default());
    assert_eq!(
        terminal.feed(b"\x1b]7;file://h/home/x\x07"),
        folder_changed()
    );
    let url = Folder::Url {
        host: "h".to_owned(),
        path: "/home/x".to_owned(),
    };
    assert_eq!(terminal.shell().folder(), Some(&url));

    // A prompt, a command, its output and its end, with its exit code.
    assert_eq!(
        terminal.feed(b"\x1b]133;A\x07PS> \x1b]133;B\x07"),
        shell_changed()
    );
    assert_eq!(terminal.shell().mark(), Some(Mark::Command(None)));
    assert_eq!(
        terminal.feed(b"dir\r\n\x1b]133;C\x07out\r\n"),
        shell_changed()
    );
    assert_eq!(terminal.shell().mark(), Some(Mark::Output));
    assert_eq!(terminal.feed(b"\x1b]133;D;3\x07"), shell_changed());
    assert_eq!(terminal.shell().mark(), Some(Mark::Done(Some(3))));
    assert_eq!(terminal.shell().exit_code(), Some(3));
    // The next prompt keeps the exit code of the last command; the same mark
    // again is not a change.
    assert_eq!(terminal.feed(b"\x1b]133;A\x07"), shell_changed());
    assert_eq!(terminal.shell().exit_code(), Some(3));
    assert_eq!(terminal.feed(b"\x1b]133;A\x07"), Changes::default());
    // An end without a code leaves no code.
    assert_eq!(terminal.feed(b"\x1b]133;D\x07"), shell_changed());
    assert_eq!(terminal.shell().exit_code(), None);

    // The OSCs leave nothing on the screen.
    assert_eq!(texts(&mut terminal), ["PS> dir", "out", ""]);
}

#[test]
fn what_the_shell_says_counts_at_once_also_in_a_synchronized_update() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert_eq!(
        terminal.feed(b"\x1b[?2026h\x1b]133;A\x07\x1b]9;9;C:\\x\x07"),
        folder_changed()
    );
    assert_eq!(terminal.shell().mark(), Some(Mark::Prompt));
    assert_eq!(terminal.end_sync(), Changes::default());
}

#[test]
fn a_restart_forgets_what_the_shell_said_and_a_reset_does_not() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b]9;9;C:\\x\x07\x1b]133;D;1\x07");
    assert_eq!(terminal.feed(b"\x1bc"), Changes::default());
    let windows = Folder::Windows("C:\\x".to_owned());
    assert_eq!(terminal.shell().folder(), Some(&windows));
    assert_eq!(terminal.shell().exit_code(), Some(1));
    // Also what the last program left half said.
    terminal.feed(b"\x1b]9;9;C:\\half");
    terminal.restart();
    assert_eq!(terminal.shell().folder(), None);
    assert_eq!(terminal.shell().mark(), None);
    assert_eq!(terminal.shell().exit_code(), None);
    // What the new shell says is a change, also if the last one said it.
    assert_eq!(terminal.feed(b"\x1b]9;9;C:\\x\x07"), folder_changed());
}

/// The programs tell something else of their work.
fn work_changed() -> Changes {
    Changes {
        work: true,
        ..Changes::default()
    }
}

#[test]
fn what_the_programs_say_of_their_work_lasts_until_the_next_prompt() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let status = |text: &str| format!("\x1b]7501;{text}\x1b\\").into_bytes();
    assert_eq!(terminal.work(), Work::Unknown);
    assert_eq!(terminal.feed(&status("state=working")), work_changed());
    assert_eq!(terminal.work(), Work::Working);
    // Another record that works changes nothing, until both rest.
    let other = status("state=working:id=a");
    assert_eq!(terminal.feed(&other), Changes::default());
    assert_eq!(terminal.feed(&status("state=idle")), Changes::default());
    assert_eq!(terminal.feed(&status("state=done:id=a")), work_changed());
    assert_eq!(terminal.work(), Work::Resting);

    // The shell shows its prompt: the program ended.
    let both = Changes {
        work: true,
        ..shell_changed()
    };
    assert_eq!(terminal.feed(b"\x1b]133;A\x07"), both);
    assert_eq!(terminal.work(), Work::Unknown);
    // The progress of ConEmu, which the other marks leave.
    assert_eq!(terminal.feed(b"\x1b]133;C\x07\x1b]9;4;1;50\x07"), both);
    assert_eq!(terminal.work(), Work::Working);
    assert_eq!(terminal.feed(b"\x1b]133;D;0\x07"), shell_changed());
    assert_eq!(terminal.work(), Work::Working);
    assert_eq!(terminal.feed(b"\x1b]133;A\x07\x1b]133;B\x07"), both);
    assert_eq!(terminal.work(), Work::Unknown);
    // What starts and ends in the same read is not a change.
    let output = b"\x1b]9;4;3\x07\x1b]9;4;0\x07";
    assert_eq!(terminal.feed(output), Changes::default());

    // The OSCs leave nothing on the screen.
    assert_eq!(texts(&mut terminal), ["", "", ""]);
}

#[test]
fn a_program_that_waits_for_the_user_does_not_work_unless_it_says_so() {
    // The modes of the programs of the whole screen, of the editors of a
    // line and of the ones with the mouse.
    for mode in ["1049", "2004", "1", "1000", "1002", "1003"] {
        let mut terminal = Terminal::new(GridSize::new(10, 3));
        let set = format!("\x1b[?{mode}h");
        assert_eq!(terminal.feed(set.as_bytes()), work_changed(), "{mode}");
        assert_eq!(terminal.work(), Work::Resting, "{mode}");
        assert_eq!(
            terminal.feed(b"\x1b]7501;state=working\x07"),
            work_changed()
        );
        assert_eq!(terminal.work(), Work::Working, "{mode}");
        assert_eq!(terminal.feed(b"\x1b]7501;state=clear\x07"), work_changed());
        assert_eq!(terminal.work(), Work::Resting, "{mode}");
        let reset = format!("\x1b[?{mode}l");
        assert_eq!(terminal.feed(reset.as_bytes()), work_changed(), "{mode}");
        assert_eq!(terminal.work(), Work::Unknown, "{mode}");
    }
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert_eq!(terminal.feed(b"\x1b[=1u"), work_changed());
    assert_eq!(terminal.work(), Work::Resting);
    // What ConPTY asks for when it starts, and the modes of the output, do
    // not tell it.
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    let start = b"\x1b[?9001h\x1b[?1004h\x1b[?25l\x1b[?1006h\x1b[?1007l\x1b=\x1b[20h";
    assert_eq!(terminal.feed(start), Changes::default());
    assert_eq!(terminal.work(), Work::Unknown);
}

#[test]
fn a_reset_and_a_restart_forget_what_the_programs_said_of_their_work() {
    for said in [&b"\x1b]7501;state=working:id=a\x07"[..], b"\x1b]9;4;3\x07"] {
        let mut terminal = Terminal::new(GridSize::new(10, 3));
        terminal.feed(said);
        assert_eq!(terminal.feed(b"\x1bc"), work_changed());
        assert_eq!(terminal.work(), Work::Unknown);

        terminal.feed(said);
        terminal.restart();
        assert_eq!(terminal.work(), Work::Unknown);
        // What the new program says is a change, also if the last one said
        // it.
        assert_eq!(terminal.feed(said), work_changed());
        assert_eq!(terminal.work(), Work::Working);
        // The soft reset, and the alternate screen, leave it.
        assert_eq!(terminal.feed(b"\x1b[!p\x1b[?1049h"), Changes::default());
        assert_eq!(terminal.work(), Work::Working);

        // Also what the last program left half-written, which the restart
        // ends.
        let mut terminal = Terminal::new(GridSize::new(10, 3));
        terminal.feed(&said[..said.len() - 1]);
        terminal.restart();
        assert_eq!(terminal.work(), Work::Unknown);
        assert_eq!(terminal.feed(b"x"), Changes::default());
    }
}

#[test]
fn a_program_learns_that_the_terminal_reads_what_it_says_of_its_work() {
    let answers = Changes {
        responses: true,
        ..Changes::default()
    };
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    // Before the attributes (DA1), which it asks for right after it: a
    // terminal that does not read it only answers these.
    let question = b"\x1b]7501;?\x1b\\\x1b[c";
    assert_eq!(terminal.feed(question), answers);
    assert_eq!(responses(&mut terminal), b"\x1b]7501;?\x1b\\\x1b[?6c");
    assert_eq!(terminal.work(), Work::Unknown);
    // Also in a synchronized update.
    terminal.feed(b"\x1b[?2026h");
    assert_eq!(terminal.feed(question), answers);
    assert_eq!(terminal.end_sync(), answers);
    assert_eq!(responses(&mut terminal), b"\x1b]7501;?\x1b\\\x1b[?6c");
}

#[test]
fn only_the_folders_of_this_computer_count_for_a_new_program() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    assert_eq!(terminal.shell().local_folder(), None);
    // The first computer is the one of the shell of the tab: its folders
    // count, in any case, and so do the ones without a computer or of
    // localhost; the ones of another one, as after ssh, do not.
    let url = |host: &str, path: &str| Folder::Url {
        host: host.to_owned(),
        path: path.to_owned(),
    };
    terminal.feed(b"\x1b]7;file://ana-pc/home/ana\x07");
    assert_eq!(
        terminal.shell().local_folder(),
        Some(&url("ana-pc", "/home/ana"))
    );
    // Where the shell started stays, also after other folders.
    assert_eq!(terminal.shell().first_path(), Some("/home/ana"));
    terminal.feed(b"\x1b]7;file://server/srv\x07");
    assert_eq!(terminal.shell().folder(), Some(&url("server", "/srv")));
    assert_eq!(terminal.shell().local_folder(), None);
    assert_eq!(terminal.shell().first_path(), Some("/home/ana"));
    for (sequence, host) in [
        (&b"\x1b]7;file://ANA-PC/tmp\x07"[..], "ANA-PC"),
        (b"\x1b]7;file:///tmp\x07", ""),
        (b"\x1b]7;file://localhost/tmp\x07", "localhost"),
    ] {
        terminal.feed(sequence);
        assert_eq!(terminal.shell().local_folder(), Some(&url(host, "/tmp")));
    }
    // A path of Windows is always of this computer, and a new program
    // learns its computer again.
    terminal.feed(b"\x1b]9;9;C:\\x\x07");
    let windows = Folder::Windows("C:\\x".to_owned());
    assert_eq!(terminal.shell().local_folder(), Some(&windows));
    terminal.restart();
    assert_eq!(terminal.shell().first_path(), None);
    terminal.feed(b"\x1b]7;file://server/srv\x07");
    assert_eq!(
        terminal.shell().local_folder(),
        Some(&url("server", "/srv"))
    );
    assert_eq!(terminal.shell().first_path(), Some("/srv"));
}

/// A prompt of PowerShell after a new line, between its marks A and B.
const PROMPT: &[u8] = b"\r\n\x1b]133;A\x1b\\PS C:\\> \x1b]133;B\x1b\\";

#[test]
fn the_command_line_of_a_prompt_is_untouched_until_something_is_written_after_it() {
    let mut terminal = Terminal::new(GridSize::new(20, 4));
    // Before the first prompt, the terminal does not know.
    assert!(!terminal.prompt_untouched());
    assert_eq!(terminal.shell().prompts(), 0);
    terminal.feed(PROMPT);
    assert!(terminal.prompt_untouched());
    assert_eq!(terminal.shell().prompts(), 1);
    // Modes, colours, a title and the cursor put again where it is.
    terminal.feed(b"\x1b[?25l\x1b[?25h\x1b[32m\x1b]0;x\x07\x1b[2;9H");
    assert!(terminal.prompt_untouched());
    // What the user types, the shell writes; deleting it, the line was
    // touched anyway.
    terminal.feed(b"abc");
    assert!(!terminal.prompt_untouched());
    terminal.feed(b"\x08\x08\x08\x1b[K");
    assert!(!terminal.prompt_untouched());
    // Ctrl+C leaves the line, and a new prompt comes with the same mark.
    terminal.feed(b"^C");
    terminal.feed(PROMPT);
    assert!(terminal.prompt_untouched());
    assert_eq!(terminal.shell().prompts(), 2);
    assert_eq!(terminal.shell().mark(), Some(Mark::Command(None)));
}

#[test]
fn what_comes_after_the_prompt_in_the_same_read_counts() {
    let mut terminal = Terminal::new(GridSize::new(20, 6));
    let mut read = PROMPT.to_vec();
    read.extend_from_slice(b"dir");
    terminal.feed(&read);
    assert!(!terminal.prompt_untouched());
    // Of two prompts in a read, with BEL, the last one.
    terminal.feed(b"\r\n\x1b]133;A\x07$ \x1b]133;B\x07x\r\n\x1b]133;A\x07$ \x1b]133;B\x07");
    assert!(terminal.prompt_untouched());
    assert_eq!(terminal.shell().prompts(), 3);
}

#[test]
fn only_the_mark_b_counts_a_prompt_whatever_shell_it_says() {
    let mut terminal = Terminal::new(GridSize::new(20, 4));
    terminal.feed(b"\x1b]133;A\x07\x1b]133;C\x07\x1b]133;D;0\x07\x1b]133;A\x07");
    assert_eq!(terminal.shell().prompts(), 0);
    terminal.feed(b"$ \x1b]133;B;meiga=bash\x07");
    assert_eq!(terminal.shell().prompts(), 1);
    assert_eq!(
        terminal.shell().mark(),
        Some(Mark::Command(Some(IntegratedShell::Bash)))
    );
    assert!(terminal.prompt_untouched());
    // A B that says no shell, as one of a theme before the one of meiga, is
    // a mark of its own.
    terminal.feed(b"\r\n\x1b]133;A\x07$ \x1b]133;B\x07");
    assert_eq!(terminal.shell().prompts(), 2);
    assert_eq!(terminal.shell().mark(), Some(Mark::Command(None)));
    assert!(terminal.prompt_untouched());
}

#[test]
fn a_bash_of_wsl_says_its_distribution_at_each_prompt() {
    let mut terminal = Terminal::new(GridSize::new(20, 4));
    let prompt = b"\r\n\x1b]133;A\x07$ \x1b]133;B;meiga=bash;wsl=Ubuntu;mnt=/mnt/\x07";
    terminal.feed(b"\x1b]7;file://h/home/ana\x07");
    // Its folder of Linux is in it now: a change of the folder.
    assert_eq!(terminal.feed(prompt), folder_changed());
    let ubuntu = Distribution::new("Ubuntu", Some("/mnt/")).unwrap();
    assert_eq!(terminal.shell().distribution(), Some(&ubuntu));
    // The same again is not.
    assert_eq!(terminal.feed(prompt), shell_changed());
    assert_eq!(terminal.shell().distribution(), Some(&ubuntu));
    // Nor are the other marks, which say none.
    terminal.feed(b"ls\r\n\x1b]133;C\x07\x1b]133;D;0\x07\x1b]133;A\x07");
    assert_eq!(terminal.shell().distribution(), Some(&ubuntu));
    // A B of another shell, as the PowerShell where the bash ended, or of a
    // bash that does not say it, says none.
    assert_eq!(
        terminal.feed(b"\x1b]133;B;meiga=powershell\x07"),
        folder_changed()
    );
    assert_eq!(terminal.shell().distribution(), None);
    terminal.feed(prompt);
    terminal.feed(b"\x1b]133;B;meiga=bash\x07");
    assert_eq!(terminal.shell().distribution(), None);
    // A new program forgets it.
    terminal.feed(prompt);
    terminal.restart();
    assert_eq!(terminal.shell().distribution(), None);
}

#[test]
fn moving_the_cursor_or_the_rows_touches_the_command_line() {
    let mut terminal = Terminal::new(GridSize::new(20, 4));
    terminal.feed(PROMPT);
    terminal.feed(b"\x1b[D");
    assert!(!terminal.prompt_untouched());
    // The rows go up into the history, without a new line.
    terminal.feed(PROMPT);
    terminal.feed(b"\x1b[S");
    assert!(!terminal.prompt_untouched());
    // A new size, a reset and a new start move the rows.
    terminal.feed(PROMPT);
    terminal.resize(GridSize::new(30, 4));
    assert!(!terminal.prompt_untouched());
    terminal.feed(PROMPT);
    terminal.feed(b"\x1bc");
    assert!(!terminal.prompt_untouched());
    terminal.feed(PROMPT);
    terminal.restart();
    assert!(!terminal.prompt_untouched());
    // In a synchronized update, the cursor is not there yet.
    terminal.feed(b"\x1b[?2026h");
    terminal.feed(PROMPT);
    assert!(!terminal.prompt_untouched());
    terminal.end_sync();
    assert!(!terminal.prompt_untouched());
    terminal.feed(PROMPT);
    assert!(terminal.prompt_untouched());
}

#[test]
fn the_name_of_a_folder_is_the_last_part_of_its_path() {
    let windows = |path: &str| Folder::Windows(path.to_owned());
    let url = |path: &str| Folder::Url {
        host: "h".to_owned(),
        path: path.to_owned(),
    };
    let home = Some(r"C:\Users\ana");
    for (path, name) in [
        (r"C:\Users\ana\source\meiga", "meiga"),
        (r"C:\Users\ana\source\meiga\", "meiga"),
        ("C:/x/y", "y"),
        (r"C:\", r"C:\"),
        ("C:", "C:"),
        (r"\\?\C:\", r"\\?\C:\"),
        (r"\\server\share", "share"),
        (r"\\server\share\docs", "docs"),
        (r"\\wsl.localhost\Ubuntu\home\ana", "ana"),
        // The home folder, in another case, and with a separator.
        (r"c:\users\ANA\", "~"),
        (r"C:\Users\ana\x", "x"),
    ] {
        assert_eq!(windows(path).name(home), name, "{path}");
    }
    assert_eq!(windows(r"C:\Users\ana").name(None), "ana");
    for (path, name) in [
        ("/home/ana/src", "src"),
        ("/tmp/á b/", "á b"),
        ("/", "/"),
        ("//", "/"),
        ("/home/ana", "~"),
        ("/home/ana/", "~"),
        // Linux distinguishes case.
        ("/home/Ana", "Ana"),
    ] {
        assert_eq!(url(path).name(Some("/home/ana")), name, "{path}");
    }
    assert_eq!(url("/home/ana").name(None), "ana");
}

#[test]
fn the_path_of_a_folder_starts_at_the_home_folder_if_it_is_in_it() {
    let windows = |path: &str| Folder::Windows(path.to_owned());
    let url = |path: &str| Folder::Url {
        host: "h".to_owned(),
        path: path.to_owned(),
    };
    for (path, shown) in [
        (r"C:\Users\ana\source\meiga", r"~\source\meiga"),
        (r"c:\users\ANA\source\", r"~\source"),
        (r"C:\Users\ana\", "~"),
        // Only if it is that folder, and not one whose name starts as its.
        (r"C:\Users\anabel", r"C:\Users\anabel"),
        (r"C:\Users", r"C:\Users"),
        ("D:/x/y/", "D:/x/y"),
        (r"C:\", r"C:\"),
        (r"\\?\C:\", r"\\?\C:\"),
        (r"\\server\share\docs", r"\\server\share\docs"),
        // A path shorter than the home folder, cut in the middle of a letter.
        (r"C:\Users\añá", r"C:\Users\añá"),
    ] {
        let home = Some(r"C:\Users\ana\");
        assert_eq!(windows(path).path(home), shown, "{path}");
    }
    assert_eq!(windows(r"C:\Users\ana\").path(None), r"C:\Users\ana");
    for (path, shown) in [
        ("/home/ana/src/", "~/src"),
        ("/home/ana", "~"),
        ("/home/anabel", "/home/anabel"),
        ("/home/Ana/src", "/home/Ana/src"),
        ("/tmp/á b/", "/tmp/á b"),
        ("//", "/"),
    ] {
        assert_eq!(url(path).path(Some("/home/ana")), shown, "{path}");
    }
    assert_eq!(url("/home/ana").path(None), "/home/ana");
}

#[test]
fn colours_and_styles_reach_the_cells() {
    let mut terminal = Terminal::new(GridSize::new(10, 1));
    terminal.feed(b"\x1b[1;3;4;31;42mA");
    terminal.feed(b"\x1b[0;38;5;200;48;2;1;2;3;7;9mB");
    terminal.feed(b"\x1b[0;2;8;4:3;91;104mC");
    terminal.feed(b"\x1b[0;4:2mD\x1b[0;4:4mE\x1b[0;4:5mF");
    terminal.feed(b"\x1b[0;35;45m\x1b[39;49mG");
    let screen = copy(&mut terminal);
    let cells: Vec<(Color, Color, CellFlags)> = screen.row(0)[..7]
        .iter()
        .map(|cell| (cell.fg, cell.bg, cell.flags))
        .collect();
    let default = Color::Default;
    assert_eq!(
        cells,
        [
            (
                Color::Indexed(1),
                Color::Indexed(2),
                CellFlags::BOLD | CellFlags::ITALIC | CellFlags::UNDERLINE
            ),
            (
                Color::Indexed(200),
                Color::Rgb(Rgb::new(1, 2, 3)),
                CellFlags::INVERSE | CellFlags::STRIKEOUT
            ),
            (
                Color::Indexed(9),
                Color::Indexed(12),
                CellFlags::DIM | CellFlags::HIDDEN | CellFlags::UNDERCURL
            ),
            (default, default, CellFlags::DOUBLE_UNDERLINE),
            (default, default, CellFlags::DOTTED_UNDERLINE),
            (default, default, CellFlags::DASHED_UNDERLINE),
            (default, default, CellFlags::empty()),
        ]
    );
    assert_eq!(screen.row_text(0), "ABCDEFG");
}

#[test]
fn the_colour_of_the_underlines_reaches_the_cells() {
    let mut terminal = Terminal::new(GridSize::new(10, 1));
    // From the palette; truecolor, with colons and with semicolons; back to
    // the colour of the text; kept by another style; and reset by SGR 0.
    terminal.feed(b"\x1b[4;58:5:196mA\x1b[58:2::1:2:3mB\x1b[58;2;4;5;6mC\x1b[59mD");
    terminal.feed(b"\x1b[58;5;3m\x1b[1mE\x1b[0mF");
    let screen = copy(&mut terminal);
    let underlines: Vec<Color> = screen.row(0)[..6]
        .iter()
        .map(|cell| cell.underline)
        .collect();
    assert_eq!(
        underlines,
        [
            Color::Indexed(196),
            Color::Rgb(Rgb::new(1, 2, 3)),
            Color::Rgb(Rgb::new(4, 5, 6)),
            Color::Default,
            Color::Indexed(3),
            Color::Default,
        ]
    );
}

/// The styles of the first `columns` cells of `row` of `screen`.
fn styles(screen: &Screen, row: u16, columns: usize) -> Vec<CellFlags> {
    screen.row(row)[..columns]
        .iter()
        .map(|cell| cell.flags)
        .collect()
}

/// The link of OSC 8 to `uri`, with `id` if it has one, before `text`, and
/// its end after it.
fn linked(id: Option<&str>, uri: &str, text: &str) -> Vec<u8> {
    let id = id.map_or(String::new(), |id| format!("id={id}"));
    format!("\x1b]8;{id};{uri}\x1b\\{text}\x1b]8;;\x1b\\").into_bytes()
}

#[test]
fn a_link_has_a_dotted_underline_unless_it_has_one_of_its_own() {
    let mut terminal = Terminal::new(GridSize::new(12, 1));
    terminal.feed(b"a");
    terminal.feed(b"\x1b]8;;https://example.com\x1b\\li\x1b[4mn\x1b[4:3mk\x1b[4:5ms\x1b[24m");
    // A bold link, and the end of the link with BEL.
    terminal.feed(b"\x1b[1m!\x1b]8;;\x07b\x1b[0m");
    let screen = copy(&mut terminal);
    let dotted = CellFlags::DOTTED_UNDERLINE;
    assert_eq!(
        styles(&screen, 0, 8),
        [
            CellFlags::empty(),
            dotted,
            dotted,
            CellFlags::UNDERLINE,
            CellFlags::UNDERCURL,
            CellFlags::DASHED_UNDERLINE,
            CellFlags::BOLD | dotted,
            CellFlags::BOLD,
        ]
    );
    assert_eq!(screen.row_text(0), "alinks!b");
    // The pointer on it: a straight one, in the place of its own, and with
    // its other styles.
    assert!(terminal.hover(Some(GridPoint::new(1, 0))));
    let screen = copy(&mut terminal);
    let straight = CellFlags::UNDERLINE;
    assert_eq!(
        styles(&screen, 0, 8),
        [
            CellFlags::empty(),
            straight,
            straight,
            straight,
            straight,
            straight,
            CellFlags::BOLD | straight,
            CellFlags::BOLD,
        ]
    );
}

#[test]
fn the_link_of_a_cell_is_the_one_that_the_program_gave_it() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"a");
    terminal.feed(&linked(None, "https://example.com/x?y=1;2", "中b"));
    terminal.feed(b"c");
    let uri = |terminal: &Terminal, column, row| {
        terminal
            .link_at(GridPoint::new(column, row))
            .map(|link| link.uri().to_owned())
    };
    let link = Some("https://example.com/x?y=1;2".to_owned());
    assert_eq!(uri(&terminal, 0, 0), None);
    // Both halves of a wide character.
    assert_eq!(uri(&terminal, 1, 0), link);
    assert_eq!(uri(&terminal, 2, 0), link);
    assert_eq!(uri(&terminal, 3, 0), link);
    assert_eq!(uri(&terminal, 4, 0), None);
    assert_eq!(uri(&terminal, 1, 1), None);
    // Outside the grid, none.
    assert_eq!(uri(&terminal, 10, 0), None);
    assert_eq!(uri(&terminal, 1, 3), None);

    // The cells of the view: when it shows the history, the ones there.
    terminal.feed(b"\r\n\r\n\r\n");
    assert_eq!(uri(&terminal, 1, 0), None);
    terminal.scroll(Scroll::Rows(1));
    assert_eq!(uri(&terminal, 1, 0), link);
}

#[test]
fn the_link_that_the_pointer_is_on_is_underlined_whole() {
    let mut terminal = Terminal::new(GridSize::new(10, 4));
    // The same link in two rows, with the same `id` and URI; the same URI
    // without `id`, which is another link; and the same `id` with another
    // URI, another one too.
    terminal.feed(&linked(Some("x"), "https://a", "ab"));
    terminal.feed(b"\r\n");
    terminal.feed(&linked(Some("x"), "https://a", "cd"));
    terminal.feed(b"\r\n");
    terminal.feed(&linked(None, "https://a", "ef"));
    terminal.feed(b"\r\n");
    terminal.feed(&linked(Some("x"), "https://b", "gh"));
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    screen.clear_changes();
    let dotted = CellFlags::DOTTED_UNDERLINE;
    let straight = CellFlags::UNDERLINE;

    // On a cell without a link, nothing changes.
    assert!(!terminal.hover(Some(GridPoint::new(5, 0))));
    // On the link: the two rows of the link, and nothing else.
    assert!(terminal.hover(Some(GridPoint::new(1, 1))));
    terminal.copy_damage(&mut screen);
    assert_eq!(
        screen.changes().collect::<Vec<_>>(),
        [(0, Columns::new(0, 2)), (1, Columns::new(0, 2))]
    );
    for (row, expected) in [(0, straight), (1, straight), (2, dotted), (3, dotted)] {
        assert_eq!(styles(&screen, row, 2), [expected; 2], "row {row}");
    }
    screen.clear_changes();
    // Another cell of the same link: nothing to show.
    assert!(!terminal.hover(Some(GridPoint::new(0, 0))));
    terminal.copy_damage(&mut screen);
    assert_eq!(screen.changes().count(), 0);

    // On another link, that one; away, none.
    assert!(terminal.hover(Some(GridPoint::new(0, 2))));
    terminal.copy_damage(&mut screen);
    for (row, expected) in [(0, dotted), (1, dotted), (2, straight), (3, dotted)] {
        assert_eq!(styles(&screen, row, 2), [expected; 2], "row {row}");
    }
    assert!(terminal.hover(Some(GridPoint::new(1, 3))));
    terminal.copy_damage(&mut screen);
    assert_eq!(styles(&screen, 3, 2), [straight; 2]);
    assert_eq!(styles(&screen, 2, 2), [dotted; 2]);
    assert!(terminal.hover(None));
    terminal.copy_damage(&mut screen);
    for row in 0..4 {
        assert_eq!(styles(&screen, row, 2), [dotted; 2], "row {row}");
    }
    assert!(!terminal.hover(None));
}

#[test]
fn the_underline_follows_the_link_that_is_under_a_still_pointer() {
    let mut terminal = Terminal::new(GridSize::new(10, 2));
    terminal.feed(&linked(None, "https://a", "ab"));
    let mut screen = Screen::new();
    assert!(terminal.hover(Some(GridPoint::new(0, 0))));
    terminal.copy_damage(&mut screen);
    assert_eq!(styles(&screen, 0, 2), [CellFlags::UNDERLINE; 2]);

    // The program writes another link where the pointer is.
    terminal.feed(b"\r");
    terminal.feed(&linked(None, "https://b", "c"));
    terminal.copy_damage(&mut screen);
    assert_eq!(
        styles(&screen, 0, 2),
        [CellFlags::UNDERLINE, CellFlags::DOTTED_UNDERLINE]
    );
    // And text without a link.
    terminal.feed(b"\rx");
    terminal.copy_damage(&mut screen);
    assert_eq!(
        styles(&screen, 0, 2),
        [CellFlags::empty(), CellFlags::DOTTED_UNDERLINE]
    );
    // The view moves: the cell of the pointer is another one.
    terminal.feed(b"\r\n\r\n");
    terminal.feed(&linked(None, "https://c", "d"));
    terminal.copy_damage(&mut screen);
    assert!(!terminal.hover(Some(GridPoint::new(0, 0))));
    terminal.scroll(Scroll::Rows(1));
    terminal.copy_damage(&mut screen);
    assert_eq!(
        styles(&screen, 0, 2),
        [CellFlags::empty(), CellFlags::DOTTED_UNDERLINE]
    );
    terminal.scroll(Scroll::Bottom);
    terminal.copy_damage(&mut screen);
    assert_eq!(styles(&screen, 1, 1), [CellFlags::DOTTED_UNDERLINE]);
    assert!(terminal.hover(Some(GridPoint::new(0, 1))));
    terminal.copy_damage(&mut screen);
    assert_eq!(styles(&screen, 1, 1), [CellFlags::UNDERLINE]);
}

#[test]
fn a_uri_longer_than_the_limit_of_vte_makes_no_link() {
    let mut terminal = Terminal::new(GridSize::new(10, 2));
    let longest = format!("https://a/{}", "x".repeat(MAX_URI - 10));
    assert_eq!(longest.len(), MAX_URI);
    terminal.feed(&linked(None, &longest, "a"));
    // One more byte: no link, and the one that there was ends.
    terminal.feed(format!("\x1b]8;;https://b\x1b\\b\x1b]8;;{longest}x\x1b\\c").as_bytes());
    let links: Vec<Option<String>> = (0..3)
        .map(|column| {
            terminal
                .link_at(GridPoint::new(column, 0))
                .map(|link| link.uri().to_owned())
        })
        .collect();
    assert_eq!(
        links,
        [Some(longest.clone()), Some("https://b".to_owned()), None]
    );
}

#[test]
fn an_id_longer_than_the_limit_of_vte_is_left_out() {
    // With the longest `id`, two parts of a link are the same link; with a
    // longer one, each one is a link of its own.
    for (length, same) in [(MAX_ID, true), (MAX_ID + 1, false)] {
        let mut terminal = Terminal::new(GridSize::new(10, 2));
        let id = "i".repeat(length);
        terminal.feed(&linked(Some(&id), "https://a", "a"));
        terminal.feed(b"\r\n");
        terminal.feed(&linked(Some(&id), "https://a", "b"));
        assert!(terminal.link_at(GridPoint::new(0, 1)).is_some());
        terminal.hover(Some(GridPoint::new(0, 0)));
        let screen = copy(&mut terminal);
        let expected = if same {
            CellFlags::UNDERLINE
        } else {
            CellFlags::DOTTED_UNDERLINE
        };
        assert_eq!(styles(&screen, 1, 1), [expected], "an id of {length}");
    }
}

#[test]
fn a_wide_character_takes_two_cells() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed("a中b".as_bytes());
    let screen = copy(&mut terminal);
    let chars: Vec<CellChar> = screen.row(0).iter().map(|cell| cell.char).collect();
    assert_eq!(
        chars,
        [
            CellChar::Narrow('a'.into()),
            CellChar::WideLeft('中'.into()),
            CellChar::WideRight('中'.into()),
            CellChar::Narrow('b'.into()),
            CellChar::Blank,
            CellChar::Blank,
        ]
    );
    assert_eq!(screen.row_text(0), "a中b");

    // When it does not fit at the end of a row, it goes to the next one.
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("abc中".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[3].char, CellChar::Blank);
    assert_eq!(screen.row_text(0), "abc");
    assert_eq!(screen.row(1)[0].char, CellChar::WideLeft('中'.into()));
    assert_eq!(screen.row_text(1), "中");
}

#[test]
fn a_tab_leaves_blank_cells() {
    let mut terminal = Terminal::new(GridSize::new(20, 1));
    terminal.feed(b"a\tb");
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[1].char, CellChar::Blank);
    assert_eq!(screen.row_text(0), "a       b");
}

/// The column of the cursor of a terminal of 20 × 2 after `chunks`, each
/// one fed on its own.
fn column_after(chunks: &[&str]) -> u16 {
    let mut terminal = Terminal::new(GridSize::new(20, 2));
    for chunk in chunks {
        terminal.feed(chunk.as_bytes());
    }
    copy(&mut terminal).cursor().column
}

#[test]
fn each_cluster_takes_the_cells_that_conpty_gives_it() {
    // Measured with the ConPTY that meiga ships, in its mode of graphemes:
    // the column of the cursor after each one, from the first column.
    let samples = [
        ("\u{1F44D}", 2),
        ("\u{1F44D}\u{1F3FD}", 2),
        ("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}", 2),
        ("\u{1F1EC}\u{1F1F1}", 2),
        ("\u{1F1EC}\u{1F1F1}\u{1F1EA}\u{1F1F8}", 4),
        ("\u{2764}", 1),
        ("\u{2764}\u{FE0F}", 2),
        ("\u{26A0}\u{FE0F}", 2),
        ("e\u{301}", 1),
        ("\u{200B}x", 2),
        ("a\u{200D}\u{1F6D1}", 2),
        ("\u{261D}\u{1F3FD}", 2),
        ("\u{4E2D}", 2),
        ("abc", 3),
    ];
    for (text, column) in samples {
        assert_eq!(column_after(&[text]), column, "{text:?}");
        // The same, with each character in a read of its own.
        let pieces: Vec<String> = text.chars().map(String::from).collect();
        let pieces: Vec<&str> = pieces.iter().map(String::as_str).collect();
        assert_eq!(column_after(&pieces), column, "{text:?} in pieces");
    }
}

/// The characters of the cells of the first row of `terminal`.
fn first_row(terminal: &mut Terminal) -> Vec<CellChar> {
    copy(terminal).row(0).iter().map(|cell| cell.char).collect()
}

/// The characters without width that the cell at `column` of `row` keeps.
fn joined(terminal: &Terminal, row: i32, column: usize) -> Vec<char> {
    terminal.term.grid()[Line(row)][Column(column)]
        .zerowidth()
        .unwrap_or_default()
        .to_vec()
}

/// The cells of a cluster that takes two, with the characters of `text`.
fn wide(text: &str) -> [CellChar; 2] {
    let grapheme = Grapheme::new(text);
    [CellChar::WideLeft(grapheme), CellChar::WideRight(grapheme)]
}

/// What `cells` show.
fn chars(cells: &[Cell]) -> Vec<CellChar> {
    cells.iter().map(|cell| cell.char).collect()
}

#[test]
fn a_cell_shows_its_whole_cluster() {
    let mut terminal = Terminal::new(GridSize::new(8, 2));
    let text = "e\u{301}x\u{1F44D}\u{1F3FD}\u{1F1EC}\u{1F1F1}";
    terminal.feed(text.as_bytes());
    let screen = copy(&mut terminal);
    let cells: Vec<CellChar> = screen.row(0).iter().map(|cell| cell.char).collect();
    assert_eq!(cells[0], CellChar::Narrow(Grapheme::new("e\u{301}")));
    assert_eq!(cells[1], CellChar::Narrow('x'.into()));
    assert_eq!(cells[2..4], wide("\u{1F44D}\u{1F3FD}"));
    assert_eq!(cells[4..6], wide("\u{1F1EC}\u{1F1F1}"));
    assert_eq!(screen.row_text(0), text);
}

#[test]
fn a_cluster_that_grows_to_two_cells_is_written_again_as_a_wide_one() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed("\u{2764}\u{FE0F}x".as_bytes());
    let [left, right] = wide("\u{2764}\u{FE0F}");
    assert_eq!(
        first_row(&mut terminal)[..4],
        [left, right, CellChar::Narrow('x'.into()), CellChar::Blank]
    );
    assert_eq!(joined(&terminal, 0, 0), ['\u{FE0F}']);
    // A family is one wide cell, with the rest of its characters in it.
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    terminal.feed(family.as_bytes());
    assert_eq!(first_row(&mut terminal)[..2], wide(family));
    assert_eq!(
        joined(&terminal, 0, 0),
        ['\u{200D}', '\u{1F469}', '\u{200D}', '\u{1F467}']
    );
}

#[test]
fn a_cluster_that_grows_to_two_cells_keeps_its_colours_and_styles() {
    // Red on blue and underlined in yellow, and the VS16 green.
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed("\x1b[31;44;4;58;5;3m\u{2764}\x1b[0;32m\u{FE0F}x".as_bytes());
    let screen = copy(&mut terminal);
    let looks = |cells: &[Cell]| -> Vec<_> {
        cells
            .iter()
            .map(|cell| (cell.fg, cell.bg, cell.underline, cell.flags))
            .collect()
    };
    // Both halves, as a character written as the heart; and what follows,
    // as one written now.
    let mut alike = Terminal::new(GridSize::new(6, 2));
    alike.feed(b"\x1b[31;44;4;58;5;3mAB\x1b[0;32mx");
    assert_eq!(
        looks(&screen.row(0)[..3]),
        looks(&copy(&mut alike).row(0)[..3])
    );
    // In the last column of the last row, a VS16 that starts another run
    // goes alone to a row that scrolls in, in two cells, and the heart stays
    // narrow, as in ConPTY; the other cells of that row take the colours of
    // now, as with any character.
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("\r\nabc\x1b[44m\u{2764}\x1b[0m\u{FE0F}".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[3].char, CellChar::Narrow('\u{2764}'.into()));
    assert_eq!(chars(&screen.row(1)[..2]), wide("\u{FE0F}"));
    let mut alike = Terminal::new(GridSize::new(4, 2));
    alike.feed(b"\r\nabc\x1b[44mx\x1b[0m\r\nAB");
    let alike = copy(&mut alike);
    assert_eq!(looks(screen.row(0)), looks(alike.row(0)));
    assert_eq!(looks(screen.row(1)), looks(alike.row(1)));
}

#[test]
fn a_cluster_that_grows_in_the_last_column_goes_to_the_next_row() {
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("abc\u{2764}\u{FE0F}".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row_text(0), "abc");
    assert_eq!(chars(&screen.row(1)[..2]), wide("\u{2764}\u{FE0F}"));
    assert_eq!(joined(&terminal, 1, 0), ['\u{FE0F}']);
    assert_eq!((screen.cursor().row, screen.cursor().column), (1, 2));
}

#[test]
fn a_character_written_in_place_of_another_one_can_end_the_row() {
    // Written over a stand-in that alacritty_terminal measures as ConPTY:
    // a cluster that grows into the last two cells; and a character that
    // takes one cell in ConPTY and two for alacritty_terminal, in the last
    // one.
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed("abcd\u{2764}\u{FE0F}".as_bytes());
    assert_eq!(first_row(&mut terminal)[4..], wide("\u{2764}\u{FE0F}"));
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed("abcde\u{17A4}".as_bytes());
    assert_eq!(
        first_row(&mut terminal)[5],
        CellChar::Narrow('\u{17A4}'.into())
    );
}

#[test]
fn a_character_that_joins_the_last_column_leaves_the_cursor_there() {
    // In the same run, after a character that is not ASCII.
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("abc\u{E9}\u{301}".as_bytes());
    assert_eq!(joined(&terminal, 0, 3), ['\u{301}']);
    let screen = copy(&mut terminal);
    assert_eq!(
        screen.row(0)[3].char,
        CellChar::Narrow(Grapheme::new("\u{E9}\u{301}"))
    );
    assert_eq!((screen.cursor().row, screen.cursor().column), (0, 3));
    // The next character goes to the next row.
    terminal.feed(b"x");
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(1)[0].char, CellChar::Narrow('x'.into()));
    assert_eq!((screen.cursor().row, screen.cursor().column), (1, 1));
}

#[test]
fn after_ascii_that_fills_the_row_or_a_new_run_a_character_goes_to_the_next_row() {
    // Measured with the ConPTY that meiga ships: it writes the ASCII of a
    // run the quick way, which stops at the end of the row, and a run that
    // starts after the last column in the next row, where nothing joins.
    let accent = CellChar::Narrow('\u{301}'.into());
    let next = |text: &str, reads: &[&str]| {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(text.as_bytes());
        for read in reads {
            terminal.feed(read.as_bytes());
        }
        copy(&mut terminal)
    };
    for (text, reads) in [
        ("abce\u{301}X", &[][..]),
        ("abce\x1b[0m\u{301}X", &[][..]),
        ("abc\u{E9}\x1b[0m\u{301}X", &[][..]),
        ("abc\u{E9}", &["\u{301}X"][..]),
    ] {
        let screen = next(text, reads);
        let row = chars(&screen.row(1)[..2]);
        assert_eq!(row, [accent, CellChar::Narrow('X'.into())], "{text:?}");
        assert_eq!(screen.cursor().column, 2, "{text:?}");
    }
    // But after another character of the run in its row, the ASCII goes as
    // that one, measured with the cell before: a character that joins the
    // last column stays with it.
    for (text, last) in [
        ("\u{E9}abc\u{301}X", "c\u{301}"),
        ("\u{4E2D}ab\u{301}X", "b\u{301}"),
    ] {
        let screen = next(text, &[]);
        let joined = CellChar::Narrow(Grapheme::new(last));
        assert_eq!(screen.row(0)[3].char, joined, "{text:?}");
        assert_eq!(
            screen.row(1)[0].char,
            CellChar::Narrow('X'.into()),
            "{text:?}"
        );
        assert_eq!(screen.cursor().column, 1, "{text:?}");
    }
    // A heart in the last column stays narrow, and a VS16 that starts
    // another run goes alone to the next row, in two cells.
    let screen = next("abc\u{2764}\x1b[0m\u{FE0F}X", &[]);
    assert_eq!(screen.row(0)[3].char, CellChar::Narrow('\u{2764}'.into()));
    let [left, right] = wide("\u{FE0F}");
    let row = chars(&screen.row(1)[..3]);
    assert_eq!(row, [left, right, CellChar::Narrow('X'.into())]);
}

#[test]
fn delete_takes_no_cell_and_ends_the_run() {
    // Measured with the ConPTY that meiga ships: the ASCII after it starts
    // a run, and does not look at the cell before.
    assert_eq!(column_after(&["ab\x7Fc"]), 3);
    assert_eq!(column_after(&["\u{600}\x7Fc"]), 2);
    assert_eq!(column_after(&["abcde\x7F\u{301}"]), 5);
    assert_eq!(column_after(&["\x7F"]), 0);
    let mut terminal = Terminal::new(GridSize::new(8, 2));
    terminal.feed("abcde\x7F\u{301}".as_bytes());
    assert_eq!(
        first_row(&mut terminal)[4..6],
        [CellChar::Narrow(Grapheme::new("e\u{301}")), CellChar::Blank]
    );
}

#[test]
fn sub_is_a_symbol_in_a_run_of_its_own() {
    // Measured with the ConPTY that meiga ships: SUB shows ␦, in a cell,
    // which joins a prepended character before it, and in a sequence, ends
    // it. After the last column it goes to the next row, and an accent
    // after it starts another run.
    let sub = CellChar::Narrow('\u{2426}'.into());
    assert_eq!(column_after(&["abc\x1aX"]), 5);
    let mut terminal = Terminal::new(GridSize::new(8, 2));
    terminal.feed(b"abc\x1aX");
    assert_eq!(
        first_row(&mut terminal)[3..5],
        [sub, CellChar::Narrow('X'.into())]
    );
    assert_eq!(column_after(&["\u{600}\x1a"]), 1);
    assert_eq!(column_after(&["\x1b[3\x1a1m"]), 3);
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("xxx\x1a\u{301}X".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[3].char, sub);
    let row = chars(&screen.row(1)[..2]);
    assert_eq!(
        row,
        [
            CellChar::Narrow('\u{301}'.into()),
            CellChar::Narrow('X'.into())
        ]
    );
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed(b"xxxx\x1a");
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(1)[0].char, sub);
    assert_eq!((screen.cursor().row, screen.cursor().column), (1, 1));
}

#[test]
fn without_autowrap_a_run_that_starts_on_the_last_column_joins_the_cell_before_it() {
    // Measured with the ConPTY that meiga ships: without autowrap, its
    // cursor stays on the last column, and a character that starts a run
    // there, or comes after ASCII that reached it, joins the cluster before
    // that column, or goes over it; one that goes on the cluster of the
    // last column, in the same run, joins it. The row does not wrap.
    let ends = |reads: &[&str]| {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(b"\x1b[?7l");
        for read in reads {
            terminal.feed(read.as_bytes());
        }
        // On the last column, also on the right half of a wide character.
        let cursor = terminal.term.grid().cursor.point;
        assert_eq!((cursor.line.0, cursor.column.0), (0, 3), "{reads:?}");
        let screen = copy(&mut terminal);
        assert_eq!(screen.row_text(1), "", "{reads:?}");
        chars(&screen.row(0)[2..])
    };
    let one = |c: char| CellChar::Narrow(c.into());
    let cluster = |text: &str| CellChar::Narrow(Grapheme::new(text));
    let x_accent = cluster("x\u{301}");
    for reads in [
        &["xxxa\u{301}"][..],
        &["xxxa\x1b[0m\u{301}"],
        &["xxx", "a", "\u{301}"],
    ] {
        assert_eq!(ends(reads), [x_accent, one('a')], "{reads:?}");
    }
    assert_eq!(
        ends(&["xxx\u{E9}\u{301}"]),
        [one('x'), cluster("\u{E9}\u{301}")]
    );
    assert_eq!(
        ends(&["xxx\u{E9}\x1b[0m\u{301}"]),
        [x_accent, one('\u{E9}')]
    );
    assert_eq!(ends(&["xxx\u{E9}X\u{301}"]), [x_accent, one('X')]);
    assert_eq!(ends(&["xxxa\u{301}Y"]), [x_accent, one('Y')]);
    assert_eq!(ends(&["xxxab"]), [one('x'), one('b')]);
    assert_eq!(ends(&["xxxa\u{E9}"]), [one('x'), one('\u{E9}')]);
    let prepended = ["xx\u{600}\x1b[0ma\x1b[0m\u{FC}"];
    assert_eq!(ends(&prepended), [cluster("\u{600}\u{FC}"), one('a')]);
    // A pictograph that does not join the cluster of the last column, in
    // the same run, joins a ZWJ before it, and takes both columns.
    let zwj = ["xxx\u{200D}a\u{1F6D1}"];
    assert_eq!(ends(&zwj), wide("x\u{200D}\u{1F6D1}"));
    // Turned on again, autowrap leaves no wrap pending from a character
    // written without it, as ConPTY, which never delays it then, and drops
    // it at `?7l`: the next character goes over the last column. But a
    // wrap that DECRC or `?1049l` gives back stays, as one with autowrap on
    // all along, until `?7l` or a character; and DECSC does not save the
    // one of a character written without autowrap, nor do other private
    // modes give it back, also on the alternate screen.
    assert_eq!(ends(&["xxxx\x1b[?7hY"]), [one('x'), one('Y')]);
    for (text, rows) in [
        ("xxxx\x1b[?7l\x1b[?7hY", ["xxxY", ""]),
        ("xxxx\x1b[?7hY", ["xxxx", "Y"]),
        ("xxxx\x1b7\x1b[?7l\x1b8\x1b[?7hY", ["xxxx", "Y"]),
        ("xxxx\x1b7\x1b[?7l\x1b8\x1b[0m\x1b[?7hY", ["xxxx", "Y"]),
        ("xxxx\x1b[?1049h\x1b[?7l\x1b[?1049l\x1b[?7hY", ["xxxx", "Y"]),
        ("xxxx\x1b7\x1b8\x1b[?7l\x1b[?7hY", ["xxxY", ""]),
        ("xxxx\x1b7\x1b[?7l\x1b8Z\x1b[?7hY", ["xxxY", ""]),
        ("\x1b[?7lxxxx\x1b7\x1b[?7h\x1b8Y", ["xxxY", ""]),
        ("\x1b[?7lxxxx\x1b[?1049h\x1b[?1049l\x1b[?7hY", ["xxxY", ""]),
        ("\x1b[?1049h\x1b[?7lxxxx\x1b[?25l\x1b[?7hY", ["xxxY", ""]),
    ] {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(text.as_bytes());
        assert_eq!(texts(&mut terminal), rows, "{text:?}");
    }
    // A wide one that does not fit is lost, and an accent joins one that
    // ends in the last column.
    assert_eq!(ends(&["xxx\u{4E2D}"]), [one('x'), CellChar::Blank]);
    for reads in [&["xx\u{4E2D}\u{301}"][..], &["xx\u{4E2D}\x1b[0m\u{301}"]] {
        assert_eq!(ends(reads), wide("\u{4E2D}\u{301}"), "{reads:?}");
    }
}

#[test]
fn a_character_set_maps_a_character_before_it_is_measured() {
    // Measured with the ConPTY that meiga ships: under the DEC special
    // graphics, `q` is `─`, which is not ASCII, so an accent joins it in
    // the last column; and in ASCII, the accent goes to the next row.
    let row_end = |text: &str| {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(text.as_bytes());
        let screen = copy(&mut terminal);
        (screen.row(0)[3].char, screen.cursor().row)
    };
    let joined_line = CellChar::Narrow(Grapheme::new("\u{2500}\u{301}"));
    assert_eq!(row_end("\x1b(0ABCq\u{301}"), (joined_line, 0));
    // Also with the set G1, after SO; and not after SI, back to G0, nor
    // after a reset.
    assert_eq!(row_end("\x1b)0\x0eABCq\u{301}"), (joined_line, 0));
    let q = (CellChar::Narrow('q'.into()), 1);
    assert_eq!(row_end("\x1b)0\x0e\x0fABCq\u{301}"), q);
    assert_eq!(row_end("\x1b)0\x0e\x1bc\x1b)0ABCq\u{301}"), q);
    // The cursor saves the set, and gives it back, as ConPTY: DECSC and
    // DECRC, `CSI s` and `CSI u`, and `?1049h` and `?1049l`, which keeps
    // the one of the primary screen; also G0 after SO, with which
    // `alacritty_terminal` maps `q` too. Each screen has its own, and a
    // reset gives G0 back.
    for text in [
        "\x1b)0\x0e\x1b7\x0f\x1b8ABCq\u{301}",
        "\x1b)0\x0e\x1b[s\x0f\x1b[uABCq\u{301}",
        "\x1b)0\x0e\x1b[?1049h\x0f\x1b[?1049lABCq\u{301}",
        "\x1b)0\x0e\x1b[?1049h\x0f\x1b7\x0e\x1b8\x1b[?1049lABCq\u{301}",
        // Other private modes neither save it nor give it back.
        "\x1b)0\x0e\x1b7\x0f\x1b[?25h\x1b8ABCq\u{301}",
        "\x1b)0\x1b[?1049h\x0e\x1b[?25lABCq\u{301}",
        // `?1049h` on the alternate screen saves the cursor there, as DECSC.
        "\x1b[?1049h\x1b)0\x0e\x1b[?1049h\x0f\x1b8ABCq\u{301}",
    ] {
        assert_eq!(row_end(text), (joined_line, 0), "{text:?}");
    }
    for text in [
        "\x1b)0\x1b7\x0e\x1b8ABCq\u{301}",
        "\x1b)0\x0e\x1b[?1049h\x0f\x1b7\x0e\x1b8ABCq\u{301}",
        "\x1b)0\x0e\x1b7\x1bc\x1b8\x1b)0ABCq\u{301}",
    ] {
        assert_eq!(row_end(text), q, "{text:?}");
    }
    // And `?1049l` on the primary screen gives the cursor back, as DECRC,
    // with the set: `q` goes where the cursor was saved, in ASCII.
    let mut terminal = Terminal::new(GridSize::new(8, 2));
    terminal.feed(b"AB\x1b7\x1b)0\x0eCD\x1b[?1049lq");
    assert_eq!(texts(&mut terminal)[0], "ABqD");
    assert_eq!(cursor_at(&terminal), (0, 3));
    // A character that joins a cluster is mapped too.
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("\u{600}\x1b(0q".as_bytes());
    assert_eq!(
        first_row(&mut terminal)[0],
        CellChar::Narrow(Grapheme::new("\u{600}\u{2500}"))
    );
}

#[test]
fn most_characters_join_only_a_cluster_that_ends_in_a_prepended_one() {
    // Measured with the ConPTY that meiga ships, in its mode of graphemes:
    // the column of the cursor after each one. Any character joins a
    // prepended one, as U+0600 or U+0D4E, also after a wide cluster; after
    // an Indic linker, only a consonant does.
    let samples = [
        ("\u{600}a", 1),
        ("\u{D4E}\u{D4E}a", 2),
        ("a\u{600}b", 2),
        ("\u{4E2D}\u{94D}a", 3),
        ("#\u{FE0F}a", 3),
        ("\u{600}\u{4E2D}", 2),
        ("\u{600}\u{E9}a", 2),
        ("\u{D4E}\u{D4E}\u{4E2D}", 2),
        ("\u{4E2D}\u{600}\u{4E2D}", 4),
        ("\u{2500}\u{600}\u{2500}", 2),
        ("\u{2588}\u{2588}", 2),
        ("\u{2764}\u{4E2D}", 3),
    ];
    for (text, column) in samples {
        assert_eq!(column_after(&[text]), column, "{text:?}");
    }
    // Also in the last column, with the cursor on it.
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed("abc\u{600}aX".as_bytes());
    assert_eq!(joined(&terminal, 0, 3), ['a']);
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(1)[0].char, CellChar::Narrow('X'.into()));
    assert_eq!((screen.cursor().row, screen.cursor().column), (1, 1));
    // But ASCII that starts a run, in another read or after another
    // action, does not look at the cell before; a character that is not
    // ASCII does.
    assert_eq!(column_after(&["\u{600}", "a"]), 2);
    assert_eq!(column_after(&["\u{D4E}\u{D4E}", "a"]), 3);
    assert_eq!(column_after(&["ab\u{600}\x1b[31mc"]), 4);
    assert_eq!(column_after(&["ab\u{600}c"]), 3);
    assert_eq!(column_after(&["\u{600}", "\u{4E2D}"]), 2);
    assert_eq!(column_after(&["e", "\u{301}"]), 1);
}

#[test]
fn a_cluster_keeps_at_most_its_first_characters() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    let accents: String = std::iter::repeat_n('\u{301}', 40).collect();
    terminal.feed(format!("e{accents}x").as_bytes());
    // Its first characters, and the last one, which is not drawn.
    assert_eq!(joined(&terminal, 0, 0).len(), text::MAX_CLUSTER);
    let screen = copy(&mut terminal);
    let kept = &accents[..'\u{301}'.len_utf8() * (text::MAX_CLUSTER - 1)];
    assert_eq!(
        screen.row(0)[0].char,
        CellChar::Narrow(Grapheme::new(&format!("e{kept}")))
    );
    assert_eq!(screen.cursor().column, 2);
    // After them, one that makes it wider is kept, but not drawn.
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed(format!("\u{2764}{accents}\u{FE0F}").as_bytes());
    assert_eq!(joined(&terminal, 0, 0).last(), Some(&'\u{FE0F}'));
    let screen = copy(&mut terminal);
    assert_eq!(chars(&screen.row(0)[..2]), wide(&format!("\u{2764}{kept}")));
    assert_eq!(screen.cursor().column, 2);
}

#[test]
fn past_its_limit_a_cluster_measures_and_joins_as_in_conpty() {
    // Measured with the ConPTY that meiga ships, in its mode of graphemes.
    let accents: String = std::iter::repeat_n('\u{301}', 40).collect();
    let flags = "\u{1F1E6}\u{1F1E7}\u{1F1E8}";
    let prepended = "\u{600}".repeat(40);
    let samples = [
        // With characters that make it wider.
        (format!("\u{2764}{accents}\u{FE0F}\u{301}"), 2),
        (format!("e{accents}\u{903}\u{301}"), 2),
        (format!("\u{301}{accents}\u{903}"), 1),
        (format!("\u{301}{accents}\u{903}\u{903}"), 2),
        // With characters that join the next one: a ZWJ, a pictograph, and
        // a Devanagari virama, a consonant.
        (format!("e{accents}\u{200D}\u{1F6D1}"), 2),
        (format!("\u{2764}{accents}\u{FE0F}\u{200D}\u{1F6D1}"), 2),
        (format!("e{accents}\u{94D}\u{915}\u{94D}\u{915}"), 2),
        // With a pair of regional indicators, after which a third one
        // starts another cluster, also in a cluster that is already wide.
        (format!("\u{D4E}\u{D4E}{}{flags}", "\u{600}".repeat(30)), 3),
        (format!("{}\u{D4E}\u{D4E}{flags}", "\u{600}".repeat(32)), 3),
        // And regional indicators after characters without width: after a
        // pair, or after an accent, another one starts another cluster.
        (format!("{prepended}{flags}"), 3),
        (format!("{prepended}\u{1F1E6}\u{1F1E7}\u{301}\u{1F1E8}"), 3),
        (format!("{prepended}\u{1F1E6}\u{301}\u{1F1E7}"), 2),
    ];
    for (text, column) in &samples {
        assert_eq!(column_after(&[text]), *column, "{text:?}");
        // The next character goes after the cluster.
        let mut terminal = Terminal::new(GridSize::new(6, 2));
        terminal.feed(format!("{text}X").as_bytes());
        let cells = first_row(&mut terminal);
        assert_eq!(
            cells[usize::from(*column)],
            CellChar::Narrow('X'.into()),
            "{text:?}"
        );
    }
    // Two that make it wider at most, as the second one makes it wide, and
    // the last one.
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    let more = "\u{903}\u{903}\u{FE0F}\u{903}\u{200D}\u{301}";
    terminal.feed(format!("\u{301}{accents}{more}").as_bytes());
    let past = joined(&terminal, 0, 0);
    assert_eq!(past.len(), text::MAX_CLUSTER + 2);
    assert_eq!(
        past[text::MAX_CLUSTER - 1..],
        ['\u{903}', '\u{903}', '\u{301}']
    );
    // Also when each character joins the next one.
    let chain = format!("e{accents}{}", "\u{200D}\u{1F6D1}".repeat(20));
    assert_eq!(column_after(&[&chain]), 2);
    let mut chained = Terminal::new(GridSize::new(6, 2));
    chained.feed(chain.as_bytes());
    assert!(joined(&chained, 0, 0).len() <= text::MAX_CLUSTER + 2);
    // And a pair of regional indicators, both kept, after the two that
    // make it wider: one more.
    let mut paired = Terminal::new(GridSize::new(6, 2));
    paired.feed(format!("{}\u{D4E}\u{D4E}{flags}", "\u{600}".repeat(32)).as_bytes());
    let pair = joined(&paired, 0, 0);
    assert_eq!(pair.len(), text::MAX_CLUSTER + 3);
    assert_eq!(pair[text::MAX_CLUSTER + 1..], ['\u{1F1E6}', '\u{1F1E7}']);
    // But the first one of a pair takes the place of the last one, as any
    // character that does not make the cluster wider.
    let mut single = Terminal::new(GridSize::new(6, 2));
    single.feed(format!("{prepended}\u{1F1E6}").as_bytes());
    let last = joined(&single, 0, 0);
    assert_eq!(last.len(), text::MAX_CLUSTER);
    assert_eq!(last[text::MAX_CLUSTER - 2..], ['\u{600}', '\u{1F1E6}']);
    // They are kept, but not drawn: the cell shows the first characters.
    let screen = copy(&mut terminal);
    let kept = &accents[..'\u{301}'.len_utf8() * (text::MAX_CLUSTER - 1)];
    assert_eq!(chars(&screen.row(0)[..2]), wide(&format!("\u{301}{kept}")));
    assert_eq!(screen.cursor().column, 2);
}

#[test]
fn a_character_without_width_that_starts_a_cluster_takes_a_cell() {
    assert_eq!(column_after(&["\u{301}"]), 1);
    assert_eq!(column_after(&["\u{FEFF}a"]), 2);
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    terminal.feed("\u{200B}x".as_bytes());
    assert_eq!(
        first_row(&mut terminal)[..2],
        [
            CellChar::Narrow('\u{200B}'.into()),
            CellChar::Narrow('x'.into())
        ]
    );
}

#[test]
fn a_character_without_width_joins_the_blank_before_it() {
    // After a tab, the blank cell before the cursor.
    let mut terminal = Terminal::new(GridSize::new(20, 2));
    terminal.feed("a\t\u{301}".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[1].char, CellChar::Blank);
    assert_eq!(
        screen.row(0)[7].char,
        CellChar::Narrow(Grapheme::new(" \u{301}"))
    );
    assert_eq!(screen.cursor().column, 8);
    // The cell of a tab that starts just before the cursor, as a space.
    let mut terminal = Terminal::new(GridSize::new(20, 2));
    terminal.feed("abcdefg\t\u{301}".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(
        screen.row(0)[7].char,
        CellChar::Narrow(Grapheme::new(" \u{301}"))
    );
    assert_eq!(screen.row_text(0), "abcdefg \u{301}");
}

#[test]
fn a_cluster_that_grows_in_insert_mode_moves_what_follows_one_cell() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    // The heart, the cursor back on the x, insert mode, and VS16.
    terminal.feed("\u{2764}xy\x1b[2D\x1b[4h\u{FE0F}".as_bytes());
    let [left, right] = wide("\u{2764}\u{FE0F}");
    assert_eq!(
        first_row(&mut terminal)[..5],
        [
            left,
            right,
            CellChar::Narrow('x'.into()),
            CellChar::Narrow('y'.into()),
            CellChar::Blank,
        ]
    );
    assert_eq!(copy(&mut terminal).cursor().column, 2);
}

#[test]
fn after_the_table_of_clusters_is_emptied_every_row_is_copied_again() {
    // On a thread of its own, with a table of its own.
    std::thread::spawn(|| {
        let mut terminal = Terminal::new(GridSize::new(6, 3));
        let mut screen = Screen::new();
        terminal.feed("e\u{301}\r\n\r\nx".as_bytes());
        terminal.copy_damage(&mut screen);
        let before = screen.row(0)[0].char;
        assert_eq!(before, CellChar::Narrow(Grapheme::new("e\u{301}")));
        // The table fills up: a new cluster is its first character.
        for n in 1..text::MAX_CLUSTERS {
            let c = char::from_u32(0x4E00 + n as u32).unwrap();
            Grapheme::new(&format!("{c}\u{301}"));
        }
        terminal.feed("\x1b[2;1Ho\u{301}".as_bytes());
        terminal.copy_damage(&mut screen);
        assert_eq!(screen.row(1)[0].char, CellChar::Narrow('o'.into()));
        screen.clear_changes();
        // Once it is emptied, the next copy gives a number in the new
        // table to every cluster: only their cells change, even without
        // output.
        assert!(text::renew_clusters());
        terminal.copy_damage(&mut screen);
        let after = screen.row(0)[0].char;
        assert_eq!(after, CellChar::Narrow(Grapheme::new("e\u{301}")));
        assert_ne!(after, before);
        assert_eq!(
            screen.row(1)[0].char,
            CellChar::Narrow(Grapheme::new("o\u{301}"))
        );
        assert_eq!(
            screen.changes().collect::<Vec<_>>(),
            [(0, Columns::new(0, 1)), (1, Columns::new(0, 1))]
        );
        assert_eq!(screen.row_text(2), "x");
    })
    .join()
    .unwrap();
}
#[test]
fn a_character_on_the_right_half_of_a_wide_one_joins_it() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    // The ideograph, and the cursor back on its right half.
    terminal.feed("\u{4E2D}x\x1b[2D\u{301}".as_bytes());
    assert_eq!(joined(&terminal, 0, 0), ['\u{301}']);
    assert_eq!(copy(&mut terminal).cursor().column, 2);
}

#[test]
fn the_cursor_follows_the_program() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    let cursor = |terminal: &mut Terminal, bytes: &[u8]| {
        terminal.feed(bytes);
        let cursor = copy(terminal).cursor();
        (cursor.column, cursor.shape, cursor.blinking)
    };
    // A bar that blinks, until the program chooses another one.
    assert_eq!(cursor(&mut terminal, b""), (0, CursorShape::Beam, true));
    // DECSCUSR.
    assert_eq!(
        cursor(&mut terminal, b"\x1b[6 q"),
        (0, CursorShape::Beam, false)
    );
    assert_eq!(
        cursor(&mut terminal, b"\x1b[1 q"),
        (0, CursorShape::Block, true)
    );
    assert_eq!(
        cursor(&mut terminal, b"\x1b[4 q"),
        (0, CursorShape::Underline, false)
    );
    assert_eq!(
        cursor(&mut terminal, b"\x1b[?12h"),
        (0, CursorShape::Underline, true)
    );
    // Back to the one of meiga.
    assert_eq!(
        cursor(&mut terminal, b"\x1b[0 q"),
        (0, CursorShape::Beam, true)
    );
    assert_eq!(
        cursor(&mut terminal, b"\x1b[?12l"),
        (0, CursorShape::Beam, false)
    );
    assert_eq!(
        cursor(&mut terminal, b"\x1b[?25l"),
        (0, CursorShape::Hidden, false)
    );
    assert_eq!(
        cursor(&mut terminal, b"\x1b[?25h"),
        (0, CursorShape::Beam, false)
    );
    // On the right half of a wide character, it is drawn over all of it.
    let on_wide = cursor(&mut terminal, "a中\x1b[3G".as_bytes());
    assert_eq!(on_wide, (1, CursorShape::Beam, false));
}

#[test]
fn the_cursor_on_a_lone_right_half_stays_in_its_cell() {
    // Deleting the left half of a wide character leaves its right half
    // alone, here in the first column, with the cursor on it.
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed("中\r\x1b[P".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[0].char, CellChar::Blank);
    let cursor = screen.cursor();
    assert_eq!(
        (cursor.row, cursor.column, cursor.shape),
        (0, 0, CursorShape::Beam)
    );
    // And after a narrow character, which is not its left half.
    terminal.feed("\x1b[2Ja中\x1b[2G\x1b[P".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[1].char, CellChar::Blank);
    assert_eq!(screen.cursor().column, 1);
}

#[test]
fn the_cells_of_the_cursor_are_changes_when_it_is_drawn() {
    let mut terminal = Terminal::new(GridSize::new(6, 2));
    let mut screen = Screen::new();
    let mut changes = |terminal: &mut Terminal, bytes: &[u8]| {
        terminal.feed(bytes);
        terminal.copy_damage(&mut screen);
        let changes: Vec<_> = screen.changes().collect();
        screen.clear_changes();
        changes
    };
    changes(&mut terminal, "a中".as_bytes());
    // From the end of the row to the right half of the wide character,
    // which is drawn from its left half.
    assert_eq!(
        changes(&mut terminal, b"\x1b[3G"),
        [(0, Columns::new(1, 5))]
    );
    assert_eq!(changes(&mut terminal, b"\x1b[3G"), []);
    // Hidden, only where it was; while it is hidden, nothing.
    assert_eq!(
        changes(&mut terminal, b"\x1b[?25l"),
        [(0, Columns::new(1, 3))]
    );
    assert_eq!(changes(&mut terminal, b"\x1b[6G"), []);
    // Shown again, where it is now: in the last column, only one cell.
    assert_eq!(
        changes(&mut terminal, b"\x1b[?25h"),
        [(0, Columns::new(5, 6))]
    );
}

#[test]
fn a_synchronized_update_waits_for_its_end() {
    let mut terminal = Terminal::new(GridSize::new(10, 1));
    let before = Instant::now();
    assert_eq!(terminal.feed(b"\x1b[?2026hola\x1b[c"), Changes::default());
    let deadline = terminal.sync_deadline().unwrap();
    assert!(deadline > before);
    assert!(deadline <= Instant::now() + std::time::Duration::from_millis(150));
    assert_eq!(copy(&mut terminal).row_text(0), "");

    // When the deadline passes.
    let answers = Changes {
        responses: true,
        ..Changes::default()
    };
    assert_eq!(terminal.end_sync(), answers);
    assert_eq!(terminal.sync_deadline(), None);
    assert_eq!(copy(&mut terminal).row_text(0), "ola");
    assert_eq!(responses(&mut terminal), b"\x1b[?6c");

    // When the program ends it.
    terminal.feed(b"\x1b[?2026hxy");
    assert_eq!(copy(&mut terminal).row_text(0), "ola");
    terminal.feed(b"z\x1b[?2026l");
    assert_eq!(terminal.sync_deadline(), None);
    assert_eq!(copy(&mut terminal).row_text(0), "olaxyz");
}

#[test]
fn after_a_resize_everything_is_copied_again() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"ola");
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    screen.clear_changes();
    for size in [GridSize::new(20, 5), GridSize::new(5, 2)] {
        terminal.resize(size);
        assert_eq!(terminal.size(), size);
        terminal.copy_damage(&mut screen);
        assert_eq!(screen.size(), size);
        assert!(screen.all_changed());
        assert_eq!(screen.row_text(0), "ola");
        screen.clear_changes();
    }
}

#[test]
fn the_grid_is_never_smaller_than_two_columns_and_one_row() {
    let mut terminal = Terminal::new(GridSize::new(0, 0));
    assert_eq!(terminal.size(), MIN_SIZE);
    terminal.feed("中😀ab\r\n中\x1b[5;5H中\x1b[2@\x1b[L".as_bytes());
    terminal.resize(GridSize::new(1, 0));
    assert_eq!(terminal.size(), MIN_SIZE);
    terminal.feed("中中".as_bytes());
    let screen = copy(&mut terminal);
    assert_eq!(screen.size(), MIN_SIZE);
    assert_eq!(screen.row_text(0), "中");
}

/// The text of each row of the screen.
fn texts(terminal: &mut Terminal) -> Vec<String> {
    let screen = copy(terminal);
    (0..screen.size().rows)
        .map(|row| screen.row_text(row))
        .collect()
}

/// The row and the column of the cursor.
fn cursor_at(terminal: &Terminal) -> (u16, u16) {
    let cursor = terminal.cursor();
    (cursor.row, cursor.column)
}

#[test]
fn a_taller_screen_adds_blank_rows_and_leaves_the_history_alone() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"a\r\nb\r\nc\r\nd\r\ne");
    terminal.resize(GridSize::new(10, 5));
    assert_eq!(texts(&mut terminal), ["c", "d", "e", "", ""]);
    assert_eq!(cursor_at(&terminal), (2, 1));
    assert_eq!(terminal.history().rows, 2);
}

#[test]
fn a_shorter_screen_keeps_the_cursor_and_the_rows_above_it() {
    // Only blank rows go when the text fits.
    let mut terminal = Terminal::new(GridSize::new(10, 5));
    terminal.feed(b"a\r\nb");
    terminal.resize(GridSize::new(10, 3));
    assert_eq!(texts(&mut terminal), ["a", "b", ""]);
    assert_eq!(cursor_at(&terminal), (1, 1));
    assert_eq!(terminal.history().rows, 0);

    // When it does not, the first rows go into the history, and they stay
    // there when the screen grows again.
    let mut terminal = Terminal::new(GridSize::new(10, 5));
    terminal.feed(b"a\r\nb\r\nc");
    terminal.resize(GridSize::new(10, 2));
    assert_eq!(texts(&mut terminal), ["b", "c"]);
    assert_eq!(cursor_at(&terminal), (1, 1));
    terminal.resize(GridSize::new(10, 5));
    assert_eq!(texts(&mut terminal), ["b", "c", "", "", ""]);
    assert_eq!(cursor_at(&terminal), (1, 1));
    assert_eq!(terminal.history().rows, 1);
}

#[test]
fn narrower_lines_wrap_downwards_and_join_again_when_wider() {
    let mut terminal = Terminal::new(GridSize::new(8, 3));
    terminal.feed(b"abcdef\r\nxy");
    terminal.resize(GridSize::new(4, 3));
    assert_eq!(texts(&mut terminal), ["abcd", "ef", "xy"]);
    assert_eq!(cursor_at(&terminal), (2, 2));
    assert_eq!(terminal.history().rows, 0);
    terminal.resize(GridSize::new(8, 3));
    assert_eq!(texts(&mut terminal), ["abcdef", "xy", ""]);
    assert_eq!(cursor_at(&terminal), (1, 2));
    terminal.feed(b"z");
    assert_eq!(texts(&mut terminal), ["abcdef", "xyz", ""]);
}

#[test]
fn the_cursor_keeps_its_row_when_many_rows_below_it_wrap() {
    // As in ConPTY: the screen starts at the row of the cursor, and the rows
    // that do not fit below it go away.
    let mut terminal = Terminal::new(GridSize::new(4, 4));
    terminal.feed(b"x\r\na\r\nbbbb\r\ncccc\x1b[2;1H");
    terminal.resize(GridSize::new(2, 4));
    assert_eq!(texts(&mut terminal), ["a", "bb", "bb", "cc"]);
    assert_eq!(cursor_at(&terminal), (0, 0));
    terminal.feed(b"A");
    assert_eq!(texts(&mut terminal)[0], "A");
}

#[test]
fn the_cursor_keeps_its_place_after_the_last_character_of_a_full_row() {
    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed(b"abcd");
    terminal.resize(GridSize::new(6, 2));
    terminal.feed(b"e");
    assert_eq!(texts(&mut terminal), ["abcde", ""]);

    let mut terminal = Terminal::new(GridSize::new(4, 2));
    terminal.feed(b"abcd");
    terminal.resize(GridSize::new(2, 2));
    terminal.feed(b"e");
    assert_eq!(texts(&mut terminal), ["cd", "e"]);
}

#[test]
fn the_alternate_screen_starts_with_no_wrap_pending() {
    // Measured with the ConPTY that meiga ships: the cursor of the
    // alternate screen keeps its place, but not the wrap pending on the
    // primary one, which `?1049l` gives back. `?1049h` on the alternate
    // screen makes a new one, empty and with no wrap pending, but with the
    // cursor in its place.
    for (text, rows) in [
        ("xxxx\x1b[?1049hY", ["   Y", ""]),
        ("xxxx\x1b[?1049h\x1b[?1049lY", ["xxxx", "Y"]),
        ("ab\x1b[?1049h\x1b[2;2HQQ\x1b[?1049hZ", ["", "   Z"]),
        ("\x1b[?1049h\x1b[2Hqqqq\x1b[?1049hZ", ["", "   Z"]),
    ] {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(text.as_bytes());
        assert_eq!(texts(&mut terminal), rows, "{text:?}");
    }
}

#[test]
fn the_alternate_screen_starts_with_only_the_colours_of_the_rendition() {
    // Measured with the ConPTY that meiga ships: a new alternate screen
    // keeps the colours of the cursor, as when it erases, but neither its
    // other attributes nor its hyperlink, also at `?1049h` on the alternate
    // screen; and `?1049l` gives back the ones that it saved.
    let first = |text: &str| {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(text.as_bytes());
        let link = terminal.term.grid()[Line(0)][Column(0)].hyperlink();
        let screen = copy(&mut terminal);
        let cell = &screen.row(0)[0];
        (cell.fg, cell.bg, cell.underline, cell.flags, link.is_some())
    };
    let styled = "\x1b[31;44;58;5;3;1;3;4;7;8;9m\x1b]8;;https://meiga\x1b\\";
    let coloured = first("\x1b[31;44;58;5;3mU");
    assert_eq!(first(&format!("{styled}\x1b[?1049hU")), coloured);
    assert_eq!(first(&format!("\x1b[?1049h{styled}\x1b[?1049hU")), coloured);
    assert_eq!(
        first(&format!("{styled}\x1b[?1049h\x1b[0m\x1b[?1049lU")),
        first(&format!("{styled}U"))
    );
}

#[test]
fn the_primary_screen_that_a_resize_set_aside_gives_back_its_wrap() {
    // Measured with the ConPTY that meiga ships: a resize on the alternate
    // screen does not change the wrap that `?1049l` gives back, also
    // without autowrap, so the next character goes to the next row.
    let given_back = "\x1b[?7l\x1b[?1049l\x1b[?7hY";
    let saved_again = "\x1b[?7l\x1b[?1049l\x1b7\x1b[?7h\x1b8Y";
    for (sizes, text, rows) in [
        (&[(4, 3)][..], given_back, &["xxxx", "Y", ""][..]),
        (&[(4, 3), (4, 2)], given_back, &["xxxx", "Y"]),
        (&[(4, 3), (4, 2)], saved_again, &["xxxx", "Y"]),
    ] {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.feed(b"xxxx\x1b[?1049h");
        for &(columns, lines) in sizes {
            terminal.resize(GridSize::new(columns, lines));
        }
        terminal.feed(text.as_bytes());
        assert_eq!(texts(&mut terminal), rows, "{sizes:?} {text:?}");
    }
}

#[test]
fn on_the_alternate_screen_the_primary_one_gets_the_last_size_when_the_program_leaves() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"a\r\nb\r\nc\r\nd\r\ne\x1b[?1049h\x1b[HALT");
    terminal.resize(GridSize::new(10, 5));
    assert_eq!(texts(&mut terminal), ["ALT", "", "", "", ""]);
    terminal.resize(GridSize::new(4, 2));
    assert_eq!(texts(&mut terminal), ["ALT", ""]);
    // Back to the size that the primary screen had: it does not change.
    terminal.resize(GridSize::new(10, 3));
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(texts(&mut terminal), ["c", "d", "e"]);
    assert_eq!(cursor_at(&terminal), (2, 1));
    assert_eq!(terminal.history().rows, 2);

    // Taller: blank rows at the bottom, as on the primary screen, and the
    // history stays where it is.
    terminal.feed(b"\x1b[?1049h");
    terminal.resize(GridSize::new(10, 5));
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(texts(&mut terminal), ["c", "d", "e", "", ""]);
    assert_eq!(cursor_at(&terminal), (2, 1));
    assert_eq!(terminal.history().rows, 2);
}

#[test]
fn a_wider_window_forgets_the_colour_of_a_screen_that_was_cleared() {
    // alacritty_terminal only clears again the cells of a row that something
    // wrote on, unless the last one has another colour: the ones that a wider
    // window adds have none.
    for (before, after) in [
        ("\x1b[44m\x1b[2J\x1b[m", "\x1b[2J"),
        ("\x1b[?1049h\x1b[44m\x1b[2J\x1b[m", "\x1b[2J"),
        ("\x1b[?1049h\x1b[44m\x1b[2J\x1b[m\x1b[?1049l", "\x1b[?1049h"),
    ] {
        let mut terminal = Terminal::new(GridSize::new(4, 2));
        terminal.set_history_size(0);
        terminal.feed(before.as_bytes());
        terminal.resize(GridSize::new(6, 2));
        terminal.feed(after.as_bytes());
        let screen = copy(&mut terminal);
        let blue = (0..2)
            .flat_map(|row| screen.row(row))
            .filter(|cell| cell.bg != Color::Default)
            .count();
        assert_eq!(blue, 0, "{before:?}, {after:?}");
    }
}

#[test]
fn the_output_after_leaving_the_alternate_screen_reaches_the_primary_one() {
    // In the same read, inside a synchronized update, and in one that ends at
    // its deadline.
    for (output, end) in [
        (&b"\x1b[?1049lX"[..], false),
        (b"\x1b[?2026h\x1b[?1049lX\x1b[?2026l", false),
        (b"\x1b[?2026h\x1b[?1049lX", true),
    ] {
        let mut terminal = Terminal::new(GridSize::new(10, 3));
        terminal.feed(b"a\r\nb\x1b[?1049h");
        terminal.resize(GridSize::new(10, 4));
        terminal.feed(output);
        if end {
            terminal.end_sync();
        }
        assert_eq!(texts(&mut terminal), ["a", "bX", "", ""], "{output:?}");
    }
}

#[test]
fn a_reset_on_the_alternate_screen_leaves_an_empty_primary_screen_with_history() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"a\r\nb\r\nc\r\nd\x1b[?1049h");
    terminal.resize(GridSize::new(10, 4));
    terminal.feed(b"\x1bc");
    assert!(!terminal.modes().alt_screen);
    assert_eq!(texts(&mut terminal), ["", "", "", ""]);
    assert_eq!(terminal.history().rows, 0);
    terminal.feed(b"1\r\n2\r\n3\r\n4\r\n5\r\n6");
    assert_eq!(texts(&mut terminal), ["3", "4", "5", "6"]);
    assert_eq!(terminal.history().rows, 2);
}

#[test]
fn a_restart_moves_the_screen_to_the_history_and_leaves_a_new_terminal() {
    let size = GridSize::new(20, 4);
    let new = Terminal::new(size);
    // A program that changed what a new one expects, and ended with the
    // view of the history up.
    let mut terminal = Terminal::new(size);
    terminal.feed(b"1\r\n2\r\n3\r\n4\r\n5\r\n6");
    terminal.feed(
        b"\x1b[3;5H\x1b[31;1m\x1b7\x1b[3g\x1b)0\x0e\x1b[2;3r\x1b[?6h\x1b[?7l\x1b[4h\x1b[20h\
          \x1b[4 q\x1b[?25l\x1b]4;1;rgb:12/34/56\x07\x1b]11;rgb:01/02/03\x07\
          \x1b]12;rgb:04/05/06\x07\x1b]0;vello\x07",
    );
    terminal.scroll(Scroll::Rows(1));
    terminal.restart();
    assert_eq!(terminal.history(), History { rows: 6, offset: 0 });
    assert_eq!(texts(&mut terminal), ["", "", "", ""]);
    assert_eq!(terminal.cursor(), new.cursor());
    assert_eq!(terminal.modes(), new.modes());
    assert_eq!(terminal.palette(), new.palette());
    assert_eq!(terminal.title(), None);
    terminal.scroll(Scroll::Top);
    assert_eq!(texts(&mut terminal), ["1", "2", "3", "4"]);
    terminal.scroll(Scroll::Bottom);

    // ASCII, with the default colours, and a tab stop every 8 columns.
    terminal.feed(b"q\tx");
    let screen = copy(&mut terminal);
    assert_eq!(screen.row_text(0), "q       x");
    assert_eq!(screen.row(0)[0], narrow('q'));
    // Without inserting, and the rows from the top of the screen.
    terminal.feed(b"\x1b[1;1Hy\x1b[4;1Hlast");
    assert_eq!(texts(&mut terminal)[..], ["y       x", "", "", "last"]);
    // A line feed without a carriage return, and wrapping.
    terminal.feed(b"\x1b[2;3H\n");
    assert_eq!(cursor_at(&terminal), (2, 2));
    terminal.feed(b"\x1b[2;1Habcdefghijklmnopqrstuvw");
    assert_eq!(texts(&mut terminal)[1..3], ["abcdefghijklmnopqrst", "uvw"]);
    // The saved cursor is the one at the top-left corner.
    terminal.feed(b"\x1b8z");
    let screen = copy(&mut terminal);
    assert_eq!(screen.row(0)[0], narrow('z'));

    // On the alternate screen, with the keys and the mouse of the program,
    // and a synchronized update open with a question.
    let mut terminal = Terminal::new(size);
    terminal.feed(b"un\x1b[?1049h\x1b[?1h\x1b=\x1b[?1002;1006h\x1b[?1004h\x1b[?2004h\x1b[?9001h");
    terminal.feed(b"\x1b[?1007l\x1b]10;rgb:ab/cd/ef\x07ALT\x1b[?2026h\x1b[c");
    assert!(responses(&mut terminal).is_empty());
    terminal.restart();
    assert!(responses(&mut terminal).is_empty());
    assert_eq!(terminal.sync_deadline(), None);
    assert_eq!(terminal.modes(), new.modes());
    assert_eq!(terminal.palette(), new.palette());
    assert_eq!(terminal.history().rows, 1);
    assert_eq!(texts(&mut terminal), ["", "", "", ""]);
}

#[test]
fn the_cursor_is_at_the_start_of_an_empty_row_also_with_the_view_up() {
    assert!(Terminal::new(GridSize::new(10, 3)).at_empty_row_start());
    let mut terminal = ten_lines();
    assert!(!terminal.at_empty_row_start());
    terminal.scroll(Scroll::Top);
    assert_eq!(terminal.cursor().column, 0);
    assert!(!terminal.at_empty_row_start());
    // At the start of a row with text, after a carriage return.
    terminal.feed(b"\r");
    assert!(!terminal.at_empty_row_start());
    terminal.feed(b"\n");
    assert!(terminal.at_empty_row_start());
    // A row with a colour is not empty.
    terminal.feed(b"\x1b[44m \x1b[0m\r");
    assert!(!terminal.at_empty_row_start());
    // Nor one that continues the row above, which wraps into it.
    terminal.feed(b"\r\nabcdefghij \r");
    assert!(!terminal.at_empty_row_start());
    terminal.feed(b"\r\n");
    assert!(terminal.at_empty_row_start());
}

/// A terminal of 10 × 3 with the lines 1 to 10: 7 of them in the history.
fn ten_lines() -> Terminal {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(ten_lines_text().as_bytes());
    terminal
}

/// The lines 1 to 10.
fn ten_lines_text() -> String {
    let lines: Vec<String> = (1..=10).map(|line| line.to_string()).collect();
    lines.join("\r\n")
}

#[test]
fn the_line_feeds_that_scroll_the_whole_screen_are_counted() {
    let mut terminal = Terminal::new(GridSize::new(10, 4));
    // Down to the last row, nothing scrolls.
    terminal.feed(b"one\r\ntwo\r\nthree\r\nfour");
    assert_eq!(terminal.take_scrolled(), 0);
    terminal.feed(b"\r\nfive\x0b\x0csix\x1bDseven\x1bEeight");
    assert_eq!(terminal.take_scrolled(), 5);
    assert_eq!(terminal.take_scrolled(), 0);
    // In a region below the first row, the others stay on the screen; and
    // from another row, the line feed only moves the cursor.
    terminal.feed(b"\x1b[2;4r\x1b[4;1H\n\n\x1b[r\x1b[2;1H\n");
    assert_eq!(terminal.take_scrolled(), 0);
    // Also with the history full, on the alternate screen, and in a
    // synchronized update once it ends.
    terminal.set_history_size(2);
    terminal.feed(b"\x1b[4;1H\n\n\n\n\n\n");
    assert_eq!(terminal.take_scrolled(), 6);
    terminal.feed(b"\x1b[?1049h\x1b[4;1H\n\n\x1b[?1049l");
    assert_eq!(terminal.take_scrolled(), 2);
    terminal.feed(b"\x1b[?2026h\x1b[4;1H\n\n\n");
    assert_eq!(terminal.take_scrolled(), 0);
    terminal.feed(b"\x1b[?2026l");
    assert_eq!(terminal.take_scrolled(), 3);
}

#[test]
fn the_view_moves_through_the_history() {
    let mut terminal = ten_lines();
    assert_eq!(terminal.history(), History { rows: 7, offset: 0 });
    assert!(terminal.scroll(Scroll::Rows(2)));
    assert_eq!(texts(&mut terminal), ["6", "7", "8"]);
    // The cursor is in a row that the view does not show.
    assert_eq!(terminal.cursor().shape, CursorShape::Hidden);
    assert!(terminal.scroll(Scroll::PageUp));
    assert_eq!(texts(&mut terminal), ["3", "4", "5"]);
    assert!(terminal.scroll(Scroll::Top));
    assert_eq!(texts(&mut terminal), ["1", "2", "3"]);
    assert!(!terminal.scroll(Scroll::Rows(1)));
    assert!(terminal.scroll(Scroll::PageDown));
    assert_eq!(texts(&mut terminal), ["4", "5", "6"]);
    assert!(terminal.scroll_to(1));
    assert_eq!(texts(&mut terminal), ["7", "8", "9"]);
    assert!(terminal.scroll_to(100));
    assert_eq!(terminal.history(), History { rows: 7, offset: 7 });
    assert!(terminal.scroll(Scroll::Bottom));
    assert_eq!(texts(&mut terminal), ["8", "9", "10"]);
    assert_eq!(terminal.cursor().shape, CursorShape::Beam);
    assert!(!terminal.scroll(Scroll::Rows(-1)));
}

#[test]
fn the_output_does_not_move_the_view_of_the_history() {
    let mut terminal = ten_lines();
    terminal.scroll(Scroll::Rows(2));
    terminal.feed(b"\r\n11\r\n12");
    assert_eq!(texts(&mut terminal), ["6", "7", "8"]);
    assert_eq!(terminal.history(), History { rows: 9, offset: 4 });
}

#[test]
fn the_rows_that_leave_a_region_below_the_top_do_not_move_the_view() {
    // They do not go into the history. The region scrolls with line feeds at
    // its bottom, with `CSI S`, and with characters and a tab that wrap
    // there; `CSI M` moves the rows below the cursor, which is not on the
    // first row; and a region that is not valid changes nothing.
    for output in [
        &b"\x1b[2;3r\x1b[3;1H\n\n\n\n\n\n\n\n\n\n"[..],
        b"\x1b[2;3r\x1b[S\x1b[S\x1b[S",
        b"\x1b[2;3r\x1b[3;1Habcdefghijklmnopqrstuvwxy",
        b"\x1b[2;3r\x1b[3;10Hx\t",
        b"\x1b[2;3r\x1b[1;1r\x1b[3;1H\n\n",
        b"\x1b[2;1H\x1b[M\x1b[M",
    ] {
        let mut terminal = ten_lines();
        terminal.scroll(Scroll::Rows(2));
        terminal.feed(output);
        assert_eq!(
            terminal.history(),
            History { rows: 7, offset: 2 },
            "{output:?}"
        );
        assert_eq!(texts(&mut terminal), ["6", "7", "8"], "{output:?}");
    }

    // From the first row of the history, it does not go beyond it.
    let mut terminal = ten_lines();
    terminal.scroll(Scroll::Top);
    terminal.feed(b"\x1b[2;3r\x1b[3;1H\n\n\n\n\n\n\n\n\n\n");
    assert_eq!(terminal.history(), History { rows: 7, offset: 7 });
    assert_eq!(texts(&mut terminal), ["1", "2", "3"]);

    // A region that starts at the top sends its rows to the history, and the
    // view moves with them.
    let mut terminal = ten_lines();
    terminal.scroll(Scroll::Rows(2));
    terminal.feed(b"\x1b[1;2r\x1b[2;1H\n\n");
    assert_eq!(terminal.history(), History { rows: 9, offset: 4 });
    assert_eq!(texts(&mut terminal), ["6", "7", "8"]);

    // And `CSI M` moves up the rows below the cursor, with a blank one at the
    // bottom.
    let mut terminal = ten_lines();
    terminal.feed(b"\x1b[2;1H\x1b[M");
    assert_eq!(terminal.history(), History { rows: 7, offset: 0 });
    assert_eq!(texts(&mut terminal), ["8", "10", ""]);
}

/// With the view two rows above the screen of `terminal`, two line feeds at
/// the bottom of the screen: the rows go into the history, and the view
/// keeps showing the same ones.
fn assert_the_rows_go_into_the_history(terminal: &mut Terminal) {
    terminal.scroll(Scroll::Bottom);
    terminal.scroll(Scroll::Rows(2));
    let shown = texts(terminal);
    let rows = terminal.history().rows;
    let bottom = terminal.size().rows;
    terminal.feed(format!("\x1b[{bottom};1H\n\n").as_bytes());
    assert_eq!(texts(terminal), shown);
    assert_eq!(
        terminal.history(),
        History {
            rows: rows + 2,
            offset: 4
        }
    );
}

#[test]
fn a_new_size_a_reset_or_deccolm_make_the_region_the_whole_screen_again() {
    let mut terminal = ten_lines();
    terminal.feed(b"\x1b[2;3r");
    terminal.resize(GridSize::new(10, 4));
    assert_the_rows_go_into_the_history(&mut terminal);

    // A region of the alternate screen, which the primary one gets back
    // with another size.
    let mut terminal = ten_lines();
    terminal.feed(b"\x1b[?1049h");
    terminal.resize(GridSize::new(10, 4));
    terminal.feed(b"\x1b[2;3r\x1b[?1049l");
    assert_the_rows_go_into_the_history(&mut terminal);

    let mut terminal = ten_lines();
    terminal.feed(b"\x1b[2;3r\x1bc1\r\n2\r\n3\r\n4\r\n5\r\n6");
    assert_the_rows_go_into_the_history(&mut terminal);

    // DECCOLM, set or reset: alacritty_terminal keeps the columns, but it
    // clears the screen and the region.
    for column_mode in [&b"\x1b[?3h"[..], b"\x1b[?3l"] {
        let mut terminal = ten_lines();
        terminal.feed(b"\x1b[2;3r");
        terminal.feed(column_mode);
        assert_the_rows_go_into_the_history(&mut terminal);
    }
}

#[test]
fn a_resize_keeps_the_view_inside_the_history() {
    let mut terminal = ten_lines();
    terminal.scroll(Scroll::Top);
    for size in [
        GridSize::new(10, 8),
        GridSize::new(2, 2),
        GridSize::new(10, 3),
    ] {
        terminal.resize(size);
        let history = terminal.history();
        assert!(history.offset <= history.rows, "{size:?}: {history:?}");
        copy(&mut terminal);
    }
    // At the bottom, it stays at the bottom.
    terminal.scroll(Scroll::Bottom);
    terminal.resize(GridSize::new(10, 2));
    assert_eq!(terminal.history().offset, 0);
}

#[test]
fn the_history_keeps_as_many_lines_as_it_is_given() {
    // Fewer: the oldest ones go, and the view stays inside the history.
    let mut terminal = ten_lines();
    terminal.scroll(Scroll::Top);
    terminal.set_history_size(4);
    assert_eq!(terminal.history(), History { rows: 4, offset: 4 });
    assert_eq!(texts(&mut terminal), ["4", "5", "6"]);
    terminal.scroll(Scroll::Bottom);
    terminal.feed(b"\r\n11\r\n12");
    assert_eq!(terminal.history().rows, 4);
    // More: the next lines stay too.
    terminal.set_history_size(6);
    terminal.feed(b"\r\n13");
    assert_eq!(terminal.history().rows, 5);
    // None: only the screen.
    terminal.set_history_size(0);
    assert_eq!(terminal.history(), History { rows: 0, offset: 0 });
    terminal.feed(b"\r\n14");
    assert_eq!(texts(&mut terminal), ["12", "13", "14"]);
    assert_eq!(terminal.history().rows, 0);

    // The selection, which can be on the lines that go, goes with fewer
    // lines, and stays with more.
    let mut terminal = ten_lines();
    terminal.set_history_size(8);
    terminal.select(SelectionKind::Cells, GridPoint::new(0, 0), Side::Left);
    terminal.select_to(GridPoint::new(0, 1), Side::Right);
    terminal.set_history_size(9);
    assert!(terminal.has_selection());
    terminal.set_history_size(8);
    assert!(!terminal.has_selection());

    // On the alternate screen, the primary one gets it, also when a resize
    // set it aside, and after a reset there.
    for resize in [false, true] {
        let mut terminal = ten_lines();
        terminal.feed(b"\x1b[?1049h");
        if resize {
            terminal.resize(GridSize::new(10, 4));
        }
        terminal.set_history_size(2);
        terminal.feed(b"\x1b[?1049l");
        assert_eq!(terminal.history().rows, 2, "resize {resize}");
    }
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.set_history_size(2);
    terminal.feed(b"\x1b[?1049h");
    terminal.resize(GridSize::new(10, 4));
    terminal.feed(b"\x1bc");
    terminal.feed(ten_lines_text().as_bytes());
    assert_eq!(terminal.history().rows, 2);
}

#[test]
fn erasing_a_blank_screen_without_history_moves_nothing_to_it() {
    // As in ConPTY and Windows Terminal: the ConPTY of Windows erases the
    // screen at the start of each tab (subphase 8.6).
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"\x1b[2J");
    assert_eq!(terminal.history().rows, 0);
    // With a colour, the screen takes it, as before.
    terminal.feed(b"\x1b[44m\x1b[2J\x1b[m");
    assert_eq!(terminal.history().rows, 0);
    assert_eq!(copy(&mut terminal).row(2)[9].bg, Color::Indexed(4));

    // A screen with something moves its rows, up to the last one with
    // something, as before; and a blank one after it, nothing more.
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"a\r\nb\x1b[2J");
    assert_eq!(terminal.history().rows, 2);
    assert_eq!(texts(&mut terminal), ["", "", ""]);
    terminal.feed(b"\x1b[2J");
    assert_eq!(terminal.history().rows, 2);
    terminal.scroll(Scroll::Top);
    assert_eq!(texts(&mut terminal)[..2], ["a", "b"]);
}

#[test]
fn a_line_feed_unmarks_the_row_that_it_leaves() {
    // As in ConPTY and Windows Terminal: the program separated the rows,
    // which the copy and a new width no longer join (subphase 8.6).
    for line_feed in ["\n", "\x0b", "\x0c", "\x1bD", "\x1bE"] {
        let mut terminal = Terminal::new(GridSize::new(10, 4));
        // The first line does not fit in a row, and the cursor goes back to
        // it.
        terminal.feed(b"0123456789abc\x1b[1;5H");
        terminal.feed(line_feed.as_bytes());
        terminal.select(SelectionKind::Lines, GridPoint::new(1, 0), Side::Left);
        assert_eq!(
            terminal.selection_text().as_deref(),
            Some("0123456789"),
            "{line_feed:?}"
        );
        terminal.resize(GridSize::new(20, 4));
        assert_eq!(
            texts(&mut terminal)[..2],
            ["0123456789", "abc"],
            "{line_feed:?}"
        );
    }

    // Moving the cursor out of it keeps it marked; and so does a line feed
    // from the row that it goes on in.
    for leave in ["\x1b[1;5H\x1b[2;1H", "\r\n"] {
        let mut terminal = Terminal::new(GridSize::new(10, 4));
        terminal.feed(b"0123456789abc");
        terminal.feed(leave.as_bytes());
        terminal.select(SelectionKind::Lines, GridPoint::new(1, 0), Side::Left);
        assert_eq!(
            terminal.selection_text().as_deref(),
            Some("0123456789abc"),
            "{leave:?}"
        );
    }
}

/// The selected cells of `row`: `#` for each one, and `.` for the others.
fn marks(screen: &Screen, row: u16) -> String {
    screen
        .row(row)
        .iter()
        .map(|cell| {
            if cell.flags.contains(CellFlags::SELECTED) {
                '#'
            } else {
                '.'
            }
        })
        .collect()
}

#[test]
fn a_selection_of_cells_marks_them_and_gives_their_text() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"ola mundo\r\nadeus");
    let mut screen = Screen::new();
    terminal.copy_damage(&mut screen);
    screen.clear_changes();

    // A click that does not move selects nothing.
    terminal.select(SelectionKind::Cells, GridPoint::new(1, 0), Side::Left);
    assert!(!terminal.has_selection());
    assert_eq!(terminal.selection_text(), None);
    terminal.copy_damage(&mut screen);
    assert_eq!(screen.changes().count(), 0);

    // From the left of the second cell to the right of the sixth one.
    terminal.select_to(GridPoint::new(5, 0), Side::Right);
    assert!(terminal.has_selection());
    assert_eq!(terminal.selection_text().as_deref(), Some("la mu"));
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), ".#####....");
    assert_eq!(
        screen.changes().collect::<Vec<_>>(),
        [(0, Columns::new(1, 6))]
    );
    screen.clear_changes();

    // To the left of the third cell of the next row: the rest of the first
    // row, with an LF at its end, and two cells of the second one.
    terminal.select_to(GridPoint::new(2, 1), Side::Left);
    assert_eq!(terminal.selection_text().as_deref(), Some("la mundo\nad"));
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), ".#########");
    assert_eq!(marks(&screen, 1), "##........");
    assert_eq!(
        screen.changes().collect::<Vec<_>>(),
        [(0, Columns::new(6, 10)), (1, Columns::new(0, 2))]
    );
    screen.clear_changes();

    // Backwards, from where it started.
    terminal.select_to(GridPoint::new(0, 0), Side::Left);
    assert_eq!(terminal.selection_text().as_deref(), Some("o"));
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), "#.........");
    assert_eq!(marks(&screen, 1), "..........");
    screen.clear_changes();

    assert!(terminal.clear_selection());
    assert!(!terminal.clear_selection());
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), "..........");
    assert_eq!(
        screen.changes().collect::<Vec<_>>(),
        [(0, Columns::new(0, 1))]
    );
    assert_eq!(screen.row_text(0), "ola mundo");
}

#[test]
fn a_double_click_selects_a_word_a_path_or_up_to_the_other_bracket() {
    let mut terminal = Terminal::new(GridSize::new(40, 2));
    terminal.feed("cat C:\\x\\f.rs:12:5 (ok, \"si\") a  b\r\n中文 ok".as_bytes());
    let mut word = |column, row| {
        terminal.select(
            SelectionKind::Words,
            GridPoint::new(column, row),
            Side::Left,
        );
        terminal.selection_text()
    };
    assert_eq!(word(1, 0).as_deref(), Some("cat"));
    // Neither the colons nor the backslashes end a word.
    assert_eq!(word(9, 0).as_deref(), Some("C:\\x\\f.rs:12:5"));
    assert_eq!(word(20, 0).as_deref(), Some("ok"));
    assert_eq!(word(25, 0).as_deref(), Some("si"));
    // On a bracket, up to the other one, in both directions.
    assert_eq!(word(19, 0).as_deref(), Some("(ok, \"si\")"));
    assert_eq!(word(28, 0).as_deref(), Some("(ok, \"si\")"));
    // On a space or a separator, only it.
    assert_eq!(word(3, 0).as_deref(), Some(" "));
    assert_eq!(word(31, 0).as_deref(), Some(" "));
    assert_eq!(word(22, 0).as_deref(), Some(","));
    // Past the end of the text, a cell without text.
    assert_eq!(word(36, 0), None);
    // On either half of a wide character.
    assert_eq!(word(1, 1).as_deref(), Some("中文"));
    assert_eq!(word(2, 1).as_deref(), Some("中文"));
}

#[test]
fn a_triple_click_selects_the_rows_of_a_line() {
    let mut terminal = Terminal::new(GridSize::new(10, 4));
    // The first line does not fit in a row.
    terminal.feed(b"0123456789abc\r\nnext");
    terminal.select(SelectionKind::Lines, GridPoint::new(1, 1), Side::Left);
    // Without an LF at the end: pasted into a shell, it does not run.
    assert_eq!(terminal.selection_text().as_deref(), Some("0123456789abc"));
    let screen = copy(&mut terminal);
    assert_eq!(marks(&screen, 0), "##########");
    assert_eq!(marks(&screen, 1), "##########");
    assert_eq!(marks(&screen, 2), "..........");

    // Dragging to the next line adds it.
    terminal.select_to(GridPoint::new(0, 2), Side::Left);
    assert_eq!(
        terminal.selection_text().as_deref(),
        Some("0123456789abc\nnext")
    );
}

#[test]
fn a_wide_character_is_selected_whole() {
    let mut terminal = Terminal::new(GridSize::new(10, 2));
    terminal.feed("a中b".as_bytes());
    // From its right half.
    terminal.select(SelectionKind::Cells, GridPoint::new(2, 0), Side::Left);
    terminal.select_to(GridPoint::new(3, 0), Side::Right);
    assert_eq!(terminal.selection_text().as_deref(), Some("中b"));
    assert_eq!(marks(&copy(&mut terminal), 0), ".###......");
    // To its left half.
    terminal.select(SelectionKind::Cells, GridPoint::new(0, 0), Side::Left);
    terminal.select_to(GridPoint::new(1, 0), Side::Right);
    assert_eq!(terminal.selection_text().as_deref(), Some("a中"));
    assert_eq!(marks(&copy(&mut terminal), 0), "###.......");
}

#[test]
fn the_selection_moves_with_the_text_and_goes_away_with_it() {
    let mut terminal = Terminal::new(GridSize::new(10, 3));
    terminal.feed(b"ab\r\ncd\r\nef");
    let mut screen = Screen::new();
    terminal.select(SelectionKind::Cells, GridPoint::new(0, 1), Side::Left);
    terminal.select_to(GridPoint::new(0, 1), Side::Right);
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 1), "#.........");
    screen.clear_changes();

    // The screen scrolls up: the selection goes up with its text.
    terminal.feed(b"\r\ngh");
    assert_eq!(terminal.selection_text().as_deref(), Some("c"));
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), "#.........");
    assert_eq!(marks(&screen, 1), "..........");
    screen.clear_changes();

    // From the first row to the second one, and the program clears the
    // first one: the selection goes away, also from the second row, which
    // did not change.
    terminal.select(SelectionKind::Cells, GridPoint::new(0, 0), Side::Left);
    terminal.select_to(GridPoint::new(1, 1), Side::Right);
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), "##########");
    assert_eq!(marks(&screen, 1), "##........");
    screen.clear_changes();
    terminal.feed(b"\x1b[1;1H\x1b[K");
    assert!(!terminal.has_selection());
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 0), "..........");
    assert_eq!(marks(&screen, 1), "..........");
    assert_eq!(screen.row_text(1), "ef");

    // Writing over it does not remove it, but clearing the screen does.
    terminal.select(SelectionKind::Lines, GridPoint::new(0, 2), Side::Left);
    terminal.feed(b"\x1b[3;1Hxy");
    assert_eq!(terminal.selection_text().as_deref(), Some("xy"));
    terminal.feed(b"\x1b[2J");
    assert!(!terminal.has_selection());
    terminal.copy_damage(&mut screen);
    assert_eq!(marks(&screen, 2), "..........");
}

/// Pieces of output that change the grid in many ways.
const PIECES: &[&str] = &[
    "ab",
    "xyz",
    "中",
    "😀",
    "e\u{301}",
    "\r",
    "\n",
    "\r\n",
    "\t",
    "\x08",
    "\x1b[H",
    "\x1b[2;3H",
    "\x1b[A",
    "\x1b[B",
    "\x1b[3C",
    "\x1b[D",
    "\x1b[5G",
    "\x1b[d",
    "\x1b[K",
    "\x1b[1K",
    "\x1b[2K",
    "\x1b[J",
    "\x1b[1J",
    "\x1b[2J",
    "\x1b[3J",
    "\x1b[@",
    "\x1b[P",
    "\x1b[2P",
    "\x1b[L",
    "\x1b[M",
    "\x1b[3X",
    "\x1b[S",
    "\x1b[2T",
    "\x1b[2;3r",
    "\x1b[r",
    "\x1bM",
    "\x1bD",
    "\x1bE",
    "\x1b[?7l",
    "\x1b[?7h",
    "\x1b[4h",
    "\x1b[4l",
    "\x1b[?1049h",
    "\x1b[?1049l",
    "\x1b[?47h",
    "\x1b[?47l",
    "\x1b[?25l",
    "\x1b[?25h",
    "\x1b[?6h",
    "\x1b[?6l",
    "\x1b[1;31m",
    "\x1b[0m",
    "\x1b[7m",
    "\x1b[48;5;200m",
    "\x1b[38;2;1;2;3m",
    "\x1b7",
    "\x1b8",
    "\x1b[s",
    "\x1b[u",
    "\x1bc",
    "\x1b#8",
    "\x1bH",
    "\x1b[g",
    "\x1b[3g",
    "\x1b[3b",
    "\x1b[?3h",
    "\x1b[20h",
    "\x1b[20l",
    "\x1b[6 q",
    "\x1b]0;t\x07",
    // Links: one to a URI, the same one with an `id` and another one with
    // it, and its end.
    "\x1b]8;;https://a\x07",
    "\x1b]8;id=x;https://a\x1b\\",
    "\x1b]8;id=x;https://b\x07",
    "\x1b]8;;\x07",
    "\x1b[4m",
];

#[test]
fn copying_only_the_damage_gives_the_same_screen_as_copying_everything() {
    const SIZES: [GridSize; 7] = [
        GridSize::new(2, 1),
        GridSize::new(2, 2),
        GridSize::new(3, 1),
        GridSize::new(3, 3),
        GridSize::new(5, 4),
        GridSize::new(10, 6),
        GridSize::new(80, 24),
    ];
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = move |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    for case in 0..300 {
        let size = SIZES[random(SIZES.len())];
        let mut damaged = Terminal::new(size);
        let mut whole = Terminal::new(size);
        let mut screen = Screen::new();
        let mut output = Vec::new();
        for _ in 0..random(80) {
            output.extend_from_slice(PIECES[random(PIECES.len())].as_bytes());
        }
        let mut rest = &output[..];
        while !rest.is_empty() {
            let (piece, after) = rest.split_at(1 + random(rest.len().min(16)));
            rest = after;
            if random(16) == 0 {
                let size = SIZES[random(SIZES.len())];
                damaged.resize(size);
                whole.resize(size);
            }
            // The selection changes, sometimes with points outside the grid.
            let size = damaged.size();
            let point = GridPoint::new(
                random(usize::from(size.columns) + 2) as u16,
                random(usize::from(size.rows) + 2) as u16,
            );
            let side = if random(2) == 0 {
                Side::Left
            } else {
                Side::Right
            };
            match random(8) {
                0 => {
                    let kind = [
                        SelectionKind::Cells,
                        SelectionKind::Words,
                        SelectionKind::Lines,
                    ][random(3)];
                    damaged.select(kind, point, side);
                    whole.select(kind, point, side);
                }
                1 | 2 => {
                    damaged.select_to(point, side);
                    whole.select_to(point, side);
                }
                3 => {
                    damaged.clear_selection();
                    whole.clear_selection();
                }
                4 => {
                    let scroll = [
                        Scroll::Rows(random(5) as i32 - 2),
                        Scroll::PageUp,
                        Scroll::PageDown,
                        Scroll::Top,
                        Scroll::Bottom,
                    ][random(5)];
                    damaged.scroll(scroll);
                    whole.scroll(scroll);
                }
                // The pointer moves, sometimes outside the grid or away.
                5 => {
                    let point = (random(4) != 0).then_some(point);
                    damaged.hover(point);
                    whole.hover(point);
                }
                _ => {}
            }
            damaged.feed(piece);
            whole.feed(piece);
            damaged.copy_damage(&mut screen);
            let expected = copy(&mut whole);
            let context = || {
                format!(
                    "case {case}, {}×{}, after {} of {:?}",
                    screen.size().columns,
                    screen.size().rows,
                    output.len() - rest.len(),
                    String::from_utf8_lossy(&output),
                )
            };
            for row in 0..expected.size().rows {
                assert_eq!(
                    screen.row(row),
                    expected.row(row),
                    "row {row}, {}",
                    context()
                );
            }
            assert_eq!(screen.cursor(), expected.cursor(), "{}", context());
            screen.clear_changes();
        }
    }
}
