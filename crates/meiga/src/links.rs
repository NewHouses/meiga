//! The links of the output (OSC 8, subphase 8.5, ADR 0056): what Ctrl and
//! a click on one do, and what its tooltip says.
//!
//! As in Windows Terminal, a web page opens at once, in the default browser,
//! and a file after a question if it can run a program; unlike it, meiga
//! opens no other scheme, not even after a question: a message box says
//! why, as Windows Terminal says why it does not open a file of another
//! computer.

use std::time::{Duration, Instant};

use meiga_core::geometry::{Rect, Size};
use meiga_core::language;
use meiga_core::link::{self, Refusal, Target};
use meiga_core::phrase;
use meiga_core::text;
use meiga_core::theme::Ui;
use meiga_core::ui::tooltip::Layout;
use meiga_render::{Canvas, Font};
use meiga_win::window::Window;

use crate::app::TITLE;
use crate::mouse::Response;
use crate::tooltip::Tooltip;

/// The first line of the tooltip of a link that meiga opens, as the one of
/// Windows Terminal ("Ctrl+Click to follow link").
fn open_hint() -> &'static str {
    language::pick("Ctrl+click to open", "Ctrl+clic para abrir")
}

/// Opens the link to `uri`, which Ctrl and a click chose, if meiga opens it:
/// a web page in the default browser; a file or a folder as a double click
/// in the Explorer, after a question if it can run a program, and only if
/// it is there as its path names it, once Windows has read its `.` and `..`
/// segments: the question shows that path. Otherwise, a message box says
/// why. Returns whether a message box showed.
pub fn open(window: &Window, uri: &str) -> Response {
    let dialog = match link::target(uri) {
        Ok(Target::File(path)) => {
            let path = meiga_win::link::full_path(&path).unwrap_or(path);
            let asked = meiga_win::link::runs_program(&path);
            if asked && !window.confirm(TITLE, &question(&path)) {
                true
            } else {
                open_target(window, &Target::File(path), asked) || asked
            }
        }
        Ok(target) => open_target(window, &target, false),
        Err(refusal) => {
            window.alert(TITLE, &format!("{}\n\n{}", why(refusal), link::shown(uri)));
            true
        }
    };
    Response {
        dialog,
        ..Response::default()
    }
}

/// Opens `target` on a thread of its own, a file that can run a program
/// only if the user was `asked`. Returns whether a message box said that
/// it could not.
fn open_target(window: &Window, target: &Target, asked: bool) -> bool {
    match meiga_win::open::open_link(target, asked, TITLE) {
        Ok(()) => false,
        Err(error) => {
            let (Target::Web(what) | Target::File(what)) = target;
            window.alert(
                TITLE,
                &phrase!(
                    "meiga could not open {what}:\n\n{error}",
                    "meiga non puido abrir {what}:\n\n{error}"
                ),
            );
            true
        }
    }
}

/// The question before opening `path`, a file that can run a program.
fn question(path: &str) -> String {
    phrase!(
        "This link opens a file that can run a program, which can harm your computer and your \
         data:\n\n{path}\n\nOpen it only if you trust where the link comes from. Open it?",
        "Esta ligazón abre un ficheiro que pode executar un programa, que pode danar o teu ordenador e os teus datos:\n\n{path}\n\nÁbreo só se te fías de onde vén a ligazón. Queres abrilo?"
    )
}

/// Why meiga does not open a link.
fn why(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Scheme => language::pick(
            "meiga only opens links to web pages (http and https) and to files (file).",
            "meiga só abre ligazóns a páxinas web (http e https) e a ficheiros (file).",
        ),
        Refusal::Place => language::pick(
            "meiga only opens links to the files of this computer, with a drive letter, or of WSL.",
            "meiga só abre ligazóns aos ficheiros deste ordenador, cunha letra de unidade, ou de WSL.",
        ),
        Refusal::Malformed => language::pick(
            "meiga does not open this link: it has a space, a quote or a character that could hide \
             what it says, or it is not well formed.",
            "meiga non abre esta ligazón: ten un espazo, unhas comiñas ou un carácter que podería agochar o que di, ou non está ben formada.",
        ),
    }
}

