//! The links of the output (OSC 8, subphase 8.5, ADR 0056), in the cells
//! of `alacritty_terminal`: the link of a cell, which Ctrl and a click open,
//! and the one that the pointer is on, which the screen shows underlined
//! whole, with all its cells, as Windows Terminal does.
//!
//! A link is the same in two cells if it has the same `id` and the same
//! URI: without an `id`, `alacritty_terminal` gives each one that starts a
//! new one, so two links to the same URI are not the same. As in VTE and
//! iTerm2, a URI longer than [`MAX_URI`] bytes makes no link, and an `id`
//! longer than [`MAX_ID`] bytes is left out, so the link has its own.

use alacritty_terminal::index::{Column, Point};
use alacritty_terminal::term::{self, cell::Hyperlink as CellLink};
use alacritty_terminal::vte::ansi::Hyperlink;

use super::Terminal;
use crate::geometry::GridPoint;

/// The longest URI of a link, in bytes, and the longest `id`: as in VTE
/// (`VTE_HYPERLINK_URI_LENGTH_MAX` and `VTE_HYPERLINK_ID_LENGTH_MAX`), and
/// the URI as in iTerm2.
pub const MAX_URI: usize = 2083;
pub const MAX_ID: usize = 250;

/// A link of the output, in the cells that the program wrote after OSC 8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link(CellLink);

impl Link {
    /// Where it goes, as the program wrote it.
    pub fn uri(&self) -> &str {
        self.0.uri()
    }
}

/// The link that OSC 8 gives, within the limits: none if its URI is longer
/// than [`MAX_URI`], which ends the one that there was, as an empty URI;
/// without its `id` if it is longer than [`MAX_ID`].
pub(super) fn within_limits(link: Option<Hyperlink>) -> Option<Hyperlink> {
    let mut link = link?;
    if link.uri.len() > MAX_URI {
        return None;
    }
    if link.id.as_ref().is_some_and(|id| id.len() > MAX_ID) {
        link.id = None;
    }
    Some(link)
}

impl Terminal {
    /// The link of the cell `point` of the view, if it has one.
    pub fn link_at(&self, point: GridPoint) -> Option<Link> {
        self.cell_link(point).map(Link)
    }

    /// The pointer is on the cell `point` of the view, or on none: the next
    /// copy of the screen underlines whole the link that is there then, if
    /// there is one. Returns whether that link is not the one that the
    /// screen underlines now, so a frame has to show it.
    pub fn hover(&mut self, point: Option<GridPoint>) -> bool {
        self.pointer = point;
        self.hovered_link() != self.shown_link
    }

    /// The link of the cell that the pointer is on, if there is one.
    pub(super) fn hovered_link(&self) -> Option<CellLink> {
        self.pointer.and_then(|point| self.cell_link(point))
    }

    /// The link of the cell `point` of the view, if it is inside the grid
    /// and has one.
    fn cell_link(&self, point: GridPoint) -> Option<CellLink> {
        if point.row >= self.size.rows || point.column >= self.size.columns {
            return None;
        }
        let grid = self.term.grid();
        let point = term::viewport_to_point(
            grid.display_offset(),
            Point::new(usize::from(point.row), Column(usize::from(point.column))),
        );
        grid[point].hyperlink()
    }
}
