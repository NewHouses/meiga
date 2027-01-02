//! The tab bar, at the top of the window, as in Windows Terminal: a tab for
//! each session, with its title, or the name of its profile, and its close
//! button; and after the last one, the button that opens a tab with the
//! default profile, joined to the one that opens the menu of the profiles
//! (ADR 0020 and 0022). It is always there, also with one tab.
//!
//! The pointer highlights the tab and the button under it. The left button
//! shows a tab as soon as it goes down on it, as in Chrome, and a double
//! click on a tab, as Windows counts them, edits its name, in a field in the
//! place of its title (ADR 0031). The buttons act when the left button goes
//! up on the same button where it went down: moving away first takes the
//! click back. The middle button closes the tab where it goes down and up,
//! and the right one opens its menu, where it goes up, without showing it
//! (ADR 0021). The other clicks on the tabs do nothing.
//!
//! When even the narrowest tabs do not fit, the bar scrolls them (ADR 0025):
//! the wheel, forward and backward or to the sides, an item for each of its
//! steps, a tab or the label of a group (ADR 0045); and the buttons on the
//! sides of the tabs, an item for each press, and again while the left
//! button stays down on them. The tab that is shown is always in view. When
//! the close button or the middle button closes a tab, the other tabs keep
//! their width and their place until the pointer leaves the bar, so that
//! the close button of the next one comes under it, as in Windows Terminal
//! and in Chrome.
//!
//! The left button also drags the tab where it goes down, once the pointer
//! goes past the threshold of Windows from there (subphase 6.4), as in
//! Firefox: the tab follows the pointer without animation, always in the
//! strip, and its gap goes to the place nearest to it, which keeps the
//! groups whole. The tab goes into the group of its gap, as Chrome decides
//! it, and the only tab of a group drags its group; and from its label, the
//! button drags a group whole, which the bar shows collapsed meanwhile,
//! while the other tabs keep their width (subphase 6.5). Only what moves is
//! drawn again. The pointer can leave the bar meanwhile, and what it drags
//! only moves along it. When the pointer pushes it against a side of the
//! strip, the strip scrolls an item at once, and another one every 100 ms,
//! the pace of the buttons on its sides once they repeat; the tabs that
//! keep their width keep it. When the button goes up, the tabs move it
//! where its gap is; Esc, which the program does not get, and the loss of
//! the mouse put it back. Either way, the tab that is shown has to be in
//! view. While a button is down on the bar, the wheel does nothing, and
//! while the left one drags, the pointer highlights nothing.
//!
//! Before its title, a tab may have one indicator: that its program ended
//! without closing it, or could not start; that something works in it, also
//! while it is shown (ADR 0068); or, while it is hidden, that its program
//! rang the bell, or wrote something. Each of them is a symbol that does not
//! move, except the one of what works, a ring that turns: the only
//! animation of the bar. It turns also if Windows has its animations off,
//! as it often has over Remote Desktop: as in a browser, that it turns is
//! what says that something works.
//!
//! On the right of the bar, a gear is the button of the settings page (ADR
//! 0066), which stays lit while the page is open, as the button of the
//! explorer, on the left, while its panel is. Before it, a disc half full
//! goes from the dark theme to the light one, or back (ADR 0067).
//!
//! The tabs go in the bar or, if the settings say so, in a column on the
//! left of the window, below it, as in Warp (ADR 0069): one below another,
//! with their four corners round, and with the folder of each one below its
//! title, if the settings say that too. The bar keeps its buttons, and shows
//! the title of the tab that is shown. The mouse does the same with the tabs
//! in the column as in the bar, up and down instead of to the sides; and the
//! left button also pulls the edge of the column, where the pointer says so,
//! to change its width, until Esc gives it the one that it had.
//!
//! While the window has the title bar of meiga, the bar is its title bar
//! (ADR 0027): after those buttons go the ones of the window, minimize,
//! maximize or restore, and close, as in Windows 11. They act as the other buttons,
//! when the left button goes up on the same one where it went down, and the
//! pointer highlights them: the close button, in red. Without the focus,
//! their glyphs are dimmer. The rest of the bar is the caption of the
//! window: dragging it moves the window, and a double click maximizes or
//! restores it, as Windows does with its own; the right button opens the
//! menu of the window, where it goes up; and the band above the tabs, while
//! the window is not maximized, resizes it. Those clicks never reach the
//! bar. While a menu of meiga is open, the rest of the bar is client area,
//! and a click on it only closes the menu.
//!
//! The bar only draws what changed: a title, the highlight of a tab or of a
//! button, the rings that turn, and all of it when its layout changes or it
//! scrolls.
//!
//! The groups of tabs look as in Chrome (ADR 0045): before the tabs of a
//! group, its label, a chip of its colour, from the palette of Chrome for
//! dark themes or from the one for light themes, with its name in dark text
//! or in white, whichever reads better on it (ADR 0067), or a square of its
//! colour without a name; below its tabs, a line of its colour; and around
//! its active tab, a stroke of its colour, which keeps that tab joined to
//! the terminal. In a column, where no tab is joined to the terminal, the
//! line goes on the left of its tabs, which are further in than the others,
//! and there is no stroke. A click on the label collapses the group or
//! expands it, when the left button goes up on it, as on the buttons; the
//! right button opens the menu of the group where it goes up, also on the
//! counter (ADR 0046). A collapsed group shows only its label, with the
//! first indicator of its hidden tabs before its name, and, if the active
//! tab is one of its tabs, that tab and a counter of the others, which
//! expands the group, as in Firefox. Before each frame, the bar takes the
//! row of tabs again from the tabs, if it changed. While the name of a group
//! is edited, in a field in its label, the label has the widest room for it,
//! and keeps it after a button that goes down on the bar ends the editing,
//! until the pointer leaves the bar, as the tabs that keep their width.

use std::cmp::Ordering;
use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::mem;
use std::ops::Range;
use std::time::{Duration, Instant};

use meiga_core::color::{Palette, Rgb};
use meiga_core::config;
use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::language;
use meiga_core::model::{self, Group, GroupId, TabId};
use meiga_core::mouse::{Button, ClickSettings, Clicks, DragThreshold};
use meiga_core::shortcut::{Action, Chord, Shortcuts};
use meiga_core::text::{self, CellChar};
use meiga_core::theme::{self, Scheme, Ui};
use meiga_core::ui::spinner::{STEPS, Turn};
use meiga_core::ui::tabbar::{CaptionButton, Column, Item, Layout, Part, Side};
use meiga_core::ui::tooltip;
use meiga_render::{Blending, Canvas, Error, Font, FontStyle, FontSystem};

use crate::rename::View;
use crate::tabs::TabAction;
use crate::tooltip::Tooltip;
use crate::view::FONT_FAMILIES;

/// The size of the titles, in points: the font of the terminal, smaller,
/// and without its zoom.
const FONT_POINTS: f32 = 9.0;

/// The colours of the bar are the ones of the window of the theme
/// ([`Ui`]); the active tab has the ones of the terminal, so that it looks
/// joined to it. The close button of the window keeps the colours of the one
/// of Windows 11 and of Windows Terminal in every theme: red under the
/// pointer, with a white glyph; and pressed, the red at 90 % over the bar,
/// with the white at 70 %.
const CLOSE_HOVERED: Rgb = Rgb::new(0xc4, 0x2b, 0x1c);
const CLOSE_GLYPH: Rgb = Rgb::WHITE;
const CLOSE_PRESSED: u8 = 230;
const CLOSE_PRESSED_GLYPH: u8 = 179;
/// The glyphs of the buttons of the window without the focus, and the title
/// that the bar shows while the tabs are in a column: halfway between the
/// text and the bar.
const INACTIVE_GLYPH: u8 = 128;
/// The folder below the title of a tab, in a column: the colour of the
/// title, a third of the way to what is behind it, or the closest one that
/// reads well there.
const FOLDER: u8 = 85;

/// The dark text of the labels, as in Chrome on all the colours of its dark
/// palette, and of their indicators, also the red cross and the bell, which
/// some colours would hide. On most of the colours of the light palette,
/// white reads better, and both are white (ADR 0067).
const GROUP_TEXT: Rgb = Rgb::new(0x20, 0x21, 0x24);
/// A label under the pointer, or of a group that the left button drags: its
/// colour, a fifth of the way to white, or to black if its text is white.
const LABEL_HOVERED: u8 = 51;
/// The selected text of a name that is edited in a label: on its colour,
/// three tenths of the way to the dark text, as the dark text and the white
/// one stay readable on it.
const LABEL_SELECTION: u8 = 77;
/// The counter of the hidden tabs of a collapsed group: its text in the
/// colour of the group, or in the closest one that reads well there (ADR
/// 0067), on that colour at a fifth over the bar, or at a third under the
/// pointer.
const COUNTER: u8 = 51;
const COUNTER_HOVERED: u8 = 85;

/// While the left button stays down on a button that scrolls the tabs, and
/// the pointer on it, they scroll another item after `FIRST_REPEAT`, as the
/// scroll bar of the terminal, and then after each `REPEAT`, as the
/// buttons of Windows Terminal. While the pointer pushes a dragged tab or
/// group against a side of the strip, the strip scrolls an item at once,
/// and then another one after each `REPEAT` (subphases 6.4 and 6.5).
const FIRST_REPEAT: Duration = Duration::from_millis(250);
const REPEAT: Duration = Duration::from_millis(100);

/// What the tab of a content shows: the name that the user gave it or,
/// without one, the title of its program or, without one, the name of its
/// profile; and an indicator, if it has one.
pub trait Label {
    fn label(&self) -> &str;

    fn indicator(&self) -> Option<Indicator> {
        None
    }

    /// The folder of its shell, if it is known: the second line of its tab
    /// in a column of two lines (ADR 0069).
    fn folder(&self) -> Option<&str> {
        None
    }
}

/// The ring of a tab where something works, at its weakest, right before its
/// head, over its background: behind the head, which has all the colour, it
/// fades to this (ADR 0068).
const RING_TAIL: f32 = 0.15;

/// What a tab tells before its title (ADR 0025). Only one shows: the first
/// one that the tab has, in this order, which is also the order of the
/// type: the first is the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Indicator {
    /// Its program ended without closing it, or could not start: until it
    /// starts again, also while the tab is shown.
    Ended,
    /// While it was hidden, its program rang the bell.
    Bell,
    /// Something works in it, a command of its shell or a program that says
    /// so, also while the tab is shown (ADR 0068).
    Working,
    /// While it was hidden, its program wrote something.
    Activity,
}

impl Indicator {
    /// How many cells it takes before the title, which a blank one
    /// separates from it.
    const fn cells(self) -> usize {
        match self {
            Self::Bell | Self::Working => 2,
            Self::Ended | Self::Activity => 1,
        }
    }

    /// The colour of its symbol in a tab whose title has `color`, with the
    /// colours of the window `ui`: the red of the end, the yellow of the
    /// bell, and the colour of the title for the work and the activity.
    const fn ink(self, color: Rgb, ui: &Ui) -> Rgb {
        match self {
            Self::Ended => ui.ended,
            Self::Bell => ui.bell,
            Self::Working | Self::Activity => color,
        }
    }
}

/// How the window frames the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Whether the bar is the title bar of the window, with its buttons:
    /// while the window has the title bar of meiga.
    pub buttons: bool,
    /// How many pixels above the tabs resize the window from its top edge.
    pub band: u32,
    /// Whether the window is maximized: its button restores it then.
    pub maximized: bool,
}

/// A part of the bar that the pointer highlights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// A tab, but not its close button.
    Tab(TabId),
    Close(TabId),
    /// The label of a group, which collapses it or expands it.
    Label(GroupId),
    /// The counter of the tabs that a collapsed group hides, which expands
    /// it.
    Counter(GroupId),
    New,
    Profiles,
    Explorer,
    /// The button that switches between the dark and the light theme.
    Mode,
    Settings,
    Scroll(Side),
    /// The edge of the column of the tabs, which the left button pulls.
    Edge,
    /// A button of the window.
    Caption(CaptionButton),
}

impl Target {
    /// The tab that the target is in.
    const fn tab(self) -> Option<TabId> {
        match self {
            Target::Tab(id) | Target::Close(id) => Some(id),
            Target::Label(_)
            | Target::Counter(_)
            | Target::New
            | Target::Profiles
            | Target::Explorer
            | Target::Mode
            | Target::Settings
            | Target::Scroll(_)
            | Target::Edge
            | Target::Caption(_) => None,
        }
    }

    /// What its tooltip says, if it has one: what the button does, as the buttons of Windows Terminal and the
    /// ones of the window in Windows 11 (subphase 8.3). The button that
    /// maximizes the window restores it while it is `maximized`, and the one
    /// of the theme goes to the other one of `scheme`, the one that the
    /// window has. Neither the tabs, nor the labels, nor the buttons that
    /// scroll the tabs, nor the edge of their column have one.
    fn tip(self, maximized: bool, scheme: Scheme) -> Option<&'static str> {
        match self {
            Target::New => Some(language::pick("New tab", "Nova tab")),
            Target::Profiles => Some(language::pick("Profiles", "Perfís")),
            Target::Explorer => Some(language::pick("Explorer", "Explorador")),
            Target::Mode => Some(match scheme {
                Scheme::Dark => language::pick("Light theme", "Tema claro"),
                Scheme::Light => language::pick("Dark theme", "Tema escuro"),
            }),
            Target::Settings => Some(language::pick("Settings", "Configuración")),
            Target::Caption(CaptionButton::Minimize) => {
                Some(language::pick("Minimize", "Minimizar"))
            }
            Target::Caption(CaptionButton::Maximize) if maximized => {
                Some(language::pick("Restore down", "Restaurar"))
            }
            Target::Caption(CaptionButton::Maximize) => {
                Some(language::pick("Maximize", "Maximizar"))
            }
            Target::Caption(CaptionButton::Close) => Some(language::pick("Close", "Pechar")),
            Target::Tab(_)
            | Target::Close(_)
            | Target::Label(_)
            | Target::Counter(_)
            | Target::Scroll(_)
            | Target::Edge => None,
        }
    }

    /// Whether it has a tooltip, whatever it says.
    fn has_tip(self) -> bool {
        self.tip(false, Scheme::Dark).is_some()
    }
}

/// The chords of the shortcuts that do what the buttons of the bar do,
/// which their tooltips show: the first ones, with the ones of
/// `config.toml`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Chords {
    new_tab: Option<Chord>,
    profiles: Option<Chord>,
    explorer: Option<Chord>,
    mode: Option<Chord>,
    settings: Option<Chord>,
}

/// A button of the mouse that went down on the bar, and acts if it goes up
/// on the same place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    /// The left button, on a tab, which it showed: it drags it once the
    /// pointer goes past the threshold of Windows (subphase 6.4).
    Tab(TabId, Drag),
    /// The left button, on the close button of a tab.
    Close(TabId),
    /// The left button, on the label of a group: it drags the group once the
    /// pointer goes past the threshold of Windows, or collapses or expands
    /// it if it goes up before (subphase 6.5).
    Label(GroupId, Drag),
    /// The left button, on the counter of a collapsed group.
    Counter(GroupId),
    /// The left button, on the button that opens a tab.
    New,
    /// The left button, on the button that opens the menu of the profiles.
    Profiles,
    /// The left button, on the button that opens the explorer.
    Explorer,
    /// The left button, on the button that switches between the dark and the
    /// light theme.
    Mode,
    /// The left button, on the button that opens the settings page.
    Settings,
    /// The left button, on a button that scrolls the tabs: they scrolled,
    /// and scroll again while it stays down.
    Scroll(Side),
    /// The left button, on the edge of the column of the tabs: it pulls the
    /// edge, or nothing until it goes up, once Esc ended it (ADR 0069).
    Edge(Option<Pull>),
    /// The left button, on a button of the window.
    Caption(CaptionButton),
    /// The middle button, on a tab.
    Middle(TabId),
    /// The right button, on a tab.
    Right(TabId),
    /// The right button, on the label or the counter of a group: the menu
    /// of the group opens when it goes up there (subphase 6.3).
    RightGroup(GroupId),
}

/// How the left button pulls the edge of the column of the tabs (ADR 0069).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pull {
    /// The edge goes `grab` pixels on the right of the pointer, as where the
    /// button went down.
    grab: i32,
    /// The width of the column before, as the settings say it.
    before: u16,
}

/// What the left button does with the tab or the label of a group where it
/// went down (subphases 6.4 and 6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    /// It went down at this point, and the pointer did not go past the
    /// threshold of Windows from it yet: the tab, or the group, stays.
    Waiting(Point),
    /// It drags the tab, or the group: the pointer is at `at` along the row
    /// of the tabs, or along their column, `grab` pixels after where it
    /// wants the start of the tab, or of the chip of the label, or before
    /// it, in the margin of the label.
    Moving { grab: i32, at: i32 },
    /// The window moved or changed scale before the drag started: nothing
    /// moves until the button goes up, but on the label, it collapses or
    /// expands its group as a click (subphase 6.5).
    Stopped,
    /// Esc put the tab or the group back, or the bar no longer shows it:
    /// nothing moves until the button goes up, which does nothing.
    Ended,
}

/// Where a name is edited: in the tab at this index, in the place of its
/// title, or in the label of the group at this index of the groups of the
/// window, in the place of its name (subphase 6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edited {
    Tab(usize),
    Label(usize),
}

/// How a tab looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Active,
    Hovered,
    Plain,
}

/// How a tab is drawn.
struct Style<'a> {
    look: Look,
    /// Whether the separator on its left is drawn: between two plain tabs.
    separator: bool,
    /// The field where its name is edited, which goes in the place of its
    /// title.
    field: Option<&'a View<'a>>,
    /// The colour of its group, if it is the active tab of a group, or,
    /// while the pointer drags it alone, of the group of its gap (subphase
    /// 6.5): the colour of the stroke around it.
    group: Option<Rgb>,
}

pub struct TabBar {
    /// The fonts of the system, for a new font when the scale changes.
    fonts: FontSystem,
    font: Font,
    dpi: u32,
    /// The colours of the window, of its theme (ADR 0054).
    ui: Ui,
    layout: Layout,
    /// Where the tabs go, as the settings say it, with the width that their
    /// column has while the left button pulls its edge.
    place: config::Tabs,
    /// The height of the window, in pixels: the column goes down to there.
    bottom: u32,
    /// Where the pointer is, while it is over the bar.
    pointer: Option<Point>,
    hover: Option<Target>,
    pressed: Option<Press>,
    /// While the left button is down on a button that scrolls the tabs,
    /// when they scroll again, once the first frame after the press has set
    /// it; and while it drags a tab or a group that the pointer pushes
    /// against a side of the strip, when the strip scrolls again, once a
    /// frame has started to scroll it: until then, none.
    repeat: Option<Instant>,
    /// The scroll that the turns of the wheel left, and how far past it the
    /// strip is, in 120ths of a pixel: once something else scrolls the strip
    /// elsewhere, to a whole pixel, nothing is past it.
    wheel: (u32, u32),
    /// How many tabs of the column scroll for each notch of the wheel, the
    /// lines that Windows says; `None` for all the ones that it shows.
    wheel_lines: Option<u32>,
    /// The index of the tab that the close button or the middle button
    /// closes now.
    closing: Option<usize>,
    /// Tabs closed with the mouse while the pointer is on the bar: the
    /// others keep their width and their place until it leaves it.
    frozen: bool,
    /// The tab that is shown has to be in view: the next frame scrolls the
    /// tabs for it, once the bar is not frozen.
    reveal: bool,
    /// How the window frames the bar.
    frame: Frame,
    /// Whether the window has the focus: the glyphs of its buttons are
    /// dimmer without it.
    focused: bool,
    /// Whether the panel of the explorer is open: its button stays lit.
    explorer: bool,
    /// Whether the settings page is open: its button stays lit.
    settings: bool,
    /// When Windows takes two clicks as a double click.
    click_settings: ClickSettings,
    /// How far the pointer goes from where the left button went down on a
    /// tab, or on the label of a group, before it drags it.
    drag_threshold: DragThreshold,
    /// The clicks of the left button on the tabs, and the tab of the last
    /// one: a double click on a tab edits its name.
    clicks: Clicks,
    clicked: Option<TabId>,
    /// The areas that changed since the last frame.
    damage: Vec<Rect>,
    /// The cells of a title, kept to avoid an allocation for each one.
    cells: Vec<CellChar>,
    /// The row of tabs as the tabs say it now, kept to avoid an allocation
    /// for each frame, which compares it with the one of the layout.
    row: Vec<Item>,
    /// The tabs of the row of the layout in its order, kept for the same
    /// reason, which draws them in that order.
    order: Vec<usize>,
    /// The first indicator of the hidden tabs of each group, by its index,
    /// as the row has it now, and as it had it before the last frame: it
    /// can change and keep the width of the label.
    hidden: Vec<Option<Indicator>>,
    hidden_before: Vec<Option<Indicator>>,
    /// The text of a counter, kept for the same reason.
    counter: String,
    /// The group whose name is edited in its label, if one is: the label
    /// has the widest room for its name meanwhile.
    editing: Option<GroupId>,
    /// The group whose name was edited until a button went down on the bar,
    /// if one was: its label keeps that room until the pointer leaves the
    /// bar, as the tabs that keep their width.
    kept: Option<GroupId>,
    /// The group that the left button drags by its label, if it drags one:
    /// the row shows it collapsed meanwhile, with only its label, as Chrome
    /// and Firefox (subphase 6.5).
    dragged_group: Option<GroupId>,
    /// The tooltip of the button that the pointer is on, and the chords
    /// that it shows (subphase 8.3).
    tip: Tooltip<Target>,
    chords: Chords,
    /// The turn of the rings of the tabs where something works (ADR 0068).
    turn: Turn,
}

impl TabBar {
    /// The bar of `tabs` tabs in a window whose client area has `client`
    /// pixels at `dpi`, which frames it as `frame` says, with the tabs where
    /// `place` says and a font of `fonts`, in the colours of the default
    /// theme. The window does not have the focus yet.
    pub fn new(
        fonts: &FontSystem,
        dpi: u32,
        client: Size,
        tabs: usize,
        frame: Frame,
        place: config::Tabs,
    ) -> Result<Self, Error> {
        let font = Font::new(fonts, &FONT_FAMILIES, FONT_POINTS, dpi)?;
        let mut bar = Self {
            fonts: fonts.clone(),
            font,
            dpi,
            ui: theme::DEFAULT.ui,
            layout: Layout::new(dpi, client.width, tabs, frame.band),
            place,
            bottom: client.height,
            pointer: None,
            hover: None,
            pressed: None,
            repeat: None,
            wheel: (0, 0),
            wheel_lines: Some(3),
            closing: None,
            frozen: false,
            reveal: false,
            frame,
            focused: false,
            explorer: false,
            settings: false,
            click_settings: ClickSettings::default(),
            drag_threshold: DragThreshold::default(),
            clicks: Clicks::new(),
            clicked: None,
            damage: Vec::new(),
            cells: Vec::new(),
            row: Vec::new(),
            order: Vec::new(),
            hidden: Vec::new(),
            hidden_before: Vec::new(),
            counter: String::new(),
            editing: None,
            kept: None,
            dragged_group: None,
            tip: Tooltip::new(),
            chords: Chords::default(),
            turn: Turn::default(),
        };
        bar.set_column();
        Ok(bar)
    }

    /// The tabs go in the column that the settings say, as high as the
    /// window, or in the bar.
    fn set_column(&mut self) {
        let column = Column::of(self.place, self.dpi, self.bottom);
        self.layout.set_column(column);
    }

    /// The height of the bar, in pixels, where the terminal starts.
    pub const fn height(&self) -> u32 {
        self.layout.height()
    }

    /// Where each part of the bar is, for the title bar of the window.
    pub const fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Whether a button of the mouse went down on the bar and did not go up
    /// yet: meanwhile, the bar gets all the events of the mouse.
    pub const fn is_pressed(&self) -> bool {
        self.pressed.is_some()
    }

    /// Whether the left button drags a tab, or a group, or the edge of the
    /// column.
    pub const fn is_dragging(&self) -> bool {
        matches!(
            self.pressed,
            Some(
                Press::Tab(_, Drag::Moving { .. })
                    | Press::Label(_, Drag::Moving { .. })
                    | Press::Edge(Some(_))
            )
        )
    }

    /// Whether the left button pulls the edge of the column, or the pointer
    /// is on it, without a button down: it says that it can be pulled.
    pub fn is_on_edge(&self) -> bool {
        match self.pressed {
            Some(press) => matches!(press, Press::Edge(Some(_))),
            None => self.hover == Some(Target::Edge),
        }
    }

    /// Whether `at` is on the bar, or on the column.
    pub fn contains(&self, at: Point) -> bool {
        self.layout
            .areas()
            .iter()
            .any(|area| area.contains_point(at))
    }

    /// The tab at `index`, as far as the bar draws it: its part in the
    /// strip, which is empty if the strip does not show it.
    pub fn tab(&self, index: usize) -> Rect {
        self.layout.tab(index).intersection(self.layout.strip())
    }

    /// The buttons that open a tab and the menu of the profiles, which
    /// opens below them.
    pub fn buttons(&self) -> Rect {
        self.layout.new_tab().union(self.layout.profiles())
    }

    /// The font of the titles, which the menus use too.
    pub const fn font_mut(&mut self) -> &mut Font {
        &mut self.font
    }

    /// The colours of the window are `ui` from now on: all of the bar is
    /// drawn again, and its tooltip.
    pub fn set_ui(&mut self, ui: Ui) {
        if mem::replace(&mut self.ui, ui) != ui {
            self.damage_all();
        }
        self.tip.set_ui(ui);
        self.refresh_tip();
    }

    /// The tooltips of the buttons show the chords of `shortcuts` that do
    /// what the buttons do (subphase 8.3).
    pub fn set_shortcuts(&mut self, shortcuts: &Shortcuts) {
        self.chords = Chords {
            new_tab: shortcuts.chord_of(Action::NewTab),
            profiles: shortcuts.chord_of(Action::ProfileMenu),
            explorer: shortcuts.chord_of(Action::Explorer),
            mode: shortcuts.chord_of(Action::SwitchMode),
            settings: shortcuts.chord_of(Action::Settings),
        };
        self.refresh_tip();
    }

    /// The pointer stays `delay` on a button before its tooltip shows: the
    /// hover time of Windows.
    pub const fn set_tip_delay(&mut self, delay: Duration) {
        self.tip.set_delay(delay);
    }

    /// Its text, and the one of the menus, mixes with its background as
    /// `blending` says from now on, also with the font of another scale:
    /// all of the bar is drawn again.
    pub fn set_blending(&mut self, blending: Blending) {
        if self.font.blending() != blending {
            self.font.set_blending(blending);
            self.damage_all();
        }
    }

    /// The size of the cells of the titles.
    pub const fn cell(&self) -> Size {
        self.font.cell()
    }

    /// Where the title of the tab at `index` goes, whose content is
    /// `content`, after its indicator, if it has one, as far as the strip
    /// shows it: there goes the field where its name is edited.
    pub fn text_area(&self, index: usize, content: &impl Label) -> Rect {
        self.title(index, content)
            .0
            .intersection(self.layout.strip())
    }

    /// The label of the group at `group` of the groups of the window, its
    /// chip from the band above the tabs to the bottom of the bar, or as
    /// high as its place in the column of the tabs, as far as the strip
    /// shows it: the menu of the group opens below it, as the menu of a tab
    /// below the tab.
    pub fn label_column(&self, group: usize) -> Rect {
        let (Some(chip), Some(column)) = (self.layout.label(group), self.layout.label_area(group))
        else {
            return Rect::EMPTY;
        };
        Rect {
            left: chip.left,
            right: chip.right,
            ..column
        }
        .intersection(self.layout.strip())
    }

    /// Where the name of the group at `group` goes in its label, as far as
    /// the strip shows it: there goes the field where it is edited.
    pub fn label_text_area(&self, group: usize) -> Rect {
        self.layout
            .label_text(group)
            .map_or(Rect::EMPTY, |text| text.intersection(self.layout.strip()))
    }

    /// Scrolls the tabs at once, if they do not fit, so that the label of
    /// the group at `group` is in view: a menu opens below it, or its name
    /// is edited in it.
    pub fn scroll_to_label<T>(&mut self, tabs: &model::Window<T>, group: usize) {
        if self.layout.reveal_label(group) {
            self.scrolled(tabs);
        }
    }

    /// The name of `group` is edited in its label from now on, or, with
    /// `None`, the name of no group: its label has the widest room for the
    /// name meanwhile, and the whole bar is drawn again, with its scroll.
    pub fn set_editing<T: Label>(&mut self, tabs: &model::Window<T>, group: Option<GroupId>) {
        if mem::replace(&mut self.editing, group) != group {
            self.groups_changed(tabs);
        }
    }

    /// A button went down on the bar, and ends the editing of the name of a
    /// group, if one is edited in its label: the label keeps the widest room
    /// until the pointer leaves the bar, so that the button acts on what was
    /// under the pointer, as after a tab that closes with the mouse (ADR
    /// 0025). It is drawn again, without the field.
    pub fn keep_label<T>(&mut self, tabs: &model::Window<T>) {
        let Some(id) = self.editing.take() else {
            return;
        };
        self.kept = Some(id);
        if let Some(group) = tabs.groups().iter().position(|group| group.id() == id) {
            self.group_label_changed(group);
        }
    }

    /// The field in the label of the group at `group` changed: the label is
    /// drawn again.
    pub fn group_label_changed(&mut self, group: usize) {
        if let Some(area) = self.layout.label_area(group) {
            self.damage(area);
        }
    }

    /// The client area of the window has `client` pixels now: the tabs get
    /// their width again, also if they kept it, and the one that is shown
    /// has to be in view. In the bar, they do not see the height.
    pub fn resize<T>(&mut self, client: Size, tabs: &model::Window<T>) {
        let old = mem::replace(&mut self.bottom, client.height);
        let taller = old != client.height && self.layout.column().is_some();
        if taller || client.width != self.layout.width() {
            self.frozen = false;
            self.reveal = true;
            self.layout.resize(client.width);
            self.set_column();
            self.relayout(tabs);
        }
    }

    /// The settings say where the tabs go, `place`: they go there from now
    /// on, and the one that is shown has to be in view. What the left button
    /// drags goes back first, as with Esc.
    pub fn set_place<T: Label>(&mut self, tabs: &model::Window<T>, place: config::Tabs) {
        if place == self.place {
            return;
        }
        self.cancel_drag(tabs);
        self.stop_waiting();
        self.place = place;
        self.frozen = false;
        self.reveal = true;
        self.set_column();
        self.pointer = self.pointer.filter(|&at| self.contains(at));
        self.relayout(tabs);
    }

    /// The width of the column of the tabs, in pixels, which the terminal
    /// starts after: none while they go in the bar.
    pub fn column_width(&self) -> u32 {
        self.layout.column().map_or(0, Rect::width)
    }

    /// Whether the tabs show their folders, below their titles: in a column,
    /// if the settings say so.
    pub fn shows_folders(&self) -> bool {
        self.place.folders && self.layout.column().is_some()
    }

    /// The window moved to a monitor with `dpi`: a font and a layout for
    /// it, whose strip shows the tab that is shown. If DirectWrite cannot
    /// make the font, the old one stays. A tab or a group that the left
    /// button drags goes on in the new layout, with the pointer on the same
    /// point of it, at the new scale; a press on a tab or a label that waits
    /// for the threshold of Windows drags nothing from then on (see
    /// [`TabBar::window_moved`]).
    pub fn set_dpi<T: Label>(&mut self, dpi: u32, tabs: &model::Window<T>) {
        if dpi == self.dpi {
            return;
        }
        let old = mem::replace(&mut self.dpi, dpi);
        if let Ok(mut font) = Font::new(&self.fonts, &FONT_FAMILIES, FONT_POINTS, dpi) {
            font.set_blending(self.font.blending());
            self.font = font;
        }
        self.frozen = false;
        self.reveal = true;
        self.wheel = (0, 0);
        self.layout = Layout::new(dpi, self.layout.width(), 0, self.layout.band());
        self.set_column();
        // The labels, with the cells of the new font.
        self.take_row(tabs);
        self.layout.set_row(self.row.iter().copied());
        self.stop_waiting();
        self.pressed = match self.pressed {
            Some(Press::Tab(id, Drag::Moving { grab, at })) => Some(Press::Tab(
                id,
                Drag::Moving {
                    grab: rescale(grab, old, dpi),
                    at,
                },
            )),
            Some(Press::Label(id, Drag::Moving { grab, at })) => Some(Press::Label(
                id,
                Drag::Moving {
                    grab: rescale(grab, old, dpi),
                    at,
                },
            )),
            Some(Press::Edge(Some(pull))) => Some(Press::Edge(Some(Pull {
                grab: rescale(pull.grab, old, dpi),
                ..pull
            }))),
            pressed => pressed,
        };
        self.redrag(tabs);
        self.relayout(tabs);
    }

    /// The window frames the bar as `frame` says now. Another band moves the
    /// parts of the bar down or up, and the tabs keep their width and their
    /// scroll; with or without the buttons of the window, the parts stay,
    /// since the bar always keeps the room of those buttons. Either way, all
    /// of the bar is drawn again. With the same band, once the window is
    /// maximized or restored, only the button that does it changes, if the
    /// bar has the buttons; but a maximized window has no band, so with the
    /// title bar of meiga the band changes too.
    pub fn set_frame<T>(&mut self, frame: Frame, tabs: &model::Window<T>) {
        let old = mem::replace(&mut self.frame, frame);
        if old.band != frame.band || old.buttons != frame.buttons {
            self.layout.set_band(frame.band);
            self.relayout(tabs);
        } else if old.maximized != frame.maximized && frame.buttons {
            self.damage(self.layout.caption(CaptionButton::Maximize));
            // Its tooltip says what it does now.
            self.refresh_tip();
        }
    }

    /// The window gained or lost the focus: the glyphs of its buttons
    /// change, and the title in the bar, if it has one.
    pub fn set_focused(&mut self, focused: bool) {
        if mem::replace(&mut self.focused, focused) != focused && self.frame.buttons {
            self.damage(self.layout.captions());
            self.damage(self.heading().unwrap_or(Rect::EMPTY));
        }
    }

    /// Where the title of the tab that is shown goes in the bar, while the
    /// tabs go in a column: if the bar is the title bar of the window, since
    /// the one of Windows shows the title too.
    fn heading(&self) -> Option<Rect> {
        self.layout.heading().filter(|_| self.frame.buttons)
    }

    /// Windows takes two clicks as a double click as `settings` says.
    pub const fn set_click_settings(&mut self, settings: ClickSettings) {
        self.click_settings = settings;
    }

    /// The pointer goes as far as `threshold` says from where the left
    /// button went down on a tab, or on the label of a group, before it
    /// drags it: what Windows says for the scale of the window.
    pub const fn set_drag_threshold(&mut self, threshold: DragThreshold) {
        self.drag_threshold = threshold;
    }

    /// The panel of the explorer opened, or closed: its button is lit while
    /// it is open.
    pub fn set_explorer(&mut self, open: bool) {
        if mem::replace(&mut self.explorer, open) != open {
            self.damage(self.layout.explorer());
        }
    }

    /// The settings page opened, or closed: its button is lit while it is
    /// open.
    pub fn set_settings(&mut self, open: bool) {
        if mem::replace(&mut self.settings, open) != open {
            self.damage(self.layout.settings());
        }
    }

    /// A button went down where the bar does not get it: as in Windows, a
    /// click on a tab before it and another one after it are not a double
    /// click.
    pub fn forget_clicks(&mut self) {
        self.clicks.reset();
    }

    /// Tabs opened or closed, but not one alone: [`TabBar::tab_closed`].
    /// The tabs get their width again, also if they kept it, but while the
    /// left button drags a group by its label, until it drops it (see
    /// `keeps_widths`), and the one that is shown has to be in view. A tab
    /// or a group that the left button drags goes on in the new row, if the
    /// bar still shows it.
    pub fn tabs_changed<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.closing = None;
        self.frozen = false;
        self.reveal = true;
        self.take_new_row(tabs);
        self.redrag(tabs);
        self.relayout(tabs);
    }

    /// The groups changed: one collapsed or expanded, from its label or its
    /// counter, or got another name, colour or tabs; or the name of a group
    /// is edited in its label from now on, or no longer. The tabs get their
    /// width again, also if they kept it, but while the left button drags a
    /// group by its label, and the strip keeps its scroll, as far as it can,
    /// so that the label stays under the pointer, as after the wheel.
    pub fn groups_changed<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.closing = None;
        self.frozen = false;
        self.take_new_row(tabs);
        self.redrag(tabs);
        self.relayout(tabs);
    }

    /// The tab that was at `index` closed. If the close button or the
    /// middle button closed it, or tabs closed so before, with the pointer
    /// still on the bar, the other tabs keep their width and their place
    /// until it leaves it: the one on its right goes where it was, with its
    /// close button under the pointer. The last tab lets the others get
    /// their width at once, as in Windows Terminal, and so do the keyboard
    /// and the menus, if no tab closed so before.
    pub fn tab_closed<T: Label>(&mut self, tabs: &model::Window<T>, index: usize) {
        let with_mouse = self.closing.take() == Some(index);
        if self.pointer.is_some() && index < tabs.tab_count() && (with_mouse || self.frozen) {
            self.frozen = true;
            self.reveal = true;
            self.take_row(tabs);
            self.layout.keep_widths(self.row.iter().copied());
            self.redrag(tabs);
            self.relayout(tabs);
        } else {
            self.tabs_changed(tabs);
        }
    }

    /// Another tab is shown, or the one that is shown is chosen again: it
    /// has to be in view.
    pub const fn shown(&mut self) {
        self.reveal = true;
    }

    /// The tabs moved the tab that the left button dropped, where the bar
    /// shows it already, or the group that it dropped, which the bar shows
    /// where the pointer dropped it until then (subphase 6.5): the bar takes
    /// their row again if it changed, and always after a group (see
    /// [`TabBar::settle`]), the tabs that kept their width keep it, the
    /// pointer highlights again what is under it, and the tab comes into
    /// view if it is the one that is shown, or the group has it. If they
    /// did not move the tab there, the bar takes their row again too.
    pub fn tab_moved<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.settle(tabs);
        let hover = self.pointer.and_then(|at| self.hover_at(tabs, at));
        self.set_hover(tabs, hover);
    }

    /// Before a frame: takes the row of tabs again, if it changed, as when
    /// another tab is shown next to its collapsed group, or the indicator of
    /// a tab that a collapsed group hides changes, or the left button
    /// dropped a group, which the layout shows where it was dragged until
    /// then; and scrolls the tabs so that the one that is shown is in view,
    /// if it has to be, and the bar is not frozen, nor does the left button
    /// drag a tab or a group, until it drops it. With the same row, a label
    /// whose first indicator of the hidden tabs changed is drawn again.
    pub fn settle<T: Label>(&mut self, tabs: &model::Window<T>) {
        mem::swap(&mut self.hidden, &mut self.hidden_before);
        self.take_row(tabs);
        // A group dropped after others of the same shape leaves a row with
        // the same items, which mean other tabs now (subphase 6.5).
        let dropped = !self.is_dragging()
            && (self.layout.dragged().is_some() || self.layout.dragged_group().is_some());
        if dropped || !self.layout.has_row(&self.row) {
            if self.keeps_widths() {
                self.layout.keep_widths(self.row.iter().copied());
            } else {
                self.layout.set_row(self.row.iter().copied());
            }
            self.redrag(tabs);
            self.relayout(tabs);
        } else {
            for group in 0..self.hidden.len() {
                if self.hidden_before.get(group) != self.hidden.get(group)
                    && let Some(area) = self.layout.label_area(group)
                {
                    self.damage(area);
                }
            }
        }
        if self.reveal && !self.frozen && !self.is_dragging() {
            self.reveal = false;
            if self.layout.reveal(tabs.active_index()) {
                self.scrolled(tabs);
            }
        }
    }

    /// Before a frame, after [`TabBar::settle`]: turns at `now` the rings of
    /// the tabs where something works, and of the labels of the collapsed
    /// groups that hide them, as far as the strip shows them (ADR 0068). At
    /// each step, only they are drawn again. Returns when the next step
    /// comes: never while the bar shows no ring.
    pub fn spin<T: Label>(&mut self, tabs: &model::Window<T>, now: Instant) -> Option<Instant> {
        let (moved, next) = self.turn.tick(now);
        let strip = self.layout.strip();
        let (count, groups) = (tabs.tabs().len(), tabs.groups().len());
        let mut shown = false;
        for index in 0..count + groups {
            let ring = match index.checked_sub(count) {
                None => self.ring(tabs, index),
                Some(group) => self.label_ring(tabs, group),
            };
            if let Some(ring) = ring.map(|ring| ring.intersection(strip))
                && !ring.is_empty()
            {
                shown = true;
                if moved {
                    self.damage(ring);
                }
            }
        }
        if !shown {
            self.turn.stop();
            return None;
        }
        next
    }

    /// The slot of the ring of the tab at `index`, if the bar shows the tab,
    /// and something works in it.
    fn ring<T: Label>(&self, tabs: &model::Window<T>, index: usize) -> Option<Rect> {
        let content = tabs.tabs().get(index)?.content();
        if content.indicator() != Some(Indicator::Working) || !self.layout.shows(index) {
            return None;
        }
        self.title(index, content).1.map(|(_, slot)| slot)
    }

    /// The slot of the ring of the label of the group at `index`, if it has
    /// one: if something works in the tabs that the group hides, and its
    /// name, which a field would cover, is not edited.
    fn label_ring<T>(&self, tabs: &model::Window<T>, index: usize) -> Option<Rect> {
        let group = tabs.groups().get(index)?;
        let indicator = self.hidden.get(index).copied().flatten();
        if indicator != Some(Indicator::Working) || self.editing == Some(group.id()) {
            return None;
        }
        self.name(index, group, indicator)?.1.map(|(_, slot)| slot)
    }

    /// The label of the tab at `index` changed, or its indicator, or its
    /// folder: its lines are drawn again, and if it is the title of the tab
    /// that is `shown`, the one in the bar above the column too. A tab that
    /// the bar does not show draws nothing, also when its program changes its
    /// title: the next frame takes the row again, and draws again the label of
    /// its group if the indicator that it shows changes.
    pub fn label_changed(&mut self, index: usize, shown: bool) {
        if self.layout.shows(index) {
            self.damage(self.lines(index).intersection(self.layout.strip()));
        }
        if shown {
            self.damage(self.heading().unwrap_or(Rect::EMPTY));
        }
    }

    /// Where the lines of the tab at `index` go: its title, and its folder
    /// below it, if the tabs have two lines.
    fn lines(&self, index: usize) -> Rect {
        let title = self.layout.title(index);
        self.layout
            .subtitle(index)
            .map_or(title, |folder| title.union(folder))
    }

    /// Puts in `row` the row of tabs that `tabs` has now: each tab that the
    /// bar shows; the label of each group, before its tabs, with its name,
    /// or with the widest room for it while it is edited, or the label keeps
    /// that room; and if the group is collapsed, the first indicator of its
    /// hidden tabs before its name, which goes in `hidden` too; and after the
    /// active tab of a collapsed group, the counter of the other tabs of the
    /// group, if it has more. The group that the left button drags by its
    /// label goes collapsed, with only its label, also without its active
    /// tab (subphase 6.5).
    fn take_row<T: Label>(&mut self, tabs: &model::Window<T>) {
        // A cell is a few dozen pixels.
        let cell = self.font.cell().width.max(1);
        let cells = |count: usize| {
            u32::try_from(count)
                .unwrap_or(u32::MAX)
                .saturating_mul(cell)
        };
        let active = tabs.active_index();
        self.row.clear();
        self.hidden.clear();
        self.hidden.resize(tabs.groups().len(), None);
        let mut current: Option<(GroupId, usize, bool)> = None;
        for (index, tab) in tabs.tabs().iter().enumerate() {
            let group = tab.group();
            if group != current.map(|(id, _, _)| id) {
                current = group.and_then(|id| {
                    let at = tabs.groups().iter().position(|group| group.id() == id)?;
                    let group = &tabs.groups()[at];
                    let dragged = self.dragged_group == Some(id);
                    let collapsed = group.is_collapsed() || dragged;
                    let hidden = collapsed
                        .then(|| hidden_indicator(tabs, id, dragged))
                        .flatten();
                    self.hidden[at] = hidden;
                    let indicator = hidden.map(Indicator::cells);
                    let name = text::width(group.name());
                    let text = if self.editing == Some(id) || self.kept == Some(id) {
                        // The widest room, for the field of its name.
                        u32::MAX
                    } else {
                        cells(match (indicator, name) {
                            (Some(indicator), 0) => indicator,
                            // And a blank cell between them.
                            (Some(indicator), name) => indicator + 1 + name,
                            (None, name) => name,
                        })
                    };
                    self.row.push(Item::Label {
                        group: at,
                        text,
                        collapsed,
                    });
                    Some((id, at, collapsed))
                });
            }
            let in_group = current.map(|(_, at, _)| at);
            let collapsed = current.is_some_and(|(_, _, collapsed)| collapsed);
            let dragged = current.is_some_and(|(id, _, _)| self.dragged_group == Some(id));
            if collapsed && (index != active || dragged) {
                continue;
            }
            self.row.push(Item::Tab {
                index,
                group: in_group,
            });
            if let (true, Some((id, at, _))) = (collapsed, current) {
                let hidden = tabs
                    .group_range(id)
                    .map_or(0, |range| range.len().saturating_sub(1));
                if hidden > 0 {
                    // "+" and the digits of the number.
                    let digits = hidden.checked_ilog10().map_or(1, |log| log as usize + 1);
                    self.row.push(Item::Counter {
                        group: at,
                        text: cells(1 + digits),
                    });
                }
            }
        }
    }

    /// The parts of the bar moved: the pointer may be on another one, and
    /// all of it is drawn again; the tooltip that shows goes where its
    /// button is now.
    fn relayout<T>(&mut self, tabs: &model::Window<T>) {
        self.damage.clear();
        self.damage_all();
        self.hover = self.pointer.and_then(|at| self.hover_at(tabs, at));
        self.tip.hover(self.hover.filter(|target| target.has_tip()));
        self.refresh_tip();
    }

    /// The strip scrolled, and nothing else moved: with the tabs in their
    /// column, only the column is drawn again, and the pointer may be on
    /// another tab. In the bar, they move as `relayout` says.
    fn scrolled<T>(&mut self, tabs: &model::Window<T>) {
        match self.layout.column() {
            Some(column) => {
                self.damage(column);
                self.hover = self.pointer.and_then(|at| self.hover_at(tabs, at));
            }
            None => self.relayout(tabs),
        }
    }

    /// The pointer moved to `at`: on the bar or, while a button is down on
    /// it, anywhere. With the left button down on a tab, or on the label of
    /// a group, it drags the tab, or the group, once it goes past the
    /// threshold of Windows; on the edge of the column, it pulls it at once.
    /// On the button that it was on, the pause of the tooltip starts again
    /// (subphase 8.3). Returns whether it came onto the bar, whose leave the
    /// window has to follow then.
    pub fn moved<T: Label>(&mut self, tabs: &model::Window<T>, at: Point) -> bool {
        // First, since the column may reach the pointer then.
        if let Some(Press::Edge(Some(pull))) = self.pressed {
            self.pull_edge(tabs, pull, at);
        }
        let inside = self.contains(at);
        let entered = inside && self.pointer.is_none();
        // Windows also sends moves to where the pointer already is.
        let went = self.pointer != Some(at);
        self.pointer = inside.then_some(at);
        match self.pressed {
            Some(Press::Tab(id, drag)) => self.drag_to(tabs, id, drag, at),
            Some(Press::Label(id, drag)) => self.drag_group_to(tabs, id, drag, at),
            _ => {}
        }
        let hover = self.hover_at(tabs, at);
        if went && hover == self.hover {
            self.tip.moved();
        }
        self.set_hover(tabs, hover);
        entered
    }

    /// The pointer went to `at` with the left button down on the tab `id`,
    /// as `drag` says: past the threshold of Windows from where the button
    /// went down, it starts to drag the tab, and keeps under it the point of
    /// the tab where the button went down; while it drags it, the tab
    /// follows it, and the only tab of a group takes its group with it
    /// (subphase 6.5). A tab that the strip cuts comes into view first, as
    /// the tab that is shown, and the pointer keeps the point of the tab
    /// that the strip brought where the button went down, or the nearest
    /// one. If the bar no longer shows the tab, the drag ends at once (see
    /// `redrag`).
    fn drag_to<T: Label>(&mut self, tabs: &model::Window<T>, id: TabId, drag: Drag, at: Point) {
        let grab = match drag {
            Drag::Waiting(from) if self.drag_threshold.passed(from, at) => {
                // As in Windows, a click before a drag and one after it are
                // not a double click.
                self.clicks.reset();
                let tab = tabs.index_of(id).map_or(Rect::EMPTY, |index| {
                    if self.layout.reveal(index) {
                        self.scrolled(tabs);
                    }
                    self.layout.tab(index)
                });
                let tab = self.layout.extent(tab);
                let last = (tab.end - tab.start - 1).max(0);
                let from = self.layout.along(from);
                from.saturating_sub(tab.start).clamp(0, last)
            }
            Drag::Moving { grab, .. } => grab,
            Drag::Waiting(_) | Drag::Stopped | Drag::Ended => return,
        };
        let at = self.layout.along(at);
        self.pressed = Some(Press::Tab(id, Drag::Moving { grab, at }));
        self.redrag(tabs);
    }

    /// The pointer went to `at` with the left button down on the label of
    /// the group `id`, as `drag` says (subphase 6.5): past the threshold of
    /// Windows from where the button went down, it starts to drag the group,
    /// which the row shows collapsed meanwhile, with only its label, as
    /// Chrome and Firefox do, while the other tabs keep their width, and the
    /// whole bar is drawn again. A label that the strip cuts comes into view
    /// first, as a tab, and the pointer keeps under it the point of the
    /// label, on its chip or in a margin, where the button went down, or the
    /// nearest one; while it drags it, the label follows it. If the row no
    /// longer has the label, the drag ends at once (see `redrag`).
    fn drag_group_to<T: Label>(
        &mut self,
        tabs: &model::Window<T>,
        id: GroupId,
        drag: Drag,
        at: Point,
    ) {
        let grab = match drag {
            Drag::Waiting(from) if self.drag_threshold.passed(from, at) => {
                let Some(group) = tabs
                    .groups()
                    .iter()
                    .position(|group| group.id() == id)
                    .filter(|&group| self.layout.label(group).is_some())
                else {
                    self.pressed = Some(Press::Label(id, Drag::Ended));
                    return;
                };
                // A label that the strip cuts comes into view first; then the
                // row shows its group collapsed, the tabs before it keep their
                // width, and the label its place: see `keeps_widths`.
                self.layout.reveal_label(group);
                self.dragged_group = Some(id);
                self.take_new_row(tabs);
                self.relayout(tabs);
                // The point of the label, on its chip or in a margin around
                // it, where the button went down, from the start of the chip.
                match (self.layout.label(group), self.layout.label_area(group)) {
                    (Some(chip), Some(area)) => {
                        let chip = self.layout.extent(chip);
                        let area = self.layout.extent(area);
                        let last = (area.end - 1).max(area.start);
                        self.layout.along(from).clamp(area.start, last) - chip.start
                    }
                    _ => 0,
                }
            }
            Drag::Moving { grab, .. } => grab,
            Drag::Waiting(_) | Drag::Stopped | Drag::Ended => return,
        };
        let at = self.layout.along(at);
        self.pressed = Some(Press::Label(id, Drag::Moving { grab, at }));
        self.redrag(tabs);
    }

    /// The pointer went to `at` while the left button pulls the edge of the
    /// column, as `pull` says: the edge keeps its distance to the pointer,
    /// as far as the column can be as wide or as narrow.
    fn pull_edge<T>(&mut self, tabs: &model::Window<T>, pull: Pull, at: Point) {
        let right = at.x.saturating_add(pull.grab);
        if let Some(width) = self.layout.column_width(right, self.dpi) {
            self.set_width(tabs, width);
        }
    }

    /// The column of the tabs is `width` wide from now on, as the settings
    /// say it.
    fn set_width<T>(&mut self, tabs: &model::Window<T>, width: u16) {
        self.place.width = width;
        self.set_column();
        self.relayout(tabs);
    }

    /// Drags the tab or the group that the left button drags where the
    /// pointer wants it, in the row that the layout has now: after the
    /// pointer moved, or the row changed. If the bar no longer shows the
    /// tab, or the label of the group, the drag ends, and nothing moves
    /// until the button goes up.
    fn redrag<T: Label>(&mut self, tabs: &model::Window<T>) {
        match self.pressed {
            Some(Press::Tab(id, Drag::Moving { grab, at })) => {
                match tabs.index_of(id).filter(|&index| self.layout.shows(index)) {
                    Some(index) => {
                        for area in self.layout.drag(index, at.saturating_sub(grab)) {
                            self.damage(area);
                        }
                    }
                    None => {
                        self.pressed = Some(Press::Tab(id, Drag::Ended));
                        self.put_back(tabs, id);
                    }
                }
            }
            Some(Press::Label(id, Drag::Moving { grab, at })) => {
                let group = tabs
                    .groups()
                    .iter()
                    .position(|group| group.id() == id)
                    .filter(|&group| self.layout.label(group).is_some());
                match group {
                    Some(group) => {
                        for area in self.layout.drag_group(group, at.saturating_sub(grab)) {
                            self.damage(area);
                        }
                    }
                    None => {
                        self.pressed = Some(Press::Label(id, Drag::Ended));
                        self.end_group_drag(tabs);
                    }
                }
            }
            _ => {}
        }
    }

    /// Esc went down while the left button drags a tab, a group or the edge
    /// of the column: it goes back where it was, and nothing moves until the
    /// button goes up. Returns whether the button dragged something.
    pub fn cancel_drag<T: Label>(&mut self, tabs: &model::Window<T>) -> bool {
        match self.pressed {
            Some(Press::Tab(id, Drag::Moving { .. })) => {
                self.pressed = Some(Press::Tab(id, Drag::Ended));
                self.put_back(tabs, id);
                true
            }
            Some(Press::Label(id, Drag::Moving { .. })) => {
                self.pressed = Some(Press::Label(id, Drag::Ended));
                self.end_group_drag(tabs);
                true
            }
            Some(Press::Edge(Some(pull))) => {
                self.pressed = Some(Press::Edge(None));
                self.set_width(tabs, pull.before);
                true
            }
            _ => false,
        }
    }

    /// The tab `id`, which the left button dragged, goes back where it was,
    /// in its group, if it is still dragged, alone or with its group, and
    /// the pointer highlights again what is under it. If it is the tab that
    /// is shown, it has to be in view, as when it is dropped elsewhere: the
    /// strip may have scrolled by itself meanwhile.
    fn put_back<T>(&mut self, tabs: &model::Window<T>, id: TabId) {
        self.repeat = None;
        for area in self.layout.cancel_drag() {
            self.damage(area);
        }
        self.reveal |= tabs.active().id() == id;
        let hover = self.pointer.and_then(|at| self.hover_at(tabs, at));
        self.set_hover(tabs, hover);
    }

    /// The group that the left button dragged by its label is no longer
    /// dragged: the row shows it as it is again, expanded if it was, where
    /// it was or where the tabs moved it, and the whole bar is drawn again.
    /// If the tab that is shown is in the group, it has to be in view, as
    /// after a tab is dropped.
    fn end_group_drag<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.repeat = None;
        let Some(id) = self.dragged_group.take() else {
            return;
        };
        self.reveal |= tabs.active().group() == Some(id);
        self.take_new_row(tabs);
        self.relayout(tabs);
    }

    /// Takes the row of tabs from `tabs` again, as a frame does (see
    /// [`TabBar::settle`]): the tabs that keep their width keep it, and the
    /// others get it again.
    fn take_new_row<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.take_row(tabs);
        if self.keeps_widths() {
            self.layout.keep_widths(self.row.iter().copied());
        } else {
            self.layout.set_row(self.row.iter().copied());
        }
    }

    /// Whether the tabs keep their width when the row changes: after tabs
    /// closed with the mouse, until the pointer leaves the bar (ADR 0025),
    /// and while the left button drags a group by its label, which the row
    /// shows collapsed meanwhile, so that the label stays under the pointer
    /// (subphase 6.5).
    const fn keeps_widths(&self) -> bool {
        self.frozen || self.dragged_group.is_some()
    }

    /// The left button went up while it dragged the tab `id`: the tab goes
    /// where its gap is, in the group of its gap (subphase 6.5). If that is
    /// another place, or another group, the bar shows it there from now on,
    /// and asks the tabs to move it there; otherwise it goes back. The only
    /// tab of a group took its group along: the bar asks the tabs to move
    /// the group, and takes the row again once they do (see
    /// [`TabBar::tab_moved`]). Either way, the tab has to be in view if it
    /// is the one that is shown. Only what changed is drawn again, but for
    /// a group.
    fn drop_tab<T>(&mut self, tabs: &model::Window<T>, id: TabId) -> Option<TabAction> {
        let after = self.layout.drop_after();
        let action = tabs.index_of(id).and_then(|from| {
            if self.layout.dragged_group().is_some() {
                let group = tabs.tabs()[from].group()?;
                let range = tabs.group_range(group)?;
                let to = group_drop_index(tabs, range.clone(), after);
                return (to != range.start).then_some(TabAction::MoveGroup(group, to));
            }
            let to = drop_index(tabs, from, after);
            let group = self
                .layout
                .dragged_into()
                .and_then(|group| tabs.groups().get(group))
                .map(Group::id);
            (to != from || group != tabs.tabs()[from].group())
                .then_some(TabAction::Move(id, to, group))
        });
        match action {
            Some(TabAction::Move(_, to, _)) => {
                for area in self.layout.drop_dragged(to) {
                    self.damage(area);
                }
            }
            Some(_) => {}
            None => {
                self.put_back(tabs, id);
                return None;
            }
        }
        self.reveal |= tabs.active().id() == id;
        action
    }

    /// The left button went up while it dragged the group `id` by its label
    /// (subphase 6.5): the group goes where its gap is. If that is another
    /// place, the bar asks the tabs to move it there, and takes the row
    /// again once they do (see [`TabBar::tab_moved`]); otherwise it shows
    /// it again where it was. Either way, the group is shown as it is,
    /// expanded if it was, and the tab that is shown comes into view if it
    /// is in the group.
    fn drop_group<T: Label>(&mut self, tabs: &model::Window<T>, id: GroupId) -> Option<TabAction> {
        let to = tabs.group_range(id).and_then(|range| {
            let to = group_drop_index(tabs, range.clone(), self.layout.drop_after());
            (to != range.start).then_some(to)
        });
        let Some(to) = to else {
            self.end_group_drag(tabs);
            return None;
        };
        self.dragged_group = None;
        self.reveal |= tabs.active().group() == Some(id);
        Some(TabAction::MoveGroup(id, to))
    }

    /// What the pointer highlights at `at`: nothing while it drags a tab, a
    /// group or the edge of the column.
    fn hover_at<T>(&self, tabs: &model::Window<T>, at: Point) -> Option<Target> {
        if self.is_dragging() {
            None
        } else {
            self.target_at(tabs, at)
        }
    }

    /// The pointer left the bar, or the window. Tabs that kept their width
    /// get it again, and so does the label that kept the room of its name;
    /// but not while the left button drags something, until it drops it (ADR
    /// 0047, decision 11, and `keeps_widths`): Windows says that the pointer
    /// left the window also while meiga holds the mouse.
    pub fn left<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.pointer = None;
        self.closing = None;
        self.set_hover(tabs, None);
        if self.is_dragging() {
            return;
        }
        if self.kept.take().is_some() {
            self.groups_changed(tabs);
        } else {
            self.thaw(tabs);
        }
    }

    /// Scrolls the tabs at once, if they do not fit, so that the one at
    /// `index` is in view: a menu opens below it.
    pub fn scroll_to_tab<T>(&mut self, tabs: &model::Window<T>, index: usize) {
        if self.layout.reveal(index) {
            self.scrolled(tabs);
        }
    }

    /// `button` went down where the pointer is, at `now`. Returns what it
    /// asks of the tabs: the left button shows the tab under it at once, and
    /// may drag it from then on, or edits its name if it is the second click
    /// on it in a row, a double click; and scrolls the tabs on a button that
    /// scrolls them, if they can scroll; and it pulls the edge of the column
    /// from then on. On a button, or the middle or the right one on a tab,
    /// it waits until it goes up, and the bar gets all the events of the
    /// mouse meanwhile, as with the left one on a tab.
    pub fn down<T>(
        &mut self,
        tabs: &model::Window<T>,
        button: Button,
        now: Instant,
    ) -> Option<TabAction> {
        // As in Windows, the tooltip hides, until the pointer leaves the
        // button.
        self.tip.dismiss();
        // Another button is already down on the bar.
        if self.pressed.is_some() {
            return None;
        }
        self.closing = None;
        let target = self.hover;
        if let (Button::Left, Some(Target::Tab(id))) = (button, target) {
            let action = self.click_tab(id, now);
            // A double click edits the name, and drags nothing.
            if let (TabAction::Activate(_), Some(at)) = (action, self.pointer) {
                self.pressed = Some(Press::Tab(id, Drag::Waiting(at)));
            }
            return Some(action);
        }
        // Another press between two clicks on a tab, also where the bar has
        // nothing: as in Windows, they are not a double click.
        self.clicks.reset();
        let target = target?;
        let press = match (button, target) {
            (Button::Left, Target::Close(id)) => Press::Close(id),
            (Button::Left, Target::Label(id)) => {
                Press::Label(id, self.pointer.map_or(Drag::Stopped, Drag::Waiting))
            }
            (Button::Left, Target::Counter(id)) => Press::Counter(id),
            (Button::Left, Target::New) => Press::New,
            (Button::Left, Target::Profiles) => Press::Profiles,
            (Button::Left, Target::Explorer) => Press::Explorer,
            (Button::Left, Target::Mode) => Press::Mode,
            (Button::Left, Target::Settings) => Press::Settings,
            (Button::Left, Target::Caption(caption)) => Press::Caption(caption),
            (Button::Left, Target::Scroll(side)) => {
                if !self.scroll(tabs, side, |layout| layout.step(side)) {
                    return None;
                }
                // The first frame says when they scroll again.
                self.repeat = None;
                Press::Scroll(side)
            }
            (Button::Left, Target::Edge) => Press::Edge(self.pull()),
            (Button::Middle, Target::Tab(id) | Target::Close(id)) => Press::Middle(id),
            (Button::Right, Target::Tab(id) | Target::Close(id)) => Press::Right(id),
            (Button::Right, Target::Label(id) | Target::Counter(id)) => Press::RightGroup(id),
            _ => return None,
        };
        self.pressed = Some(press);
        self.damage_press(tabs, press);
        None
    }

    /// How the left button pulls the edge of the column from where the
    /// pointer is.
    fn pull(&self) -> Option<Pull> {
        let (column, at) = (self.layout.column()?, self.pointer?);
        Some(Pull {
            grab: column.right.saturating_sub(at.x),
            before: self.place.width,
        })
    }

    /// The left button went down on the tab `id` at `now`: it shows it, or
    /// edits its name if it is the second click on it in a row. As in
    /// Windows, the click after a double click is a single one again.
    fn click_tab(&mut self, id: TabId, now: Instant) -> TabAction {
        let Some(at) = self.pointer else {
            return TabAction::Activate(id);
        };
        let count = self
            .clicks
            .press(Button::Left, at, now, &self.click_settings);
        let again = self.clicked.replace(id) == Some(id);
        if count != 2 {
            return TabAction::Activate(id);
        }
        self.clicks.reset();
        if again {
            TabAction::Rename(id)
        } else {
            TabAction::Activate(id)
        }
    }

    /// `button` went up where the pointer is. Returns what its press asks
    /// of the tabs, if it went down on the same place: to close a tab, to
    /// open one, to open the menu of the profiles, or the one of a tab
    /// where the pointer is, to collapse or expand a group, or to open its
    /// menu where the pointer is, or what a button of the window does; or,
    /// wherever it goes up, to move the tab or the group that the left
    /// button drags where its gap is, if that is another place, or another
    /// group for a tab; or to save the width of the column whose edge it
    /// pulls, if it is another one. The left button that scrolls the tabs
    /// stops.
    pub fn up<T: Label>(&mut self, tabs: &model::Window<T>, button: Button) -> Option<TabAction> {
        let press = self.pressed?;
        if let (Press::Tab(id, drag), Button::Left) = (press, button) {
            let action = match drag {
                Drag::Moving { .. } => self.drop_tab(tabs, id),
                Drag::Waiting(_) | Drag::Stopped | Drag::Ended => None,
            };
            self.pressed = None;
            self.repeat = None;
            // The pointer highlights again what is under it, once the tabs
            // move the tab, if they move it: see `tab_moved`.
            if action.is_none() {
                let hover = self.pointer.and_then(|at| self.target_at(tabs, at));
                self.set_hover(tabs, hover);
            }
            return action;
        }
        if let (Press::Label(id, drag), Button::Left) = (press, button) {
            self.pressed = None;
            self.repeat = None;
            self.damage_press(tabs, press);
            // The whole bar is drawn again after a drag, once the group is
            // shown as it is.
            return match drag {
                Drag::Waiting(_) | Drag::Stopped => {
                    (self.hover == Some(Target::Label(id))).then_some(TabAction::ToggleGroup(id))
                }
                Drag::Moving { .. } => self.drop_group(tabs, id),
                Drag::Ended => None,
            };
        }
        if let (Press::Edge(pull), Button::Left) = (press, button) {
            self.pressed = None;
            let hover = self.pointer.and_then(|at| self.target_at(tabs, at));
            self.set_hover(tabs, hover);
            let width = self.place.width;
            return pull
                .filter(|pull| pull.before != width)
                .map(|_| TabAction::ColumnWidth(width));
        }
        let on_tab = |id| self.hover.is_some_and(|hover| hover.tab() == Some(id));
        let on_group =
            |id| matches!(self.hover, Some(Target::Label(of) | Target::Counter(of)) if of == id);
        let action = match (press, button) {
            (Press::Close(id), Button::Left) => {
                (self.hover == Some(Target::Close(id))).then_some(TabAction::CloseTab(id))
            }
            (Press::Counter(id), Button::Left) => {
                (self.hover == Some(Target::Counter(id))).then_some(TabAction::ExpandGroup(id))
            }
            (Press::New, Button::Left) => {
                (self.hover == Some(Target::New)).then_some(TabAction::New)
            }
            (Press::Profiles, Button::Left) => (self.hover == Some(Target::Profiles))
                .then_some(TabAction::ProfileMenu { keyboard: false }),
            (Press::Explorer, Button::Left) => {
                (self.hover == Some(Target::Explorer)).then_some(TabAction::Explorer)
            }
            (Press::Mode, Button::Left) => {
                (self.hover == Some(Target::Mode)).then_some(TabAction::SwitchMode)
            }
            (Press::Settings, Button::Left) => {
                (self.hover == Some(Target::Settings)).then_some(TabAction::Settings)
            }
            (Press::Caption(caption), Button::Left) => {
                (self.hover == Some(Target::Caption(caption))).then_some(match caption {
                    CaptionButton::Minimize => TabAction::Minimize,
                    CaptionButton::Maximize => TabAction::ToggleMaximize,
                    CaptionButton::Close => TabAction::CloseWindow,
                })
            }
            (Press::Scroll(_), Button::Left) => None,
            (Press::Middle(id), Button::Middle) => on_tab(id).then_some(TabAction::CloseTab(id)),
            (Press::Right(id), Button::Right) => self
                .pointer
                .filter(|_| on_tab(id))
                .map(|at| TabAction::Menu(id, at)),
            (Press::RightGroup(id), Button::Right) => self
                .pointer
                .filter(|_| on_group(id))
                .map(|at| TabAction::GroupMenu(id, at)),
            // Another button: the press goes on.
            _ => return None,
        };
        if let Some(TabAction::CloseTab(id)) = action {
            self.closing = tabs.index_of(id);
        }
        self.pressed = None;
        self.repeat = None;
        self.damage_press(tabs, press);
        action
    }

    /// The window no longer gets all the events of the mouse: the press is
    /// taken back, and what the left button dragged, a tab, a group or the
    /// edge of the column, goes back where it was.
    pub fn capture_lost<T: Label>(&mut self, tabs: &model::Window<T>) {
        self.repeat = None;
        if let Some(press) = self.pressed.take() {
            self.damage_press(tabs, press);
            match press {
                Press::Tab(id, _) => self.put_back(tabs, id),
                Press::Label(..) => self.end_group_drag(tabs),
                Press::Edge(Some(pull)) => self.set_width(tabs, pull.before),
                _ => {}
            }
        }
    }

    /// The window moved on the screen. A press of the left button on a tab,
    /// or on the label of a group, that waits for the pointer to go past the
    /// threshold of Windows drags nothing until the button goes up, since
    /// the point where it went down is no longer where the pointer is, but
    /// on the label it is still a click; a tab or a group that it drags goes
    /// on, under the pointer.
    pub fn window_moved(&mut self) {
        self.stop_waiting();
    }

    /// A press of the left button on a tab, or on the label of a group, that
    /// waits for the pointer to go past the threshold of Windows drags
    /// nothing from now on: the window moved, or changed scale. On the
    /// label, it still collapses or expands its group if the button goes up
    /// there, as Chrome does with a press that did not drag (subphase 6.5).
    fn stop_waiting(&mut self) {
        self.pressed = match self.pressed {
            Some(Press::Tab(id, Drag::Waiting(_))) => Some(Press::Tab(id, Drag::Stopped)),
            Some(Press::Label(id, Drag::Waiting(_))) => Some(Press::Label(id, Drag::Stopped)),
            pressed => pressed,
        };
    }

    /// While the left button stays down on a button that scrolls the tabs,
    /// scrolls them another item, if it is time at `now`, and the pointer is
    /// on that button; and while it drags a tab or a group against a side of
    /// the strip, scrolls the strip towards it. Shows the tooltip of the
    /// button that the pointer stayed on for the pause. Returns when to do
    /// it again: never once they cannot scroll further, and until the
    /// pointer comes back onto the button, whose highlight a frame draws
    /// then, or pushes what it drags again, which asks for a frame (see
    /// [`TabBar::wants_frame`]); or when the pause of the pointer ends.
    pub fn tick<T>(&mut self, tabs: &model::Window<T>, now: Instant) -> Option<Instant> {
        let repeat = match self.pressed {
            Some(Press::Scroll(side)) => self.repeat_scroll(tabs, side, now),
            Some(Press::Tab(_, Drag::Moving { .. }) | Press::Label(_, Drag::Moving { .. })) => {
                self.push_strip(tabs, now)
            }
            _ => None,
        };
        let Self {
            tip,
            layout,
            chords,
            frame,
            ui,
            font,
            dpi,
            ..
        } = self;
        let label = |target: Target| target.tip(frame.maximized, ui.scheme);
        let tip = tip.tick(now, |target| {
            tip_content(target, label(target)?, layout, chords, *dpi, font.cell())
        });
        match (repeat, tip) {
            (Some(repeat), Some(tip)) => Some(repeat.min(tip)),
            (repeat, tip) => repeat.or(tip),
        }
    }

    /// The tooltip that shows takes the text and the place of its button
    /// now.
    fn refresh_tip(&mut self) {
        let Self {
            tip,
            layout,
            chords,
            frame,
            ui,
            font,
            dpi,
            ..
        } = self;
        let label = |target: Target| target.tip(frame.maximized, ui.scheme);
        tip.refresh(|target| {
            tip_content(target, label(target)?, layout, chords, *dpi, font.cell())
        });
    }

    /// The left button stays down on the button that scrolls the tabs
    /// towards `side`: see [`TabBar::tick`].
    fn repeat_scroll<T>(
        &mut self,
        tabs: &model::Window<T>,
        side: Side,
        now: Instant,
    ) -> Option<Instant> {
        if self.hover != Some(Target::Scroll(side)) || !self.layout.can_scroll(side) {
            return None;
        }
        let due = *self.repeat.get_or_insert(now.checked_add(FIRST_REPEAT)?);
        if now < due {
            return Some(due);
        }
        self.scroll(tabs, side, |layout| layout.step(side));
        self.repeat = now.checked_add(REPEAT);
        self.repeat.filter(|_| self.layout.can_scroll(side))
    }

    /// While the pointer pushes the tab or the group that the left button
    /// drags against a side of the strip, scrolls the strip towards it an
    /// item at once, at `now`, and then another one after each `REPEAT`:
    /// what it drags stays on that side, and its gap follows it. The tabs
    /// that keep their width keep it, as while the tab is dragged (ADR 0047,
    /// decision 11). Returns when to do it again: never once the pointer no
    /// longer pushes it, nor can the strip scroll further.
    fn push_strip<T>(&mut self, tabs: &model::Window<T>, now: Instant) -> Option<Instant> {
        let Some(side) = self.layout.pushed() else {
            self.repeat = None;
            return None;
        };
        let due = *self.repeat.get_or_insert(now);
        if now < due {
            return Some(due);
        }
        // The strip hides places of the tab on that side: it can scroll
        // towards it.
        self.reveal = false;
        if self.layout.step(side) {
            self.scrolled(tabs);
        }
        self.repeat = now
            .checked_add(REPEAT)
            .filter(|_| self.layout.pushed().is_some());
        self.repeat
    }

    /// A step of the wheel scrolls `lines` tabs of the column, or a page of
    /// them if there are none: what Windows says.
    pub const fn set_wheel(&mut self, lines: Option<u32>) {
        self.wheel_lines = lines;
    }

    /// The wheel turned `delta` 120ths of a step, forward or, if it is
    /// `horizontal`, to the right, if it is positive, with the pointer on
    /// the bar. While the tabs do not fit, they scroll an item for each step,
    /// a tab, a label or a counter, as the buttons on the sides, and a part
    /// of a step, that part of an item: towards the first one forward or to
    /// the left, and towards the last one backward or to the right. In their
    /// column, which is a list, they scroll as the other lists, as many
    /// items as Windows says, and only with the pointer on it, and not to
    /// the sides. While a button is down on the bar, it does nothing: the
    /// middle button is the wheel; while it is down on a tab, the tabs stay
    /// where they are; and the left one drags the tab where it went down.
    pub fn wheel<T>(&mut self, tabs: &model::Window<T>, delta: i16, horizontal: bool) {
        if self.pressed.is_some() {
            return;
        }
        if !self.layout.overflows() {
            self.wheel = (0, 0);
            return;
        }
        let items = match self.layout.column() {
            None => 1,
            Some(column) => {
                let on_it = self.pointer.is_some_and(|at| column.contains_point(at));
                if horizontal || !on_it {
                    return;
                }
                self.wheel_lines.unwrap_or_else(|| {
                    let page = self.layout.strip().height() / self.layout.tab_width().max(1);
                    page.max(1)
                })
            }
        };
        let towards_last = i64::from(items)
            * if horizontal {
                i64::from(delta)
            } else {
                -i64::from(delta)
            };
        let side = match towards_last.cmp(&0) {
            Ordering::Less => Side::Left,
            Ordering::Greater => Side::Right,
            Ordering::Equal => return,
        };
        // What is past the scroll counts while the strip is where the wheel
        // left it; and a turn that cannot scroll it leaves it all the way at
        // that end.
        let (left_at, past) = self.wheel;
        let mut rest = 0;
        self.scroll(tabs, side, |layout| {
            if layout.scroll() == left_at {
                rest = past;
            }
            layout.wheel(towards_last, &mut rest)
        });
        self.wheel = (self.layout.scroll(), rest);
    }

    /// Scrolls the tabs towards `side` as `scroll` says, which returns
    /// whether they scrolled, as this does. Nothing changes if the strip, as
    /// it is drawn, cannot scroll towards `side`. Otherwise the user scrolls
    /// it: the tabs that kept their width get it first, and the tab that is
    /// shown no longer has to be in view.
    fn scroll<T>(
        &mut self,
        tabs: &model::Window<T>,
        side: Side,
        scroll: impl FnOnce(&mut Layout) -> bool,
    ) -> bool {
        if !self.layout.can_scroll(side) {
            return false;
        }
        self.thaw(tabs);
        self.reveal = false;
        let scrolled = scroll(&mut self.layout);
        if scrolled {
            self.scrolled(tabs);
        }
        scrolled
    }

    /// Whether some area changed since the last frame, also its tooltip.
    pub fn has_damage(&self) -> bool {
        !self.damage.is_empty() || self.tip.has_damage()
    }

    /// Whether a frame has to come: some area changed, or the pointer
    /// pushes the tab or the group that the left button drags against a
    /// side of the strip, which no frame scrolls yet, as when it touched
    /// that side already and does not move: the frame starts to scroll it
    /// (subphases 6.4 and 6.5); or the pointer came onto a button whose
    /// tooltip waits for a frame to start the pause, or moved on it.
    pub fn wants_frame(&self) -> bool {
        self.has_damage()
            || (self.repeat.is_none() && self.layout.pushed().is_some())
            || self.tip.wants_frame()
    }

    /// Gives `damage` the areas that changed since the last frame, also the
    /// ones of its tooltip, below it.
    pub fn take_damage(&mut self, damage: &mut dyn FnMut(Rect)) {
        for area in self.damage.drain(..) {
            damage(area);
        }
        self.tip.take_damage(damage);
    }

    /// Whether its tooltip shows, over the terminal.
    pub const fn shows_tip(&self) -> bool {
        self.tip.is_shown()
    }

    /// Draws the part of the tooltip that shows, if one does, that is inside
    /// the clip of `canvas`: after what is below it, the terminal.
    pub fn draw_tip(&mut self, canvas: &mut Canvas<'_>) {
        self.tip.draw(canvas, &mut self.font);
    }

    /// Draws the part of the bar that is inside the clip of `canvas`, also
    /// of the column of the tabs, if they are in one: the tabs of `tabs`
    /// that the strip shows, cut to it, the active one with the colours of
    /// the terminal, `palette`, the labels, the counters and the lines of
    /// the groups, and the buttons. In the tab or the label that `editing.0`
    /// says, if a name is edited, its field, `editing.1`, goes in the place
    /// of the title or of the name. A tab that the left button drags goes
    /// over the others, where the pointer took it, as under the pointer if
    /// it is not the active one; and so does the label of a group that it
    /// drags, lighter, alone or with the only tab of the group (subphase
    /// 6.5).
    pub fn draw<T: Label>(
        &mut self,
        canvas: &mut Canvas<'_>,
        tabs: &model::Window<T>,
        palette: &Palette,
        editing: Option<(Edited, View<'_>)>,
    ) {
        let clip = canvas.clip();
        let areas = self.layout.areas();
        if !areas.iter().any(|&area| clip.intersects(area)) {
            return;
        }
        for area in areas {
            canvas.fill(area, self.ui.bar);
        }
        if let Some(area) = self.heading()
            && clip.intersects(area)
        {
            self.draw_heading(canvas, tabs.active().content().label(), area);
        }
        let active = tabs.active_index();
        let dragged = self.layout.dragged();
        let dragged_group = self.layout.dragged_group();
        // The group of the active tab, as the bar shows it: a tab that the
        // pointer drags alone is in the group of its gap (subphase 6.5).
        let active_group = if dragged == Some(active) && dragged_group.is_none() {
            self.layout.dragged_into()
        } else {
            tabs.active()
                .group()
                .and_then(|id| tabs.groups().iter().position(|group| group.id() == id))
        };
        // Its colour, for its stroke, which a column does not have.
        let active_color = active_group
            .filter(|_| self.layout.column().is_none())
            .and_then(|group| tabs.groups().get(group))
            .map(|group| self.ui.group(group.color()));
        let field_of = |index| {
            editing
                .as_ref()
                .filter(|(edited, _)| *edited == Edited::Tab(index))
                .map(|(_, field)| field)
        };
        let label_field = |index| {
            editing
                .as_ref()
                .filter(|(edited, _)| *edited == Edited::Label(index))
                .map(|(_, field)| field)
        };
        let mut strip = canvas.clipped(self.layout.strip());
        let clip = strip.clip();
        // Whether the tab on the left is plain: between two plain tabs
        // there is a separator. In the order of the row, with a dragged tab
        // in its gap, which has a separator on neither side: the tab itself
        // is drawn at the end, over the groups.
        let mut after_plain = false;
        let mut order = mem::take(&mut self.order);
        order.clear();
        order.extend(self.layout.tab_order());
        for &index in &order {
            let Some(tab) = tabs.tabs().get(index) else {
                continue;
            };
            if Some(index) == dragged {
                after_plain = false;
                continue;
            }
            let look = if index == active {
                Look::Active
            } else if self.hover.and_then(Target::tab) == Some(tab.id()) {
                Look::Hovered
            } else {
                Look::Plain
            };
            if clip.intersects(self.layout.tab_area(index)) {
                let style = Style {
                    look,
                    separator: after_plain && look == Look::Plain,
                    field: field_of(index),
                    group: active_color.filter(|_| index == active),
                };
                self.draw_tab(&mut strip, index, tab, &style, palette);
            }
            after_plain = look == Look::Plain;
        }
        self.order = order;
        // A group that the pointer drags goes at the end, over the rest.
        for (index, group) in tabs.groups().iter().enumerate() {
            if Some(index) != dragged_group {
                self.draw_group(
                    &mut strip,
                    tabs,
                    index,
                    group,
                    label_field(index),
                    active_group,
                );
            }
        }
        if let Some(index) = dragged
            && let Some(tab) = tabs.tabs().get(index)
            && clip.intersects(self.layout.tab_area(index))
        {
            let style = Style {
                look: if index == active {
                    Look::Active
                } else {
                    Look::Hovered
                },
                separator: false,
                field: field_of(index),
                group: active_color.filter(|_| index == active),
            };
            self.draw_tab(&mut strip, index, tab, &style, palette);
            // Alone in a group, and not the one that is shown, it keeps the
            // line of the group over it, as the other tabs of the group.
            if index != active
                && dragged_group.is_none()
                && let Some(into) = self.layout.dragged_into()
                && let (Some(line), Some(group)) = (self.layout.line(into), tabs.groups().get(into))
            {
                let line = line.intersection(self.layout.tab_area(index));
                strip.fill(line, self.ui.group(group.color()));
            }
        }
        if let Some(index) = dragged_group
            && let Some(group) = tabs.groups().get(index)
        {
            self.draw_group(
                &mut strip,
                tabs,
                index,
                group,
                label_field(index),
                active_group,
            );
        }
        let clip = canvas.clip();
        for side in [Side::Left, Side::Right] {
            if self
                .layout
                .scroll_button(side)
                .is_some_and(|button| clip.intersects(button))
            {
                self.draw_scroll(canvas, side);
            }
        }
        if clip.intersects(self.layout.new_tab()) {
            self.draw_new(canvas);
        }
        if clip.intersects(self.layout.profiles()) {
            self.draw_profiles(canvas);
        }
        if clip.intersects(self.layout.explorer()) {
            self.draw_explorer(canvas);
        }
        if clip.intersects(self.layout.mode()) {
            self.draw_mode(canvas);
        }
        if clip.intersects(self.layout.settings()) {
            self.draw_settings(canvas);
        }
        if self.frame.buttons {
            for button in CaptionButton::ALL {
                if clip.intersects(self.layout.caption(button)) {
                    self.draw_caption(canvas, button);
                }
            }
        }
    }

    /// Draws `title`, the one of the tab that is shown, in `area` of the bar,
    /// dimmer without the focus, as the glyphs of the buttons of the window:
    /// while the tabs are in a column, the bar is only the title bar.
    fn draw_heading(&mut self, canvas: &mut Canvas<'_>, title: &str, area: Rect) {
        let cell = self.font.cell();
        // A cell is a few dozen pixels.
        let (width, height) = (cell.width.max(1) as i32, cell.height as i32);
        let color = if self.focused {
            self.ui.tab_text
        } else {
            self.ui.tab_text.mix(self.ui.bar, INACTIVE_GLYPH)
        };
        text::fit(title, columns(area, width), &mut self.cells);
        self.font.draw(
            &mut canvas.clipped(area),
            Point::new(area.left, centred(area, height)),
            &self.cells,
            FontStyle::REGULAR,
            color,
            self.ui.bar,
        );
    }

    /// Draws the tab at `index` as `style` says, with its indicator, if it
    /// has one, before its title, or before the field where its name is
    /// edited; and below it, its folder, if the column shows it.
    fn draw_tab<T: Label>(
        &mut self,
        canvas: &mut Canvas<'_>,
        index: usize,
        tab: &model::Tab<T>,
        style: &Style<'_>,
        palette: &Palette,
    ) {
        let (background, color) = match style.look {
            Look::Active => (palette.background, palette.foreground),
            Look::Hovered => (self.ui.hovered_tab, self.ui.hovered_text),
            Look::Plain => (self.ui.bar, self.ui.tab_text),
        };
        let rect = self.layout.tab(index);
        let radius = self.layout.tab_radius();
        // The active tab of a group: a stroke of its colour on its top and
        // its sides, as in Chrome, round as the tab, so that it stays joined
        // to the terminal above the line of its group, which goes on on its
        // sides.
        if let Some(group) = style.group {
            let stroke = self.layout.line_width();
            canvas.fill_rounded_top(rect, radius, group, self.ui.bar);
            // A stroke is a few pixels.
            let side = stroke as i32;
            let inside = Rect {
                left: rect.left + side,
                top: rect.top + side,
                right: rect.right - side,
                ..rect
            };
            canvas.fill_rounded_top(inside, radius.saturating_sub(stroke), background, group);
        } else if style.look != Look::Plain {
            if self.layout.column().is_none() {
                canvas.fill_rounded_top(rect, radius, background, self.ui.bar);
            } else {
                // Apart from the terminal, also the one that is shown.
                canvas.fill_rounded(rect, radius, background, self.ui.bar);
            }
        }
        if style.separator
            && let Some(line) = self.layout.separator(index)
        {
            canvas.fill(line, self.ui.separator);
        }

        let cell = self.font.cell();
        // A cell is a few dozen pixels.
        let (width, height) = (cell.width.max(1) as i32, cell.height as i32);
        let content = tab.content();
        let (title, indicator) = self.title(index, content);
        let top = centred(title, height);
        if let Some((indicator, slot)) = indicator {
            let ink = indicator.ink(color, &self.ui);
            self.draw_indicator(canvas, indicator, slot, top, ink, background);
        }
        let at = Point::new(title.left, top);
        if let Some(field) = style.field {
            // In the part of the title that the strip shows, where the clicks
            // of the field go: see `text_area`.
            let area = title.intersection(self.layout.strip());
            let selection = palette.selection;
            let canvas = &mut canvas.clipped(area);
            let at = Point::new(area.left, top);
            self.draw_field(canvas, at, field, color, background, selection);
        } else {
            text::fit(content.label(), columns(title, width), &mut self.cells);
            self.font.draw(
                &mut canvas.clipped(title),
                at,
                &self.cells,
                FontStyle::REGULAR,
                color,
                background,
            );
        }
        if let (Some(area), Some(folder)) = (self.layout.subtitle(index), content.folder()) {
            text::fit_path(folder, columns(area, width), &mut self.cells);
            self.font.draw(
                &mut canvas.clipped(area),
                Point::new(area.left, centred(area, height)),
                &self.cells,
                FontStyle::REGULAR,
                color.mix(background, FOLDER).readable_on(background),
                background,
            );
        }

        let id = tab.id();
        if let Some(highlight) = self.layout.close_highlight(index)
            && let Some(fill) = self.button_color(Target::Close(id), Press::Close(id))
        {
            canvas.fill(highlight, fill);
        }
        if let Some(cross) = self.layout.cross(index) {
            draw_diagonals(canvas, cross, self.layout.stroke(), color);
        }
    }

    /// Draws what the clip of `canvas` has of the group at `index`, `group`:
    /// its line, below the tabs that the bar shows, but not below its active
    /// tab, which covers it, if `active_group`, the group of the active tab
    /// as the bar shows it, is this one; or whole, on their left, in a
    /// column, where that tab is beside it; its label, with `field` in the
    /// place of its name if its name is edited; and its counter.
    fn draw_group<T: Label>(
        &mut self,
        canvas: &mut Canvas<'_>,
        tabs: &model::Window<T>,
        index: usize,
        group: &Group,
        field: Option<&View<'_>>,
        active_group: Option<usize>,
    ) {
        let clip = canvas.clip();
        let color = self.ui.group(group.color());
        if let Some(line) = self.layout.line(index)
            && clip.intersects(line)
        {
            if active_group == Some(index) {
                let tab = self.layout.tab(tabs.active_index());
                canvas.fill(
                    Rect {
                        right: tab.left.min(line.right),
                        ..line
                    },
                    color,
                );
                canvas.fill(
                    Rect {
                        left: tab.right.max(line.left),
                        ..line
                    },
                    color,
                );
            } else {
                canvas.fill(line, color);
            }
        }
        if let Some(chip) = self.layout.label(index)
            && clip.intersects(chip)
        {
            self.draw_label(canvas, tabs, index, group, chip, field);
        }
        if let Some(chip) = self.layout.counter(index)
            && clip.intersects(chip)
        {
            self.draw_counter(canvas, tabs, index, group, chip, color);
        }
    }

    /// Draws the label of the group at `index`, `group`, in `chip`: a chip
    /// of its colour, further from its text under the pointer, or while the
    /// pointer drags the group, with the name of the group and, if it is
    /// collapsed, or shown collapsed while the pointer drags its label, the
    /// first indicator of its hidden tabs before it, in dark text or in
    /// white, whichever reads better on the colour; or, while its name is
    /// edited, `field`.
    fn draw_label<T: Label>(
        &mut self,
        canvas: &mut Canvas<'_>,
        tabs: &model::Window<T>,
        index: usize,
        group: &Group,
        chip: Rect,
        field: Option<&View<'_>>,
    ) {
        let id = group.id();
        let color = self.ui.group(group.color());
        let ink = color.best_of([GROUP_TEXT, Rgb::WHITE]);
        let lit = self
            .highlight(Target::Label(id), Press::Label(id, Drag::Ended))
            .is_some();
        let fill = if !lit && self.layout.dragged_group() != Some(index) {
            color
        } else if ink == GROUP_TEXT {
            color.mix(Rgb::WHITE, LABEL_HOVERED)
        } else {
            color.mix(Rgb::BLACK, LABEL_HOVERED)
        };
        canvas.fill_rounded(chip, self.layout.chip_radius(), fill, self.ui.bar);
        let Some(text) = self.layout.label_text(index) else {
            return;
        };
        if let Some(field) = field {
            // In the part of the name that the strip shows, where the clicks
            // of the field go: see `label_text_area`.
            let area = text.intersection(self.layout.strip());
            // A cell is a few dozen pixels.
            let top = centred(chip, self.font.cell().height as i32);
            let selection = fill.mix(GROUP_TEXT, LABEL_SELECTION);
            let canvas = &mut canvas.clipped(area);
            let at = Point::new(area.left, top);
            self.draw_field(canvas, at, field, ink, fill, selection);
            return;
        }
        let dragged = self.dragged_group == Some(id);
        let indicator = (group.is_collapsed() || dragged)
            .then(|| hidden_indicator(tabs, id, dragged))
            .flatten();
        let Some((title, slot)) = self.name(index, group, indicator) else {
            return;
        };
        let cell = self.font.cell();
        // A cell is a few dozen pixels.
        let (width, height) = (cell.width.max(1) as i32, cell.height as i32);
        let top = centred(chip, height);
        if let Some((indicator, slot)) = slot {
            self.draw_indicator(canvas, indicator, slot, top, ink, fill);
        }
        if !title.is_empty() {
            text::fit(group.name(), columns(title, width), &mut self.cells);
            self.font.draw(
                &mut canvas.clipped(title),
                Point::new(title.left, top),
                &self.cells,
                FontStyle::REGULAR,
                ink,
                fill,
            );
        }
    }

    /// Draws the counter of the tabs that the group at `index`, `group`,
    /// hides, in `chip`: "+" and their number, in `color`, or in the
    /// closest one that reads well there, on a chip of that colour over the
    /// bar, stronger under the pointer.
    fn draw_counter<T>(
        &mut self,
        canvas: &mut Canvas<'_>,
        tabs: &model::Window<T>,
        index: usize,
        group: &Group,
        chip: Rect,
        color: Rgb,
    ) {
        let id = group.id();
        let amount = if self
            .highlight(Target::Counter(id), Press::Counter(id))
            .is_some()
        {
            COUNTER_HOVERED
        } else {
            COUNTER
        };
        let fill = self.ui.bar.mix(color, amount);
        canvas.fill_rounded(chip, self.layout.chip_radius(), fill, self.ui.bar);
        let Some(text) = self.layout.counter_text(index) else {
            return;
        };
        let hidden = tabs
            .group_range(id)
            .map_or(0, |range| range.len().saturating_sub(1));
        self.counter.clear();
        // Writing to a string does not fail.
        let _ = write!(self.counter, "+{hidden}");
        let cell = self.font.cell();
        // A cell is a few dozen pixels.
        let (width, height) = (cell.width.max(1) as i32, cell.height as i32);
        let top = centred(chip, height);
        text::fit(&self.counter, columns(text, width), &mut self.cells);
        self.font.draw(
            &mut canvas.clipped(text),
            Point::new(text.left, top),
            &self.cells,
            FontStyle::REGULAR,
            color.readable_on(fill),
            fill,
        );
    }

    /// Where the title of the tab at `index`, which holds `content`, goes,
    /// after its indicator, if it has one, and the slot of the indicator: see
    /// [`split_title`]. In a column with the folders below the titles, a tab
    /// whose folder is not known has its title in the middle of both lines.
    fn title(&self, index: usize, content: &impl Label) -> (Rect, Option<(Indicator, Rect)>) {
        let title = match content.folder() {
            Some(_) => self.layout.title(index),
            None => self.lines(index),
        };
        // A cell is a few dozen pixels.
        let width = self.font.cell().width.max(1) as i32;
        split_title(title, width, content.indicator())
    }

    /// Where the name of `group`, the one at `index`, goes in its label,
    /// after `indicator`, if the label has one, and the slot of the
    /// indicator, as for the title of a tab; or `None` if the bar does not
    /// show the label.
    fn name(
        &self,
        index: usize,
        group: &Group,
        indicator: Option<Indicator>,
    ) -> Option<(Rect, Option<(Indicator, Rect)>)> {
        let text = self.layout.label_text(index)?;
        // A cell is a few dozen pixels.
        let width = self.font.cell().width.max(1) as i32;
        // A name that takes no cells, as one of a character of no width, is
        // none, as for the row, which has room only for the indicator.
        if text::width(group.name()) > 0 {
            return Some(split_title(text, width, indicator));
        }
        // Only the indicator, without a blank cell after it.
        let slot = indicator.map(|indicator| {
            let right = text.left + indicator.cells() as i32 * width;
            let slot = Rect {
                right: right.min(text.right),
                ..text
            };
            (indicator, slot)
        });
        Some((Rect::EMPTY, slot))
    }

    /// Draws `field`, where the name of a tab or of a group is edited, from
    /// `at`, the top-left corner of its first cell, as the title of the tab
    /// or the name in the label, with `color` on `background`, but its
    /// selected cells on `selection`: in a tab, the background of the
    /// selected cells of the terminal, and in a label, its colour three
    /// tenths of the way to the dark text. Its caret, while it is shown, is
    /// a bar of `color` on the left side of its cell.
    fn draw_field(
        &mut self,
        canvas: &mut Canvas<'_>,
        at: Point,
        field: &View<'_>,
        color: Rgb,
        background: Rgb,
        selection: Rgb,
    ) {
        let cell = self.font.cell();
        let x = |column: usize| at.x + column as i32 * cell.width as i32;
        let cells = field.cells.len();
        let selected = field.shown.selection.start.min(cells)..field.shown.selection.end.min(cells);
        let runs = [
            (0..selected.start, background),
            (selected.clone(), selection),
            (selected.end..cells, background),
        ];
        for (run, fill) in runs {
            if !run.is_empty() {
                let from = Point::new(x(run.start), at.y);
                let style = FontStyle::REGULAR;
                self.font
                    .draw(canvas, from, &field.cells[run], style, color, fill);
            }
        }
        if let Some(thickness) = field.caret {
            let left = x(field.shown.caret);
            let bar = Rect::new(
                left,
                at.y,
                left + thickness as i32,
                at.y + cell.height as i32,
            );
            canvas.fill(bar, color);
        }
    }

    /// Draws `indicator` in `slot`, its cells before the title of a tab or
    /// the name of a group, on `background`, in `ink`, with its text at
    /// `top`.
    fn draw_indicator(
        &mut self,
        canvas: &mut Canvas<'_>,
        indicator: Indicator,
        slot: Rect,
        top: i32,
        ink: Rgb,
        background: Rgb,
    ) {
        let symbol = match indicator {
            Indicator::Ended => {
                // A heavy cross, drawn as the one of the close button: in
                // the fonts of Windows, the glyph of ✖ is wider than a cell.
                let square = square_in(slot);
                // About 2 pixels in 7.
                let stroke = ((2 * square.width() + 3) / 7).max(1);
                draw_diagonals(canvas, square, stroke, ink);
                return;
            }
            Indicator::Working => {
                draw_ring(canvas, square_in(slot), self.turn.step(), ink, background);
                return;
            }
            // As text (VS15): in the colour of the indicator, not in the
            // colours of the emoji.
            Indicator::Bell => "🔔\u{FE0E}",
            Indicator::Activity => "●",
        };
        text::fit(symbol, indicator.cells(), &mut self.cells);
        self.font.draw(
            &mut canvas.clipped(slot),
            Point::new(slot.left, top),
            &self.cells,
            FontStyle::REGULAR,
            ink,
            background,
        );
    }

    /// Draws the button that scrolls the tabs towards `side`, which is
    /// darker, without highlight, while they cannot scroll so.
    fn draw_scroll(&self, canvas: &mut Canvas<'_>, side: Side) {
        let (Some(highlight), Some(chevron)) = (
            self.layout.scroll_highlight(side),
            self.layout.scroll_chevron(side),
        ) else {
            return;
        };
        let target = Target::Scroll(side);
        let color = if !self.layout.can_scroll(side) {
            self.ui.button_pressed
        } else {
            if let Some(fill) = self.button_color(target, Press::Scroll(side)) {
                self.fill_button(canvas, highlight, fill);
            }
            if self.hover == Some(target) {
                self.ui.hovered_text
            } else {
                self.ui.tab_text
            }
        };
        let stroke = self.layout.stroke();
        match side {
            _ if self.layout.column().is_none() => {
                draw_side_chevron(canvas, chevron, stroke, color, side);
            }
            Side::Left => draw_chevron_up(canvas, chevron, stroke, color),
            Side::Right => draw_diagonals(canvas, chevron, stroke, color),
        }
    }

    /// Draws the button that opens a tab.
    fn draw_new(&self, canvas: &mut Canvas<'_>) {
        if let Some(fill) = self.button_color(Target::New, Press::New) {
            self.fill_button(canvas, self.layout.new_highlight(), fill);
        }
        let color = if self.hover == Some(Target::New) {
            self.ui.hovered_text
        } else {
            self.ui.tab_text
        };
        draw_plus(canvas, self.layout.plus(), self.layout.stroke(), color);
    }

    /// Draws the button that opens the menu of the profiles.
    fn draw_profiles(&self, canvas: &mut Canvas<'_>) {
        if let Some(fill) = self.button_color(Target::Profiles, Press::Profiles) {
            self.fill_button(canvas, self.layout.profiles_highlight(), fill);
        }
        let color = if self.hover == Some(Target::Profiles) {
            self.ui.hovered_text
        } else {
            self.ui.tab_text
        };
        draw_diagonals(canvas, self.layout.chevron(), self.layout.stroke(), color);
    }

    /// Draws the button that opens the explorer, lit while its panel is
    /// open.
    fn draw_explorer(&self, canvas: &mut Canvas<'_>) {
        let fill = self
            .button_color(Target::Explorer, Press::Explorer)
            .or(self.explorer.then_some(self.ui.button_hovered));
        if let Some(fill) = fill {
            self.fill_button(canvas, self.layout.explorer_highlight(), fill);
        }
        let color = if self.explorer || self.hover == Some(Target::Explorer) {
            self.ui.hovered_text
        } else {
            self.ui.tab_text
        };
        draw_folder(canvas, self.layout.folder(), self.layout.stroke(), color);
    }

    /// Draws the button that switches between the dark and the light theme.
    fn draw_mode(&self, canvas: &mut Canvas<'_>) {
        let fill = self.button_color(Target::Mode, Press::Mode);
        if let Some(fill) = fill {
            self.fill_button(canvas, self.layout.mode_highlight(), fill);
        }
        let color = if self.hover == Some(Target::Mode) {
            self.ui.hovered_text
        } else {
            self.ui.tab_text
        };
        draw_half_disc(
            canvas,
            self.layout.disc(),
            color,
            fill.unwrap_or(self.ui.bar),
        );
    }

    /// Draws the button that opens the settings page, lit while it is open.
    fn draw_settings(&self, canvas: &mut Canvas<'_>) {
        let fill = self
            .button_color(Target::Settings, Press::Settings)
            .or(self.settings.then_some(self.ui.button_hovered));
        if let Some(fill) = fill {
            self.fill_button(canvas, self.layout.settings_highlight(), fill);
        }
        let color = if self.settings || self.hover == Some(Target::Settings) {
            self.ui.hovered_text
        } else {
            self.ui.tab_text
        };
        draw_gear(
            canvas,
            self.layout.gear(),
            color,
            fill.unwrap_or(self.ui.bar),
        );
    }

    /// Draws the button `button` of the window: its highlight, as big as
    /// the button, and its glyph, restore while the window is maximized.
    fn draw_caption(&self, canvas: &mut Canvas<'_>, button: CaptionButton) {
        let target = Target::Caption(button);
        let pressed = self.highlight(target, Press::Caption(button));
        let close_pressed = self.ui.bar.mix(CLOSE_HOVERED, CLOSE_PRESSED);
        let fill = pressed.map(|pressed| match (button, pressed) {
            (CaptionButton::Close, true) => close_pressed,
            (CaptionButton::Close, false) => CLOSE_HOVERED,
            (_, true) => self.ui.button_pressed,
            (_, false) => self.ui.button_hovered,
        });
        if let Some(fill) = fill {
            canvas.fill(self.layout.caption(button), fill);
        }
        let color = match (button, pressed) {
            (CaptionButton::Close, Some(true)) => {
                close_pressed.mix(CLOSE_GLYPH, CLOSE_PRESSED_GLYPH)
            }
            (CaptionButton::Close, Some(false)) => CLOSE_GLYPH,
            _ if self.hover == Some(target) => self.ui.hovered_text,
            _ if self.focused => self.ui.tab_text,
            _ => self.ui.tab_text.mix(self.ui.bar, INACTIVE_GLYPH),
        };
        let (glyph, stroke) = (self.layout.glyph(button), self.layout.stroke());
        // The squares of maximize and restore have rounded corners, as in
        // Windows 11, on the colour of the button.
        let square = Square {
            stroke,
            radius: self.layout.glyph_radius(),
            color,
            background: fill.unwrap_or(self.ui.bar),
        };
        match button {
            CaptionButton::Minimize => draw_minimize(canvas, glyph, stroke, color),
            CaptionButton::Maximize if self.frame.maximized => {
                draw_restore(canvas, glyph, self.layout.glyph_offset(), square);
            }
            CaptionButton::Maximize => draw_square(canvas, glyph, square),
            CaptionButton::Close => draw_diagonals(canvas, glyph, stroke, color),
        }
    }

    /// Fills `rect`, the highlight of a button on the left of the buttons
    /// of the window, with `fill`, with its corners rounded on the bar.
    fn fill_button(&self, canvas: &mut Canvas<'_>, rect: Rect, fill: Rgb) {
        canvas.fill_rounded(rect, self.layout.button_radius(), fill, self.ui.bar);
    }

    /// The colour of the highlight of the button `target`, which `press`
    /// presses, if it has one: while the pointer is on it, unless another
    /// button is down.
    fn button_color(&self, target: Target, press: Press) -> Option<Rgb> {
        self.highlight(target, press).map(|pressed| {
            if pressed {
                self.ui.button_pressed
            } else {
                self.ui.button_hovered
            }
        })
    }

    /// Whether the button `target`, which `press` presses, is highlighted,
    /// and if so, whether it is pressed: while the pointer is on it, unless
    /// another button is down. A press on a label is the same whatever it
    /// does with the pointer.
    fn highlight(&self, target: Target, press: Press) -> Option<bool> {
        if self.hover != Some(target) {
            return None;
        }
        match self.pressed {
            None => Some(false),
            Some(Press::Label(pressed, _)) => {
                matches!(press, Press::Label(id, _) if id == pressed).then_some(true)
            }
            Some(pressed) => (pressed == press).then_some(true),
        }
    }

    /// The part of the bar at `at` that the pointer highlights, if any.
    fn target_at<T>(&self, tabs: &model::Window<T>, at: Point) -> Option<Target> {
        let id = |index: usize| tabs.tabs().get(index).map(model::Tab::id);
        let group = |index: usize| tabs.groups().get(index).map(Group::id);
        match self.layout.part_at(at)? {
            Part::Tab(index) => id(index).map(Target::Tab),
            Part::Close(index) => id(index).map(Target::Close),
            Part::Label(index) => group(index).map(Target::Label),
            Part::Counter(index) => group(index).map(Target::Counter),
            Part::New => Some(Target::New),
            Part::Profiles => Some(Target::Profiles),
            Part::Explorer => Some(Target::Explorer),
            Part::Mode => Some(Target::Mode),
            Part::Settings => Some(Target::Settings),
            // A button that cannot scroll the tabs is not highlighted, and a
            // press on it does nothing.
            Part::Scroll(side) => self.layout.can_scroll(side).then_some(Target::Scroll(side)),
            // Without the title bar of meiga, the window has its own buttons,
            // and the bar keeps their room empty.
            Part::Caption(button) => self.frame.buttons.then_some(Target::Caption(button)),
            Part::Edge => Some(Target::Edge),
            Part::Empty => None,
        }
    }

    /// The pointer highlights `hover` now: what changes is drawn again.
    /// From a tab to its close button, only the button. The tooltip of a
    /// button that it leaves hides, and the one of the button that it comes
    /// onto waits for it to stay.
    fn set_hover<T>(&mut self, tabs: &model::Window<T>, hover: Option<Target>) {
        let old = mem::replace(&mut self.hover, hover);
        if old == hover {
            return;
        }
        self.tip.hover(hover.filter(|target| target.has_tip()));
        let (old_tab, new_tab) = (old.and_then(Target::tab), hover.and_then(Target::tab));
        if old_tab != new_tab {
            for id in [old_tab, new_tab].into_iter().flatten() {
                if let Some(index) = tabs.index_of(id) {
                    self.damage(self.layout.tab_area(index));
                }
            }
        }
        for target in [old, hover].into_iter().flatten() {
            match target {
                Target::Close(id) => self.damage_close(tabs, id),
                Target::Label(id) => self.damage_group(tabs, id, Layout::label_area),
                Target::Counter(id) => self.damage_group(tabs, id, Layout::counter_area),
                Target::New => self.damage(self.layout.new_tab()),
                Target::Profiles => self.damage(self.layout.profiles()),
                Target::Explorer => self.damage(self.layout.explorer()),
                Target::Mode => self.damage(self.layout.mode()),
                Target::Settings => self.damage(self.layout.settings()),
                Target::Scroll(side) => self.damage_scroll(side),
                Target::Caption(button) => self.damage(self.layout.caption(button)),
                Target::Tab(_) | Target::Edge => {}
            }
        }
    }

    /// `press` began or ended: the button that it presses changes.
    fn damage_press<T>(&mut self, tabs: &model::Window<T>, press: Press) {
        match press {
            Press::Close(id) => self.damage_close(tabs, id),
            Press::Label(id, _) => self.damage_group(tabs, id, Layout::label_area),
            Press::Counter(id) => self.damage_group(tabs, id, Layout::counter_area),
            Press::New => self.damage(self.layout.new_tab()),
            Press::Profiles => self.damage(self.layout.profiles()),
            Press::Explorer => self.damage(self.layout.explorer()),
            Press::Mode => self.damage(self.layout.mode()),
            Press::Settings => self.damage(self.layout.settings()),
            Press::Scroll(side) => self.damage_scroll(side),
            Press::Caption(button) => self.damage(self.layout.caption(button)),
            Press::Tab(..)
            | Press::Middle(_)
            | Press::Right(_)
            | Press::RightGroup(_)
            | Press::Edge(_) => {}
        }
    }

    /// The label or the counter of the group `id` changes: `area` says
    /// which, from the index of the group.
    fn damage_group<T>(
        &mut self,
        tabs: &model::Window<T>,
        id: GroupId,
        area: fn(&Layout, usize) -> Option<Rect>,
    ) {
        let index = tabs.groups().iter().position(|group| group.id() == id);
        if let Some(area) = index.and_then(|index| area(&self.layout, index)) {
            self.damage(area);
        }
    }

    fn damage_close<T>(&mut self, tabs: &model::Window<T>, id: TabId) {
        if let Some(close) = tabs.index_of(id).and_then(|index| self.layout.close(index)) {
            self.damage(close.intersection(self.layout.strip()));
        }
    }

    /// The button that scrolls the tabs towards `side` changes, if they can
    /// scroll so: one that cannot looks the same whatever the pointer and
    /// the buttons do, and changes only with the layout, which draws all the
    /// bar again.
    fn damage_scroll(&mut self, side: Side) {
        if !self.layout.can_scroll(side) {
            return;
        }
        if let Some(button) = self.layout.scroll_button(side) {
            self.damage(button);
        }
    }

    /// Tabs that kept their width get it again, where the pointer may be on
    /// another part of the bar.
    fn thaw<T>(&mut self, tabs: &model::Window<T>) {
        if mem::take(&mut self.frozen) {
            self.layout.refit();
            self.relayout(tabs);
        }
    }

    /// All the bar changed, with the column of the tabs, if they are in one.
    fn damage_all(&mut self) {
        for area in self.layout.areas() {
            self.damage(area);
        }
    }

    /// `area` of the bar, or of the column of the tabs, changed: the next
    /// frame draws it, unless it draws an area around it already.
    fn damage(&mut self, area: Rect) {
        for part in self.layout.areas() {
            let area = area.intersection(part);
            if !area.is_empty() && !self.damage.iter().any(|damage| damage.contains(area)) {
                self.damage.push(area);
            }
        }
    }
}

/// Where the top of a line of text `height` pixels high goes in `area`, so
/// that it is in its middle.
const fn centred(area: Rect, height: i32) -> i32 {
    // An area is a few dozen pixels high.
    area.top + (area.height() as i32 - height) / 2
}

/// How many whole cells `width` pixels wide fit in `area`.
fn columns(area: Rect, width: i32) -> usize {
    (area.width() as i32 / width) as usize
}

/// What the tooltip of `target`, a part of the bar `layout`, says, and
/// where it goes, at `dpi`, in cells of `cell`, if it has one: `label`, what
/// the button does, and the chord of its shortcut, as in Windows Terminal:
/// "New tab (Ctrl+Shift+T)" (subphase 8.3).
fn tip_content(
    target: Target,
    label: &str,
    layout: &Layout,
    chords: &Chords,
    dpi: u32,
    cell: Size,
) -> Option<(String, tooltip::Layout)> {
    let (part, chord) = match target {
        Target::New => (layout.new_tab(), chords.new_tab),
        Target::Profiles => (layout.profiles(), chords.profiles),
        Target::Explorer => (layout.explorer(), chords.explorer),
        Target::Mode => (layout.mode(), chords.mode),
        Target::Settings => (layout.settings(), chords.settings),
        Target::Caption(button) => (layout.caption(button), None),
        Target::Tab(_)
        | Target::Close(_)
        | Target::Label(_)
        | Target::Counter(_)
        | Target::Scroll(_)
        | Target::Edge => return None,
    };
    let text = chord.map_or_else(|| label.to_owned(), |chord| format!("{label} ({chord})"));
    let tip = tooltip::Layout::new(text::width(&text), dpi, cell, part, layout.bar());
    Some((text, tip))
}

/// `pixels` at `from` dots per inch, at `to`: rounded to the nearest pixel.
fn rescale(pixels: i32, from: u32, to: u32) -> i32 {
    let from = i64::from(from.max(1));
    let scaled = (i64::from(pixels) * i64::from(to) + from / 2).div_euclid(from);
    i32::try_from(scaled).unwrap_or(pixels)
}

/// The indicator that the label of the collapsed group `id` shows: the
/// first one, by their order, of its tabs that the bar hides: all but the
/// active tab, or all of them while the left button drags the group by its
/// label, if `dragged` (subphase 6.5).
fn hidden_indicator<T: Label>(
    tabs: &model::Window<T>,
    id: GroupId,
    dragged: bool,
) -> Option<Indicator> {
    let active = tabs.active().id();
    tabs.tabs()
        .get(tabs.group_range(id)?)?
        .iter()
        .filter(|tab| dragged || tab.id() != active)
        .filter_map(|tab| tab.content().indicator())
        .min()
}

/// The place of `tabs` where the tab at `from` goes when it is dropped
/// right after `after`, an item of the row of the bar, or first, with
/// `None` (subphases 6.4 and 6.5): after a tab, right after it; after the
/// label of an expanded group, first in the group; after the label of its
/// own collapsed group, where it is, as the bar shows only that tab of it,
/// the active one; and after the label or the counter of another collapsed
/// group, after its last tab, hidden or not. The tabs after the place that
/// it leaves move a place to fill it.
fn drop_index<T>(tabs: &model::Window<T>, from: usize, after: Option<Item>) -> usize {
    let after_tab = |last: usize| if last < from { last + 1 } else { last };
    let range = |group: usize| {
        tabs.groups()
            .get(group)
            .and_then(|group| tabs.group_range(group.id()))
    };
    let collapsed = |group: usize| tabs.groups().get(group).is_some_and(Group::is_collapsed);
    match after {
        None => 0,
        Some(Item::Tab { index, .. }) => after_tab(index),
        Some(Item::Label { group, .. }) => match range(group) {
            Some(range) if collapsed(group) && range.contains(&from) => from,
            Some(range) if collapsed(group) => range.end.checked_sub(1).map_or(from, after_tab),
            Some(range) if range.start > from => range.start - 1,
            Some(range) => range.start,
            None => from,
        },
        Some(Item::Counter { group, .. }) => range(group)
            .and_then(|range| range.end.checked_sub(1))
            .map_or(from, after_tab),
    }
}

/// The place of `tabs` where the first tab of the group of the tabs in
/// `range` goes when the group is dropped right after `after`, an item of
/// the row of the bar, or first, with `None` (subphase 6.5): after a tab
/// outside the groups, or the last one of an expanded group, right after
/// it; and after the label, the active tab or the counter of a collapsed
/// group, after its last tab, hidden or not. The tabs of the group leave
/// their places to the tabs after them.
fn group_drop_index<T>(tabs: &model::Window<T>, range: Range<usize>, after: Option<Item>) -> usize {
    let last_of = |group: usize| {
        let group = tabs.groups().get(group)?;
        tabs.group_range(group.id())?.end.checked_sub(1)
    };
    let collapsed = |group: usize| tabs.groups().get(group).is_some_and(Group::is_collapsed);
    let last = match after {
        None => return 0,
        Some(Item::Tab { index, group }) => group
            .filter(|&group| collapsed(group))
            .and_then(last_of)
            .unwrap_or(index),
        Some(Item::Label { group, .. } | Item::Counter { group, .. }) => match last_of(group) {
            Some(last) => last,
            None => return range.start,
        },
    };
    if last >= range.end {
        last + 1 - range.len()
    } else {
        last + 1
    }
}

/// Where a title goes in `title`, the area of the title of a tab, with cells
/// `width` pixels wide: after `indicator`, if the tab has one, and the area
/// has room for it and a blank cell more. Returns too, then, the slot of the
/// indicator, its cells before the blank one.
fn split_title(
    mut title: Rect,
    width: i32,
    indicator: Option<Indicator>,
) -> (Rect, Option<(Indicator, Rect)>) {
    let fits = |indicator: &Indicator| indicator.cells() < columns(title, width);
    let Some(indicator) = indicator.filter(fits) else {
        return (title, None);
    };
    let right = title.left + indicator.cells() as i32 * width;
    let slot = Rect::new(title.left, title.top, right, title.bottom);
    // And a blank cell between it and the title.
    title.left = right + width;
    (title, Some((indicator, slot)))
}

/// The largest square that `area` has room for, in its middle.
fn square_in(area: Rect) -> Rect {
    let side = area.width().min(area.height());
    let (left, top) = (
        area.left + (area.width() - side) as i32 / 2,
        area.top + (area.height() - side) as i32 / 2,
    );
    Rect::new(left, top, left + side as i32, top + side as i32)
}

/// Draws the lines from the two top corners of `rect` down at 45 degrees to
/// its bottom, `stroke` pixels thick, as steps of a pixel: at 45 degrees
/// they are as sharp as straight ones. In a square, they make a cross; in a
/// rectangle twice as wide as it is high, a chevron that points down.
pub(crate) fn draw_diagonals(canvas: &mut Canvas<'_>, rect: Rect, stroke: u32, color: Rgb) {
    // A cross or a chevron is a few pixels.
    let (height, stroke) = (rect.height() as i32, stroke as i32);
    for step in 0..=height - stroke {
        let top = rect.top + step;
        canvas.fill(
            Rect::new(
                rect.left + step,
                top,
                rect.left + step + stroke,
                top + stroke,
            ),
            color,
        );
        canvas.fill(
            Rect::new(
                rect.right - step - stroke,
                top,
                rect.right - step,
                top + stroke,
            ),
            color,
        );
    }
}

/// Draws a chevron that points up in `rect`, which is twice as wide as it is
/// high: the one of [`draw_diagonals`], upside down.
fn draw_chevron_up(canvas: &mut Canvas<'_>, rect: Rect, stroke: u32, color: Rgb) {
    // A chevron is a few pixels.
    let (height, stroke) = (rect.height() as i32, stroke as i32);
    for step in 0..=height - stroke {
        let bottom = rect.bottom - step;
        for left in [rect.left + step, rect.right - step - stroke] {
            canvas.fill(
                Rect::new(left, bottom - stroke, left + stroke, bottom),
                color,
            );
        }
    }
}

/// Draws a chevron that points towards `side` in `rect`, which is twice as
/// high as it is wide: the lines from the two corners of its other side to
/// the middle of this one, as [`draw_diagonals`] draws them down. The menus
/// draw the chevrons of their submenus with it too.
pub(crate) fn draw_side_chevron(
    canvas: &mut Canvas<'_>,
    rect: Rect,
    stroke: u32,
    color: Rgb,
    side: Side,
) {
    // A chevron is a few pixels.
    let (width, stroke) = (rect.width() as i32, stroke as i32);
    for step in 0..=width - stroke {
        let left = match side {
            Side::Left => rect.right - step - stroke,
            Side::Right => rect.left + step,
        };
        let right = left + stroke;
        canvas.fill(
            Rect::new(left, rect.top + step, right, rect.top + step + stroke),
            color,
        );
        canvas.fill(
            Rect::new(left, rect.bottom - step - stroke, right, rect.bottom - step),
            color,
        );
    }
}

/// Draws a plus in the square `rect`, with lines `stroke` pixels thick.
pub(crate) fn draw_plus(canvas: &mut Canvas<'_>, rect: Rect, stroke: u32, color: Rgb) {
    // A plus is a few pixels.
    let (side, stroke) = (rect.width() as i32, stroke as i32);
    let middle = (side - stroke) / 2;
    let (x, y) = (rect.left + middle, rect.top + middle);
    canvas.fill(Rect::new(rect.left, y, rect.right, y + stroke), color);
    canvas.fill(Rect::new(x, rect.top, x + stroke, rect.bottom), color);
}

/// Draws the glyph of minimize in the square `rect`: a line across its
/// middle, `stroke` pixels thick.
pub(crate) fn draw_minimize(canvas: &mut Canvas<'_>, rect: Rect, stroke: u32, color: Rgb) {
    // A glyph is a few pixels.
    let stroke = stroke as i32;
    let middle = rect.top + (rect.height() as i32 - stroke) / 2;
    canvas.fill(
        Rect::new(rect.left, middle, rect.right, middle + stroke),
        color,
    );
}

/// Draws the sides of `rect`, inside it, `stroke` pixels thick: the glyph
/// of maximize.
fn draw_outline(canvas: &mut Canvas<'_>, rect: Rect, stroke: u32, color: Rgb) {
    // A glyph is a few pixels.
    let stroke = stroke as i32;
    let (top, bottom) = (rect.top + stroke, rect.bottom - stroke);
    canvas.fill(Rect::new(rect.left, rect.top, rect.right, top), color);
    canvas.fill(Rect::new(rect.left, bottom, rect.right, rect.bottom), color);
    canvas.fill(Rect::new(rect.left, top, rect.left + stroke, bottom), color);
    canvas.fill(
        Rect::new(rect.right - stroke, top, rect.right, bottom),
        color,
    );
}

/// How the squares of the glyphs of maximize and restore are drawn: their
/// sides `stroke` pixels thick, in `color`, with their corners rounded to
/// `radius`, on `background`.
#[derive(Clone, Copy)]
struct Square {
    stroke: u32,
    radius: u32,
    color: Rgb,
    background: Rgb,
}

/// Draws the sides of `rect`, inside it, as `square` says: the glyph of
/// maximize.
fn draw_square(canvas: &mut Canvas<'_>, rect: Rect, square: Square) {
    let Square {
        stroke,
        radius,
        color,
        background,
    } = square;
    canvas.fill_rounded(rect, radius, color, background);
    // A glyph is a few pixels.
    let side = stroke as i32;
    canvas.fill_rounded(
        Rect::new(
            rect.left + side,
            rect.top + side,
            rect.right - side,
            rect.bottom - side,
        ),
        radius.saturating_sub(stroke),
        background,
        color,
    );
}

/// Draws a folder in `rect`, with lines `stroke` pixels thick: the outline
/// of its body, from a fifth of its height down, and above it, on the left,
/// the outline of its tab, as wide as five twelfths of it.
fn draw_folder(canvas: &mut Canvas<'_>, rect: Rect, stroke: u32, color: Rgb) {
    // A glyph is a few pixels.
    let (width, height, thick) = (rect.width() as i32, rect.height() as i32, stroke as i32);
    let tab = rect.left + width * 5 / 12;
    let body = rect.top + height / 5;
    draw_outline(
        canvas,
        Rect::new(rect.left, body, rect.right, rect.bottom),
        stroke,
        color,
    );
    canvas.fill(Rect::new(rect.left, rect.top, tab, rect.top + thick), color);
    canvas.fill(
        Rect::new(rect.left, rect.top, rect.left + thick, body),
        color,
    );
    canvas.fill(Rect::new(tab - thick, rect.top, tab, body), color);
}

/// Draws a gear in the square `rect`, in `color`, on `background`: a ring
/// with eight teeth, the straight ones up to the sides of the square.
fn draw_gear(canvas: &mut Canvas<'_>, rect: Rect, color: Rgb, background: Rgb) {
    draw_shape(canvas, rect, color, background, |x, y, radius| {
        let from_centre = x * x + y * y;
        let within = |percent: i32| from_centre <= (radius * percent / 100).pow(2);
        // A tooth goes from the centre to the side of the square, and is 18
        // % of that to each side of its middle. The ones between the
        // straight ones are the same after a turn of 45 degrees, which
        // makes the axes longer by the square root of 2.
        let tooth = |x: i32, y: i32, scale: i32| {
            let (x, y) = (100 * x.abs(), 100 * y.abs());
            x.max(y) <= scale * radius && x.min(y) <= scale * (radius * 18 / 100)
        };
        !within(46) && (within(74) || tooth(x, y, 100) || tooth(x + y, x - y, 141))
    });
}

/// Draws a disc in the square `rect`, in `color`, on `background`: a ring
/// with its left half full, as the sign of the contrast of a screen.
fn draw_half_disc(canvas: &mut Canvas<'_>, rect: Rect, color: Rgb, background: Rgb) {
    draw_shape(canvas, rect, color, background, |x, y, radius| {
        let from_centre = x * x + y * y;
        from_centre <= radius * radius && (x < 0 || from_centre > (radius * 82 / 100).pow(2))
    });
}

/// Draws a ring in the square `rect`, in `color`, on `background`, a seventh
/// of it thick, with smooth edges, at `step` of its turn: its head, which
/// turns clockwise from its top, has all the colour, and the ring fades
/// behind it all the way round to [`RING_TAIL`].
fn draw_ring(canvas: &mut Canvas<'_>, rect: Rect, step: u32, color: Rgb, background: Rgb) {
    // A ring is a few pixels.
    let side = rect.width() as i32;
    let radius = side as f32 / 2.0;
    let inside = radius - (side as f32 / 7.0).max(1.0);
    let head = step as f32 / STEPS as f32;
    for y in 0..side {
        for x in 0..side {
            // The middle of the pixel, from the centre of the ring.
            let (right, down) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let distance = right.hypot(down);
            let covered = |border: f32| (border + 0.5).clamp(0.0, 1.0);
            let covers = covered(radius - distance) * covered(distance - inside);
            // In turns, clockwise from the top.
            let angle = right.atan2(-down) / TAU;
            let shade = 1.0 - (1.0 - RING_TAIL) * (head - angle).rem_euclid(1.0);
            let amount = (covers * shade * 255.0).round() as u8;
            if amount > 0 {
                let (left, top) = (rect.left + x, rect.top + y);
                canvas.fill(
                    Rect::new(left, top, left + 1, top + 1),
                    background.mix(color, amount),
                );
            }
        }
    }
}

/// Draws the shape that `covers` says in the square `rect`, in `color`, on
/// `background`, with smooth edges: each pixel takes as much of the colour
/// as the shape has of its 16 points, 4 by 4. `covers` gets each point from
/// the centre of the square, in eighths of a pixel, and half a side of the
/// square, in eighths too.
fn draw_shape(
    canvas: &mut Canvas<'_>,
    rect: Rect,
    color: Rgb,
    background: Rgb,
    covers: impl Fn(i32, i32, i32) -> bool,
) {
    // A glyph is a few pixels.
    let side = rect.width() as i32;
    let radius = 4 * side;
    // The points of the pixel at `at` go from a quarter of a pixel to the
    // next one, in the middle of each quarter.
    let point = |at: i32, quarter: i32| 8 * at + 2 * quarter + 1 - radius;
    for y in 0..side {
        for x in 0..side {
            let points = (0..16)
                .filter(|quarter| covers(point(x, quarter % 4), point(y, quarter / 4), radius))
                .count();
            if points > 0 {
                let (left, top) = (rect.left + x, rect.top + y);
                canvas.fill(
                    Rect::new(left, top, left + 1, top + 1),
                    background.mix(color, (points * 255 / 16) as u8),
                );
            }
        }
    }
}

/// Draws the glyph of restore in the square `rect`, as `square` says: a
/// square in front, in its bottom left corner, and another one behind it,
/// `offset` pixels up and to the right, without what the one in front
/// hides.
fn draw_restore(canvas: &mut Canvas<'_>, rect: Rect, offset: u32, square: Square) {
    // A glyph is a few pixels.
    let shift = offset as i32;
    let front = Rect::new(rect.left, rect.top + shift, rect.right - shift, rect.bottom);
    let back = Rect::new(rect.left + shift, rect.top, rect.right, rect.bottom - shift);
    draw_square(canvas, back, square);
    canvas.fill(front, square.background);
    draw_square(canvas, front, square);
}

#[cfg(test)]
mod tests {
    use meiga_core::model::GroupColor;
    use meiga_core::shortcut;
    use meiga_core::ui::field::Shown;
    use meiga_render::pixel;

    use super::*;

    /// The colours of the default theme, with which the tests draw, by the
    /// names that they had before the themes.
    const BAR: Rgb = theme::DEFAULT.ui.bar;
    const HOVERED_TAB: Rgb = theme::DEFAULT.ui.hovered_tab;
    const TEXT: Rgb = theme::DEFAULT.ui.tab_text;
    const HOVERED_TEXT: Rgb = theme::DEFAULT.ui.hovered_text;
    const SEPARATOR: Rgb = theme::DEFAULT.ui.separator;
    const BUTTON_HOVERED: Rgb = theme::DEFAULT.ui.button_hovered;
    const BUTTON_PRESSED: Rgb = theme::DEFAULT.ui.button_pressed;
    const DISABLED_TEXT: Rgb = BUTTON_PRESSED;
    const ENDED: Rgb = theme::DEFAULT.ui.ended;
    const BELL: Rgb = theme::DEFAULT.ui.bell;
    const CLOSE_PRESSED: Rgb = BAR.mix(CLOSE_HOVERED, super::CLOSE_PRESSED);
    const CLOSE_PRESSED_GLYPH: Rgb = CLOSE_PRESSED.mix(CLOSE_GLYPH, super::CLOSE_PRESSED_GLYPH);
    const INACTIVE_GLYPH: Rgb = TEXT.mix(BAR, super::INACTIVE_GLYPH);

    /// The colour of a group in the default theme.
    const fn group_color(color: GroupColor) -> Rgb {
        theme::DEFAULT.ui.group(color)
    }

    impl Label for String {
        fn label(&self) -> &str {
            self
        }
    }

    /// A maximized window with the title bar of meiga: the bar has the
    /// buttons of the window, and no band above the tabs.
    const MAXIMIZED: Frame = Frame {
        buttons: true,
        band: 0,
        maximized: true,
    };

    /// The tabs of `programs`, the first one active, in a window of 1079
    /// pixels at 100 %, maximized, with the title bar of meiga, and their
    /// bar: the button of the explorer on its left, up to 32, the ones of the
    /// theme and of the settings on its right, from 877 and from 909, and
    /// then the buttons of the window, from 941, and 736 pixels for the tabs,
    /// as the 800 of the bar of 2.8, which had none of them nor room to drag
    /// the window. The window does not have the focus.
    fn bar(programs: &[&str]) -> (TabBar, model::Window<String>) {
        let mut tabs = model::Window::new(programs[0].to_owned());
        for program in &programs[1..] {
            tabs.open((*program).to_owned());
        }
        (bar_of(&tabs), tabs)
    }

    /// The client area of the window of the tests, and its bar for `tabs`,
    /// with the tabs in it, as [`bar`] says, or where `place` says.
    const CLIENT: Size = Size::new(1079, 600);

    fn bar_of<T>(tabs: &model::Window<T>) -> TabBar {
        bar_with(tabs, config::Tabs::default())
    }

    fn bar_with<T>(tabs: &model::Window<T>, place: config::Tabs) -> TabBar {
        let fonts = FontSystem::new().unwrap();
        TabBar::new(&fonts, 96, CLIENT, tabs.tab_count(), MAXIMIZED, place).unwrap()
    }

    fn three() -> (TabBar, model::Window<String>) {
        bar(&["pwsh", "cmd", "wsl"])
    }

    /// `count` tabs, the first one active, in a window of 1079 pixels at
    /// 100 %. From 8 on, they do not fit even at their narrowest, 100
    /// pixels: the strip, from 60 to 748, is between the buttons that scroll
    /// it, from 36 to 60 and from 748 to 772.
    fn many(count: usize) -> (TabBar, model::Window<String>) {
        let names: Vec<String> = (1..=count).map(|tab| tab.to_string()).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        bar(&names)
    }

    fn damage(bar: &mut TabBar) -> Vec<Rect> {
        let mut areas = Vec::new();
        bar.take_damage(&mut |area| areas.push(area));
        areas
    }

    /// `button` goes down where the pointer is, in a press of its own: it
    /// is never the second click of a double click.
    fn down<T>(bar: &mut TabBar, tabs: &model::Window<T>, button: Button) -> Option<TabAction> {
        bar.clicks.reset();
        bar.down(tabs, button, Instant::now())
    }

    fn id<T>(tabs: &model::Window<T>, index: usize) -> TabId {
        tabs.tabs()[index].id()
    }

    /// The left button goes down and up on the close button under the
    /// pointer, which is the one of the tab at `index`, and the tab closes.
    fn close_with_mouse(bar: &mut TabBar, tabs: &mut model::Window<String>, index: usize) {
        let tab = id(tabs, index);
        assert_eq!(down(bar, tabs, Button::Left), None);
        assert_eq!(bar.up(tabs, Button::Left), Some(TabAction::CloseTab(tab)));
        assert!(tabs.close(tab).is_ok());
        bar.tab_closed(tabs, index);
    }

    /// The whole bar, as its damage says when it is drawn again.
    const WHOLE: Rect = Rect::new(0, 0, 1079, 32);

    #[test]
    fn the_pointer_draws_again_only_what_it_highlights() {
        let (mut bar, tabs) = three();
        // Onto the second tab, which the window follows from now on.
        assert!(bar.moved(&tabs, Point::new(332, 20)));
        assert_eq!(damage(&mut bar), [Rect::new(276, 0, 517, 32)]);
        assert!(!bar.moved(&tabs, Point::new(342, 2)));
        assert_eq!(damage(&mut bar), []);
        // Onto its close button: only the button.
        bar.moved(&tabs, Point::new(492, 20));
        assert_eq!(damage(&mut bar), [Rect::new(488, 6, 512, 30)]);
        // Onto the next tab: both tabs, with the button.
        bar.moved(&tabs, Point::new(532, 20));
        assert_eq!(
            damage(&mut bar),
            [Rect::new(276, 0, 517, 32), Rect::new(516, 0, 757, 32)]
        );
        bar.left(&tabs);
        assert_eq!(damage(&mut bar), [Rect::new(516, 0, 757, 32)]);
        // The button that opens a tab, the one that opens the menu of the
        // profiles, joined to it, and the empty bar.
        assert!(bar.moved(&tabs, Point::new(772, 10)));
        assert_eq!(damage(&mut bar), [Rect::new(760, 4, 788, 32)]);
        bar.moved(&tabs, Point::new(802, 10));
        assert_eq!(
            damage(&mut bar),
            [Rect::new(760, 4, 788, 32), Rect::new(788, 4, 812, 32)]
        );
        bar.moved(&tabs, Point::new(812, 10));
        assert_eq!(damage(&mut bar), [Rect::new(788, 4, 812, 32)]);
        assert!(!bar.moved(&tabs, Point::new(822, 10)));
        assert!(!bar.has_damage());
        // The menu of the profiles opens below both.
        assert_eq!(bar.buttons(), Rect::new(760, 4, 812, 32));
    }

    #[test]
    fn the_left_button_shows_a_tab_when_it_goes_down() {
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(332, 20));
        let action = down(&mut bar, &tabs, Button::Left);
        assert_eq!(action, Some(TabAction::Activate(id(&tabs, 1))));
        // It may drag the tab: the bar gets the mouse until the button goes
        // up, which does nothing more without a drag.
        assert!(bar.is_pressed());
        assert!(!bar.is_dragging());
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // The empty bar does nothing: Windows drags the window from it.
        bar.moved(&tabs, Point::new(822, 20));
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert!(!bar.is_pressed());
    }

    #[test]
    fn a_double_click_on_a_tab_edits_its_name() {
        // The second tab goes from 276 to 516, after the first one.
        let (mut bar, tabs) = three();
        let (first, second) = (id(&tabs, 0), id(&tabs, 1));
        let start = Instant::now();
        let ms = Duration::from_millis(1);
        // The button goes down and up where the pointer is.
        let click = |bar: &mut TabBar, x: i32, after: u32| {
            bar.moved(&tabs, Point::new(x, 20));
            let action = bar.down(&tabs, Button::Left, start + after * ms);
            assert_eq!(bar.up(&tabs, Button::Left), None);
            action
        };
        assert_eq!(click(&mut bar, 332, 0), Some(TabAction::Activate(second)));
        assert_eq!(click(&mut bar, 332, 400), Some(TabAction::Rename(second)));
        // As in Windows, a third click is a first one again, and a fourth
        // one a second one.
        assert_eq!(click(&mut bar, 332, 500), Some(TabAction::Activate(second)));
        assert_eq!(click(&mut bar, 332, 600), Some(TabAction::Rename(second)));
        // So is a click after the time of a double click, 500 ms by default.
        assert_eq!(
            click(&mut bar, 332, 1200),
            Some(TabAction::Activate(second))
        );
        assert_eq!(
            click(&mut bar, 332, 1800),
            Some(TabAction::Activate(second))
        );
        assert_eq!(click(&mut bar, 332, 1900), Some(TabAction::Rename(second)));
        // Near the last click, but on another tab: for Windows, a double
        // click all the same, after which a click is a first one.
        assert_eq!(click(&mut bar, 275, 3000), Some(TabAction::Activate(first)));
        assert_eq!(
            click(&mut bar, 277, 3100),
            Some(TabAction::Activate(second))
        );
        assert_eq!(
            click(&mut bar, 277, 3200),
            Some(TabAction::Activate(second))
        );
        assert_eq!(click(&mut bar, 277, 3300), Some(TabAction::Rename(second)));
        // Another press between them: as in Windows, no double click.
        assert_eq!(
            click(&mut bar, 332, 5000),
            Some(TabAction::Activate(second))
        );
        bar.down(&tabs, Button::Right, start + 5100 * ms);
        bar.up(&tabs, Button::Right);
        assert_eq!(
            click(&mut bar, 332, 5200),
            Some(TabAction::Activate(second))
        );
        // Far from the first click of the pair: neither.
        assert_eq!(
            click(&mut bar, 335, 5300),
            Some(TabAction::Activate(second))
        );
        // Nor with a press that the bar does not get between them, as on
        // the terminal.
        assert_eq!(
            click(&mut bar, 332, 6000),
            Some(TabAction::Activate(second))
        );
        bar.forget_clicks();
        assert_eq!(
            click(&mut bar, 332, 6100),
            Some(TabAction::Activate(second))
        );
        // Nor with one on the bar where it has nothing, as the room to drag
        // the window, between the button of the profiles and the buttons of
        // the window.
        assert_eq!(
            click(&mut bar, 332, 6700),
            Some(TabAction::Activate(second))
        );
        assert_eq!(click(&mut bar, 842, 6750), None);
        assert_eq!(
            click(&mut bar, 332, 6800),
            Some(TabAction::Activate(second))
        );
        // With the double-click time of Windows at 100 ms, two clicks 200 ms
        // apart are two clicks.
        bar.set_click_settings(ClickSettings {
            time: 100 * ms,
            ..ClickSettings::default()
        });
        let activate = Some(TabAction::Activate(second));
        assert_eq!(click(&mut bar, 332, 7000), activate);
        assert_eq!(click(&mut bar, 332, 7200), activate);
        assert_eq!(click(&mut bar, 332, 7250), Some(TabAction::Rename(second)));
    }

    #[test]
    fn buttons_act_when_the_left_button_goes_up_on_them() {
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(492, 20));
        damage(&mut bar);
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(bar.is_pressed());
        assert_eq!(damage(&mut bar), [Rect::new(488, 6, 512, 30)]);
        // Other buttons do nothing meanwhile.
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        assert_eq!(bar.up(&tabs, Button::Middle), None);
        assert!(bar.is_pressed());
        let action = bar.up(&tabs, Button::Left);
        assert_eq!(action, Some(TabAction::CloseTab(id(&tabs, 1))));
        assert!(!bar.is_pressed());
        assert_eq!(damage(&mut bar), [Rect::new(488, 6, 512, 30)]);

        // Moving away takes the click back.
        bar.moved(&tabs, Point::new(772, 10));
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(772, 100));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // And coming back gives it again.
        bar.moved(&tabs, Point::new(772, 10));
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(332, 10));
        bar.moved(&tabs, Point::new(777, 25));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::New));

        // The button that opens the menu of the profiles, which is not the
        // one that opens a tab, although they are joined.
        bar.moved(&tabs, Point::new(802, 10));
        damage(&mut bar);
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(damage(&mut bar), [Rect::new(788, 4, 812, 32)]);
        bar.moved(&tabs, Point::new(782, 10));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.moved(&tabs, Point::new(792, 10));
        down(&mut bar, &tabs, Button::Left);
        let action = bar.up(&tabs, Button::Left);
        assert_eq!(action, Some(TabAction::ProfileMenu { keyboard: false }));
        bar.moved(&tabs, Point::new(782, 10));
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(792, 10));
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn the_middle_button_closes_the_tab_where_it_goes_down_and_up() {
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(132, 20));
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        assert!(bar.is_pressed());
        // Its close button is part of the tab.
        bar.moved(&tabs, Point::new(252, 20));
        let action = bar.up(&tabs, Button::Middle);
        assert_eq!(action, Some(TabAction::CloseTab(id(&tabs, 0))));
        // Not on another tab.
        bar.moved(&tabs, Point::new(332, 20));
        down(&mut bar, &tabs, Button::Middle);
        bar.moved(&tabs, Point::new(132, 20));
        assert_eq!(bar.up(&tabs, Button::Middle), None);
        // Not on the button that opens a tab.
        bar.moved(&tabs, Point::new(772, 20));
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        assert!(!bar.is_pressed());
    }

    #[test]
    fn the_right_button_opens_the_menu_of_the_tab_where_it_goes_down_and_up() {
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(332, 20));
        damage(&mut bar);
        // It does not show the tab, and draws nothing.
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert!(bar.is_pressed());
        assert!(!bar.has_damage());
        // The menu opens where the button goes up, also on the close button
        // of the tab.
        bar.moved(&tabs, Point::new(492, 20));
        let action = bar.up(&tabs, Button::Right);
        let menu = TabAction::Menu(id(&tabs, 1), Point::new(492, 20));
        assert_eq!(action, Some(menu));
        assert!(!bar.is_pressed());
        // Not on another tab, nor below the bar.
        bar.moved(&tabs, Point::new(132, 20));
        down(&mut bar, &tabs, Button::Right);
        bar.moved(&tabs, Point::new(332, 20));
        assert_eq!(bar.up(&tabs, Button::Right), None);
        bar.moved(&tabs, Point::new(132, 20));
        down(&mut bar, &tabs, Button::Right);
        bar.moved(&tabs, Point::new(132, 40));
        assert_eq!(bar.up(&tabs, Button::Right), None);
        // Not on the buttons that open a tab and the menu of the profiles.
        for x in [772, 802] {
            bar.moved(&tabs, Point::new(x, 20));
            assert_eq!(down(&mut bar, &tabs, Button::Right), None);
            assert!(!bar.is_pressed());
        }
    }

    #[test]
    fn losing_the_mouse_takes_the_click_back() {
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(252, 20));
        down(&mut bar, &tabs, Button::Left);
        damage(&mut bar);
        bar.capture_lost(&tabs);
        assert!(!bar.is_pressed());
        assert_eq!(damage(&mut bar), [Rect::new(248, 6, 272, 30)]);
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn a_new_layout_draws_the_whole_bar_and_finds_the_pointer_again() {
        let (mut bar, mut tabs) = three();
        bar.moved(&tabs, Point::new(332, 20));
        damage(&mut bar);
        let closed = tabs.close(id(&tabs, 1));
        assert!(matches!(
            closed,
            Ok(model::Close::Removed {
                activated: None,
                ..
            })
        ));
        bar.tabs_changed(&tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        // The pointer is on the tab that took the place of the closed one.
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 1))));
        bar.label_changed(1, false);
        bar.label_changed(1, false);
        assert_eq!(damage(&mut bar), [Rect::new(284, 4, 488, 32)]);
        // The same width is no change, neither with another height; another
        // one is.
        bar.resize(Size::new(1079, 300), &tabs);
        assert!(!bar.has_damage());
        bar.resize(Size::new(815, 300), &tabs);
        assert_eq!(damage(&mut bar), [Rect::new(0, 0, 815, 32)]);
        bar.set_dpi(144, &tabs);
        assert_eq!(bar.height(), 48);
        assert_eq!(damage(&mut bar), [Rect::new(0, 0, 815, 48)]);
    }

    #[test]
    fn the_wheel_scrolls_a_tab_for_each_step_while_the_tabs_do_not_fit() {
        // While they fit, it does nothing.
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(332, 20));
        damage(&mut bar);
        bar.wheel(&tabs, -120, false);
        assert!(!bar.has_damage());

        // 112 pixels of the row of tabs do not fit in the strip.
        let (mut bar, tabs) = many(8);
        assert_eq!(bar.layout.max_scroll(), 112);
        bar.moved(&tabs, Point::new(282, 20));
        damage(&mut bar);
        // Backward, a tab towards the last one, which draws all the bar,
        // and the pointer is on the next tab.
        bar.wheel(&tabs, -120, false);
        assert_eq!(bar.layout.scroll(), 100);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert!(bar.tab(0).is_empty());
        assert_eq!(bar.tab(1), Rect::new(60, 4, 160, 32));
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 3))));
        // As far as they can, and then nothing.
        bar.wheel(&tabs, -120, false);
        assert_eq!(bar.layout.scroll(), 112);
        damage(&mut bar);
        bar.wheel(&tabs, -120, false);
        assert!(!bar.has_damage());
        // Forward, towards the first one.
        bar.wheel(&tabs, 120, false);
        assert_eq!(bar.layout.scroll(), 12);
        bar.wheel(&tabs, 120, false);
        assert_eq!(bar.layout.scroll(), 0);
        // A smooth wheel turns less than a step at a time: what does not
        // make a whole pixel waits for the next turn.
        bar.wheel(&tabs, -50, false);
        assert_eq!(bar.layout.scroll(), 41);
        bar.wheel(&tabs, -70, false);
        assert_eq!(bar.layout.scroll(), 100);
        // To the sides: to the left, towards the first one.
        bar.wheel(&tabs, -120, true);
        assert_eq!(bar.layout.scroll(), 0);
        bar.wheel(&tabs, 120, true);
        assert_eq!(bar.layout.scroll(), 100);
    }

    #[test]
    fn the_buttons_on_the_sides_scroll_a_tab_and_again_while_they_stay_down() {
        // 312 pixels do not fit.
        let (mut bar, tabs) = many(10);
        let now = Instant::now();
        let after = |milliseconds| now + Duration::from_millis(milliseconds);
        // Towards the first tab, they cannot scroll: the pointer on the
        // button highlights nothing, and the press does nothing.
        bar.moved(&tabs, Point::new(42, 20));
        assert_eq!(bar.hover, None);
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // Towards the last one, until the first tab that the strip hides,
        // even in part, is all in it.
        bar.moved(&tabs, Point::new(752, 20));
        damage(&mut bar);
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(bar.is_pressed());
        assert_eq!(bar.layout.scroll(), 12);
        assert_eq!(damage(&mut bar), [WHOLE]);
        // The first frame says when they scroll again.
        assert_eq!(bar.tick(&tabs, now), Some(after(250)));
        assert_eq!(bar.tick(&tabs, after(249)), Some(after(250)));
        assert_eq!(bar.layout.scroll(), 12);
        // Not while the pointer is out of the button.
        bar.moved(&tabs, Point::new(732, 20));
        assert_eq!(bar.tick(&tabs, after(300)), None);
        assert_eq!(bar.layout.scroll(), 12);
        // Back on it, at once, and then every 100 ms, until they cannot
        // scroll further.
        bar.moved(&tabs, Point::new(752, 20));
        assert_eq!(bar.tick(&tabs, after(400)), Some(after(500)));
        assert_eq!(bar.layout.scroll(), 112);
        assert_eq!(bar.tick(&tabs, after(450)), Some(after(500)));
        assert_eq!(bar.tick(&tabs, after(500)), Some(after(600)));
        assert_eq!(bar.layout.scroll(), 212);
        assert_eq!(bar.tick(&tabs, after(600)), None);
        assert_eq!(bar.layout.scroll(), 312);
        // The button goes up: nothing else, and nothing is drawn, since the
        // button that cannot scroll looks the same.
        damage(&mut bar);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        assert!(!bar.has_damage());
        assert_eq!(bar.tick(&tabs, after(700)), None);

        // Towards the first one, until the tab on the left of the first one
        // that is all in the strip is all in it too.
        bar.moved(&tabs, Point::new(42, 20));
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(bar.layout.scroll(), 300);
        assert!(bar.tick(&tabs, after(1000)).is_some());
        // Losing the mouse ends the press.
        bar.capture_lost(&tabs);
        assert!(!bar.is_pressed());
        assert_eq!(bar.tick(&tabs, after(2000)), None);
        assert_eq!(bar.layout.scroll(), 300);
    }

    #[test]
    fn what_cannot_scroll_the_strip_changes_nothing() {
        // Ten tabs, scrolled to the end, and the sixth closed with the mouse,
        // with its close button from (320, 6) to (344, 30): the others keep
        // their width, and the strip its scroll, past the end of the row.
        let (mut bar, mut tabs) = many(10);
        bar.moved(&tabs, Point::new(332, 20));
        bar.wheel(&tabs, -4 * 120, false);
        assert_eq!(bar.layout.scroll(), 312);
        close_with_mouse(&mut bar, &mut tabs, 5);
        assert!(bar.frozen);
        // The pointer on the button that scrolls the strip to the right,
        // which cannot, draws nothing, and the left button there does
        // nothing.
        bar.moved(&tabs, Point::new(774, 20));
        damage(&mut bar);
        bar.moved(&tabs, Point::new(752, 20));
        assert_eq!(bar.hover, None);
        assert!(!bar.has_damage());
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // Nor the wheel towards the last tab.
        bar.wheel(&tabs, -120, false);
        assert!(bar.frozen);
        assert!(!bar.has_damage());
        // Nor, towards the first one, while the middle button is down on a
        // tab: the middle button is the wheel.
        bar.moved(&tabs, Point::new(282, 20));
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        bar.wheel(&tabs, 120, false);
        assert_eq!(bar.layout.scroll(), 312);
        assert!(bar.frozen);
        bar.moved(&tabs, Point::new(774, 20));
        assert_eq!(bar.up(&tabs, Button::Middle), None);
        // No one scrolled the strip: once the pointer leaves the bar, the
        // tabs get their width, and the strip shows the tab that is shown,
        // the first one.
        bar.left(&tabs);
        bar.settle(&tabs);
        assert_eq!(bar.layout.scroll(), 0);

        // A button that the strip, as it is drawn, can scroll lets the tabs
        // get their width first, also if then they fit, and it scrolls
        // nothing: eight tabs, and the close button of the third, from
        // (332, 6) to (356, 30), closes it.
        let (mut bar, mut tabs) = many(8);
        bar.moved(&tabs, Point::new(342, 20));
        close_with_mouse(&mut bar, &mut tabs, 2);
        assert!(bar.layout.can_scroll(Side::Right));
        bar.moved(&tabs, Point::new(752, 20));
        assert_eq!(bar.hover, Some(Target::Scroll(Side::Right)));
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(!bar.frozen);
        assert!(!bar.layout.overflows());
        assert_eq!(bar.layout.tab_width(), 105);
    }

    #[test]
    fn tabs_closed_with_the_mouse_keep_their_width_until_the_pointer_leaves_the_bar() {
        // Six tabs of 122 pixels: the close button of the third goes from
        // (374, 6) to (398, 30).
        let (mut bar, mut tabs) = many(6);
        assert_eq!(bar.layout.tab_width(), 122);
        bar.moved(&tabs, Point::new(382, 20));
        close_with_mouse(&mut bar, &mut tabs, 2);
        // The next tab takes its place, with its close button under the
        // pointer.
        assert_eq!(bar.layout.tab_width(), 122);
        assert_eq!(bar.hover, Some(Target::Close(id(&tabs, 2))));
        assert_eq!(damage(&mut bar), [WHOLE]);
        // So with the middle button, and then with the keyboard too.
        let third = id(&tabs, 2);
        down(&mut bar, &tabs, Button::Middle);
        assert_eq!(
            bar.up(&tabs, Button::Middle),
            Some(TabAction::CloseTab(third))
        );
        assert!(tabs.close(third).is_ok());
        bar.tab_closed(&tabs, 2);
        let first = id(&tabs, 0);
        assert!(tabs.close(first).is_ok());
        bar.tab_closed(&tabs, 0);
        assert_eq!(bar.layout.tab_width(), 122);
        // A button that opens a tab follows the last one.
        assert_eq!(bar.buttons(), Rect::new(406, 4, 458, 32));
        // Once the pointer leaves the bar, they get their width.
        damage(&mut bar);
        bar.left(&tabs);
        assert_eq!(bar.layout.tab_width(), 240);
        assert_eq!(damage(&mut bar), [WHOLE]);
    }

    #[test]
    fn the_last_tab_and_the_keyboard_let_the_others_get_their_width_at_once() {
        // The close button of the last of six tabs goes from (740, 6) to
        // (764, 30).
        let (mut bar, mut tabs) = many(6);
        bar.moved(&tabs, Point::new(752, 20));
        close_with_mouse(&mut bar, &mut tabs, 5);
        assert_eq!(bar.layout.tab_width(), 147);
        // With the pointer on the bar, the keyboard does not keep them.
        bar.moved(&tabs, Point::new(332, 20));
        let first = id(&tabs, 0);
        assert!(tabs.close(first).is_ok());
        bar.tab_closed(&tabs, 0);
        assert_eq!(bar.layout.tab_width(), 184);
        // Nor the mouse, once the pointer is out of the bar: a menu has it.
        bar.moved(&tabs, Point::new(232, 20));
        let tab = id(&tabs, 1);
        down(&mut bar, &tabs, Button::Middle);
        assert_eq!(
            bar.up(&tabs, Button::Middle),
            Some(TabAction::CloseTab(tab))
        );
        bar.left(&tabs);
        assert!(tabs.close(tab).is_ok());
        bar.tab_closed(&tabs, 1);
        assert_eq!(bar.layout.tab_width(), 240);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view() {
        let (mut bar, mut tabs) = many(10);
        assert!(tabs.activate(id(&tabs, 9)).is_ok());
        bar.shown();
        damage(&mut bar);
        bar.settle(&tabs);
        assert_eq!(bar.layout.scroll(), 312);
        assert_eq!(bar.tab(9), Rect::new(648, 4, 748, 32));
        assert_eq!(damage(&mut bar), [WHOLE]);
        // Once: the wheel takes it away.
        bar.wheel(&tabs, 4 * 120, false);
        assert_eq!(bar.layout.scroll(), 0);
        bar.settle(&tabs);
        assert_eq!(bar.layout.scroll(), 0);
        // Also before the frame: the user scrolls the tabs, and the one
        // that was just shown no longer has to be in view.
        bar.shown();
        bar.wheel(&tabs, -120, false);
        bar.settle(&tabs);
        assert_eq!(bar.layout.scroll(), 100);
        // Titles out of the strip draw nothing, also under the buttons on
        // its right.
        damage(&mut bar);
        bar.label_changed(8, false);
        bar.label_changed(9, false);
        assert!(!bar.has_damage());
        // The menu of the tab opens below it.
        bar.scroll_to_tab(&tabs, 9);
        assert_eq!(bar.layout.scroll(), 312);

        // While the tabs keep their width, they do not scroll: the close
        // button of the third, from (332, 6) to (356, 30), closes it.
        bar.scroll_to_tab(&tabs, 0);
        bar.moved(&tabs, Point::new(342, 20));
        close_with_mouse(&mut bar, &mut tabs, 2);
        assert!(tabs.activate(id(&tabs, 8)).is_ok());
        bar.shown();
        bar.settle(&tabs);
        assert_eq!(bar.layout.scroll(), 0);
        // Once the pointer leaves the bar.
        bar.left(&tabs);
        bar.settle(&tabs);
        assert_eq!(bar.layout.scroll(), 212);
    }

    #[test]
    fn the_strip_cuts_the_tabs_between_the_buttons_that_scroll_it() {
        let (mut bar, tabs) = many(10);
        let palette = Palette::default();
        // The strip hides half of the first tab, the active one, on its
        // left: both buttons can scroll it. Their chevrons point to their
        // sides, from (49, 14) to the middle of (46, 14) to (50, 22), and
        // from (758, 14) to the middle of (758, 14) to (762, 22).
        bar.wheel(&tabs, -60, false);
        assert_eq!(bar.layout.scroll(), 50);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 59, 31), pixel(BAR));
        assert_eq!(at(&pixels, 60, 31), pixel(palette.background));
        assert_eq!(at(&pixels, 109, 31), pixel(palette.background));
        for (x, y) in [(49, 14), (46, 17), (46, 18), (49, 21), (758, 14), (761, 18)] {
            assert_eq!(at(&pixels, x, y), pixel(TEXT), "({x}, {y})");
        }
        assert_eq!(at(&pixels, 47, 14), pixel(BAR));
        // At the first tab, the button on the left is darker, and the
        // pointer does not highlight it.
        bar.wheel(&tabs, 120, false);
        bar.moved(&tabs, Point::new(42, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 49, 14), pixel(DISABLED_TEXT));
        assert_eq!(at(&pixels, 38, 6), pixel(BAR));
        assert_eq!(at(&pixels, 758, 14), pixel(TEXT));
        // The one on the right is highlighted, from (750, 6) to (770, 30),
        // with its corners rounded to 4 pixels, which leave the bar.
        bar.moved(&tabs, Point::new(752, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 754, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 750, 6), pixel(BAR));
        assert_eq!(at(&pixels, 758, 14), pixel(HOVERED_TEXT));
        down(&mut bar, &tabs, Button::Left);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 765, 29), pixel(BUTTON_PRESSED));
    }

    /// The content of a tab with an indicator.
    struct Marked(&'static str, Option<Indicator>);

    impl Label for Marked {
        fn label(&self) -> &str {
            self.0
        }

        fn indicator(&self) -> Option<Indicator> {
            self.1
        }
    }

    #[test]
    fn an_indicator_goes_before_the_title_with_a_blank_cell() {
        // Tabs of 184 pixels: the title of the second one goes from 228 to
        // 376, of the third from 412 to 560, and of the fourth from 596 to
        // 744. The tabs are plain.
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", Some(Indicator::Ended)));
        tabs.open(Marked("wsl", Some(Indicator::Activity)));
        tabs.open(Marked("ssh", Some(Indicator::Bell)));
        let mut bar = bar_of(&tabs);
        // A cell is a few pixels.
        let cell = bar.font_mut().cell().width as i32;
        let pixels = draw(&mut bar, &tabs);

        // The end: a red cross, as steps, in a square as wide as a cell, in
        // the middle of the height of the tab.
        let side = cell.min(28);
        let top = 4 + (28 - side) / 2;
        for (x, y) in [
            (228, top),
            (228 + side - 1, top),
            (228, top + side - 1),
            (228 + side - 1, top + side - 1),
        ] {
            assert_eq!(at(&pixels, x as usize, y as usize), pixel(ENDED));
        }
        assert_eq!(
            at(&pixels, (228 + side / 2) as usize, top as usize),
            pixel(BAR)
        );
        let title = Rect::new(228 + 2 * cell, 4, 376, 32);
        assert!(text_in(&pixels, title, TEXT, BAR));
        // The activity, in the colour of the title.
        let dot = Rect::new(412, 4, 412 + cell, 32);
        assert!(text_in(&pixels, dot, TEXT, BAR));
        // The bell, two cells wide, in amber.
        let bell = Rect::new(596, 4, 596 + 2 * cell, 32);
        assert!(text_in(&pixels, bell, BELL, BAR));
        let title = Rect::new(596 + 3 * cell, 4, 744, 32);
        assert!(text_in(&pixels, title, TEXT, BAR));
    }

    #[test]
    fn the_cross_of_an_end_has_strokes_of_about_two_pixels_in_seven() {
        // The cross goes in the middle of its cells, in a square as wide as
        // their shorter side. Its strokes grow with the square, and are at
        // least a pixel thick.
        #[rustfmt::skip]
        let seven = [
            "XX...XX",
            "XXX.XXX",
            ".XXXXX.",
            "..XXX..",
            ".XXXXX.",
            "XXX.XXX",
            "XX...XX",
        ];
        let fourteen = [
            "XXXX......XXXX",
            "XXXXX....XXXXX",
            "XXXXXX..XXXXXX",
            "XXXXXXXXXXXXXX",
            ".XXXXXXXXXXXX.",
            "..XXXXXXXXXX..",
            "...XXXXXXXX...",
            "...XXXXXXXX...",
            "..XXXXXXXXXX..",
            ".XXXXXXXXXXXX.",
            "XXXXXXXXXXXXXX",
            "XXXXXX..XXXXXX",
            "XXXXX....XXXXX",
            "XXXX......XXXX",
        ];
        let (mut bar, _) = bar(&["pwsh"]);
        for (size, picture, (left, top)) in [
            (Size::new(7, 11), &seven[..], (0, 2)),
            (Size::new(11, 7), &seven[..], (2, 0)),
            (Size::new(14, 28), &fourteen[..], (0, 7)),
            (Size::new(3, 3), &["X.X", ".X.", "X.X"][..], (0, 0)),
            (Size::new(1, 1), &["X"][..], (0, 0)),
        ] {
            let width = size.width as usize;
            let mut pixels = vec![pixel(BAR); size.area() as usize];
            let mut canvas = Canvas::new(&mut pixels, size, width).unwrap();
            let slot = Rect::new(0, 0, size.width as i32, size.height as i32);
            bar.draw_indicator(&mut canvas, Indicator::Ended, slot, 0, ENDED, BAR);
            let mut expected = vec![pixel(BAR); pixels.len()];
            for (y, row) in picture.iter().enumerate() {
                for (x, mark) in row.bytes().enumerate() {
                    if mark == b'X' {
                        expected[(top + y) * width + left + x] = pixel(ENDED);
                    }
                }
            }
            assert_eq!(pixels, expected, "{size:?}");
        }
    }

    /// How much of its colour each pixel of a ring of `side` pixels has at
    /// `step` of its turn, from `.`, nothing, to `f`, all of it.
    fn ring(side: u32, step: u32) -> Vec<String> {
        let size = Size::new(side, side);
        let mut pixels = vec![pixel(Rgb::BLACK); size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, side as usize).unwrap();
        let rect = Rect::from_size(size);
        draw_ring(&mut canvas, rect, step, Rgb::WHITE, Rgb::BLACK);
        pixels
            .chunks(side as usize)
            .map(|row| {
                row.iter()
                    .map(|pixel| match (pixel & 0xff) / 16 {
                        0 => '.',
                        part => char::from_digit(part, 16).unwrap(),
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_ring_turns_clockwise_and_fades_behind_its_head() {
        // Two pixels thick. It starts with its head at the top.
        #[rustfmt::skip]
        let first = [
            "...18cf221....",
            "..5efff22331..",
            ".5ee93...2341.",
            "1de6......144.",
            "7d8........342",
            "ad3........154",
            "cc..........55",
            "cc..........65",
            "ac2........165",
            "6b7........463",
            "1bb4......376.",
            ".4aa62..25772.",
            "..4aa9988873..",
            "...1589874....",
        ];
        assert_eq!(ring(14, 0), first);
        // A quarter of a turn later, it is the same ring, turned.
        let mut turned = first.map(str::to_owned).to_vec();
        for step in [3, 6, 9] {
            let column = |x: usize| turned.iter().rev().map(move |row| &row[x..=x]);
            turned = (0..14).map(|x| column(x).collect()).collect();
            assert_eq!(ring(14, step), turned, "{step}");
        }
        // At least a pixel thick.
        assert_eq!(ring(3, 0), ["8f2", "c.5", "694"]);
    }

    /// The step of the rings (`ui/spinner.rs`).
    const STEP: Duration = Duration::from_millis(80);

    #[test]
    fn at_each_step_only_the_rings_are_drawn_again() {
        // The same tabs of 184 pixels: something works in two.
        let working = Some(Indicator::Working);
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", working));
        tabs.open(Marked("wsl", Some(Indicator::Bell)));
        tabs.open(Marked("ssh", working));
        let mut bar = bar_of(&tabs);
        let cell = bar.cell().width as i32;
        // Two cells before the title, as the bell.
        let slots = [228, 596].map(|left| Rect::new(left, 4, left + 2 * cell, 32));
        let pictured = |bar: &mut TabBar, tabs: &model::Window<Marked>, step| {
            let pixels = draw(bar, tabs);
            slots.iter().all(|&slot| {
                shows(bar, &pixels, slot, BAR, |_, canvas| {
                    draw_ring(canvas, square_in(slot), step, TEXT, BAR);
                })
            })
        };
        let start = Instant::now();
        let at = |step: u32| start + STEP * step;
        // The first frame draws them with the rest of the tab.
        assert_eq!(bar.spin(&tabs, start), Some(at(1)));
        assert!(!bar.has_damage());
        assert!(pictured(&mut bar, &tabs, 0));
        assert_eq!(bar.spin(&tabs, at(1)), Some(at(2)));
        assert_eq!(damage(&mut bar), slots);
        assert!(pictured(&mut bar, &tabs, 1));
        // Another frame in the middle of a step, for the terminal.
        assert_eq!(bar.spin(&tabs, at(1) + STEP / 2), Some(at(2)));
        assert!(!bar.has_damage());

        // As soon as nothing works, no frame more for them, and the next one
        // starts a turn.
        for index in [1, 3] {
            tabs.get_mut(id(&tabs, index)).unwrap().1 = None;
        }
        assert_eq!(bar.spin(&tabs, at(2)), None);
        assert!(!bar.has_damage());
        for index in [1, 3] {
            tabs.get_mut(id(&tabs, index)).unwrap().1 = working;
        }
        let later = at(5) + STEP / 2;
        assert_eq!(bar.spin(&tabs, later), Some(later + STEP));
        assert!(!bar.has_damage());
    }

    #[test]
    fn the_rings_out_of_the_strip_do_not_turn() {
        // Ten tabs of 100 pixels, in the strip from 60 to 748: something
        // works in the first and in the last one, which it does not show.
        let working = Some(Indicator::Working);
        let mut tabs = model::Window::new(Marked("1", working));
        for _ in 2..10 {
            tabs.open(Marked("n", None));
        }
        tabs.open(Marked("10", working));
        let mut bar = bar_of(&tabs);
        let cell = bar.cell().width as i32;
        let start = Instant::now();
        bar.spin(&tabs, start);
        assert_eq!(bar.spin(&tabs, start + STEP), Some(start + 2 * STEP));
        let slot = Rect::new(68, 4, 68 + 2 * cell, 32);
        assert_eq!(damage(&mut bar), [slot]);
        // Under the button that scrolls, only what the strip shows of it.
        bar.moved(&tabs, Point::new(282, 20));
        bar.wheel(&tabs, -20, false);
        assert_eq!(bar.layout.scroll(), 16);
        damage(&mut bar);
        bar.spin(&tabs, start + 2 * STEP);
        let part = Rect::new(60, 4, slot.right - 16, 32);
        assert_eq!(damage(&mut bar), [part]);
        // With neither of them in the strip, nothing turns.
        bar.wheel(&tabs, -60, false);
        damage(&mut bar);
        assert_eq!(bar.spin(&tabs, start + 3 * STEP), None);
        assert!(!bar.has_damage());
        // And then the last one.
        for _ in 0..3 {
            bar.wheel(&tabs, -120, false);
        }
        assert_eq!(bar.layout.scroll(), bar.layout.max_scroll());
        damage(&mut bar);
        assert!(bar.spin(&tabs, start + 4 * STEP).is_some());
        bar.spin(&tabs, start + 5 * STEP);
        let left = bar.layout.title(9).left;
        assert_eq!(damage(&mut bar), [Rect::new(left, 4, left + 2 * cell, 32)]);
    }

    #[test]
    fn the_cells_of_an_area_are_whole_cells() {
        assert_eq!(columns(Rect::new(42, 0, 77, 32), 10), 3);
        assert_eq!(columns(Rect::new(42, 0, 82, 32), 10), 4);
        assert_eq!(columns(Rect::new(42, 0, 51, 32), 10), 0);
    }

    #[test]
    fn an_indicator_needs_room_for_itself_and_a_blank_cell() {
        // Three cells of 10 pixels: the dot, a blank one and one of title.
        let three = Rect::new(42, 4, 72, 32);
        let dot = Some(Indicator::Activity);
        let slot = Rect::new(42, 4, 52, 32);
        let expected = (Rect::new(62, 4, 72, 32), Some((Indicator::Activity, slot)));
        assert_eq!(split_title(three, 10, dot), expected);
        // The bell, two cells, and the blank one: no room left for the title.
        let bell = Some(Indicator::Bell);
        let slot = Rect::new(42, 4, 62, 32);
        let expected = (Rect::new(72, 4, 72, 32), Some((Indicator::Bell, slot)));
        assert_eq!(split_title(three, 10, bell), expected);
        // Without room for the blank cell, without an indicator.
        let two = Rect::new(42, 4, 62, 32);
        assert_eq!(split_title(two, 10, bell), (two, None));
        assert_eq!(split_title(three, 10, None), (three, None));
    }

    #[test]
    fn the_field_of_a_name_goes_where_the_title_goes() {
        // The same tabs: the field goes after the indicator, and a blank
        // cell, as far as the strip shows it.
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", Some(Indicator::Ended)));
        tabs.open(Marked("wsl", Some(Indicator::Activity)));
        tabs.open(Marked("ssh", Some(Indicator::Bell)));
        let bar = bar_of(&tabs);
        let cell = bar.cell().width as i32;
        let area = |index: usize| bar.text_area(index, tabs.tabs()[index].content());
        assert_eq!(area(0), Rect::new(44, 4, 192, 32));
        assert_eq!(area(1), Rect::new(228 + 2 * cell, 4, 376, 32));
        assert_eq!(area(3), Rect::new(596 + 3 * cell, 4, 744, 32));
        // Out of the strip, nothing. The first tab goes from 60 to 160, and
        // its close button from 132.
        let (bar, tabs) = many(10);
        let area = |index: usize| bar.text_area(index, tabs.tabs()[index].content());
        assert_eq!(area(0), Rect::new(68, 4, 132, 32));
        assert!(area(7).is_empty());
    }

    /// The part of the window where the bar draws, as wide as the window:
    /// down to its bottom if the tabs are in a column.
    fn drawn(bar: &TabBar) -> Size {
        let [whole, column] = bar.layout().areas();
        Size::new(whole.width(), whole.bottom.max(column.bottom) as u32)
    }

    /// Draws the whole bar of `tabs`, with their column, if they are in one,
    /// and returns its pixels.
    fn draw<T: Label>(bar: &mut TabBar, tabs: &model::Window<T>) -> Vec<u32> {
        let size = drawn(bar);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
        bar.draw(&mut canvas, tabs, &Palette::default(), None);
        pixels
    }

    fn at(pixels: &[u32], x: usize, y: usize) -> u32 {
        pixels[y * 1079 + x]
    }

    #[test]
    fn the_bar_takes_the_colours_of_another_theme() {
        let (mut bar, tabs) = bar(&["pwsh", "cmd", "wsl", "ssh"]);
        bar.moved(&tabs, Point::new(632, 20));
        draw(&mut bar, &tabs);
        damage(&mut bar);
        // The same colours draw nothing again; others, all of the bar.
        bar.set_ui(theme::DEFAULT.ui);
        assert!(damage(&mut bar).is_empty());
        let ui = theme::LOUSA.ui;
        bar.set_ui(ui);
        assert_eq!(damage(&mut bar), [bar.layout.bar()]);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 132, 2), pixel(ui.bar));
        assert_eq!(at(&pixels, 622, 31), pixel(ui.hovered_tab));
        assert_eq!(at(&pixels, 404, 18), pixel(ui.separator));
        assert!(text_in(
            &pixels,
            Rect::new(228, 4, 376, 32),
            ui.tab_text,
            ui.bar
        ));
        assert!(text_in(
            &pixels,
            Rect::new(596, 4, 744, 32),
            ui.hovered_text,
            ui.hovered_tab
        ));
    }

    #[test]
    fn the_text_keeps_its_blending_at_another_scale() {
        let (mut bar, tabs) = three();
        damage(&mut bar);
        let blending = Blending {
            gamma: 2.2,
            contrast: 0.0,
        };
        bar.set_blending(blending);
        assert_eq!(damage(&mut bar), [bar.layout.bar()]);
        bar.set_blending(blending);
        assert!(damage(&mut bar).is_empty());
        bar.set_dpi(144, &tabs);
        assert_eq!(bar.font_mut().blending(), blending);
    }

    #[test]
    fn the_active_tab_has_the_colours_of_the_terminal() {
        // Tabs of 184 pixels, and the pointer on the fourth.
        let (mut bar, tabs) = bar(&["pwsh", "cmd", "wsl", "ssh"]);
        bar.moved(&tabs, Point::new(632, 20));
        let pixels = draw(&mut bar, &tabs);
        let palette = Palette::default();
        // Above the tabs, the bar; the active tab, down to its bottom; the
        // tab under the pointer; and a plain one.
        assert_eq!(at(&pixels, 132, 2), pixel(BAR));
        assert_eq!(at(&pixels, 37, 31), pixel(palette.background));
        assert_eq!(at(&pixels, 622, 31), pixel(HOVERED_TAB));
        assert_eq!(at(&pixels, 282, 31), pixel(BAR));
        // A separator only between two plain tabs: the second and the
        // third.
        assert_eq!(at(&pixels, 404, 18), pixel(SEPARATOR));
        assert_eq!(at(&pixels, 220, 18), pixel(BAR));
        assert_eq!(at(&pixels, 588, 18), pixel(HOVERED_TAB));
        // Each title, in the colours of its tab.
        for (title, text, background) in [
            (
                Rect::new(44, 4, 192, 32),
                palette.foreground,
                palette.background,
            ),
            (Rect::new(228, 4, 376, 32), TEXT, BAR),
            (Rect::new(596, 4, 744, 32), HOVERED_TEXT, HOVERED_TAB),
        ] {
            assert!(text_in(&pixels, title, text, background), "{title:?}");
        }
        // The crosses, as steps, in the colour of the text of their tabs.
        for (x, y) in [(200, 14), (207, 14), (203, 17), (204, 17), (207, 21)] {
            assert_eq!(at(&pixels, x, y), pixel(palette.foreground));
        }
        assert_eq!(at(&pixels, 201, 14), pixel(palette.background));
        assert_eq!(at(&pixels, 384, 14), pixel(TEXT));
        assert_eq!(at(&pixels, 752, 14), pixel(HOVERED_TEXT));
        // The plus, with arms of 5 pixels around its middle, (789, 17).
        for (x, y) in [(784, 17), (794, 17), (789, 12), (789, 22), (789, 17)] {
            assert_eq!(at(&pixels, x, y), pixel(TEXT));
        }
        for (x, y) in [(788, 16), (795, 17), (789, 23)] {
            assert_eq!(at(&pixels, x, y), pixel(BAR));
        }
        // The chevron, from (812, 16) to (820, 20): two lines as steps,
        // which meet in the middle of its bottom.
        for (x, y) in [(812, 16), (819, 16), (815, 19), (816, 19)] {
            assert_eq!(at(&pixels, x, y), pixel(TEXT));
        }
        for (x, y) in [(813, 16), (815, 18), (815, 20)] {
            assert_eq!(at(&pixels, x, y), pixel(BAR));
        }
    }

    #[test]
    fn the_field_of_a_name_shows_its_selection_and_its_caret() {
        // Tabs of 184 pixels: the title of the active one goes from 44 to
        // 192, and its cells are in the middle of the height of the tab.
        let (mut bar, tabs) = bar(&["pwsh", "cmd", "wsl", "ssh"]);
        let cell = bar.cell();
        let (width, height) = (cell.width as i32, cell.height as i32);
        let top = 4 + (28 - height) / 2;
        let cells: Vec<CellChar> = text::cells("abc").collect();
        let field = View {
            cells: &cells,
            shown: Shown {
                caret: 3,
                selection: 0..2,
            },
            caret: Some(2),
        };
        let size = Size::new(1079, bar.height());
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
        bar.draw(
            &mut canvas,
            &tabs,
            &Palette::default(),
            Some((Edited::Tab(0), field)),
        );
        let palette = Palette::default();
        // The selected cells on the background of the selection of the
        // terminal, and the other one on the background of the tab, which is
        // above and below them too.
        let selected = Rect::new(44, top, 44 + 2 * width, top + height);
        assert!(text_in(
            &pixels,
            selected,
            palette.foreground,
            palette.selection
        ));
        let other = Rect::new(44 + 2 * width, top, 44 + 3 * width, top + height);
        assert!(text_in(
            &pixels,
            other,
            palette.foreground,
            palette.background
        ));
        assert_eq!(
            at(&pixels, 44, (top - 1) as usize),
            pixel(palette.background)
        );
        let below = (top + height) as usize;
        assert_eq!(at(&pixels, 44, below), pixel(palette.background));
        // The caret, two pixels wide, on the left side of the fourth cell, as
        // high as a cell.
        let caret = 44 + 3 * width;
        for y in [top, top + height - 1] {
            for x in [caret, caret + 1] {
                assert_eq!(
                    at(&pixels, x as usize, y as usize),
                    pixel(palette.foreground)
                );
            }
        }
        assert_eq!(
            at(&pixels, caret as usize, below),
            pixel(palette.background)
        );
        // And nothing of the title after it.
        for y in 4..32 {
            for x in caret + 2..192 {
                assert_eq!(
                    at(&pixels, x as usize, y as usize),
                    pixel(palette.background)
                );
            }
        }
    }

    #[test]
    fn the_field_of_a_tab_that_the_strip_cuts_starts_where_the_strip_does() {
        // Three tenths of a notch of the wheel scroll the tabs 30 pixels:
        // the title of the first one goes from 38 to 102, and the strip
        // shows it from 60, where the clicks of the field find its first
        // cell.
        let (mut bar, tabs) = many(10);
        bar.wheel(&tabs, -36, false);
        let title = tabs.tabs()[0].content();
        assert_eq!(bar.text_area(0, title), Rect::new(60, 4, 102, 32));
        let cell = bar.cell();
        let (width, height) = (cell.width as i32, cell.height as i32);
        let top = 4 + (28 - height) / 2;
        let cells: Vec<CellChar> = text::cells("abc").collect();
        let field = View {
            cells: &cells,
            shown: Shown {
                caret: 0,
                selection: 0..3,
            },
            caret: None,
        };
        let size = Size::new(1079, bar.height());
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
        bar.draw(
            &mut canvas,
            &tabs,
            &Palette::default(),
            Some((Edited::Tab(0), field)),
        );
        let palette = Palette::default();
        let selected = Rect::new(60, top, 60 + 3 * width, top + height);
        assert!(text_in(
            &pixels,
            selected,
            palette.foreground,
            palette.selection
        ));
    }

    #[test]
    fn the_button_of_the_explorer_opens_it_and_stays_lit_while_it_is_open() {
        // The button goes from (4, 4) to (32, 32), its highlight from (6, 6)
        // to (30, 30), and its folder from (12, 13) to (24, 23): the outline
        // of its body from 15 down, and of its tab on the left of 17 above.
        let (mut bar, tabs) = three();
        let button = Rect::new(4, 4, 32, 32);
        assert!(bar.moved(&tabs, Point::new(20, 20)));
        assert_eq!(damage(&mut bar), [button]);
        let pixels = draw(&mut bar, &tabs);
        // Its highlight, with its corners rounded to 4 pixels, on the bar.
        assert_eq!(at(&pixels, 10, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 6, 6), pixel(BAR));
        for (x, y) in [
            (12, 13),
            (14, 13),
            (16, 14),
            (12, 14),
            (12, 22),
            (23, 15),
            (23, 22),
            (20, 15),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(HOVERED_TEXT), "({x}, {y})");
        }
        for (x, y) in [(17, 13), (20, 14), (14, 14), (18, 18)] {
            assert_eq!(at(&pixels, x, y), pixel(BUTTON_HOVERED), "({x}, {y})");
        }
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(damage(&mut bar), [button]);
        assert_eq!(at(&draw(&mut bar, &tabs), 10, 6), pixel(BUTTON_PRESSED));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::Explorer));
        // Not when it goes up elsewhere.
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(100, 20));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // Lit while the panel is open, also without the pointer.
        bar.left(&tabs);
        damage(&mut bar);
        bar.set_explorer(true);
        assert_eq!(damage(&mut bar), [button]);
        bar.set_explorer(true);
        assert!(!bar.has_damage());
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 10, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 12, 13), pixel(HOVERED_TEXT));
        bar.set_explorer(false);
        assert_eq!(damage(&mut bar), [button]);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 10, 6), pixel(BAR));
        assert_eq!(at(&pixels, 12, 13), pixel(TEXT));
    }

    #[test]
    fn the_button_of_the_theme_switches_it_when_the_left_button_goes_up_on_it() {
        // The button goes from (877, 4) to (905, 32), its highlight from
        // (879, 6) to (903, 30), and its disc from (884, 11) to (898, 25).
        let (mut bar, tabs) = three();
        let button = Rect::new(877, 4, 905, 32);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 883, 6), pixel(BAR));
        assert_eq!(at(&pixels, 884, 17), pixel(TEXT));
        damage(&mut bar);
        assert!(bar.moved(&tabs, Point::new(892, 20)));
        assert_eq!(damage(&mut bar), [button]);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 883, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 879, 6), pixel(BAR));
        // Its left half is full, and the right one only has its ring.
        for (x, y) in [
            (884, 17),
            (887, 18),
            (890, 11),
            (890, 17),
            (890, 24),
            (891, 11),
            (891, 24),
            (897, 18),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(HOVERED_TEXT), "({x}, {y})");
        }
        for (x, y) in [(891, 13), (891, 18), (894, 17), (884, 11), (897, 24)] {
            assert_eq!(at(&pixels, x, y), pixel(BUTTON_HOVERED), "({x}, {y})");
        }
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(damage(&mut bar), [button]);
        assert_eq!(at(&draw(&mut bar, &tabs), 883, 6), pixel(BUTTON_PRESSED));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::SwitchMode));
        assert_eq!(damage(&mut bar), [button]);
        // Not when it goes up elsewhere, nor with another button.
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(924, 20));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.moved(&tabs, Point::new(892, 20));
        down(&mut bar, &tabs, Button::Right);
        assert_eq!(bar.up(&tabs, Button::Right), None);
    }

    #[test]
    fn the_half_disc_is_round_and_full_up_to_its_middle_at_any_scale() {
        for side in [14, 18, 21, 25, 28] {
            let size = Size {
                width: side,
                height: side,
            };
            let whole = Rect::new(0, 0, side as i32, side as i32);
            let side = side as usize;
            let mut pixels = vec![0; side * side];
            let mut canvas = Canvas::new(&mut pixels, size, side).unwrap();
            canvas.fill(whole, BAR);
            draw_half_disc(&mut canvas, whole, TEXT, BAR);
            let disc = |x: usize, y: usize| pixels[y * side + x];
            for y in 0..side {
                for x in 0..side {
                    let mirrored = disc(x, side - 1 - y);
                    assert_eq!(mirrored, disc(x, y), "({x}, {y}) of {side}");
                }
            }
            // Along its middle row: full up to the middle column, and then
            // empty up to the ring, which is thinner than an eighth.
            let row: Vec<u32> = (0..side).map(|x| disc(x, side / 2)).collect();
            let middle = side / 2;
            assert_eq!(row[..middle], vec![pixel(TEXT); middle], "{side}");
            let right = &row[side.div_ceil(2)..];
            let empty = right.iter().take_while(|&&ink| ink == pixel(BAR)).count();
            assert!(empty >= right.len() - side.div_ceil(8), "{side}: {row:?}");
            assert_eq!(row[side - 1], pixel(TEXT), "{side}");
            // Its corners are of the bar.
            for (x, y) in [(0, 0), (side - 1, 0), (0, side - 1), (side - 1, side - 1)] {
                assert_eq!(disc(x, y), pixel(BAR), "{side}");
            }
        }
    }

    #[test]
    fn the_button_of_the_settings_opens_them_and_stays_lit_while_they_are_open() {
        // The button goes from (909, 4) to (937, 32), its highlight from
        // (911, 6) to (935, 30), and its gear from (916, 11) to (930, 25).
        let (mut bar, tabs) = three();
        let button = Rect::new(909, 4, 937, 32);
        damage(&mut bar);
        assert!(bar.moved(&tabs, Point::new(924, 20)));
        assert_eq!(damage(&mut bar), [button]);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 915, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 911, 6), pixel(BAR));
        // Its straight teeth, up to its sides, one of the others, and its
        // ring.
        for (x, y) in [
            (922, 11),
            (923, 11),
            (922, 24),
            (916, 17),
            (929, 18),
            (918, 13),
            (923, 13),
            (918, 18),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(HOVERED_TEXT), "({x}, {y})");
        }
        // Its hole, between two teeth, and its corners.
        for (x, y) in [(922, 17), (923, 18), (920, 11), (916, 11), (929, 24)] {
            assert_eq!(at(&pixels, x, y), pixel(BUTTON_HOVERED), "({x}, {y})");
        }
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(damage(&mut bar), [button]);
        assert_eq!(at(&draw(&mut bar, &tabs), 915, 6), pixel(BUTTON_PRESSED));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::Settings));
        // Not when it goes up elsewhere, nor with another button.
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(100, 20));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.moved(&tabs, Point::new(924, 20));
        down(&mut bar, &tabs, Button::Right);
        assert_eq!(bar.up(&tabs, Button::Right), None);
        // Lit while the page is open, also without the pointer.
        bar.left(&tabs);
        damage(&mut bar);
        bar.set_settings(true);
        assert_eq!(damage(&mut bar), [button]);
        bar.set_settings(true);
        assert!(!bar.has_damage());
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 915, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 922, 11), pixel(HOVERED_TEXT));
        bar.set_settings(false);
        assert_eq!(damage(&mut bar), [button]);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 915, 6), pixel(BAR));
        assert_eq!(at(&pixels, 922, 11), pixel(TEXT));
    }

    #[test]
    fn the_gear_has_eight_teeth_and_is_the_same_from_each_side_at_any_scale() {
        for side in [14, 18, 21, 25, 28] {
            let size = Size {
                width: side,
                height: side,
            };
            let whole = Rect::new(0, 0, side as i32, side as i32);
            let side = side as usize;
            let mut pixels = vec![0; side * side];
            let mut canvas = Canvas::new(&mut pixels, size, side).unwrap();
            draw_gear(&mut canvas, whole, TEXT, BAR);
            let gear = |x: usize, y: usize| pixels[y * side + x];
            // What it does not cover stays as it was.
            assert_eq!(gear(0, 0), 0);
            for y in 0..side {
                for x in 0..side {
                    let turned = [gear(side - 1 - x, y), gear(x, side - 1 - y), gear(y, x)];
                    assert_eq!(turned, [gear(x, y); 3], "({x}, {y}) of {side}");
                }
            }
            // Around its centre, between its ring and its sides, each tooth
            // is a run of pixels with more of the gear than of the bar.
            let half = side as f64 / 2.0;
            let inked = |step: usize| {
                let angle = (step % 720) as f64 * std::f64::consts::TAU / 720.0;
                let place = |along: f64| (half + 0.86 * half * along) as usize;
                let (x, y) = (place(angle.cos()), place(angle.sin()));
                u32::from(gear(x, y) as u8) * 2 > u32::from(BAR.b) + u32::from(TEXT.b)
            };
            let teeth = (0..720).filter(|&step| !inked(step) && inked(step + 1));
            assert_eq!(teeth.count(), 8, "{side}");
        }
    }

    #[test]
    fn buttons_are_highlighted_under_the_pointer_and_while_pressed() {
        // The highlight of the close button of the second tab goes from
        // (490, 8) to (510, 28), the one of the button that opens a tab
        // from (762, 6) to (786, 30), and the one of the button that opens
        // the menu of the profiles from (790, 6) to (810, 30).
        let (mut bar, tabs) = three();
        bar.moved(&tabs, Point::new(492, 20));
        assert_eq!(at(&draw(&mut bar, &tabs), 490, 8), pixel(BUTTON_HOVERED));
        down(&mut bar, &tabs, Button::Left);
        assert_eq!(at(&draw(&mut bar, &tabs), 509, 27), pixel(BUTTON_PRESSED));
        // While it is pressed, no other button is highlighted.
        bar.moved(&tabs, Point::new(772, 10));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 490, 8), pixel(BAR));
        assert_eq!(at(&pixels, 766, 6), pixel(BAR));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // Then it is, with its corners rounded on the bar.
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 766, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 762, 6), pixel(BAR));
        // The pointer on the chevron gives it the colour of the hovered
        // text, (796, 16) being its first pixel.
        bar.moved(&tabs, Point::new(802, 10));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 766, 6), pixel(BAR));
        assert_eq!(at(&pixels, 789, 6), pixel(BAR));
        assert_eq!(at(&pixels, 794, 6), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 796, 16), pixel(HOVERED_TEXT));
        down(&mut bar, &tabs, Button::Left);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 805, 29), pixel(BUTTON_PRESSED));
        assert_eq!(at(&pixels, 796, 16), pixel(HOVERED_TEXT));
    }

    #[test]
    fn the_buttons_of_the_window_act_when_the_left_button_goes_up_on_them() {
        // Minimize from 941 to 987, maximize to 1033 and close to 1079, as
        // high as the bar: at the top row of the screen, and close at its
        // corner, while the window is maximized.
        let (mut bar, tabs) = three();
        for (at, action) in [
            (Point::new(956, 20), TabAction::Minimize),
            (Point::new(996, 0), TabAction::ToggleMaximize),
            (Point::new(1078, 0), TabAction::CloseWindow),
        ] {
            bar.moved(&tabs, at);
            assert_eq!(down(&mut bar, &tabs, Button::Left), None);
            assert!(bar.is_pressed());
            assert_eq!(bar.up(&tabs, Button::Left), Some(action));
            assert!(!bar.is_pressed());
        }
        // Moving away takes the click back, also onto another button.
        bar.moved(&tabs, Point::new(1056, 10));
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(996, 10));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // And coming back gives it again.
        bar.moved(&tabs, Point::new(1056, 10));
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(1056, 100));
        bar.moved(&tabs, Point::new(1066, 30));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::CloseWindow));
        // The other buttons of the mouse do nothing on them.
        for button in [Button::Middle, Button::Right] {
            assert_eq!(down(&mut bar, &tabs, button), None);
            assert!(!bar.is_pressed());
        }
    }

    #[test]
    fn the_pointer_and_the_press_draw_again_only_the_button_of_the_window() {
        let (mut bar, tabs) = three();
        let (minimize, maximize) = (Rect::new(941, 0, 987, 32), Rect::new(987, 0, 1033, 32));
        assert!(bar.moved(&tabs, Point::new(956, 20)));
        assert_eq!(damage(&mut bar), [minimize]);
        assert!(!bar.moved(&tabs, Point::new(966, 2)));
        assert_eq!(damage(&mut bar), []);
        bar.moved(&tabs, Point::new(996, 20));
        assert_eq!(damage(&mut bar), [minimize, maximize]);
        down(&mut bar, &tabs, Button::Left);
        assert_eq!(damage(&mut bar), [maximize]);
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::ToggleMaximize));
        assert_eq!(damage(&mut bar), [maximize]);
        bar.left(&tabs);
        assert_eq!(damage(&mut bar), [maximize]);
        // Once the window is maximized or restored, only its button; and in
        // practice, the band above the tabs changes with it.
        bar.set_frame(
            Frame {
                maximized: false,
                ..MAXIMIZED
            },
            &tabs,
        );
        assert_eq!(damage(&mut bar), [maximize]);
    }

    #[test]
    fn a_band_above_the_tabs_moves_them_down_but_not_the_buttons_of_the_window() {
        let (mut bar, tabs) = three();
        damage(&mut bar);
        let restored = Frame {
            band: 8,
            maximized: false,
            ..MAXIMIZED
        };
        bar.set_frame(restored, &tabs);
        assert_eq!(bar.height(), 40);
        assert_eq!(damage(&mut bar), [Rect::new(0, 0, 1079, 40)]);
        bar.set_frame(restored, &tabs);
        assert!(!bar.has_damage());
        // The band, which Windows uses to resize the window, is not a part
        // of the tabs.
        bar.moved(&tabs, Point::new(332, 5));
        assert!(!bar.has_damage());
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        bar.moved(&tabs, Point::new(332, 10));
        assert_eq!(damage(&mut bar), [Rect::new(276, 8, 517, 40)]);
        // The buttons of the window are as high as the whole bar.
        bar.moved(&tabs, Point::new(1056, 2));
        damage(&mut bar);
        down(&mut bar, &tabs, Button::Left);
        assert_eq!(damage(&mut bar), [Rect::new(1033, 0, 1079, 40)]);
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::CloseWindow));
        // Without the band again, the tabs keep their width.
        let width = bar.tab(1).width();
        bar.set_frame(MAXIMIZED, &tabs);
        assert_eq!(bar.height(), 32);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.tab(1).width(), width);
    }

    #[test]
    fn without_the_title_bar_of_meiga_the_room_of_the_buttons_stays_empty() {
        let (mut bar, tabs) = three();
        damage(&mut bar);
        let windows = Frame {
            buttons: false,
            ..MAXIMIZED
        };
        bar.set_frame(windows, &tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        bar.set_focused(true);
        bar.moved(&tabs, Point::new(1056, 10));
        assert!(!bar.has_damage());
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        let pixels = draw(&mut bar, &tabs);
        for (x, y) in [(961, 15), (1007, 11), (1051, 11), (1056, 10)] {
            assert_eq!(at(&pixels, x, y), pixel(BAR), "({x}, {y})");
        }
        // With it again, they are there, under the pointer.
        bar.set_frame(MAXIMIZED, &tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(bar.is_pressed());
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::CloseWindow));
    }

    #[test]
    fn the_buttons_of_the_window_have_the_glyphs_of_windows() {
        let (mut bar, tabs) = three();
        bar.set_focused(true);
        let pixels = draw(&mut bar, &tabs);
        // Minimize: a line across the middle of its square, from (959, 11)
        // to (969, 21).
        for x in 959..969 {
            assert_eq!(at(&pixels, x, 15), pixel(TEXT));
        }
        for (x, y) in [(958, 15), (969, 15), (963, 14), (963, 16)] {
            assert_eq!(at(&pixels, x, y), pixel(BAR), "({x}, {y})");
        }
        // Restore, while the window is maximized: the square in front, from
        // (1005, 13) to (1013, 21), and of the one behind, from (1007, 11) to
        // (1015, 19), what shows, their corners rounded to 2 pixels, as in
        // Windows 11.
        for (x, y) in [
            (1009, 13),
            (1005, 17),
            (1009, 20),
            (1012, 17),
            (1011, 11),
            (1014, 15),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(TEXT), "({x}, {y})");
        }
        for (x, y) in [(1006, 11), (1010, 12), (1008, 15), (1013, 15), (1014, 19)] {
            assert_eq!(at(&pixels, x, y), pixel(BAR), "({x}, {y})");
        }
        for (x, y) in [(1005, 13), (1014, 11)] {
            let corner = at(&pixels, x, y);
            assert!(corner != pixel(TEXT) && corner != pixel(BAR), "({x}, {y})");
        }
        // Close: a cross, as steps, from (1051, 11) to (1061, 21).
        for (x, y) in [
            (1051, 11),
            (1060, 11),
            (1055, 15),
            (1056, 15),
            (1051, 20),
            (1060, 20),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(TEXT), "({x}, {y})");
        }
        assert_eq!(at(&pixels, 1056, 11), pixel(BAR));

        // Maximize, once the window is restored, below the band: the sides
        // of its square, from (1005, 15) to (1015, 25), its corners rounded.
        let restored = Frame {
            band: 8,
            maximized: false,
            ..MAXIMIZED
        };
        bar.set_frame(restored, &tabs);
        let pixels = draw(&mut bar, &tabs);
        for (x, y) in [(1009, 15), (1005, 20), (1014, 20), (1009, 24)] {
            assert_eq!(at(&pixels, x, y), pixel(TEXT), "({x}, {y})");
        }
        for (x, y) in [(1007, 17), (1009, 20), (1012, 22), (1015, 20), (1009, 25)] {
            assert_eq!(at(&pixels, x, y), pixel(BAR), "({x}, {y})");
        }
        for (x, y) in [(1005, 15), (1014, 15), (1005, 24), (1014, 24)] {
            let corner = at(&pixels, x, y);
            assert!(corner != pixel(TEXT) && corner != pixel(BAR), "({x}, {y})");
        }
    }

    #[test]
    fn the_close_button_of_the_window_is_red_and_the_others_grey() {
        let (mut bar, tabs) = three();
        bar.set_focused(true);
        bar.moved(&tabs, Point::new(1056, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 1032, 0), pixel(BAR));
        assert_eq!(at(&pixels, 1033, 0), pixel(CLOSE_HOVERED));
        assert_eq!(at(&pixels, 1078, 31), pixel(CLOSE_HOVERED));
        assert_eq!(at(&pixels, 1051, 11), pixel(CLOSE_GLYPH));
        down(&mut bar, &tabs, Button::Left);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 1033, 0), pixel(CLOSE_PRESSED));
        assert_eq!(at(&pixels, 1051, 11), pixel(CLOSE_PRESSED_GLYPH));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::CloseWindow));

        bar.moved(&tabs, Point::new(956, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 941, 0), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 961, 15), pixel(HOVERED_TEXT));
        assert_eq!(at(&pixels, 1033, 0), pixel(BAR));
        assert_eq!(at(&pixels, 1051, 11), pixel(TEXT));
        down(&mut bar, &tabs, Button::Left);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 986, 31), pixel(BUTTON_PRESSED));
        assert_eq!(at(&pixels, 961, 15), pixel(HOVERED_TEXT));
        // While it is down, the pointer on another button highlights
        // nothing, and gives its glyph the colour of the hovered text.
        bar.moved(&tabs, Point::new(1056, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 941, 0), pixel(BAR));
        assert_eq!(at(&pixels, 961, 15), pixel(TEXT));
        assert_eq!(at(&pixels, 1033, 0), pixel(BAR));
        assert_eq!(at(&pixels, 1051, 11), pixel(HOVERED_TEXT));
    }

    #[test]
    fn without_the_focus_the_glyphs_of_the_buttons_of_the_window_are_dimmer() {
        let (mut bar, tabs) = three();
        let captions = Rect::new(941, 0, 1079, 32);
        let pixels = draw(&mut bar, &tabs);
        for (x, y) in [(961, 15), (1011, 11), (1051, 11)] {
            assert_eq!(at(&pixels, x, y), pixel(INACTIVE_GLYPH), "({x}, {y})");
        }
        // The pointer still highlights them.
        bar.moved(&tabs, Point::new(956, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 941, 0), pixel(BUTTON_HOVERED));
        assert_eq!(at(&pixels, 961, 15), pixel(HOVERED_TEXT));
        bar.left(&tabs);
        damage(&mut bar);
        // The focus draws the three again, once.
        bar.set_focused(true);
        assert_eq!(damage(&mut bar), [captions]);
        bar.set_focused(true);
        assert!(!bar.has_damage());
        assert_eq!(at(&draw(&mut bar, &tabs), 961, 15), pixel(TEXT));
        bar.set_focused(false);
        assert_eq!(damage(&mut bar), [captions]);
        assert_eq!(at(&draw(&mut bar, &tabs), 961, 15), pixel(INACTIVE_GLYPH));
    }

    // The tooltips (subphase 8.3, ADR 0054).

    /// The pause of the pointer: not the one of Windows by default, 400 ms,
    /// which the bar has until the window says its own.
    const PAUSE: Duration = Duration::from_millis(300);

    /// What the tooltip of the bar shows, if it shows something: its text,
    /// and the box.
    fn tip(bar: &TabBar) -> Option<(String, Rect)> {
        bar.tip
            .shown()
            .map(|(text, layout)| (text.to_owned(), layout.tip()))
    }

    /// The pointer goes to `at` at `now` and stays there for the pause.
    fn stay(bar: &mut TabBar, tabs: &model::Window<String>, at: Point, now: Instant) {
        bar.moved(tabs, at);
        assert_eq!(bar.tick(tabs, now), Some(now + PAUSE));
        assert_eq!(bar.tick(tabs, now + PAUSE), None);
    }

    #[test]
    fn the_buttons_say_what_they_do_once_the_pointer_stays_on_them() {
        let (mut bar, tabs) = three();
        bar.set_tip_delay(PAUSE);
        bar.set_shortcuts(&Shortcuts::default());
        let now = Instant::now();
        // On the button that opens a tab, from 760 to 788: a frame starts the
        // pause, and the bar comes back at its end.
        bar.moved(&tabs, Point::new(772, 10));
        damage(&mut bar);
        assert!(bar.wants_frame());
        assert_eq!(bar.tick(&tabs, now), Some(now + PAUSE));
        assert!(!bar.wants_frame());
        assert!(tip(&bar).is_none());
        assert_eq!(bar.tick(&tabs, now + PAUSE), None);
        // Below the bar, in the middle of the button.
        let text = "New tab (Ctrl+Shift+T)";
        let place = tooltip::Layout::new(22, 96, bar.cell(), Rect::new(760, 4, 788, 32), WHOLE);
        assert_eq!(tip(&bar), Some((text.to_owned(), place.tip())));
        assert!(bar.has_damage() && bar.wants_frame());
        assert_eq!(damage(&mut bar), [place.tip()]);
        // Each button of the bar and of the window, with its shortcut if it
        // has one; the window is maximized.
        let mut at = now + 2 * PAUSE;
        for (point, text) in [
            (Point::new(802, 10), "Profiles (Ctrl+Shift+Space)"),
            (Point::new(20, 20), "Explorer (Ctrl+Shift+E)"),
            (Point::new(892, 20), "Light theme (Ctrl+Shift+L)"),
            (Point::new(924, 20), "Settings (Ctrl+Comma)"),
            (Point::new(956, 20), "Minimize"),
            (Point::new(996, 0), "Restore down"),
            (Point::new(1078, 0), "Close"),
        ] {
            stay(&mut bar, &tabs, point, at);
            assert_eq!(tip(&bar).map(|(text, _)| text).as_deref(), Some(text));
            at += 2 * PAUSE;
        }
        // On a tab, its close button, or out of the buttons, none shows,
        // and nothing waits.
        for point in [
            Point::new(332, 20),
            Point::new(492, 20),
            Point::new(840, 10),
        ] {
            bar.moved(&tabs, point);
            assert!(tip(&bar).is_none());
            damage(&mut bar);
            assert!(!bar.wants_frame(), "{point:?}");
            assert_eq!(bar.tick(&tabs, at), None);
        }
        // Nor on the buttons that scroll the tabs.
        let (mut bar, tabs) = many(9);
        bar.moved(&tabs, Point::new(48, 10));
        damage(&mut bar);
        assert!(!bar.wants_frame());
    }

    #[test]
    fn a_tooltip_waits_for_the_pointer_to_stay_still_on_its_button() {
        let (mut bar, tabs) = three();
        bar.set_tip_delay(PAUSE);
        let now = Instant::now();
        bar.moved(&tabs, Point::new(772, 10));
        damage(&mut bar);
        assert_eq!(bar.tick(&tabs, now), Some(now + PAUSE));
        // A move on the button, before the pause ends, starts it again with
        // the next frame, as in Windows Terminal.
        bar.moved(&tabs, Point::new(774, 12));
        assert!(bar.wants_frame());
        let later = now + PAUSE / 2;
        assert_eq!(bar.tick(&tabs, later), Some(later + PAUSE));
        assert_eq!(bar.tick(&tabs, now + PAUSE), Some(later + PAUSE));
        assert!(!bar.shows_tip());
        // A move to where the pointer already is is not one.
        bar.moved(&tabs, Point::new(774, 12));
        assert!(!bar.wants_frame());
        assert_eq!(bar.tick(&tabs, later + PAUSE), None);
        assert!(bar.shows_tip());
        // Once the tooltip shows, a move on the button leaves it.
        damage(&mut bar);
        bar.moved(&tabs, Point::new(776, 14));
        assert!(tip(&bar).is_some());
        assert!(!bar.wants_frame());
    }

    #[test]
    fn a_tooltip_hides_when_a_button_goes_down_until_the_pointer_leaves() {
        let (mut bar, tabs) = three();
        bar.set_tip_delay(PAUSE);
        let now = Instant::now();
        stay(&mut bar, &tabs, Point::new(772, 10), now);
        // Without the shortcuts of meiga, the button only says what it does.
        let (text, place) = tip(&bar).unwrap();
        assert_eq!(text, "New tab");
        damage(&mut bar);
        down(&mut bar, &tabs, Button::Left);
        assert!(tip(&bar).is_none());
        assert!(damage(&mut bar).contains(&place));
        assert_eq!(bar.up(&tabs, Button::Left), Some(TabAction::New));
        // Nothing waits while the pointer stays on the button.
        bar.moved(&tabs, Point::new(780, 20));
        damage(&mut bar);
        assert!(!bar.wants_frame());
        assert_eq!(bar.tick(&tabs, now + 2 * PAUSE), None);
        // On another button, it waits again; and once the pointer leaves the
        // bar, the tooltip hides.
        stay(&mut bar, &tabs, Point::new(956, 20), now + 3 * PAUSE);
        let (_, place) = tip(&bar).unwrap();
        damage(&mut bar);
        bar.left(&tabs);
        assert!(tip(&bar).is_none());
        assert!(damage(&mut bar).contains(&place));
        // Back on the button that opens a tab, it shows again.
        stay(&mut bar, &tabs, Point::new(772, 10), now + 5 * PAUSE);
        assert!(tip(&bar).is_some());
    }

    #[test]
    fn a_tooltip_follows_what_its_button_does_and_where_it_is() {
        let (mut bar, tabs) = three();
        bar.set_tip_delay(PAUSE);
        let now = Instant::now();
        stay(&mut bar, &tabs, Point::new(996, 20), now);
        let (text, place) = tip(&bar).unwrap();
        assert_eq!(text, "Restore down");
        damage(&mut bar);
        // Once the window is restored, at once.
        bar.set_frame(
            Frame {
                maximized: false,
                ..MAXIMIZED
            },
            &tabs,
        );
        let (text, moved) = tip(&bar).unwrap();
        assert_eq!(text, "Maximize");
        // Inside the old one, which is drawn again.
        assert!(damage(&mut bar).iter().any(|area| area.contains(moved)));
        assert_eq!(moved.top, place.top);
        // And with other shortcuts.
        let chord = |text| Chord::parse(text).unwrap();
        let entries = [
            shortcut::Entry {
                chord: chord("ctrl+alt+n"),
                action: Some(Action::NewTab),
            },
            shortcut::Entry {
                chord: chord("ctrl+shift+t"),
                action: None,
            },
        ];
        stay(&mut bar, &tabs, Point::new(772, 20), now + 2 * PAUSE);
        bar.set_shortcuts(&Shortcuts::new(&entries));
        assert_eq!(tip(&bar).unwrap().0, "New tab (Ctrl+Alt+N)");
        // And with the other theme, where the button goes back from it.
        stay(&mut bar, &tabs, Point::new(892, 20), now + 4 * PAUSE);
        assert_eq!(tip(&bar).unwrap().0, "Light theme (Ctrl+Shift+L)");
        bar.set_ui(theme::DEFAULT_LIGHT.ui);
        assert_eq!(tip(&bar).unwrap().0, "Dark theme (Ctrl+Shift+L)");
        bar.set_ui(theme::DEFAULT.ui);
        stay(&mut bar, &tabs, Point::new(772, 20), now + 6 * PAUSE);
        // A band above the tabs moves the bar down, and the tooltip with it,
        // at once: the pointer is still on the button.
        let before = tip(&bar).unwrap().1;
        bar.set_frame(
            Frame {
                band: 8,
                maximized: false,
                ..MAXIMIZED
            },
            &tabs,
        );
        let after = tip(&bar).unwrap().1;
        assert_eq!(after, before.offset(Point::new(0, 8)));
        // It is drawn over what is below it, in the colours of the theme.
        let size = Size::new(1079, 200);
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
        bar.draw_tip(&mut canvas);
        let middle = (after.left + after.right) / 2;
        assert_eq!(
            at(&pixels, middle as usize, after.top as usize),
            pixel(theme::DEFAULT.ui.border)
        );
        assert_eq!(at(&pixels, after.left as usize, after.top as usize), 0);
    }

    // The groups (subphase 6.2, ADR 0045).

    /// Five tabs, the first one active: the second and the third in a blue
    /// group named "build", and the fifth in a red group without a name.
    fn groups() -> (TabBar, model::Window<String>, GroupId) {
        let (mut bar, mut tabs) = bar(&["pwsh", "cmd", "wsl", "ssh", "git"]);
        let build = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.add_to_group(id(&tabs, 2), build).unwrap();
        tabs.rename_group(build, "build").unwrap();
        tabs.recolor_group(build, GroupColor::Blue).unwrap();
        let other = tabs.new_group(id(&tabs, 4)).unwrap();
        tabs.recolor_group(other, GroupColor::Red).unwrap();
        bar.tabs_changed(&tabs);
        (bar, tabs, build)
    }

    #[test]
    fn the_name_of_a_group_is_edited_in_its_label_with_the_widest_room() {
        let (mut bar, tabs, build) = groups();
        let before = bar.layout().label(0).unwrap();
        // The chip of the label, from the band above the tabs, here none,
        // to the bottom of the bar, for its menu, and where its name goes,
        // all in the strip; none for a group that is not there.
        let column = bar.label_column(0);
        assert_eq!((column.left, column.right), (before.left, before.right));
        assert_eq!((column.top, column.bottom), (0, bar.height() as i32));
        assert_eq!(bar.label_text_area(0), bar.layout().label_text(0).unwrap());
        assert_eq!(bar.label_column(2), Rect::EMPTY);
        assert_eq!(bar.label_text_area(2), Rect::EMPTY);
        // While its name is edited, the label has 120 pixels for it, and the
        // whole bar is drawn again; the same group again changes nothing.
        damage(&mut bar);
        bar.set_editing(&tabs, Some(build));
        assert_eq!(damage(&mut bar), [bar.layout().bar()]);
        let text = bar.label_text_area(0);
        assert_eq!(text.width(), 120);
        assert_eq!(bar.layout().label(0).unwrap().width(), 132);
        bar.set_editing(&tabs, Some(build));
        assert!(!bar.has_damage());
        // The field, in dark text on the blue, its selection darker, and its
        // caret, two pixels wide, as high as a cell; and nothing of the name
        // after it.
        let cell = bar.cell();
        let (width, height) = (cell.width as i32, cell.height as i32);
        let chip = bar.layout().label(0).unwrap();
        let top = chip.top + (chip.height() as i32 - height) / 2;
        let cells: Vec<CellChar> = text::cells("web").collect();
        let field = View {
            cells: &cells,
            shown: Shown {
                caret: 3,
                selection: 0..1,
            },
            caret: Some(2),
        };
        let size = Size::new(1079, bar.height());
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
        bar.draw(
            &mut canvas,
            &tabs,
            &Palette::default(),
            Some((Edited::Label(0), field)),
        );
        let blue = group_color(GroupColor::Blue);
        let selected = Rect::new(text.left, top, text.left + width, top + height);
        let selection = blue.mix(GROUP_TEXT, LABEL_SELECTION);
        assert!(text_in(&pixels, selected, GROUP_TEXT, selection));
        let other = Rect::new(text.left + width, top, text.left + 3 * width, top + height);
        assert!(text_in(&pixels, other, GROUP_TEXT, blue));
        let caret = text.left + 3 * width;
        for y in [top, top + height - 1] {
            for x in [caret, caret + 1] {
                assert_eq!(at(&pixels, x as usize, y as usize), pixel(GROUP_TEXT));
            }
        }
        for y in top..top + height {
            for x in caret + 2..text.right {
                assert_eq!(at(&pixels, x as usize, y as usize), pixel(blue));
            }
        }
        // The field changed: only the label is drawn again.
        damage(&mut bar);
        bar.group_label_changed(0);
        assert_eq!(damage(&mut bar), [bar.layout().label_area(0).unwrap()]);
        // Done: the label gets the width of its name again.
        bar.set_editing(&tabs, None);
        assert_eq!(bar.layout().label(0).unwrap(), before);
        assert_eq!(damage(&mut bar), [bar.layout().bar()]);
    }

    #[test]
    fn a_button_that_ends_the_editing_of_a_name_on_the_bar_acts_on_what_was_under_the_pointer() {
        let (mut bar, mut tabs, build) = groups();
        bar.set_editing(&tabs, Some(build));
        let wide = bar.layout().label(0).unwrap();
        // The pointer on the close button of the first tab of the group,
        // where the label with the field puts it.
        let cmd = id(&tabs, 1);
        let close = bar.layout().close(1).unwrap();
        let on_close = Point::new(close.left + 12, close.top + 12);
        bar.moved(&tabs, on_close);
        assert_eq!(bar.hover, Some(Target::Close(cmd)));
        damage(&mut bar);
        // The left button goes down there: the label keeps its room, and only
        // it is drawn again, without the field; so it stays once the group
        // has its name, and before a frame.
        bar.keep_label(&tabs);
        assert_eq!(damage(&mut bar), [bar.layout().label_area(0).unwrap()]);
        tabs.rename_group(build, "web").unwrap();
        bar.set_editing(&tabs, None);
        bar.settle(&tabs);
        assert!(!bar.has_damage());
        assert_eq!(bar.layout().label(0), Some(wide));
        // The button acts on what was under the pointer: the tab closes, and
        // the next one takes its place, with its close button under the
        // pointer. The label keeps its room, also when the groups change.
        bar.moved(&tabs, on_close);
        close_with_mouse(&mut bar, &mut tabs, 1);
        assert_eq!(bar.hover, Some(Target::Close(id(&tabs, 1))));
        assert_eq!(bar.layout().label(0), Some(wide));
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout().label(0).unwrap().width(), wide.width());
        // Once the pointer leaves the bar, the label gets the width of its
        // name, and the whole bar is drawn again.
        damage(&mut bar);
        bar.left(&tabs);
        let cell = bar.cell().width;
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 3 * cell);
        assert_eq!(damage(&mut bar), [bar.layout().bar()]);
        // Without a name edited, a button on the bar keeps nothing: on the
        // empty bar, nothing is drawn again, and the pointer leaves it with
        // nothing to draw.
        bar.moved(&tabs, Point::new(840, 20));
        assert_eq!(bar.hover, None);
        bar.keep_label(&tabs);
        assert!(!bar.has_damage());
        bar.left(&tabs);
        assert!(!bar.has_damage());
    }

    #[test]
    fn a_label_that_keeps_the_room_of_its_name_keeps_it_while_a_tab_is_dragged() {
        // The name of "build" is edited, and the left button goes down on the
        // first tab: the label keeps its room, also while the tab is dragged
        // and the pointer leaves the window, which Windows says while meiga
        // holds the mouse. Once the tab is put back, and the pointer leaves
        // the bar, the label gets the width of its name.
        let (mut bar, mut tabs, build) = groups();
        bar.set_editing(&tabs, Some(build));
        let wide = bar.layout().label(0).unwrap();
        bar.moved(&tabs, Point::new(100, 20));
        bar.keep_label(&tabs);
        tabs.rename_group(build, "web").unwrap();
        bar.set_editing(&tabs, None);
        bar.settle(&tabs);
        assert_eq!(bar.layout().label(0), Some(wide));
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(300, 20));
        assert!(bar.is_dragging());
        bar.left(&tabs);
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().label(0).unwrap().width(), wide.width());
        assert!(bar.cancel_drag(&tabs));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(bar.layout().label(0).unwrap().width(), wide.width());
        bar.left(&tabs);
        let cell = bar.cell().width;
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 3 * cell);
    }

    #[test]
    fn the_strip_scrolls_to_a_label_for_its_menu_or_its_name() {
        let (mut bar, mut tabs) = many(10);
        tabs.new_group(id(&tabs, 9)).unwrap();
        bar.groups_changed(&tabs);
        damage(&mut bar);
        assert_eq!(bar.layout().scroll(), 0);
        bar.scroll_to_label(&tabs, 0);
        assert!(bar.layout().scroll() > 0);
        assert!(
            bar.layout()
                .strip()
                .contains(bar.layout().label(0).unwrap())
        );
        assert_eq!(damage(&mut bar), [bar.layout().bar()]);
        // In view already: nothing changes.
        bar.scroll_to_label(&tabs, 0);
        assert!(!bar.has_damage());
    }

    /// The pixel `inset` pixels inside the left side of `rect`, halfway
    /// down.
    fn left_middle(rect: Rect, inset: i32) -> (usize, usize) {
        (
            (rect.left + inset) as usize,
            (rect.top + rect.height() as i32 / 2) as usize,
        )
    }

    #[test]
    fn a_group_has_a_label_of_its_colour_before_its_tabs_and_a_line_below_them() {
        let (mut bar, tabs, _) = groups();
        let pixels = draw(&mut bar, &tabs);
        let (blue, red) = (group_color(GroupColor::Blue), group_color(GroupColor::Red));
        let cell = bar.cell().width;
        let layout = bar.layout();
        // The label of "build": a chip of blue with round corners, where the
        // corner keeps the bar and the edge mixes both, and its name in dark
        // text.
        let chip = layout.label(0).unwrap();
        assert_eq!(chip.height(), 20);
        let (x, y) = left_middle(chip, 1);
        assert_eq!(at(&pixels, x, y), pixel(blue));
        let (left, top) = (chip.left as usize, chip.top as usize);
        assert_eq!(at(&pixels, left, top), pixel(BAR));
        let edge = at(&pixels, left + 3, top);
        assert!(edge != pixel(BAR) && edge != pixel(blue));
        assert_eq!(at(&pixels, left + 6, top), pixel(blue));
        let text = layout.label_text(0).unwrap();
        assert_eq!(text.width(), 5 * cell);
        assert!(text_in(&pixels, text, GROUP_TEXT, blue));
        // The group without a name: a square of red.
        let square = layout.label(1).unwrap();
        assert_eq!((square.width(), square.height()), (20, 20));
        let (x, y) = left_middle(square, 10);
        assert_eq!(at(&pixels, x, y), pixel(red));
        // The lines, 2 high and 1 above the bottom, below the label and the
        // tabs of their groups.
        let middle = |index: usize| (layout.tab(index).left + 50) as usize;
        for y in [29, 30] {
            assert_eq!(at(&pixels, left, y), pixel(blue));
            assert_eq!(at(&pixels, middle(1), y), pixel(blue));
            assert_eq!(
                at(&pixels, layout.tab(2).right as usize - 1, y),
                pixel(blue)
            );
            assert_eq!(at(&pixels, middle(3), y), pixel(BAR));
            assert_eq!(at(&pixels, middle(4), y), pixel(red));
        }
        assert_eq!(at(&pixels, left - 1, 30), pixel(BAR));
        assert_eq!(at(&pixels, middle(1), 31), pixel(BAR));
        assert_eq!(at(&pixels, middle(1), 28), pixel(BAR));
        // No separator after a label, and one between two plain tabs of a
        // group.
        assert_eq!(at(&pixels, layout.tab(1).left as usize, 18), pixel(BAR));
        assert_eq!(
            at(&pixels, layout.tab(2).left as usize, 18),
            pixel(SEPARATOR)
        );
        // The active tab, outside the groups, has no stroke.
        assert_eq!(at(&pixels, 36, 18), pixel(Palette::default().background));
        // The name, in the font of the titles, from the left of its room, in
        // the middle of the chip.
        assert!(shows(&mut bar, &pixels, text, blue, |bar, canvas| {
            write(bar, canvas, "build", (text, chip), GROUP_TEXT, blue);
        }));
    }

    #[test]
    fn the_active_tab_of_a_group_covers_its_line_with_a_stroke_of_its_colour() {
        let (mut bar, mut tabs, _) = groups();
        assert!(tabs.activate(id(&tabs, 2)).unwrap().is_some());
        bar.shown();
        bar.settle(&tabs);
        let pixels = draw(&mut bar, &tabs);
        let blue = group_color(GroupColor::Blue);
        let background = Palette::default().background;
        let tab = bar.layout().tab(2);
        let (left, right) = (tab.left as usize, tab.right as usize);
        // Its top and its sides, 2 pixels, down to the bottom of the bar,
        // round on its top corners, of 6 pixels, which leave the bar.
        for (x, y) in [
            (left + 6, 4),
            (left + 1, 20),
            (right - 1, 31),
            (right - 2, 10),
            (left + 60, 4),
            (left + 60, 5),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(blue), "at ({x}, {y})");
        }
        assert_eq!(at(&pixels, left, 4), pixel(BAR));
        assert_eq!(at(&pixels, right - 1, 4), pixel(BAR));
        // Inside, the colours of the terminal, also where the line goes on
        // its sides.
        for (x, y) in [
            (left + 2, 20),
            (left + 60, 6),
            (left + 60, 30),
            (right - 3, 29),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(background), "at ({x}, {y})");
        }
        assert_eq!(at(&pixels, left - 1, 30), pixel(blue));
    }

    #[test]
    fn a_dragged_tab_that_is_shown_keeps_the_stroke_of_its_group() {
        // The third tab, the one that is shown, in "build", dragged 20 pixels
        // to the left, over the second one: drawn last, with the stroke of
        // its group on its top and its sides.
        let (mut bar, mut tabs, _) = groups();
        assert!(tabs.activate(id(&tabs, 2)).unwrap().is_some());
        bar.shown();
        bar.settle(&tabs);
        let before = bar.layout().tab(2);
        let point = Point::new(before.left + 40, 20);
        press(&mut bar, &tabs, point);
        bar.moved(&tabs, Point::new(point.x - 20, 20));
        let tab = bar.layout().tab(2);
        assert_eq!(tab.left, before.left - 20);
        let pixels = draw(&mut bar, &tabs);
        let blue = group_color(GroupColor::Blue);
        let (left, right) = (tab.left as usize, tab.right as usize);
        for (x, y) in [
            (left + 6, 4),
            (left + 1, 20),
            (right - 1, 31),
            (right - 2, 10),
        ] {
            assert_eq!(at(&pixels, x, y), pixel(blue), "at ({x}, {y})");
        }
    }

    #[test]
    fn a_collapsed_group_shows_its_label_and_with_the_active_tab_that_tab_and_a_counter() {
        let (mut bar, mut tabs, build) = groups();
        tabs.collapse_group(build).unwrap();
        bar.groups_changed(&tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert!(!bar.layout().shows(1) && !bar.layout().shows(2));
        assert_eq!(bar.layout().line(0), None);
        assert_eq!(bar.layout().counter(0), None);
        // A tab that the label hides becomes active, as when the active one
        // closes: the next frame takes the row again, with that tab and the
        // counter of the other one.
        assert!(tabs.activate(id(&tabs, 1)).unwrap().is_some());
        bar.shown();
        bar.settle(&tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        let pixels = draw(&mut bar, &tabs);
        let cell = bar.cell().width;
        let layout = bar.layout();
        assert!(layout.shows(1) && !layout.shows(2));
        let blue = group_color(GroupColor::Blue);
        let counter = layout.counter(0).unwrap();
        let fill = BAR.mix(blue, COUNTER);
        let (x, y) = left_middle(counter, 1);
        assert_eq!(at(&pixels, x, y), pixel(fill));
        let text = layout.counter_text(0).unwrap();
        assert_eq!(text.width(), 2 * cell);
        assert!(text_in(&pixels, text, blue, fill));
        // The line goes below the label and the counter, and on the sides of
        // the active tab.
        assert_eq!(layout.line(0).map(|line| line.right), Some(counter.right));
        assert_eq!(at(&pixels, counter.left as usize + 3, 30), pixel(blue));
        // With the same row, nothing changes.
        bar.settle(&tabs);
        assert!(damage(&mut bar).is_empty());
        // "+1", in the colour of the group, in the middle of the counter.
        assert!(shows(&mut bar, &pixels, text, fill, |bar, canvas| {
            write(bar, canvas, "+1", (text, counter), blue, fill);
        }));
        // A group whose only tab is the active one hides nothing: it has no
        // counter, and its line goes below its label and that tab.
        let red = tabs.groups()[1].id();
        assert!(tabs.activate(id(&tabs, 4)).unwrap().is_some());
        tabs.collapse_group(red).unwrap();
        bar.groups_changed(&tabs);
        let layout = bar.layout();
        assert!(layout.shows(4));
        assert_eq!(layout.counter(1), None);
        assert_eq!(
            layout.line(1).map(|line| line.right),
            Some(layout.tab(4).right)
        );
    }

    #[test]
    fn the_label_of_a_collapsed_group_shows_the_first_indicator_of_its_hidden_tabs() {
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", Some(Indicator::Activity)));
        tabs.open(Marked("wsl", Some(Indicator::Bell)));
        tabs.open(Marked("ssh", None));
        let group = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.add_to_group(id(&tabs, 2), group).unwrap();
        tabs.rename_group(group, "ab").unwrap();
        tabs.collapse_group(group).unwrap();
        let mut bar = bar_of(&tabs);
        bar.tabs_changed(&tabs);
        let cell = bar.cell().width;
        // The bell, before the activity: its two cells, a blank one and the
        // name, in the colour of the text.
        let text = bar.layout().label_text(0).unwrap();
        assert_eq!(text.width(), 5 * cell);
        let pixels = draw(&mut bar, &tabs);
        let blue = group_color(GroupColor::Blue);
        let bell = Rect {
            right: text.left + 2 * cell as i32,
            ..text
        };
        assert!(text_in(&pixels, bell, GROUP_TEXT, blue));
        // Without the bell, the activity: the change of the hidden tab draws
        // nothing by itself, and the label is narrower from the next frame
        // on, which draws the whole bar again.
        let wsl = id(&tabs, 2);
        tabs.get_mut(wsl).unwrap().1 = None;
        damage(&mut bar);
        bar.label_changed(2, false);
        assert!(damage(&mut bar).is_empty());
        bar.settle(&tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 4 * cell);
        // A new title of a hidden tab draws nothing, not even in the next
        // frame: the label does not show it.
        tabs.get_mut(wsl).unwrap().0 = "top";
        bar.label_changed(2, false);
        bar.settle(&tabs);
        assert!(damage(&mut bar).is_empty());
        // The end of a program goes first, in the colour of the text too:
        // its red would not show on the red of a group. The label keeps its
        // width, and only the label is drawn again.
        tabs.get_mut(id(&tabs, 1)).unwrap().1 = Some(Indicator::Ended);
        tabs.get_mut(wsl).unwrap().1 = Some(Indicator::Bell);
        bar.label_changed(1, false);
        bar.settle(&tabs);
        let label = bar.layout().label_area(0).unwrap();
        assert_eq!(damage(&mut bar), [label]);
        let pixels = draw(&mut bar, &tabs);
        let text = bar.layout().label_text(0).unwrap();
        assert_eq!(text.width(), 4 * cell);
        let cross = Rect {
            right: text.left + cell as i32,
            ..text
        };
        assert!(text_in(&pixels, cross, GROUP_TEXT, blue));
        assert!(!pixels.contains(&pixel(ENDED)));
        // Expanded, the label shows only the name: the tabs show their own.
        tabs.expand_group(group).unwrap();
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 2 * cell);
        // Without a name, only the indicator, in its own cells, in the middle
        // of the chip: the cross of the end, in a square as wide as a cell,
        // even if the chip leaves it more room...
        tabs.rename_group(group, "").unwrap();
        tabs.collapse_group(group).unwrap();
        bar.groups_changed(&tabs);
        let pixels = draw(&mut bar, &tabs);
        let (chip, text) = (
            bar.layout().label(0).unwrap(),
            bar.layout().label_text(0).unwrap(),
        );
        let square = Rect {
            right: text.left + cell as i32,
            ..text
        };
        assert!(shows(&mut bar, &pixels, text, blue, |bar, canvas| {
            let top = middle(bar, chip);
            bar.draw_indicator(canvas, Indicator::Ended, square, top, GROUP_TEXT, blue);
        }));
        // ...and then the bell, in its two cells.
        tabs.get_mut(id(&tabs, 1)).unwrap().1 = None;
        bar.label_changed(1, false);
        bar.settle(&tabs);
        let pixels = draw(&mut bar, &tabs);
        let (chip, text) = (
            bar.layout().label(0).unwrap(),
            bar.layout().label_text(0).unwrap(),
        );
        assert_eq!(text.width(), 2 * cell);
        assert!(shows(&mut bar, &pixels, text, blue, |bar, canvas| {
            let top = middle(bar, chip);
            bar.draw_indicator(canvas, Indicator::Bell, text, top, GROUP_TEXT, blue);
        }));
        // A name of a character of no width is none: the same label.
        tabs.rename_group(group, "\u{200B}").unwrap();
        bar.settle(&tabs);
        assert_eq!(draw(&mut bar, &tabs), pixels);
        // The indicator of the active tab, next to the label, is its own:
        // the label shows the first one of the tabs that it hides.
        tabs.get_mut(id(&tabs, 1)).unwrap().1 = Some(Indicator::Ended);
        assert!(tabs.activate(id(&tabs, 1)).unwrap().is_some());
        bar.shown();
        bar.settle(&tabs);
        assert!(bar.layout().shows(1));
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 2 * cell);
    }

    /// Draws the bar with `text` in a field in the place of the name of its
    /// first group, its first character selected, and returns its pixels,
    /// and where the field starts.
    fn draw_edited(
        bar: &mut TabBar,
        tabs: &model::Window<String>,
        text: &str,
    ) -> (Vec<u32>, Point) {
        let (chip, area) = (bar.layout().label(0).unwrap(), bar.label_text_area(0));
        let at = Point::new(area.left, middle(bar, chip));
        let cells: Vec<CellChar> = text::cells(text).collect();
        let field = View {
            cells: &cells,
            shown: Shown {
                caret: cells.len(),
                selection: 0..1,
            },
            caret: None,
        };
        let size = Size::new(1079, bar.height());
        let mut pixels = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
        let editing = Some((Edited::Label(0), field));
        bar.draw(&mut canvas, tabs, &Palette::default(), editing);
        (pixels, at)
    }

    #[test]
    fn the_name_of_a_group_reads_well_on_each_colour_of_the_dark_and_the_light_themes() {
        let (mut bar, mut tabs, build) = groups();
        let (chip, text) = (
            bar.layout().label(0).unwrap(),
            bar.layout().label_text(0).unwrap(),
        );
        let (x, y) = left_middle(chip, 1);
        let on_label = Point::new(x as i32, y as i32);
        for (ui, dark_text) in [
            (theme::DEFAULT.ui, &GroupColor::ALL[..]),
            // In white, but on the two lightest colours.
            (
                theme::CLAREIRA.ui,
                &[GroupColor::Orange, GroupColor::Yellow],
            ),
        ] {
            bar.set_ui(ui);
            for color in GroupColor::ALL {
                tabs.recolor_group(build, color).unwrap();
                let fill = ui.group(color);
                // The pointer takes the label further from its text.
                let (ink, hovered) = if dark_text.contains(&color) {
                    (GROUP_TEXT, fill.mix(Rgb::WHITE, LABEL_HOVERED))
                } else {
                    (Rgb::WHITE, fill.mix(Rgb::BLACK, LABEL_HOVERED))
                };
                assert!(
                    ink.reads_on(fill) && ink.reads_on(hovered),
                    "{color:?} in {:?}",
                    ui.scheme
                );
                bar.left(&tabs);
                let pixels = draw(&mut bar, &tabs);
                assert_eq!(at(&pixels, x, y), pixel(fill));
                assert!(shows(&mut bar, &pixels, text, fill, |bar, canvas| {
                    write(bar, canvas, "build", (text, chip), ink, fill);
                }));
                bar.moved(&tabs, on_label);
                let pixels = draw(&mut bar, &tabs);
                assert_eq!(at(&pixels, x, y), pixel(hovered));
                assert!(text_in(&pixels, text, ink, hovered));
                bar.left(&tabs);
                // While it is edited, in the same colour, also its selected
                // part, which is darker.
                let (pixels, from) = draw_edited(&mut bar, &tabs, "web");
                let (width, height) = (bar.cell().width as i32, bar.cell().height as i32);
                let cells = |start: i32, end: i32| {
                    let left = from.x + start * width;
                    Rect::new(left, from.y, from.x + end * width, from.y + height)
                };
                let selection = fill.mix(GROUP_TEXT, LABEL_SELECTION);
                assert!(text_in(&pixels, cells(0, 1), ink, selection));
                assert!(text_in(&pixels, cells(1, 3), ink, fill));
            }
        }
    }

    #[test]
    fn the_indicator_in_a_label_has_the_colour_of_its_name() {
        // In the light theme, the red cross and the bell would not show on
        // some colours either: they are white on the blue, and dark on the
        // yellow.
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", Some(Indicator::Ended)));
        let group = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.rename_group(group, "ab").unwrap();
        tabs.collapse_group(group).unwrap();
        let mut bar = bar_of(&tabs);
        bar.tabs_changed(&tabs);
        let ui = theme::CLAREIRA.ui;
        bar.set_ui(ui);
        let cell = bar.cell().width as i32;
        for (color, ink) in [
            (GroupColor::Blue, Rgb::WHITE),
            (GroupColor::Yellow, GROUP_TEXT),
        ] {
            tabs.recolor_group(group, color).unwrap();
            for (indicator, cells) in [
                (Indicator::Ended, 1),
                (Indicator::Bell, 2),
                (Indicator::Working, 2),
            ] {
                tabs.get_mut(id(&tabs, 1)).unwrap().1 = Some(indicator);
                bar.label_changed(1, false);
                bar.settle(&tabs);
                let text = bar.layout().label_text(0).unwrap();
                let slot = Rect {
                    right: text.left + cells * cell,
                    ..text
                };
                let pixels = draw(&mut bar, &tabs);
                assert!(text_in(&pixels, slot, ink, ui.group(color)));
            }
        }
    }

    #[test]
    fn the_ring_of_the_label_of_a_collapsed_group_turns_while_its_tabs_work() {
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", Some(Indicator::Working)));
        let group = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.rename_group(group, "ab").unwrap();
        tabs.recolor_group(group, GroupColor::Blue).unwrap();
        tabs.collapse_group(group).unwrap();
        let mut bar = bar_of(&tabs);
        bar.tabs_changed(&tabs);
        damage(&mut bar);
        let text = bar.layout().label_text(0).unwrap();
        let slot = Rect {
            right: text.left + 2 * bar.cell().width as i32,
            ..text
        };
        let start = Instant::now();
        let at = |step: u32| start + STEP * step;
        assert_eq!(bar.spin(&tabs, start), Some(at(1)));
        assert_eq!(bar.spin(&tabs, at(1)), Some(at(2)));
        assert_eq!(damage(&mut bar), [slot]);
        let pixels = draw(&mut bar, &tabs);
        let blue = theme::DEFAULT.ui.group(GroupColor::Blue);
        assert!(shows(&mut bar, &pixels, slot, blue, |_, canvas| {
            draw_ring(canvas, square_in(slot), 1, GROUP_TEXT, blue);
        }));
        // The field where its name is edited goes in its place.
        bar.set_editing(&tabs, Some(group));
        damage(&mut bar);
        assert_eq!(bar.spin(&tabs, at(2)), None);
        assert!(!bar.has_damage());
        bar.set_editing(&tabs, None);
        assert!(bar.spin(&tabs, at(3)).is_some());
        // Expanded, the tab shows its own.
        tabs.expand_group(group).unwrap();
        bar.groups_changed(&tabs);
        bar.spin(&tabs, at(4));
        damage(&mut bar);
        bar.spin(&tabs, at(5));
        let left = bar.layout().title(1).left;
        let slot = Rect::new(left, 4, left + 2 * bar.cell().width as i32, 32);
        assert_eq!(damage(&mut bar), [slot]);
    }

    #[test]
    fn the_counter_reads_well_on_each_colour_of_the_dark_and_the_light_themes() {
        let (mut bar, mut tabs, build) = groups();
        tabs.collapse_group(build).unwrap();
        assert!(tabs.activate(id(&tabs, 1)).unwrap().is_some());
        bar.groups_changed(&tabs);
        let (counter, text) = (
            bar.layout().counter(0).unwrap(),
            bar.layout().counter_text(0).unwrap(),
        );
        let (x, y) = left_middle(counter, 1);
        let on_counter = Point::new(x as i32, y as i32);
        // In the colour of the group where it reads well: all of them in the
        // dark theme, and half of them with the pointer on it, which makes
        // it lighter. Where it does not, as in the light theme, in another
        // one of its hue.
        let mut same = Vec::new();
        for ui in [theme::DEFAULT.ui, theme::CLAREIRA.ui] {
            bar.set_ui(ui);
            for (amount, hovered) in [(COUNTER, false), (COUNTER_HOVERED, true)] {
                bar.left(&tabs);
                if hovered {
                    bar.moved(&tabs, on_counter);
                }
                let mut kept = 0;
                for color in GroupColor::ALL {
                    tabs.recolor_group(build, color).unwrap();
                    let color = ui.group(color);
                    let fill = ui.bar.mix(color, amount);
                    let ink = color.readable_on(fill);
                    kept += usize::from(ink == color);
                    let pixels = draw(&mut bar, &tabs);
                    assert_eq!(at(&pixels, x, y), pixel(fill));
                    assert!(shows(&mut bar, &pixels, text, fill, |bar, canvas| {
                        write(bar, canvas, "+1", (text, counter), ink, fill);
                    }));
                }
                same.push(kept);
            }
        }
        assert_eq!(same, [8, 4, 0, 0]);
    }

    #[test]
    fn a_click_on_a_label_collapses_or_expands_its_group_when_the_button_goes_up() {
        let (mut bar, tabs, build) = groups();
        damage(&mut bar);
        let chip = bar.layout().label(0).unwrap();
        let area = bar.layout().label_area(0).unwrap();
        let (x, y) = left_middle(chip, 3);
        let on_label = Point::new(x as i32, y as i32);
        bar.moved(&tabs, on_label);
        // Only the label is drawn again, lighter.
        assert_eq!(damage(&mut bar), [area]);
        let pixels = draw(&mut bar, &tabs);
        let blue = group_color(GroupColor::Blue);
        assert_eq!(
            at(&pixels, x, y),
            pixel(blue.mix(Rgb::WHITE, LABEL_HOVERED))
        );
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(bar.is_pressed());
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ToggleGroup(build))
        );
        // Within the threshold, but off the label, from its margin to the tab
        // before it, the button that goes up does nothing (subphase 6.5).
        bar.moved(&tabs, Point::new(area.left + 1, on_label.y));
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        bar.moved(&tabs, Point::new(area.left - 2, on_label.y));
        assert!(!bar.is_dragging());
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 0))));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.moved(&tabs, on_label);
        // Past the threshold, the press drags the group instead: back on its
        // place, the button goes up on the label, and nothing moves, nor
        // collapses (subphase 6.5).
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        let ssh = bar.layout().tab(3);
        bar.moved(&tabs, Point::new(ssh.left + 20, 20));
        assert!(bar.is_dragging());
        bar.moved(&tabs, on_label);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(bar.layout().tab(3), ssh);
        // The middle button does nothing on it; the right one opens the menu
        // of the group where it goes up, on the label, and draws nothing
        // (subphase 6.3).
        bar.moved(&tabs, on_label);
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        assert!(!bar.is_pressed());
        damage(&mut bar);
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert!(bar.is_pressed());
        assert!(!bar.has_damage());
        let up = Point::new(on_label.x + 2, on_label.y);
        bar.moved(&tabs, up);
        assert_eq!(
            bar.up(&tabs, Button::Right),
            Some(TabAction::GroupMenu(build, up))
        );
        assert!(!bar.is_pressed());
        // Away from the label, nothing; nor when another button goes up.
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.moved(&tabs, Point::new(ssh.left + 20, 20));
        assert_eq!(bar.up(&tabs, Button::Right), None);
    }

    #[test]
    fn a_row_that_changes_while_the_tabs_keep_their_width_keeps_it_too() {
        // Six tabs of 122 pixels: the third one closes with the mouse, and
        // the others keep their width while the pointer stays on the bar.
        let (mut bar, mut tabs) = many(6);
        bar.moved(&tabs, Point::new(382, 20));
        close_with_mouse(&mut bar, &mut tabs, 2);
        // A new label takes its room, and the tabs keep their width...
        tabs.new_group(id(&tabs, 1)).unwrap();
        bar.settle(&tabs);
        assert_eq!(bar.layout.label(0), Some(Rect::new(166, 8, 186, 28)));
        assert_eq!(bar.layout.tab_width(), 122);
        // ...until the pointer leaves the bar: (736 - 36) / 5.
        bar.left(&tabs);
        assert_eq!(bar.layout.tab_width(), 140);
    }

    #[test]
    fn the_wheel_scrolls_a_label_as_a_step_of_its_own() {
        // Ten tabs of 100 pixels, with the label of a group before the
        // third one: 348 pixels of the row do not fit in the strip.
        let (mut bar, mut tabs) = many(10);
        tabs.new_group(id(&tabs, 2)).unwrap();
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout.max_scroll(), 348);
        // Backward, two tabs, the label and a tab; forward, back, the label
        // as a step of its own on the way back too.
        for (delta, scroll) in [
            (-120, 100),
            (-120, 200),
            (-120, 236),
            (-120, 336),
            (120, 236),
            (120, 200),
            (120, 100),
            (-120, 200),
        ] {
            bar.wheel(&tabs, delta, false);
            assert_eq!(bar.layout.scroll(), scroll, "{delta}");
        }
        // A smooth wheel scrolls the label a part at a time: a quarter of a
        // step, 9 of its 36 pixels.
        bar.wheel(&tabs, -30, false);
        assert_eq!(bar.layout.scroll(), 209);
        // Steps in a turn are items, as in turns of a step: three forward,
        // the rest of the label and two tabs, back to the start; and three
        // backward, two tabs and the label.
        bar.wheel(&tabs, 3 * 120, false);
        assert_eq!(bar.layout.scroll(), 0);
        bar.wheel(&tabs, -3 * 120, false);
        assert_eq!(bar.layout.scroll(), 236);
        // At the end, the strip starts 12 pixels into a tab, and keeps that
        // part of each item on the way back: the label is a step of its own
        // there too.
        bar.wheel(&tabs, -4 * 120, false);
        assert_eq!(bar.layout.scroll(), 348);
        for scroll in [248, 204, 112, 12, 0] {
            bar.wheel(&tabs, 120, false);
            assert_eq!(bar.layout.scroll(), scroll);
        }
    }

    #[test]
    fn what_the_wheel_leaves_past_a_pixel_goes_once_the_strip_moves_otherwise() {
        // Tabs of 100 pixels: a 120th of a step scrolls 100 120ths of a
        // pixel, and two, a pixel and 80.
        let (mut bar, tabs) = many(8);
        bar.wheel(&tabs, -1, false);
        bar.wheel(&tabs, -1, false);
        assert_eq!(bar.wheel, (1, 80));
        // The tab that comes into view takes the strip to a whole pixel, where
        // the next turn starts.
        bar.scroll_to_tab(&tabs, 6);
        assert_eq!(bar.layout.scroll(), 12);
        bar.wheel(&tabs, -1, false);
        assert_eq!(bar.wheel, (12, 100));
        // A turn towards the first tab, at the start, leaves the strip all
        // the way there.
        bar.wheel(&tabs, 120, false);
        assert_eq!(bar.wheel, (0, 0));
        bar.wheel(&tabs, -1, false);
        assert_eq!(bar.wheel, (0, 100));
        bar.wheel(&tabs, 120, false);
        assert_eq!(bar.wheel, (0, 0));
    }

    #[test]
    fn a_click_on_the_counter_expands_its_group() {
        let (mut bar, mut tabs, build) = groups();
        tabs.collapse_group(build).unwrap();
        assert!(tabs.activate(id(&tabs, 2)).unwrap().is_some());
        bar.groups_changed(&tabs);
        damage(&mut bar);
        let counter = bar.layout().counter(0).unwrap();
        let area = bar.layout().counter_area(0).unwrap();
        let (x, y) = left_middle(counter, 1);
        bar.moved(&tabs, Point::new(x as i32, y as i32));
        assert_eq!(damage(&mut bar), [area]);
        let pixels = draw(&mut bar, &tabs);
        let blue = group_color(GroupColor::Blue);
        assert_eq!(at(&pixels, x, y), pixel(BAR.mix(blue, COUNTER_HOVERED)));
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ExpandGroup(build))
        );
        // Away from the counter, the press is taken back; the middle button
        // does nothing on it, and the right one opens the menu of the group
        // (subphase 6.3).
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        bar.moved(&tabs, Point::new(10, 20));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        let on_counter = Point::new(x as i32, y as i32);
        bar.moved(&tabs, on_counter);
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        assert!(!bar.is_pressed());
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert_eq!(
            bar.up(&tabs, Button::Right),
            Some(TabAction::GroupMenu(build, on_counter))
        );
    }

    /// Whether `area` of `pixels` has what `draw` draws there on
    /// `background`, in a bar as large as the one of `bar`: what a part of
    /// the bar has to show, pixel by pixel.
    fn shows(
        bar: &mut TabBar,
        pixels: &[u32],
        area: Rect,
        background: Rgb,
        draw: impl FnOnce(&mut TabBar, &mut Canvas<'_>),
    ) -> bool {
        let size = drawn(bar);
        let mut expected = vec![0; size.area() as usize];
        let mut canvas = Canvas::new(&mut expected, size, 1079).unwrap();
        canvas.fill(area, background);
        draw(bar, &mut canvas);
        (area.top..area.bottom).all(|y| {
            (area.left..area.right).all(|x| {
                at(pixels, x as usize, y as usize) == at(&expected, x as usize, y as usize)
            })
        })
    }

    /// The top of a line of text in the middle of `chip`, as the titles go
    /// in the middle of the tabs.
    fn middle(bar: &TabBar, chip: Rect) -> i32 {
        chip.top + (chip.height() as i32 - bar.cell().height as i32) / 2
    }

    /// Writes `text` from the left of `area`, in the middle of `chip`, in
    /// `color` on `background`, with the font of the titles.
    fn write(
        bar: &mut TabBar,
        canvas: &mut Canvas<'_>,
        text: &str,
        (area, chip): (Rect, Rect),
        color: Rgb,
        background: Rgb,
    ) {
        let top = middle(bar, chip);
        text::fit(text, columns(area, bar.cell().width as i32), &mut bar.cells);
        bar.font.draw(
            &mut canvas.clipped(area),
            Point::new(area.left, top),
            &bar.cells,
            FontStyle::REGULAR,
            color,
            background,
        );
    }

    /// Whether `area` has text of `text` on `background`: some of its
    /// pixels have ink, and all of them are between the two colours.
    fn text_in(pixels: &[u32], area: Rect, text: Rgb, background: Rgb) -> bool {
        let channels = |color: Rgb| [color.r, color.g, color.b];
        let (text, background_channels) = (channels(text), channels(background));
        let mut ink = false;
        for y in area.top..area.bottom {
            for x in area.left..area.right {
                let value = at(pixels, x as usize, y as usize);
                let [_, r, g, b] = value.to_be_bytes();
                let between = [r, g, b]
                    .iter()
                    .zip(text.iter().zip(&background_channels))
                    .all(|(&c, (&t, &b))| (t.min(b)..=t.max(b)).contains(&c));
                if !between {
                    return false;
                }
                ink |= value != pixel(background);
            }
        }
        ink
    }

    // The drag of a tab (subphase 6.4).

    /// The tabs in the order of the row of the layout of `bar`.
    fn order(bar: &TabBar) -> Vec<usize> {
        bar.layout().tab_order().collect()
    }

    /// The left button goes down where the pointer is, at `at`, on a tab or
    /// on the label of a group.
    fn press(bar: &mut TabBar, tabs: &model::Window<String>, at: Point) -> Option<TabAction> {
        bar.moved(tabs, at);
        down(bar, tabs, Button::Left)
    }

    #[test]
    fn the_left_button_drags_a_tab_once_the_pointer_goes_past_the_threshold() {
        let (mut bar, mut tabs) = three();
        let second = id(&tabs, 1);
        let action = press(&mut bar, &tabs, Point::new(332, 20));
        assert_eq!(action, Some(TabAction::Activate(second)));
        tabs.activate(second).unwrap();
        damage(&mut bar);
        // Up to 4 pixels on either side of each axis, the tab stays.
        for (x, y) in [(336, 20), (328, 24), (332, 16)] {
            bar.moved(&tabs, Point::new(x, y));
            assert!(!bar.is_dragging(), "{x}, {y}");
        }
        assert!(!bar.has_damage());
        // One more, and it follows the pointer, which keeps on it the point
        // where the button went down: only where it was and where it is are
        // drawn again.
        bar.moved(&tabs, Point::new(337, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab(1), Rect::new(281, 4, 521, 32));
        assert_eq!(damage(&mut bar), [Rect::new(276, 0, 522, 32)]);
        // Over the next tab, which the pointer does not highlight: past its
        // middle, it goes to the left, and the gap where it was.
        bar.moved(&tabs, Point::new(560, 20));
        assert_eq!(bar.hover, None);
        assert_eq!(bar.layout().tab(1), Rect::new(504, 4, 744, 32));
        assert_eq!(order(&bar), [0, 2, 1]);
        assert_eq!(
            damage(&mut bar),
            [Rect::new(281, 0, 745, 32), Rect::new(276, 0, 757, 32)]
        );
        // The button goes up: the tabs move it to the last place, where the
        // bar shows it already, and the pointer highlights it again.
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(second, 2, None))
        );
        assert!(!bar.is_pressed());
        tabs.move_tab_into(second, 2, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(
            damage(&mut bar),
            [Rect::new(504, 0, 745, 32), Rect::new(516, 0, 757, 32)]
        );
        assert_eq!(bar.layout().tab(2), Rect::new(516, 4, 756, 32));
        assert_eq!(bar.hover, Some(Target::Tab(second)));
        // With the threshold of Windows on each axis.
        bar.set_drag_threshold(DragThreshold { x: 10, y: 2 });
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(110, 22));
        assert!(!bar.is_dragging());
        bar.moved(&tabs, Point::new(100, 23));
        assert!(bar.is_dragging());
    }

    #[test]
    fn a_tab_that_the_bar_no_longer_shows_at_the_threshold_is_not_dragged() {
        // The button goes down on the third tab, of "build", whose group
        // collapses before the pointer moves, which hides the tab: past the
        // threshold, nothing is dragged, and nothing moves until the button
        // goes up.
        let (mut bar, mut tabs, build) = groups();
        let third = bar.layout().tab(2);
        press(&mut bar, &tabs, Point::new(third.left + 20, 20));
        tabs.collapse_group(build).unwrap();
        bar.groups_changed(&tabs);
        bar.moved(&tabs, Point::new(third.left + 80, 20));
        assert!(!bar.is_dragging());
        assert!(bar.is_pressed());
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // Nor is a tab that a shortcut closes meanwhile.
        let (mut bar, mut tabs) = three();
        press(&mut bar, &tabs, Point::new(332, 20));
        assert!(tabs.close(id(&tabs, 1)).is_ok());
        bar.tab_closed(&tabs, 1);
        bar.moved(&tabs, Point::new(400, 20));
        assert!(!bar.is_dragging());
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn a_press_on_a_tab_drags_nothing_once_the_window_moves_or_changes_scale() {
        // The window moves before the pointer goes past the threshold: the
        // point where the button went down is no longer where the pointer
        // is, and nothing moves until the button goes up.
        let (mut bar, tabs) = three();
        press(&mut bar, &tabs, Point::new(332, 20));
        damage(&mut bar);
        bar.window_moved();
        bar.moved(&tabs, Point::new(400, 20));
        assert!(!bar.is_dragging());
        assert!(bar.is_pressed());
        assert!(!bar.has_damage());
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // The next press drags the tab.
        press(&mut bar, &tabs, Point::new(332, 20));
        bar.moved(&tabs, Point::new(400, 20));
        assert!(bar.is_dragging());
        // And a tab that the button drags goes on, under the pointer.
        bar.window_moved();
        bar.moved(&tabs, Point::new(420, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab(1).left, 364);
        // Nor does a press drag anything once the window has another scale.
        let (mut bar, tabs) = three();
        press(&mut bar, &tabs, Point::new(332, 20));
        bar.set_dpi(144, &tabs);
        bar.moved(&tabs, Point::new(600, 20));
        assert!(!bar.is_dragging());
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn a_tab_that_the_strip_cuts_comes_into_view_when_its_drag_starts() {
        // The wheel scrolls the strip half a tab: the first one, the one that
        // is shown, goes from 10 to 110, and the strip, from 60, cuts it.
        // The button goes down 10 pixels into the strip, and the pointer goes
        // 5 pixels to the right: the strip scrolls to show the tab whole,
        // which draws the whole bar, and the tab follows the pointer from
        // there, which does not push it.
        let (mut bar, tabs) = many(10);
        let now = Instant::now();
        bar.wheel(&tabs, -60, false);
        assert_eq!(bar.layout().scroll(), 50);
        assert_eq!(bar.layout().tab(0).left, 10);
        press(&mut bar, &tabs, Point::new(70, 20));
        damage(&mut bar);
        bar.moved(&tabs, Point::new(75, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().scroll(), 0);
        assert_eq!(bar.layout().tab(0).left, 65);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.layout().pushed(), None);
        assert_eq!(bar.tick(&tabs, now), None);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // With the widths kept, after the ninth tab closes with the mouse,
        // and the strip past the end of the row: the button goes down 10
        // pixels into the strip, on the fourth tab, from 48, and the pointer
        // goes 5 pixels to the right. The tab comes into view at the left of
        // the strip, from 60, as far as the strip has to scroll, which stays
        // past the end, and the pointer keeps the point of the tab where the
        // button went down: its gap stays, and the button up moves nothing.
        let (mut bar, mut tabs) = many(10);
        for _ in 0..4 {
            bar.wheel(&tabs, -120, false);
        }
        let close = bar.layout().close(8).unwrap();
        bar.moved(&tabs, Point::new(close.left + 12, close.top + 12));
        close_with_mouse(&mut bar, &mut tabs, 8);
        assert!(bar.frozen);
        assert_eq!(bar.layout().tab(3).left, 48);
        press(&mut bar, &tabs, Point::new(70, 20));
        bar.moved(&tabs, Point::new(75, 20));
        assert_eq!(bar.layout().scroll(), 300);
        assert_eq!(bar.layout().tab(3).left, 65);
        assert_eq!(bar.layout().pushed(), None);
        assert_eq!(order(&bar), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn the_pointer_takes_the_nearest_point_of_a_tab_that_went_away_before_its_drag() {
        // The button goes down 184 pixels into the third tab, from 516 to
        // 756, and four tabs open before the pointer moves: seven tabs of
        // 105, the third one from 246 to 351, far on the left of the
        // pointer. Past the threshold, the pointer takes the last pixel of
        // the tab, the nearest one to where the button went down.
        let (mut bar, mut tabs) = three();
        let third = id(&tabs, 2);
        assert_eq!(bar.layout().tab(2), Rect::new(516, 4, 756, 32));
        assert_eq!(
            press(&mut bar, &tabs, Point::new(700, 20)),
            Some(TabAction::Activate(third))
        );
        for name in ["1", "2", "3", "4"] {
            tabs.open(name.to_owned());
        }
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().tab(2), Rect::new(246, 4, 351, 32));
        bar.moved(&tabs, Point::new(705, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab(2), Rect::new(601, 4, 706, 32));
        // And the first pixel of a tab that went away on the right of the
        // pointer: the button goes down 4 pixels into the third of seven
        // tabs, and the last four close before the pointer moves, which
        // leaves three tabs of 240, the third one from 516.
        let (mut bar, mut tabs) = many(7);
        assert_eq!(bar.layout().tab(2), Rect::new(246, 4, 351, 32));
        press(&mut bar, &tabs, Point::new(250, 20));
        for index in (3..7).rev() {
            assert!(tabs.close(id(&tabs, index)).is_ok());
        }
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().tab(2), Rect::new(516, 4, 756, 32));
        bar.moved(&tabs, Point::new(255, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab(2), Rect::new(255, 4, 495, 32));
    }

    #[test]
    fn a_tab_dropped_where_it_was_moves_nothing_and_no_double_click_follows() {
        let (mut bar, tabs) = three();
        let second = id(&tabs, 1);
        let start = Instant::now();
        bar.moved(&tabs, Point::new(332, 20));
        bar.down(&tabs, Button::Left, start);
        bar.moved(&tabs, Point::new(340, 20));
        bar.moved(&tabs, Point::new(332, 20));
        assert!(bar.is_dragging());
        damage(&mut bar);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(damage(&mut bar), [Rect::new(276, 0, 517, 32)]);
        assert_eq!(bar.hover, Some(Target::Tab(second)));
        // As in Windows, a click after a drag is a first one.
        let again = bar.down(&tabs, Button::Left, start + Duration::from_millis(100));
        assert_eq!(again, Some(TabAction::Activate(second)));
        bar.up(&tabs, Button::Left);
        // A double click edits the name, and drags nothing.
        let rename = bar.down(&tabs, Button::Left, start + Duration::from_millis(200));
        assert_eq!(rename, Some(TabAction::Rename(second)));
        assert!(!bar.is_pressed());
        bar.moved(&tabs, Point::new(600, 20));
        assert!(!bar.is_dragging());
        assert_eq!(order(&bar), [0, 1, 2]);
    }

    #[test]
    fn esc_and_the_loss_of_the_mouse_put_the_dragged_tab_back() {
        let (mut bar, tabs) = three();
        assert!(!bar.cancel_drag(&tabs));
        // Before the threshold, there is nothing to put back.
        press(&mut bar, &tabs, Point::new(100, 20));
        assert!(!bar.cancel_drag(&tabs));
        assert!(bar.is_pressed());
        bar.moved(&tabs, Point::new(300, 20));
        assert_eq!(order(&bar), [1, 0, 2]);
        damage(&mut bar);
        assert!(bar.cancel_drag(&tabs));
        assert!(!bar.is_dragging());
        assert_eq!(order(&bar), [0, 1, 2]);
        assert_eq!(bar.layout().tab(0), Rect::new(36, 4, 276, 32));
        assert_eq!(
            damage(&mut bar),
            [Rect::new(236, 0, 477, 32), Rect::new(36, 0, 517, 32)]
        );
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 1))));
        // Until the button goes up, nothing moves, and the pointer
        // highlights what it is on.
        assert!(bar.is_pressed());
        bar.moved(&tabs, Point::new(600, 20));
        assert!(!bar.is_dragging());
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 2))));
        assert_eq!(bar.layout().tab(0), Rect::new(36, 4, 276, 32));
        assert!(!bar.cancel_drag(&tabs));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // The loss of the mouse puts it back too, and ends the press.
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(300, 20));
        damage(&mut bar);
        bar.capture_lost(&tabs);
        assert!(!bar.is_pressed());
        assert_eq!(order(&bar), [0, 1, 2]);
        assert_eq!(
            damage(&mut bar),
            [Rect::new(236, 0, 477, 32), Rect::new(36, 0, 517, 32)]
        );
        // Lost before the threshold, nothing changes.
        press(&mut bar, &tabs, Point::new(100, 20));
        damage(&mut bar);
        bar.capture_lost(&tabs);
        assert!(!bar.is_pressed());
        assert!(!bar.has_damage());
    }

    #[test]
    fn the_strip_scrolls_while_the_pointer_pushes_the_dragged_tab() {
        let (mut bar, tabs) = many(10);
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        // The third tab goes from 260 to 360.
        press(&mut bar, &tabs, Point::new(300, 20));
        assert_eq!(bar.tick(&tabs, now), None);
        // Below the bar, past the right side of the strip: the tab stays on
        // that side.
        bar.moved(&tabs, Point::new(900, 200));
        assert_eq!(bar.layout().tab(2), Rect::new(648, 4, 748, 32));
        damage(&mut bar);
        // An item at once, the gap that it cut, and another one every 100
        // ms, with the gap after the tab.
        assert_eq!(bar.tick(&tabs, now), Some(now + 100 * ms));
        assert_eq!(bar.layout().scroll(), 12);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.tick(&tabs, now + 50 * ms), Some(now + 100 * ms));
        assert_eq!(bar.layout().scroll(), 12);
        assert_eq!(bar.tick(&tabs, now + 100 * ms), Some(now + 200 * ms));
        assert_eq!(bar.layout().scroll(), 112);
        assert_eq!(bar.layout().tab(2), Rect::new(648, 4, 748, 32));
        assert_eq!(
            bar.layout().drop_after(),
            Some(Item::Tab {
                index: 7,
                group: None
            })
        );
        // Back in the strip, it stops.
        bar.moved(&tabs, Point::new(400, 200));
        assert_eq!(bar.tick(&tabs, now + 200 * ms), None);
        assert_eq!(bar.layout().scroll(), 112);
        // Against the left side, at once again, until the start.
        bar.moved(&tabs, Point::new(0, 200));
        assert_eq!(bar.tick(&tabs, now + 210 * ms), Some(now + 310 * ms));
        assert_eq!(bar.layout().scroll(), 100);
        assert_eq!(bar.tick(&tabs, now + 310 * ms), None);
        assert_eq!(bar.layout().scroll(), 0);
        assert_eq!(bar.tick(&tabs, now + 410 * ms), None);
        // It goes first.
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(id(&tabs, 2), 0, None))
        );
        assert_eq!(bar.tick(&tabs, now + 420 * ms), None);
    }

    #[test]
    fn a_frame_starts_to_scroll_the_strip_once_the_pointer_pushes_a_tab_on_its_side() {
        let (mut bar, tabs) = many(10);
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        // The third tab goes from 260 to 360, and the button goes down 40
        // pixels from its left side.
        press(&mut bar, &tabs, Point::new(300, 20));
        // Its right side on the one of the strip, at 748: it touches it,
        // but the pointer does not push it, and nothing scrolls.
        bar.moved(&tabs, Point::new(688, 20));
        assert_eq!(bar.layout().tab(2), Rect::new(648, 4, 748, 32));
        assert!(bar.wants_frame());
        damage(&mut bar);
        assert_eq!(bar.tick(&tabs, now), None);
        assert!(!bar.wants_frame());
        // A pixel more: the tab does not move, and nothing is drawn, but a
        // frame has to come, which scrolls the strip at once.
        bar.moved(&tabs, Point::new(689, 20));
        assert_eq!(bar.layout().tab(2), Rect::new(648, 4, 748, 32));
        assert!(!bar.has_damage());
        assert!(bar.wants_frame());
        assert_eq!(bar.tick(&tabs, now), Some(now + 100 * ms));
        assert_eq!(bar.layout().scroll(), 12);
        // Meanwhile, the timer brings the next frame: the pointer that
        // pushes the tab further asks for none.
        damage(&mut bar);
        bar.moved(&tabs, Point::new(700, 20));
        assert!(!bar.wants_frame());
        // Nor once the strip cannot scroll further.
        for step in 1..10_u32 {
            bar.tick(&tabs, now + step * 100 * ms);
        }
        assert_eq!(bar.layout().scroll(), 312);
        damage(&mut bar);
        bar.moved(&tabs, Point::new(720, 20));
        assert!(!bar.wants_frame());
        assert_eq!(bar.tick(&tabs, now + 1000 * ms), None);
    }

    #[test]
    fn the_tabs_that_keep_their_width_keep_it_while_the_strip_scrolls_by_itself() {
        // Ten tabs of 100, which do not fit, with the strip all the way at
        // their end: the ninth one closes with the mouse, and the others
        // keep their width and their place, with the last one in the place
        // of the ninth.
        let (mut bar, mut tabs) = many(10);
        for _ in 0..4 {
            bar.wheel(&tabs, -120, false);
        }
        assert_eq!(bar.layout().scroll(), 312);
        let close = bar.layout().close(8).unwrap();
        let center =
            |area: Rect| Point::new((area.left + area.right) / 2, (area.top + area.bottom) / 2);
        bar.moved(&tabs, center(close));
        close_with_mouse(&mut bar, &mut tabs, 8);
        assert!(bar.frozen);
        assert_eq!(bar.layout().scroll(), 312);
        assert_eq!(bar.layout().tab(8), Rect::new(548, 4, 648, 32));
        // The sixth tab, from 248 to 348, pushed against the left side of
        // the strip: the strip scrolls at once, to the item that it cuts, at
        // 300, and stays past the end of the row, as far as it has to, and
        // the tabs keep their width.
        assert_eq!(bar.layout().tab(5), Rect::new(248, 4, 348, 32));
        press(&mut bar, &tabs, Point::new(300, 20));
        bar.moved(&tabs, Point::new(0, 200));
        let now = Instant::now();
        assert_eq!(bar.tick(&tabs, now), Some(now + Duration::from_millis(100)));
        assert!(bar.frozen);
        assert_eq!(bar.layout().scroll(), 300);
        assert_eq!(bar.layout().tab_width(), 100);
    }

    #[test]
    fn the_drag_goes_on_in_a_new_row_while_the_bar_shows_the_tab() {
        let (mut bar, mut tabs) = three();
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(300, 20));
        // A tab more: four tabs of 184, and the pointer still wants the tab
        // at 236, nearest the second place.
        tabs.open("ssh".to_owned());
        bar.tabs_changed(&tabs);
        assert!(bar.is_dragging());
        assert_eq!(order(&bar), [1, 0, 2, 3]);
        assert_eq!(bar.layout().tab(0), Rect::new(236, 4, 420, 32));
        // The row that the frame takes, with a group more.
        tabs.new_group(id(&tabs, 3)).unwrap();
        bar.settle(&tabs);
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().dragged(), Some(0));
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout().dragged(), Some(0));
        // Another scale.
        bar.set_dpi(144, &tabs);
        assert_eq!(bar.layout().dragged(), Some(0));
    }

    #[test]
    fn the_pointer_keeps_its_point_of_the_dragged_tab_at_another_scale() {
        // The button goes down 64 pixels into the first tab, at 100 %.
        let (mut bar, tabs) = three();
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(200, 20));
        assert_eq!(bar.layout().tab(0).left, 136);
        // At 150 %, 96 pixels into it.
        bar.set_dpi(144, &tabs);
        bar.moved(&tabs, Point::new(400, 20));
        assert_eq!(bar.layout().tab(0).left, 304);
        // And at 100 % again, 64.
        bar.set_dpi(96, &tabs);
        bar.moved(&tabs, Point::new(300, 20));
        assert_eq!(bar.layout().tab(0).left, 236);
    }

    #[test]
    fn the_point_of_the_dragged_tab_at_another_scale_is_the_nearest_pixel() {
        // The button goes down 65 pixels into the first tab, at 100 %: at
        // 150 %, 97.5, rounded to 98; and at 100 % again, 65.33, to 65.
        let (mut bar, tabs) = three();
        press(&mut bar, &tabs, Point::new(101, 20));
        bar.moved(&tabs, Point::new(200, 20));
        assert_eq!(bar.layout().tab(0).left, 135);
        bar.set_dpi(144, &tabs);
        bar.moved(&tabs, Point::new(400, 20));
        assert_eq!(bar.layout().tab(0).left, 302);
        bar.set_dpi(96, &tabs);
        bar.moved(&tabs, Point::new(300, 20));
        assert_eq!(bar.layout().tab(0).left, 235);
    }

    #[test]
    fn the_tabs_that_keep_their_width_keep_it_while_a_tab_is_dragged() {
        // Four tabs of 184, from 36, 220, 404 and 588: the second one closes
        // with the mouse, and the others keep their width, also once the
        // pointer leaves the window while the first one is dragged, which
        // Windows says while meiga holds the mouse.
        let (mut bar, mut tabs) = bar(&["a", "b", "c", "d"]);
        bar.moved(&tabs, Point::new(388, 18));
        close_with_mouse(&mut bar, &mut tabs, 1);
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(300, 20));
        assert_eq!(order(&bar), [1, 0, 2]);
        bar.left(&tabs);
        assert!(bar.is_dragging());
        assert!(bar.frozen);
        assert_eq!(bar.layout().tab_width(), 184);
        bar.moved(&tabs, Point::new(300, 20));
        assert_eq!(order(&bar), [1, 0, 2]);
        // Another one closes: the drag goes on, with the same width.
        assert!(tabs.close(id(&tabs, 1)).is_ok());
        bar.tab_closed(&tabs, 1);
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab_width(), 184);
        assert_eq!(order(&bar), [1, 0]);
        assert_eq!(bar.layout().tab(0), Rect::new(220, 4, 404, 32));
        // Once the dragged tab closes, the drag ends, and nothing moves
        // until the button goes up.
        assert!(tabs.close(id(&tabs, 0)).is_ok());
        bar.tab_closed(&tabs, 0);
        assert!(!bar.is_dragging());
        assert!(bar.is_pressed());
        bar.moved(&tabs, Point::new(400, 20));
        assert!(!bar.is_dragging());
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn the_wheel_does_nothing_while_the_left_button_is_down_on_a_tab() {
        let (mut bar, tabs) = many(10);
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.wheel(&tabs, -120, false);
        assert_eq!(bar.layout().scroll(), 0);
        bar.up(&tabs, Button::Left);
        bar.wheel(&tabs, -120, false);
        assert_eq!(bar.layout().scroll(), 100);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view_once_it_is_dropped() {
        let (mut bar, mut tabs) = many(10);
        let third = id(&tabs, 2);
        press(&mut bar, &tabs, Point::new(300, 20));
        tabs.activate(third).unwrap();
        bar.shown();
        bar.settle(&tabs);
        // Its gap goes where the strip cuts it, after the seventh tab, from
        // 660; meanwhile, the strip does not scroll for it.
        bar.moved(&tabs, Point::new(900, 20));
        bar.shown();
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 0);
        damage(&mut bar);
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(third, 6, None))
        );
        // Its slot is in the area where the tab was drawn.
        assert_eq!(damage(&mut bar), [Rect::new(648, 0, 748, 32)]);
        tabs.move_tab_into(third, 6, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().scroll(), 12);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.layout().tab(6), Rect::new(648, 4, 748, 32));
        // Another tab dropped does not bring the one that is shown into
        // view.
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(200, 20));
        assert!(bar.up(&tabs, Button::Left).is_some());
        assert!(!bar.reveal);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view_once_its_drag_is_cancelled() {
        let (mut bar, mut tabs) = many(10);
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        let third = id(&tabs, 2);
        // The third tab, from 260 to 360, is shown, and the pointer pushes
        // it against the right side of the strip, which scrolls until the
        // place of the tab, from 200 in the row, is out of view.
        press(&mut bar, &tabs, Point::new(300, 20));
        tabs.activate(third).unwrap();
        bar.shown();
        bar.settle(&tabs);
        let push = |bar: &mut TabBar, from: u32| {
            bar.moved(&tabs, Point::new(900, 200));
            for step in from..from + 4 {
                bar.tick(&tabs, now + step * 100 * ms);
            }
            assert_eq!(bar.layout().scroll(), 312);
        };
        push(&mut bar, 0);
        // Esc puts it back, and the strip scrolls just enough to show it
        // whole, at its left side.
        assert!(bar.cancel_drag(&tabs));
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 200);
        assert_eq!(bar.layout().tab(2), Rect::new(60, 4, 160, 32));
        bar.up(&tabs, Button::Left);
        // And so does the loss of the mouse.
        press(&mut bar, &tabs, Point::new(100, 20));
        push(&mut bar, 4);
        bar.capture_lost(&tabs);
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 200);
        // Another tab put back does not bring it into view.
        press(&mut bar, &tabs, Point::new(300, 20));
        push(&mut bar, 8);
        assert!(bar.cancel_drag(&tabs));
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 312);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view_once_it_is_dropped_where_the_strip_cuts_it() {
        // The first tab, the one that is shown, dropped after the seventh
        // one, where the strip cuts it at 748: the strip scrolls 12 pixels,
        // though nothing showed the tab since the last frame.
        let (mut bar, mut tabs) = many(10);
        let first = id(&tabs, 0);
        bar.settle(&tabs);
        assert!(!bar.reveal);
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(700, 20));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(first, 6, None))
        );
        tabs.move_tab_into(first, 6, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().scroll(), 12);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view_once_it_is_dropped_on_its_own_place() {
        // The third tab, the one that is shown, from 260 to 360, pushed
        // against the right side of the strip, which scrolls 212 pixels: its
        // place, from 200 in the row, goes from 48, and the strip cuts it.
        // At the left side of the strip, its gap is in its place again, and
        // dropped there, it moves nothing, and the strip scrolls to show it
        // whole.
        let (mut bar, mut tabs) = many(10);
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        let third = id(&tabs, 2);
        press(&mut bar, &tabs, Point::new(300, 20));
        tabs.activate(third).unwrap();
        bar.shown();
        bar.settle(&tabs);
        bar.moved(&tabs, Point::new(900, 200));
        for step in 0..3_u32 {
            bar.tick(&tabs, now + step * 100 * ms);
        }
        assert_eq!(bar.layout().scroll(), 212);
        bar.moved(&tabs, Point::new(100, 200));
        assert_eq!(bar.layout().pushed(), None);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 200);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view_after_a_drag_once_the_tabs_get_their_width() {
        // The third tab closes with the mouse, and the others keep their
        // width and their place. The first one, the one that is shown,
        // pushed against the right side of the strip, which scrolls to its
        // end, and put back with Esc, out of view: the strip waits to scroll
        // to it until the pointer leaves the bar, and the tabs get their
        // width again.
        let (mut bar, mut tabs) = many(10);
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        let close = bar.layout().close(2).unwrap();
        bar.moved(&tabs, Point::new(close.left + 12, close.top + 12));
        close_with_mouse(&mut bar, &mut tabs, 2);
        assert!(bar.frozen);
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(900, 200));
        for step in 0..3_u32 {
            bar.tick(&tabs, now + step * 100 * ms);
        }
        assert_eq!(bar.layout().scroll(), 212);
        assert!(bar.cancel_drag(&tabs));
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 212);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.left(&tabs);
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 0);
    }

    #[test]
    fn a_tab_dropped_below_the_bar_goes_where_the_tabs_move_it() {
        // The label of "build" keeps the room of its name after its editing
        // ended. The first tab goes to the end of the row, and the button
        // goes up below the bar, out of the red group of the last tab: the
        // bar loses the pointer, and gives the label its width again, before
        // the tabs move the tab, with their row, which still has it first;
        // once they move it, the bar takes their row again, which stays.
        let (mut bar, mut tabs, build) = groups();
        bar.set_editing(&tabs, Some(build));
        bar.keep_label(&tabs);
        bar.set_editing(&tabs, None);
        bar.settle(&tabs);
        let first = id(&tabs, 0);
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(2000, 200));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(first, 4, None))
        );
        bar.left(&tabs);
        tabs.move_tab_into(first, 4, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(order(&bar), [0, 1, 2, 3, 4]);
        assert!(bar.layout().tab(4).left > bar.layout().tab(3).left);
        let cell = bar.cell().width;
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 5 * cell);
        damage(&mut bar);
        bar.settle(&tabs);
        assert!(!bar.has_damage());
    }

    #[test]
    fn a_dropped_tab_goes_where_the_items_of_the_row_say() {
        let (_, mut tabs, build) = groups();
        let tab = |index| Some(Item::Tab { index, group: None });
        let label = |group, collapsed| {
            Some(Item::Label {
                group,
                text: 0,
                collapsed,
            })
        };
        // The row: tab 0, the label of "build", tabs 1 and 2, tab 3, the
        // label of the red group, and tab 4.
        assert_eq!(drop_index(&tabs, 0, None), 0);
        assert_eq!(drop_index(&tabs, 3, None), 0);
        // After a tab: on its right, once the dropped one leaves its place.
        assert_eq!(drop_index(&tabs, 0, tab(2)), 2);
        assert_eq!(drop_index(&tabs, 3, tab(0)), 1);
        // After the label of an expanded group, its own one or another one,
        // before the tab or after it: first in it.
        assert_eq!(drop_index(&tabs, 2, label(0, false)), 1);
        assert_eq!(drop_index(&tabs, 1, label(0, false)), 1);
        assert_eq!(drop_index(&tabs, 0, label(0, false)), 0);
        assert_eq!(drop_index(&tabs, 0, label(1, false)), 3);
        assert_eq!(drop_index(&tabs, 3, label(0, false)), 1);
        // A group that the window does not have: where it was.
        assert_eq!(drop_index(&tabs, 3, label(7, false)), 3);
        // After the counter of a collapsed group: after its hidden tabs.
        tabs.activate(id(&tabs, 1)).unwrap();
        tabs.collapse_group(build).unwrap();
        let counter = |group| Some(Item::Counter { group, text: 0 });
        assert_eq!(drop_index(&tabs, 0, counter(0)), 2);
        assert_eq!(drop_index(&tabs, 4, counter(0)), 3);
        assert_eq!(drop_index(&tabs, 4, counter(7)), 4);
        // After the label of another collapsed group: after its last tab,
        // hidden or not.
        assert_eq!(drop_index(&tabs, 0, label(0, true)), 2);
        assert_eq!(drop_index(&tabs, 4, label(0, true)), 3);
        // After the label of its own group, collapsed: where it is, the
        // only tab of the group that the bar shows, also when it is not the
        // first one.
        assert_eq!(drop_index(&tabs, 1, label(0, true)), 1);
        tabs.activate(id(&tabs, 2)).unwrap();
        assert_eq!(drop_index(&tabs, 2, label(0, true)), 2);
    }

    #[test]
    fn a_dropped_group_goes_where_the_items_of_the_row_say() {
        let (_, mut tabs, build) = groups();
        let tab = |index, group| Some(Item::Tab { index, group });
        let label = |group| {
            Some(Item::Label {
                group,
                text: 0,
                collapsed: true,
            })
        };
        let counter = |group| Some(Item::Counter { group, text: 0 });
        // The row: tab 0, the label of "build", tabs 1 and 2, tab 3, the
        // label of the red group, and tab 4. "build" goes first; after a
        // tab before it, right after it, as where it is after the first
        // one; and after a tab after it, right after it too, once its tabs
        // leave their places, also after the only tab of the red group.
        assert_eq!(group_drop_index(&tabs, 1..3, None), 0);
        assert_eq!(group_drop_index(&tabs, 1..3, tab(0, None)), 1);
        assert_eq!(group_drop_index(&tabs, 1..3, tab(3, None)), 2);
        assert_eq!(group_drop_index(&tabs, 1..3, tab(4, Some(1))), 3);
        // The red group, after the last tab of "build", or where it is.
        assert_eq!(group_drop_index(&tabs, 4..5, tab(2, Some(0))), 3);
        assert_eq!(group_drop_index(&tabs, 4..5, tab(3, None)), 4);
        // After the label of a group: after its last tab; a group that the
        // window does not have leaves the dropped one where it is.
        assert_eq!(group_drop_index(&tabs, 1..3, label(1)), 3);
        assert_eq!(group_drop_index(&tabs, 4..5, label(7)), 4);
        // After the label of a collapsed group, its active tab, or its
        // counter: after its hidden tabs too.
        tabs.activate(id(&tabs, 1)).unwrap();
        tabs.collapse_group(build).unwrap();
        assert_eq!(group_drop_index(&tabs, 4..5, label(0)), 3);
        assert_eq!(group_drop_index(&tabs, 4..5, tab(1, Some(0))), 3);
        assert_eq!(group_drop_index(&tabs, 4..5, counter(0)), 3);
        assert_eq!(group_drop_index(&tabs, 4..5, counter(7)), 4);
        assert_eq!(group_drop_index(&tabs, 4..5, tab(0, None)), 1);
    }

    #[test]
    fn a_dragged_tab_goes_over_the_others_and_its_gap_has_no_separators() {
        // Four tabs of 184: from 36, 220, 404 and 588.
        let (mut bar, tabs) = bar(&["a", "b", "c", "d"]);
        let palette = Palette::default();
        let separator = |pixels: &[u32], x| at(pixels, x, 20) == pixel(SEPARATOR);
        let pixels = draw(&mut bar, &tabs);
        assert!(separator(&pixels, 404));
        assert!(separator(&pixels, 588));
        // The first one, the active one, goes to the second place, drawn
        // from 186 to 370: its gap, from 220 to 404, is empty.
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(250, 20));
        assert_eq!(order(&bar), [1, 0, 2, 3]);
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 200, 31), pixel(palette.background));
        assert_eq!(at(&pixels, 369, 31), pixel(palette.background));
        assert_eq!(at(&pixels, 370, 31), pixel(BAR));
        assert!(!separator(&pixels, 404));
        assert!(separator(&pixels, 588));
        // Over the next tab, it goes over it.
        bar.moved(&tabs, Point::new(330, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 449, 31), pixel(palette.background));
        assert!(!separator(&pixels, 404));
        // A tab that is not the active one looks as under the pointer.
        bar.capture_lost(&tabs);
        press(&mut bar, &tabs, Point::new(500, 20));
        bar.moved(&tabs, Point::new(510, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 500, 31), pixel(HOVERED_TAB));
    }

    // The drag of a group, and of a tab in and out of one (subphase 6.5).

    /// The left button goes down 3 pixels into the chip of the label of
    /// "build", from 171 to 218, in the row of `groups`: tab 0 from 36 to
    /// 163, the label from 163 to 226, tabs 1 and 2 to 480, tab 3 to 607,
    /// the red label from 607 to 643, and tab 4 to 770, all 127 wide.
    fn press_build(bar: &mut TabBar, tabs: &model::Window<String>) {
        assert_eq!(bar.layout().label(0), Some(Rect::new(171, 8, 218, 28)));
        assert_eq!(press(bar, tabs, Point::new(174, 18)), None);
    }

    #[test]
    fn the_left_button_drags_a_group_by_its_label_once_the_pointer_goes_past_the_threshold() {
        let (mut bar, mut tabs, build) = groups();
        press_build(&mut bar, &tabs);
        assert!(bar.is_pressed());
        damage(&mut bar);
        // Up to 4 pixels on either side of each axis, the group stays.
        for (x, y) in [(178, 18), (170, 22), (174, 14)] {
            bar.moved(&tabs, Point::new(x, y));
            assert!(!bar.is_dragging(), "{x}, {y}");
        }
        assert!(!bar.has_damage());
        // One more, and it drags the group, which the row shows collapsed,
        // with only its label, under the pointer at the same point; the
        // other tabs keep their width, and those after the group go where
        // its tabs were. The whole bar is drawn again, and the pointer
        // highlights nothing.
        bar.moved(&tabs, Point::new(179, 18));
        assert!(bar.is_dragging());
        assert_eq!(bar.hover, None);
        assert_eq!(bar.layout().dragged_group(), Some(0));
        assert_eq!(order(&bar), [0, 3, 4]);
        assert!(!bar.layout().shows(1) && !bar.layout().shows(2));
        assert_eq!(bar.layout().label(0), Some(Rect::new(176, 8, 223, 28)));
        assert_eq!(bar.layout().tab(0), Rect::new(36, 4, 163, 32));
        assert_eq!(bar.layout().tab(3), Rect::new(226, 4, 353, 32));
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(
            bar.layout().drop_after(),
            Some(Item::Tab {
                index: 0,
                group: None
            })
        );
        // Lighter than its colour, and over the tab that makes room for it.
        let blue = group_color(GroupColor::Blue);
        let lighter = pixel(blue.mix(Rgb::WHITE, LABEL_HOVERED));
        let pixels = draw(&mut bar, &tabs);
        let (x, y) = left_middle(bar.layout().label(0).unwrap(), 1);
        assert_eq!(at(&pixels, x, y), lighter);
        bar.moved(&tabs, Point::new(250, 18));
        assert_eq!(bar.layout().tab(3), Rect::new(163, 4, 290, 32));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 249, 18), lighter);
        // After tab 3, its gap from 290 to 353: the tabs move the group
        // there, its first tab to the third place, and the bar takes their
        // row again, with the group expanded and the tabs with their width,
        // draws the whole bar again, and highlights the label.
        bar.moved(&tabs, Point::new(301, 18));
        assert_eq!(
            bar.layout().drop_after(),
            Some(Item::Tab {
                index: 3,
                group: None
            })
        );
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(build, 2))
        );
        assert!(!bar.is_pressed());
        tabs.move_group(build, 2).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(order(&bar), [0, 1, 2, 3, 4]);
        assert_eq!(bar.layout().label(0), Some(Rect::new(298, 8, 345, 28)));
        assert_eq!(bar.layout().tab(2), Rect::new(353, 4, 480, 32));
        assert_eq!(bar.hover, Some(Target::Label(build)));
    }

    #[test]
    fn a_dragged_group_stays_in_its_place_while_the_other_tabs_keep_their_width() {
        // Seven tabs of 100 pixels, four of them in a group after the first
        // two, whose label goes from 236 to 272. Collapsed, the group leaves
        // room for wider tabs, but they keep their width while the pointer
        // drags it: the label stays under the pointer, and its gap in its
        // place, after the second tab, so a button that goes up there moves
        // nothing (subphase 6.5, third form).
        let (mut bar, mut tabs) = bar(&["a", "b", "c", "d", "e", "f", "g"]);
        let group = tabs.new_group(id(&tabs, 2)).unwrap();
        for index in 3..6 {
            tabs.add_to_group(id(&tabs, index), group).unwrap();
        }
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().label(0), Some(Rect::new(244, 8, 264, 28)));
        press(&mut bar, &tabs, Point::new(254, 18));
        bar.moved(&tabs, Point::new(259, 18));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab_width(), 100);
        assert_eq!(bar.layout().label(0), Some(Rect::new(249, 8, 269, 28)));
        assert_eq!(bar.layout().tab(6), Rect::new(272, 4, 372, 32));
        assert_eq!(
            bar.layout().drop_after(),
            Some(Item::Tab {
                index: 1,
                group: None
            })
        );
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // The group is shown expanded again, as it was.
        assert_eq!(bar.layout().label(0), Some(Rect::new(244, 8, 264, 28)));
        assert_eq!(bar.layout().tab(6), Rect::new(672, 4, 772, 32));
    }

    #[test]
    fn a_press_on_a_label_is_still_a_click_once_the_window_moves_or_changes_scale() {
        // Within the threshold, the button that goes up on the label
        // collapses or expands its group.
        let (mut bar, tabs, build) = groups();
        press_build(&mut bar, &tabs);
        bar.moved(&tabs, Point::new(178, 18));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ToggleGroup(build))
        );
        // The window moves first: nothing moves, but the button that goes up
        // on the label still collapses or expands it, and elsewhere nothing.
        press_build(&mut bar, &tabs);
        bar.window_moved();
        bar.moved(&tabs, Point::new(300, 18));
        assert!(!bar.is_dragging());
        assert!(bar.is_pressed());
        assert_eq!(bar.layout().label(0), Some(Rect::new(171, 8, 218, 28)));
        bar.moved(&tabs, Point::new(200, 18));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ToggleGroup(build))
        );
        press_build(&mut bar, &tabs);
        bar.window_moved();
        bar.moved(&tabs, Point::new(300, 18));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // A group that the button drags goes on, under the pointer.
        press_build(&mut bar, &tabs);
        bar.moved(&tabs, Point::new(179, 18));
        bar.window_moved();
        bar.moved(&tabs, Point::new(200, 18));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().label(0).unwrap().left, 197);
        bar.capture_lost(&tabs);
        // Once the window has another scale, the press drags nothing, but
        // is still a click.
        press_build(&mut bar, &tabs);
        bar.set_dpi(144, &tabs);
        let chip = bar.layout().label(0).unwrap();
        bar.moved(&tabs, Point::new(chip.left + 200, chip.top + 10));
        assert!(!bar.is_dragging());
        let (x, y) = left_middle(chip, 3);
        bar.moved(&tabs, Point::new(x as i32, y as i32));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ToggleGroup(build))
        );
    }

    #[test]
    fn esc_and_the_loss_of_the_mouse_put_the_dragged_group_back() {
        let (mut bar, tabs, build) = groups();
        // Before the threshold, there is nothing to put back.
        press_build(&mut bar, &tabs);
        assert!(!bar.cancel_drag(&tabs));
        assert!(bar.is_pressed());
        bar.moved(&tabs, Point::new(301, 18));
        assert!(bar.is_dragging());
        damage(&mut bar);
        // Esc: the group is shown expanded again, where it was, and the
        // whole bar is drawn again; the pointer highlights what it is on.
        assert!(bar.cancel_drag(&tabs));
        assert!(!bar.is_dragging());
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(order(&bar), [0, 1, 2, 3, 4]);
        assert_eq!(bar.layout().label(0), Some(Rect::new(171, 8, 218, 28)));
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 1))));
        // Until the button goes up, nothing moves, and on the label, it
        // collapses nothing.
        assert!(bar.is_pressed());
        bar.moved(&tabs, Point::new(174, 18));
        assert!(!bar.is_dragging());
        assert_eq!(bar.hover, Some(Target::Label(build)));
        assert!(!bar.cancel_drag(&tabs));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // The loss of the mouse puts it back too, and ends the press.
        press_build(&mut bar, &tabs);
        bar.moved(&tabs, Point::new(301, 18));
        damage(&mut bar);
        bar.capture_lost(&tabs);
        assert!(!bar.is_pressed());
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(order(&bar), [0, 1, 2, 3, 4]);
        assert_eq!(damage(&mut bar), [WHOLE]);
        // Lost before the threshold, only the label is drawn again, no
        // longer pressed.
        press_build(&mut bar, &tabs);
        damage(&mut bar);
        bar.capture_lost(&tabs);
        assert!(!bar.is_pressed());
        assert_eq!(damage(&mut bar), [Rect::new(163, 0, 226, 32)]);
    }

    #[test]
    fn a_pressed_label_is_lit() {
        // Pressed, the label is as lit as under the pointer, until a drag
        // starts, or the button goes up.
        let (mut bar, tabs, _) = groups();
        let blue = group_color(GroupColor::Blue);
        let lighter = pixel(blue.mix(Rgb::WHITE, LABEL_HOVERED));
        press_build(&mut bar, &tabs);
        let pixels = draw(&mut bar, &tabs);
        let (x, y) = left_middle(bar.layout().label(0).unwrap(), 1);
        assert_eq!(at(&pixels, x, y), lighter);
        bar.window_moved();
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, x, y), lighter);
        // Not while the button is down on another label.
        bar.up(&tabs, Button::Left);
        let red = bar.layout().label(1).unwrap();
        let (x, y) = left_middle(red, 1);
        bar.moved(&tabs, Point::new(x as i32, y as i32));
        down(&mut bar, &tabs, Button::Left);
        let (x, y) = left_middle(bar.layout().label(0).unwrap(), 1);
        bar.hover = Some(Target::Label(tabs.groups()[0].id()));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, x, y), pixel(blue));
    }

    #[test]
    fn the_only_tab_of_a_group_drags_its_group_along() {
        // Tab 4, from 643 to 770, the only one of the red group, whose label
        // goes from 607: the button goes down 40 pixels into it, and the
        // pointer goes 5 to the left. The label goes along, before the tab,
        // and the group stays expanded.
        let (mut bar, mut tabs, _) = groups();
        let (git, red) = (id(&tabs, 4), tabs.groups()[1].id());
        assert_eq!(
            press(&mut bar, &tabs, Point::new(683, 20)),
            Some(TabAction::Activate(git))
        );
        bar.moved(&tabs, Point::new(678, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().dragged(), Some(4));
        assert_eq!(bar.layout().dragged_group(), Some(1));
        assert_eq!(bar.layout().tab(4), Rect::new(638, 4, 765, 32));
        assert_eq!(bar.layout().label(1), Some(Rect::new(610, 8, 630, 28)));
        // Back where it was, it moves nothing.
        bar.moved(&tabs, Point::new(683, 20));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // At the start of the row, the tabs move the group first, and the
        // bar takes their row again.
        press(&mut bar, &tabs, Point::new(683, 20));
        bar.moved(&tabs, Point::new(0, 20));
        assert_eq!(bar.layout().drop_after(), None);
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(red, 0))
        );
        tabs.move_group(red, 0).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().dragged(), None);
        assert_eq!(tabs.tabs()[0].id(), git);
        assert_eq!(tabs.groups()[0].id(), red);
        assert_eq!(bar.layout().label(0), Some(Rect::new(44, 8, 64, 28)));
        assert_eq!(bar.layout().tab(0), Rect::new(72, 4, 199, 32));
        // Collapsed, with that tab shown, and no counter: the tab drags the
        // group too, which stays collapsed, to the end of the row.
        tabs.activate(git).unwrap();
        tabs.collapse_group(red).unwrap();
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout().counter(0), None);
        let tab = bar.layout().tab(0);
        press(&mut bar, &tabs, Point::new(tab.left + 40, 20));
        bar.moved(&tabs, Point::new(2000, 20));
        assert_eq!(bar.layout().dragged_group(), Some(0));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(red, 4))
        );
    }

    #[test]
    fn a_tab_goes_into_a_group_once_it_leans_a_quarter_of_its_width_into_it() {
        // Tab 3, from 480 to 607, just after "build": the button goes down
        // 60 pixels into it. 30 pixels to the left, it is not yet a quarter
        // of its width, 31, into the group.
        let (mut bar, mut tabs, build) = groups();
        let ssh = id(&tabs, 3);
        press(&mut bar, &tabs, Point::new(540, 20));
        bar.moved(&tabs, Point::new(510, 20));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab(3).left, 450);
        assert_eq!(bar.layout().dragged_into(), None);
        assert_eq!(bar.layout().line(0).unwrap().right, 480);
        // A pixel more, and it is in it: the line of the group goes on below
        // it, as far as it is drawn.
        bar.moved(&tabs, Point::new(509, 20));
        assert_eq!(bar.layout().dragged_into(), Some(0));
        assert_eq!(bar.layout().line(0).unwrap().right, 576);
        // Back where it was, it stays in it, until its left side passes the
        // end of the group.
        bar.moved(&tabs, Point::new(540, 20));
        assert_eq!(bar.layout().dragged_into(), Some(0));
        bar.moved(&tabs, Point::new(541, 20));
        assert_eq!(bar.layout().dragged_into(), None);
        // In it again, and the button goes up: the tabs move it into
        // "build", in the same place.
        bar.moved(&tabs, Point::new(509, 20));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(ssh, 3, Some(build)))
        );
        tabs.move_tab_into(ssh, 3, Some(build)).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(tabs.tabs()[3].group(), Some(build));
        assert_eq!(bar.layout().line(0).unwrap().right, 607);
    }

    #[test]
    fn a_tab_leaves_its_group_once_its_left_side_passes_the_end_of_the_group() {
        // Tab 2, the last of "build", from 353 to 480: 5 pixels to the right,
        // it is out of the group, in the same place.
        let (mut bar, mut tabs, _) = groups();
        let wsl = id(&tabs, 2);
        press(&mut bar, &tabs, Point::new(400, 20));
        bar.moved(&tabs, Point::new(405, 20));
        assert_eq!(bar.layout().dragged_into(), None);
        assert_eq!(bar.layout().line(0).unwrap().right, 353);
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(wsl, 2, None))
        );
        tabs.move_tab_into(wsl, 2, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(tabs.tabs()[2].group(), None);
        // Tab 1, the first of the group, from 226 to 353, before its label:
        // out of it too.
        let (mut bar, tabs, _) = groups();
        let cmd = id(&tabs, 1);
        press(&mut bar, &tabs, Point::new(290, 20));
        bar.moved(&tabs, Point::new(227, 20));
        assert_eq!(
            bar.layout().drop_after(),
            Some(Item::Tab {
                index: 0,
                group: None
            })
        );
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(cmd, 1, None))
        );
    }

    #[test]
    fn the_tab_that_is_shown_takes_the_stroke_of_the_group_where_it_is_dragged() {
        // Tab 3, the one that is shown, dragged into "build": the stroke of
        // its colour on its sides and its top, over the line of the group.
        let (mut bar, mut tabs, _) = groups();
        tabs.activate(id(&tabs, 3)).unwrap();
        bar.shown();
        bar.settle(&tabs);
        let blue = group_color(GroupColor::Blue);
        let background = Palette::default().background;
        press(&mut bar, &tabs, Point::new(540, 20));
        bar.moved(&tabs, Point::new(509, 20));
        let pixels = draw(&mut bar, &tabs);
        for (x, y) in [(449, 20), (450, 31), (509, 4), (575, 20)] {
            assert_eq!(at(&pixels, x, y), pixel(blue), "at ({x}, {y})");
        }
        assert_eq!(at(&pixels, 509, 30), pixel(background));
        // Out of it, none, once its left side passes the end of the group,
        // and the line of the group ends before it.
        bar.moved(&tabs, Point::new(541, 20));
        let pixels = draw(&mut bar, &tabs);
        for (x, y) in [(481, 20), (541, 4), (541, 30)] {
            assert_eq!(at(&pixels, x, y), pixel(background), "at ({x}, {y})");
        }
        assert_eq!(at(&pixels, 479, 30), pixel(blue));
        // Tab 2, the one that is shown, in "build", out of it: no stroke,
        // and the line ends at tab 1.
        bar.capture_lost(&tabs);
        tabs.activate(id(&tabs, 2)).unwrap();
        bar.shown();
        bar.settle(&tabs);
        press(&mut bar, &tabs, Point::new(400, 20));
        bar.moved(&tabs, Point::new(405, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 358, 20), pixel(background));
        assert_eq!(at(&pixels, 352, 30), pixel(blue));
        assert_eq!(at(&pixels, 420, 30), pixel(background));
    }

    #[test]
    fn another_tab_dragged_into_a_group_has_its_line_below_it() {
        // Tab 3, not the one that is shown, dragged into "build": the line
        // of the group goes on below it, over its colour.
        let (mut bar, tabs, _) = groups();
        let blue = group_color(GroupColor::Blue);
        press(&mut bar, &tabs, Point::new(540, 20));
        bar.moved(&tabs, Point::new(510, 20));
        let pixels = draw(&mut bar, &tabs);
        assert_eq!(at(&pixels, 510, 30), pixel(HOVERED_TAB));
        bar.moved(&tabs, Point::new(509, 20));
        let pixels = draw(&mut bar, &tabs);
        for (x, y) in [(449, 29), (509, 30), (575, 29)] {
            assert_eq!(at(&pixels, x, y), pixel(blue), "at ({x}, {y})");
        }
        assert_eq!(at(&pixels, 509, 28), pixel(HOVERED_TAB));
        assert_eq!(at(&pixels, 509, 31), pixel(HOVERED_TAB));
    }

    #[test]
    fn the_active_tab_of_a_collapsed_group_can_leave_it() {
        // "build" collapsed with tab 1 shown: tab 0 from 36 to 184, the
        // label from 184, tab 1 from 247 to 395, the counter to 437, tab 3
        // to 585, the red label, and tab 4. The button goes down 53 pixels
        // into tab 1.
        let (mut bar, mut tabs, build) = groups();
        let cmd = id(&tabs, 1);
        tabs.activate(cmd).unwrap();
        tabs.collapse_group(build).unwrap();
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout().tab(1), Rect::new(247, 4, 395, 32));
        // Between the label and the counter, it is in its group, where it
        // was: dropped there, it moves nothing.
        press(&mut bar, &tabs, Point::new(300, 20));
        bar.moved(&tabs, Point::new(310, 20));
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(bar.layout().dragged_into(), Some(0));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // After tab 3, out of the group, whose counter stays until the
        // button goes up: the tabs move it there.
        press(&mut bar, &tabs, Point::new(300, 20));
        bar.moved(&tabs, Point::new(490, 20));
        assert_eq!(
            bar.layout().drop_after(),
            Some(Item::Tab {
                index: 3,
                group: None
            })
        );
        assert_eq!(bar.layout().dragged_into(), None);
        assert!(bar.layout().counter(0).is_some());
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(cmd, 3, None))
        );
        tabs.move_tab_into(cmd, 3, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(tabs.tabs()[3].group(), None);
        assert!(!bar.layout().shows(1));
        assert_eq!(bar.layout().counter(0), None);
        // And before the label, out of it too.
        let (mut bar, mut tabs, build) = groups();
        let cmd = id(&tabs, 1);
        tabs.activate(cmd).unwrap();
        tabs.collapse_group(build).unwrap();
        bar.groups_changed(&tabs);
        press(&mut bar, &tabs, Point::new(300, 20));
        bar.moved(&tabs, Point::new(237, 20));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(cmd, 1, None))
        );
    }

    #[test]
    fn a_label_that_the_strip_cuts_comes_into_view_when_its_drag_starts() {
        // Ten tabs of 100, the fourth and the fifth in a group: its label
        // from 360 to 396 in the row. The wheel scrolls the strip, from 60,
        // 318 pixels: the chip of the label goes from 50 to 70, and the
        // strip cuts it. The button goes down on it 2 pixels into the strip,
        // and the pointer goes 5 to the right: the strip scrolls to show the
        // label whole, from 60, and the pointer keeps the point of the label
        // where the button went down, in the margin before its chip, which
        // does not push it.
        let (mut bar, mut tabs) = many(10);
        let group = tabs.new_group(id(&tabs, 3)).unwrap();
        tabs.add_to_group(id(&tabs, 4), group).unwrap();
        bar.tabs_changed(&tabs);
        bar.settle(&tabs);
        for delta in [-120, -120, -120, -60] {
            bar.wheel(&tabs, delta, false);
        }
        assert_eq!(bar.layout().scroll(), 318);
        assert_eq!(bar.layout().label(0), Some(Rect::new(50, 8, 70, 28)));
        press(&mut bar, &tabs, Point::new(62, 18));
        damage(&mut bar);
        bar.moved(&tabs, Point::new(67, 18));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().scroll(), 300);
        assert_eq!(bar.layout().label(0), Some(Rect::new(73, 8, 93, 28)));
        assert_eq!(bar.layout().pushed(), None);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn the_pointer_takes_the_nearest_point_of_a_label_that_went_away_before_its_drag() {
        // Three tabs of 233, a group on the third: its label from 502 to
        // 538, its chip from 510 to 530. The button goes down 10 pixels into
        // the chip, and two tabs open before the pointer moves: five tabs of
        // 140, the label from 316 to 352, far on the left of the pointer.
        // Past the threshold, the pointer takes the last pixel of the label,
        // in the margin after its chip.
        let (mut bar, mut tabs) = three();
        tabs.new_group(id(&tabs, 2)).unwrap();
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().label(0), Some(Rect::new(510, 8, 530, 28)));
        press(&mut bar, &tabs, Point::new(520, 18));
        for name in ["d", "e"] {
            tabs.open(name.to_owned());
        }
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().label(0), Some(Rect::new(324, 8, 344, 28)));
        bar.moved(&tabs, Point::new(525, 18));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().label(0), Some(Rect::new(498, 8, 518, 28)));
        // And its first pixel, in the margin before its chip, if it went
        // away on the right: the two tabs close again.
        let (mut wide, mut tabs) = many(5);
        tabs.new_group(id(&tabs, 2)).unwrap();
        wide.tabs_changed(&tabs);
        assert_eq!(wide.layout().label(0), Some(Rect::new(324, 8, 344, 28)));
        press(&mut wide, &tabs, Point::new(330, 18));
        for index in [4, 3] {
            assert!(tabs.close(id(&tabs, index)).is_ok());
        }
        wide.tabs_changed(&tabs);
        wide.moved(&tabs, Point::new(335, 18));
        assert!(wide.is_dragging());
        assert_eq!(wide.layout().label(0), Some(Rect::new(343, 8, 363, 28)));
    }

    #[test]
    fn the_strip_scrolls_while_the_pointer_pushes_the_dragged_group() {
        // The label of the group of the fourth and the fifth tabs, from 360
        // to 396, pushed against the right side of the strip: the strip
        // scrolls at once the rest of the item that it cuts, 12 pixels, and
        // another item after each 100 ms, the label too, as its gap follows
        // it, until the end of the row that the collapsed group leaves, 836
        // pixels, as wide as the strip and 148.
        let (mut bar, mut tabs) = many(10);
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        let group = tabs.new_group(id(&tabs, 3)).unwrap();
        tabs.add_to_group(id(&tabs, 4), group).unwrap();
        bar.tabs_changed(&tabs);
        bar.settle(&tabs);
        press(&mut bar, &tabs, Point::new(378, 18));
        bar.moved(&tabs, Point::new(900, 200));
        assert_eq!(bar.layout().pushed(), Some(Side::Right));
        assert_eq!(bar.tick(&tabs, now), Some(now + 100 * ms));
        assert_eq!(bar.layout().scroll(), 12);
        assert_eq!(bar.tick(&tabs, now + 50 * ms), Some(now + 100 * ms));
        assert_eq!(bar.tick(&tabs, now + 100 * ms), Some(now + 200 * ms));
        assert_eq!(bar.layout().scroll(), 48);
        assert_eq!(bar.tick(&tabs, now + 200 * ms), None);
        assert_eq!(bar.layout().scroll(), 148);
        // Back against the left side, it scrolls back the rest of the item
        // that it cuts there, to 136; in the strip, it stops.
        bar.moved(&tabs, Point::new(0, 200));
        assert_eq!(bar.tick(&tabs, now + 210 * ms), Some(now + 310 * ms));
        assert_eq!(bar.layout().scroll(), 136);
        bar.moved(&tabs, Point::new(400, 200));
        assert_eq!(bar.tick(&tabs, now + 310 * ms), None);
        assert_eq!(bar.layout().scroll(), 136);
    }

    #[test]
    fn the_pointer_keeps_its_point_of_the_dragged_label_at_another_scale() {
        // A group of the first tab, without a name: its chip from 44 to 64.
        // The button goes down 10 pixels into it, at 100 %.
        let (mut bar, mut tabs) = three();
        tabs.new_group(id(&tabs, 0)).unwrap();
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().label(0), Some(Rect::new(44, 8, 64, 28)));
        press(&mut bar, &tabs, Point::new(54, 18));
        bar.moved(&tabs, Point::new(200, 18));
        assert_eq!(bar.layout().label(0).unwrap().left, 190);
        // At 150 %, 15 pixels into it.
        bar.set_dpi(144, &tabs);
        bar.moved(&tabs, Point::new(250, 18));
        assert_eq!(bar.layout().label(0).unwrap().left, 235);
        // And at 100 % again, 10.
        bar.set_dpi(96, &tabs);
        bar.moved(&tabs, Point::new(150, 18));
        assert_eq!(bar.layout().label(0).unwrap().left, 140);
    }

    #[test]
    fn the_tabs_that_keep_their_width_keep_it_while_a_group_is_dragged_and_once_it_is_dropped() {
        // The first tab closes with the mouse, and the others keep their
        // width, 127: the label of "build" from 36, its chip from 44 to 91.
        // They keep it while the group is dragged, also once the pointer
        // leaves the window, which Windows says while meiga holds the mouse;
        // and once the group goes after "ssh", until the pointer leaves the
        // bar: then (736 - 63 - 36) / 4.
        let (mut bar, mut tabs, build) = groups();
        let close = bar.layout().close(0).unwrap();
        bar.moved(&tabs, Point::new(close.left + 12, close.top + 12));
        close_with_mouse(&mut bar, &mut tabs, 0);
        assert!(bar.frozen);
        assert_eq!(bar.layout().label(0), Some(Rect::new(44, 8, 91, 28)));
        press(&mut bar, &tabs, Point::new(47, 18));
        bar.moved(&tabs, Point::new(174, 18));
        assert_eq!(bar.layout().tab_width(), 127);
        bar.left(&tabs);
        assert!(bar.is_dragging());
        assert!(bar.frozen);
        assert_eq!(bar.layout().tab_width(), 127);
        bar.moved(&tabs, Point::new(174, 18));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(build, 1))
        );
        tabs.move_group(build, 1).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().tab_width(), 127);
        bar.left(&tabs);
        assert_eq!(bar.layout().tab_width(), 159);
    }

    #[test]
    fn a_group_that_goes_away_is_no_longer_dragged() {
        // A shortcut ungroups "build" while the pointer drags it: the drag
        // ends, the bar shows the tabs as they are, and nothing moves until
        // the button goes up.
        let (mut bar, mut tabs, build) = groups();
        press_build(&mut bar, &tabs);
        bar.moved(&tabs, Point::new(301, 18));
        assert!(bar.is_dragging());
        tabs.ungroup(build).unwrap();
        bar.groups_changed(&tabs);
        assert!(!bar.is_dragging());
        assert!(bar.is_pressed());
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(order(&bar), [0, 1, 2, 3, 4]);
        bar.moved(&tabs, Point::new(400, 18));
        assert!(!bar.is_dragging());
        assert_eq!(bar.up(&tabs, Button::Left), None);
        // Nor is one that goes away before the threshold.
        let (mut bar, mut tabs, build) = groups();
        press_build(&mut bar, &tabs);
        assert!(tabs.close_group(build).is_ok());
        bar.tabs_changed(&tabs);
        bar.moved(&tabs, Point::new(300, 18));
        assert!(!bar.is_dragging());
        assert!(bar.is_pressed());
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn the_tab_that_is_shown_comes_into_view_once_its_group_is_put_back_or_dropped() {
        // Ten tabs of 100, the first two in a group: its label from 60 to
        // 96, its chip from 68 to 88. The pointer pushes the label against
        // the right side of the strip, which scrolls to its end.
        let now = Instant::now();
        let ms = Duration::from_millis(1);
        let pushed = |shown: usize| {
            let (mut bar, mut tabs) = many(10);
            let group = tabs.new_group(id(&tabs, 0)).unwrap();
            tabs.add_to_group(id(&tabs, 1), group).unwrap();
            tabs.activate(id(&tabs, shown)).unwrap();
            bar.groups_changed(&tabs);
            assert_eq!(bar.layout().label(0), Some(Rect::new(68, 8, 88, 28)));
            press(&mut bar, &tabs, Point::new(70, 18));
            bar.moved(&tabs, Point::new(900, 200));
            for step in 0..4_u32 {
                bar.tick(&tabs, now + step * 100 * ms);
            }
            assert!(bar.layout().scroll() > 36);
            (bar, tabs, group)
        };
        // With the first tab shown, Esc puts the group back, and the strip
        // scrolls just enough to show the tab.
        let (mut bar, tabs, _) = pushed(0);
        assert!(bar.cancel_drag(&tabs));
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 36);
        // Dropped at the end, out of view once it is expanded again, it
        // comes into view there.
        let (mut bar, mut tabs, group) = pushed(0);
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(group, 8))
        );
        tabs.move_group(group, 8).unwrap();
        bar.tab_moved(&tabs);
        let tab = bar.layout().tab(8);
        assert!(tab.left >= 60 && tab.right <= 748, "{tab:?}");
        // With the last tab shown, out of the group and out of view, the
        // strip stays where the pointer pushed it.
        let (mut bar, tabs, _) = pushed(9);
        let scroll = bar.layout().scroll();
        assert!(bar.cancel_drag(&tabs));
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), scroll);
    }

    #[test]
    fn a_group_dropped_past_one_of_the_same_shape_is_no_longer_dragged() {
        // Two groups without a name, of a tab each, after the first tab:
        // tab 0 from 36 to 257, the first label to 293, tab 1 to 514, the
        // second label to 550, and tab 2 to 771. Tab 1, the only one of its
        // group, dragged past the other group: once the tabs move its group
        // there, the row has the same items as before, which mean other
        // tabs now. The bar takes it again, which draws the whole bar, and
        // the next drag drags only what the button goes down on.
        let (mut bar, mut tabs) = three();
        let first = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.new_group(id(&tabs, 2)).unwrap();
        bar.tabs_changed(&tabs);
        assert_eq!(bar.layout().tab(1), Rect::new(293, 4, 514, 32));
        assert_eq!(bar.layout().tab(2), Rect::new(550, 4, 771, 32));
        press(&mut bar, &tabs, Point::new(350, 20));
        bar.moved(&tabs, Point::new(607, 20));
        assert_eq!(bar.layout().dragged_group(), Some(0));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(first, 2))
        );
        tabs.move_group(first, 2).unwrap();
        damage(&mut bar);
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().dragged(), None);
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.layout().tab(1), Rect::new(293, 4, 514, 32));
        press(&mut bar, &tabs, Point::new(100, 20));
        bar.moved(&tabs, Point::new(110, 20));
        assert_eq!(bar.layout().dragged(), Some(0));
        assert_eq!(bar.layout().dragged_group(), None);
        // And two collapsed groups without the tab that is shown: the label
        // of the first one, from 276 to 312, dragged past the other one,
        // to 348.
        let (mut bar, mut tabs) = three();
        let first = tabs.new_group(id(&tabs, 1)).unwrap();
        let second = tabs.new_group(id(&tabs, 2)).unwrap();
        tabs.collapse_group(first).unwrap();
        tabs.collapse_group(second).unwrap();
        bar.groups_changed(&tabs);
        assert_eq!(bar.layout().label(0), Some(Rect::new(284, 8, 304, 28)));
        assert_eq!(bar.layout().label(1), Some(Rect::new(320, 8, 340, 28)));
        press(&mut bar, &tabs, Point::new(294, 18));
        bar.moved(&tabs, Point::new(330, 18));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(first, 2))
        );
        tabs.move_group(first, 2).unwrap();
        damage(&mut bar);
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().dragged_group(), None);
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert_eq!(bar.layout().label(1), Some(Rect::new(320, 8, 340, 28)));
    }

    #[test]
    fn the_other_tabs_keep_their_width_while_a_group_is_dragged_and_the_row_changes() {
        // "build" dragged by its label: the other tabs keep their width,
        // 127, also when the last tab closes by itself, with its group, and
        // when another tab opens, and the label stays under the pointer.
        let (mut bar, mut tabs, _) = groups();
        press_build(&mut bar, &tabs);
        bar.moved(&tabs, Point::new(179, 18));
        assert_eq!(bar.layout().tab_width(), 127);
        assert!(tabs.close(id(&tabs, 4)).is_ok());
        bar.tab_closed(&tabs, 4);
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab_width(), 127);
        assert_eq!(bar.layout().label(0), Some(Rect::new(176, 8, 223, 28)));
        tabs.open("top".to_owned());
        bar.tabs_changed(&tabs);
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab_width(), 127);
        assert_eq!(bar.layout().label(0), Some(Rect::new(176, 8, 223, 28)));
        // And when the groups change: the fourth tab, outside the groups,
        // goes into a new group, which is collapsed. Once the group is put
        // back, four tabs and two labels in 736 pixels: (736 - 63 - 36) / 4.
        let other = tabs.new_group(id(&tabs, 3)).unwrap();
        tabs.collapse_group(other).unwrap();
        bar.groups_changed(&tabs);
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab_width(), 127);
        assert!(bar.cancel_drag(&tabs));
        assert_eq!(bar.layout().tab_width(), 159);
    }

    #[test]
    fn the_label_of_a_dragged_group_shows_the_indicator_of_the_tab_that_is_shown_too() {
        // The group "ab" of the second and the third tabs, and the second one
        // shown, whose program ended: while the label drags the group, which
        // hides that tab too, the label shows its cross before the name, and
        // no longer once the group is put back.
        let mut tabs = model::Window::new(Marked("pwsh", None));
        tabs.open(Marked("cmd", Some(Indicator::Ended)));
        tabs.open(Marked("wsl", None));
        let group = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.add_to_group(id(&tabs, 2), group).unwrap();
        tabs.rename_group(group, "ab").unwrap();
        tabs.activate(id(&tabs, 1)).unwrap();
        let mut bar = bar_of(&tabs);
        bar.tabs_changed(&tabs);
        let cell = bar.cell().width;
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 2 * cell);
        let chip = bar.layout().label(0).unwrap();
        let (x, y) = left_middle(chip, 3);
        bar.moved(&tabs, Point::new(x as i32, y as i32));
        down(&mut bar, &tabs, Button::Left);
        bar.moved(&tabs, Point::new(x as i32 + 5, y as i32));
        assert!(bar.is_dragging());
        assert!(!bar.layout().shows(1));
        // The cross, a blank cell and the name.
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 4 * cell);
        assert_eq!(bar.hidden[0], Some(Indicator::Ended));
        // So they are drawn on the lighter chip: nothing in the blank cell.
        let pixels = draw(&mut bar, &tabs);
        let lighter = group_color(GroupColor::Blue).mix(Rgb::WHITE, LABEL_HOVERED);
        let text = bar.layout().label_text(0).unwrap();
        let cells = |from: u32, to: u32| Rect {
            left: text.left + (from * cell) as i32,
            right: text.left + (to * cell) as i32,
            ..text
        };
        assert!(text_in(&pixels, cells(0, 1), GROUP_TEXT, lighter));
        let blank = cells(1, 2);
        for y in blank.top..blank.bottom {
            for x in blank.left..blank.right {
                assert_eq!(at(&pixels, x as usize, y as usize), pixel(lighter));
            }
        }
        assert!(text_in(&pixels, cells(2, 4), GROUP_TEXT, lighter));
        assert!(bar.cancel_drag(&tabs));
        assert_eq!(bar.layout().label_text(0).unwrap().width(), 2 * cell);
        assert_eq!(bar.hidden[0], None);
    }

    // The tabs in a column (subphase 10.4, ADR 0069).

    /// The column of the tests: 200 pixels wide, from the bar, which ends at
    /// 32, to the bottom of the window.
    const COLUMN: Rect = Rect::new(0, 32, 200, 600);

    /// The tabs go in that column, with their folders below their titles if
    /// `folders`.
    const fn in_column(folders: bool) -> config::Tabs {
        config::Tabs {
            layout: config::TabLayout::Vertical,
            folders,
            width: 200,
        }
    }

    /// The tabs of [`bar`], in the column: the one at `n`, 28 pixels high,
    /// from 36 + 32 `n`.
    fn column(programs: &[&str]) -> (TabBar, model::Window<String>) {
        let (_, tabs) = bar(programs);
        (bar_with(&tabs, in_column(false)), tabs)
    }

    /// The tabs of [`groups`], in the column: tab 0 from 36, the label
    /// "build" from 72, tabs 1 and 2 from 100 and from 132, 10 pixels
    /// further in, tab 3 from 164, the red label from 200, and tab 4 from
    /// 228.
    fn column_of_groups() -> (TabBar, model::Window<String>, GroupId) {
        let (_, tabs, build) = groups();
        let mut bar = bar_with(&tabs, in_column(false));
        bar.tabs_changed(&tabs);
        (bar, tabs, build)
    }

    #[test]
    fn a_column_shows_its_tabs_with_their_four_corners_round() {
        let (mut bar, tabs) = column(&["pwsh", "cmd", "wsl"]);
        let palette = Palette::default();
        bar.moved(&tabs, Point::new(20, 80));
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 1))));
        let pixels = draw(&mut bar, &tabs);
        // The one that is shown, the one under the pointer, and another one:
        // with nothing else around them, as the separators of the bar.
        for (index, name, background, color) in [
            (0, "pwsh", palette.background, palette.foreground),
            (1, "cmd", HOVERED_TAB, HOVERED_TEXT),
            (2, "wsl", BAR, TEXT),
        ] {
            let tab = bar.layout().tab(index);
            let top = 36 + 32 * index as i32;
            assert_eq!(tab, Rect::new(4, top, 196, top + 28));
            let title = Rect::new(12, top, 168, top + 28);
            let cross = bar.layout().cross(index).unwrap();
            let place = Rect::new(0, top - 2, 200, top + 30);
            assert!(
                shows(&mut bar, &pixels, place, BAR, |bar, canvas| {
                    canvas.fill_rounded(tab, 6, background, BAR);
                    write(bar, canvas, name, (title, tab), color, background);
                    draw_diagonals(canvas, cross, 1, color);
                }),
                "{name}"
            );
        }
        // The rest of the column is empty, and the terminal is not the bar's.
        assert!((132..600).all(|y| at(&pixels, 100, y) == pixel(BAR)));
        assert!((32..600).all(|y| at(&pixels, 200, y) == 0));
        assert!(bar.contains(Point::new(199, 599)));
        assert!(!bar.contains(Point::new(200, 300)));
    }

    #[test]
    fn the_mouse_does_the_same_with_the_tabs_of_the_column() {
        let (mut bar, mut tabs) = column(&["pwsh", "cmd", "wsl"]);
        let second = id(&tabs, 1);
        // The whole row is its tab, also on its sides.
        assert!(bar.moved(&tabs, Point::new(1, 80)));
        assert_eq!(damage(&mut bar), [Rect::new(0, 66, 200, 98)]);
        assert_eq!(
            down(&mut bar, &tabs, Button::Left),
            Some(TabAction::Activate(second))
        );
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert_eq!(
            bar.up(&tabs, Button::Right),
            Some(TabAction::Menu(second, Point::new(1, 80)))
        );
        bar.moved(&tabs, Point::new(180, 82));
        close_with_mouse(&mut bar, &mut tabs, 1);
        // The next one goes where it was, under the pointer.
        assert_eq!(bar.hover, Some(Target::Close(id(&tabs, 1))));
        // Below the last one there is nothing: no button, nor the window,
        // which the bar drags.
        bar.moved(&tabs, Point::new(100, 300));
        assert_eq!(bar.hover, None);
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(!bar.is_pressed());
    }

    #[test]
    fn the_bar_shows_the_title_of_the_tab_that_is_shown_above_the_column() {
        let (mut bar, tabs) = column(&["pwsh", "cmd"]);
        let title = Rect::new(96, 4, 873, 32);
        let around = Rect::new(88, 0, 877, 32);
        // Without the focus, as dim as the glyphs of the buttons of the
        // window.
        for (focused, color) in [(false, INACTIVE_GLYPH), (true, TEXT)] {
            bar.set_focused(focused);
            let pixels = draw(&mut bar, &tabs);
            assert!(shows(&mut bar, &pixels, around, BAR, |bar, canvas| {
                write(bar, canvas, "pwsh", (title, title), color, BAR);
            }));
        }
        damage(&mut bar);
        bar.set_focused(false);
        assert_eq!(damage(&mut bar), [Rect::new(941, 0, 1079, 32), title]);
        // Its own title draws it again, and the one of another tab does not.
        bar.label_changed(0, true);
        assert_eq!(damage(&mut bar), [Rect::new(12, 36, 168, 64), title]);
        bar.label_changed(1, false);
        assert_eq!(damage(&mut bar), [Rect::new(12, 68, 168, 96)]);
        // The title bar of Windows has the title already.
        let system = Frame {
            buttons: false,
            ..MAXIMIZED
        };
        bar.set_frame(system, &tabs);
        let pixels = draw(&mut bar, &tabs);
        assert!(shows(&mut bar, &pixels, around, BAR, |_, _| {}));
        damage(&mut bar);
        bar.label_changed(0, true);
        assert_eq!(damage(&mut bar), [Rect::new(12, 36, 168, 64)]);
    }

    /// A tab with its title, its indicator and the folder of its shell.
    struct Placed(&'static str, Option<Indicator>, Option<&'static str>);

    impl Label for Placed {
        fn label(&self) -> &str {
            self.0
        }

        fn indicator(&self) -> Option<Indicator> {
            self.1
        }

        fn folder(&self) -> Option<&str> {
            self.2
        }
    }

    /// Three tabs in the column with their folders: the one at `n`, 44
    /// pixels high, from 36 + 48 `n`. The folder of the second one is longer
    /// than its room, and the third one does not know its own.
    fn folders() -> (TabBar, model::Window<Placed>) {
        let mut tabs = model::Window::new(Placed("vim", None, Some(r"~\src")));
        let long = r"C:\Users\ana\source\repos\meiga";
        tabs.open(Placed("cargo", Some(Indicator::Activity), Some(long)));
        tabs.open(Placed("ssh", None, None));
        (bar_with(&tabs, in_column(true)), tabs)
    }

    #[test]
    fn the_tabs_of_a_column_show_their_folders_below_their_titles() {
        let (mut bar, tabs) = folders();
        assert!(bar.shows_folders());
        for (_, theme) in theme::THEMES {
            let (ui, palette) = (theme.ui, &theme.palette);
            bar.set_ui(ui);
            let size = drawn(&bar);
            let mut pixels = vec![0; size.area() as usize];
            let mut canvas = Canvas::new(&mut pixels, size, 1079).unwrap();
            bar.draw(&mut canvas, &tabs, palette, None);
            for (top, title, folder, background, color) in [
                (36, "vim", r"~\src", palette.background, palette.foreground),
                (84, "cargo", r"…\source\repos\meiga", ui.bar, ui.tab_text),
            ] {
                // Dimmer than the title, but it still reads well.
                let ink = color.mix(background, FOLDER).readable_on(background);
                assert!(ink != color && ink.reads_on(background));
                let above = Rect::new(12, top + 4, 168, top + 22);
                let below = Rect::new(12, top + 22, 168, top + 40);
                assert!(
                    shows(&mut bar, &pixels, below, background, |bar, canvas| {
                        write(bar, canvas, folder, (below, below), ink, background);
                    }),
                    "{title}"
                );
                // After the indicator, if it has one, two cells in.
                let indicator = if title == "cargo" { 14 } else { 0 };
                let above = Rect {
                    left: above.left + indicator,
                    ..above
                };
                assert!(
                    shows(&mut bar, &pixels, above, background, |bar, canvas| {
                        write(bar, canvas, title, (above, above), color, background);
                    }),
                    "{title}"
                );
            }
            // Without a folder, its title is in the middle of both lines.
            let middle = Rect::new(12, 136, 168, 172);
            assert!(shows(&mut bar, &pixels, middle, ui.bar, |bar, canvas| {
                write(bar, canvas, "ssh", (middle, middle), ui.tab_text, ui.bar);
            }));
        }
        // Both lines are drawn again, as either may have changed.
        damage(&mut bar);
        bar.label_changed(1, false);
        assert_eq!(damage(&mut bar), [Rect::new(12, 88, 168, 124)]);
        // The name is edited in the line of the title.
        let text = |index: usize| bar.text_area(index, tabs.tabs()[index].content());
        assert_eq!(text(0), Rect::new(12, 40, 168, 58));
        assert_eq!(text(1), Rect::new(26, 88, 168, 106));
        // In the bar, the tabs have only their titles, whatever they say.
        bar.set_place(
            &tabs,
            config::Tabs {
                layout: config::TabLayout::Horizontal,
                ..in_column(true)
            },
        );
        assert!(!bar.shows_folders());
        // A tab that says nothing of its folder is as one without it.
        let (_, tabs) = self::bar(&["ssh"]);
        let mut bar = bar_with(&tabs, in_column(true));
        let pixels = draw(&mut bar, &tabs);
        let palette = Palette::default();
        let (ink, background) = (palette.foreground, palette.background);
        let middle = Rect::new(12, 40, 168, 76);
        assert!(shows(
            &mut bar,
            &pixels,
            middle,
            background,
            |bar, canvas| {
                write(bar, canvas, "ssh", (middle, middle), ink, background);
            }
        ));
    }

    #[test]
    fn a_column_without_room_for_its_tabs_scrolls_them_between_two_buttons() {
        let (_, tabs) = many(30);
        let mut bar = bar_with(&tabs, in_column(false));
        // At the first tab: the button at the top, which points up, is dim;
        // the one at the bottom points down, and the pointer is on it.
        bar.moved(&tabs, Point::new(100, 590));
        let pixels = draw(&mut bar, &tabs);
        let (up, down_) = ((96, 42), (96, 586));
        let ink = |(x, y): (usize, usize), color: Rgb, points: [(usize, usize); 4]| {
            points
                .iter()
                .all(|&(right, below)| at(&pixels, x + right, y + below) == pixel(color))
        };
        let (wide, narrow) = ([(0, 3), (7, 3)], [(3, 0), (4, 0)]);
        assert!(ink(
            up,
            DISABLED_TEXT,
            [wide[0], wide[1], narrow[0], narrow[1]]
        ));
        assert!(ink(up, BAR, [(0, 0), (7, 0), (3, 3), (4, 3)]));
        // Its two lines end at its tip.
        assert!([99, 100].iter().all(|&x| at(&pixels, x, 41) == pixel(BAR)));
        assert!(ink(down_, HOVERED_TEXT, [(0, 0), (7, 0), (3, 3), (4, 3)]));
        assert!(ink(
            down_,
            BUTTON_HOVERED,
            [wide[0], wide[1], narrow[0], narrow[1]]
        ));
        // A click brings the whole next tab, which the strip, from 56 to 576,
        // cut; and then the other button takes them back.
        assert_eq!(bar.layout().tab(16), Rect::new(4, 570, 196, 598));
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(bar.layout().tab(16), Rect::new(4, 546, 196, 574));
        // The tabs that the strip cuts are not drawn on the buttons.
        assert_eq!(bar.layout().tab(0), Rect::new(4, 34, 196, 62));
        let pixels = draw(&mut bar, &tabs);
        let background = pixel(Palette::default().background);
        assert!((32..56).all(|y| at(&pixels, 20, y) == pixel(BAR)));
        assert!((56..62).all(|y| at(&pixels, 20, y) == background));
        bar.moved(&tabs, Point::new(100, 40));
        down(&mut bar, &tabs, Button::Left);
        bar.up(&tabs, Button::Left);
        assert_eq!(bar.layout().scroll(), 0);
    }

    #[test]
    fn a_group_of_the_column_has_its_line_on_the_left_of_its_tabs() {
        let (mut bar, mut tabs, _) = column_of_groups();
        let palette = Palette::default();
        // Also beside the one that is shown, without a stroke around it.
        tabs.activate(id(&tabs, 1)).unwrap();
        bar.tabs_changed(&tabs);
        let pixels = draw(&mut bar, &tabs);
        let tab = Rect::new(14, 100, 196, 128);
        assert_eq!(bar.layout().tab(1), tab);
        let cross = bar.layout().cross(1).unwrap();
        let title = Rect::new(22, 100, 168, 128);
        let (ink, background) = (palette.foreground, palette.background);
        let place = Rect::new(0, 98, 200, 130);
        assert!(shows(&mut bar, &pixels, place, BAR, |bar, canvas| {
            let blue = group_color(GroupColor::Blue);
            canvas.fill(Rect::new(8, 100, 10, 130), blue);
            canvas.fill_rounded(tab, 6, background, BAR);
            write(bar, canvas, "cmd", (title, tab), ink, background);
            draw_diagonals(canvas, cross, 1, ink);
        }));
        // The menu of the group opens below its row.
        assert_eq!(bar.label_column(0), Rect::new(4, 66, 51, 98));
    }

    #[test]
    fn the_left_button_drags_a_tab_along_the_column() {
        let (mut bar, mut tabs) = column(&["pwsh", "cmd", "wsl"]);
        let first = id(&tabs, 0);
        press(&mut bar, &tabs, Point::new(50, 50));
        damage(&mut bar);
        bar.moved(&tabs, Point::new(50, 54));
        assert!(!bar.is_dragging());
        // Past the threshold, it goes up and down with the pointer, and not
        // to the sides.
        bar.moved(&tabs, Point::new(55, 55));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().tab(0), Rect::new(4, 41, 196, 69));
        bar.moved(&tabs, Point::new(150, 80));
        assert_eq!(bar.layout().tab(0), Rect::new(4, 66, 196, 94));
        assert_eq!(order(&bar), [1, 0, 2]);
        assert_eq!(bar.layout().tab(1), Rect::new(4, 36, 196, 64));
        // Over the terminal too, and it goes where its gap is.
        bar.moved(&tabs, Point::new(700, 90));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::Move(first, 1, None))
        );
        tabs.move_tab_into(first, 1, None).unwrap();
        bar.tab_moved(&tabs);
        assert_eq!(bar.layout().tab(1), Rect::new(4, 68, 196, 96));
        // Esc puts it back.
        press(&mut bar, &tabs, Point::new(50, 50));
        bar.moved(&tabs, Point::new(50, 120));
        assert_eq!(order(&bar), [1, 2, 0]);
        assert!(bar.cancel_drag(&tabs));
        assert_eq!(order(&bar), [0, 1, 2]);
        assert_eq!(bar.up(&tabs, Button::Left), None);
    }

    #[test]
    fn the_left_button_drags_a_group_along_the_column_by_its_label() {
        let (mut bar, tabs, build) = column_of_groups();
        // 3 pixels below the top of its label, from 72 to 92: collapsed while
        // it is dragged, it keeps that point under the pointer.
        press(&mut bar, &tabs, Point::new(20, 75));
        bar.moved(&tabs, Point::new(20, 80));
        assert!(bar.is_dragging());
        assert_eq!(bar.layout().label(0), Some(Rect::new(4, 77, 51, 97)));
        assert_eq!(order(&bar), [0, 3, 4]);
        // Past tab 3, from 100 to 128 now, which goes up.
        bar.moved(&tabs, Point::new(20, 110));
        assert_eq!(bar.layout().tab(3), Rect::new(4, 68, 196, 96));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::MoveGroup(build, 2))
        );
    }

    #[test]
    fn the_left_button_pulls_the_edge_of_the_column() {
        let (mut bar, tabs) = column(&["pwsh", "cmd"]);
        // The pointer says where: on the last 6 pixels of the column, also
        // beside its tabs, which it does not highlight then.
        bar.moved(&tabs, Point::new(193, 50));
        assert!(!bar.is_on_edge());
        damage(&mut bar);
        bar.moved(&tabs, Point::new(197, 300));
        damage(&mut bar);
        bar.moved(&tabs, Point::new(197, 50));
        assert!(bar.is_on_edge() && !bar.has_damage());
        assert_eq!(down(&mut bar, &tabs, Button::Left), None);
        assert!(bar.is_pressed() && bar.is_dragging() && !bar.has_damage());
        // At once, at the same distance of the pointer, which may leave the
        // column and go up and down.
        bar.moved(&tabs, Point::new(257, 50));
        assert_eq!(bar.column_width(), 260);
        assert_eq!(bar.layout().tab(0), Rect::new(4, 36, 256, 64));
        assert_eq!(
            damage(&mut bar),
            [WHOLE, Rect::new(0, 32, 260, 600)],
            "it covers the old one"
        );
        bar.moved(&tabs, Point::new(257, 400));
        assert!(bar.is_on_edge() && !bar.has_damage());
        // From 120 to 480, which the settings take.
        bar.moved(&tabs, Point::new(-20, 400));
        assert_eq!(bar.column_width(), 120);
        bar.moved(&tabs, Point::new(1000, 400));
        assert_eq!(bar.column_width(), 480);
        bar.moved(&tabs, Point::new(297, 400));
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ColumnWidth(300))
        );
        assert!(!bar.is_pressed());
        // The pointer stays on it, and a click moves nothing.
        assert!(bar.is_on_edge());
        down(&mut bar, &tabs, Button::Left);
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(bar.column_width(), 300);
        // Nor do the other buttons.
        assert_eq!(down(&mut bar, &tabs, Button::Right), None);
        assert_eq!(down(&mut bar, &tabs, Button::Middle), None);
        assert!(!bar.is_pressed());
    }

    #[test]
    fn the_edge_of_the_column_goes_back_with_esc_and_without_the_mouse() {
        let (mut bar, tabs) = column(&["pwsh", "cmd"]);
        press(&mut bar, &tabs, Point::new(197, 300));
        bar.moved(&tabs, Point::new(297, 300));
        assert!(bar.cancel_drag(&tabs));
        assert_eq!(bar.column_width(), 200);
        // Nothing moves until the button goes up, which saves nothing.
        assert!(bar.is_pressed() && !bar.is_dragging() && !bar.is_on_edge());
        bar.moved(&tabs, Point::new(350, 300));
        assert_eq!(bar.column_width(), 200);
        assert!(!bar.cancel_drag(&tabs));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert!(!bar.is_pressed());
        // The mouse goes to another window.
        press(&mut bar, &tabs, Point::new(197, 300));
        bar.moved(&tabs, Point::new(297, 300));
        damage(&mut bar);
        bar.capture_lost(&tabs);
        assert_eq!(bar.column_width(), 200);
        assert!(!bar.is_pressed());
        assert_eq!(damage(&mut bar), [WHOLE, COLUMN]);
    }

    #[test]
    fn the_width_of_the_column_is_the_one_at_a_scale_of_100() {
        // At 150 %, 200 pixels are 300; in a window of 1079, the terminal
        // keeps its 200, which are 300 too.
        let (mut bar, tabs) = column(&["pwsh", "cmd"]);
        bar.set_dpi(144, &tabs);
        assert_eq!(bar.column_width(), 300);
        press(&mut bar, &tabs, Point::new(296, 300));
        bar.moved(&tabs, Point::new(326, 300));
        assert_eq!(bar.column_width(), 330);
        // The window goes to another monitor meanwhile: the pointer keeps its
        // distance to the edge, 4 pixels at 150 %, and 3 at 100 %.
        bar.set_dpi(96, &tabs);
        assert_eq!(bar.column_width(), 220);
        bar.moved(&tabs, Point::new(237, 300));
        assert_eq!(bar.column_width(), 240);
        bar.set_dpi(144, &tabs);
        assert_eq!(
            bar.up(&tabs, Button::Left),
            Some(TabAction::ColumnWidth(240))
        );
    }

    #[test]
    fn a_narrow_window_shows_a_narrower_column() {
        let (mut bar, tabs) = column(&["pwsh", "cmd"]);
        bar.resize(Size::new(350, 600), &tabs);
        assert_eq!(bar.column_width(), 150);
        // A click on its edge does not save that width.
        press(&mut bar, &tabs, Point::new(147, 300));
        assert_eq!(bar.up(&tabs, Button::Left), None);
        bar.resize(Size::new(1079, 600), &tabs);
        assert_eq!(bar.column_width(), 200);
    }

    #[test]
    fn the_tabs_go_to_the_column_and_back_to_the_bar() {
        let (mut bar, tabs) = three();
        assert_eq!(bar.column_width(), 0);
        assert!(!bar.contains(Point::new(50, 100)));
        // The same place again draws nothing.
        bar.set_place(&tabs, config::Tabs::default());
        assert!(!bar.has_damage());
        // A tab that the left button drags goes back first, and the pointer
        // highlights what it is on now: the title, which is nothing.
        press(&mut bar, &tabs, Point::new(332, 20));
        bar.moved(&tabs, Point::new(560, 20));
        assert!(bar.is_dragging());
        bar.set_place(&tabs, in_column(false));
        assert!(!bar.is_dragging());
        assert_eq!(bar.up(&tabs, Button::Left), None);
        assert_eq!(bar.hover, None);
        assert_eq!(bar.column_width(), 200);
        assert_eq!(bar.layout().tab(2), Rect::new(4, 100, 196, 128));
        assert_eq!(damage(&mut bar), [WHOLE, COLUMN]);
        // With the pointer in the column, which the terminal gets back.
        assert!(!bar.moved(&tabs, Point::new(50, 80)));
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 1))));
        damage(&mut bar);
        bar.set_place(&tabs, config::Tabs::default());
        assert_eq!((bar.hover, bar.column_width()), (None, 0));
        assert_eq!(damage(&mut bar), [WHOLE]);
        assert!(bar.moved(&tabs, Point::new(50, 20)));
    }

    #[test]
    fn the_column_goes_down_to_the_bottom_of_the_window() {
        // In the bar, the tabs do not see the height of the window.
        let (mut bar, mut tabs) = many(20);
        bar.resize(Size::new(1079, 300), &tabs);
        assert!(!bar.has_damage());
        // In the column, the last of 20 tabs needs a scroll in a low window,
        // and the one that is shown stays in view.
        bar.set_place(&tabs, in_column(false));
        tabs.activate(id(&tabs, 19)).unwrap();
        bar.tabs_changed(&tabs);
        bar.settle(&tabs);
        assert_eq!(bar.layout().strip(), Rect::new(0, 56, 200, 276));
        assert!(bar.layout().tab(19).bottom <= 276);
        damage(&mut bar);
        bar.resize(Size::new(1079, 200), &tabs);
        bar.settle(&tabs);
        assert_eq!(bar.layout().strip(), Rect::new(0, 56, 200, 176));
        assert!(bar.layout().tab(19).bottom <= 176);
        assert_eq!(damage(&mut bar), [WHOLE, Rect::new(0, 32, 200, 200)]);
        // In a high one, all of them fit.
        bar.resize(Size::new(1079, 800), &tabs);
        assert!(!bar.layout().overflows());
        assert_eq!(bar.layout().tab(19), Rect::new(4, 644, 196, 672));
    }

    #[test]
    fn the_wheel_scrolls_the_column_as_the_other_lists() {
        let (_, tabs) = many(60);
        let mut bar = bar_with(&tabs, in_column(false));
        bar.moved(&tabs, Point::new(100, 300));
        // The lines that Windows says for each step, three by default; and a
        // page, the 16 whole tabs of the strip, from 56 to 576.
        for (lines, scroll) in [(None, 512), (Some(1), 32), (Some(3), 96)] {
            bar.set_wheel(lines);
            bar.wheel(&tabs, -120, false);
            assert_eq!(bar.layout().scroll(), scroll, "{lines:?}");
            bar.wheel(&tabs, 120, false);
            assert_eq!(bar.layout().scroll(), 0);
        }
        // Not to the sides, nor with the pointer on the bar above it.
        bar.wheel(&tabs, 120, true);
        assert_eq!(bar.layout().scroll(), 0);
        bar.moved(&tabs, Point::new(300, 20));
        bar.wheel(&tabs, -120, false);
        assert_eq!(bar.layout().scroll(), 0);
    }

    #[test]
    fn a_scroll_of_the_column_does_not_draw_the_bar() {
        let (_, tabs) = many(30);
        let mut bar = bar_with(&tabs, in_column(false));
        let column = Rect::new(0, 32, 200, 600);
        bar.moved(&tabs, Point::new(100, 300));
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 7))));
        bar.set_wheel(Some(1));
        damage(&mut bar);
        bar.wheel(&tabs, -120, false);
        assert_eq!(damage(&mut bar), [column]);
        // The pointer is on the next tab now.
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 8))));
        // The tab that is shown comes into view.
        bar.shown();
        bar.settle(&tabs);
        assert_eq!(bar.layout().scroll(), 0);
        assert_eq!(damage(&mut bar), [column]);
        assert_eq!(bar.hover, Some(Target::Tab(id(&tabs, 7))));
    }

    /// Six tabs where `place` says, in a window 300 pixels high: tabs 1 and 2
    /// in a group, and 3 and 4 in the next one, `collapsed` or not, with tab
    /// 4 shown.
    fn two_groups(place: config::Tabs, collapsed: bool) -> (TabBar, model::Window<String>) {
        let (_, mut tabs) = bar(&["pwsh", "cmd", "wsl", "ssh", "git", "vim"]);
        let first = tabs.new_group(id(&tabs, 1)).unwrap();
        tabs.add_to_group(id(&tabs, 2), first).unwrap();
        let second = tabs.new_group(id(&tabs, 3)).unwrap();
        tabs.add_to_group(id(&tabs, 4), second).unwrap();
        tabs.activate(id(&tabs, 4)).unwrap();
        if collapsed {
            tabs.collapse_group(second).unwrap();
        }
        let mut bar = bar_with(&tabs, place);
        bar.resize(Size::new(CLIENT.width, 300), &tabs);
        bar.tabs_changed(&tabs);
        (bar, tabs)
    }

    /// Draws again what `bar` says that changed, on `pixels`, where it was
    /// drawn before, and checks that nothing else did.
    fn redraw(bar: &mut TabBar, tabs: &model::Window<String>, pixels: &mut [u32], what: &str) {
        bar.settle(tabs);
        let size = drawn(bar);
        for area in damage(bar) {
            let mut canvas = Canvas::new(pixels, size, 1079).unwrap();
            let mut canvas = canvas.clipped(area);
            bar.draw(&mut canvas, tabs, &Palette::default(), None);
        }
        let all = draw(bar, tabs);
        if *pixels != all {
            let wrong = pixels.iter().zip(&all).position(|(old, new)| old != new);
            let wrong = wrong.map(|at| (at % 1079, at / 1079));
            panic!("{what}: the pixel at {wrong:?} changed");
        }
    }

    #[test]
    fn a_drag_draws_again_all_that_it_changes() {
        let (bar, column) = (config::Tabs::default(), in_column(false));
        for (place, row, step) in [(bar, 0..900, 29), (column, 32..300, 9)] {
            let point = |at| match place.layout {
                config::TabLayout::Horizontal => Point::new(at, 20),
                config::TabLayout::Vertical => Point::new(20, at),
            };
            for collapsed in [false, true] {
                let (mut bar, mut tabs) = two_groups(place, collapsed);
                let mut pixels = draw(&mut bar, &tabs);
                damage(&mut bar);
                let middle = |area| {
                    let extent = bar.layout().extent(area);
                    (extent.start + extent.end) / 2
                };
                let shown: Vec<_> = (0..tabs.tab_count())
                    .filter(|&index| bar.layout().shows(index))
                    .map(|index| (index, middle(bar.layout().tab(index))))
                    .collect();
                let labels = [0, 1].map(|group| middle(bar.layout().label(group).unwrap()));
                // A tab or a group, to both ends of the row, step by step.
                for from in shown.iter().map(|&(_, from)| from).chain(labels) {
                    press(&mut bar, &tabs, point(from));
                    let up = (row.start..from).rev().step_by(step);
                    for at in up.chain(row.clone().step_by(step)) {
                        bar.moved(&tabs, point(at));
                        let what = format!("{:?}, from {from} at {at}", place.layout);
                        redraw(&mut bar, &tabs, &mut pixels, &what);
                    }
                    assert!(bar.cancel_drag(&tabs));
                    bar.up(&tabs, Button::Left);
                }
                // A tab, at once to another place, from where it goes back,
                // or where the button drops it.
                for (index, from) in shown {
                    let (tab, group) = (id(&tabs, index), tabs.tabs()[index].group());
                    for at in row.clone().step_by(5 * step) {
                        let what = format!("{:?}, tab {index} to {at}", place.layout);
                        for dropped in [false, true] {
                            press(&mut bar, &tabs, point(from));
                            bar.moved(&tabs, point(at));
                            redraw(&mut bar, &tabs, &mut pixels, &what);
                            if !dropped {
                                bar.cancel_drag(&tabs);
                            }
                            let action = bar.up(&tabs, Button::Left);
                            if let Some(TabAction::Move(_, to, into)) = action {
                                tabs.move_tab_into(tab, to, into).unwrap();
                                bar.tab_moved(&tabs);
                            }
                            redraw(&mut bar, &tabs, &mut pixels, &what);
                        }
                        tabs.move_tab_into(tab, index, group).unwrap();
                        bar.tabs_changed(&tabs);
                    }
                }
            }
        }
    }
}
