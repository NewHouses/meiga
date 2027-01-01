//! The handler of the window: it takes the events to the content and to the
//! frames.

use std::time::Instant;

use meiga_core::geometry::Rect;
use meiga_core::model::TabId;
use meiga_core::saved::{Placement, Session};
use meiga_render::{Canvas, Font, FontSystem};
use meiga_win::HDC;
use meiga_win::event::{Event, Handler, HandlerError};
use meiga_win::time;
use meiga_win::window::Window;

use crate::bench::Bench;
use crate::explorer;
use crate::frames::{Frames, Moved, Scene};
use crate::mouse::Response;
use crate::options::{BenchMode, Options};
use crate::saver::{Saver, SessionFile};
use crate::shells::{Report, Shells};
use crate::tabs::Tabs;
use crate::trace::Trace;
use crate::view::{FONT_FAMILIES, FONT_POINTS};

/// The title of the window while the program does not give one.
pub const TITLE: &str = "meiga";

/// What the window shows. Both hold a whole font, so they go in boxes.
enum Content {
    Terminal(Box<Tabs>),
    Bench(Box<Bench>),
}

impl Scene for Content {
    fn update(
        &mut self,
        window: &Window,
        now: Instant,
        damage: &mut dyn FnMut(Rect),
    ) -> Option<Instant> {
        match self {
            Content::Terminal(tabs) => tabs.update(window, now, damage),
            Content::Bench(_) => None,
        }
    }

    fn take_moved(&mut self, moved: &mut Moved) -> bool {
        match self {
            Content::Terminal(tabs) => tabs.take_moved(moved),
            Content::Bench(_) => false,
        }
    }

    fn screens_passed(&self) -> usize {
        match self {
            Content::Terminal(tabs) => tabs.screens_passed(),
            Content::Bench(_) => 0,
        }
    }

    fn update_hidden(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        match self {
            Content::Terminal(tabs) => tabs.update_hidden(window, now),
            Content::Bench(_) => None,
        }
    }

    fn draw(&mut self, canvas: &mut Canvas<'_>) {
        match self {
            Content::Terminal(tabs) => tabs.draw(canvas),
            Content::Bench(bench) => bench.draw(canvas),
        }
    }
}

pub struct App {
    frames: Frames,
    /// The tabs own their sessions, which close when they are dropped.
    content: Content,
    /// The problems of the configuration, and why the saved session was not
    /// restored (ADR 0051), which a message box tells once the window is on
    /// the screen.
    report: Option<String>,
    /// Whether nothing is drawn while the user cannot see the window,
    /// although it is not minimized: unless `--draw-unseen` (subphase 8.6).
    watch: bool,
}

/// What the terminal of meiga reads before its window opens: the shells,
/// with the configuration, and its problems; and the saved session, if this
/// meiga keeps its file, where the window opens (ADR 0050), or why it was
/// not restored (ADR 0051).
pub struct Start {
    shells: Shells,
    report: Option<Report>,
    /// The file of the saved session, if this meiga keeps it and saves its
    /// session in it.
    file: Option<SessionFile>,
    /// The session in the file, if meiga could read it.
    session: Option<Session>,
    /// Why the session in the file was not restored, for the message box.
    trouble: Option<String>,
}

impl Start {
    /// Reads the configuration and finds the shells; and, unless the
    /// configuration turns the session off (`session = false`), takes the
    /// file of the saved session, if no other meiga keeps it, and reads it.
    /// A file that cannot be restored is told, and, unless it went to a copy
    /// (ADR 0051), this meiga does not save its session in it, and lets
    /// another one keep it.
    pub fn load() -> Self {
        let (shells, report) = Shells::load();
        let file = shells
            .session()
            .then(|| SessionFile::take(shells.local_data().as_deref()))
            .flatten();
        let (file, session, trouble) = match file {
            None => (None, None, None),
            Some(file) => file.open(time::now(), true),
        };
        Self {
            shells,
            report,
            file,
            session,
            trouble,
        }
    }

    /// Where the window opens: where the saved session says, if there is
    /// one.
    pub fn placement(&self) -> Option<Placement> {
        self.session.as_ref().map(|session| session.window)
    }
}

/// The text of one message box with both, if there is something to tell:
/// `problems`, the ones of the configuration, first, and then `trouble`,
/// why meiga did not restore the session in its file (ADR 0051).
pub fn one_message(problems: Option<String>, trouble: Option<String>) -> Option<String> {
    match (problems, trouble) {
        (Some(problems), Some(trouble)) => Some(format!("{problems}\n\n{trouble}")),
        (problems, trouble) => problems.or(trouble),
    }
}

