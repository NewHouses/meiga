use std::time::Duration;

use meiga_core::config;
use meiga_core::config::edit::apply;
use meiga_core::environment::Environment;
use meiga_core::input::ControlKeys;
use meiga_core::language::{self, Language};
use meiga_core::profile::{Folder, Profile};
use meiga_render::pixel;

use super::*;

/// The colours of the default theme, with which the tests draw.
const UI: Ui = theme::DEFAULT.ui;
/// The cell of the font of the window, about as wide and high as it is.
const CELL: Size = Size::new(7, 16);
/// Where the page is in the tests: below a bar.
const AREA: Rect = Rect::new(0, 32, 1200, 832);
/// The same, in a window half as high: the shortcuts take some pages.
const LOW: Rect = Rect::new(0, 32, 1200, 432);

const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const CTRL: ControlKeys = ControlKeys::LEFT_CTRL;
const SHIFT: ControlKeys = ControlKeys::SHIFT;

/// The settings with a file with this text, in a computer with three
/// profiles.
fn settings(text: &str) -> Now {
    let (config, problems) = config::parse(text.as_bytes()).unwrap();
    assert_eq!(problems, [], "{text}");
    let found = ["PowerShell", "Command Prompt", "Ubuntu"].map(|name| Profile {
        name: name.to_owned(),
        command: "cmd.exe".to_owned(),
        folder: Folder::Home,
    });
    let (profiles, problems) = Profiles::merge(found.to_vec(), &config, &Environment::default());
    assert_eq!(problems, []);
    Now {
        config,
        profiles,
        font: "Cascadia Mono".to_owned(),
    }
}

/// `key` going down with these other keys, as Windows gives it.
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

/// The point in the middle of `room`.
fn middle(room: Rect) -> Point {
    Point::new(
        i32::midpoint(room.left, room.right),
        i32::midpoint(room.top, room.bottom),
    )
}

/// The page, and the file that it changes, as the window keeps them.
struct Page {
    view: SettingsView,
    file: String,
    now: Instant,
    /// The [`font`] of all that it draws.
    font: Option<Font>,
}

impl Page {
    /// The page over [`AREA`], at 100 %, with `section` and with `file`, once
    /// it was drawn.
    fn new(section: Section, file: &str) -> Self {
        Self::over(AREA, section, file)
    }

    /// The same, but over `area`.
    fn over(area: Rect, section: Section, file: &str) -> Self {
        let mut page = Self {
            view: SettingsView::new(),
            file: file.to_owned(),
            now: Instant::now(),
            font: None,
        };
        page.view.section = section;
        page.view.open(settings(file), area, 96, CELL);
        page.damage();
        page
    }

    fn open(&self) -> &Open {
        self.view.open.as_ref().unwrap()
    }

    fn layout(&self) -> &Layout {
        &self.open().layout
    }

    /// What changed since the last frame, which draws it.
    fn damage(&mut self) -> Vec<Rect> {
        let mut areas = Vec::new();
        self.view.take_damage(&mut |area| areas.push(area));
        areas
    }

    /// The index of the row called `label`.
    fn row(&self, label: &str) -> usize {
        let mut rows = self.open().rows.iter();
        rows.position(|row| row.label == label).unwrap()
    }

    /// Where `item` of the row called `label` is.
    fn room(&self, label: &str, item: Item) -> Rect {
        self.layout().item(self.row(label), item).unwrap()
    }

    fn at(&self, label: &str, item: Item) -> Point {
        middle(self.room(label, item))
    }

    /// Does what the page asks for, as the window does: it changes the file,
    /// and tells the page what there is then. Returns whether it asked for a
    /// change.
    fn answer(&mut self, asked: Option<Asked>) -> bool {
        let Some(asked) = asked else {
            return false;
        };
        let Asked::Change(edits) = asked else {
            panic!("{asked:?}");
        };
        let file = apply(self.file.as_bytes(), &edits).unwrap();
        self.file = String::from_utf8(file).unwrap();
        self.view.refresh(settings(&self.file));
        true
    }

    /// The left button goes down and up at `at`. Returns whether the file
    /// changed.
    fn click(&mut self, at: Point) -> bool {
        self.view.moved(at, self.now);
        self.view.down(Button::Left, at, self.now);
        let asked = self.view.up(Button::Left, at);
        assert!(!self.view.is_pressed());
        self.answer(asked)
    }

    /// `event`, of a key that was up. Returns whether the file changed.
    fn key(&mut self, event: &KeyEvent) -> bool {
        let asked = self.view.key(event, false);
        self.answer(asked)
    }

    fn press(&mut self, vk: u16) -> bool {
        self.key(&key(vk))
    }

    /// `vk` stays down, and Windows repeats it. Returns whether the file
    /// changed.
    fn hold(&mut self, vk: u16) -> bool {
        let asked = self.view.key(&key(vk), true);
        self.answer(asked)
    }

    /// The part where the keyboard is, and whether it shows.
    fn focus(&self) -> (Part, bool) {
        (self.open().focus, self.open().keyboard)
    }

    /// The keyboard goes, with its keys, to `item` of the row called `label`.
    fn go_to(&mut self, label: &str, item: Item) {
        let part = Part::Item(self.row(label), item);
        for _ in 0..500 {
            if self.focus().0 == part {
                return;
            }
            self.press(VK_TAB);
        }
        panic!("the keyboard does not stop at {part:?}");
    }

    /// The shortcuts that the row called `label` shows.
    fn chords(&self, label: &str) -> Vec<String> {
        match &self.open().rows[self.row(label)].control {
            Control::Keys { chords, .. } => chords.iter().map(Chord::to_string).collect(),
            other => panic!("{other:?}"),
        }
    }

    /// Where the value at `index` of the list of the row called `label` is,
    /// while it is open: below its box.
    fn value(&self, label: &str, index: i32) -> Point {
        let room = self.room(label, Item::List);
        Point::new(middle(room).x, room.bottom + 5 + 14 + 32 * index)
    }

    /// The pixels of a window as wide and as high as [`AREA`] needs, with the
    /// page.
    fn draw(&mut self) -> Vec<u32> {
        self.draw_in(Rect::new(0, 0, AREA.right, AREA.bottom))
    }

    /// The same, but only `clip` is drawn.
    fn draw_in(&mut self, clip: Rect) -> Vec<u32> {
        let font = self.font.get_or_insert_with(font);
        drawn(|canvas| self.view.draw(&mut canvas.clipped(clip), font))
    }
}

/// A font with which to draw. What a test compares has to be drawn with only
/// one: the fonts of the computer can change meanwhile, as other tests ask
/// Windows for the new ones, and another font could be of another family.
fn font() -> Font {
    let fonts = FontSystem::new().unwrap();
    Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap()
}

