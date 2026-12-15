//! A window, its tabs and the groups of its tabs.

use std::ops::Range;

use super::{Error, Group, GroupColor, GroupId, RestoredGroup, TabId, WindowId};

/// A tab of a window: its identifier, its group, if it is in one, and the
/// content that the program keeps for it.
#[derive(Debug)]
pub struct Tab<T> {
    id: TabId,
    group: Option<GroupId>,
    content: T,
}

impl<T> Tab<T> {
    fn new(content: T) -> Self {
        Self {
            id: TabId::next(),
            group: None,
            content,
        }
    }

    /// A tab whose content is made knowing its identifier.
    fn try_with<E>(content: impl FnOnce(TabId) -> Result<T, E>) -> Result<Self, E> {
        let id = TabId::next();
        Ok(Self {
            id,
            group: None,
            content: content(id)?,
        })
    }

    pub const fn id(&self) -> TabId {
        self.id
    }

    /// The group of the tab, if it is in one.
    pub const fn group(&self) -> Option<GroupId> {
        self.group
    }

    pub const fn content(&self) -> &T {
        &self.content
    }
}

/// The active tab changed: `from` stopped being active, and `to` is active
/// now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switch {
    pub from: TabId,
    pub to: TabId,
}

/// What closing a tab did. It has to be looked at: it may bring the content
/// of the tab, such as its session, and the tab that is active now.
#[derive(Debug, PartialEq, Eq)]
#[must_use = "the program has to close the content of the tab and show the tab that is active now"]
pub enum Close<T> {
    /// The tab left the window, and this is its content. If it was the active
    /// tab, `activated` is the tab that took its place.
    Removed {
        content: T,
        activated: Option<TabId>,
    },
    /// It is the only tab of the window: it stays, and the window has to close
    /// with it.
    LastTab,
}

/// What closing several tabs at once did, as [`Close::Removed`] for one. It
/// has to be looked at, for the same reasons.
#[derive(Debug, PartialEq, Eq)]
#[must_use = "the program has to close the contents of the tabs and show the tab that is active now"]
pub struct Closed<T> {
    /// The contents of the tabs that left the window, in the order of the
    /// tab bar.
    pub contents: Vec<T>,
    /// If the active tab was one of them, the tab that is active now.
    pub activated: Option<TabId>,
}

/// What closing a group did. It has to be looked at, as [`Close`].
#[derive(Debug, PartialEq, Eq)]
#[must_use = "the program has to close the contents of the tabs and show the tab that is active now"]
pub enum GroupClose<T> {
    /// The tabs of the group left the window, and the group with them.
    Removed(Closed<T>),
    /// The group has all the tabs of the window: they all stay, as the only
    /// tab does with [`Close::LastTab`], and the program decides what to do.
    AllTabs,
}

/// A window: its tabs, in the order of the tab bar, of which one is active,
/// and the groups of its tabs.
///
/// It always has at least one tab, and the active tab is always one of them.
/// The tabs of a group always go together, every group has at least one tab,
/// and the bar always shows the active tab. No method can break this: they
/// refuse what would break it with an [`Error`], which leaves the window as
/// it was.
#[derive(Debug)]
pub struct Window<T> {
    id: WindowId,
    /// Never empty. The tabs of each group go together.
    tabs: Vec<Tab<T>>,
    /// The position of the active tab in `tabs`.
    active: usize,
    /// The groups of the tabs, in the order of the tab bar. None of them
    /// without tabs.
    groups: Vec<Group>,
}

impl<T> Window<T> {
    /// A window with a single tab, which is the active one.
    pub fn new(content: T) -> Self {
        Self::with_tab(Tab::new(content))
    }

    /// A window with a single tab, whose content is made knowing the
    /// identifier of the tab: from subphase 2.2, its session, so that its
    /// reader thread sends the identifier with its wake-ups. If making the
    /// content fails, there is no window, and the error comes back.
    pub fn try_new_with<E>(content: impl FnOnce(TabId) -> Result<T, E>) -> Result<Self, E> {
        Ok(Self::with_tab(Tab::try_with(content)?))
    }

