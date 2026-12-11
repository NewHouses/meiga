//! Tries the model of the tabs by hand: reads commands, one per line, and
//! shows the tab bar as text after each one. There is no window and no
//! program in the tabs, only the logic that decides their order, their
//! groups and which one is active.
//!
//! ```text
//! cargo run -p meiga-core --example tabs
//! ```
//!
//! Each tab gets a name, `a`, `b`, `c`…, in the order in which it opened, and
//! the bar shows the active tab between brackets: `a [b] c`. The tabs of a
//! group go between parentheses, after its colour and its name, if it has
//! one: `a (blue "logs": [b] c)`. A collapsed group goes between braces, with
//! only the active tab, if it is in it, and how many tabs it hides:
//! `{blue "logs": [b] +1}`. The commands:
//!
//! - `new` opens a tab at the end and activates it, as the button + does;
//! - `dup TAB` opens a tab right after a tab, in its group, which expands if
//!   it is collapsed, and activates it, as *Duplicate tab*;
//! - `close TAB` closes a tab; closing the only one closes the window, and
//!   the example ends;
//! - `move TAB POSITION` moves a tab, counting the positions from 1;
//! - `place TAB POSITION [OTHER]` moves a tab and puts it in the group of
//!   another tab, or in none without it, as the pointer does when it drags
//!   it on the bar, which chooses its group from where it leans;
//! - `activate TAB`, `next` and `previous` activate a tab;
//! - `group TAB` puts a tab in a new group; `join TAB OTHER` puts it in the
//!   group of another tab; and `leave TAB` takes it out of its group;
//! - `ungroup TAB`, `closegroup TAB`, `rename TAB [NAME]`, `color TAB COLOR`,
//!   `collapse TAB`, `expand TAB` and `movegroup TAB POSITION` change the
//!   group of a tab;
//! - `help` shows the commands, and `quit` ends.
//!
//! The commands can also come from a pipe. Then each one is shown after the
//! prompt, so that the output reads as a session.

use std::io::{self, BufRead, IsTerminal, Write};

use meiga_core::model::{Close, Error, GroupClose, GroupColor, GroupId, Tab, TabId, Window};

const HELP: &str =
    "Commands: new, dup TAB, close TAB, move TAB POSITION, place TAB POSITION [OTHER],
activate TAB, next, previous, group TAB, join TAB OTHER, leave TAB, ungroup TAB,
closegroup TAB, rename TAB [NAME], color TAB COLOR, collapse TAB, expand TAB,
movegroup TAB POSITION, help, quit.
TAB is the name of a tab, POSITION counts the tabs from 1, and the commands of a group
name one of its tabs. The colours: blue, purple, pink, red, orange, yellow, green and cyan.";

