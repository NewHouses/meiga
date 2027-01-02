use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::AtomicBool;

use meiga_core::environment::Environment;
use meiga_core::explorer::Found;
use meiga_core::input::ControlKeys;
use meiga_core::mouse::ClickSettings;
use meiga_core::search::{Matcher, Query};
use meiga_core::text::Grapheme;
use meiga_render::{FontSystem, pixel};

use super::*;
use crate::view::FONT_FAMILIES;

/// The colours of the default theme, with which the tests draw, by the names
/// that they had before the themes.
const UI: Ui = theme::DEFAULT.ui;
const BACKGROUND: Rgb = UI.surface;
const BORDER: Rgb = UI.border;
const LINE: Rgb = UI.line;
const HOVERED: Rgb = UI.highlight;
const SELECTED: Rgb = UI.selected;
const PRESSED: Rgb = UI.pressed;
const TEXT: Rgb = UI.text;
const DIM: Rgb = UI.dim(UI.text);
const FOLDER_ICON: Rgb = UI.folder;
const FILE_ICON: Rgb = UI.file;
const MATCH: Rgb = UI.matched;
const DIM_MATCH: Rgb = UI.dim(UI.matched);

/// The readings and the searches that the explorer asked for, the answers
/// that come back, and whether it finished: what a reader of folders does,
/// without threads.
#[derive(Clone, Default)]
struct Fake {
    requests: Rc<RefCell<Vec<Request>>>,
    searches: Rc<RefCell<Vec<Search>>>,
    /// How many times it paused the last search, and stopped it.
    pauses: Rc<Cell<usize>>,
    stops: Rc<Cell<usize>>,
    /// The place in the walk of the next entry found below.
    order: Rc<Cell<u32>>,
    answers: Rc<RefCell<Vec<Answer>>>,
    finished: Rc<Cell<bool>>,
    /// The names of the folders to skip that it got last.
    ignored: Rc<RefCell<Option<Vec<String>>>>,
}

impl Reader for Fake {
    fn read(&mut self, request: Request) {
        self.requests.borrow_mut().push(request);
    }

    fn search(&mut self, search: &Search) {
        self.searches.borrow_mut().push(search.clone());
    }

    fn pause(&mut self) {
        self.pauses.set(self.pauses.get() + 1);
    }

    fn stop(&mut self) {
        self.stops.set(self.stops.get() + 1);
    }

    fn answers(&mut self) -> Vec<Answer> {
        self.answers.take()
    }

    fn finish(&mut self, _: Duration) -> bool {
        self.finished.set(true);
        true
    }

    fn set_ignored(&mut self, ignore: Vec<String>) {
        *self.ignored.borrow_mut() = Some(ignore);
    }
}

impl Fake {
    /// The folder of the last request.
    fn last(&self) -> String {
        self.requests
            .borrow()
            .last()
            .map(|request| request.folder.clone())
            .unwrap_or_default()
    }

    fn count(&self) -> usize {
        self.requests.borrow().len()
    }

    /// Answers the last request with `answer`.
    fn reply(&self, answer: Result<Listing, String>) {
        let ticket = self.requests.borrow().last().map(|request| request.ticket);
        if let Some(ticket) = ticket {
            self.answers
                .borrow_mut()
                .push(Answer::Listed(ticket, answer));
        }
    }

    /// Answers the last request with `entries`.
    fn answer(&self, entries: &[(&str, Kind)]) {
        let mut listing = Listing::new();
        for &(name, kind) in entries {
            listing.push(name, kind);
        }
        self.reply(Ok(listing));
    }

    /// The last search.
    fn search(&self) -> Search {
        self.searches.borrow().last().cloned().expect("a search")
    }

    /// Answers the last search with a part: `entries` found below, by their
    /// paths from the folder, as `src\mod.rs`, with their scores for its
    /// filter; `searched` entries walked, `matched` of them that match, and
    /// `progress`.
    fn found(&self, entries: &[(&str, Kind)], searched: usize, matched: usize, progress: Progress) {
        let search = self.search();
        let query = Query::new(&search.filter);
        let mut matcher = Matcher::new();
        let found = entries
            .iter()
            .map(|&(path, kind)| {
                let name = path.rfind('\\').map_or(0, |at| at + 1);
                let order = self.order.get();
                self.order.set(order + 1);
                Found {
                    path: path.to_owned(),
                    name,
                    kind,
                    depth: u16::try_from(path.matches('\\').count()).unwrap(),
                    order,
                    score: matcher.score(&query, &path[name..]).expect("a match"),
                }
            })
            .collect();
        self.answers.borrow_mut().push(Answer::Found(Batch {
            ticket: search.ticket,
            found,
            searched,
            matched,
            progress,
        }));
    }
}

const FILE: Kind = Kind {
    folder: false,
    link: false,
    hidden: false,
    lossy: false,
};

const FOLDER: Kind = Kind {
    folder: true,
    ..FILE
};

const HIDDEN: Kind = Kind {
    hidden: true,
    ..FILE
};

/// The part of a window of 1200 × 800 at 100 % below a bar 32 high, where
/// the panel goes, 400 wide: its header from 32 to 60, its line, and its
/// rows of 24 from 61, from 0 to 387, with the strip of the scroll bar from
/// 387 to 399, and its border.
const AREA: Rect = Rect::new(0, 32, 1200, 800);
const PANEL: Rect = Rect::new(0, 32, 400, 800);
const LIST: Rect = Rect::new(0, 61, 387, 800);

/// The row `place` rows below the top of the list.
const fn row(place: i32) -> Rect {
    Rect::new(0, 61 + 24 * place, 387, 85 + 24 * place)
}

/// A point in the middle of the row `place`.
const fn on_row(place: i32) -> Point {
    Point::new(100, 73 + 24 * place)
}

const CELL: Size = Size::new(7, 16);

/// The left of the text of the header: after This PC, an icon of 16 from 8,
/// and a gap of 6.
const TEXT_LEFT: i32 = 30;

fn settings() -> Settings {
    Settings {
        mouse: MouseSettings {
            clicks: ClickSettings::default(),
            wheel_lines: Some(3),
            wheel_chars: 3,
        },
        caret: CaretSettings {
            blink: Some(BLINK),
            timeout: Duration::from_secs(5),
            width: 1,
        },
        hover: HOVER,
    }
}

/// How long the pointer stays on a button before its tooltip shows.
const HOVER: Duration = Duration::from_millis(400);

/// How long the caret of the filter stays shown, and then hidden.
const BLINK: Duration = Duration::from_millis(500);

/// An explorer with a fake reader, open in `folder` at `now`, with the
/// listing of `entries`.
fn open_in(folder: &str, entries: &[(&str, Kind)], now: Instant) -> (ExplorerView, Fake) {
    let fake = Fake::default();
    let mut view = ExplorerView::new(Box::new(fake.clone()));
    view.open(folder, AREA, 96, CELL, settings(), now);
    fake.answer(entries);
    assert!(view.woke());
    damage(&mut view);
    (view, fake)
}

fn damage(view: &mut ExplorerView) -> Vec<Rect> {
    let mut areas = Vec::new();
    view.take_damage(&mut |area| areas.push(area));
    areas
}

fn key_with(key: u16, controls: ControlKeys) -> KeyEvent {
    KeyEvent {
        key,
        scan: 0,
        character: 0,
        unshifted: 0,
        down: true,
        controls,
        repeat: 1,
    }
}

fn key(key: u16) -> KeyEvent {
    key_with(key, ControlKeys::empty())
}

fn selected_name(view: &ExplorerView) -> Option<&str> {
    view.explorer.selected_entry().map(|entry| entry.name)
}

/// The path that the header shows.
fn header(view: &ExplorerView) -> Option<&str> {
    view.open.as_ref().map(|open| open.path.as_str())
}

/// How many cells the name of an entry without buttons has.
fn name_columns(view: &ExplorerView) -> usize {
    let layout = view.open.as_ref().unwrap().layout;
    layout.columns(layout.name(layout.row(0), false).width())
}

/// `count` files, from `f0`.
fn files(count: usize) -> Vec<(String, Kind)> {
    (0..count)
        .map(|index| (format!("f{index}"), FILE))
        .collect()
}

fn borrowed(entries: &[(String, Kind)]) -> Vec<(&str, Kind)> {
    entries
        .iter()
        .map(|(name, kind)| (name.as_str(), *kind))
        .collect()
}

/// Draws the whole window, with the panel of `view`, on a canvas cleared
/// to 0, and returns its pixels.
fn draw(view: &mut ExplorerView) -> Vec<u32> {
    let fonts = FontSystem::new().unwrap();
    let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
    let mut pixels = vec![0; 1200 * 800];
    let mut canvas = Canvas::new(&mut pixels, Size::new(1200, 800), 1200).unwrap();
    view.draw(&mut canvas, &mut font);
    pixels
}

fn at(pixels: &[u32], x: i32, y: i32) -> u32 {
    pixels[y as usize * 1200 + x as usize]
}

/// Whether some pixel of `area` has `color`.
fn has(pixels: &[u32], area: Rect, color: Rgb) -> bool {
    (area.top..area.bottom)
        .any(|y| (area.left..area.right).any(|x| at(pixels, x, y) == pixel(color)))
}

#[test]
fn it_opens_over_the_left_of_the_terminal_and_shows_the_folder_when_it_comes() {
    let fake = Fake::default();
    let mut view = ExplorerView::new(Box::new(fake.clone()));
    assert!(!view.is_open());
    view.open(r"C:\a\.\b\", AREA, 96, CELL, settings(), Instant::now());
    assert!(view.is_open());
    assert_eq!(view.panel(), Some(PANEL));
    assert!(view.covers(row(3)));
    assert!(!view.covers(Rect::new(390, 100, 410, 120)));
    assert_eq!(damage(&mut view), [PANEL]);
    // It reads the folder, which its header shows meanwhile, and the frame
    // has to say when to tell that it reads it.
    assert_eq!(fake.last(), r"C:\a\b");
    assert_eq!(header(&view), Some(r"C:\a\b"));
    assert!(view.wants_frame());
    fake.answer(&[("c", FOLDER), ("d", FILE)]);
    assert!(view.woke());
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(view.explorer.len(), 2);
    assert_eq!(selected_name(&view), Some("c"));
    assert!(!view.wants_frame());
    // Nothing else came.
    assert!(!view.woke());
    assert!(view.close());
    assert!(!view.close());
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(view.panel(), None);
    assert!(!view.covers(row(3)));
}

#[test]
fn the_keys_move_the_selection_and_draw_only_the_rows_that_change() {
    let entries = files(100);
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), now);
    view.key(&key(VK_DOWN), now);
    assert_eq!(selected_name(&view), Some("f1"));
    assert_eq!(damage(&mut view), [row(0), row(1)]);
    view.key(&key(VK_UP), now);
    assert_eq!(selected_name(&view), Some("f0"));
    assert_eq!(damage(&mut view), [row(1), row(0)]);
    // A page: the 30 whole rows, but one.
    view.key(&key(VK_NEXT), now);
    assert_eq!(selected_name(&view), Some("f29"));
    assert_eq!(damage(&mut view), [row(0), row(29)]);
    // Below the last whole row, the rows scroll.
    view.key(&key(VK_DOWN), now);
    assert_eq!(selected_name(&view), Some("f30"));
    assert_eq!(view.scroll.top(), 1);
    assert!(damage(&mut view).contains(&LIST));
    view.key(&key(VK_END), now);
    assert_eq!(selected_name(&view), Some("f99"));
    assert_eq!(view.scroll.top(), 70);
    view.key(&key(VK_PRIOR), now);
    assert_eq!(selected_name(&view), Some("f70"));
    view.key(&key(VK_HOME), now);
    assert_eq!(selected_name(&view), Some("f0"));
    assert_eq!(view.scroll.top(), 0);
    // A key without a character does nothing, nor a key that goes up.
    damage(&mut view);
    view.key(&key(0x41), now);
    assert!(!view.has_damage());
    let up = KeyEvent {
        down: false,
        ..key(VK_DOWN)
    };
    view.key(&up, now);
    assert_eq!(selected_name(&view), Some("f0"));
}

#[test]
fn the_keys_go_into_a_folder_and_up_and_read_it_again() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a\b", &[("c", FOLDER), ("f", FILE)], now);
    // → goes into the folder; ← and Backspace go up, to it.
    for up in [VK_LEFT, VK_BACK] {
        view.key(&key(VK_RIGHT), now);
        assert_eq!(fake.last(), r"C:\a\b\c");
        fake.answer(&[]);
        assert!(view.woke());
        view.key(&key(up), now);
        assert_eq!(fake.last(), r"C:\a\b");
        fake.answer(&[("c", FOLDER), ("f", FILE)]);
        assert!(view.woke());
        assert_eq!(selected_name(&view), Some("c"));
    }
    // → on a file does nothing, and Enter does not go into a folder: it
    // asks the tab for it (subphase 5.5).
    view.key(&key(VK_DOWN), now);
    let count = fake.count();
    view.key(&key(VK_RIGHT), now);
    view.key(&key(VK_UP), now);
    view.key(&key(VK_RETURN), now);
    assert_eq!(fake.count(), count);
    assert_eq!(
        view.take_action(),
        Some(Action::GoTo(r"C:\a\b\c".to_owned()))
    );
    // Alt+↑ goes up too, and from the root, to This PC.
    view.key(&key_with(VK_UP, ControlKeys::LEFT_ALT), now);
    assert_eq!(fake.last(), r"C:\a");
    fake.answer(&[("b", FOLDER)]);
    view.woke();
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.last(), r"C:\");
    fake.answer(&[("a", FOLDER)]);
    view.woke();
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.last(), THIS_PC);
    fake.answer(&[(r"C:\", FOLDER)]);
    view.woke();
    assert_eq!(header(&view), Some(THIS_PC));
    // F5 reads it again, and → goes into the drive.
    view.key(&key(VK_F5), now);
    assert_eq!(fake.last(), THIS_PC);
    fake.answer(&[(r"C:\", FOLDER)]);
    view.woke();
    view.key(&key(VK_RIGHT), now);
    assert_eq!(fake.last(), r"C:\");
    // Esc closes it.
    view.key(&key(VK_ESCAPE), now);
    assert!(!view.is_open());
    assert_eq!(damage(&mut view), [PANEL]);
}

#[test]
fn ctrl_h_shows_and_hides_the_hidden_entries() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &[("a", HIDDEN), ("b", FILE)], now);
    assert_eq!(view.explorer.len(), 1);
    let ctrl_h = key_with(VK_H, ControlKeys::LEFT_CTRL);
    view.key(&ctrl_h, now);
    assert_eq!(view.explorer.len(), 2);
    assert_eq!(selected_name(&view), Some("b"));
    assert_eq!(damage(&mut view), [LIST]);
    view.key(&ctrl_h, now);
    assert_eq!(view.explorer.len(), 1);
    // AltGr, which is Ctrl and Alt, and H alone, do nothing.
    let altgr = ControlKeys::LEFT_CTRL | ControlKeys::RIGHT_ALT;
    view.key(&key_with(VK_H, altgr), now);
    assert_eq!(view.explorer.len(), 1);
    view.key(&key(VK_H), now);
    assert_eq!(view.explorer.len(), 1);
}

#[test]
fn a_slow_folder_says_that_it_is_read_after_a_while() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let (mut view, fake) = open_in(r"C:\a", &[("b", FOLDER), ("c", FOLDER)], start);
    view.key(&key(VK_RIGHT), at(0));
    // Meanwhile, the folder that it showed, and its keys.
    assert_eq!(view.update(at(100)), Some(at(300)));
    assert!(!view.has_damage());
    view.key(&key(VK_DOWN), at(200));
    assert_eq!(selected_name(&view), Some("c"));
    damage(&mut view);
    // After 0.3 seconds, the path of the new one, and no entries, whose
    // keys do nothing.
    assert_eq!(view.update(at(300)), None);
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(header(&view), Some(r"C:\a\b"));
    assert_eq!(view.shown_len(), 0);
    assert!(has(&draw(&mut view), row(0), DIM));
    view.key(&key(VK_UP), at(400));
    view.key(&key(VK_RETURN), at(400));
    assert_eq!(selected_name(&view), Some("c"));
    assert_eq!(fake.last(), r"C:\a\b");
    assert_eq!(view.take_action(), None);
    // Going up still goes, from the folder that it reads.
    view.key(&key(VK_LEFT), at(500));
    assert_eq!(fake.last(), r"C:\a");
    // The answer ends it.
    fake.answer(&[("b", FOLDER), ("c", FOLDER)]);
    assert!(view.woke());
    assert!(!view.waiting);
    assert_eq!(selected_name(&view), Some("b"));
    assert_eq!(view.update(at(600)), None);
}

#[test]
fn it_says_why_a_folder_could_not_be_read_and_that_one_is_empty() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[], now);
    // "This folder is empty.", in the first row, dim.
    let empty = draw(&mut view);
    assert!(has(&empty, row(0), DIM));
    assert!(!has(&empty, row(1), DIM));
    // A failure, in as many rows as it takes.
    view.key(&key(VK_F5), now);
    fake.reply(Err("Access is denied. ".repeat(4)));
    view.woke();
    let failed = draw(&mut view);
    assert!(has(&failed, row(1), DIM));
    assert!(!has(&failed, row(2), DIM));
    // Outside the panel, nothing.
    assert_eq!(at(&failed, 500, 100), 0);
    assert_eq!(at(&failed, 399, 100), pixel(BORDER));
}

#[test]
fn the_rows_have_icons_and_the_selected_one_its_background() {
    let link = Kind {
        link: true,
        ..FOLDER
    };
    let (mut view, _) = open_in(
        r"C:\a",
        &[
            ("b", FOLDER),
            ("c", link),
            ("d", FILE),
            (".hidden_little_file", HIDDEN),
        ],
        Instant::now(),
    );
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), Instant::now());
    let pixels = draw(&mut view);
    // The icons go from 8 to 24, in the middle of their rows: a folder,
    // selected; a link to a folder, with an arrow in a box on its bottom
    // left; a page; and a hidden page, dimmer.
    assert_eq!(at(&pixels, 2, 70), pixel(SELECTED));
    assert_eq!(at(&pixels, 15, 78), pixel(FOLDER_ICON));
    assert_eq!(at(&pixels, 2, 94), pixel(BACKGROUND));
    assert_eq!(at(&pixels, 20, 95), pixel(FOLDER_ICON));
    assert_eq!(at(&pixels, 8, 100), pixel(TEXT));
    assert_eq!(at(&pixels, 11, 115), pixel(FILE_ICON));
    assert_eq!(at(&pixels, 11, 139), pixel(FILE_ICON.mix(BACKGROUND, 128)));
    // Its name, dim.
    assert!(has(&pixels, Rect::new(30, 133, 379, 157), DIM));
    // The header, its line and the border.
    assert_eq!(at(&pixels, 390, 40), pixel(BACKGROUND));
    assert_eq!(at(&pixels, 100, 60), pixel(LINE));
    assert_eq!(at(&pixels, 399, 300), pixel(BORDER));
}

