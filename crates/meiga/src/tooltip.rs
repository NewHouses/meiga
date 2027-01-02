//! The tooltips of the buttons of the bar (subphase 8.3, ADR 0054): once the
//! pointer stays on a button for the hover time of Windows, a box below the
//! bar says what the button does, and its shortcut, as the buttons of
//! Windows Terminal and the ones of the title bars of Windows 11 do. It
//! hides when the pointer leaves the button, or a button of the mouse goes
//! down, and then it does not show again until the pointer leaves the
//! button. meiga draws it inside the window, over the terminal, in the
//! colours of its theme; where it goes is `meiga_core::ui::tooltip`.
//!
//! It only draws what changes: its box when it shows, and what it covered
//! when it hides.

use std::mem;
use std::time::{Duration, Instant};

use meiga_core::geometry::{Point, Rect};
use meiga_core::text::{self, CellChar};
use meiga_core::theme::{self, Ui};
use meiga_core::ui::tooltip::Layout;
use meiga_render::{Canvas, Font, FontStyle};
use meiga_win::window::DEFAULT_HOVER_TIME;

/// The tooltip of the part of the window that the pointer is on, if that
/// part has one: `K` says which part.
pub struct Tooltip<K> {
    /// How long the pointer stays on a part before its tip shows: until the
    /// window says the hover time of Windows, its default value.
    delay: Duration,
    /// The part with a tip that the pointer is on, if it is on one.
    on: Option<K>,
    state: State,
    /// The areas that changed since the last frame.
    damage: Vec<Rect>,
    /// The cells of the text, kept to avoid an allocation for each frame.
    cells: Vec<CellChar>,
    /// The colours of the window, of its theme.
    ui: Ui,
}

/// What the tip of the part that the pointer is on does.
enum State {
    /// Nothing: the pointer is on no part with a tip, or a button of the
    /// mouse went down on it, or its tip has nothing to say.
    Idle,
    /// It waits for the pause of the pointer to end then, once a frame has
    /// said when.
    Waiting(Option<Instant>),
    /// It shows its text there.
    Shown { text: String, layout: Layout },
}

impl<K: Copy + Eq> Tooltip<K> {
    /// A tooltip that does not show, in the colours of the default theme.
    pub const fn new() -> Self {
        Self {
            delay: DEFAULT_HOVER_TIME,
            on: None,
            state: State::Idle,
            damage: Vec::new(),
            cells: Vec::new(),
            ui: theme::DEFAULT.ui,
        }
    }

    /// The pointer stays `delay` on a part before its tip shows: the hover
    /// time of Windows.
    pub const fn set_delay(&mut self, delay: Duration) {
        self.delay = delay;
    }

    /// The colours of the window are `ui` from now on: the tip that shows
    /// is drawn again.
    pub fn set_ui(&mut self, ui: Ui) {
        if mem::replace(&mut self.ui, ui) != ui
            && let State::Shown { layout, .. } = &self.state
        {
            let tip = layout.tip();
            self.add_damage(tip);
        }
    }

    /// The pointer is on `key`, a part with a tip, or on none, from now on.
    /// On another part, the tip that shows hides, and the one of `key`
    /// waits for the pointer to stay; on the same one, nothing changes:
    /// after a button of the mouse went down on it, its tip does not show
    /// until the pointer leaves it.
    pub fn hover(&mut self, key: Option<K>) {
        if mem::replace(&mut self.on, key) == key {
            return;
        }
        self.hide();
        self.state = if key.is_some() {
            State::Waiting(None)
        } else {
            State::Idle
        };
    }

    /// The pointer moved on the part that it is on. As in Windows Terminal,
    /// whose tooltips show once the pointer stays still on a button for the
    /// pause, a tip that waits starts its pause again, with the next frame;
    /// one that shows stays, and one that a button dismissed does not wait.
    pub fn moved(&mut self) {
        if matches!(self.state, State::Waiting(Some(_))) {
            self.state = State::Waiting(None);
        }
    }

    /// A button of the mouse went down: the tip of the part that the
    /// pointer is on hides, or does not show, and does not show until the
    /// pointer leaves the part.
    pub fn dismiss(&mut self) {
        self.hide();
        self.state = State::Idle;
    }

