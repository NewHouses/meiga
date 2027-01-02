//! The changes that the settings page writes in `config.toml` (ADR 0066), and
//! the star of the explorer (ADR 0070).
//!
//! The file is of the user, who may have written it by hand: its comments,
//! its order, its blank lines, its indentation and its line endings stay as
//! they are. A change touches one key: it puts another value where the old
//! one is, adds a line with the key, or takes its line out; or it puts a text
//! at the end of the array of the key, or takes it out of there, and leaves
//! the other items as they are, with their comments.
//!
//! ```toml
//! [appearance]
//! theme = "fraga"  # the one of the forest    <- only "fraga" changes
//! # Its size, from 6 to 72 points.
//! #size = 12
//! size = 14                                   <- a new key, below its comment
//! ```
//!
//! A new key goes, in this order, below the commented line that has it, as
//! the ones of the example of meiga; below the last key of its table; or
//! below the header of the table. A table that the file does not have goes at
//! its end. The file may also write the table as an inline one,
//! `appearance = { size = 12 }`, or with dotted keys, `appearance.size = 12`:
//! the new key goes there in the same way. A new item of an array goes in a
//! line of its own if the last one has its line to itself, and otherwise
//! after it.
//!
//! There is no parser of its own here: the one of the `toml` crate says
//! where each key and each value are. And no change is trusted: the new file
//! is read again, and has to say what the old one said, but for that key,
//! which has to say the new value ([`Edit::holds`]). So a commented line that
//! is in fact inside a string of several lines, for one, takes no key: the
//! next place is tried and, if none is right, the file stays as it is, and
//! the user is told.

#[cfg(test)]
mod tests;

use std::fmt;
use std::ops::Range;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use super::{BOM, Key, MAX_SIZE, Problem, Value, position, table_of, text_of};
use crate::language;
use crate::phrase;
use crate::shortcut::Chord;

/// Which key of the file a change is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A key that is in no table, such as `max_fps`.
    Root(&'static str),
    /// A key of a table, such as `size` in `[appearance]`.
    In(&'static str, &'static str),
    /// The shortcut of a chord, in `[shortcuts]`: the file can write a chord
    /// in many ways, `ctrl+shift+t` or `Shift + Ctrl + T`, and by mistake
    /// more than once. The first one is the one that counts.
    Shortcut(Chord),
}

/// A change of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub place: Place,
    pub effect: Effect,
}

/// What a change does to its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The key has this value, as TOML writes it.
    Set(String),
    /// The key goes out of the file.
    Remove,
    /// The array of the key has this text too, at its end, unless it has it
    /// already. Without the key, the array is a new one.
    Add(String),
    /// The array of the key does not have this text any more.
    Take(String),
}

/// What a change does with the text: this range of it becomes this other
/// text.
type Splice = (Range<usize>, String);

/// The contents of the file after `edits`, one after the other, over
/// `bytes`, its contents now. If the file is not TOML, or if one of the
/// changes has no place in it, none is done.
pub fn apply(bytes: &[u8], edits: &[Edit]) -> Result<Vec<u8>, Problem> {
    let mut text = text_of(bytes)?.to_owned();
    for edit in edits {
        text = edit.apply(&text)?;
    }
    let mark: &[u8] = if bytes.starts_with(BOM) { BOM } else { b"" };
    let edited = [mark, text.as_bytes()].concat();
    if edited.len() > MAX_SIZE {
        return Err(Problem::new(
            None,
            language::pick(
                "the file would have more than 1 MiB",
                "o ficheiro tería máis de 1 MiB",
            ),
        ));
    }
    Ok(edited)
}