#[test]
fn the_panel_takes_the_colours_of_another_theme() {
    let ui = theme::LOUSA.ui;
    // Closed, there is nothing to draw again.
    let mut view = ExplorerView::new(Box::new(Fake::default()));
    view.set_ui(ui);
    assert!(damage(&mut view).is_empty());
    let (mut view, _) = open_in(r"C:\a", &[("b", FOLDER), ("d", FILE)], Instant::now());
    view.set_ui(UI);
    assert!(damage(&mut view).is_empty());
    view.set_ui(ui);
    assert_eq!(damage(&mut view), [PANEL]);
    let pixels = draw(&mut view);
    assert_eq!(at(&pixels, 2, 70), pixel(ui.selected));
    assert_eq!(at(&pixels, 15, 78), pixel(ui.folder));
    assert_eq!(at(&pixels, 2, 94), pixel(ui.surface));
    assert_eq!(at(&pixels, 11, 91), pixel(ui.file));
    assert_eq!(at(&pixels, 100, 60), pixel(ui.line));
    assert_eq!(at(&pixels, 399, 300), pixel(ui.border));
}

#[test]
fn an_open_panel_takes_the_texts_of_another_language() {
    language::with(Language::English, || {
        let now = Instant::now();
        let (mut view, _) = open_in(r"C:\a", &[("b", FOLDER), ("d", FILE)], now);
        type_in(&mut view, "b", now);
        view.say("Something.".to_owned());
        assert_eq!(view.open.as_ref().unwrap().count, "1 of 2…");
        damage(&mut view);
        view.retranslate();
        assert!(damage(&mut view).is_empty());
        language::set(Language::Galician);
        view.retranslate();
        assert!(damage(&mut view).contains(&PANEL));
        let open = view.open.as_ref().unwrap();
        assert_eq!((open.count.as_str(), &open.note), ("1 de 2…", &None));
    });
}

#[test]
fn the_folders_that_the_search_skips_go_to_the_reader() {
    let fake = Fake::default();
    let mut view = ExplorerView::new(Box::new(fake.clone()));
    assert_eq!(*fake.ignored.borrow(), None);
    view.set_ignored(vec!["dist".to_owned()]);
    assert_eq!(*fake.ignored.borrow(), Some(vec!["dist".to_owned()]));
}

#[test]
fn a_click_selects_a_double_click_goes_into_a_folder_and_a_click_outside_closes() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let (mut view, fake) = open_in(r"C:\a", &[("b", FOLDER), ("f", FILE)], start);
    // The first move in the window highlights the row under it.
    assert!(view.moved(on_row(1), at(0)));
    assert_eq!(damage(&mut view), [row(1)]);
    assert!(!view.moved(on_row(1), at(0)));
    view.down(Button::Left, on_row(1), at(10));
    assert!(view.is_pressed());
    view.up(Button::Left, on_row(1), at(20));
    assert!(!view.is_pressed());
    assert_eq!(selected_name(&view), Some("f"));
    // A double click on a file asks the tab to write its path (subphase
    // 5.5), and on a folder goes into it.
    let count = fake.count();
    view.down(Button::Left, on_row(1), at(100));
    view.up(Button::Left, on_row(1), at(110));
    assert_eq!(fake.count(), count);
    assert_eq!(
        view.take_action(),
        Some(Action::Insert(r"C:\a\f".to_owned()))
    );
    view.down(Button::Left, on_row(0), at(1000));
    view.up(Button::Left, on_row(0), at(1010));
    view.down(Button::Left, on_row(0), at(1100));
    assert_eq!(fake.last(), r"C:\a\b");
    assert_eq!(view.take_action(), None);
    view.up(Button::Left, on_row(0), at(1110));
    // The right button, and a row without an entry, do nothing.
    view.down(Button::Right, on_row(1), at(2000));
    assert!(!view.is_pressed());
    view.down(Button::Left, on_row(5), at(2100));
    assert_eq!(selected_name(&view), Some("b"));
    view.up(Button::Left, on_row(5), at(2110));
    // The pointer leaves the window: nothing is highlighted.
    view.moved(on_row(1), at(2200));
    damage(&mut view);
    view.left();
    assert_eq!(damage(&mut view), [row(1)]);
    // Outside the panel, any button closes it.
    view.down(Button::Middle, Point::new(500, 100), at(3000));
    assert!(!view.is_open());
}

#[test]
fn a_double_click_goes_into_the_entry_of_its_first_click_also_if_it_scrolled() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    // The row 30 shows a part of d30, which the first click brings into
    // view: then d31 is under the pointer or, if d30 is the last entry,
    // none.
    for len in [40, 31] {
        let folders: Vec<(String, Kind)> = (0..len)
            .map(|index| (format!("d{index:02}"), FOLDER))
            .collect();
        let (mut view, fake) = open_in(r"C:\a", &borrowed(&folders), start);
        let partial = Point::new(100, 790);
        view.down(Button::Left, partial, at(0));
        view.up(Button::Left, partial, at(10));
        assert_eq!(view.scroll.top(), 1);
        view.down(Button::Left, partial, at(100));
        assert_eq!(fake.last(), r"C:\a\d30", "{len} entries");
        assert_eq!(selected_name(&view), Some("d30"));
    }
}

#[test]
fn a_part_of_the_path_goes_to_its_folder() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\Users\ana\src", &[], now);
    // In cells of 7 from the left of the text: `C:\` in 0 to 3, `Users` in 3 to 8.
    let users = Point::new(TEXT_LEFT + 4 * 7, 45);
    assert!(view.moved(users, now));
    let crumb = view
        .open
        .as_ref()
        .map(|open| open.layout.crumb(&open.header.crumbs[1]));
    assert_eq!(damage(&mut view), [crumb.unwrap()]);
    // It goes there if the button goes up on it, selecting the folder on
    // the way.
    view.down(Button::Left, users, now);
    view.up(Button::Left, Point::new(TEXT_LEFT - 2, 45), now);
    assert_eq!(fake.last(), r"C:\Users\ana\src");
    view.down(Button::Left, users, now);
    view.up(Button::Left, users, now);
    assert_eq!(fake.last(), r"C:\Users");
    fake.answer(&[("Public", FOLDER), ("ana", FOLDER)]);
    view.woke();
    assert_eq!(selected_name(&view), Some("ana"));
    // The last part is the folder that it shows: it goes nowhere.
    let count = fake.count();
    let last = Point::new(TEXT_LEFT + 5 * 7, 45);
    view.down(Button::Left, last, now);
    view.up(Button::Left, last, now);
    assert_eq!(fake.count(), count);
    // Losing the mouse takes the press back.
    view.down(Button::Left, Point::new(TEXT_LEFT, 45), now);
    view.capture_lost();
    assert!(!view.is_pressed());
}