impl App {
    /// The content of `window`, with the first frame composed: a benchmark,
    /// which starts its frames as soon as the window runs, or the terminal,
    /// with what it read before the window opened, `start`, or else reads
    /// now. Its tabs: the ones of the saved session (ADR 0050), and then the
    /// tab of the program of `options`, and its groups (`--group`); without
    /// the session, the tab of the program, or else of the default profile,
    /// and the groups.
    pub fn new(
        window: &Window,
        options: &Options,
        start: Option<Start>,
        trace: Option<Trace>,
    ) -> Result<Self, HandlerError> {
        let mut report = None;
        // Only the content with text reads the fonts of the system.
        let mut content = match options.bench {
            Some(mode @ (BenchMode::Text | BenchMode::Gradient)) => {
                let system = FontSystem::new()?;
                let font = Font::new(
                    &system,
                    &FONT_FAMILIES,
                    f32::from(FONT_POINTS),
                    window.dpi(),
                )?;
                Content::Bench(Box::new(Bench::new(mode, Some(font))))
            }
            Some(mode) => Content::Bench(Box::new(Bench::new(mode, None))),
            None => {
                let Start {
                    shells,
                    report: mut problems,
                    file,
                    session,
                    trouble,
                } = start.unwrap_or_else(Start::load);
                // With groups and without a program, the default profile, as
                // without a session, where it is the first tab.
                let first = options
                    .command
                    .as_deref()
                    .map(|command| shells.command_line(command))
                    .or_else(|| (!options.groups.is_empty()).then(|| shells.default_launch()));
                let saver = Saver::new(file);
                let mut tabs = Tabs::new(
                    window,
                    session.as_ref(),
                    first,
                    shells,
                    saver,
                    &mut problems,
                )?;
                tabs.open_groups(window, &options.groups);
                report = one_message(problems.map(|problems| problems.text()), trouble);
                Content::Terminal(Box::new(tabs))
            }
        };
        let mut frames = Frames::new(window, &mut content, trace, options.marks)?;
        if options.bench.is_some() {
            frames.schedule(window)?;
        }
        Ok(Self {
            frames,
            content,
            report,
            watch: !options.draw_unseen,
        })
    }

    const fn is_bench(&self) -> bool {
        matches!(self.content, Content::Bench(_))
    }

    /// Whether the user can see the window, although it is not minimized,
    /// may have changed: the frames follow what the window knows (subphase
    /// 8.6). The benchmarks, which draw a frame each time, draw again once
    /// the user can see it.
    fn visibility_changed(&mut self, window: &Window) -> Result<(), HandlerError> {
        let unseen = !window.visibility().seen();
        self.frames.set_unseen(window, unseen, &mut self.content)?;
        if self.is_bench() {
            self.frames.schedule(window)?;
        }
        Ok(())
    }

    /// The reader thread of the session of a tab, whose identifier is
    /// `tab`, woke the window up: its title, its screen, the clipboard, a
    /// synchronized update, or more than one, changed. Or a thread of the
    /// explorer, with [`explorer::WAKE`]: the listing of a folder came, or a
    /// part of the search below it.
    fn wake(&mut self, window: &Window, tab: u64) -> Result<(), HandlerError> {
        let Content::Terminal(tabs) = &mut self.content else {
            return Ok(());
        };
        let changed = if tab == explorer::WAKE {
            tabs.explorer_woke()
        } else {
            tabs.wake(window, TabId::from_raw(tab), Instant::now())
        };
        if changed {
            self.frames.changed(window, &mut self.content)?;
        }
        Ok(())
    }

    /// Does what the view asks after a key or a mouse event.
    fn respond(&mut self, window: &Window, response: Response) -> Result<(), HandlerError> {
        let mut changed = response.redraw;
        if response.dialog {
            changed |= self.dialog_closed(window)?;
        }
        if let Some(action) = response.tab
            && let Content::Terminal(tabs) = &mut self.content
        {
            let acted = tabs.act(window, action, Instant::now());
            changed |= acted.redraw;
            if acted.dialog {
                changed |= self.dialog_closed(window)?;
            }
        }
        if changed {
            self.frames.changed(window, &mut self.content)?;
        }
        Ok(())
    }