    fn with_tab(tab: Tab<T>) -> Self {
        Self {
            id: WindowId::next(),
            tabs: vec![tab],
            active: 0,
            groups: Vec::new(),
        }
    }

    /// A window made at once of `tabs`, in the order of the tab bar, each one
    /// with its content and its group, from 0, in `groups`; of `groups`, in
    /// the order of their first tabs; and with the tab at `active`, from 0,
    /// as the active one: a restored session (subphase 7.2). Its tabs and its
    /// groups get new identifiers (ADR 0018). A collapsed group can have the
    /// active tab, which the bar shows next to it.
    ///
    /// It refuses what would break the rules of a window, and then nothing is
    /// made: no tabs, or an `active` past the last one, as
    /// [`Error::OutOfRange`]; a tab whose group is not in `groups`, apart from
    /// the other tabs of its group, or before the first tab of a group that
    /// goes before it, as [`Error::WrongGroup`]; and a group without tabs, as
    /// [`Error::GroupWithoutTabs`].
    pub fn restore(
        tabs: Vec<(T, Option<usize>)>,
        groups: Vec<RestoredGroup>,
        active: usize,
    ) -> Result<Self, Error> {
        let count = tabs.len();
        if active >= count {
            return Err(Error::OutOfRange {
                index: active,
                count,
            });
        }
        // The group of each tab: the one of the tab before it, or the next
        // one, which starts there.
        let mut next = 0;
        let mut previous = None;
        for (index, (_, group)) in tabs.iter().enumerate() {
            match *group {
                None => {}
                Some(group) if previous == Some(group) => {}
                Some(group) if group == next && group < groups.len() => next += 1,
                Some(_) => return Err(Error::WrongGroup { index }),
            }
            previous = *group;
        }
        if next < groups.len() {
            return Err(Error::GroupWithoutTabs { group: next });
        }
        let groups: Vec<Group> = groups
            .into_iter()
            .map(|group| Group {
                id: GroupId::next(),
                name: group.name,
                color: group.color,
                collapsed: group.collapsed,
            })
            .collect();
        let tabs = tabs
            .into_iter()
            .map(|(content, group)| Tab {
                id: TabId::next(),
                group: group.map(|group| groups[group].id),
                content,
            })
            .collect();
        Ok(Self {
            id: WindowId::next(),
            tabs,
            active,
            groups,
        })
    }

    pub const fn id(&self) -> WindowId {
        self.id
    }

    /// The tabs, in the order of the tab bar.
    pub fn tabs(&self) -> &[Tab<T>] {
        &self.tabs
    }

