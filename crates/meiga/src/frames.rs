//! The frame flow: what changed, when to draw it, and how it reaches the
//! window.

use std::mem;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

use meiga_core::color::Rgb;
use meiga_core::config::MaxFps;
use meiga_core::damage::Damage;
use meiga_core::geometry::{Rect, Size};
use meiga_core::pacing::{self, Flood, FramePacer, Pace};
use meiga_core::text;
use meiga_render::{Canvas, Fit, Surface, WindowDc};
use meiga_win::HDC;
use meiga_win::event::HandlerError;
use meiga_win::window::{self, Window};

use crate::trace::{Cause, Kind, Record, Trace};

/// The colour of the marks: magenta, which nothing else uses.
const MARK_COLOR: Rgb = Rgb::new(0xff, 0x00, 0xff);
const MARK_THICKNESS: u32 = 1;

/// The area that a scene gives when all of it changed: the whole window,
/// whatever its size.
pub const ALL: Rect = Rect::new(0, 0, i32::MAX, i32::MAX);

/// Rows of text of a scene that moved since the last frame, one below the
/// other, as when the text scrolls, and what changed with them (ADR 0060). All
/// of it, but the numbers of the rows, is in pixels of the window.
#[derive(Debug, Default)]
pub struct Moved {
    /// The top of the first row, and the height of each one.
    pub top: u32,
    pub height: u32,
    /// For each row, the one whose pixels it takes: itself, if it did not
    /// move, or none if all of it has to be drawn. The pixels move from one
    /// side of the window to the other.
    pub origins: Vec<Option<u16>>,
    /// What has to be drawn once they have moved.
    pub stale: Damage,
    /// What is not as the window shows it.
    pub changes: Damage,
    /// The part of the window that can scroll, how many rows of pixels down,
    /// or up if it is negative, and what is still not as the window shows it
    /// after that; if it is worth it.
    pub scroll: Option<(Rect, i32)>,
    pub unscrolled: Damage,
}

impl Moved {
    /// Forgets what moved, and keeps its memory.
    pub fn clear(&mut self) {
        self.origins.clear();
        self.stale.clear();
        self.changes.clear();
        self.scroll = None;
        self.unscrolled.clear();
    }
}

/// What the window shows.
pub trait Scene {
    /// Brings the scene up to date before a frame, at `now`: gives `damage`
    /// the areas that changed, and `window` what else it shows, such as its
    /// title. Returns when it has to be brought up to date again, even if
    /// nothing else changes, if it has to: for example, when the cursor
    /// blinks.
    fn update(
        &mut self,
        window: &Window,
        now: Instant,
        damage: &mut dyn FnMut(Rect),
    ) -> Option<Instant> {
        let _ = (window, now, damage);
        None
    }

    /// The rows of text that moved in the last update, which the frame moves
    /// instead of drawing them again: if some did, it gives them to `moved`,
    /// with what changed with them, which the update did not give, and
    /// returns `true`.
    fn take_moved(&mut self, moved: &mut Moved) -> bool {
        let _ = moved;
        false
    }

    /// How many times the output that the last update shows went over the
    /// whole screen: from two on, some of it was never on the window.
    fn screens_passed(&self) -> usize {
        0
    }

    /// While the window is minimized, or cannot be seen (subphase 8.6),
    /// nothing is drawn, and the scene is not brought up to date: does at
    /// `now` only what cannot wait until the user sees it again, such as
    /// answering the program, or giving `window` its title. Returns when it
    /// has to do it again, if it has to.
    fn update_hidden(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        let _ = (window, now);
        None
    }