#[test]
fn this_pc_on_the_left_of_the_path_goes_there() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\Users\ana", &[("x", FILE)], now);
    let highlight = Rect::new(6, 35, 26, 57);
    let icon = Rect::new(8, 38, 24, 54);
    let plain = draw(&mut view);
    assert!(has(&plain, icon, FILE_ICON));
    assert!(!has(&plain, highlight, HOVERED));
    // Under the pointer, lighter.
    let on = Point::new(15, 45);
    view.moved(on, now);
    assert_eq!(damage(&mut view), [highlight]);
    assert!(has(&draw(&mut view), highlight, HOVERED));
    // Pressed, and off it while pressed, as a part of the path.
    view.down(Button::Left, on, now);
    assert_eq!(damage(&mut view), [highlight]);
    assert!(has(&draw(&mut view), highlight, PRESSED));
    view.moved(Point::new(TEXT_LEFT - 2, 45), now);
    assert!(!has(&draw(&mut view), highlight, PRESSED));
    let count = fake.count();
    view.up(Button::Left, Point::new(TEXT_LEFT - 2, 45), now);
    assert_eq!(fake.count(), count);
    // Up on it, it goes there, and selects the drive where it was.
    view.down(Button::Left, on, now);
    view.up(Button::Left, on, now);
    assert_eq!(fake.last(), THIS_PC);
    assert!(damage(&mut view).contains(&highlight));
    fake.answer(&[(r"C:\", FOLDER), (r"D:\", FOLDER)]);
    assert!(view.woke());
    assert_eq!(header(&view), Some(THIS_PC));
    assert_eq!(selected_name(&view), Some(r"C:\"));
    // There, it goes nowhere, and the pointer does not light it.
    view.moved(on, now);
    assert_eq!(view.open.as_ref().and_then(|open| open.hovered), None);
    let count = fake.count();
    view.down(Button::Left, on, now);
    view.up(Button::Left, on, now);
    assert_eq!(fake.count(), count);
    assert!(has(&draw(&mut view), icon, FILE_ICON));
    assert!(!has(&draw(&mut view), highlight, HOVERED));
    // Losing the mouse takes a press back: under the pointer, it looks
    // lighter again.
    let (mut view, fake) = open_in(r"D:\a", &[], now);
    view.moved(on, now);
    view.down(Button::Left, on, now);
    damage(&mut view);
    view.capture_lost();
    assert!(!view.is_pressed());
    assert_eq!(damage(&mut view), [highlight]);
    let pixels = draw(&mut view);
    assert!(has(&pixels, highlight, HOVERED));
    assert!(!has(&pixels, highlight, PRESSED));
    view.up(Button::Left, on, now);
    assert_eq!(fake.last(), r"D:\a");
}

#[test]
fn this_pc_stays_pressed_while_the_path_changes_but_not_in_this_pc() {
    let now = Instant::now();
    let on = Point::new(15, 45);
    // Into a folder, while it is pressed: up on it, it goes to This PC.
    let (mut view, fake) = open_in(r"C:\Users\ana", &[("src", FOLDER)], now);
    view.moved(on, now);
    view.down(Button::Left, on, now);
    view.key(&key(VK_RIGHT), now);
    fake.answer(&[]);
    assert!(view.woke());
    assert_eq!(header(&view), Some(r"C:\Users\ana\src"));
    view.up(Button::Left, on, now);
    assert_eq!(fake.last(), THIS_PC);
    // Up to This PC, which has no icon to press: up on it, nothing.
    let (mut view, fake) = open_in(r"C:\", &[("Users", FOLDER)], now);
    view.moved(on, now);
    view.down(Button::Left, on, now);
    view.key(&key(VK_BACK), now);
    fake.answer(&[(r"C:\", FOLDER)]);
    assert!(view.woke());
    assert_eq!(header(&view), Some(THIS_PC));
    damage(&mut view);
    let count = fake.count();
    view.up(Button::Left, on, now);
    assert_eq!(fake.count(), count);
    assert_eq!(damage(&mut view), []);
}

#[test]
fn the_wheel_and_the_scroll_bar_scroll_the_entries_without_the_selection() {
    let start = Instant::now();
    let entries = files(100);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), start);
    // Three lines a notch, forward up.
    view.wheel(on_row(0), -120, false);
    assert_eq!(view.scroll.top(), 3);
    assert_eq!(selected_name(&view), Some("f0"));
    assert!(damage(&mut view).contains(&LIST));
    view.wheel(on_row(0), 120, false);
    assert_eq!(view.scroll.top(), 0);
    // Not to the sides, nor outside the panel.
    view.wheel(on_row(0), -120, true);
    view.wheel(Point::new(500, 100), -120, false);
    assert_eq!(view.scroll.top(), 0);
    // A press on the strip below the thumb: a page down, and again while
    // it stays down.
    let strip = Point::new(393, 700);
    view.down(Button::Left, strip, start);
    assert!(view.is_pressed());
    assert_eq!(view.scroll.top(), 30);
    assert!(view.update(start + Duration::from_millis(250)).is_some());
    assert_eq!(view.scroll.top(), 60);
    view.up(Button::Left, strip, start);
    assert!(!view.is_pressed());
    // By pages, if Windows says so.
    if let Some(open) = &mut view.open {
        open.settings.wheel_lines = None;
    }
    view.wheel(on_row(0), 120, false);
    assert_eq!(view.scroll.top(), 30);
    assert_eq!(selected_name(&view), Some("f0"));
}

#[test]
fn it_opens_again_where_it_was_in_the_same_folder() {
    let now = Instant::now();
    let entries = files(100);
    let (mut view, fake) = open_in(r"C:\a", &borrowed(&entries), now);
    view.key(&key(VK_END), now);
    assert!(view.close());
    // The same folder: it reads it again, and keeps its place.
    view.open(r"C:\a\", AREA, 96, CELL, settings(), now);
    assert_eq!(fake.last(), r"C:\a");
    assert_eq!(view.scroll.top(), 70);
    fake.answer(&borrowed(&entries));
    view.woke();
    assert_eq!(selected_name(&view), Some("f99"));
    assert_eq!(view.scroll.top(), 70);
    // Another one: no entries until its own come, from the first one.
    view.open(r"C:\b", AREA, 96, CELL, settings(), now);
    assert_eq!(view.scroll.top(), 0);
    assert_eq!(view.shown_len(), 0);
    assert_eq!(header(&view), Some(r"C:\b"));
    assert!(!has(&draw(&mut view), row(0), FILE_ICON));
    view.key(&key(VK_UP), now);
    assert_eq!(selected_name(&view), Some("f99"));
    fake.answer(&[("x", FILE)]);
    view.woke();
    assert_eq!(selected_name(&view), Some("x"));
    // An answer while it is closed changes the explorer, without a frame.
    view.close();
    view.open(r"C:\c", AREA, 96, CELL, settings(), now);
    view.close();
    fake.answer(&[("y", FILE)]);
    assert!(!view.woke());
    assert_eq!(selected_name(&view), Some("y"));
}

#[test]
fn going_up_while_it_says_that_it_reads_shows_the_new_path() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let (mut view, fake) = open_in(r"C:\a\b", &[("c", FOLDER)], start);
    view.key(&key(VK_RIGHT), at(0));
    view.update(at(300));
    assert_eq!(header(&view), Some(r"C:\a\b\c"));
    damage(&mut view);
    // ← and Backspace go up from the folder that it reads, and the header
    // follows, with a frame.
    view.key(&key(VK_LEFT), at(400));
    assert_eq!(fake.last(), r"C:\a\b");
    assert_eq!(header(&view), Some(r"C:\a\b"));
    assert!(view.wants_frame());
    view.key(&key(VK_BACK), at(500));
    assert_eq!(header(&view), Some(r"C:\a"));
    // A part of the path too: `C:\`, in the cells 0 to 3.
    let root = Point::new(TEXT_LEFT + 7, 45);
    view.down(Button::Left, root, at(600));
    view.up(Button::Left, root, at(600));
    assert_eq!(fake.last(), r"C:\");
    assert_eq!(header(&view), Some(r"C:\"));
}

#[test]
fn it_opens_again_in_the_folder_that_it_shows_while_it_goes_to_another_one() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let entries = files(100);
    let (mut view, fake) = open_in(r"C:\a", &borrowed(&entries), start);
    view.key(&key(VK_END), at(0));
    // It goes up, and closes long before the answer.
    view.key(&key(VK_BACK), at(0));
    assert_eq!(fake.last(), r"C:\");
    assert!(view.close());
    assert_eq!(view.update(at(1000)), None);
    // Open again in the folder that it shows: it goes back there, with its
    // entries, its selection and its scroll, and the wait starts again.
    view.open(r"C:\a", AREA, 96, CELL, settings(), at(1000));
    assert_eq!(fake.last(), r"C:\a");
    assert_eq!(view.shown_len(), 100);
    assert_eq!(view.scroll.top(), 70);
    assert_eq!(view.update(at(1100)), Some(at(1300)));
    assert!(!view.waiting);
    fake.answer(&borrowed(&entries));
    assert!(view.woke());
    assert_eq!(selected_name(&view), Some("f99"));
    assert_eq!(view.scroll.top(), 70);
}

#[test]
fn a_part_of_the_path_looks_pressed_while_the_pointer_is_on_it() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\Users\ana\src", &[], now);
    let users = Point::new(TEXT_LEFT + 4 * 7, 45);
    view.moved(users, now);
    let crumb = view
        .open
        .as_ref()
        .map(|open| open.layout.crumb(&open.header.crumbs[1]))
        .unwrap();
    damage(&mut view);
    view.down(Button::Left, users, now);
    assert_eq!(damage(&mut view), [crumb]);
    assert!(has(&draw(&mut view), crumb, PRESSED));
    // Off it, it looks as the rest of the header, and on it again, pressed.
    view.moved(Point::new(TEXT_LEFT - 2, 45), now);
    assert_eq!(damage(&mut view), [crumb]);
    assert!(!has(&draw(&mut view), crumb, PRESSED));
    view.moved(users, now);
    assert_eq!(damage(&mut view), [crumb]);
    assert!(has(&draw(&mut view), crumb, PRESSED));
    // On another part, that one looks neither pressed nor under the
    // pointer.
    let other = view
        .open
        .as_ref()
        .map(|open| open.layout.crumb(&open.header.crumbs[2]))
        .unwrap();
    view.moved(Point::new(TEXT_LEFT + 10 * 7, 45), now);
    let pixels = draw(&mut view);
    assert!(!has(&pixels, other, PRESSED) && !has(&pixels, other, HOVERED));
    view.moved(users, now);
    damage(&mut view);
    // Losing the mouse takes the press back.
    view.capture_lost();
    assert_eq!(damage(&mut view), [crumb]);
    let pixels = draw(&mut view);
    assert!(has(&pixels, crumb, HOVERED));
    assert!(!has(&pixels, crumb, PRESSED));
}

#[test]
fn a_part_of_the_path_stays_pressed_while_the_entries_or_the_path_change() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let long = "a-very-long-folder";
    let (mut view, fake) = open_in(r"C:\Users\ana\source\repos\work", &[(long, FOLDER)], start);
    // `repos`, in the cells 20 to 25.
    let repos = Point::new(TEXT_LEFT + 24 * 7, 45);
    view.moved(repos, at(0));
    view.down(Button::Left, repos, at(0));
    let pressed = |view: &mut ExplorerView, index: usize| {
        let crumb = view
            .open
            .as_ref()
            .map(|open| open.layout.crumb(&open.header.crumbs[index]))
            .unwrap();
        has(&draw(view), crumb, PRESSED)
    };
    // The entries come again: it still looks pressed.
    view.key(&key(VK_F5), at(0));
    fake.answer(&[(long, FOLDER)]);
    assert!(view.woke());
    assert!(pressed(&mut view, 4));
    // The path changes, `…\ana\source\repos\work\a-very-…`, and `repos`
    // moves: the part under the pointer does not look pressed, and `repos`
    // does, where it went, where the button going up goes to its folder.
    view.key(&key(VK_RIGHT), at(0));
    view.update(at(300));
    assert_eq!(header(&view).map(|path| path.ends_with(long)), Some(true));
    assert!(!pressed(&mut view, 4));
    let moved = Point::new(TEXT_LEFT + 15 * 7, 45);
    view.moved(moved, at(400));
    assert!(pressed(&mut view, 2));
    view.up(Button::Left, moved, at(400));
    assert_eq!(fake.last(), r"C:\Users\ana\source\repos");
}

#[test]
fn the_highlight_stays_under_the_pointer_while_the_entries_scroll() {
    let now = Instant::now();
    let entries = files(100);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), now);
    let hovered = |view: &ExplorerView| view.open.as_ref().and_then(|open| open.hovered);
    view.moved(on_row(5), now);
    assert_eq!(hovered(&view), Some(Part::Entry(5)));
    // The wheel, three rows down, and End, which brings the last entry into
    // view.
    view.wheel(on_row(5), -120, false);
    assert_eq!(hovered(&view), Some(Part::Entry(8)));
    view.key(&key(VK_END), now);
    assert_eq!(view.scroll.top(), 70);
    assert_eq!(hovered(&view), Some(Part::Entry(75)));
}

#[test]
fn after_a_click_on_the_path_the_pointer_highlights_the_part_under_it() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let (mut view, fake) = open_in(
        r"C:\Users\ana\source\repos\work\project\source\x",
        &[],
        start,
    );
    view.key(&key(VK_F5), at(0));
    view.update(at(300));
    // `…\ana\source\repos\…`: `repos` in the cells 13 to 18.
    let repos = Point::new(TEXT_LEFT + 15 * 7, 45);
    view.moved(repos, at(400));
    view.down(Button::Left, repos, at(400));
    view.up(Button::Left, repos, at(400));
    assert_eq!(fake.last(), r"C:\Users\ana\source\repos");
    // `C:\Users\ana\source\repos`: `source`, its fourth part, in the cells
    // 13 to 19, under the pointer.
    assert_eq!(
        view.open.as_ref().and_then(|open| open.hovered),
        Some(Part::Crumb(3))
    );
}

#[test]
fn the_scroll_stays_while_the_panel_shows_no_entries() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let entries = files(100);
    let (mut view, fake) = open_in(r"C:\a", &borrowed(&entries), start);
    view.key(&key(VK_END), at(0));
    // The thumb, at the bottom, grabbed.
    view.down(Button::Left, Point::new(393, 700), at(0));
    view.key(&key(VK_F5), at(0));
    view.update(at(300));
    assert_eq!(view.shown_len(), 0);
    // Dragging the thumb, the wheel and a new place do not move it.
    view.moved(Point::new(393, 300), at(400));
    view.up(Button::Left, Point::new(393, 300), at(400));
    view.wheel(on_row(0), 120, false);
    view.place(AREA, 96, CELL);
    assert_eq!(view.scroll.top(), 70);
    fake.answer(&borrowed(&entries));
    assert!(view.woke());
    assert_eq!(selected_name(&view), Some("f99"));
    assert_eq!(view.scroll.top(), 70);
}

#[test]
fn the_icons_are_drawn_with_shapes() {
    // At 100 %: a folder, a page, a link to a folder, a hidden page and a
    // drive.
    let folder = [
        "................",
        "................",
        ".FFFFFF.........",
        ".FFFFFF.........",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        "................",
        "................",
    ];
    let page = [
        "................",
        "...PPPPPPP......",
        "...P......P.....",
        "...P.......P....",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...P........P...",
        "...PPPPPPPPPP...",
        "................",
    ];
    let link = [
        "................",
        "................",
        ".FFFFFF.........",
        ".FFFFFF.........",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        ".FFFFFFFFFFFFFF.",
        "AAAAAAAAFFFFFFF.",
        "A......AFFFFFFF.",
        "A..AAA.AFFFFFFF.",
        "A...AA.AFFFFFFF.",
        "A..A.A.AFFFFFFF.",
        "A.A....AFFFFFFF.",
        "A......A........",
        "AAAAAAAA........",
    ];
    let drive = [
        "................",
        "................",
        "................",
        "................",
        ".PPPPPPPPPPPPPP.",
        ".P............P.",
        ".P............P.",
        ".P.........PP.P.",
        ".P.........PP.P.",
        ".P............P.",
        ".P............P.",
        ".PPPPPPPPPPPPPP.",
        "................",
        "................",
        "................",
        "................",
    ];
    let link_kind = Kind {
        link: true,
        ..FOLDER
    };
    assert_eq!(icon(FOLDER, false, 16), folder.join("\n"));
    assert_eq!(icon(FILE, false, 16), page.join("\n"));
    assert_eq!(icon(link_kind, false, 16), link.join("\n"));
    assert_eq!(icon(HIDDEN, false, 16), page.join("\n").replace('P', "p"));
    assert_eq!(icon(FOLDER, true, 16), drive.join("\n"));
    // At 200 %, the lines are two pixels thick.
    let page = [
        "................................",
        "................................",
        "......PPPPPPPPPPPPPP............",
        "......PPPPPPPPPPPPPPP...........",
        "......PP...........PPP..........",
        "......PP............PPP.........",
        "......PP.............PPP........",
        "......PP..............PPP.......",
        "......PP...............PPP......",
        "......PP................PPP.....",
        "......PP................PPP.....",
        "......PP................PP......",
    ];
    let page_bottom = [
        "......PP................PP......",
        "......PPPPPPPPPPPPPPPPPPPP......",
        "......PPPPPPPPPPPPPPPPPPPP......",
        "................................",
        "................................",
    ];
    let link = [
        "AAAAAAAAAAAAAAAAFFFFFFFFFFFFFF..",
        "AAAAAAAAAAAAAAAAFFFFFFFFFFFFFF..",
        "AA............AAFFFFFFFFFFFFFF..",
        "AA............AAFFFFFFFFFFFFFF..",
        "AA....AAAAAA..AAFFFFFFFFFFFFFF..",
        "AA....AAAAAA..AAFFFFFFFFFFFFFF..",
        "AA......AAAA..AAFFFFFFFFFFFFFF..",
        "AA.....AAAAA..AAFFFFFFFFFFFFFF..",
        "AA....AAA.AA..AAFFFFFFFFFFFFFF..",
        "AA...AAA..AA..AAFFFFFFFFFFFFFF..",
        "AA..AAA.......AAFFFFFFFFFFFFFF..",
        "AA..AA........AAFFFFFFFFFFFFFF..",
        "AA............AA................",
        "AA............AA................",
        "AAAAAAAAAAAAAAAA................",
        "AAAAAAAAAAAAAAAA................",
    ];
    let drive = [
        "..PPPPPPPPPPPPPPPPPPPPPPPPPPPP..",
        "..PPPPPPPPPPPPPPPPPPPPPPPPPPPP..",
        "..PP........................PP..",
        "..PP........................PP..",
        "..PP........................PP..",
        "..PP........................PP..",
        "..PP..................PPPP..PP..",
        "..PP..................PPPP..PP..",
        "..PP..................PPPP..PP..",
        "..PP..................PPPP..PP..",
        "..PP........................PP..",
        "..PP........................PP..",
        "..PP........................PP..",
        "..PP........................PP..",
        "..PPPPPPPPPPPPPPPPPPPPPPPPPPPP..",
        "..PPPPPPPPPPPPPPPPPPPPPPPPPPPP..",
    ];
    let rows = |picture: String| -> Vec<String> { picture.lines().map(str::to_owned).collect() };
    let big_page = rows(icon(FILE, false, 32));
    assert_eq!(big_page[..12], page);
    assert_eq!(big_page[27..], page_bottom);
    assert_eq!(rows(icon(link_kind, false, 32))[16..], link);
    assert_eq!(rows(icon(FOLDER, true, 32))[8..24], drive);
}

/// The icon of `kind` at `side` pixels, on `BACKGROUND`, as text, a line
/// for each row of pixels: `F` for the colour of a folder, `P` for the one
/// of a page or a drive, `A` for the one of the arrow of a link, the same
/// letters in lower case for those colours dimmer, and `.` for the
/// background.
fn icon(kind: Kind, this_pc: bool, side: u32) -> String {
    let mut pixels = vec![pixel(BACKGROUND); (side * side) as usize];
    let mut canvas = Canvas::new(&mut pixels, Size::new(side, side), side as usize).unwrap();
    let square = Rect::new(0, 0, side as i32, side as i32);
    draw_icon(&mut canvas, square, kind, this_pc, BACKGROUND, &UI);
    let letters = [
        (BACKGROUND, '.'),
        (FOLDER_ICON, 'F'),
        (FILE_ICON, 'P'),
        (TEXT, 'A'),
        (FOLDER_ICON.mix(BACKGROUND, 128), 'f'),
        (FILE_ICON.mix(BACKGROUND, 128), 'p'),
        (TEXT.mix(BACKGROUND, 128), 'a'),
    ];
    pixels
        .chunks(side as usize)
        .map(|row| {
            row.iter()
                .map(|&value| {
                    letters
                        .iter()
                        .find(|(color, _)| pixel(*color) == value)
                        .map_or('?', |&(_, letter)| letter)
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_text_goes_in_the_middle_of_its_room() {
    // The same text in a room as high as a cell, and in one of a row, 24
    // high: in this one, half of the rest lower.
    let fonts = FontSystem::new().unwrap();
    let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
    let height = font.cell().height as usize;
    assert!(height < 24);
    let lower = (24 - height) / 2;
    let cells: Vec<CellChar> = text::cells("Hello, folder!").collect();
    let mut pixels = vec![0; 200 * 100];
    let mut canvas = Canvas::new(&mut pixels, Size::new(200, 100), 200).unwrap();
    let room = Rect::new(0, 0, 200, height as i32);
    draw_text(&mut canvas, &mut font, room, &cells, TEXT, BACKGROUND);
    draw_text(
        &mut canvas,
        &mut font,
        Rect::new(0, 40, 200, 64),
        &cells,
        TEXT,
        BACKGROUND,
    );
    let row = |y: usize| pixels[y * 200..(y + 1) * 200].to_vec();
    for y in 0..height {
        assert_eq!(row(y), row(40 + lower + y), "row {y}");
    }
    assert!((0..height).any(|y| row(y).contains(&pixel(TEXT))));
}

#[test]
fn a_part_of_the_path_highlighted_keeps_the_text_in_its_place() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\Users\ana\src", &[], now);
    let header = Rect::new(0, 32, 399, 60);
    let plain = draw(&mut view);
    view.moved(Point::new(TEXT_LEFT + 4 * 7, 45), now);
    let crumb = view
        .open
        .as_ref()
        .map(|open| open.layout.crumb(&open.header.crumbs[1]))
        .unwrap();
    let lit = draw(&mut view);
    assert!(has(&lit, crumb, HOVERED));
    // Outside the highlight, the header is the same.
    for y in header.top..header.bottom {
        for x in header.left..header.right {
            if !crumb.contains_point(Point::new(x, y)) {
                assert_eq!(at(&lit, x, y), at(&plain, x, y), "({x}, {y})");
            }
        }
    }
}

#[test]
fn the_highlight_of_a_part_of_the_path_goes_under_the_text_beside_it() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\Users\ana\src", &[], now);
    let plain = draw(&mut view);
    view.moved(Point::new(TEXT_LEFT + 4 * 7, 45), now);
    let crumb = view
        .open
        .as_ref()
        .map(|open| open.layout.crumb(&open.header.crumbs[1]))
        .unwrap();
    let lit = draw(&mut view);
    // The highlight of `Users` is wider than its text, under a part of the
    // `\` on each side: wherever the header has no ink, it has the
    // highlight, and the ink that it has stays.
    for y in crumb.top..crumb.bottom {
        for x in crumb.left..crumb.right {
            let before = at(&plain, x, y);
            if before == pixel(BACKGROUND) {
                assert_eq!(at(&lit, x, y), pixel(HOVERED), "({x}, {y})");
            } else if before == pixel(TEXT) {
                assert_eq!(at(&lit, x, y), pixel(TEXT), "({x}, {y})");
            }
        }
    }
}

#[test]
fn a_message_goes_in_lines_as_wide_as_the_names() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[], now);
    // From 8 to 379, 53 cells: 54 letters take two lines.
    view.key(&key(VK_F5), now);
    fake.reply(Err("a".repeat(54)));
    view.woke();
    let pixels = draw(&mut view);
    assert!(has(&pixels, row(0), DIM));
    assert!(has(&pixels, row(1), DIM));
    assert!(!has(&pixels, Rect::new(0, 61, 8, 109), DIM));
    view.key(&key(VK_F5), now);
    fake.reply(Err("a".repeat(53)));
    view.woke();
    assert!(!has(&draw(&mut view), row(1), DIM));
}

#[test]
fn the_scroll_bar_of_the_panel_follows_the_entries() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let entries = files(100);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), start);
    let in_strip = |areas: &[Rect]| {
        areas
            .iter()
            .any(|area| area.left >= 387 && area.right <= 399)
    };
    // The pointer on the strip widens it.
    view.moved(Point::new(393, 300), at(0));
    assert!(in_strip(&damage(&mut view)));
    // End: the rows scroll, and the thumb goes to the bottom.
    view.key(&key(VK_END), at(0));
    let areas = damage(&mut view);
    assert!(areas.contains(&LIST));
    assert!(
        areas
            .iter()
            .any(|area| area.left >= 387 && area.bottom > 700)
    );
    // A press above the thumb: a page up, with the rows drawn again; when
    // the button goes up on the strip, it stays wide, and the pages stop.
    view.down(Button::Left, Point::new(393, 100), at(100));
    assert_eq!(view.scroll.top(), 40);
    assert!(damage(&mut view).contains(&LIST));
    view.up(Button::Left, Point::new(393, 100), at(150));
    assert!(!view.has_damage());
    assert_eq!(view.update(at(1000)), None);
    assert_eq!(view.scroll.top(), 40);
    // Dragged, the thumb takes the rows with it.
    view.key(&key(VK_HOME), at(1000));
    damage(&mut view);
    view.down(Button::Left, Point::new(393, 70), at(1100));
    view.moved(Point::new(393, 799), at(1100));
    assert_eq!(view.scroll.top(), 70);
    assert!(damage(&mut view).contains(&LIST));
    view.up(Button::Left, Point::new(393, 799), at(1200));
}

#[test]
fn the_wheel_follows_the_settings_of_windows() {
    let now = Instant::now();
    let entries = files(100);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), now);
    view.set_settings(Settings {
        mouse: MouseSettings {
            wheel_lines: Some(1),
            ..settings().mouse
        },
        ..settings()
    });
    view.wheel(on_row(0), -120, false);
    assert_eq!(view.scroll.top(), 1);
}

