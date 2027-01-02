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
//! or from a root, its drive or its distribution of WSL in This PC
//! ([`path::THIS_PC`]), which lists them; when it reads the folder again,
//! the entry that was selected; and when it hides the hidden entries, the
//! next one that it shows.
//!
//! With a filter (subphase 5.3, ADR 0039), it shows only the entries whose
//! names have its letters in order, from the best score down
//! ([`crate::search`]), and selects the best one; without it again, all of
//! them, with the same entry selected. The filter is the one of the folder
//! that it goes to: going to another folder starts without one, and reading
//! the same one again keeps it.
//!
//! With a filter, it also searches below its folder (subphase 5.4, ADR
//! 0040), but not in This PC: it asks the platform for a [`Search`], which
//! walks the folders below once, on a thread of its own, and gives back the
//! entries whose names match the filter, by [`Batch`]es, with the ticket of
//! the search. Each letter asks for another search, and the platform filters
//! again what it walked. The explorer keeps the best [`KEPT`] entries found
//! below, and shows them among the ones of its folder, by their scores: with
//! the same score, first the ones of the folder, then the ones that are less
//! deep, and then in the order in which they came. Until the user moves the
//! selection, the best entry stays selected.
//!
//! Subphase 5.2 draws it, with the keys and the mouse; 5.5 takes the shell
//! of the tab to one of its folders; and 5.6 goes through the folders of
//! WSL (ADR 0042): to the drive itself from where the distribution of the
//! tab mounts it, and This PC lists the distributions, with the drives. The
//! favourite folders of the user (subphase 11.1) are in [`favorite`].

pub mod favorite;
pub mod path;
#[cfg(test)]
mod tests;

use std::cmp::{Ordering, Reverse};

use crate::search::{Matcher, Query};
use crate::sort::merge_sort_by;
use crate::wsl::Distribution;

/// The folders that the search below a folder skips, unless the
/// configuration says others (`[explorer] ignore`): the ones of the version
/// control systems, and the ones of the packages and the builds, which have
/// many entries and nothing to look for. By their names, without upper or
/// lower case.
pub const IGNORED: [&str; 9] = [
    ".git",
    ".hg",
    ".jj",
    ".svn",
    ".vs",
    "bin",
    "node_modules",
    "obj",
    "target",
];

/// How many of the entries found below the folder the explorer keeps: the
/// best ones. How many match is counted in full.
pub const KEPT: usize = 1000;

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

/// An entry of a folder, or found below it: its name, what it is, and where
/// it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    pub name: &'a str,
    pub kind: Kind,
    /// For an entry found below the folder, the path of its own folder from
    /// there, as `src\explorer`; empty for an entry of the folder.
    pub folder: &'a str,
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
            folder: "",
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

/// A search below a folder that the explorer asks the platform for: the
/// entries below `folder` whose names match `filter`, and the ticket of its
/// answers. The platform walks the folders below once for each reading of
/// the folder, `reading`, with the hidden entries or without them, and
/// filters again what it walked for each other filter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    pub ticket: Ticket,
    /// The folder, as the explorer shows it.
    pub folder: String,
    /// The ticket of the request whose listing of the folder the explorer
    /// shows: reading the folder again gives another one.
    pub reading: Ticket,
    /// The text of the filter.
    pub filter: String,
    /// Whether the hidden entries count, as they do in the explorer.
    pub show_hidden: bool,
}

/// An entry found below the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Its path from the folder, as `src\explorer\mod.rs`.
    pub path: String,
    /// Where its name starts in `path`.
    pub name: usize,
    pub kind: Kind,
    /// How many folders below the folder it is: 1 for an entry of one of
    /// its folders.
    pub depth: u16,
    /// Its place in the walk: of two with the same score and depth, the one
    /// that came first goes first.
    pub order: u32,
    /// The score of its name for the filter.
    pub score: i32,
}