    /// A message box closed. While it was open, the events of the window did
    /// not reach the content, and the window lost its wake-ups, and maybe
    /// some paint: what changed meanwhile is taken, and shown, now. Returns
    /// whether a frame has to show it.
    fn dialog_closed(&mut self, window: &Window) -> Result<bool, HandlerError> {
        if let Content::Terminal(tabs) = &mut self.content {
            tabs.dialog_closed(window);
        }
        self.catch_up(window)?;
        window.invalidate(None);
        Ok(match &mut self.content {
            Content::Terminal(tabs) => tabs.catch_up_wakes(window, Instant::now()),
            Content::Bench(_) => false,
        })
    }

    /// While a message box was open, the events of the window did not reach
    /// the view: the window may have another scale or size now, the apps of
    /// Windows may be dark or light, and the user may see the window or not.
    /// They are taken as if they had just changed.
    fn catch_up(&mut self, window: &Window) -> Result<(), HandlerError> {
        let Content::Terminal(tabs) = &self.content else {
            return Ok(());
        };
        let dpi = window.dpi();
        if dpi != tabs.view().dpi() {
            self.event(window, Event::DpiChanged { dpi })?;
        }
        let size = window.client_size()?;
        let minimized = window.is_minimized();
        self.event(window, Event::Resized { size, minimized })?;
        self.event(window, Event::ColorsChanged)?;
        self.visibility_changed(window)
    }
}