impl Place {
    /// The name of its table, if it is in one.
    const fn table(self) -> Option<&'static str> {
        match self {
            Self::Root(_) => None,
            Self::In(table, _) => Some(table),
            Self::Shortcut(_) => Some("shortcuts"),
        }
    }

    /// Whether `key`, a key of its table, is the one of this place.
    fn is(self, key: &str) -> bool {
        match self {
            Self::Root(name) | Self::In(_, name) => key == name,
            Self::Shortcut(chord) => Chord::parse(key) == Ok(chord),
        }
    }

    /// The key as a new line writes it: a chord goes between quotes, because
    /// of its `+`.
    fn written(self) -> Option<String> {
        match self {
            Self::Root(name) | Self::In(_, name) => Some(name.to_owned()),
            Self::Shortcut(chord) => chord.written().map(|chord| format!("\"{chord}\"")),
        }
    }

    /// The key of this place in the file, and its value: of the shortcuts of
    /// a chord, the first one.
    fn find<'t, 'i>(self, root: &'t DeTable<'i>) -> Option<(&'t Key<'i>, &'t Value<'i>)> {
        let table = match self.table() {
            Some(name) => table_named(root, name)?.1,
            None => root,
        };
        table
            .iter()
            .filter(|(key, _)| self.is(key.get_ref()))
            .min_by_key(|(key, _)| key.span().start)
    }
}

impl Edit {
    /// `text` after this change.
    fn apply(&self, text: &str) -> Result<String, Problem> {
        let root = table_of(text)?;
        let root = root.get_ref();
        let edited = match &self.effect {
            Effect::Set(value) => self.set(text, root, value),
            Effect::Remove => self.remove(text),
            Effect::Add(item) => self.add(text, root, item),
            Effect::Take(item) => self.take(text, item),
        };
        edited.ok_or_else(|| {
            // Where the key is, or else the table where it would go.
            let table = || Some(table_value(root, self.place.table()?)?.span());
            let span = self.place.find(root).map(|(key, _)| key.span());
            let what = match self.place {
                Place::Root(name) | Place::In(_, name) => format!("`{name}`"),
                Place::Shortcut(chord) => phrase!("the shortcut {chord}", "o atallo {chord}"),
            };
            Problem::new(
                span.or_else(table).map(|span| position(text, span.start)),
                phrase!(
                    "meiga cannot change {what} here: change it in the file",
                    "meiga non pode cambiar {what} eiquí: cámbiao no ficheiro"
                ),
            )
        })
    }

    /// `text` with `value` in the key: where its value is, or in the first
    /// place for a new key that is right.
    fn set(&self, text: &str, root: &DeTable<'_>, value: &str) -> Option<String> {
        let places = match self.place.find(root) {
            Some((_, old)) => vec![(old.span(), value.to_owned())],
            None => self.places(text, root, value)?,
        };
        places
            .into_iter()
            .map(|(range, new)| splice(text, range, &new))
            .find(|edited| self.holds(text, root, edited))
    }

    /// `text` without the key: a chord that the file has more than once goes
    /// away from all its places. A key that is not there leaves the text as
    /// it is.
    fn remove(&self, text: &str) -> Option<String> {
        let old = table_of(text).ok()?;
        let mut edited = text.to_owned();
        loop {
            let next = {
                let root = table_of(&edited).ok()?;
                let root = root.get_ref();
                let Some((key, value)) = self.place.find(root) else {
                    break;
                };
                let inline = self
                    .place
                    .table()
                    .and_then(|name| table_value(root, name))
                    .is_some_and(|table| is_inline(&edited, table));
                let range = if inline {
                    item(&edited, key.span().start, value.span().end)
                } else {
                    line(&edited, key.span().start, value.span().end)
                };
                splice(&edited, range, "")
            };
            edited = next;
        }
        self.holds(text, old.get_ref(), &edited).then_some(edited)
    }

    /// `text` with `item` at the end of the array of the key, unless the array
    /// has it already; without the key, as a new one. `None` if the key has
    /// another kind of value.
    fn add(&self, text: &str, root: &DeTable<'_>, item: &str) -> Option<String> {
        let new = Quoted(item).to_string();
        let Some((_, value)) = self.place.find(root) else {
            return self.set(text, root, &format!("[{new}]"));
        };
        let items = items(value)?;
        if items.iter().any(|other| is_text(other, item)) {
            return Some(text.to_owned());
        }
        let last = items.last().map(Spanned::span);
        let (range, new) = next_item(text, &value.span(), last, &new);
        let edited = splice(text, range, &new);
        self.holds(text, root, &edited).then_some(edited)
    }

