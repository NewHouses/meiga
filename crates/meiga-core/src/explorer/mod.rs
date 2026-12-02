//! The explorer of folders (ADR 0037), without Windows: the entries of a
//! folder, the folders first, in the order that the platform gives them,
//! which is the one of the Explorer of Windows; the ones that it shows, with
//! the hidden ones or without them, and with a filter or without it; the one
//! that is selected; and the folders that it goes to.
//!
//! The explorer never reads a folder: each folder that it goes to is a
//! [`Request`], with a [`Ticket`], and the platform reads it on a thread of
//! its own and gives back its [`Listing`], or why it could not read it, with
//! that ticket ([`Explorer::listed`]). Only the answer to the last request
//! counts: one that comes after a newer request is dropped. Until the answer
//! comes, the explorer keeps showing what it showed, and says what it reads.
//!
//! It selects by the exact name: when it goes up, the folder where it was,
//! or from a root, its drive in This PC ([`path::THIS_PC`]), which lists
//! the drives; when it reads the folder again, the entry that was selected;
//! and when it hides the hidden entries, the next one that it shows.
//!
//! With a filter (subphase 5.3, ADR 0039), it shows only the entries whose
//! names have its letters in order, from the best score down
//! ([`crate::search`]), and selects the best one; without it again, all of
//! them, with the same entry selected. The filter is the one of the folder
//! that it goes to: going to another folder starts without one, and reading
//! the same one again keeps it.
//!
//! Subphase 5.2 draws it, with the keys and the mouse; 5.4 searches below
//! its folder, 5.5 takes the shell of the tab to one of its folders, and 5.6
//! goes through the folders of WSL.

pub mod path;
#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use crate::search::{Matcher, Query};
use crate::sort::merge_sort_by;

/// What an entry of a folder is, besides its name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Kind {
    /// A folder, or a link to one, which the explorer can open.
    pub folder: bool,
    /// A link, as a symbolic link or a junction: to a folder, if it is also
    /// one.
    pub link: bool,
    /// Hidden, as Windows marks some entries: the explorer shows it only if
    /// it shows the hidden ones.
    pub hidden: bool,
    /// Its name is not valid UTF-16, which Windows allows: the listing has
    /// it with U+FFFD in place of what is not, and the explorer cannot open
    /// it, because it cannot write its path.
    pub lossy: bool,
}

/// An entry of a folder: its name, and what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    pub name: &'a str,
    pub kind: Kind,
}

/// Where the name of an entry is in the names of its listing, and what the
/// entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
    start: u32,
    end: u32,
    kind: Kind,
}

/// The entries of a folder, in the order to show them: their names, one
/// after the other in a single string, which takes far less memory and
/// time than one for each, and what each one is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listing {
    names: String,
    slots: Vec<Slot>,
}

impl Listing {
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty listing with room for `entries` entries, whose names take
    /// `bytes` bytes, in UTF-8.
    pub fn with_capacity(entries: usize, bytes: usize) -> Self {
        Self {
            names: String::with_capacity(bytes),
            slots: Vec::with_capacity(entries),
        }
    }

    /// Adds the entry `name` at the end. The names of a listing take 4 GiB
    /// at most: one that would go past them is left out.
    pub fn push(&mut self, name: &str, kind: Kind) {
        let start = self.names.len();
        let (Ok(start), Ok(end)) = (u32::try_from(start), u32::try_from(start + name.len())) else {
            return;
        };
        self.names.push_str(name);
        self.slots.push(Slot { start, end, kind });
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// The entry at `index`.
    pub fn get(&self, index: usize) -> Option<Entry<'_>> {
        self.slots.get(index).map(|slot| self.entry(slot))
    }

