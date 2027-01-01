//! The layout of the tab bar: where each tab, its title and its close
//! button go, the buttons that open a tab and the menu of the profiles, the
//! ones that scroll the tabs, and the buttons of the window, and what is
//! under a point (ADR 0020, 0022, 0025, 0027 and 0069).
//!
//! The sizes are the ones of Windows Terminal (decided with the user), in
//! pixels at a scale of 100 %: a row of tabs 32 high, and tabs from 100 to
//! 240 wide, as `TabViewItemMinWidth` and `TabViewItemMaxWidth` of the
//! TabView of WinUI that it uses, all of the same width. When they do not
//! fit, they all shrink alike, down to the narrowest. The button that opens
//! a tab goes right after the last one and, joined to it, the one that opens
//! the menu of the profiles, as the split button of Windows Terminal. On the
//! left of the tabs, with a gap on each side, goes the button that opens the
//! explorer (subphase 5.2), as the one that opens a tab, with a folder in
//! its middle: right above the panel of the explorer, which opens on the
//! left, as the explorer of Visual Studio Code.
//!
//! When even the narrowest tabs do not fit, the bar scrolls (ADR 0025): the
//! tabs go in a strip between two buttons that scroll it, and the buttons
//! that open a tab stay on the right of the strip. The strip shows the part
//! of the row of tabs that its scroll says, and cuts the tabs on its sides.
//!
//! The bar is the title bar of the window (ADR 0027). On its right go the
//! buttons of the window, minimize, maximize or restore, and close, 46 wide,
//! as in Windows 11 and in Windows Terminal, and as high as the whole bar.
//! Right before them, with a gap on each side, goes the button that opens the
//! settings page (subphase 10.1), as the one of the explorer, with a gear;
//! and before it, the one that switches between the dark and the light theme
//! (subphase 10.2), with a disc half full. Between them and the buttons that
//! open a tab there is always room to drag the window, at least 45 pixels,
//! as the drag bar of Windows Terminal, also while the tabs scroll. While
//! the window is not maximized, a band goes above the row of tabs, where the
//! pointer resizes the window, as high as the border that Windows gives a
//! window to resize it, which comes in pixels at the scale of the window;
//! maximized, the bar has no band.
//!
//! For the mouse, a tab takes the whole height of the row of tabs. It is
//! drawn from a gap below the top of the row down to its bottom, so that
//! the active tab, which has the colour of the terminal, looks joined to it.
//!
//! The groups of tabs go in the row as in Chrome (ADR 0045): before the
//! tabs of a group goes its label, a chip of its colour with its name, with
//! a margin on each side, and below them, a line of its colour, from its
//! label to its last tab that the bar shows, or to its counter. A collapsed
//! group shows only its label and, if the active tab is one of its tabs,
//! that tab and a counter of the others, which it hides, as in Firefox. The
//! labels and the counters keep their width, and the tabs that the bar
//! shows share the rest, all of the same width. The strip scrolls the whole
//! row, with its labels.
//!
//! The pointer can drag a tab along the row (subphase 6.4), or a group
//! whole by its label (subphase 6.5): it goes where the pointer takes it,
//! always in the strip; and its slot, the gap that it leaves, goes to the
//! place nearest to it where it would go if it were dropped, which keeps
//! the groups whole. A tab takes the group of its gap, as Chrome decides it,
//! and the only tab of a group takes its label along. The items between
//! move a slot to fill the gap, without animation.
//!
//! The tabs can go in a column on the left of the window instead, from the
//! bar to its bottom (subphase 10.4, ADR 0069): the row of tabs goes down,
//! with an item below the other, and all that is said here of the left and
//! the right of the row, its strip, its scroll, its drag and its groups, is
//! of the top and the bottom of the column. There each tab is as wide as the
//! column and as high as in the bar, or higher, with its folder below its
//! title, and they never shrink: when they do not fit, the column scrolls.
//! The label of a group goes above its tabs, which are a little to the
//! right, with the line of the group on their left. The right edge of the
//! column changes its width. The bar stays as the title bar of the window,
//! with its buttons, and the title of the tab that is shown after them.

use std::mem;
use std::ops::Range;

use super::{BASE_DPI, coord, scale};
use crate::config;
use crate::geometry::{Point, Rect};
use crate::mouse::WHEEL_DELTA;

/// The height of the row of tabs: the whole bar while the window is
/// maximized, and the bar without the band above the tabs otherwise.
const ROW: u32 = 32;
/// The widest tab.
const MAX_TAB: u32 = 240;
/// The narrowest tab: when they do not fit even so, the bar scrolls. Its
/// close button always fits.
const MIN_TAB: u32 = 100;
/// The space above the tabs, on the left of the first one, between the last
/// one and the button that opens a tab, and on the right of the button of
/// the profiles, which is joined to that one.
const GAP: u32 = 4;
/// The space between the left side of a tab and its title.
const PADDING: u32 = 8;
/// The close button: a square on the right of the tab, with a gap on its
/// right. The pointer highlights a smaller square in its middle, and the
/// cross goes in the middle of that one.
const CLOSE: u32 = 24;
const CLOSE_HIGHLIGHT: u32 = 20;
const CROSS: u32 = 8;
/// The button that opens a tab: a square as high as the tabs, with its
/// highlight and its plus in the middle. The plus has arms of the same
/// length: its side grows a pixel if it does not have the parity of the
/// stroke.
const NEW: u32 = 28;
const NEW_HIGHLIGHT: u32 = 24;
const PLUS: u32 = 10;
/// The button that opens the menu of the profiles: as high as the one that
/// opens a tab, and narrower, with a highlight as high as the one of the
/// plus. Its chevron, in the middle, is twice as wide as it is high, so
/// that its two lines meet at any scale.
const PROFILES: u32 = 24;
const PROFILES_HIGHLIGHT: u32 = 20;
const CHEVRON: u32 = 4;
/// The buttons that scroll the tabs: as the one of the profiles, as high as
/// the one that opens a tab, with a highlight of the same size, and a
/// chevron in the middle, twice as high as it is wide, that points to their
/// side.
const SCROLL: u32 = 24;
const SCROLL_HIGHLIGHT: u32 = 20;
/// The button that opens the explorer: as the one that opens a tab, with a
/// folder in its middle, wider than it is high.
const EXPLORER: u32 = 28;
const EXPLORER_HIGHLIGHT: u32 = 24;
const FOLDER_WIDTH: u32 = 12;
const FOLDER_HEIGHT: u32 = 10;
/// The button that opens the settings page: as the one of the explorer, with
/// the square of a gear in its middle.
const SETTINGS: u32 = 28;
const SETTINGS_HIGHLIGHT: u32 = 24;
const GEAR: u32 = 14;
/// The button that switches between the dark and the light theme: as the one
/// of the settings, with a disc as wide as its gear.
const MODE: u32 = 28;
const MODE_HIGHLIGHT: u32 = 24;
const DISC: u32 = 14;
/// The buttons of the window, and the square of their glyphs in their
/// middle, as the 10 by 10 of the glyphs of Segoe Fluent Icons that Windows
/// 11 and Windows Terminal use. The glyph of restore is two squares: the one
/// behind, `GLYPH_OFFSET` pixels above and on the right of the one in front.
const CAPTION: u32 = 46;
const GLYPH: u32 = 10;
const GLYPH_OFFSET: u32 = 2;
/// The narrowest room to drag the window, between the buttons that open a
/// tab and the one that switches the theme.
const DRAG: u32 = 45;
/// How long the separators between inactive tabs are, in the middle of
/// their height. They are one pixel wide at any scale.
const SEPARATOR: u32 = 16;
/// How thick the lines of the cross, of the plus and of the glyphs of the
/// buttons of the window are.
const STROKE: u32 = 1;
/// The top corners of the tabs, rounded as in Windows Terminal and in
/// Chrome, and the corners of the highlights of the buttons on the left of
/// the buttons of the window, as the controls of WinUI 3 (ADR 0054). The
/// glyphs of maximize and restore have corners rounded to `GLYPH_RADIUS`
/// halves of a pixel, as in Windows 11.
const TAB_RADIUS: u32 = 6;
const BUTTON_RADIUS: u32 = 4;
const GLYPH_RADIUS: u32 = 3;
/// The label of a group, before its tabs, as in Chrome (ADR 0045): a chip
/// `CHIP` high, in the middle of the tabs, with corners rounded to
/// `CHIP_RADIUS`, and `CHIP_PADDING` on each side of its text, which takes up
/// to `LABEL_TEXT`; without text, a square. It has `LABEL_MARGIN` on each
/// side in the row. The counter of the tabs that a collapsed group hides is
/// a chip as the label.
const CHIP: u32 = 20;
const CHIP_RADIUS: u32 = 6;
const CHIP_PADDING: u32 = 6;
const LABEL_TEXT: u32 = 120;
const LABEL_MARGIN: u32 = 8;
/// The line of the colour of a group below its tabs, `LINE_GAP` above the
/// bottom of the bar, and the stroke of that colour around its active tab:
/// as thick as in Chrome.
const LINE: u32 = 2;
const LINE_GAP: u32 = 1;
/// The tabs in a column (ADR 0069): with a gap on each side, and another
/// between them. They are as high as in the bar, or `TWO_LINES` with their
/// folder in a second line, and the labels and the counters go in the middle
/// of the height of a tab of one line. What goes below the label of a group
/// is `INDENT` to the right, with the line of the group in the middle of it.
const TWO_LINES: u32 = 44;
const INDENT: u32 = 10;
/// The right edge of the column, where the pointer changes its width.
const EDGE: u32 = 6;
/// The narrowest room that a column leaves for the terminal, as long as it
/// is not narrower than the narrowest one of the configuration.
const TERMINAL: u32 = 200;

/// A part of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The tab at this index, but not its close button.
    Tab(usize),
    /// The close button of the tab at this index.
    Close(usize),
    /// The label of the group at this index of the groups of the window,
    /// with its margins.
    Label(usize),
    /// The counter of the tabs that the group at this index hides, with its
    /// margins.
    Counter(usize),
    /// The button that opens a tab.
    New,
    /// The button that opens the menu of the profiles.
    Profiles,
    /// The button that opens the explorer, on the left of the tabs.
    Explorer,
    /// The button that switches between the dark and the light theme, on the
    /// left of the one of the settings.
    Mode,
    /// The button that opens the settings page, on the left of the buttons
    /// of the window.
    Settings,
    /// The button that scrolls the tabs towards this side.
    Scroll(Side),
    /// A button of the window.
    Caption(CaptionButton),
    /// The right edge of the column of the tabs, which changes its width.
    Edge,
    /// The bar outside the tabs and the buttons: the band above the tabs,
    /// where the window is resized, and the rest, where it is dragged. And
    /// the column below the last tab.
    Empty,
}

/// A button of the window, on the right of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionButton {
    Minimize,
    /// Maximizes the window or, if it is maximized, restores it.
    Maximize,
    Close,
}

impl CaptionButton {
    /// The three, from left to right.
    pub const ALL: [Self; 3] = [Self::Minimize, Self::Maximize, Self::Close];

    /// How many buttons of the window are on its right.
    const fn on_the_right(self) -> u32 {
        match self {
            Self::Minimize => 2,
            Self::Maximize => 1,
            Self::Close => 0,
        }
    }
}

/// A side of the strip of tabs, towards which a button scrolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Towards the first tab: up, in a column.
    Left,
    /// Towards the last tab: down, in a column.
    Right,
}

/// The column of the tabs, on the left of the window, in place of their row
/// in the bar (subphase 10.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    /// How wide it has to be, at the scale of the window: it is narrower
    /// while the window has no room for it.
    pub width: u32,
    /// Where it ends: the height of the window.
    pub bottom: u32,
    /// Whether each tab has its folder in a second line, below its title.
    pub folders: bool,
}

impl Column {
    /// The column that `tabs` of the configuration asks for, in a window
    /// `bottom` pixels high at `dpi`: none, if the tabs go in the bar.
    pub fn of(tabs: config::Tabs, dpi: u32, bottom: u32) -> Option<Self> {
        match tabs.layout {
            config::TabLayout::Horizontal => None,
            config::TabLayout::Vertical => Some(Self {
                width: scale(tabs.width.into(), dpi),
                bottom,
                folders: tabs.folders,
            }),
        }
    }
}

/// What goes in the row of tabs, in the order of the bar (ADR 0045).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// The tab at `index` of the window, which the bar shows, in the group
    /// at `group` of the groups of the window, if it is in one.
    Tab { index: usize, group: Option<usize> },
    /// The label of the group at `group`, before its tabs, with `text`
    /// pixels of text; without text, its chip is a square. A collapsed
    /// group shows only its label and, if it has the active tab, that tab
    /// and its counter: no other tab goes into it (subphase 6.5).
    Label {
        group: usize,
        text: u32,
        collapsed: bool,
    },
    /// The counter of the tabs that the group at `group` hides while it is
    /// collapsed, right after its active tab, with `text` pixels of text.
    Counter { group: usize, text: u32 },
}

impl Item {
    /// The group that the item belongs to, if any.
    const fn group(self) -> Option<usize> {
        match self {
            Self::Tab { group, .. } => group,
            Self::Label { group, .. } | Self::Counter { group, .. } => Some(group),
        }
    }
}

/// An item of the row of tabs, and where it goes: how far its left side is
/// from the start of the row, and how wide it is. In a column, its top, and
/// how high it is, with the gap between it and the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
    item: Item,
    left: u64,
    width: u32,
}

/// What the pointer drags along the row (subphases 6.4 and 6.5): a tab, or
/// a group whole, as a block of slots that go together: its label and the
/// items of the row that follow it in the group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Dragged {
    /// The first slot of the block when the drag started, in the row as the
    /// tabs have it: where it goes back if the drag is cancelled.
    from: usize,
    /// Its first slot now, the gap that it leaves: where it goes if it is
    /// dropped.
    at: usize,
    /// How many slots it has: one for a tab; and for a group, its label and
    /// the items of the row that follow it in the group: the label alone if
    /// the row shows the group collapsed without its active tab, as the bar
    /// shows a group that it drags; two for a label and the only tab of its
    /// group; and more for a group that the row shows expanded, with more
    /// tabs, or with its active tab and the counter of the others.
    len: usize,
    /// For a tab, the group that it had when the drag started, which it
    /// gets back if the drag is cancelled: its gap may take it into another
    /// one meanwhile.
    group: Option<usize>,
    /// Where the pointer wants its left side, a coordinate of the bar.
    wanted: i32,
    /// How far its left side is from the start of the row, as it is drawn:
    /// as near `wanted` as it can go.
    left: u64,
}

/// The sizes of the chips of the labels and of the counters, at the scale
/// of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chips {
    height: u32,
    padding: u32,
    /// The widest text.
    text: u32,
    margin: u32,
}

impl Chips {
    /// How wide a chip with `text` pixels of text is: its text between its
    /// paddings, and at least as wide as it is high; without text, a square.
    fn width(self, text: u32) -> u32 {
        text.saturating_add(self.padding.saturating_mul(2))
            .max(self.height)
    }

    /// How wide the slot of a chip with `text` pixels of text is in the
    /// row: the chip, with its text up to the widest, and its margins.
    fn slot(self, text: u32) -> u32 {
        self.width(text.min(self.text))
            .saturating_add(self.margin.saturating_mul(2))
    }
}

/// Where the parts of the bar go, for the row of tabs, a width, a scale, the
/// band above the tabs, and the column where they go, if they go in one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The sizes above, in pixels at the scale of the window.
    row: u32,
    max_tab: u32,
    min_tab: u32,
    gap: u32,
    padding: u32,
    close: u32,
    close_highlight: u32,
    cross: u32,
    new: u32,
    new_highlight: u32,
    plus: u32,
    profiles: u32,
    profiles_highlight: u32,
    /// The short side of the chevrons: the one of the profiles is twice as
    /// wide as it is high, and the ones that scroll, twice as high as they
    /// are wide.
    chevron: u32,
    scroll_button: u32,
    scroll_highlight: u32,
    explorer: u32,
    explorer_highlight: u32,
    folder_width: u32,
    folder_height: u32,
    mode: u32,
    mode_highlight: u32,
    disc: u32,
    settings: u32,
    settings_highlight: u32,
    gear: u32,
    caption: u32,
    glyph: u32,
    glyph_offset: u32,
    drag: u32,
    separator: u32,
    stroke: u32,
    tab_radius: u32,
    button_radius: u32,
    glyph_radius: u32,
    chips: Chips,
    chip_radius: u32,
    line: u32,
    line_gap: u32,
    two_lines: u32,
    indent: u32,
    edge: u32,
    min_column: u32,
    max_column: u32,
    terminal: u32,
    /// The height of the band above the row of tabs, where the pointer
    /// resizes the window: none while it is maximized.
    band: u32,
    /// The width of the bar: the one of the window.
    width: u32,
    /// The column of the tabs, if they do not go in the bar.
    column: Option<Column>,
    /// The row of tabs: what goes in it, in its order, and where.
    slots: Vec<Slot>,
    /// For the tab at each index of the window, its slot in the row, if the
    /// bar shows it.
    tab_slots: Vec<Option<usize>>,
    /// How wide the whole row is.
    row_width: u64,
    /// The width of each tab: in a column, its height, with the gap between
    /// it and the next one.
    tab_width: u32,
    /// The narrowest tabs do not fit: they go in the strip between the
    /// buttons that scroll it.
    overflow: bool,
    /// While they do not fit, how many pixels of the row of tabs are hidden
    /// on the left of the strip.
    scroll: u32,
    /// What the pointer drags, if it drags something: a tab, a group by its
    /// label, or the only tab of a group with its label (subphase 6.5).
    dragged: Option<Dragged>,
}

impl Layout {
    /// The bar of `tabs` tabs in a window `width` pixels wide, at `dpi`,
    /// with a band `band` pixels high above the row of tabs.
    pub fn new(dpi: u32, width: u32, tabs: usize, band: u32) -> Self {
        let size = |pixels| scale(pixels, dpi);
        let stroke = size(STROKE);
        let plus = size(PLUS);
        let mut layout = Self {
            row: size(ROW),
            max_tab: size(MAX_TAB),
            min_tab: size(MIN_TAB),
            gap: size(GAP),
            padding: size(PADDING),
            close: size(CLOSE),
            close_highlight: size(CLOSE_HIGHLIGHT),
            cross: size(CROSS),
            new: size(NEW),
            new_highlight: size(NEW_HIGHLIGHT),
            plus: plus + plus.abs_diff(stroke) % 2,
            profiles: size(PROFILES),
            profiles_highlight: size(PROFILES_HIGHLIGHT),
            chevron: size(CHEVRON),
            scroll_button: size(SCROLL),
            scroll_highlight: size(SCROLL_HIGHLIGHT),
            explorer: size(EXPLORER),
            explorer_highlight: size(EXPLORER_HIGHLIGHT),
            folder_width: size(FOLDER_WIDTH),
            folder_height: size(FOLDER_HEIGHT),
            mode: size(MODE),
            mode_highlight: size(MODE_HIGHLIGHT),
            disc: size(DISC),
            settings: size(SETTINGS),
            settings_highlight: size(SETTINGS_HIGHLIGHT),
            gear: size(GEAR),
            caption: size(CAPTION),
            glyph: size(GLYPH),
            glyph_offset: size(GLYPH_OFFSET),
            drag: size(DRAG),
            separator: size(SEPARATOR),
            stroke,
            tab_radius: size(TAB_RADIUS),
            button_radius: size(BUTTON_RADIUS),
            // Rounded to the nearest pixel, the halves up.
            glyph_radius: GLYPH_RADIUS.saturating_mul(dpi).saturating_add(BASE_DPI)
                / (2 * BASE_DPI),
            chips: Chips {
                height: size(CHIP),
                padding: size(CHIP_PADDING),
                text: size(LABEL_TEXT),
                margin: size(LABEL_MARGIN),
            },
            chip_radius: size(CHIP_RADIUS),
            line: size(LINE),
            line_gap: size(LINE_GAP),
            two_lines: size(TWO_LINES),
            indent: size(INDENT),
            edge: size(EDGE),
            min_column: size((*config::Tabs::WIDTH.start()).into()),
            max_column: size((*config::Tabs::WIDTH.end()).into()),
            terminal: size(TERMINAL),
            band,
            width,
            column: None,
            slots: Vec::new(),
            tab_slots: Vec::new(),
            row_width: 0,
            tab_width: 0,
            overflow: false,
            scroll: 0,
            dragged: None,
        };
        layout.set_row(plain(tabs));
        layout
    }

    /// The height of the row of tabs at `dpi`, without building a layout.
    pub fn row_at(dpi: u32) -> u32 {
        scale(ROW, dpi)
    }

    /// The width of the narrowest bar at `dpi`: its buttons, the room to
    /// drag the window, and a strip that shows a whole tab of the narrowest
    /// between the buttons that scroll it.
    pub fn min_width(dpi: u32) -> u32 {
        let layout = Self::new(dpi, 0, 0, 0);
        layout
            .fixed()
            .saturating_add(layout.scroll_button.saturating_mul(2))
            .saturating_add(layout.min_tab)
    }

    /// The band above the row of tabs is `band` pixels high now: none while
    /// the window is maximized. A column starts below it.
    pub fn set_band(&mut self, band: u32) {
        self.band = band;
        if self.column.is_some() {
            self.fit();
        }
    }

    /// The bar is now `width` pixels wide: the tabs get their width again,
    /// and the strip keeps its scroll, as far as it can.
    pub fn resize(&mut self, width: u32) {
        self.width = width;
        self.fit();
    }

    /// The tabs go in `column` now, or in the bar, without one: they get
    /// their sizes again. The strip keeps its scroll, as far as it can,
    /// unless they go from one place to the other.
    pub fn set_column(&mut self, column: Option<Column>) {
        if column.is_some() != self.column.is_some() {
            self.scroll = 0;
        }
        self.column = column;
        self.fit();
    }

    /// The row has the items of `row` now, in their order: the tabs get
    /// their width again, also if they kept it, and the strip keeps its
    /// scroll, as far as it can.
    pub fn set_row(&mut self, row: impl IntoIterator<Item = Item>) {
        self.fill(row);
        self.fit();
    }

    /// The row has the items of `row` now, after some tabs closed while the
    /// pointer was on it: the others keep their width, and the strip its
    /// scroll, so that the tab on the right of the one that closed goes
    /// where that one was, and its close button under the pointer (ADR
    /// 0025). What they leave on the right stays empty until the bar is
    /// resized, or the tabs get their width again. A row that no longer fits
    /// with that width, as when a label or a counter comes in, lets the tabs
    /// get their width at once: the buttons after the row never take the
    /// room to drag the window (ADR 0045).
    pub fn keep_widths(&mut self, row: impl IntoIterator<Item = Item>) {
        self.fill(row);
        self.place();
        if !self.overflow && self.row_width > u64::from(self.room()) {
            self.fit();
        }
    }

    /// The tabs get their width again, with the same row: after they kept
    /// it.
    pub fn refit(&mut self) {
        self.fit();
    }

    /// Whether the row has the items of `row`, in their order: while the
    /// pointer drags a tab or a group, as the tabs have them until it drops
    /// it, with it where it was, and the tab in its group.
    pub fn has_row(&self, row: &[Item]) -> bool {
        self.slots.len() == row.len()
            && row
                .iter()
                .enumerate()
                .all(|(at, item)| self.undragged(at) == Some(*item))
    }

