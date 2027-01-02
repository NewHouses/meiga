//! The configuration file, `config.toml` (ADR 0022 and ADR 0055): the
//! language of the texts (ADR 0072), the default profile, whether PowerShell, cmd and bash in WSL get the shell integration
//! of meiga (ADR 0033, ADR 0034 and ADR 0035), whether meiga saves and
//! restores its session (ADR 0050), how many frames per second it draws at
//! most (ADR 0017), which tabs close when their program ends (ADR 0024), how
//! the bell of a tab warns, whether a tab shows a spinner while something
//! works in it (ADR 0068), how many lines of history each tab keeps, the
//! entries that change, hide or add to the profiles that meiga finds, the
//! shortcuts that change the ones of meiga (ADR 0023), the folders that the
//! search of the explorer skips (ADR 0040), the favourite folders (ADR 0070),
//! the look of meiga: its dark theme and its light one, and which of them it
//! has (ADR 0067), whether the background of the terminal is a gradient, the
//! gamma and the contrast of its text (ADR 0054), and its font; whether the
//! tabs go in the bar or in a column, and how they are in it (ADR 0069); and
//! the own themes, with the names of the colours of the schemes of Windows
//! Terminal.
//!
//! ```toml
//! language = "galician"
//! default_profile = "Ubuntu"
//! shell_integration = false
//! session = false
//! max_fps = 30
//! close_on_exit = "always"
//! bell = ["audible", "taskbar"]
//! spinner = false
//! history_size = 20000
//!
//! [[profiles]]
//! name = "Command Prompt"
//! hidden = true
//!
//! [[profiles]]
//! name = "Build"
//! command = 'pwsh -NoExit -File "%USERPROFILE%\build.ps1"'
//! directory = 'C:\src\meiga'
//!
//! [shortcuts]
//! "ctrl+t" = "new_tab"
//! "ctrl+6" = "none"
//!
//! [explorer]
//! ignore = [".git", "node_modules", "target", "dist"]
//! favorites = ['C:\src\meiga', '~\Documents']
//!
//! [appearance]
//! mode = "system"
//! theme = "Campbell"
//! light_theme = "clareira"
//! gradient = true
//! gamma = 1.8
//! contrast = 0.5
//! font = "Consolas"
//! size = 11
//! builtin_glyphs = false
//!
//! [tabs]
//! layout = "vertical"
//! folders = true
//! width = 240
//!
//! [[themes]]
//! name = "Campbell"
//! background = "#0C0C0C"
//! foreground = "#CCCCCC"
//! red = "#C50F1F"
//! ```
//!
//! The file is optional: meiga reads it when it starts, and again when its
//! window gets the focus, if the file changed. A file that is not TOML, that
//! is not UTF-8 text, or that has more than 1 MiB, is ignored whole; a value
//! that is wrong, or a key that meiga does not know, only itself; a profile
//! without a name, or with the name of another one, all of it; an own theme
//! without a name, without its background or its text, or with the name of
//! another one, all of it; a shortcut that is wrong, or whose chord an
//! earlier one has, only itself; and a name of a folder to skip, or the path
//! of a favourite, that is wrong, only itself. Each of them is a [`Problem`],
//! with its line and its column, which the window shows.
//!
//! The file is read without serde: the parser of the `toml` crate gives each
//! key and each value with its place in the file, and this module takes the
//! ones that it knows.

pub mod edit;

use std::borrow::{Borrow, Cow};
use std::fmt;
use std::ops::{Range, RangeInclusive};
use std::str;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::color::Rgb;
use crate::explorer::favorite;
use crate::language::{self, Language};
use crate::phrase;
use crate::shortcut::{self, Action, Chord};
use crate::sort::insertion_sort_by;
use crate::term::{MAX_SCROLLBACK_LINES, SCROLLBACK_LINES};
use crate::theme::{self, Colors, Gradient, Scheme, Theme};

/// The largest file that meiga reads: a configuration has a few hundred
/// bytes.
pub const MAX_SIZE: usize = 1 << 20;

/// The file that "Open config.toml" creates when there is none (subphase
/// 8.4): each setting with its default value, commented, and examples of
/// the others, in English, as the menus.
pub const EXAMPLE: &str = include_str!("config.example.toml");

/// The byte order mark of UTF-8, which some editors write at the start.
pub(crate) const BOM: &[u8] = b"\xef\xbb\xbf";

/// A place in the file: its line and its column, both from 1. The column
/// counts characters, as editors do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

/// Something wrong in the configuration, which meiga ignores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Where it is, if it is in one place of the file.
    pub at: Option<Position>,
    pub message: String,
}

impl Problem {
    pub fn new(at: Option<Position>, message: impl Into<String>) -> Self {
        Self {
            at,
            message: message.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.at {
            Some(at) => write!(
                f,
                "{} {}, {} {}: {}",
                language::pick("Line", "Liña"),
                at.line,
                language::pick("column", "columna"),
                at.column,
                self.message
            ),
            None => f.write_str(&self.message),
        }
    }
}

/// A value of the file, and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting<T> {
    pub value: T,
    pub at: Position,
}

/// An entry of `[[profiles]]`: what changes in the profile `name`, which
/// meiga found, or a new profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileEntry {
    pub name: String,
    /// The command line, as the program reads it, with `%NAME%` variables.
    pub command: Option<String>,
    /// The folder where it starts, with `%NAME%` variables: `~` is the home
    /// folder.
    pub directory: Option<String>,
    /// Whether the menu leaves it out.
    pub hidden: bool,
}

/// What the configuration file says.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The language of the texts of meiga, from `language`: English, unless
    /// the file says `"galician"` (ADR 0072).
    pub language: Language,
    /// The name of the profile that the button + opens.
    pub default_profile: Option<Setting<String>>,
    /// Whether PowerShell loads the shell integration of meiga, cmd gets its
    /// `PROMPT`, and bash in WSL gets the path of its script: yes, unless the
    /// file says `shell_integration = false`.
    pub shell_integration: bool,
    /// Whether meiga saves its session in `session.toml` and restores it
    /// when it starts: yes, unless the file says `session = false` (ADR
    /// 0050). Then it neither reads nor writes the file, which stays.
    pub session: bool,
    /// The entries of `[[profiles]]`, in the order of the file.
    pub profiles: Vec<ProfileEntry>,
    /// The entries of `[shortcuts]`, in the order of the file, each chord
    /// once.
    pub shortcuts: Vec<shortcut::Entry>,
    /// The names of the folders that the search below a folder of the
    /// explorer skips, from `ignore` in `[explorer]`, in the order of the
    /// file: in place of the ones of meiga (`explorer::IGNORED`), if the
    /// file has it.
    pub explorer_ignore: Option<Vec<String>>,
    /// The paths of the favourite folders, from `favorites` in `[explorer]`,
    /// in the order of the file, and as it writes them
    /// (`explorer::favorite::Favorites`).
    pub explorer_favorites: Vec<String>,
    /// The look of meiga, from `[appearance]` (ADR 0054), with the own
    /// themes of `[[themes]]` (ADR 0055).
    pub appearance: Appearance,
    /// Where the tabs go, and how they are there, from `[tabs]` (ADR 0069).
    pub tabs: Tabs,
    /// The own themes, from `[[themes]]`, in the order of the file, with
    /// their names: the ones that the settings page offers after the ones of
    /// meiga (subphase 10.1).
    pub own_themes: Vec<(String, Theme)>,
    /// How many frames per second meiga draws at most (ADR 0017), from
    /// `max_fps`: as many as `auto` says, unless the file says 30 or 60.
    pub max_fps: MaxFps,
    /// Which tabs close when their program ends (ADR 0024), from
    /// `close_on_exit`: the ones that end cleanly, unless the file says
    /// otherwise.
    pub close_on_exit: CloseOnExit,
    /// How the bell of a tab warns, from `bell`: with the taskbar, unless
    /// the file says otherwise.
    pub bell: Bell,
    /// Whether a tab shows a ring that turns while something works in it:
    /// yes, unless the file says `spinner = false` (ADR 0068).
    pub spinner: bool,
    /// How many lines of history each tab keeps, from `history_size`, as
    /// `historySize` of Windows Terminal: [`SCROLLBACK_LINES`], unless the
    /// file says from 0 to [`MAX_SCROLLBACK_LINES`] (subphase 8.6).
    pub history_size: usize,
}

impl Config {
    /// The lines of history that `history_size` can say.
    pub const HISTORY_SIZE: RangeInclusive<usize> = 0..=MAX_SCROLLBACK_LINES;

    /// All the themes, each with its name: the ones of meiga, and then the
    /// own ones.
    pub fn themes(&self) -> impl Iterator<Item = (&str, &Theme)> {
        let own = self.own_themes.iter();
        theme::THEMES
            .iter()
            .map(|&(name, theme)| (name, theme))
            .chain(own.map(|(name, theme)| (name.as_str(), theme)))
    }

    /// The ones of `scheme`: the ones that `theme` can name, if it is dark,
    /// and `light_theme`, if it is light.
    pub fn themes_of(&self, scheme: Scheme) -> impl Iterator<Item = (&str, &Theme)> {
        self.themes()
            .filter(move |(_, theme)| theme.scheme() == scheme)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::default(),
            default_profile: None,
            shell_integration: true,
            session: true,
            profiles: Vec::new(),
            shortcuts: Vec::new(),
            explorer_ignore: None,
            explorer_favorites: Vec::new(),
            appearance: Appearance::default(),
            tabs: Tabs::default(),
            own_themes: Vec::new(),
            max_fps: MaxFps::Auto,
            close_on_exit: CloseOnExit::Graceful,
            bell: Bell::TASKBAR,
            spinner: true,
            history_size: SCROLLBACK_LINES,
        }
    }
}

/// How many frames per second meiga draws at most, from `max_fps` (ADR
/// 0017).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaxFps {
    /// 30 in remote sessions, over Remote Desktop, and 60 locally.
    Auto,
    Thirty,
    Sixty,
}

impl MaxFps {
    /// The frames per second, in a remote session or not.
    pub const fn fps(self, remote: bool) -> u32 {
        match self {
            Self::Auto if remote => 30,
            Self::Auto | Self::Sixty => 60,
            Self::Thirty => 30,
        }
    }
}

/// Which tabs close when their program ends, from `close_on_exit`, with
/// the names of `closeOnExit` of Windows Terminal (ADR 0024). The others
/// keep the line of the end, until Enter restarts them or Ctrl+D closes
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseOnExit {
    /// The ones whose program ends with the exit code 0.
    Graceful,
    /// All of them.
    Always,
    /// None of them.
    Never,
}

/// How the bell of a tab warns, from `bell`, as `bellStyle` of Windows
/// Terminal: a tab that is not shown also shows its indicator in the bar
/// (ADR 0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bell {
    /// The error sound of the system.
    pub audible: bool,
    /// A flash of the terminal, if the tab is shown.
    pub window: bool,
    /// The button of the window in the taskbar flashes, if the window does
    /// not have the focus.
    pub taskbar: bool,
}

impl Bell {
    pub const NONE: Self = Self {
        audible: false,
        window: false,
        taskbar: false,
    };
    pub const AUDIBLE: Self = Self {
        audible: true,
        ..Self::NONE
    };
    pub const WINDOW: Self = Self {
        window: true,
        ..Self::NONE
    };
    pub const TASKBAR: Self = Self {
        taskbar: true,
        ..Self::NONE
    };
    pub const ALL: Self = Self {
        audible: true,
        window: true,
        taskbar: true,
    };
}

/// Which of its two themes meiga has, from `mode` in `[appearance]` (ADR
/// 0067).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// The dark one.
    #[default]
    Dark,
    /// The light one.
    Light,
    /// The one of the mode that the apps have in Windows.
    System,
}

impl Mode {
    /// The one that always has the theme of `scheme`.
    pub const fn of(scheme: Scheme) -> Self {
        match scheme {
            Scheme::Dark => Self::Dark,
            Scheme::Light => Self::Light,
        }
    }