    /// `text` without `item` in the array of the key, as many times as it has
    /// it. An array without it, or a key that is not there, leaves the text as
    /// it is.
    fn take(&self, text: &str, item: &str) -> Option<String> {
        let old = table_of(text).ok()?;
        let mut edited = text.to_owned();
        loop {
            let next = {
                let root = table_of(&edited).ok()?;
                let Some((_, value)) = self.place.find(root.get_ref()) else {
                    break;
                };
                let Some(found) = items(value)?.iter().find(|other| is_text(other, item)) else {
                    break;
                };
                let (array, span) = (value.span(), found.span());
                // Its line; or it with its comma; or, if that one is not there,
                // but in a comment, only it.
                let with_comma = self::item(&edited, span.start, span.end);
                let places = [
                    own_line(&edited, &array, &span),
                    Some(with_comma),
                    Some(span),
                ];
                places
                    .into_iter()
                    .flatten()
                    .map(|range| splice(&edited, range, ""))
                    .find(|next| table_of(next).is_ok())?
            };
            edited = next;
        }
        self.holds(text, old.get_ref(), &edited).then_some(edited)
    }

    /// Where a new key with `value` can go, from the best place to the last
    /// one: none if what the file has with the name of its table is not a
    /// table.
    fn places(&self, text: &str, root: &DeTable<'_>, value: &str) -> Option<Vec<Splice>> {
        let key = self.place.written()?;
        let name = self.place.table();
        let new = format!("{key} = {value}");
        let newline = newline(text);
        // At the end of the file, after a blank line, with the header of its
        // table.
        let at_the_end = |name: &str| {
            let is_apart = text.is_empty() || text.ends_with("\n\n") || text.ends_with("\n\r\n");
            let blank = if is_apart { "" } else { newline };
            let new = format!("{blank}[{name}]{newline}{new}");
            new_line(text, text.len(), &new, newline)
        };
        let (range, table, first) = match name {
            None => {
                // The keys that are in no table end with the first header.
                let range = 0..next_header(text, root, 0);
                (range, root, start(text, newline, &new))
            }
            Some(name) => {
                let Some(found) = table_value(root, name) else {
                    return Some(vec![at_the_end(name)]);
                };
                let span = found.span();
                let (_, table) = table_named(root, name)?;
                if is_inline(text, found) {
                    // After its last key, or in the empty table.
                    let at = last_end(table, &span);
                    let new = match at {
                        Some(_) => format!(", {new}"),
                        None => format!(" {new} "),
                    };
                    let at = at.unwrap_or(span.start + 1);
                    return Some(vec![(at..at, new)]);
                }
                if !text[span.clone()].starts_with('[') {
                    // With dotted keys, or only with headers of tables that
                    // are in it, and then the table has none yet.
                    let last = last_end(table, &(0..next_header(text, root, 0)));
                    let below = last.map(|end| {
                        let indent = indent(text, end);
                        let new = format!("{indent}{name}.{new}");
                        new_line(text, next_line(text, end), &new, newline)
                    });
                    return Some(below.into_iter().chain([at_the_end(name)]).collect());
                }
                let header = next_line(text, span.end);
                let range = header..next_header(text, root, span.end);
                // Below the header and the comments that follow it.
                let below = text[header..range.end]
                    .split_inclusive('\n')
                    .take_while(|line| line.trim_start().starts_with('#'))
                    .map(str::len)
                    .sum::<usize>();
                let first = new_line(text, header + below, &new, newline);
                (range, table, first)
            }
        };
        // Below its commented line, and below the last key of the table, with
        // their indentation.
        let commented = match self.place {
            Place::Root(name) | Place::In(_, name) => comment_with(text, &range, name),
            Place::Shortcut(_) => None,
        };
        let last = last_end(table, &range);
        let below = |place: Option<usize>| {
            place.map(|at| {
                let new = format!("{}{new}", indent(text, at));
                new_line(text, next_line(text, at), &new, newline)
            })
        };
        Some(
            [below(commented), below(last), Some(first)]
                .into_iter()
                .flatten()
                .collect(),
        )
    }

    /// What the key has after this change over `text`, the file of `root`, as
    /// TOML writes it: `None` if it is not there.
    fn outcome(&self, text: &str, root: &DeTable<'_>) -> Option<String> {
        let value = self.place.find(root).map(|(_, value)| value);
        let old = value.and_then(items).unwrap_or_default().iter();
        // Each item as the file writes it.
        let written = |item: &Value<'_>| text[item.span()].to_owned();
        let array = |items: Vec<String>| format!("[{}]", items.join(", "));
        match &self.effect {
            Effect::Set(value) => Some(value.clone()),
            Effect::Remove => None,
            Effect::Add(item) => {
                let has = old.clone().any(|other| is_text(other, item));
                let new = (!has).then(|| Quoted(item).to_string());
                Some(array(old.map(written).chain(new).collect()))
            }
            Effect::Take(item) => {
                let others = old.filter(|other| !is_text(other, item));
                value.map(|_| array(others.map(written).collect()))
            }
        }
    }

