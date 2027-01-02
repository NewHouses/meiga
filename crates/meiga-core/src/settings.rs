//! What the settings page has (ADR 0066): its sections, the rows of each one,
//! and what each of them writes in `config.toml` when it changes. Where they
//! go in the window is in [`crate::ui::settings`].
//!
//! The page shows what meiga does, whoever decided it: the profile that the
//! button + opens and the font of the terminal are the ones in use, though
//! the file says neither, or says one that is not there. So [`Settings`] has,
//! next to the configuration, what meiga found.
//!
//! A row carries its changes, as [`Edit`]s of one key: a click on a switch or
//! on a number has nothing to work out. A value that is chosen is written
//! also when it is the one that meiga has by default, so that the file says
//! what the user chose. Only the default font and the shortcuts of meiga,
//! which the file does not need to say, take their lines out of it.

#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use crate::config::edit::{Edit, Effect, Place, Quoted};
use crate::config::{Appearance, Bell, CloseOnExit, Config, MaxFps, Mode, TabLayout, Tabs};
use crate::language::{self, Language};
use crate::phrase;
use crate::profile::Profiles;
use crate::shortcut::{self, Action, Chord, Entry, Shortcuts};
use crate::sort::insertion_sort_by;
use crate::theme::{Scheme, Theme};

/// A section of the page, which shows the rows of one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Appearance,
    Tabs,
    Terminal,
    Shortcuts,
}

impl Section {
    /// All of them, in the order of the page.
    pub const ALL: [Self; 4] = [
        Self::Appearance,
        Self::Tabs,
        Self::Terminal,
        Self::Shortcuts,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Appearance => language::pick("Appearance", "Aparencia"),
            Self::Tabs => "Tabs",
            Self::Terminal => "Terminal",
            Self::Shortcuts => language::pick("Shortcuts", "Atallos"),
        }
    }

    /// What goes above its rows: how they work, if it does not show.
    pub fn note(self) -> &'static str {
        match self {
            Self::Appearance | Self::Tabs | Self::Terminal => "",
            Self::Shortcuts => language::pick(
                "Click a shortcut to press another one in its place, its \u{d7} to take it \
                 away, or + to add one. A key without a shortcut goes to the program.",
                "Fai clic nun atallo para premer outro no seu lugar, no seu \u{d7} para quitalo, ou en + para engadir un. Unha tecla sen atallo vai ao programa.",
            ),
        }
    }
}

/// A row of a section: a setting, or an action with its shortcuts.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    /// What the setting does, if its label does not say it all.
    pub note: &'static str,
    pub control: Control,
}

/// How a row changes, and what it writes.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    /// It is on or off, and `change` turns it.
    Switch { on: bool, change: Edit },
    /// A number, with the ones before and after it, up to the ends of its
    /// range.
    Number {
        text: String,
        less: Option<Edit>,
        more: Option<Edit>,
    },
    /// The value that is chosen in a list, which opens to choose another one.
    List { list: List, chosen: String },
    /// The themes of a scheme, all of them in sight.
    Themes(Vec<Card>),
    /// The shortcuts of an action, and whether they are not the ones of
    /// meiga: then they can go back to them ([`reset`]).
    Keys {
        action: Action,
        chords: Vec<Chord>,
        changed: bool,
    },
}

/// A theme of the page: its name, its colours, and what chooses it.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub name: String,
    pub theme: Theme,
    pub chosen: bool,
    pub change: Edit,
}

/// The settings that have a list of values: [`Settings::choices`] and
/// [`Settings::fonts`] say which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Language,
    Mode,
    Font,
    TabLayout,
    DefaultProfile,
    CloseOnExit,
    HistorySize,
    MaxFps,
}

/// A value of a list, and what chooses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub label: String,
    pub chosen: bool,
    pub change: Edit,
}

/// The lines of history that the page offers; the file can say others.
const HISTORY_SIZES: [usize; 5] = [1_000, 5_000, 10_000, 50_000, 100_000];

/// How much the buttons of the page change the width of the column of the
/// tabs.
const WIDTH_STEP: u16 = 20;