    /// The entries, in order.
    pub fn iter(&self) -> impl Iterator<Item = Entry<'_>> {
        self.slots.iter().map(|slot| self.entry(slot))
    }

    /// The place of the entry whose name is exactly `name`.
    pub fn position(&self, name: &str) -> Option<usize> {
        self.slots.iter().position(|slot| self.name(slot) == name)
    }

    /// Puts the entries in the order to show them: the folders first, and
    /// then, in each group, as `compare` orders them by their places in the
    /// listing before this; the ones that it finds equal, by their names,
    /// code point by code point, so that the order is always the same. With
    /// the sort keys of Windows, it is the order of its Explorer (ADR 0037).
    pub fn sort_by(&mut self, mut compare: impl FnMut(usize, usize) -> Ordering) {
        let count = u32::try_from(self.slots.len()).unwrap_or(u32::MAX);
        let mut order: Vec<u32> = (0..count).collect();
        merge_sort_by(&mut order, |&a, &b| {
            let (first, second) = (&self.slots[a as usize], &self.slots[b as usize]);
            second
                .kind
                .folder
                .cmp(&first.kind.folder)
                .then_with(|| compare(a as usize, b as usize))
                .then_with(|| self.name(first).cmp(self.name(second)))
        });
        let sorted: Vec<Slot> = order
            .iter()
            .map(|&place| self.slots[place as usize])
            .collect();
        self.slots = sorted;
    }

    fn entry(&self, slot: &Slot) -> Entry<'_> {
        Entry {
            name: self.name(slot),
            kind: slot.kind,
        }
    }

    fn name(&self, slot: &Slot) -> &str {
        self.names
            .get(slot.start as usize..slot.end as usize)
            .unwrap_or_default()
    }
}

/// The number of a request, which its answer brings back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

impl Ticket {
    /// The ticket as a number: each request of an explorer has the next
    /// one.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A folder that the explorer asks the platform to read, and the ticket of
/// the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub ticket: Ticket,
    /// The path of the folder, normalized ([`path::normalize`]).
    pub folder: String,
}

/// What the explorer shows: a folder, and its entries or why it could not
/// read them.
#[derive(Clone, Debug)]
struct Shown {
    folder: String,
    /// Empty if the folder could not be read.
    listing: Listing,
    failure: Option<String>,
    /// The query of the filter that the entries that it shows passed:
    /// empty, without a filter.
    query: Query,
    /// The places in the listing of the entries that it shows, in order:
    /// the one of the listing without a filter, and with one, from the best
    /// score down.
    visible: Vec<u32>,
    /// How many entries it shows without the filter.
    total: usize,
    /// The entry that is selected: its place in `visible`. Always one if
    /// there are any.
    selected: Option<usize>,
}

impl Shown {
    /// Takes the entries to show from the listing: all of them, or the ones
    /// that are not hidden; and of those, with a query, the ones that match
    /// it, from the best score down, the ones with the same score in the
    /// order of the listing.
    fn show(&mut self, show_hidden: bool, matcher: &mut Matcher) {
        self.visible.clear();
        let shown = self
            .listing
            .slots
            .iter()
            .zip(0..)
            .filter(|(slot, _)| show_hidden || !slot.kind.hidden);
        if self.query.is_empty() {
            self.visible.extend(shown.map(|(_, place)| place));
            self.total = self.visible.len();
            return;
        }
        let mut total = 0;
        let mut scored: Vec<(i32, u32)> = Vec::new();
        for (slot, place) in shown {
            total += 1;
            if let Some(score) = matcher.score(&self.query, self.listing.name(slot)) {
                scored.push((score, place));
            }
        }
        // Stable: the ones with the same score keep the order of the
        // listing, the folders first.
        merge_sort_by(&mut scored, |a, b| b.0.cmp(&a.0));
        self.visible.extend(scored.iter().map(|&(_, place)| place));
        self.total = total;
    }

    /// The index in `visible` of the entry at `place` in the listing, if it
    /// shows it.
    fn index_of(&self, place: u32) -> Option<usize> {
        if self.query.is_empty() {
            self.visible.binary_search(&place).ok()
        } else {
            self.visible.iter().position(|&other| other == place)
        }
    }

    /// The place in `visible` of the entry whose name is exactly `name`.
    fn visible_place(&self, name: &str) -> Option<usize> {
        let place = u32::try_from(self.listing.position(name)?).ok()?;
        self.index_of(place)
    }

    /// The place in the listing of the entry that is selected.
    fn selected_place(&self) -> Option<u32> {
        self.visible.get(self.selected?).copied()
    }

    fn get(&self, index: usize) -> Option<Entry<'_>> {
        let place = *self.visible.get(index)?;
        self.listing.get(place as usize)
    }

    fn selected_entry(&self) -> Option<Entry<'_>> {
        self.get(self.selected?)
    }

    /// The first entry that it shows, if any.
    fn first(&self) -> Option<usize> {
        (!self.visible.is_empty()).then_some(0)
    }
}