#[test]
fn reading_the_folder_again_keeps_its_scroll() {
    let now = Instant::now();
    let entries = files(100);
    let (mut view, fake) = open_in(r"C:\a", &borrowed(&entries), now);
    // f70, selected at the top of the rows.
    view.key(&key(VK_END), now);
    view.key(&key(VK_PRIOR), now);
    assert_eq!(selected_name(&view), Some("f70"));
    assert_eq!(view.scroll.top(), 70);
    view.key(&key(VK_F5), now);
    fake.answer(&borrowed(&entries));
    assert!(view.woke());
    assert_eq!(view.scroll.top(), 70);
    assert_eq!(selected_name(&view), Some("f70"));
}

#[test]
fn a_narrower_panel_shows_less_of_the_path() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\Users\ana\source\repos\work\project", &[], now);
    let crumbs = |view: &ExplorerView| view.open.as_ref().map(|open| open.header.crumbs.len());
    assert_eq!(crumbs(&view), Some(7));
    // 240 wide: 147 pixels for the path, 21 cells, and `…\` and the last
    // parts that fit.
    view.place(Rect::new(0, 32, 600, 800), 96, CELL);
    assert!(crumbs(&view).is_some_and(|crumbs| crumbs < 7));
}

#[test]
fn a_closed_panel_takes_nothing() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[("b", FOLDER), ("c", FILE)], now);
    view.close();
    damage(&mut view);
    let count = fake.count();
    view.key(&key(VK_DOWN), now);
    assert!(!view.moved(on_row(1), now));
    view.left();
    view.down(Button::Left, on_row(1), now);
    view.up(Button::Left, on_row(1), now);
    view.wheel(on_row(1), -120, false);
    view.capture_lost();
    view.place(AREA, 96, CELL);
    view.set_settings(settings());
    assert!(!view.has_damage());
    assert!(!view.is_pressed());
    assert_eq!(fake.count(), count);
    assert_eq!(selected_name(&view), Some("b"));
    assert_eq!(view.scroll.top(), 0);
    // Nothing to draw.
    assert!(!has(&draw(&mut view), PANEL, BACKGROUND));
}

#[test]
fn the_row_under_the_pointer_is_lighter() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &[("b", FOLDER), ("c", FILE)], now);
    view.moved(on_row(1), now);
    let pixels = draw(&mut view);
    assert_eq!(at(&pixels, 2, 100), pixel(HOVERED));
    assert_eq!(at(&pixels, 2, 70), pixel(SELECTED));
}

#[test]
fn an_answer_to_an_older_request_does_not_count() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[("b", FOLDER)], now);
    view.key(&key(VK_F5), now);
    let old = fake.requests.borrow().last().map(|request| request.ticket);
    view.key(&key(VK_F5), now);
    fake.answers
        .borrow_mut()
        .push(Answer::Listed(old.unwrap(), Ok(Listing::new())));
    assert!(!view.woke());
    assert_eq!(view.explorer.len(), 1);
}

#[test]
fn a_message_longer_than_the_list_stops_at_its_bottom() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[], now);
    // Two rows and a part of a third, from 61 to 120.
    view.place(Rect::new(0, 32, 1200, 120), 96, CELL);
    view.key(&key(VK_F5), now);
    fake.reply(Err("Access is denied. ".repeat(12)));
    view.woke();
    let pixels = draw(&mut view);
    assert!(has(&pixels, row(0), DIM));
    assert_eq!(at(&pixels, 100, 125), 0);
}

#[test]
fn it_opens_again_in_an_empty_folder_that_it_shows_while_it_goes_to_another_one() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[], now);
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.last(), r"C:\");
    view.close();
    view.open(r"C:\a", AREA, 96, CELL, settings(), now);
    assert_eq!(fake.last(), r"C:\a");
    assert_eq!(view.shown_len(), 0);
    fake.answer(&[("d", FILE)]);
    assert!(view.woke());
    assert_eq!(selected_name(&view), Some("d"));
}

#[test]
fn a_new_size_moves_the_panel_and_keeps_the_selection_in_view() {
    let now = Instant::now();
    let entries = files(100);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), now);
    view.key(&key(VK_NEXT), now);
    damage(&mut view);
    // Lower: 14 whole rows.
    view.place(Rect::new(0, 32, 900, 400), 96, CELL);
    assert_eq!(view.panel(), Some(Rect::new(0, 32, 300, 400)));
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(view.scroll.top(), 29 + 1 - 14);
    // At 150 %, its sizes too.
    view.place(Rect::new(0, 48, 1800, 1200), 144, Size::new(11, 24));
    assert_eq!(view.panel(), Some(Rect::new(0, 48, 600, 1200)));
}

#[test]
fn the_entries_stay_where_the_wheel_left_them_while_the_panel_stays() {
    let now = Instant::now();
    let entries = files(100);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), now);
    // In the same place: alone, with the filter, and with a note too.
    for step in 0..3 {
        match step {
            0 => {}
            1 => type_in(&mut view, "f", now),
            _ => view.cannot(Cannot::Running),
        }
        view.wheel(on_row(0), -120, false);
        damage(&mut view);
        let (top, selected) = (view.scroll.top(), view.explorer.selected());
        assert!(
            top > 0 && selected == Some(0),
            "{step}: {top}, {selected:?}"
        );
        view.place(AREA, 96, CELL);
        assert_eq!(view.scroll.top(), top, "{step}");
        assert_eq!(damage(&mut view), [], "{step}");
    }
    // In another one, the selected entry comes into view.
    view.place(Rect::new(0, 32, 1200, 700), 96, CELL);
    assert_eq!(view.scroll.top(), 0);
}

#[test]
fn the_end_finishes_the_reader() {
    let fake = Fake::default();
    let view = ExplorerView::new(Box::new(fake.clone()));
    drop(view);
    assert!(fake.finished.get());
}

#[test]
fn a_failure_is_the_message_of_windows_alone() {
    let missing = std::env::temp_dir().join("meiga-explorer-missing-5.2");
    let error = folders::read(missing.to_str().unwrap(), &AtomicBool::new(false)).unwrap_err();
    let text = failure(&error);
    assert!(!text.is_empty());
    assert!(!text.contains("CreateFileW"), "{text}");
    assert!(!text.contains("os error"), "{text}");
    assert!(error.to_string().contains(&text));
}

/// The row of the filter, its text, and the rows of the entries below it.
const FILTER: Rect = Rect::new(0, 61, 399, 89);
const FILTER_TEXT: Rect = Rect::new(30, 61, 391, 89);
const FILTER_ICON: Rect = Rect::new(8, 67, 24, 83);

/// The row `place` rows below the top of the list, with the filter.
const fn filtered_row(place: i32) -> Rect {
    Rect::new(0, 90 + 24 * place, 387, 114 + 24 * place)
}

/// The entries of the tests of the filter.
const ENTRIES: [(&str, Kind); 6] = [
    ("build", FOLDER),
    ("src", FOLDER),
    ("canción.mp3", FILE),
    ("notes.txt", FILE),
    ("Src-old.txt", FILE),
    ("src.bak", HIDDEN),
];

/// A key that writes `c`, without a key of its own.
fn typing(c: char) -> KeyEvent {
    KeyEvent {
        character: c as u16,
        ..key(0)
    }
}

/// Types `text`, key by key.
fn type_in(view: &mut ExplorerView, text: &str, now: Instant) {
    for c in text.chars() {
        assert_eq!(view.key(&typing(c), now), Keyed::Nothing, "{c}");
    }
}

/// `key` going up.
fn released(key: u16) -> KeyEvent {
    KeyEvent {
        down: false,
        ..key_with(key, ControlKeys::empty())
    }
}

/// The text of the filter.
fn filter(view: &ExplorerView) -> Option<&str> {
    view.open.as_ref().map(|open| open.field.text())
}

/// The names of the entries that the panel shows.
fn names(view: &ExplorerView) -> Vec<&str> {
    view.explorer.entries().map(|entry| entry.name).collect()
}

/// Whether the panel has the row of the filter.
fn filtering(view: &ExplorerView) -> bool {
    view.open
        .as_ref()
        .is_some_and(|open| open.layout.is_filtering())
}

#[test]
fn the_letters_filter_the_entries_in_a_row_below_the_path() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    assert!(!filtering(&view));
    assert!(!has(&draw(&mut view), FILTER_ICON, FILE_ICON));
    // The first letter brings the row, and moves the entries down.
    type_in(&mut view, "s", now);
    assert!(filtering(&view));
    assert_eq!(filter(&view), Some("s"));
    assert!(damage(&mut view).contains(&PANEL));
    assert_eq!(names(&view), ["src", "Src-old.txt", "notes.txt"]);
    assert_eq!(view.explorer.selected(), Some(0));
    // The next one, only the row and the entries.
    type_in(&mut view, "r", now);
    assert_eq!(names(&view), ["src", "Src-old.txt"]);
    let areas = damage(&mut view);
    assert!(areas.contains(&FILTER), "{areas:?}");
    assert!(!areas.contains(&PANEL), "{areas:?}");
    let pixels = draw(&mut view);
    assert!(has(&pixels, FILTER_ICON, FILE_ICON));
    assert!(has(&pixels, FILTER_TEXT, TEXT));
    // How many match, on the right, while it searches below the folder:
    // `2 of 5…`, 7 cells of 7, from the first.
    let count = Rect::new(391 - 7 * 7, 61, 391, 89);
    assert!(has(&pixels, count, DIM));
    assert!(has(
        &pixels,
        Rect::new(391 - 7 * 7, 61, 391 - 6 * 7, 89),
        DIM
    ));
    assert!(!has(&pixels, Rect::new(30, 61, 391 - 7 * 7, 89), DIM));
    assert_eq!(
        view.open.as_ref().map(|open| open.count.as_str()),
        Some("2 of 5…")
    );
    // The selected entry, the best one, in the first row below the filter.
    assert!(has(&pixels, filtered_row(0), SELECTED));
    assert!(!has(&pixels, filtered_row(1), SELECTED));
    // No folder was read.
    assert_eq!(fake.count(), 1);
}

#[test]
fn the_letters_that_match_are_blue_and_bold() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "cnc", now);
    assert_eq!(names(&view), ["canción.mp3"]);
    let pixels = draw(&mut view);
    let name = Rect::new(30, 90, 379, 114);
    assert!(has(&pixels, name, MATCH));
    assert!(has(&pixels, name, TEXT));
    // `c`, `n` and `c`, in the cells 0, 2 and 3, and not `a`, in the cell 1.
    assert!(has(&pixels, Rect::new(30, 90, 37, 114), MATCH));
    assert!(!has(&pixels, Rect::new(37, 90, 44, 114), MATCH));
    assert!(has(&pixels, Rect::new(44, 90, 58, 114), MATCH));
    // In bold: the `c` that matches has more ink than the one that does
    // not, in `cc`.
    let (mut view, _) = open_in(r"C:\x", &[("cc", FILE)], now);
    type_in(&mut view, "c", now);
    let pixels = draw(&mut view);
    let ink = |left: i32| {
        (90..114)
            .flat_map(|y| (left..left + 7).map(move |x| (x, y)))
            .filter(|&(x, y)| at(&pixels, x, y) != pixel(SELECTED))
            .count()
    };
    assert!(ink(30) > ink(37), "{} {}", ink(30), ink(37));
    // A hidden entry, dimmer.
    let mut view = open_in(r"C:\x", &ENTRIES, now).0;
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), now);
    type_in(&mut view, "bak", now);
    assert_eq!(names(&view), ["src.bak"]);
    let pixels = draw(&mut view);
    assert!(has(&pixels, Rect::new(30, 90, 379, 114), DIM_MATCH));
    assert!(!has(&pixels, Rect::new(30, 90, 379, 114), MATCH));
}

#[test]
fn the_ellipsis_of_a_name_that_does_not_fit_is_not_highlighted() {
    let now = Instant::now();
    let columns = name_columns(&open_in(r"C:\x", &[], now).0);
    // A name as wide as the row, whose last letter matches, and one a
    // letter wider, whose ellipsis goes where the letter that matches is.
    let fits = format!("{}z", "a".repeat(columns - 1));
    let cut = format!("{}zz", "a".repeat(columns - 1));
    let (mut view, _) = open_in(r"C:\x", &[(&fits, FILE), (&cut, FILE)], now);
    type_in(&mut view, "z", now);
    assert_eq!(names(&view), [fits.as_str(), cut.as_str()]);
    let pixels = draw(&mut view);
    assert!(has(&pixels, filtered_row(0), MATCH));
    assert!(has(&pixels, filtered_row(1), TEXT));
    assert!(!has(&pixels, filtered_row(1), MATCH));
}

#[test]
fn esc_deletes_the_filter_and_then_closes_the_panel() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "not", now);
    assert_eq!(names(&view), ["notes.txt"]);
    view.key(&key(VK_ESCAPE), now);
    assert!(view.is_open());
    assert_eq!(filter(&view), Some(""));
    assert!(!filtering(&view));
    assert_eq!(names(&view).len(), 5);
    // The entry that was selected stays.
    assert_eq!(selected_name(&view), Some("notes.txt"));
    assert!(damage(&mut view).contains(&PANEL));
    view.key(&key(VK_ESCAPE), now);
    assert!(!view.is_open());
}

#[test]
fn backspace_deletes_the_filter_and_goes_up_only_after_it_goes_up() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a\b", &ENTRIES, now);
    type_in(&mut view, "ab cd", now);
    // Ctrl+Backspace, the last word, and Backspace, a character.
    view.key(&key_with(VK_BACK, ControlKeys::LEFT_CTRL), now);
    assert_eq!(filter(&view), Some("ab "));
    view.key(&key(VK_BACK), now);
    view.key(&key(VK_BACK), now);
    assert_eq!(filter(&view), Some("a"));
    // The one that empties the filter, and its repeats, do not go up.
    view.key(&key(VK_BACK), now);
    assert_eq!(filter(&view), Some(""));
    assert!(!filtering(&view));
    view.key(&key(VK_BACK), now);
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.count(), 1);
    // Up, and down again: it goes up.
    view.key(&released(VK_BACK), now);
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.last(), r"C:\a");
    // Another key going up does not let it go up.
    let (mut view, fake) = open_in(r"C:\a\b", &ENTRIES, now);
    type_in(&mut view, "a", now);
    view.key(&key(VK_BACK), now);
    view.key(&released(VK_ESCAPE), now);
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.count(), 1);
    // The window losing the focus does: the key went up in another window.
    view.focus(false, now);
    view.focus(true, now);
    view.key(&key(VK_BACK), now);
    assert_eq!(fake.last(), r"C:\a");
}

#[test]
fn alt_backspace_does_nothing_with_the_filter() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a\b", &ENTRIES, now);
    // As Windows gives it, with its character.
    let alt_back = |controls| KeyEvent {
        character: 0x08,
        ..key_with(VK_BACK, controls)
    };
    // It neither undoes nor redoes, as in a text field.
    type_in(&mut view, "ab", now);
    view.key(&key(VK_BACK), now);
    damage(&mut view);
    for controls in [
        ControlKeys::LEFT_ALT,
        ControlKeys::LEFT_ALT | ControlKeys::SHIFT,
    ] {
        view.key(&alt_back(controls), now);
    }
    assert_eq!(filter(&view), Some("a"));
    assert_eq!(damage(&mut view), []);
    // Nor while the Backspace that emptied the filter repeats.
    view.key(&key(VK_BACK), now);
    view.key(&alt_back(ControlKeys::LEFT_ALT), now);
    assert_eq!(filter(&view), Some(""));
    assert_eq!(fake.count(), 1);
    // Without a filter, it goes up, as Backspace.
    view.key(&released(VK_BACK), now);
    view.key(&alt_back(ControlKeys::LEFT_ALT), now);
    assert_eq!(fake.last(), r"C:\a");
}

