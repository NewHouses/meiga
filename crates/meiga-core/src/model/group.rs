//! The groups of tabs, as in Chrome (ADR 0044): a name, a colour of the
//! palette and whether the group is collapsed. The window keeps which tabs
//! each group has ([`Window`](super::Window)).

use super::GroupId;

/// The colour of a group: the palette of Chrome without its grey, in the
/// order in which Chrome gives the colours to new groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupColor {
    Blue,
    Purple,
    Pink,
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
}

impl GroupColor {
    /// The palette, in the order in which new groups take its colours.
    pub const ALL: [Self; 8] = [
        Self::Blue,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Cyan,
    ];

    /// The colour of a new group, given the colours of the groups that are
    /// already there: the least used one and, among those, the first of the
    /// palette, as in Chrome. The ninth group takes blue again.
    pub fn next(used: impl IntoIterator<Item = Self>) -> Self {
        let mut uses = [0_usize; Self::ALL.len()];
        for color in used {
            uses[color as usize] += 1;
        }
        let fewest = uses.iter().copied().min().unwrap_or(0);
        Self::ALL
            .into_iter()
            .find(|color| uses[*color as usize] == fewest)
            .unwrap_or(Self::Blue)
    }

    /// The name of the colour, in English and in lowercase, such as `blue`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Cyan => "cyan",
        }
    }

    /// The colour with this name, as [`name`](Self::name) writes it, in any
    /// case.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|color| color.name().eq_ignore_ascii_case(name))
    }
}

/// A group of tabs: some tabs of a window, which always go together in the
/// tab bar, under a name and a colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub(super) id: GroupId,
    pub(super) name: String,
    pub(super) color: GroupColor,
    pub(super) collapsed: bool,
}

impl Group {
    /// A new group: without a name and not collapsed, as in Chrome.
    pub(super) fn new(color: GroupColor) -> Self {
        Self {
            id: GroupId::next(),
            name: String::new(),
            color,
            collapsed: false,
        }
    }

    pub const fn id(&self) -> GroupId {
        self.id
    }

    /// The name of the group. It may be empty: then the group shows only its
    /// colour, as in Chrome.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn color(&self) -> GroupColor {
        self.color
    }

    /// Whether the group is collapsed: the tab bar hides its tabs, all but
    /// the active tab ([`Window::is_in_bar`](super::Window::is_in_bar)).
    pub const fn is_collapsed(&self) -> bool {
        self.collapsed
    }
}

/// A group of a window made at once, as a restored session
/// ([`Window::restore`](super::Window::restore)): what the group is, without
/// an identifier, which the window gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoredGroup {
    /// Its name, which may be empty.
    pub name: String,
    pub color: GroupColor,
    pub collapsed: bool,
}