    /// Whether meiga has its dark theme or its light one, if the apps have
    /// `windows` in Windows.
    pub const fn scheme(self, windows: Scheme) -> Scheme {
        match self {
            Self::Dark => Scheme::Dark,
            Self::Light => Scheme::Light,
            Self::System => windows,
        }
    }

    /// What the file says for it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }
}

/// The look of meiga, from `[appearance]` (ADR 0054, ADR 0055 and ADR 0067):
/// its themes, whether the background of the terminal is the gradient of its
/// theme, how its text mixes with its background, and its font.
#[derive(Clone, Debug, PartialEq)]
pub struct Appearance {
    /// Which of the two themes meiga has: the dark one, unless the file says
    /// another thing.
    pub mode: Mode,
    /// The dark theme: the default one, `fraga`, unless the file names
    /// another one of meiga, or an own one of `[[themes]]`.
    pub theme: Theme,
    /// Its name, as meiga or `[[themes]]` writes it, which may not have the
    /// same capital letters as `theme`.
    pub theme_name: String,
    /// The light theme, from `light_theme`: the one of meiga, `clareira`,
    /// unless the file names an own one; and its name.
    pub light_theme: Theme,
    pub light_theme_name: String,
    /// Whether the background of the terminal is the gradient of its theme:
    /// no, unless the file says `gradient = true`.
    pub gradient: bool,
    /// The gamma and the contrast of the text, as `meiga_render::Blending`
    /// takes them: unless the file says others, in [`Appearance::GAMMA`] and
    /// [`Appearance::CONTRAST`], the ones that match Windows Terminal (ADR
    /// 0010).
    pub gamma: f32,
    pub contrast: f32,
    /// The family of the font of the terminal that the file says, and where:
    /// without it, or if it is not installed, Cascadia Mono, or else
    /// Consolas.
    pub font: Option<Setting<String>>,
    /// The size of the font of the terminal, in points, before the zoom: 12,
    /// unless the file says another one in [`Appearance::SIZE`].
    pub size: u16,
    /// Whether meiga draws the characters of boxes, blocks and Powerline
    /// itself (ADR 0053), as `font.builtinGlyphs` of Windows Terminal: yes,
    /// unless the file says `builtin_glyphs = false`, and then they come
    /// from the font.
    pub builtin_glyphs: bool,
}

impl Appearance {
    /// The gammas that the file can ask for: the ones of ClearType, which
    /// Windows keeps from 1000 to 2200.
    pub const GAMMA: RangeInclusive<f32> = 1.0..=2.2;
    /// The contrasts that the file can ask for: from none to as much again
    /// as the coverage of the edges of black text.
    pub const CONTRAST: RangeInclusive<f32> = 0.0..=1.0;
    /// The sizes of the font that the file can ask for, in whole points:
    /// the ones of the zoom.
    pub const SIZE: RangeInclusive<u16> = 6..=72;

    /// The theme of `scheme`: the dark one, or the light one.
    pub const fn theme_of(&self, scheme: Scheme) -> &Theme {
        match scheme {
            Scheme::Dark => &self.theme,
            Scheme::Light => &self.light_theme,
        }
    }
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            theme: theme::DEFAULT,
            theme_name: theme::DEFAULT_NAME.to_owned(),
            light_theme: theme::DEFAULT_LIGHT,
            light_theme_name: theme::DEFAULT_LIGHT_NAME.to_owned(),
            gradient: false,
            gamma: 1.5,
            contrast: 0.5,
            font: None,
            size: 12,
            builtin_glyphs: true,
        }
    }
}

/// Where the tabs go, from `layout` in `[tabs]` (ADR 0069).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabLayout {
    /// In a row, in the bar at the top of the window.
    #[default]
    Horizontal,
    /// In a column, on the left of the window.
    Vertical,
}

/// The tabs, from `[tabs]` (ADR 0069): where they go, and how they are in
/// their column, if they go in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tabs {
    /// In the bar, unless the file says `layout = "vertical"`.
    pub layout: TabLayout,
    /// Whether each tab of the column has its folder in a second line, below
    /// its title: no, unless the file says `folders = true`.
    pub folders: bool,
    /// The width of the column, in pixels at a scale of 100 %: 200, unless
    /// the file says another one in [`Tabs::WIDTH`].
    pub width: u16,
}

impl Tabs {
    /// The widths that the column can have.
    pub const WIDTH: RangeInclusive<u16> = 120..=480;
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            layout: TabLayout::default(),
            folders: false,
            width: 200,
        }
    }
}

/// Reads the configuration in `bytes`, the contents of the file. Returns it,
/// with the problems of what it ignored, in the order of the file; or the
/// problem that makes it ignore all of it. The problems are in the language
/// that the file says.
pub fn parse(bytes: &[u8]) -> Result<(Config, Vec<Problem>), Problem> {
    let text = text_of(bytes)?;
    let table = table_of(text)?;
    let mut reader = Reader {
        text,
        problems: Vec::new(),
    };
    let config = language::with(language_of(table.get_ref()), || {
        reader.config(table.get_ref())
    });
    let mut problems = reader.problems;
    sort(&mut problems);
    Ok((config, problems))
}

/// The language that `table`, the one of the file, says, or else the default
/// one: before the other keys, whose problems it writes.
fn language_of(table: &DeTable<'_>) -> Language {
    let named = table.iter().find(|(key, _)| key.get_ref() == "language");
    match named.map(|(_, value)| value.get_ref()) {
        Some(DeValue::String(name)) if name.eq_ignore_ascii_case(Language::Galician.name()) => {
            Language::Galician
        }
        _ => Language::default(),
    }
}

/// The text of the file with these `bytes`, without its byte order mark: a
/// file that is too long, or that is not UTF-8 text, has none.
fn text_of(bytes: &[u8]) -> Result<&str, Problem> {
    if bytes.len() > MAX_SIZE {
        return Err(Problem::new(
            None,
            language::pick(
                "the file has more than 1 MiB",
                "o ficheiro ten máis de 1 MiB",
            ),
        ));
    }
    let bytes = bytes.strip_prefix(BOM).unwrap_or(bytes);
    str::from_utf8(bytes).map_err(|error| {
        // The text is valid up to where the error is.
        let valid = str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or_default();
        Problem::new(
            Some(position(valid, valid.len())),
            language::pick("the file is not UTF-8 text", "o ficheiro non é texto UTF-8"),
        )
    })
}

/// The keys and the values of `text`, with their places in it, if it is
/// TOML.
fn table_of(text: &str) -> Result<Spanned<DeTable<'_>>, Problem> {
    DeTable::parse(text).map_err(|error| {
        let at = error.span().map(|span| position(text, span.start));
        Problem::new(at, error.message())
    })
}

/// Puts `problems` in the order of the file: by their place, and the ones
/// that have none at the end.
pub fn sort(problems: &mut [Problem]) {
    let key = |problem: &Problem| (problem.at.is_none(), problem.at);
    insertion_sort_by(problems, |a, b| key(a).cmp(&key(b)));
}

/// Takes the values that meiga knows from the tables of a file, and notes
/// the problems of the others.
struct Reader<'a> {
    text: &'a str,
    problems: Vec<Problem>,
}

type Key<'i> = Spanned<Cow<'i, str>>;
type Value<'i> = Spanned<DeValue<'i>>;

/// The themes that `[appearance]` names, and where it does: the dark one,
/// and the light one.
#[derive(Default)]
struct Named {
    dark: Option<(String, Range<usize>)>,
    light: Option<(String, Range<usize>)>,
}