    /// Draws everything that is inside the clip rectangle of `canvas`. It
    /// takes `&mut self` because drawing can fill caches, such as the one of
    /// the glyphs.
    fn draw(&mut self, canvas: &mut Canvas<'_>);
}

/// The framebuffer, and the decisions about when to draw it and what to
/// present.
///
/// The window shows the framebuffer, except in the areas of `damage`: they
/// changed, and the next frame composes them and presents them. The frames
/// follow the pacer: at most one per interval, and the first change after a
/// pause at once. Each frame first brings the scene up to date
/// ([`Scene::update`]), which adds the areas that changed in it, and it
/// counts for the pacer even if none did.
///
/// When the text of the scene scrolled, the frame moves its rows in the
/// framebuffer, and in the window, and composes and presents only what is new
/// ([`Scene::take_moved`]).
pub struct Frames {
    surface: Surface,
    /// Where the frames are presented: the device context of the window,
    /// from the first frame. If Windows does not take a frame, the next one
    /// gets it again.
    target: Option<WindowDc>,
    damage: Damage,
    /// What the frame composes: `damage`, and what the rows that moved left
    /// to draw.
    stale: Damage,
    /// The rows that moved in the last update of the scene.
    moved: Moved,
    pacer: FramePacer,
    /// Whether the output goes by too fast to read, with fewer frames.
    flood: Flood,
    /// The scene changed, and it gives the areas when it is brought up to
    /// date: there has to be a frame, even if `damage` is empty.
    changed: bool,
    /// When the scene has to be brought up to date again, as it asked.
    due: Option<Instant>,
    /// The window is minimized: nothing is drawn (ADR 0009).
    minimized: bool,
    /// The window cannot be seen, although it is not minimized: it is on
    /// another virtual desktop, or the session is locked or disconnected
    /// (subphase 8.6). Nothing is drawn either.
    unseen: bool,
    /// Whether the user is moving or resizing the window.
    live_resize: bool,
    /// With `--marks`, the areas that the last frame presented, which have
    /// a border in the window.
    marks: Option<Vec<Rect>>,
    trace: Option<Trace>,
}

impl Frames {
    /// The framebuffer of `window`, with `scene` composed in it, and with
    /// the marks if `marks`.
    pub fn new(
        window: &Window,
        scene: &mut dyn Scene,
        trace: Option<Trace>,
        marks: bool,
    ) -> Result<Self, HandlerError> {
        let mut frames = Self {
            surface: Surface::new(window.client_size()?)?,
            target: None,
            damage: Damage::new(),
            stale: Damage::new(),
            moved: Moved::default(),
            pacer: FramePacer::new(),
            flood: Flood::new(),
            changed: false,
            due: None,
            minimized: false,
            unseen: false,
            live_resize: false,
            marks: marks.then(Vec::new),
            trace,
        };
        frames.compose_all(window, scene)?;
        // The first paint of the window copies all of it.
        frames.damage.clear();
        frames.wait_for_scene(window)?;
        Ok(frames)
    }

    pub fn size(&self) -> Size {
        self.surface.size()
    }

    /// Whether nothing is drawn: the window is minimized, or it cannot be
    /// seen.
    const fn is_hidden(&self) -> bool {
        self.minimized || self.unseen
    }

    /// The user did something in the window at `now`: the frames come at
    /// their usual pace for a while, also the one that waits, although the
    /// output goes by too fast to read.
    pub fn touched(&mut self, window: &Window, now: Instant) -> Result<(), HandlerError> {
        self.flood.touched(now);
        if let Some(delay) = self.pacer.hurry(now, self.interval(now)) {
            window.start_frame_timer(delay)?;
        }
        Ok(())
    }

    /// The interval between frames at `now`.
    fn interval(&self, now: Instant) -> Duration {
        self.flood.interval(now, interval())
    }

    /// `area` of the scene changed: the next frame draws it.
    pub fn damage(&mut self, area: Rect) {
        let area = area.intersection(Rect::from_size(self.surface.size()));
        if !area.is_empty() {
            self.damage.add(area);
        }
    }

    /// The scene changed: a frame brings it up to date and draws what
    /// changed in it, as [`Frames::request`].
    pub fn changed(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        self.changed = true;
        self.request(window, scene)
    }

    /// Draws what changed, now or with the frame timer, as the pacer says.
    pub fn request(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        if self.is_hidden() {
            return self.while_hidden(window, scene);
        }
        if self.damage.is_empty() && !self.changed {
            return self.wait_for_scene(window);
        }
        let now = Instant::now();
        match self.pacer.request(now, self.interval(now)) {
            Pace::Now => self.draw(window, scene, Cause::Now),
            Pace::After(delay) => Ok(window.start_frame_timer(delay)?),
            Pace::Scheduled => Ok(()),
        }
    }

    /// The frame timer is due: draws what changed or, if no frame was
    /// waiting, the scene asked for this moment, which is a change like any
    /// other. While nothing is drawn, the scene does what cannot wait.
    pub fn timer(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        if self.pacer.is_scheduled() {
            return self.draw(window, scene, Cause::Timer);
        }
        self.due = None;
        self.changed(window, scene)
    }

    /// Starts the frame timer for the first moment that the pacer allows,
    /// even if nothing changed: for the benchmarks, which draw a frame each
    /// time, and for a new scale, whose frame comes after the new size of the
    /// window.
    pub fn schedule(&mut self, window: &Window) -> Result<(), HandlerError> {
        if self.is_hidden() {
            return Ok(());
        }
        let now = Instant::now();
        let delay = match self.pacer.request(now, self.interval(now)) {
            Pace::Now => Duration::ZERO,
            Pace::After(delay) => delay,
            Pace::Scheduled => return Ok(()),
        };
        Ok(window.start_frame_timer(delay)?)
    }

    /// The scene has to be brought up to date at `due`, too, as it would have
    /// asked if it had been brought up to date now: the frame timer comes
    /// then, if no frame comes before. No frame now: it would count for the
    /// pacer, and the next change would wait for the interval. While nothing
    /// is drawn, the scene does what cannot wait, and asks.
    pub fn wake_at(
        &mut self,
        window: &Window,
        due: Instant,
        scene: &mut dyn Scene,
    ) -> Result<(), HandlerError> {
        if self.is_hidden() {
            return self.while_hidden(window, scene);
        }
        self.due = Some(self.due.map_or(due, |current| current.min(due)));
        self.wait_for_scene(window)
    }