    /// The height of the whole bar: the band and the row of tabs.
    pub const fn height(&self) -> u32 {
        self.band.saturating_add(self.row)
    }

    /// The height of the band above the row of tabs.
    pub const fn band(&self) -> u32 {
        self.band
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn tab_width(&self) -> u32 {
        self.tab_width
    }

    /// Whether the narrowest tabs do not fit, and the bar scrolls them.
    pub const fn overflows(&self) -> bool {
        self.overflow
    }

    /// How many pixels of the row of tabs the strip hides on its left.
    pub const fn scroll(&self) -> u32 {
        self.scroll
    }

    /// How far the strip can scroll: the part of the row of tabs that does
    /// not fit in it.
    pub fn max_scroll(&self) -> u32 {
        if !self.overflow {
            return 0;
        }
        u32::try_from(self.row_width.saturating_sub(self.viewport().into())).unwrap_or(u32::MAX)
    }

    /// Whether the strip can scroll towards `side`.
    pub fn can_scroll(&self, side: Side) -> bool {
        match side {
            Side::Left => self.scroll > 0,
            Side::Right => self.scroll < self.max_scroll(),
        }
    }

    /// How thick the lines of the cross, of the plus and of the glyphs of
    /// the buttons of the window are.
    pub const fn stroke(&self) -> u32 {
        self.stroke
    }

    /// The whole bar, from the top of the band.
    pub fn bar(&self) -> Rect {
        Rect::new(0, 0, coord(self.width.into()), coord(self.height().into()))
    }

    /// The column of the tabs, from the bar to the bottom of the window, if
    /// they go in one. It leaves room for the terminal on its right, as far
    /// as it is not too narrow.
    pub fn column(&self) -> Option<Rect> {
        let column = self.column?;
        Some(Rect::new(
            0,
            coord(self.height().into()),
            coord(self.shown_width(column.width).into()),
            coord(column.bottom.max(self.height()).into()),
        ))
    }

    /// How wide a column of `width` is shown: as far as the window has room
    /// for it and for the terminal.
    fn shown_width(&self, width: u32) -> u32 {
        width
            .min(self.width.saturating_sub(self.terminal))
            .max(self.min_column)
            .min(self.width)
    }

    /// How wide the column has to be in the configuration, in pixels at a
    /// scale of 100 %, for its right edge to go to `right`, at `dpi`, as far
    /// as it can go: from the narrowest to the widest one, and with room for
    /// the terminal. `None` if it is already there, also in a window without
    /// room for the one that it has to be, or if the tabs go in the bar.
    pub fn column_width(&self, right: i32, dpi: u32) -> Option<u16> {
        let column = self.column()?;
        let width = u32::try_from(right).unwrap_or(0).min(self.max_column);
        let width = self.shown_width(width);
        if coord(width.into()) == column.right {
            return None;
        }
        // Rounded to the nearest pixel, the halves up.
        let width = width.saturating_mul(BASE_DPI).saturating_add(dpi / 2) / dpi.max(1);
        u16::try_from(width).ok()
    }

    /// Where the bar and its tabs are in the window: the whole bar, and the
    /// column of the tabs, or nothing, if they go in the bar.
    pub fn areas(&self) -> [Rect; 2] {
        [self.bar(), self.column().unwrap_or(Rect::EMPTY)]
    }

    /// The right edge of the column, where the pointer changes its width,
    /// if the tabs go in one.
    pub fn edge(&self) -> Option<Rect> {
        let column = self.column()?;
        let left = column.right.saturating_sub(coord(self.edge.into()));
        Some(Rect::new(left, column.top, column.right, column.bottom))
    }

    /// The room in the bar for the title of the tab that is shown, if the
    /// tabs go in a column: between the button of the profiles and the one
    /// that switches the theme.
    pub fn heading(&self) -> Option<Rect> {
        self.column?;
        let button = self.profiles();
        let left = button.right + coord(self.padding.into());
        let right = self.mode().left - coord(self.gap.into());
        Some(Rect::new(left, button.top, right.max(left), button.bottom))
    }

    /// Where `at` is along the row of tabs: its `x` or, in a column, its
    /// `y`.
    pub const fn along(&self, at: Point) -> i32 {
        if self.column.is_some() { at.y } else { at.x }
    }

    /// Where `rect` is along the row of tabs: from its left side to its
    /// right one or, in a column, from its top to its bottom.
    pub const fn extent(&self, rect: Rect) -> Range<i32> {
        if self.column.is_some() {
            rect.top..rect.bottom
        } else {
            rect.left..rect.right
        }
    }

    /// The part of the bar where the tabs are: the whole bar or, while they
    /// do not fit, the strip between the buttons that scroll it, as high as
    /// the bar. Or the whole column, or its strip between those buttons, as
    /// wide as it. What is drawn of the tabs is cut to it.
    pub fn strip(&self) -> Rect {
        if let Some(column) = self.column() {
            if !self.overflow {
                return column;
            }
            let top = i64::from(column.top) + i64::from(self.scroll_button);
            let bottom = top + i64::from(self.viewport());
            return Rect::new(column.left, clamped(top), column.right, clamped(bottom));
        }
        if !self.overflow {
            return self.bar();
        }
        let left = u64::from(self.lead()) + u64::from(self.scroll_button);
        Rect::new(
            coord(left),
            0,
            coord(left + u64::from(self.viewport())),
            coord(self.height().into()),
        )
    }

    /// The tab at `index`, as it is drawn: from the gap below the top of
    /// the row of tabs to the bottom of the bar; or in the column, with a gap
    /// on each side, and a little to the right in a group. While the tabs
    /// scroll, it may be out of the strip, in part or all of it. A tab that
    /// the bar does not show, hidden in a collapsed group, is empty, where
    /// the row ends. While the pointer drags it, it is where the pointer took
    /// it.
    pub fn tab(&self, index: usize) -> Rect {
        let slot = self.drawn(index);
        let (left, width) = match slot {
            Some(slot) => (self.start().saturating_add(signed(slot.left)), slot.width),
            None => (self.start().saturating_add(signed(self.row_width)), 0),
        };
        if let Some(column) = self.column() {
            let grouped = slot.is_some_and(|slot| slot.item.group().is_some());
            let across = self.across(column, grouped);
            let top = left.saturating_add(self.inset().into());
            let bottom = top.saturating_add(width.saturating_sub(self.gap).into());
            return Rect::new(across.start, clamped(top), across.end, clamped(bottom));
        }
        Rect::new(
            clamped(left),
            coord(self.top().into()),
            clamped(left.saturating_add(width.into())),
            coord(self.height().into()),
        )
    }

    /// What changes when the tab at `index` changes how it looks: its whole
    /// part of the row of tabs, and the separator on its right, which
    /// belongs to the next tab, as far as they are in the strip. Nothing, if
    /// the bar does not show it.
    pub fn tab_area(&self, index: usize) -> Rect {
        self.drawn(index).map_or(Rect::EMPTY, |slot| {
            self.stretch(slot.left, slot.width.into(), true)
        })
    }

    /// Whether the row has the tab at `index`: the bar shows it.
    pub fn shows(&self, index: usize) -> bool {
        self.tab_slot(index).is_some()
    }

    /// The close button of the tab at `index`, or `None` if the tab is too
    /// narrow for it, which the narrowest one is not.
    pub fn close(&self, index: usize) -> Option<Rect> {
        let tab = self.tab(index);
        let gap = coord(self.gap.into());
        let right = tab.right - gap;
        let left = right - coord(self.close.into());
        if left < tab.left + gap {
            return None;
        }
        let top = tab.top + coord((tab.height().saturating_sub(self.close) / 2).into());
        Some(Rect::new(left, top, right, top + coord(self.close.into())))
    }

    /// The square of the close button that the pointer highlights.
    pub fn close_highlight(&self, index: usize) -> Option<Rect> {
        self.close(index)
            .map(|close| centered(close, self.close_highlight))
    }

    /// The square of the cross of the close button.
    pub fn cross(&self, index: usize) -> Option<Rect> {
        self.close(index).map(|close| centered(close, self.cross))
    }

    /// The room for the title of the tab at `index`: from the padding on its
    /// left to its close button, or to the padding on its right. In a column
    /// of tabs with two lines, the upper half of that room, with its folder
    /// in the other one.
    pub fn title(&self, index: usize) -> Rect {
        let text = self.tab_text(index);
        match self.subtitle(index) {
            Some(folder) => {
                let top = text.top + coord(self.gap.into());
                Rect::new(text.left, top.min(folder.top), text.right, folder.top)
            }
            None => text,
        }
    }

    /// The room for the folder of the tab at `index`, below its title, if
    /// the tabs have two lines: both lines are a gap away from the top and
    /// the bottom of the tab, so that they are near each other.
    pub fn subtitle(&self, index: usize) -> Option<Rect> {
        self.column.filter(|column| column.folders)?;
        let text = self.tab_text(index);
        let top = text.top + coord((text.height() / 2).into());
        let bottom = text.bottom - coord(self.gap.into());
        Some(Rect::new(text.left, top, text.right, bottom.max(top)))
    }

    /// The room for the text of the tab at `index`: the one for its title,
    /// and for its folder, if it has one.
    fn tab_text(&self, index: usize) -> Rect {
        let tab = self.tab(index);
        let left = tab.left + coord(self.padding.into());
        let right = self
            .close(index)
            .map_or(tab.right - coord(self.padding.into()), |close| close.left);
        Rect::new(left, tab.top, right.max(left), tab.bottom)
    }

    /// The separator on the left of the tab at `index`, between it and the
    /// tab before it in the row, or `None` if a label, a counter or nothing
    /// is before it, or the bar does not show it. What the pointer drags
    /// goes over the row, and its gap has no separator on either side. A
    /// column has none: its tabs have a gap between them.
    pub fn separator(&self, index: usize) -> Option<Rect> {
        if self.column.is_some() {
            return None;
        }
        let slot = self.tab_slots.get(index).copied().flatten()?;
        let before = slot.checked_sub(1)?;
        if self
            .dragged
            .is_some_and(|dragged| (dragged.at..=dragged.at + dragged.len).contains(&slot))
        {
            return None;
        }
        let before = self.slots.get(before)?;
        if !matches!(before.item, Item::Tab { .. }) {
            return None;
        }
        let tab = self.tab(index);
        let top = tab.top + coord((self.tab_height().saturating_sub(self.separator) / 2).into());
        Some(Rect::new(
            tab.left,
            top,
            tab.left + 1,
            top + coord(self.separator.into()),
        ))
    }

    /// The label of the group at `group`, as it is drawn: its chip, without
    /// its margins, in the middle of the height of the tabs; or on the left
    /// of its part of the column. `None` if the row does not have it. While
    /// the tabs scroll, it may be out of the strip, in part or all of it.
    pub fn label(&self, group: usize) -> Option<Rect> {
        self.find_shown(|item| matches!(item, Item::Label { group: of, .. } if of == group))
            .map(|slot| self.chip(slot))
    }

    /// What changes when the label of the group at `group` changes how it
    /// looks: its part of the row, with its margins, as far as it is in the
    /// strip.
    pub fn label_area(&self, group: usize) -> Option<Rect> {
        self.find_shown(|item| matches!(item, Item::Label { group: of, .. } if of == group))
            .map(|slot| self.stretch(slot.left, slot.width.into(), false))
    }

    /// Where the text of the label of the group at `group` goes: its chip,
    /// without its paddings.
    pub fn label_text(&self, group: usize) -> Option<Rect> {
        self.label(group).map(|chip| self.text(chip))
    }

    /// The counter of the tabs that the group at `group` hides, as it is
    /// drawn: its chip, as the one of a label. `None` if the row does not
    /// have it.
    pub fn counter(&self, group: usize) -> Option<Rect> {
        self.find_shown(|item| matches!(item, Item::Counter { group: of, .. } if of == group))
            .map(|slot| self.chip(slot))
    }

    /// What changes when that counter changes how it looks: its part of the
    /// row, as far as it is in the strip.
    pub fn counter_area(&self, group: usize) -> Option<Rect> {
        self.find_shown(|item| matches!(item, Item::Counter { group: of, .. } if of == group))
            .map(|slot| self.stretch(slot.left, slot.width.into(), false))
    }

    /// Where the text of that counter goes: its chip, without its paddings.
    pub fn counter_text(&self, group: usize) -> Option<Rect> {
        self.counter(group).map(|chip| self.text(chip))
    }

    /// The line of the colour of the group at `group` below its tabs, as
    /// thick as [`line_width`](Self::line_width), a little above the bottom
    /// of the bar: from the left of its label to the right of its last tab,
    /// or of the counter of the tabs that it hides, where they are drawn: a
    /// tab that the pointer drags in the group takes the line with it, and a
    /// group that it drags, its whole line (subphase 6.5). `None` if the row
    /// shows only its label, or not even that. In a column, it goes on the
    /// left of the tabs, from the top of the first one below the label.
    pub fn line(&self, group: usize) -> Option<Rect> {
        let label = self
            .slots
            .iter()
            .position(|slot| matches!(slot.item, Item::Label { group: of, .. } if of == group))?;
        let last = self
            .slots
            .iter()
            .rposition(|slot| slot.item.group() == Some(group))?;
        if last <= label {
            return None;
        }
        let (label, end) = (self.shown(label)?, self.shown(last)?);
        let end_of = |slot: Slot| {
            self.start()
                .saturating_add(signed(slot.left.saturating_add(slot.width.into())))
        };
        if let Some(column) = self.column() {
            let side = self.across(column, false).start
                + coord((self.indent.saturating_sub(self.line) / 2).into());
            let inset = i64::from(self.inset());
            let top = clamped(end_of(label).saturating_add(inset));
            let bottom = match end.item {
                Item::Counter { .. } => self.chip(end).bottom,
                Item::Tab { .. } | Item::Label { .. } => {
                    clamped(end_of(end).saturating_add(inset) - i64::from(self.gap))
                }
            };
            let right = side + coord(self.line.into());
            return Some(Rect::new(side, top, right, bottom.max(top)));
        }
        let right = match end.item {
            Item::Counter { .. } => self.chip(end).right,
            Item::Tab { .. } | Item::Label { .. } => clamped(end_of(end)),
        };
        let bottom = coord(self.height().saturating_sub(self.line_gap).into());
        Some(Rect::new(
            self.chip(label).left,
            bottom - coord(self.line.into()),
            right,
            bottom,
        ))
    }

    /// How thick the line of a group is, and the stroke of its colour
    /// around its active tab.
    pub const fn line_width(&self) -> u32 {
        self.line
    }

    /// The radius of the rounded corners of the chips.
    pub const fn chip_radius(&self) -> u32 {
        self.chip_radius
    }

    /// The radius of the rounded top corners of the tabs.
    pub const fn tab_radius(&self) -> u32 {
        self.tab_radius
    }

    /// The radius of the rounded corners of the highlights of the buttons
    /// that open a tab, the menu of the profiles and the explorer, and of
    /// the ones that scroll the tabs.
    pub const fn button_radius(&self) -> u32 {
        self.button_radius
    }

    /// The radius of the rounded corners of the squares of the glyphs of
    /// maximize and restore.
    pub const fn glyph_radius(&self) -> u32 {
        self.glyph_radius
    }

    /// The part of the row of tabs that the strip shows, as high as the
    /// bar: its tabs, labels and counters. On its right, it may have room
    /// to drag the window. Nothing, if they go in a column: the bar has no
    /// tabs.
    pub fn row_area(&self) -> Rect {
        if self.column.is_some() {
            return Rect::EMPTY;
        }
        let left = self.start();
        Rect::new(
            clamped(left),
            0,
            clamped(left.saturating_add(signed(self.row_width))),
            coord(self.height().into()),
        )
        .intersection(self.strip())
    }

    /// The button that opens a tab: after the row of tabs or, while the tabs
    /// do not fit, after the button that scrolls them to the right. With the
    /// tabs in a column, after the button that opens the explorer.
    pub fn new_tab(&self) -> Rect {
        let gap = coord(self.gap.into());
        let left = if self.column.is_some() {
            coord(self.lead().into())
        } else if self.overflow {
            self.strip().right + coord(self.scroll_button.into()) + gap
        } else {
            clamped(self.start().saturating_add(signed(self.row_width))) + gap
        };
        let top = coord(self.top().into());
        Rect::new(
            left,
            top,
            left + coord(self.new.into()),
            top + coord(self.new.into()),
        )
    }

    /// The square of that button that the pointer highlights.
    pub fn new_highlight(&self) -> Rect {
        centered(self.new_tab(), self.new_highlight)
    }

    /// The square of its plus.
    pub fn plus(&self) -> Rect {
        centered(self.new_tab(), self.plus)
    }

    /// The button that opens the menu of the profiles, joined to the one
    /// that opens a tab.
    pub fn profiles(&self) -> Rect {
        let new = self.new_tab();
        Rect::new(
            new.right,
            new.top,
            new.right + coord(self.profiles.into()),
            new.bottom,
        )
    }

    /// The part of that button that the pointer highlights.
    pub fn profiles_highlight(&self) -> Rect {
        centered_size(self.profiles(), self.profiles_highlight, self.new_highlight)
    }

    /// The rectangle of its chevron, which points down.
    pub fn chevron(&self) -> Rect {
        centered_size(self.profiles(), 2 * self.chevron, self.chevron)
    }

    /// The button that scrolls the tabs towards `side`, on that side of the
    /// strip, as high as the one that opens a tab, or `None` while they fit.
    /// In a column, it is as wide as it.
    pub fn scroll_button(&self, side: Side) -> Option<Rect> {
        if !self.overflow {
            return None;
        }
        let strip = self.strip();
        let width = coord(self.scroll_button.into());
        if self.column.is_some() {
            let top = match side {
                Side::Left => strip.top - width,
                Side::Right => strip.bottom,
            };
            return Some(Rect::new(strip.left, top, strip.right, top + width));
        }
        let left = match side {
            Side::Left => strip.left - width,
            Side::Right => strip.right,
        };
        let top = coord(self.top().into());
        Some(Rect::new(
            left,
            top,
            left + width,
            top + coord(self.new.into()),
        ))
    }

    /// The part of that button that the pointer highlights: in a column, as
    /// wide as the tabs.
    pub fn scroll_highlight(&self, side: Side) -> Option<Rect> {
        let button = self.scroll_button(side)?;
        let (width, height) = match self.column {
            Some(_) => (
                button.width().saturating_sub(2 * self.gap),
                self.scroll_highlight,
            ),
            None => (self.scroll_highlight, self.new_highlight),
        };
        Some(centered_size(button, width, height))
    }

    /// The rectangle of its chevron, which points to its side.
    pub fn scroll_chevron(&self, side: Side) -> Option<Rect> {
        let button = self.scroll_button(side)?;
        let (width, height) = match self.column {
            Some(_) => (2 * self.chevron, self.chevron),
            None => (self.chevron, 2 * self.chevron),
        };
        Some(centered_size(button, width, height))
    }

    /// The button that opens the explorer: on the left of the first tab or,
    /// while the tabs do not fit, of the button that scrolls them to the
    /// left, as high as the one that opens a tab.
    pub fn explorer(&self) -> Rect {
        let left = coord(self.gap.into());
        let top = coord(self.top().into());
        Rect::new(
            left,
            top,
            left + coord(self.explorer.into()),
            top + coord(self.new.into()),
        )
    }

    /// The square of that button that the pointer highlights.
    pub fn explorer_highlight(&self) -> Rect {
        centered(self.explorer(), self.explorer_highlight)
    }

    /// The rectangle of its folder.
    pub fn folder(&self) -> Rect {
        centered_size(self.explorer(), self.folder_width, self.folder_height)
    }

    /// The button that switches between the dark and the light theme: on the
    /// left of the one of the settings, with a gap between them.
    pub fn mode(&self) -> Rect {
        let right = i64::from(self.width)
            - 3 * i64::from(self.caption)
            - i64::from(self.settings)
            - 2 * i64::from(self.gap);
        self.button_up_to(right, self.mode)
    }

    /// The square of that button that the pointer highlights.
    pub fn mode_highlight(&self) -> Rect {
        centered(self.mode(), self.mode_highlight)
    }

    /// The square of its disc.
    pub fn disc(&self) -> Rect {
        centered(self.mode(), self.disc)
    }

    /// The button that opens the settings page: on the left of the buttons
    /// of the window, as high as the one that opens a tab.
    pub fn settings(&self) -> Rect {
        let right = i64::from(self.width) - 3 * i64::from(self.caption) - i64::from(self.gap);
        self.button_up_to(right, self.settings)
    }

    /// A button on the left of the ones of the window, as high as the one
    /// that opens a tab: `width` pixels wide, up to `right`.
    fn button_up_to(&self, right: i64, width: u32) -> Rect {
        let top = coord(self.top().into());
        Rect::new(
            clamped(right - i64::from(width)),
            top,
            clamped(right),
            top + coord(self.new.into()),
        )
    }

    /// The square of that button that the pointer highlights.
    pub fn settings_highlight(&self) -> Rect {
        centered(self.settings(), self.settings_highlight)
    }

    /// The square of its gear.
    pub fn gear(&self) -> Rect {
        centered(self.settings(), self.gear)
    }

    /// The button `button` of the window, on the right of the bar, as high
    /// as the whole bar, also over the band.
    pub fn caption(&self, button: CaptionButton) -> Rect {
        let width = i64::from(self.caption);
        let right = i64::from(self.width) - i64::from(button.on_the_right()) * width;
        Rect::new(
            clamped(right - width),
            0,
            clamped(right),
            coord(self.height().into()),
        )
    }

    /// The three buttons of the window together.
    pub fn captions(&self) -> Rect {
        self.caption(CaptionButton::Minimize)
            .union(self.caption(CaptionButton::Close))
    }

    /// The square of the glyph of the button `button` of the window, in its
    /// middle.
    pub fn glyph(&self, button: CaptionButton) -> Rect {
        centered(self.caption(button), self.glyph)
    }

    /// How far the square behind of the glyph of restore is from the one in
    /// front: as many pixels up as to the right.
    pub const fn glyph_offset(&self) -> u32 {
        self.glyph_offset
    }

    /// The part of the bar at `at`, or `None` outside the bar, and outside
    /// the column of the tabs, if they go in one. The buttons of the window
    /// take the whole height of the bar, and the tabs and the other buttons,
    /// the whole height of the row of tabs, below the band; and in a column,
    /// the tabs, its whole width but its right edge, which changes it. Only
    /// the part of a tab that is in the strip is under the pointer. What the
    /// pointer drags is in its gap, not where it is drawn, and its tabs have
    /// no close button there.
    pub fn part_at(&self, at: Point) -> Option<Part> {
        match self.column() {
            Some(column) if column.contains_point(at) => {
                if self.edge().is_some_and(|edge| edge.contains_point(at)) {
                    return Some(Part::Edge);
                }
            }
            column => {
                if !self.bar().contains_point(at) {
                    return None;
                }
                if let Some(button) = self.button_at(at) {
                    return Some(button);
                }
                if column.is_some() {
                    return Some(Part::Empty);
                }
            }
        }
        let along = self.along(at);
        for side in [Side::Left, Side::Right] {
            if self
                .scroll_button(side)
                .is_some_and(|button| self.extent(button).contains(&along))
            {
                return Some(Part::Scroll(side));
            }
        }
        let from_start = i64::from(along) - self.start();
        if !self.extent(self.strip()).contains(&along) || from_start < 0 {
            return Some(Part::Empty);
        }
        let from_start = from_start.unsigned_abs();
        // The last item that starts at the point or before it: the point is
        // on it, if it does not end before it.
        let after = self.slots.partition_point(|slot| slot.left <= from_start);
        let Some(last) = after.checked_sub(1) else {
            return Some(Part::Empty);
        };
        let slot = &self.slots[last];
        if from_start >= slot.left.saturating_add(slot.width.into()) {
            return Some(Part::Empty);
        }
        Some(match slot.item {
            Item::Tab { index, .. } => {
                // A tab that the pointer drags, alone or with its group, has
                // its close button where it is drawn, away from its gap.
                let dragged = self
                    .dragged
                    .is_some_and(|dragged| (dragged.at..dragged.at + dragged.len).contains(&last));
                let on_close = !dragged
                    && self
                        .close(index)
                        .is_some_and(|close| close.contains_point(at));
                if on_close {
                    Part::Close(index)
                } else {
                    Part::Tab(index)
                }
            }
            Item::Label { group, .. } => Part::Label(group),
            Item::Counter { group, .. } => Part::Counter(group),
        })
    }

    /// The button at `at`, which is in the bar, or its band, above the
    /// buttons that are not of the window: what does not go with the tabs.
    fn button_at(&self, at: Point) -> Option<Part> {
        let across = |rect: Rect| (rect.left..rect.right).contains(&at.x);
        for button in CaptionButton::ALL {
            if across(self.caption(button)) {
                return Some(Part::Caption(button));
            }
        }
        if at.y < coord(self.band.into()) {
            return Some(Part::Empty);
        }
        if across(self.explorer()) {
            return Some(Part::Explorer);
        }
        if across(self.mode()) {
            return Some(Part::Mode);
        }
        if across(self.settings()) {
            return Some(Part::Settings);
        }
        if across(self.new_tab()) {
            return Some(Part::New);
        }
        if across(self.profiles()) {
            return Some(Part::Profiles);
        }
        None
    }

    /// Scrolls the strip `pixels` towards the last tab or, if they are
    /// negative, towards the first one, as far as it can. Returns whether
    /// it scrolled.
    pub fn scroll_by(&mut self, pixels: i64) -> bool {
        let target = i64::from(self.scroll).saturating_add(pixels).max(0);
        self.scroll_to(target.unsigned_abs())
    }

    /// Scrolls the strip an item towards `side`, as the buttons do: until
    /// the first tab, label or counter that it hides on that side, even in
    /// part, is all in it, as in Firefox. A strip past the end of the row,
    /// after tabs closed in place, stays past it as far as it can, as when a
    /// dragged tab pushes it. Returns whether it scrolled.
    pub fn step(&mut self, side: Side) -> bool {
        let scroll = u64::from(self.scroll);
        let target = match side {
            // The first item that is all in the strip, and the one before.
            Side::Left => {
                let first = self.slots.partition_point(|slot| slot.left < scroll);
                first
                    .checked_sub(1)
                    .and_then(|before| self.slots.get(before))
                    .map_or(0, |slot| slot.left)
            }
            Side::Right => {
                let viewport = u64::from(self.viewport());
                let end = scroll.saturating_add(viewport);
                // The first item that is not all in the strip.
                let hidden = self
                    .slots
                    .partition_point(|slot| slot.left.saturating_add(slot.width.into()) <= end);
                match self.slots.get(hidden) {
                    Some(slot) => slot
                        .left
                        .saturating_add(slot.width.into())
                        .saturating_sub(viewport),
                    None => return false,
                }
            }
        };
        self.scroll_within(target, self.max_scroll().max(self.scroll))
    }

    /// Scrolls the strip `turn` 120ths of a step of the wheel towards the
    /// last tab or, if it is negative, towards the first one, an item for
    /// each step, as the buttons: the item that the left side of the strip
    /// is on, towards the last tab, or the one that it goes into, towards
    /// the first one, goes by whole, and what is left of the turn goes on to
    /// the next item, at its width. So a part of a step scrolls that part
    /// of an item, the strip keeps how far into its items it is, and a label
    /// is a step of its own wherever the strip starts (ADR 0045). While all
    /// the items are tabs, a step is a tab, as since 2.8. `rest` is how far
    /// the strip is past its scroll, in 120ths of a pixel, which this takes
    /// and leaves for the next turn. Returns whether it scrolled.
    pub fn wheel(&mut self, turn: i64, rest: &mut u32) -> bool {
        let step = u64::from(WHEEL_DELTA.unsigned_abs());
        let last = u64::from(self.max_scroll()).saturating_mul(step);
        let mut at = u64::from(self.scroll)
            .saturating_mul(step)
            .saturating_add(u64::from(*rest))
            .min(last);
        let forward = turn > 0;
        // The item that the turn starts in.
        let before = if forward { at } else { at.saturating_sub(1) };
        let point = before / step;
        let mut item = self
            .slots
            .partition_point(|slot| slot.left <= point)
            .saturating_sub(1);
        // How far the turn goes, in 120ths of a pixel at the width of
        // `item`.
        let mut travel = self.slots.get(item).map_or(0, |slot| {
            turn.unsigned_abs().saturating_mul(slot.width.into())
        });
        while travel > 0 {
            let Some(slot) = self.slots.get(item) else {
                break;
            };
            let start = slot.left.saturating_mul(step);
            let end = slot
                .left
                .saturating_add(slot.width.into())
                .saturating_mul(step);
            let room = if forward {
                end.saturating_sub(at)
            } else {
                at.saturating_sub(start)
            };
            if travel < room {
                at = if forward { at + travel } else { at - travel };
                break;
            }
            at = if forward { end } else { start };
            let next = if forward {
                item.checked_add(1)
            } else {
                item.checked_sub(1)
            };
            let Some((next, width)) =
                next.and_then(|next| Some((next, self.slots.get(next)?.width)))
            else {
                break;
            };
            travel = (travel - room)
                .saturating_mul(width.into())
                .checked_div(slot.width.into())
                .unwrap_or(0);
            item = next;
        }
        let at = at.min(last);
        *rest = u32::try_from(at % step).unwrap_or(0);
        self.scroll_to(at / step)
    }

    /// Scrolls the strip as little as it can so that the tab at `index` is
    /// all in it, or its left side, if the strip is narrower than a tab:
    /// the one that is shown is always in view. Returns whether it
    /// scrolled.
    pub fn reveal(&mut self, index: usize) -> bool {
        let Some(slot) = self.tab_slot(index).copied() else {
            return false;
        };
        self.reveal_slot(slot)
    }

    /// Scrolls the strip as little as it can so that the label of the group
    /// at `group` is all in it, with its margins, as [`reveal`](Self::reveal)
    /// does with a tab: a menu opens below it, or its name is edited in it
    /// (subphase 6.3). Returns whether it scrolled.
    pub fn reveal_label(&mut self, group: usize) -> bool {
        let Some(slot) =
            self.find(|item| matches!(item, Item::Label { group: of, .. } if of == group))
        else {
            return false;
        };
        self.reveal_slot(slot)
    }

    /// Scrolls the strip as little as it can so that `slot` is all in it,
    /// or its left side, if the strip is narrower. A strip past the end of
    /// the row, after tabs closed in place, stays past it as far as it can.
    /// Returns whether it scrolled.
    fn reveal_slot(&mut self, slot: Slot) -> bool {
        if !self.overflow {
            return false;
        }
        let left = slot.left;
        let right = left.saturating_add(slot.width.into());
        let scroll = u64::from(self.scroll);
        let viewport = u64::from(self.viewport());
        let target = if left < scroll {
            left
        } else if right > scroll + viewport {
            right.saturating_sub(viewport).min(left)
        } else {
            return false;
        };
        self.scroll_within(target, self.max_scroll().max(self.scroll))
    }

    /// The pointer drags the tab at `index` so that its left side goes to
    /// `left`, a coordinate of the bar, or its top in a column, where the
    /// tabs go up and down (subphases 6.4, 6.5 and 10.4). The only tab
    /// of a group, which hides none of its tabs, takes its group whole: its
    /// label goes with it, as in Chrome. The tab is drawn there, as far as
    /// it can go: always in the strip, and between the first and the last
    /// places where it can go. Its gap goes to the place nearest to where it
    /// is drawn, where it goes if it is dropped, and which keeps the groups
    /// whole: a tab goes anywhere but into a collapsed group, other than the
    /// one where it is the active tab, and a group goes before or after each
    /// other group, its label and all its items. On a tie, the gap stays. The
    /// items between the old gap and the new one move a slot to fill it. A
    /// tab takes the group of its gap, as Chrome decides it (see
    /// [`dragged_into`](Self::dragged_into)). Returns what changed: where the
    /// tab, or its group, was drawn and where it is now, in one area if they
    /// touch, or in two if they are apart, as after a quick move, so that
    /// what is between them is not drawn again; and the columns of the items
    /// that moved, from one gap to the other, and of its gap if the tab
    /// changed its group, as far as they are in the strip. The areas are
    /// empty where nothing changed. A tab that the bar does not show is not
    /// dragged, nor is another tab or group while one is.
    pub fn drag(&mut self, index: usize, left: i32) -> [Rect; 3] {
        let Some(at) = self.tab_slots.get(index).copied().flatten() else {
            return [Rect::EMPTY; 3];
        };
        let dragged = match self.dragged {
            Some(dragged) if self.dragged() == Some(index) => dragged,
            Some(_) => return [Rect::EMPTY; 3],
            None => self.block_of(at),
        };
        // Its block starts that far on the left of it, from its label.
        let offset = self.slots[at]
            .left
            .saturating_sub(self.slots[dragged.at].left);
        let offset = offset.saturating_add(self.inset().into());
        self.drag_block(dragged, left.saturating_sub(clamped(signed(offset))))
    }

    /// The pointer drags the group at `group` by its label, so that the left
    /// side of its chip goes to `left`, a coordinate of the bar, or its top in
    /// a column (subphases 6.5 and 10.4): the label and what the row shows of
    /// the group after it go together, as [`drag`](Self::drag) takes a tab,
    /// and never into another group. The bar shows the group collapsed
    /// meanwhile, as Chrome and Firefox, so its label goes alone. Returns
    /// what changed, as [`drag`](Self::drag). Nothing is dragged if the row
    /// has no label of the group, or while the pointer drags something else.
    pub fn drag_group(&mut self, group: usize, left: i32) -> [Rect; 3] {
        let Some(at) = self
            .slots
            .iter()
            .position(|slot| matches!(slot.item, Item::Label { group: of, .. } if of == group))
        else {
            return [Rect::EMPTY; 3];
        };
        let dragged = match self.dragged {
            Some(dragged) if dragged.at == at => dragged,
            Some(_) => return [Rect::EMPTY; 3],
            None => self.block_of(at),
        };
        let margin = clamped(self.chip_margin().into());
        self.drag_block(dragged, left.saturating_sub(margin))
    }

    /// The index of the tab that the pointer drags, if it drags one, alone
    /// or with its group, of which it is the only tab: none of the tabs of a
    /// group with more tabs that it drags whole.
    pub fn dragged(&self) -> Option<usize> {
        let dragged = self.dragged?;
        let mut tab = None;
        for slot in self.slots.get(dragged.at..dragged.at + dragged.len)? {
            match slot.item {
                Item::Tab { index, .. } if tab.is_none() => tab = Some(index),
                // Another tab of the group, or the counter of its hidden
                // ones.
                Item::Tab { .. } | Item::Counter { .. } => return None,
                Item::Label { .. } => {}
            }
        }
        tab
    }

    /// The index of the group that the pointer drags whole, from its label
    /// or with its only tab, if it drags one (subphase 6.5).
    pub fn dragged_group(&self) -> Option<usize> {
        match self.slots.get(self.dragged?.at)?.item {
            Item::Label { group, .. } => Some(group),
            Item::Tab { .. } | Item::Counter { .. } => None,
        }
    }

    /// The group where the tab that the pointer drags goes if it is dropped
    /// now, as the bar shows it (subphase 6.5), as Chrome decides it
    /// (`CalculateGroupForDraggedTabs`): between two items of a group, that
    /// group; right after the last tab of an expanded group, that group if
    /// the tab leans into it, with its left side a quarter of its width
    /// before the end of the group, or if it is in the group already, while
    /// its left side does not go past that end, and the pointer does not
    /// want it past the end of the row; and otherwise none. `None` too
    /// while it drags no tab, or a group.
    pub fn dragged_into(&self) -> Option<usize> {
        match self.slots.get(self.dragged?.at)?.item {
            Item::Tab { group, .. } => group,
            Item::Label { .. } | Item::Counter { .. } => None,
        }
    }

    /// The item before the gap of what the pointer drags: it goes after it
    /// if it is dropped now, or first, with `None`. Also `None` while the
    /// pointer drags nothing.
    pub fn drop_after(&self) -> Option<Item> {
        let at = self.dragged?.at;
        self.slots.get(at.checked_sub(1)?).map(|slot| slot.item)
    }

    /// The side of the strip against which the pointer pushes what it
    /// drags, if the strip hides on that side places where it can go: the
    /// strip scrolls towards it. The pointer pushes it when it wants it past
    /// that side, even by a pixel: what only touches it, as the buttons that
    /// scroll leave a tab, is not pushed.
    pub fn pushed(&self) -> Option<Side> {
        let dragged = self.dragged?;
        if !self.overflow {
            return None;
        }
        let width = signed(self.block_width(dragged));
        let (low, high) = self.bounds(dragged);
        let wanted = i64::from(dragged.wanted).saturating_sub(self.start());
        let scroll = i64::from(self.scroll);
        let end = scroll.saturating_add(self.viewport().into());
        if wanted < scroll && signed(low) < scroll {
            Some(Side::Left)
        } else if wanted.saturating_add(width) > end && signed(high).saturating_add(width) > end {
            Some(Side::Right)
        } else {
            None
        }
    }

    /// The drag ends, and what the pointer dragged goes back to where it
    /// was when the drag started, and a tab to its group: Esc, or the loss
    /// of the mouse, cancelled it. Returns what changed: where it was
    /// drawn, and the columns from its gap to its slot, as far as they are
    /// in the strip.
    pub fn cancel_drag(&mut self) -> [Rect; 2] {
        let Some(dragged) = self.dragged else {
            return [Rect::EMPTY; 2];
        };
        let drawn = self.dragged_area();
        self.dragged = None;
        let mut regrouped = false;
        if dragged.len == 1
            && let Some(Item::Tab { group, .. }) =
                self.slots.get_mut(dragged.at).map(|slot| &mut slot.item)
        {
            regrouped = mem::replace(group, dragged.group) != dragged.group;
        }
        if dragged.at != dragged.from {
            self.move_block(dragged.at, dragged.len, dragged.from);
            self.place();
        }
        let (first, last) = (dragged.at.min(dragged.from), dragged.at.max(dragged.from));
        [
            drawn,
            self.slots_area(first, last + dragged.len - 1, regrouped),
        ]
    }

    /// The drag of a tab ends, and the tab stays in its gap, in the group
    /// of its gap, where the tabs move it, to the place `to` of their order:
    /// each tab of the row gets its new index. Returns what changed: where
    /// the tab was drawn, and its slot, as far as they are in the strip. A
    /// group that the pointer drags is not dropped here: its drag lasts
    /// until the bar takes the row again, which it must do once the tabs
    /// move the group, even if [`has_row`](Self::has_row) finds the same
    /// items, as when two groups of the same shape swap their places.
    pub fn drop_dragged(&mut self, to: usize) -> [Rect; 2] {
        let (Some(from), None) = (self.dragged(), self.dragged_group()) else {
            return [Rect::EMPTY; 2];
        };
        let drawn = self.tab_area(from);
        self.dragged = None;
        for slot in &mut self.slots {
            if let Item::Tab { index, .. } = &mut slot.item {
                *index = moved(*index, from, to);
            }
        }
        self.place();
        [drawn, self.tab_area(to)]
    }

    /// The tabs that the row has, by their index, in the order of the row:
    /// while a tab is dragged, with it in its gap.
    pub fn tab_order(&self) -> impl Iterator<Item = usize> + '_ {
        self.slots.iter().filter_map(|slot| match slot.item {
            Item::Tab { index, .. } => Some(index),
            Item::Label { .. } | Item::Counter { .. } => None,
        })
    }