impl Found {
    fn name(&self) -> &str {
        self.path.get(self.name..).unwrap_or_default()
    }

    /// The path of its own folder from the folder, as `src\explorer`.
    fn folder(&self) -> &str {
        self.path
            .get(..self.name.saturating_sub(1))
            .unwrap_or_default()
    }

    /// Its place among the ones found: from the best score down, then the
    /// less deep first, and then the first that came.
    fn key(&self) -> (Reverse<i32>, u16, u32) {
        (Reverse(self.score), self.depth, self.order)
    }
}

/// Where a search below the folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// It walks the folders below, or filters what it walked.
    Searching,
    /// It walked and filtered all the folders below.
    Done,
    /// It ended, but a limit left out folders below: their depth, how many
    /// entries it walked, or how long it took.
    Limited,
}

/// A part of the answer to a search: the entries that it found since the
/// last part that are among the best ones, how many entries below the folder
/// it walked and how many of them match, and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub ticket: Ticket,
    pub found: Vec<Found>,
    pub searched: usize,
    pub matched: usize,
    pub progress: Progress,
}

/// What a part of the answer to a search changes in what the explorer
/// shows ([`Explorer::found`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Nothing: the part is of another search, or tells nothing new.
    Nothing,
    /// Only how many entries the search walked and how many match, or
    /// where it is.
    Counts,
    /// The entries found below that it shows, and maybe the counts.
    Entries,
}

/// What the explorer shows in a place of its list: an entry of its folder,
/// by its place in the listing, or one found below, by its place among the
/// ones found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Here(u32),
    Below(u32),
}

/// What is selected, to find it again when the list changes: an entry of
/// the folder, by its place in the listing, or one found below, by its
/// path.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Mark {
    Here(u32),
    Below(String),
}

/// The search below the folder that the explorer shows, and what it found.
#[derive(Clone, Debug)]
struct Below {
    search: Search,
    /// The best ones that it found, in order ([`Found::key`]): [`KEPT`] at
    /// most.
    found: Vec<Found>,
    searched: usize,
    matched: usize,
    progress: Progress,
}

impl Below {
    fn new(search: Search) -> Self {
        Self {
            search,
            found: Vec::new(),
            searched: 0,
            matched: 0,
            progress: Progress::Searching,
        }
    }

    /// Keeps the entries of `found` that are among the best ones. Returns
    /// whether it kept any.
    fn keep(&mut self, found: Vec<Found>) -> bool {
        let mut kept = false;
        for entry in found {
            let place = self
                .found
                .partition_point(|other| other.key() <= entry.key());
            if place < KEPT {
                self.found.insert(place, entry);
                self.found.truncate(KEPT);
                kept = true;
            }
        }
        kept
    }
}

/// What the explorer shows: a folder, and its entries or why it could not
/// read them; and with a filter, the entries found below it.
#[derive(Clone, Debug)]
struct Shown {
    folder: String,
    /// The ticket of the request whose answer it shows.
    ticket: Ticket,
    /// Empty if the folder could not be read.
    listing: Listing,
    failure: Option<String>,
    /// The query of the filter that the entries that it shows passed:
    /// empty, without a filter.
    query: Query,
    /// With a query, the places in the listing of the entries that match
    /// it, with their scores, from the best score down.
    here: Vec<(i32, u32)>,
    /// What it shows, in order: without a filter, the entries of the
    /// listing, in its order; with one, the ones that match it and the ones
    /// found below, from the best score down.
    visible: Vec<Item>,
    /// How many entries of the folder it shows without the filter.
    total: usize,
    /// The entry that is selected: its place in `visible`. Always one if
    /// there are any.
    selected: Option<usize>,
    /// Whether the best entry stays selected while the ones found below
    /// come: until the user moves the selection.
    following: bool,
    /// The search below the folder: with a filter, but not in This PC.
    below: Option<Below>,
}