/// The pixels of a window as wide and as high as [`AREA`] needs, once `draw`
/// drew in it.
fn drawn(draw: impl FnOnce(&mut Canvas<'_>)) -> Vec<u32> {
    let size = Size::new(AREA.right as u32, AREA.bottom as u32);
    let mut pixels = vec![0; (size.width * size.height) as usize];
    draw(&mut Canvas::new(&mut pixels, size, size.width as usize).unwrap());
    pixels
}

/// The pixel at `at`.
fn color_at(pixels: &[u32], at: Point) -> u32 {
    pixels[(at.y * AREA.right + at.x) as usize]
}

/// Whether some pixel of `area` is `color`.
fn has(pixels: &[u32], area: Rect, color: Rgb) -> bool {
    (area.top..area.bottom).any(|y| {
        (area.left..area.right).any(|x| color_at(pixels, Point::new(x, y)) == pixel(color))
    })
}

/// Checks that `pixels` and `expected` have the same in `area`, but in
/// `hole`.
fn assert_same(pixels: &[u32], expected: &[u32], area: Rect, hole: Rect) {
    for y in area.top..area.bottom {
        for x in area.left..area.right {
            let at = Point::new(x, y);
            if !hole.contains_point(at) {
                assert_eq!(color_at(pixels, at), color_at(expected, at), "{at:?}");
            }
        }
    }
}

#[test]
fn it_opens_over_the_terminal_and_escape_closes_it() {
    let mut view = SettingsView::new();
    let mut damage = Vec::new();
    assert!(!view.is_open() && !view.covers(AREA) && !view.has_damage());
    view.open(settings(""), AREA, 96, CELL);
    assert!(view.is_open() && view.covers(AREA) && view.has_damage());
    assert!(!view.covers(Rect { top: 31, ..AREA }));
    view.take_damage(&mut |area| damage.push(area));
    assert_eq!(damage, [AREA]);
    assert!(!view.has_damage());
    assert_eq!(view.key(&key(VK_ESCAPE), false), None);
    assert!(!view.is_open() && !view.covers(AREA));
    // The terminal shows again there.
    damage.clear();
    view.take_damage(&mut |area| damage.push(area));
    assert_eq!(damage, [AREA]);
    assert!(!view.close());
    assert!(!view.has_damage());
}

#[test]
fn a_closed_page_takes_nothing() {
    let mut view = SettingsView::new();
    let (at, now) = (Point::new(100, 100), Instant::now());
    assert_eq!(view.key(&key(VK_DOWN), false), None);
    assert!(!view.moved(at, now));
    view.down(Button::Left, at, now);
    assert!(!view.is_pressed());
    assert_eq!(view.up(Button::Left, at), None);
    view.wheel(at, 120, false, now);
    view.left();
    view.capture_lost();
    view.blur();
    view.say("Something.".to_owned());
    view.place(AREA, 96, CELL);
    view.refresh(settings(""));
    assert_eq!(view.update(now), None);
    assert!(!view.is_open() && !view.is_waiting() && !view.has_damage());
}

#[test]
fn a_click_on_a_section_shows_it_from_its_first_row() {
    let mut page = Page::new(Section::Shortcuts, "");
    page.press(VK_END);
    assert!(page.layout().offset() > 0);
    let terminal = middle(page.layout().section(Section::Terminal));
    page.damage();
    assert!(!page.click(terminal));
    assert_eq!(page.view.section, Section::Terminal);
    assert_eq!(page.layout().offset(), 0);
    assert_eq!(page.open().rows[0].label, "Default profile");
    assert_eq!(page.focus(), (Part::Section(Section::Terminal), false));
    assert!(page.damage().contains(&AREA));
    // The page opens there the next time.
    page.view.close();
    page.view.open(settings(""), AREA, 96, CELL);
    assert_eq!(page.open().rows[0].label, "Default profile");
    // On the one that shows, a click changes nothing but its background.
    page.damage();
    page.click(terminal);
    let layout = page.layout();
    let highlight = layout.highlight(layout.section(Section::Terminal));
    assert!(page.damage().iter().all(|area| highlight.contains(*area)));
}

#[test]
fn what_is_under_the_pointer_lights_up_and_only_it_is_drawn_again() {
    let mut page = Page::new(Section::Terminal, "");
    let now = page.now;
    let switch = page.room("Restore the tabs when meiga starts", Item::Switch);
    let section = page.layout().section(Section::Shortcuts);
    let highlight = page.layout().highlight(section);
    // With its first move, the window has to follow the pointer.
    assert!(page.view.moved(middle(switch), now));
    assert_eq!(page.damage(), [switch]);
    assert!(!page.view.moved(Point::new(switch.left, switch.top), now));
    assert!(!page.view.has_damage());
    assert!(!page.view.moved(middle(section), now));
    assert_eq!(page.damage(), [switch, highlight]);
    // Nothing lights up on the page itself, nor out of it.
    for at in [Point::new(600, 700), Point::new(600, 20)] {
        page.view.moved(middle(section), now);
        page.damage();
        page.view.moved(at, now);
        assert_eq!(page.damage(), [highlight], "{at:?}");
        assert_eq!(page.open().hovered, None);
    }
    page.view.moved(middle(section), now);
    page.damage();
    page.view.left();
    assert_eq!(page.damage(), [highlight]);
    page.view.left();
    assert!(!page.view.has_damage());
    assert!(page.view.moved(middle(section), now));
    // While a part is pressed, no other one lights up.
    page.view.down(Button::Left, middle(section), now);
    page.damage();
    page.view.moved(middle(switch), now);
    assert_eq!(page.damage(), [highlight]);
    page.view.up(Button::Left, middle(switch));
    assert_eq!(page.open().hovered, Some(Part::Item(1, Item::Switch)));
}

#[test]
fn a_click_goes_down_and_up_on_the_same_part() {
    let mut page = Page::new(Section::Terminal, "");
    let now = page.now;
    let switch = page.at("Restore the tabs when meiga starts", Item::Switch);
    let other = page.at("Shell integration", Item::Switch);
    page.view.down(Button::Left, switch, now);
    assert!(page.view.is_pressed());
    assert_eq!(page.view.up(Button::Left, other), None);
    assert!(!page.view.is_pressed());
    assert_eq!(page.view.up(Button::Left, switch), None);
    // The other buttons do nothing.
    for button in [Button::Right, Button::Middle] {
        page.view.down(button, switch, now);
        assert!(!page.view.is_pressed());
        assert_eq!(page.view.up(button, switch), None);
    }
    assert!(page.click(switch));
    assert_eq!(page.file, "session = false\n");
    assert!(page.click(switch));
    assert_eq!(page.file, "session = true\n");
    // The window lost the mouse in the middle of a click.
    page.view.down(Button::Left, switch, now);
    page.damage();
    page.view.capture_lost();
    assert!(!page.view.is_pressed());
    let room = page.room("Restore the tabs when meiga starts", Item::Switch);
    assert!(page.damage().contains(&room));
    assert_eq!(page.view.up(Button::Left, switch), None);
    // The item of the file asks the window to open it, also with a key.
    let file = middle(page.layout().file());
    page.view.down(Button::Left, file, now);
    assert_eq!(page.view.up(Button::Left, file), Some(Asked::OpenFile));
    assert_eq!(page.view.key(&key(VK_SPACE), false), Some(Asked::OpenFile));
    assert_eq!(page.view.key(&key(VK_RETURN), true), None);
}

#[test]
fn the_buttons_and_the_arrows_change_a_number_up_to_its_ends() {
    let mut page = Page::new(Section::Appearance, "[appearance]\nsize = 71\n");
    let less = page.at("Font size", Item::Less);
    let more = page.at("Font size", Item::More);
    assert!(page.click(more));
    assert_eq!(page.file, "[appearance]\nsize = 72\n");
    assert!(!page.click(more));
    assert!(page.click(less));
    assert_eq!(page.file, "[appearance]\nsize = 71\n");
    // The arrows, from where the click left the keyboard; also while they
    // are down.
    let row = page.row("Font size");
    assert_eq!(page.focus(), (Part::Item(row, Item::Less), false));
    assert!(page.press(VK_LEFT));
    assert_eq!(page.focus(), (Part::Item(row, Item::Less), true));
    assert!(page.hold(VK_LEFT));
    assert_eq!(page.file, "[appearance]\nsize = 69\n");
    assert!(page.press(VK_RIGHT));
    assert_eq!(page.file, "[appearance]\nsize = 70\n");
    assert!(!page.press(VK_RETURN));
    assert!(!page.press(VK_DELETE));
}

#[test]
fn the_list_of_a_setting_has_its_values_and_a_click_outside_only_closes_it() {
    let mut page = Page::new(Section::Terminal, "");
    let list = page.at("Default profile", Item::List);
    assert!(!page.click(list));
    assert!(page.view.list.is_open());
    let choices = page.open().choices.iter();
    let labels: Vec<_> = choices.map(|choice| &choice.label).collect();
    assert_eq!(labels, ["PowerShell", "Command Prompt", "Ubuntu"]);
    let section = middle(page.layout().section(Section::Shortcuts));
    page.view.moved(section, page.now);
    assert_ne!(page.open().hovered, Some(Part::Section(Section::Shortcuts)));
    assert!(!page.click(section));
    assert!(!page.view.list.is_open());
    assert_eq!(page.view.section, Section::Terminal);
    // Once it is closed, what is under the pointer lights up.
    assert_eq!(page.open().hovered, Some(Part::Section(Section::Shortcuts)));
    // Its second value; and the one that it has, which changes nothing.
    for changes in [true, false] {
        page.click(list);
        let value = page.value("Default profile", 1);
        assert_eq!(page.click(value), changes);
        assert!(!page.view.list.is_open());
        assert_eq!(page.file, "default_profile = \"Command Prompt\"\n");
    }
}

#[test]
fn the_keyboard_opens_a_list_moves_in_it_and_escape_closes_only_it() {
    let mut page = Page::new(Section::Terminal, "max_fps = 30\n");
    page.go_to("Frames per second", Item::List);
    assert!(!page.press(VK_RETURN));
    assert!(page.view.list.is_open());
    // While Enter stays down, it does not choose; nor does Esc close.
    assert!(!page.hold(VK_RETURN) && !page.hold(VK_SPACE) && !page.hold(VK_ESCAPE));
    assert!(page.view.list.is_open());
    page.press(VK_ESCAPE);
    assert!(!page.view.list.is_open() && page.view.is_open());
    // It opens where its value is, and the arrows move also while they are
    // down.
    page.press(VK_SPACE);
    page.press(VK_DOWN);
    assert!(page.press(VK_RETURN));
    assert_eq!(page.file, "max_fps = 60\n");
    page.press(VK_RETURN);
    page.press(VK_UP);
    page.hold(VK_UP);
    assert!(page.press(VK_RETURN));
    assert_eq!(page.file, "max_fps = \"auto\"\n");
    assert!(!page.view.list.is_open());
    let row = page.row("Frames per second");
    assert_eq!(page.focus(), (Part::Item(row, Item::List), true));
}

#[test]
fn the_list_of_the_fonts_has_the_ones_of_the_computer() {
    let (fonts, default) = installed_fonts();
    assert!(FONT_FAMILIES.contains(&default), "{default}");
    assert!(fonts.iter().any(|font| font == default));
    let mut page = Page::new(Section::Appearance, "");
    page.go_to("Font", Item::List);
    page.press(VK_RETURN);
    let choices = page.open().choices.iter();
    let labels: Vec<_> = choices.map(|choice| choice.label.clone()).collect();
    assert_eq!(labels.len(), fonts.len());
    assert!(labels.contains(&format!("{default} (default)")));
    // Every other one is written with its name.
    let other = fonts.iter().find(|font| *font != default).unwrap();
    let index = labels.iter().position(|label| label == other).unwrap();
    page.press(VK_HOME);
    for _ in 0..index {
        page.press(VK_DOWN);
    }
    assert!(page.press(VK_RETURN));
    assert_eq!(page.file, format!("[appearance]\nfont = \"{other}\"\n"));
}

#[test]
fn a_click_on_a_theme_or_the_arrows_take_it() {
    let mut page = Page::new(Section::Appearance, "");
    let second = page.at("Dark theme", Item::Card(1));
    assert!(page.click(second));
    assert_eq!(page.file, "[appearance]\ntheme = \"noite\"\n");
    assert!(!page.click(second));
    // The arrows go from one to the next and stop at the ends.
    let row = page.row("Dark theme");
    let card = |index| (Part::Item(row, Item::Card(index)), true);
    assert!(page.press(VK_LEFT));
    assert_eq!(page.file, "[appearance]\ntheme = \"fraga\"\n");
    assert_eq!(page.focus(), card(0));
    assert!(!page.press(VK_LEFT));
    assert_eq!(page.focus(), card(0));
    assert!(page.press(VK_RIGHT) && page.hold(VK_RIGHT) && page.press(VK_RIGHT));
    assert_eq!(page.file, "[appearance]\ntheme = \"lousa\"\n");
    assert!(!page.press(VK_RIGHT));
    assert_eq!(page.focus(), card(3));
    assert!(!page.press(VK_RETURN) && !page.press(VK_SPACE));
}

#[test]
fn the_light_themes_and_the_mode_go_apart_from_the_dark_ones() {
    let paper = "[[themes]]\nname = \"Paper\"\nbackground = \"#fafafa\"\nforeground = \"#222\"\n";
    let mut page = Page::new(Section::Appearance, paper);
    let second = page.at("Light theme", Item::Card(1));
    assert!(page.click(second));
    assert!(page.press(VK_LEFT) && page.press(VK_RIGHT) && !page.press(VK_RIGHT));
    let (own, look) = page.file.split_at(paper.len());
    assert_eq!(own, paper);
    assert_eq!(look.trim_start(), "[appearance]\nlight_theme = \"Paper\"\n");

    let mut page = Page::new(Section::Appearance, "");
    for (index, mode) in ["light", "system", "dark"].into_iter().enumerate() {
        let list = page.at("Mode", Item::List);
        assert!(!page.click(list));
        let value = page.value("Mode", (index as i32 + 1) % 3);
        assert!(page.click(value));
        assert_eq!(page.file, format!("[appearance]\nmode = \"{mode}\"\n"));
    }
}

#[test]
fn the_page_changes_to_the_language_that_it_takes() {
    language::with(Language::English, || {
        let mut page = Page::new(Section::Appearance, "");
        let list = page.at("Language", Item::List);
        page.click(list);
        let galician = page.value("Language", 1);
        assert!(page.click(galician));
        assert_eq!(page.file, "language = \"galician\"\n");
        // The window changes the language before the page takes the file.
        language::set(settings(&page.file).config.language);
        page.view.refresh(settings(&page.file));
        let rows = &page.open().rows;
        assert_eq!(
            [0, 1, 2].map(|row: usize| rows[row].label.as_str()),
            ["Idioma", "Modo", "Tema escuro"]
        );
        // And back, with the same names of the languages.
        let list = page.at("Idioma", Item::List);
        page.click(list);
        let english = page.value("Idioma", 0);
        assert!(page.click(english));
        assert_eq!(page.file, "language = \"english\"\n");
    });
}

#[test]
fn a_shortcut_waits_for_its_keys_and_takes_them() {
    let mut page = Page::new(Section::Shortcuts, "");
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+T"]);
    let chord = page.at("New tab", Item::Chord(0));
    page.damage();
    assert!(!page.click(chord));
    assert!(page.view.is_waiting());
    assert!(page.damage().contains(&AREA));
    // The keys that go with others are not enough.
    assert!(!page.key(&key_with(VK_CONTROL, CTRL)));
    assert!(!page.key(&key_with(VK_SHIFT, CTRL | SHIFT)));
    assert!(page.view.is_waiting() && page.open().status.is_empty());
    let keys = key_with(u16::from(b'Y'), CTRL | SHIFT);
    assert!(page.key(&keys));
    assert!(!page.view.is_waiting());
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+Y"]);
    assert_eq!(
        page.file,
        "[shortcuts]\n\"ctrl+shift+t\" = \"none\"\n\"ctrl+shift+y\" = \"new_tab\"\n"
    );
    // Another one, with +.
    let add = page.at("New tab", Item::Add);
    page.click(add);
    assert_eq!(page.open().waiting, Some((page.row("New tab"), Item::Add)));
    assert!(page.key(&key(0x78)));
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+Y", "F9"]);
    // The keys that it has already change nothing, and say nothing.
    let chord = page.at("New tab", Item::Chord(0));
    page.click(chord);
    assert!(!page.key(&keys));
    assert!(!page.view.is_waiting() && page.open().status.is_empty());
}

#[test]
fn a_shortcut_taken_from_another_action_says_so_until_something_else_changes() {
    let mut page = Page::new(Section::Shortcuts, "");
    let chord = page.at("New tab", Item::Chord(0));
    page.click(chord);
    assert!(page.key(&key_with(u16::from(b'W'), CTRL | SHIFT)));
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+W"]);
    let status = "Ctrl+Shift+W was for \u{201c}Close tab\u{201d}.";
    assert_eq!(page.open().status, status);
    let now = settings(&page.file);
    page.view.refresh(now);
    page.press(VK_DOWN);
    assert_eq!(page.open().status, status);
    // Another shortcut waits.
    page.go_to("New tab", Item::Add);
    page.press(VK_RETURN);
    assert!(page.view.is_waiting() && page.open().status.is_empty());
}

#[test]
fn the_keys_that_cannot_be_a_shortcut_say_why_and_it_waits_for_others() {
    let mut page = Page::new(Section::Shortcuts, "");
    page.go_to("New tab", Item::Chord(0));
    page.press(VK_RETURN);
    // Enter is still down.
    assert!(!page.hold(VK_RETURN));
    assert!(page.view.is_waiting() && page.open().status.is_empty());
    assert!(!page.press(u16::from(b'A')));
    let needed = "The programs need that key: press it with Ctrl or Alt.";
    assert_eq!(page.open().status, needed);
    assert!(page.view.is_waiting());
    // The keys of the page do nothing else meanwhile.
    let offset = page.layout().offset();
    let focus = page.focus();
    for vk in [VK_TAB, VK_DOWN, VK_NEXT, VK_END, VK_DELETE, VK_RETURN] {
        assert!(!page.press(vk));
    }
    assert_eq!((page.layout().offset(), page.focus()), (offset, focus));
    assert!(page.view.is_waiting());
    // Esc leaves the shortcut as it was, and closes nothing.
    assert!(!page.press(VK_ESCAPE));
    assert!(!page.view.is_waiting() && page.view.is_open());
    assert!(page.open().status.is_empty());
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+T"]);
    assert!(!page.hold(VK_ESCAPE));
    assert!(page.view.is_open());
    // With other keys it can be one.
    page.press(VK_RETURN);
    assert!(page.key(&key_with(VK_ESCAPE, CTRL | SHIFT)));
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+Esc"]);
}

#[test]
fn the_key_of_a_new_shortcut_does_nothing_else_while_it_stays_down() {
    let mut page = Page::new(Section::Shortcuts, "");
    page.go_to("New tab", Item::Chord(0));
    page.press(VK_RETURN);
    let down = key_with(VK_DOWN, SHIFT);
    assert!(page.key(&down));
    assert_eq!(page.chords("New tab"), ["Shift+Down"]);
    let focus = page.focus();
    assert_eq!(page.view.key(&down, true), None);
    assert_eq!(page.focus(), focus);
    // The next time that it goes down, it moves.
    assert_eq!(page.view.key(&down, false), None);
    assert_ne!(page.focus(), focus);
    let focus = page.focus();
    assert_eq!(page.view.key(&down, true), None);
    assert_ne!(page.focus(), focus);
}

#[test]
fn a_click_leaves_the_shortcut_that_waits_as_it_was() {
    let mut page = Page::new(Section::Shortcuts, "");
    let chord = page.at("New tab", Item::Chord(0));
    // On itself, it does nothing else.
    page.click(chord);
    let waiting = page.at("New tab", Item::Chord(0));
    assert!(!page.click(waiting));
    assert!(!page.view.is_waiting());
    // On another one, that one waits.
    page.click(chord);
    let other = page.at("Close tab", Item::Chord(0));
    assert!(!page.click(other));
    assert_eq!(
        page.open().waiting,
        Some((page.row("Close tab"), Item::Chord(0)))
    );
    // On nothing; and with another button.
    assert!(!page.click(Point::new(600, 40)));
    assert!(!page.view.is_waiting());
    page.click(chord);
    page.view.down(Button::Right, chord, page.now);
    assert!(!page.view.is_waiting());
    // The bar of the scroll does not: the rows can move while it waits.
    page.click(chord);
    let strip = page.layout().strip();
    page.click(Point::new(middle(strip).x, strip.bottom - 1));
    assert!(page.view.is_waiting() && page.layout().offset() > 0);
    // The user goes to another window, or presses the frame of this one.
    page.view.blur();
    assert!(!page.view.is_waiting());
    assert_eq!(page.file, "");
}

#[test]
fn a_shortcut_goes_away_with_its_cross_or_delete_and_reset_gives_the_ones_of_meiga() {
    let mut page = Page::new(Section::Shortcuts, "");
    let none = "[shortcuts]\n\"ctrl+shift+t\" = \"none\"\n";
    let cross = page.at("New tab", Item::Remove(0));
    assert!(page.click(cross));
    assert_eq!(page.file, none);
    assert_eq!(page.chords("New tab"), [""; 0]);
    // The keyboard goes to what is left: +.
    let row = page.row("New tab");
    assert_eq!(page.focus().0, Part::Item(row, Item::Add));
    let reset = page.at("New tab", Item::Reset);
    assert!(page.click(reset));
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+T"]);
    assert_eq!(page.focus().0, Part::Item(row, Item::Add));
    for vk in [VK_DELETE, VK_BACK] {
        let mut page = Page::new(Section::Shortcuts, "");
        page.go_to("New tab", Item::Chord(0));
        // Only once, however long it stays down.
        assert!(!page.hold(vk));
        assert!(page.press(vk));
        assert_eq!(page.file, none);
        assert!(!page.press(vk));
    }
}

#[test]
fn tab_goes_round_all_that_the_page_has_and_shift_tab_back() {
    let mut page = Page::new(Section::Appearance, "[appearance]\ntheme = \"noite\"\n");
    let section = Part::Section(Section::Appearance);
    assert_eq!(page.focus(), (section, false));
    let mut parts = Vec::new();
    loop {
        page.press(VK_TAB);
        let (part, shows) = page.focus();
        assert!(shows);
        parts.push(part);
        if part == section {
            break;
        }
    }
    // The themes and a number are a stop each, whatever they have inside.
    let row = Part::Item;
    assert_eq!(
        parts,
        [
            row(0, Item::List),
            row(1, Item::List),
            row(2, Item::Card(1)),
            row(3, Item::Card(0)),
            row(4, Item::Switch),
            row(5, Item::List),
            row(6, Item::Less),
            row(7, Item::Less),
            row(8, Item::Less),
            row(9, Item::Switch),
            Part::File,
            section,
        ]
    );
    let back = key_with(VK_TAB, SHIFT);
    page.key(&back);
    assert_eq!(page.focus().0, Part::File);
    page.key(&back);
    assert_eq!(page.focus().0, row(9, Item::Switch));
    // The shortcuts have each of theirs, and Reset only if there is
    // something to go back to.
    let file = "[shortcuts]\n\"ctrl+shift+y\" = \"new_tab\"\n";
    let mut page = Page::new(Section::Shortcuts, file);
    let new_tab = page.row("New tab");
    page.go_to("New tab", Item::Chord(0));
    for (below, item) in [
        (0, Item::Chord(1)),
        (0, Item::Add),
        (0, Item::Reset),
        (1, Item::Chord(0)),
    ] {
        page.press(VK_TAB);
        assert_eq!(page.focus().0, Part::Item(new_tab + below, item));
    }
}

#[test]
fn the_arrows_go_between_the_rows_and_the_sections() {
    let mut page = Page::new(Section::Appearance, "");
    let focus = |page: &Page| page.focus().0;
    // The sections show at once; below them is the file.
    page.press(VK_UP);
    assert_eq!(focus(&page), Part::Section(Section::Appearance));
    for section in [Section::Tabs, Section::Terminal, Section::Shortcuts] {
        page.press(VK_DOWN);
        assert_eq!(focus(&page), Part::Section(section));
        assert_eq!(page.view.section, section);
    }
    page.press(VK_DOWN);
    page.press(VK_DOWN);
    assert_eq!(focus(&page), Part::File);
    page.press(VK_UP);
    page.press(VK_UP);
    assert_eq!(focus(&page), Part::Section(Section::Terminal));
    // To the rows, with the arrow to the right or Enter, and back.
    for vk in [VK_RIGHT, VK_RETURN, VK_SPACE] {
        page.press(vk);
        assert_eq!(focus(&page), Part::Item(0, Item::List));
        page.press(VK_LEFT);
        assert_eq!(focus(&page), Part::Section(Section::Terminal));
        page.press(VK_LEFT);
        assert_eq!(focus(&page), Part::Section(Section::Terminal));
    }
    page.press(VK_RIGHT);
    page.press(VK_UP);
    assert_eq!(focus(&page), Part::Item(0, Item::List));
    page.press(VK_RIGHT);
    assert_eq!(focus(&page), Part::Item(0, Item::List));
    let last = page.open().rows.len() - 1;
    for _ in 0..=last {
        page.hold(VK_DOWN);
    }
    assert_eq!(focus(&page), Part::Item(last, Item::List));
    // Between the shortcuts of an action; and to the same one of the next
    // action, or its last one.
    let file = "[shortcuts]\n\"ctrl+shift+y\" = \"new_tab\"\n";
    let mut page = Page::new(Section::Shortcuts, file);
    let row = page.row("New tab");
    page.go_to("New tab", Item::Chord(0));
    for item in [Item::Chord(1), Item::Add, Item::Reset, Item::Reset] {
        page.press(VK_RIGHT);
        assert_eq!(focus(&page), Part::Item(row, item));
    }
    page.press(VK_DOWN);
    assert_eq!(focus(&page), Part::Item(row + 1, Item::Add));
    page.press(VK_UP);
    page.press(VK_LEFT);
    assert_eq!(focus(&page), Part::Item(row, Item::Chord(1)));
    page.press(VK_DOWN);
    assert_eq!(focus(&page), Part::Item(row + 1, Item::Chord(0)));
}

#[test]
fn a_key_with_ctrl_or_alt_and_one_that_goes_up_do_nothing_on_the_page() {
    let mut page = Page::new(Section::Terminal, "");
    page.go_to("Restore the tabs when meiga starts", Item::Switch);
    let focus = page.focus();
    for controls in [CTRL, ControlKeys::LEFT_ALT] {
        for vk in [VK_RETURN, VK_SPACE, VK_TAB, VK_DOWN, VK_ESCAPE] {
            assert_eq!(page.view.key(&key_with(vk, controls), false), None);
        }
    }
    let up = KeyEvent {
        down: false,
        ..key(VK_SPACE)
    };
    assert_eq!(page.view.key(&up, false), None);
    assert_eq!(page.view.key(&key(VK_SPACE), true), None);
    assert_eq!(page.view.key(&key(VK_ESCAPE), true), None);
    assert!(page.view.is_open());
    assert_eq!(page.focus(), focus);
    assert!(page.press(VK_SPACE));
    assert_eq!(page.file, "session = false\n");
}

#[test]
fn the_outline_of_the_keyboard_shows_with_a_key_and_goes_with_the_mouse() {
    let mut page = Page::new(Section::Terminal, "");
    let layout = page.layout().clone();
    let outline = |page: &Page, label, item| layout.focus(page.room(label, item)).0;
    let list = outline(&page, "Default profile", Item::List);
    let switch = outline(&page, "Restore the tabs when meiga starts", Item::Switch);
    let section = layout.highlight(layout.section(Section::Terminal));
    page.press(VK_TAB);
    assert!(page.damage().contains(&list));
    page.press(VK_TAB);
    assert_eq!(page.damage(), [list, switch]);
    page.view.down(Button::Left, Point::new(600, 700), page.now);
    assert_eq!(page.damage(), [switch]);
    assert!(!page.focus().1);
    page.view.up(Button::Left, Point::new(600, 700));
    // The first key goes on from there. The section has its outline inside.
    page.key(&key_with(VK_TAB, SHIFT));
    assert_eq!(page.focus(), (Part::Item(0, Item::List), true));
    page.damage();
    page.press(VK_LEFT);
    assert_eq!(page.damage(), [list, section]);
}

#[test]
fn the_rows_scroll_with_the_wheel_and_the_keys() {
    let mut page = Page::over(LOW, Section::Shortcuts, "");
    let now = page.now;
    let at = Point::new(600, 400);
    let (last, view) = (page.layout().last_offset(), page.layout().view());
    let height = view.height() as i32;
    let offset = |page: &Page| page.layout().offset();
    assert!(last > 2 * height);
    // Three lines a notch, as Windows says; wherever it is on the page.
    page.view.wheel(at, -120, false, now);
    assert_eq!(offset(&page), 96);
    assert!(page.damage().contains(&view));
    page.view.wheel(Point::new(20, 400), -120, false, now);
    assert_eq!(offset(&page), 192);
    // The turns of a touchpad, of less than a notch, add up.
    page.view.wheel(at, 30, false, now);
    page.view.wheel(at, 30, false, now);
    assert_eq!(offset(&page), 144);
    page.view.set_wheel(Some(1));
    page.view.wheel(at, 120, false, now);
    assert_eq!(offset(&page), 112);
    // A page; and not to the sides, nor out of the page.
    page.view.set_wheel(None);
    page.view.wheel(at, -120, false, now);
    assert_eq!(offset(&page), 112 + height - 32);
    page.view.wheel(at, 120, false, now);
    page.damage();
    page.view.wheel(at, -120, true, now);
    page.view.wheel(Point::new(600, 10), -120, false, now);
    assert_eq!(offset(&page), 112);
    assert!(!page.view.has_damage());
    // The keys, which leave a line of the page before, and stop at the ends.
    page.press(VK_HOME);
    assert_eq!(offset(&page), 0);
    page.damage();
    page.press(VK_PRIOR);
    page.press(VK_HOME);
    assert!(!page.view.has_damage());
    page.press(VK_NEXT);
    assert_eq!(offset(&page), height - 32);
    assert!(page.damage().contains(&view));
    page.hold(VK_NEXT);
    page.press(VK_PRIOR);
    assert_eq!(offset(&page), height - 32);
    page.press(VK_END);
    assert_eq!(offset(&page), last);
    // The keyboard brings its row back into view.
    page.press(VK_TAB);
    assert_eq!(offset(&page), 0);
}

#[test]
fn the_wheel_scrolls_the_list_that_is_open_and_not_the_rows() {
    // In a window so low, the five values of the history do not fit.
    let mut page = Page::over(Rect::new(0, 32, 1200, 132), Section::Terminal, "");
    let now = page.now;
    page.go_to("History", Item::List);
    let offset = page.layout().offset();
    let x = page.at("History", Item::List).x;
    // Its first value is at the top then, and its last one at the bottom.
    for (y, turn, size) in [(53, 1200, 1_000), (111, -1200, 100_000)] {
        page.press(VK_RETURN);
        page.view.wheel(Point::new(x, y), turn, false, now);
        assert!(page.view.list.is_open());
        assert_eq!(page.layout().offset(), offset);
        assert!(page.click(Point::new(x, y)));
        assert_eq!(page.file, format!("history_size = {size}\n"));
    }
}

#[test]
fn the_scroll_bar_moves_the_rows() {
    let mut page = Page::over(LOW, Section::Shortcuts, "");
    let start = page.now;
    let strip = page.layout().strip();
    let last = page.layout().last_offset();
    let top = Point::new(middle(strip).x, strip.top + 4);
    let bottom = Point::new(top.x, strip.bottom - 1);
    // Its thumb, down to the end, also out of the page, and back.
    page.view.moved(top, start);
    page.view.down(Button::Left, top, start);
    assert!(page.view.is_pressed());
    page.view
        .moved(Point::new(top.x + 300, bottom.y + 200), start);
    assert_eq!(page.layout().offset(), last);
    page.view.moved(top, start);
    assert_eq!(page.layout().offset(), 0);
    assert_eq!(page.view.up(Button::Left, top), None);
    assert!(!page.view.is_pressed());
    page.view.moved(bottom, start);
    assert_eq!(page.layout().offset(), 0);
    // Below it, a page at a time while the button stays down.
    assert_eq!(page.view.update(start), None);
    page.damage();
    page.view.down(Button::Left, bottom, start);
    let view = page.layout().view();
    let step = view.height() as i32 - 32;
    assert_eq!(page.layout().offset(), step);
    assert!(page.damage().contains(&view));
    let next = page.view.update(start).unwrap();
    assert!(next > start && next <= start + Duration::from_secs(1));
    assert_eq!(page.layout().offset(), step);
    assert!(!page.view.has_damage());
    assert!(page.view.update(next).is_some());
    assert_eq!(page.layout().offset(), 2 * step);
    assert!(page.damage().contains(&view));
    page.view.capture_lost();
    assert_eq!(page.view.update(next + Duration::from_secs(1)), None);
}

#[test]
fn what_the_page_says_stays_until_something_else_changes() {
    let mut page = Page::new(Section::Terminal, "");
    let text = "config.toml did not change: could not write the file.";
    page.view.say(text.to_owned());
    assert_eq!(page.open().status, text);
    assert_eq!(page.damage(), [AREA]);
    // It takes its room from the rows.
    let bottom = page.layout().view().bottom;
    assert!(bottom < AREA.bottom);
    page.view.say(text.to_owned());
    assert!(!page.view.has_damage());
    page.view.refresh(settings(""));
    page.press(VK_DOWN);
    page.press(VK_UP);
    page.view.say(text.to_owned());
    page.go_to("Default profile", Item::List);
    assert_eq!(page.open().status, text);
    // A change by hand, one from a list, or another section.
    let clears: [fn(&mut Page); 3] = [
        |page| {
            page.go_to("Restore the tabs when meiga starts", Item::Switch);
            page.press(VK_SPACE);
        },
        |page| {
            page.go_to("Default profile", Item::List);
            page.press(VK_SPACE);
            page.press(VK_DOWN);
            page.press(VK_SPACE);
        },
        |page| {
            page.press(VK_LEFT);
            page.press(VK_DOWN);
        },
    ];
    for clear in clears {
        page.view.say(text.to_owned());
        clear(&mut page);
        assert_eq!(page.open().status, "");
        assert!(page.layout().view().bottom > bottom);
    }
}

#[test]
fn new_settings_show_with_the_rows_and_the_keyboard_where_they_were() {
    let file = "[shortcuts]\n\"ctrl+shift+y\" = \"new_tab\"\n";
    let mut page = Page::new(Section::Shortcuts, file);
    page.go_to("New tab", Item::Chord(1));
    page.press(VK_RETURN);
    page.view.wheel(Point::new(600, 400), -120, false, page.now);
    let offset = page.layout().offset();
    assert!(offset > 0 && page.view.is_waiting());
    page.damage();
    // Someone changed the file in an editor: the shortcut is not there.
    page.view.refresh(settings(""));
    assert!(page.damage().contains(&AREA));
    assert!(!page.view.is_waiting());
    assert_eq!(page.layout().offset(), offset);
    assert_eq!(page.chords("New tab"), ["Ctrl+Shift+T"]);
    let Part::Item(row, _) = page.focus().0 else {
        panic!("not in the rows");
    };
    assert_eq!(row, page.row("New tab"));
    // A list closes: its values may be others.
    let mut page = Page::new(Section::Terminal, "");
    let list = page.at("Default profile", Item::List);
    page.click(list);
    page.view
        .refresh(settings("default_profile = \"Ubuntu\"\n"));
    assert!(!page.view.list.is_open());
    let Control::List { chosen, .. } = &page.open().rows[0].control else {
        panic!("not a list");
    };
    assert_eq!(chosen, "Ubuntu");
    // The numbered actions of the file have a row, while it has them.
    let file = "[shortcuts]\n\"ctrl+shift+y\" = \"profile_40\"\n";
    let mut page = Page::new(Section::Shortcuts, file);
    let last = page.open().rows.len() - 1;
    let label = page.open().rows[last].label.clone();
    page.go_to(&label, Item::Chord(0));
    page.view.refresh(settings(""));
    assert_eq!(page.open().rows.len(), last);
    let Part::Item(row, _) = page.focus().0 else {
        panic!("not in the rows");
    };
    assert_eq!(row, last - 1);
}

#[test]
fn a_new_size_or_scale_of_the_window_keeps_the_first_row_in_view() {
    let mut page = Page::new(Section::Shortcuts, "");
    page.view.wheel(Point::new(600, 400), -120, false, page.now);
    page.damage();
    // At 150 %, the rows are half as high again.
    let area = Rect::new(0, 48, 1500, 900);
    page.view.place(area, 144, Size::new(11, 24));
    assert_eq!(page.layout().offset(), 144);
    assert!(page.damage().contains(&area));
    assert!(page.view.covers(area));
    // Its list closes.
    let mut page = Page::new(Section::Terminal, "");
    let list = page.at("Default profile", Item::List);
    page.click(list);
    page.view.place(area, 96, CELL);
    assert!(!page.view.list.is_open());
    // One larger than the rows shows them from the first one.
    let mut page = Page::new(Section::Terminal, "");
    page.view.place(Rect::new(0, 32, 1200, 232), 96, CELL);
    page.press(VK_END);
    assert!(page.layout().offset() > 0);
    page.view.place(AREA, 96, CELL);
    assert_eq!(page.layout().offset(), 0);
}

/// What changes how wide the column of the tabs is.
const WIDTH: &str = "Width of the column";

/// Where the page is beside that column, with `width`.
fn beside(width: i32) -> Rect {
    Rect {
        left: width,
        ..AREA
    }
}

/// The page beside a column of tabs 200 pixels wide, once clicks on `item`,
/// a button of its width, all of them at the same point, left it with each
/// one of `widths`; and that point. As the window does, the page goes to its
/// new place before it knows the new width.
fn clicked(item: Item, widths: &[i32]) -> (Page, Point) {
    let file = "[tabs]\nlayout = \"vertical\"\nwidth = 200\n";
    let mut page = Page::over(beside(200), Section::Tabs, file);
    let at = page.at(WIDTH, item);
    for &width in widths {
        page.view.moved(at, page.now);
        page.view.down(Button::Left, at, page.now);
        let asked = page.view.up(Button::Left, at);
        page.view.place(beside(width), 96, CELL);
        assert!(page.answer(asked), "{width}");
        assert_eq!(
            page.file,
            format!("[tabs]\nlayout = \"vertical\"\nwidth = {width}\n")
        );
    }
    (page, at)
}

#[test]
fn the_buttons_of_the_width_of_the_tabs_stay_under_the_pointer() {
    for (item, widths) in [(Item::More, [220, 240, 260]), (Item::Less, [180, 160, 140])] {
        let (mut page, at) = clicked(item, &widths);
        let area = beside(widths[2]);
        assert!(page.view.covers(area));
        // All that it has had changes.
        let all = area.union(beside(200));
        assert!(page.damage().contains(&all));
        // It draws what one that did not move has there, and nothing where
        // the column is, nor where it was.
        let mut still = Page::over(beside(200), Section::Tabs, &page.file);
        still.view.moved(at, still.now);
        let expected = still.draw();
        page.font = still.font.take();
        let pixels = page.draw();
        for y in 0..AREA.bottom {
            for x in 0..AREA.right {
                let point = Point::new(x, y);
                let color = match x {
                    _ if !area.contains_point(point) => 0,
                    ..200 => pixel(UI.surface),
                    _ => color_at(&expected, point),
                };
                assert_eq!(color_at(&pixels, point), color, "{item:?}: {point:?}");
            }
        }
        // From a button to the other, nothing moves yet.
        let row = page.row(WIDTH);
        page.view.moved(middle(page.layout().number(row)), page.now);
        assert_eq!(page.layout().page(), beside(200));
        // Out of the number, all goes to its place.
        let out = Point::new(at.x, at.y + 40);
        page.damage();
        page.view.moved(out, page.now);
        assert!(page.damage().contains(&area));
        let mut new = Page::over(area, Section::Tabs, &page.file);
        new.view.moved(out, new.now);
        new.font = page.font.take();
        let expected = new.draw();
        page.font = new.font.take();
        assert!(page.draw() == expected, "{item:?}");
    }
}

#[test]
fn the_page_goes_to_its_place_when_the_clicks_on_a_number_end() {
    const OUT: Point = Point::new(600, 800);
    type End = fn(&mut Page, Point);
    let ends: [(&str, End); 9] = [
        ("the pointer leaves the window", |page, _| page.view.left()),
        ("the window loses the mouse", |page, at| {
            page.view.down(Button::Left, at, page.now);
            page.view.moved(OUT, page.now);
            assert_eq!(page.layout().page(), beside(200));
            page.view.capture_lost();
        }),
        ("the button goes up outside", |page, at| {
            page.view.down(Button::Left, at, page.now);
            page.view.moved(OUT, page.now);
            assert_eq!(page.layout().page(), beside(200));
            assert_eq!(page.view.up(Button::Left, OUT), None);
        }),
        ("the wheel takes the number away", |page, at| {
            let low = Rect {
                bottom: 232,
                ..beside(220)
            };
            page.view.place(low, 96, CELL);
            page.view.wheel(at, -120, false, page.now);
        }),
        ("a key", |page, _| {
            assert!(!page.press(VK_SHIFT));
        }),
        ("the keyboard changes it", |page, _| {
            let asked = page.view.key(&key(VK_RIGHT), false);
            page.view.place(beside(240), 96, CELL);
            assert!(page.answer(asked));
            assert_eq!(page.layout().page(), beside(240));
        }),
        ("another height", |page, _| {
            let area = Rect {
                bottom: 700,
                ..beside(220)
            };
            page.view.place(area, 96, CELL);
        }),
        ("another scale", |page, _| {
            page.view.place(beside(220), 120, CELL);
        }),
        ("another font", |page, _| {
            page.view.place(beside(220), 96, Size::new(8, 17));
        }),
    ];
    for (what, end) in ends {
        let (mut page, at) = clicked(Item::More, &[220]);
        assert_eq!(page.layout().page(), beside(200), "{what}");
        end(&mut page, at);
        assert_eq!(page.layout().page(), page.open().area, "{what}");
    }
    // Back on the button before it goes up, the click counts.
    let (mut page, at) = clicked(Item::More, &[220]);
    page.view.down(Button::Left, at, page.now);
    page.view.moved(OUT, page.now);
    page.view.moved(at, page.now);
    let asked = page.view.up(Button::Left, at);
    assert!(page.answer(asked));
    assert!(page.file.ends_with("width = 240\n"));
    // And it goes at once if no click on the number moved it, also with the
    // pointer there.
    let mut page = Page::over(beside(200), Section::Tabs, &page.file);
    page.view.moved(at, page.now);
    page.view.place(beside(240), 96, CELL);
    assert_eq!(page.layout().page(), beside(240));
}

#[test]
fn closing_the_page_gives_back_all_that_it_covers_before_it_moves() {
    let (mut page, _) = clicked(Item::Less, &[180]);
    assert_eq!(page.layout().page(), beside(200));
    page.damage();
    assert!(page.view.close());
    assert_eq!(page.damage(), [beside(180)]);
}

#[test]
fn going_to_another_window_closes_the_list() {
    let mut page = Page::new(Section::Terminal, "");
    let list = page.at("Default profile", Item::List);
    page.click(list);
    page.view.blur();
    assert!(!page.view.list.is_open() && page.view.is_open());
    assert!(!page.view.is_waiting());
}

#[test]
fn the_column_shows_the_section_that_is_open_and_the_one_under_the_pointer() {
    let mut page = Page::new(Section::Terminal, "");
    let layout = page.layout().clone();
    let corner = |section: Section| {
        let room = layout.highlight(layout.section(section));
        Point::new(room.right - 6, middle(room).y)
    };
    let pixels = page.draw();
    // The bar of the window is not of the page.
    assert_eq!(color_at(&pixels, Point::new(600, 31)), 0);
    assert_eq!(
        color_at(&pixels, Point::new(600, AREA.bottom - 3)),
        pixel(UI.surface)
    );
    assert_eq!(color_at(&pixels, middle(layout.divider())), pixel(UI.line));
    assert_eq!(
        color_at(&pixels, corner(Section::Terminal)),
        pixel(UI.selected)
    );
    let mark = layout.mark(layout.section(Section::Terminal));
    assert_eq!(color_at(&pixels, middle(mark)), pixel(UI.matched));
    for section in [Section::Appearance, Section::Shortcuts] {
        assert_eq!(color_at(&pixels, corner(section)), pixel(UI.surface));
        let mark = layout.mark(layout.section(section));
        assert_eq!(color_at(&pixels, middle(mark)), pixel(UI.surface));
    }
    // Under the pointer, and pressed.
    let now = page.now;
    let shortcuts = middle(layout.section(Section::Shortcuts));
    page.view.moved(shortcuts, now);
    assert_eq!(
        color_at(&page.draw(), corner(Section::Shortcuts)),
        pixel(UI.highlight)
    );
    page.view.down(Button::Left, shortcuts, now);
    assert_eq!(
        color_at(&page.draw(), corner(Section::Shortcuts)),
        pixel(UI.pressed)
    );
    page.view.up(Button::Left, Point::new(600, 40));
    // The one that shows keeps its colour under the pointer.
    let terminal = middle(layout.section(Section::Terminal));
    page.view.moved(terminal, now);
    let edge = Point::new(corner(Section::Terminal).x + 5, terminal.y);
    let pixels = page.draw();
    assert_eq!(
        color_at(&pixels, corner(Section::Terminal)),
        pixel(UI.selected)
    );
    assert_eq!(color_at(&pixels, edge), pixel(UI.selected));
    // The outline of the keyboard goes inside it.
    page.press(VK_LEFT);
    let pixels = page.draw();
    assert_eq!(color_at(&pixels, edge), pixel(UI.matched));
    assert_eq!(
        color_at(&pixels, corner(Section::Terminal)),
        pixel(UI.selected)
    );
}

#[test]
fn a_switch_is_full_of_colour_when_it_is_on() {
    let mut page = Page::new(Section::Terminal, "session = false\n");
    let layout = page.layout().clone();
    let off = page.room("Restore the tabs when meiga starts", Item::Switch);
    let on = page.room("Shell integration", Item::Switch);
    // The side without the knob.
    let inside = |room: Rect, on: bool| {
        let x = if on { room.left + 6 } else { room.right - 6 };
        Point::new(x, middle(room).y)
    };
    let edge = |room: Rect| Point::new(middle(room).x, room.top);
    let pixels = page.draw();
    assert_eq!(color_at(&pixels, inside(on, true)), pixel(UI.matched));
    assert_eq!(color_at(&pixels, edge(on)), pixel(UI.matched));
    assert_eq!(
        color_at(&pixels, middle(layout.knob(on, true))),
        pixel(UI.surface)
    );
    assert_eq!(color_at(&pixels, inside(off, false)), pixel(UI.surface));
    assert_eq!(color_at(&pixels, edge(off)), pixel(UI.shortcut));
    assert_eq!(
        color_at(&pixels, middle(layout.knob(off, false))),
        pixel(UI.shortcut)
    );
    // Under the pointer, and pressed, it is another colour each time.
    let now = page.now;
    for (room, is_on) in [(off, false), (on, true)] {
        let mut colors = vec![color_at(&pixels, inside(room, is_on))];
        page.view.moved(middle(room), now);
        colors.push(color_at(&page.draw(), inside(room, is_on)));
        page.view.down(Button::Left, middle(room), now);
        colors.push(color_at(&page.draw(), inside(room, is_on)));
        page.view.up(Button::Left, Point::new(600, 40));
        page.view.moved(Point::new(600, 40), now);
        assert_eq!(color_at(&page.draw(), inside(room, is_on)), colors[0]);
        colors.sort_unstable();
        colors.dedup();
        assert_eq!(colors.len(), 3, "{room:?}");
    }
}

#[test]
fn a_number_shows_which_way_it_can_go() {
    let mut page = Page::new(Section::Appearance, "[appearance]\nsize = 72\n");
    let number = page.layout().number(page.row("Font size"));
    let less = page.room("Font size", Item::Less);
    let more = page.room("Font size", Item::More);
    let now = page.now;
    let pixels = page.draw();
    assert_eq!(
        color_at(&pixels, Point::new(middle(number).x, number.top)),
        pixel(UI.border)
    );
    assert!(has(&pixels, less, UI.text));
    // 72 is the largest one.
    assert!(has(&pixels, more, UI.disabled) && !has(&pixels, more, UI.text));
    let between = Rect::new(less.right, number.top + 1, more.left, number.bottom - 1);
    assert!(has(&pixels, between, UI.text));
    let corner = |room: Rect| Point::new(room.left + 5, middle(room).y + 6);
    for (room, hovered, pressed) in [
        (less, UI.highlight, UI.pressed),
        (more, UI.surface, UI.surface),
    ] {
        page.view.moved(middle(room), now);
        assert_eq!(color_at(&page.draw(), corner(room)), pixel(hovered));
        page.view.down(Button::Left, middle(room), now);
        assert_eq!(color_at(&page.draw(), corner(room)), pixel(pressed));
        page.view.up(Button::Left, Point::new(600, 40));
    }
}

#[test]
fn a_list_shows_its_value_and_opens_over_the_page() {
    let mut page = Page::new(Section::Terminal, "");
    let layout = page.layout().clone();
    let room = page.room("Default profile", Item::List);
    let text = layout.list_text(room);
    let corner = Point::new(text.right + 2, room.bottom - 3);
    let pixels = page.draw();
    assert_eq!(
        color_at(&pixels, Point::new(middle(room).x, room.top)),
        pixel(UI.border)
    );
    assert!(has(&pixels, text, UI.text));
    assert!(has(&pixels, layout.chevron(room), UI.shortcut));
    assert_eq!(color_at(&pixels, corner), pixel(UI.surface));
    page.view.moved(middle(room), page.now);
    assert_eq!(color_at(&page.draw(), corner), pixel(UI.highlight));
    page.click(middle(room));
    page.damage();
    // Its second value, under the pointer; the page tells what changed.
    let value = page.value("Default profile", 1);
    page.view.moved(value, page.now);
    assert!(page.view.has_damage());
    assert!(!page.damage().is_empty());
    let pixels = page.draw();
    let below = Point::new(value.x, value.y - 12);
    assert_eq!(color_at(&pixels, below), pixel(UI.highlight));
}

#[test]
fn a_theme_shows_with_its_own_colours() {
    let mut page = Page::new(Section::Appearance, "[appearance]\ntheme = \"noite\"\n");
    let layout = page.layout().clone();
    let (dark, light) = theme::THEMES.split_at(theme::THEMES.len() - 1);
    let rooms = |label: &str, themes: &[_]| -> Vec<Rect> {
        (0..themes.len())
            .map(|index| page.room(label, Item::Card(index)))
            .collect()
    };
    let cards = [rooms("Dark theme", dark), rooms("Light theme", light)].concat();
    let edge = |room: Rect, by: i32| Point::new(middle(room).x, room.top + by);
    let pixels = page.draw();
    for ((_, theme), &room) in theme::THEMES.iter().zip(&cards) {
        let palette = &theme.palette;
        let corner = Point::new(room.right - 6, room.bottom - 6);
        assert_eq!(color_at(&pixels, corner), pixel(palette.background));
        assert!(has(&pixels, layout.card_name(room), palette.foreground));
        let swatches = layout.swatches(room);
        assert_eq!(color_at(&pixels, middle(swatches[0])), pixel(theme.accent));
        for (swatch, color) in swatches[1..].iter().zip(&palette.colors[1..]) {
            assert_eq!(color_at(&pixels, middle(*swatch)), pixel(*color));
        }
    }
    // The border of the one that is chosen is twice as thick.
    assert_eq!(color_at(&pixels, edge(cards[0], 0)), pixel(UI.border));
    for by in [0, 1] {
        assert_eq!(color_at(&pixels, edge(cards[1], by)), pixel(UI.matched));
    }
    assert_ne!(color_at(&pixels, edge(cards[1], 2)), pixel(UI.matched));
    for (index, color) in [(0, UI.shortcut), (1, UI.matched)] {
        page.view.moved(middle(cards[index]), page.now);
        assert_eq!(color_at(&page.draw(), edge(cards[index], 0)), pixel(color));
    }
}

#[test]
fn a_shortcut_lights_up_and_shows_that_it_waits() {
    let file = "[shortcuts]\n\"ctrl+shift+y\" = \"new_tab\"\n";
    let mut page = Page::new(Section::Shortcuts, file);
    let layout = page.layout().clone();
    let chord = page.room("New tab", Item::Chord(0));
    let cross = page.room("New tab", Item::Remove(0));
    let add = page.room("New tab", Item::Add);
    let reset = page.room("New tab", Item::Reset);
    let now = page.now;
    // Where nothing is written.
    let edge = |room: Rect| Point::new(middle(room).x, room.top + 1);
    let pixels = page.draw();
    assert_eq!(color_at(&pixels, edge(chord)), pixel(UI.highlight));
    assert_eq!(color_at(&pixels, edge(add)), pixel(UI.highlight));
    assert_eq!(color_at(&pixels, edge(reset)), pixel(UI.surface));
    assert!(has(&pixels, layout.chip_text(chord, Some(cross)), UI.text));
    assert!(has(&pixels, layout.glyph(cross), UI.shortcut));
    assert!(has(&pixels, add, UI.shortcut));
    for (part, hovered, pressed) in [
        (chord, UI.selected, UI.pressed),
        (cross, UI.selected, UI.pressed),
        (add, UI.selected, UI.pressed),
        (reset, UI.highlight, UI.pressed),
    ] {
        page.view.moved(middle(part), now);
        assert_eq!(color_at(&page.draw(), edge(part)), pixel(hovered));
        page.view.down(Button::Left, middle(part), now);
        assert_eq!(color_at(&page.draw(), edge(part)), pixel(pressed));
        page.view.up(Button::Left, Point::new(600, 40));
    }
    // While it waits: the outline, and what it waits for.
    page.click(middle(chord));
    page.view.moved(Point::new(600, 40), now);
    let waiting = page.room("New tab", Item::Chord(0));
    let row = page.row("New tab");
    assert_eq!(page.layout().item(row, Item::Remove(0)), None);
    let pixels = page.draw();
    let top = Point::new(middle(waiting).x, waiting.top);
    assert_eq!(color_at(&pixels, top), pixel(UI.matched));
    assert!(has(&pixels, waiting, UI.text));
}

#[test]
fn the_outline_of_the_keyboard_goes_around_what_changes_a_row() {
    let top = |room: Rect| Point::new(middle(room).x, room.top);
    let mut page = Page::new(Section::Terminal, "");
    page.go_to("Default profile", Item::List);
    let room = page.room("Default profile", Item::List);
    let (outline, _) = page.layout().focus(room);
    let pixels = page.draw();
    assert_eq!(color_at(&pixels, top(outline)), pixel(UI.matched));
    // Between the two there is the background, and the box is as it was.
    assert_eq!(
        color_at(&pixels, Point::new(middle(room).x, room.top - 1)),
        pixel(UI.surface)
    );
    assert_eq!(color_at(&pixels, top(room)), pixel(UI.border));
    page.click(Point::new(600, 40));
    assert_eq!(color_at(&page.draw(), top(outline)), pixel(UI.surface));
    // A number, as a whole.
    let mut page = Page::new(Section::Appearance, "");
    page.go_to("Font size", Item::Less);
    let number = page.layout().number(page.row("Font size"));
    let (outline, _) = page.layout().focus(number);
    assert_eq!(color_at(&page.draw(), top(outline)), pixel(UI.matched));
}

#[test]
fn the_page_draws_its_status_its_bar_and_only_what_changed() {
    let mut page = Page::new(Section::Shortcuts, "");
    page.view.say("Something went wrong.".to_owned());
    let layout = page.layout().clone();
    let pixels = page.draw();
    assert_eq!(
        color_at(&pixels, middle(layout.status_line())),
        pixel(UI.line)
    );
    assert!(has(&pixels, layout.status().1, UI.text));
    let strip = layout.strip();
    assert!(has(&pixels, strip, UI.thumb));
    // The rows stop at the status, wherever they are.
    let below = Rect::new(
        layout.view().left,
        layout.view().bottom,
        layout.view().right,
        layout.status().1.top,
    );
    for _ in 0..8 {
        page.view.wheel(Point::new(600, 400), -15, false, page.now);
        assert!(!has(&page.draw(), below, UI.text));
    }
    // Under the pointer, the bar is wider.
    page.view.moved(middle(strip), page.now);
    assert!(has(&page.draw(), strip, UI.wide_thumb));
    // Only inside the clip.
    let clip = Rect::new(300, 200, 700, 400);
    let all = page.draw();
    let some = page.draw_in(clip);
    for y in 0..AREA.bottom {
        for x in 0..AREA.right {
            let at = Point::new(x, y);
            let inside = clip.contains_point(at);
            let expected = if inside { color_at(&all, at) } else { 0 };
            assert_eq!(color_at(&some, at), expected, "{at:?}");
        }
    }
    // A closed page draws nothing.
    page.view.close();
    assert!(page.draw().iter().all(|&pixel| pixel == 0));
}

#[test]
fn the_page_takes_the_colours_of_another_theme() {
    let mut page = Page::new(Section::Terminal, "");
    let other = theme::named("queimada").unwrap().ui;
    page.view.set_ui(other);
    assert_eq!(page.damage(), [AREA]);
    let at = Point::new(600, AREA.bottom - 3);
    assert_eq!(color_at(&page.draw(), at), pixel(other.surface));
    page.view.set_ui(other);
    assert!(!page.view.has_damage());
}

#[test]
fn the_texts_of_the_page_are_easy_to_read_in_every_theme() {
    // The 0.05 of the guidelines is 3,277 of 65,535.
    let contrast = |a: Rgb, b: Rgb| {
        let [a, b] = [a, b].map(|color| f64::from(color.luminance()) + 3277.0);
        a.max(b) / a.min(b)
    };
    for (name, theme) in theme::THEMES {
        let ui = &theme.ui;
        for (text, behind) in [
            (ui.dim(ui.text), ui.surface),
            (ui.text, ui.surface),
            (ui.text, ui.highlight),
            (ui.text, ui.selected),
            (ui.text, ui.pressed),
        ] {
            let contrast = contrast(text, behind);
            assert!(contrast >= 4.5, "{name}: {contrast}");
        }
        // And what is not a text, as the guidelines ask for.
        for (part, behind) in [
            (ui.matched, ui.surface),
            (ui.shortcut, ui.surface),
            (ui.shortcut, ui.highlight),
        ] {
            let contrast = contrast(part, behind);
            assert!(contrast >= 3.0, "{name}: {contrast}");
        }
    }
}

#[test]
fn the_scroll_bar_counts_the_pixels_of_the_rows_from_the_last_one() {
    let mut page = Page::over(LOW, Section::Shortcuts, "");
    let height = page.layout().view().height();
    let last = page.layout().last_offset() as usize;
    let mut rows = Rows(&mut page.view.open.as_mut().unwrap().layout);
    assert_eq!(u32::from(rows.rows()), height);
    for offset in [0, 100, last] {
        rows.scroll_to(offset);
        assert_eq!(rows.history(), History { rows: last, offset });
    }
}

#[test]
fn a_lower_window_keeps_in_view_where_the_keyboard_is_and_what_waits_for_its_keys() {
    let add = |page: &Page| page.layout().item(18, Item::Add).unwrap();
    let shows = |page: &Page| page.layout().view().contains(add(page));
    let mut page = Page::new(Section::Shortcuts, "");
    assert!(shows(&page) && add(&page).top > LOW.bottom);
    // With the mouse it waits for its keys, and stops waiting. The keyboard
    // does not show: the rows stay where they were.
    let room = add(&page);
    page.click(middle(room));
    page.click(middle(room));
    assert_eq!(page.focus(), (Part::Item(18, Item::Add), false));
    assert!(!page.view.is_waiting());
    page.view.place(LOW, 96, CELL);
    assert_eq!(page.layout().offset(), 0);
    page.view.place(AREA, 96, CELL);
    page.click(middle(room));
    assert!(page.view.is_waiting());
    page.view.place(LOW, 96, CELL);
    assert!(shows(&page));
    // With the keys, it shows.
    let mut page = Page::new(Section::Shortcuts, "");
    let label = page.open().rows[18].label.clone();
    page.go_to(&label, Item::Add);
    assert_eq!(page.layout().offset(), 0);
    page.view.place(LOW, 96, CELL);
    assert!(shows(&page));
}

#[test]
fn from_a_shortcut_that_a_row_does_not_have_the_keyboard_goes_to_its_last_one() {
    let [first, second, third] = [0, 1, 2].map(Item::Chord);
    assert_eq!(like(third, &[first, second, Item::Add]), second);
}

#[test]
fn what_the_list_covers_is_not_drawn_below_it() {
    let mut page = Page::new(Section::Appearance, "");
    // The list of the fonts is as long as the computer has fonts, and can go
    // above its box: the one of the languages always covers the next box.
    let below = page.room("Mode", Item::List);
    page.click(page.at("Language", Item::List));
    assert!(page.view.list.covers(below));
    page.view.cells.clear();
    page.draw_in(below);
    assert_eq!(page.view.cells.len(), 0);
}

#[test]
fn a_text_goes_where_its_room_says_and_ends_with_dots_if_it_does_not_fit() {
    /// A room, what the pen writes in it, and the texts that it has then,
    /// each one from a point.
    type Case<'a> = (
        Rect,
        &'a dyn Fn(&mut Pen<'_>, &mut Canvas<'_>, Rect),
        &'a [(&'a str, Point)],
    );
    let ink = Ink::new(UI.text, UI.surface).bold(true);
    let bold = FontStyle {
        bold: true,
        italic: false,
    };
    let mut font = font();
    let cell = font.cell();
    let (width, height) = (cell.width as i32, cell.height as i32);
    let (left, top) = (20, 50);
    // Five cells and a bit more, and two with four pixels on one side and
    // five on the other.
    let five = Rect::new(left, top, left + 5 * width + 3, top + height + 7);
    let two = Rect::new(left, top, left + 2 * width + 9, top + height);
    let lines = Rect::new(left, top, left + 8 * width, top + 5 * height);
    let cases: [Case<'_>; 4] = [
        (
            five,
            &|pen, canvas, room| pen.write(canvas, room, "Settings", ink),
            &[("Sett\u{2026}", Point::new(left, top + 3))],
        ),
        (
            five,
            &|pen, canvas, room| pen.write_centred(canvas, room, "Settings", ink),
            &[("Sett\u{2026}", Point::new(left, top + 3))],
        ),
        (
            two,
            &|pen, canvas, room| pen.write_centred(canvas, room, "72", ink),
            &[("72", Point::new(left + 4, top))],
        ),
        (
            lines,
            &|pen, canvas, room| {
                let text = ["Settings", "Reset"].map(str::to_owned);
                let below = pen.write_lines(canvas, room, &text, ink);
                assert_eq!(below.top, top + 2 * height);
            },
            &[
                ("Settings", Point::new(left, top)),
                ("Reset", Point::new(left, top + height)),
            ],
        ),
    ];
    for (room, write, texts) in cases {
        let written = drawn(|canvas| {
            canvas.fill(AREA, UI.surface);
            let (font, cells, ui) = (&mut font, &mut Vec::new(), &UI);
            write(&mut Pen { font, cells, ui }, canvas, room);
        });
        let expected = drawn(|canvas| {
            canvas.fill(AREA, UI.surface);
            for (text, at) in texts {
                let cells: Vec<_> = text::cells(text).collect();
                let canvas = &mut canvas.clipped(room);
                font.draw(canvas, *at, &cells, bold, UI.text, UI.surface);
            }
        });
        assert_same(&written, &expected, AREA, Rect::EMPTY);
    }
}

