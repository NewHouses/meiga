//! The bar of tabs as the title bar of the window (ADR 0027): what each
//! point of it is for Windows, which drags the window from it, resizes the
//! window from its top edge, and knows where its buttons are; how small the
//! window can be; and where Alt+Space opens the menu of the window.
//!
//! Windows asks a window what is at a point with `WM_NCHITTEST`, and does
//! what that part does by itself: the title bar drags the window and, with a
//! double click, maximizes or restores it; the top edge resizes it; and the
//! button to maximize opens the snap layouts of Windows 11 under the
//! pointer. meiga answers for its bar with a [`Hit`]; it draws the bar and
//! its buttons itself, and the clicks on them go to the bar, and not to
//! Windows.

use super::tabbar::{CaptionButton, Layout, Side};
use crate::geometry::{Point, Rect, Size};

/// What a point of the window is for Windows: the answer to
/// `WM_NCHITTEST` for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A part of meiga: the tabs, the buttons of the bar and the terminal;
    /// and, while a menu of meiga is open, also the free parts of the bar
    /// and the buttons of the window.
    Client,
    /// The title bar: it drags the window, and maximizes or restores it with
    /// a double click.
    Caption,
    /// The top edge of the window, which resizes it.
    Top,
    /// The top left corner of the window, which resizes it.
    TopLeft,
    Minimize,
    Maximize,
    Close,
}

/// The bar of tabs, as the title bar of the window: what Windows needs of
/// its layout, which the window keeps, and asks for each move of the
/// pointer, without the row of tabs, whose items it does not need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleBar {
    /// The whole bar.
    bar: Rect,
    /// The height of the band above the tabs.
    band: i32,
    /// The buttons of the window, from left to right.
    captions: [Rect; 3],
    /// The parts of the bar that are for meiga below the band, as columns:
    /// the button of the explorer, the buttons that scroll the tabs, the
    /// row of tabs as far as the strip shows it, the buttons that open a tab
    /// and the menu of the profiles, and the ones of the theme and of the
    /// settings. The ones that the bar does not have are empty: with the
    /// tabs in a column, it has neither them nor the buttons that scroll
    /// them (ADR 0069).
    parts: [Rect; 8],
    /// A menu of meiga is open: a click anywhere only closes it, so the bar
    /// does not drag the window, and the buttons of the window are for meiga
    /// too, as with the menus of Windows: Windows 11 would open its snap
    /// layouts over a menu that covers the button to maximize.
    menu: bool,
}

impl TitleBar {
    /// The title bar of the bar of tabs `layout`, while a menu of meiga is
    /// open or not.
    pub fn new(layout: &Layout, menu: bool) -> Self {
        let bar = layout.bar();
        let scroll = |side| {
            let button = layout.scroll_button(side).unwrap_or(Rect::EMPTY);
            button.intersection(bar)
        };
        Self {
            bar,
            band: i32::try_from(layout.band()).unwrap_or(i32::MAX),
            captions: CaptionButton::ALL.map(|button| layout.caption(button)),
            parts: [
                layout.explorer(),
                scroll(Side::Left),
                layout.row_area(),
                scroll(Side::Right),
                layout.new_tab(),
                layout.profiles(),
                layout.mode(),
                layout.settings(),
            ],
            menu,
        }
    }

    /// What the point `at` of the window is, `corner` pixels from its left
    /// side being the corner of its top edge, which resizes the window
    /// also to the left: what the layout of the bar says of it
    /// ([`Layout::part_at`]).
    ///
    /// The buttons of the window are theirs, also over the band, unless a
    /// menu is open. The band above the tabs is the top edge, and the bar
    /// outside the tabs and their buttons, the title bar, unless a menu is
    /// open: then it is for meiga, which closes the menu, and so are the
    /// buttons of the window. The rest of the window is for meiga.
    pub fn hit(&self, at: Point, corner: i32) -> Hit {
        if !self.bar.contains_point(at) {
            return Hit::Client;
        }
        let across = |rect: Rect| (rect.left..rect.right).contains(&at.x);
        for (button, rect) in CaptionButton::ALL.into_iter().zip(self.captions) {
            if across(rect) {
                if self.menu {
                    return Hit::Client;
                }
                return match button {
                    CaptionButton::Minimize => Hit::Minimize,
                    CaptionButton::Maximize => Hit::Maximize,
                    CaptionButton::Close => Hit::Close,
                };
            }
        }
        if at.y < self.band {
            return if at.x < corner {
                Hit::TopLeft
            } else {
                Hit::Top
            };
        }
        if self.menu || self.parts.into_iter().any(across) {
            Hit::Client
        } else {
            Hit::Caption
        }
    }