    /// Scrolls the strip to `target`, or as far as it can. Returns whether
    /// it scrolled. A tab or a group that the pointer drags keeps the place
    /// that the pointer wants for it in the bar, and its gap follows it.
    fn scroll_to(&mut self, target: u64) -> bool {
        self.scroll_within(target, self.max_scroll())
    }

    /// Scrolls the strip to `target`, or as far as `limit`, as
    /// [`scroll_to`](Self::scroll_to) does.
    fn scroll_within(&mut self, target: u64, limit: u32) -> bool {
        let scroll = u32::try_from(target.min(limit.into())).unwrap_or(0);
        let scrolled = mem::replace(&mut self.scroll, scroll) != scroll;
        if scrolled {
            self.redrag();
        }
        scrolled
    }

    /// Where the row starts, its first item, or where it would be: after the
    /// button that opens the explorer and the gaps on its sides or, while the
    /// tabs do not fit, at the left of the strip, minus its scroll. In a
    /// column, its first tab is drawn a gap below the bar.
    fn start(&self) -> i64 {
        if self.overflow {
            i64::from(self.extent(self.strip()).start) - i64::from(self.scroll)
        } else if self.column.is_some() {
            i64::from(self.height()) + i64::from(self.head())
        } else {
            i64::from(self.lead())
        }
    }

    /// How far a tab is drawn from the start of its slot: in a column, half
    /// of the gap between it and the one before it.
    const fn inset(&self) -> u32 {
        if self.column.is_some() {
            self.gap / 2
        } else {
            0
        }
    }

    /// The room between the bar and the first slot of a column: what is left
    /// of the gap above its first tab.
    const fn head(&self) -> u32 {
        self.gap.saturating_sub(self.inset())
    }

    /// From where to where the tabs, the labels and the counters go across
    /// `column`: with a gap on each side and, below the label of their
    /// group, if `below`, a little to the right.
    fn across(&self, column: Rect, below: bool) -> Range<i32> {
        let indent = if below { self.indent } else { 0 };
        let left = column.left + coord(self.gap.saturating_add(indent).into());
        let right = column.right - coord(self.gap.into());
        left..right.max(left)
    }

    /// The width on the left of the tabs, or of the button that scrolls
    /// them to the left: the button that opens the explorer, with a gap on
    /// each side.
    const fn lead(&self) -> u32 {
        self.gap.saturating_mul(2).saturating_add(self.explorer)
    }

    /// The top of the tabs, as they are drawn, and of the buttons that open
    /// the explorer or a tab, or scroll the strip: the gap below the band.
    const fn top(&self) -> u32 {
        self.band.saturating_add(self.gap)
    }

    /// The width of the bar that is not for the tabs: the button that opens
    /// the explorer and the gaps on its sides, the gaps after the last tab
    /// and after the button of the profiles, the buttons that open a tab,
    /// the narrowest room to drag the window, the buttons of the theme and of
    /// the settings with the gap after each one, and the buttons of the
    /// window.
    const fn fixed(&self) -> u32 {
        self.lead()
            .saturating_add(self.gap.saturating_mul(4))
            .saturating_add(self.new)
            .saturating_add(self.profiles)
            .saturating_add(self.drag)
            .saturating_add(self.mode)
            .saturating_add(self.settings)
            .saturating_add(self.caption.saturating_mul(3))
    }

    /// The width of the bar without what is not for the tabs: where the tabs
    /// go while they fit. In a column, its height, below its first gap.
    const fn room(&self) -> u32 {
        match self.column {
            Some(column) => column
                .bottom
                .saturating_sub(self.height())
                .saturating_sub(self.head()),
            None => self.width.saturating_sub(self.fixed()),
        }
    }

    /// The width of the strip while the tabs do not fit: the room without
    /// the buttons that scroll it. In a column, its height without them.
    const fn viewport(&self) -> u32 {
        let room = match self.column {
            Some(column) => column.bottom.saturating_sub(self.height()),
            None => self.room(),
        };
        room.saturating_sub(2 * self.scroll_button)
    }

    /// The height of the tabs as they are drawn: the row without the gap
    /// above them. In a column, the height of those of one line.
    const fn tab_height(&self) -> u32 {
        self.row.saturating_sub(self.gap)
    }

    /// The height of the slot of a tab in `column`: with the gap between it
    /// and the next one.
    const fn tab_slot_height(&self, column: Column) -> u32 {
        if column.folders {
            self.two_lines.saturating_add(self.gap)
        } else {
            self.row
        }
    }

    /// Gives the tabs their width: the widest one if they fit, and otherwise
    /// all alike, as wide as they fit next to the labels and the counters,
    /// down to the narrowest one; below it, they keep it, and the strip
    /// scrolls them. In a column, they always have the same height, and the
    /// strip scrolls them if they are higher than it. The scroll stays, as
    /// far as the strip can scroll.
    fn fit(&mut self) {
        if let Some(column) = self.column {
            self.tab_width = self.tab_slot_height(column);
            self.place();
            self.overflow = self.row_width > self.room().into();
        } else {
            self.share();
            self.place();
        }
        self.scroll = self.scroll.min(self.max_scroll());
        self.redrag();
    }

    /// Shares the room of the bar among the tabs: see [`fit`](Self::fit).
    fn share(&mut self) {
        let (mut fixed, mut tabs) = (0_u64, 0_u64);
        for slot in &self.slots {
            match slot.item {
                Item::Tab { .. } => tabs += 1,
                Item::Label { text, .. } | Item::Counter { text, .. } => {
                    fixed = fixed.saturating_add(self.chips.slot(text).into());
                }
            }
        }
        let room = u64::from(self.room()).saturating_sub(fixed);
        let width = u32::try_from(room / tabs.max(1))
            .unwrap_or(u32::MAX)
            .min(self.max_tab);
        self.overflow = width < self.min_tab;
        self.tab_width = if self.overflow { self.min_tab } else { width };
    }

    /// Puts each item of the row right after the one before it, the tabs
    /// with their width, and keeps the slot of each tab. In a column, the
    /// labels and the counters have the height of a tab of one line.
    fn place(&mut self) {
        let (chips, tab_width) = (self.chips, self.tab_width);
        let line = self.column.map(|_| self.row);
        let mut left = 0_u64;
        self.tab_slots.clear();
        for (at, slot) in self.slots.iter_mut().enumerate() {
            slot.left = left;
            slot.width = match slot.item {
                Item::Tab { index, .. } => {
                    if self.tab_slots.len() <= index {
                        self.tab_slots.resize(index + 1, None);
                    }
                    self.tab_slots[index] = Some(at);
                    tab_width
                }
                Item::Label { text, .. } | Item::Counter { text, .. } => {
                    line.unwrap_or_else(|| chips.slot(text))
                }
            };
            left = left.saturating_add(slot.width.into());
        }
        self.row_width = left;
    }