    /// Whether `edited` says the same as `text`, the file of `old`, but for
    /// the key of this change, which has what the change gives it, or is not
    /// there.
    fn holds(&self, text: &str, old: &DeTable<'_>, edited: &str) -> bool {
        let Ok(new) = table_of(edited) else {
            return false;
        };
        let new = new.get_ref();
        let found = self.place.find(new).map(|(_, value)| value);
        let is_new = match (self.outcome(text, old), found) {
            (None, None) => true,
            (Some(value), Some(found)) => {
                let wanted = format!("value = {value}");
                table_of(&wanted).is_ok_and(|wanted| {
                    let mut wanted = wanted.get_ref().values();
                    wanted.next().is_some_and(|wanted| same(wanted, found))
                })
            }
            _ => false,
        };
        let same_rest = match self.place.table() {
            None => same_table(old, new, |key| self.place.is(key)),
            Some(name) => {
                let empty = DeTable::new();
                let inside = |root| match table_value(root, name) {
                    Some(_) => table_named(root, name).map(|(_, table)| table),
                    None => Some(&empty),
                };
                same_table(old, new, |key| key == name)
                    && inside(old)
                        .zip(inside(new))
                        .is_some_and(|(old, new)| same_table(old, new, |key| self.place.is(key)))
            }
        };
        is_new && same_rest
    }
}

/// What the file has with this name, in no table.
fn table_value<'t, 'i>(root: &'t DeTable<'i>, name: &str) -> Option<&'t Value<'i>> {
    root.iter()
        .find(|(key, _)| key.get_ref().as_ref() == name)
        .map(|(_, value)| value)
}

/// The table with this name, and where it is.
fn table_named<'t, 'i>(
    root: &'t DeTable<'i>,
    name: &str,
) -> Option<(Range<usize>, &'t DeTable<'i>)> {
    let value = table_value(root, name)?;
    match value.get_ref() {
        DeValue::Table(table) => Some((value.span(), table)),
        _ => None,
    }
}

/// The items of `value`, if it is an array.
fn items<'t, 'i>(value: &'t Value<'i>) -> Option<&'t [Value<'i>]> {
    match value.get_ref() {
        DeValue::Array(items) => Some(items),
        _ => None,
    }
}

/// Whether `value` is the string `text`, however the file writes it.
fn is_text(value: &Value<'_>, text: &str) -> bool {
    matches!(value.get_ref(), DeValue::String(string) if string == text)
}

/// Whether `value` is a table between braces.
fn is_inline(text: &str, value: &Value<'_>) -> bool {
    matches!(value.get_ref(), DeValue::Table(_)) && text[value.span()].starts_with('{')
}

/// Whether two values say the same, wherever they are.
fn same(a: &Value<'_>, b: &Value<'_>) -> bool {
    match (a.get_ref(), b.get_ref()) {
        (DeValue::String(a), DeValue::String(b)) => a == b,
        (DeValue::Integer(a), DeValue::Integer(b)) => {
            a.as_str() == b.as_str() && a.radix() == b.radix()
        }
        (DeValue::Float(a), DeValue::Float(b)) => a.as_str() == b.as_str(),
        (DeValue::Boolean(a), DeValue::Boolean(b)) => a == b,
        (DeValue::Datetime(a), DeValue::Datetime(b)) => a == b,
        (DeValue::Array(a), DeValue::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same(a, b))
        }
        (DeValue::Table(a), DeValue::Table(b)) => same_table(a, b, |_| false),
        _ => false,
    }
}