#[test]
fn ctrl_v_and_shift_insert_paste_in_the_filter() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, now);
    let ctrl_v = key_with(VK_V, ControlKeys::LEFT_CTRL);
    assert_eq!(view.key(&ctrl_v, now), Keyed::Paste);
    let shift_insert = key_with(VK_INSERT, ControlKeys::SHIFT);
    assert_eq!(view.key(&shift_insert, now), Keyed::Paste);
    view.paste("not\r\nes", now);
    assert_eq!(filter(&view), Some("not es"));
    assert!(filtering(&view));
    assert_eq!(names(&view), Vec::<&str>::new());
    // Nothing more than what fits: the longest name of Windows.
    view.paste(&"x".repeat(300), now);
    assert_eq!(filter(&view).map(str::len), Some(FILTER_LIMIT));
    // The other keys with Ctrl write nothing, and the ones of the field do
    // not move its caret, nor select.
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "s", now);
    for (key, controls) in [
        (0x41, ControlKeys::LEFT_CTRL),
        (0x43, ControlKeys::LEFT_CTRL),
        (0x5a, ControlKeys::LEFT_CTRL),
        (0x2e, ControlKeys::empty()),
    ] {
        view.key(
            &KeyEvent {
                character: 1,
                ..key_with(key, controls)
            },
            now,
        );
    }
    assert_eq!(filter(&view), Some("s"));
    type_in(&mut view, "r", now);
    assert_eq!(filter(&view), Some("sr"));
    // V alone writes, as any letter; Insert alone, and Ctrl+Insert, which
    // copies in Windows, do nothing.
    let v = KeyEvent {
        character: u16::from(b'v'),
        ..key(VK_V)
    };
    assert_eq!(view.key(&v, now), Keyed::Nothing);
    assert_eq!(filter(&view), Some("srv"));
    for controls in [ControlKeys::empty(), ControlKeys::LEFT_CTRL] {
        let insert = key_with(VK_INSERT, controls);
        assert_eq!(view.key(&insert, now), Keyed::Nothing, "{controls:?}");
    }
    assert_eq!(filter(&view), Some("srv"));
}

#[test]
fn the_keys_of_the_list_still_move_through_it_with_the_filter() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "s", now);
    view.key(&key(VK_END), now);
    assert_eq!(selected_name(&view), Some("notes.txt"));
    view.key(&key(VK_HOME), now);
    assert_eq!(selected_name(&view), Some("src"));
    view.key(&key(VK_DOWN), now);
    assert_eq!(selected_name(&view), Some("Src-old.txt"));
    assert_eq!(filter(&view), Some("s"));
    // Ctrl+H and F5 keep it.
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), now);
    assert_eq!(names(&view), ["src", "Src-old.txt", "src.bak", "notes.txt"]);
    assert_eq!(
        view.open.as_ref().map(|open| open.count.as_str()),
        Some("4 of 6…")
    );
    view.key(&key(VK_F5), now);
    assert_eq!(fake.last(), r"C:\x");
    fake.answer(&ENTRIES);
    assert!(view.woke());
    assert_eq!(filter(&view), Some("s"));
    assert_eq!(names(&view).len(), 4);
    // ← goes up, without it.
    view.key(&key(VK_LEFT), now);
    assert_eq!(fake.last(), r"C:\");
    assert_eq!(filter(&view), Some(""));
    assert!(!filtering(&view));
}

#[test]
fn going_into_a_folder_deletes_the_filter_and_the_next_letters_filter_it() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "sr", now);
    view.key(&key(VK_RIGHT), now);
    assert_eq!(fake.last(), r"C:\x\src");
    assert_eq!(filter(&view), Some(""));
    assert!(!filtering(&view));
    // Letters while it reads: the row shows them, without a count, and they
    // filter the folder that comes.
    type_in(&mut view, "m", now);
    assert!(filtering(&view));
    let pixels = draw(&mut view);
    assert!(has(&pixels, FILTER_TEXT, TEXT));
    assert!(!has(&pixels, FILTER_TEXT, DIM));
    fake.answer(&[("lib.rs", FILE), ("main.rs", FILE), ("mod.rs", FILE)]);
    assert!(view.woke());
    assert_eq!(names(&view), ["main.rs", "mod.rs"]);
    assert_eq!(selected_name(&view), Some("main.rs"));
    assert_eq!(
        view.open.as_ref().map(|open| open.count.as_str()),
        Some("2 of 3…")
    );
    // A double click into a folder, a part of the path, and This PC, also
    // without it.
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "b", now);
    let first = Point::new(100, 90 + 12);
    view.down(Button::Left, first, now);
    view.up(Button::Left, first, now);
    view.down(Button::Left, first, now);
    assert_eq!(fake.last(), r"C:\x\build");
    assert_eq!(filter(&view), Some(""));
    view.up(Button::Left, first, now);
    for at in [Point::new(TEXT_LEFT + 1, 45), Point::new(15, 45)] {
        type_in(&mut view, "b", now);
        assert!(filtering(&view));
        view.down(Button::Left, at, now);
        view.up(Button::Left, at, now);
        assert_eq!(filter(&view), Some(""));
        assert!(!filtering(&view));
    }
    assert_eq!(fake.last(), THIS_PC);
}

#[test]
fn a_filter_that_nothing_matches_says_so() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "zz", now);
    assert!(names(&view).is_empty());
    // Once the search below the folder found nothing either.
    fake.found(&[], 3, 0, Progress::Done);
    assert!(view.woke());
    let pixels = draw(&mut view);
    assert!(has(&pixels, filtered_row(0), DIM));
    assert_eq!(
        view.open.as_ref().map(|open| open.count.as_str()),
        Some("0 of 8")
    );
    // Enter does nothing.
    view.key(&key(VK_RETURN), now);
    assert_eq!(fake.count(), 1);
    assert_eq!(view.take_action(), None);
    // In an empty folder, it says that it is empty, in the first row below
    // the filter.
    let (mut view, _) = open_in(r"C:\x", &[], now);
    type_in(&mut view, "zz", now);
    let empty = draw(&mut view);
    let (mut view, _) = open_in(r"C:\x", &[], now);
    let unfiltered = draw(&mut view);
    let shifted: Vec<u32> = (0..24)
        .flat_map(|y| (30..200).map(move |x| (x, 90 + y)))
        .map(|(x, y)| at(&empty, x, y))
        .collect();
    let plain: Vec<u32> = (0..24)
        .flat_map(|y| (30..200).map(move |x| (x, 61 + y)))
        .map(|(x, y)| at(&unfiltered, x, y))
        .collect();
    assert_eq!(shifted, plain);
    assert!(has(&unfiltered, row(0), DIM));
    // And not as when nothing matches.
    let no_match: Vec<u32> = (0..24)
        .flat_map(|y| (30..200).map(move |x| (x, 90 + y)))
        .map(|(x, y)| at(&pixels, x, y))
        .collect();
    assert_ne!(no_match, shifted);
}

/// The magnifying glass at `side` pixels, on `BACKGROUND`, as text, a line
/// for each row of pixels: `P` for its colour, and `.` for the background.
fn glass(side: u32) -> String {
    let mut pixels = vec![pixel(BACKGROUND); (side * side) as usize];
    let mut canvas = Canvas::new(&mut pixels, Size::new(side, side), side as usize).unwrap();
    draw_glass(
        &mut canvas,
        Rect::new(0, 0, side as i32, side as i32),
        FILE_ICON,
    );
    pixels
        .chunks(side as usize)
        .map(|row| {
            row.iter()
                .map(|&value| if value == pixel(FILE_ICON) { 'P' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_glass_of_the_filter_is_a_ring_and_a_handle() {
    let small = [
        "................",
        "................",
        "....PPPPP.......",
        "...PPPPPPP......",
        "..PP.....PP.....",
        "..PP.....PP.....",
        "..PP.....PP.....",
        "..PP.....PP.....",
        "..PP.....PP.....",
        "...PPPPPPPP.....",
        "....PPPPP.PP....",
        "..........PPP...",
        "...........PPP..",
        "............PPP.",
        ".............PP.",
        "..............P.",
    ];
    assert_eq!(glass(16), small.join("\n"));
    // At 150 %, the same shape, larger.
    let large = glass(24);
    let rows: Vec<&str> = large.lines().collect();
    assert_eq!(rows[4], "......PPPPPPPP..........");
    assert_eq!(rows[8], "....PP........PP........");
    assert_eq!(rows[23], "......................P.");
    // Without room, nothing.
    let mut pixels = vec![pixel(BACKGROUND); 4];
    let mut canvas = Canvas::new(&mut pixels, Size::new(2, 2), 2).unwrap();
    draw_glass(&mut canvas, Rect::new(1, 1, 1, 1), FILE_ICON);
    assert!(pixels.iter().all(|&value| value == pixel(BACKGROUND)));
}

#[test]
fn the_caret_of_the_filter_blinks_while_the_window_has_the_focus() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, start);
    assert_eq!(view.update(start), None);
    type_in(&mut view, "s", at(0));
    // After the `s`, in the cell 1, as high as the text, in the middle of
    // the row.
    let caret = Rect::new(30 + 7, 67, 30 + 7 + 1, 83);
    assert_eq!(view.update(at(0)), Some(at(500)));
    let pixels = draw(&mut view);
    let color = |x, y| self::at(&pixels, x, y);
    assert!((caret.top..caret.bottom).all(|y| color(caret.left, y) == pixel(TEXT)));
    assert_ne!(color(caret.left, caret.top - 1), pixel(TEXT));
    assert_ne!(color(caret.left, caret.bottom), pixel(TEXT));
    damage(&mut view);
    assert_eq!(view.update(at(500)), Some(at(1000)));
    assert_eq!(damage(&mut view), [FILTER]);
    assert!(!has(&draw(&mut view), caret, TEXT));
    // A key starts again, shown.
    type_in(&mut view, "r", at(700));
    assert_eq!(view.update(at(700)), Some(at(1200)));
    // Without the focus, it is not shown, and nothing comes back for it.
    view.focus(false, at(800));
    assert_eq!(view.update(at(800)), None);
    let after_sr = Rect::new(30 + 14, 67, 30 + 14 + 1, 83);
    assert!(!has(&draw(&mut view), after_sr, TEXT));
    view.focus(true, at(900));
    assert_eq!(view.update(at(900)), Some(at(1400)));
    assert!(has(&draw(&mut view), after_sr, TEXT));
    // After the timeout of the caret, it stays shown.
    assert_eq!(view.update(at(6000)), None);
    // Without the row, it neither blinks nor comes back.
    view.key(&key(VK_ESCAPE), at(6000));
    assert_eq!(view.update(at(6100)), None);
}

#[test]
fn the_caret_of_the_filter_is_as_wide_as_windows_says_at_its_scale() {
    let now = Instant::now();
    let mut view = ExplorerView::new(Box::new(Fake::default()));
    let thickness = |view: &ExplorerView| view.open.as_ref().map(|open| open.thickness);
    // The pixel that Windows says, at 200 %: two; also when the window
    // reads the settings again.
    view.open(r"C:\x", AREA, 192, CELL, settings(), now);
    assert_eq!(thickness(&view), Some(2));
    view.set_settings(settings());
    assert_eq!(thickness(&view), Some(2));
}

#[test]
fn closing_deletes_the_filter_and_keeps_the_entry_that_it_selected() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "not", now);
    assert!(view.close());
    assert_eq!(view.explorer.filter(), "");
    view.open(r"C:\x", AREA, 96, CELL, settings(), now);
    assert_eq!(filter(&view), Some(""));
    assert!(!filtering(&view));
    fake.answer(&ENTRIES);
    assert!(view.woke());
    assert_eq!(names(&view).len(), 5);
    assert_eq!(selected_name(&view), Some("notes.txt"));
}

#[test]
fn alt_and_the_numeric_keypad_and_a_dead_key_write_in_the_filter() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, now);
    // Alt, going up with the character of the code typed with it: the row
    // of the filter comes, with its count, as with any other letter.
    view.key(
        &KeyEvent {
            character: u16::from(b'n'),
            ..released(VK_MENU)
        },
        now,
    );
    assert_eq!(filter(&view), Some("n"));
    assert!(filtering(&view));
    assert_eq!(
        view.open.as_ref().map(|open| open.count.as_str()),
        Some("2 of 5…")
    );
    assert!(damage(&mut view).contains(&PANEL));
    // Without a character, nothing.
    view.key(&released(VK_MENU), now);
    assert_eq!(filter(&view), Some("n"));
    // The accent of a dead key, which Windows writes with Backspace: it goes
    // to the filter, and the Backspace that comes next deletes it.
    view.key(
        &KeyEvent {
            character: 0xb4,
            ..key(VK_BACK)
        },
        now,
    );
    assert_eq!(filter(&view), Some("n\u{b4}"));
    view.key(&key(VK_BACK), now);
    assert_eq!(filter(&view), Some("n"));
    // AltGr, Ctrl and Alt for Windows, writes; Alt alone does not.
    let altgr = ControlKeys::LEFT_CTRL | ControlKeys::RIGHT_ALT;
    view.key(
        &KeyEvent {
            character: u16::from(b'@'),
            ..key_with(0x32, altgr)
        },
        now,
    );
    assert_eq!(filter(&view), Some("n@"));
    damage(&mut view);
    view.key(
        &KeyEvent {
            character: u16::from(b'x'),
            ..key_with(0x58, ControlKeys::LEFT_ALT)
        },
        now,
    );
    assert_eq!(filter(&view), Some("n@"));
    // Nor a key that goes up, with a character of its own: the field did
    // not change, and nothing is drawn.
    view.key(
        &KeyEvent {
            character: u16::from(b'x'),
            ..released(0x58)
        },
        now,
    );
    assert_eq!(filter(&view), Some("n@"));
    assert_eq!(damage(&mut view), []);
    // The accent of a dead key before Backspace, with the filter empty,
    // writes in it too, and brings its row: it does not go up.
    let (mut view, fake) = open_in(r"C:\a\b", &ENTRIES, now);
    view.key(
        &KeyEvent {
            character: 0xb4,
            ..key(VK_BACK)
        },
        now,
    );
    assert_eq!(filter(&view), Some("\u{b4}"));
    assert!(filtering(&view));
    assert_eq!(fake.count(), 1);
}

#[test]
fn a_long_filter_shows_its_end_before_the_count() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\x", &ENTRIES, now);
    // 51 cells: `0 of 5…` and a cell leave 43 for the filter, its last 42
    // characters and the caret after them.
    let long = "s".repeat(60);
    type_in(&mut view, &long, now);
    let shown = view.open.as_mut().map(|open| {
        let mut cells = Vec::new();
        let shown = open.field.show(&mut cells);
        (cells.len(), shown.caret)
    });
    assert_eq!(shown, Some((42, 42)));
    assert_eq!(
        view.open.as_ref().map(|open| open.count.as_str()),
        Some("0 of 5…")
    );
}

/// The rows of the entries, below the filter.
const FILTERED_LIST: Rect = Rect::new(0, 90, 387, 800);

/// The entries that the panel shows, with the folders of the ones found
/// below, as `src\mod.rs`.
fn shown(view: &ExplorerView) -> Vec<String> {
    view.explorer
        .entries()
        .map(|entry| {
            if entry.folder.is_empty() {
                entry.name.to_owned()
            } else {
                format!(r"{}\{}", entry.folder, entry.name)
            }
        })
        .collect()
}

/// The text of the count of the filter.
fn count(view: &ExplorerView) -> Option<&str> {
    view.open.as_ref().map(|open| open.count.as_str())
}

/// The pixels of a row of a message, from `top`: from the left of the
/// icons to the right of the names.
fn strip(pixels: &[u32], top: i32) -> Vec<u32> {
    (top..top + 24)
        .flat_map(|y| (8..379).map(move |x| at(pixels, x, y)))
        .collect()
}

#[test]
fn the_filter_searches_below_the_folder_while_it_has_letters() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    let reading = fake.requests.borrow()[0].ticket;
    assert!(fake.searches.borrow().is_empty());
    // From the first letter, and again with each one, in the same walk.
    type_in(&mut view, "sr", now);
    let searches = fake.searches.borrow().clone();
    assert_eq!(searches.len(), 2);
    let last = &searches[1];
    assert_eq!(
        (last.folder.as_str(), last.filter.as_str(), last.show_hidden),
        (r"C:\x", "sr", false)
    );
    assert_eq!(last.reading, reading);
    assert_ne!(last.ticket, searches[0].ticket);
    // Without letters, it only stops filtering, and keeps what it walked.
    view.key(&key(VK_ESCAPE), now);
    assert_eq!((fake.pauses.get(), fake.stops.get()), (1, 0));
    type_in(&mut view, "n", now);
    assert_eq!(fake.searches.borrow().len(), 3);
    assert_eq!(
        (fake.search().filter.as_str(), fake.search().reading),
        ("n", reading)
    );
    // Ctrl+H asks for another walk: without letters, the one that it kept
    // ends.
    view.key(&key(VK_ESCAPE), now);
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), now);
    assert_eq!((fake.pauses.get(), fake.stops.get()), (2, 1));
    type_in(&mut view, "n", now);
    assert!(fake.search().show_hidden);
    // F5 keeps the search until the new listing comes, which is walked
    // again.
    view.key(&key(VK_F5), now);
    assert_eq!(fake.searches.borrow().len(), 4);
    fake.answer(&ENTRIES);
    assert!(view.woke());
    assert_eq!(fake.searches.borrow().len(), 5);
    assert_ne!(fake.search().reading, reading);
    assert_eq!(fake.stops.get(), 1);
    // Going to another folder ends it; closing then has nothing to end.
    view.key(&key(VK_LEFT), now);
    assert_eq!(fake.last(), r"C:\");
    assert_eq!(fake.stops.get(), 2);
    assert!(view.close());
    assert_eq!(fake.stops.get(), 2);
    // Closing ends it, and a part that comes later does not count.
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "sr", now);
    assert!(view.close());
    assert_eq!(fake.stops.get(), 1);
    fake.found(&[(r"build\src", FOLDER)], 1, 1, Progress::Done);
    assert!(!view.woke());
    // Not in This PC.
    let (mut view, fake) = open_in(r"C:\", &[("x", FOLDER)], now);
    view.key(&key(VK_LEFT), now);
    assert_eq!(fake.last(), THIS_PC);
    fake.answer(&[("C:", FOLDER)]);
    assert!(view.woke());
    type_in(&mut view, "c", now);
    assert!(fake.searches.borrow().is_empty());
}