#[test]
fn the_corners_of_a_switch_are_round_and_an_outline_follows_the_ones_of_its_box() {
    assert_eq!(
        without_border(Rect::new(10, 20, 50, 60), 3),
        Rect::new(13, 23, 47, 57)
    );
    let mut page = Page::new(Section::Terminal, "session = false\n");
    let layout = page.layout().clone();
    let border = |color, thick, radius| Border {
        thick,
        color,
        radius,
    };
    let off = page.room("Restore the tabs when meiga starts", Item::Switch);
    let expected = drawn(|canvas| {
        canvas.fill(AREA, UI.surface);
        let border = border(UI.shortcut, 1, 10);
        draw_box(canvas, off, border, UI.surface, UI.surface);
        canvas.fill_rounded(layout.knob(off, false), 6, UI.shortcut, UI.surface);
    });
    assert_same(&page.draw(), &expected, off, Rect::EMPTY);
    // The corners of a box are of 4 pixels, and its outline is 3 around it.
    for (label, item, round) in [
        ("Default profile", Item::List, 7),
        ("Restore the tabs when meiga starts", Item::Switch, 13),
    ] {
        page.go_to(label, item);
        let room = page.room(label, item);
        let (outline, _) = layout.focus(room);
        let expected = drawn(|canvas| {
            canvas.fill(AREA, UI.surface);
            let border = border(UI.matched, 2, round);
            draw_box(canvas, outline, border, UI.surface, UI.surface);
        });
        assert_same(&page.draw(), &expected, outline, room);
    }
}