    /// The window changed size, or it was minimized or restored.
    pub fn resized(
        &mut self,
        window: &Window,
        size: Size,
        minimized: bool,
        scene: &mut dyn Scene,
    ) -> Result<(), HandlerError> {
        if minimized {
            // Nothing is drawn while the window is minimized: the changes
            // wait in `damage`, and in the scene, which is not brought up to
            // date until the window is restored, except for what cannot wait.
            self.minimized = true;
            return self.hide(window, scene);
        }
        let restored = mem::take(&mut self.minimized);
        if size == self.surface.size() && !restored {
            return Ok(());
        }
        // While the user resizes the window, the memory grows with room to
        // spare, so that it is not allocated again at every step.
        let fit = if self.live_resize {
            Fit::Room
        } else {
            Fit::Exact
        };
        self.surface.resize(size, fit)?;
        if self.unseen {
            // As a new connection of the Remote Desktop can give, before the
            // session is unlocked: the whole window is composed when the user
            // can see it.
            return Ok(());
        }
        if restored {
            self.reveal(window, scene)
        } else {
            self.compose_all(window, scene)?;
            // Windows asks to paint (WM_PAINT) the parts of the window that
            // are new. The changes in the rest still have to be presented.
            self.request(window, scene)
        }
    }

    /// The user can no longer see the window, although it is not minimized,
    /// or can again (`unseen`): it went to another virtual desktop, or the
    /// session was locked or disconnected (subphase 8.6). Meanwhile nothing
    /// is drawn, as while the window is minimized; then the whole window is
    /// composed and painted once, as when it is restored.
    pub fn set_unseen(
        &mut self,
        window: &Window,
        unseen: bool,
        scene: &mut dyn Scene,
    ) -> Result<(), HandlerError> {
        if unseen == self.unseen {
            return Ok(());
        }
        let hidden = self.is_hidden();
        self.unseen = unseen;
        if unseen {
            return if hidden {
                Ok(())
            } else {
                self.hide(window, scene)
            };
        }
        if self.minimized {
            return Ok(());
        }
        self.reveal(window, scene)
    }

    /// Nothing is drawn from now on: the frame that was waiting does not
    /// come, and the scene does what cannot wait.
    fn hide(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        window.stop_frame_timer();
        self.pacer.cancel();
        self.while_hidden(window, scene)
    }

    /// The user sees the window again: the whole framebuffer is composed
    /// with the scene up to date, and the whole window painted from it.
    fn reveal(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        self.compose_all(window, scene)?;
        // There is nothing else to present. Windows already asks for that
        // paint after a restore; asking again costs nothing, and meiga does
        // not depend on it.
        self.damage.clear();
        if let Some(marks) = &mut self.marks {
            marks.clear();
        }
        window.invalidate(None);
        // The frame timer may still be set for what the scene had to do
        // while nothing was drawn: now it is for the frames.
        window.stop_frame_timer();
        self.wait_for_scene(window)
    }

    pub fn size_move_started(&mut self) {
        self.live_resize = true;
    }

    /// The user finished moving or resizing the window: the framebuffer
    /// gives back the memory that it does not need.
    pub fn size_move_ended(
        &mut self,
        window: &Window,
        scene: &mut dyn Scene,
    ) -> Result<(), HandlerError> {
        self.live_resize = false;
        if self.surface.resize(self.surface.size(), Fit::Exact)? && !self.is_hidden() {
            // New memory, without the pixels: compose it again. The window
            // already shows the same thing, except what changed in the scene
            // meanwhile, which the next frame presents.
            self.compose_all(window, scene)?;
            return self.request(window, scene);
        }
        Ok(())
    }

    /// Windows asks to paint `area` of the window (WM_PAINT): it is copied
    /// from the framebuffer.
    pub fn paint(&mut self, dc: HDC, area: Rect) -> Result<(), HandlerError> {
        let start = Instant::now();
        // If it fails, that area is wrong until it is painted again, which
        // is no reason to stop meiga.
        let _ = self.surface.paint(dc, area);
        let present = start.elapsed();
        let area = area.intersection(Rect::from_size(self.surface.size()));
        log(
            &mut self.trace,
            &Record {
                kind: Kind::Paint,
                cause: None,
                at: start,
                interval: interval(),
                size: self.surface.size(),
                rects: &[area],
                composed: 0,
                scrolled: 0,
                compose: Duration::ZERO,
                present,
            },
        )
    }

