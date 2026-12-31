//! The memory of a terminal after its window changes its size (maintenance
//! M8): the one of its cells, and not twice as much.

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

    fn resize(&mut self, columns: u16) {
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
fn a_history_takes_the_memory_of_its_cells_in_another_window() {
    // A column more, a few more, another size of the window, more than twice
    // the columns, and fewer.
    for (from, to) in [
        (130, 131),
        (130, 135),
        (112, 113),
        (135, 209),
        (66, 133),
        (209, 135),
    ] {
        let mut tab = Tab::new(from, HISTORY + 100);
        let before = tab.times();
        tab.resize(to);
        let after = tab.times();
        assert!(
            before < 1.2 && after < 1.2,
            "{from} to {to}: {before:.2}, {after:.2}"
        );
    }
}

#[test]
fn the_rows_written_after_a_resize_get_room_too() {
    let mut tab = Tab::new(130, HISTORY / 4);
    tab.resize(135);
    // These have room for 135 columns, and the others for 144.
    tab.write(HISTORY / 2);
    tab.resize(140);
    let times = tab.times();
    assert!(times < 1.2, "{times:.2}");
}

#[test]
fn the_rows_of_the_long_lines_get_room_too() {
    // Each line takes two rows, also in the wider window.
    let mut tab = Tab::new(130, 0);
    let line = "x".repeat(250) + "\r\n";
    for _ in 0..HISTORY {
        tab.terminal.feed(line.as_bytes());
    }
    tab.resize(135);
    let times = tab.times();
    assert!(times < 1.2, "{times:.2}");
}

#[test]
fn the_history_of_a_screen_set_aside_gets_room_when_it_comes_back() {
    let mut tab = Tab::new(130, HISTORY + 100);
    tab.terminal.feed(b"\x1b[?1049h");
    tab.resize(135);
    tab.terminal.feed(b"\x1b[?1049l");
    let times = tab.times();
    assert!(times < 1.2, "{times:.2}");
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
    // How many times the rows are copied.
    let copies = |tab: &mut Tab, sizes: &mut dyn Iterator<Item = GridSize>| {
        let before = ALLOCATIONS.get();
        sizes.for_each(|size| tab.terminal.resize(size));
        (ALLOCATIONS.get() - before) as f64 / HISTORY as f64
    };
    let shorter = copies(&mut tab, &mut std::iter::once(GridSize::new(107, ROWS - 1)));
    assert!(shorter < 0.5, "{shorter:.2} copies");
    // They get room for 112 columns, for 128 and for 144.
    let wider = copies(
        &mut tab,
        &mut (108..=135).map(|columns| GridSize::new(columns, ROWS - 1)),
    );
    assert!((2.5..3.5).contains(&wider), "{wider:.2} copies");
}