/// The settings of meiga now: what the page shows.
#[derive(Clone, Copy, Debug)]
pub struct Settings<'a> {
    /// What the file says, with the default values of the rest.
    pub config: &'a Config,
    /// The profiles of the menu.
    pub profiles: &'a Profiles,
    /// The family of the font of the terminal.
    pub font: &'a str,
}

impl Settings<'_> {
    /// The rows of `section`, in their order.
    pub fn rows(&self, section: Section) -> Vec<Row> {
        match section {
            Section::Appearance => self.appearance(),
            Section::Tabs => self.tabs(),
            Section::Terminal => self.terminal(),
            Section::Shortcuts => self.shortcuts(),
        }
    }

    fn appearance(&self) -> Vec<Row> {
        let look = &self.config.appearance;
        let place = |key| Place::In("appearance", key);
        let points = |size: u16| {
            Appearance::SIZE
                .contains(&size)
                .then(|| set(place("size"), size.to_string()))
        };
        vec![
            row(
                language::pick("Language", "Idioma"),
                "",
                self.list(List::Language),
            ),
            row(
                language::pick("Mode", "Modo"),
                language::pick(
                    "The button next to the gear changes it too.",
                    "O botón do lado da engrenaxe tamén o cambia.",
                ),
                self.list(List::Mode),
            ),
            row(
                language::pick("Dark theme", "Tema escuro"),
                language::pick(
                    "The ones of your own go in config.toml, as [[themes]].",
                    "Os teus propios van en config.toml, como [[themes]].",
                ),
                Control::Themes(self.themes(Scheme::Dark)),
            ),
            row(
                language::pick("Light theme", "Tema claro"),
                language::pick(
                    "One of your own is light if its background is lighter than its text.",
                    "Un dos teus é claro se o seu fondo é máis claro ca o seu texto.",
                ),
                Control::Themes(self.themes(Scheme::Light)),
            ),
            row(
                language::pick("Background gradient", "Degradado do fondo"),
                language::pick(
                    "The background of the terminal goes from one colour of the theme to another.",
                    "O fondo do terminal vai dunha cor do tema a outra.",
                ),
                switch(place("gradient"), look.gradient),
            ),
            row(
                language::pick("Font", "Fonte"),
                language::pick(
                    "The one of the terminal. The bar and the menus keep theirs.",
                    "A do terminal. A barra e os menús conservan a súa.",
                ),
                self.list(List::Font),
            ),
            row(
                language::pick("Font size", "Tamaño da fonte"),
                language::pick("In points, before the zoom.", "En puntos, antes do zoom."),
                Control::Number {
                    text: format!("{} pt", look.size),
                    less: points(look.size - 1),
                    more: points(look.size + 1),
                },
            ),
            row(
                language::pick("Text gamma", "Gamma do texto"),
                language::pick(
                    "The higher, the bolder light text looks on a dark background.",
                    "Canto máis alto, máis groso se ve o texto claro sobre un fondo escuro.",
                ),
                tenths(place("gamma"), look.gamma, &Appearance::GAMMA),
            ),
            row(
                language::pick("Text contrast", "Contraste do texto"),
                language::pick(
                    "The higher, the bolder dark text looks. Light text hardly changes.",
                    "Canto máis alto, máis groso se ve o texto escuro. O claro case non cambia.",
                ),
                tenths(place("contrast"), look.contrast, &Appearance::CONTRAST),
            ),
            row(
                language::pick(
                    "Draw boxes and Powerline symbols",
                    "Debuxar as caixas e os símbolos de Powerline",
                ),
                language::pick(
                    "meiga draws them, so they join with no gaps. Off, they come from the font.",
                    "Debúxaos meiga, e únense sen ocos. Sen isto, veñen da fonte.",
                ),
                switch(place("builtin_glyphs"), look.builtin_glyphs),
            ),
        ]
    }

    fn tabs(&self) -> Vec<Row> {
        let tabs = self.config.tabs;
        let place = |key| Place::In("tabs", key);
        // To the next width of the page, from any other one of the file.
        let width = |next: u16| {
            let next = next.clamp(*Tabs::WIDTH.start(), *Tabs::WIDTH.end());
            (next != tabs.width).then(|| with_width(next))
        };
        vec![
            row(
                language::pick("Layout", "Disposición"),
                language::pick(
                    "Horizontal tabs go in the bar, and vertical ones, in a column on the left.",
                    "As tabs horizontais van na barra, e as verticais, nunha columna á esquerda.",
                ),
                self.list(List::TabLayout),
            ),
            row(
                language::pick(
                    "Show the folder of each tab",
                    "Mostrar o cartafol de cada tab",
                ),
                language::pick(
                    "In a second line, below its title. For vertical tabs.",
                    "Nunha segunda liña, debaixo do título. Para as tabs verticais.",
                ),
                switch(place("folders"), tabs.folders),
            ),
            row(
                language::pick("Width of the column", "Largura da columna"),
                language::pick(
                    "Of vertical tabs, at a scale of 100 %. Dragging its right edge changes it too.",
                    "A das tabs verticais, a unha escala do 100 %. Arrastrar o seu bordo dereito tamén a cambia.",
                ),
                Control::Number {
                    text: format!("{} px", tabs.width),
                    less: width((tabs.width - 1) / WIDTH_STEP * WIDTH_STEP),
                    more: width((tabs.width / WIDTH_STEP + 1) * WIDTH_STEP),
                },
            ),
            row(
                language::pick(
                    "Show the tabs that are working",
                    "Mostrar as tabs que están a traballar",
                ),
                language::pick(
                    "A ring turns in them while a command runs, or their program says that it works.",
                    "Xira nelas un anel mentres se executa un comando, ou o seu programa di que traballa.",
                ),
                switch(Place::Root("spinner"), self.config.spinner),
            ),
        ]
    }

    fn terminal(&self) -> Vec<Row> {
        let config = self.config;
        let bell = config.bell;
        let rings = |on, bell| Control::Switch {
            on,
            change: set(Place::Root("bell"), bell_value(bell)),
        };
        vec![
            row(
                language::pick("Default profile", "Perfil por defecto"),
                language::pick("The one that the button + opens.", "O que abre o botón +."),
                self.list(List::DefaultProfile),
            ),
            row(
                language::pick(
                    "Restore the tabs when meiga starts",
                    "Restaurar as tabs cando meiga arranca",
                ),
                language::pick(
                    "With their folders, their names and their groups.",
                    "Cos seus cartafoles, os seus nomes e os seus grupos.",
                ),
                switch(Place::Root("session"), config.session),
            ),
            row(
                language::pick("Shell integration", "Integración co shell"),
                language::pick(
                    "Tabs know their folder, their prompts and their commands. For new tabs.",
                    "As tabs saben o seu cartafol, os seus prompts e os seus comandos. Para as tabs novas.",
                ),
                switch(Place::Root("shell_integration"), config.shell_integration),
            ),
            row(
                language::pick(
                    "Close a tab when its program ends",
                    "Pechar unha tab cando acaba o seu programa",
                ),
                language::pick(
                    "A tab that stays says how it ended. Enter starts it again, and Ctrl+D closes it.",
                    "Unha tab que queda di como acabou. Intro arráncao de novo, e Ctrl+D pecha a tab.",
                ),
                self.list(List::CloseOnExit),
            ),
            row(
                language::pick("Bell: sound", "Campá: son"),
                language::pick(
                    "The sound of the errors of Windows.",
                    "O son dos erros de Windows.",
                ),
                rings(
                    bell.audible,
                    Bell {
                        audible: !bell.audible,
                        ..bell
                    },
                ),
            ),
            row(
                language::pick("Bell: flash", "Campá: escintileo"),
                language::pick(
                    "The terminal flashes, if its tab is the one that is shown.",
                    "O terminal escintila, se a súa tab é a que se ve.",
                ),
                rings(
                    bell.window,
                    Bell {
                        window: !bell.window,
                        ..bell
                    },
                ),
            ),
            row(
                language::pick("Bell: taskbar", "Campá: barra de tarefas"),
                language::pick(
                    "The button of meiga flashes while you are in another window.",
                    "O botón de meiga escintila mentres estás noutra xanela.",
                ),
                rings(
                    bell.taskbar,
                    Bell {
                        taskbar: !bell.taskbar,
                        ..bell
                    },
                ),
            ),
            row(
                language::pick("History", "Historial"),
                language::pick(
                    "What each tab keeps to scroll back. The more lines, the more memory.",
                    "O que garda cada tab para voltar atrás. Cantas máis liñas, máis memoria.",
                ),
                self.list(List::HistorySize),
            ),
            row(
                language::pick("Frames per second", "Fotogramas por segundo"),
                language::pick(
                    "At most. Automatic is 60, or 30 over Remote Desktop.",
                    "Como máximo. Automático son 60, ou 30 por Escritorio remoto.",
                ),
                self.list(List::MaxFps),
            ),
        ]
    }

    /// A row for each action: all the ones with a shortcut of meiga, and the
    /// tabs and the profiles of a later place that the file gives one.
    fn shortcuts(&self) -> Vec<Row> {
        let entries = &self.config.shortcuts;
        let mut actions: Vec<Action> = Action::all().collect();
        for action in entries.iter().filter_map(|entry| entry.action) {
            if !actions.contains(&action) {
                actions.push(action);
            }
        }
        let now = Shortcuts::new(entries);
        let own = Shortcuts::default();
        actions
            .into_iter()
            .map(|action| {
                let chords = chords_of(&now, action);
                let before = chords_of(&own, action);
                let changed = chords.len() != before.len()
                    || !chords.iter().all(|chord| before.contains(chord));
                Row {
                    label: action.title(),
                    note: "",
                    control: Control::Keys {
                        action,
                        chords,
                        changed,
                    },
                }
            })
            .collect()
    }

    /// The themes of `scheme`: one of them is the one that meiga has in that
    /// mode. Choosing another one does not change the mode.
    fn themes(&self, scheme: Scheme) -> Vec<Card> {
        let look = &self.config.appearance;
        let (key, chosen) = match scheme {
            Scheme::Dark => ("theme", &look.theme_name),
            Scheme::Light => ("light_theme", &look.light_theme_name),
        };
        self.config
            .themes_of(scheme)
            .map(|(name, theme)| Card {
                name: name.to_owned(),
                theme: theme.clone(),
                chosen: name == chosen,
                change: set(Place::In("appearance", key), Quoted(name).to_string()),
            })
            .collect()
    }

    /// The control of `list`, with its value now.
    fn list(&self, list: List) -> Control {
        let chosen = match list {
            List::Font => self.font.to_owned(),
            _ => self
                .choices(list)
                .into_iter()
                .find(|choice| choice.chosen)
                .map(|choice| choice.label)
                .unwrap_or_default(),
        };
        Control::List { list, chosen }
    }

    /// The values of `list`, in their order: one of them is chosen. The ones
    /// of the font are in [`Settings::fonts`], since they are the ones that
    /// the computer has.
    pub fn choices(&self, list: List) -> Vec<Choice> {
        let config = self.config;
        match list {
            // Each one in itself, so that whoever reads only one finds it.
            List::Language => [
                ("English", Language::English),
                ("Galego", Language::Galician),
            ]
            .map(|(label, language)| Choice {
                label: label.to_owned(),
                chosen: config.language == language,
                change: set(Place::Root("language"), Quoted(language.name()).to_string()),
            })
            .to_vec(),
            List::Mode => [
                (language::pick("Dark", "Escuro"), Mode::Dark),
                (language::pick("Light", "Claro"), Mode::Light),
                (language::pick("As Windows", "Como Windows"), Mode::System),
            ]
            .map(|(label, mode)| Choice {
                label: label.to_owned(),
                chosen: config.appearance.mode == mode,
                change: in_mode(mode),
            })
            .to_vec(),
            List::Font => Vec::new(),
            List::TabLayout => [
                ("Horizontal", TabLayout::Horizontal, "\"horizontal\""),
                ("Vertical", TabLayout::Vertical, "\"vertical\""),
            ]
            .map(|(label, value, written)| Choice {
                label: label.to_owned(),
                chosen: config.tabs.layout == value,
                change: set(Place::In("tabs", "layout"), written),
            })
            .to_vec(),
            List::DefaultProfile => {
                let default = self.profiles.default_index();
                let profiles = self.profiles.list().iter().enumerate();
                profiles
                    .map(|(index, profile)| Choice {
                        label: profile.name.clone(),
                        chosen: index == default,
                        change: set(
                            Place::Root("default_profile"),
                            Quoted(&profile.name).to_string(),
                        ),
                    })
                    .collect()
            }
            List::CloseOnExit => [
                (
                    language::pick("If it ended well", "Se acabou ben"),
                    CloseOnExit::Graceful,
                    "\"graceful\"",
                ),
                (
                    language::pick("Always", "Sempre"),
                    CloseOnExit::Always,
                    "\"always\"",
                ),
                (
                    language::pick("Never", "Nunca"),
                    CloseOnExit::Never,
                    "\"never\"",
                ),
            ]
            .map(|(label, value, written)| Choice {
                label: label.to_owned(),
                chosen: config.close_on_exit == value,
                change: set(Place::Root("close_on_exit"), written),
            })
            .to_vec(),
            List::HistorySize => {
                let now = config.history_size;
                let mut sizes = HISTORY_SIZES.to_vec();
                if let Err(at) = sizes.binary_search(&now) {
                    sizes.insert(at, now);
                }
                sizes
                    .into_iter()
                    .map(|size| Choice {
                        label: phrase!("{} lines", "{} liñas", grouped(size)),
                        chosen: size == now,
                        change: set(Place::Root("history_size"), size.to_string()),
                    })
                    .collect()
            }
            List::MaxFps => [
                (
                    language::pick("Automatic", "Automático"),
                    MaxFps::Auto,
                    "\"auto\"",
                ),
                ("30", MaxFps::Thirty, "30"),
                ("60", MaxFps::Sixty, "60"),
            ]
            .map(|(label, value, written)| Choice {
                label: label.to_owned(),
                chosen: config.max_fps == value,
                change: set(Place::Root("max_fps"), written),
            })
            .to_vec(),
        }
    }

    /// The fonts to choose from, in the order of their names: `installed`,
    /// the families of the computer whose characters have the same width,
    /// and the one of the terminal, though it is not one of them. `default`
    /// is the one that meiga takes if the file says none.
    pub fn fonts(&self, installed: &[String], default: &str) -> Vec<Choice> {
        let is = |name: &str, other: &str| name.eq_ignore_ascii_case(other);
        let mut names: Vec<&str> = Vec::with_capacity(installed.len() + 1);
        for name in installed.iter().map(String::as_str).chain([self.font]) {
            if !names.iter().any(|known| is(known, name)) {
                names.push(name);
            }
        }
        insertion_sort_by(&mut names, |a, b| {
            let key = |name: &str| name.to_lowercase();
            key(a).cmp(&key(b))
        });
        let place = Place::In("appearance", "font");
        names
            .into_iter()
            .map(|name| {
                let chosen = is(name, self.font);
                if is(name, default) {
                    let label = phrase!("{name} (default)", "{name} (por defecto)");
                    let change = without(place);
                    return Choice {
                        label,
                        chosen,
                        change,
                    };
                }
                Choice {
                    label: name.to_owned(),
                    chosen,
                    change: set(place, Quoted(name).to_string()),
                }
            })
            .collect()
    }
}