    /// Composes the areas that changed and presents them.
    fn draw(
        &mut self,
        window: &Window,
        scene: &mut dyn Scene,
        cause: Cause,
    ) -> Result<(), HandlerError> {
        // The frame can come before its timer, when the timer is late.
        window.stop_frame_timer();
        if self.is_hidden() {
            self.pacer.cancel();
            return Ok(());
        }
        let start = Instant::now();
        let moved = self.update(window, scene, start, true);
        // The frame counts even if nothing changed: otherwise, output that
        // changes nothing on the screen, such as the same title again and
        // again, would bring the scene up to date each time that it wakes
        // the window up, without the interval in between.
        self.pacer.updated(start);
        if self.damage.is_empty() && !moved {
            return self.wait_for_scene(window);
        }

        self.stale.clone_from(&self.damage);
        if moved {
            self.move_rows();
        }
        let everything = Rect::from_size(self.surface.size());
        if self.stale.rects().contains(&everything) {
            self.surface.straighten();
        }
        let mut canvas = self.surface.canvas();
        for &area in self.stale.rects() {
            scene.draw(&mut canvas.clipped(area));
        }
        cover_frame(&mut canvas, window.frame_rows(), self.stale.rects());
        let composed = Instant::now();

        let presented = self.present(window, moved);
        let present = composed.elapsed();
        let scrolled = match presented {
            Ok(scrolled) => scrolled,
            Err(_) => {
                // Windows did not take the pixels, for example because the
                // session is locked or disconnected: paint the whole window
                // when it can.
                self.target = None;
                window.invalidate(None);
                Rect::EMPTY
            }
        };

        log(
            &mut self.trace,
            &Record {
                kind: Kind::Frame,
                cause: Some(cause),
                at: start,
                interval: self.flood.interval(start, interval()),
                size: self.surface.size(),
                rects: self.damage.rects(),
                composed: pixels(self.stale.rects()),
                scrolled: scrolled.area(),
                compose: composed - start,
                present,
            },
        )?;
        self.damage.clear();
        self.wait_for_scene(window)
    }

    /// Moves the rows of `moved` in the framebuffer, and adds to `stale` what
    /// has to be drawn after that: everything, now and then, to put the rows
    /// back in order.
    fn move_rows(&mut self) {
        let Moved {
            top,
            height,
            origins,
            stale,
            ..
        } = &self.moved;
        if self.surface.move_rows(*top, *height, origins) {
            for &area in stale.rects() {
                self.stale.add(area);
            }
        } else {
            self.stale.add(Rect::from_size(self.surface.size()));
        }
    }

    /// Copies the areas of `damage`, already composed, to `window`; if rows
    /// moved, `moved`, it scrolls the window first, if it is worth it, and
    /// adds to `damage` what is left to show. With the marks, it erases the
    /// ones of the frame before, and draws the ones of this frame, and the
    /// window does not scroll: where it erased them, it shows this frame
    /// already, which would move. Returns the part of the window that
    /// scrolled.
    fn present(&mut self, window: &Window, moved: bool) -> Result<Rect, meiga_render::Error> {
        let target = match &mut self.target {
            Some(target) => target,
            none => none.insert(WindowDc::get(window.handle())?),
        };
        if let Some(marks) = &self.marks {
            erase(&self.surface, target, marks)?;
        }
        let mut scrolled = Rect::EMPTY;
        if moved {
            // The grid can be bigger than the window while its size changes.
            let bounds = Rect::from_size(self.surface.size());
            let mut left = &self.moved.changes;
            if let (Some((area, by)), None) = (self.moved.scroll, &self.marks) {
                if target.scroll(area, by) {
                    scrolled = area.intersection(bounds);
                    left = &self.moved.unscrolled;
                } else {
                    // Some of it may have scrolled.
                    self.damage.add(area.intersection(bounds));
                }
            }
            for &area in left.rects() {
                self.damage.add(area.intersection(bounds));
            }
        }
        let areas = self.damage.rects();
        self.surface.present(target, areas)?;
        if let Some(marks) = &mut self.marks {
            marks.clear();
            marks.extend_from_slice(areas);
            // If it fails, the frame is right, only without marks.
            let _ = self.surface.mark(target, marks, MARK_COLOR, MARK_THICKNESS);
        }
        Ok(scrolled)
    }

    /// Brings `scene` up to date at `now`, and adds to `damage` the areas
    /// that changed in it.
    ///
    /// Returns whether rows of its text moved, `moved`, if the framebuffer
    /// can move them, `can_move`: without that, or if something that changed
    /// before is not drawn yet, what changed with them goes to `damage` too.
    ///
    /// First, if the table of grapheme clusters of the thread is full, it
    /// is emptied (ADR 0052): the scene makes again the cells that name
    /// them. If it fills up while the scene is brought up to date, some
    /// cluster did not get a number, and the next frame comes at once, to
    /// empty it; unless it was emptied in this one, so that the scene does
    /// not draw again and again if it shows more clusters than fit.
    fn update(
        &mut self,
        window: &Window,
        scene: &mut dyn Scene,
        now: Instant,
        can_move: bool,
    ) -> bool {
        self.changed = false;
        let renewed = text::renew_clusters();
        let bounds = Rect::from_size(self.surface.size());
        let can_move = can_move && self.damage.is_empty();
        let Self { damage, moved, .. } = self;
        let mut add = |area: Rect| {
            let area = area.intersection(bounds);
            if !area.is_empty() {
                damage.add(area);
            }
        };
        let due = scene.update(window, now, &mut add);
        self.flood.updated(scene.screens_passed());
        let moves = scene.take_moved(moved);
        if moves && !can_move {
            for &area in moved.changes.rects() {
                add(area);
            }
        }
        self.due = due_after(due, now, renewed, text::clusters_full());
        moves && can_move
    }