/// Whether two tables have the same keys with the same values, but for the
/// keys that `skip` leaves out. A table gives its keys in the order of their
/// text.
fn same_table(a: &DeTable<'_>, b: &DeTable<'_>, skip: impl Fn(&str) -> bool) -> bool {
    let mut a = a.iter().filter(|(key, _)| !skip(key.get_ref()));
    let mut b = b.iter().filter(|(key, _)| !skip(key.get_ref()));
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some((a, x)), Some((b, y))) if a.get_ref() == b.get_ref() && same(x, y) => {}
            _ => return false,
        }
    }
}

/// Where the next header after `from` starts, `[table]` or `[[table]]`, or
/// the end of the text without one.
fn next_header(text: &str, root: &DeTable<'_>, from: usize) -> usize {
    fn next(text: &str, table: &DeTable<'_>, from: usize, first: &mut usize) {
        let mut see = |value: &Value<'_>| {
            if let DeValue::Table(table) = value.get_ref() {
                let start = value.span().start;
                if start >= from && text[value.span()].starts_with('[') {
                    *first = start.min(*first);
                }
                next(text, table, from, first);
            }
        };
        for (_, value) in table {
            match value.get_ref() {
                DeValue::Array(items) => items.iter().for_each(&mut see),
                _ => see(value),
            }
        }
    }
    let mut first = text.len();
    next(text, root, from, &mut first);
    first
}

/// Where the last value that `table`, or a table in it, has in `range` ends.
fn last_end(table: &DeTable<'_>, range: &Range<usize>) -> Option<usize> {
    table
        .iter()
        .filter_map(|(_, value)| {
            let span = value.span();
            let own = (range.start <= span.start && span.end <= range.end).then_some(span.end);
            // The place of a table of dotted keys is its name in the first
            // one: its values come after it.
            match value.get_ref() {
                DeValue::Table(table) => last_end(table, range).max(own),
                _ => own,
            }
        })
        .max()
}

/// Where the last commented line of `range` that has `key`, as `#size = 12`,
/// starts.
fn comment_with(text: &str, range: &Range<usize>, key: &str) -> Option<usize> {
    let has = |line: &str| {
        line.trim_start()
            .strip_prefix('#')
            .and_then(|line| line.trim_start().strip_prefix(key))
            .is_some_and(|line| line.trim_start().starts_with('='))
    };
    let mut at = range.start;
    let mut last = None;
    for line in text[range.clone()].split_inclusive('\n') {
        if has(line) {
            last = Some(at);
        }
        at += line.len();
    }
    last
}

/// Where a key that is in no table goes in a file without any: at the start,
/// or below the comment of the whole file, the one with a blank line after
/// it; and with a blank line between it and the rest.
fn start(text: &str, newline: &str, new: &str) -> Splice {
    let comment: usize = text
        .split_inclusive('\n')
        .take_while(|line| line.trim_start().starts_with('#'))
        .map(str::len)
        .sum();
    let is_blank = |at: usize| text[at..next_line(text, at)].trim().is_empty();
    // The end of a file that is only a comment counts as a blank line.
    let at = if comment > 0 && is_blank(comment) {
        next_line(text, comment)
    } else {
        0
    };
    let (range, mut new) = new_line(text, at, new, newline);
    if !is_blank(at) {
        new.push_str(newline);
    }
    (range, new)
}

/// `new` as a line of its own at `at`, where a line starts or the text ends.
fn new_line(text: &str, at: usize, new: &str, newline: &str) -> Splice {
    // The last line may have no line ending.
    let before = &text[..at];
    let ending = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        newline
    };
    (at..at, format!("{ending}{new}{newline}"))
}

/// The key and the value from `start` to `end`, which have their line to
/// themselves: all the line, or, if a comment follows, up to it, because the
/// comment is of the user.
fn line(text: &str, start: usize, end: usize) -> Range<usize> {
    let from = line_start(text, start);
    let next = next_line(text, end);
    let rest = &text[end..next];
    let blanks = rest.len() - rest.trim_start().len();
    if rest.trim().is_empty() {
        from..next
    } else {
        from..end + blanks
    }
}