impl Handler for App {
    fn event(&mut self, window: &Window, event: Event) -> Result<(), HandlerError> {
        // Each event but the frame timer may change what the saved session
        // keeps: the save comes 2 s after the first one, if the text changed
        // (ADR 0049). The frame timer comes then, to bring the tabs up to
        // date, which save; a frame now would make the frame of the event
        // wait for the interval.
        let due = match &mut self.content {
            Content::Terminal(tabs) if !matches!(event, Event::FrameTimer) => {
                tabs.may_have_changed(Instant::now())
            }
            _ => None,
        };
        if let Some(due) = due {
            self.frames.wake_at(window, due, &mut self.content)?;
        }
        if matches!(
            event,
            Event::Key(_)
                | Event::MouseDown { .. }
                | Event::MouseUp { .. }
                | Event::MouseMoved { .. }
                | Event::Wheel { .. }
        ) {
            self.frames.touched(window, Instant::now())?;
        }
        match event {
            Event::Resized { size, minimized } => {
                // A minimized window keeps its grid, and closes the menu.
                let mut moved = false;
                if let Content::Terminal(tabs) = &mut self.content {
                    if minimized {
                        tabs.close_menu(window);
                    } else {
                        moved = tabs.resized(window, size);
                    }
                }
                self.frames
                    .resized(window, size, minimized, &mut self.content)?;
                if moved {
                    // The bar changed height in a window of the same size,
                    // whose new size would draw the terminal at its place.
                    self.frames.changed(window, &mut self.content)?;
                }
                if self.is_bench() {
                    self.frames.schedule(window)?;
                }
            }
            Event::Moved => {
                if let Content::Terminal(tabs) = &mut self.content {
                    tabs.window_moved();
                }
            }
            Event::DpiChanged { dpi } => {
                if let Content::Terminal(tabs) = &mut self.content {
                    tabs.dpi_changed(window, dpi);
                    // The new size of the window, if it changes, comes right
                    // after this event. A frame now would give the terminal
                    // and the program the grid of the new cells in the old
                    // window, which does not last: the frame comes after it.
                    self.frames.schedule(window)?;
                }
            }
            Event::SizeMoveStarted => {
                // The menu closes as soon as the user starts moving or
                // resizing the window.
                if let Content::Terminal(tabs) = &mut self.content
                    && tabs.close_menu(window)
                {
                    self.frames.changed(window, &mut self.content)?;
                }
                self.frames.size_move_started();
            }
            Event::SizeMoveEnded => self.frames.size_move_ended(window, &mut self.content)?,
            Event::FrameTimer => {
                if let Content::Bench(bench) = &mut self.content {
                    for area in bench.step(self.frames.size()) {
                        self.frames.damage(area);
                    }
                }
                self.frames.timer(window, &mut self.content)?;
                if self.is_bench() {
                    self.frames.schedule(window)?;
                }
            }
            Event::Wake(tab) => self.wake(window, tab)?,
            Event::Shown => {
                // Once the first frame is on the screen: it takes some
                // milliseconds (subphase 8.6).
                if self.watch && window.watch_visibility() {
                    self.visibility_changed(window)?;
                }
                // In front of the window, which owns it, as the questions
                // before pasting.
                if let Some(report) = self.report.take() {
                    window.alert(TITLE, &report);
                    let closed = Response {
                        dialog: true,
                        ..Response::default()
                    };
                    self.respond(window, closed)?;
                }
            }
            Event::VisibilityChanged => self.visibility_changed(window)?,
            Event::ColorsChanged => {
                if let Content::Terminal(tabs) = &mut self.content
                    && tabs.colors_changed()
                {
                    self.frames.changed(window, &mut self.content)?;
                }
            }
            Event::Focus { focused } => {
                if let Content::Terminal(tabs) = &mut self.content {
                    let now = Instant::now();
                    let report = tabs.focus(window, focused, now);
                    // A session that meiga saves from now on saves after
                    // this change (subphase 8.4).
                    if let Some(due) = tabs.may_have_changed(now) {
                        self.frames.wake_at(window, due, &mut self.content)?;
                    }
                    self.frames.changed(window, &mut self.content)?;
                    // The problems of the configuration that meiga read
                    // again, in front of the window, as when it starts.
                    if let Some(report) = report {
                        window.alert(TITLE, &report);
                        let closed = Response {
                            dialog: true,
                            ..Response::default()
                        };
                        self.respond(window, closed)?;
                    }
                }
            }
            Event::Key(key) => {
                if let Content::Terminal(tabs) = &mut self.content {
                    let response = tabs.key(window, &key);
                    self.respond(window, response)?;
                }
            }
            Event::MouseDown { .. }
            | Event::MouseUp { .. }
            | Event::MouseMoved { .. }
            | Event::Wheel { .. }
            | Event::CaptureLost
            | Event::MouseLeft => {
                if let Content::Terminal(tabs) = &mut self.content {
                    let response = tabs.mouse(window, &event);
                    self.respond(window, response)?;
                }
            }
            // Before the session of the user ends, the tabs save the session
            // as it is, and stop saving: the programs of the tabs may end
            // meanwhile, and close their tabs (ADR 0049).
            Event::QueryEndSession => {
                if let Content::Terminal(tabs) = &mut self.content {
                    tabs.save_last(window);
                }
            }
            // If it ends, meiga waits until the session is written; if the
            // end was cancelled, it saves again.
            Event::EndSession { ending } => {
                let due = match &mut self.content {
                    Content::Terminal(tabs) => tabs.session_ended(ending, Instant::now()),
                    Content::Bench(_) => None,
                };
                if let Some(due) = due {
                    self.frames.wake_at(window, due, &mut self.content)?;
                }
            }
            Event::FrameMouseDown => {
                if let Content::Terminal(tabs) = &mut self.content
                    && tabs.frame_mouse_down(window)
                {
                    self.frames.changed(window, &mut self.content)?;
                }
            }
        }
        // Each event may move the parts of the tab bar, or open or close a
        // menu: Windows asks the window what is under the pointer.
        if let Content::Terminal(tabs) = &self.content {
            tabs.title_bar(window);
        }
        Ok(())
    }

    fn paint(&mut self, _window: &Window, dc: HDC, area: Rect) -> Result<(), HandlerError> {
        self.frames.paint(dc, area)
    }

    /// The tabs ask first, if the shells of some of them run a command (ADR
    /// 0036). If the window closes, they save the session one last time (ADR
    /// 0049); if it stays after a message box, it takes what changed
    /// meanwhile, as after the other ones.
    fn close_requested(&mut self, window: &Window) -> Result<bool, HandlerError> {
        let Content::Terminal(tabs) = &mut self.content else {
            return Ok(true);
        };
        let (close, dialog) = tabs.close_requested(window);
        if close {
            tabs.save_last(window);
        }
        if dialog && !close {
            // The menu may have closed, and the bar lost the pointer.
            self.dialog_closed(window)?;
            self.frames.changed(window, &mut self.content)?;
        }
        Ok(close)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_message_box_tells_the_configuration_and_then_the_session() {
        let text = |text: &str| Some(text.to_owned());
        assert_eq!(one_message(None, None), None);
        assert_eq!(one_message(text("config"), None), text("config"));
        assert_eq!(one_message(None, text("session")), text("session"));
        assert_eq!(
            one_message(text("config"), text("session")),
            text("config\n\nsession")
        );
    }
}
