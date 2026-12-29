//! Where a tooltip goes (subphase 8.3, ADR 0054): the box with the text of
//! a button of the bar, and its shortcut, that shows once the pointer stays
//! on the button. It goes below the bar, in the middle of the button, and
//! inside the window, with a gap from its sides; its text, of the font of
//! the bar, has 8 pixels on each side and 4 above and below it, inside its
//! border, and its corners are rounded to 4, as the ones of the tooltips of
//! WinUI 3. And, since subphase 8.5 (ADR 0056), the box of the link that the
//! pointer is on, of one line or more, next to the cell of the pointer and
//! inside the terminal ([`Layout::near`]).

use super::{coord, scale};
use crate::geometry::{Rect, Size};

/// The border, the radius of the corners, and the space between the border
/// and the text, on the sides of the text and above and below it.
const BORDER: u32 = 1;
const RADIUS: u32 = 4;
const PADDING_X: u32 = 8;
const PADDING_Y: u32 = 4;
/// The space between the bar and the tooltip, and the least one between the
/// tooltip and the sides of the window.
const GAP: u32 = 4;

/// The place of a tooltip, at the scale of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    tip: Rect,
    text: Rect,
    border: u32,
    radius: u32,
}

impl Layout {
    /// The tooltip of a text `columns` cells wide, in cells of `cell`
    /// pixels, at `dpi`, of `part`, a button of the bar `bar`: below the
    /// bar, in the middle of the button, and inside the bar, which is as
    /// wide as the window, as far as it can. In a window too narrow for it,
    /// it is as wide as the window lets it, and its text is cut.
    pub fn new(columns: usize, dpi: u32, cell: Size, part: Rect, bar: Rect) -> Self {
        let size = |pixels| scale(pixels, dpi);
        let (border, radius, gap) = (size(BORDER), size(RADIUS), size(GAP));
        let inset_x = border + size(PADDING_X);
        let inset_y = border + size(PADDING_Y);
        let text = u64::from(cell.width).saturating_mul(columns as u64);
        let width = text
            .saturating_add(2 * u64::from(inset_x))
            .min(bar.width().saturating_sub(2 * gap).into());
        let (width, height) = (
            coord(width),
            coord(u64::from(cell.height) + 2 * u64::from(inset_y)),
        );
        if width == 0 {
            return Self {
                tip: Rect::EMPTY,
                text: Rect::EMPTY,
                border,
                radius,
            };
        }
        let gap = coord(gap.into());
        let middle = (i64::from(part.left) + i64::from(part.right)) / 2;
        let left = i32::try_from(middle - i64::from(width) / 2).unwrap_or(i32::MAX);
        let left = left
            .min(bar.right.saturating_sub(gap).saturating_sub(width))
            .max(bar.left.saturating_add(gap));
        let top = bar.bottom.saturating_add(gap);
        let tip = Rect::new(
            left,
            top,
            left.saturating_add(width),
            top.saturating_add(height),
        );
        let (inset_x, inset_y) = (coord(inset_x.into()), coord(inset_y.into()));
        let text = Rect::new(
            tip.left + inset_x,
            tip.top + inset_y,
            tip.right - inset_x,
            tip.bottom - inset_y,
        );
        Self {
            tip,
            text: if text.is_empty() { Rect::EMPTY } else { text },
            border,
            radius,
        }
    }

    /// The tooltip of a text of `lines` lines, the longest one `columns`
    /// cells wide, in cells of `cell` pixels, at `dpi`, of the cell `at` of
    /// the terminal, inside `area` (subphase 8.5): below the cell, from its
    /// left, as Windows Terminal puts the one of a link; above it if there is
    /// no room below; and otherwise at the bottom of `area`, over the cell.
    /// It keeps the gap from the sides of `area`, as far as it can. In an
    /// area too small for it, it is as big as the area lets it, and its
    /// lines are cut, or left out from the last one.
    pub fn near(columns: usize, lines: usize, dpi: u32, cell: Size, at: Rect, area: Rect) -> Self {
        let size = |pixels| scale(pixels, dpi);
        let (border, radius, gap) = (size(BORDER), size(RADIUS), size(GAP));
        let inset_x = border + size(PADDING_X);
        let inset_y = border + size(PADDING_Y);
        let text_width = u64::from(cell.width).saturating_mul(columns as u64);
        let text_height = u64::from(cell.height).saturating_mul(lines as u64);
        let width = text_width
            .saturating_add(2 * u64::from(inset_x))
            .min(area.width().saturating_sub(2 * gap).into());
        let height = text_height
            .saturating_add(2 * u64::from(inset_y))
            .min(area.height().saturating_sub(2 * gap).into());
        let (width, height) = (coord(width), coord(height));
        if width == 0 || height == 0 || lines == 0 {
            return Self {
                tip: Rect::EMPTY,
                text: Rect::EMPTY,
                border,
                radius,
            };
        }
        let gap = coord(gap.into());
        let left = at
            .left
            .min(area.right.saturating_sub(gap).saturating_sub(width))
            .max(area.left.saturating_add(gap));
        let below = at.bottom.saturating_add(gap);
        let above = at.top.saturating_sub(gap).saturating_sub(height);
        let bottom = area.bottom.saturating_sub(gap);
        let top = if below.saturating_add(height) <= bottom {
            below
        } else if above >= area.top.saturating_add(gap) {
            above
        } else {
            bottom
                .saturating_sub(height)
                .max(area.top.saturating_add(gap))
        };
        let tip = Rect::new(
            left,
            top,
            left.saturating_add(width),
            top.saturating_add(height),
        );
        let (inset_x, inset_y) = (coord(inset_x.into()), coord(inset_y.into()));
        let text = Rect::new(
            tip.left + inset_x,
            tip.top + inset_y,
            tip.right - inset_x,
            tip.bottom - inset_y,
        );
        Self {
            tip,
            text: if text.is_empty() { Rect::EMPTY } else { text },
            border,
            radius,
        }
    }