/// The text of the tooltip of the link to `uri`, a line below the other, in
/// `room` columns: what Ctrl and a click do, and for a web page the host
/// where the browser goes, in ASCII (`ascii_host`), as it looks it up; and
/// the URI, as it shows without what could hide what it says
/// ([`link::shown`]), which the tooltip cuts at its end if it does not
/// fit. The host is cut from its start instead, so that its end, which
/// says whose it is, shows: a user before it that looks like a host, which
/// the URI shows first, or a host that looks like another one, as
/// `аpple.com` in Cyrillic, cannot hide where the link goes.
pub fn tip(uri: &str, room: usize, ascii_host: impl FnOnce(&str) -> Option<String>) -> String {
    let first = match link::target(uri) {
        Ok(Target::Web(_)) => link::web_host(uri).map_or_else(
            || open_hint().to_owned(),
            |host| {
                let host = &uri[host];
                let host = ascii_host(host).unwrap_or_else(|| host.to_owned());
                // In a room too narrow for both, the host alone.
                match room.checked_sub(text::width(open_hint()) + 1) {
                    Some(left) if left > 1 => {
                        format!("{} {}", open_hint(), text::elide_start(&host, left))
                    }
                    _ => text::elide_start(&host, room),
                }
            },
        ),
        Ok(Target::File(_)) => open_hint().to_owned(),
        Err(refusal) => why(refusal).to_owned(),
    };
    format!("{first}\n{}", link::shown(uri))
}

/// The tooltip of the link that the pointer is on: as the ones of the
/// buttons of the bar (subphase 8.3), it shows once the pointer stays on the
/// link for the hover time of Windows, and hides when the pointer leaves
/// it, or a button of the mouse goes down; but next to the cell of the
/// pointer, below it or above it, inside the terminal ([`Layout::near`]),
/// with the lines of [`tip`].
pub struct LinkTip {
    tip: Tooltip<u64>,
    /// The URI of the link that the pointer is on, and the cell of the
    /// pointer, in the pixels of the window.
    on: Option<(String, Rect)>,
    /// The number of the link that the pointer is on: another link, or the
    /// same one after the pointer left it, is another tip.
    key: u64,
}

impl LinkTip {
    pub const fn new() -> Self {
        Self {
            tip: Tooltip::new(),
            on: None,
            key: 0,
        }
    }

    /// The colours of the window are `ui` from now on.
    pub fn set_ui(&mut self, ui: Ui) {
        self.tip.set_ui(ui);
    }

    /// The pointer stays `delay` on a link before its tip shows: the hover
    /// time of Windows.
    pub const fn set_delay(&mut self, delay: Duration) {
        self.tip.set_delay(delay);
    }

    /// The pointer is on the link to the URI of `link`, at its cell, or on
    /// none. On another URI, the tip that shows hides, and the one of the
    /// new link waits for the pointer to stay.
    pub fn hover(&mut self, link: Option<(Rect, String)>) {
        let same = match (&self.on, &link) {
            (Some((uri, _)), Some((_, new))) => uri == new,
            _ => false,
        };
        if !same && link.is_some() {
            self.key = self.key.wrapping_add(1);
        }
        self.on = link.map(|(cell, uri)| (uri, cell));
        self.tip.hover(self.on.is_some().then_some(self.key));
    }

    /// The pointer moved: a tip that waits starts its pause again.
    pub fn moved(&mut self) {
        self.tip.moved();
    }

    /// A button of the mouse went down: the tip hides, or does not show,
    /// until the pointer leaves the link.
    pub fn dismiss(&mut self) {
        self.tip.dismiss();
    }

    /// At `now`, shows the tip of the link that the pointer stayed on for
    /// the pause, inside `area`, the terminal, in cells of `cell` pixels, at
    /// `dpi`; the host of a web page in ASCII comes from `ascii_host`.
    /// Returns when to come back: when the pause ends, if it has not ended.
    pub fn tick(
        &mut self,
        now: Instant,
        dpi: u32,
        cell: Size,
        area: Rect,
        ascii_host: impl FnOnce(&str) -> Option<String>,
    ) -> Option<Instant> {
        let on = &self.on;
        self.tip.tick(now, |_| {
            let (uri, at) = on.as_ref()?;
            let text = tip(uri, Layout::columns_near(dpi, cell, area), ascii_host);
            let columns = text.lines().map(text::width).max().unwrap_or(0);
            let layout = Layout::near(columns, text.lines().count(), dpi, cell, *at, area);
            Some((text, layout))
        })
    }