#[test]
fn the_borders_get_thicker_with_the_scale_and_what_they_hold_makes_room_for_them() {
    // At 300 % they are of 3 pixels, with corners of 12.
    let mut page = Page::new(Section::Appearance, "");
    page.view.place(AREA, 288, Size::new(21, 48));
    let chosen = page.room("Dark theme", Item::Card(0));
    let pixels = page.draw();
    for (by, color) in [(5, UI.matched), (6, theme::DEFAULT.palette.background)] {
        let at = Point::new(middle(chosen).x, chosen.top + by);
        assert_eq!(color_at(&pixels, at), pixel(color));
    }
    // A button lights up inside the border, as far from it as it is thick.
    // The corners of the outline of the keyboard reach the ones of the box.
    page.go_to("Font size", Item::Less);
    let less = page.room("Font size", Item::Less);
    page.view.moved(middle(less), page.now);
    let layout = page.layout().clone();
    let number = layout.number(page.row("Font size"));
    let expected = drawn(|canvas| {
        canvas.fill(AREA, UI.surface);
        let (outline, _) = layout.focus(number);
        for (room, thick, color, radius) in
            [(outline, 6, UI.matched, 21), (number, 3, UI.border, 12)]
        {
            let border = Border {
                thick,
                color,
                radius,
            };
            draw_box(canvas, room, border, UI.surface, UI.surface);
        }
        let lit = without_border(less, 6);
        canvas.fill_rounded(lit, 9, UI.highlight, UI.surface);
        draw_minimize(canvas, layout.glyph(less), 3, UI.text);
    });
    assert_same(&page.draw(), &expected, less, Rect::EMPTY);
}