#[test]
fn the_entries_found_below_go_among_the_ones_of_the_folder() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "s", now);
    assert_eq!(count(&view), Some("3 of 5…"));
    damage(&mut view);
    fake.found(
        &[(r"build\src", FOLDER), (r"docs\old\srv.txt", FILE)],
        10,
        2,
        Progress::Searching,
    );
    assert!(view.woke());
    // By their scores: in a tie, the ones of the folder first, and then the
    // less deep.
    assert_eq!(
        shown(&view),
        [
            "src",
            "Src-old.txt",
            r"build\src",
            r"docs\old\srv.txt",
            "notes.txt"
        ]
    );
    // The entries, and the count, which goes on.
    let areas = damage(&mut view);
    assert!(areas.contains(&FILTERED_LIST), "{areas:?}");
    assert!(areas.contains(&FILTER), "{areas:?}");
    assert_eq!(count(&view), Some("5 of 15…"));
    // The last part, which ends it: only the count changes.
    damage(&mut view);
    fake.found(&[], 12, 2, Progress::Done);
    assert!(view.woke());
    assert_eq!(count(&view), Some("5 of 17"));
    assert_eq!(damage(&mut view), [FILTER]);
    assert!(!view.woke());
    // A limit may have left out more.
    type_in(&mut view, "r", now);
    fake.found(&[(r"build\src", FOLDER)], 100_000, 7, Progress::Limited);
    assert!(view.woke());
    assert_eq!(count(&view), Some("9 of 100005+"));
}

#[test]
fn an_entry_found_below_shows_its_folder_after_its_name_dimmer() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &[("src", FOLDER)], now);
    type_in(&mut view, "src", now);
    let columns = name_columns(&view);
    // A folder that does not fit.
    let long = format!(r"{}\deep\src", "d".repeat(columns));
    // A name that fills the row, which leaves no room for its folder.
    let wide = format!(r"deep\src{}", "x".repeat(columns));
    // A folder whose end, the part that fits, is blank.
    let blank = format!(r"{}{}\src", "d".repeat(columns), " ".repeat(columns));
    fake.found(
        &[
            (r"build\src", FOLDER),
            (&long, FILE),
            (&wide, FILE),
            (&blank, FILE),
        ],
        4,
        4,
        Progress::Done,
    );
    assert!(view.woke());
    let rows: Vec<Rect> = [
        "src",
        r"build\src",
        long.as_str(),
        wide.as_str(),
        blank.as_str(),
    ]
    .iter()
    .map(|path| {
        let place = shown(&view).iter().position(|other| other == path);
        filtered_row(i32::try_from(place.unwrap()).unwrap())
    })
    .collect();
    let pixels = draw(&mut view);
    let cells = |row: Rect, from: usize, to: usize| Rect {
        left: 30 + 7 * i32::try_from(from).unwrap(),
        right: 30 + 7 * i32::try_from(to).unwrap(),
        ..row
    };
    // `src`, two cells, and `build`, dimmer.
    assert!(has(&pixels, cells(rows[1], 0, 3), MATCH));
    assert!(!has(&pixels, cells(rows[1], 3, 5), DIM));
    assert!(has(&pixels, cells(rows[1], 5, 10), DIM));
    assert!(!has(&pixels, cells(rows[1], 10, columns), DIM));
    // Its end, up to the last cell of the name.
    assert!(has(&pixels, cells(rows[2], columns - 4, columns), DIM));
    // No folder after a name that fills the row.
    assert!(!has(&pixels, rows[3], DIM));
    // The ellipsis, and then the end of the folder, not its start.
    assert!(has(&pixels, cells(rows[4], 5, 6), DIM));
    assert!(!has(&pixels, cells(rows[4], 6, columns), DIM));
    // The entry of the folder has none.
    assert!(!has(&pixels, rows[0], DIM));
}

#[test]
fn right_goes_into_a_folder_found_below_or_to_the_folder_of_a_file() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "srv", now);
    fake.found(
        &[(r"build\srv", FOLDER), (r"docs\old\srv.txt", FILE)],
        3,
        2,
        Progress::Done,
    );
    assert!(view.woke());
    assert_eq!(shown(&view), [r"build\srv", r"docs\old\srv.txt"]);
    // Enter asks the tab to go to one, and to write the path of the other,
    // or for a tab in its folder.
    view.key(&key(VK_RETURN), now);
    assert_eq!(
        view.take_action(),
        Some(Action::GoTo(r"C:\x\build\srv".to_owned()))
    );
    view.key(&key(VK_DOWN), now);
    view.key(&key(VK_RETURN), now);
    assert_eq!(
        view.take_action(),
        Some(Action::Insert(r"C:\x\docs\old\srv.txt".to_owned()))
    );
    view.key(&key_with(VK_RETURN, ControlKeys::LEFT_CTRL), now);
    assert_eq!(
        view.take_action(),
        Some(Action::NewTab(r"C:\x\docs\old".to_owned()))
    );
    view.key(&key(VK_UP), now);
    view.key(&key(VK_RIGHT), now);
    assert_eq!(fake.last(), r"C:\x\build\srv");
    assert_eq!(filter(&view), Some(""));
    // A file: to its folder, which selects it.
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "srv", now);
    fake.found(&[(r"docs\old\srv.txt", FILE)], 3, 1, Progress::Done);
    assert!(view.woke());
    view.key(&key(VK_RIGHT), now);
    assert_eq!(fake.last(), r"C:\x\docs\old");
    fake.answer(&[("a.txt", FILE), ("srv.txt", FILE)]);
    assert!(view.woke());
    assert_eq!(selected_name(&view), Some("srv.txt"));
}

#[test]
fn enter_asks_the_tab_for_the_folder_the_path_or_a_new_tab() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[("b c", FOLDER), ("f.txt", FILE)], now);
    let count = fake.count();
    let (ctrl, shift) = (ControlKeys::LEFT_CTRL, ControlKeys::SHIFT);
    // On a folder, the shell goes there; on a file, its path.
    view.key(&key(VK_RETURN), now);
    assert_eq!(
        view.take_action(),
        Some(Action::GoTo(r"C:\a\b c".to_owned()))
    );
    assert_eq!(view.take_action(), None);
    view.key(&key(VK_DOWN), now);
    view.key(&key(VK_RETURN), now);
    assert_eq!(
        view.take_action(),
        Some(Action::Insert(r"C:\a\f.txt".to_owned()))
    );
    // With Ctrl, a new tab in the folder of the file, or in the folder.
    view.key(&key_with(VK_RETURN, ctrl), now);
    assert_eq!(view.take_action(), Some(Action::NewTab(r"C:\a".to_owned())));
    view.key(&key(VK_UP), now);
    view.key(&key_with(VK_RETURN, ctrl), now);
    assert_eq!(
        view.take_action(),
        Some(Action::NewTab(r"C:\a\b c".to_owned()))
    );
    // With Shift, the folder that the panel shows.
    view.key(&key_with(VK_RETURN, shift), now);
    assert_eq!(view.take_action(), Some(Action::GoTo(r"C:\a".to_owned())));
    view.key(&key_with(VK_RETURN, ctrl | shift), now);
    assert_eq!(view.take_action(), Some(Action::NewTab(r"C:\a".to_owned())));
    // Not with Alt, nor with AltGr, which is Ctrl and Alt.
    view.key(&key_with(VK_RETURN, ControlKeys::LEFT_ALT), now);
    view.key(&key_with(VK_RETURN, ctrl | ControlKeys::RIGHT_ALT), now);
    assert_eq!(view.take_action(), None);
    // None of them reads a folder, nor closes the panel: its window does.
    assert_eq!(fake.count(), count);
    assert!(view.is_open());
    // In an empty folder, only Shift.
    let (mut view, _) = open_in(r"C:\e", &[], now);
    view.key(&key(VK_RETURN), now);
    view.key(&key_with(VK_RETURN, ctrl), now);
    assert_eq!(view.take_action(), None);
    view.key(&key_with(VK_RETURN, shift), now);
    assert_eq!(view.take_action(), Some(Action::GoTo(r"C:\e".to_owned())));
    // While it reads the folder, none, as it shows no entries; once it could
    // not read it, only with Shift: a folder that cannot be listed can be
    // one to go to.
    let fake = Fake::default();
    let mut view = ExplorerView::new(Box::new(fake.clone()));
    view.open(r"C:\r", AREA, 96, CELL, settings(), now);
    view.key(&key_with(VK_RETURN, shift), now);
    view.key(&key_with(VK_RETURN, ctrl | shift), now);
    assert_eq!(view.take_action(), None);
    fake.reply(Err("Access is denied.".to_owned()));
    assert!(view.woke());
    view.key(&key(VK_RETURN), now);
    assert_eq!(view.take_action(), None);
    view.key(&key_with(VK_RETURN, shift), now);
    assert_eq!(view.take_action(), Some(Action::GoTo(r"C:\r".to_owned())));
    view.key(&key_with(VK_RETURN, ctrl | shift), now);
    assert_eq!(view.take_action(), Some(Action::NewTab(r"C:\r".to_owned())));
}

/// The note of the panel, if it has one.
fn note(view: &ExplorerView) -> Option<&str> {
    view.open.as_ref().and_then(|open| open.note.as_deref())
}

#[test]
fn this_pc_and_a_name_that_is_not_valid_utf_16_have_no_path() {
    let now = Instant::now();
    let (mut view, _) = open_in(THIS_PC, &[(r"C:\", FOLDER)], now);
    // Shift+Enter: This PC is not a folder.
    view.key(&key_with(VK_RETURN, ControlKeys::SHIFT), now);
    assert_eq!(view.take_action(), None);
    assert_eq!(note(&view), Some(Cannot::ThisPc.text()));
    // Enter on a drive: its root. The key takes the note away.
    view.key(&key(VK_RETURN), now);
    assert_eq!(note(&view), None);
    assert_eq!(view.take_action(), Some(Action::GoTo(r"C:\".to_owned())));
    // A name that is not valid UTF-16, also with a double click.
    let lossy = Kind {
        lossy: true,
        ..FILE
    };
    let start = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &[("x\u{fffd}", lossy)], start);
    view.key(&key(VK_RETURN), start);
    assert_eq!(view.take_action(), None);
    assert_eq!(note(&view), Some(Cannot::Name.text()));
    view.down(Button::Left, on_row(0), start);
    view.up(Button::Left, on_row(0), start);
    assert_eq!(note(&view), None);
    view.down(Button::Left, on_row(0), start + Duration::from_millis(100));
    assert_eq!(view.take_action(), None);
    assert_eq!(note(&view), Some(Cannot::Name.text()));
}

#[test]
fn the_note_says_why_at_the_bottom_until_the_next_key_or_click() {
    let now = Instant::now();
    let entries = files(40);
    let (mut view, _) = open_in(r"C:\a", &borrowed(&entries), now);
    view.key(&key(VK_END), now);
    damage(&mut view);
    view.cannot(Cannot::Ended);
    view.update(now);
    damage(&mut view);
    view.cannot(Cannot::Running);
    assert_eq!(damage(&mut view), [layout(&view).note()]);
    view.key(&key(VK_END), now);
    damage(&mut view);
    view.cannot(Cannot::Running);
    assert_eq!(note(&view), Some(Cannot::Running.text()));
    // A line of text, with 4 above and below it, and the line above: the
    // rows end higher, and the selection stays in view.
    assert_eq!(damage(&mut view), [PANEL]);
    let layout = view.open.as_ref().map(|open| open.layout).unwrap();
    assert_eq!(layout.note(), Rect::new(0, 776, 399, 800));
    assert_eq!(layout.list(), Rect::new(0, 61, 387, 775));
    assert!(view.scroll.top() + layout.rows() > 39);
    let pixels = draw(&mut view);
    assert!(has(&pixels, layout.note_text(0), TEXT));
    assert!(has(&pixels, layout.note_line(), LINE));
    // A key takes it away, and the rows go to the bottom again.
    view.key(&key(VK_UP), now);
    assert_eq!(note(&view), None);
    assert_eq!(
        view.open.as_ref().map(|open| open.layout.list()),
        Some(LIST)
    );
    // So does a click, also on the scroll bar.
    view.cannot(Cannot::FullScreen);
    view.down(Button::Left, Point::new(393, 300), now);
    assert_eq!(note(&view), None);
    // In a narrow panel, a longer note goes in two lines.
    let fake = Fake::default();
    let mut view = ExplorerView::new(Box::new(fake.clone()));
    view.open(
        r"C:\a",
        Rect::new(0, 32, 720, 800),
        96,
        CELL,
        settings(),
        now,
    );
    fake.answer(&[]);
    assert!(view.woke());
    view.cannot(Cannot::NotCleared);
    let layout = view.open.as_ref().map(|open| open.layout).unwrap();
    assert_eq!(layout.note_lines(), 2);
    assert_eq!(layout.note(), Rect::new(0, 760, 239, 800));
    // Closing the panel takes it away too.
    view.close();
    view.open(r"C:\a", AREA, 96, CELL, settings(), now);
    assert_eq!(note(&view), None);
}

#[test]
fn a_new_tab_that_cannot_start_in_a_folder_says_why() {
    // A name that meiga cannot write in the --cd of WSL, and a folder that
    // the shell has no path for, as one of another distribution (ADR 0042).
    assert_eq!(
        Cannot::from(Refused::Name).text(),
        "meiga cannot write this name."
    );
    assert_eq!(
        Cannot::from(Refused::Path).text(),
        "This shell has no path for it."
    );
}

/// The pixels of the first row of `text`, as the message of a folder that
/// could not be read, which goes one row higher than with the filter.
fn message(text: &str) -> Vec<u32> {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\y", &[], now);
    view.key(&key(VK_F5), now);
    fake.reply(Err(text.to_owned()));
    view.woke();
    strip(&draw(&mut view), 61)
}

#[test]
fn while_it_searches_below_without_matches_it_says_so() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "zz", now);
    assert_eq!(strip(&draw(&mut view), 90), message(searching_text()));
    // The counts, while it searches, only in the row of the filter.
    damage(&mut view);
    fake.found(&[], 1, 0, Progress::Searching);
    assert!(view.woke());
    assert_eq!(damage(&mut view), [FILTER]);
    // Once it ends, it says that nothing matches.
    fake.found(&[], 3, 0, Progress::Done);
    assert!(view.woke());
    assert!(damage(&mut view).contains(&FILTERED_LIST));
    assert_eq!(strip(&draw(&mut view), 90), message(no_matches_text()));
    // Ctrl+H searches again, and says so, though the entries are the same.
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), now);
    assert!(damage(&mut view).contains(&FILTERED_LIST));
    assert_eq!(strip(&draw(&mut view), 90), message(searching_text()));
}

#[test]
fn showing_the_hidden_entries_draws_the_same_entries_only_in_the_count() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\x", &ENTRIES, now);
    type_in(&mut view, "not", now);
    fake.found(&[], 3, 0, Progress::Done);
    assert!(view.woke());
    damage(&mut view);
    // It searches again, with the hidden entries, but none of them matches.
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), now);
    assert_eq!(shown(&view), ["notes.txt"]);
    assert_eq!(view.explorer.progress(), Some(Progress::Searching));
    assert_eq!(damage(&mut view), [FILTER]);
}

#[test]
fn the_entries_found_below_keep_the_scroll_unless_the_selection_moves() {
    let now = Instant::now();
    let entries: Vec<(String, Kind)> = (0..60).map(|index| (format!("xa{index}"), FILE)).collect();
    let (mut view, fake) = open_in(r"C:\x", &borrowed(&entries), now);
    type_in(&mut view, "a", now);
    let rows = view.open.as_ref().map_or(0, |open| open.layout.rows());
    // The wheel takes the best one, selected, out of view: a better one
    // found below takes its place, and the entries stay where they are.
    view.wheel(on_row(3), -120, false);
    let top = view.scroll.top();
    assert!(top > 0);
    fake.found(&[(r"sub\a", FILE)], 1, 1, Progress::Searching);
    assert!(view.woke());
    assert_eq!(view.explorer.selected(), Some(0));
    assert_eq!(shown(&view)[0], r"sub\a");
    assert_eq!(view.scroll.top(), top);
    // The one that the user selected, in the last row, goes one down when
    // another one comes before it: the entries follow it.
    view.wheel(on_row(3), 120, false);
    assert_eq!(view.scroll.top(), 0);
    for _ in 1..rows {
        view.key(&key(VK_DOWN), now);
    }
    assert_eq!(view.scroll.top(), 0);
    let selected = selected_name(&view).map(str::to_owned);
    fake.found(&[(r"sub\b\a", FILE)], 2, 2, Progress::Done);
    assert!(view.woke());
    assert_eq!(view.explorer.selected(), Some(rows));
    assert_eq!(selected_name(&view).map(str::to_owned), selected);
    assert_eq!(view.scroll.top(), 1);
}