    /// Whether a frame has to come: the tip showed or hid, or the pointer
    /// came onto a link, or moved on it, and no frame counts its pause yet.
    pub fn wants_frame(&self) -> bool {
        self.tip.wants_frame()
    }

    /// Whether the tip shows.
    pub const fn is_shown(&self) -> bool {
        self.tip.is_shown()
    }

    /// Gives `damage` the areas that changed since the last frame.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        self.tip.take_damage(damage);
    }

    /// Draws the part of the tip that is inside the clip of `canvas`, with
    /// `font`, the one whose cells gave its place, if one shows.
    pub fn draw(&mut self, canvas: &mut Canvas<'_>, font: &mut Font) {
        self.tip.draw(canvas, font);
    }
}

#[cfg(test)]
mod tests {
    use meiga_core::theme;
    use meiga_render::{FontSystem, pixel};

    use super::*;
    use crate::view::FONT_FAMILIES;

    /// The ASCII form of the host of Windows, for the hosts of the tests.
    fn ascii(host: &str) -> Option<String> {
        match host {
            "аpple.com" => Some("xn--pple-43d.com".to_owned()),
            _ => None,
        }
    }

    #[test]
    fn the_tip_says_what_a_click_does_and_where_the_link_goes() {
        assert_eq!(
            tip("https://example.com/a?b=c", 80, ascii),
            "Ctrl+click to open example.com\nhttps://example.com/a?b=c"
        );
        assert_eq!(
            tip("file:///C:/x/a.txt", 80, ascii),
            "Ctrl+click to open\nfile:///C:/x/a.txt"
        );
        // A host that looks like another one shows as the browser looks it
        // up, and the URI as the link has it.
        assert_eq!(
            tip("https://user@аpple.com:8080/x", 80, ascii),
            "Ctrl+click to open xn--pple-43d.com\nhttps://user@аpple.com:8080/x"
        );
    }

    #[test]
    fn the_tip_shows_the_end_of_the_host_where_the_link_goes() {
        // A user that looks like a host, and that a long URI would show
        // alone: the host after it is the one that shows.
        let user = format!(
            "https://login.example.com:443-{}@evil.example/",
            "a".repeat(200)
        );
        let shown = tip(&user, 40, ascii);
        assert!(
            shown.starts_with("Ctrl+click to open evil.example\n"),
            "{shown}"
        );
        // A host too long for the room, from its end.
        let long = "https://login.example.com.evil.example/";
        assert_eq!(
            tip(long, 30, ascii).lines().next(),
            Some("Ctrl+click to open …il.example")
        );
        // In a room too narrow for both, the host alone: up to the one where
        // the first line would have room for an ellipsis of the host only.
        assert_eq!(
            tip(long, 20, ascii).lines().next(),
            Some("…le.com.evil.example")
        );
        assert_eq!(tip(long, 13, ascii).lines().next(), Some("…evil.example"));
        assert_eq!(tip(long, 8, ascii).lines().next(), Some("…example"));
    }

    #[test]
    fn the_tip_of_a_link_that_does_not_open_says_why() {
        assert_eq!(
            tip("ms-settings:display", 80, ascii),
            "meiga only opens links to web pages (http and https) and to files (file).\n\
             ms-settings:display"
        );
        assert_eq!(
            tip("file://server/share/a", 80, ascii),
            format!("{}\nfile://server/share/a", why(Refusal::Place))
        );
        // What could hide what it says shows as a replacement, and the
        // host is not converted.
        assert_eq!(
            tip("https://аpple.com/a\u{202e}txt.exe", 80, ascii),
            format!(
                "{}\nhttps://аpple.com/a\u{fffd}txt.exe",
                why(Refusal::Malformed)
            )
        );
    }