/// The request that the explorer waits for, and the name of the entry to
/// select when its answer comes.
#[derive(Clone, Debug)]
struct Pending {
    request: Request,
    select: Option<String>,
}

/// The explorer: what it shows, and the folder that it goes to.
#[derive(Clone, Debug, Default)]
pub struct Explorer {
    shown: Option<Shown>,
    pending: Option<Pending>,
    show_hidden: bool,
    /// The last ticket that it gave.
    tickets: u64,
    /// The filter of the folder that it goes to.
    filter: String,
    /// Scores the names for the filter, with the memory that it keeps.
    matcher: Matcher,
}

impl Explorer {
    /// An explorer that shows nothing yet, and that will show the hidden
    /// entries if `show_hidden`.
    pub fn new(show_hidden: bool) -> Self {
        Self {
            show_hidden,
            ..Self::default()
        }
    }

    /// Goes to `folder`, a path of Windows, which it normalizes
    /// ([`path::normalize`]), without a filter: when its listing comes, it
    /// selects the first entry.
    pub fn open(&mut self, folder: &str) -> Request {
        let request = self.request(path::normalize(folder), None);
        self.clear_filter();
        request
    }

    /// Goes to `folder`, as [`Explorer::open`], and selects there the entry
    /// `name` when its listing comes, if it is there: as going up to a
    /// folder above, which selects the folder on the way.
    pub fn open_at(&mut self, folder: &str, name: &str) -> Request {
        let request = self.request(path::normalize(folder), Some(name.to_owned()));
        self.clear_filter();
        request
    }

    /// Goes into the entry that is selected, if it is a folder that it can
    /// open, without a filter.
    pub fn enter(&mut self) -> Option<Request> {
        let shown = self.shown.as_ref()?;
        let entry = shown.selected_entry()?;
        if !entry.kind.folder || entry.kind.lossy {
            return None;
        }
        let folder = path::join(&shown.folder, entry.name);
        let request = self.request(folder, None);
        self.clear_filter();
        Some(request)
    }

    /// Goes up from the folder that it goes to, or else from the one that
    /// it shows, without a filter, and selects there the folder where it
    /// was: pressed twice before the first answer comes, it goes up twice.
    /// From a root, it goes to [`path::THIS_PC`], and selects there its
    /// drive, if it is one, whose letter This PC has in upper case. This PC
    /// has nowhere to go.
    pub fn parent(&mut self) -> Option<Request> {
        let target = self.target()?;
        let (folder, name) = match path::parent(target) {
            Some((folder, name)) => (folder.to_owned(), name.to_owned()),
            None if path::is_root(target) => {
                (path::THIS_PC.to_owned(), target.to_ascii_uppercase())
            }
            None => return None,
        };
        let request = self.request(folder, Some(name));
        self.clear_filter();
        Some(request)
    }

    /// Goes to This PC ([`path::THIS_PC`]) from the folder that it goes to,
    /// or else from the one that it shows, without a filter, and selects
    /// there its drive, if it is on one, whose letter This PC has in upper
    /// case. From This PC, it goes nowhere.
    pub fn this_pc(&mut self) -> Option<Request> {
        let target = self.target()?;
        if target == path::THIS_PC {
            return None;
        }
        let drive = target[..path::root_len(target)].to_ascii_uppercase();
        let request = self.request(path::THIS_PC.to_owned(), Some(drive));
        self.clear_filter();
        Some(request)
    }

    /// Reads again the folder that it goes to, or else the one that it
    /// shows, and keeps the entry that is selected, and the filter.
    pub fn refresh(&mut self) -> Option<Request> {
        let (folder, select) = if let Some(pending) = &self.pending {
            (pending.request.folder.clone(), pending.select.clone())
        } else {
            let shown = self.shown.as_ref()?;
            let select = shown.selected_entry().map(|entry| entry.name.to_owned());
            (shown.folder.clone(), select)
        };
        Some(self.request(folder, select))
    }

    fn request(&mut self, folder: String, select: Option<String>) -> Request {
        self.tickets += 1;
        let request = Request {
            ticket: Ticket(self.tickets),
            folder,
        };
        self.pending = Some(Pending {
            request: request.clone(),
            select,
        });
        request
    }

