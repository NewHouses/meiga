//! The saved session, `session.toml` (ADR 0049): what meiga keeps of its
//! window to open it again as it was (subphase 7.2). Where the window is,
//! and the dots per inch of its monitor; its tabs, in the order of the tab
//! bar, with what each one runs, its name, its folder, the home folder of
//! Linux of its shell and its group; the groups; and the active tab.
//!
//! ```toml
//! version = 2
//!
//! [window]
//! x = 104
//! y = 64
//! width = 1280
//! height = 800
//! dpi = 144
//! maximized = false
//! active = 2
//!
//! [[group]]
//! name = "web"
//! color = "blue"
//! collapsed = false
//!
//! [[tab]]
//! profile = "PowerShell"
//! folder = 'C:\Users\ana\src\meiga'
//!
//! [[tab]]
//! profile = "PowerShell"
//! name = "build"
//! folder = 'C:\Users\ana\src\web'
//! group = 1
//!
//! [[tab]]
//! profile = "Ubuntu"
//! folder = "/home/ana/web"
//! distribution = "Ubuntu"
//! home = "/home/ana"
//! group = 1
//!
//! [[tab]]
//! command = "vim notas.txt"
//! ```
//!
//! meiga writes the file itself, without serde ([`Session::to_toml`]): each
//! text goes between double quotes if it needs no escape, as a name; between
//! single quotes if it has no single quote nor control character, as a path
//! of Windows, without doubled backslashes; and otherwise between double
//! quotes, with its escapes. The numbers of `active` and `group` count the
//! tabs and the groups from 1. meiga reads the file with the parser of the
//! `toml` crate ([`parse`]), and checks all of it: a file with anything
//! wrong is refused whole, with the first problem, and its line and column.
//!
//! The file has a version, which says what it can have (ADR 0051). This
//! meiga writes version 2 ([`VERSION`]), and reads it and version 1
//! ([`OLDEST`]), the one of subphases 7.1 and 7.2, which had neither `dpi`
//! nor `home`: a file of version 1 is read as a session of version 2
//! without them, which is its step to version 2. Each later version will
//! have its step from the one before. A file of a later version is of a
//! newer meiga: this one does not read it ([`Unreadable::Newer`]).
//!
//! The [`Clock`] says when to save: 2 s after the first change that is not
//! saved yet, as Chrome does (ADR 0049).

#[cfg(test)]
mod tests;

use std::fmt;
use std::ops::{Range, RangeInclusive};
use std::str;
use std::time::{Duration, Instant};

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::config::edit::Quoted;
use crate::config::{self, BOM, MAX_SIZE, Problem, kind, position};
use crate::language;
use crate::model::GroupColor;
use crate::phrase;

/// The version of the file that this meiga writes, the last one (subphase
/// 7.3). It reads it, and the ones before it, from [`OLDEST`].
pub const VERSION: i64 = 2;

/// The first version of the file, of subphases 7.1 and 7.2, which this meiga
/// still reads.
pub const OLDEST: i64 = 1;

/// The dots per inch that `dpi` can have: from half of the ones of a scale
/// of 100 % to twice the ones of 500 %, the largest scale of Windows.
const DPIS: RangeInclusive<u32> = 48..=960;

/// The name of the file, in the folder of meiga in the local data of the
/// user: `%LOCALAPPDATA%\meiga\session.toml`.
pub const FILE: &str = "session.toml";

/// Where the window is: its rectangle while it is not maximized, in pixels,
/// in the coordinates of the work area, which leave out the taskbar, as
/// Windows gives it, and whether it is maximized. A minimized window keeps
/// how it was before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    /// Never 0.
    pub width: u32,
    /// Never 0.
    pub height: u32,
    /// The dots per inch of the monitor of the window when it was saved, in
    /// which its rectangle is (subphase 7.3): restored on a monitor with
    /// others, its size goes to them. `None` in a file of version 1, or
    /// without `dpi`: then its size stays as it is.
    pub dpi: Option<u32>,
    pub maximized: bool,
}

/// What a tab runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Program {
    /// A profile, by its name, which is never empty: once restored, the tab
    /// runs the profile of that name as it is then.
    Profile(String),
    /// The program of the command line of meiga, which has no profile: its
    /// command line, which is never empty.
    Command(String),
}