#[test]
fn the_header_is_made_again_once_the_table_of_clusters_is_emptied() {
    // On a thread of its own, with a table of its own.
    std::thread::spawn(|| {
        let now = Instant::now();
        let (mut view, _) = open_in("C:\\Fotos e\u{301}", &[("a", FILE)], now);
        let header_cells = |view: &ExplorerView| view.open.as_ref().unwrap().header.cells.clone();
        let area = view.open.as_ref().unwrap().layout.header();
        let before = header_cells(&view);
        view.update(now);
        damage(&mut view);
        // The table fills up, and it is emptied before a frame.
        for n in 1..text::MAX_CLUSTERS {
            let c = char::from_u32(0x4E00 + n as u32).unwrap();
            Grapheme::new(&format!("{c}\u{301}"));
        }
        assert!(text::renew_clusters());
        view.update(now);
        assert!(damage(&mut view).contains(&area));
        let after = header_cells(&view);
        assert_ne!(after, before);
        let mut shown = String::new();
        for cell in after {
            cell.push_to(&mut shown);
        }
        assert_eq!(shown, "C:\\Fotos e\u{301}");
    })
    .join()
    .unwrap();
}

/// The favourites of a `config.toml` with these paths, with `C:\\h` as the
/// home folder.
fn favorites(paths: &[&str]) -> Favorites {
    let paths: Vec<String> = paths.iter().map(|&path| path.to_owned()).collect();
    Favorites::new(&paths, Some(r"C:\h"), &Environment::default())
}

/// An explorer as the one of [`open_in`], with these favourites.
fn open_with(
    paths: &[&str],
    folder: &str,
    entries: &[(&str, Kind)],
    now: Instant,
) -> (ExplorerView, Fake) {
    let (mut view, fake) = open_in(folder, entries, now);
    view.set_favorites(favorites(paths));
    damage(&mut view);
    (view, fake)
}

fn layout(view: &ExplorerView) -> Layout {
    view.open.as_ref().unwrap().layout
}

/// The names of the favourites that the panel shows, from the first one that
/// is in view.
fn listed(view: &ExplorerView) -> Vec<&str> {
    let open = view.open.as_ref().unwrap();
    let shown = open.listed.iter().skip(open.favorites_scroll.top());
    shown
        .take(open.layout.favorite_rows())
        .map(Favorite::name)
        .collect()
}

/// The name of the favourite that the keys are on, if they are on one.
fn chosen(view: &ExplorerView) -> Option<&str> {
    let open = view.open.as_ref().unwrap();
    open.chosen.map(|index| open.listed[index].name())
}

/// A point of the button `tool` of the row, or of the header, `row`.
fn on_tool(view: &ExplorerView, row: Rect, tool: Tool) -> Point {
    let square = layout(view).tool(row, tool);
    Point::new(square.left + 2, square.top + 2)
}

/// The pointer comes to `at`, and the left button goes down and up there.
fn click(view: &mut ExplorerView, at: Point, now: Instant) -> Option<Action> {
    view.moved(at, now);
    view.down(Button::Left, at, now);
    assert_eq!(view.take_action(), None, "only when it goes up");
    view.up(Button::Left, at, now);
    view.take_action()
}

fn new_tab(folder: &str) -> Option<Action> {
    Some(Action::NewTab(folder.to_owned()))
}

fn star(folder: &str) -> Option<Action> {
    Some(Action::Star(folder.to_owned()))
}