/// What a change of the shortcuts writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub edits: Vec<Edit>,
    /// The shortcuts that it takes from other actions, with the action that
    /// each one had.
    pub taken: Vec<(Chord, Action)>,
}

/// Gives `chord` to `action`, in place of `old`, one of its shortcuts, if it
/// says one, over `entries`, the shortcuts of the file.
pub fn bind(entries: &[Entry], action: Action, chord: Chord, old: Option<Chord>) -> Change {
    let old = old.filter(|old| *old != chord);
    let taken = Shortcuts::new(entries)
        .action(chord)
        .filter(|before| *before != action);
    Change {
        edits: old
            .and_then(|old| give(entries, old, None))
            .into_iter()
            .chain(give(entries, chord, Some(action)))
            .collect(),
        taken: taken.map(|before| (chord, before)).into_iter().collect(),
    }
}

/// Takes `chord` away from its action: its key goes to the program.
pub fn free(entries: &[Entry], chord: Chord) -> Change {
    Change {
        edits: give(entries, chord, None).into_iter().collect(),
        taken: Vec::new(),
    }
}

/// What writes that meiga has `mode`: the button of the bar does it too.
pub fn in_mode(mode: Mode) -> Edit {
    let value = Quoted(mode.name()).to_string();
    set(Place::In("appearance", "mode"), value)
}