/// The folder of a tab: the last one that its shell gave (ADR 0036), or,
/// without it, the one where the tab was asked to start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Folder {
    /// A folder of Windows: never empty, and never with a `/` at the start,
    /// which marks the ones of Linux in the file.
    Windows(String),
    /// A folder of Linux, which starts with `/`, and the name of its
    /// distribution of WSL, if its bash said it (ADR 0042), which is never
    /// empty.
    Linux {
        path: String,
        distribution: Option<String>,
    },
}

/// A tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    pub program: Program,
    /// The name that the user gave it (ADR 0031), which is never empty.
    pub name: Option<String>,
    pub folder: Option<Folder>,
    /// The home folder of Linux of its shell, which the name of its folder
    /// shows as `~` (subphase 7.3): only with a folder of Linux, and it
    /// starts with `/`. `None` in a file of version 1, or if the tab did not
    /// know it.
    pub home: Option<String>,
    /// Its group, from 0, in [`Session::groups`]. The tabs of a group go
    /// together.
    pub group: Option<usize>,
}

/// A group of tabs (ADR 0044).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Its name, which may be empty: then the group shows only its colour.
    pub name: String,
    pub color: GroupColor,
    pub collapsed: bool,
}

/// The session: the window, its groups and its tabs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub window: Placement,
    /// The groups, in the order of the tab bar: each one with tabs, and in
    /// the order of their first tabs.
    pub groups: Vec<Group>,
    /// The tabs, in the order of the tab bar: none once the last one closed
    /// the window (ADR 0049).
    pub tabs: Vec<Tab>,
    /// The active tab, from 0, in `tabs`; `None` without tabs.
    pub active: Option<usize>,
}

impl Session {
    /// The text of the file.
    pub fn to_toml(&self) -> String {
        self.to_string()
    }
}

/// Why a file is not a session that this meiga restores (subphase 7.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// Something in the file is wrong: its first problem, with its line and
    /// its column. meiga keeps a copy of it, and saves the session of its
    /// window in the file, a new one when it starts.
    Broken(Problem),
    /// The file is of this version, later than [`VERSION`]: of a newer
    /// meiga, which this one leaves as it is.
    Newer(i64),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broken(problem) => problem.fmt(f),
            Self::Newer(version) => write!(
                f,
                "the file is of version {version}, of a newer meiga: this one reads up to \
                 version {VERSION}"
            ),
        }
    }
}

impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "version = {VERSION}")?;
        let window = &self.window;
        writeln!(f)?;
        writeln!(f, "[window]")?;
        writeln!(f, "x = {}", window.x)?;
        writeln!(f, "y = {}", window.y)?;
        writeln!(f, "width = {}", window.width)?;
        writeln!(f, "height = {}", window.height)?;
        if let Some(dpi) = window.dpi {
            writeln!(f, "dpi = {dpi}")?;
        }
        writeln!(f, "maximized = {}", window.maximized)?;
        if let Some(active) = self.active {
            writeln!(f, "active = {}", active + 1)?;
        }
        for group in &self.groups {
            writeln!(f)?;
            writeln!(f, "[[group]]")?;
            if !group.name.is_empty() {
                writeln!(f, "name = {}", Quoted(&group.name))?;
            }
            writeln!(f, "color = {}", Quoted(group.color.name()))?;
            writeln!(f, "collapsed = {}", group.collapsed)?;
        }
        for tab in &self.tabs {
            writeln!(f)?;
            writeln!(f, "[[tab]]")?;
            match &tab.program {
                Program::Profile(name) => writeln!(f, "profile = {}", Quoted(name))?,
                Program::Command(command) => writeln!(f, "command = {}", Quoted(command))?,
            }
            if let Some(name) = &tab.name {
                writeln!(f, "name = {}", Quoted(name))?;
            }
            match &tab.folder {
                Some(Folder::Windows(path)) => writeln!(f, "folder = {}", Quoted(path))?,
                Some(Folder::Linux { path, distribution }) => {
                    writeln!(f, "folder = {}", Quoted(path))?;
                    if let Some(distribution) = distribution {
                        writeln!(f, "distribution = {}", Quoted(distribution))?;
                    }
                    if let Some(home) = &tab.home {
                        writeln!(f, "home = {}", Quoted(home))?;
                    }
                }
                None => {}
            }
            if let Some(group) = tab.group {
                writeln!(f, "group = {}", group + 1)?;
            }
        }
        Ok(())
    }
}