impl Shown {
    /// Takes the entries to show from the listing: all of them, or the ones
    /// that are not hidden; and of those, with a query, the ones that match
    /// it, from the best score down, the ones with the same score in the
    /// order of the listing, among the ones found below.
    fn show(&mut self, show_hidden: bool, matcher: &mut Matcher) {
        self.here.clear();
        let shown = self
            .listing
            .slots
            .iter()
            .zip(0..)
            .filter(|(slot, _)| show_hidden || !slot.kind.hidden);
        if self.query.is_empty() {
            self.visible.clear();
            self.visible
                .extend(shown.map(|(_, place)| Item::Here(place)));
            self.total = self.visible.len();
            return;
        }
        let mut total = 0;
        for (slot, place) in shown {
            total += 1;
            if let Some(score) = matcher.score(&self.query, self.listing.name(slot)) {
                self.here.push((score, place));
            }
        }
        // Stable: the ones with the same score keep the order of the
        // listing, the folders first.
        merge_sort_by(&mut self.here, |a, b| b.0.cmp(&a.0));
        self.total = total;
        self.merge();
    }

    /// Puts in `visible` the entries of the folder that match the query and
    /// the ones found below, from the best score down: with the same score,
    /// the ones of the folder first.
    fn merge(&mut self) {
        self.visible.clear();
        let found = self
            .below
            .as_ref()
            .map_or(&[][..], |below| &below.found[..]);
        let mut here = self.here.iter().peekable();
        let mut below = found.iter().zip(0..).peekable();
        loop {
            let item = match (here.peek(), below.peek()) {
                (Some(&&(score, place)), Some(&(found, _))) if score >= found.score => {
                    here.next();
                    Item::Here(place)
                }
                (Some(&&(_, place)), None) => {
                    here.next();
                    Item::Here(place)
                }
                (_, Some(&(_, index))) => {
                    below.next();
                    Item::Below(index)
                }
                (None, None) => break,
            };
            self.visible.push(item);
        }
    }

    /// The index in `visible` of the entry at `place` in the listing, if it
    /// shows it.
    fn index_of(&self, place: u32) -> Option<usize> {
        if self.query.is_empty() {
            // All of them are of the folder, in the order of the listing.
            self.visible
                .binary_search_by_key(&place, |&item| match item {
                    Item::Here(other) => other,
                    Item::Below(_) => u32::MAX,
                })
                .ok()
        } else {
            self.visible
                .iter()
                .position(|&item| item == Item::Here(place))
        }
    }

    /// The place in `visible` of the entry of the folder whose name is
    /// exactly `name`.
    fn visible_place(&self, name: &str) -> Option<usize> {
        let place = u32::try_from(self.listing.position(name)?).ok()?;
        self.index_of(place)
    }

    /// The place in the listing of the entry that is selected, if it is one
    /// of the folder.
    fn selected_place(&self) -> Option<u32> {
        match *self.visible.get(self.selected?)? {
            Item::Here(place) => Some(place),
            Item::Below(_) => None,
        }
    }

    /// The place in the listing of the entry that is selected or, for one
    /// found below, of the folder of the listing on the way to it.
    fn selected_way(&self) -> Option<u32> {
        match *self.visible.get(self.selected?)? {
            Item::Here(place) => Some(place),
            Item::Below(index) => {
                let found = self.below.as_ref()?.found.get(index as usize)?;
                let folder = found.path.split('\\').next()?;
                u32::try_from(self.listing.position(folder)?).ok()
            }
        }
    }

    /// What is selected, to find it again.
    fn mark(&self) -> Option<Mark> {
        match *self.visible.get(self.selected?)? {
            Item::Here(place) => Some(Mark::Here(place)),
            Item::Below(index) => {
                let found = self.below.as_ref()?.found.get(index as usize)?;
                Some(Mark::Below(found.path.clone()))
            }
        }
    }

