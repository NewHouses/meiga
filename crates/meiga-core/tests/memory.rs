//! The memory of a terminal whose window gets wider (maintenance M8): its
//! history must not take twice the memory of its cells from then on.

#![allow(clippy::unwrap_used)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use meiga_core::geometry::GridSize;
use meiga_core::term::Terminal;

/// The allocator of the standard library, counting what each thread has
/// allocated: each test runs on its own.
struct Counting;

thread_local! {
    static BYTES: Cell<usize> = const { Cell::new(0) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

fn count(freed: usize, allocated: usize) {
    BYTES.set(BYTES.get().wrapping_sub(freed).wrapping_add(allocated));
    if allocated != 0 {
        ALLOCATIONS.set(ALLOCATIONS.get() + 1);
    }
}

// SAFETY: it does what System does; counting neither allocates nor panics.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(0, layout.size());
        // SAFETY: the caller keeps the contract of GlobalAlloc.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        count(layout.size(), 0);
        // SAFETY: as in `alloc`.
        unsafe { System.dealloc(memory, layout) }
    }

    unsafe fn realloc(&self, memory: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(layout.size(), size);
        // SAFETY: as in `alloc`.
        unsafe { System.realloc(memory, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const HISTORY: usize = 2_000;
const ROWS: u16 = 30;

/// A terminal with a history, and what it had allocated without it.
struct Tab {
    terminal: Terminal,
    empty: usize,
}

impl Tab {
    /// A terminal of `columns` after writing `lines` lines.
    fn new(columns: u16, lines: usize) -> Self {
        let mut terminal = Terminal::new(GridSize::new(columns, ROWS));
        terminal.set_history_size(HISTORY);
        let mut tab = Self {
            terminal,
            empty: BYTES.get(),
        };
        tab.write(lines);
        tab
    }

    fn write(&mut self, lines: usize) {
        for n in 0..lines {
            let line = format!("line {n} of the output of a program\r\n");
            self.terminal.feed(line.as_bytes());
        }
    }

    fn widen(&mut self, columns: u16) {
        self.terminal.resize(GridSize::new(columns, ROWS));
    }

    /// How many times the memory of its cells, of 24 bytes each, the history
    /// takes.
    fn times(&self) -> f64 {
        let columns = usize::from(self.terminal.size().columns);
        let cells = self.terminal.history().rows * columns;
        (BYTES.get() - self.empty) as f64 / (cells * 24) as f64
    }
}

#[test]
fn a_history_takes_the_memory_of_its_cells_in_a_wider_window() {
    // A column more, a few more, another size of the window, and more than
    // twice the columns.
    for (from, to) in [(130, 131), (130, 135), (112, 113), (135, 209), (66, 133)] {
        let mut tab = Tab::new(from, HISTORY + 100);
        let narrow = tab.times();
        tab.widen(to);
        let wide = tab.times();
        assert!(
            narrow < 1.2 && wide < 1.2,
            "{from} to {to}: {narrow:.2}, {wide:.2}"
        );
    }
}

#[test]
fn the_rows_written_after_a_resize_get_room_too() {
    let mut tab = Tab::new(130, HISTORY / 4);
    tab.widen(135);
    // These have room for 135 columns, and not for the ones of the others.
    tab.write(HISTORY);
    tab.widen(140);
    let wide = tab.times();
    assert!(wide < 1.2, "{wide:.2}");
}

#[test]
fn the_rows_written_before_a_resize_that_is_not_wider_get_room_too() {
    let mut tab = Tab::new(130, 10);
    tab.widen(135);
    tab.widen(130);
    // These have room for 130 columns, also after another resize.
    tab.write(HISTORY + 100);
    tab.terminal.resize(GridSize::new(130, ROWS - 1));
    tab.widen(135);
    let wide = tab.times();
    assert!(wide < 1.2, "{wide:.2}");
}

#[test]
fn the_rows_of_the_long_lines_get_room_too() {
    // Each line takes two rows, also in the wider windows.
    let mut tab = Tab::new(130, 0);
    let line = "x".repeat(250) + "\r\n";
    for _ in 0..HISTORY {
        tab.terminal.feed(line.as_bytes());
    }
    for columns in [135, 150] {
        tab.widen(columns);
        let wide = tab.times();
        assert!(wide < 1.2, "{columns} columns: {wide:.2}");
    }
    // They keep it when the columns are the same.
    let before = ALLOCATIONS.get();
    tab.terminal.resize(GridSize::new(150, ROWS - 1));
    let rows = ALLOCATIONS.get() - before;
    assert!(rows < 100, "{rows} rows copied");
}

#[test]
fn the_history_of_a_screen_set_aside_gets_room_when_it_comes_back() {
    let mut tab = Tab::new(130, HISTORY + 100);
    tab.terminal.feed(b"\x1b[?1049h");
    tab.widen(135);
    tab.terminal.feed(b"\x1b[?1049l");
    let wide = tab.times();
    assert!(wide < 1.2, "{wide:.2}");
}

#[test]
fn a_history_cleared_and_full_again_gets_room_too() {
    // As `cls` clears it, and with a reset. The new history has the rows of
    // the old one, which had room.
    for clear in ["\x1b[H\x1b[2J\x1b[3J", "\x1bc"] {
        let mut tab = Tab::new(130, HISTORY + 100);
        tab.widen(135);
        tab.widen(130);
        tab.terminal.feed(clear.as_bytes());
        assert_eq!(tab.terminal.history().rows, 0);
        tab.write(HISTORY + 100);
        tab.widen(135);
        let wide = tab.times();
        assert!(wide < 1.2, "{clear:?}: {wide:.2}");
    }
}

#[test]
fn a_taller_window_only_takes_the_rows_that_it_shows() {
    // On the primary screen and on the alternate one.
    for start in ["", "\x1b[?1049h"] {
        let mut terminal = Terminal::new(GridSize::new(130, ROWS));
        terminal.feed(start.as_bytes());
        let before = BYTES.get();
        terminal.resize(GridSize::new(130, ROWS + 10));
        let rows = (BYTES.get() - before) / (130 * 24);
        // Ten more in each screen, and the ones of the empty screen that takes
        // the place of the primary one while it is set aside: not a thousand.
        assert!(rows < 100, "{start:?}: {rows} rows");
    }
}

#[test]
fn dragging_the_edge_of_the_window_copies_the_history_only_now_and_then() {
    let mut tab = Tab::new(107, HISTORY + 100);
    // How many times the rows are allocated from 107 columns to 135, a
    // column at a time.
    let drag = |tab: &mut Tab| {
        let before = ALLOCATIONS.get();
        for columns in 108..=135 {
            tab.widen(columns);
        }
        (ALLOCATIONS.get() - before) as f64 / HISTORY as f64
    };
    // They get room for 112 columns, for 128 and for 144.
    let first = drag(&mut tab);
    assert!((2.5..3.5).contains(&first), "{first:.2} copies");
    // Back, and wider again: they have it already.
    tab.widen(107);
    let second = drag(&mut tab);
    assert!(second < 0.5, "{second:.2} copies");
    let wide = tab.times();
    assert!(wide < 1.2, "{wide:.2}");
}