    #[test]
    fn the_question_shows_the_path_that_opens() {
        let asked = question(r"C:\x\a.exe");
        assert!(asked.contains("\n\nC:\\x\\a.exe\n\n"), "{asked}");
        assert!(asked.ends_with("Open it?"), "{asked}");
    }

    #[test]
    fn the_tip_of_a_link_shows_after_the_pause_next_to_the_cell_of_the_pointer() {
        const PAUSE: Duration = Duration::from_millis(400);
        let mut tip = LinkTip::new();
        tip.set_delay(PAUSE);
        let (cell, area) = (Size::new(7, 16), Rect::new(0, 40, 1000, 640));
        let at = Rect::new(70, 100, 77, 116);
        let on = |uri: &str| Some((at, uri.to_owned()));
        let now = Instant::now();
        let tick = |tip: &mut LinkTip, at: Instant| tip.tick(at, 96, cell, area, ascii);
        tip.hover(on("https://example.com"));
        assert!(tip.wants_frame());
        assert_eq!(tick(&mut tip, now), Some(now + PAUSE));
        // The pointer moves on the link before the pause ends: the pause
        // starts again.
        tip.moved();
        let moved = now + PAUSE / 2;
        assert_eq!(tick(&mut tip, moved), Some(moved + PAUSE));
        assert_eq!(tick(&mut tip, moved + PAUSE), None);
        let (text, layout) = tip.tip.shown().expect("the tip shows");
        assert_eq!(text, "Ctrl+click to open example.com\nhttps://example.com");
        // Two lines, below the cell, from its left.
        assert_eq!((layout.tip().left, layout.tip().top), (70, 120));
        assert_eq!(layout.text().height(), 32);
        // The pointer moves on the same link: it stays.
        tip.moved();
        tip.hover(on("https://example.com"));
        assert!(tip.is_shown());
        // Another link: it hides, and the new one waits for its pause.
        tip.hover(on("https://other.example"));
        assert!(!tip.is_shown());
        let later = now + 2 * PAUSE;
        assert_eq!(tick(&mut tip, later), Some(later + PAUSE));
        assert_eq!(tick(&mut tip, later + PAUSE), None);
        assert!(tip.tip.shown().is_some());
        // A button goes down: it hides, and does not show again on that link.
        tip.dismiss();
        tip.take_damage(&mut |_| {});
        tip.hover(on("https://other.example"));
        assert_eq!(tick(&mut tip, later + 3 * PAUSE), None);
        assert!(tip.tip.shown().is_none());
        // Away from it, and back: it waits for its pause again.
        tip.hover(None);
        assert!(!tip.wants_frame());
        tip.hover(on("https://other.example"));
        assert!(tip.wants_frame());
    }

    #[test]
    fn the_tip_of_a_link_draws_in_the_colours_of_the_window() {
        let fonts = FontSystem::new().unwrap();
        let mut font = Font::new(&fonts, &FONT_FAMILIES, 9.0, 96).unwrap();
        let cell = font.cell();
        let mut tip = LinkTip::new();
        tip.set_delay(Duration::ZERO);
        let ui = theme::NOITE.ui;
        tip.set_ui(ui);
        let size = Size::new(400, 200);
        let at = Rect::new(10, 10, 10 + cell.width as i32, 10 + cell.height as i32);
        tip.hover(Some((at, "https://example.com".to_owned())));
        tip.tick(Instant::now(), 96, cell, Rect::new(0, 0, 400, 200), ascii);
        let edge = tip.tip.shown().expect("the tip shows").1.tip();
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 400).unwrap();
        tip.draw(&mut canvas, &mut font);
        let middle = (edge.left + edge.right) / 2;
        assert_eq!(
            pixels[edge.top as usize * 400 + middle as usize],
            pixel(ui.border)
        );
        // Another theme draws it again.
        tip.take_damage(&mut |_| {});
        tip.set_ui(theme::LOUSA.ui);
        let mut damage = Vec::new();
        tip.take_damage(&mut |area| damage.push(area));
        assert_eq!(damage, [edge]);
    }
}