    /// The index in `visible` of what `mark` marks, if it shows it.
    fn find(&self, mark: &Mark) -> Option<usize> {
        match mark {
            Mark::Here(place) => self.index_of(*place),
            Mark::Below(path) => {
                let below = self.below.as_ref()?;
                let index = below.found.iter().position(|found| &found.path == path)?;
                let item = Item::Below(u32::try_from(index).ok()?);
                self.visible.iter().position(|&other| other == item)
            }
        }
    }

    fn get(&self, index: usize) -> Option<Entry<'_>> {
        match *self.visible.get(index)? {
            Item::Here(place) => self.listing.get(place as usize),
            Item::Below(index) => {
                let found = self.below.as_ref()?.found.get(index as usize)?;
                Some(Entry {
                    name: found.name(),
                    kind: found.kind,
                    folder: found.folder(),
                })
            }
        }
    }

    fn selected_entry(&self) -> Option<Entry<'_>> {
        self.get(self.selected?)
    }

    /// The first entry that it shows, if any.
    fn first(&self) -> Option<usize> {
        (!self.visible.is_empty()).then_some(0)
    }

    /// Whether it waits for another folder than the one that it shows.
    fn left(&self, pending: Option<&Pending>) -> bool {
        pending.is_some_and(|pending| pending.request.folder != self.folder)
    }
}

/// The request that the explorer waits for, and the name of the entry to
/// select when its answer comes; `again` when F5 asked for it, so that an
/// entry of the folder that it shows, which the user selects meanwhile,
/// wins over that name.
#[derive(Clone, Debug)]
struct Pending {
    request: Request,
    select: Option<String>,
    again: bool,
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
    /// The distribution of WSL of the shell of its tab, whose folders where
    /// it mounts the drives are the drives (ADR 0042).
    distribution: Option<Distribution>,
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

    /// The distribution of WSL where the shell of its tab runs, if it is a
    /// bash of WSL (ADR 0042): from now on, going to one of its folders
    /// where it mounts the drives of Windows, through its share, which does
    /// not serve them, goes to the drive, as `\\wsl.localhost\Ubuntu\mnt\c`
    /// to `C:\`.
    pub fn set_distribution(&mut self, distribution: Option<Distribution>) {
        self.distribution = distribution;
    }

    /// Goes to `folder`, a path of Windows, which it normalizes
    /// ([`path::normalize`]), without a filter: when its listing comes, it
    /// selects the first entry.
    pub fn open(&mut self, folder: &str) -> Request {
        let request = self.request(path::normalize(folder), None, false);
        self.clear_filter();
        request
    }

    /// Goes to `folder`, as [`Explorer::open`], and selects there the entry
    /// `name` when its listing comes, if it is there: as going up to a
    /// folder above, which selects the folder on the way.
    pub fn open_at(&mut self, folder: &str, name: &str) -> Request {
        let request = self.request(path::normalize(folder), Some(name.to_owned()), false);
        self.clear_filter();
        request
    }

    /// Goes into the entry that is selected, if it is a folder that it can
    /// open, without a filter. One found below is opened by its path; and
    /// for a file found below, it goes to its folder, and selects it there
    /// when its listing comes.
    pub fn enter(&mut self) -> Option<Request> {
        let shown = self.shown.as_ref()?;
        let entry = shown.selected_entry()?;
        if entry.kind.lossy {
            return None;
        }
        let (folder, select) = if entry.folder.is_empty() {
            if !entry.kind.folder {
                return None;
            }
            (path::join(&shown.folder, entry.name), None)
        } else {
            let parent = path::join(&shown.folder, entry.folder);
            if entry.kind.folder {
                (path::join(&parent, entry.name), None)
            } else {
                (parent, Some(entry.name.to_owned()))
            }
        };
        let request = self.request(folder, select, false);
        self.clear_filter();
        Some(request)
    }

