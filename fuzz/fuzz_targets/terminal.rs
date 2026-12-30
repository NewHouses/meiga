#![no_main]

//! The terminal (subphase 8.7, ADR 0058): what a program writes to it, in
//! parts, with what the user changes in between: the size, the history,
//! the scrolling, the selection and the pointer. It must not panic, and
//! what it shows has to fit in its size.

use libfuzzer_sys::fuzz_target;
use meiga_core::geometry::{GridPoint, GridSize, Size};
use meiga_core::term::{Screen, Scroll, SelectionKind, Side, Terminal};
use meiga_fuzz::{Input, run};

/// A size of up to 255 columns and 63 rows. The terminal takes its smallest
/// one instead of a smaller one.
fn size(input: &mut Input) -> GridSize {
    let columns = input.byte().unwrap_or(80);
    let rows = input.byte().unwrap_or(24) % 64;
    GridSize::new(u16::from(columns), u16::from(rows))
}

/// A cell of the screen, as the window gives them: inside it.
fn point(input: &mut Input, size: GridSize) -> GridPoint {
    let column = u16::from(input.byte().unwrap_or(0)) % size.columns;
    let row = u16::from(input.byte().unwrap_or(0)) % size.rows;
    GridPoint { column, row }
}

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let mut input = Input(data);
        let mut terminal = Terminal::new(size(&mut input));
        let mut screen = Screen::new();
        let mut responses = Vec::new();
        while let Some(op) = input.byte() {
            let side = if op & 0x80 == 0 {
                Side::Left
            } else {
                Side::Right
            };
            match op % 16 {
                // Most of the time, what the program writes.
                0..=7 => {
                    let len = input.byte().map_or(0, usize::from);
                    terminal.feed(input.bytes(len));
                }
                8 => terminal.resize(size(&mut input)),
                9 => terminal.set_history_size(usize::from(input.byte().unwrap_or(0)) * 40),
                10 => {
                    let width = u32::from(input.byte().unwrap_or(0));
                    let height = u32::from(input.byte().unwrap_or(0));
                    terminal.set_cell_size(Size::new(width, height));
                }
                11 => {
                    let scroll = match input.byte().unwrap_or(0) % 5 {
                        0 => Scroll::Rows(i32::from(input.byte().unwrap_or(0).cast_signed()) * 4),
                        1 => Scroll::PageUp,
                        2 => Scroll::PageDown,
                        3 => Scroll::Top,
                        _ => Scroll::Bottom,
                    };
                    terminal.scroll(scroll);
                }
                12 => {
                    terminal.scroll_to(usize::from(input.byte().unwrap_or(0)) * 16);
                }
                13 => {
                    let size = terminal.size();
                    match input.byte().unwrap_or(0) % 6 {
                        0 => terminal.select(SelectionKind::Cells, point(&mut input, size), side),
                        1 => terminal.select(SelectionKind::Words, point(&mut input, size), side),
                        2 => terminal.select(SelectionKind::Lines, point(&mut input, size), side),
                        3 => terminal.select_to(point(&mut input, size), side),
                        4 => {
                            terminal.clear_selection();
                        }
                        _ => {
                            let _ = terminal.selection_text();
                        }
                    }
                }
                14 => {
                    let at = point(&mut input, terminal.size());
                    if op & 0x80 == 0 {
                        terminal.hover(Some(at));
                    } else {
                        let _ = terminal.link_at(at);
                    }
                }
                _ => match input.byte().unwrap_or(0) % 4 {
                    0 => {
                        terminal.end_sync();
                    }
                    1 => terminal.restart(),
                    2 => {
                        let _ = terminal.take_clipboard();
                    }
                    _ => {
                        let _ = (
                            terminal.title(),
                            terminal.modes(),
                            terminal.prompt_untouched(),
                        );
                        let _ = (terminal.at_empty_row_start(), terminal.sync_deadline());
                    }
                },
            }
            terminal.take_responses(&mut responses);
            responses.clear();
            terminal.copy_damage(&mut screen);
            check(&terminal, &screen);
        }
    });
});

/// What the terminal shows fits in its size.
fn check(terminal: &Terminal, screen: &Screen) {
    let size = terminal.size();
    assert_eq!(screen.size(), size);
    for row in 0..size.rows {
        assert_eq!(
            screen.row(row).len(),
            usize::from(size.columns),
            "row {row}"
        );
    }
    let cursor = terminal.cursor();
    assert!(
        cursor.row < size.rows && cursor.column < size.columns,
        "the cursor at {}, {} in {} columns and {} rows",
        cursor.column,
        cursor.row,
        size.columns,
        size.rows
    );
    let history = terminal.history();
    assert!(
        history.offset <= history.rows,
        "{} rows of history, the view {} above",
        history.rows,
        history.offset
    );
}