    /// While nothing is drawn, does what cannot wait in the scene, and keeps
    /// the frame timer only for the next time that it has to, without
    /// drawing anything.
    fn while_hidden(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        let now = Instant::now();
        match scene.update_hidden(window, now) {
            Some(due) => Ok(window.start_frame_timer(due.saturating_duration_since(now))?),
            None => {
                window.stop_frame_timer();
                Ok(())
            }
        }
    }

    /// If no frame is waiting, starts the frame timer for the moment that
    /// the scene asked for, if it asked for one.
    fn wait_for_scene(&mut self, window: &Window) -> Result<(), HandlerError> {
        if self.is_hidden() || self.pacer.is_scheduled() {
            return Ok(());
        }
        match self.due {
            Some(due) => {
                Ok(window.start_frame_timer(due.saturating_duration_since(Instant::now()))?)
            }
            None => Ok(()),
        }
    }

    /// Composes the whole framebuffer, with the scene up to date, without
    /// presenting it.
    fn compose_all(&mut self, window: &Window, scene: &mut dyn Scene) -> Result<(), HandlerError> {
        let start = Instant::now();
        self.update(window, scene, start, false);
        self.surface.straighten();
        let size = self.surface.size();
        let mut canvas = self.surface.canvas();
        scene.draw(&mut canvas);
        cover_frame(&mut canvas, window.frame_rows(), &[Rect::from_size(size)]);
        let compose = start.elapsed();
        log(
            &mut self.trace,
            &Record {
                kind: Kind::Compose,
                cause: None,
                at: start,
                interval: interval(),
                size,
                rects: &[Rect::from_size(size)],
                composed: size.area(),
                scrolled: 0,
                compose,
                present: Duration::ZERO,
            },
        )
    }
}

/// How many pixels `areas` have in all.
fn pixels(areas: &[Rect]) -> u64 {
    areas.iter().map(|area| area.area()).sum()
}

/// The interval between frames now, with the `max_fps` of the configuration
/// ([`set_max_fps`]).
pub fn interval() -> Duration {
    pacing::interval(max_fps(), window::is_remote_session())
}

/// How many frames per second meiga draws at most from now on (subphase
/// 8.4): the configuration says it when meiga starts, and when it reads the
/// file again. A process has one window, so it is the one of the process.
pub fn set_max_fps(max_fps: MaxFps) {
    MAX_FPS.store(fps_of(max_fps), Ordering::Relaxed);
}

/// The `max_fps` of [`set_max_fps`]: `auto` until it says another one.
fn max_fps() -> MaxFps {
    max_fps_of(MAX_FPS.load(Ordering::Relaxed))
}

/// The frames per second of [`set_max_fps`], as [`fps_of`] keeps them.
static MAX_FPS: AtomicU8 = AtomicU8::new(0);

/// `max_fps` as a number: its frames per second, or 0 for `auto`.
const fn fps_of(max_fps: MaxFps) -> u8 {
    match max_fps {
        MaxFps::Auto => 0,
        MaxFps::Thirty => 30,
        MaxFps::Sixty => 60,
    }
}

/// The `max_fps` of a number of [`fps_of`].
const fn max_fps_of(fps: u8) -> MaxFps {
    match fps {
        30 => MaxFps::Thirty,
        60 => MaxFps::Sixty,
        _ => MaxFps::Auto,
    }
}

/// Presents again on `target`, from the framebuffer, the borders of `marks`,
/// which erases them from the window.
fn erase(surface: &Surface, target: &WindowDc, marks: &[Rect]) -> Result<(), meiga_render::Error> {
    for mark in marks {
        surface.present(target, &mark.border(MARK_THICKNESS))?;
    }
    Ok(())
}

/// Where the frame of DWM covers the first `rows` rows of the window, on
/// Windows 10 (`Window::frame_rows`), the pixels of `areas`, just composed,
/// let DWM draw the top border of the window on the first row, which is
/// transparent, black with an alpha of 0, and show the others, which are
/// opaque (subphase 8.6).
fn cover_frame(canvas: &mut Canvas<'_>, rows: u32, areas: &[Rect]) {
    let Ok(rows) = i32::try_from(rows) else {
        return;
    };
    if rows == 0 {
        return;
    }
    let width = i32::try_from(canvas.size().width).unwrap_or(i32::MAX);
    for &area in areas {
        let mut canvas = canvas.clipped(area);
        canvas.fill(Rect::new(0, 0, width, 1), Rgb::new(0, 0, 0));
        canvas.opaque(Rect::new(0, 1, width, rows));
    }
}

/// Writes `record` in the frame log, if there is one.
fn log(trace: &mut Option<Trace>, record: &Record<'_>) -> Result<(), HandlerError> {
    if let Some(trace) = trace {
        trace
            .write(record)
            .map_err(|error| format!("Cannot write the frame log: {error}"))?;
    }
    Ok(())
}

/// When the scene has to be brought up to date again, after an update at
/// `now` that emptied the table of grapheme clusters before it (`renewed`),
/// or not, and that left it `full`: at once, to empty it, if it filled up
/// in this update; otherwise, when the scene asked, `due`.
fn due_after(due: Option<Instant>, now: Instant, renewed: bool, full: bool) -> Option<Instant> {
    if full && !renewed { Some(now) } else { due }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use meiga_core::geometry::{GridSize, Point};
    use meiga_core::shortcut::Shortcuts;
    use meiga_core::term::{Scroll, Terminal};
    use meiga_core::theme;
    use meiga_render::{Font, FontSystem};
    use meiga_win::window::WindowOptions;

    use super::*;
    use crate::session::{Shared, lock};
    use crate::view::{FONT_FAMILIES, FontChoice, TabTerminal, TerminalView};

    /// The terminal of a tab below a band of another colour, as the tabs
    /// show it below their bar.
    struct Below {
        view: TerminalView,
        band: i32,
        /// How many times some rows moved.
        moves: usize,
    }

    impl Scene for Below {
        fn update(
            &mut self,
            window: &Window,
            now: Instant,
            damage: &mut dyn FnMut(Rect),
        ) -> Option<Instant> {
            let band = self.band;
            self.view.update(window, now, Some(band), &mut |area| {
                damage(match area {
                    ALL => ALL,
                    area => area.offset(Point::new(0, band)),
                });
            })
        }

        fn take_moved(&mut self, moved: &mut Moved) -> bool {
            let has_moved = self.view.take_moved(moved);
            self.moves += usize::from(has_moved);
            has_moved
        }

        fn screens_passed(&self) -> usize {
            self.view.screens_passed()
        }

        fn draw(&mut self, canvas: &mut Canvas<'_>) {
            let whole = Rect::from_size(canvas.size());
            let band = Rect {
                bottom: self.band,
                ..whole
            };
            canvas.fill(band, MARK_COLOR);
            let mut below = canvas.region(Rect {
                top: self.band,
                ..whole
            });
            if !below.clip().is_empty() {
                self.view.draw(&mut below);
            }
        }
    }

    /// A terminal of 20 × 9 cells below its band, with the margins and the
    /// strip of the scroll bar, and the frames of a window with it, which stays
    /// hidden: what it shows is checked with a real one
    /// (`tools/check-scroll.ps1`).
    struct Framed {
        shared: Arc<Mutex<Shared>>,
        scene: Below,
        window: Window,
        frames: Frames,
        cell: Size,
    }

    impl Framed {
        fn new() -> Self {
            let shared = Arc::new(Mutex::new(Shared::new(Terminal::new(GridSize::new(20, 9)))));
            let fonts = FontSystem::new().unwrap();
            let font = Font::new(&fonts, &FONT_FAMILIES, 12.0, 96).unwrap();
            let cell = font.cell();
            let client = Size::new(8 + 20 * cell.width + 12, 8 + 9 * cell.height + 8 + 5);
            let terminal = TabTerminal {
                shared: Arc::clone(&shared),
                input: None,
            };
            let mut scene = Below {
                view: TerminalView::new(
                    terminal,
                    fonts,
                    font,
                    FontChoice::default(),
                    96,
                    client,
                    Shortcuts::new(&[]),
                ),
                band: 13,
                moves: 0,
            };
            let window = Window::create(&WindowOptions {
                title: "meiga test",
                title_bar: false,
                placement: None,
            })
            .unwrap();
            let mut frames = Frames::new(&window, &mut scene, None, false).unwrap();
            let size = Size::new(client.width, client.height + 13);
            frames.resized(&window, size, false, &mut scene).unwrap();
            Self {
                shared,
                scene,
                window,
                frames,
                cell,
            }
        }

        fn feed(&self, output: &str) {
            lock(&self.shared).terminal.feed(output.as_bytes());
        }

        /// Draws the next frame.
        fn draw(&mut self) {
            let Self {
                scene,
                window,
                frames,
                ..
            } = self;
            frames.changed(window, scene).unwrap();
            frames.timer(window, scene).unwrap();
        }

        /// Checks that the framebuffer has the pixels of the scene drawn
        /// whole.
        fn check(&mut self, what: &str) {
            check_pixels(&mut self.frames.surface, &mut self.scene, what);
        }
    }

    /// Checks that `surface` has the pixels of `scene` drawn whole on a new
    /// one.
    fn check_pixels(surface: &mut Surface, scene: &mut dyn Scene, what: &str) {
        let size = surface.size();
        let mut whole = Surface::new(size).unwrap();
        scene.draw(&mut whole.canvas());
        let (canvas, wanted) = (surface.canvas(), whole.canvas());
        for y in 0..size.height {
            for x in 0..size.width {
                assert_eq!(canvas.get(x, y), wanted.get(x, y), "({x}, {y}): {what}");
            }
        }
    }

    #[test]
    fn a_frame_that_moves_rows_has_the_pixels_of_drawing_everything() {
        let mut framed = Framed::new();
        // Lines, some of them alike, with colours and wide characters, and
        // what the programs of the whole screen use; always the same ones.
        let outputs = [
            "one\r\n",
            "two\r\nthree\r\n",
            "\x1b[31mred\x1b[m and \x1b[4;44mblue\x1b[m\r\n",
            "中文 wide\r\n\r\n",
            "a line that is longer than the grid\r\n",
            "\x1b[2;7r\x1b[7Hregion\r\nof it\r\n",
            "\x1b[r\x1b[9H",
            "\x1b[3;5H\x1b[2M",
            "\x1b[2;3H\x1b[L",
            "\x1b[2S",
            "\x1b[T",
            "\x1b[4;9Hhere",
            "\x1b[?25l",
            "\x1b[?25h\x1b[2 q",
            "\x1b[H1\x1b[K\r\n2\x1b[K\r\n3\x1b[K\r\n4\x1b[K\r\n5\x1b[K\r\n",
            "\x1b[H2\x1b[K\r\n3\x1b[K\r\n4\x1b[K\r\n5\x1b[K\r\n6\x1b[K\r\n",
            "\x1b[2J\x1b[H",
        ];
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut below = |limit: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as usize % limit
        };
        for frame in 0..400 {
            let mut what = format!("frame {frame}");
            for _ in 0..below(3) {
                let output = outputs[below(outputs.len() + 6) % outputs.len()];
                what += &format!(" {output:?}");
                framed.feed(output);
            }
            let scroll = match below(10) {
                0 => Some(Scroll::Rows(below(7) as i32 - 3)),
                1 => Some(Scroll::Bottom),
                _ => None,
            };
            if let Some(scroll) = scroll {
                lock(&framed.shared).terminal.scroll(scroll);
            }
            if below(12) == 0 {
                // Something that changed before is not drawn yet.
                framed.frames.damage(Rect::new(20, 40, 90, 100));
            }
            framed.draw();
            framed.check(&what);
        }
        assert!(framed.scene.moves > 60, "{}", framed.scene.moves);
        // Everything again leaves the rows in their order.
        framed.frames.damage(ALL);
        framed.draw();
        framed.check("everything");
        framed.frames.surface.straighten();
        framed.check("in order");
    }