/// `new`, a new item, at the end of the array that is `array` in `text`, whose
/// last item is `last`: in a line of its own, below the last one, if that one
/// has its line to itself; and otherwise after it.
fn next_item(text: &str, array: &Range<usize>, last: Option<Range<usize>>, new: &str) -> Splice {
    let Some(last) = last else {
        // The first one goes right after the bracket.
        let at = array.start + 1;
        return (at..at, new.to_owned());
    };
    let next = next_line(text, last.end);
    if !starts_line(text, array, &last) || next >= array.end {
        return (last.end..last.end, format!(", {new}"));
    }
    // With a comma after it if the last one has it, as the user writes them.
    let rest = &text[last.end..next];
    let (before, after) = if rest.trim_start().starts_with(',') {
        ("", ",")
    } else {
        (",", "")
    };
    let (indent, newline) = (indent(text, last.start), newline(text));
    let below = format!("{before}{rest}{indent}{new}{after}{newline}");
    (last.end..next, below)
}

/// The line of the item that is `item` in `text`, in the array that is
/// `array`, if it has it to itself: all of it, or, if a comment follows, up
/// to the comment, which is of the user.
fn own_line(text: &str, array: &Range<usize>, item: &Range<usize>) -> Option<Range<usize>> {
    let next = next_line(text, item.end);
    if !starts_line(text, array, item) || next >= array.end {
        return None;
    }
    let rest = text[item.end..next].trim_start();
    let rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
    if rest.is_empty() {
        Some(line_start(text, item.start)..next)
    } else if rest.starts_with('#') {
        Some(item.start..next - rest.len())
    } else {
        None
    }
}

/// Whether the item that is `item` in `text` is the first thing of its line,
/// which is not the one of the bracket of its array, `array`.
fn starts_line(text: &str, array: &Range<usize>, item: &Range<usize>) -> bool {
    let start = line_start(text, item.start);
    start > array.start && text[start..item.start].trim().is_empty()
}

/// The key and the value from `start` to `end`, which are in an inline
/// table, or the item of an array, with the comma that goes with them.
fn item(text: &str, start: usize, end: usize) -> Range<usize> {
    let after = &text[end..];
    let blanks = after.len() - after.trim_start().len();
    if let Some(rest) = after[blanks..].strip_prefix(',') {
        let next = rest.len() - rest.trim_start().len();
        return start..end + blanks + 1 + next;
    }
    match text[..start].trim_end().strip_suffix(',') {
        Some(before) => before.len()..end,
        None => start..end + blanks,
    }
}

/// Where the line of the byte at `at` starts.
fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |newline| newline + 1)
}

/// Where the line after the one of the byte at `at` starts, or the end of
/// the text.
fn next_line(text: &str, at: usize) -> usize {
    text[at..]
        .find('\n')
        .map_or(text.len(), |newline| at + newline + 1)
}

/// The blanks at the start of the line of the byte at `at`.
fn indent(text: &str, at: usize) -> &str {
    let line = &text[line_start(text, at)..];
    let blanks = line.len() - line.trim_start_matches([' ', '\t']).len();
    &line[..blanks]
}

/// The line ending of the text: the one of its first line.
fn newline(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if text[..at].ends_with('\r') => "\r\n",
        _ => "\n",
    }
}

/// `text` with `new` in place of `range`.
fn splice(text: &str, range: Range<usize>, new: &str) -> String {
    [&text[..range.start], new, &text[range.end..]].concat()
}

/// A text as a string of TOML: between double quotes if it needs no escape;
/// between single quotes, a literal string, if it has no single quote nor
/// control character, as a path of Windows; and otherwise between double
/// quotes, with its escapes.
pub struct Quoted<'a>(pub &'a str);

impl fmt::Display for Quoted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.0;
        if !text.contains(['"', '\\']) && !text.contains(char::is_control) {
            return write!(f, "\"{text}\"");
        }
        if !text.contains('\'') && !text.contains(char::is_control) {
            return write!(f, "'{text}'");
        }
        f.write_str("\"")?;
        for c in text.chars() {
            match c {
                '"' => f.write_str("\\\"")?,
                '\\' => f.write_str("\\\\")?,
                '\u{8}' => f.write_str("\\b")?,
                '\t' => f.write_str("\\t")?,
                '\n' => f.write_str("\\n")?,
                '\u{c}' => f.write_str("\\f")?,
                '\r' => f.write_str("\\r")?,
                // The control characters, the ones of C0 and C1 and DEL, all
                // below U+00A0: four digits are enough.
                c if c.is_control() => write!(f, "\\u{:04X}", u32::from(c))?,
                c => write!(f, "{c}")?,
            }
        }
        f.write_str("\"")
    }
}