/// Reads the session in `bytes`, the contents of the file, and checks all
/// of it. Returns it, or why it is not one that this meiga restores: a file
/// of a later version than [`VERSION`], or else the first problem of the
/// file, also a file of more than 1 MiB ([`MAX_SIZE`]), as `config.toml`,
/// which a session, of a few kilobytes, never is (subphase 7.2). A file of
/// version 1 has neither `dpi` nor `home`, which came in version 2
/// (subphase 7.3).
pub fn parse(bytes: &[u8]) -> Result<Session, Unreadable> {
    if bytes.len() > MAX_SIZE {
        return Err(Unreadable::Broken(Problem::new(
            None,
            language::pick(
                "the file has more than 1 MiB",
                "o ficheiro ten máis de 1 MiB",
            ),
        )));
    }
    let bytes = bytes.strip_prefix(BOM).unwrap_or(bytes);
    let text = str::from_utf8(bytes).map_err(|error| {
        // The text is valid up to where the error is.
        let valid = str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or_default();
        Unreadable::Broken(Problem::new(
            Some(position(valid, valid.len())),
            language::pick("the file is not UTF-8 text", "o ficheiro non é texto UTF-8"),
        ))
    })?;
    let table = DeTable::parse(text).map_err(|error| {
        let at = error.span().map(|span| position(text, span.start));
        Unreadable::Broken(Problem::new(at, error.message()))
    })?;
    let mut reader = Reader {
        text,
        problems: Vec::new(),
        version: VERSION,
    };
    let session = reader.session(table.get_ref())?;
    let mut problems = reader.problems;
    config::sort(&mut problems);
    match (session, problems.into_iter().next()) {
        (_, Some(problem)) => Err(Unreadable::Broken(problem)),
        (Some(session), None) => Ok(session),
        // Each `None` notes its problem.
        (None, None) => Err(Unreadable::Broken(Problem::new(
            None,
            language::pick("the file is not a session", "o ficheiro non é unha sesión"),
        ))),
    }
}

/// Takes the session from the tables of a file, and notes its problems.
struct Reader<'a> {
    text: &'a str,
    problems: Vec<Problem>,
    /// The version whose keys the file can have: the one of the file, if
    /// this meiga reads it, or else [`VERSION`].
    version: i64,
}

type Key<'i> = Spanned<std::borrow::Cow<'i, str>>;
type Value<'i> = Spanned<DeValue<'i>>;
type Span = Range<usize>;

/// A tab as the file has it, with the places of what the session checks
/// once it has all the tabs and all the groups.
struct ReadTab {
    /// The tab, if all of it is right.
    tab: Option<Tab>,
    /// The table of the tab.
    span: Span,
    /// The number of its group, from 1, and where it is: `None` without a
    /// group, and `Some(None)` if its group is not known, because its value
    /// is wrong, or the tab is not a table.
    group: Option<Option<(i64, Span)>>,
}

/// The window as the file has it: `active` is checked once the session has
/// all the tabs, also if the rest of the window is wrong.
struct ReadWindow {
    /// Where the window is, if all of it is right.
    placement: Option<Placement>,
    /// The table of the window.
    span: Span,
    /// The number of the active tab, from 1, and where it is; `Some(None)`
    /// if it is there but is not an integer.
    active: Option<Option<(i64, Span)>>,
}