    /// The parts may have moved, or what their tips say may have changed:
    /// the tip that shows takes what `content` gives for its part now, and
    /// is drawn again if that changed, or hides if it gives nothing. A tip
    /// that waits goes on waiting.
    pub fn refresh(&mut self, content: impl FnOnce(K) -> Option<(String, Layout)>) {
        let (State::Shown { text, layout }, Some(key)) = (&self.state, self.on) else {
            return;
        };
        match content(key) {
            Some((new_text, new_layout)) if new_text == *text && new_layout == *layout => {}
            Some((text, layout)) => {
                self.hide();
                self.add_damage(layout.tip());
                self.state = State::Shown { text, layout };
            }
            None => {
                self.hide();
            }
        }
    }

    /// At `now`, shows the tip of the part that the pointer stayed on for
    /// the pause, with the text and the place that `content` gives for it,
    /// if it gives them. Returns when to come back: when the pause ends, if
    /// it has not ended.
    pub fn tick(
        &mut self,
        now: Instant,
        content: impl FnOnce(K) -> Option<(String, Layout)>,
    ) -> Option<Instant> {
        let (State::Waiting(due), Some(key)) = (&self.state, self.on) else {
            return None;
        };
        // The pause starts with the first frame after the pointer came, or
        // moved.
        let due = due.or_else(|| now.checked_add(self.delay));
        if let Some(due) = due.filter(|&due| now < due) {
            self.state = State::Waiting(Some(due));
            return Some(due);
        }
        self.state = State::Idle;
        if let Some((text, layout)) = content(key) {
            self.add_damage(layout.tip());
            self.state = State::Shown { text, layout };
        }
        None
    }

    /// The part whose tip shows, or waits for the pause of the pointer, if
    /// there is one.
    pub fn part(&self) -> Option<K> {
        self.on.filter(|_| !matches!(self.state, State::Idle))
    }

    /// Whether a frame has to come: the tip showed or hid, or the pointer
    /// came onto a part, or moved on it, and no frame counts its pause yet.
    pub fn wants_frame(&self) -> bool {
        self.has_damage() || matches!(self.state, State::Waiting(None))
    }

    /// Whether some area changed since the last frame.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty()
    }

    /// Gives `damage` the areas that changed since the last frame.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        for area in self.damage.drain(..) {
            damage(area);
        }
    }

    /// Whether a tip shows.
    pub const fn is_shown(&self) -> bool {
        matches!(self.state, State::Shown { .. })
    }

    /// The text and the place of the tip that shows, if one does.
    #[cfg(test)]
    pub fn shown(&self) -> Option<(&str, &Layout)> {
        match &self.state {
            State::Shown { text, layout } => Some((text, layout)),
            State::Idle | State::Waiting(_) => None,
        }
    }

    /// Draws the part of the tip that is inside the clip of `canvas`, with
    /// `font`, the one whose cells gave its place, if one shows: its border,
    /// with its corners rounded over what is below it, which has to be
    /// drawn first, its background, and its text.
    pub fn draw(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        let Self {
            state, cells, ui, ..
        } = self;
        let State::Shown { text, layout } = state else {
            return;
        };
        let tip = layout.tip();
        if !canvas.clip().intersects(tip) {
            return;
        }
        let (radius, border) = (layout.radius(), layout.border());
        canvas.fill_rounded_over(tip, radius, ui.border);
        // The border is a few pixels.
        let inside = border as i32;
        canvas.fill_rounded(
            Rect::new(
                tip.left + inside,
                tip.top + inside,
                tip.right - inside,
                tip.bottom - inside,
            ),
            radius.saturating_sub(border),
            ui.surface,
            ui.border,
        );
        let room = layout.text();
        if room.is_empty() {
            return;
        }
        let cell = font.cell();
        let columns = room.width() / cell.width.max(1);
        // A line below the other, each one cut to the room; the ones that
        // do not fit below it are left out.
        let mut top = room.top;
        for line in text.split('\n') {
            if top >= room.bottom {
                break;
            }
            text::fit(line, columns as usize, cells);
            font.draw(
                &mut canvas.clipped(room),
                Point::new(room.left, top),
                cells,
                FontStyle::REGULAR,
                ui.text,
                ui.surface,
            );
            top = top.saturating_add_unsigned(cell.height);
        }
    }

    /// Hides the tip that shows, if one does.
    fn hide(&mut self) {
        if let State::Shown { layout, .. } = &self.state {
            let tip = layout.tip();
            self.state = State::Idle;
            self.add_damage(tip);
        }
    }

    /// `area` changed: the next frame draws it, unless it draws an area
    /// around it already.
    fn add_damage(&mut self, area: Rect) {
        if !area.is_empty() && !self.damage.iter().any(|damage| damage.contains(area)) {
            self.damage.push(area);
        }
    }
}
#[cfg(test)]
mod tests {
    use meiga_core::color::Rgb;
    use meiga_core::geometry::Size;
    use meiga_render::{FontSystem, pixel};