/// What writes that the column of the tabs has `width`, in pixels at a scale
/// of 100 %: pulling its edge does it too.
pub fn with_width(width: u16) -> Edit {
    set(Place::In("tabs", "width"), width.to_string())
}

/// Gives `action` the shortcuts that meiga has for it, and only them: the
/// file says nothing of them, nor of the others that it had.
pub fn reset(entries: &[Entry], action: Action) -> Change {
    let own = Shortcuts::default();
    let mut change = Change::default();
    for entry in entries {
        let is_own = own.action(entry.chord) == Some(action);
        if !is_own && entry.action != Some(action) {
            continue;
        }
        change.edits.push(without(Place::Shortcut(entry.chord)));
        if let Some(other) = entry.action.filter(|other| *other != action) {
            change.taken.push((entry.chord, other));
        }
    }
    change
}

/// What makes `chord` do `action`, or nothing, if it does not already: if
/// that is what meiga has for it, the file has nothing to say.
fn give(entries: &[Entry], chord: Chord, action: Option<Action>) -> Option<Edit> {
    if Shortcuts::new(entries).action(chord) == action {
        return None;
    }
    let place = Place::Shortcut(chord);
    if Shortcuts::default().action(chord) == action {
        return Some(without(place));
    }
    let name = action.map_or_else(|| shortcut::NONE.to_owned(), Action::name);
    Some(set(place, Quoted(&name).to_string()))
}