impl Reader<'_> {
    /// The session of the file, if all of it is right; or, of a file of a
    /// later version, of a newer meiga, only that.
    fn session(&mut self, table: &DeTable<'_>) -> Result<Option<Session>, Unreadable> {
        // The version first: the keys that the file can have depend on it, in
        // any order of the file.
        match version_of(table) {
            Some(found) if found > VERSION => return Err(Unreadable::Newer(found)),
            Some(found) if found >= OLDEST => self.version = found,
            _ => {}
        }
        Ok(self.contents(table))
    }

    /// The session in the tables of the file, if all of it is right.
    fn contents(&mut self, table: &DeTable<'_>) -> Option<Session> {
        let (mut version, mut window) = (None, None);
        let (mut groups, mut tabs) = (Some(Vec::new()), Some(Vec::new()));
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "version" => version = Some((self.integer(key, value), value.span())),
                "window" => window = Some(self.window(key, value)),
                "group" => groups = self.groups(key, value),
                "tab" => tabs = self.tabs(key, value),
                _ => self.unknown(key),
            }
        }
        if version.is_none() {
            self.problems.push(Problem::new(
                None,
                language::pick("`version` is missing", "falta `version`"),
            ));
        }
        if window.is_none() {
            self.problems.push(Problem::new(
                None,
                language::pick("`[window]` is missing", "falta `[window]`"),
            ));
        }
        // A version before the first one, which no meiga wrote: its other
        // problems, also the ones before it, would only tell what the last
        // version can have.
        if let Some((Some(found), span)) = &version
            && *found < OLDEST
        {
            let (found, span) = (*found, span.clone());
            self.problems.clear();
            self.problem(
                span,
                phrase!(
                    "`version` has to be from {OLDEST} to {VERSION}, not {found}",
                    "`version` ten que ser de {OLDEST} a {VERSION}, e non {found}"
                ),
            );
            return None;
        }
        let version = version.and_then(|(version, _)| version);
        // The checks across the tables, with what the file has, also when
        // some of it is wrong: the problem told is the first one of the
        // file, wherever it is.
        let window = window.flatten();
        let count = tabs.as_ref().map(Vec::len);
        let tabs = match (tabs, &groups) {
            (Some(tabs), Some(groups)) => self.grouped(tabs, groups),
            _ => None,
        };
        let active = match (&window, count) {
            (Some(window), Some(count)) => self.active(window, count),
            _ => None,
        };
        version?;
        let groups = groups?
            .into_iter()
            .map(|(group, _)| group)
            .collect::<Option<Vec<_>>>()?;
        Some(Session {
            window: window?.placement?,
            groups,
            tabs: tabs?,
            active: active?,
        })
    }

    /// The table `[window]`.
    fn window(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<ReadWindow> {
        let table = self.table(key, value, "[window]")?;
        let (mut x, mut y, mut width, mut height) = (None, None, None, None);
        let (mut dpi, mut maximized, mut active) = (None, None, None);
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "x" => x = Some(self.coordinate(key, value)),
                "y" => y = Some(self.coordinate(key, value)),
                "width" => width = Some(self.size(key, value)),
                "height" => height = Some(self.size(key, value)),
                "dpi" => {
                    if self.since(key, 2) {
                        dpi = Some(self.dpi(key, value));
                    }
                }
                "maximized" => maximized = Some(self.boolean(key, value)),
                "active" => {
                    active = Some(
                        self.integer(key, value)
                            .map(|number| (number, value.span())),
                    );
                }
                _ => self.unknown(key),
            }
        }
        let span = value.span();
        let x = self.required(x, "x", &span, "[window]");
        let y = self.required(y, "y", &span, "[window]");
        let width = self.required(width, "width", &span, "[window]");
        let height = self.required(height, "height", &span, "[window]");
        let maximized = self.required(maximized, "maximized", &span, "[window]");
        // Without `dpi`, the size of the window is not scaled; a wrong one has
        // its problem.
        let dpi = match dpi {
            None => Some(None),
            Some(dpi) => dpi.map(Some),
        };
        let placement = match (x, y, width, height, dpi, maximized) {
            (Some(x), Some(y), Some(width), Some(height), Some(dpi), Some(maximized)) => {
                Some(Placement {
                    x,
                    y,
                    width,
                    height,
                    dpi,
                    maximized,
                })
            }
            _ => None,
        };
        Some(ReadWindow {
            placement,
            span,
            active,
        })
    }

    /// The active tab, from 0, if it is right for `count` tabs: one of them,
    /// or none without tabs.
    fn active(&mut self, window: &ReadWindow, count: usize) -> Option<Option<usize>> {
        match (&window.active, count) {
            // A value that is not an integer has its problem.
            (Some(None), _) => None,
            (None, 0) => Some(None),
            (Some(Some((_, span))), 0) => {
                self.problem(
                    span.clone(),
                    language::pick(
                        "the window has no tabs: `active` cannot be there",
                        "a xanela non ten tabs: `active` non pode estar",
                    ),
                );
                None
            }
            (None, count) => {
                self.problem(
                    window.span.clone(),
                    phrase!(
                        "`active` is missing: the window has {}",
                        "falta `active`: a xanela ten {}",
                        tabs(count)
                    ),
                );
                None
            }
            (Some(Some((number, span))), count) => self
                .number(*number, span, "active", count, "tabs")
                .map(Some),
        }
    }

    /// The groups of `[[group]]`, in the order of the file, with their
    /// places: each one, if it is right.
    fn groups(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<Vec<(Option<Group>, Span)>> {
        let array = self.array(key, value, "[[group]]")?;
        let mut groups = Vec::with_capacity(array.len());
        for item in array {
            groups.push((self.group(item), item.span()));
        }
        Some(groups)
    }

    /// A group of `[[group]]`.
    fn group(&mut self, item: &Value<'_>) -> Option<Group> {
        let DeValue::Table(table) = item.get_ref() else {
            self.problem(
                item.span(),
                phrase!(
                    "a group has to be a table, not {}",
                    "un grupo ten que ser unha táboa, e non {}",
                    kind(item.get_ref())
                ),
            );
            return None;
        };
        let (mut name, mut color, mut collapsed) = (None, None, None);
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "name" => name = Some(self.any_string(key, value)),
                "color" => color = Some(self.color(key, value)),
                "collapsed" => collapsed = Some(self.boolean(key, value)),
                _ => self.unknown(key),
            }
        }
        let span = item.span();
        let color = self.required(color, "color", &span, language::pick("a group", "un grupo"));
        let collapsed = self.required(
            collapsed,
            "collapsed",
            &span,
            language::pick("a group", "un grupo"),
        );
        // Without a name, the group has none.
        let name = name.unwrap_or_else(|| Some(String::new()));
        Some(Group {
            name: name?,
            color: color?,
            collapsed: collapsed?,
        })
    }

    /// The tabs of `[[tab]]`, in the order of the file: each one, also if it
    /// is wrong.
    fn tabs(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<Vec<ReadTab>> {
        let array = self.array(key, value, "[[tab]]")?;
        let mut tabs = Vec::with_capacity(array.len());
        for item in array {
            tabs.push(self.tab(item));
        }
        Some(tabs)
    }

    /// A tab of `[[tab]]`.
    fn tab(&mut self, item: &Value<'_>) -> ReadTab {
        let span = item.span();
        let DeValue::Table(table) = item.get_ref() else {
            self.problem(
                span.clone(),
                phrase!(
                    "a tab has to be a table, not {}",
                    "unha tab ten que ser unha táboa, e non {}",
                    kind(item.get_ref())
                ),
            );
            return ReadTab {
                tab: None,
                span,
                group: Some(None),
            };
        };
        let (mut profile, mut command, mut name) = (None, None, None);
        let (mut folder, mut distribution, mut home, mut group) = (None, None, None, None);
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "profile" => profile = Some(self.string(key, value)),
                "command" => command = Some(self.string(key, value)),
                "name" => name = Some(self.string(key, value)),
                "folder" => folder = Some(self.string(key, value)),
                "distribution" => {
                    distribution = Some(self.string(key, value).map(|text| (text, value.span())));
                }
                "home" => {
                    if self.since(key, 2) {
                        home = Some(self.string(key, value).map(|text| (text, value.span())));
                    }
                }
                "group" => {
                    group = Some(
                        self.integer(key, value)
                            .map(|number| (number, value.span())),
                    );
                }
                _ => self.unknown(key),
            }
        }
        let program = match (profile, command) {
            (Some(Some(profile)), None) => Some(Program::Profile(profile)),
            (None, Some(Some(command))) => Some(Program::Command(command)),
            (Some(_), Some(_)) => {
                self.problem(
                    span.clone(),
                    language::pick(
                        "a tab cannot have both a `profile` and a `command`",
                        "unha tab non pode ter un `profile` e un `command` á vez",
                    ),
                );
                None
            }
            (None, None) => {
                self.problem(
                    span.clone(),
                    language::pick(
                        "a tab needs a `profile` or a `command`",
                        "unha tab precisa un `profile` ou un `command`",
                    ),
                );
                None
            }
            // A value that is wrong has its problem.
            _ => None,
        };
        // A value that is wrong has its problem: the file is refused. A
        // `folder` that is wrong does not tell whether `distribution` may be
        // there.
        let known = !matches!(folder, Some(None));
        let (folder, distribution) = (folder.flatten(), distribution.flatten());
        let folder = match (folder, distribution) {
            (Some(path), distribution) if path.starts_with('/') => Some(Folder::Linux {
                path,
                distribution: distribution.map(|(name, _)| name),
            }),
            (folder, Some((_, at))) if known => {
                self.problem(
                    at,
                    language::pick(
                        "`distribution` needs a `folder` of Linux, which starts with /",
                        "`distribution` precisa un `folder` de Linux, que comeza por /",
                    ),
                );
                folder.map(Folder::Windows)
            }
            (folder, _) => folder.map(Folder::Windows),
        };
        // The home folder of Linux of a tab whose folder is one of Linux.
        let home = match (home.flatten(), &folder) {
            (Some((path, at)), _) if !path.starts_with('/') => {
                self.problem(
                    at,
                    language::pick(
                        "`home` has to be a folder of Linux, which starts with /",
                        "`home` ten que ser un cartafol de Linux, que comeza por /",
                    ),
                );
                None
            }
            (Some((path, _)), Some(Folder::Linux { .. })) => Some(path),
            (Some((_, at)), _) if known => {
                self.problem(
                    at,
                    language::pick(
                        "`home` needs a `folder` of Linux, which starts with /",
                        "`home` precisa un `folder` de Linux, que comeza por /",
                    ),
                );
                None
            }
            _ => None,
        };
        ReadTab {
            tab: program.map(|program| Tab {
                program,
                name: name.flatten(),
                folder,
                home,
                group: None,
            }),
            span,
            group,
        }
    }

    /// Gives `tabs` their groups, from 0, if each one is one of `groups`, and
    /// the groups are right: the tabs of each one together, each one with
    /// tabs, and in the order of their first tabs. `None` if a tab is wrong,
    /// or its group, or the groups are not right; a `[[group]]` that is
    /// wrong in itself does not count here: `session` refuses it later.
    fn grouped(
        &mut self,
        tabs: Vec<ReadTab>,
        groups: &[(Option<Group>, Span)],
    ) -> Option<Vec<Tab>> {
        let mut seen = vec![false; groups.len()];
        let mut started = 0;
        let mut previous = None;
        let (mut right, mut numbers) = (true, true);
        let mut grouped = Vec::with_capacity(tabs.len());
        for ReadTab { tab, span, group } in tabs {
            let index = match group {
                None => None,
                Some(group) => {
                    let index = group.and_then(|(number, at)| {
                        self.number(
                            number,
                            &at,
                            "group",
                            groups.len(),
                            language::pick("groups", "grupos"),
                        )
                    });
                    if index.is_none() {
                        // The group of the tab is not known: it may be any of
                        // the groups, also one that has no other tabs.
                        (right, numbers) = (false, false);
                        previous = None;
                        continue;
                    }
                    index
                }
            };
            if let Some(index) = index
                && previous != Some(index)
            {
                let number = index + 1;
                if seen[index] {
                    self.problem(
                        span,
                        phrase!(
                            "the tabs of the group {number} have to go together",
                            "as tabs do grupo {number} teñen que ir xuntas"
                        ),
                    );
                    right = false;
                } else if index != started {
                    self.problem(
                        span,
                        phrase!("the group {number} cannot start before the group {}: \
                             the groups go in the order of their tabs", "o grupo {number} non pode comezar antes ca o grupo {}: os grupos van na orde das súas tabs",
                            started + 1
                        ),
                    );
                    right = false;
                }
                if !seen[index] {
                    seen[index] = true;
                    started += 1;
                }
            }
            previous = index;
            match tab {
                Some(tab) => grouped.push(Tab {
                    group: index,
                    ..tab
                }),
                None => right = false,
            }
        }
        // Without the group of a tab, the group that it meant may be one of
        // the ones without tabs.
        if numbers {
            for ((_, span), seen) in groups.iter().zip(seen) {
                if !seen {
                    self.problem(
                        span.clone(),
                        language::pick("a group has to have tabs", "un grupo ten que ter tabs"),
                    );
                    right = false;
                }
            }
        }
        right.then_some(grouped)
    }

    /// The index, from 0, of `number`, the value of `key`, which counts from
    /// 1, if it is one of the `count` of `what`.
    fn number(
        &mut self,
        number: i64,
        span: &Span,
        key: &str,
        count: usize,
        what: &str,
    ) -> Option<usize> {
        match usize::try_from(number) {
            Ok(index @ 1..) if index <= count => Some(index - 1),
            _ if count == 0 => {
                self.problem(
                    span.clone(),
                    phrase!(
                        "the file has no {what}: `{key}` cannot be there",
                        "o ficheiro non ten {what}: `{key}` non pode estar"
                    ),
                );
                None
            }
            _ => {
                self.problem(
                    span.clone(),
                    phrase!(
                        "`{key}` has to be from 1 to {count}, the number of {what}, not {number}",
                        "`{key}` ten que ser de 1 a {count}, o número de {what}, e non {number}"
                    ),
                );
                None
            }
        }
    }

    /// The value of `name`, a key that `of` has to have, which is `value`:
    /// `None` if the key is not there, and then its problem, and `Some(None)`
    /// if its value is wrong, which has its problem already.
    fn required<T>(
        &mut self,
        value: Option<Option<T>>,
        name: &str,
        span: &Span,
        of: &str,
    ) -> Option<T> {
        match value {
            Some(value) => value,
            None => {
                self.problem(
                    span.clone(),
                    phrase!("{of} needs `{name}`", "{of} precisa `{name}`"),
                );
                None
            }
        }
    }

    /// The table of `value`, if it is one.
    fn table<'v, 'i>(
        &mut self,
        key: &Key<'_>,
        value: &'v Value<'i>,
        what: &str,
    ) -> Option<&'v DeTable<'i>> {
        match value.get_ref() {
            DeValue::Table(table) => Some(table),
            other => {
                self.problem(
                    value.span(),
                    phrase!(
                        "`{}` has to be a table ({what}), not {}",
                        "`{}` ten que ser unha táboa ({what}), e non {}",
                        key.get_ref(),
                        kind(other)
                    ),
                );
                None
            }
        }
    }

    /// The items of `value`, if it is an array.
    fn array<'v, 'i>(
        &mut self,
        key: &Key<'_>,
        value: &'v Value<'i>,
        what: &str,
    ) -> Option<&'v [Value<'i>]> {
        match value.get_ref() {
            DeValue::Array(array) => Some(&array[..]),
            other => {
                self.problem(
                    value.span(),
                    phrase!(
                        "`{}` has to be an array of tables ({what}), not {}",
                        "`{}` ten que ser unha lista de táboas ({what}), e non {}",
                        key.get_ref(),
                        kind(other)
                    ),
                );
                None
            }
        }
    }

    /// A coordinate of the window, if `value` is an integer that fits.
    fn coordinate(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<i32> {
        let number = self.integer(key, value)?;
        let coordinate = i32::try_from(number).ok();
        if coordinate.is_none() {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be from {} to {}, not {number}",
                    "`{}` ten que ser de {} a {}, e non {number}",
                    key.get_ref(),
                    i32::MIN,
                    i32::MAX
                ),
            );
        }
        coordinate
    }

    /// A size of the window, if `value` is an integer from 1 that fits.
    fn size(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<u32> {
        let number = self.integer(key, value)?;
        let size = u32::try_from(number).ok().filter(|&size| size > 0);
        if size.is_none() {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be from 1 to {}, not {number}",
                    "`{}` ten que ser de 1 a {}, e non {number}",
                    key.get_ref(),
                    u32::MAX
                ),
            );
        }
        size
    }

    /// The dots per inch of the window, if `value` is an integer of
    /// [`DPIS`].
    fn dpi(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<u32> {
        let number = self.integer(key, value)?;
        let dpi = u32::try_from(number).ok().filter(|dpi| DPIS.contains(dpi));
        if dpi.is_none() {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be from {} to {}, not {number}",
                    "`{}` ten que ser de {} a {}, e non {number}",
                    key.get_ref(),
                    DPIS.start(),
                    DPIS.end()
                ),
            );
        }
        dpi
    }

    /// Whether the file can have `key`, which came in the version `since`:
    /// if its version is an earlier one, notes the problem.
    fn since(&mut self, key: &Key<'_>, since: i64) -> bool {
        if self.version >= since {
            return true;
        }
        self.problem(
            key.span(),
            phrase!(
                "`{}` came in version {since} of the file, and this one is version {}",
                "`{}` chegou na versión {since} do ficheiro, e este é da versión {}",
                key.get_ref(),
                self.version
            ),
        );
        false
    }

    /// The colour of a group, by its name, in any case.
    fn color(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<GroupColor> {
        let name = self.string(key, value)?;
        let color = GroupColor::from_name(&name);
        if color.is_none() {
            self.problem(
                value.span(),
                phrase!("`{name}` is not a colour of a group: blue, purple, pink, red, orange, \
                     yellow, green or cyan", "`{name}` non é unha cor dun grupo: blue, purple, pink, red, orange, yellow, green ou cyan"
                ),
            );
        }
        color
    }

    /// The value of `value`, if it is an integer that fits in 64 bits.
    fn integer(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<i64> {
        match value.get_ref() {
            DeValue::Integer(integer) => {
                let number = i64::from_str_radix(integer.as_str(), integer.radix()).ok();
                if number.is_none() {
                    self.problem(
                        value.span(),
                        phrase!("`{}` is too large", "`{}` é grande de máis", key.get_ref()),
                    );
                }
                number
            }
            other => {
                self.problem(
                    value.span(),
                    phrase!(
                        "`{}` has to be an integer, not {}",
                        "`{}` ten que ser un número enteiro, e non {}",
                        key.get_ref(),
                        kind(other)
                    ),
                );
                None
            }
        }
    }

    /// The text of `value`, if it is a string that is not empty.
    fn string(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<String> {
        let text = self.any_string(key, value)?;
        if text.is_empty() {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` cannot be empty",
                    "`{}` non pode estar baleiro",
                    key.get_ref()
                ),
            );
            return None;
        }
        Some(text)
    }

    /// The text of `value`, if it is a string, also an empty one.
    fn any_string(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<String> {
        match value.get_ref() {
            DeValue::String(text) => Some(text.to_string()),
            other => {
                self.problem(
                    value.span(),
                    phrase!(
                        "`{}` has to be a string, not {}",
                        "`{}` ten que ser un texto, e non {}",
                        key.get_ref(),
                        kind(other)
                    ),
                );
                None
            }
        }
    }

    /// The value of `value`, if it is a boolean.
    fn boolean(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<bool> {
        match value.get_ref() {
            DeValue::Boolean(value) => Some(*value),
            other => {
                self.problem(
                    value.span(),
                    phrase!(
                        "`{}` has to be true or false, not {}",
                        "`{}` ten que ser true ou false, e non {}",
                        key.get_ref(),
                        kind(other)
                    ),
                );
                None
            }
        }
    }

    fn unknown(&mut self, key: &Key<'_>) {
        self.problem(
            key.span(),
            phrase!(
                "unknown key `{}`",
                "a clave `{}` non se coñece",
                key.get_ref()
            ),
        );
    }

    fn problem(&mut self, span: Span, message: impl Into<String>) {
        let at = position(self.text, span.start);
        self.problems.push(Problem::new(Some(at), message));
    }
}

/// The version of the file whose root table is `table`, if it is an integer
/// that fits in 64 bits: before the other keys, which depend on it.
fn version_of(table: &DeTable<'_>) -> Option<i64> {
    let (_, value) = table
        .iter()
        .find(|(key, _)| key.get_ref().as_ref() == "version")?;
    match value.get_ref() {
        DeValue::Integer(integer) => i64::from_str_radix(integer.as_str(), integer.radix()).ok(),
        _ => None,
    }
}

/// `count` tabs, in words.
fn tabs(count: usize) -> String {
    if count == 1 {
        "1 tab".to_owned()
    } else {
        format!("{count} tabs")
    }
}

/// When meiga saves the session: 2 s after the first change that it did
/// not save yet, as Chrome does, which saves 2.5 s after its first pending
/// change (ADR 0049). The changes that come meanwhile go in the same save,
/// so changes that never stop are saved every 2 s, and none waits longer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    due: Option<Instant>,
}

impl Clock {
    /// How long after the first change meiga saves.
    pub const DELAY: Duration = Duration::from_secs(2);

    /// Something may have changed at `now`: the save is due 2 s after the
    /// first change since the last one.
    pub fn changed(&mut self, now: Instant) {
        if self.due.is_none() {
            self.due = Some(now.checked_add(Self::DELAY).unwrap_or(now));
        }
    }

    /// When the save is due, if something changed since the last one.
    pub const fn due(&self) -> Option<Instant> {
        self.due
    }

    /// Whether the save is due at `now`. If it is, the clock waits for the
    /// next change.
    pub fn take(&mut self, now: Instant) -> bool {
        match self.due {
            Some(due) if due <= now => {
                self.due = None;
                true
            }
            _ => false,
        }
    }
}