    use super::*;
    use crate::view::FONT_FAMILIES;

    const PAUSE: Duration = Duration::from_millis(400);
    const BAR: Rect = Rect::new(0, 0, 400, 40);

    fn tooltip() -> Tooltip<u8> {
        let mut tooltip = Tooltip::new();
        tooltip.set_delay(PAUSE);
        tooltip
    }

    /// The tip of the part `key`, a button 40 pixels wide from x = 40 * key,
    /// with cells of 7 x 16.
    fn content(key: u8) -> Option<(String, Layout)> {
        let text = format!("Button {key}");
        let left = 40 * i32::from(key);
        let part = Rect::new(left, 4, left + 40, 40);
        let layout = Layout::new(text.len(), 96, Size::new(7, 16), part, BAR);
        Some((text, layout))
    }

    fn damage(tooltip: &mut Tooltip<u8>) -> Vec<Rect> {
        let mut areas = Vec::new();
        tooltip.take_damage(&mut |area| areas.push(area));
        areas
    }

    #[test]
    fn a_tip_shows_once_the_pointer_stays_on_its_part() {
        let mut tooltip = tooltip();
        let now = Instant::now();
        assert_eq!(tooltip.tick(now, content), None);
        tooltip.hover(Some(1));
        // A frame has to start the pause, and then comes back at its end.
        assert!(tooltip.wants_frame());
        assert_eq!(tooltip.tick(now, content), Some(now + PAUSE));
        assert!(!tooltip.wants_frame());
        let almost = now + PAUSE - Duration::from_millis(1);
        assert_eq!(tooltip.tick(almost, content), Some(now + PAUSE));
        assert!(tooltip.shown().is_none());
        assert_eq!(tooltip.tick(now + PAUSE, content), None);
        let tip = content(1).unwrap().1;
        assert_eq!(tooltip.shown(), Some(("Button 1", &tip)));
        assert!(tooltip.wants_frame());
        assert_eq!(damage(&mut tooltip), [tip.tip()]);
        // On the same part, nothing changes.
        tooltip.hover(Some(1));
        assert!(!tooltip.wants_frame());
        assert_eq!(tooltip.tick(now + 2 * PAUSE, content), None);
        // On another part, it hides, and the other one waits.
        tooltip.hover(Some(2));
        assert_eq!(damage(&mut tooltip), [tip.tip()]);
        assert!(tooltip.shown().is_none());
        let later = now + 3 * PAUSE;
        assert_eq!(tooltip.tick(later, content), Some(later + PAUSE));
        // Out of the parts, nothing waits any more.
        tooltip.hover(None);
        assert!(!tooltip.wants_frame());
        assert_eq!(tooltip.tick(later + PAUSE, content), None);
        assert!(tooltip.shown().is_none());
        assert!(damage(&mut tooltip).is_empty());
    }

    #[test]
    fn a_move_on_its_part_starts_the_pause_again() {
        let mut tooltip = tooltip();
        let now = Instant::now();
        tooltip.hover(Some(1));
        assert_eq!(tooltip.tick(now, content), Some(now + PAUSE));
        // Before the pause ends, a move on the part starts it again, with
        // the next frame.
        tooltip.moved();
        assert!(tooltip.wants_frame());
        let later = now + PAUSE / 2;
        assert_eq!(tooltip.tick(later, content), Some(later + PAUSE));
        assert_eq!(tooltip.tick(now + PAUSE, content), Some(later + PAUSE));
        assert!(tooltip.shown().is_none());
        assert_eq!(tooltip.tick(later + PAUSE, content), None);
        assert!(tooltip.shown().is_some());
        // Once it shows, it stays.
        damage(&mut tooltip);
        tooltip.moved();
        assert!(tooltip.shown().is_some());
        assert!(!tooltip.wants_frame());
        // After a button went down, a move does not make it wait.
        let mut tooltip = self::tooltip();
        tooltip.hover(Some(1));
        tooltip.tick(now, content);
        tooltip.dismiss();
        tooltip.moved();
        assert!(!tooltip.wants_frame());
        assert_eq!(tooltip.tick(now + PAUSE, content), None);
        assert!(tooltip.shown().is_none());
    }