    /// Where the menu of the window opens from the keyboard, with
    /// Alt+Space: its top left corner goes below the bar, at the left side
    /// of the window, where the terminal starts, as the menus of meiga open
    /// below what opens them.
    pub fn menu_corner(&self) -> Point {
        Point::new(0, self.bar.bottom)
    }
}

/// The smallest size of the area of the window that meiga draws, at `dpi`,
/// with a band `band` pixels high above the tabs: the narrowest bar, which
/// still shows a whole tab and its room to drag the window, and only the
/// bar, without the terminal, as in Windows Terminal.
pub fn min_client(dpi: u32, band: u32) -> Size {
    Size::new(
        Layout::min_width(dpi),
        band.saturating_add(Layout::row_at(dpi)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tabbar::{Column, Item, Part};

    /// Three tabs in a window of 1079 pixels, at 100 %, with a band `band`
    /// pixels high: as in the tests of the bar.
    fn bar(band: u32, menu: bool) -> TitleBar {
        TitleBar::new(&Layout::new(96, 1079, 3, band), menu)
    }

    #[test]
    fn maximized_the_bar_drags_the_window_and_its_top_row_belongs_to_what_is_below() {
        let bar = bar(0, false);
        let hit = |x, y| bar.hit(Point::new(x, y), 10);
        assert_eq!(hit(941, 0), Hit::Minimize);
        assert_eq!(hit(987, 31), Hit::Maximize);
        // The last pixel on the right, in the top row: Fitts.
        assert_eq!(hit(1078, 0), Hit::Close);
        // The room to drag the window, the gaps and the bar beside the tabs.
        assert_eq!(hit(832, 10), Hit::Caption);
        assert_eq!(hit(876, 0), Hit::Caption);
        assert_eq!(hit(908, 0), Hit::Caption);
        assert_eq!(hit(940, 0), Hit::Caption);
        assert_eq!(hit(2, 20), Hit::Caption);
        assert_eq!(hit(5, 0), Hit::Client);
        // The tabs and their buttons, also in the top row, and the buttons of
        // the explorer, of the theme and of the settings.
        assert_eq!(hit(100, 0), Hit::Client);
        assert_eq!(hit(252, 10), Hit::Client);
        assert_eq!(hit(762, 0), Hit::Client);
        assert_eq!(hit(792, 20), Hit::Client);
        assert_eq!(hit(20, 31), Hit::Client);
        assert_eq!(hit(877, 0), Hit::Client);
        assert_eq!(hit(904, 31), Hit::Client);
        assert_eq!(hit(909, 0), Hit::Client);
        assert_eq!(hit(936, 31), Hit::Client);
        // The terminal.
        assert_eq!(hit(100, 32), Hit::Client);
        assert_eq!(hit(1079, 10), Hit::Client);
    }

    #[test]
    fn restored_the_band_resizes_the_window_but_not_under_its_buttons() {
        let bar = bar(8, false);
        let hit = |x, y| bar.hit(Point::new(x, y), 10);
        assert_eq!(hit(0, 0), Hit::TopLeft);
        assert_eq!(hit(9, 7), Hit::TopLeft);
        assert_eq!(hit(10, 0), Hit::Top);
        assert_eq!(hit(100, 7), Hit::Top);
        assert_eq!(hit(832, 0), Hit::Top);
        assert_eq!(hit(922, 7), Hit::Top);
        assert_eq!(hit(922, 8), Hit::Client);
        assert_eq!(hit(941, 0), Hit::Minimize);
        assert_eq!(hit(1078, 0), Hit::Close);
        assert_eq!(hit(100, 8), Hit::Client);
        assert_eq!(hit(832, 8), Hit::Caption);
        assert_eq!(hit(2, 8), Hit::Caption);
        assert_eq!(hit(100, 40), Hit::Client);
    }

    #[test]
    fn with_a_menu_open_the_bar_and_its_buttons_are_for_meiga_but_not_the_edge() {
        let bar = bar(8, true);
        let hit = |x, y| bar.hit(Point::new(x, y), 10);
        assert_eq!(hit(832, 10), Hit::Client);
        assert_eq!(hit(2, 20), Hit::Client);
        assert_eq!(hit(100, 7), Hit::Top);
        assert_eq!(hit(0, 0), Hit::TopLeft);
        assert_eq!(hit(941, 20), Hit::Client);
        assert_eq!(hit(987, 39), Hit::Client);
        assert_eq!(hit(1056, 0), Hit::Client);
        assert_eq!(hit(100, 20), Hit::Client);
    }

    #[test]
    fn the_keyboard_opens_the_menu_of_the_window_below_the_bar() {
        assert_eq!(bar(8, false).menu_corner(), Point::new(0, 40));
        assert_eq!(bar(0, false).menu_corner(), Point::new(0, 32));
        let wide = TitleBar::new(&Layout::new(144, 1475, 1, 11), false);
        assert_eq!(wide.menu_corner(), Point::new(0, 59));
    }

    #[test]
    fn the_window_is_at_least_as_big_as_the_narrowest_bar() {
        assert_eq!(min_client(96, 8), Size::new(491, 40));
        assert_eq!(min_client(120, 0), Size::new(615, 40));
        assert_eq!(min_client(144, 11), Size::new(737, 59));
    }

    /// What Windows gets for a point, as the layout of the bar says it: the
    /// title bar keeps only what it needs of the layout.
    fn expected(layout: &Layout, at: Point, corner: i32, menu: bool) -> Hit {
        let band = i32::try_from(layout.band()).unwrap();
        match layout.part_at(at) {
            Some(Part::Caption(_)) if menu => Hit::Client,
            Some(Part::Caption(CaptionButton::Minimize)) => Hit::Minimize,
            Some(Part::Caption(CaptionButton::Maximize)) => Hit::Maximize,
            Some(Part::Caption(CaptionButton::Close)) => Hit::Close,
            Some(Part::Empty) if at.y < band && at.x < corner => Hit::TopLeft,
            Some(Part::Empty) if at.y < band => Hit::Top,
            Some(Part::Empty) if !menu && layout.bar().contains_point(at) => Hit::Caption,
            _ => Hit::Client,
        }
    }

    #[test]
    fn windows_gets_for_each_point_what_the_layout_of_the_bar_says() {
        let group = |index, group| Item::Tab {
            index,
            group: Some(group),
        };
        let groups = [
            Item::Tab {
                index: 0,
                group: None,
            },
            Item::Label {
                group: 0,
                text: 0,
                collapsed: false,
            },
            group(1, 0),
            group(2, 0),
            Item::Label {
                group: 1,
                text: 63,
                collapsed: true,
            },
            group(4, 1),
            Item::Counter { group: 1, text: 14 },
        ];
        let mut scrolled = Layout::new(96, 1079, 8, 8);
        scrolled.scroll_by(50);
        let mut grouped = Layout::new(96, 1079, 0, 0);
        grouped.set_row(groups);
        let mut crowded = Layout::new(120, 1015, 0, 9);
        crowded.set_row(
            groups
                .into_iter()
                .chain((5..12).map(|index| Item::Tab { index, group: None })),
        );
        crowded.scroll_by(70);
        // In a column, with few tabs, and with more than it shows.
        let column = Column {
            width: 200,
            bottom: 300,
            folders: false,
        };
        let mut few = grouped.clone();
        few.set_column(Some(column));
        let mut many = crowded.clone();
        many.set_column(Some(column));
        assert!(!few.overflows() && many.overflows());
        for layout in [
            Layout::new(96, 1079, 3, 0),
            Layout::new(96, 1079, 3, 8),
            scrolled,
            grouped,
            crowded,
            few,
            many,
        ] {
            for menu in [false, true] {
                let bar = TitleBar::new(&layout, menu);
                let height = i32::try_from(layout.height()).unwrap();
                for y in -1..=height {
                    for x in -1..=1080 {
                        let at = Point::new(x, y);
                        assert_eq!(
                            bar.hit(at, 10),
                            expected(&layout, at, 10, menu),
                            "at {at:?}, with a menu: {menu}, in {layout:?}"
                        );
                    }
                }
            }
        }
    }
}