    #[test]
    fn a_line_more_draws_only_its_row_and_the_strip_of_the_scroll_bar() {
        let mut framed = Framed::new();
        // Rows that change in all their columns when they scroll, without the
        // cursor, and without a history, which would change the scroll bar.
        let line = |from: u8| -> String {
            let letters = (from..from + 20).map(|letter| char::from(b'a' + letter % 26));
            "\r\n".chars().chain(letters).collect()
        };
        framed.feed("\x1b[?1049h\x1b[?25l");
        (0..9).for_each(|from| framed.feed(&line(from)));
        framed.draw();
        framed.feed(&line(9));
        framed.draw();
        let Size { width, height } = framed.cell;
        let row = u64::from(height * 20 * width);
        let new = row + u64::from(9 * height * 12);
        assert_eq!(pixels(framed.frames.stale.rects()), new);
        assert_eq!(framed.scene.moves, 1);
        // If something that changed before is not drawn yet, nothing moves:
        // its pixels would.
        framed.frames.damage(Rect::new(20, 40, 90, 100));
        framed.feed(&line(10));
        framed.draw();
        assert_eq!(pixels(framed.frames.stale.rects()), 9 * row);
        // Nor does it on the gradient: the background of each row depends on
        // where it is.
        let background = theme::DEFAULT.palette.background;
        let gradient = Some((theme::DEFAULT.gradient, background));
        framed.scene.view.set_gradient(gradient);
        framed.draw();
        let moves = framed.scene.moves;
        framed.feed("\r\nshort");
        framed.draw();
        framed.check("on the gradient");
        assert_eq!(framed.scene.moves, moves);
        // 31 rows went over the 9 of the screen.
        framed.feed(&"\n".repeat(31));
        framed.draw();
        assert_eq!(framed.scene.screens_passed(), 3);
    }