    #[test]
    fn a_tip_without_text_does_not_show() {
        let mut tooltip = tooltip();
        let now = Instant::now();
        tooltip.hover(Some(1));
        tooltip.tick(now, content);
        assert_eq!(tooltip.tick(now + PAUSE, |_| None), None);
        assert!(tooltip.shown().is_none());
        assert!(!tooltip.wants_frame());
        // Nor waits again while the pointer stays.
        tooltip.hover(Some(1));
        assert!(!tooltip.wants_frame());
        // Without a pause, it shows at the first frame.
        tooltip.set_delay(Duration::ZERO);
        tooltip.hover(Some(2));
        assert_eq!(tooltip.tick(now, content), None);
        assert_eq!(tooltip.shown().map(|(text, _)| text), Some("Button 2"));
    }

    #[test]
    fn a_button_that_goes_down_hides_it_until_the_pointer_leaves_its_part() {
        let mut tooltip = tooltip();
        let now = Instant::now();
        tooltip.hover(Some(1));
        tooltip.tick(now, content);
        tooltip.tick(now + PAUSE, content);
        let tip = damage(&mut tooltip);
        tooltip.dismiss();
        assert_eq!(damage(&mut tooltip), tip);
        assert!(tooltip.shown().is_none());
        // While the pointer stays on the part, or comes back to it from
        // nowhere, it does not wait.
        tooltip.hover(Some(1));
        assert!(!tooltip.wants_frame());
        assert_eq!(tooltip.tick(now + 2 * PAUSE, content), None);
        tooltip.hover(None);
        tooltip.hover(Some(1));
        assert!(tooltip.wants_frame());
        // While it waits, a button that goes down stops it, until the
        // pointer goes to another part.
        tooltip.dismiss();
        assert!(!tooltip.wants_frame());
        tooltip.hover(Some(1));
        assert!(!tooltip.wants_frame());
        tooltip.hover(Some(2));
        assert!(tooltip.wants_frame());
        // With nothing that waits or shows, nothing is dismissed.
        let mut tooltip = self::tooltip();
        tooltip.dismiss();
        tooltip.hover(Some(1));
        assert!(tooltip.wants_frame());
    }

    #[test]
    fn a_tip_that_shows_follows_its_part_and_what_it_says() {
        let mut tooltip = tooltip();
        let now = Instant::now();
        // Nothing shows: nothing changes.
        tooltip.refresh(|_| panic!("nothing to refresh"));
        assert!(!tooltip.wants_frame());
        tooltip.hover(Some(1));
        tooltip.tick(now, content);
        // Nor while it waits: the pause goes on.
        tooltip.refresh(|_| panic!("nothing to refresh"));
        assert_eq!(tooltip.tick(now, content), Some(now + PAUSE));
        tooltip.tick(now + PAUSE, content);
        let tip = content(1).unwrap().1.tip();
        assert_eq!(damage(&mut tooltip), [tip]);
        // The same: nothing is drawn again.
        tooltip.refresh(content);
        assert!(!tooltip.wants_frame());
        // At once where its part is now, or with what it says now.
        tooltip.refresh(|_| content(3));
        let (text, layout) = content(3).unwrap();
        assert_eq!(tooltip.shown(), Some((text.as_str(), &layout)));
        assert_eq!(damage(&mut tooltip), [tip, layout.tip()]);
        tooltip.refresh(|_| Some(("Restore down".to_owned(), layout.clone())));
        assert_eq!(tooltip.shown(), Some(("Restore down", &layout)));
        assert_eq!(damage(&mut tooltip), [layout.tip()]);
        // Without anything to say, it hides, until the pointer comes back.
        tooltip.refresh(|_| None);
        assert!(tooltip.shown().is_none());
        assert_eq!(damage(&mut tooltip), [layout.tip()]);
        tooltip.hover(Some(1));
        assert!(!tooltip.wants_frame());
    }