    /// The row has the items of `row`, without their places yet. What the
    /// pointer dragged is no longer dragged.
    fn fill(&mut self, row: impl IntoIterator<Item = Item>) {
        self.dragged = None;
        self.slots.clear();
        self.slots.extend(row.into_iter().map(|item| Slot {
            item,
            left: 0,
            width: 0,
        }));
    }

    /// The first slot of the row whose item is `wanted`.
    fn find(&self, wanted: impl Fn(Item) -> bool) -> Option<Slot> {
        self.slots.iter().copied().find(|slot| wanted(slot.item))
    }

    /// The slot of the tab at `index`, if the bar shows it.
    fn tab_slot(&self, index: usize) -> Option<&Slot> {
        let slot = self.tab_slots.get(index).copied().flatten()?;
        self.slots.get(slot)
    }

    /// The slot of the tab at `index`, where it is drawn, if the bar shows
    /// it: where it is or, while the pointer drags it, alone or with its
    /// group, where the pointer took it.
    fn drawn(&self, index: usize) -> Option<Slot> {
        let at = self.tab_slots.get(index).copied().flatten()?;
        self.shown(at)
    }

    /// The slot at `at`, where it is drawn: while the pointer drags it, with
    /// the rest of what it drags, where the pointer took it.
    fn shown(&self, at: usize) -> Option<Slot> {
        let mut slot = *self.slots.get(at)?;
        if let Some(dragged) = self.dragged
            && (dragged.at..dragged.at + dragged.len).contains(&at)
        {
            let into = slot.left.saturating_sub(self.slots[dragged.at].left);
            slot.left = dragged.left.saturating_add(into);
        }
        Some(slot)
    }

    /// The first slot of the row whose item is `wanted`, where it is drawn.
    fn find_shown(&self, wanted: impl Fn(Item) -> bool) -> Option<Slot> {
        let at = self.slots.iter().position(|slot| wanted(slot.item))?;
        self.shown(at)
    }

    /// The item at `at` of the row as the tabs have it until the pointer
    /// drops what it drags: with that where it was, and a tab in the group
    /// that it had.
    fn undragged(&self, at: usize) -> Option<Item> {
        let Some(dragged) = self.dragged else {
            return self.slots.get(at).map(|slot| slot.item);
        };
        let (from, len) = (dragged.from, dragged.len);
        let now = if (from..from + len).contains(&at) {
            dragged.at + (at - from)
        } else {
            // Its place among the other items, and then in the row with
            // the block where it is now.
            let other = if at < from { at } else { at - len };
            if other < dragged.at {
                other
            } else {
                other + len
            }
        };
        let mut item = self.slots.get(now)?.item;
        if now == dragged.at
            && let Item::Tab { group, .. } = &mut item
        {
            *group = dragged.group;
        }
        Some(item)
    }

    /// What the pointer drags when it takes the item in the slot at `at`:
    /// the group of a label whole, its label and the items of the row that
    /// follow it in the group; the only tab of a group that hides none of
    /// its tabs, with its label, as in Chrome; or a tab alone, which may
    /// change its group (subphase 6.5).
    fn block_of(&self, at: usize) -> Dragged {
        let item = self.slots[at].item;
        // How many items of the group of the one at `start` follow it in the
        // row, with it.
        let run = |start: usize| {
            let group = self.slots[start].item.group();
            self.slots[start..]
                .iter()
                .take_while(|slot| slot.item.group() == group)
                .count()
        };
        let (from, len) = match item {
            Item::Label { .. } => (at, run(at)),
            Item::Tab { group: Some(_), .. }
                if at > 0
                    && matches!(self.slots[at - 1].item, Item::Label { .. })
                    && run(at - 1) == 2 =>
            {
                (at - 1, 2)
            }
            Item::Tab { .. } | Item::Counter { .. } => (at, 1),
        };
        let group = match item {
            Item::Tab { group, .. } if len == 1 => group,
            Item::Tab { .. } | Item::Label { .. } | Item::Counter { .. } => None,
        };
        Dragged {
            from,
            at: from,
            len,
            group,
            wanted: 0,
            left: self.slots[from].left,
        }
    }

    /// Goes on with the drag of `dragged`, or starts it, with the pointer
    /// that wants its left side at `wanted`, a coordinate of the bar: see
    /// [`drag`](Self::drag).
    fn drag_block(&mut self, dragged: Dragged, wanted: i32) -> [Rect; 3] {
        self.dragged = Some(dragged);
        let before = self.dragged_area();
        self.dragged = Some(Dragged { wanted, ..dragged });
        let gap = self.redrag();
        let after = self.dragged_area();
        let (left, right) = (self.extent(before), self.extent(after));
        let [was, is] = if after == before {
            [Rect::EMPTY; 2]
        } else if left.end < right.start || right.end < left.start {
            [before, after]
        } else {
            [before.union(after), Rect::EMPTY]
        };
        [was, is, gap]
    }

    /// What changes when what the pointer drags moves: where it is drawn,
    /// below the band, with the separator on its right, which belongs to
    /// the next tab, as far as it is in the strip.
    fn dragged_area(&self) -> Rect {
        self.dragged.map_or(Rect::EMPTY, |dragged| {
            self.stretch(dragged.left, self.block_width(dragged), true)
        })
    }

    /// How wide what the pointer drags is: all its slots.
    fn block_width(&self, dragged: Dragged) -> u64 {
        self.slots
            .get(dragged.at..dragged.at + dragged.len)
            .map_or(0, |slots| {
                slots.iter().map(|slot| u64::from(slot.width)).sum()
            })
    }

    /// Moves the `len` slots at `from` of the row so that they start at
    /// `to`, and the ones between move to fill the gap that they leave.
    fn move_block(&mut self, from: usize, len: usize, to: usize) {
        if to < from {
            self.slots[to..from + len].rotate_right(len);
        } else {
            self.slots[from..to + len].rotate_left(len);
        }
    }

    /// Puts what the pointer drags where the pointer wants it, as far as it
    /// can go, its gap in the place nearest to it, and a tab in the group of
    /// its gap: after the pointer moved, or the widths of the row or its
    /// scroll changed. It stays between the first and the last of its
    /// places, and in the strip, which comes first: what is wider than the
    /// strip starts at its left side, even past its last place. Returns the
    /// columns of the items that moved, from where the gap was to where it
    /// is, with the separator after them, as far as they are in the strip,
    /// and, if a tab changed its group, its gap and where it is drawn; or
    /// nothing, if neither changed.
    fn redrag(&mut self) -> Rect {
        let Some(mut dragged) = self.dragged else {
            return Rect::EMPTY;
        };
        let width = self.block_width(dragged);
        let (low, high) = self.bounds(dragged);
        let wanted = i64::from(dragged.wanted).saturating_sub(self.start());
        let mut left = wanted.min(signed(high)).max(signed(low));
        if self.overflow {
            let scroll = i64::from(self.scroll);
            let last = scroll
                .saturating_add(self.viewport().into())
                .saturating_sub(signed(width));
            left = left.min(last).max(scroll);
        }
        let left = left.unsigned_abs();
        let mut nearest = (u64::MAX, dragged.at);
        self.gaps(dragged, |gap, at| {
            let distance = at.abs_diff(left);
            if distance < nearest.0 || (distance == nearest.0 && gap == dragged.at) {
                nearest = (distance, gap);
            }
        });
        let (from, to) = (dragged.at, nearest.1);
        dragged.left = left;
        dragged.at = to;
        self.dragged = Some(dragged);
        let (first, last) = (from.min(to), from.max(to) + dragged.len - 1);
        let mut damage = Rect::EMPTY;
        if to != from {
            self.move_block(from, dragged.len, to);
            self.place();
            damage = self.slots_area(first, last, false);
        }
        // A tab takes the group of its gap (subphase 6.5).
        let group = self.group_at_gap(dragged, wanted);
        if let Some(Item::Tab { group: of, .. }) = self.slots.get_mut(to).map(|slot| &mut slot.item)
            && *of != group
        {
            *of = group;
            damage = self
                .slots_area(first, last, true)
                .union(self.dragged_area());
        }
        damage
    }

    /// The group of the tab that the pointer drags alone in its gap, which
    /// is `dragged`, with the pointer that wants its left side `wanted`
    /// pixels from the start of the row: see
    /// [`dragged_into`](Self::dragged_into).
    fn group_at_gap(&self, dragged: Dragged, wanted: i64) -> Option<usize> {
        let at = dragged.at;
        let Some(Item::Tab { group: current, .. }) = self.slots.get(at).map(|slot| slot.item)
        else {
            return None;
        };
        let before = at
            .checked_sub(1)
            .and_then(|before| self.slots.get(before))
            .map(|slot| slot.item);
        let after = self.slots.get(at + 1).map(|slot| slot.item);
        let left = before.and_then(Item::group);
        if left.is_some() && left == after.and_then(Item::group) {
            return left;
        }
        let Some(Item::Tab {
            group: Some(group), ..
        }) = before
        else {
            return None;
        };
        if self.is_collapsed(group) {
            return None;
        }
        // The end of the group.
        let edge = signed(self.slots[at].left);
        if after.is_none() && wanted > edge {
            return None;
        }
        let buffer = signed(u64::from(self.slots[at].width) / 4);
        let edge = if current == Some(group) {
            edge
        } else {
            edge.saturating_sub(buffer)
        };
        (signed(dragged.left) <= edge).then_some(group)
    }

    /// Whether the group at `group` is collapsed, as its label says.
    fn is_collapsed(&self, group: usize) -> bool {
        self.slots.iter().any(|slot| {
            matches!(slot.item, Item::Label { group: of, collapsed: true, .. } if of == group)
        })
    }

    /// Calls `visit` with each place where `dragged`, what the pointer
    /// drags, can go, and how far its left side would be from the start of
    /// the row there: before each other item of the row, or after the last
    /// one, without splitting a group. A tab goes anywhere but between two
    /// items of a collapsed group, other than the one where it is the
    /// active tab; and a group, before or after each other group, its label
    /// and all its items. Each place is the first slot that it would have
    /// there.
    fn gaps(&self, dragged: Dragged, mut visit: impl FnMut(usize, u64)) {
        let Some(first) = self.slots.get(dragged.at) else {
            return;
        };
        let whole = matches!(first.item, Item::Label { .. });
        let block = dragged.at..dragged.at + dragged.len;
        let mut others = self
            .slots
            .iter()
            .enumerate()
            .filter(|(at, _)| !block.contains(at))
            .map(|(_, slot)| slot);
        // The item before the place, and whether the last label so far is
        // of a collapsed group.
        let (mut before, mut left, mut collapsed) = (None::<Item>, 0_u64, false);
        for gap in 0.. {
            let after = others.next();
            let inside = before
                .and_then(Item::group)
                .filter(|group| after.and_then(|after| after.item.group()) == Some(*group));
            let fits = match inside {
                None => true,
                Some(_) if whole => false,
                Some(group) => !collapsed || dragged.group == Some(group),
            };
            if fits {
                visit(gap, left);
            }
            let Some(after) = after else {
                break;
            };
            if let Item::Label {
                collapsed: folded, ..
            } = after.item
            {
                collapsed = folded;
            }
            left = left.saturating_add(after.width.into());
            before = Some(after.item);
        }
    }

    /// How far the leftmost and the rightmost places where `dragged` can go
    /// are from the start of the row: see [`gaps`](Self::gaps). Its own
    /// place is one of them.
    fn bounds(&self, dragged: Dragged) -> (u64, u64) {
        let here = self.slots.get(dragged.at).map_or(0, |slot| slot.left);
        let (mut low, mut high) = (here, here);
        self.gaps(dragged, |_, left| {
            low = low.min(left);
            high = high.max(left);
        });
        (low, high)
    }

    /// The chip of a label or a counter in `slot`: without its margins, in
    /// the middle of the height of the tabs. In a column, on the left of its
    /// slot, as wide as its text needs, as far as the column has room.
    fn chip(&self, slot: Slot) -> Rect {
        let start = self
            .start()
            .saturating_add(signed(slot.left))
            .saturating_add(self.chip_margin().into());
        if let Some(column) = self.column() {
            let (text, below) = match slot.item {
                Item::Label { text, .. } => (text, false),
                Item::Counter { text, .. } => (text, true),
                Item::Tab { .. } => (0, false),
            };
            let across = self.across(column, below);
            let right = across
                .start
                .saturating_add(coord(self.chips.width(text).into()));
            return Rect::new(
                across.start,
                clamped(start),
                right.min(across.end),
                clamped(start.saturating_add(self.chips.height.into())),
            );
        }
        let width = slot
            .width
            .saturating_sub(self.chips.margin.saturating_mul(2));
        let top = self.top() + self.chip_top();
        Rect::new(
            clamped(start),
            coord(top.into()),
            clamped(start.saturating_add(width.into())),
            coord(top.saturating_add(self.chips.height).into()),
        )
    }

    /// How far the chip of a label or a counter is from the start of its
    /// slot: its margin or, in a column, where it is in the middle of the
    /// height of a tab of one line.
    const fn chip_margin(&self) -> u32 {
        if self.column.is_some() {
            self.inset().saturating_add(self.chip_top())
        } else {
            self.chips.margin
        }
    }

    /// How far a chip is from the top of a tab of one line, in the middle of
    /// its height.
    const fn chip_top(&self) -> u32 {
        self.tab_height().saturating_sub(self.chips.height) / 2
    }

    /// The part of the row of tabs that starts `left` pixels from its start
    /// and is `width` pixels wide, below the band, as far as it is in the
    /// strip; with the separator on its right, which belongs to the next tab,
    /// if `separator`. In a column, which has none, it is as wide as it.
    fn stretch(&self, left: u64, width: u64, separator: bool) -> Rect {
        let left = self.start().saturating_add(signed(left));
        let right = left.saturating_add(signed(width));
        let area = match self.column() {
            Some(column) => Rect::new(column.left, clamped(left), column.right, clamped(right)),
            None => Rect::new(
                clamped(left),
                coord(self.band.into()),
                clamped(right.saturating_add(separator.into())),
                coord(self.height().into()),
            ),
        };
        area.intersection(self.strip())
    }

    /// The part of the row of tabs from the slot at `first` to the one at
    /// `last`, with the separator after it, as far as it is in the strip: see
    /// [`stretch`](Self::stretch). If a tab changed its group there, which
    /// `regrouped` says, with the ends of the lines of the groups around it:
    /// in a column, a line goes from tab to tab, so where its tabs begin or
    /// end now, it is in the gap of the slot before them or after them.
    fn slots_area(&self, first: usize, last: usize, regrouped: bool) -> Rect {
        let (Some(first), Some(last)) = (self.slots.get(first), self.slots.get(last)) else {
            return Rect::EMPTY;
        };
        let (mut left, mut right) = (first.left, last.left.saturating_add(last.width.into()));
        if regrouped && self.column.is_some() {
            let inset = self.inset();
            left = left.saturating_sub(self.gap.saturating_sub(inset).into());
            right = right.saturating_add(inset.into());
        }
        self.stretch(left, right.saturating_sub(left), true)
    }

    /// Where the text of `chip` goes: inside its paddings.
    fn text(&self, chip: Rect) -> Rect {
        let padding = coord(self.chips.padding.into());
        let left = chip.left.saturating_add(padding);
        let right = chip.right.saturating_sub(padding).max(left);
        Rect::new(left, chip.top, right, chip.bottom)
    }
}

/// A row of `tabs` tabs outside the groups, all shown.
fn plain(tabs: usize) -> impl Iterator<Item = Item> {
    (0..tabs).map(|index| Item::Tab { index, group: None })
}

/// Where the item at `at` of a sequence goes when the one at `from` moves to
/// `to`, and the ones between move a place to fill the gap that it leaves.
const fn moved(at: usize, from: usize, to: usize) -> usize {
    if at == from {
        to
    } else if from < at && at <= to {
        at - 1
    } else if to <= at && at < from {
        at + 1
    } else {
        at
    }
}

/// A distance of the row of tabs as a signed number of pixels.
fn signed(pixels: u64) -> i64 {
    i64::try_from(pixels).unwrap_or(i64::MAX)
}

/// A position of the row of tabs as a coordinate of the window: a tab
/// hidden far away from the strip stays far away.
fn clamped(value: i64) -> i32 {
    i32::try_from(value).unwrap_or(if value < 0 { i32::MIN } else { i32::MAX })
}

/// The square of `side` pixels in the middle of `rect`.
fn centered(rect: Rect, side: u32) -> Rect {
    centered_size(rect, side, side)
}