    /// Takes the answer of the platform to the request of `ticket`: the
    /// listing of its folder, or why it could not read it. Only the answer
    /// to the last request counts: another one is dropped. Returns whether
    /// it shows something else.
    pub fn listed(&mut self, ticket: Ticket, answer: Result<Listing, String>) -> bool {
        let Some(pending) = self
            .pending
            .take_if(|pending| pending.request.ticket == ticket)
        else {
            return false;
        };
        let (listing, failure) = match answer {
            Ok(listing) => (listing, None),
            Err(failure) => (Listing::new(), Some(failure)),
        };
        let mut shown = Shown {
            folder: pending.request.folder,
            listing,
            failure,
            query: Query::new(&self.filter),
            visible: Vec::new(),
            total: 0,
            selected: None,
        };
        shown.show(self.show_hidden, &mut self.matcher);
        shown.selected = pending
            .select
            .and_then(|name| shown.visible_place(&name))
            .or_else(|| shown.first());
        self.shown = Some(shown);
        true
    }

    /// Selects the entry at `index` of the ones that it shows. Returns
    /// whether the selection changed.
    pub fn select(&mut self, index: usize) -> bool {
        let Some(shown) = &mut self.shown else {
            return false;
        };
        if index >= shown.visible.len() || shown.selected == Some(index) {
            return false;
        }
        shown.selected = Some(index);
        true
    }

    /// Moves the selection `delta` entries down, or up if it is negative,
    /// without going past the first or the last one, as the arrows and the
    /// pages of a list. Returns whether the selection changed.
    pub fn select_by(&mut self, delta: isize) -> bool {
        let Some(shown) = &self.shown else {
            return false;
        };
        let Some(selected) = shown.selected else {
            return false;
        };
        let last = shown.visible.len().saturating_sub(1);
        self.select(selected.saturating_add_signed(delta).min(last))
    }

    /// Selects the first entry that it shows.
    pub fn select_first(&mut self) -> bool {
        self.select(0)
    }

    /// Selects the last entry that it shows.
    pub fn select_last(&mut self) -> bool {
        let last = self.len().saturating_sub(1);
        self.select(last)
    }

    /// Shows the hidden entries, or hides them. The entry that is selected
    /// stays selected if it is still shown; if not, without a filter, the
    /// next one that is, or else the last one, and with a filter, the best
    /// one. Returns whether it shows other entries.
    pub fn set_show_hidden(&mut self, show: bool) -> bool {
        if self.show_hidden == show {
            return false;
        }
        self.show_hidden = show;
        let Some(shown) = &mut self.shown else {
            return false;
        };
        let selected = shown.selected_place();
        let before = shown.visible.len();
        shown.show(show, &mut self.matcher);
        shown.selected = match selected {
            Some(place) if !shown.visible.is_empty() => shown.index_of(place).or_else(|| {
                if shown.query.is_empty() {
                    let index = shown.visible.partition_point(|&other| other < place);
                    Some(index.min(shown.visible.len() - 1))
                } else {
                    shown.first()
                }
            }),
            _ => shown.first(),
        };
        shown.visible.len() != before
    }

    /// The filter of the folder that it goes to.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// The filter is `filter` now. If it shows the folder that it goes to,
    /// it shows only the entries whose names have the letters of the filter
    /// in order, from the best score down, and selects the best one; or
    /// without letters, all of them, with the same entry selected; and if it
    /// reads that folder again, it keeps that entry selected when it comes.
    /// If it waits for another folder, it filters that one when it comes;
    /// and the entry that it was going to select there, the folder where it
    /// was, gives way to the best one. Returns whether it shows other
    /// entries, or selects another one.
    pub fn set_filter(&mut self, filter: &str) -> bool {
        if self.filter == filter {
            return false;
        }
        self.filter.clear();
        self.filter.push_str(filter);
        let changed = self.apply_filter();
        let Self { shown, pending, .. } = self;
        if let Some(pending) = pending {
            pending.select = shown
                .as_ref()
                .filter(|shown| shown.folder == pending.request.folder)
                .and_then(Shown::selected_entry)
                .map(|entry| entry.name.to_owned());
        }
        changed
    }

    /// Goes to another folder without a filter: if it is the one that it
    /// shows, its entries are all shown again.
    fn clear_filter(&mut self) {
        self.filter.clear();
        self.apply_filter();
    }