    /// The most columns of text that the tooltip of a cell of `area` fits,
    /// in cells of `cell` pixels, at `dpi`: [`Layout::near`] cuts the lines
    /// that are longer. The tooltip of a link cuts the host where it goes
    /// to them from its start, so that its end shows.
    pub fn columns_near(dpi: u32, cell: Size, area: Rect) -> usize {
        let size = |pixels| scale(pixels, dpi);
        let inset_x = size(BORDER) + size(PADDING_X);
        let room = area
            .width()
            .saturating_sub(2 * size(GAP))
            .saturating_sub(2 * inset_x);
        (room / cell.width.max(1)) as usize
    }

    /// The whole tooltip, with its border.
    pub const fn tip(&self) -> Rect {
        self.tip
    }

    /// The room for its text, inside its border and its paddings: as high
    /// as a cell, or as its lines.
    pub const fn text(&self) -> Rect {
        self.text
    }

    /// How thick its border is.
    pub const fn border(&self) -> u32 {
        self.border
    }

    /// The radius of its corners.
    pub const fn radius(&self) -> u32 {
        self.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bar of 1000 x 40 pixels, and cells of 7 x 16, at 100 %.
    const BAR: Rect = Rect::new(0, 0, 1000, 40);
    const CELL: Size = Size::new(7, 16);

    #[test]
    fn it_goes_below_the_bar_in_the_middle_of_its_button() {
        // "New tab (Ctrl+Shift+T)": 22 cells of 7, 8 and 1 on each side;
        // a cell high, 4 and 1 above and below it.
        let layout = Layout::new(22, 96, CELL, Rect::new(400, 6, 440, 40), BAR);
        assert_eq!(layout.tip(), Rect::new(334, 44, 506, 70));
        assert_eq!(layout.text(), Rect::new(343, 49, 497, 65));
        assert_eq!((layout.border(), layout.radius()), (1, 4));
    }

    #[test]
    fn it_stays_inside_the_window() {
        // The button of the explorer, on the left, and the close button of
        // the window, on the right: 4 pixels from the sides.
        let left = Layout::new(22, 96, CELL, Rect::new(4, 6, 40, 40), BAR);
        assert_eq!(left.tip(), Rect::new(4, 44, 176, 70));
        let close = Layout::new(5, 96, CELL, Rect::new(954, 0, 1000, 40), BAR);
        assert_eq!(close.tip(), Rect::new(943, 44, 996, 70));
        // In a window narrower than it, as wide as the window lets it, and
        // its text cut.
        let narrow = Layout::new(
            22,
            96,
            CELL,
            Rect::new(40, 6, 80, 40),
            Rect::new(0, 0, 100, 40),
        );
        assert_eq!(narrow.tip(), Rect::new(4, 44, 96, 70));
        assert_eq!(narrow.text(), Rect::new(13, 49, 87, 65));
        // And without room, nothing.
        let none = Layout::new(22, 96, CELL, Rect::new(0, 6, 8, 40), Rect::new(0, 0, 8, 40));
        assert_eq!((none.tip(), none.text()), (Rect::EMPTY, Rect::EMPTY));
        let thin = Layout::new(
            22,
            96,
            CELL,
            Rect::new(0, 6, 20, 40),
            Rect::new(0, 0, 20, 40),
        );
        assert_eq!(thin.tip(), Rect::new(4, 44, 16, 70));
        assert_eq!(thin.text(), Rect::EMPTY);
    }

    #[test]
    fn the_one_of_a_cell_goes_below_it_from_its_left() {
        // The terminal below a bar of 40 pixels; two lines of 20 cells: 140
        // pixels and 9 on each side, and 32 and 5 above and below.
        let area = Rect::new(0, 40, 1000, 640);
        let layout = Layout::near(20, 2, 96, CELL, Rect::new(70, 100, 77, 116), area);
        assert_eq!(layout.tip(), Rect::new(70, 120, 228, 162));
        assert_eq!(layout.text(), Rect::new(79, 125, 219, 157));
        assert_eq!((layout.border(), layout.radius()), (1, 4));
        // On the right, as far as the gap from the side lets it.
        let right = Layout::near(20, 2, 96, CELL, Rect::new(980, 100, 987, 116), area);
        assert_eq!(right.tip(), Rect::new(838, 120, 996, 162));
        // On the left, too.
        let left = Layout::near(20, 2, 96, CELL, Rect::new(0, 100, 7, 116), area);
        assert_eq!(left.tip().left, 4);
        // Without room below, above it.
        let low = Layout::near(20, 2, 96, CELL, Rect::new(70, 610, 77, 626), area);
        assert_eq!(low.tip(), Rect::new(70, 564, 228, 606));
        // Without room above either, at the bottom of the area.
        let short = Rect::new(0, 40, 1000, 100);
        let over = Layout::near(20, 2, 96, CELL, Rect::new(70, 60, 77, 76), short);
        assert_eq!(over.tip(), Rect::new(70, 54, 228, 96));
    }

    #[test]
    fn the_one_of_a_cell_is_as_big_as_the_area_lets_it() {
        // Narrower than its text: as wide as the area, without the gaps.
        let narrow = Rect::new(0, 40, 100, 640);
        let layout = Layout::near(20, 2, 96, CELL, Rect::new(10, 100, 17, 116), narrow);
        assert_eq!(layout.tip(), Rect::new(4, 120, 96, 162));
        assert_eq!(layout.text(), Rect::new(13, 125, 87, 157));
        // Lower than its lines: as high as the area, and its text too.
        let low = Rect::new(0, 40, 1000, 80);
        let layout = Layout::near(20, 3, 96, CELL, Rect::new(10, 50, 17, 66), low);
        assert_eq!(layout.tip(), Rect::new(10, 44, 168, 76));
        assert_eq!(layout.text(), Rect::new(19, 49, 159, 71));
        // Without lines, or without room, nothing.
        for (lines, area) in [
            (0, Rect::new(0, 40, 1000, 640)),
            (2, Rect::new(0, 40, 8, 640)),
        ] {
            let none = Layout::near(20, lines, 96, CELL, Rect::new(0, 50, 7, 66), area);
            assert_eq!((none.tip(), none.text()), (Rect::EMPTY, Rect::EMPTY));
        }
    }

    #[test]
    fn the_columns_near_a_cell_are_the_ones_that_its_tooltip_fits() {
        // 100 pixels, without the gaps of 4 and the insets of 9: 74, 10
        // cells of 7.
        let area = Rect::new(0, 40, 100, 640);
        assert_eq!(Layout::columns_near(96, CELL, area), 10);
        let at = Rect::new(10, 100, 17, 116);
        for (dpi, cell) in [(96, CELL), (144, Size::new(11, 25))] {
            for width in [100, 333, 1000] {
                let area = Rect::new(0, 40, width, 640);
                let columns = Layout::columns_near(dpi, cell, area);
                let fits = Layout::near(columns, 1, dpi, cell, at, area);
                assert!(fits.text().width() >= columns as u32 * cell.width);
                let cut = Layout::near(columns + 1, 1, dpi, cell, at, area);
                assert!(cut.text().width() < (columns as u32 + 1) * cell.width);
            }
        }
        // Without room, none.
        assert_eq!(Layout::columns_near(96, CELL, Rect::new(0, 40, 20, 640)), 0);
    }

    #[test]
    fn its_sizes_follow_the_scale() {
        // At 150 %: a border of 2, paddings of 12 and 6, a gap of 6, corners
        // of 6, and cells of 11 x 25.
        let bar = Rect::new(0, 0, 1500, 60);
        let layout = Layout::new(22, 144, Size::new(11, 25), Rect::new(600, 9, 660, 60), bar);
        let tip = layout.tip();
        assert_eq!((tip.width(), tip.height()), (22 * 11 + 28, 25 + 16));
        assert_eq!(tip.top, 66);
        assert_eq!(layout.text().left - tip.left, 14);
        assert_eq!((layout.border(), layout.radius()), (2, 6));
    }
}