    /// Goes up from the folder that it goes to, or else from the one that
    /// it shows, without a filter, and selects there the folder where it
    /// was: pressed twice before the first answer comes, it goes up twice.
    /// From a root, it goes to [`path::THIS_PC`], and selects there its
    /// drive, or its distribution of WSL, if it is one, as This PC lists
    /// them ([`path::this_pc_name`]). This PC has nowhere to go.
    pub fn parent(&mut self) -> Option<Request> {
        let target = self.target()?;
        let (folder, name) = match path::parent(target) {
            Some((folder, name)) => (folder.to_owned(), name.to_owned()),
            None if path::is_root(target) => (path::THIS_PC.to_owned(), path::this_pc_name(target)),
            None => return None,
        };
        let request = self.request(folder, Some(name), false);
        self.clear_filter();
        Some(request)
    }

    /// Goes to This PC ([`path::THIS_PC`]) from the folder that it goes to,
    /// or else from the one that it shows, without a filter, and selects
    /// there its drive, or its distribution of WSL, if it is on one, as This
    /// PC lists them ([`path::this_pc_name`]). From This PC, it goes nowhere.
    pub fn this_pc(&mut self) -> Option<Request> {
        let target = self.target()?;
        if target == path::THIS_PC {
            return None;
        }
        let root = path::this_pc_name(&target[..path::root_len(target)]);
        let request = self.request(path::THIS_PC.to_owned(), Some(root), false);
        self.clear_filter();
        Some(request)
    }

    /// Reads again the folder that it goes to, or else the one that it
    /// shows, and keeps the entry of the folder that is selected, and the
    /// filter, with which it searches below it again. If the user selects
    /// another entry of the folder while it reads, that one stays, also when
    /// it was already going to the folder that it shows.
    pub fn refresh(&mut self) -> Option<Request> {
        let (folder, select) = if let Some(pending) = &self.pending {
            (pending.request.folder.clone(), pending.select.clone())
        } else {
            let shown = self.shown.as_ref()?;
            let select = shown
                .selected_entry()
                .filter(|entry| entry.folder.is_empty())
                .map(|entry| entry.name.to_owned());
            (shown.folder.clone(), select)
        };
        Some(self.request(folder, select, true))
    }