/// What to show after a command.
enum Outcome {
    /// The bar.
    Bar,
    /// A message.
    Message(String),
    /// Nothing.
    Nothing,
    /// A last message, if any, and the example ends.
    End(String),
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let piped = !stdin.is_terminal();
    let mut out = io::stdout().lock();
    let mut names = Names::default();
    let mut window = Window::new(names.fresh());
    writeln!(out, "{HELP}")?;
    writeln!(out, "{}", bar(&window))?;
    let mut lines = stdin.lock().lines();
    loop {
        if !piped {
            write!(out, "> ")?;
            out.flush()?;
        }
        let Some(line) = lines.next().transpose()? else {
            break;
        };
        if piped {
            writeln!(out, "> {line}")?;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        match run(&mut window, &mut names, &words) {
            Outcome::Bar => writeln!(out, "{}", bar(&window))?,
            Outcome::Message(message) => writeln!(out, "{message}")?,
            Outcome::Nothing => {}
            Outcome::End(message) => {
                if !message.is_empty() {
                    writeln!(out, "{message}")?;
                }
                break;
            }
        }
    }
    Ok(())
}

fn run(window: &mut Window<String>, names: &mut Names, words: &[&str]) -> Outcome {
    match words {
        [] => Outcome::Nothing,
        ["new"] => {
            let id = window.open(names.fresh());
            answer(window.activate(id).map(|_| ()))
        }
        ["dup", name] => {
            let Some(id) = find(window, name) else {
                return no_tab(name);
            };
            match window.open_after(id, names.fresh()) {
                Ok(copy) => answer(window.activate(copy).map(|_| ())),
                Err(error) => Outcome::Message(error.to_string()),
            }
        }
        ["close", name] => {
            let Some(id) = find(window, name) else {
                return no_tab(name);
            };
            match window.close(id) {
                Ok(Close::Removed { .. }) => Outcome::Bar,
                Ok(Close::LastTab) => Outcome::End(format!(
                    "{name} is the only tab: the window closes with it."
                )),
                Err(error) => Outcome::Message(error.to_string()),
            }
        }
        ["move", name, position] => {
            let Some(id) = find(window, name) else {
                return no_tab(name);
            };
            let Some(position) = place(position) else {
                return no_position(position);
            };
            match window.move_tab(id, position - 1) {
                Err(Error::OutOfRange { count, .. }) => out_of_range(position, count),
                result => answer(result),
            }
        }
        ["place", name, position, others @ ..] if others.len() <= 1 => {
            let Some(id) = find(window, name) else {
                return no_tab(name);
            };
            let Some(position) = place(position) else {
                return no_position(position);
            };
            let group = match others.first() {
                Some(other) => match group_of(window, other) {
                    Ok(group) => Some(group),
                    Err(outcome) => return outcome,
                },
                None => None,
            };
            match window.move_tab_into(id, position - 1, group) {
                Err(Error::OutOfRange { count, .. }) => out_of_range(position, count),
                Err(Error::SplitsGroup { .. }) => {
                    Outcome::Message(format!("Position {position} is inside another group."))
                }
                Err(Error::ApartFromGroup { .. }) => Outcome::Message(format!(
                    "Position {position} is apart from the other tabs of that group."
                )),
                result => answer(result),
            }
        }
        ["activate", name] => match find(window, name) {
            Some(id) => answer(window.activate(id).map(|_| ())),
            None => no_tab(name),
        },
        ["next"] => {
            let _ = window.activate_next();
            Outcome::Bar
        }
        ["previous"] => {
            let _ = window.activate_previous();
            Outcome::Bar
        }
        ["group", name] => match find(window, name) {
            Some(id) => answer(window.new_group(id).map(|_| ())),
            None => no_tab(name),
        },
        ["join", name, other] => {
            let Some(id) = find(window, name) else {
                return no_tab(name);
            };
            match group_of(window, other) {
                Ok(group) => answer(window.add_to_group(id, group)),
                Err(outcome) => outcome,
            }
        }
        ["leave", name] => match find(window, name) {
            Some(id) => answer(window.remove_from_group(id)),
            None => no_tab(name),
        },
        ["ungroup", name] => with_group(window, name, Window::ungroup),
        ["closegroup", name] => match group_of(window, name) {
            Ok(group) => match window.close_group(group) {
                Ok(GroupClose::Removed(_)) => Outcome::Bar,
                Ok(GroupClose::AllTabs) => {
                    Outcome::Message("The group has all the tabs: nothing closes.".to_owned())
                }
                Err(error) => Outcome::Message(error.to_string()),
            },
            Err(outcome) => outcome,
        },
        ["rename", name, words @ ..] => {
            let text = words.join(" ");
            with_group(window, name, |window, group| {
                window.rename_group(group, text)
            })
        }
        ["color", name, color] => match GroupColor::from_name(color) {
            Some(color) => with_group(window, name, |window, group| {
                window.recolor_group(group, color)
            }),
            None => Outcome::Message(format!(
                "{color} is not a colour: blue, purple, pink, red, orange, yellow, green or cyan."
            )),
        },
        ["collapse", name] => with_group(window, name, Window::collapse_group),
        ["expand", name] => with_group(window, name, Window::expand_group),
        ["movegroup", name, position] => {
            let group = match group_of(window, name) {
                Ok(group) => group,
                Err(outcome) => return outcome,
            };
            let Some(position) = place(position) else {
                return no_position(position);
            };
            match window.move_group(group, position - 1) {
                Err(Error::GroupOutOfRange { last, .. }) => Outcome::Message(format!(
                    "There is no position {position} for the group: it can start from 1 to {}.",
                    last + 1
                )),
                Err(Error::SplitsGroup { .. }) => {
                    Outcome::Message(format!("Position {position} is inside another group."))
                }
                result => answer(result),
            }
        }
        ["help"] => Outcome::Message(HELP.to_owned()),
        ["quit"] => Outcome::End(String::new()),
        _ => Outcome::Message(format!(
            "I do not understand \"{}\".\n{HELP}",
            words.join(" ")
        )),
    }
}

fn answer(result: Result<(), Error>) -> Outcome {
    match result {
        Ok(()) => Outcome::Bar,
        Err(error) => Outcome::Message(error.to_string()),
    }
}

fn find(window: &Window<String>, name: &str) -> Option<TabId> {
    window
        .tabs()
        .iter()
        .find(|tab| tab.content() == name)
        .map(Tab::id)
}

/// The group of the tab `name`.
fn group_of(window: &Window<String>, name: &str) -> Result<GroupId, Outcome> {
    let Some(tab) = window.tabs().iter().find(|tab| tab.content() == name) else {
        return Err(no_tab(name));
    };
    tab.group()
        .ok_or_else(|| Outcome::Message(format!("{name} is not in a group.")))
}

/// Changes the group of the tab `name`.
fn with_group(
    window: &mut Window<String>,
    name: &str,
    change: impl FnOnce(&mut Window<String>, GroupId) -> Result<(), Error>,
) -> Outcome {
    match group_of(window, name) {
        Ok(group) => answer(change(window, group)),
        Err(outcome) => outcome,
    }
}

/// A position, counted from 1.
fn place(text: &str) -> Option<usize> {
    text.parse::<usize>().ok().filter(|&position| position > 0)
}

fn no_tab(name: &str) -> Outcome {
    Outcome::Message(format!("There is no tab {name}."))
}

fn no_position(text: &str) -> Outcome {
    Outcome::Message(format!(
        "{text} is not a position: they count the tabs from 1."
    ))
}

fn out_of_range(position: usize, count: usize) -> Outcome {
    let tabs = if count == 1 { "tab" } else { "tabs" };
    Outcome::Message(format!(
        "There is no position {position}: the bar has {count} {tabs}."
    ))
}

/// The tab bar as text, with the active tab between brackets and the groups
/// between parentheses, or between braces if they are collapsed.
fn bar(window: &Window<String>) -> String {
    let active = window.active().id();
    let label = |tab: &Tab<String>| {
        if tab.id() == active {
            format!("[{}]", tab.content())
        } else {
            tab.content().clone()
        }
    };
    let tabs = window.tabs();
    let mut words = Vec::new();
    let mut index = 0;
    while index < tabs.len() {
        let tab = &tabs[index];
        let Some(group) = tab.group().and_then(|group| window.group(group)) else {
            words.push(label(tab));
            index += 1;
            continue;
        };
        let range = window.group_range(group.id()).unwrap_or(index..index + 1);
        let mut inside: Vec<String> = tabs[range.clone()]
            .iter()
            .filter(|tab| window.is_in_bar(tab.id()))
            .map(label)
            .collect();
        let hidden = range.len() - inside.len();
        if hidden > 0 {
            inside.push(format!("+{hidden}"));
        }
        let mut header = group.color().name().to_owned();
        if !group.name().is_empty() {
            header.push_str(&format!(" \"{}\"", group.name()));
        }
        let (open, close) = if group.is_collapsed() {
            ('{', '}')
        } else {
            ('(', ')')
        };
        words.push(format!("{open}{header}: {}{close}", inside.join(" ")));
        index = range.end;
    }
    words.join(" ")
}

/// The names of the tabs, in the order in which they open: `a` to `z`, then
/// `aa`, `ab`…
#[derive(Default)]
struct Names {
    opened: usize,
}

impl Names {
    fn fresh(&mut self) -> String {
        let mut number = self.opened;
        self.opened += 1;
        let mut name = String::new();
        loop {
            name.insert(0, char::from(b'a' + (number % 26) as u8));
            if number < 26 {
                return name;
            }
            number = number / 26 - 1;
        }
    }
}