    #[test]
    fn what_moved_is_presented_only_inside_a_window_smaller_than_the_grid() {
        let mut framed = Framed::new();
        // The grid keeps its size until the terminal takes the one of the
        // window.
        let Size { width, height } = framed.frames.size();
        let small = Size::new(width - 60, height - 40);
        let Framed {
            frames,
            window,
            scene,
            ..
        } = &mut framed;
        frames.resized(window, small, false, scene).unwrap();
        for letter in 'a'..='i' {
            framed.feed(&format!("\r\n{}", String::from(letter).repeat(19)));
        }
        framed.draw();
        framed.feed("\r\none more");
        let Framed {
            frames,
            window,
            scene,
            ..
        } = &mut framed;
        assert!(frames.update(window, scene, Instant::now(), true));
        // A window that is hidden may not take the pixels, nor scroll.
        let bounds = Rect::from_size(small);
        if let Ok(scrolled) = frames.present(window, true) {
            assert!(bounds.contains(scrolled), "{scrolled:?}");
        }
        let areas = frames.damage.rects();
        assert!(!areas.is_empty());
        assert!(areas.iter().all(|&area| bounds.contains(area)), "{areas:?}");
    }

    /// A scene that changes in each frame, after an output that went over
    /// the whole screen so many times.
    struct Passing(usize);