    #[test]
    fn it_draws_its_border_its_background_and_its_text_over_what_is_below() {
        const BELOW: Rgb = Rgb::new(0x10, 0x20, 0x30);
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let mut tooltip = tooltip();
        let ui = theme::NOITE.ui;
        tooltip.set_ui(ui);
        tooltip.set_delay(Duration::ZERO);
        let text = "New tab (Ctrl+Shift+T)";
        let layout = Layout::new(text.len(), 96, cell, Rect::new(100, 4, 140, 40), BAR);
        tooltip.hover(Some(1));
        tooltip.tick(Instant::now(), |_| Some((text.to_owned(), layout.clone())));
        let size = Size::new(400, 120);
        let mut pixels = vec![pixel(BELOW); size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        tooltip.draw(&mut canvas, &mut font);
        let at = |x: i32, y: i32| pixels[y as usize * 400 + x as usize];
        let tip = layout.tip();
        let middle = (tip.left + tip.right) / 2;
        // The corners leave what is below them; the border goes around a
        // background, and the text is in its colour on it.
        assert_eq!(at(tip.left, tip.top), pixel(BELOW));
        assert_eq!(at(tip.right - 1, tip.bottom - 1), pixel(BELOW));
        assert_eq!(at(middle, tip.top), pixel(ui.border));
        assert_eq!(at(tip.left, (tip.top + tip.bottom) / 2), pixel(ui.border));
        assert_eq!(
            at(tip.right - 1, (tip.top + tip.bottom) / 2),
            pixel(ui.border)
        );
        assert_eq!(at(middle, tip.bottom - 1), pixel(ui.border));
        assert_eq!(at(tip.left + 2, tip.top + 2), pixel(ui.surface));
        let room = layout.text();
        let ink = (room.top..room.bottom)
            .flat_map(|y| (room.left..room.right).map(move |x| (x, y)))
            .filter(|&(x, y)| at(x, y) == pixel(ui.text))
            .count();
        assert!(ink > 0);
        // Nothing outside it.
        assert_eq!(at(tip.left - 1, tip.top + 5), pixel(BELOW));
        assert_eq!(at(tip.right, tip.top + 5), pixel(BELOW));
        assert_eq!(at(middle, tip.bottom), pixel(BELOW));
        // Nor outside the clip: the bar, above it.
        let mut other = vec![pixel(BELOW); size.area() as usize];
        let mut canvas = Canvas::new(&mut other, size, 400).unwrap();
        tooltip.draw(&mut canvas.clipped(BAR), &mut font);
        assert!(other.iter().all(|&value| value == pixel(BELOW)));
        // Another theme draws it again.
        damage(&mut tooltip);
        tooltip.set_ui(ui);
        assert!(damage(&mut tooltip).is_empty());
        tooltip.set_ui(theme::LOUSA.ui);
        assert_eq!(damage(&mut tooltip), [tip]);
    }

    #[test]
    fn in_a_window_narrower_than_it_its_text_is_cut() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let mut tooltip = tooltip();
        tooltip.set_delay(Duration::ZERO);
        let text = "New tab (Ctrl+Shift+T)";
        // A window 100 pixels wide, whose sides leave 92 for the tip.
        let bar = Rect::new(0, 0, 100, 40);
        let layout = Layout::new(text.len(), 96, cell, Rect::new(40, 4, 80, 40), bar);
        let columns = (layout.text().width() / cell.width) as usize;
        assert!(columns > 1 && columns < text.len());
        tooltip.hover(Some(1));
        tooltip.tick(Instant::now(), |_| Some((text.to_owned(), layout.clone())));
        let size = Size::new(100, 120);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 100).unwrap();
        tooltip.draw(&mut canvas, &mut font);
        // The cells that fit, the last one an ellipsis.
        assert_eq!(tooltip.cells.len(), columns);
        assert_eq!(
            tooltip.cells.last().copied(),
            text::cells("\u{2026}").next()
        );
    }

    #[test]
    fn its_lines_go_one_below_the_other_as_far_as_they_fit() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let mut tooltip = tooltip();
        tooltip.set_delay(Duration::ZERO);
        // Room for two lines of three, as the one of a link low in the
        // terminal: the third one is left out.
        let at = Rect::new(10, 10, 10 + cell.width as i32, 10 + cell.height as i32);
        let layout = Layout::near(12, 2, 96, cell, at, Rect::new(0, 0, 400, 200));
        assert_eq!(layout.text().height(), 2 * cell.height);
        tooltip.hover(Some(1));
        tooltip.tick(Instant::now(), |_| {
            Some(("first line\nsecond line\nthird".to_owned(), layout.clone()))
        });
        let size = Size::new(400, 200);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        tooltip.draw(&mut canvas, &mut font);
        let room = layout.text();
        let text_colour = pixel(theme::DEFAULT.ui.text);
        let ink = |top: i32| {
            (top..top + cell.height as i32)
                .flat_map(|y| (room.left..room.right).map(move |x| (x, y)))
                .filter(|&(x, y)| pixels[y as usize * 400 + x as usize] == text_colour)
                .count()
        };
        assert!(ink(room.top) > 0);
        assert!(ink(room.top + cell.height as i32) > 0);
        // The last line that it drew is the second one.
        assert_eq!(
            tooltip.cells,
            text::cells("second line").collect::<Vec<_>>()
        );
    }
}