    /// How many tabs the window has: at least one.
    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    /// The position of a tab in the tab bar, counted from 0.
    pub fn index_of(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    /// The content of a tab.
    pub fn get(&self, id: TabId) -> Option<&T> {
        self.tabs
            .iter()
            .find(|tab| tab.id == id)
            .map(|tab| &tab.content)
    }

    /// The content of a tab, to change it.
    pub fn get_mut(&mut self, id: TabId) -> Option<&mut T> {
        self.tabs
            .iter_mut()
            .find(|tab| tab.id == id)
            .map(|tab| &mut tab.content)
    }

    /// The contents of all the tabs, with their identifiers, in the order
    /// of the tab bar, to change them: for example, from subphase 2.2, the
    /// ones of the tabs that are not shown. The tabs themselves do not
    /// change.
    pub fn contents_mut(&mut self) -> impl Iterator<Item = (TabId, &mut T)> {
        self.tabs.iter_mut().map(|tab| (tab.id, &mut tab.content))
    }

    /// The active tab: the one that the tab bar marks.
    pub fn active(&self) -> &Tab<T> {
        &self.tabs[self.active]
    }

    /// The position of the active tab, counted from 0.
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// The focused tab: the one that receives the keyboard. For now it is
    /// always the active tab; with the split view (F1), it will be one of the
    /// visible tabs.
    pub fn focused(&self) -> &Tab<T> {
        self.active()
    }

    /// The content of the focused tab, to give it the keyboard.
    pub fn focused_mut(&mut self) -> &mut T {
        &mut self.tabs[self.active].content
    }

    /// Whether a tab is on the screen. For now, only the active tab is: the
    /// others only process the output of their programs (ADR 0005).
    pub fn is_visible(&self, id: TabId) -> bool {
        self.active().id == id
    }

    /// Whether the tab bar shows a tab. It shows all the tabs but those of a
    /// collapsed group, other than the active tab, which it shows next to its
    /// group, as Firefox does (ADR 0044). A tab that is not in the window is
    /// not in its bar.
    pub fn is_in_bar(&self, id: TabId) -> bool {
        self.index_of(id)
            .is_some_and(|index| self.is_in_bar_at(index))
    }

    /// The tabs that the tab bar shows ([`is_in_bar`](Self::is_in_bar)), in
    /// its order: Ctrl+1…8 and Ctrl+9 count them, as Firefox and Chrome do
    /// (ADR 0045).
    pub fn tabs_in_bar(&self) -> impl Iterator<Item = &Tab<T>> {
        self.tabs
            .iter()
            .enumerate()
            .filter(|(index, _)| self.is_in_bar_at(*index))
            .map(|(_, tab)| tab)
    }

    /// The groups, in the order of the tab bar.
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// A group of the window.
    pub fn group(&self, id: GroupId) -> Option<&Group> {
        self.groups.iter().find(|group| group.id == id)
    }

    /// The positions of the tabs of a group, which go together, counted from
    /// 0.
    pub fn group_range(&self, id: GroupId) -> Option<Range<usize>> {
        let start = self.tabs.iter().position(|tab| tab.group == Some(id))?;
        let length = self.tabs[start..]
            .iter()
            .take_while(|tab| tab.group == Some(id))
            .count();
        Some(start..start + length)
    }

    /// Opens a tab at the end of the tab bar, outside the groups, as Chrome
    /// does with Ctrl+T, and answers its identifier. It does not activate it:
    /// the program activates the tab of the button + afterwards, but not the
    /// ones of `--group`, after the first tab, which stays the active one; a
    /// restored session is made at once, with its active tab
    /// ([`restore`](Self::restore), subphase 7.2).
    pub fn open(&mut self, content: T) -> TabId {
        self.push(Tab::new(content))
    }

    /// Opens a tab at the end of the tab bar, as [`open`](Self::open), with
    /// a content made knowing the identifier of the tab, as
    /// [`try_new_with`](Self::try_new_with). If making the content fails, the
    /// window does not change, and the error comes back.
    pub fn try_open_with<E>(
        &mut self,
        content: impl FnOnce(TabId) -> Result<T, E>,
    ) -> Result<TabId, E> {
        Ok(self.push(Tab::try_with(content)?))
    }

    fn push(&mut self, tab: Tab<T>) -> TabId {
        let id = tab.id;
        self.tabs.push(tab);
        id
    }

    /// Opens a tab right after the tab `after`, and in its group, if it is in
    /// one, as Chrome does with a duplicated tab or with a tab opened from a
    /// link (ADR 0044), and answers its identifier. It does not activate it.
    /// If the group is collapsed, it expands, so that the bar shows the new
    /// tab, as Firefox does.
    pub fn open_after(&mut self, after: TabId, content: T) -> Result<TabId, Error> {
        let index = self.find(after)?;
        Ok(self.insert_after(index, Tab::new(content)))
    }

    /// Opens a tab right after the tab `after`, as
    /// [`open_after`](Self::open_after), with a content made knowing the
    /// identifier of the tab, as [`try_new_with`](Self::try_new_with). If
    /// the window has no tab `after`, the content is not made, and the error
    /// of the window comes back; if making the content fails, the window does
    /// not change, and its error comes back, inside.
    pub fn try_open_after_with<E>(
        &mut self,
        after: TabId,
        content: impl FnOnce(TabId) -> Result<T, E>,
    ) -> Result<Result<TabId, E>, Error> {
        let index = self.find(after)?;
        Ok(Tab::try_with(content).map(|tab| self.insert_after(index, tab)))
    }

    fn insert_after(&mut self, index: usize, mut tab: Tab<T>) -> TabId {
        tab.group = self.tabs[index].group;
        if let Some(group) = tab.group
            && let Ok(group) = self.group_mut(group)
        {
            group.collapsed = false;
        }
        let id = tab.id;
        self.tabs.insert(index + 1, tab);
        if self.active > index {
            self.active += 1;
        }
        id
    }

    /// Closes a tab, and answers its content. If it was the active tab, the
    /// tab that takes its place is, as in Chrome, another tab of its group,
    /// the one on its right or else the one on its left; without one, the
    /// nearest tab that the bar shows, on its right and then on its left;
    /// and if the bar shows no other tab, the one on its right or, if it was
    /// the last one, the one on its left. Without groups, that is the one on
    /// its right or, if it was the last one, the one on its left.
    ///
    /// The window never stays without tabs: its only tab stays where it is,
    /// and the answer is [`Close::LastTab`], so that the window closes. A
    /// group whose last tab closes goes with it.
    pub fn close(&mut self, id: TabId) -> Result<Close<T>, Error> {
        let index = self.find(id)?;
        if self.tabs.len() == 1 {
            return Ok(Close::LastTab);
        }
        let next = (index == self.active).then(|| self.successor(index..index + 1));
        let tab = self.tabs.remove(index);
        let activated = match next {
            Some(next) => {
                self.active = after_closing(next, index..index + 1);
                Some(self.tabs[self.active].id)
            }
            None => {
                if index < self.active {
                    self.active -= 1;
                }
                None
            }
        };
        if tab.group.is_some() {
            self.tidy_groups();
        }
        Ok(Close::Removed {
            content: tab.content,
            activated,
        })
    }

    /// Closes all the tabs but `keep`, as "Close other tabs" in Chrome and in
    /// Windows Terminal, and answers their contents. `keep` is the active tab
    /// then: if it was not, it is the one that `activated` gives. Only its
    /// group, if it has one, stays.
    pub fn close_others(&mut self, keep: TabId) -> Result<Closed<T>, Error> {
        let index = self.find(keep)?;
        let activated = (index != self.active).then_some(keep);
        // The tab is taken out, and put back in the same memory.
        let kept = self.tabs.remove(index);
        let contents = self.tabs.drain(..).map(|tab| tab.content).collect();
        self.tabs.push(kept);
        self.active = 0;
        self.tidy_groups();
        Ok(Closed {
            contents,
            activated,
        })
    }

    /// Closes the tabs on the right of `id`, as "Close tabs to the right" in
    /// Chrome and in Windows Terminal, and answers their contents. If the
    /// active tab was one of them, `id` is the active one now: the nearest
    /// tab that stays. The groups that keep no tab go with them.
    pub fn close_to_the_right(&mut self, id: TabId) -> Result<Closed<T>, Error> {
        let index = self.find(id)?;
        let contents = self
            .tabs
            .drain(index + 1..)
            .map(|tab| tab.content)
            .collect();
        let activated = (self.active > index).then(|| {
            self.active = index;
            id
        });
        self.tidy_groups();
        Ok(Closed {
            contents,
            activated,
        })
    }

    /// Moves a tab to the position `to` of the tab bar, counted from 0. The
    /// tabs between its old and its new position move one place to fill the
    /// gap, and the active tab stays the same tab.
    ///
    /// Its group changes as in Chrome, so that the tabs of each group stay
    /// together: between two tabs of a group, it goes into that group; out of
    /// its group, it leaves it, unless it is its only tab, and then the group
    /// moves with it.
    pub fn move_tab(&mut self, id: TabId, to: usize) -> Result<(), Error> {
        let from = self.find(id)?;
        let count = self.tabs.len();
        if to >= count {
            return Err(Error::OutOfRange { index: to, count });
        }
        let group = self.group_after_move(from, to);
        self.place(from, to, group);
        Ok(())
    }

    /// Moves a tab to the position `to` of the tab bar, counted from 0, and
    /// puts it in `group`, or in none, as Chrome does with a tab that the
    /// pointer drags (`MoveSelectedTabsTo`): the bar chooses its group from
    /// where the tab leans (subphase 6.5). The tabs between its old and its
    /// new position move one place to fill the gap, and the active tab stays
    /// the same tab.
    ///
    /// The tabs of each group stay together: between two tabs of a group,
    /// the tab can only go into that group; and it goes into a group only
    /// next to another tab of it, unless it is its only tab, which takes its
    /// group where it goes.
    pub fn move_tab_into(
        &mut self,
        id: TabId,
        to: usize,
        group: Option<GroupId>,
    ) -> Result<(), Error> {
        let from = self.find(id)?;
        let count = self.tabs.len();
        if to >= count {
            return Err(Error::OutOfRange { index: to, count });
        }
        if let Some(group) = group {
            self.group(group).ok_or(Error::NoSuchGroup(group))?;
        }
        let (left, right) = self.neighbours(from, to);
        if let Some(other) = left
            && left == right
            && group != left
        {
            return Err(Error::SplitsGroup {
                index: to,
                group: other,
            });
        }
        if let Some(wanted) = group
            && left != group
            && right != group
            && !(self.tabs[from].group == group && self.group_range_at(from, wanted).len() == 1)
        {
            return Err(Error::ApartFromGroup {
                index: to,
                group: wanted,
            });
        }
        self.place(from, to, group);
        Ok(())
    }

    /// Activates a tab, and answers the change, or `None` if it was already
    /// the active tab. A tab of a collapsed group leaves its group collapsed:
    /// the bar shows it next to its group, as Firefox does (ADR 0044).
    pub fn activate(&mut self, id: TabId) -> Result<Option<Switch>, Error> {
        let index = self.find(id)?;
        Ok(self.activate_at(index))
    }

    /// Activates the tab on the right of the active one or, from the last
    /// one, the first, as Ctrl+Tab does in Chrome, without stopping at the
    /// tabs that the bar hides. With a single tab, or if the bar hides all the
    /// others, nothing changes.
    #[must_use = "the program has to show the tab that is active now"]
    pub fn activate_next(&mut self) -> Option<Switch> {
        let count = self.tabs.len();
        let next = (1..count)
            .map(|step| (self.active + step) % count)
            .find(|index| self.is_in_bar_at(*index))?;
        self.activate_at(next)
    }

    /// Activates the tab on the left of the active one or, from the first
    /// one, the last, without stopping at the tabs that the bar hides.
    #[must_use = "the program has to show the tab that is active now"]
    pub fn activate_previous(&mut self) -> Option<Switch> {
        let count = self.tabs.len();
        let previous = (1..count)
            .map(|step| (self.active + count - step) % count)
            .find(|index| self.is_in_bar_at(*index))?;
        self.activate_at(previous)
    }

    fn activate_at(&mut self, index: usize) -> Option<Switch> {
        if index == self.active {
            return None;
        }
        let from = self.tabs[self.active].id;
        self.active = index;
        Some(Switch {
            from,
            to: self.tabs[index].id,
        })
    }

    /// Puts a tab in a new group, and answers it, as "Add tab to new group"
    /// in Chrome: without a name, not collapsed, and with the colour that the
    /// groups use least ([`GroupColor::next`]), counting the one that the tab
    /// may leave. If the tab was in a group with more tabs, it leaves it, and
    /// the new group goes right after it; if it was its only tab, the new
    /// group takes its place.
    pub fn new_group(&mut self, id: TabId) -> Result<GroupId, Error> {
        let index = self.find(id)?;
        let to = match self.tabs[index].group {
            Some(old) => self.group_range_at(index, old).end - 1,
            None => index,
        };
        let group = Group::new(GroupColor::next(
            self.groups.iter().map(|group| group.color),
        ));
        let group_id = group.id;
        self.groups.push(group);
        self.place(index, to, Some(group_id));
        Ok(group_id)
    }

    /// Puts a tab in a group, as "Add tab to group" in Chrome: a tab on the
    /// left of the group goes to its start, and one on its right, to its end.
    /// A tab of the group stays as it is.
    pub fn add_to_group(&mut self, id: TabId, group: GroupId) -> Result<(), Error> {
        let index = self.find(id)?;
        let range = self.group_range(group).ok_or(Error::NoSuchGroup(group))?;
        if range.contains(&index) {
            return Ok(());
        }
        let to = if index < range.start {
            range.start - 1
        } else {
            range.end
        };
        self.place(index, to, Some(group));
        Ok(())
    }

    /// Takes a tab out of its group, as "Remove from group" in Chrome: the
    /// tab goes to the nearest side of the group, before it if it was in its
    /// first half, and after it if not. A tab without a group stays as it
    /// is.
    pub fn remove_from_group(&mut self, id: TabId) -> Result<(), Error> {
        let index = self.find(id)?;
        let Some(group) = self.tabs[index].group else {
            return Ok(());
        };
        let range = self.group_range_at(index, group);
        let to = if index - range.start < range.len() / 2 {
            range.start
        } else {
            range.end - 1
        };
        self.place(index, to, None);
        Ok(())
    }

    /// Takes all the tabs of a group out of it, where they are, and the
    /// group goes, as "Ungroup" in Chrome.
    pub fn ungroup(&mut self, group: GroupId) -> Result<(), Error> {
        let at = self
            .groups
            .iter()
            .position(|other| other.id == group)
            .ok_or(Error::NoSuchGroup(group))?;
        self.groups.remove(at);
        for tab in &mut self.tabs {
            if tab.group == Some(group) {
                tab.group = None;
            }
        }
        Ok(())
    }

    /// Closes the tabs of a group, and the group with them, as "Close group"
    /// in Chrome, and answers their contents. If the active tab was one of
    /// them, the tab that takes its place is the nearest tab that the bar
    /// shows, on the right of the group and then on its left, or, if the bar
    /// shows no other tab, the one on its right or, at the end, the one on
    /// its left.
    ///
    /// The window never stays without tabs: if the group has all of them,
    /// they all stay, and the answer is [`GroupClose::AllTabs`].
    pub fn close_group(&mut self, group: GroupId) -> Result<GroupClose<T>, Error> {
        let range = self.group_range(group).ok_or(Error::NoSuchGroup(group))?;
        if range.len() == self.tabs.len() {
            return Ok(GroupClose::AllTabs);
        }
        let next = range
            .contains(&self.active)
            .then(|| self.successor(range.clone()));
        let contents = self
            .tabs
            .drain(range.clone())
            .map(|tab| tab.content)
            .collect();
        let activated = match next {
            Some(next) => {
                self.active = after_closing(next, range);
                Some(self.tabs[self.active].id)
            }
            None => {
                self.active = after_closing(self.active, range);
                None
            }
        };
        self.tidy_groups();
        Ok(GroupClose::Removed(Closed {
            contents,
            activated,
        }))
    }

    /// Gives a group a name. An empty one leaves it without a name.
    pub fn rename_group(&mut self, group: GroupId, name: impl Into<String>) -> Result<(), Error> {
        self.group_mut(group)?.name = name.into();
        Ok(())
    }

    /// Gives a group a colour.
    pub fn recolor_group(&mut self, group: GroupId, color: GroupColor) -> Result<(), Error> {
        self.group_mut(group)?.color = color;
        Ok(())
    }

    /// Collapses a group: the bar hides its tabs, all but the active tab,
    /// which it shows next to the group, as Firefox does. The active tab does
    /// not change. The group stays collapsed until it expands, or until a new
    /// tab opens in it ([`open_after`](Self::open_after)).
    pub fn collapse_group(&mut self, group: GroupId) -> Result<(), Error> {
        self.group_mut(group)?.collapsed = true;
        Ok(())
    }

    /// Expands a group: the bar shows all its tabs again.
    pub fn expand_group(&mut self, group: GroupId) -> Result<(), Error> {
        self.group_mut(group)?.collapsed = false;
        Ok(())
    }

    /// Moves all the tabs of a group so that the first one is at the
    /// position `to` of the tab bar, counted from 0, as Chrome does when a
    /// group is dragged. The other tabs move to fill the gap, and the active
    /// tab stays the same tab.
    ///
    /// A group of `n` tabs can start from 0 to the number of tabs less `n`,
    /// and never inside another group: what would split one is refused.
    pub fn move_group(&mut self, group: GroupId, to: usize) -> Result<(), Error> {
        let range = self.group_range(group).ok_or(Error::NoSuchGroup(group))?;
        let length = range.len();
        let last = self.tabs.len() - length;
        if to > last {
            return Err(Error::GroupOutOfRange { index: to, last });
        }
        if to == range.start {
            return Ok(());
        }
        // The tabs that stay, as if the group were out of the bar, on each
        // side of its new place.
        let outside = |place: usize| {
            if place < range.start {
                place
            } else {
                place + length
            }
        };
        let before = to
            .checked_sub(1)
            .and_then(|place| self.tabs[outside(place)].group);
        let after = (to < last)
            .then(|| outside(to))
            .and_then(|index| self.tabs[index].group);
        if let Some(other) = before
            && before == after
        {
            return Err(Error::SplitsGroup {
                index: to,
                group: other,
            });
        }
        if to < range.start {
            self.tabs[to..range.end].rotate_right(length);
        } else {
            self.tabs[range.start..to + length].rotate_left(length);
        }
        self.active = moved_block(self.active, range.start, length, to);
        self.tidy_groups();
        Ok(())
    }

    fn find(&self, id: TabId) -> Result<usize, Error> {
        self.index_of(id).ok_or(Error::NoSuchTab(id))
    }

    fn group_mut(&mut self, id: GroupId) -> Result<&mut Group, Error> {
        self.groups
            .iter_mut()
            .find(|group| group.id == id)
            .ok_or(Error::NoSuchGroup(id))
    }

    /// The positions of the tabs of `group`, which has the tab at `index`.
    fn group_range_at(&self, index: usize, group: GroupId) -> Range<usize> {
        let start = self.tabs[..index]
            .iter()
            .rposition(|tab| tab.group != Some(group))
            .map_or(0, |before| before + 1);
        let end = self.tabs[index..]
            .iter()
            .position(|tab| tab.group != Some(group))
            .map_or(self.tabs.len(), |after| index + after);
        start..end
    }

    /// Whether the tab at `index` is in a collapsed group.
    fn is_collapsed_at(&self, index: usize) -> bool {
        self.tabs[index]
            .group
            .and_then(|group| self.group(group))
            .is_some_and(Group::is_collapsed)
    }

    /// Whether the bar shows the tab at `index`: it is the active tab, or it
    /// is not in a collapsed group.
    fn is_in_bar_at(&self, index: usize) -> bool {
        index == self.active || !self.is_collapsed_at(index)
    }

    /// The group of the tab at `from` when it moves to `to`, as in Chrome
    /// (`TabStripModel::GetGroupToAssign`): between two tabs of a group, that
    /// group; out of its group, none, unless it is its only tab, which keeps
    /// it.
    fn group_after_move(&self, from: usize, to: usize) -> Option<GroupId> {
        let own = self.tabs[from].group;
        if to == from {
            return own;
        }
        let (left, right) = self.neighbours(from, to);
        if own == left || own == right {
            own
        } else if left.is_some() && left == right {
            left
        } else if own.is_some_and(|group| self.group_range_at(from, group).len() > 1) {
            None
        } else {
            own
        }
    }

    /// The groups of the tabs on the left and on the right of the position
    /// `to` once the tab at `from` moves there, if there are tabs there, and
    /// they are in groups.
    fn neighbours(&self, from: usize, to: usize) -> (Option<GroupId>, Option<GroupId>) {
        let group_at = |index: usize| self.tabs.get(index).and_then(|tab| tab.group);
        // The tabs after `from` go a place to the left without it.
        let at = |place: usize| group_at(if place < from { place } else { place + 1 });
        (to.checked_sub(1).and_then(at), at(to))
    }

    /// Moves the tab at `from` to the position `to`, and puts it in `group`.
    /// The tabs between move one place to fill the gap, the active tab stays
    /// the same tab, and a group that keeps no tab goes.
    fn place(&mut self, from: usize, to: usize, group: Option<GroupId>) {
        if from < to {
            self.tabs[from..=to].rotate_left(1);
        } else {
            self.tabs[to..=from].rotate_right(1);
        }
        self.tabs[to].group = group;
        self.active = moved(self.active, from, to);
        self.tidy_groups();
    }

    /// The position of the tab that takes the place of the active tab when
    /// the tabs of `block`, which has it, close, as in Chrome
    /// (`TabStripModel::DetermineNewSelectedIndex`), counted before they
    /// close: another tab of its group that stays, on its right or else on
    /// its left; then, the nearest tab that the bar shows, on its right and
    /// then on its left; and if there is none, the one on its right or, at
    /// the end, the one on its left. At least one tab stays.
    fn successor(&self, block: Range<usize>) -> usize {
        let count = self.tabs.len();
        if let Some(group) = self.tabs[block.start].group {
            if self
                .tabs
                .get(block.end)
                .is_some_and(|tab| tab.group == Some(group))
            {
                return block.end;
            }
            if block.start > 0 && self.tabs[block.start - 1].group == Some(group) {
                return block.start - 1;
            }
        }
        let shown = |index: &usize| !self.is_collapsed_at(*index);
        (block.end..count)
            .find(shown)
            .or_else(|| (0..block.start).rev().find(shown))
            .unwrap_or(if block.end < count {
                block.end
            } else {
                block.start - 1
            })
    }

    /// Puts the groups in the order of the tab bar, and lets go the ones that
    /// have no tab now.
    fn tidy_groups(&mut self) {
        if self.groups.is_empty() {
            return;
        }
        let mut placed = 0;
        let mut previous = None;
        for tab in &self.tabs {
            if tab.group == previous {
                continue;
            }
            previous = tab.group;
            if let Some(id) = tab.group
                && let Some(offset) = self.groups[placed..]
                    .iter()
                    .position(|group| group.id == id)
            {
                self.groups.swap(placed, placed + offset);
                placed += 1;
            }
        }
        self.groups.truncate(placed);
    }
}

/// Where the tab at `index` ends when the tab at `from` moves to `to`.
const fn moved(index: usize, from: usize, to: usize) -> usize {
    moved_block(index, from, 1, to)
}

/// Where the tab at `index` ends when the `length` tabs from `start` move so
/// that the first one is at `to`.
const fn moved_block(index: usize, start: usize, length: usize, to: usize) -> usize {
    if start <= index && index < start + length {
        index - start + to
    } else if to < start && to <= index && index < start {
        index + length
    } else if start < to && start + length <= index && index < to + length {
        index - length
    } else {
        index
    }
}

/// Where the tab at `index`, which stays, ends when the tabs of `block`
/// close.
const fn after_closing(index: usize, block: Range<usize>) -> usize {
    if index >= block.end {
        index - (block.end - block.start)
    } else {
        index
    }
}