    /// Filters the entries that it shows with the filter, if it shows the
    /// folder that it goes to and the filter is another one: the best entry
    /// is selected, or without letters, the one that was selected. Returns
    /// whether they changed.
    fn apply_filter(&mut self) -> bool {
        let Some(shown) = &mut self.shown else {
            return false;
        };
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.request.folder != shown.folder)
        {
            return false;
        }
        let query = Query::new(&self.filter);
        if query == shown.query {
            return false;
        }
        let selected = shown.selected_place();
        shown.query = query;
        shown.show(self.show_hidden, &mut self.matcher);
        shown.selected = if shown.query.is_empty() {
            selected.and_then(|place| shown.index_of(place))
        } else {
            None
        }
        .or_else(|| shown.first());
        true
    }

    /// How many entries pass the filter, and how many it shows without it,
    /// while the entries that it shows passed it: not without a filter, nor
    /// while it waits for another folder, which starts without one.
    pub fn filtered(&self) -> Option<(usize, usize)> {
        let shown = self.shown.as_ref()?;
        if shown.query.is_empty()
            || self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.request.folder != shown.folder)
        {
            return None;
        }
        Some((shown.visible.len(), shown.total))
    }

    /// How many entries it shows without the filter.
    pub fn total(&self) -> usize {
        self.shown.as_ref().map_or(0, |shown| shown.total)
    }

    /// Where the letters of the filter that the entries that it shows
    /// passed go in the name of the one at `index`, as the byte offsets of
    /// their characters, in order, in `positions`, instead of what it had:
    /// none without a filter. Returns whether there are any.
    pub fn positions(&mut self, index: usize, positions: &mut Vec<usize>) -> bool {
        positions.clear();
        let Self { shown, matcher, .. } = self;
        let Some(shown) = shown else {
            return false;
        };
        let Some(entry) = shown.get(index) else {
            return false;
        };
        matcher
            .positions(&shown.query, entry.name, positions)
            .is_some()
            && !positions.is_empty()
    }

    /// Whether it shows the hidden entries.
    pub const fn show_hidden(&self) -> bool {
        self.show_hidden
    }

    /// The folder that it shows.
    pub fn folder(&self) -> Option<&str> {
        self.shown.as_ref().map(|shown| shown.folder.as_str())
    }

    /// The folder that it goes to: the one that it waits for, or else the
    /// one that it shows.
    pub fn target(&self) -> Option<&str> {
        match &self.pending {
            Some(pending) => Some(&pending.request.folder),
            None => self.folder(),
        }
    }

    /// The request that it waits for, while the platform reads its folder.
    pub fn reading(&self) -> Option<&Request> {
        self.pending.as_ref().map(|pending| &pending.request)
    }

    /// Why the folder that it shows could not be read.
    pub fn failure(&self) -> Option<&str> {
        self.shown.as_ref()?.failure.as_deref()
    }

    /// All the entries of the folder that it shows, also the hidden ones.
    pub fn listing(&self) -> Option<&Listing> {
        self.shown.as_ref().map(|shown| &shown.listing)
    }

    /// How many entries it shows.
    pub fn len(&self) -> usize {
        self.shown.as_ref().map_or(0, |shown| shown.visible.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The entry at `index` of the ones that it shows.
    pub fn get(&self, index: usize) -> Option<Entry<'_>> {
        self.shown.as_ref()?.get(index)
    }

    /// The entries that it shows, in order.
    pub fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.shown.iter().flat_map(|shown| {
            shown
                .visible
                .iter()
                .filter_map(|&place| shown.listing.get(place as usize))
        })
    }

    /// The place of the entry that is selected, among the ones that it
    /// shows.
    pub fn selected(&self) -> Option<usize> {
        self.shown.as_ref()?.selected
    }

    /// The entry that is selected.
    pub fn selected_entry(&self) -> Option<Entry<'_>> {
        self.shown.as_ref()?.selected_entry()
    }

    /// The path of the entry that is selected, unless its name is not
    /// valid UTF-16 ([`Kind::lossy`]).
    pub fn selected_path(&self) -> Option<String> {
        let shown = self.shown.as_ref()?;
        let entry = shown.selected_entry()?;
        (!entry.kind.lossy).then(|| path::join(&shown.folder, entry.name))
    }
}