    impl Scene for Passing {
        fn update(
            &mut self,
            _window: &Window,
            _now: Instant,
            damage: &mut dyn FnMut(Rect),
        ) -> Option<Instant> {
            damage(ALL);
            None
        }

        fn screens_passed(&self) -> usize {
            self.0
        }

        fn draw(&mut self, _canvas: &mut Canvas<'_>) {}
    }

    #[test]
    fn the_frames_wait_longer_while_the_output_goes_by_too_fast() {
        let window = Window::create(&WindowOptions {
            title: "meiga test",
            title_bar: false,
            placement: None,
        })
        .unwrap();
        let mut scene = Passing(0);
        let mut frames = Frames::new(&window, &mut scene, None, false).unwrap();
        let start = Instant::now();
        assert_eq!(frames.interval(start), interval());
        scene.0 = 40;
        for _ in 0..3 {
            assert_eq!(frames.interval(start), interval());
            frames.update(&window, &mut scene, start, true);
        }
        let slow = Duration::from_millis(100);
        assert_eq!(frames.interval(start), slow);
        // The next frame waits for it.
        frames.draw(&window, &mut scene, Cause::Now).unwrap();
        let drawn = Instant::now();
        frames.changed(&window, &mut scene).unwrap();
        let soon = drawn + interval();
        assert_eq!(frames.pacer.request(soon, interval()), Pace::Scheduled);
        // Unless the user does something in the window: it comes sooner.
        frames.touched(&window, drawn).unwrap();
        assert_eq!(frames.interval(drawn), interval());
        assert_eq!(frames.pacer.request(soon, interval()), Pace::Now);
        // Fewer screens went by since the last frame.
        scene.0 = 1;
        frames.update(&window, &mut scene, start, true);
        assert_eq!(frames.interval(drawn + Duration::from_secs(5)), interval());
    }

    #[test]
    fn a_table_of_clusters_that_fills_up_asks_for_the_next_frame_at_once() {
        let now = Instant::now();
        let later = now + Duration::from_secs(1);
        assert_eq!(due_after(Some(later), now, false, true), Some(now));
        assert_eq!(due_after(None, now, false, true), Some(now));
        // Emptied before this update, it filled up again: the scene shows
        // more clusters than fit, and it does not ask again.
        assert_eq!(due_after(Some(later), now, true, true), Some(later));
        assert_eq!(due_after(None, now, true, true), None);
        // Not full: when the scene asked.
        assert_eq!(due_after(Some(later), now, false, false), Some(later));
        assert_eq!(due_after(None, now, true, false), None);
    }

    #[test]
    fn the_max_fps_of_the_configuration_keeps_as_a_number() {
        for max_fps in [MaxFps::Auto, MaxFps::Thirty, MaxFps::Sixty] {
            assert_eq!(max_fps_of(fps_of(max_fps)), max_fps);
        }
        assert_eq!(max_fps_of(0), MaxFps::Auto);
        assert_eq!(max_fps_of(45), MaxFps::Auto);
    }

    #[test]
    fn under_the_frame_of_dwm_the_first_row_is_transparent_and_the_rest_opaque() {
        let colour = Rgb::new(0x12, 0x34, 0x56);
        let value = 0x0012_3456;
        let mut pixels = [0; 4 * 5];
        let mut canvas = Canvas::new(&mut pixels, Size::new(4, 5), 4).unwrap();
        canvas.fill(Rect::new(0, 0, 4, 5), colour);
        // Only the areas that were composed, inside the rows of the frame.
        cover_frame(&mut canvas, 3, &[Rect::new(0, 0, 2, 5)]);
        assert_eq!(canvas.get(0, 0), Some(0));
        assert_eq!(canvas.get(1, 1), Some(0xFF00_0000 | value));
        assert_eq!(canvas.get(1, 2), Some(0xFF00_0000 | value));
        assert_eq!(canvas.get(1, 3), Some(value));
        assert_eq!(canvas.get(2, 0), Some(value));
        // Without the frame, nothing.
        cover_frame(&mut canvas, 0, &[Rect::new(0, 0, 4, 5)]);
        assert_eq!(canvas.get(3, 0), Some(value));
    }
}