    /// A request for `folder`, which selects `select` when its answer comes,
    /// or, `again` (F5), the entry of the folder that it shows that the user
    /// selects meanwhile: a folder of the distribution of its tab where it
    /// mounts the drives, as the drive itself ([`Explorer::set_distribution`]).
    fn request(&mut self, folder: String, select: Option<String>, again: bool) -> Request {
        let folder = self
            .distribution
            .as_ref()
            .and_then(|distribution| distribution.drive_path(&folder))
            .unwrap_or(folder);
        self.tickets += 1;
        let request = Request {
            ticket: Ticket(self.tickets),
            folder,
        };
        self.pending = Some(Pending {
            request: request.clone(),
            select,
            again,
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
        // Read again, the folder keeps the entry that the user selected, also
        // while the entries found below come again; and an entry of the
        // folder that the user selected while it read wins over the one
        // selected when F5 asked, if it is still there.
        let shown_here = self
            .shown
            .as_ref()
            .filter(|shown| shown.folder == pending.request.folder);
        let following = shown_here.is_none_or(|shown| shown.following);
        let moved = shown_here
            .filter(|shown| pending.again && !shown.following)
            .and_then(Shown::selected_entry)
            .filter(|entry| entry.folder.is_empty())
            .map(|entry| entry.name.to_owned());
        let mut shown = Shown {
            folder: pending.request.folder,
            ticket,
            listing,
            failure,
            query: Query::new(&self.filter),
            here: Vec::new(),
            visible: Vec::new(),
            total: 0,
            selected: None,
            following: true,
            below: None,
        };
        shown.show(self.show_hidden, &mut self.matcher);
        let kept = moved
            .and_then(|name| shown.visible_place(&name))
            .or_else(|| pending.select.and_then(|name| shown.visible_place(&name)));
        shown.following = following || kept.is_none();
        shown.selected = kept.or_else(|| shown.first());
        self.shown = Some(shown);
        self.search_below();
        true
    }

    /// Selects the entry at `index` of the ones that it shows: from then on,
    /// the same one stays selected while the ones found below come. Returns
    /// whether the selection changed.
    pub fn select(&mut self, index: usize) -> bool {
        let Some(shown) = &mut self.shown else {
            return false;
        };
        if index >= shown.visible.len() {
            return false;
        }
        shown.following = false;
        if shown.selected == Some(index) {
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
    /// one, which the selection follows from then on. Returns whether it
    /// shows other entries.
    pub fn set_show_hidden(&mut self, show: bool) -> bool {
        if self.show_hidden == show {
            return false;
        }
        self.show_hidden = show;
        let Some(shown) = &mut self.shown else {
            return false;
        };
        let selected = shown.selected_place();
        // The entries found below go, with the search that found them.
        let before = (
            shown.visible.len(),
            shown
                .below
                .as_ref()
                .is_some_and(|below| !below.found.is_empty()),
        );
        shown.show(show, &mut self.matcher);
        self.search_below();
        let Some(shown) = &mut self.shown else {
            return false;
        };
        let kept = selected.and_then(|place| shown.index_of(place));
        shown.following |= kept.is_none();
        shown.selected = match selected {
            Some(place) if !shown.visible.is_empty() => kept.or_else(|| {
                if shown.query.is_empty() {
                    let index = shown.visible.partition_point(
                        |&item| matches!(item, Item::Here(other) if other < place),
                    );
                    Some(index.min(shown.visible.len() - 1))
                } else {
                    shown.first()
                }
            }),
            _ => shown.first(),
        };
        shown.visible.len() != before.0 || before.1
    }

    /// The filter of the folder that it goes to.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// The filter is `filter` now. If it shows the folder that it goes to,
    /// it shows only the entries whose names have the letters of the filter
    /// in order, from the best score down, and selects the best one; or
    /// without letters, all of them, with the same entry selected, or for
    /// one found below, the folder on the way to it; and if it reads that
    /// folder again, it keeps that entry selected when it comes. If it
    /// waits for another folder, it filters that one when it comes; and the
    /// entry that it was going to select there, the folder where it was,
    /// gives way to the best one. Returns whether it shows other entries,
    /// or selects another one.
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
                .filter(|entry| entry.folder.is_empty())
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
    /// folder that it goes to and the filter is another one, and searches
    /// below it: the best entry is selected, or without letters, the one
    /// that was selected. Returns whether they changed.
    fn apply_filter(&mut self) -> bool {
        let Some(shown) = &mut self.shown else {
            return false;
        };
        if shown.left(self.pending.as_ref()) {
            return false;
        }
        let query = Query::new(&self.filter);
        if query == shown.query {
            return false;
        }
        let selected = shown.selected_way();
        shown.query = query;
        shown.show(self.show_hidden, &mut self.matcher);
        self.search_below();
        let Some(shown) = &mut self.shown else {
            return false;
        };
        shown.following = true;
        shown.selected = if shown.query.is_empty() {
            selected.and_then(|place| shown.index_of(place))
        } else {
            None
        }
        .or_else(|| shown.first());
        true
    }

    /// Asks for another search below the folder that it shows, with the
    /// filter, which drops what the one before found; or for none, without
    /// letters, in This PC, or if it could not read the folder.
    fn search_below(&mut self) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        shown.below = None;
        if shown.query.is_empty() || shown.folder == path::THIS_PC || shown.failure.is_some() {
            return;
        }
        self.tickets += 1;
        shown.below = Some(Below::new(Search {
            ticket: Ticket(self.tickets),
            folder: shown.folder.clone(),
            reading: shown.ticket,
            filter: self.filter.clone(),
            show_hidden: self.show_hidden,
        }));
        shown.merge();
    }

    /// The search below the folder that it shows, for its filter, while the
    /// entries that it shows passed it: the platform walks the folders below
    /// and gives back what it finds ([`Explorer::found`]). Another ticket is
    /// another search, and none, that none is needed: without a filter, in
    /// This PC, below a folder that it could not read, or while it waits for
    /// another folder.
    pub fn search(&self) -> Option<&Search> {
        let shown = self.shown.as_ref()?;
        if shown.left(self.pending.as_ref()) {
            return None;
        }
        shown.below.as_ref().map(|below| &below.search)
    }

    /// Takes a part of the answer of the platform to the search of its
    /// ticket: only the answer to the last search counts. The entries found
    /// below go among the ones that it shows, by their scores, the best
    /// [`KEPT`] of them; the best one stays selected, or if the user moved
    /// the selection, the entry that was selected. Returns what it changes
    /// in what it shows: the entries, only the counts, or nothing.
    pub fn found(&mut self, batch: Batch) -> Change {
        let Some(shown) = &mut self.shown else {
            return Change::Nothing;
        };
        if shown.left(self.pending.as_ref()) {
            return Change::Nothing;
        }
        let mark = shown.mark();
        let Some(below) = &mut shown.below else {
            return Change::Nothing;
        };
        if below.search.ticket != batch.ticket {
            return Change::Nothing;
        }
        let counted = (below.searched, below.matched, below.progress)
            != (batch.searched, batch.matched, batch.progress);
        below.searched = batch.searched;
        below.matched = batch.matched;
        below.progress = batch.progress;
        if !below.keep(batch.found) {
            return if counted {
                Change::Counts
            } else {
                Change::Nothing
            };
        }
        shown.merge();
        let found = if shown.following {
            None
        } else {
            mark.and_then(|mark| shown.find(&mark))
        };
        if found.is_none() {
            shown.following = true;
        }
        shown.selected = found.or_else(|| shown.first());
        Change::Entries
    }

    /// How many entries pass the filter, and how many it shows without it,
    /// while the entries that it shows passed it: not without a filter, nor
    /// while it waits for another folder, which starts without one. Both
    /// count the entries below too, as far as the search walked: all the
    /// ones that match, also the ones that it does not keep.
    pub fn filtered(&self) -> Option<(usize, usize)> {
        let shown = self.shown.as_ref()?;
        if shown.query.is_empty() || shown.left(self.pending.as_ref()) {
            return None;
        }
        let (searched, matched) = shown
            .below
            .as_ref()
            .map_or((0, 0), |below| (below.searched, below.matched));
        Some((shown.here.len() + matched, shown.total + searched))
    }

    /// Where the search below the folder is, while the entries that it
    /// shows passed the filter, if it searches below.
    pub fn progress(&self) -> Option<Progress> {
        self.filtered()?;
        Some(self.shown.as_ref()?.below.as_ref()?.progress)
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
        self.shown
            .iter()
            .flat_map(|shown| (0..shown.visible.len()).filter_map(|index| shown.get(index)))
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

    /// The path of the entry that is selected, as [`Explorer::path_of`].
    pub fn selected_path(&self) -> Option<String> {
        self.path_of(self.selected()?)
    }

    /// The path of the entry at `index` of the ones that it shows, also one
    /// found below, unless its name is not valid UTF-16 ([`Kind::lossy`]).
    pub fn path_of(&self, index: usize) -> Option<String> {
        let shown = self.shown.as_ref()?;
        let entry = shown.get(index)?;
        if entry.kind.lossy {
            return None;
        }
        if entry.folder.is_empty() {
            return Some(path::join(&shown.folder, entry.name));
        }
        Some(path::join(
            &path::join(&shown.folder, entry.folder),
            entry.name,
        ))
    }
}
