//! Where a tooltip goes (subphase 8.3, ADR 0054): the box with the text of
//! a button of the bar, and its shortcut, that shows once the pointer stays
//! on the button. It goes below the bar, in the middle of the button, and
//! inside the window, with a gap from its sides; its text, of the font of
//! the bar, has 8 pixels on each side and 4 above and below it, inside its
//! border, and its corners are rounded to 4, as the ones of the tooltips of
//! WinUI 3.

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

    /// The whole tooltip, with its border.
    pub const fn tip(&self) -> Rect {
        self.tip
    }

    /// The room for its text, inside its border and its paddings: as high
    /// as a cell.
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