/// The chords that do `action`, in the order in which the menus look for
/// one.
fn chords_of(shortcuts: &Shortcuts, action: Action) -> Vec<Chord> {
    shortcuts
        .list()
        .iter()
        .filter(|(_, known)| *known == action)
        .map(|&(chord, _)| chord)
        .collect()
}

fn row(label: &str, note: &'static str, control: Control) -> Row {
    Row {
        label: label.to_owned(),
        note,
        control,
    }
}

/// The change that writes `value` in `place`.
fn set(place: Place, value: impl Into<String>) -> Edit {
    Edit {
        place,
        effect: Effect::Set(value.into()),
    }
}

/// The change that takes the key of `place` out of the file.
const fn without(place: Place) -> Edit {
    Edit {
        place,
        effect: Effect::Remove,
    }
}

fn switch(place: Place, on: bool) -> Control {
    Control::Switch {
        on,
        change: set(place, (!on).to_string()),
    }
}

/// A number that goes from tenth to tenth in `range`, though the file can
/// say others between them, as 1.45: from it, the next ones are 1.4 and 1.5.
fn tenths(place: Place, value: f32, range: &RangeInclusive<f32>) -> Control {
    // In hundredths, since a tenth has no exact value in binary. The range
    // is of a few units.
    let hundredths = |value: f32| (value * 100.0).round() as i32;
    let now = hundredths(value);
    let to = |next: i32| {
        let next = next.clamp(hundredths(*range.start()), hundredths(*range.end()));
        (next != now).then(|| set(place, format!("{}.{}", next / 100, next % 100 / 10)))
    };
    Control::Number {
        text: match now % 10 {
            0 => format!("{}.{}", now / 100, now % 100 / 10),
            _ => format!("{}.{:02}", now / 100, now % 100),
        },
        less: to((now - 1).div_euclid(10) * 10),
        more: to(now.div_euclid(10) * 10 + 10),
    }
}

/// `bell` as the file writes it: with one name, or as a list.
fn bell_value(bell: Bell) -> String {
    let names: Vec<&str> = [
        (bell.audible, "\"audible\""),
        (bell.window, "\"window\""),
        (bell.taskbar, "\"taskbar\""),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect();
    match names.as_slice() {
        [] => "\"none\"".to_owned(),
        [name] => (*name).to_owned(),
        [_, _, _] => "\"all\"".to_owned(),
        names => format!("[{}]", names.join(", ")),
    }
}

/// A number with its thousands apart, as `10,000`, or `10.000` in Galician.
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let separator = language::pick(",", ".");
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.char_indices() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            text.push_str(separator);
        }
        text.push(digit);
    }
    text
}