/// The rectangle of `width` by `height` pixels in the middle of `rect`.
fn centered_size(rect: Rect, width: u32, height: u32) -> Rect {
    let (width, height) = (coord(width.into()), coord(height.into()));
    let left = rect.left + (coord(rect.width().into()) - width) / 2;
    let top = rect.top + (coord(rect.height().into()) - height) / 2;
    Rect::new(left, top, left + width, top + height)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three tabs in a window of 1079 pixels, at 100 %, maximized: the 800
    /// pixels of the bar of 2.8, the 32 of the button that opens the
    /// explorer and its gap, the 183 of the room to drag the window and its
    /// buttons, and the 32 of each of the buttons of the theme and of the
    /// settings, with its gap.
    fn three() -> Layout {
        Layout::new(96, 1079, 3, 0)
    }

    #[test]
    fn tabs_are_as_wide_as_in_windows_terminal_and_the_buttons_follow_them() {
        let layout = three();
        assert_eq!(layout.height(), 32);
        assert_eq!(layout.band(), 0);
        assert_eq!(Layout::row_at(96), 32);
        assert_eq!(layout.bar(), Rect::new(0, 0, 1079, 32));
        assert_eq!(layout.tab_width(), 240);
        assert_eq!(layout.tab(0), Rect::new(36, 4, 276, 32));
        assert_eq!(layout.tab(2), Rect::new(516, 4, 756, 32));
        assert_eq!(layout.new_tab(), Rect::new(760, 4, 788, 32));
        assert_eq!(layout.new_highlight(), Rect::new(762, 6, 786, 30));
        // 11 pixels, so that both arms of a line of 1 have 5.
        assert_eq!(layout.plus(), Rect::new(768, 12, 779, 23));
        // The button of the profiles, joined to it.
        assert_eq!(layout.profiles(), Rect::new(788, 4, 812, 32));
        assert_eq!(layout.profiles_highlight(), Rect::new(790, 6, 810, 30));
        assert_eq!(layout.chevron(), Rect::new(796, 16, 804, 20));
    }

    #[test]
    fn the_button_of_the_explorer_goes_on_the_left_of_the_tabs() {
        let layout = three();
        // As the one that opens a tab, a gap from the left of the bar and
        // from the first tab, with a folder 12 by 10 in its middle.
        assert_eq!(layout.explorer(), Rect::new(4, 4, 32, 32));
        assert_eq!(layout.explorer_highlight(), Rect::new(6, 6, 30, 30));
        assert_eq!(layout.folder(), Rect::new(12, 13, 24, 23));
        // Below the band, and at 150 %.
        let layout = Layout::new(144, 2339, 2, 12);
        assert_eq!(layout.explorer(), Rect::new(6, 18, 48, 60));
        assert_eq!(layout.folder(), Rect::new(18, 31, 36, 46));
    }

    #[test]
    fn the_buttons_of_the_window_are_on_its_right_as_high_as_the_bar() {
        let layout = three();
        let caption = |button| layout.caption(button);
        assert_eq!(caption(CaptionButton::Minimize), Rect::new(941, 0, 987, 32));
        assert_eq!(
            caption(CaptionButton::Maximize),
            Rect::new(987, 0, 1033, 32)
        );
        assert_eq!(caption(CaptionButton::Close), Rect::new(1033, 0, 1079, 32));
        assert_eq!(layout.captions(), Rect::new(941, 0, 1079, 32));
        // The glyphs, 10 by 10 in their middle, with lines of 1.
        assert_eq!(
            layout.glyph(CaptionButton::Close),
            Rect::new(1051, 11, 1061, 21)
        );
        assert_eq!(
            layout.glyph(CaptionButton::Minimize),
            Rect::new(959, 11, 969, 21)
        );
        assert_eq!(layout.glyph_offset(), 2);
        assert_eq!(layout.stroke(), 1);
        // At 150 %: 69 wide and 48 high, with glyphs of 15 and lines of 2.
        let layout = Layout::new(144, 2339, 2, 0);
        assert_eq!(
            layout.caption(CaptionButton::Close),
            Rect::new(2270, 0, 2339, 48)
        );
        assert_eq!(
            layout.caption(CaptionButton::Minimize),
            Rect::new(2132, 0, 2201, 48)
        );
        assert_eq!(
            layout.glyph(CaptionButton::Close),
            Rect::new(2297, 16, 2312, 31)
        );
        assert_eq!(layout.glyph_offset(), 3);
    }

    #[test]
    fn the_button_of_the_settings_goes_before_the_buttons_of_the_window() {
        let layout = three();
        // As the one that opens a tab, a gap before the buttons of the
        // window, with a gear of 14 in its middle.
        assert_eq!(layout.settings(), Rect::new(909, 4, 937, 32));
        assert_eq!(layout.settings_highlight(), Rect::new(911, 6, 935, 30));
        assert_eq!(layout.gear(), Rect::new(916, 11, 930, 25));
        // Below the band, and at 150 %.
        let layout = Layout::new(144, 2339, 2, 12);
        assert_eq!(layout.settings(), Rect::new(2084, 18, 2126, 60));
        assert_eq!(layout.gear(), Rect::new(2094, 28, 2115, 49));
        // A window narrower than its own buttons, which meiga does not
        // have, leaves it on the left of them, outside the window.
        assert_eq!(Layout::new(96, 20, 1, 0).settings().right, -122);
    }

    #[test]
    fn the_button_of_the_theme_goes_before_the_one_of_the_settings() {
        let layout = three();
        // As that one, a gap before it, with a disc of 14 in its middle.
        assert_eq!(layout.mode(), Rect::new(877, 4, 905, 32));
        assert_eq!(layout.mode_highlight(), Rect::new(879, 6, 903, 30));
        assert_eq!(layout.disc(), Rect::new(884, 11, 898, 25));
        // Between the button of the profiles and it, the gap of 4 after the
        // first one, and 877 - 816 = 61 pixels to drag the window.
        assert_eq!(layout.mode().left - layout.profiles().right, 65);
        // Below the band, and at 150 %.
        let layout = Layout::new(144, 2339, 2, 12);
        assert_eq!(layout.mode(), Rect::new(2036, 18, 2078, 60));
        assert_eq!(layout.mode_highlight(), Rect::new(2039, 21, 2075, 57));
        assert_eq!(layout.disc(), Rect::new(2046, 28, 2067, 49));
    }

    #[test]
    fn a_tab_has_its_title_and_then_its_close_button() {
        let layout = three();
        assert_eq!(layout.close(0), Some(Rect::new(248, 6, 272, 30)));
        assert_eq!(layout.close_highlight(0), Some(Rect::new(250, 8, 270, 28)));
        assert_eq!(layout.cross(0), Some(Rect::new(256, 14, 264, 22)));
        assert_eq!(layout.title(0), Rect::new(44, 4, 248, 32));
        // The separators go between tabs, in the first column of the second.
        assert_eq!(layout.separator(0), None);
        assert_eq!(layout.separator(1), Some(Rect::new(276, 10, 277, 26)));
        assert_eq!(layout.separator(3), None);
        assert_eq!(layout.tab_area(0), Rect::new(36, 0, 277, 32));
    }

    #[test]
    fn a_band_above_the_tabs_moves_them_down_and_the_buttons_of_the_window_cover_it() {
        let mut layout = Layout::new(96, 1079, 3, 8);
        assert_eq!(layout.band(), 8);
        assert_eq!(layout.height(), 40);
        assert_eq!(layout.bar(), Rect::new(0, 0, 1079, 40));
        assert_eq!(layout.tab_width(), 240);
        assert_eq!(layout.tab(0), Rect::new(36, 12, 276, 40));
        assert_eq!(layout.explorer(), Rect::new(4, 12, 32, 40));
        assert_eq!(layout.new_tab(), Rect::new(760, 12, 788, 40));
        assert_eq!(layout.profiles(), Rect::new(788, 12, 812, 40));
        assert_eq!(layout.close(0), Some(Rect::new(248, 14, 272, 38)));
        assert_eq!(layout.separator(1), Some(Rect::new(276, 18, 277, 34)));
        // A tab does not change the band.
        assert_eq!(layout.tab_area(0), Rect::new(36, 8, 277, 40));
        assert_eq!(
            layout.caption(CaptionButton::Close),
            Rect::new(1033, 0, 1079, 40)
        );
        assert_eq!(
            layout.glyph(CaptionButton::Close),
            Rect::new(1051, 15, 1061, 25)
        );
        let part = |x, y| layout.part_at(Point::new(x, y));
        assert_eq!(part(100, 7), Some(Part::Empty));
        assert_eq!(part(100, 8), Some(Part::Tab(0)));
        assert_eq!(part(10, 7), Some(Part::Empty));
        assert_eq!(part(10, 8), Some(Part::Explorer));
        assert_eq!(part(762, 7), Some(Part::Empty));
        assert_eq!(part(762, 8), Some(Part::New));
        assert_eq!(part(880, 7), Some(Part::Empty));
        assert_eq!(part(880, 8), Some(Part::Mode));
        assert_eq!(part(912, 7), Some(Part::Empty));
        assert_eq!(part(912, 8), Some(Part::Settings));
        assert_eq!(part(1056, 0), Some(Part::Caption(CaptionButton::Close)));
        assert_eq!(part(941, 7), Some(Part::Caption(CaptionButton::Minimize)));
        assert_eq!(part(100, 40), None);
        // The buttons that scroll the strip go below the band too, and the
        // strip covers it.
        let crowded = Layout::new(96, 1079, 8, 8);
        assert_eq!(
            crowded.scroll_button(Side::Left),
            Some(Rect::new(36, 12, 60, 40))
        );
        assert_eq!(crowded.strip(), Rect::new(60, 0, 748, 40));
        assert_eq!(crowded.tab_area(6), Rect::new(660, 8, 748, 40));
        // Maximized, without the band, it is the bar of a maximized window.
        layout.set_band(0);
        assert_eq!(layout, three());
    }

    #[test]
    fn there_is_always_room_to_drag_the_window_between_the_buttons() {
        for dpi in [96, 120, 144, 168, 192] {
            let narrowest = Layout::min_width(dpi);
            let widths = (narrowest..narrowest + 600)
                .step_by(7)
                .chain([1920, 2560, 3840, 7680]);
            for width in widths {
                for tabs in 1..=40 {
                    let layout = Layout::new(dpi, width, tabs, 0);
                    let room =
                        layout.mode().left - layout.profiles().right - coord(layout.gap.into());
                    assert!(
                        room >= coord(scale(DRAG, dpi).into()),
                        "{room} pixels to drag at {dpi} DPI, {width} wide, with {tabs} tabs"
                    );
                }
            }
        }
        // Seven tabs that fit leave a pixel more, and eight that scroll, the
        // narrowest room, all of it.
        let room = |tabs| {
            let layout = Layout::new(96, 1079, tabs, 0);
            layout.mode().left - layout.profiles().right - 4
        };
        assert_eq!(room(7), 46);
        assert_eq!(room(8), 45);
    }

    #[test]
    fn the_narrowest_bar_shows_a_whole_tab_between_the_buttons_that_scroll() {
        // The buttons of the explorer, of the theme and of the settings,
        // 3 × 28, 6 gaps of 4, the buttons of 28 and 24, the room to drag of
        // 45, the buttons of the window, 3 × 46, the buttons that scroll,
        // 2 × 24, and the narrowest tab, 100.
        assert_eq!(Layout::min_width(96), 491);
        assert_eq!(Layout::min_width(120), 615);
        assert_eq!(Layout::min_width(144), 737);
        let layout = Layout::new(96, 491, 2, 0);
        assert!(layout.overflows());
        assert_eq!(layout.strip().width(), 100);
        assert!(Layout::new(96, 490, 2, 0).strip().width() < 100);
        // One tab fits, wider than the narrowest.
        let layout = Layout::new(96, 491, 1, 0);
        assert!(!layout.overflows());
        assert_eq!(layout.tab_width(), 148);
    }

    #[test]
    fn tabs_that_do_not_fit_shrink_alike_down_to_100_and_keep_their_close_button() {
        let mut layout = three();
        // 1079 - the buttons of the explorer, of the theme and of the
        // settings, 3 × 28, and 6 gaps of 4 - the buttons of 28 and 24 - the
        // room to drag of 45 - the buttons of the window, 3 × 46 = 736.
        layout.set_row(plain(7));
        assert_eq!(layout.tab_width(), 105);
        assert!(!layout.overflows());
        assert_eq!(layout.strip(), layout.bar());
        assert_eq!(layout.scroll_button(Side::Left), None);
        assert_eq!(layout.scroll_button(Side::Right), None);
        assert_eq!(layout.max_scroll(), 0);
        assert!(!layout.can_scroll(Side::Right));
        assert_eq!(layout.new_tab(), Rect::new(775, 4, 803, 32));
        assert_eq!(layout.profiles(), Rect::new(803, 4, 827, 32));
        assert_eq!(layout.close(6), Some(Rect::new(743, 6, 767, 30)));
        assert_eq!(layout.title(6), Rect::new(674, 4, 743, 32));
        // Down to 100 pixels: seven of them fit in 1043 pixels, and not in
        // 1042.
        layout.resize(1043);
        assert_eq!(layout.tab_width(), 100);
        assert!(!layout.overflows());
        layout.resize(1042);
        assert!(layout.overflows());
    }

    #[test]
    fn the_narrowest_tabs_that_do_not_fit_go_in_a_strip_between_two_buttons() {
        let mut layout = three();
        layout.set_row(plain(8));
        assert!(layout.overflows());
        assert_eq!(layout.tab_width(), 100);
        // 736 - the two buttons of 24 = 688.
        assert_eq!(layout.strip(), Rect::new(60, 0, 748, 32));
        let (left, right) = (Side::Left, Side::Right);
        assert_eq!(layout.scroll_button(left), Some(Rect::new(36, 4, 60, 32)));
        assert_eq!(
            layout.scroll_button(right),
            Some(Rect::new(748, 4, 772, 32))
        );
        assert_eq!(
            layout.scroll_highlight(left),
            Some(Rect::new(38, 6, 58, 30))
        );
        // 4 pixels wide and 8 high, in the middle.
        assert_eq!(layout.scroll_chevron(left), Some(Rect::new(46, 14, 50, 22)));
        assert_eq!(
            layout.scroll_chevron(right),
            Some(Rect::new(758, 14, 762, 22))
        );
        // The button of the explorer stays on the left, and the buttons
        // that open a tab on the right of the strip.
        assert_eq!(layout.explorer(), Rect::new(4, 4, 32, 32));
        assert_eq!(layout.new_tab(), Rect::new(776, 4, 804, 32));
        assert_eq!(layout.profiles(), Rect::new(804, 4, 828, 32));
        assert_eq!(layout.tab(0), Rect::new(60, 4, 160, 32));
        assert_eq!(layout.tab(7), Rect::new(760, 4, 860, 32));
        // Their columns, as far as they are in the strip.
        assert_eq!(layout.tab_area(6), Rect::new(660, 0, 748, 32));
        assert!(layout.tab_area(7).is_empty());
        // 800 - 688.
        assert_eq!(layout.max_scroll(), 112);
        assert!(!layout.can_scroll(left));
        assert!(layout.can_scroll(right));
        // A window narrower than the buttons: the strip has no room.
        layout.set_row(plain(2));
        layout.resize(20);
        assert!(layout.strip().is_empty());
        assert_eq!(layout.max_scroll(), 200);
    }

    #[test]
    fn the_strip_scrolls_by_tabs_by_pixels_and_to_show_a_tab() {
        let mut layout = Layout::new(96, 1079, 8, 0);
        // Up to the seventh tab, which it cut.
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 12);
        assert_eq!(layout.tab(6), Rect::new(648, 4, 748, 32));
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 112);
        assert!(!layout.can_scroll(Side::Right));
        assert!(!layout.step(Side::Right));
        // The second tab, which it cut, and then the first one.
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 100);
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 0);
        assert!(!layout.step(Side::Left));
        // By pixels, as far as it can.
        assert!(layout.scroll_by(50));
        assert_eq!(layout.tab(0), Rect::new(10, 4, 110, 32));
        assert!(layout.scroll_by(-80));
        assert_eq!(layout.scroll(), 0);
        assert!(!layout.scroll_by(-1));
        assert!(layout.scroll_by(1000));
        assert_eq!(layout.scroll(), 112);
        // To show a tab all, as little as it can.
        assert!(layout.reveal(0));
        assert_eq!(layout.scroll(), 0);
        assert!(layout.reveal(6));
        assert_eq!(layout.scroll(), 12);
        assert!(!layout.reveal(5));
        assert!(layout.reveal(7));
        assert_eq!(layout.scroll(), 112);
        // A narrower window keeps the scroll, and a wider one, as far as it
        // can: 1129 - 343 - 48 = 738, of the 800 of the tabs.
        layout.resize(979);
        assert_eq!(layout.scroll(), 112);
        layout.resize(1129);
        assert_eq!(layout.scroll(), 62);
        // Once they fit, it does not scroll: (1279 - 343) / 8 = 117.
        layout.resize(1279);
        assert!(!layout.overflows());
        assert_eq!(layout.scroll(), 0);
        assert!(!layout.reveal(7));
        // A strip narrower than a tab shows its left side: 429 - 343 - 48 =
        // 38.
        layout.resize(429);
        assert!(layout.reveal(1));
        assert_eq!(layout.scroll(), 100);
    }

    #[test]
    fn tabs_keep_their_width_and_the_strip_its_scroll_when_some_close_in_place() {
        // While they fit, the + follows the last tab.
        let mut layout = Layout::new(96, 1079, 5, 0);
        assert_eq!(layout.tab_width(), 147);
        layout.keep_widths(plain(4));
        assert_eq!(layout.tab_width(), 147);
        assert_eq!(layout.new_tab(), Rect::new(628, 4, 656, 32));
        layout.set_row(plain(4));
        assert_eq!(layout.tab_width(), 184);
        // Scrolled to the end, the place of the last tab stays empty.
        let mut layout = Layout::new(96, 1079, 10, 0);
        assert!(layout.scroll_by(1000));
        assert_eq!(layout.scroll(), 312);
        layout.keep_widths(plain(9));
        assert!(layout.overflows());
        assert_eq!(layout.scroll(), 312);
        assert!(!layout.can_scroll(Side::Right));
        assert_eq!(layout.part_at(Point::new(747, 31)), Some(Part::Empty));
        assert_eq!(layout.part_at(Point::new(647, 31)), Some(Part::Tab(8)));
        layout.set_row(plain(9));
        assert_eq!(layout.scroll(), 212);
    }

    #[test]
    fn a_strip_past_the_end_of_the_row_scrolls_only_as_far_as_it_has_to() {
        // Scrolled to the end, and a tab closed in place: the strip, at 312,
        // is 100 pixels past the end of the row, and cuts the fourth tab,
        // from 300, on its left. To show it whole, it scrolls to 300, and
        // stays past the end: at the end, at 212, the tab would go 88 pixels
        // further than it has to.
        let mut layout = Layout::new(96, 1079, 10, 0);
        assert!(layout.scroll_by(1000));
        layout.keep_widths(plain(9));
        assert_eq!(layout.scroll(), 312);
        assert_eq!(layout.max_scroll(), 212);
        assert_eq!(layout.tab(3).left, 48);
        assert!(layout.reveal(3));
        assert_eq!(layout.scroll(), 300);
        assert_eq!(layout.tab(3), Rect::new(60, 4, 160, 32));
        // The last tab, which it shows whole, does not scroll it, and the
        // first one takes it back to the start of the row.
        assert!(!layout.reveal(8));
        assert!(layout.reveal(0));
        assert_eq!(layout.scroll(), 0);
        // So does a step towards the first tab, as when a dragged tab pushes
        // the strip: to 300, where the fourth tab is all in it, and then an
        // item at a time.
        let mut layout = Layout::new(96, 1079, 10, 0);
        assert!(layout.scroll_by(1000));
        layout.keep_widths(plain(9));
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 300);
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 200);
    }

    #[test]
    fn the_sizes_follow_the_scale() {
        let layout = Layout::new(144, 2339, 2, 0);
        assert_eq!(layout.height(), 48);
        assert_eq!(layout.tab_width(), 360);
        assert_eq!(layout.tab(1), Rect::new(414, 6, 774, 48));
        assert_eq!(layout.close(1), Some(Rect::new(732, 9, 768, 45)));
        assert_eq!(layout.new_tab(), Rect::new(780, 6, 822, 48));
        assert_eq!(layout.profiles(), Rect::new(822, 6, 858, 48));
        assert_eq!(layout.profiles_highlight(), Rect::new(825, 9, 855, 45));
        assert_eq!(layout.chevron(), Rect::new(834, 24, 846, 30));
        assert_eq!(layout.explorer_highlight(), Rect::new(9, 9, 45, 45));
        assert_eq!(layout.stroke(), 2);
        // 15 pixels, and one more for arms of 7 on both sides of a line of
        // 2.
        assert_eq!(layout.plus().width(), 16);
        assert_eq!(Layout::new(120, 983, 1, 0).plus().width(), 13);
        // 5 pixels high, and twice as wide, as at every scale.
        assert_eq!(
            Layout::new(120, 983, 1, 0).chevron().size(),
            crate::geometry::Size::new(10, 5)
        );
        assert_eq!(Layout::row_at(120), 40);
        // The narrowest tab, 150 pixels, and the buttons that scroll, 36:
        // 2339 - the buttons of the explorer, of the theme and of the
        // settings, 3 × 42, and 6 gaps of 6 - 42 - 36 - the room to drag, 68,
        // - the buttons of the window, 3 × 69 = 1824, for 12 tabs, but not
        // 13.
        assert_eq!(Layout::new(144, 2339, 12, 0).tab_width(), 152);
        let crowded = Layout::new(144, 2339, 13, 0);
        assert!(crowded.overflows());
        assert_eq!(crowded.tab_width(), 150);
        assert_eq!(
            crowded.scroll_button(Side::Left),
            Some(Rect::new(54, 6, 90, 48))
        );
        // 1824 - 2 × 36.
        assert_eq!(crowded.strip(), Rect::new(90, 0, 1842, 48));
    }

    #[test]
    fn the_part_under_the_pointer_while_the_tabs_scroll() {
        let mut layout = Layout::new(96, 1079, 8, 0);
        assert!(layout.scroll_by(50));
        let part = |x, y| layout.part_at(Point::new(x, y));
        assert_eq!(part(3, 20), Some(Part::Empty));
        assert_eq!(part(4, 20), Some(Part::Explorer));
        assert_eq!(part(31, 0), Some(Part::Explorer));
        assert_eq!(part(32, 20), Some(Part::Empty));
        assert_eq!(part(36, 20), Some(Part::Scroll(Side::Left)));
        assert_eq!(part(59, 0), Some(Part::Scroll(Side::Left)));
        // The first tab goes from 60 - 50 = 10, and only its part in the
        // strip is under the pointer.
        assert_eq!(part(60, 31), Some(Part::Tab(0)));
        assert_eq!(part(109, 31), Some(Part::Tab(0)));
        assert_eq!(part(110, 31), Some(Part::Tab(1)));
        // Its close button, from 110 - 4 - 24 = 82.
        assert_eq!(part(82, 20), Some(Part::Close(0)));
        assert_eq!(part(747, 31), Some(Part::Tab(7)));
        assert_eq!(part(748, 20), Some(Part::Scroll(Side::Right)));
        assert_eq!(part(771, 31), Some(Part::Scroll(Side::Right)));
        assert_eq!(part(772, 20), Some(Part::Empty));
        assert_eq!(part(776, 20), Some(Part::New));
        assert_eq!(part(827, 20), Some(Part::Profiles));
        assert_eq!(part(828, 20), Some(Part::Empty));
        // The room to drag the window, the buttons of the theme and of the
        // settings, and then the ones of the window.
        assert_eq!(part(876, 31), Some(Part::Empty));
        assert_eq!(part(877, 20), Some(Part::Mode));
        assert_eq!(part(904, 31), Some(Part::Mode));
        assert_eq!(part(908, 31), Some(Part::Empty));
        assert_eq!(part(909, 20), Some(Part::Settings));
        assert_eq!(part(936, 31), Some(Part::Settings));
        assert_eq!(part(937, 20), Some(Part::Empty));
        assert_eq!(part(941, 20), Some(Part::Caption(CaptionButton::Minimize)));
    }

    #[test]
    fn the_part_under_the_pointer() {
        let layout = three();
        let part = |x, y| layout.part_at(Point::new(x, y));
        assert_eq!(part(4, 20), Some(Part::Explorer));
        assert_eq!(part(31, 31), Some(Part::Explorer));
        assert_eq!(part(32, 20), Some(Part::Empty));
        assert_eq!(part(36, 20), Some(Part::Tab(0)));
        // Above the drawn tab, in the gap: still the tab.
        assert_eq!(part(100, 1), Some(Part::Tab(0)));
        assert_eq!(part(252, 10), Some(Part::Close(0)));
        // Beside the close button, above and below it.
        assert_eq!(part(252, 5), Some(Part::Tab(0)));
        assert_eq!(part(252, 30), Some(Part::Tab(0)));
        assert_eq!(part(275, 20), Some(Part::Tab(0)));
        assert_eq!(part(276, 20), Some(Part::Tab(1)));
        assert_eq!(part(755, 20), Some(Part::Tab(2)));
        assert_eq!(part(757, 20), Some(Part::Empty));
        assert_eq!(part(760, 0), Some(Part::New));
        assert_eq!(part(787, 31), Some(Part::New));
        assert_eq!(part(788, 20), Some(Part::Profiles));
        assert_eq!(part(811, 0), Some(Part::Profiles));
        assert_eq!(part(812, 20), Some(Part::Empty));
        assert_eq!(part(876, 0), Some(Part::Empty));
        assert_eq!(part(877, 0), Some(Part::Mode));
        assert_eq!(part(904, 31), Some(Part::Mode));
        assert_eq!(part(905, 0), Some(Part::Empty));
        assert_eq!(part(908, 0), Some(Part::Empty));
        assert_eq!(part(909, 0), Some(Part::Settings));
        assert_eq!(part(936, 31), Some(Part::Settings));
        assert_eq!(part(937, 0), Some(Part::Empty));
        assert_eq!(part(940, 0), Some(Part::Empty));
        let minimize = Some(Part::Caption(CaptionButton::Minimize));
        assert_eq!(part(941, 0), minimize);
        assert_eq!(part(986, 31), minimize);
        let maximize = Some(Part::Caption(CaptionButton::Maximize));
        assert_eq!(part(987, 20), maximize);
        assert_eq!(part(1032, 20), maximize);
        let close = Some(Part::Caption(CaptionButton::Close));
        assert_eq!(part(1033, 20), close);
        assert_eq!(part(1078, 31), close);
        assert_eq!(part(2, 20), Some(Part::Empty));
        assert_eq!(part(100, 32), None);
        assert_eq!(part(-1, 10), None);
        assert_eq!(part(1079, 10), None);
    }

    // The groups (subphase 6.2, ADR 0045).

    /// The tab at `index`, in the group at `group`.
    const fn grouped(index: usize, group: usize) -> Item {
        Item::Tab {
            index,
            group: Some(group),
        }
    }

    /// The tab at `index`, outside the groups.
    const fn alone(index: usize) -> Item {
        Item::Tab { index, group: None }
    }

    /// The label of the group at `group`, expanded, with `text` pixels of
    /// text.
    const fn label(group: usize, text: u32) -> Item {
        Item::Label {
            group,
            text,
            collapsed: false,
        }
    }

    /// The label of the group at `group`, collapsed (subphase 6.5).
    const fn folded(group: usize, text: u32) -> Item {
        Item::Label {
            group,
            text,
            collapsed: true,
        }
    }

    /// A bar 1079 pixels wide, at 100 %, maximized, with `row`.
    fn with_row(row: &[Item]) -> Layout {
        let mut layout = Layout::new(96, 1079, 0, 0);
        layout.set_row(row.iter().copied());
        layout
    }

    #[test]
    fn a_label_goes_before_the_tabs_of_its_group_which_share_the_rest_of_the_room() {
        let row = [alone(0), label(0, 63), grouped(1, 0), grouped(2, 0)];
        let layout = with_row(&row);
        assert!(layout.has_row(&row));
        // A chip of 63 + 2 × 6 = 75, and its margins of 8: 91. The tabs share
        // the other 736 - 91 = 645.
        assert_eq!(layout.tab_width(), 215);
        assert!(!layout.overflows());
        assert_eq!(layout.tab(0), Rect::new(36, 4, 251, 32));
        assert_eq!(layout.label(0), Some(Rect::new(259, 8, 334, 28)));
        assert_eq!(layout.label_text(0), Some(Rect::new(265, 8, 328, 28)));
        assert_eq!(layout.label_area(0), Some(Rect::new(251, 0, 342, 32)));
        assert_eq!(layout.tab(1), Rect::new(342, 4, 557, 32));
        assert_eq!(layout.tab(2), Rect::new(557, 4, 772, 32));
        assert_eq!(layout.new_tab(), Rect::new(776, 4, 804, 32));
        assert_eq!(layout.row_area(), Rect::new(36, 0, 772, 32));
        // The line, 2 high and 1 above the bottom, from the chip to the last
        // tab of the group.
        assert_eq!(layout.line(0), Some(Rect::new(259, 29, 772, 31)));
        assert_eq!(layout.line_width(), 2);
        assert_eq!(layout.chip_radius(), 6);
        assert_eq!(
            (
                layout.tab_radius(),
                layout.button_radius(),
                layout.glyph_radius()
            ),
            (6, 4, 2)
        );
        // No separator next to a label, and one between two tabs.
        assert_eq!(layout.separator(1), None);
        assert_eq!(layout.separator(2), Some(Rect::new(557, 10, 558, 26)));
        // The label takes its margins for the pointer.
        let part = |x, y| layout.part_at(Point::new(x, y));
        assert_eq!(part(250, 20), Some(Part::Tab(0)));
        assert_eq!(part(251, 20), Some(Part::Label(0)));
        assert_eq!(part(300, 0), Some(Part::Label(0)));
        assert_eq!(part(341, 31), Some(Part::Label(0)));
        assert_eq!(part(342, 20), Some(Part::Tab(1)));
        assert_eq!(part(771, 20), Some(Part::Tab(2)));
        assert_eq!(part(772, 20), Some(Part::Empty));
    }

    #[test]
    fn a_collapsed_group_with_the_active_tab_shows_its_label_that_tab_and_a_counter() {
        // Tabs 1 and 3 are hidden.
        let layout = with_row(&[
            alone(0),
            folded(0, 0),
            grouped(2, 0),
            Item::Counter { group: 0, text: 14 },
            alone(4),
        ]);
        // A square chip of 20 and a counter of 14 + 12 = 26, with their
        // margins, 36 and 42: the three tabs share 736 - 78 = 658.
        assert_eq!(layout.tab_width(), 219);
        assert_eq!(layout.tab(0), Rect::new(36, 4, 255, 32));
        assert_eq!(layout.label(0), Some(Rect::new(263, 8, 283, 28)));
        assert_eq!(layout.tab(2), Rect::new(291, 4, 510, 32));
        assert_eq!(layout.counter(0), Some(Rect::new(518, 8, 544, 28)));
        assert_eq!(layout.counter_text(0), Some(Rect::new(524, 8, 538, 28)));
        assert_eq!(layout.counter_area(0), Some(Rect::new(510, 0, 552, 32)));
        assert_eq!(layout.tab(4), Rect::new(552, 4, 771, 32));
        // Below the label, the active tab and the counter.
        assert_eq!(layout.line(0), Some(Rect::new(263, 29, 544, 31)));
        // The hidden tabs have nothing, where the row ends.
        for hidden in [1, 3] {
            assert!(!layout.shows(hidden));
            assert_eq!(layout.tab(hidden), Rect::new(771, 4, 771, 32));
            assert!(layout.tab(hidden).is_empty());
            assert_eq!(layout.tab_area(hidden), Rect::EMPTY);
            assert_eq!(layout.close(hidden), None);
            assert!(layout.title(hidden).is_empty());
            assert_eq!(layout.separator(hidden), None);
        }
        assert_eq!(layout.separator(2), None);
        assert_eq!(layout.separator(4), None);
        assert!(layout.shows(2) && layout.shows(4) && !layout.shows(5));
        let part = |x| layout.part_at(Point::new(x, 20));
        assert_eq!(part(290), Some(Part::Label(0)));
        assert_eq!(part(291), Some(Part::Tab(2)));
        assert_eq!(part(510), Some(Part::Counter(0)));
        assert_eq!(part(551), Some(Part::Counter(0)));
        assert_eq!(part(552), Some(Part::Tab(4)));
    }

    #[test]
    fn a_group_collapsed_without_the_active_tab_has_only_its_label() {
        let layout = with_row(&[alone(0), folded(0, 35), alone(3)]);
        assert!(layout.label(0).is_some());
        assert_eq!(layout.line(0), None);
        assert_eq!(layout.counter(0), None);
        assert_eq!(layout.counter_area(0), None);
        // A group that is not in the row has nothing.
        assert_eq!(layout.label(1), None);
        assert_eq!(layout.label_area(1), None);
        assert_eq!(layout.label_text(1), None);
        assert_eq!(layout.line(1), None);
        assert_eq!(layout.counter_text(1), None);
    }

    #[test]
    fn a_chip_holds_up_to_120_pixels_of_text_and_is_never_narrower_than_high() {
        let layout = with_row(&[label(0, 500), grouped(0, 0)]);
        assert_eq!(layout.label(0), Some(Rect::new(44, 8, 176, 28)));
        assert_eq!(layout.label_text(0).map(Rect::width), Some(120));
        let layout = with_row(&[label(0, 5), grouped(0, 0)]);
        assert_eq!(layout.label(0).map(Rect::width), Some(20));
        let layout = with_row(&[
            folded(0, 0),
            grouped(0, 0),
            Item::Counter { group: 0, text: 7 },
        ]);
        assert_eq!(layout.counter(0).map(Rect::width), Some(20));
    }

    #[test]
    fn the_strip_scrolls_the_labels_with_the_tabs_an_item_at_a_time() {
        let mut row = vec![label(0, 0)];
        row.extend((0..8).map(|index| grouped(index, 0)));
        let mut layout = with_row(&row);
        // (736 - 36) / 8 = 87 is less than 100: a row of 36 + 800 in a strip
        // of 688.
        assert!(layout.overflows());
        assert_eq!(layout.tab_width(), 100);
        assert_eq!(layout.strip(), Rect::new(60, 0, 748, 32));
        assert_eq!(layout.max_scroll(), 148);
        assert_eq!(layout.label(0), Some(Rect::new(68, 8, 88, 28)));
        assert_eq!(layout.line(0), Some(Rect::new(68, 29, 896, 31)));
        // Up to the seventh tab, which it cut, and then to the last one.
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 48);
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 148);
        assert!(!layout.step(Side::Right));
        // Back, a tab at a time, and the label is a step of its own.
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 136);
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 36);
        assert!(layout.step(Side::Left));
        assert_eq!(layout.scroll(), 0);
        assert!(!layout.step(Side::Left));
        assert!(layout.reveal(7));
        assert_eq!(layout.scroll(), 148);
        // The label, out of the strip, has nothing to draw again.
        assert_eq!(layout.label_area(0), Some(Rect::EMPTY));
        assert!(layout.reveal(0));
        assert_eq!(layout.scroll(), 36);
        assert_eq!(layout.part_at(Point::new(60, 20)), Some(Part::Tab(0)));
        // A tab that the row does not have does not scroll the strip.
        assert!(!layout.reveal(8));
        assert_eq!(layout.scroll(), 36);
        // Nor does a label that it does not have; but its label comes into
        // view whole, with its margins, as a tab (subphase 6.3).
        assert!(!layout.reveal_label(1));
        assert!(layout.reveal_label(0));
        assert_eq!(layout.scroll(), 0);
        assert!(!layout.reveal_label(0));
    }

    #[test]
    fn the_strip_brings_a_label_on_its_right_into_view() {
        // Eight tabs, the label of a group and its two tabs: 800 + 36 + 200
        // pixels in a strip of 688.
        let mut row: Vec<Item> = (0..8).map(alone).collect();
        row.push(label(0, 0));
        row.extend([grouped(8, 0), grouped(9, 0)]);
        let mut layout = with_row(&row);
        assert!(layout.overflows());
        assert_eq!(layout.max_scroll(), 348);
        // The label ends at 836 of the row: the strip ends there.
        assert!(layout.reveal_label(0));
        assert_eq!(layout.scroll(), 148);
        assert_eq!(layout.label(0), Some(Rect::new(720, 8, 740, 28)));
        assert!(!layout.reveal_label(0));
        // A bar where it all fits never scrolls.
        let mut layout = with_row(&[alone(0), label(0, 0), grouped(1, 0)]);
        assert!(!layout.overflows());
        assert!(!layout.reveal_label(0));
    }

    #[test]
    fn the_wheel_scrolls_an_item_a_step_wherever_the_strip_starts() {
        // The label, 36 pixels, and eight tabs of 100: 148 pixels of the row
        // do not fit in the strip.
        let mut row = vec![label(0, 0)];
        row.extend((0..8).map(|index| grouped(index, 0)));
        let mut layout = with_row(&row);
        assert_eq!(layout.max_scroll(), 148);
        let mut rest = 0;
        // A part of a step scrolls that part of the item that the strip is
        // on: a quarter of the label, 9 of its 36 pixels, and the rest of it;
        // half a step, half of the first tab; and, back, three quarters, its
        // 50 pixels and a quarter of the label.
        for (turn, scroll) in [(30, 9), (90, 36), (60, 86), (-90, 27)] {
            assert!(layout.wheel(turn, &mut rest));
            assert_eq!((layout.scroll(), rest), (scroll, 0), "{turn}");
        }
        // What does not make a whole pixel waits for the next turn, in 120ths
        // of a pixel: a 120th of a step of the label is 36 of them.
        assert!(!layout.wheel(1, &mut rest));
        assert_eq!((layout.scroll(), rest), (27, 36));
        assert!(layout.wheel(3, &mut rest));
        assert_eq!((layout.scroll(), rest), (28, 24));
        assert!(!layout.wheel(0, &mut rest));
        assert_eq!((layout.scroll(), rest), (28, 24));
        // Two steps in a turn are two items: back past the start; and then
        // the label and the first tab, and, past the end, as far as the strip
        // can, 12 pixels into the second one, with nothing past it; and then
        // nothing.
        assert!(layout.wheel(-240, &mut rest));
        assert_eq!((layout.scroll(), rest), (0, 0));
        assert!(!layout.wheel(-120, &mut rest));
        assert!(layout.wheel(240, &mut rest));
        assert_eq!((layout.scroll(), rest), (136, 0));
        assert!(layout.wheel(130, &mut rest));
        assert_eq!((layout.scroll(), rest), (148, 0));
        assert!(!layout.wheel(120, &mut rest));
        // Back, each item goes by whole, and the strip keeps 12 in 100 of
        // each one: 12 pixels into the first tab, also from past the end, as
        // when the row gets narrower; 4 pixels and 39 120ths into the label,
        // a step of its own too; and then the start.
        rest = 60;
        assert!(layout.wheel(-120, &mut rest));
        assert_eq!((layout.scroll(), rest), (48, 0));
        assert!(layout.wheel(-120, &mut rest));
        assert_eq!((layout.scroll(), rest), (4, 39));
        assert!(layout.wheel(-120, &mut rest));
        assert_eq!((layout.scroll(), rest), (0, 0));
    }

    #[test]
    fn tabs_closed_in_place_keep_their_width_next_to_a_label() {
        let mut layout = with_row(&[alone(0), label(0, 0), grouped(1, 0), grouped(2, 0)]);
        // (736 - 36) / 3.
        assert_eq!(layout.tab_width(), 233);
        let row = [alone(0), label(0, 0), grouped(1, 0)];
        layout.keep_widths(row);
        assert!(layout.has_row(&row));
        assert_eq!(layout.tab_width(), 233);
        assert_eq!(layout.tab(1), Rect::new(305, 4, 538, 32));
        assert_eq!(layout.new_tab(), Rect::new(542, 4, 570, 32));
        layout.refit();
        assert_eq!(layout.tab_width(), 240);
        assert!(!layout.has_row(&row[..2]));
        assert!(!layout.has_row(&[alone(0), label(0, 7), grouped(1, 0)]));
        // A row that grows meanwhile, with the label of a collapsed group
        // more, does not fit with the width that the tabs kept, 3 * 233 + 72
        // in 736: they get their width again, (736 - 72) / 3, and the button
        // + stays out of the room to drag the window.
        layout.set_row([alone(0), label(0, 0), grouped(1, 0), grouped(2, 0)]);
        layout.keep_widths([
            alone(0),
            label(0, 0),
            grouped(1, 0),
            grouped(2, 0),
            label(1, 0),
        ]);
        assert_eq!(layout.tab_width(), 221);
        assert_eq!(layout.new_tab(), Rect::new(775, 4, 803, 32));
    }

    #[test]
    fn the_sizes_of_the_groups_follow_the_scale_and_the_band() {
        let mut layout = Layout::new(144, 2339, 0, 0);
        layout.set_row([label(0, 0), grouped(0, 0), grouped(1, 0)]);
        // A chip of 30 with margins of 12: the tabs share 1824 - 54, up to
        // the widest, 360.
        assert_eq!(layout.tab_width(), 360);
        assert_eq!(layout.label(0), Some(Rect::new(66, 12, 96, 42)));
        assert_eq!(layout.tab(1), Rect::new(468, 6, 828, 48));
        assert_eq!(layout.line(0), Some(Rect::new(66, 43, 828, 46)));
        assert_eq!(layout.line_width(), 3);
        assert_eq!(layout.chip_radius(), 9);
        // 1.5 at 150 % is 2.25: 2; at 175 %, 2.625: 3; and at 200 %, 3.
        assert_eq!((layout.tab_radius(), layout.button_radius()), (9, 6));
        assert_eq!(
            [96, 120, 144, 168, 192].map(|dpi| Layout::new(dpi, 1000, 1, 0).glyph_radius()),
            [2, 2, 2, 3, 3]
        );
        // Below the band.
        let mut layout = Layout::new(96, 1079, 0, 8);
        layout.set_row([label(0, 0), grouped(0, 0)]);
        assert_eq!(layout.label(0), Some(Rect::new(44, 16, 64, 36)));
        assert_eq!(layout.label_area(0), Some(Rect::new(36, 8, 72, 40)));
        assert_eq!(layout.line(0), Some(Rect::new(44, 37, 312, 39)));
    }

    // The drag of a tab (subphase 6.4).

    /// A tab outside the groups, the label of a group, its two tabs, and
    /// another tab outside the groups, at 100 %: a chip of 20 with its
    /// margins, 36, and four tabs of (736 - 36) / 4 = 175. Tab 0 goes from
    /// 36 to 211, the label to 247, tab 1 to 422, tab 2 to 597, and tab 3
    /// to 772.
    fn with_group() -> Layout {
        with_row(&[
            alone(0),
            label(0, 0),
            grouped(1, 0),
            grouped(2, 0),
            alone(3),
        ])
    }

    #[test]
    fn a_dragged_tab_follows_the_pointer_and_its_gap_goes_to_the_nearest_place() {
        let mut layout = three();
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.drop_after(), None);
        // The pointer takes the first tab 10 pixels to the right: only where
        // it was and where it is change.
        assert_eq!(
            layout.drag(0, 46),
            [Rect::new(36, 0, 287, 32), Rect::EMPTY, Rect::EMPTY]
        );
        assert_eq!(layout.dragged(), Some(0));
        assert_eq!(layout.tab(0), Rect::new(46, 4, 286, 32));
        assert_eq!(layout.tab_area(0), Rect::new(46, 0, 287, 32));
        assert_eq!(layout.drop_after(), None);
        // Halfway over the next one, the gap stays: a tie.
        assert_eq!(
            layout.drag(0, 156),
            [Rect::new(46, 0, 397, 32), Rect::EMPTY, Rect::EMPTY]
        );
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 1, 2]);
        // A pixel more, and the next one goes to the left, into the gap,
        // which goes where it was.
        assert_eq!(
            layout.drag(0, 157),
            [
                Rect::new(156, 0, 398, 32),
                Rect::EMPTY,
                Rect::new(36, 0, 517, 32)
            ]
        );
        assert_eq!(layout.tab(1), Rect::new(36, 4, 276, 32));
        assert_eq!(layout.tab(0), Rect::new(157, 4, 397, 32));
        assert_eq!(layout.tab(2), Rect::new(516, 4, 756, 32));
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [1, 0, 2]);
        assert_eq!(layout.drop_after(), Some(alone(1)));
        // The row of the tabs is the same until it is dropped.
        assert!(layout.has_row(&[alone(0), alone(1), alone(2)]));
        assert!(!layout.has_row(&[alone(1), alone(0), alone(2)]));
        assert!(!layout.has_row(&[alone(0), alone(1)]));
        // The dragged tab goes over the row, and its gap has no separator on
        // either side.
        assert_eq!(layout.separator(0), None);
        assert_eq!(layout.separator(1), None);
        assert_eq!(layout.separator(2), None);
        // For the pointer, the tab is in its gap, without its close button,
        // which goes with it.
        assert_eq!(layout.close(0), Some(Rect::new(369, 6, 393, 30)));
        let part = |x| layout.part_at(Point::new(x, 20));
        assert_eq!(part(275), Some(Part::Tab(1)));
        assert_eq!(part(276), Some(Part::Tab(0)));
        assert_eq!(part(380), Some(Part::Tab(0)));
        assert_eq!(part(515), Some(Part::Tab(0)));
        assert_eq!(part(516), Some(Part::Tab(2)));
        // Back, past the middle of the place on the left.
        assert_eq!(
            layout.drag(0, 155),
            [
                Rect::new(155, 0, 398, 32),
                Rect::EMPTY,
                Rect::new(36, 0, 517, 32)
            ]
        );
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 1, 2]);
        // As far as the row goes, and no further: where it was, at the
        // start, and where it is, at the end, apart, and the columns where
        // the others move to fill its gap.
        layout.drag(0, -500);
        assert_eq!(layout.tab(0), Rect::new(36, 4, 276, 32));
        assert_eq!(layout.drag(0, -400), [Rect::EMPTY; 3]);
        assert_eq!(
            layout.drag(0, 5000),
            [
                Rect::new(36, 0, 277, 32),
                Rect::new(516, 0, 757, 32),
                Rect::new(36, 0, 757, 32)
            ]
        );
        assert_eq!(layout.tab(0), Rect::new(516, 4, 756, 32));
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [1, 2, 0]);
        assert_eq!(layout.drop_after(), Some(alone(2)));
        assert!(layout.has_row(&[alone(0), alone(1), alone(2)]));
    }

    #[test]
    fn where_the_tab_was_and_where_it_is_are_one_area_while_they_touch() {
        // Three tabs of 240, from 36, 276 and 516: the first one, drawn from
        // 36 to 277 with the separator on its right, moved by as much,
        // touches where it was, and so does it on its way back: one area.
        let mut layout = three();
        let [was, is, _] = layout.drag(0, 277);
        assert_eq!([was, is], [Rect::new(36, 0, 518, 32), Rect::EMPTY]);
        let [was, is, _] = layout.drag(0, 36);
        assert_eq!([was, is], [Rect::new(36, 0, 518, 32), Rect::EMPTY]);
        // A pixel further, they are apart, either way: two areas.
        let [was, is, _] = layout.drag(0, 278);
        assert_eq!(
            [was, is],
            [Rect::new(36, 0, 277, 32), Rect::new(278, 0, 519, 32)]
        );
        let [was, is, _] = layout.drag(0, 36);
        assert_eq!(
            [was, is],
            [Rect::new(278, 0, 519, 32), Rect::new(36, 0, 277, 32)]
        );
    }

    #[test]
    fn only_a_tab_that_the_bar_shows_is_dragged_and_one_at_a_time() {
        let mut layout = three();
        assert_eq!(layout.drag(3, 100), [Rect::EMPTY; 3]);
        assert_eq!(layout.dragged(), None);
        layout.drag(2, 36);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [2, 0, 1]);
        // Before, its slot was after the other two.
        assert!(layout.has_row(&[alone(0), alone(1), alone(2)]));
        assert!(!layout.has_row(&[alone(2), alone(0), alone(1)]));
        assert_eq!(layout.drag(0, 500), [Rect::EMPTY; 3]);
        assert_eq!(layout.dragged(), Some(2));
        assert_eq!(layout.tab(0), Rect::new(276, 4, 516, 32));
        // A hidden tab is not dragged either.
        let mut layout = with_row(&[alone(0), label(0, 0)]);
        assert_eq!(layout.drag(1, 100), [Rect::EMPTY; 3]);
        assert_eq!(layout.dragged(), None);
    }

    #[test]
    fn a_cancelled_drag_puts_the_tab_back() {
        let mut layout = three();
        assert_eq!(layout.cancel_drag(), [Rect::EMPTY; 2]);
        layout.drag(0, 5000);
        assert_eq!(
            layout.cancel_drag(),
            [Rect::new(516, 0, 757, 32), Rect::new(36, 0, 757, 32)]
        );
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 1, 2]);
        assert_eq!(layout.tab(0), Rect::new(36, 4, 276, 32));
        assert_eq!(layout.separator(1), Some(Rect::new(276, 10, 277, 26)));
        assert_eq!(layout.separator(2), Some(Rect::new(516, 10, 517, 26)));
        assert_eq!(layout.cancel_drag(), [Rect::EMPTY; 2]);
        // In its own gap, only the tab moves back.
        layout.drag(1, 300);
        assert_eq!(
            layout.cancel_drag(),
            [Rect::new(300, 0, 541, 32), Rect::new(276, 0, 517, 32)]
        );
        assert_eq!(layout.tab(1), Rect::new(276, 4, 516, 32));
    }

    #[test]
    fn a_dropped_tab_stays_in_its_gap_with_the_new_indices_of_the_tabs() {
        let mut layout = three();
        assert_eq!(layout.drop_dragged(1), [Rect::EMPTY; 2]);
        layout.drag(0, 157);
        // The tabs move the first one to the second place: it is drawn there,
        // where its gap was.
        assert_eq!(
            layout.drop_dragged(1),
            [Rect::new(157, 0, 398, 32), Rect::new(276, 0, 517, 32)]
        );
        assert_eq!(layout.dragged(), None);
        assert!(layout.has_row(&[alone(0), alone(1), alone(2)]));
        assert_eq!(layout.tab(1), Rect::new(276, 4, 516, 32));
        // Without the gap, the separators come back: the view draws them
        // only between plain tabs.
        assert_eq!(layout.separator(1), Some(Rect::new(276, 10, 277, 26)));
        // A tab dropped in a group stays in it: the first tab, between the
        // two of the group, goes to the second place.
        let mut layout = with_group();
        layout.drag(0, 230);
        assert_eq!(layout.drop_after(), Some(grouped(1, 0)));
        assert_eq!(layout.dragged_into(), Some(0));
        assert_eq!(
            layout.drop_dragged(1),
            [Rect::new(230, 0, 406, 32), Rect::new(247, 0, 423, 32)]
        );
        assert_eq!(layout.dragged_into(), None);
        assert!(layout.has_row(&[
            label(0, 0),
            grouped(0, 0),
            grouped(1, 0),
            grouped(2, 0),
            alone(3),
        ]));
        // A group that the pointer drags does not stay: the bar takes the
        // row again.
        layout.drag_group(0, 600);
        assert_eq!(layout.drop_dragged(3), [Rect::EMPTY; 2]);
        assert_eq!(layout.dragged_group(), Some(0));
    }

    #[test]
    fn a_tab_goes_into_a_group_between_its_items_and_where_it_leans() {
        // Tab 0 from 0 of the row, before the label, at 175, and tabs 1, 2
        // and 3 at 211, 386 and 561, all 175 wide. Its places: 0, after the
        // label, at 36, and 211, in the group; at its end, 386; and last,
        // 561.
        let mut layout = with_group();
        // Halfway to the place after the label, the gap stays, outside.
        layout.drag(0, 54);
        assert_eq!(layout.drop_after(), None);
        assert_eq!(layout.dragged_into(), None);
        // A pixel more, and the label goes to the left: the tab is in the
        // group, and the line of the group goes below its gap.
        layout.drag(0, 55);
        assert_eq!(layout.drop_after(), Some(label(0, 0)));
        assert_eq!(layout.dragged_into(), Some(0));
        assert_eq!(layout.label(0), Some(Rect::new(44, 8, 64, 28)));
        assert_eq!(layout.line(0), Some(Rect::new(44, 29, 597, 31)));
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 1, 2, 3]);
        // At the end of the group, it stays in it while its left side does
        // not go past the end, and the line goes as far as the tab, where it
        // is drawn.
        layout.drag(0, 336);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [1, 2, 0, 3]);
        assert_eq!(layout.drop_after(), Some(grouped(2, 0)));
        assert_eq!(layout.dragged_into(), Some(0));
        assert_eq!(layout.line(0), Some(Rect::new(44, 29, 511, 31)));
        layout.drag(0, 422);
        assert_eq!(layout.dragged_into(), Some(0));
        assert_eq!(layout.line(0), Some(Rect::new(44, 29, 597, 31)));
        // A pixel past it, it leaves the group in the same gap: the gap and
        // the tab are drawn again, and the line ends at the last tab of the
        // group.
        assert_eq!(
            layout.drag(0, 423),
            [
                Rect::new(422, 0, 599, 32),
                Rect::EMPTY,
                Rect::new(422, 0, 599, 32)
            ]
        );
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.line(0), Some(Rect::new(44, 29, 422, 31)));
        assert_eq!(layout.drop_after(), Some(grouped(2, 0)));
        // Back, it goes into it again only once it leans into it by a
        // quarter of its width, 43 pixels: at 343 of the row.
        layout.drag(0, 380);
        assert_eq!(layout.dragged_into(), None);
        layout.drag(0, 379);
        assert_eq!(layout.dragged_into(), Some(0));
        // The row is the same until it is dropped, with the tab outside the
        // group.
        assert!(layout.has_row(&[
            alone(0),
            label(0, 0),
            grouped(1, 0),
            grouped(2, 0),
            alone(3)
        ]));
        assert!(!layout.has_row(&[
            label(0, 0),
            grouped(1, 0),
            grouped(2, 0),
            grouped(0, 0),
            alone(3)
        ]));
        // Last: outside the groups.
        layout.drag(0, 2000);
        assert_eq!(layout.drop_after(), Some(alone(3)));
        assert_eq!(layout.dragged_into(), None);
        // Cancelled, it goes back outside the group.
        layout.drag(0, 379);
        assert_eq!(layout.dragged_into(), Some(0));
        layout.cancel_drag();
        assert_eq!(layout.dragged_into(), None);
        assert!(layout.has_row(&[
            alone(0),
            label(0, 0),
            grouped(1, 0),
            grouped(2, 0),
            alone(3)
        ]));
        assert_eq!(layout.line(0), Some(Rect::new(219, 29, 597, 31)));
    }

    #[test]
    fn a_tab_of_a_group_leaves_it_where_it_leans_out_of_it() {
        // Tab 1, the first of the group, from 211 of the row: before the
        // label, at 175, it is out of the group, and after it, at 211, in
        // it. Halfway, at 193, the gap stays: a tie.
        let mut layout = with_group();
        layout.drag(1, 229);
        assert_eq!(layout.drop_after(), Some(label(0, 0)));
        assert_eq!(layout.dragged_into(), Some(0));
        layout.drag(1, 228);
        assert_eq!(layout.drop_after(), Some(alone(0)));
        assert_eq!(layout.dragged_into(), None);
        // The label goes to the right of its gap, and its line starts there.
        assert_eq!(layout.label(0), Some(Rect::new(394, 8, 414, 28)));
        assert_eq!(layout.line(0), Some(Rect::new(394, 29, 597, 31)));
        layout.cancel_drag();
        // Tab 2, the last one, from 386: in its place it is in the group, and
        // a pixel to the right it leaves it; back, it goes into it again
        // only by a quarter of its width.
        layout.drag(2, 422);
        assert_eq!(layout.dragged_into(), Some(0));
        layout.drag(2, 423);
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.drop_after(), Some(grouped(1, 0)));
        layout.drag(2, 422);
        assert_eq!(layout.dragged_into(), None);
        layout.drag(2, 379);
        assert_eq!(layout.dragged_into(), Some(0));
        // A gap between two tabs of the group is always in it.
        layout.drag(2, 250);
        assert_eq!(layout.drop_after(), Some(label(0, 0)));
        assert_eq!(layout.dragged_into(), Some(0));
    }

    #[test]
    fn a_tab_leaves_a_group_at_the_end_of_the_row_once_the_pointer_wants_it_past_it() {
        // Tab 0, a label and tabs 1 and 2 of 233: the group ends the row, at
        // 735.
        let mut layout = with_row(&[alone(0), label(0, 0), grouped(1, 0), grouped(2, 0)]);
        assert_eq!(layout.tab_width(), 233);
        // Tab 0 goes no further than the end of the group, at 502 of the
        // row; there, it leans into it at 444.
        layout.drag(0, 2000);
        assert_eq!(layout.tab(0), Rect::new(538, 4, 771, 32));
        assert_eq!(layout.drop_after(), Some(grouped(2, 0)));
        assert_eq!(layout.dragged_into(), None);
        layout.drag(0, 481);
        assert_eq!(layout.dragged_into(), None);
        layout.drag(0, 480);
        assert_eq!(layout.dragged_into(), Some(0));
        // In it, it stays where it can go no further, until the pointer
        // wants it past the end of the row.
        layout.drag(0, 538);
        assert_eq!(layout.dragged_into(), Some(0));
        layout.drag(0, 539);
        assert_eq!(layout.tab(0), Rect::new(538, 4, 771, 32));
        assert_eq!(layout.dragged_into(), None);
        layout.cancel_drag();
        // So does the last tab of the group.
        layout.drag(2, 538);
        assert_eq!(layout.dragged_into(), Some(0));
        layout.drag(2, 539);
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.drop_after(), Some(grouped(1, 0)));
    }

    #[test]
    fn a_tab_jumps_a_collapsed_group_whose_active_tab_can_leave_it() {
        // Tabs 1 and 3 are hidden: tab 0 from 0 of the row to 219, the label
        // to 255, tab 2 to 474, the counter to 516, and tab 4 to 735.
        let row = [
            alone(0),
            folded(0, 0),
            grouped(2, 0),
            Item::Counter { group: 0, text: 14 },
            alone(4),
        ];
        let mut layout = with_row(&row);
        // The active tab of the collapsed group stays in it in its place,
        // between the label and the counter, and goes out of it anywhere
        // else; the counter stays until it is dropped.
        layout.drag(2, 291);
        assert_eq!(layout.dragged_into(), Some(0));
        layout.drag(2, 2000);
        assert_eq!(layout.drop_after(), Some(alone(4)));
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.counter(0), Some(Rect::new(299, 8, 325, 28)));
        layout.drag(2, -100);
        assert_eq!(layout.drop_after(), None);
        assert_eq!(layout.dragged_into(), None);
        layout.drag(2, 292);
        assert_eq!(layout.drop_after(), Some(folded(0, 0)));
        assert_eq!(layout.dragged_into(), Some(0));
        assert!(layout.has_row(&row));
        layout.cancel_drag();
        // Another tab goes before the label or after the counter, outside
        // the group: tab 0 goes after the counter, at 297 of the row, from
        // 149.
        layout.drag(0, 184);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 2, 4]);
        layout.drag(0, 185);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [2, 0, 4]);
        assert_eq!(
            layout.drop_after(),
            Some(Item::Counter { group: 0, text: 14 })
        );
        assert_eq!(layout.dragged_into(), None);
        layout.cancel_drag();
        // The last one, before the label, at 219, from 367.
        layout.drag(4, 404);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 2, 4]);
        layout.drag(4, 403);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 4, 2]);
        assert_eq!(layout.drop_after(), Some(alone(0)));
        assert_eq!(layout.dragged_into(), None);
        layout.cancel_drag();
        // The group dragged whole by its label, with its active tab and its
        // counter: the tab does not go on with the drag on its own.
        layout.drag_group(0, 300);
        assert_eq!(layout.dragged_group(), Some(0));
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.drag(2, 300), [Rect::EMPTY; 3]);
        // A group collapsed without the active tab has only its label: a tab
        // goes right after it, outside it. The label is 63 wide, from 276.
        let mut layout = with_row(&[alone(0), folded(0, 35), alone(3)]);
        layout.drag(0, 67);
        assert_eq!(layout.drop_after(), None);
        layout.drag(0, 68);
        assert_eq!(layout.drop_after(), Some(folded(0, 35)));
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.label(0), Some(Rect::new(44, 8, 91, 28)));
        // A collapsed group with only the active tab, without a counter: the
        // tab after it, from 538, does not go into it, however far into it
        // it leans in its own place.
        let mut layout = with_row(&[alone(0), folded(0, 0), grouped(1, 0), alone(2)]);
        assert_eq!(layout.tab(2).left, 538);
        layout.drag(2, 479);
        assert_eq!(layout.drop_after(), Some(grouped(1, 0)));
        assert_eq!(layout.dragged_into(), None);
    }

    #[test]
    fn the_only_tab_of_a_group_takes_its_label_along_and_never_into_another_group() {
        // Tabs of (736 - 72) / 5 = 132: tab 0 from 0 of the row, the label
        // of the first group at 132, its only tab, 1, at 168, tab 2 at 300,
        // the label of the second group at 432, and its tabs, 3 and 4, at
        // 468 and 600.
        let row = [
            alone(0),
            label(0, 0),
            grouped(1, 0),
            alone(2),
            label(1, 0),
            grouped(3, 1),
            grouped(4, 1),
        ];
        let mut layout = with_row(&row);
        assert_eq!(layout.tab_width(), 132);
        // Tab 1 takes its label: the tab after them has no separator.
        layout.drag(1, 204);
        assert_eq!(layout.dragged_group(), Some(0));
        assert_eq!(layout.separator(2), None);
        // The group, from 132, goes to 264, after tab 2, once it is nearer
        // that place, and the label is drawn with the tab, with its line.
        layout.drag(1, 270);
        assert_eq!(layout.drop_after(), Some(alone(0)));
        assert_eq!(
            layout.drag(1, 271),
            [
                Rect::new(234, 0, 404, 32),
                Rect::EMPTY,
                Rect::new(168, 0, 469, 32)
            ]
        );
        assert_eq!(layout.dragged(), Some(1));
        assert_eq!(layout.dragged_group(), Some(0));
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.drop_after(), Some(alone(2)));
        assert_eq!(layout.tab(1), Rect::new(271, 4, 403, 32));
        assert_eq!(layout.label(0), Some(Rect::new(243, 8, 263, 28)));
        assert_eq!(layout.line(0), Some(Rect::new(243, 29, 403, 31)));
        assert_eq!(layout.tab(2), Rect::new(168, 4, 300, 32));
        // It goes before or after the other group, never into it.
        layout.drag(1, 2000);
        assert_eq!(layout.drop_after(), Some(grouped(4, 1)));
        assert_eq!(layout.tab(1), Rect::new(636, 4, 768, 32));
        assert!(layout.has_row(&row));
        layout.cancel_drag();
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.label(0), Some(Rect::new(176, 8, 196, 28)));
        assert!(layout.has_row(&row));
    }

    #[test]
    fn a_group_dragged_by_its_label_goes_around_the_other_groups() {
        // The first group collapsed, as the bar shows it while its label is
        // dragged: tab 0 from 0 of the row, its label at 132, tab 2 at 168,
        // the label of the other group at 300, its tabs, 3 and 4, at 336 and
        // 468, and tab 5 at 600. The places of the label: 0, its own, 132,
        // 264, before the other group, after it, at 564, and last, at 696.
        let row = [
            alone(0),
            folded(0, 0),
            alone(2),
            label(1, 0),
            grouped(3, 1),
            grouped(4, 1),
            alone(5),
        ];
        let mut layout = with_row(&row);
        assert_eq!(layout.label(0), Some(Rect::new(176, 8, 196, 28)));
        // The pointer keeps the left side of the chip where it wants it.
        assert_eq!(layout.drag_group(0, 176), [Rect::EMPTY; 3]);
        assert_eq!(layout.dragged_group(), Some(0));
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.dragged_into(), None);
        layout.drag_group(0, 244);
        assert_eq!(layout.label(0), Some(Rect::new(244, 8, 264, 28)));
        assert_eq!(layout.drop_after(), Some(alone(2)));
        // Past the label of the other group, it does not go into it, until
        // it is nearer its end.
        layout.drag_group(0, 458);
        assert_eq!(layout.drop_after(), Some(alone(2)));
        layout.drag_group(0, 459);
        assert_eq!(layout.drop_after(), Some(grouped(4, 1)));
        assert_eq!(layout.label(1), Some(Rect::new(308, 8, 328, 28)));
        layout.drag_group(0, 2000);
        assert_eq!(layout.drop_after(), Some(alone(5)));
        assert_eq!(layout.label(0), Some(Rect::new(740, 8, 760, 28)));
        assert!(layout.has_row(&row));
        // Cancelled, it goes back: where it was drawn, and the columns from
        // its gap to its place, are drawn again.
        assert_eq!(
            layout.cancel_drag(),
            [Rect::new(732, 0, 769, 32), Rect::new(168, 0, 769, 32)]
        );
        assert_eq!(layout.label(0), Some(Rect::new(176, 8, 196, 28)));
        // A tab cannot drag while the group does, and the other way round.
        layout.drag_group(0, 300);
        assert_eq!(layout.drag(0, 100), [Rect::EMPTY; 3]);
        assert_eq!(layout.drag_group(1, 100), [Rect::EMPTY; 3]);
        layout.cancel_drag();
        layout.drag(0, 100);
        assert_eq!(layout.drag_group(0, 300), [Rect::EMPTY; 3]);
        // Without its label in the row, a group is not dragged.
        layout.cancel_drag();
        assert_eq!(layout.drag_group(7, 300), [Rect::EMPTY; 3]);
        assert_eq!(layout.dragged_group(), None);
    }

    #[test]
    fn a_dragged_group_pushes_the_strip_on_its_sides() {
        // The label of a group, its three tabs and seven more: a row of 1036
        // in a strip of 688, from 60 to 748. The group, 336 wide, goes in
        // front of each of the seven tabs, or after them.
        let mut row = vec![label(0, 0)];
        row.extend((0..3).map(|index| grouped(index, 0)));
        row.extend((3..10).map(alone));
        let mut layout = with_row(&row);
        assert_eq!(layout.max_scroll(), 348);
        // The tabs of the group dragged whole are in their gap, without their
        // close buttons, as a dragged tab: even where the second one is
        // drawn on it, before the pointer moves.
        let close = layout.close(1).unwrap();
        let on_close = Point::new(close.left + 1, close.top + 1);
        assert_eq!(layout.part_at(on_close), Some(Part::Close(1)));
        layout.drag_group(0, 68);
        assert_eq!(layout.close(1), Some(close));
        assert_eq!(layout.part_at(on_close), Some(Part::Tab(1)));
        layout.cancel_drag();
        layout.drag_group(0, 2000);
        assert_eq!(layout.label(0), Some(Rect::new(420, 8, 440, 28)));
        // Its tabs are not dragged on their own: the first one does not go
        // on with the drag of the group.
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.drag(0, 100), [Rect::EMPTY; 3]);
        assert_eq!(layout.tab(2), Rect::new(648, 4, 748, 32));
        assert_eq!(layout.drop_after(), Some(alone(6)));
        assert_eq!(layout.pushed(), Some(Side::Right));
        assert!(layout.step(Side::Right));
        assert_eq!(layout.label(0), Some(Rect::new(420, 8, 440, 28)));
        assert!(layout.scroll_by(1000));
        assert_eq!(layout.drop_after(), Some(alone(9)));
        assert_eq!(layout.pushed(), None);
        layout.drag_group(0, -100);
        assert_eq!(layout.label(0), Some(Rect::new(68, 8, 88, 28)));
        assert_eq!(layout.pushed(), Some(Side::Left));
    }

    #[test]
    fn a_dragged_group_wider_than_the_strip_shows_its_start_in_it() {
        // The label of a group, its seven tabs and three more: a row of 1036
        // in a strip of 688, from 60 to 748. The group, 736 wide, does not
        // fit in the strip: its label stays at the left side of the strip,
        // even past the last place of the group, at 300 of the row.
        let mut row = vec![label(0, 0)];
        row.extend((0..7).map(|index| grouped(index, 0)));
        row.extend((7..10).map(alone));
        let mut layout = with_row(&row);
        layout.drag_group(0, 2000);
        assert_eq!(layout.label(0), Some(Rect::new(68, 8, 88, 28)));
        assert_eq!(layout.drop_after(), None);
        assert_eq!(layout.pushed(), Some(Side::Right));
        assert!(layout.scroll_by(1000));
        assert_eq!(layout.label(0), Some(Rect::new(68, 8, 88, 28)));
        assert_eq!(layout.drop_after(), Some(alone(9)));
        assert_eq!(layout.pushed(), None);
    }

    #[test]
    fn the_dragged_tab_stays_in_the_strip_and_the_pointer_pushes_it_on_its_sides() {
        // Ten tabs of 100 in the strip from 60 to 748: 312 pixels of the row
        // do not fit.
        let mut layout = Layout::new(96, 1079, 10, 0);
        assert_eq!(layout.max_scroll(), 312);
        assert_eq!(layout.pushed(), None);
        // To the left side of the strip, where nothing is hidden.
        layout.drag(2, 0);
        assert_eq!(layout.tab(2), Rect::new(60, 4, 160, 32));
        assert_eq!(layout.tab_order().take(3).collect::<Vec<_>>(), [2, 0, 1]);
        assert_eq!(layout.pushed(), None);
        // To its right side, past it: the strip hides places on that side.
        layout.drag(2, 2000);
        assert_eq!(layout.tab(2), Rect::new(648, 4, 748, 32));
        assert_eq!(layout.tab_area(2), Rect::new(648, 0, 748, 32));
        assert_eq!(layout.drop_after(), Some(alone(6)));
        assert_eq!(layout.pushed(), Some(Side::Right));
        // The strip scrolls an item, the gap first, which it cut, and then
        // the next one: the tab stays on its side, and its gap follows it.
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 12);
        assert_eq!(layout.tab(2), Rect::new(648, 4, 748, 32));
        assert_eq!(layout.drop_after(), Some(alone(6)));
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 112);
        assert_eq!(layout.tab(2), Rect::new(648, 4, 748, 32));
        assert_eq!(layout.drop_after(), Some(alone(7)));
        // Only touching the side, it is not pushed; a pixel past it, it is.
        layout.drag(2, 648);
        assert_eq!(layout.pushed(), None);
        layout.drag(2, 649);
        assert_eq!(layout.pushed(), Some(Side::Right));
        layout.drag(2, 60);
        assert_eq!(layout.pushed(), None);
        layout.drag(2, 59);
        assert_eq!(layout.tab(2), Rect::new(60, 4, 160, 32));
        assert_eq!(layout.pushed(), Some(Side::Left));
        // At the end of the row, nothing is hidden on the right.
        assert!(layout.scroll_by(1000));
        layout.drag(2, 2000);
        assert_eq!(layout.drop_after(), Some(alone(9)));
        assert_eq!(layout.pushed(), None);
        // While the tabs fit, the strip does not scroll.
        let mut layout = three();
        layout.drag(0, -100);
        assert_eq!(layout.pushed(), None);
    }

    #[test]
    fn the_dragged_tab_follows_the_widths_and_ends_with_a_new_row() {
        let mut layout = three();
        layout.drag(0, 157);
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [1, 0, 2]);
        // In a narrower window, tabs of (436 / 3) = 145: the pointer wants
        // it at 121 of the row, nearest the second place.
        layout.resize(779);
        assert_eq!(layout.tab_width(), 145);
        assert_eq!(layout.tab(0), Rect::new(157, 4, 302, 32));
        assert_eq!(layout.tab(1), Rect::new(36, 4, 181, 32));
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [1, 0, 2]);
        // As far as the row goes.
        layout.drag(0, 2000);
        assert_eq!(layout.tab(0), Rect::new(326, 4, 471, 32));
        layout.refit();
        assert_eq!(layout.tab(0), Rect::new(326, 4, 471, 32));
        // Wider again: the tab goes as far as the pointer wants it, which is
        // still past the end of the row, to the end of the wider row.
        layout.resize(1079);
        assert_eq!(layout.tab(0), Rect::new(516, 4, 756, 32));
        // A new row ends the drag.
        layout.set_row(plain(3));
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.tab(0), Rect::new(36, 4, 276, 32));
        layout.drag(1, 400);
        layout.keep_widths(plain(2));
        assert_eq!(layout.dragged(), None);
        assert_eq!(layout.tab(1), Rect::new(276, 4, 516, 32));
    }

    // The column (subphase 10.4, ADR 0069).

    /// A column 200 wide with `row`, in a window of 1079 by 600, at 100 %,
    /// maximized.
    fn column_of(row: &[Item], folders: bool) -> Layout {
        let mut layout = with_row(row);
        layout.set_column(Some(Column {
            width: 200,
            bottom: 600,
            folders,
        }));
        layout
    }

    /// That column with `tabs` tabs outside the groups, of one line.
    fn column(tabs: usize) -> Layout {
        column_of(&plain(tabs).collect::<Vec<_>>(), false)
    }

    #[test]
    fn in_a_column_the_tabs_go_one_below_the_other_from_the_bar_down() {
        let layout = column(3);
        let area = Rect::new(0, 32, 200, 600);
        assert_eq!(layout.column(), Some(area));
        assert_eq!(layout.areas(), [layout.bar(), area]);
        assert_eq!(layout.strip(), area);
        // As high as in the bar, with a gap on each side and between them.
        assert_eq!(layout.tab(0), Rect::new(4, 36, 196, 64));
        assert_eq!(layout.tab(1), Rect::new(4, 68, 196, 96));
        assert_eq!(layout.tab(2), Rect::new(4, 100, 196, 128));
        // With its half of the gaps above it and below it.
        assert_eq!(layout.tab_area(1), Rect::new(0, 66, 200, 98));
        assert_eq!(layout.close(0), Some(Rect::new(168, 38, 192, 62)));
        assert_eq!(layout.cross(0), Some(Rect::new(176, 46, 184, 54)));
        assert_eq!(layout.title(0), Rect::new(12, 36, 168, 64));
        assert_eq!(layout.subtitle(0), None);
        assert_eq!(layout.separator(1), None);
        assert_eq!(layout.edge(), Some(Rect::new(194, 32, 200, 600)));
        // A point goes along it by its `y`.
        assert_eq!(layout.along(Point::new(7, 50)), 50);
        assert_eq!(layout.extent(layout.tab(1)), 68..96);
        // The bar has its buttons on the left, and then the title of the tab
        // that is shown, up to the button that switches the theme.
        assert_eq!(layout.bar(), Rect::new(0, 0, 1079, 32));
        assert_eq!(layout.row_area(), Rect::EMPTY);
        assert_eq!(layout.explorer(), Rect::new(4, 4, 32, 32));
        assert_eq!(layout.new_tab(), Rect::new(36, 4, 64, 32));
        assert_eq!(layout.profiles(), Rect::new(64, 4, 88, 32));
        assert_eq!(layout.heading(), Some(Rect::new(96, 4, 873, 32)));

        // And the tabs in the bar have nothing of it.
        let row = three();
        assert_eq!(
            (row.column(), row.edge(), row.heading(), row.subtitle(0)),
            (None, None, None, None)
        );
        assert_eq!(row.areas(), [row.bar(), Rect::EMPTY]);
        assert_eq!(row.along(Point::new(7, 50)), 7);
        assert_eq!(row.extent(row.tab(1)), 276..516);
    }

    #[test]
    fn a_tab_of_two_lines_has_its_folder_below_its_title() {
        let layout = column_of(&[alone(0), alone(1)], true);
        assert_eq!(layout.tab(0), Rect::new(4, 36, 196, 80));
        assert_eq!(layout.tab(1), Rect::new(4, 84, 196, 128));
        // Half of the tab for each one, but a gap above and another below.
        assert_eq!(layout.title(0), Rect::new(12, 40, 168, 58));
        assert_eq!(layout.subtitle(0), Some(Rect::new(12, 58, 168, 76)));
        // In the middle of both.
        assert_eq!(layout.close(0), Some(Rect::new(168, 46, 192, 70)));
    }

    #[test]
    fn in_a_column_the_tabs_of_a_group_go_below_its_label_with_its_line_on_their_left() {
        let row = [
            alone(0),
            label(0, 40),
            grouped(1, 0),
            grouped(2, 0),
            alone(3),
        ];
        let layout = column_of(&row, false);
        // Its chip, 20 high, in the middle of the 28 of a tab, as wide as its
        // text and its paddings of 6.
        assert_eq!(layout.label(0), Some(Rect::new(4, 72, 56, 92)));
        assert_eq!(layout.label_text(0), Some(Rect::new(10, 72, 50, 92)));
        assert_eq!(layout.label_area(0), Some(Rect::new(0, 66, 200, 98)));
        // Its tabs, 10 to the right, with the line in the middle of them.
        assert_eq!(layout.tab(1), Rect::new(14, 100, 196, 128));
        assert_eq!(layout.tab(2), Rect::new(14, 132, 196, 160));
        assert_eq!(layout.title(1), Rect::new(22, 100, 168, 128));
        assert_eq!(layout.line(0), Some(Rect::new(8, 100, 10, 160)));
        assert_eq!(layout.tab(3), Rect::new(4, 164, 196, 192));
        // All the width of the column is of what it has at that height.
        let part = |y| layout.part_at(Point::new(1, y));
        assert_eq!(part(65), Some(Part::Tab(0)));
        assert_eq!(part(66), Some(Part::Label(0)));
        assert_eq!(part(97), Some(Part::Label(0)));
        assert_eq!(part(98), Some(Part::Tab(1)));
        assert_eq!(part(161), Some(Part::Tab(2)));
        assert_eq!(part(162), Some(Part::Tab(3)));
    }

    #[test]
    fn in_a_column_a_label_and_a_counter_are_of_one_line_and_as_wide_as_it_at_most() {
        let layout = column_of(
            &[
                folded(0, 500),
                grouped(1, 0),
                Item::Counter { group: 0, text: 14 },
                alone(3),
            ],
            true,
        );
        // More than the 120 that a label has in the bar.
        assert_eq!(layout.label(0), Some(Rect::new(4, 40, 196, 60)));
        assert_eq!(layout.label_text(0), Some(Rect::new(10, 40, 190, 60)));
        assert_eq!(layout.tab(1), Rect::new(14, 68, 196, 112));
        assert_eq!(layout.counter(0), Some(Rect::new(14, 120, 40, 140)));
        assert_eq!(layout.counter_area(0), Some(Rect::new(0, 114, 200, 146)));
        // The line goes down to the counter.
        assert_eq!(layout.line(0), Some(Rect::new(8, 68, 10, 140)));
        assert_eq!(layout.tab(3), Rect::new(4, 148, 196, 192));
        assert_eq!(layout.part_at(Point::new(150, 130)), Some(Part::Counter(0)));
        // Without text, a square; and alone, without a line.
        let layout = column_of(&[folded(0, 0), alone(1)], false);
        assert_eq!(layout.label(0), Some(Rect::new(4, 40, 24, 60)));
        assert_eq!(layout.line(0), None);
    }

    #[test]
    fn a_column_scrolls_between_two_buttons_once_its_tabs_do_not_fit() {
        // Of the 568 below the bar, 2 are of the first gap: 17 tabs of 32 fit
        // in the rest, and 18 do not.
        assert!(!column(17).overflows());
        assert!(column(18).overflows());
        // Also if the 17 fill it, and not if they need a pixel more.
        for (bottom, overflows) in [(34 + 17 * 32, false), (33 + 17 * 32, true)] {
            let mut layout = column(17);
            layout.set_column(Some(Column {
                width: 200,
                bottom,
                folders: false,
            }));
            assert_eq!(layout.overflows(), overflows, "{bottom}");
        }
        let mut layout = column(30);
        assert_eq!(layout.strip(), Rect::new(0, 56, 200, 576));
        let (up, down) = (Rect::new(0, 32, 200, 56), Rect::new(0, 576, 200, 600));
        assert_eq!(layout.scroll_button(Side::Left), Some(up));
        assert_eq!(layout.scroll_button(Side::Right), Some(down));
        assert_eq!(
            layout.scroll_highlight(Side::Left),
            Some(Rect::new(4, 34, 196, 54))
        );
        // The chevrons are wider than high: they point up and down.
        assert_eq!(
            layout.scroll_chevron(Side::Right),
            Some(Rect::new(96, 586, 104, 590))
        );
        // 30 tabs of 32 in the 520 of the strip, as high as ever.
        assert_eq!(layout.max_scroll(), 440);
        assert_eq!(layout.tab(0), Rect::new(4, 58, 196, 86));
        // The strip shows 16 tabs and 8 pixels of the next one.
        assert!(layout.step(Side::Right));
        assert_eq!(layout.scroll(), 24);
        assert_eq!(layout.tab(0), Rect::new(4, 34, 196, 62));
        assert_eq!(layout.tab_area(0), Rect::new(0, 56, 200, 64));
        let mut rest = 0;
        assert!(layout.wheel(WHEEL_DELTA.into(), &mut rest));
        assert_eq!((layout.scroll(), rest), (56, 0));
        assert!(layout.reveal(29));
        assert_eq!(layout.scroll(), 440);
        assert_eq!(layout.tab(29), Rect::new(4, 546, 196, 574));
        assert!(!layout.can_scroll(Side::Right));

        let part = |x, y| layout.part_at(Point::new(x, y));
        assert_eq!(part(0, 32), Some(Part::Scroll(Side::Left)));
        assert_eq!(part(193, 55), Some(Part::Scroll(Side::Left)));
        assert_eq!(part(194, 55), Some(Part::Edge));
        assert_eq!(part(100, 56), Some(Part::Tab(13)));
        assert_eq!(part(100, 575), Some(Part::Tab(29)));
        assert_eq!(part(100, 576), Some(Part::Scroll(Side::Right)));
        assert_eq!(part(100, 599), Some(Part::Scroll(Side::Right)));

        // A higher window hides fewer of them, a wider column as many, and
        // one where the tabs go back to the bar starts from the first one.
        let higher = Column {
            width: 300,
            bottom: 700,
            folders: false,
        };
        layout.set_column(Some(higher));
        assert_eq!((layout.max_scroll(), layout.scroll()), (340, 340));
        layout.set_column(Some(Column {
            bottom: 600,
            ..higher
        }));
        assert_eq!((layout.max_scroll(), layout.scroll()), (440, 340));
        layout.set_column(None);
        assert_eq!(layout, Layout::new(96, 1079, 30, 0));
        layout.scroll_by(150);
        layout.set_column(Some(higher));
        assert_eq!(layout.scroll(), 0);
    }

    #[test]
    fn the_part_under_the_pointer_in_a_column() {
        let layout = column(3);
        let part = |x, y| layout.part_at(Point::new(x, y));
        // A tab takes the gaps around it, but the right edge.
        assert_eq!(part(0, 34), Some(Part::Tab(0)));
        assert_eq!(part(193, 65), Some(Part::Tab(0)));
        assert_eq!(part(0, 66), Some(Part::Tab(1)));
        assert_eq!(part(167, 50), Some(Part::Tab(0)));
        assert_eq!(part(168, 38), Some(Part::Close(0)));
        assert_eq!(part(191, 61), Some(Part::Close(0)));
        assert_eq!(part(192, 50), Some(Part::Tab(0)));
        assert_eq!(part(168, 37), Some(Part::Tab(0)));
        assert_eq!(part(168, 62), Some(Part::Tab(0)));
        assert_eq!(part(100, 129), Some(Part::Tab(2)));
        // Above the first one, and below the last one.
        assert_eq!(part(100, 33), Some(Part::Empty));
        assert_eq!(part(100, 130), Some(Part::Empty));
        assert_eq!(part(100, 599), Some(Part::Empty));
        assert_eq!(part(194, 32), Some(Part::Edge));
        assert_eq!(part(199, 599), Some(Part::Edge));
        assert_eq!(part(200, 50), None);
        assert_eq!(part(100, 600), None);
        assert_eq!(part(-1, 50), None);
        // The bar has its buttons, and no tab.
        assert_eq!(part(4, 0), Some(Part::Explorer));
        assert_eq!(part(33, 10), Some(Part::Empty));
        assert_eq!(part(36, 0), Some(Part::New));
        assert_eq!(part(64, 31), Some(Part::Profiles));
        assert_eq!(part(88, 10), Some(Part::Empty));
        assert_eq!(part(500, 31), Some(Part::Empty));
        assert_eq!(part(877, 0), Some(Part::Mode));
        assert_eq!(part(909, 0), Some(Part::Settings));
        assert_eq!(part(1078, 0), Some(Part::Caption(CaptionButton::Close)));
    }

    #[test]
    fn a_tab_of_a_column_is_dragged_up_and_down() {
        let mut layout = column(3);
        // Half of its height down, its gap stays: a tie. What changes is as
        // wide as the column.
        assert_eq!(
            layout.drag(0, 52),
            [Rect::new(0, 34, 200, 82), Rect::EMPTY, Rect::EMPTY]
        );
        assert_eq!(layout.tab(0), Rect::new(4, 52, 196, 80));
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [0, 1, 2]);
        // A pixel more, and the next one goes up, into the gap.
        assert_eq!(
            layout.drag(0, 53),
            [
                Rect::new(0, 50, 200, 83),
                Rect::EMPTY,
                Rect::new(0, 34, 200, 98)
            ]
        );
        assert_eq!(layout.tab(1), Rect::new(4, 36, 196, 64));
        assert_eq!(layout.tab_order().collect::<Vec<_>>(), [1, 0, 2]);
        // As far as the column has tabs, and no further.
        layout.drag(0, 5000);
        assert_eq!(layout.tab(0), Rect::new(4, 100, 196, 128));
        assert_eq!(layout.drop_after(), Some(alone(2)));
        // Cancelled, the tab is where it was, and dropped, where it is.
        let (first, last) = (Rect::new(0, 34, 200, 66), Rect::new(0, 98, 200, 130));
        assert_eq!(layout.cancel_drag(), [last, first.union(last)]);
        assert_eq!(layout, column(3));
        layout.drag(0, 5000);
        assert_eq!(layout.drop_dragged(2), [last, last]);
        assert_eq!(layout, column(3));
    }

    #[test]
    fn a_tab_of_a_column_leans_into_a_group_by_a_quarter_of_its_height() {
        let mut layout = column_of(
            &[
                alone(0),
                label(0, 40),
                grouped(1, 0),
                grouped(2, 0),
                alone(3),
            ],
            false,
        );
        // Below the group, which ends where it starts: 8 pixels up.
        layout.drag(3, 157);
        assert_eq!(layout.dragged_into(), None);
        assert_eq!(layout.tab(3), Rect::new(4, 157, 196, 185));
        layout.drag(3, 156);
        assert_eq!(layout.dragged_into(), Some(0));
        // There it goes to the right, as the others.
        assert_eq!(layout.tab(3), Rect::new(14, 156, 196, 184));
        assert_eq!(layout.line(0), Some(Rect::new(8, 100, 10, 184)));
    }

    #[test]
    fn a_tab_of_a_column_that_changes_its_group_changes_the_ends_of_its_line() {
        // The slots of the tabs of the group go from 98 to 162, and the line,
        // from tab to tab, in their gaps: from 100 to 160.
        let row = [
            alone(0),
            label(0, 40),
            grouped(1, 0),
            grouped(2, 0),
            alone(3),
        ];
        let mut layout = column_of(&row, false);
        assert_eq!(layout.line(0), Some(Rect::new(8, 100, 10, 160)));
        // The last one leaves it in its place: the line ends in the slot of
        // the tab before it, which stays.
        let area = |top, bottom| Rect::new(0, top, 200, bottom);
        assert_eq!(
            layout.drag(2, 137),
            [area(130, 167), Rect::EMPTY, area(128, 167)]
        );
        assert_eq!(layout.line(0), Some(Rect::new(8, 100, 10, 128)));
        assert_eq!(layout.cancel_drag(), [area(135, 167), area(128, 164)]);
        // The first one leaves it above its label: the line starts in the
        // slot of the tab after it, which stays too.
        assert_eq!(
            layout.drag(1, 80),
            [area(78, 130), Rect::EMPTY, area(64, 132)]
        );
        assert_eq!(layout.line(0), Some(Rect::new(8, 132, 10, 160)));
        assert_eq!(layout.cancel_drag(), [area(78, 110), area(64, 132)]);
        // One that changes its place in the group, or outside, only changes
        // the slots that move.
        assert_eq!(layout.drag(1, 124)[2], area(98, 162));
        assert_eq!(layout.cancel_drag()[1], area(98, 162));
        assert_eq!(layout, column_of(&row, false));
    }

    #[test]
    fn a_group_of_a_column_is_dragged_by_its_label() {
        let mut layout = column_of(&[alone(0), folded(0, 40), alone(3)], false);
        // Its chip, 32 up, where the first tab was: both change places.
        assert_eq!(
            layout.drag_group(0, 40),
            [
                Rect::new(0, 34, 200, 98),
                Rect::EMPTY,
                Rect::new(0, 34, 200, 98)
            ]
        );
        assert_eq!(layout.dragged_group(), Some(0));
        assert_eq!(layout.label(0), Some(Rect::new(4, 40, 56, 60)));
        assert_eq!(layout.tab(0), Rect::new(4, 68, 196, 96));
        assert_eq!(layout.drop_after(), None);
    }

    #[test]
    fn a_dragged_tab_stays_in_the_strip_of_its_column_and_pushes_it() {
        let mut layout = column(30);
        layout.drag(0, 5000);
        assert_eq!(layout.pushed(), Some(Side::Right));
        assert_eq!(layout.tab(0), Rect::new(4, 546, 196, 574));
        // The strip goes under it, up to its end.
        assert!(layout.scroll_by(1000));
        assert_eq!(layout.tab(0), Rect::new(4, 546, 196, 574));
        assert_eq!(layout.drop_after(), Some(alone(29)));
        assert_eq!(layout.pushed(), None);
        layout.drag(0, 57);
        assert_eq!(layout.pushed(), Some(Side::Left));
        assert_eq!(layout.tab(0), Rect::new(4, 58, 196, 86));
    }

    #[test]
    fn the_tabs_of_a_column_that_close_in_place_leave_the_next_one_under_the_pointer() {
        let mut layout = column(30);
        layout.reveal(29);
        let close = layout.close(20);
        layout.keep_widths(plain(29));
        assert_eq!((layout.scroll(), layout.max_scroll()), (440, 408));
        assert_eq!(layout.close(20), close);
        layout.refit();
        assert_eq!(layout.scroll(), 408);
    }

    #[test]
    fn a_column_leaves_room_for_the_terminal_down_to_its_narrowest_width() {
        let shown = |window, width| {
            let mut layout = Layout::new(96, window, 1, 0);
            layout.set_column(Some(Column {
                width,
                bottom: 600,
                folders: false,
            }));
            layout.column().map(Rect::width)
        };
        assert_eq!(shown(1079, 480), Some(480));
        assert_eq!(shown(680, 480), Some(480));
        assert_eq!(shown(679, 480), Some(479));
        assert_eq!(shown(321, 480), Some(121));
        assert_eq!(shown(320, 480), Some(120));
        assert_eq!(shown(150, 480), Some(120));
        // Never wider than the window.
        assert_eq!(shown(100, 480), Some(100));

        // It gets its width again with the window, and a window lower than
        // the bar has no column.
        let mut layout = column(3);
        layout.resize(350);
        assert_eq!(layout.column(), Some(Rect::new(0, 32, 150, 600)));
        layout.resize(1079);
        assert_eq!(layout, column(3));
        layout.set_column(Some(Column {
            width: 200,
            bottom: 20,
            folders: false,
        }));
        assert_eq!(layout.column(), Some(Rect::new(0, 32, 200, 32)));
        assert_eq!(layout.part_at(Point::new(10, 32)), None);
        assert_eq!(layout.tab_area(0), Rect::EMPTY);
    }

    #[test]
    fn the_configuration_says_whether_there_is_a_column_and_how_wide() {
        let tabs = config::Tabs {
            layout: config::TabLayout::Vertical,
            folders: true,
            width: 201,
        };
        let column = |width, folders| {
            Some(Column {
                width,
                bottom: 600,
                folders,
            })
        };
        assert_eq!(Column::of(tabs, 96, 600), column(201, true));
        assert_eq!(Column::of(tabs, 144, 600), column(302, true));
        let tabs = config::Tabs {
            folders: false,
            ..tabs
        };
        assert_eq!(Column::of(tabs, 96, 600), column(201, false));
        assert_eq!(Column::of(config::Tabs::default(), 96, 600), None);
    }

    #[test]
    fn the_edge_of_a_column_says_the_width_that_it_has_to_have() {
        let layout = column(3);
        let width = |right| layout.column_width(right, 96);
        assert_eq!(width(200), None);
        assert_eq!(width(201), Some(201));
        assert_eq!(width(120), Some(120));
        // From the narrowest to the widest one.
        assert_eq!(width(119), Some(120));
        assert_eq!(width(-50), Some(120));
        assert_eq!(width(480), Some(480));
        assert_eq!(width(5000), Some(480));

        // In a window without room for its 400, it is shown 300 wide, and it
        // keeps them until its edge moves.
        let mut layout = Layout::new(96, 500, 3, 0);
        layout.set_column(Some(Column {
            width: 400,
            bottom: 600,
            folders: false,
        }));
        let width = |right| layout.column_width(right, 96);
        assert_eq!(width(300), None);
        assert_eq!(width(350), None);
        assert_eq!(width(299), Some(299));

        // The configuration has it at 100 %: each width that a window shows
        // at a higher scale is the one of a width of the configuration.
        for dpi in [120, 144, 168, 192, 240] {
            let mut layout = Layout::new(dpi, 4000, 3, 0);
            for width in [120, 121, 199, 200, 333, 479, 480] {
                layout.set_column(Some(Column {
                    width: scale(u32::from(width), dpi),
                    bottom: 600,
                    folders: false,
                }));
                let right = layout.column().map_or(0, |column| column.right);
                assert_eq!(layout.column_width(right, dpi), None);
                layout.set_column(Some(Column {
                    width: scale(300, dpi),
                    bottom: 600,
                    folders: false,
                }));
                assert_eq!(layout.column_width(right, dpi), Some(width));
            }
        }
        // And there is none without a column.
        assert_eq!(three().column_width(300, 96), None);
    }

    #[test]
    fn the_sizes_of_a_column_follow_the_scale_and_the_band() {
        let row = [alone(0), label(0, 60), grouped(1, 0)];
        let mut layout = Layout::new(144, 2339, 0, 12);
        layout.set_row(row);
        let one = Column {
            width: 300,
            bottom: 900,
            folders: false,
        };
        layout.set_column(Some(one));
        assert_eq!(layout.column(), Some(Rect::new(0, 60, 300, 900)));
        assert_eq!(layout.edge(), Some(Rect::new(291, 60, 300, 900)));
        assert_eq!(layout.tab(0), Rect::new(6, 66, 294, 108));
        assert_eq!(layout.label(0), Some(Rect::new(6, 120, 84, 150)));
        assert_eq!(layout.tab(1), Rect::new(21, 162, 294, 204));
        assert_eq!(layout.line(0), Some(Rect::new(12, 162, 15, 204)));
        assert_eq!(
            layout.heading().map(|room| (room.top, room.bottom)),
            Some((18, 60))
        );
        layout.set_column(Some(Column {
            folders: true,
            ..one
        }));
        assert_eq!(layout.tab(0), Rect::new(6, 66, 294, 132));
        assert_eq!(layout.title(0), Rect::new(18, 72, 252, 99));
        assert_eq!(layout.subtitle(0), Some(Rect::new(18, 99, 252, 126)));
        // Maximized, without the band.
        layout.set_band(0);
        assert_eq!(layout.column(), Some(Rect::new(0, 48, 300, 900)));
        assert_eq!(layout.tab(0), Rect::new(6, 54, 294, 120));
        // A gap of an odd number of pixels is whole between two tabs too.
        let mut layout = Layout::new(120, 1349, 2, 0);
        layout.set_column(Some(Column {
            width: 250,
            bottom: 750,
            folders: false,
        }));
        assert_eq!(layout.tab(0), Rect::new(5, 45, 245, 80));
        assert_eq!(layout.tab(1), Rect::new(5, 85, 245, 120));
    }

    #[test]
    fn each_point_of_a_column_is_of_what_it_shows_there() {
        let row = [
            alone(0),
            label(0, 40),
            grouped(1, 0),
            grouped(2, 0),
            alone(3),
            folded(1, 9),
            grouped(5, 1),
            Item::Counter { group: 1, text: 7 },
            alone(6),
        ];
        for dpi in [96, 120, 144, 168, 192] {
            for (folders, bottom, band) in [
                (false, 700, 0),
                (true, 900, 8),
                (false, 260, 8),
                (true, 300, 0),
            ] {
                let mut layout = Layout::new(dpi, 1400, 0, band);
                layout.set_row(row);
                layout.set_column(Some(Column {
                    width: 240,
                    bottom,
                    folders,
                }));
                loop {
                    let strip = layout.strip();
                    let mut seen = Vec::new();
                    for y in strip.top..strip.bottom {
                        let at = Point::new(20, y);
                        let part = layout.part_at(at).unwrap();
                        let area = match part {
                            Part::Tab(index) => layout.tab_area(index),
                            Part::Label(group) => layout.label_area(group).unwrap(),
                            Part::Counter(group) => layout.counter_area(group).unwrap(),
                            Part::Empty => continue,
                            other => unreachable!("{other:?} at {y}"),
                        };
                        assert!(area.contains_point(at), "{part:?} at {y}, {dpi}");
                        if seen.last() != Some(&part) {
                            seen.push(part);
                        }
                    }
                    // Each one once, in the order of the row, from the first
                    // one that the strip shows.
                    let order = [
                        Part::Tab(0),
                        Part::Label(0),
                        Part::Tab(1),
                        Part::Tab(2),
                        Part::Tab(3),
                        Part::Label(1),
                        Part::Tab(5),
                        Part::Counter(1),
                        Part::Tab(6),
                    ];
                    let first = order.iter().position(|part| Some(part) == seen.first());
                    let first = first.unwrap();
                    assert_eq!(seen, order[first..first + seen.len()]);
                    if !layout.step(Side::Right) {
                        assert_eq!(seen.last(), order.last());
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn an_item_moves_a_place_when_another_one_moves_past_it() {
        // The second of four goes to the last place.
        assert_eq!([0, 1, 2, 3].map(|at| moved(at, 1, 3)), [0, 3, 1, 2]);
        // The last goes to the first place.
        assert_eq!([0, 1, 2, 3].map(|at| moved(at, 3, 0)), [1, 2, 3, 0]);
        assert_eq!([0, 1, 2].map(|at| moved(at, 1, 1)), [0, 1, 2]);
    }
}