impl Reader<'_> {
    fn config(&mut self, table: &DeTable<'_>) -> Config {
        let mut config = Config::default();
        // The table gives its keys in the order of their text, and
        // `[appearance]` may name own themes of `[[themes]]`, which comes
        // after it: the names wait until all the themes are read.
        let mut named = Named::default();
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "language" => {
                    config.language = self.language(key, value).unwrap_or(config.language);
                }
                "default_profile" => {
                    config.default_profile = self.string(key, value).map(|name| Setting {
                        value: name,
                        at: self.at(value.span()),
                    });
                }
                "shell_integration" => {
                    config.shell_integration =
                        self.boolean(key, value).unwrap_or(config.shell_integration);
                }
                "session" => {
                    config.session = self.boolean(key, value).unwrap_or(config.session);
                }
                "max_fps" => config.max_fps = self.max_fps(key, value).unwrap_or(config.max_fps),
                "close_on_exit" => {
                    config.close_on_exit = self
                        .close_on_exit(key, value)
                        .unwrap_or(config.close_on_exit);
                }
                "bell" => config.bell = self.bell(key, value).unwrap_or(config.bell),
                "spinner" => {
                    config.spinner = self.boolean(key, value).unwrap_or(config.spinner);
                }
                "history_size" => {
                    config.history_size = self
                        .whole(key, value, Config::HISTORY_SIZE)
                        .unwrap_or(config.history_size);
                }
                "profiles" => config.profiles = self.profiles(key, value),
                "shortcuts" => config.shortcuts = self.shortcuts(key, value),
                "explorer" => self.explorer(key, value, &mut config),
                "appearance" => named = self.appearance(key, value, &mut config.appearance),
                "tabs" => self.tabs(key, value, &mut config.tabs),
                "themes" => config.own_themes = self.themes(key, value),
                _ => self.unknown(key),
            }
        }
        if let Some((name, theme)) = self.theme(&config, Scheme::Dark, named.dark) {
            config.appearance.theme = theme;
            config.appearance.theme_name = name;
        }
        if let Some((name, theme)) = self.theme(&config, Scheme::Light, named.light) {
            config.appearance.light_theme = theme;
            config.appearance.light_theme_name = name;
        }
        config
    }

    /// The theme that `[appearance]` names for `scheme`, and its name as
    /// meiga or `[[themes]]` writes it. One of the other scheme goes in the
    /// other key.
    fn theme(
        &mut self,
        config: &Config,
        scheme: Scheme,
        named: Option<(String, Range<usize>)>,
    ) -> Option<(String, Theme)> {
        let (name, span) = named?;
        let message = match config
            .themes()
            .find(|(known, _)| known.eq_ignore_ascii_case(&name))
        {
            Some((name, theme)) if theme.scheme() == scheme => {
                return Some((name.to_owned(), theme.clone()));
            }
            Some((name, _)) => match scheme {
                Scheme::Dark => phrase!(
                    "`{name}` is a light theme, which goes in `light_theme`",
                    "`{name}` é un tema claro, que vai en `light_theme`"
                ),
                Scheme::Light => phrase!(
                    "`{name}` is a dark theme, which goes in `theme`",
                    "`{name}` é un tema escuro, que vai en `theme`"
                ),
            },
            None => {
                let names: Vec<&str> = config.themes_of(scheme).map(|(name, _)| name).collect();
                phrase!(
                    "`{name}` is not a theme: {}",
                    "`{name}` non é un tema: {}",
                    either(&names)
                )
            }
        };
        self.problem(span, message);
        None
    }

    /// The table `[appearance]`: what it says of the look of meiga goes over
    /// `appearance`. Returns the names of the themes that it chooses, which
    /// may be own ones.
    fn appearance(
        &mut self,
        key: &Key<'_>,
        value: &Value<'_>,
        appearance: &mut Appearance,
    ) -> Named {
        let mut named = Named::default();
        let Some(table) = self.table(key, value) else {
            return named;
        };
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "mode" => appearance.mode = self.mode(key, value).unwrap_or(appearance.mode),
                "theme" => {
                    named.dark = self.string(key, value).map(|name| (name, value.span()));
                }
                "light_theme" => {
                    named.light = self.string(key, value).map(|name| (name, value.span()));
                }
                "gradient" => {
                    appearance.gradient = self.boolean(key, value).unwrap_or(appearance.gradient);
                }
                "gamma" => {
                    appearance.gamma = self
                        .number(key, value, Appearance::GAMMA)
                        .unwrap_or(appearance.gamma);
                }
                "contrast" => {
                    appearance.contrast = self
                        .number(key, value, Appearance::CONTRAST)
                        .unwrap_or(appearance.contrast);
                }
                "font" => {
                    if let Some(font) = self.string(key, value) {
                        appearance.font = Some(Setting {
                            value: font,
                            at: self.at(value.span()),
                        });
                    }
                }
                "size" => {
                    appearance.size = self
                        .whole(key, value, Appearance::SIZE)
                        .unwrap_or(appearance.size);
                }
                "builtin_glyphs" => {
                    appearance.builtin_glyphs = self
                        .boolean(key, value)
                        .unwrap_or(appearance.builtin_glyphs);
                }
                _ => self.unknown(key),
            }
        }
        named
    }

    /// `language`: `"english"` or `"galician"`, in any case.
    fn language(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<Language> {
        let languages = [Language::English, Language::Galician];
        self.one_of(key, value, &languages.map(|known| (known.name(), known)))
    }

    /// `mode`: `"dark"`, `"light"` or `"system"`, in any case.
    fn mode(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<Mode> {
        let modes = [Mode::Dark, Mode::Light, Mode::System];
        self.one_of(key, value, &modes.map(|mode| (mode.name(), mode)))
    }

    /// The table `[tabs]`: what it says of them goes over `tabs`.
    fn tabs(&mut self, key: &Key<'_>, value: &Value<'_>, tabs: &mut Tabs) {
        let Some(table) = self.table(key, value) else {
            return;
        };
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "layout" => {
                    let layouts = [
                        ("horizontal", TabLayout::Horizontal),
                        ("vertical", TabLayout::Vertical),
                    ];
                    tabs.layout = self.one_of(key, value, &layouts).unwrap_or(tabs.layout);
                }
                "folders" => tabs.folders = self.boolean(key, value).unwrap_or(tabs.folders),
                "width" => {
                    tabs.width = self.whole(key, value, Tabs::WIDTH).unwrap_or(tabs.width);
                }
                _ => self.unknown(key),
            }
        }
    }

    /// The whole number of `value`, if it is an integer in `range`.
    fn whole<T>(&mut self, key: &Key<'_>, value: &Value<'_>, range: RangeInclusive<T>) -> Option<T>
    where
        T: TryFrom<i64> + PartialOrd + fmt::Display,
    {
        let text = match value.get_ref() {
            DeValue::Integer(integer) => {
                if let Ok(number) = i64::from_str_radix(integer.as_str(), integer.radix())
                    && let Ok(number) = T::try_from(number)
                    && range.contains(&number)
                {
                    return Some(number);
                }
                integer.to_string()
            }
            DeValue::Float(float) => float.to_string(),
            other => kind(other).to_owned(),
        };
        self.problem(
            value.span(),
            phrase!(
                "`{}` has to be a whole number from {} to {}, not {text}",
                "`{}` ten que ser un número enteiro de {} a {}, e non {text}",
                key.get_ref(),
                range.start(),
                range.end()
            ),
        );
        None
    }

    /// `max_fps`: `"auto"`, in any case, 30 or 60.
    fn max_fps(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<MaxFps> {
        let fps = match value.get_ref() {
            DeValue::String(text) if text.eq_ignore_ascii_case("auto") => Some(MaxFps::Auto),
            DeValue::Integer(integer) => {
                match i64::from_str_radix(integer.as_str(), integer.radix()) {
                    Ok(30) => Some(MaxFps::Thirty),
                    Ok(60) => Some(MaxFps::Sixty),
                    _ => None,
                }
            }
            _ => None,
        };
        if fps.is_none() {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be \"auto\", 30 or 60, not {}",
                    "`{}` ten que ser \"auto\", 30 ou 60, e non {}",
                    key.get_ref(),
                    shown(value.get_ref())
                ),
            );
        }
        fps
    }

    /// `close_on_exit`: `"graceful"`, `"always"` or `"never"`, in any case.
    fn close_on_exit(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<CloseOnExit> {
        let closes = [
            ("graceful", CloseOnExit::Graceful),
            ("always", CloseOnExit::Always),
            ("never", CloseOnExit::Never),
        ];
        self.one_of(key, value, &closes)
    }

    /// The one of `values` whose name `value` is, in any case.
    fn one_of<T: Copy>(
        &mut self,
        key: &Key<'_>,
        value: &Value<'_>,
        values: &[(&str, T)],
    ) -> Option<T> {
        if let DeValue::String(text) = value.get_ref()
            && let Some((_, found)) = values
                .iter()
                .find(|(name, _)| text.eq_ignore_ascii_case(name))
        {
            return Some(*found);
        }
        let names: Vec<String> = values
            .iter()
            .map(|(name, _)| format!("\"{name}\""))
            .collect();
        self.problem(
            value.span(),
            phrase!(
                "`{}` has to be {}, not {}",
                "`{}` ten que ser {}, e non {}",
                key.get_ref(),
                either(&names),
                shown(value.get_ref())
            ),
        );
        None
    }

    /// `bell`: `"none"`, `"audible"`, `"window"`, `"taskbar"` or `"all"`, in
    /// any case, or an array of the three styles, which are left out with
    /// their problem if they are wrong.
    fn bell(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<Bell> {
        match value.get_ref() {
            DeValue::String(text) => {
                let bell = match text.to_ascii_lowercase().as_str() {
                    "none" => Some(Bell::NONE),
                    "audible" => Some(Bell::AUDIBLE),
                    "window" => Some(Bell::WINDOW),
                    "taskbar" => Some(Bell::TASKBAR),
                    "all" => Some(Bell::ALL),
                    _ => None,
                };
                if bell.is_none() {
                    self.bell_problem(key, value);
                }
                bell
            }
            DeValue::Array(array) => {
                let mut bell = Bell::NONE;
                for item in array {
                    match item.get_ref() {
                        DeValue::String(text) if text.eq_ignore_ascii_case("audible") => {
                            bell.audible = true;
                        }
                        DeValue::String(text) if text.eq_ignore_ascii_case("window") => {
                            bell.window = true;
                        }
                        DeValue::String(text) if text.eq_ignore_ascii_case("taskbar") => {
                            bell.taskbar = true;
                        }
                        other => self.problem(
                            item.span(),
                            phrase!("a style of `{}` has to be \"audible\", \"window\" or \"taskbar\", not {}", "un estilo de `{}` ten que ser \"audible\", \"window\" ou \"taskbar\", e non {}",
                                key.get_ref(),
                                shown(other)
                            ),
                        ),
                    }
                }
                Some(bell)
            }
            _ => {
                self.bell_problem(key, value);
                None
            }
        }
    }

    fn bell_problem(&mut self, key: &Key<'_>, value: &Value<'_>) {
        self.problem(
            value.span(),
            phrase!("`{}` has to be \"none\", \"audible\", \"window\", \"taskbar\" or \"all\", or an array of the three styles, not {}", "`{}` ten que ser \"none\", \"audible\", \"window\", \"taskbar\" ou \"all\", ou unha lista dos tres estilos, e non {}",
                key.get_ref(),
                shown(value.get_ref())
            ),
        );
    }

    /// The entries of `[[themes]]`, the own themes, with their names, in the
    /// order of the file. One without a name, without a background or a
    /// text, or whose name another theme has, is left out with its problem.
    fn themes(&mut self, key: &Key<'_>, value: &Value<'_>) -> Vec<(String, Theme)> {
        let DeValue::Array(array) = value.get_ref() else {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be an array of tables ([[themes]]), not {}",
                    "`{}` ten que ser unha lista de táboas ([[themes]]), e non {}",
                    key.get_ref(),
                    kind(value.get_ref())
                ),
            );
            return Vec::new();
        };
        let mut themes = Vec::<(String, Theme)>::with_capacity(array.len());
        for item in array {
            let DeValue::Table(table) = item.get_ref() else {
                self.problem(
                    item.span(),
                    phrase!(
                        "a theme has to be a table, not {}",
                        "un tema ten que ser unha táboa, e non {}",
                        kind(item.get_ref())
                    ),
                );
                continue;
            };
            let Some((name, at, colors)) = self.own_theme(table, item.span()) else {
                continue;
            };
            if theme::named(&name).is_some() {
                self.problem(
                    at,
                    phrase!(
                        "`{name}` is a theme of meiga: an own theme needs another name",
                        "`{name}` é un tema de meiga: un tema propio precisa outro nome"
                    ),
                );
            } else if themes
                .iter()
                .any(|(other, _)| other.eq_ignore_ascii_case(&name))
            {
                self.problem(
                    at,
                    phrase!(
                        "another theme is already named `{name}`",
                        "outro tema xa se chama `{name}`"
                    ),
                );
            } else {
                themes.push((name, Theme::own(&colors)));
            }
        }
        themes
    }

    /// An entry of `[[themes]]`, which is `span` in the file: its name,
    /// where the name is, and its colours.
    fn own_theme(
        &mut self,
        table: &DeTable<'_>,
        span: Range<usize>,
    ) -> Option<(String, Range<usize>, Colors)> {
        let black = Rgb::new(0, 0, 0);
        let mut colors = Colors::new(black, black);
        let (mut name, mut background, mut foreground) = (None, None, None);
        // Whether it has the keys, right or wrong: a wrong one already has
        // its problem. And the name that each of the 16 colours had first,
        // which can have two names: the table gives its keys in the order of
        // their text, and they go in the order of the file.
        let (mut named, mut has_background, mut has_foreground) = (false, false, false);
        let mut said: [Option<&str>; 16] = [None; 16];
        let mut items: Vec<(&Key<'_>, &Value<'_>)> = table.iter().collect();
        insertion_sort_by(&mut items, |a, b| a.0.span().start.cmp(&b.0.span().start));
        for (key, value) in items {
            let text = key.get_ref().as_ref();
            let what = format!("`{text}`");
            match text {
                "name" => {
                    named = true;
                    name = self.string(key, value).map(|name| (name, value.span()));
                }
                "background" => {
                    has_background = true;
                    background = self.color(&what, value);
                }
                "foreground" => {
                    has_foreground = true;
                    foreground = self.color(&what, value);
                }
                "cursorColor" => colors.cursor = self.color(&what, value),
                "selectionBackground" => colors.selection = self.color(&what, value),
                "accent" => colors.accent = self.color(&what, value),
                "gradient" => colors.gradient = self.gradient(key, value),
                _ => match theme::color_index(text) {
                    Some(index) => match said[index] {
                        Some(first) => self.problem(
                            key.span(),
                            phrase!("`{text}` is the same colour as `{first}`, which the theme says already", "`{text}` é a mesma cor que `{first}`, que o tema xa di"
                            ),
                        ),
                        None => {
                            said[index] = Some(text);
                            colors.named[index] = self.color(&what, value);
                        }
                    },
                    None => self.unknown(key),
                },
            }
        }
        if !named {
            self.problem(
                span.clone(),
                language::pick("a theme needs a `name`", "un tema precisa un `name`"),
            );
        }
        let (name, at) = name?;
        let missing: Vec<&str> = [
            (has_background, "`background`"),
            (has_foreground, "`foreground`"),
        ]
        .into_iter()
        .filter_map(|(has, what)| (!has).then_some(what))
        .collect();
        if !missing.is_empty() {
            self.problem(
                span,
                phrase!(
                    "the theme `{name}` needs {}",
                    "o tema `{name}` precisa {}",
                    missing.join(language::pick(" and ", " e "))
                ),
            );
        }
        colors.background = background?;
        colors.foreground = foreground?;
        Some((name, at, colors))
    }

    /// The colour of `value`, a string as `"#rrggbb"` or `"#rgb"`, as the
    /// schemes of Windows Terminal write them; `what` is what the problem
    /// says that has to be one.
    fn color(&mut self, what: &str, value: &Value<'_>) -> Option<Rgb> {
        if let DeValue::String(text) = value.get_ref()
            && let Some(color) = parse_color(text)
        {
            return Some(color);
        }
        self.problem(
            value.span(),
            phrase!(
                "{what} has to be a colour, as \"#rrggbb\", not {}",
                "{what} ten que ser unha cor, como \"#rrggbb\", e non {}",
                shown(value.get_ref())
            ),
        );
        None
    }

    /// The gradient of `value`, an array of two colours: the top and the
    /// bottom.
    fn gradient(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<Gradient> {
        let DeValue::Array(array) = value.get_ref() else {
            self.problem(
                value.span(),
                phrase!("`{}` has to be an array of two colours, the top and the bottom, not {}", "`{}` ten que ser unha lista de dúas cores, a de arriba e a de abaixo, e non {}",
                    key.get_ref(),
                    kind(value.get_ref())
                ),
            );
            return None;
        };
        let [top, bottom] = &array[..] else {
            self.problem(
                value.span(),
                phrase!("`{}` has to be an array of two colours, the top and the bottom, not an array of {}", "`{}` ten que ser unha lista de dúas cores, a de arriba e a de abaixo, e non unha lista de {}",
                    key.get_ref(),
                    array.len()
                ),
            );
            return None;
        };
        let top = self.color(
            &phrase!("the top of `{}`", "a cor de arriba de `{}`", key.get_ref()),
            top,
        );
        let bottom = self.color(
            &phrase!(
                "the bottom of `{}`",
                "a cor de abaixo de `{}`",
                key.get_ref()
            ),
            bottom,
        );
        Some(Gradient {
            top: top?,
            bottom: bottom?,
        })
    }

    /// The number of `value`, an integer or a float, if it is in `range`.
    fn number(
        &mut self,
        key: &Key<'_>,
        value: &Value<'_>,
        range: RangeInclusive<f32>,
    ) -> Option<f32> {
        let (number, text) = match value.get_ref() {
            DeValue::Float(float) => (float.as_str().parse::<f64>().ok(), float.to_string()),
            DeValue::Integer(integer) => (
                // Large integers become the nearest float, out of the range.
                i64::from_str_radix(integer.as_str(), integer.radix())
                    .map_or(Some(f64::INFINITY), |integer| Some(integer as f64)),
                integer.to_string(),
            ),
            other => (None, kind(other).to_owned()),
        };
        // A float of 64 bits that is in the range is near enough as one of
        // 32; NaN is in none.
        if let Some(number) = number.map(|number| number as f32)
            && range.contains(&number)
        {
            return Some(number);
        }
        self.problem(
            value.span(),
            phrase!(
                "`{}` has to be a number from {:?} to {:?}, not {text}",
                "`{}` ten que ser un número de {:?} a {:?}, e non {text}",
                key.get_ref(),
                range.start(),
                range.end()
            ),
        );
        None
    }

    /// The table `[explorer]`: what it says of the explorer goes over
    /// `config`.
    fn explorer(&mut self, key: &Key<'_>, value: &Value<'_>, config: &mut Config) {
        let Some(table) = self.table(key, value) else {
            return;
        };
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "ignore" => {
                    config.explorer_ignore =
                        self.folders(key, value, language::pick("names", "nomes"), |name| {
                            if name.is_empty() {
                                Some(
                                    language::pick(
                                        "the name of a folder cannot be empty",
                                        "o nome dun cartafol non pode estar baleiro",
                                    )
                                    .to_owned(),
                                )
                            } else if name.contains(['\\', '/']) {
                                Some(phrase!(
                                    "`{name}` is not the name of a folder: it has a \\ or a /",
                                    "`{name}` non é o nome dun cartafol: ten un \\ ou un /"
                                ))
                            } else {
                                None
                            }
                        });
                }
                "favorites" => {
                    let favorites =
                        self.folders(key, value, language::pick("paths", "rutas"), |path| {
                            (!favorite::is_path(path)).then(|| {
                                phrase!(
                                    "`{path}` is not the whole path of a folder, such as C:\\src",
                                    "`{path}` non é a ruta completa dun cartafol, como C:\\src"
                                )
                            })
                        });
                    config.explorer_favorites = favorites.unwrap_or_default();
                }
                _ => self.unknown(key),
            }
        }
    }

    /// The folders of `value`, an array of strings, in its order, by their
    /// `what`, their names or their paths: one that is not a string, or that
    /// `wrong` says why it is not one, is left out, with its problem. An empty
    /// array is no folder.
    fn folders(
        &mut self,
        key: &Key<'_>,
        value: &Value<'_>,
        what: &str,
        wrong: impl Fn(&str) -> Option<String>,
    ) -> Option<Vec<String>> {
        let DeValue::Array(array) = value.get_ref() else {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be an array of {what} of folders, not {}",
                    "`{}` ten que ser unha lista de {what} de cartafoles, e non {}",
                    key.get_ref(),
                    kind(value.get_ref())
                ),
            );
            return None;
        };
        let mut folders = Vec::with_capacity(array.len());
        for item in array {
            match item.get_ref() {
                DeValue::String(folder) => match wrong(folder) {
                    Some(why) => self.problem(item.span(), why),
                    None => folders.push(folder.to_string()),
                },
                other => self.problem(
                    item.span(),
                    phrase!(
                        "a folder of `{}` has to be a string, not {}",
                        "un cartafol de `{}` ten que ser un texto, e non {}",
                        key.get_ref(),
                        kind(other)
                    ),
                ),
            }
        }
        Some(folders)
    }

    /// The entries of `[shortcuts]`: a chord, and the name of its action.
    fn shortcuts(&mut self, key: &Key<'_>, value: &Value<'_>) -> Vec<shortcut::Entry> {
        let Some(table) = self.table(key, value) else {
            return Vec::new();
        };
        // The table gives its keys in the order of their text: the entries
        // go in the order of the file, so that the first one of a chord
        // counts.
        let mut items: Vec<(&Key<'_>, &Value<'_>)> = table.iter().collect();
        insertion_sort_by(&mut items, |a, b| a.0.span().start.cmp(&b.0.span().start));
        let mut entries = Vec::<(shortcut::Entry, u32)>::with_capacity(items.len());
        for (key, value) in items {
            let text = key.get_ref();
            let chord = match Chord::parse(text) {
                Ok(chord) => chord,
                Err(_) if text.trim().is_empty() => {
                    self.problem(
                        key.span(),
                        language::pick(
                            "a shortcut cannot be empty",
                            "un atallo non pode estar baleiro",
                        ),
                    );
                    continue;
                }
                Err(error) => {
                    self.problem(
                        key.span(),
                        phrase!(
                            "`{text}` is not a shortcut: {error}",
                            "`{text}` non é un atallo: {error}"
                        ),
                    );
                    continue;
                }
            };
            let Some(name) = self.string(key, value) else {
                continue;
            };
            let action = match Action::parse(&name) {
                Ok(action) => action,
                Err(error) => {
                    self.problem(value.span(), format!("`{name}` {error}"));
                    continue;
                }
            };
            if let Some((_, line)) = entries.iter().find(|(entry, _)| entry.chord == chord) {
                let message = phrase!(
                    "`{text}` repeats the shortcut of line {line}",
                    "`{text}` repite o atallo da liña {line}"
                );
                self.problem(key.span(), message);
                continue;
            }
            let line = self.at(key.span()).line;
            entries.push((shortcut::Entry { chord, action }, line));
        }
        entries.into_iter().map(|(entry, _)| entry).collect()
    }

    /// The entries of `[[profiles]]`.
    fn profiles(&mut self, key: &Key<'_>, value: &Value<'_>) -> Vec<ProfileEntry> {
        let DeValue::Array(array) = value.get_ref() else {
            self.problem(
                value.span(),
                phrase!(
                    "`{}` has to be an array of tables ([[profiles]]), not {}",
                    "`{}` ten que ser unha lista de táboas ([[profiles]]), e non {}",
                    key.get_ref(),
                    kind(value.get_ref())
                ),
            );
            return Vec::new();
        };
        let mut entries = Vec::<ProfileEntry>::with_capacity(array.len());
        for item in array {
            let DeValue::Table(table) = item.get_ref() else {
                self.problem(
                    item.span(),
                    phrase!(
                        "a profile has to be a table, not {}",
                        "un perfil ten que ser unha táboa, e non {}",
                        kind(item.get_ref())
                    ),
                );
                continue;
            };
            let Some((entry, name)) = self.profile(table, item.span()) else {
                continue;
            };
            if entries.iter().any(|other| other.name == entry.name) {
                self.problem(
                    name,
                    phrase!(
                        "another profile is already named `{}`",
                        "outro perfil xa se chama `{}`",
                        entry.name
                    ),
                );
            } else {
                entries.push(entry);
            }
        }
        entries
    }

    /// An entry of `[[profiles]]`, which is `span` in the file, and where its
    /// name is, or `None` if it has no name.
    fn profile(
        &mut self,
        table: &DeTable<'_>,
        span: Range<usize>,
    ) -> Option<(ProfileEntry, Range<usize>)> {
        let mut name = None;
        let mut named = false;
        let (mut command, mut directory, mut hidden) = (None, None, false);
        for (key, value) in table {
            match key.get_ref().as_ref() {
                "name" => {
                    named = true;
                    name = self.string(key, value).map(|name| (name, value.span()));
                }
                "command" => command = self.string(key, value),
                "directory" => directory = self.string(key, value),
                "hidden" => hidden = self.boolean(key, value).unwrap_or(hidden),
                _ => self.unknown(key),
            }
        }
        // A name that is wrong already has its problem.
        if !named {
            self.problem(
                span,
                language::pick("a profile needs a `name`", "un perfil precisa un `name`"),
            );
        }
        let (name, at) = name?;
        Some((
            ProfileEntry {
                name,
                command,
                directory,
                hidden,
            },
            at,
        ))
    }

    /// The table of `value`, if it is one: `[key]` in the file.
    fn table<'v, 'i>(&mut self, key: &Key<'_>, value: &'v Value<'i>) -> Option<&'v DeTable<'i>> {
        match value.get_ref() {
            DeValue::Table(table) => Some(table),
            other => {
                let name = key.get_ref();
                self.problem(
                    value.span(),
                    phrase!(
                        "`{name}` has to be a table ([{name}]), not {}",
                        "`{name}` ten que ser unha táboa ([{name}]), e non {}",
                        kind(other)
                    ),
                );
                None
            }
        }
    }

    /// The text of `value`, if it is a string that is not empty.
    fn string(&mut self, key: &Key<'_>, value: &Value<'_>) -> Option<String> {
        match value.get_ref() {
            DeValue::String(text) if text.is_empty() => {
                self.problem(
                    value.span(),
                    phrase!(
                        "`{}` cannot be empty",
                        "`{}` non pode estar baleiro",
                        key.get_ref()
                    ),
                );
                None
            }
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

    fn problem(&mut self, span: Range<usize>, message: impl Into<String>) {
        let at = self.at(span);
        self.problems.push(Problem::new(Some(at), message));
    }

    /// Where `span` starts in the file.
    fn at(&self, span: Range<usize>) -> Position {
        position(self.text, span.start)
    }
}

/// What kind of value `value` is, as the problems say it.
pub(crate) fn kind(value: &DeValue<'_>) -> &'static str {
    match value {
        DeValue::String(_) => language::pick("a string", "un texto"),
        DeValue::Integer(_) => language::pick("an integer", "un número enteiro"),
        DeValue::Float(_) => language::pick("a float", "un número con decimais"),
        DeValue::Boolean(_) => language::pick("a boolean", "un booleano"),
        DeValue::Datetime(_) => language::pick("a date", "unha data"),
        DeValue::Array(_) => language::pick("an array", "unha lista"),
        DeValue::Table(_) => language::pick("a table", "unha táboa"),
    }
}

/// What `value` is, as the problems of the settings of a few values show it:
/// a string between quotes, a number as the file writes it, and the others
/// by their kind.
fn shown(value: &DeValue<'_>) -> String {
    match value {
        DeValue::String(text) => format!("{text:?}"),
        DeValue::Integer(integer) => integer.to_string(),
        DeValue::Float(float) => float.to_string(),
        other => kind(other).to_owned(),
    }
}

/// The names of `names`, as the problems list them: "a, b or c".
fn either<S: Borrow<str>>(names: &[S]) -> String {
    match names {
        [] => String::new(),
        [only] => only.borrow().to_owned(),
        [rest @ .., last] => phrase!("{} or {}", "{} ou {}", rest.join(", "), last.borrow()),
    }
}

/// The colour of `text`, as `#rrggbb` or `#rgb` in any case: as the schemes
/// of Windows Terminal write them.
fn parse_color(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?.as_bytes();
    let hex = |digit: u8| {
        char::from(digit)
            .to_digit(16)
            .and_then(|value| u8::try_from(value).ok())
    };
    let mut channels = [0; 3];
    match digits.len() {
        6 => {
            for (channel, pair) in channels.iter_mut().zip(digits.chunks(2)) {
                *channel = hex(pair[0])? << 4 | hex(pair[1])?;
            }
        }
        3 => {
            for (channel, &digit) in channels.iter_mut().zip(digits) {
                *channel = hex(digit)? * 17;
            }
        }
        _ => return None,
    }
    let [r, g, b] = channels;
    Some(Rgb::new(r, g, b))
}

/// The line and the column of the byte at `offset` in `text`.
pub(crate) fn position(text: &str, offset: usize) -> Position {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let before = &text[..offset];
    let start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let line = before.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let column = before[start..].chars().count() + 1;
    Position {
        line: u32::try_from(line).unwrap_or(u32::MAX),
        column: u32::try_from(column).unwrap_or(u32::MAX),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> (Config, Vec<String>) {
        let (config, problems) = parse(text.as_bytes()).unwrap();
        (config, problems.iter().map(ToString::to_string).collect())
    }

    fn fails(bytes: &[u8]) -> String {
        parse(bytes).unwrap_err().to_string()
    }

    fn entry(name: &str) -> ProfileEntry {
        ProfileEntry {
            name: name.to_owned(),
            command: None,
            directory: None,
            hidden: false,
        }
    }

    #[test]
    fn an_empty_file_says_nothing() {
        assert_eq!(read(""), (Config::default(), Vec::new()));
        assert_eq!(read("# Nothing yet.\r\n"), (Config::default(), Vec::new()));
    }

    #[test]
    fn the_example_has_each_setting_with_its_default_value() {
        // As it is, it changes nothing.
        assert_eq!(read(EXAMPLE), (Config::default(), Vec::new()));
        // Its settings, after a # without a blank, give the default values:
        // the folders that the search skips are the ones of meiga.
        let uncomment = |prefix: &str| {
            EXAMPLE
                .lines()
                .map(|line| match line.strip_prefix(prefix) {
                    Some(rest)
                        if prefix != "#" || rest.starts_with(|c: char| c.is_alphabetic()) =>
                    {
                        rest
                    }
                    _ => line,
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let settings = uncomment("#");
        let (config, problems) = read(&settings);
        assert_eq!(problems, Vec::<String>::new());
        let ignored = crate::explorer::IGNORED.map(str::to_owned).to_vec();
        assert_eq!(
            config,
            Config {
                explorer_ignore: Some(ignored),
                ..Config::default()
            }
        );
        let keys = settings
            .lines()
            .filter(|line| line.contains(" = ") && !line.starts_with('#'))
            .count();
        assert_eq!(keys, 20, "{settings}");
        // And its examples, after a # and three blanks, are right.
        let (config, problems) = read(&uncomment("#   "));
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            config.default_profile.map(|setting| setting.value),
            Some("Ubuntu".to_owned())
        );
        assert_eq!(config.profiles.len(), 1);
        assert_eq!(config.shortcuts.len(), 2);
        assert_eq!(config.explorer_favorites.len(), 3);
        assert_eq!(
            config.appearance.font.map(|setting| setting.value),
            Some("Fira Code".to_owned())
        );
        // It names every theme of meiga, in the key that can have it.
        for (name, theme) in theme::THEMES {
            let key = match theme.scheme() {
                Scheme::Dark => "# The theme",
                Scheme::Light => "# The light theme",
            };
            let about: String = EXAMPLE
                .lines()
                .skip_while(|line| !line.starts_with(key))
                .take_while(|line| line.starts_with("# "))
                .collect();
            assert!(about.contains(&format!("\"{name}\"")), "{name}: {about}");
        }
    }

    #[test]
    fn it_takes_the_default_profile_and_the_profiles_in_their_order() {
        let (config, problems) = read(
            "default_profile = \"Ubuntu\"\n\
             \n\
             [[profiles]]\n\
             name = \"Command Prompt\"\n\
             hidden = true\n\
             \n\
             [[profiles]]\n\
             name = \"Build\"\n\
             command = 'pwsh -NoExit -File \"%USERPROFILE%\\build.ps1\"'\n\
             directory = 'C:\\src\\meiga'\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            config,
            Config {
                default_profile: Some(Setting {
                    value: "Ubuntu".to_owned(),
                    at: Position {
                        line: 1,
                        column: 19
                    },
                }),
                profiles: vec![
                    ProfileEntry {
                        hidden: true,
                        ..entry("Command Prompt")
                    },
                    ProfileEntry {
                        command: Some(r#"pwsh -NoExit -File "%USERPROFILE%\build.ps1""#.to_owned()),
                        directory: Some(r"C:\src\meiga".to_owned()),
                        ..entry("Build")
                    },
                ],
                ..Config::default()
            }
        );
        // Inline tables too.
        let (config, _) = read("profiles = [{ name = \"a\" }, { name = \"b\", hidden = false }]");
        assert_eq!(config.profiles, [entry("a"), entry("b")]);
    }

    #[test]
    fn the_language_is_the_one_of_the_file_and_of_its_problems() {
        let read = |text: &str| parse(text.as_bytes()).unwrap();
        assert_eq!(read("").0.language, Language::English);
        // Wherever it is, all the problems are in it.
        let (config, problems) = read("history_size = \"a\"\nlanguage = \"galician\"\nbell = 1");
        assert_eq!(config.language, Language::Galician);
        assert_eq!(problems.len(), 2);
        for problem in &problems {
            assert!(problem.to_string().contains(" e non "), "{problem}");
        }
        // A wrong one leaves the one by default.
        for wrong in ["\"gl\"", "1"] {
            let (config, problems) = read(&format!("language = {wrong}"));
            assert_eq!(config.language, Language::English);
            assert_eq!(problems.len(), 1, "{wrong}");
            assert!(problems[0].to_string().starts_with("Line 1"), "{wrong}");
        }
        assert_eq!(language::current(), Language::English);
    }

    #[test]
    fn wrong_values_and_unknown_keys_are_ignored_with_their_place() {
        let (config, problems) = read(
            "default_profile = 42\r\n\
             colour = \"red\"\r\n\
             [[profiles]]\r\n\
             name = \"Ubuntu\"\r\n\
             command = \"\"\r\n\
             hidden = \"yes\"\r\n\
             shortcut = \"ctrl+1\"\r\n\
             [[profiles]]\r\n\
             name = \"cmd\"\r\n\
             directory = ['C:\\']\r\n",
        );
        assert_eq!(
            problems,
            [
                "Line 1, column 19: `default_profile` has to be a string, not an integer",
                "Line 2, column 1: unknown key `colour`",
                "Line 5, column 11: `command` cannot be empty",
                "Line 6, column 10: `hidden` has to be true or false, not a string",
                "Line 7, column 1: unknown key `shortcut`",
                "Line 10, column 13: `directory` has to be a string, not an array",
            ]
        );
        // What is right stays.
        assert_eq!(config.default_profile, None);
        assert_eq!(config.profiles, [entry("Ubuntu"), entry("cmd")]);
    }

    #[test]
    fn the_shell_integration_is_on_unless_the_file_turns_it_off() {
        assert!(Config::default().shell_integration);
        assert!(read("shell_integration = true").0.shell_integration);
        assert!(!read("shell_integration = false").0.shell_integration);
        // A wrong value leaves it on.
        let (config, problems) = read("shell_integration = \"no\"");
        assert!(config.shell_integration);
        assert_eq!(
            problems,
            ["Line 1, column 21: `shell_integration` has to be true or false, not a string"]
        );
    }

    #[test]
    fn the_session_is_on_unless_the_file_turns_it_off() {
        assert!(Config::default().session);
        assert!(read("session = true").0.session);
        let (config, problems) = read("session = false");
        assert!(!config.session);
        assert!(problems.is_empty());
        // A wrong value leaves it on, and the other keys stay as they were.
        let (config, problems) = read("session = 0\nshell_integration = false");
        assert!(config.session);
        assert!(!config.shell_integration);
        assert_eq!(
            problems,
            ["Line 1, column 11: `session` has to be true or false, not an integer"]
        );
    }

    #[test]
    fn the_tabs_go_in_the_bar_unless_the_file_puts_them_in_a_column() {
        let tabs = Config::default().tabs;
        assert_eq!(
            tabs,
            Tabs {
                layout: TabLayout::Horizontal,
                folders: false,
                width: 200,
            }
        );
        let (config, problems) =
            read("[tabs]\nlayout = \"Vertical\"\nfolders = true\nwidth = 320\n");
        assert_eq!(
            config.tabs,
            Tabs {
                layout: TabLayout::Vertical,
                folders: true,
                width: 320,
            }
        );
        assert!(problems.is_empty());
        for (text, width) in [("120", 120), ("480", 480), ("0x100", 256)] {
            let (config, problems) = read(&format!("[tabs]\nwidth = {text}"));
            assert_eq!(config.tabs, Tabs { width, ..tabs }, "{text}");
            assert!(problems.is_empty(), "{text}");
        }
        // What is wrong keeps its default value, and nothing else does.
        let (config, problems) = read(
            "[tabs]\nlayout = \"left\"\nfolders = 2\nwidth = 119\nside = \"right\"\n\
             [explorer]\nignore = []\n",
        );
        assert_eq!(config.tabs, tabs);
        assert_eq!(config.explorer_ignore, Some(Vec::new()));
        assert_eq!(
            problems,
            [
                "Line 2, column 10: `layout` has to be \"horizontal\" or \"vertical\", not \"left\"",
                "Line 3, column 11: `folders` has to be true or false, not an integer",
                "Line 4, column 9: `width` has to be a whole number from 120 to 480, not 119",
                "Line 5, column 1: unknown key `side`",
            ]
        );
        let (config, problems) = read("tabs = \"vertical\"");
        assert_eq!(config.tabs, tabs);
        assert_eq!(
            problems,
            ["Line 1, column 8: `tabs` has to be a table ([tabs]), not a string"]
        );
    }

    #[test]
    fn the_tabs_show_their_spinner_unless_the_file_turns_it_off() {
        assert!(Config::default().spinner);
        assert!(read("spinner = true").0.spinner);
        let (config, problems) = read("spinner = false");
        assert!(!config.spinner);
        assert!(problems.is_empty());
        // A wrong value leaves it on.
        let (config, problems) = read("spinner = \"ring\"");
        assert!(config.spinner);
        assert_eq!(
            problems,
            ["Line 1, column 11: `spinner` has to be true or false, not a string"]
        );
    }

    #[test]
    fn the_appearance_is_fraga_unless_the_file_says_another_one() {
        let appearance = Config::default().appearance;
        assert_eq!(appearance.mode, Mode::Dark);
        assert_eq!(appearance.theme, theme::FRAGA);
        assert_eq!(appearance.light_theme, theme::CLAREIRA);
        assert!(!appearance.gradient);
        assert_eq!((appearance.gamma, appearance.contrast), (1.5, 0.5));
        assert_eq!(
            (appearance.font, appearance.size, appearance.builtin_glyphs),
            (None, 12, true)
        );
        let (config, problems) = read(
            "[appearance]\n\
             theme = \"noite\"\n\
             gradient = true\n\
             gamma = 1.8\n\
             contrast = 0.25\n\
             font = \"Consolas\"\n\
             size = 14\n\
             builtin_glyphs = false\n",
        );
        assert!(problems.is_empty());
        assert_eq!(
            config.appearance,
            Appearance {
                mode: Mode::Dark,
                theme: theme::NOITE,
                theme_name: "noite".to_owned(),
                light_theme: theme::CLAREIRA,
                light_theme_name: "clareira".to_owned(),
                gradient: true,
                gamma: 1.8,
                contrast: 0.25,
                font: Some(Setting {
                    value: "Consolas".to_owned(),
                    at: Position { line: 6, column: 8 }
                }),
                size: 14,
                builtin_glyphs: false,
            }
        );
        // The names in any case, the integers, and the ends of the ranges.
        let (config, problems) =
            read("appearance = { theme = \"Lousa\", gamma = 2, contrast = 1, size = 6 }");
        assert!(problems.is_empty());
        let appearance = config.appearance;
        assert_eq!(
            (
                appearance.theme,
                appearance.theme_name.as_str(),
                appearance.gamma,
                appearance.contrast,
                appearance.size
            ),
            (theme::LOUSA, "lousa", 2.0, 1.0, 6)
        );
        let (config, problems) = read("[appearance]\ngamma = 1.0\ncontrast = 0.0\nsize = 72");
        assert!(problems.is_empty());
        assert_eq!(
            (
                config.appearance.gamma,
                config.appearance.contrast,
                config.appearance.size
            ),
            (1.0, 0.0, 72)
        );
        let (config, problems) = read("[appearance]\ngamma = 2.2\ncontrast = -0\nsize = 0x10");
        assert!(problems.is_empty());
        assert_eq!(
            (
                config.appearance.gamma,
                config.appearance.contrast,
                config.appearance.size
            ),
            (2.2, 0.0, 16)
        );
    }

    #[test]
    fn the_mode_is_dark_unless_the_file_says_another_one() {
        for (text, mode) in [
            ("[appearance]", Mode::Dark),
            ("[appearance]\nmode = \"dark\"", Mode::Dark),
            ("[appearance]\nmode = \"light\"", Mode::Light),
            ("[appearance]\nmode = \"system\"", Mode::System),
            ("appearance = { mode = \"Light\" }", Mode::Light),
        ] {
            let (config, problems) = read(text);
            assert_eq!(problems, Vec::<String>::new(), "{text}");
            assert_eq!(config.appearance.mode, mode, "{text}");
            // And nothing else changes.
            let appearance = Appearance {
                mode,
                ..Appearance::default()
            };
            assert_eq!(config.appearance, appearance, "{text}");
        }
        // A wrong one leaves the dark one, and what is right stays.
        let (config, problems) = read("[appearance]\nmode = \"auto\"\ntheme = \"noite\"");
        assert_eq!(
            problems,
            ["Line 2, column 8: `mode` has to be \"dark\", \"light\" or \"system\", not \"auto\""]
        );
        assert_eq!(config.appearance.mode, Mode::Dark);
        assert_eq!(config.appearance.theme, theme::NOITE);
        let (_, problems) = read("[appearance]\nmode = true");
        assert_eq!(
            problems,
            ["Line 2, column 8: `mode` has to be \"dark\", \"light\" or \"system\", not a boolean"]
        );
    }

    #[test]
    fn the_mode_chooses_the_theme_and_only_system_follows_windows() {
        use Scheme::{Dark, Light};
        for (mode, windows, scheme) in [
            (Mode::Dark, Dark, Dark),
            (Mode::Dark, Light, Dark),
            (Mode::Light, Dark, Light),
            (Mode::Light, Light, Light),
            (Mode::System, Dark, Dark),
            (Mode::System, Light, Light),
        ] {
            assert_eq!(mode.scheme(windows), scheme, "{mode:?} {windows:?}");
        }
        assert_eq!((Mode::of(Dark), Mode::of(Light)), (Mode::Dark, Mode::Light));
        let (config, _) = read("[appearance]\ntheme = \"lousa\"");
        assert_eq!(config.appearance.theme_of(Dark), &theme::LOUSA);
        assert_eq!(config.appearance.theme_of(Light), &theme::CLAREIRA);
    }

    #[test]
    fn a_wrong_appearance_keeps_the_rest_with_its_problems() {
        let (config, problems) = read(
            "[appearance]\n\
             theme = \"willow_dream\"\n\
             gradient = \"yes\"\n\
             gamma = 2.5\n\
             contrast = -0.1\n\
             ligatures = true\n\
             font = \"\"\n\
             size = 5\n\
             builtin_glyphs = 1\n",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 9: `willow_dream` is not a theme: fraga, noite, queimada or lousa",
                "Line 3, column 12: `gradient` has to be true or false, not a string",
                "Line 4, column 9: `gamma` has to be a number from 1.0 to 2.2, not 2.5",
                "Line 5, column 12: `contrast` has to be a number from 0.0 to 1.0, not -0.1",
                "Line 6, column 1: unknown key `ligatures`",
                "Line 7, column 8: `font` cannot be empty",
                "Line 8, column 8: `size` has to be a whole number from 6 to 72, not 5",
                "Line 9, column 18: `builtin_glyphs` has to be true or false, not an integer",
            ]
        );
        assert_eq!(config.appearance, Appearance::default());
        // What is right stays.
        let (config, problems) = read(
            "[appearance]\n\
             theme = 1\n\
             gamma = \"1.5\"\n\
             contrast = nan\n\
             gradient = true\n\
             size = 12.5\n\
             font = 'Cascadia Code'\n",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 9: `theme` has to be a string, not an integer",
                "Line 3, column 9: `gamma` has to be a number from 1.0 to 2.2, not a string",
                "Line 4, column 12: `contrast` has to be a number from 0.0 to 1.0, not nan",
                "Line 6, column 8: `size` has to be a whole number from 6 to 72, not 12.5",
            ]
        );
        assert_eq!(
            config.appearance,
            Appearance {
                gradient: true,
                font: Some(Setting {
                    value: "Cascadia Code".to_owned(),
                    at: Position { line: 7, column: 8 }
                }),
                ..Appearance::default()
            }
        );
        let (_, problems) = read(
            "[appearance]\ngamma = inf\ncontrast = 99999999999999999999\nsize = 99999999999999999999",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 9: `gamma` has to be a number from 1.0 to 2.2, not inf",
                "Line 3, column 12: `contrast` has to be a number from 0.0 to 1.0, not 99999999999999999999",
                "Line 4, column 8: `size` has to be a whole number from 6 to 72, not 99999999999999999999",
            ]
        );
        let (_, problems) = read("[appearance]\nsize = -12\n[appearance.x]");
        assert_eq!(
            problems,
            [
                "Line 2, column 8: `size` has to be a whole number from 6 to 72, not -12",
                "Line 3, column 13: unknown key `x`",
            ]
        );
        let (_, problems) = read("[appearance]\nsize = \"12\"\nfont = ['Consolas']");
        assert_eq!(
            problems,
            [
                "Line 2, column 8: `size` has to be a whole number from 6 to 72, not a string",
                "Line 3, column 8: `font` has to be a string, not an array",
            ]
        );
        let (_, problems) = read("appearance = \"fraga\"");
        assert_eq!(
            problems,
            ["Line 1, column 14: `appearance` has to be a table ([appearance]), not a string"]
        );
    }

    #[test]
    fn an_own_theme_takes_the_names_of_the_schemes_of_windows_terminal() {
        // Campbell, as Windows Terminal writes it, with the keys of meiga:
        // `[appearance]` chooses it before it comes, and in another case.
        let (config, problems) = read(
            "[appearance]\n\
             theme = \"CAMPBELL\"\n\
             \n\
             [[themes]]\n\
             name = \"Campbell\"\n\
             background = \"#0C0C0C\"\n\
             foreground = \"#CCCCCC\"\n\
             cursorColor = \"#FFFFFF\"\n\
             selectionBackground = \"#fff\"\n\
             accent = \"#3B78FF\"\n\
             gradient = [\"#1A1A1A\", \"#000000\"]\n\
             black = \"#0C0C0C\"\n\
             red = \"#C50F1F\"\n\
             green = \"#13A10E\"\n\
             yellow = \"#C19C00\"\n\
             blue = \"#0037DA\"\n\
             purple = \"#881798\"\n\
             cyan = \"#3A96DD\"\n\
             white = \"#CCCCCC\"\n\
             brightBlack = \"#767676\"\n\
             brightRed = \"#E74856\"\n\
             brightGreen = \"#16C60C\"\n\
             brightYellow = \"#F9F1A5\"\n\
             brightBlue = \"#3B78FF\"\n\
             brightPurple = \"#B4009E\"\n\
             brightCyan = \"#61D6D6\"\n\
             brightWhite = \"#F2F2F2\"\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        let campbell = crate::color::CAMPBELL;
        let white = Rgb::new(0xff, 0xff, 0xff);
        assert_eq!(
            config.appearance.theme,
            Theme::own(&Colors {
                cursor: Some(white),
                selection: Some(white),
                accent: Some(campbell[12]),
                named: campbell.map(Some),
                gradient: Some(Gradient {
                    top: Rgb::new(0x1a, 0x1a, 0x1a),
                    bottom: Rgb::new(0, 0, 0),
                }),
                ..Colors::new(campbell[0], campbell[7])
            })
        );
        // The other names of purple, which Windows Terminal takes too.
        let (config, problems) = read(
            "appearance = { theme = \"Uva\" }\n\
             [[themes]]\n\
             name = \"Uva\"\n\
             background = \"#000\"\n\
             foreground = \"#fff\"\n\
             magenta = \"#881798\"\n\
             brightMagenta = \"#B4009E\"\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        let mut named = [None; 16];
        named[5] = Some(campbell[5]);
        named[13] = Some(campbell[13]);
        assert_eq!(
            config.appearance.theme,
            Theme::own(&Colors {
                named,
                ..Colors::new(Rgb::new(0, 0, 0), white)
            })
        );
        // What it does not say comes as in the themes of meiga, and the
        // inline tables count too. Without its name in `[appearance]`, the
        // theme stays the one of meiga.
        let pez =
            "themes = [{ name = \"Pez\", background = \"#001020\", foreground = \"#e0e0e0\" }]";
        let (config, problems) = read(pez);
        assert!(problems.is_empty());
        assert_eq!(config.appearance.theme, theme::FRAGA);
        let (config, problems) = read(&format!("{pez}\nappearance = {{ theme = \"pez\" }}"));
        assert!(problems.is_empty());
        assert_eq!(
            config.appearance.theme,
            Theme::own(&Colors::new(
                Rgb::new(0x00, 0x10, 0x20),
                Rgb::new(0xe0, 0xe0, 0xe0)
            ))
        );
    }

    #[test]
    fn the_themes_to_choose_from_are_the_ones_of_meiga_and_the_own_ones() {
        fn names(config: &Config, scheme: Scheme) -> Vec<&str> {
            config.themes_of(scheme).map(|(name, _)| name).collect()
        }
        let config = Config::default();
        assert_eq!(
            names(&config, Scheme::Dark),
            ["fraga", "noite", "queimada", "lousa"]
        );
        assert_eq!(names(&config, Scheme::Light), ["clareira"]);
        let appearance = &config.appearance;
        assert_eq!(appearance.theme_name, theme::DEFAULT_NAME);
        assert_eq!(appearance.light_theme_name, theme::DEFAULT_LIGHT_NAME);
        // The own ones after them, in their order and as the file writes
        // them, each in the list of its scheme; the wrong ones are not
        // there.
        let (config, problems) = read(
            "appearance = { theme = \"PEZ\", light_theme = \"branco\" }\n\
             [[themes]]\n\
             name = \"Pez\"\n\
             background = \"#001020\"\n\
             foreground = \"#e0e0e0\"\n\
             [[themes]]\n\
             name = \"Branco\"\n\
             background = \"#ffffff\"\n\
             foreground = \"#000000\"\n\
             [[themes]]\n\
             name = \"Sen texto\"\n\
             background = \"#000\"\n\
             [[themes]]\n\
             name = \"A noite de San Xo\u{e1}n\"\n\
             background = \"#000\"\n\
             foreground = \"#fff\"\n",
        );
        assert_eq!(problems.len(), 1);
        assert_eq!(
            names(&config, Scheme::Dark),
            [
                "fraga",
                "noite",
                "queimada",
                "lousa",
                "Pez",
                "A noite de San Xo\u{e1}n"
            ]
        );
        assert_eq!(names(&config, Scheme::Light), ["clareira", "Branco"]);
        let appearance = &config.appearance;
        assert_eq!(appearance.theme_name, "Pez");
        assert_eq!(appearance.light_theme_name, "Branco");
        let named = |name: &str| {
            let theme = config.themes().find(|&(known, _)| known == name);
            theme.map(|(_, theme)| theme)
        };
        assert_eq!(named("Pez"), Some(&appearance.theme));
        assert_eq!(named("Branco"), Some(&appearance.light_theme));
        // An unknown one leaves the one by default, also its name.
        let (config, problems) =
            read("appearance = { theme = \"nada\", light_theme = \"ningures\" }");
        assert_eq!(
            problems,
            [
                "Line 1, column 24: `nada` is not a theme: fraga, noite, queimada or lousa",
                "Line 1, column 46: `ningures` is not a theme: clareira",
            ]
        );
        assert_eq!(config.appearance, Appearance::default());
    }

    #[test]
    fn a_theme_of_the_other_scheme_goes_in_the_other_key() {
        // The names as the themes write them, not as the file chooses them.
        let (config, problems) = read(
            "[appearance]\n\
             theme = \"CLAREIRA\"\n\
             light_theme = \"pez\"\n\
             [[themes]]\n\
             name = \"Pez\"\n\
             background = \"#001020\"\n\
             foreground = \"#e0e0e0\"\n",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 9: `clareira` is a light theme, which goes in `light_theme`",
                "Line 3, column 15: `Pez` is a dark theme, which goes in `theme`",
            ]
        );
        assert_eq!(config.appearance, Appearance::default());
        // One with the same light in its background and its text is light.
        let (config, problems) = read(
            "appearance = { light_theme = \"Nada\" }\n\
             [[themes]]\n\
             name = \"Nada\"\n\
             background = \"#777\"\n\
             foreground = \"#777\"\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(config.appearance.light_theme_name, "Nada");
        // And a wrong kind of value says so, as in the other key.
        let (config, problems) = read("[appearance]\nlight_theme = 1");
        assert_eq!(
            problems,
            ["Line 2, column 15: `light_theme` has to be a string, not an integer"]
        );
        assert_eq!(config.appearance, Appearance::default());
    }

    #[test]
    fn wrong_own_themes_are_left_out_with_their_problems() {
        let (config, problems) = read(
            "[appearance]\n\
             theme = \"Nada\"\n\
             [[themes]]\n\
             background = \"#000\"\n\
             foreground = \"#fff\"\n\
             [[themes]]\n\
             name = \"Fraga\"\n\
             background = \"#000\"\n\
             foreground = \"#fff\"\n\
             [[themes]]\n\
             name = \"Branco\"\n\
             background = \"#ffffff\"\n\
             foreground = \"#000000\"\n\
             [[themes]]\n\
             name = \"Medio\"\n\
             foreground = \"#ccc\"\n\
             [[themes]]\n\
             name = \"Bo\"\n\
             background = \"#111\"\n\
             foreground = \"#eee\"\n\
             red = \"red\"\n\
             blue = \"#12345\"\n\
             cursorColor = 0xffffff\n\
             gradient = [\"#222\", \"#ggg\"]\n\
             purple = \"#a0a\"\n\
             magenta = \"#f0f\"\n\
             [[themes]]\n\
             name = \"bo\"\n\
             background = \"#000\"\n\
             foreground = \"#fff\"\n",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 9: `Nada` is not a theme: fraga, noite, queimada, lousa or Bo",
                "Line 3, column 1: a theme needs a `name`",
                "Line 7, column 8: `Fraga` is a theme of meiga: an own theme needs another name",
                "Line 14, column 1: the theme `Medio` needs `background`",
                "Line 21, column 7: `red` has to be a colour, as \"#rrggbb\", not \"red\"",
                "Line 22, column 8: `blue` has to be a colour, as \"#rrggbb\", not \"#12345\"",
                "Line 23, column 15: `cursorColor` has to be a colour, as \"#rrggbb\", not 0xffffff",
                "Line 24, column 21: the bottom of `gradient` has to be a colour, as \"#rrggbb\", not \"#ggg\"",
                "Line 26, column 1: `magenta` is the same colour as `purple`, which the theme says already",
                "Line 28, column 8: another theme is already named `bo`",
            ]
        );
        // The theme stays the one by default; `Bo` keeps what is right, and
        // `Branco`, which is light, is right too.
        assert_eq!(config.appearance.theme, theme::FRAGA);
        let own: Vec<&str> = config.own_themes.iter().map(|(name, _)| &**name).collect();
        assert_eq!(own, ["Branco", "Bo"]);
        let (config, problems) = read(
            "appearance = { theme = \"bo\" }\n\
             [[themes]]\n\
             name = \"Bo\"\n\
             background = \"#111\"\n\
             foreground = \"#eee\"\n\
             red = \"red\"\n\
             gradient = [\"#222\", \"#ggg\"]\n",
        );
        assert_eq!(problems.len(), 2);
        assert_eq!(
            config.appearance.theme,
            Theme::own(&Colors::new(
                Rgb::new(0x11, 0x11, 0x11),
                Rgb::new(0xee, 0xee, 0xee)
            ))
        );
        let (config, problems) = read(
            "themes = [\n\
             1,\n\
             { name = \"a\", background = \"#000\", foreground = \"#fff\", gradient = \"#000\" },\n\
             { name = \"b\", background = \"#000\", foreground = \"#fff\", gradient = [\"#000\"] },\n\
             { name = 2, background = \"#000\" },\n\
             { name = \"c\" },\n\
             { name = \"d\", background = \"black\" },\n\
             ]\n\
             appearance = { theme = \"e\" }",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 1: a theme has to be a table, not an integer",
                "Line 3, column 68: `gradient` has to be an array of two colours, the top and the bottom, not a string",
                "Line 4, column 68: `gradient` has to be an array of two colours, the top and the bottom, not an array of 1",
                "Line 5, column 10: `name` has to be a string, not an integer",
                "Line 6, column 1: the theme `c` needs `background` and `foreground`",
                "Line 7, column 1: the theme `d` needs `foreground`",
                "Line 7, column 28: `background` has to be a colour, as \"#rrggbb\", not \"black\"",
                "Line 9, column 24: `e` is not a theme: fraga, noite, queimada, lousa, a or b",
            ]
        );
        assert_eq!(config.appearance.theme, theme::FRAGA);
        let (_, problems) = read("themes = { name = \"a\" }");
        assert_eq!(
            problems,
            ["Line 1, column 10: `themes` has to be an array of tables ([[themes]]), not a table"]
        );
    }

    #[test]
    fn the_colours_are_written_as_in_windows_terminal() {
        assert_eq!(parse_color("#0C0c0C"), Some(Rgb::new(0x0c, 0x0c, 0x0c)));
        assert_eq!(parse_color("#ABCDEF"), Some(Rgb::new(0xab, 0xcd, 0xef)));
        assert_eq!(parse_color("#f09"), Some(Rgb::new(0xff, 0x00, 0x99)));
        for wrong in [
            "", "#", "#12", "#1234", "#12345", "#1234567", "0c0c0c", "#ggg", "#+12", "#-1f",
            "# 12", "#ééé",
        ] {
            assert_eq!(parse_color(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_history_keeps_as_many_lines_as_the_file_says() {
        assert_eq!(Config::default().history_size, SCROLLBACK_LINES);
        for (text, lines) in [
            ("history_size = 0", 0),
            ("history_size = 20000", 20_000),
            ("history_size = 100_000", 100_000),
        ] {
            let (config, problems) = read(text);
            assert_eq!(problems, Vec::<String>::new(), "{text}");
            assert_eq!(config.history_size, lines, "{text}");
        }
        for (text, shown) in [
            ("history_size = 100001", "100001"),
            ("history_size = -1", "-1"),
            ("history_size = 5.5", "5.5"),
            ("history_size = \"9001\"", "a string"),
        ] {
            let (config, problems) = read(text);
            assert_eq!(
                problems,
                [format!(
                    "Line 1, column 16: `history_size` has to be a whole number from 0 to 100000, not {shown}"
                )],
                "{text}"
            );
            assert_eq!(config.history_size, SCROLLBACK_LINES, "{text}");
        }
    }

    #[test]
    fn the_frames_the_end_and_the_bell_as_windows_terminal_names_them() {
        let config = Config::default();
        assert_eq!(
            (config.max_fps, config.close_on_exit, config.bell),
            (MaxFps::Auto, CloseOnExit::Graceful, Bell::TASKBAR)
        );
        // What each name of a bell does: the sound, the flash and the
        // taskbar.
        let styles = |bell: Bell| (bell.audible, bell.window, bell.taskbar);
        assert_eq!(
            [
                Bell::NONE,
                Bell::AUDIBLE,
                Bell::WINDOW,
                Bell::TASKBAR,
                Bell::ALL
            ]
            .map(styles),
            [
                (false, false, false),
                (true, false, false),
                (false, true, false),
                (false, false, true),
                (true, true, true)
            ]
        );
        assert_eq!(
            [false, true].map(|remote| MaxFps::Auto.fps(remote)),
            [60, 30]
        );
        assert_eq!(
            [false, true].map(|remote| MaxFps::Thirty.fps(remote)),
            [30, 30]
        );
        assert_eq!(
            [false, true].map(|remote| MaxFps::Sixty.fps(remote)),
            [60, 60]
        );
        for (text, max_fps, close_on_exit, bell) in [
            (
                "max_fps = \"auto\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::TASKBAR,
            ),
            (
                "max_fps = 30",
                MaxFps::Thirty,
                CloseOnExit::Graceful,
                Bell::TASKBAR,
            ),
            (
                "max_fps = \"AUTO\"\nmax_fps2 = 1",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::TASKBAR,
            ),
            (
                "max_fps = 60\nclose_on_exit = \"always\"",
                MaxFps::Sixty,
                CloseOnExit::Always,
                Bell::TASKBAR,
            ),
            (
                "close_on_exit = \"Never\"",
                MaxFps::Auto,
                CloseOnExit::Never,
                Bell::TASKBAR,
            ),
            (
                "close_on_exit = \"graceful\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::TASKBAR,
            ),
            (
                "bell = \"none\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::NONE,
            ),
            (
                "bell = \"Audible\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::AUDIBLE,
            ),
            (
                "bell = \"window\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::WINDOW,
            ),
            (
                "bell = \"TASKBAR\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::TASKBAR,
            ),
            (
                "bell = \"all\"",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::ALL,
            ),
            ("bell = []", MaxFps::Auto, CloseOnExit::Graceful, Bell::NONE),
            (
                "bell = [\"window\"]",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::WINDOW,
            ),
            (
                "bell = [\"audible\", \"Taskbar\", \"audible\"]",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell {
                    audible: true,
                    window: false,
                    taskbar: true,
                },
            ),
            (
                "bell = [\"taskbar\", \"window\", \"audible\"]",
                MaxFps::Auto,
                CloseOnExit::Graceful,
                Bell::ALL,
            ),
        ] {
            let (config, problems) = read(text);
            assert_eq!(
                (config.max_fps, config.close_on_exit, config.bell),
                (max_fps, close_on_exit, bell),
                "{text}"
            );
            assert_eq!(
                problems.len(),
                usize::from(text.contains("max_fps2")),
                "{text}"
            );
        }
    }

    #[test]
    fn wrong_frames_ends_and_bells_keep_their_defaults() {
        let (config, problems) = read(
            "max_fps = 45\n\
             close_on_exit = true\n\
             bell = \"loud\"\n",
        );
        assert_eq!(
            problems,
            [
                "Line 1, column 11: `max_fps` has to be \"auto\", 30 or 60, not 45",
                "Line 2, column 17: `close_on_exit` has to be \"graceful\", \"always\" or \"never\", not a boolean",
                "Line 3, column 8: `bell` has to be \"none\", \"audible\", \"window\", \"taskbar\" or \"all\", or an array of the three styles, not \"loud\"",
            ]
        );
        assert_eq!(
            (config.max_fps, config.close_on_exit, config.bell),
            (MaxFps::Auto, CloseOnExit::Graceful, Bell::TASKBAR)
        );
        let (config, problems) = read(
            "max_fps = \"60\"\n\
             close_on_exit = \"graceful \"\n\
             bell = 1\n",
        );
        assert_eq!(
            problems,
            [
                "Line 1, column 11: `max_fps` has to be \"auto\", 30 or 60, not \"60\"",
                "Line 2, column 17: `close_on_exit` has to be \"graceful\", \"always\" or \"never\", not \"graceful \"",
                "Line 3, column 8: `bell` has to be \"none\", \"audible\", \"window\", \"taskbar\" or \"all\", or an array of the three styles, not 1",
            ]
        );
        assert_eq!(
            (config.max_fps, config.close_on_exit, config.bell),
            (MaxFps::Auto, CloseOnExit::Graceful, Bell::TASKBAR)
        );
        // A wrong style of a list is left out alone.
        let (config, problems) =
            read("max_fps = 30.0\nbell = [\"audible\", \"all\", 3, \"none\", [\"window\"]]");
        assert_eq!(
            problems,
            [
                "Line 1, column 11: `max_fps` has to be \"auto\", 30 or 60, not 30.0",
                "Line 2, column 20: a style of `bell` has to be \"audible\", \"window\" or \"taskbar\", not \"all\"",
                "Line 2, column 27: a style of `bell` has to be \"audible\", \"window\" or \"taskbar\", not 3",
                "Line 2, column 30: a style of `bell` has to be \"audible\", \"window\" or \"taskbar\", not \"none\"",
                "Line 2, column 38: a style of `bell` has to be \"audible\", \"window\" or \"taskbar\", not an array",
            ]
        );
        assert_eq!((config.max_fps, config.bell), (MaxFps::Auto, Bell::AUDIBLE));
        let (_, problems) = read("max_fps = 1e400\nclose_on_exit = []");
        assert_eq!(
            problems,
            [
                "Line 1, column 11: `max_fps` has to be \"auto\", 30 or 60, not 1e400",
                "Line 2, column 17: `close_on_exit` has to be \"graceful\", \"always\" or \"never\", not an array",
            ]
        );
    }

    #[test]
    fn a_profile_needs_a_name_of_its_own() {
        let (config, problems) = read(
            "[[profiles]]\n\
             command = \"cmd\"\n\
             [[profiles]]\n\
             name = 7\n\
             [[profiles]]\n\
             name = \"a\"\n\
             [[profiles]]\n\
             name = \"a\"\n\
             hidden = true\n",
        );
        assert_eq!(
            problems,
            [
                "Line 1, column 1: a profile needs a `name`",
                "Line 4, column 8: `name` has to be a string, not an integer",
                "Line 8, column 8: another profile is already named `a`",
            ]
        );
        assert_eq!(config.profiles, [entry("a")]);
        let (config, problems) = read("profiles = { name = \"a\" }\nprofiles2 = 1");
        assert_eq!(
            problems,
            [
                "Line 1, column 12: `profiles` has to be an array of tables ([[profiles]]), not a table",
                "Line 2, column 1: unknown key `profiles2`",
            ]
        );
        assert!(config.profiles.is_empty());
        let (_, problems) = read("profiles = [\"cmd\"]");
        assert_eq!(
            problems,
            ["Line 1, column 13: a profile has to be a table, not a string"]
        );
    }

    fn shortcut(text: &str, action: Option<Action>) -> shortcut::Entry {
        shortcut::Entry {
            chord: Chord::parse(text).unwrap(),
            action,
        }
    }

    #[test]
    fn shortcuts_go_in_the_order_of_the_file_and_the_first_of_a_chord_counts() {
        // In the order of their text, `Ctrl+T` would come first.
        let (config, problems) = read(
            "[shortcuts]\n\
             \"ctrl+t\" = \"new_tab\"\n\
             \"ctrl+6\" = \"none\"\n\
             \"alt+a\" = \"tab_2\"\n\
             \"Ctrl+T\" = \"close_tab\"\n",
        );
        assert_eq!(
            problems,
            ["Line 5, column 1: `Ctrl+T` repeats the shortcut of line 2"]
        );
        assert_eq!(
            config.shortcuts,
            [
                shortcut("ctrl+t", Some(Action::NewTab)),
                shortcut("ctrl+6", None),
                shortcut("alt+a", Some(Action::Tab(1))),
            ]
        );
        // An inline table too.
        let (config, _) = read("shortcuts = { \"ctrl+shift+u\" = \"profile_4\" }");
        assert_eq!(
            config.shortcuts,
            [shortcut("ctrl+shift+u", Some(Action::Profile(3)))]
        );
        // The same text twice is not TOML.
        assert!(
            fails(b"[shortcuts]\n\"ctrl+t\" = \"new_tab\"\n\"ctrl+t\" = \"none\"")
                .starts_with("Line 3, column 1: ")
        );
    }

    #[test]
    fn wrong_shortcuts_are_ignored_with_their_place() {
        let (config, problems) = read(
            "[shortcuts]\n\
             \"ctrl+a+b\" = \"new_tab\"\n\
             \"\" = \"new_tab\"\n\
             \"win+e\" = \"new_tab\"\n\
             \"alt+f4\" = \"close_tab\"\n\
             \"ctrl+q\" = \"quit\"\n\
             \"ctrl+0\" = \"tab_0\"\n\
             \"ctrl+e\" = 5\n\
             \"ctrl+r\" = \"\"\n\
             \"ctrl+y\" = \"nwe_tab\"\n\
             \"Ctrl+Y\" = \"duplicate_tab\"\n",
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 1: `ctrl+a+b` is not a shortcut: it has more than one key",
                "Line 3, column 1: a shortcut cannot be empty",
                "Line 4, column 1: `win+e` is not a shortcut: the Windows keys are for Windows",
                "Line 5, column 1: `alt+f4` is not a shortcut: Alt+F4 and Alt+Space are for Windows",
                "Line 6, column 12: `quit` is not an action",
                "Line 7, column 12: `tab_0` is not an action: the tabs and the profiles count from 1",
                "Line 8, column 12: `ctrl+e` has to be a string, not an integer",
                "Line 9, column 12: `ctrl+r` cannot be empty",
                "Line 10, column 12: `nwe_tab` is not an action",
            ]
        );
        // The first right one of a chord counts.
        assert_eq!(
            config.shortcuts,
            [shortcut("ctrl+y", Some(Action::DuplicateTab))]
        );
        let (config, problems) = read("shortcuts = [\"ctrl+t\"]");
        assert_eq!(
            problems,
            ["Line 1, column 13: `shortcuts` has to be a table ([shortcuts]), not an array"]
        );
        assert!(config.shortcuts.is_empty());
    }

    #[test]
    fn a_file_that_is_not_toml_is_ignored_whole() {
        assert_eq!(
            fails(b"default_profile = \"Ubuntu\"\n[[profiles]]\nhidden = tru\n"),
            "Line 3, column 10: invalid boolean, expected `true`"
        );
        // The columns count characters: in bytes, the end would be the 22nd.
        assert_eq!(
            fails("# Galego: ñ\ndefault_profile = 'Ñ".as_bytes()),
            "Line 2, column 21: invalid literal string, expected `'`"
        );
        assert!(fails(b"a = 1\na = 2").starts_with("Line 2, column 1: "));
    }

    #[test]
    fn the_file_is_utf8_with_or_without_its_mark_and_not_too_large() {
        let (config, problems) = read("\u{feff}default_profile = \"ñ\"");
        assert!(problems.is_empty());
        assert_eq!(
            config.default_profile.map(|name| (name.value, name.at)),
            Some((
                "ñ".to_owned(),
                Position {
                    line: 1,
                    column: 19
                }
            ))
        );
        assert_eq!(
            fails(b"# ok\ndefault_profile = \"\xe1\""),
            "Line 2, column 20: the file is not UTF-8 text"
        );
        let large = vec![b'#'; MAX_SIZE + 1];
        assert_eq!(fails(&large), "the file has more than 1 MiB");
        assert!(parse(&large[..MAX_SIZE]).is_ok());
    }

    #[test]
    fn the_folders_that_the_search_of_the_explorer_skips() {
        let (config, problems) =
            read("[explorer]\nignore = [\".git\", \"dist\", \"Node_Modules\"]\n");
        assert_eq!(
            config.explorer_ignore,
            Some(vec![
                ".git".to_owned(),
                "dist".to_owned(),
                "Node_Modules".to_owned()
            ])
        );
        assert!(problems.is_empty());
        // Without them, the ones of meiga.
        assert_eq!(read("").0.explorer_ignore, None);
        assert_eq!(read("[explorer]\n").0.explorer_ignore, None);
        // An empty list skips no folder.
        assert_eq!(
            read("[explorer]\nignore = []\n").0.explorer_ignore,
            Some(Vec::new())
        );
    }

    #[test]
    fn wrong_folders_to_skip_are_left_out_with_their_place() {
        let (config, problems) = read(
            "[explorer]\n\
             ignore = [\"bin\", \"\", 3, 'a\\b', \"c/d\", \"obj\"]\n\
             colour = 1\n",
        );
        assert_eq!(
            config.explorer_ignore,
            Some(vec!["bin".to_owned(), "obj".to_owned()])
        );
        assert_eq!(
            problems,
            [
                "Line 2, column 18: the name of a folder cannot be empty",
                "Line 2, column 22: a folder of `ignore` has to be a string, not an integer",
                "Line 2, column 25: `a\\b` is not the name of a folder: it has a \\ or a /",
                "Line 2, column 32: `c/d` is not the name of a folder: it has a \\ or a /",
                "Line 3, column 1: unknown key `colour`",
            ]
        );
        let (config, problems) = read("[explorer]\nignore = \".git\"\n");
        assert_eq!(config.explorer_ignore, None);
        assert_eq!(
            problems,
            ["Line 2, column 10: `ignore` has to be an array of names of folders, not a string"]
        );
        let (_, problems) = read("explorer = 1\n");
        assert_eq!(
            problems,
            ["Line 1, column 12: `explorer` has to be a table ([explorer]), not an integer"]
        );
    }

    #[test]
    fn the_favourites_are_whole_paths_as_the_file_writes_them() {
        let (config, problems) = read(
            "[explorer]\nignore = []\nfavorites = ['C:\\src', \"~/Música\", '%SRC%\\x', 'C:\\src']\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        // With its variables and the home folder, and as many times as it has
        // each one: `Favorites` puts them in their places.
        assert_eq!(
            config.explorer_favorites,
            [r"C:\src", "~/Música", r"%SRC%\x", r"C:\src"]
        );
        assert_eq!(config.explorer_ignore, Some(Vec::new()));
        // Each wrong one is left out.
        let (config, problems) =
            read("[explorer]\nfavorites = ['src', \"\", 3, 'D:\\', '/home/ana']\n");
        assert_eq!(config.explorer_favorites, [r"D:\"]);
        assert_eq!(
            problems,
            [
                "Line 2, column 14: `src` is not the whole path of a folder, such as C:\\src",
                "Line 2, column 21: `` is not the whole path of a folder, such as C:\\src",
                "Line 2, column 25: a folder of `favorites` has to be a string, not an integer",
                "Line 2, column 35: `/home/ana` is not the whole path of a folder, such as C:\\src",
            ]
        );
        let (config, problems) = read("[explorer]\nfavorites = 'C:\\src'\n");
        assert_eq!(config.explorer_favorites, [""; 0]);
        assert_eq!(
            problems,
            ["Line 2, column 13: `favorites` has to be an array of paths of folders, not a string"]
        );
    }
}