#[test]
fn the_favourites_go_above_the_path_and_a_click_on_one_opens_a_tab_there() {
    let now = Instant::now();
    let paths = [r"C:\h\src\meiga", "~", r"D:\"];
    let (mut view, fake) = open_with(&paths, r"C:\a", &[("b", FOLDER)], now);
    assert_eq!(listed(&view), ["meiga", "h", r"D:\"]);
    let open = layout(&view);
    assert_eq!(open.header().top, open.favorites_line().bottom);
    // Each one with the folder that has it, dimmer, and its star, full, which
    // always shows; and no other button.
    let pixels = draw(&mut view);
    for (place, has_parent) in [(0, true), (1, true), (2, false)] {
        let row = open.favorite_row(place);
        assert!(has(&pixels, open.name(row, true), TEXT), "{place}");
        assert_eq!(has(&pixels, open.name(row, true), DIM), has_parent);
        assert!(has(&pixels, open.tool(row, Tool::Star), FOLDER_ICON));
        assert!(!has(&pixels, open.tool(row, Tool::Enter), FILE_ICON));
    }
    assert!(has(&pixels, open.icon(open.favorite_row(0)), FOLDER_ICON));
    // A drive has its icon.
    assert!(has(&pixels, open.icon(open.favorite_row(2)), FILE_ICON));
    assert!(has(&pixels, open.favorites_line(), LINE));
    // The pointer highlights its row, and the button that goes there shows.
    let row = open.favorite_row(1);
    let at = Point::new(100, row.top + 5);
    view.moved(at, now);
    assert_eq!(damage(&mut view), [row]);
    let pixels = draw(&mut view);
    assert!(has(&pixels, row, HOVERED));
    assert!(has(&pixels, open.tool(row, Tool::Enter), FILE_ICON));
    // A press looks so, and opens a tab when the button goes up there, but
    // not out of it; the explorer stays where it was.
    view.down(Button::Left, at, now);
    assert_eq!(damage(&mut view), [row]);
    assert!(has(&draw(&mut view), row, PRESSED));
    assert!(view.is_pressed());
    view.moved(on_row(5), now);
    assert!(!has(&draw(&mut view), row, PRESSED));
    view.up(Button::Left, on_row(5), now);
    assert_eq!(view.take_action(), None);
    let count = fake.count();
    assert_eq!(click(&mut view, at, now), new_tab(r"C:\h"));
    assert_eq!(fake.count(), count);
    assert_eq!(header(&view), Some(r"C:\a"));
    assert!(view.is_open());
    // Its other button goes there.
    let enter = on_tool(&view, row, Tool::Enter);
    assert_eq!(click(&mut view, enter, now), None);
    assert_eq!(fake.last(), r"C:\h");
    // And without favourites, there is nothing above the path.
    view.set_favorites(Favorites::default());
    assert_eq!(layout(&view).header().top, AREA.top);
}

#[test]
fn the_buttons_of_the_folders_open_a_tab_there_or_press_their_star() {
    let now = Instant::now();
    let lossy = Kind {
        lossy: true,
        ..FOLDER
    };
    let entries = [
        ("b", FOLDER),
        ("c", FOLDER),
        ("x\u{fffd}", lossy),
        ("f", FILE),
    ];
    let (mut view, _) = open_with(&[r"C:\a\c"], r"C:\a", &entries, now);
    let open = layout(&view);
    let row = |place| open.row(place);
    // They show in the row that the keys are on and in the one under the
    // pointer; and the star of a favourite, always, full.
    let shows = |view: &mut ExplorerView, place: usize| {
        let pixels = draw(view);
        let shows = |tool, color| has(&pixels, open.tool(row(place), tool), color);
        (
            shows(Tool::Star, FILE_ICON),
            shows(Tool::Star, FOLDER_ICON),
            shows(Tool::Open, FILE_ICON),
        )
    };
    assert_eq!(shows(&mut view, 0), (true, false, true));
    assert_eq!(shows(&mut view, 1), (false, true, false));
    view.moved(Point::new(100, row(1).top + 5), now);
    assert_eq!(damage(&mut view), [row(1)]);
    assert_eq!(shows(&mut view, 1), (false, true, true));
    // A name that is not valid UTF-16 and a file have none: there, a click
    // selects them.
    for place in [2, 3] {
        for tool in [Tool::Star, Tool::Open] {
            view.key(&key(VK_HOME), now);
            let at = on_tool(&view, row(place), tool);
            view.moved(at, now);
            assert_eq!(shows(&mut view, place), (false, false, false));
            assert_eq!(click(&mut view, at, now), None);
            assert_eq!(view.explorer.selected(), Some(place));
        }
    }
    // The ones of a folder do what they say, without selecting it, if the
    // button goes up on the same one.
    view.key(&key(VK_HOME), now);
    let (prompt, stars) = (Tool::Open, Tool::Star);
    let at = on_tool(&view, row(1), prompt);
    assert_eq!(click(&mut view, at, now), new_tab(r"C:\a\c"));
    let beside = on_tool(&view, row(1), stars);
    view.down(Button::Left, at, now);
    view.up(Button::Left, beside, now);
    assert_eq!(view.take_action(), None);
    assert_eq!(click(&mut view, beside, now), star(r"C:\a\c"));
    let at = on_tool(&view, row(0), stars);
    assert_eq!(click(&mut view, at, now), star(r"C:\a\b"));
    assert_eq!(selected_name(&view), Some("b"));
    // Two clicks on one are not a double click, and the ones of the header
    // are for the folder of the path.
    assert_eq!(click(&mut view, at, now), star(r"C:\a\b"));
    let at = on_tool(&view, open.header(), prompt);
    assert_eq!(click(&mut view, at, now), new_tab(r"C:\a"));
    let at = on_tool(&view, open.header(), stars);
    view.moved(at, now);
    damage(&mut view);
    view.down(Button::Left, at, now);
    assert_eq!(damage(&mut view), [open.tool(open.header(), stars)]);
    view.up(Button::Left, at, now);
    assert_eq!(view.take_action(), star(r"C:\a"));
}

#[test]
fn this_pc_has_no_buttons_but_its_drives_do() {
    let now = Instant::now();
    let (mut view, _) = open_in(THIS_PC, &[(r"C:\", FOLDER)], now);
    let open = layout(&view);
    for tool in [Tool::Star, Tool::Open] {
        let square = open.tool(open.header(), tool);
        assert!(!has(&draw(&mut view), square, FILE_ICON));
        let at = on_tool(&view, open.header(), tool);
        assert_eq!(click(&mut view, at, now), None);
    }
    let at = on_tool(&view, open.row(0), Tool::Open);
    assert_eq!(click(&mut view, at, now), new_tab(r"C:\"));
    let at = on_tool(&view, open.row(0), Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\"));
}

#[test]
fn a_button_is_for_the_folder_that_it_had_when_it_went_down() {
    let now = Instant::now();
    let (mut view, fake) = open_in(r"C:\a", &[("b", FOLDER), ("c", FOLDER)], now);
    let at = on_tool(&view, layout(&view).row(1), Tool::Open);
    view.moved(at, now);
    view.down(Button::Left, at, now);
    // The entries come again, with another one before it.
    view.key(&key(VK_F5), now);
    fake.answer(&[("aa", FOLDER), ("b", FOLDER), ("c", FOLDER)]);
    assert!(view.woke());
    view.up(Button::Left, at, now);
    assert_eq!(view.take_action(), new_tab(r"C:\a\c"));
    // If the window loses the mouse, it does nothing.
    view.down(Button::Left, at, now);
    view.capture_lost();
    view.up(Button::Left, at, now);
    assert_eq!(view.take_action(), None);
}

#[test]
fn the_favourites_wait_for_the_pointer_to_leave_the_star_that_changed_them() {
    let now = Instant::now();
    let entries = [("b", FOLDER), ("c", FOLDER)];
    let (mut view, _) = open_with(&[r"C:\x"], r"C:\a", &entries, now);
    let before = layout(&view);
    let (row, rows) = (before.row(1), before.favorites());
    let at = on_tool(&view, row, Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\a\c"));
    // What the window does then. The star is full now, where it was, and
    // pressing it again would take the folder away again.
    view.set_favorites(favorites(&[r"C:\x", r"C:\a\c"]));
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(listed(&view), ["x"]);
    assert_eq!(layout(&view), before);
    let full = before.tool(row, Tool::Star);
    assert!(has(&draw(&mut view), full, FOLDER_ICON));
    view.moved(Point::new(at.x + 3, at.y + 3), now);
    assert_eq!(layout(&view), before);
    // Out of the star, the new one goes to its place, and the rest below it.
    view.moved(Point::new(100, at.y), now);
    assert_eq!(listed(&view), ["x", "c"]);
    assert_eq!(layout(&view).favorites().bottom, rows.bottom + 24);
    assert_eq!(layout(&view).row(1).top, row.top + 24);
    // The star of a favourite keeps its row too, without it: empty.
    let row = layout(&view).favorite_row(0);
    let at = on_tool(&view, row, Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\x"));
    view.set_favorites(favorites(&[r"C:\a\c"]));
    assert_eq!(listed(&view), ["x", "c"]);
    let square = layout(&view).tool(row, Tool::Star);
    assert!(!has(&draw(&mut view), square, FOLDER_ICON));
    // The pointer that leaves the window leaves it too; and so does a key.
    view.left();
    assert_eq!(listed(&view), ["c"]);
    let at = on_tool(&view, layout(&view).favorite_row(0), Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\a\c"));
    view.set_favorites(Favorites::default());
    assert_eq!(listed(&view), ["c"]);
    view.key(&key(VK_DOWN), now);
    assert_eq!(listed(&view), [""; 0]);
    assert_eq!(layout(&view).favorite_rows(), 0);
    // If the window could not write it, they stay.
    let at = on_tool(&view, layout(&view).row(0), Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\a\b"));
    view.say("config.toml did not change: because.");
    assert_eq!(note(&view), Some("config.toml did not change: because."));
    view.moved(on_row(9), now);
    assert_eq!(listed(&view), [""; 0]);
}

#[test]
fn the_favourites_of_the_file_show_at_once_also_in_an_open_panel() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &[("b", FOLDER)], now);
    view.set_favorites(favorites(&[r"C:\x", r"C:\y"]));
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(listed(&view), ["x", "y"]);
    // The same ones draw nothing.
    view.set_favorites(favorites(&[r"C:\x", r"C:\y"]));
    assert!(!view.has_damage());
    // Another one in the place of one.
    view.set_favorites(favorites(&[r"C:\x", r"C:\z"]));
    assert_eq!(damage(&mut view), [PANEL]);
    assert_eq!(listed(&view), ["x", "z"]);
    // And the ones that change while it is closed, when it opens.
    view.close();
    damage(&mut view);
    view.set_favorites(favorites(&[r"C:\w"]));
    assert!(!view.has_damage());
    view.open(r"C:\a", AREA, 96, CELL, settings(), now);
    assert_eq!(listed(&view), ["w"]);
    // A new size, and another scale, keep them.
    view.place(Rect::new(0, 40, 1200, 900), 96, CELL);
    assert_eq!(layout(&view).favorites(), Rect::new(0, 40, 387, 64));
    view.place(AREA, 144, CELL);
    assert_eq!(layout(&view).favorite_row(0).height(), 36);
}

#[test]
fn up_from_the_first_entry_goes_to_the_favourites_and_down_comes_back() {
    let now = Instant::now();
    let entries = [("b", FOLDER), ("f", FILE)];
    let (mut view, fake) = open_with(&[r"C:\x", r"C:\y"], r"C:\a", &entries, now);
    let open = layout(&view);
    let ctrl = ControlKeys::LEFT_CTRL;
    view.key(&key(VK_DOWN), now);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), None);
    damage(&mut view);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), Some("y"));
    // The rows of both are drawn again: only the one of the favourite is
    // selected now, with its two buttons.
    assert_eq!(damage(&mut view), [open.favorite_row(1), open.row(0)]);
    let pixels = draw(&mut view);
    assert!(has(&pixels, open.favorite_row(1), SELECTED));
    let enter = open.tool(open.favorite_row(1), Tool::Enter);
    assert!(has(&pixels, enter, FILE_ICON));
    assert!(!has(&pixels, open.list(), SELECTED));
    // Enter takes the shell there, and Ctrl+Enter opens a tab; Shift+Enter is
    // for the folder of the panel, as always.
    view.key(&key(VK_RETURN), now);
    assert_eq!(view.take_action(), Some(Action::GoTo(r"C:\y".to_owned())));
    view.key(&key_with(VK_RETURN, ctrl), now);
    assert_eq!(view.take_action(), new_tab(r"C:\y"));
    view.key(&key_with(VK_RETURN, ctrl | ControlKeys::SHIFT), now);
    assert_eq!(view.take_action(), new_tab(r"C:\a"));
    // ↑ stops at the first one, and ↓ goes back to the entry that was
    // selected.
    view.key(&key(VK_UP), now);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), Some("x"));
    view.key(&key(VK_DOWN), now);
    assert_eq!(chosen(&view), Some("y"));
    view.key(&key(VK_DOWN), now);
    assert_eq!((chosen(&view), selected_name(&view)), (None, Some("b")));
    assert!(has(&draw(&mut view), open.row(0), SELECTED));
    // The other keys that move the selection, a letter and a click leave them
    // too.
    for leave in [VK_NEXT, VK_PRIOR, VK_HOME, VK_END] {
        view.key(&key(VK_HOME), now);
        view.key(&key(VK_UP), now);
        assert_eq!(chosen(&view), Some("y"));
        view.key(&key(leave), now);
        assert_eq!(chosen(&view), None, "{leave:#x}");
    }
    view.key(&key(VK_HOME), now);
    view.key(&key(VK_UP), now);
    view.key(&typing('b'), now);
    assert_eq!((chosen(&view), filter(&view)), (None, Some("b")));
    view.key(&key(VK_ESCAPE), now);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), Some("y"));
    view.down(Button::Left, Point::new(100, open.row(0).top + 5), now);
    view.up(Button::Left, Point::new(100, open.row(0).top + 5), now);
    assert_eq!(chosen(&view), None);
    // → goes to the favourite, whose entries get the keys.
    view.key(&key(VK_UP), now);
    view.key(&key(VK_RIGHT), now);
    assert_eq!(fake.last(), r"C:\y");
    assert_eq!(chosen(&view), None);
    // In an empty folder, ↑ goes to them too; and while it reads one.
    fake.answer(&[]);
    assert!(view.woke());
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), Some("y"));
    view.key(&key(VK_F5), now);
    view.update(now + READING);
    view.key(&key(VK_UP), now);
    view.key(&key_with(VK_RETURN, ctrl), now);
    assert_eq!(view.take_action(), new_tab(r"C:\y"));
    // Without favourites, ↑ stays in the first entry.
    let (mut view, _) = open_in(r"C:\a", &entries, now);
    view.key(&key(VK_UP), now);
    assert_eq!((chosen(&view), selected_name(&view)), (None, Some("b")));
    assert!(!view.has_damage());
}

#[test]
fn ctrl_d_presses_the_star_of_what_ctrl_enter_opens() {
    let now = Instant::now();
    let (ctrl, shift) = (ControlKeys::LEFT_CTRL, ControlKeys::SHIFT);
    let ctrl_d = key_with(VK_D, ctrl);
    let press = |view: &mut ExplorerView, controls: ControlKeys| {
        view.key(&key_with(VK_D, controls), now);
        view.key(&released(VK_D), now);
    };
    let entries = [("b", FOLDER), ("f", FILE)];
    let (mut view, _) = open_with(&[r"C:\x", r"C:\y"], r"C:\a", &entries, now);
    view.key(&ctrl_d, now);
    assert_eq!(view.take_action(), star(r"C:\a\b"));
    // It does not write in the filter; nor press the star again while it
    // repeats, unless the window loses the focus, where it goes up.
    view.key(&ctrl_d, now);
    assert_eq!((view.take_action(), filter(&view)), (None, Some("")));
    view.focus(false, now);
    view.focus(true, now);
    press(&mut view, ctrl);
    assert_eq!(view.take_action(), star(r"C:\a\b"));
    // For a file, its folder; and with Shift, the one of the panel.
    view.key(&key(VK_DOWN), now);
    press(&mut view, ctrl);
    assert_eq!(view.take_action(), star(r"C:\a"));
    view.key(&key(VK_UP), now);
    press(&mut view, ctrl | shift);
    assert_eq!(view.take_action(), star(r"C:\a"));
    // On a favourite, it goes away at once, and the keys stay in its place:
    // on the next one, or on the last one.
    view.key(&key(VK_UP), now);
    view.key(&key(VK_UP), now);
    press(&mut view, ctrl);
    assert_eq!(view.take_action(), star(r"C:\x"));
    view.set_favorites(favorites(&[r"C:\y", r"C:\z"]));
    assert_eq!(chosen(&view), Some("y"));
    view.key(&key(VK_DOWN), now);
    view.set_favorites(favorites(&[r"C:\y"]));
    assert_eq!(chosen(&view), Some("y"));
    view.set_favorites(Favorites::default());
    assert_eq!(chosen(&view), None);
    // AltGr+D is a character, and D alone, a letter.
    press(&mut view, ctrl | ControlKeys::RIGHT_ALT);
    assert_eq!(view.take_action(), None);
    // This PC is not a folder; nor can one that a shell gave with a character
    // that no path has be a favourite.
    let (mut view, _) = open_in(THIS_PC, &[(r"C:\", FOLDER)], now);
    press(&mut view, ctrl | shift);
    assert_eq!(view.take_action(), None);
    assert_eq!(note(&view), Some(Cannot::ThisPc.text()));
    press(&mut view, ctrl);
    assert_eq!(view.take_action(), star(r"C:\"));
    let (mut view, _) = open_in("C:\\a\"b", &[], now);
    press(&mut view, ctrl | shift);
    assert_eq!(view.take_action(), None);
    assert_eq!(note(&view), Some(Cannot::Name.text()));
}

#[test]
fn the_favourites_that_do_not_fit_scroll_with_the_wheel_and_the_keys() {
    let now = Instant::now();
    let paths: Vec<String> = (0..14).map(|index| format!(r"C:\v{index}")).collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let entries = files(100);
    let (mut view, _) = open_with(&paths, r"C:\a", &borrowed(&entries), now);
    let open = layout(&view);
    // 10 rows, a third of the panel, and the thumb that says which ones show.
    assert_eq!(open.favorite_rows(), 10);
    assert_eq!(listed(&view).first(), Some(&"v0"));
    let thumb = |view: &mut ExplorerView| {
        let pixels = draw(view);
        let strip = open.favorites_strip();
        (strip.top..strip.bottom)
            .filter(|&y| {
                has(
                    &pixels,
                    Rect {
                        top: y,
                        bottom: y + 1,
                        ..strip
                    },
                    UI.thumb,
                )
            })
            .collect::<Vec<_>>()
    };
    let top = thumb(&mut view);
    assert!(!top.is_empty());
    // The wheel on them does not scroll the entries, nor the other way round.
    let on_them = Point::new(100, open.favorite_row(0).top + 5);
    view.moved(on_them, now);
    damage(&mut view);
    view.wheel(on_them, -120, false);
    assert_eq!(listed(&view).first(), Some(&"v3"));
    assert_eq!(view.scroll.top(), 0);
    let strip = open.favorites_strip();
    let changed = damage(&mut view);
    assert!(changed.contains(&open.favorites()));
    assert!(
        changed
            .iter()
            .all(|&area| open.favorites().contains(area) || strip.contains(area))
    );
    assert!(thumb(&mut view)[0] > top[0]);
    // The pointer highlights the one that came under it, which a click opens.
    let hovered = view.open.as_ref().and_then(|open| open.hovered);
    assert_eq!(hovered, Some(Part::Favorite(3)));
    assert_eq!(click(&mut view, on_them, now), new_tab(r"C:\v3"));
    view.wheel(on_them, -1200, false);
    assert_eq!(listed(&view).first(), Some(&"v4"));
    view.wheel(Point::new(100, open.row(3).top), -120, false);
    assert_eq!((listed(&view)[0], view.scroll.top()), ("v4", 3));
    // The keys bring the one that they are on into view.
    view.wheel(on_them, 1200, false);
    view.key(&key(VK_HOME), now);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), Some("v13"));
    assert_eq!(listed(&view).last(), Some(&"v13"));
    // ↓ brings back the selected entry too, if the wheel took it out of view.
    view.wheel(Point::new(100, open.row(3).top), -120, false);
    view.key(&key(VK_DOWN), now);
    assert_eq!((chosen(&view), view.scroll.top()), (None, 0));
    view.key(&key(VK_UP), now);
    for _ in 0..10 {
        view.key(&key(VK_UP), now);
    }
    assert_eq!(listed(&view).first(), Some(&"v3"));
    // With fewer, they all show from the first one.
    view.set_favorites(favorites(&paths[..10]));
    assert_eq!(listed(&view).first(), Some(&"v0"));
    assert!(thumb(&mut view).is_empty());
    // In a panel without room for any, the keys do not go to them.
    view.place(Rect::new(0, 32, 1200, 130), 96, CELL);
    assert_eq!(layout(&view).favorite_rows(), 0);
    view.key(&key(VK_HOME), now);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), None);
}

#[test]
fn a_tooltip_says_what_each_button_does_and_its_keys() {
    let now = Instant::now();
    let (mut view, _) = open_with(&[r"C:\a\c"], r"C:\a", &[("b", FOLDER), ("c", FOLDER)], now);
    let open = layout(&view);
    let mut tip_at = |at: Point| {
        view.moved(at, now);
        assert!(view.wants_frame());
        // It waits for the pause of the pointer.
        assert_eq!(view.update(now), Some(now + HOVER));
        assert_eq!(view.tip.shown(), None);
        damage(&mut view);
        view.update(now + HOVER);
        let shown = view
            .tip
            .shown()
            .map(|(text, layout)| (text.to_owned(), layout.tip()));
        let (text, tip) = shown.expect("a tooltip");
        // Inside the window, below its button or its favourite, and drawn.
        assert!(AREA.contains(tip) && tip.top > at.y);
        assert_eq!(tip.left, at.x - 2);
        assert_eq!(damage(&mut view), [tip]);
        view.left();
        assert_eq!(view.tip.shown(), None);
        text
    };
    let (header, favorite) = (open.header(), open.favorite_row(0));
    let on = |row: Rect, tool: Tool| {
        let square = open.tool(row, tool);
        Point::new(square.left + 2, square.top + 2)
    };
    for (at, text) in [
        (on(header, Tool::Open), "New tab here (Ctrl+Shift+Enter)"),
        (on(header, Tool::Star), "Add to favourites (Ctrl+Shift+D)"),
        (on(open.row(0), Tool::Open), "New tab here (Ctrl+Enter)"),
        (on(open.row(0), Tool::Star), "Add to favourites (Ctrl+D)"),
        (
            on(open.row(1), Tool::Star),
            "Remove from favourites (Ctrl+D)",
        ),
        (on(favorite, Tool::Star), "Remove from favourites (Ctrl+D)"),
        (on(favorite, Tool::Enter), "Show it here (Right)"),
        (Point::new(32, favorite.top + 3), r"New tab in C:\a\c"),
    ] {
        assert_eq!(tip_at(at), text);
    }
    assert_eq!(
        tools::tip(Part::HeaderTool(Tool::Star), true),
        Some("Remove from favourites (Ctrl+Shift+D)")
    );
    // The one that shows says what there is under the pointer now.
    view.moved(Point::new(32, favorite.top + 3), now);
    view.update(now);
    view.update(now + HOVER);
    view.set_favorites(favorites(&[r"C:\z"]));
    view.update(now + HOVER);
    let shown = view.tip.shown().map(|(text, _)| text);
    assert_eq!(shown, Some(r"New tab in C:\z"));
    // Nothing else has one, as an entry; and it goes with a click, a key and
    // the panel.
    view.moved(Point::new(50, open.row(0).top + 3), now);
    assert_eq!(view.update(now), None);
    for leave in 0..3 {
        view.moved(on(header, Tool::Star), now);
        view.update(now);
        view.update(now + HOVER);
        assert!(view.tip.shown().is_some());
        match leave {
            0 => view.down(Button::Left, on(header, Tool::Star), now),
            1 => {
                view.key(&key(VK_DOWN), now);
            }
            _ => {
                view.close();
            }
        }
        assert_eq!(view.tip.shown(), None, "{leave}");
        view.capture_lost();
        view.left();
    }
}

#[test]
fn the_name_of_a_folder_ends_before_its_buttons() {
    let now = Instant::now();
    let long = "x".repeat(80);
    let (mut view, _) = open_in(r"C:\a", &[("b", FOLDER), (&long, FOLDER)], now);
    let open = layout(&view);
    let row = open.row(1);
    // The first column of pixels without text on its right.
    let end = |view: &mut ExplorerView| {
        let pixels = draw(view);
        (row.left..row.right).rev().find(|&x| {
            has(
                &pixels,
                Rect {
                    left: x,
                    right: x + 1,
                    ..row
                },
                TEXT,
            )
        })
    };
    assert!(end(&mut view) > Some(open.name(row, true).right));
    view.moved(Point::new(100, row.top + 5), now);
    let end = end(&mut view);
    assert!(end < Some(open.name(row, true).right), "{end:?}");
    assert!(end > Some(open.name(row, true).right - 20), "{end:?}");
}

/// `count` folders, from `d0`.
fn folders(count: usize) -> Vec<(String, Kind)> {
    (0..count)
        .map(|index| (format!("d{index}"), FOLDER))
        .collect()
}

#[test]
fn a_star_and_a_note_leave_the_entries_where_the_wheel_left_them() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &borrowed(&folders(100)), now);
    // The selected one, the first, out of view.
    view.wheel(on_row(3), -1200, false);
    assert_eq!(view.scroll.top(), 30);
    let at = on_tool(&view, layout(&view).row(5), Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\a\d35"));
    view.say("config.toml did not change: because.");
    assert_eq!(view.scroll.top(), 30);
    assert_eq!(click(&mut view, at, now), star(r"C:\a\d35"));
    view.set_favorites(favorites(&[r"C:\a\d35"]));
    view.moved(on_row(9), now);
    assert_eq!(listed(&view), ["d35"]);
    assert_eq!(view.scroll.top(), 30);
    // One in the last row stays in view.
    let (mut view, _) = open_in(r"C:\a", &borrowed(&folders(100)), now);
    for _ in 1..layout(&view).rows() {
        view.key(&key(VK_DOWN), now);
    }
    assert_eq!(view.scroll.top(), 0);
    view.set_favorites(favorites(&[r"C:\x"]));
    assert_eq!(view.scroll.top(), 1);
}

#[test]
fn a_click_on_the_button_of_a_row_counts_also_if_it_takes_a_note_away() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &borrowed(&folders(100)), now);
    view.key(&key(VK_END), now);
    view.cannot(Cannot::Running);
    // Without the note, the last row goes lower.
    let open = layout(&view);
    let last = open.row(open.rows() - 1);
    let at = on_tool(&view, last, Tool::Open);
    assert_eq!(click(&mut view, at, now), new_tab(r"C:\a\d99"));
    assert_eq!(note(&view), None);
    assert!(layout(&view).row(99 - view.scroll.top()).top > last.top);
}

#[test]
fn the_keys_stay_on_their_favourite_when_the_others_or_the_panel_change() {
    let now = Instant::now();
    let paths: Vec<String> = (0..10).map(|index| format!(r"C:\v{index}")).collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let (mut view, _) = open_with(&paths, r"C:\a", &[("b", FOLDER)], now);
    view.key(&key(VK_UP), now);
    view.key(&key(VK_UP), now);
    assert_eq!(chosen(&view), Some("v8"));
    // The star of another one takes it away: the next key is for the same.
    let at = on_tool(&view, layout(&view).favorite_row(0), Tool::Star);
    assert_eq!(click(&mut view, at, now), star(r"C:\v0"));
    view.set_favorites(favorites(&paths[1..]));
    view.key(&key(VK_RETURN), now);
    assert_eq!(view.take_action(), Some(Action::GoTo(r"C:\v8".to_owned())));
    // In a lower panel, it is in view; and in a higher one, all of them.
    view.place(Rect::new(0, 32, 1200, 400), 96, CELL);
    assert_eq!(listed(&view), ["v5", "v6", "v7", "v8"]);
    view.place(AREA, 96, CELL);
    assert_eq!(listed(&view).first(), Some(&"v1"));
    assert_eq!(chosen(&view), Some("v8"));
    // Without room for any, the keys go to the entries.
    view.place(Rect::new(0, 32, 1200, 130), 96, CELL);
    view.key(&key_with(VK_RETURN, ControlKeys::LEFT_CTRL), now);
    assert_eq!(view.take_action(), new_tab(r"C:\a\b"));
}

#[test]
fn the_click_that_gives_the_focus_finds_the_favourites_where_they_were() {
    let now = Instant::now();
    let (mut view, _) = open_in(r"C:\a", &[("b", FOLDER), ("c", FOLDER)], now);
    let at = on_tool(&view, layout(&view).row(1), Tool::Open);
    view.moved(at, now);
    // What the window does then, if the file changed while it was in another
    // one: the click comes next.
    view.hold();
    view.set_favorites(favorites(&[r"C:\x"]));
    assert_eq!(click(&mut view, at, now), new_tab(r"C:\a\c"));
    view.moved(on_row(9), now);
    assert_eq!(listed(&view), ["x"]);
}

#[test]
fn the_pointer_is_on_a_button_once_a_folder_comes_under_it() {
    let now = Instant::now();
    let hovered = |view: &ExplorerView| view.open.as_ref().and_then(|open| open.hovered);
    let hidden = Kind {
        hidden: true,
        ..FOLDER
    };
    let button = Some(Part::EntryTool(0, Tool::Open));
    let (mut view, _) = open_in(r"C:\a", &[("b", hidden), ("f", FILE)], now);
    let at = on_tool(&view, layout(&view).row(0), Tool::Open);
    view.moved(at, now);
    assert_eq!(hovered(&view), Some(Part::Entry(0)));
    view.key(&key_with(VK_H, ControlKeys::LEFT_CTRL), now);
    assert_eq!(hovered(&view), button);
    // And with the next letter of the filter.
    let (mut view, _) = open_in(r"C:\a", &[("b1", FILE), ("b2", FOLDER)], now);
    type_in(&mut view, "b", now);
    let at = on_tool(&view, layout(&view).row(0), Tool::Open);
    view.moved(at, now);
    assert_eq!(hovered(&view), Some(Part::Entry(0)));
    type_in(&mut view, "2", now);
    assert_eq!(hovered(&view), button);
}
