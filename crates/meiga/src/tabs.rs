//! The tabs of the window: a session for each one, which goes on while the
//! tab is hidden; the view, which shows the active one (ADR 0019); and the
//! tab bar, above it (ADR 0020), with the tabs in it or in a column on the
//! left of the view (ADR 0069).
//!
//! The reader thread of each session gives the output of its program to
//! the terminal of its tab, also while the tab is hidden, then with a lower
//! priority. It wakes the window up with the identifier of its tab, and only
//! once for each kind of change, until the window takes it (ADR 0005). The
//! window does not copy nor draw the screen of a hidden tab, nor takes its
//! text for the clipboard, so the output of a hidden tab wakes it up at most
//! once for them: its tab in the bar tells then that its program wrote
//! something, and the bell, the first time that it rings, until the tab is
//! shown (ADR 0025). It takes its title, which the bar shows, each time
//! that it changes, and its synchronized updates cannot wait: the window
//! ends them in time, as while it is minimized (ADR 0013). When a tab is
//! shown again, the view copies its whole screen, once, and the bar brings
//! it into view.
//!
//! The window never waits for a reader with a lower priority than its own:
//! before it locks the terminal of a tab, it gives the reader of the tab the
//! normal priority, which a hidden tab only keeps while the window holds the
//! lock.
//!
//! The mouse is for the bar, with the column of the tabs if they are in one,
//! or for the terminal: for the one where a button went down, until it goes
//! up, and otherwise for the one under the pointer. The terminal gets the
//! events with its own coordinates, from its top-left corner. The wheel on
//! the tabs scrolls them, while they do not fit.
//!
//! The settings say where the tabs go, in the bar or in a column on the left
//! of the window, below it (subphase 10.4, ADR 0069). Beside the column, the
//! terminal, the explorer and the settings page have the rest of the window.
//! While the left button pulls the edge of the column, the terminal follows
//! it, and when the button goes up, the new width goes to `config.toml`.
//!
//! A new tab runs the default profile or, from the menu of the profiles, the
//! one that the user chooses (ADR 0022). The first one runs the program of
//! the command line of meiga, if it gives one.
//!
//! The menu of a tab, which the right button opens on its tab, and the Menu
//! key or Shift+F10 on the tab that is shown, goes over the bar and the
//! terminal (ADR 0021), as the menu of the profiles, which the button next
//! to + and Ctrl+Shift+Space open, below those buttons, and the menu of a
//! group (ADR 0046), which the right button opens on its label or on its
//! counter, and Ctrl+Shift+G below the label of the group of the tab that
//! is shown, or of the nearest one; there, ← and → open the menus of the
//! other groups, as in a menu bar. An item can open a submenu on its side:
//! the other groups, in the menu of a tab, and the colours, in the one of a
//! group. While a menu is open, it gets all the mouse, and the keys that go
//! down; the ones that went down before go up for the program, which gets
//! each key that it got go up too. What changes under it, all inside it, is
//! not drawn until it closes. It closes when an item is chosen, and also
//! when a button goes down outside it, also on the frame of the window,
//! where Windows handles the mouse, and when the window loses the focus,
//! changes size or scale, starts moving, or is minimized; and the menu of a
//! tab, when the tab closes, and the one of a group, when the group goes.
//!
//! Ctrl+Shift+E, or the button on the left of the bar, opens the panel of
//! the explorer (subphase 5.2) in the folder of the tab that is shown: the
//! last one of this computer that its shell gave, as a path of Windows, also
//! one of Linux, through its distribution of WSL (subphase 5.6, ADR 0042),
//! or else where its program started. As the menu, it gets all the mouse
//! and the keys that go down, and a button that goes down outside it closes
//! it and does nothing else; but it stays open, in its new place, when a
//! button goes down on the frame of the window, where Windows handles the
//! mouse, and when the window loses the focus, changes size or scale, moves
//! or is minimized; and it closes with its tab, with its shortcut or its
//! button, with Esc, and after one of its actions. The terminal goes on
//! below it, and only what changes on its right is drawn.
//!
//! Its stars make a folder a favourite, or take it out of them (subphase
//! 11.1, ADR 0070), in `config.toml`, as the changes of the settings page: the
//! panel stays open, and its note says why if meiga cannot write them. A click
//! on a favourite opens a tab there, as Ctrl+Enter on a folder; and the menu of
//! the profiles has them too, after the profiles, which opens it at the end,
//! with the default one.
//!
//! Ctrl+Comma, or the gear on the right of the bar, opens the settings page
//! over the whole terminal (subphase 10.1, ADR 0066), and closes it, as Esc
//! does. It gets all the keys that go down, and the mouse on it; the bar
//! works as always, and what takes the user to a tab, as a click on it
//! or a new one, closes the page first, and so does the explorer. Each
//! change of the page goes to `config.toml` at once, and the window takes
//! what the file says then, as when it changes in an editor (subphase 8.4).
//! The programs go on below it, and nothing of theirs is drawn.
//!
//! Ctrl+Shift+L, or the disc on the left of the gear, goes from the dark
//! theme to the light one, or back, in the same way, and the settings page
//! stays open if it is (subphase 10.2, ADR 0067).
//!
//! Enter, and Enter with Shift or Ctrl, on the panel ask its tab for an
//! action (subphase 5.5, ADR 0041): at the prompt of its shell, the command
//! that takes it to a folder, or a path, written as a paste; or a tab right
//! after it, and in its group (ADR 0044), in a folder. If the user typed
//! something at the prompt, Ctrl+C cancels it first, and the command waits
//! for the new prompt, at most 2 s, with the panel open. When the shell is
//! not at its prompt, the note at the bottom of the panel says why.
//!
//! While something works in a tab, its tab in the bar shows a ring that
//! turns, also if it is the one that is shown (subphase 10.3, ADR 0068): as
//! the programs of the tab say or, if they say nothing, while its shell runs
//! a command, unless that one waits for the user. The ring shows once it
//! works for half a second, and goes as soon as it stops; `spinner = false`
//! in `config.toml` turns it off. What says it wakes the window up as a
//! title does, and waits for the next frame too.
//!
//! When the program of a tab ends with the exit code 0, the tab closes, as
//! if the user had closed it, also while it is hidden: the last one closes
//! the window. Otherwise, or if it could not start, the tab stays, and its
//! terminal tells how the program ended; then, without a program, Enter
//! starts it again in the same tab, and Ctrl+D closes the tab (ADR 0024).
//!
//! Each tab keeps the last folder of this computer that its shell gave, also
//! after its program ended (ADR 0036): a duplicate of the tab, and its
//! program when it starts again, start there, if they can; a new tab starts
//! where its profile says. While its program gives no title, or only its own
//! path, which a console leaves as its title, the tab and the window show
//! the name of that folder. When the user closes tabs, or the window, while
//! the shells of some of them run a command, a message box asks first, with
//! Cancel chosen; the end of a program never asks. Close group, in the menu
//! of a group, always asks first, and says if a command runs in one of its
//! tabs; and with all the tabs in the group, it opens a tab with the
//! default profile first, outside the group (ADR 0046).
//!
//! A double click on a tab, Ctrl+Shift+R or "Rename tab" in its menu edit
//! the name of the tab, in a field in the place of its title, which gets
//! the keys and its own clicks meanwhile (ADR 0031). Enter, or a button
//! that goes down anywhere else, also where Windows drags or resizes the
//! window, ends it with the name, which the tab and the window show instead
//! of the titles of its program, also after it starts again and in its
//! copies; Esc ends it without it. An empty name gives the tab back the
//! titles of its program. Rename group, in the menu of a group, and Add tab
//! to new group edit the name of the group in the same way, in its label,
//! which has the widest room meanwhile, and after a button that goes down
//! on the bar ends it, until the pointer leaves the bar (ADR 0046).
//!
//! A tab is shown as soon as it opens, at the start too: the writer thread
//! of its session creates the pseudoconsole and the program, and the window
//! never waits for Windows to create them (ADR 0028). Meanwhile, the tab
//! runs its program as far as the window knows: what the user types and
//! the size of the terminal wait for it, in the session.
//!
//! The tabs of a restored session (ADR 0050) wait to start until they are
//! shown, by any way, without a terminal, which they make then, in their
//! folder, if their programs can start there. Meanwhile, each one shows the
//! name that the user gave it, or the name of its folder, or of its profile,
//! and no indicator; its menu has no "Restart tab", closing it asks nothing,
//! and its copy starts at once. The active tab of the session starts with
//! the window, unless the command line of meiga gives a program, or groups:
//! then the tab of the command line, after the restored ones, is the active
//! one.

use std::convert::Infallible;
use std::mem;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use meiga_core::color::Palette;
use meiga_core::config::{Appearance, Bell, CloseOnExit, Mode, Problem, edit};
use meiga_core::explorer::favorite::Favorites;
use meiga_core::explorer::path::THIS_PC;
use meiga_core::geometry::{GridSize, Point, Rect, Size};
use meiga_core::input::{ControlKeys, KeyEncoder, KeyEvent};
use meiga_core::language;
use meiga_core::model::{
    self, Close, Closed, Group, GroupClose, GroupColor, GroupId, RestoredGroup, Switch, TabId,
};
use meiga_core::paste::Paste;
use meiga_core::phrase;
use meiga_core::profile::Launch;
use meiga_core::saved::{self, Session};
use meiga_core::settings::{in_mode, with_width};
use meiga_core::shell;
use meiga_core::shortcut::Action;
use meiga_core::term::{Folder, Modes, Scroll, Terminal};
use meiga_core::text;
use meiga_core::theme::Ui;
use meiga_core::ui::menu::{Anchor, Entry, Menu, Neighbour};
use meiga_core::ui::spinner::Spinner;
use meiga_core::ui::titlebar::TitleBar;
use meiga_core::wsl::Distribution;
use meiga_render::{Blending, Canvas, Font, FontSystem};
use meiga_win::colors;
use meiga_win::conpty::{Priority, Pty};
use meiga_win::dialog;
use meiga_win::event::{Event, HandlerError};
use meiga_win::time;
use meiga_win::window::{self, Pointer, Waker, Window};

use crate::app::{self, TITLE};
use crate::explorer::{self, Cannot, ExplorerView, Threads};
use crate::frames::{self, Moved, Scene};
use crate::links::LinkTip;
use crate::menu::MenuView;
use crate::mouse::Response;
use crate::options::GroupOption;
use crate::rename::{Done, Edit, Editor, Owner, Place, Settings};
use crate::saver::{Saver, SessionFile};
use crate::scrollbar::ScrollBar;
use crate::session::{self, AtPrompt, BELL_INTERVAL, End, NewFolder, Shared, lock};
use crate::settings::{Asked, Now, SettingsView};
use crate::shells::{Reload, Report, Shells};
use crate::tabbar::{Edited, Frame, Indicator, Label, TabBar};
use crate::view::{self, FontChoice, TabTerminal, TerminalView};

/// Alt: when it goes up, it brings the character of the code typed with it
/// on the numeric keypad.
const VK_MENU: u16 = 0x12;

/// Esc, which puts back a tab or a group that the left button drags on the
/// bar.
const VK_ESCAPE: u16 = 0x1b;

/// The key C, as Windows gives it, which with Ctrl cancels the command line
/// of a shell: its virtual-key code, and its scan code.
const VK_C: u16 = 0x43;
const SCAN_C: u16 = 0x2e;

/// How long the command that takes a shell to a folder waits for the new
/// prompt that Ctrl+C brings (subphase 5.5).
const NEW_PROMPT: Duration = Duration::from_secs(2);

/// How many cells the folder that has a favourite takes at most in the menu
/// of the profiles, on the right of its name: a longer path loses its start.
const PARENT_COLUMNS: usize = 40;

/// What a shortcut, a click on the tab bar, or an item of a menu asks for
/// the tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabAction {
    /// Open a tab with the default profile at the end, and show it.
    New,
    /// Open the menu of the profiles below the buttons that open a tab,
    /// with its first item highlighted if the keyboard asked for it.
    ProfileMenu { keyboard: bool },
    /// Open a tab with the profile at this place of the menu of the
    /// profiles at the end, and show it.
    OpenProfile(usize),
    /// Open a tab with the default profile at the end, in the favourite folder
    /// at this place of them, and show it: the menu of the profiles (subphase
    /// 11.1).
    OpenFavorite(usize),
    /// Show the next tab or, from the last one, the first.
    Next,
    /// Show the previous tab or, from the first one, the last.
    Previous,
    /// Show the tab at this place of the bar, from 0, if there is one: the
    /// keyboard asked for it. The tabs that a collapsed group hides have no
    /// place, as in Firefox and Chrome (ADR 0045).
    Nth(usize),
    /// Show the last tab of the bar: the keyboard asked for it.
    Last,
    /// Find the shells again, and open a tab with the profile at this place
    /// of the menu of the profiles, from 0, at the end, and show it, if
    /// there is one: the keyboard asked for it, without the menu.
    Profile(usize),
    /// Close the tab that is shown, and its session, asking first if its
    /// shell runs a command (ADR 0036). The last one closes the window.
    Close,
    /// Show this tab.
    Activate(TabId),
    /// Move this tab to this place of the tabs, from 0, in this group, or
    /// in none: the left button dragged it there on the bar, which shows it
    /// there already (subphases 6.4 and 6.5).
    Move(TabId, usize, Option<GroupId>),
    /// Move this group so that its first tab goes to this place of the
    /// tabs, from 0: the left button dragged it there by its label, or by
    /// its only tab (subphase 6.5).
    MoveGroup(GroupId, usize),
    /// Collapse this group, or expand it: a click on its label (ADR 0045),
    /// or "Collapse group" or "Expand group" in its menu (subphase 6.3).
    ToggleGroup(GroupId),
    /// Expand this group: a click on the counter of its hidden tabs.
    ExpandGroup(GroupId),
    /// Put this tab in a new group, and edit the name of the group in its
    /// label: "Add tab to new group" in the menu of the tab (ADR 0046).
    NewGroup(TabId),
    /// Put this tab in this group: "Add tab to group" in its menu.
    AddToGroup(TabId, GroupId),
    /// Take this tab out of its group: "Remove from group" in its menu.
    RemoveFromGroup(TabId),
    /// Open the menu of this group, with its top-left corner at this point
    /// of the window: the right button went up on its label or its counter.
    GroupMenu(GroupId, Point),
    /// Open the menu of the group of the tab that is shown, or of the
    /// nearest group, on its right and then on its left, below its label:
    /// the keyboard asked for it.
    ActiveGroupMenu,
    /// Open the menu of the group before or after this one in the bar, or,
    /// from the first or the last one, of the last or the first one, below
    /// its label: Left or Right in the menu of this one.
    NeighbourGroupMenu(GroupId, Neighbour),
    /// Edit the name of this group, in its label: its menu.
    RenameGroup(GroupId),
    /// Give this group this colour: its menu.
    RecolorGroup(GroupId, GroupColor),
    /// Open a tab with the default profile at the end of this group, which
    /// expands if it is collapsed, and show it: its menu.
    NewTabInGroup(GroupId),
    /// Take all the tabs of this group out of it, where they are: its menu.
    Ungroup(GroupId),
    /// Close this group and its tabs, and their sessions, asking first. If
    /// the group has all the tabs, a tab with the default profile opens
    /// first, at the end: its menu.
    CloseGroup(GroupId),
    /// Close this tab, and its session, asking first if its shell runs a
    /// command. The last one closes the window.
    CloseTab(TabId),
    /// Open the menu of this tab, with its top-left corner at this point of
    /// the window: the right button went up on the tab.
    Menu(TabId, Point),
    /// Open the menu of the tab that is shown, below its tab: the keyboard
    /// asked for it.
    ActiveMenu,
    /// Edit the name of this tab, in its tab, after showing it: a double
    /// click on it, or its menu (ADR 0031).
    Rename(TabId),
    /// The same with the tab that is shown: the keyboard asked for it.
    RenameActive,
    /// Open a tab with the program of this one, right after it and in its
    /// group (ADR 0044), in the folder of its shell, if it can (ADR 0036), and
    /// show it.
    Duplicate(TabId),
    /// The same with the tab that is shown: the keyboard asked for it.
    DuplicateActive,
    /// Close all the tabs but this one, and their sessions, and show this
    /// one, asking first if the shells of some of them run a command.
    CloseOthers(TabId),
    /// The same with the tab that is shown: the keyboard asked for it.
    CloseAllButActive,
    /// Close the tabs on the right of this one, or below it in a column, and
    /// their sessions, asking first if the shells of some of them run a
    /// command. If the one that is shown is one of them, this one is shown.
    CloseToTheRight(TabId),
    /// Close the tabs on the right of the one that is shown, or below it in
    /// a column, and their sessions: the keyboard asked for it.
    CloseRightOfActive,
    /// Start again, in the same tab, the program of this tab, which ended
    /// without closing its tab or could not start (ADR 0024), in the last
    /// folder of its shell, if it can (ADR 0036).
    Restart(TabId),
    /// The same with the tab that is shown: Enter, without a program.
    RestartActive,
    /// Open the explorer in the folder of the tab that is shown, or close
    /// it: its shortcut, or its button on the tab bar (subphase 5.2).
    Explorer,
    /// Go from the dark theme to the light one, or back: its shortcut, or
    /// its button on the tab bar (subphase 10.2).
    SwitchMode,
    /// The column of the tabs has this width from now on, in pixels at a
    /// scale of 100 %: the left button let go of its edge (subphase 10.4).
    ColumnWidth(u16),
    /// Open the settings page, or close it: its shortcut, or its button on
    /// the tab bar (subphase 10.1).
    Settings,
    /// Open `config.toml`, creating it first with an example if it is not
    /// there: its shortcut, or the menu of the profiles (subphase 8.4).
    OpenConfig,
    /// Minimize the window: its button on the tab bar (ADR 0027).
    Minimize,
    /// Maximize the window or, if it is maximized, restore it: its button
    /// on the tab bar.
    ToggleMaximize,
    /// Close the window, and with it all the tabs: its button on the tab
    /// bar. The window asks first if the shells of some tabs run a command
    /// ([`Tabs::close_requested`]).
    CloseWindow,
}

impl TabAction {
    /// Whether it takes the user to a tab, to its name or to its folder,
    /// which the settings page covers: the page closes first (subphase
    /// 10.1). The others leave it open: what they change shows on the bar.
    const fn leaves_settings(self) -> bool {
        match self {
            Self::New
            | Self::OpenProfile(_)
            | Self::OpenFavorite(_)
            | Self::Profile(_)
            | Self::Next
            | Self::Previous
            | Self::Nth(_)
            | Self::Last
            | Self::Activate(_)
            | Self::NewGroup(_)
            | Self::RenameGroup(_)
            | Self::NewTabInGroup(_)
            | Self::Duplicate(_)
            | Self::DuplicateActive
            | Self::Rename(_)
            | Self::RenameActive
            | Self::Restart(_)
            | Self::RestartActive
            | Self::Explorer => true,
            Self::ProfileMenu { .. }
            | Self::Move(..)
            | Self::MoveGroup(..)
            | Self::ToggleGroup(_)
            | Self::ExpandGroup(_)
            | Self::AddToGroup(..)
            | Self::RemoveFromGroup(_)
            | Self::Menu(..)
            | Self::ActiveMenu
            | Self::GroupMenu(..)
            | Self::ActiveGroupMenu
            | Self::NeighbourGroupMenu(..)
            | Self::RecolorGroup(..)
            | Self::Ungroup(_)
            | Self::Close
            | Self::CloseTab(_)
            | Self::CloseOthers(_)
            | Self::CloseAllButActive
            | Self::CloseToTheRight(_)
            | Self::CloseRightOfActive
            | Self::CloseGroup(_)
            | Self::SwitchMode
            | Self::ColumnWidth(_)
            | Self::Settings
            | Self::OpenConfig
            | Self::Minimize
            | Self::ToggleMaximize
            | Self::CloseWindow => false,
        }
    }
}

/// What the terminal of a tab that starts gets: its grid, the size of its
/// cells in pixels, the colours of the theme of the window, which ends of
/// its program close the tab, and how many lines of history it keeps.
#[derive(Clone, Copy)]
struct NewTerminal<'a> {
    grid: GridSize,
    cell: Size,
    palette: &'a Palette,
    close_on_exit: CloseOnExit,
    history_size: usize,
}

/// A tab: the terminal of its session, the session, and what the bar shows
/// of it.
struct Tab {
    /// The terminal of its session, which its reader shares with the window:
    /// `None` while the tab waits to start, as the tabs of a restored session
    /// do until they are shown (ADR 0050), which makes no terminal for them
    /// meanwhile.
    shared: Option<Arc<Mutex<Shared>>>,
    /// It closes when the tab closes. It is there from the moment that the
    /// tab starts, also while its writer creates the program, which counts
    /// as running. `None` while the tab waits to start, and once the window
    /// learns that its program could not start, or ended without a clean
    /// end: then the tab can start it again.
    session: Option<Pty>,
    /// What its session runs, and the name that the bar shows while its
    /// program gives no title: a duplicate of the tab runs it too, in the
    /// folder of its shell, if it can.
    launch: Launch,
    /// The last folder of this computer that its shell gave, also after its
    /// program ended: its copies, and its program when it starts again,
    /// start there, if they can (ADR 0036).
    folder: Option<Folder>,
    /// The distribution of WSL where its folder of Linux is, as the last
    /// mark B of its bash said (ADR 0042): the explorer opens there through
    /// its path of Windows.
    distribution: Option<Distribution>,
    /// The name of `folder`, which the tab shows while its program gives no
    /// title, or only the path of the program (ADR 0036).
    folder_name: Option<String>,
    /// The path of `folder`, from `~` for the home folder, which the tab
    /// shows below its title in a column of two lines (ADR 0069).
    folder_path: Option<String>,
    /// The home folder of Linux, which its name shows as `~`: where the
    /// shell of a `wsl.exe` that starts in it started, which its copies
    /// keep.
    linux_home: Option<String>,
    /// Its session started in the home folder of Linux: a `wsl.exe` of a
    /// profile that starts there, and not a copy in another folder. Where
    /// its shell started, the first folder of Linux that it gives, is that
    /// one.
    linux_start: bool,
    /// While the tab is hidden, when the synchronized update that its
    /// program has open ends, if the program does not end it first.
    sync_due: Option<Instant>,
    /// While the tab is hidden, its program gave another title, which the
    /// next frame takes.
    title_due: bool,
    /// While the tab is hidden, its shell gave another folder, which the
    /// next frame takes.
    folder_due: bool,
    /// What says whether something works in the tab changed: the next frame
    /// asks it again (ADR 0068).
    work_due: bool,
    /// Something works in the tab, as the window last knew, and the spinner
    /// that tells it.
    works: bool,
    spinner: Spinner,
    /// The title that its program gave, as the window last took it.
    title: Option<String>,
    /// The name that the user gave it, which the tab and the window show
    /// instead of the titles of its program, while it has one (ADR 0031).
    name: Option<String>,
    /// How its program ended, and whether that closes it, if the window
    /// learned it while the tab was hidden, and did not act on it yet: the
    /// wake-up of the end, which always comes after it, does.
    exit: Option<End>,
    /// While the tab is hidden, its program wrote something, or rang the
    /// bell, since it was hidden: its tab tells it until it is shown (ADR
    /// 0025).
    activity: bool,
    bell: bool,
    /// Its program rang the bell since the window last warned of it, as
    /// `bell` of `config.toml` says (subphase 8.4): the window learned it,
    /// and warns once it can.
    rang: bool,
}

impl Tab {
    /// A tab that runs what `launch` says once it starts, and waits until
    /// then, without a terminal ([`Tab::begin`]).
    fn waiting(launch: Launch) -> Self {
        Self {
            shared: None,
            session: None,
            launch,
            folder: None,
            distribution: None,
            folder_name: None,
            folder_path: None,
            linux_home: None,
            linux_start: false,
            sync_due: None,
            title_due: false,
            folder_due: false,
            work_due: false,
            works: false,
            spinner: Spinner::default(),
            title: None,
            name: None,
            exit: None,
            activity: false,
            bell: false,
            rang: false,
        }
    }

    /// The tab `id`: a terminal as `terminal` says, and its session, which
    /// runs what `launch` says, or what `here` says, if it is `launch` in
    /// another folder, with the variables of `environment`, an environment
    /// block, and wakes `waker` up. The session starts at once, and its
    /// writer creates the program (ADR 0028): if the program cannot start,
    /// the terminal shows why.
    fn start(
        launch: Launch,
        here: Option<&Launch>,
        environment: &[u16],
        terminal: NewTerminal<'_>,
        waker: &Waker,
        id: TabId,
    ) -> Self {
        let mut tab = Self::waiting(launch);
        tab.begin(here, environment, terminal, waker, id);
        tab
    }

    /// The tab of `saved`, a tab of the saved session, which runs `launch`
    /// (ADR 0050). It waits to start until it is shown, with the name that
    /// the user gave it, and its folder, whose name it shows meanwhile, with
    /// `home` as the home folder of Windows; and, since subphase 7.3, with
    /// the home folder of Linux that the session saved, as `~` (ADR 0051).
    /// Without it, of a folder of Linux, the last part of its path.
    fn restored(saved: &saved::Tab, launch: Launch, home: Option<&str>) -> Self {
        let mut tab = Self::waiting(launch);
        tab.name.clone_from(&saved.name);
        tab.linux_home.clone_from(&saved.home);
        let (folder, distribution) = match &saved.folder {
            Some(saved::Folder::Windows(path)) => (Folder::Windows(path.clone()), None),
            Some(saved::Folder::Linux { path, distribution }) => (
                // The session does not keep the computer of the shell, which
                // gives it again: without one, it is this computer.
                Folder::Url {
                    host: String::new(),
                    path: path.clone(),
                },
                // Nor where the distribution mounts the drives of Windows,
                // which its bash says again.
                distribution
                    .as_deref()
                    .and_then(|name| Distribution::new(name, None)),
            ),
            None => return tab,
        };
        let new = NewFolder {
            folder,
            first_path: None,
            distribution,
        };
        tab.set_folder(new, home);
        tab
    }

    /// Starts the tab `id`, which waited, as [`Tab::start`] does: from now on
    /// it has a terminal, and a session.
    fn begin(
        &mut self,
        here: Option<&Launch>,
        environment: &[u16],
        new: NewTerminal<'_>,
        waker: &Waker,
        id: TabId,
    ) {
        let NewTerminal {
            grid,
            cell,
            palette,
            close_on_exit,
            history_size,
        } = new;
        let mut terminal = Terminal::new(grid);
        terminal.set_cell_size(cell);
        terminal.set_theme(palette.clone());
        terminal.set_history_size(history_size);
        let mut shared = Shared::new(terminal);
        shared.close_on_exit = close_on_exit;
        self.shared = Some(Arc::new(Mutex::new(shared)));
        self.linux_start = linux_start(&self.launch, here);
        let launch = here.cloned().unwrap_or_else(|| self.launch.clone());
        self.run(&launch, environment, grid, waker, id);
    }

    /// Whether the tab waits to start: a tab of a restored session, until it
    /// is shown (ADR 0050).
    const fn waits(&self) -> bool {
        self.shared.is_none()
    }

    /// Whether the tab started, and its program does not run: it ended
    /// without closing its tab, or could not start. Then the tab can start
    /// it again (ADR 0024).
    const fn stopped(&self) -> bool {
        self.shared.is_some() && self.session.is_none()
    }

    /// Starts its session, which runs what `launch` says in a terminal of
    /// `grid`, with the variables of `environment`, and wakes `waker` up
    /// with `id`, its identifier. It does not wait for the program, which
    /// the writer of the session creates (ADR 0028): if it cannot start, the
    /// reader tells it, as the end of a program, and the terminal shows why.
    /// If the session itself cannot start, the terminal shows it now, and
    /// the tab has no program. A tab that waits, without a terminal, runs
    /// nothing.
    fn run(
        &mut self,
        launch: &Launch,
        environment: &[u16],
        grid: GridSize,
        waker: &Waker,
        id: TabId,
    ) {
        let Some(shared) = &self.shared else {
            return;
        };
        match session::start(launch, environment, grid, shared, waker, id) {
            Ok(pty) => self.session = Some(pty),
            Err(failure) => lock(shared).not_started(&failure),
        }
    }

    /// Starts again its program, which ended without closing its tab or
    /// could not start, as [`Tab::run`] does, in its terminal, which goes
    /// back to how a new program expects it, with `grid` and cells of `cell`
    /// pixels: what the last program wrote goes to the history (ADR 0024).
    /// It runs what `here` says, its `launch` in the folder of its shell, if
    /// it can (ADR 0036), and otherwise its `launch`. Until the new program
    /// gives a title, the tab shows the name of its folder, or of its
    /// `launch`, again, or the name that the user gave it, which stays.
    /// Only what the new program writes, says of its work, and the bells that
    /// it rings, count for the indicator of the tab. A tab that waits has
    /// nothing to start again.
    fn restart(
        &mut self,
        here: Option<&Launch>,
        environment: &[u16],
        grid: GridSize,
        cell: Size,
        waker: &Waker,
        id: TabId,
    ) {
        let Some(shared) = &self.shared else {
            return;
        };
        {
            let mut shared = lock(shared);
            // Before the new size: the terminal leaves the alternate screen,
            // and its primary one gets the new size with the rest.
            shared.restart();
            shared.terminal.resize(grid);
            shared.terminal.set_cell_size(cell);
        }
        self.sync_due = None;
        self.title_due = false;
        self.folder_due = false;
        self.rest();
        self.title = None;
        self.exit = None;
        self.activity = false;
        self.bell = false;
        self.linux_start = linux_start(&self.launch, here);
        let launch = here.cloned().unwrap_or_else(|| self.launch.clone());
        self.run(&launch, environment, grid, waker, id);
    }

    /// Takes now the folder of its shell, if it gave another one, as the
    /// next frame would, with `home` as the home folder of Windows; its
    /// reader gets the normal priority while the window holds the lock, and
    /// the lower one afterwards if `hidden`. Returns whether its label may be
    /// another one.
    fn take_folder_now(&mut self, home: Option<&str>, hidden: bool) -> bool {
        // A tab that waits has no shell yet.
        let Some(shared) = &self.shared else {
            return false;
        };
        self.set_priority(Priority::Normal);
        let new = lock(shared).take_folder(self.folder.as_ref(), self.distribution.as_ref());
        if hidden {
            self.set_priority(Priority::BelowNormal);
        }
        new.is_some_and(|new| self.set_folder(new, home))
    }

    /// `new` has the last folder of its shell, which it keeps, with its
    /// distribution of WSL, and `home` as the home folder of Windows, for its
    /// name and its path. Where the shell of a session that started in the
    /// home folder of Linux started is that one. Returns whether its path is
    /// another one, and so the label of the tab may be too.
    fn set_folder(&mut self, new: NewFolder, home: Option<&str>) -> bool {
        let NewFolder {
            folder,
            first_path,
            distribution,
        } = new;
        if self.linux_start && self.linux_home.is_none() {
            self.linux_home = first_path;
        }
        let home = match &folder {
            Folder::Windows(_) => home,
            Folder::Url { .. } => self.linux_home.as_deref(),
        };
        let (name, path) = (folder.name(home).to_owned(), folder.path(home));
        self.folder = Some(folder);
        self.distribution = distribution;
        self.folder_name = Some(name);
        self.folder_path.replace(path) != self.folder_path
    }

    /// What it runs in the folder of its shell, if its program can start
    /// there, with `system` as the folder of the system, where `wsl.exe` is
    /// (ADR 0036): a folder of Windows as the preferred one, which the writer
    /// of the session tries first, off the thread of the window; and one of
    /// Linux, only in the distribution that its program runs (ADR 0042).
    fn launch_here(&self, system: &str) -> Option<Launch> {
        self.folder.as_ref().and_then(|folder| {
            self.launch
                .in_folder(folder, system, self.distribution.as_ref())
        })
    }

    /// The tab in the saved session (ADR 0049), in the group `group` of the
    /// session: what the user chose that it runs, its name, and its folder;
    /// and, with a folder of Linux, its home folder of Linux, if it knows it
    /// (ADR 0051).
    fn saved(&self, group: Option<usize>) -> saved::Tab {
        let folder = self.saved_folder();
        let home = match folder {
            Some(saved::Folder::Linux { .. }) => {
                self.linux_home.clone().filter(|home| home.starts_with('/'))
            }
            _ => None,
        };
        saved::Tab {
            program: self.launch.program.clone(),
            name: self.name.clone(),
            folder,
            home,
            group,
        }
    }

    /// The folder of the tab in the saved session: the last one that its
    /// shell gave or, before it, the one that the tab started in, as a copy
    /// or from the explorer (ADR 0036). One of Windows that starts with `/`,
    /// which the file would take for one of Linux, and one of Linux that does
    /// not, are none.
    fn saved_folder(&self) -> Option<saved::Folder> {
        match self.folder.as_ref()? {
            Folder::Windows(path) if !path.is_empty() && !path.starts_with('/') => {
                Some(saved::Folder::Windows(path.clone()))
            }
            Folder::Url { path, .. } if path.starts_with('/') => Some(saved::Folder::Linux {
                path: path.clone(),
                distribution: self
                    .distribution
                    .as_ref()
                    .map(|distribution| distribution.name().to_owned()),
            }),
            _ => None,
        }
    }

    /// The folder of its shell as a path of Windows, for the explorer (ADR
    /// 0038): one of Windows as it is, and one of Linux through its
    /// distribution of WSL (ADR 0042), as `/home/ana` →
    /// `\\wsl.localhost\Ubuntu\home\ana` and `/mnt/c/x` → `C:\x`. `None`
    /// without one, or for one of Linux whose bash did not say its
    /// distribution.
    fn windows_folder(&self) -> Option<String> {
        match (&self.folder, &self.distribution) {
            (Some(Folder::Windows(path)), _) => Some(path.clone()),
            (Some(Folder::Url { path, .. }), Some(distribution)) => {
                Some(distribution.windows_path(path))
            }
            _ => None,
        }
    }

    /// Whether the shell of its program runs a command (ADR 0036): never
    /// once its program ended, nor while the tab waits to start. Its reader
    /// gets the normal priority while the window holds the lock, and the
    /// lower one afterwards if `hidden`.
    fn runs_command(&self, hidden: bool) -> bool {
        let (Some(shared), Some(_)) = (&self.shared, &self.session) else {
            return false;
        };
        self.set_priority(Priority::Normal);
        let runs = lock(shared).runs_command(&self.launch.command);
        if hidden {
            self.set_priority(Priority::BelowNormal);
        }
        runs
    }

    /// The shell of its program at its prompt, for the explorer to write to
    /// it (subphase 5.5), or why it cannot. The tab of the explorer is the
    /// one that is shown, which started: its reader has the normal priority.
    fn at_prompt(&self) -> Result<AtPrompt, Cannot> {
        let (Some(shared), Some(_)) = (&self.shared, &self.session) else {
            return Err(Cannot::Ended);
        };
        lock(shared).at_prompt(&self.launch.command)
    }

    /// Writes `text` at the prompt of its shell, as a paste with the `modes`
    /// of its terminal, and Enter after it if `enter`. The view goes back to
    /// the screen, where the shell writes.
    fn type_at_prompt(&self, text: &str, modes: &Modes, enter: bool) {
        let (Some(shared), Some(session)) = (&self.shared, &self.session) else {
            return;
        };
        let mut bytes = Vec::with_capacity(text.len() + 16);
        Paste::new(text, modes).write_to(&mut bytes);
        if enter {
            bytes.push(b'\r');
        }
        session.write(&bytes);
        lock(shared).terminal.scroll(Scroll::Bottom);
    }

    /// Cancels the command line of its shell with Ctrl+C, which goes down and
    /// up as a key with the `modes` of its terminal.
    fn cancel_line(&self, modes: &Modes) {
        let Some(session) = &self.session else {
            return;
        };
        let mut bytes = Vec::with_capacity(32);
        let mut encoder = KeyEncoder::new();
        for down in [true, false] {
            let ctrl_c = KeyEvent {
                key: VK_C,
                scan: SCAN_C,
                character: 0x03,
                unshifted: u16::from(b'c'),
                down,
                controls: ControlKeys::LEFT_CTRL,
                repeat: 1,
            };
            encoder.encode(&ctrl_c, modes, &mut bytes);
        }
        session.write(&bytes);
    }

    /// Its terminal, for the view to show it: `None` while it waits to start,
    /// which a tab that is shown never does.
    fn terminal(&self) -> Option<TabTerminal> {
        Some(TabTerminal {
            shared: Arc::clone(self.shared.as_ref()?),
            input: self.session.as_ref().map(Pty::input),
        })
    }

    /// Sets the priority of its reader thread.
    fn set_priority(&self, priority: Priority) {
        // If it fails, the reader keeps the priority that it had, which only
        // changes how soon it runs while the processor is busy.
        if let Some(session) = &self.session {
            let _ = session.set_reader_priority(priority);
        }
    }

    /// Its terminal, if it started, takes the colours of `palette`, which
    /// keep the ones that its program changed, and keeps `history_size`
    /// lines of history (subphase 8.6); and its program, when it ends,
    /// closes it as `close_on_exit` says: `config.toml` changed (subphase
    /// 8.4). If the colours are others, and the program wants to know, it
    /// gets whether the theme is dark or light (ADR 0067).
    fn configure(&self, palette: &Palette, close_on_exit: CloseOnExit, history_size: usize) {
        let Some(shared) = &self.shared else {
            return;
        };
        let mut answers = Vec::new();
        {
            let mut shared = lock(shared);
            shared.set_theme(palette, &mut answers);
            shared.terminal.set_history_size(history_size);
            shared.close_on_exit = close_on_exit;
        }
        // Outside the lock, as the reader thread does.
        if let Some(session) = &self.session
            && !answers.is_empty()
        {
            session.write(&answers);
        }
    }

    /// Whether its program rang the bell since the window last warned of it,
    /// as far as the window learned: from now on, it did not.
    const fn take_bell(&mut self) -> bool {
        mem::replace(&mut self.rang, false)
    }

    /// While the tab is hidden: whether a frame has something to do for it,
    /// as far as the window learned: to take its title, its folder or its
    /// work, or to know when its synchronized update ends.
    const fn awaits_frame(&self) -> bool {
        self.title_due || self.folder_due || self.work_due || self.sync_due.is_some()
    }

    /// While the tab is hidden: learns at `now` when the synchronized update
    /// that its program has open ends, and ends it if its time is up, with
    /// the answers to the program, which `answers` holds meanwhile, whether
    /// its program gave another title, or its shell another folder, or what
    /// says whether something works in it changed, which the next frame
    /// takes, whether it ended, which its wake-up acts on, and whether it
    /// wrote something or rang the bell, which its tab tells, and the window
    /// warns of ([`Tab::take_bell`]). What it copied to the clipboard waits
    /// until it is shown, when it is dropped. Its reader keeps the lower
    /// priority of a hidden tab, except while the window holds the lock.
    /// Returns whether the indicator of the tab changed.
    fn learn(&mut self, now: Instant, answers: &mut Vec<u8>) -> bool {
        self.learn_since(now, answers, false)
    }

    /// The tab is hidden from now on, at `now`: its reader gets the lower
    /// priority, and it learns as [`Tab::learn`] does, but what its program
    /// wrote, and the bells that it rang, while the tab was shown do not
    /// count. From now on, its reader wakes the window up again, once, when
    /// the program writes or rings the bell.
    fn hide(&mut self, now: Instant, answers: &mut Vec<u8>) {
        self.learn_since(now, answers, true);
    }

    /// [`Tab::learn`] and, if `hiding`, [`Tab::hide`]. A tab that waits to
    /// start has nothing to learn.
    fn learn_since(&mut self, now: Instant, answers: &mut Vec<u8>, hiding: bool) -> bool {
        let Some(shared) = &self.shared else {
            return false;
        };
        // If the reader held the lock with a lower priority, the window
        // would wait for a thread that a busy processor leaves for later: a
        // priority inversion. The mutex of the standard library waits with
        // WaitOnAddress, which does not know who holds it, so Windows cannot
        // raise it.
        self.set_priority(Priority::Normal);
        let (due, wrote, rang) = {
            let mut shared = lock(shared);
            let due = shared.end_late_sync(now, answers);
            self.title_due |= shared.title_changed;
            self.folder_due |= shared.folder_changed;
            self.work_due |= shared.work_changed;
            if let Some(exit) = shared.take_exit() {
                self.exit = Some(exit);
            }
            self.rang |= shared.take_bell();
            if hiding {
                shared.screen_changed = false;
                shared.bell_rang = false;
            }
            (due, shared.screen_changed, shared.bell_rang)
        };
        self.set_priority(Priority::BelowNormal);
        self.sync_due = due;
        // Outside the lock, as the reader thread does.
        if !answers.is_empty() {
            if let Some(session) = &self.session {
                session.write(answers);
            }
            answers.clear();
        }
        let before = self.indicator();
        self.activity |= wrote;
        self.bell |= rang;
        self.indicator() != before
    }

    /// While the tab is hidden: takes its title, if its program gave another
    /// one, and the folder of its shell, if it gave another one, with `home`
    /// as the home folder of Windows, with the priorities of [`Tab::learn`].
    /// Returns whether its tab in the bar shows something else now: its
    /// label, or its folder, if the tabs show `folders` below them.
    fn retitle(&mut self, home: Option<&str>, folders: bool) -> bool {
        let title = mem::take(&mut self.title_due);
        let folder = mem::take(&mut self.folder_due);
        if !title && !folder {
            return false;
        }
        let Some(shared) = &self.shared else {
            return false;
        };
        let showed = self.program_title().is_some();
        self.set_priority(Priority::Normal);
        let (retitled, new) = {
            let mut shared = lock(shared);
            let retitled = title && shared.take_title(&mut self.title);
            let new = if folder {
                shared.take_folder(self.folder.as_ref(), self.distribution.as_ref())
            } else {
                None
            };
            (retitled, new)
        };
        self.set_priority(Priority::BelowNormal);
        let refoldered = new.is_some_and(|new| self.set_folder(new, home));
        refoldered && folders || self.relabelled(retitled, refoldered, showed)
    }

    /// While the tab is hidden: takes only the folder of its shell, if it
    /// gave another one, as [`Tab::retitle`] does, for the saved session
    /// (ADR 0049); its title waits for the next frame. Also a folder whose
    /// wake-up the window did not take yet: the end of the session of the
    /// user (`WM_QUERYENDSESSION`), a message that Windows sends, comes
    /// before the messages that wait. Returns what [`Tab::retitle`] does.
    fn refolder(&mut self, home: Option<&str>, folders: bool) -> bool {
        self.folder_due = false;
        let refoldered = self.take_folder_now(home, true);
        let showed = self.program_title().is_some();
        refoldered && folders || self.relabelled(false, refoldered, showed)
    }

    /// Whether its label shows something else once it took a title, if
    /// `retitled`, or the folder of its shell, if `refoldered`. Its name, if
    /// the user gave it one, goes before them (ADR 0031). Without one, it
    /// shows the title of its program, unless the title is only the path of
    /// the program, as the one that PowerShell gives as an administrator (ADR
    /// 0036), and otherwise the folder: a new title changes it if the title
    /// showed before, `showed`, or shows now, and a new folder if it does not.
    fn relabelled(&self, retitled: bool, refoldered: bool, showed: bool) -> bool {
        let shows = self.program_title().is_some();
        self.name.is_none() && (retitled && (showed || shows) || refoldered && !shows)
    }

    /// Brings its spinner up to date at `now` (ADR 0068): asks first whether
    /// something works in it, if what says it changed, with the priorities of
    /// [`Tab::learn`] if it is `hidden`. Without `spins`, as `spinner` of
    /// `config.toml` says, it never shows. Returns whether its indicator
    /// changed, and when its spinner shows, if it waits for it.
    fn update_work(&mut self, hidden: bool, spins: bool, now: Instant) -> (bool, Option<Instant>) {
        if mem::take(&mut self.work_due)
            && let Some(shared) = &self.shared
        {
            if hidden {
                self.set_priority(Priority::Normal);
            }
            let works = lock(shared).take_work(&self.launch.command);
            if hidden {
                self.set_priority(Priority::BelowNormal);
            }
            self.works = works.unwrap_or(self.works);
        }
        let before = self.indicator();
        self.spinner.set(self.works && spins, now);
        let shows_at = self.spinner.tick(now);
        (self.indicator() != before, shows_at)
    }

    /// Nothing works in it any more, whatever its last program said: that one
    /// ended, or another one starts.
    fn rest(&mut self) {
        self.work_due = false;
        self.works = false;
        self.spinner = Spinner::default();
    }

    /// The title of its program, unless it is only the path of the program,
    /// which a console leaves as its title, as cmd and PowerShell do (ADR
    /// 0036). The one of cmd while it runs a command, with the command after
    /// the path, stays.
    fn program_title(&self) -> Option<&str> {
        self.title
            .as_deref()
            .filter(|title| shell::program_title(title, &self.launch.command) != Some(""))
    }

    /// The title of the window while the tab is shown: its name, or the
    /// title of its program, or the name of the folder of its shell (ADR
    /// 0036), or that of meiga.
    fn window_title(&self) -> &str {
        self.name
            .as_deref()
            .or(self.program_title())
            .or(self.folder_name.as_deref())
            .unwrap_or(TITLE)
    }
}

impl Label for Tab {
    /// Its name, or the title of its program, or the name of the folder of
    /// its shell (ADR 0036), or the name of its profile.
    fn label(&self) -> &str {
        self.name
            .as_deref()
            .or(self.program_title())
            .or(self.folder_name.as_deref())
            .unwrap_or(&self.launch.name)
    }

    /// What [`indicator`] says; a tab that waits to start tells nothing (ADR
    /// 0050).
    fn indicator(&self) -> Option<Indicator> {
        let works = self.spinner.shows();
        indicator(!self.stopped(), self.bell, works, self.activity)
    }

    fn folder(&self) -> Option<&str> {
        self.folder_path.as_deref()
    }
}

/// What the tab of a program tells: the end of the program, while it does
/// not run, also while the tab is shown, as in Windows Terminal; otherwise
/// the bell, while the tab is hidden; then that something works in it, also
/// while it is shown (ADR 0068); and then, while it is hidden, what the
/// program wrote (ADR 0025).
const fn indicator(runs: bool, bell: bool, works: bool, activity: bool) -> Option<Indicator> {
    if !runs {
        Some(Indicator::Ended)
    } else if bell {
        Some(Indicator::Bell)
    } else if works {
        Some(Indicator::Working)
    } else if activity {
        Some(Indicator::Activity)
    } else {
        None
    }
}

/// Whether the session of a tab that runs `launch`, or `here`, its `launch`
/// in another folder, starts in the home folder of Linux: then where its
/// shell starts is that folder (ADR 0036).
fn linux_start(launch: &Launch, here: Option<&Launch>) -> bool {
    here.is_none() && launch.starts_in_linux_home()
}

/// Which tabs a close of several tabs closes, from a menu or a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Several {
    /// All but this one.
    Others(TabId),
    /// The ones on the right of this one.
    ToTheRight(TabId),
}

impl Several {
    /// The tabs of `tabs` that it closes, in the order of the bar: none if
    /// its tab is not there any more.
    fn ids<T>(self, tabs: &model::Window<T>) -> Vec<TabId> {
        let (Self::Others(id) | Self::ToTheRight(id)) = self;
        let Some(index) = tabs.index_of(id) else {
            return Vec::new();
        };
        tabs.tabs()
            .iter()
            .enumerate()
            .filter(|&(at, _)| match self {
                Self::Others(_) => at != index,
                Self::ToTheRight(_) => at > index,
            })
            .map(|(_, tab)| tab.id())
            .collect()
    }
}

/// The question before closing tabs, a tab alone if `single`, in `running`
/// of which a shell runs a command (ADR 0036): none if no command runs.
fn close_question(running: usize, single: bool) -> Option<String> {
    match running {
        0 => None,
        _ if single => Some(
            language::pick(
                "A command is running in this tab. Close it?",
                "Estase a executar un comando nesta tab. Queres pechala?",
            )
            .to_owned(),
        ),
        1 => Some(
            language::pick(
                "A command is running in one of the tabs. Close them?",
                "Estase a executar un comando nunha das tabs. Queres pechalas?",
            )
            .to_owned(),
        ),
        _ => Some(phrase!(
            "Commands are running in {running} tabs. Close them?",
            "Estanse a executar comandos en {running} tabs. Queres pechalas?"
        )),
    }
}

/// What the window has to do after an action that may need a frame, and
/// showed no message box.
fn redraw(redraw: bool) -> Response {
    Response {
        redraw,
        ..Response::default()
    }
}

/// The command that takes the shell of the tab of the explorer to a folder,
/// after the Ctrl+C that cancelled its command line (subphase 5.5, ADR
/// 0041): it goes when the new prompt comes, if it comes in time, quoted as
/// the shell at that prompt reads it, which can be another one, as the cmd
/// where a bash inside it ended.
struct Pending {
    tab: TabId,
    /// How many prompts the shell had ended when Ctrl+C went.
    prompts: u64,
    /// The folder where the shell goes.
    folder: String,
    /// Until when it waits.
    until: Instant,
}

/// The tabs of the window, the view, which shows the active one, the tab
/// bar, the menu that may be open, and the shells that new tabs run.
pub struct Tabs {
    tabs: model::Window<Tab>,
    view: TerminalView,
    bar: TabBar,
    menu: MenuView<TabAction>,
    /// The tab whose menu is open, if the menu that may be open is the menu
    /// of a tab: it closes with the tab.
    menu_tab: Option<TabId>,
    /// The group whose menu is open, if the menu that may be open is the
    /// menu of a group: it closes when the group goes (subphase 6.3).
    menu_group: Option<GroupId>,
    /// The editing of the name of a tab, or of a group, while it is open
    /// (ADR 0031 and 0046).
    editor: Option<Editor>,
    /// The explorer, with its panel open or closed (subphase 5.2).
    explorer: ExplorerView,
    /// The tab in whose folder the panel of the explorer opened, while it is
    /// open: it closes with the tab.
    explorer_tab: Option<TabId>,
    /// The settings page, open or closed (subphase 10.1).
    settings: SettingsView,
    /// The command that waits for the new prompt of the shell of that tab.
    pending: Option<Pending>,
    /// Whether the window has the focus: the caret of a name blinks with it.
    focused: bool,
    shells: Shells,
    /// The size of the client area of the window: the bar, and below it the
    /// terminal, on the right of the column of the tabs if they are in one.
    client: Size,
    /// Where the terminal is in it.
    area: Rect,
    /// While the window is minimized, when it last took the title of the
    /// active tab: it takes it at most once per frame interval.
    retitled_at: Option<Instant>,
    /// The answers for the programs of the hidden tabs, kept to avoid an
    /// allocation each time.
    answers: Vec<u8>,
    /// The window closes without asking whether to close the tabs whose
    /// shells run a command: the user said so already, or the program of
    /// the last tab ended (ADR 0036).
    closing: bool,
    /// What saves the session in `session.toml` (ADR 0049).
    saver: Saver,
    /// When the window last warned of a bell (subphase 8.4).
    rang_at: Option<Instant>,
    /// The tooltip of the link that the pointer is on (subphase 8.5).
    link_tip: LinkTip,
    /// Whether something was over a part of the terminal when it was last
    /// drawn ([`Tabs::covers_terminal`]).
    covered: bool,
}

impl Tabs {
    /// The tabs of the window, with the grid that fills `window` below the
    /// bar, the view that shows the active one, and the bar. With `session`,
    /// the saved session that meiga restores (ADR 0050): its tabs, in its
    /// groups, which wait to start until they are shown; and after them a
    /// tab that runs `first`, from the command line of meiga, as the active
    /// one, or else the active tab of the session, which starts now. Without
    /// `session`, or without its tabs, a tab that runs `first`, or else the
    /// default profile. New tabs run the profiles of `shells`, and `saver`
    /// saves the session. A font of the configuration that is not installed
    /// goes to `report`, the problems of the configuration, which the window
    /// tells once it is on the screen.
    pub fn new(
        window: &Window,
        session: Option<&Session>,
        first: Option<Launch>,
        shells: Shells,
        saver: Saver,
        report: &mut Option<Report>,
    ) -> Result<Self, HandlerError> {
        let fonts = FontSystem::new()?;
        let dpi = window.dpi();
        // The look that the configuration says (ADR 0054 and ADR 0055), dark
        // or light (ADR 0067).
        let appearance = shells.appearance().clone();
        let theme = shells.theme().clone();
        let ui = theme.ui;
        let blending = blending(&appearance);
        let choice = font_choice(&appearance);
        let mut font = Font::new(&fonts, &choice.families(), f32::from(choice.size), dpi)?;
        font.set_blending(blending);
        font.set_builtin_glyphs(appearance.builtin_glyphs);
        if let Some(problem) = font_problem(&appearance, font.family()) {
            *report = shells.with_problem(report.take(), problem);
        }
        frames::set_max_fps(shells.max_fps());
        let cell = font.cell();
        let client = window.client_size()?;
        let place = shells.tabs();
        let mut bar = TabBar::new(&fonts, dpi, client, 1, frame(window, dpi), place)?;
        let mouse = window::mouse_settings();
        bar.set_click_settings(mouse.clicks);
        bar.set_wheel(mouse.wheel_lines);
        bar.set_drag_threshold(window::drag_threshold(dpi));
        bar.set_tip_delay(window::hover_time());
        bar.set_ui(ui);
        bar.set_blending(blending);
        let mut menu = MenuView::new();
        menu.set_delay(window::menu_delay());
        menu.set_ui(ui);
        dialog::set_ui(ui);
        let area = beside_tabs(client, &bar);
        let size = area.size();
        let new = NewTerminal {
            grid: view::grid_size(size, cell, ScrollBar::width_at(dpi), view::margin_at(dpi)),
            cell,
            palette: &theme.palette,
            close_on_exit: shells.close_on_exit(),
            history_size: shells.history_size(),
        };
        let waker = window.waker();
        let environment = shells.environment();
        let start = |launch, id| {
            Ok::<_, Infallible>(Tab::start(launch, None, environment, new, &waker, id))
        };
        let restored = session.and_then(|session| {
            restored_tabs(
                session,
                |program| shells.saved_launch(program),
                shells.home(),
            )
        });
        let restoring = restored.is_some();
        let tabs = match (restored, first) {
            (Some(mut tabs), Some(first)) => {
                let Ok(id) = tabs.try_open_with(|id| start(first, id));
                // It cannot fail: the tab was just opened.
                let _ = tabs.activate(id);
                tabs
            }
            (Some(mut tabs), None) => {
                let id = tabs.active().id();
                let system = shells.system();
                if let Some(tab) = tabs.get_mut(id) {
                    let here = tab.launch_here(system);
                    tab.begin(here.as_ref(), environment, new, &waker, id);
                }
                tabs
            }
            (None, first) => {
                let first = first.unwrap_or_else(|| shells.default_launch());
                let Ok(tabs) = model::Window::try_new_with(|id| start(first, id));
                tabs
            }
        };
        let active = tabs.active().content();
        let terminal = active.terminal().ok_or("the active tab did not start")?;
        if restoring {
            // Its name, or the one of its folder, until its program gives a
            // title; and the bar, with all the tabs and their groups.
            window.set_title(active.window_title());
            bar.tabs_changed(&tabs);
        }
        let shortcuts = shells.shortcuts();
        bar.set_shortcuts(&shortcuts);
        let mut view = TerminalView::new(terminal, fonts, font, choice, dpi, size, shortcuts);
        view.set_theme(&theme, appearance.gradient);
        // The clicks select text until the program asks for the mouse.
        window.set_pointer(Pointer::Text);
        let reader = Threads::new(window.waker(), shells.ignored());
        let mut explorer = ExplorerView::new(Box::new(reader));
        explorer.set_ui(ui);
        explorer.set_favorites(shells.favorites());
        let mut settings = SettingsView::new();
        settings.set_ui(ui);
        let mut link_tip = LinkTip::new();
        link_tip.set_delay(window::hover_time());
        link_tip.set_ui(ui);
        let tabs = Self {
            tabs,
            view,
            bar,
            menu,
            menu_tab: None,
            menu_group: None,
            editor: None,
            explorer,
            explorer_tab: None,
            settings,
            pending: None,
            focused: false,
            shells,
            client,
            area,
            retitled_at: None,
            answers: Vec::new(),
            closing: false,
            saver,
            rang_at: None,
            link_tip,
            covered: false,
        };
        tabs.title_bar(window);
        Ok(tabs)
    }

    /// Something may have changed at `now` that the saved session keeps:
    /// each event of the window but the frame timer says so (ADR 0049).
    /// Returns when the window has to bring the tabs up to date, to save, if
    /// it did not have to yet.
    pub fn may_have_changed(&mut self, now: Instant) -> Option<Instant> {
        self.saver.changed(now)
    }

    /// Saves the session, if it is due at `now`, with the folders that the
    /// shells gave meanwhile. Returns when it is due next, if something
    /// changed meanwhile.
    fn save_if_due(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        if self.saver.take(now) {
            self.take_folders(window);
            if let Some(session) = self.session(window, true) {
                self.saver.save(&session);
            }
        }
        self.saver.due()
    }

    /// The window closes, or the session of the user is about to end (ADR
    /// 0049): the session is saved one last time, with the tabs; or, if the
    /// last tab closes the window, only the window, as in Windows Terminal
    /// and in Chrome. Then nothing more is saved: the programs of the tabs
    /// may end meanwhile, and close their tabs.
    pub fn save_last(&mut self, window: &Window) {
        self.take_folders(window);
        let session = self.session(window, !self.closing);
        self.saver.stop(session.as_ref());
    }

    /// Takes the folders that the shells of the tabs gave since the window
    /// last took them, which the saved session keeps (ADR 0049): the one of
    /// the active tab with its title, as a frame does, and only the folders
    /// of the hidden tabs, whose titles wait for the next frame. A frame
    /// took them already, unless the window is minimized: then it takes the
    /// title of the active tab at most once per frame interval, and nothing
    /// of the hidden tabs, so that a hidden tab whose program changes its
    /// title nonstop wakes it up only once.
    fn take_folders(&mut self, window: &Window) {
        self.retitle_active(window);
        let active = self.tabs.active_index();
        let Self {
            tabs, bar, shells, ..
        } = self;
        let (home, folders) = (shells.home(), bar.shows_folders());
        for (index, (_, tab)) in tabs.contents_mut().enumerate() {
            if index != active && tab.refolder(home, folders) {
                bar.label_changed(index, false);
            }
        }
    }

    /// The session of the user ends, `ending`, or its end was cancelled, at
    /// `now`, after [`Tabs::save_last`] (ADR 0049). If it ends, meiga waits
    /// until the session is written: Windows may end it at any moment
    /// afterwards. If not, it saves again; returns then when the window has
    /// to bring the tabs up to date, as [`Tabs::may_have_changed`].
    pub fn session_ended(&mut self, ending: bool, now: Instant) -> Option<Instant> {
        if ending {
            self.saver.finish();
            None
        } else {
            self.saver.resume(now)
        }
    }

    /// The session of the window, for `session.toml` (ADR 0049): where the
    /// window is and, `with_tabs`, the tabs in the order of the bar, the
    /// groups in the order of their tabs, and the active tab. `None` if
    /// Windows does not say where the window is.
    fn session(&self, window: &Window, with_tabs: bool) -> Option<Session> {
        let mut session = Session {
            window: window.placement().ok()?,
            groups: Vec::new(),
            tabs: Vec::new(),
            active: None,
        };
        if with_tabs {
            (session.groups, session.tabs) = saved_tabs(&self.tabs);
            session.active = Some(self.tabs.active_index());
        }
        Some(session)
    }

    /// Opens the groups of the command line (`--group`), at the end, in their
    /// order: the tabs of each one with the default profile, in a new group
    /// with its name and its colour (subphase 6.2). The tab of the command
    /// line, before them, stays the active one, also after the tabs of a
    /// restored session (ADR 0050).
    pub fn open_groups(&mut self, window: &Window, groups: &[GroupOption]) {
        if groups.is_empty() {
            return;
        }
        for group in groups {
            let opened: Vec<TabId> = (0..group.tabs)
                .filter_map(|_| self.open_tab(window, self.shells.default_launch(), None, None))
                .collect();
            let Some((&first, rest)) = opened.split_first() else {
                continue;
            };
            let Ok(id) = self.tabs.new_group(first) else {
                continue;
            };
            // None of them fails: the tabs and the group were just made.
            for &tab in rest {
                let _ = self.tabs.add_to_group(tab, id);
            }
            let _ = self.tabs.rename_group(id, group.name.clone());
            let _ = self.tabs.recolor_group(id, group.color);
        }
        self.bar.tabs_changed(&self.tabs);
        self.title_bar(window);
    }

    pub const fn view(&self) -> &TerminalView {
        &self.view
    }

    /// Tells `window`, if it has the title bar of meiga, where each part of
    /// the bar is, and whether a menu is open: Windows asks the window what
    /// is under the pointer, and drags or resizes the window by itself.
    /// Each event of the window may move the parts of the bar, so it does
    /// it after each one.
    pub fn title_bar(&self, window: &Window) {
        if window.has_title_bar() {
            window.set_title_bar(TitleBar::new(self.bar.layout(), self.menu.is_open()));
        }
    }

    /// The client area of the window has `client` pixels now: the bar has
    /// its width, the column of the tabs the height below the bar, if they
    /// are in one, and the terminal the rest. If it changed, the menu closes.
    /// The window may have been maximized or restored, and the bar got or
    /// lost the band above its tabs, or be too narrow now for all the column:
    /// then the terminal is at another place, and the next frame draws the
    /// whole window again. Returns whether that happened while the client area
    /// kept its size, when no new size asks for that frame.
    pub fn resized(&mut self, window: &Window, client: Size) -> bool {
        let same = client == self.client;
        if !same {
            self.close_menu(window);
        }
        self.client = client;
        self.bar.set_frame(frame(window, window.dpi()), &self.tabs);
        self.bar.resize(client, &self.tabs);
        let moved = self.take_area();
        same && moved
    }

    /// The terminal goes where the bar leaves it room now, with the panel of
    /// the explorer, or the settings page, which stays open. If it starts at
    /// another place, the next frame draws the whole window again. Returns
    /// whether it does.
    fn take_area(&mut self) -> bool {
        let area = beside_tabs(self.client, &self.bar);
        let before = mem::replace(&mut self.area, area);
        self.view.resized(area.size());
        let (dpi, cell) = (self.view.dpi(), self.bar.cell());
        self.explorer.place(area, dpi, cell);
        self.settings.place(area, dpi, cell);
        let moved = (area.left, area.top) != (before.left, before.top);
        if moved {
            self.view.redraw();
        }
        moved
    }

    /// The mouse may have moved the edge of the column of the tabs, or put it
    /// back: the terminal starts after it.
    fn follow_edge(&mut self) {
        if beside_tabs(self.client, &self.bar) != self.area {
            self.take_area();
        }
    }

    /// The tabs go where `config.toml` says now, in the bar or in a column,
    /// and the terminal beside them.
    fn place_tabs(&mut self) {
        self.bar.set_place(&self.tabs, self.shells.tabs());
        self.take_area();
    }

    /// The window moved to a monitor with `dpi`: the bar and the view are
    /// made for it, and the menu closes. The new size of the window, if it
    /// changes, comes next.
    pub fn dpi_changed(&mut self, window: &Window, dpi: u32) {
        self.close_menu(window);
        self.bar.set_dpi(dpi, &self.tabs);
        self.bar.set_drag_threshold(window::drag_threshold(dpi));
        // And the band above the tabs, as thick as the frame at `dpi`.
        self.bar.set_frame(frame(window, dpi), &self.tabs);
        self.view.dpi_changed(dpi);
        if let Some(editor) = &mut self.editor {
            editor.set_dpi(dpi);
        }
        // The bar can have another height, and the column of the tabs another
        // width: until the new size comes, the terminal has the rest of the
        // same window.
        self.take_area();
    }

    /// The window moved on the screen: a press of the left button on a tab
    /// that waits to drag it drags nothing until the button goes up (see
    /// [`TabBar::window_moved`]).
    pub fn window_moved(&mut self) {
        self.bar.window_moved();
    }

    /// The window gained or lost the focus, at `now`. Without it, the menu
    /// closes, but not the explorer nor the settings page, which only stops
    /// waiting for the keys of a shortcut, and closes the list of a setting;
    /// and the buttons of the window on the bar look dimmer; the editing of a
    /// name, and the filter of the explorer, go on without their caret until
    /// the window gets the focus again (ADR 0031). With it, the bar, the
    /// editing and the explorer read again how fast two clicks are a double
    /// click, the bar also how far the pointer goes before it drags a tab,
    /// and as the explorer, how long it stays on a button before its tooltip
    /// shows, and how far the wheel scrolls, as the settings page, the editing
    /// and the explorer how their caret blinks, and the menus how long the
    /// pointer waits on an item before its submenu opens or closes (ADR
    /// 0046), which can change while meiga runs; and meiga reads
    /// `config.toml` again, if it changed (subphase 8.4). But the favourites
    /// of the explorer do not move yet under the pointer: the focus may come
    /// with a click on them (subphase 11.1).
    /// Returns the text of the problems of the configuration that it read
    /// then, if it has any, and of the file of the session that it took,
    /// which a message box tells.
    pub fn focus(&mut self, window: &Window, focused: bool, now: Instant) -> Option<String> {
        let mut report = None;
        if !focused {
            self.close_menu(window);
            self.settings.blur();
        } else if !self.focused {
            let mouse = window::mouse_settings();
            self.bar.set_click_settings(mouse.clicks);
            self.bar.set_wheel(mouse.wheel_lines);
            self.bar
                .set_drag_threshold(window::drag_threshold(window.dpi()));
            self.bar.set_tip_delay(window::hover_time());
            self.link_tip.set_delay(window::hover_time());
            self.menu.set_delay(window::menu_delay());
            self.menu.set_wheel(mouse.wheel_lines);
            if let Some(editor) = &mut self.editor {
                editor.set_settings(Settings::read(window.dpi()));
            }
            self.explorer.set_settings(explorer::Settings {
                mouse,
                caret: window::caret_settings(),
                hover: window::hover_time(),
            });
            self.settings.set_wheel(mouse.wheel_lines);
            self.explorer.hold();
            report = self.reload();
        }
        self.focused = focused;
        if let Some(editor) = &mut self.editor {
            editor.focus(focused, now);
        }
        self.explorer.focus(focused, now);
        self.bar.set_focused(focused);
        self.view.focus(focused, now);
        report
    }

    /// Reads `config.toml` again, if it changed since meiga last read it,
    /// and takes what it says at once, in all the tabs (subphase 8.4): the
    /// theme, its gradient, how the text mixes with its background, the
    /// font, the characters that meiga draws itself, the shortcuts, the
    /// frames per second, how the bell warns, where the tabs go and whether
    /// they show their spinner, which ends close them, the folders that the
    /// search of the explorer skips, the favourite ones, and whether meiga
    /// saves the session. The running programs keep their profile and their
    /// shell integration; the new tabs run the profiles of the file. Returns
    /// the text of the problems of the file, if it has any: also when meiga
    /// could not read it, and keeps the configuration that it had; and after
    /// them, why it did not restore the file of the session that it took.
    fn reload(&mut self) -> Option<String> {
        let before = self.shells.appearance().clone();
        let saved = self.shells.session();
        match self.shells.reload() {
            Reload::Unchanged => None,
            Reload::Ignored(report) => Some(report.text()),
            Reload::Changed(report) => {
                let (report, trouble) = self.take_config(&before, saved, report);
                app::one_message(report.map(|report| report.text()), trouble)
            }
        }
    }

    /// Takes the configuration that the shells have now, whose look was
    /// `before`, and which saved the session if `saved`, wherever the window
    /// uses it; the settings page shows it, if it is open. Returns `report`,
    /// the problems of the file, with the ones that the window finds, and
    /// why it did not restore the file of the session that it took.
    fn take_config(
        &mut self,
        before: &Appearance,
        saved: bool,
        report: Option<Report>,
    ) -> (Option<Report>, Option<String>) {
        let report = self.take_appearance(before, report);
        let trouble = self.take_session(saved);
        let shortcuts = self.shells.shortcuts();
        self.bar.set_shortcuts(&shortcuts);
        self.view.set_shortcuts(shortcuts);
        frames::set_max_fps(self.shells.max_fps());
        self.explorer.set_ignored(self.shells.ignored());
        self.explorer.set_favorites(self.shells.favorites());
        self.explorer.retranslate();
        self.place_tabs();
        // The bar, and the terminal, with the colours of the theme.
        self.view.redraw();
        if self.settings.is_open() {
            self.settings.refresh(self.settings_now());
        }
        (report, trouble)
    }

    /// Writes `edits`, what the settings page, the button of the theme, the
    /// edge of the column of the tabs or a star of the explorer asked for, in
    /// `config.toml`, and takes what the file says then at once, in all the
    /// tabs, as when it changes in an editor (subphase 10.1). If meiga cannot
    /// write it, all stays as it was, and the page or the panel of the explorer
    /// tells why, or a message box if neither is open. The file may have
    /// changed since meiga last read it, as when a program writes it while
    /// this window has the focus: a message box tells the problems of that
    /// version first, as [`Self::focus`] does, and why meiga did not restore
    /// the file of the session, if it took it now. Returns whether there was
    /// one.
    fn change_config(&mut self, window: &Window, edits: &[edit::Edit]) -> bool {
        let report = self.reload();
        let before = self.shells.appearance().clone();
        let saved = self.shells.session();
        let trouble = match self.shells.change(edits) {
            // What else is wrong in the file was told when meiga read it.
            Ok(()) => self.take_config(&before, saved, None).1,
            Err(problem) => {
                let text = phrase!(
                    "config.toml did not change: {problem}.",
                    "config.toml non cambiou: {problem}."
                );
                if self.settings.is_open() {
                    self.settings.say(text);
                    None
                } else if self.explorer.is_open() {
                    self.explorer.say(text);
                    None
                } else {
                    Some(text)
                }
            }
        };
        let Some(text) = app::one_message(report, trouble) else {
            return false;
        };
        window.alert(TITLE, &text);
        true
    }

    /// The colours of Windows changed: if meiga follows it, and its apps are
    /// dark now and were light, or the other way round, the window takes its
    /// other theme (subphase 10.2). Returns whether a frame has to show it.
    pub fn colors_changed(&mut self) -> bool {
        let changed = self.shells.take_windows(colors::app_scheme());
        if changed {
            self.take_theme();
        }
        changed
    }

    /// Takes the theme that meiga has now, the dark one or the light one, in
    /// the bar, the menus, the message boxes, the explorer, the settings page,
    /// the view and the terminals of all the tabs, which keep the colours that
    /// their programs changed; and with it, the ends that close the tabs, and
    /// the lines of history that they keep, which may be others too.
    fn take_theme(&mut self) {
        let theme = self.shells.theme();
        let ui = theme.ui;
        self.bar.set_ui(ui);
        self.menu.set_ui(ui);
        dialog::set_ui(ui);
        self.view
            .set_theme(theme, self.shells.appearance().gradient);
        self.explorer.set_ui(ui);
        self.settings.set_ui(ui);
        self.link_tip.set_ui(ui);
        let close_on_exit = self.shells.close_on_exit();
        let history_size = self.shells.history_size();
        for (_, tab) in self.tabs.contents_mut() {
            tab.configure(&theme.palette, close_on_exit, history_size);
        }
    }

    /// Takes the look of the configuration, which was `before`: the theme,
    /// with what goes with it ([`Self::take_theme`]), how the text mixes with
    /// its background, and the font. Returns `report`, the problems of the
    /// configuration, with a font that is not installed.
    fn take_appearance(&mut self, before: &Appearance, report: Option<Report>) -> Option<Report> {
        self.take_theme();
        let appearance = self.shells.appearance().clone();
        let blending = blending(&appearance);
        self.bar.set_blending(blending);
        self.view.set_blending(blending);
        self.view.set_builtin_glyphs(appearance.builtin_glyphs);
        // Another font, or the same one that was not installed, which may
        // be now: DirectWrite looks for the fonts installed meanwhile, which
        // takes 20 ms. Another size does not need it, and the settings page
        // changes it with each repeat of a key.
        let choice = font_choice(&appearance);
        let old = font_choice(before);
        let missing = font_problem(before, self.view.family()).is_some();
        let fonts = (choice.family != old.family || missing)
            .then(|| FontSystem::with_new_fonts().ok())
            .flatten();
        if choice != old || fonts.is_some() {
            self.view.set_font(fonts, choice);
        }
        match font_problem(&appearance, self.view.family()) {
            Some(problem) => self.shells.with_problem(report, problem),
            None => report,
        }
    }

    /// Saves the session from now on, or stops, if `session` in
    /// `config.toml` changed from `saved`, whether meiga saved it (ADR
    /// 0050): it takes `session.toml` if no other meiga keeps it, and reads
    /// it, as when it starts, but without restoring it (ADR 0051): this
    /// meiga saves its session in the file once it could read it, or once a
    /// file with something wrong went to its copy, and otherwise lets it go,
    /// as it is; or it lets the file go, as it is, after the last save.
    /// Returns why it did not restore the session in the file, as when it
    /// starts, for the message box.
    fn take_session(&mut self, saved: bool) -> Option<String> {
        match (saved, self.shells.session()) {
            (false, true) => {
                let file = SessionFile::take(self.shells.local_data().as_deref())?;
                let (file, _, trouble) = file.open(time::now(), false);
                self.saver.set_file(file);
                trouble
            }
            (true, false) => {
                self.saver.set_file(None);
                None
            }
            _ => None,
        }
    }

    /// The program of a tab rang the bell at `now`, of the tab that is shown
    /// if `shown`: the window warns as `bell` of `config.toml` says, at most
    /// once a second for all the tabs, as Windows Terminal does in each pane
    /// (subphase 8.4): with the sound of the errors of Windows, a flash of
    /// the terminal, if the tab is shown, or the button of the window in the
    /// taskbar, which flashes while the window is not the active one. A tab
    /// that is hidden also tells it in the bar (ADR 0025). Returns whether a
    /// frame has to show it: the flash.
    fn ring(&mut self, window: &Window, shown: bool, now: Instant) -> bool {
        let bell = self.shells.bell();
        if bell == Bell::NONE
            || self
                .rang_at
                .is_some_and(|at| now.saturating_duration_since(at) < BELL_INTERVAL)
        {
            return false;
        }
        self.rang_at = Some(now);
        if bell.audible {
            window::beep();
        }
        if bell.taskbar {
            window.flash_taskbar();
        }
        let flash = bell.window && shown;
        if flash {
            self.view.flash(now);
        }
        flash
    }

    /// Opens `config.toml` with the program that Windows associates with
    /// `.toml`, or else with Notepad, after creating it with its folder, if
    /// it is not there, with the example of meiga (subphase 8.4): when its
    /// window gets the focus back, meiga reads it again. Returns whether a
    /// message box told that it could not create it, or open it.
    fn open_config(&self, window: &Window) -> bool {
        match self.shells.config_to_open() {
            Ok(Some(path)) => {
                let notepad = format!(r"{}\notepad.exe", self.shells.system());
                if let Err(error) = meiga_win::open::open(path, &notepad, TITLE) {
                    window.alert(
                        TITLE,
                        &phrase!(
                            "meiga could not open {path}:\n\n{error}",
                            "meiga non puido abrir {path}:\n\n{error}"
                        ),
                    );
                    return true;
                }
                false
            }
            // Without a folder of application data there is no file.
            Ok(None) => false,
            Err((path, error)) => {
                window.alert(
                    TITLE,
                    &phrase!(
                        "meiga could not create {path}:\n\n{error}",
                        "meiga non puido crear {path}:\n\n{error}"
                    ),
                );
                true
            }
        }
    }

    /// Closes the menu, if it is open, and lets the mouse go if a button
    /// was down in it. Returns whether it was open: a frame has to draw
    /// what it covered.
    pub fn close_menu(&mut self, window: &Window) -> bool {
        if self.menu.is_pressed() {
            window.release_mouse();
        }
        self.menu.close()
    }

    /// Opens the panel of the explorer in the folder of the tab that is
    /// shown, at `now`, or closes it if it is open (subphase 5.2). From now
    /// on, the mouse is for the panel, as for a menu. Returns whether a
    /// frame has to show it.
    fn toggle_explorer(&mut self, window: &Window, now: Instant) -> bool {
        if self.explorer.is_open() {
            return self.close_explorer(window);
        }
        let active = self.tabs.active().id();
        // The keys may come before the frame that takes its folder.
        self.refolder(window, active);
        let folder = self.explorer_folder(active);
        let distribution = self
            .tabs
            .get(active)
            .and_then(|tab| tab.distribution.clone());
        self.leave_bar(window);
        self.view.forget_mouse(window);
        window.set_pointer(Pointer::Arrow);
        self.explorer.set_distribution(distribution);
        self.explorer.open(
            &folder,
            self.area,
            self.view.dpi(),
            self.bar.cell(),
            explorer::Settings {
                mouse: window::mouse_settings(),
                caret: window::caret_settings(),
                hover: window::hover_time(),
            },
            now,
        );
        self.explorer_tab = Some(active);
        self.bar.set_explorer(true);
        true
    }

    /// Closes the panel of the explorer, if it is open, and lets the mouse
    /// go if a button was down in it. Returns whether it was open: a frame
    /// has to draw what it covered.
    fn close_explorer(&mut self, window: &Window) -> bool {
        if self.explorer.is_pressed() {
            window.release_mouse();
        }
        let closed = self.explorer.close();
        self.explorer_closed();
        closed
    }

    /// The panel of the explorer may have closed: then it forgets its tab,
    /// and its button is no longer lit.
    fn explorer_closed(&mut self) {
        if !self.explorer.is_open() {
            self.explorer_tab = None;
            self.bar.set_explorer(false);
        }
    }

    /// The panel of the explorer closes if its tab closed.
    fn forget_closed_explorer(&mut self, window: &Window) {
        if self
            .explorer_tab
            .is_some_and(|id| self.tabs.index_of(id).is_none())
        {
            self.close_explorer(window);
        }
    }

    /// Where the explorer opens for the tab `id` (ADR 0038): the last folder
    /// of this computer that its shell gave, as a path of Windows: of Linux,
    /// through its distribution of WSL (ADR 0042), as `/home/ana` →
    /// `\\wsl.localhost\Ubuntu\home\ana` and `/mnt/c/x` → `C:\x`; and,
    /// without one, as in a tab of WSL whose bash does not say its
    /// distribution, where its program started: the folder of its profile,
    /// which is the home folder of Windows for WSL, or the one of meiga.
    fn explorer_folder(&self, id: TabId) -> String {
        let tab = self.tabs.get(id);
        if let Some(folder) = tab.and_then(Tab::windows_folder) {
            return folder;
        }
        let started = tab.and_then(|tab| tab.launch.folder.as_deref());
        let folder = match started {
            Some(folder) => std::path::absolute(folder).ok(),
            None => std::env::current_dir().ok(),
        };
        folder
            .and_then(|folder| folder.to_str().map(str::to_owned))
            .or_else(|| self.shells.home().map(str::to_owned))
            .unwrap_or_else(|| THIS_PC.to_owned())
    }

    /// Opens the settings page over the terminal, or closes it if it is open
    /// (subphase 10.1). The panel of the explorer closes, and the pointer
    /// leaves the terminal; the bar goes on as it was, also while a button is
    /// down on it. Returns whether a frame has to show it.
    fn toggle_settings(&mut self, window: &Window) -> bool {
        if self.settings.is_open() {
            return self.close_settings(window);
        }
        self.close_explorer(window);
        // The profiles that the page offers are the ones that are there now.
        self.shells.refresh();
        self.view.forget_mouse(window);
        window.set_pointer(Pointer::Arrow);
        self.settings
            .set_wheel(window::mouse_settings().wheel_lines);
        self.settings.open(
            self.settings_now(),
            self.area,
            self.view.dpi(),
            self.bar.cell(),
        );
        self.bar.set_settings(true);
        true
    }

    /// Closes the settings page, if it is open, and lets the mouse go if a
    /// button was down in it. Returns whether it was open: a frame has to
    /// draw the terminal, which it covered.
    fn close_settings(&mut self, window: &Window) -> bool {
        if self.settings.is_pressed() {
            window.release_mouse();
        }
        let closed = self.settings.close();
        self.settings_closed();
        closed
    }

    /// The settings page may have closed: then its button is no longer lit.
    fn settings_closed(&mut self) {
        if !self.settings.is_open() {
            self.bar.set_settings(false);
        }
    }

    /// What the settings page shows: the configuration, the profiles, and
    /// the font of the terminal, as they are now.
    fn settings_now(&self) -> Now {
        Now {
            config: self.shells.config().clone(),
            profiles: self.shells.profiles().clone(),
            font: self.view.family().to_owned(),
        }
    }

    /// What goes to the other theme, the light one or the dark one, as the
    /// settings page asks for it: meiga has that mode from now on, also if it
    /// followed Windows (subphase 10.2).
    fn other_mode(&self) -> Asked {
        let other = self.shells.scheme().other();
        Asked::Change(vec![in_mode(Mode::of(other))])
    }

    /// Does what the settings page `asked` the window for, if it asked for
    /// something after an event.
    fn answer_settings(&mut self, window: &Window, asked: Option<Asked>) -> Response {
        let changed = matches!(asked, Some(Asked::Change(_)));
        let dialog = match asked {
            Some(Asked::Change(edits)) => self.change_config(window, &edits),
            Some(Asked::OpenFile) => self.open_config(window),
            None => false,
        };
        Response {
            redraw: changed || self.settings.has_damage() || self.bar.has_damage(),
            dialog,
            ..Response::default()
        }
    }

    /// A reading or the search of the explorer woke the window up: it takes
    /// the answers that came. Returns whether a frame has to show them.
    pub fn explorer_woke(&mut self) -> bool {
        self.explorer.woke()
    }

    /// Does what the panel of the explorer asked of its tab, if it asked
    /// something (subphase 5.5, ADR 0041): a tab after it, in a folder; or,
    /// at the prompt of its shell, the command that takes it to a folder,
    /// or a path; and then the panel closes. If the shell is not at its
    /// prompt, or cannot take it, the note of the panel says why. If the
    /// user typed something at the prompt, Ctrl+C cancels it first, and the
    /// command waits for the new prompt ([`Tabs::update_pending`]). A star
    /// changes the favourites in `config.toml`, and the panel stays open
    /// (subphase 11.1). Returns whether a message box told something of that
    /// file meanwhile.
    fn explorer_action(&mut self, window: &Window, now: Instant) -> bool {
        let Some(action) = self.explorer.take_action() else {
            return false;
        };
        self.pending = None;
        if let explorer::Action::Star(folder) = &action {
            let edits = self.shells.favorites().toggle(folder);
            return self.change_config(window, &edits);
        }
        if let Some(id) = self.explorer_tab {
            self.explorer_tab_action(window, id, action, now);
        }
        false
    }

    /// Does what the panel of the explorer asked of the tab `id`, its tab, for
    /// [`Self::explorer_action`].
    fn explorer_tab_action(
        &mut self,
        window: &Window,
        id: TabId,
        action: explorer::Action,
        now: Instant,
    ) {
        let (path, go) = match action {
            explorer::Action::NewTab(folder) => {
                // A folder that meiga cannot write in the command line of
                // the program, as one that a shell gave with a quote, or
                // that a tab of WSL has no path for (ADR 0042).
                let Some(tab) = self.tabs.get(id) else {
                    return;
                };
                let here =
                    match tab
                        .launch
                        .at(&folder, self.shells.system(), tab.distribution.as_ref())
                    {
                        Ok(here) => here,
                        Err(refused) => return self.explorer.cannot(refused.into()),
                    };
                self.close_explorer(window);
                if let Some(switch) = self.open_at(window, id, &here, &folder) {
                    self.show(window, switch, now);
                }
                return;
            }
            explorer::Action::GoTo(folder) => (folder, true),
            explorer::Action::Insert(path) => (path, false),
            // Not for the tab.
            explorer::Action::Star(_) => return,
        };
        let Some(tab) = self.tabs.get(id) else {
            return;
        };
        let at = match tab.at_prompt() {
            Ok(at) => at,
            Err(why) => return self.explorer.cannot(why),
        };
        let text = if go {
            at.shell.go_to(&path)
        } else {
            at.shell.quote(&path)
        };
        let Some(text) = text else {
            let why = if at.shell.takes(&path) {
                Cannot::Path
            } else {
                Cannot::Name
            };
            return self.explorer.cannot(why);
        };
        if go && !at.untouched {
            tab.cancel_line(&at.modes);
            self.pending = Some(Pending {
                tab: id,
                prompts: at.prompts,
                folder: path,
                until: now + NEW_PROMPT,
            });
            return;
        }
        tab.type_at_prompt(&text, &at.modes, go);
        self.close_explorer(window);
    }

    /// Opens a tab with the program of the tab `id`, right after it and in
    /// its group (ADR 0044), which runs `here`, the program in `folder`,
    /// which the explorer chose (subphase 5.5, [`Launch::at`]), and activates
    /// it. Until its program gives a title, it shows the name of the folder.
    /// Returns the change of the active tab.
    fn open_at(
        &mut self,
        window: &Window,
        id: TabId,
        here: &Launch,
        folder: &str,
    ) -> Option<Switch> {
        let tab = self.tabs.get(id)?;
        let (launch, linux_home) = (tab.launch.clone(), tab.linux_home.clone());
        let new = self.open_tab(window, launch, Some(here), Some(id))?;
        self.activate_in(new, folder, linux_home)
    }

    /// Opens a tab at the end with the default profile in the favourite folder
    /// at `index`, which the menu of the profiles chose (subphase 11.1), and
    /// activates it. Until its program gives a title, it shows the name of the
    /// folder. Returns the change of the active tab.
    fn open_favorite(&mut self, window: &Window, index: usize) -> Option<Switch> {
        let favorites = self.shells.favorites();
        let folder = favorites.list().get(index)?.path();
        let launch = self.shells.default_launch();
        // Every program can get a favourite, which has no character that a
        // path of Windows cannot have.
        let here = launch.at(folder, self.shells.system(), None).ok()?;
        let new = self.open_tab(window, launch, Some(&here), None)?;
        self.activate_in(new, folder, None)
    }

    /// Activates the tab `id`, which has just opened in `folder`, a path of
    /// Windows, whose name it shows until its program gives a title, with
    /// `linux_home` as the home folder of Linux. Returns the change of the
    /// active tab.
    fn activate_in(
        &mut self,
        id: TabId,
        folder: &str,
        linux_home: Option<String>,
    ) -> Option<Switch> {
        if let Some(tab) = self.tabs.get_mut(id) {
            tab.linux_home = linux_home;
            let folder = NewFolder {
                folder: Folder::Windows(folder.to_owned()),
                first_path: None,
                distribution: None,
            };
            tab.set_folder(folder, self.shells.home());
        }
        self.bar.tabs_changed(&self.tabs);
        self.tabs.activate(id).ok().flatten()
    }

    /// The command that waits for the new prompt of the shell of the tab of
    /// the explorer (subphase 5.5) goes when the prompt comes, with its
    /// command line untouched, and the panel closes: quoted for the shell at
    /// that prompt, or, if that one has no path for the folder, the note of
    /// the panel says it. At its time, or if the program ended, it gives up,
    /// and the note says it. It gives up too if the panel closed. Returns
    /// until when it waits.
    fn update_pending(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        let pending = self.pending.take()?;
        if self.explorer_tab != Some(pending.tab) {
            return None;
        }
        let tab = self.tabs.get(pending.tab)?;
        match tab.at_prompt() {
            Ok(at) if at.new_after(pending.prompts) => {
                match at.shell.go_to(&pending.folder) {
                    Some(command) => {
                        tab.type_at_prompt(&command, &at.modes, true);
                        self.close_explorer(window);
                    }
                    None => self.explorer.cannot(Cannot::Path),
                }
                None
            }
            Err(Cannot::Ended) => {
                self.explorer.cannot(Cannot::Ended);
                None
            }
            _ if now >= pending.until => {
                self.explorer.cannot(Cannot::NotCleared);
                None
            }
            _ => {
                let until = pending.until;
                self.pending = Some(pending);
                Some(until)
            }
        }
    }

    /// A key of the window. While the menu is open, the keys that go down
    /// are for it, and the program does not get them, nor when they go up;
    /// but one that was down before does nothing while it repeats: the
    /// program gets it when it goes up, if it went down for the program,
    /// and nobody does, if a shortcut took it, as the one that opened the
    /// menu. While a name is edited, or the explorer is open, the keys are
    /// for them in the same way; and the explorer also gets the ones that go
    /// up, for its filter: Backspace, and Alt, which brings the character of
    /// the code typed with it on the numeric keypad. The settings page gets
    /// them as a menu does, but the menu that opens over it goes first
    /// (subphase 10.1). While the left button drags a tab or a group on the
    /// bar, or the edge of the column of the tabs, an Esc that goes down puts
    /// it back, and is for nobody else, neither while it repeats nor when it
    /// goes up; one that was down before, for the program or for meiga, does
    /// nothing to the drag while it repeats (subphases 6.4, 6.5 and 10.4).
    pub fn key(&mut self, window: &Window, event: &KeyEvent) -> Response {
        if event.down
            && event.key == VK_ESCAPE
            && !self.view.keys_down().any(|key| key == VK_ESCAPE)
            && self.bar.cancel_drag(&self.tabs)
        {
            self.view.take_shortcut_key(event);
            self.follow_edge();
            return redraw(self.bar.has_damage());
        }
        if self.editor.is_some() {
            return self.edit_key(window, event);
        }
        if self.explorer.is_open() && event.down {
            return self.explorer_key(window, event);
        }
        if self.explorer.is_open() {
            let code =
                event.key == VK_MENU && event.character != 0 && !self.view.holds_key(VK_MENU);
            let mut response = self.view.key(window, event);
            if event.key != VK_MENU || code {
                self.explorer.key(event, Instant::now());
            }
            response.redraw |= self.explorer.wants_frame();
            return response;
        }
        // A menu of the bar may be open over the settings page.
        if self.settings.is_open() && !self.menu.is_open() && event.down {
            return self.settings_key(window, event);
        }
        if !self.menu.is_open() || !event.down {
            return self.view.key(window, event);
        }
        if self.view.holds_key(event.key) || self.view.took_for_a_shortcut(event.key) {
            return Response::default();
        }
        let pressed = self.menu.is_pressed();
        self.view.take_key(event);
        let tab = self.menu.key(event);
        // Closed with a button down in it: the window lets the mouse go.
        if pressed && !self.menu.is_pressed() {
            window.release_mouse();
        }
        Response {
            redraw: self.menu.has_damage(),
            tab,
            ..Response::default()
        }
    }

    /// A key that goes down while the panel of the explorer is open: as with
    /// the menu, it is for the panel, and the program does not get it, nor
    /// when it goes up, and one that was down before does nothing while it
    /// repeats. The shortcut of the explorer closes it, and the other ones
    /// do nothing. What it pastes in its filter comes from the clipboard of
    /// `window`; if another program keeps the clipboard open, nothing.
    fn explorer_key(&mut self, window: &Window, event: &KeyEvent) -> Response {
        if self.view.holds_key(event.key) || self.view.took_for_a_shortcut(event.key) {
            return Response::default();
        }
        let pressed = self.explorer.is_pressed();
        self.view.take_key(event);
        // A key in the panel: the command that waits for a new prompt does
        // not go any more.
        self.pending = None;
        let mut dialog = false;
        if self.view.action(event) == Some(Action::Explorer) {
            self.close_explorer(window);
        } else {
            let now = Instant::now();
            if self.explorer.key(event, now) == explorer::Keyed::Paste
                && let Ok(Some(text)) = meiga_win::clipboard::read_text(window)
            {
                self.explorer.paste(&text, now);
            }
            dialog = self.explorer_action(window, now);
            // Closed with a button down in it: the window lets the mouse go.
            if pressed && !self.explorer.is_open() {
                window.release_mouse();
            }
            self.explorer_closed();
        }
        Response {
            // A command that waits for a new prompt: the update brings its
            // deadline to the timer of the window, also if nothing else
            // wakes it, as a shell that writes nothing after Ctrl+C.
            redraw: self.explorer.wants_frame() || self.bar.has_damage() || self.pending.is_some(),
            dialog,
            ..Response::default()
        }
    }

    /// A key that goes down while the settings page is open: as with the
    /// menu, it is for the page, and the program does not get it, nor when it
    /// goes up, and one that was down before does nothing while it repeats.
    /// Unless the page waits for the keys of a shortcut, which may be those
    /// too, its own shortcut closes it, and the one of the theme switches it,
    /// as its button does, which is there too; the other ones do nothing.
    fn settings_key(&mut self, window: &Window, event: &KeyEvent) -> Response {
        if self.view.holds_key(event.key) || self.view.took_for_a_shortcut(event.key) {
            return Response::default();
        }
        let repeats = self.view.keys_down().any(|down| down == event.key);
        self.view.take_key(event);
        let pressed = self.settings.is_pressed();
        let action = self.view.action(event);
        let asked = match action.filter(|_| !self.settings.is_waiting()) {
            // The keys that the page just took for its shortcut do not close
            // it while they repeat.
            Some(Action::Settings) => {
                if !repeats {
                    self.settings.close();
                }
                None
            }
            Some(Action::SwitchMode) => (!repeats).then(|| self.other_mode()),
            _ => self.settings.key(event, repeats),
        };
        // Closed with a button down in it: the window lets the mouse go.
        if pressed && !self.settings.is_pressed() {
            window.release_mouse();
        }
        self.settings_closed();
        self.answer_settings(window, asked)
    }

    /// A key of the window while a name is edited (ADR 0031): as with the
    /// menu open, the keys that go down are for the editing, and the program
    /// does not get them, nor when they go up; and the shortcuts do nothing.
    /// A key that was down when the editing started does nothing while it
    /// repeats, nor does one that meiga took for a shortcut meanwhile, as
    /// the Esc that puts back a dragged tab. Alt, when it goes up, brings
    /// the character of the code typed with it on the numeric keypad.
    fn edit_key(&mut self, window: &Window, event: &KeyEvent) -> Response {
        let now = Instant::now();
        if !event.down {
            let code =
                event.key == VK_MENU && event.character != 0 && !self.view.holds_key(VK_MENU);
            if let Some(editor) = &mut self.editor {
                editor.key_up(event.key);
            }
            let mut response = self.view.key(window, event);
            if code {
                response.redraw |= self.edit(window, event, now);
            }
            return response;
        }
        if self.view.holds_key(event.key)
            || self.view.took_for_a_shortcut(event.key)
            || self
                .editor
                .as_ref()
                .is_some_and(|editor| editor.was_down(event.key))
        {
            return Response::default();
        }
        self.view.take_key(event);
        Response {
            redraw: self.edit(window, event, now),
            ..Response::default()
        }
    }

    /// Gives `event` to the editing of the name, at `now`: what its field
    /// copies goes to the clipboard of `window`, and what it pastes comes from
    /// it; if another program keeps the clipboard open, nothing happens.
    /// Returns whether a frame has to draw it.
    fn edit(&mut self, window: &Window, event: &KeyEvent, now: Instant) -> bool {
        let Some(editor) = &mut self.editor else {
            return false;
        };
        match editor.key(event, now) {
            Edit::Ignored => false,
            Edit::Taken => true,
            Edit::Copy(text) => {
                let _ = meiga_win::clipboard::write_text(window, &text);
                true
            }
            Edit::Paste => {
                if let Ok(Some(text)) = meiga_win::clipboard::read_text(window) {
                    editor.paste(&text, now);
                }
                true
            }
            Edit::Done(done) => self.finish(window, done),
        }
    }

    /// Opens the editing of the name of the tab `id`, at `now`, in its tab,
    /// which is shown first, and comes into view, with the text that it
    /// shows, all of it selected (ADR 0031). An editing that may be open ends
    /// first with its name. Returns whether a frame has to show it.
    fn rename(&mut self, window: &Window, id: TabId, now: Instant) -> bool {
        self.commit(window);
        if let Some(switch) = self.select(id) {
            self.show(window, switch, now);
        }
        let Some(index) = self.tabs.index_of(id) else {
            return false;
        };
        self.bar.scroll_to_tab(&self.tabs, index);
        let Some(tab) = self.tabs.get(id) else {
            return false;
        };
        let place = Place {
            area: self.bar.text_area(index, tab),
            cell: self.bar.cell(),
        };
        let settings = Settings::read(window.dpi());
        let mut editor = Editor::new(
            Owner::Tab(id),
            tab.label(),
            place,
            settings,
            self.focused,
            now,
        );
        editor.ignore(self.view.keys_down());
        self.editor = Some(editor);
        self.view.set_editing(true, now);
        self.bar.label_changed(index, false);
        true
    }

    /// Opens the editing of the name of the group `group`, at `now`, in its
    /// label, which comes into view with the widest room for the name, with
    /// the name that it has, all of it selected, with the rules of the name
    /// of a tab (subphase 6.3). An editing that may be open ends first with
    /// its name. Returns whether a frame has to show it.
    fn rename_group(&mut self, window: &Window, group: GroupId, now: Instant) -> bool {
        self.commit(window);
        let Some(name) = self.tabs.group(group).map(|group| group.name().to_owned()) else {
            return false;
        };
        self.bar.set_editing(&self.tabs, Some(group));
        let Some(at) = group_index(&self.tabs, group) else {
            return false;
        };
        self.bar.scroll_to_label(&self.tabs, at);
        let place = Place {
            area: self.bar.label_text_area(at),
            cell: self.bar.cell(),
        };
        let settings = Settings::read(window.dpi());
        let mut editor = Editor::new(
            Owner::Group(group),
            &name,
            place,
            settings,
            self.focused,
            now,
        );
        editor.ignore(self.view.keys_down());
        self.editor = Some(editor);
        self.view.set_editing(true, now);
        true
    }

    /// Ends the editing of the name that may be open with the name in its
    /// field, as Enter: a button went down outside it. The bar has the damage
    /// that a frame draws.
    fn commit(&mut self, window: &Window) {
        if let Some(done) = self.editor.as_ref().map(Editor::commit) {
            self.finish(window, done);
        }
    }

    /// Ends the editing of the name as `done` says: its tab gets its new
    /// name, which the window shows too while it is shown, or shows again
    /// the titles of its program; or its group gets its new name, and its
    /// label the width of it, once the pointer leaves the bar if a button
    /// that went down on it ended the editing. Returns whether a frame has
    /// to draw it.
    fn finish(&mut self, window: &Window, done: Done) -> bool {
        let Some(editor) = self.editor.take() else {
            return false;
        };
        if editor.is_pressed() {
            window.release_mouse();
        }
        self.view.set_editing(false, Instant::now());
        let id = match editor.owner() {
            Owner::Tab(id) => id,
            Owner::Group(group) => {
                if let Done::Renamed(name) = done {
                    // A group that is still there.
                    let _ = self.tabs.rename_group(group, name.unwrap_or_default());
                }
                // Its label gets the width of its name again, unless a
                // button that went down on the bar keeps its room
                // (`TabBar::keep_label`).
                self.bar.set_editing(&self.tabs, None);
                return true;
            }
        };
        let shown = id == self.tabs.active().id();
        let (Some(index), Some(tab)) = (self.tabs.index_of(id), self.tabs.get_mut(id)) else {
            return true;
        };
        if let Done::Renamed(name) = done {
            tab.name = name;
            if shown {
                window.set_title(tab.window_title());
            }
        }
        self.bar.label_changed(index, shown);
        true
    }

    /// The editing of a name ends without it if its tab closed, or its group
    /// went.
    fn forget_closed_editor(&mut self, window: &Window) {
        let gone = self
            .editor
            .as_ref()
            .is_some_and(|editor| match editor.owner() {
                Owner::Tab(id) => self.tabs.index_of(id).is_none(),
                Owner::Group(group) => self.tabs.group(group).is_none(),
            });
        if gone {
            self.finish(window, Done::Unchanged);
        }
    }

    /// The reader thread of the tab `id` woke the window up, which takes at
    /// `now` what it can. Returns whether a frame has to bring the scene up
    /// to date: the screen of the tab that is shown changed, as all the
    /// output does as far as the window knows, a program gave another title,
    /// or its shell another folder, or what says whether something works in
    /// a tab changed, which the frame takes, a hidden tab has a synchronized
    /// update open, which ends at a time that the next update returns, its
    /// program wrote or rang the bell, which its tab tells, and the window
    /// warns of (subphase 8.4), or a program ended, and its tab closed or
    /// tells it.
    ///
    /// The titles, the folders and the work wait for the frame so that the
    /// window takes them at most once per frame interval: until it does, the
    /// reader does not wake it up again for them, however fast its program
    /// changes them.
    pub fn wake(&mut self, window: &Window, id: TabId, now: Instant) -> bool {
        if id == self.tabs.active().id() {
            let woken = self.view.wake(window);
            // A hidden tab may have learned the end, and a bell, before it
            // was shown.
            let tab = self.tabs.get_mut(id);
            let learned = tab.map_or((None, false), |tab| (tab.exit.take(), tab.take_bell()));
            let exit = woken.exit.or(learned.0);
            let flashed = (woken.bell || learned.1) && self.ring(window, woken.bell, now);
            let ended = exit.is_some_and(|exit| self.ended(window, id, exit, now));
            return woken.needs_frame() || ended || flashed;
        }
        // A hidden tab, or none: a tab that closed after its reader woke
        // the window up.
        let (Some(index), Some(tab)) = (self.tabs.index_of(id), self.tabs.get_mut(id)) else {
            return false;
        };
        let marked = tab.learn(now, &mut self.answers);
        let due = tab.awaits_frame();
        let exit = tab.exit.take();
        let rang = tab.take_bell();
        if marked {
            self.bar.label_changed(index, false);
        }
        if rang {
            self.ring(window, false, now);
        }
        let ended = exit.is_some_and(|exit| self.ended(window, id, exit, now));
        ended || due || marked
    }

    /// While a message box was open, the window lost the wake-ups of the
    /// tabs: it takes now what they were for, as [`Tabs::wake`] does, for
    /// all of them.
    pub fn catch_up_wakes(&mut self, window: &Window, now: Instant) -> bool {
        let woken = self.view.wake(window);
        let mut changed = woken.needs_frame();
        let mut shown_exit = woken.exit;
        let (shown_bell, mut hidden_bell) = (woken.bell, false);
        let active = self.tabs.active().id();
        let mut ended = Vec::new();
        for (index, (id, tab)) in self.tabs.contents_mut().enumerate() {
            let exit = if id == active {
                hidden_bell |= tab.take_bell();
                shown_exit.take().or_else(|| tab.exit.take())
            } else {
                if tab.learn(now, &mut self.answers) {
                    self.bar.label_changed(index, false);
                    changed = true;
                }
                changed |= tab.awaits_frame();
                hidden_bell |= tab.take_bell();
                tab.exit.take()
            };
            if let Some(exit) = exit {
                ended.push((id, exit));
            }
        }
        if shown_bell || hidden_bell {
            changed |= self.ring(window, shown_bell, now);
        }
        // Once all the tabs know it: an end may close a tab, and show
        // another one.
        for (id, exit) in ended {
            changed |= self.ended(window, id, exit, now);
        }
        // And the folders that the explorer read meanwhile, and what it found
        // below them.
        changed |= self.explorer.woke();
        changed
    }

    /// The program of the tab `id` ended at `now`, as `end` says, or could
    /// not start. An end that closes the tab, as `close_on_exit` says, closes
    /// it, and the last one the window (ADR 0024 and subphase 8.4).
    /// Otherwise the tab forgets its session, and its terminal, which tells
    /// how the program ended, or why it did not start (ADR 0028), stays: if
    /// the tab is shown, its keys no longer go to a program. Its tab in the
    /// bar tells it, also while it is shown (ADR 0025). Returns whether a
    /// frame has to show it: the tab closed, or its tab tells it.
    fn ended(&mut self, window: &Window, id: TabId, end: End, now: Instant) -> bool {
        if end.closes {
            return self.close(window, id, now);
        }
        let shown = id == self.tabs.active().id();
        let (Some(index), Some(tab)) = (self.tabs.index_of(id), self.tabs.get_mut(id)) else {
            return false;
        };
        // Its session closes without waiting, as when the tab closes. Without
        // an exit code, ConPTY failed and the program may still run: then
        // the session ends it, with the programs that it started, as it does
        // when the tab closes (ADR 0011).
        tab.session = None;
        tab.rest();
        if shown {
            self.view.program_ended();
        }
        self.bar.label_changed(index, false);
        true
    }

    /// Takes the title of the active tab, if its program gave another one,
    /// and the folder of its shell, if it gave another one, for the window
    /// and the bar, which draw them again only if they show something else
    /// (`Tab::relabelled`), also the folder alone, if the tabs show it below
    /// their titles. The frames come here only when something may have changed
    /// it ([`TerminalView::pending`]).
    fn retitle_active(&mut self, window: &Window) {
        let index = self.tabs.active_index();
        let id = self.tabs.active().id();
        let home = self.shells.home();
        if let Some(tab) = self.tabs.get_mut(id) {
            let showed = tab.program_title().is_some();
            let retitled = self.view.take_title(&mut tab.title);
            let refoldered = self
                .view
                .take_folder(tab.folder.as_ref(), tab.distribution.as_ref())
                .is_some_and(|new| tab.set_folder(new, home));
            let relabelled = tab.relabelled(retitled, refoldered, showed);
            if relabelled {
                window.set_title(tab.window_title());
            }
            if relabelled || refoldered && self.bar.shows_folders() {
                self.bar.label_changed(index, relabelled);
            }
        }
    }

    /// Takes the titles that the programs of the hidden tabs gave, and the
    /// folders of their shells, for the bar.
    fn retitle_hidden(&mut self) {
        let active = self.tabs.active_index();
        let Self {
            tabs, bar, shells, ..
        } = self;
        let (home, folders) = (shells.home(), bar.shows_folders());
        for (index, (_, tab)) in tabs.contents_mut().enumerate() {
            if index != active && tab.retitle(home, folders) {
                bar.label_changed(index, false);
            }
        }
    }

    /// Brings the spinners of the tabs up to date at `now` (ADR 0068): each
    /// tab asks whether something works in it if what says it changed, as
    /// `active_due` tells of the one that is shown. Returns when the first
    /// of the spinners that wait to show does.
    fn update_work(&mut self, active_due: bool, now: Instant) -> Option<Instant> {
        let active = self.tabs.active_index();
        let Self {
            tabs, bar, shells, ..
        } = self;
        let spins = shells.spinner();
        let mut next = None;
        for (index, (_, tab)) in tabs.contents_mut().enumerate() {
            let hidden = index != active;
            tab.work_due |= active_due && !hidden;
            let (changed, shows_at) = tab.update_work(hidden, spins, now);
            if changed {
                bar.label_changed(index, false);
            }
            next = earliest(next, shows_at);
        }
        next
    }

    /// A message box of the view, or a question before closing tabs (ADR
    /// 0036), closed. While it was open, the events of the window did not
    /// reach the tabs: no button of the mouse is followed any more.
    pub fn dialog_closed(&mut self, window: &Window) {
        self.bar.capture_lost(&self.tabs);
        self.follow_edge();
        self.explorer.capture_lost();
        self.settings.capture_lost();
        self.view.dialog_closed(window);
    }

    /// Does what a shortcut, a click or the menu asked for the tabs, at
    /// `now`. Returns whether a frame has to show it: the window shows
    /// another tab, the bar changed, the menu opened, or the editing of a
    /// name; and whether a message box asked first whether to close tabs
    /// whose shells run a command (ADR 0036). The settings page closes before
    /// what takes the user to a tab (subphase 10.1).
    pub fn act(&mut self, window: &Window, action: TabAction, now: Instant) -> Response {
        let closed = action.leaves_settings() && self.close_settings(window);
        let mut response = self.do_action(window, action, now);
        response.redraw |= closed;
        response
    }

    /// Does `action`, at `now`, for [`Self::act`].
    fn do_action(&mut self, window: &Window, action: TabAction, now: Instant) -> Response {
        let active = self.tabs.active().id();
        let switch = match action {
            TabAction::New => self.open(window, self.shells.default_launch()),
            TabAction::OpenProfile(index) => match self.shells.launch(index) {
                Some(launch) => self.open(window, launch),
                None => None,
            },
            TabAction::OpenFavorite(index) => self.open_favorite(window, index),
            TabAction::Profile(index) => {
                // The profile at that place of the menu, as it would show
                // them now.
                self.shells.refresh();
                match self.shells.launch(index) {
                    Some(launch) => self.open(window, launch),
                    None => None,
                }
            }
            TabAction::ProfileMenu { keyboard } => {
                return redraw(self.open_profile_menu(window, keyboard));
            }
            TabAction::Duplicate(id) => self.duplicate(window, id),
            TabAction::DuplicateActive => self.duplicate(window, active),
            TabAction::Next => self.tabs.activate_next(),
            TabAction::Previous => self.tabs.activate_previous(),
            TabAction::Nth(index) => {
                let id = self.tabs.tabs_in_bar().nth(index).map(model::Tab::id);
                id.and_then(|id| self.select(id))
            }
            TabAction::Last => {
                let id = self.tabs.tabs_in_bar().last().map(model::Tab::id);
                id.and_then(|id| self.select(id))
            }
            TabAction::Activate(id) => self.select(id),
            TabAction::Move(id, to, group) => {
                // The bar shows it there already: if the tabs cannot move
                // it, the bar takes their row again.
                if self.tabs.move_tab_into(id, to, group).is_ok() {
                    self.bar.tab_moved(&self.tabs);
                } else {
                    self.bar.tabs_changed(&self.tabs);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::MoveGroup(group, to) => {
                // The bar shows the group where the pointer dropped it: once
                // the tabs move it there, or if they cannot, the bar takes
                // their row again.
                if self.tabs.move_group(group, to).is_ok() {
                    self.bar.tab_moved(&self.tabs);
                } else {
                    self.bar.tabs_changed(&self.tabs);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::ToggleGroup(group) => {
                let changed = match self.tabs.group(group).map(Group::is_collapsed) {
                    Some(true) => self.tabs.expand_group(group).is_ok(),
                    Some(false) => self.tabs.collapse_group(group).is_ok(),
                    None => false,
                };
                if changed {
                    self.bar.groups_changed(&self.tabs);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::ExpandGroup(group) => {
                if self.tabs.expand_group(group).is_ok() {
                    self.bar.groups_changed(&self.tabs);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::NewGroup(id) => {
                let Ok(group) = self.tabs.new_group(id) else {
                    return Response::default();
                };
                self.regrouped(window);
                return redraw(self.rename_group(window, group, now) || self.bar.has_damage());
            }
            TabAction::AddToGroup(id, group) => {
                if self.tabs.add_to_group(id, group).is_ok() {
                    self.regrouped(window);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::RemoveFromGroup(id) => {
                if self.tabs.remove_from_group(id).is_ok() {
                    self.regrouped(window);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::GroupMenu(group, at) => {
                return redraw(self.open_group_menu(window, group, Some(at)));
            }
            TabAction::ActiveGroupMenu => {
                let group = keyboard_group(&self.tabs);
                return redraw(
                    group.is_some_and(|group| self.open_group_menu(window, group, None)),
                );
            }
            TabAction::NeighbourGroupMenu(group, neighbour) => {
                let other = neighbour_group(&self.tabs, group, neighbour);
                return redraw(
                    other.is_some_and(|other| self.open_group_menu(window, other, None)),
                );
            }
            TabAction::RenameGroup(group) => return redraw(self.rename_group(window, group, now)),
            TabAction::RecolorGroup(group, color) => {
                // Also with the same colour: the bar draws it again.
                if self.tabs.recolor_group(group, color).is_ok() {
                    self.bar.groups_changed(&self.tabs);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::NewTabInGroup(group) => self.open_in_group(window, group),
            TabAction::Ungroup(group) => {
                if self.tabs.ungroup(group).is_ok() {
                    self.regrouped(window);
                }
                return redraw(self.bar.has_damage());
            }
            TabAction::CloseGroup(group) => return self.close_group_asking(window, group, now),
            TabAction::Close => return self.close_asking(window, active, now),
            TabAction::CloseTab(id) => return self.close_asking(window, id, now),
            TabAction::CloseOthers(id) => {
                return self.close_several(window, now, Several::Others(id));
            }
            TabAction::CloseAllButActive => {
                return self.close_several(window, now, Several::Others(active));
            }
            TabAction::CloseToTheRight(id) => {
                return self.close_several(window, now, Several::ToTheRight(id));
            }
            TabAction::CloseRightOfActive => {
                return self.close_several(window, now, Several::ToTheRight(active));
            }
            TabAction::Menu(id, at) => return redraw(self.open_menu(window, id, Some(at))),
            TabAction::ActiveMenu => return redraw(self.open_menu(window, active, None)),
            TabAction::Rename(id) => return redraw(self.rename(window, id, now)),
            TabAction::RenameActive => return redraw(self.rename(window, active, now)),
            TabAction::Restart(id) => return redraw(self.restart(window, id, now)),
            TabAction::RestartActive => return redraw(self.restart(window, active, now)),
            TabAction::Explorer => return redraw(self.toggle_explorer(window, now)),
            TabAction::SwitchMode => {
                let other = self.other_mode();
                return self.answer_settings(window, Some(other));
            }
            TabAction::Settings => return redraw(self.toggle_settings(window)),
            TabAction::OpenConfig => {
                return Response {
                    dialog: self.open_config(window),
                    ..Response::default()
                };
            }
            // Windows does them: the window gets the events of the change
            // afterwards. The press drew the button.
            TabAction::Minimize => {
                window.minimize();
                return redraw(self.bar.has_damage());
            }
            TabAction::ToggleMaximize => {
                window.toggle_maximize();
                return redraw(self.bar.has_damage());
            }
            TabAction::ColumnWidth(width) => {
                let dialog = self.change_config(window, &[with_width(width)]);
                // If the file did not take it, the width that it had.
                self.place_tabs();
                return Response {
                    redraw: self.bar.has_damage(),
                    dialog,
                    ..Response::default()
                };
            }
            // The window asks first, if it has to (`close_requested`).
            TabAction::CloseWindow => {
                window.close();
                return redraw(self.bar.has_damage());
            }
        };
        redraw(match switch {
            Some(switch) => {
                self.show(window, switch, now);
                true
            }
            None => self.bar.has_damage(),
        })
    }

    /// Activates the tab `id`, which a shortcut or a click on it chose.
    /// Returns the change of the active tab. If it is the tab that is shown
    /// already, the wheel or the buttons that scroll the strip may have left
    /// it out of view, even in part: then the strip scrolls at once so that
    /// it is all in view, as when another tab is shown, and the whole bar is
    /// drawn again (ADR 0025, decision 5). While the tabs keep their width,
    /// once the mouse closed some, it waits until the pointer leaves the bar.
    fn select(&mut self, id: TabId) -> Option<Switch> {
        let switch = self.tabs.activate(id).ok()?;
        if switch.is_none() {
            self.bar.shown();
            self.bar.settle(&self.tabs);
        }
        switch
    }

    /// Opens a tab at the end, which runs what `launch` says, and activates
    /// it. Returns the change of the active tab.
    fn open(&mut self, window: &Window, launch: Launch) -> Option<Switch> {
        let id = self.open_tab(window, launch, None, None)?;
        self.bar.tabs_changed(&self.tabs);
        // It cannot fail: the tab was just opened.
        self.tabs.activate(id).ok().flatten()
    }

    /// Opens a tab with the program of the tab `id`, right after it and in
    /// its group, and activates it, as "Duplicate tab" in Chrome and in
    /// Windows Terminal, with its name, if it has one (ADR 0031), in the
    /// folder of its shell, if its program can start there (ADR 0036).
    /// Returns the change of the active tab.
    fn duplicate(&mut self, window: &Window, id: TabId) -> Option<Switch> {
        self.refolder(window, id);
        let tab = self.tabs.get(id)?;
        let here = tab.launch_here(self.shells.system());
        let folder = here.as_ref().and_then(|_| tab.folder.clone());
        let (launch, name, linux_home, distribution) = (
            tab.launch.clone(),
            tab.name.clone(),
            tab.linux_home.clone(),
            tab.distribution.clone(),
        );
        let copy = self.open_tab(window, launch, here.as_ref(), Some(id))?;
        if let Some(tab) = self.tabs.get_mut(copy) {
            tab.name = name;
            tab.linux_home = linux_home;
            // Its label shows the name of the folder until its program gives
            // a title, as in the tab that it copies.
            if let Some(folder) = folder {
                let new = NewFolder {
                    folder,
                    first_path: None,
                    distribution,
                };
                tab.set_folder(new, self.shells.home());
            }
        }
        self.bar.tabs_changed(&self.tabs);
        self.tabs.activate(copy).ok().flatten()
    }

    /// Takes now the folder of the shell of the tab `id`, if it gave another
    /// one, as the next frame would, for its copy or the restart of its
    /// program, which start there (ADR 0036): the keys may come before the
    /// frame. Its tab, and the title of the window if it is shown, follow.
    fn refolder(&mut self, window: &Window, id: TabId) {
        let shown = id == self.tabs.active().id();
        let home = self.shells.home();
        let (Some(index), Some(tab)) = (self.tabs.index_of(id), self.tabs.get_mut(id)) else {
            return;
        };
        if tab.take_folder_now(home, !shown) {
            let titled = shown && tab.name.is_none();
            if titled {
                window.set_title(tab.window_title());
            }
            self.bar.label_changed(index, titled);
        }
    }

    /// What the terminal of a tab that starts now gets: the grid that fills
    /// the window of `view`, its cells, the colours of the theme of
    /// `shells`, which ends close it, and how many lines of history it keeps.
    fn new_terminal<'a>(view: &TerminalView, shells: &'a Shells) -> NewTerminal<'a> {
        NewTerminal {
            grid: view.window_grid(),
            cell: view.cell(),
            palette: &shells.theme().palette,
            close_on_exit: shells.close_on_exit(),
            history_size: shells.history_size(),
        }
    }

    /// Opens a tab whose session runs what `launch` says, or what `here`
    /// says, if it is `launch` in another folder, with the grid that fills
    /// the window: at the end or, with `after`, right after that tab and in
    /// its group (ADR 0044). Returns its identifier, or `None` if the window
    /// has no tab `after`.
    fn open_tab(
        &mut self,
        window: &Window,
        launch: Launch,
        here: Option<&Launch>,
        after: Option<TabId>,
    ) -> Option<TabId> {
        let terminal = Self::new_terminal(&self.view, &self.shells);
        let waker = window.waker();
        let environment = self.shells.environment();
        let start =
            |id| Ok::<_, Infallible>(Tab::start(launch, here, environment, terminal, &waker, id));
        let Ok(id) = match after {
            Some(after) => self.tabs.try_open_after_with(after, start).ok()?,
            None => self.tabs.try_open_with(start),
        };
        Some(id)
    }

    /// Starts again, at `now`, the program of the tab `id`, if it ended
    /// without closing its tab or could not start, with the grid that fills
    /// the window (ADR 0024), in the last folder of its shell, if it can (ADR
    /// 0036); not a tab that waits to start, which starts when it is shown
    /// (ADR 0050). Returns whether a frame has to show it: the bar, which
    /// shows the name of its folder, or of its `launch`, again, and the tab,
    /// if it is shown.
    fn restart(&mut self, window: &Window, id: TabId, now: Instant) -> bool {
        let shown = id == self.tabs.active().id();
        let Some(index) = self.tabs.index_of(id) else {
            return false;
        };
        // Only a program that started, and does not run, starts again.
        if !self.tabs.get(id).is_some_and(Tab::stopped) {
            return false;
        }
        // Before its terminal forgets the folder of its last shell.
        self.refolder(window, id);
        let grid = self.view.window_grid();
        let cell = self.view.cell();
        let waker = window.waker();
        let environment = self.shells.environment();
        let home = self.shells.home();
        let system = self.shells.system();
        let Some(tab) = self.tabs.get_mut(id) else {
            return false;
        };
        let here = tab.launch_here(system);
        tab.restart(here.as_ref(), environment, grid, cell, &waker, id);
        if shown {
            // As if the tab were shown now: the view copies its whole new
            // screen, and its keys go to the new program. It has a terminal:
            // it started.
            if let Some(terminal) = tab.terminal()
                && let Some(new) = self.view.show(
                    window,
                    terminal,
                    now,
                    &mut tab.title,
                    tab.folder.as_ref(),
                    tab.distribution.as_ref(),
                )
            {
                tab.set_folder(new, home);
            }
            window.set_title(tab.window_title());
        } else {
            tab.set_priority(Priority::BelowNormal);
        }
        self.bar.label_changed(index, shown);
        true
    }

    /// Closes the tab `id` and its session, at `now`, and its menu, if it is
    /// open, without asking. The last tab closes the window instead, which
    /// does not ask either. Returns whether a frame has to show it: the bar
    /// without the tab, another tab if it was the active one, and what its
    /// menu covered. If the mouse closed it, the others keep their width
    /// while the pointer stays on the bar (ADR 0025).
    fn close(&mut self, window: &Window, id: TabId, now: Instant) -> bool {
        let index = self.tabs.index_of(id);
        match self.tabs.close(id) {
            Ok(Close::Removed { content, activated }) => {
                // The menu of the tab closes with it, and the menu of its group
                // if the group went: its items would be for a tab or a group
                // that is not there any more. While a menu is open, the keys
                // and the mouse are for it, so only the end of its program
                // closes a tab meanwhile.
                self.forget_closed_menu(window);
                // And the editing of its name, without it, and the panel of
                // the explorer that opened in its folder.
                self.forget_closed_editor(window);
                self.forget_closed_explorer(window);
                if let Some(to) = activated {
                    self.show(window, Switch { from: id, to }, now);
                }
                // Its session closes without waiting. Its reader thread may
                // still wake the window up with the identifier of the tab,
                // which no tab has any more.
                drop(content);
                // It was there: the model has just closed it.
                if let Some(index) = index {
                    self.bar.tab_closed(&self.tabs, index);
                }
                true
            }
            Ok(Close::LastTab) => {
                // The user said so already, or its program ended.
                self.closing = true;
                window.close();
                false
            }
            // A tab that already closed.
            Err(_) => false,
        }
    }

    /// The user asked to close the tab `id`, at `now`: if its shell runs a
    /// command, a message box asks first whether to close it (ADR 0036).
    /// Returns whether a frame has to show it, as [`Tabs::close`], and
    /// whether the box was shown.
    fn close_asking(&mut self, window: &Window, id: TabId, now: Instant) -> Response {
        let (close, dialog) = self.ask_to_close(window, &[id], true);
        let closed = close && self.close(window, id, now);
        Response {
            redraw: closed || dialog,
            dialog,
            ..Response::default()
        }
    }

    /// The user asked to close the tabs that `several` says, at `now`: if
    /// the shells of some of them run a command, a message box asks first
    /// whether to close them (ADR 0036). Returns whether a frame has to show
    /// it: the bar without them, and another tab if the active one was one
    /// of them; and whether the box was shown.
    fn close_several(&mut self, window: &Window, now: Instant, several: Several) -> Response {
        let ids = several.ids(&self.tabs);
        if ids.is_empty() {
            return Response::default();
        }
        let (close, dialog) = self.ask_to_close(window, &ids, false);
        let closed = close && self.remove_several(window, now, several);
        Response {
            redraw: closed || dialog,
            dialog,
            ..Response::default()
        }
    }

    /// Whether to close the tabs `ids`, a tab alone if `single`: if the
    /// shells of some of them run a command (ADR 0036), a message box asks
    /// the user, in front of the window, with Cancel chosen. The menu closes
    /// first, and the bar loses the pointer, which goes to the box. Returns
    /// whether they close, and whether the box was shown.
    fn ask_to_close(&mut self, window: &Window, ids: &[TabId], single: bool) -> (bool, bool) {
        let active = self.tabs.active().id();
        let running = ids
            .iter()
            .filter(|&&id| {
                self.tabs
                    .get(id)
                    .is_some_and(|tab| tab.runs_command(id != active))
            })
            .count();
        let Some(question) = close_question(running, single) else {
            return (true, false);
        };
        self.close_menu(window);
        self.leave_bar(window);
        (window.confirm(TITLE, &question), true)
    }

    /// The window is asked to close (ADR 0036): by the user, with its
    /// button, Alt+F4 or the taskbar, or by the tabs, once the user said so
    /// or the program of the last tab ended, which do not ask again.
    /// Otherwise, if the shells of some tabs run a command, a message box
    /// asks the user first. Returns whether the window closes, and whether
    /// the box was shown.
    pub fn close_requested(&mut self, window: &Window) -> (bool, bool) {
        if self.closing {
            return (true, false);
        }
        let ids: Vec<TabId> = self.tabs.tabs().iter().map(|tab| tab.id()).collect();
        self.ask_to_close(window, &ids, ids.len() == 1)
    }

    /// Closes the tabs that `several` says, and their sessions, at `now`,
    /// without asking. Returns whether a frame has to show it: the bar
    /// without them, and another tab if the active one was one of them.
    fn remove_several(&mut self, window: &Window, now: Instant, several: Several) -> bool {
        let from = self.tabs.active().id();
        let closed = match several {
            Several::Others(keep) => self.tabs.close_others(keep),
            Several::ToTheRight(id) => self.tabs.close_to_the_right(id),
        };
        // A tab that already closed.
        let Ok(Closed {
            contents,
            activated,
        }) = closed
        else {
            return false;
        };
        if contents.is_empty() {
            return false;
        }
        if let Some(to) = activated {
            self.show(window, Switch { from, to }, now);
        }
        // Their sessions close without waiting, as in `close`.
        drop(contents);
        self.forget_closed_editor(window);
        self.forget_closed_explorer(window);
        self.bar.tabs_changed(&self.tabs);
        true
    }

    /// Opens the menu of the tab `id`, with its top-left corner `at` that
    /// point of the window, where the right button went up, or otherwise
    /// below its tab, which the bar scrolls into view, with its first item
    /// highlighted: the keyboard opens it. Returns whether a frame has to
    /// show it.
    fn open_menu(&mut self, window: &Window, id: TabId, at: Option<Point>) -> bool {
        let Some(index) = self.tabs.index_of(id) else {
            return false;
        };
        // Before the anchor: the tabs may move.
        self.leave_bar(window);
        let anchor = match at {
            Some(at) => Anchor::At(at),
            None => {
                self.bar.scroll_to_tab(&self.tabs, index);
                Anchor::Below(self.bar.tab(index))
            }
        };
        let count = self.tabs.tab_count();
        let ended = self.tabs.get(id).is_some_and(Tab::stopped);
        let group = self.tabs.tabs()[index].group();
        // The other groups, in the order of the bar, each with its colour.
        let ui = self.shells.theme().ui;
        let others: Vec<_> = self
            .tabs
            .groups()
            .iter()
            .filter(|other| Some(other.id()) != group)
            .map(|other| {
                let action = TabAction::AddToGroup(id, other.id());
                Entry::item(group_title(&self.tabs, other), action, true)
                    .swatch(ui.group(other.color()))
            })
            .collect();
        let any = !others.is_empty();
        let after = if self.bar.column_width() > 0 {
            language::pick("Close tabs below", "Pechar as tabs de abaixo")
        } else {
            language::pick("Close tabs to the right", "Pechar as tabs da dereita")
        };
        // The chords of the shortcuts that do the same to the active tab,
        // as Chrome shows them in the menu of any tab.
        let shortcuts = self.view.shortcuts();
        let chord = |action| shortcuts.chord_of(action);
        let entries = vec![
            Entry::item(
                language::pick("Rename tab", "Renomear a tab"),
                TabAction::Rename(id),
                true,
            )
            .shortcut(chord(Action::RenameTab)),
            Entry::item(
                language::pick("Duplicate tab", "Duplicar a tab"),
                TabAction::Duplicate(id),
                true,
            )
            .shortcut(chord(Action::DuplicateTab)),
            Entry::item(
                language::pick("Restart tab", "Reiniciar a tab"),
                TabAction::Restart(id),
                ended,
            ),
            Entry::Separator,
            Entry::item(
                language::pick("Add tab to new group", "Engadir a tab a un grupo novo"),
                TabAction::NewGroup(id),
                true,
            ),
            Entry::submenu(
                language::pick("Add tab to group", "Engadir a tab a un grupo"),
                others,
                any,
            ),
            Entry::item(
                language::pick("Remove from group", "Quitar do grupo"),
                TabAction::RemoveFromGroup(id),
                group.is_some(),
            ),
            Entry::Separator,
            Entry::item(
                language::pick("Close tab", "Pechar a tab"),
                TabAction::CloseTab(id),
                true,
            )
            .shortcut(chord(Action::CloseTab)),
            Entry::item(
                language::pick("Close other tabs", "Pechar as outras tabs"),
                TabAction::CloseOthers(id),
                count > 1,
            )
            .shortcut(chord(Action::CloseOtherTabs)),
            Entry::item(after, TabAction::CloseToTheRight(id), index + 1 < count)
                .shortcut(chord(Action::CloseTabsToTheRight)),
        ];
        self.menu_tab = Some(id);
        self.menu_group = None;
        self.show_menu(window, Menu::new(entries), anchor, at.is_none())
    }

    /// Opens the menu of the group `group`, with its top-left corner `at`
    /// that point of the window, where the right button went up, or
    /// otherwise below its label, which the bar scrolls into view, with its
    /// first item highlighted: the keyboard opens it. With other groups, ←
    /// and → open their menus, as a menu bar (ADR 0046). Returns whether a
    /// frame has to show it.
    fn open_group_menu(&mut self, window: &Window, group: GroupId, at: Option<Point>) -> bool {
        let Some(index) = group_index(&self.tabs, group) else {
            return false;
        };
        // Before the anchor: the labels may move.
        self.leave_bar(window);
        let anchor = match at {
            Some(at) => Anchor::At(at),
            None => {
                self.bar.scroll_to_label(&self.tabs, index);
                Anchor::Below(self.bar.label_column(index))
            }
        };
        let Some(model) = self.tabs.group(group) else {
            return false;
        };
        let colours = colour_entries(group, model.color(), &self.shells.theme().ui);
        let toggle = if model.is_collapsed() {
            language::pick("Expand group", "Despregar o grupo")
        } else {
            language::pick("Collapse group", "Pregar o grupo")
        };
        let entries = vec![
            Entry::item(
                language::pick("Rename group", "Renomear o grupo"),
                TabAction::RenameGroup(group),
                true,
            ),
            Entry::submenu(language::pick("Colour", "Cor"), colours, true),
            Entry::Separator,
            Entry::item(
                language::pick("New tab in group", "Nova tab no grupo"),
                TabAction::NewTabInGroup(group),
                true,
            ),
            Entry::item(toggle, TabAction::ToggleGroup(group), true),
            Entry::Separator,
            Entry::item(
                language::pick("Ungroup", "Desagrupar"),
                TabAction::Ungroup(group),
                true,
            ),
            Entry::item(
                language::pick("Close group", "Pechar o grupo"),
                TabAction::CloseGroup(group),
                true,
            ),
        ];
        let mut menu = Menu::new(entries);
        if self.tabs.groups().len() > 1 {
            menu = menu.with_neighbours(
                TabAction::NeighbourGroupMenu(group, Neighbour::Previous),
                TabAction::NeighbourGroupMenu(group, Neighbour::Next),
            );
        }
        self.menu_tab = None;
        self.menu_group = Some(group);
        self.show_menu(window, menu, anchor, at.is_none())
    }

    /// The groups of the tabs changed, or the tabs in them: the bar takes
    /// them, and the editing of a name ends if its group went.
    fn regrouped(&mut self, window: &Window) {
        self.forget_closed_editor(window);
        self.bar.groups_changed(&self.tabs);
    }

    /// The menu that may be open closes if it is the menu of a tab that
    /// closed, or of a group that went.
    fn forget_closed_menu(&mut self, window: &Window) {
        let tab = self
            .menu_tab
            .is_some_and(|id| self.tabs.index_of(id).is_none());
        let group = self
            .menu_group
            .is_some_and(|group| self.tabs.group(group).is_none());
        if tab || group {
            self.close_menu(window);
        }
    }

    /// Opens a tab with the default profile right after the last tab of the
    /// group `group`, in it, which expands if it is collapsed, as "New tab in
    /// group" in Chrome, and activates it. Returns the change of the active
    /// tab.
    fn open_in_group(&mut self, window: &Window, group: GroupId) -> Option<Switch> {
        let last = self.tabs.group_range(group)?.end.checked_sub(1)?;
        let after = self.tabs.tabs()[last].id();
        let id = self.open_tab(window, self.shells.default_launch(), None, Some(after))?;
        self.bar.tabs_changed(&self.tabs);
        // It cannot fail: the tab was just opened.
        self.tabs.activate(id).ok().flatten()
    }

    /// The user asked to close the group `group`, and its tabs, at `now`: a
    /// message box asks first, with Cancel chosen, and says if the shells of
    /// some of them run a command (ADR 0046). If the group has all the tabs,
    /// a tab with the default profile opens first, at the end, and is
    /// shown, as in Chrome. Returns whether a frame has to show it, and that
    /// the box was shown.
    fn close_group_asking(&mut self, window: &Window, group: GroupId, now: Instant) -> Response {
        let (Some(range), Some(name)) = (
            self.tabs.group_range(group),
            self.tabs.group(group).map(|group| group.name().to_owned()),
        ) else {
            return Response::default();
        };
        let active = self.tabs.active().id();
        let running = self.tabs.tabs()[range.clone()]
            .iter()
            .filter(|tab| tab.content().runs_command(tab.id() != active))
            .count();
        let question = group_close_question(&name, range.len(), running);
        self.close_menu(window);
        self.leave_bar(window);
        if window.confirm(TITLE, &question) {
            self.close_group(window, group, now);
        }
        Response {
            redraw: true,
            dialog: true,
            ..Response::default()
        }
    }

    /// Closes the group `group`, its tabs and their sessions, at `now`,
    /// without asking; if the group has all the tabs, a tab with the
    /// default profile opens first, at the end, and is shown. Returns whether
    /// it closed.
    fn close_group(&mut self, window: &Window, group: GroupId, now: Instant) -> bool {
        let all = self
            .tabs
            .group_range(group)
            .is_some_and(|range| range.len() == self.tabs.tab_count());
        if all && let Some(switch) = self.open(window, self.shells.default_launch()) {
            self.show(window, switch, now);
        }
        let from = self.tabs.active().id();
        let Ok(GroupClose::Removed(Closed {
            contents,
            activated,
        })) = self.tabs.close_group(group)
        else {
            return false;
        };
        if let Some(to) = activated {
            self.show(window, Switch { from, to }, now);
        }
        // Their sessions close without waiting, as in `close`.
        drop(contents);
        self.forget_closed_editor(window);
        self.forget_closed_explorer(window);
        self.forget_closed_menu(window);
        self.bar.tabs_changed(&self.tabs);
        true
    }

    /// Opens the menu of the profiles below the buttons that open a tab,
    /// with the shells that are installed now, the default profile in bold,
    /// and the chords of the shortcuts that open them; after them, the
    /// favourite folders, if there are any (subphase 11.1); and, at the end,
    /// "Open config.toml" (subphase 8.4). Its first item is highlighted if
    /// the keyboard opens it. Returns whether a frame has to show it.
    fn open_profile_menu(&mut self, window: &Window, keyboard: bool) -> bool {
        self.shells.refresh();
        let profiles = self.shells.profiles();
        let shortcuts = self.view.shortcuts();
        let mut entries: Vec<_> = profiles
            .list()
            .iter()
            .enumerate()
            .map(|(index, profile)| {
                let chord = u16::try_from(index)
                    .ok()
                    .and_then(|index| shortcuts.chord_of(Action::Profile(index)));
                let item = Entry::item(profile.name.clone(), TabAction::OpenProfile(index), true)
                    .shortcut(chord);
                if index == profiles.default_index() {
                    item.bold()
                } else {
                    item
                }
            })
            .collect();
        entries.extend(favorite_entries(&self.shells.favorites()));
        entries.push(Entry::Separator);
        entries.push(
            Entry::item(
                language::pick("Open config.toml", "Abrir config.toml"),
                TabAction::OpenConfig,
                true,
            )
            .shortcut(shortcuts.chord_of(Action::OpenConfig)),
        );
        // Before the anchor: the buttons may move.
        self.leave_bar(window);
        let anchor = Anchor::Below(self.bar.buttons());
        self.menu_tab = None;
        self.menu_group = None;
        self.show_menu(window, Menu::new(entries), anchor, keyboard)
    }

    /// The mouse is for a menu from now on: a button that is down on the
    /// bar is let go of, and the bar loses the pointer, so the tabs that
    /// kept their width get it again.
    fn leave_bar(&mut self, window: &Window) {
        if self.bar.is_pressed() {
            self.bar.capture_lost(&self.tabs);
            self.follow_edge();
            window.release_mouse();
        }
        self.bar.left(&self.tabs);
    }

    /// Opens `menu` where `anchor` says, instead of the one that may be
    /// open, with its first item highlighted if the keyboard opens it. From
    /// now on, the mouse is for the menu: the bar has let it go
    /// ([`Tabs::leave_bar`]), and a button that is down on the terminal is
    /// let go of, and the terminal loses the pointer. Returns whether a
    /// frame has to show it.
    fn show_menu(
        &mut self,
        window: &Window,
        menu: Menu<TabAction>,
        anchor: Anchor,
        keyboard: bool,
    ) -> bool {
        self.view.forget_mouse(window);
        window.set_pointer(Pointer::Arrow);
        let cell = self.bar.font_mut().cell();
        let bounds = Rect::from_size(self.client);
        self.menu
            .open(menu, self.view.dpi(), cell, anchor, bounds, keyboard);
        true
    }

    /// Shows the tab `switch.to`, at `now`, instead of `switch.from`, which
    /// may have closed. Its title, or the name of the folder of its shell,
    /// goes to the window, and the bar brings it into view. A tab that waits
    /// to start, as the ones of a restored session, starts now (ADR 0050),
    /// in its folder, if its program can start there.
    fn show(&mut self, window: &Window, switch: Switch, now: Instant) {
        let terminal = Self::new_terminal(&self.view, &self.shells);
        let environment = self.shells.environment();
        let system = self.shells.system();
        // It cannot fail: the model has just activated the tab.
        let Some(to) = self.tabs.get_mut(switch.to) else {
            return;
        };
        if to.waits() {
            let here = to.launch_here(system);
            to.begin(
                here.as_ref(),
                environment,
                terminal,
                &window.waker(),
                switch.to,
            );
        }
        // Its reader gets the normal priority back before the view locks its
        // terminal: if the reader held the lock, the window would wait for a
        // thread that the busy processor would leave for later.
        to.set_priority(Priority::Normal);
        // The view ends now the synchronized update that its program may
        // have open, and from now on the ones that follow, and takes its
        // title and the folder of its shell, which it copies now. What its
        // program wrote, and the bell, are seen now.
        to.sync_due = None;
        to.title_due = false;
        to.folder_due = false;
        to.activity = false;
        to.bell = false;
        // It has one: it started.
        let Some(terminal) = to.terminal() else {
            return;
        };
        if let Some(new) = self.view.show(
            window,
            terminal,
            now,
            &mut to.title,
            to.folder.as_ref(),
            to.distribution.as_ref(),
        ) {
            to.set_folder(new, self.shells.home());
        }
        window.set_title(to.window_title());
        self.bar.shown();
        // A bell that its program rang in the synchronized update that the
        // view ended warns now (subphase 8.4).
        if self.view.take_bell(now) {
            self.ring(window, true, now);
        }
        if let Some(from) = self.tabs.get_mut(switch.from) {
            // The view no longer ends the synchronized update that its
            // program may have open, and its reader gets the lower priority.
            // The frame draws the whole bar. A bell that the window did not
            // take yet warns now.
            from.hide(now, &mut self.answers);
            if from.take_bell() {
                self.ring(window, false, now);
            }
        }
    }

    /// Ends the synchronized updates of the hidden tabs whose time is up at
    /// `now`, in `window`: a bell that their programs rang in them warns now
    /// (subphase 8.4). Returns when the next one ends.
    fn end_hidden_syncs(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        let active = self.tabs.active_index();
        let mut rang = false;
        let Self {
            tabs, bar, answers, ..
        } = self;
        let due = tabs
            .contents_mut()
            .enumerate()
            .filter(|&(index, _)| index != active)
            .filter_map(|(index, (_, tab))| {
                // What it wrote meanwhile shows now: its tab tells it.
                if tab.sync_due.is_some_and(|due| due <= now) && tab.learn(now, answers) {
                    bar.label_changed(index, false);
                }
                rang |= tab.take_bell();
                tab.sync_due
            })
            .min();
        if rang {
            self.ring(window, false, now);
        }
        due
    }

    /// A mouse event of the window, for the menu while it is open, or the
    /// panel of the explorer, and otherwise for the bar, or for the terminal
    /// or the settings page over it.
    pub fn mouse(&mut self, window: &Window, event: &Event) -> Response {
        if self.menu.is_open() {
            return self.menu_mouse(window, event);
        }
        if self.explorer.is_open() {
            return self.explorer_mouse(window, event);
        }
        if let Some(response) = self.edit_mouse(window, event) {
            return response;
        }
        if self.settings.is_open() {
            return self.settings_mouse(window, event);
        }
        let at = match *event {
            Event::MouseDown { at, .. }
            | Event::MouseUp { at, .. }
            | Event::MouseMoved { at, .. }
            | Event::Wheel { at, .. } => at,
            // For both: the pointer left the window, or another window
            // took the mouse.
            Event::MouseLeft | Event::CaptureLost => {
                if *event == Event::CaptureLost {
                    self.bar.capture_lost(&self.tabs);
                    self.follow_edge();
                } else {
                    self.bar.left(&self.tabs);
                }
                let mut response = self.view.mouse(window, event);
                response.redraw |= self.bar.has_damage() | self.follow_link(Some(event));
                return response;
            }
            _ => return Response::default(),
        };
        // Also above the window, while a button is down somewhere else.
        let on_bar = at.y < self.area.top || self.bar.contains(at);
        if self.bar.is_pressed() || on_bar && !self.view.holds_mouse() {
            let mut response = self.bar_mouse(window, event, at);
            response.redraw |= self.follow_link(Some(event));
            return response;
        }
        self.bar.left(&self.tabs);
        if let Event::MouseDown { .. } = event {
            self.bar.forget_clicks();
        }
        let mut response = self.view.mouse(window, &within(event, self.area));
        response.redraw |= self.bar.has_damage() | self.follow_link(Some(event));
        response
    }

    /// The tooltip of the link that the pointer is on follows it, after the
    /// view took `event`, if there is one, or at a frame: the pointer may be
    /// on another link, or on none, also because the output or the view
    /// changed under it; on the same one, it moved, or a button went down,
    /// which hides the tip. Returns whether a frame has to come.
    fn follow_link(&mut self, event: Option<&Event>) -> bool {
        let origin = Point::new(self.area.left, self.area.top);
        let link = self
            .view
            .hovered_link()
            .map(|(cell, uri)| (cell.offset(origin), uri));
        self.link_tip.hover(link);
        match event {
            Some(Event::MouseMoved { .. }) => self.link_tip.moved(),
            Some(Event::MouseDown { .. }) => self.link_tip.dismiss(),
            _ => {}
        }
        self.link_tip.wants_frame()
    }

    /// A button of the mouse went down on the frame of the window, where
    /// Windows drags it, resizes it or maximizes it, or it opens its menu:
    /// as any button that goes down outside them, it closes the menu that
    /// may be open (ADR 0021), and ends the editing of a name that may be
    /// open with the name (ADR 0031), first; and the settings page closes the
    /// list of a setting, and stops waiting for the keys of a shortcut.
    /// Returns whether a frame has to draw it.
    pub fn frame_mouse_down(&mut self, window: &Window) -> bool {
        self.bar.forget_clicks();
        let closed = self.close_menu(window);
        self.commit(window);
        self.settings.blur();
        closed || self.bar.has_damage() || self.settings.has_damage()
    }

    /// A mouse event while a name is edited (ADR 0031): in its field, and
    /// while the left button that went down in it is down, it is for the
    /// field, whose pointer is the bar of text, unless the bar or the
    /// terminal already holds the mouse with another button: then it is
    /// theirs. The wheel on the bar does nothing; and a button that goes
    /// down elsewhere ends the editing with the name, and then does what it
    /// does: on the bar, on what was under the pointer, since the label of a
    /// group keeps the room of the field until the pointer leaves the bar
    /// (ADR 0046). Returns `None` for the events that go on to the bar or to
    /// the terminal.
    fn edit_mouse(&mut self, window: &Window, event: &Event) -> Option<Response> {
        let now = Instant::now();
        let held = self.bar.is_pressed() || self.view.holds_mouse();
        let editor = self.editor.as_mut()?;
        match *event {
            Event::MouseDown { at, .. } if editor.contains(at) && held => None,
            Event::MouseDown {
                button,
                at,
                modifiers,
            } if editor.contains(at) => {
                self.bar.forget_clicks();
                // Only the left button does something in the field.
                let pressed = editor.down(button, at, modifiers, now);
                if pressed {
                    window.capture_mouse();
                }
                window.set_pointer(Pointer::Text);
                Some(Response {
                    redraw: pressed,
                    ..Response::default()
                })
            }
            Event::MouseDown { at, .. } => {
                if self.bar.contains(at) {
                    self.bar.keep_label(&self.tabs);
                }
                self.commit(window);
                None
            }
            Event::MouseMoved { at, .. } if editor.is_pressed() => {
                editor.moved(at, now);
                Some(Response::REDRAW)
            }
            Event::MouseUp { button, .. } if editor.is_pressed() => {
                editor.up(button);
                if !editor.is_pressed() {
                    window.release_mouse();
                    // Holding the mouse may have ended the tracking of its
                    // leave.
                    window.track_mouse_leave();
                }
                Some(Response::default())
            }
            Event::MouseMoved { at, .. } if editor.contains(at) && !held => {
                // As any move on the bar, but with the pointer of text.
                let response = self.bar_mouse(window, event, at);
                window.set_pointer(Pointer::Text);
                Some(response)
            }
            Event::Wheel { at, .. } if self.bar.contains(at) => Some(Response::default()),
            Event::CaptureLost => {
                editor.capture_lost();
                None
            }
            _ => None,
        }
    }

    /// A mouse event of the bar, or of the column of the tabs, with the
    /// pointer at `at`.
    fn bar_mouse(&mut self, window: &Window, event: &Event, at: Point) -> Response {
        let mut response = Response::default();
        if self.bar.moved(&self.tabs, at) {
            window.track_mouse_leave();
            // The terminal no longer has the pointer: its scroll bar loses
            // the highlight.
            response.redraw = self.view.mouse(window, &Event::MouseLeft).redraw;
        }
        match *event {
            Event::MouseDown { button, .. } => {
                response.tab = self.bar.down(&self.tabs, button, Instant::now());
                if self.bar.is_pressed() {
                    window.capture_mouse();
                }
            }
            Event::MouseUp { button, .. } => {
                let pressed = self.bar.is_pressed();
                response.tab = self.bar.up(&self.tabs, button);
                if pressed && !self.bar.is_pressed() {
                    window.release_mouse();
                    if self.bar.contains(at) {
                        // Holding the mouse may have ended the tracking of
                        // its leave.
                        window.track_mouse_leave();
                    } else {
                        // It went up out of the bar, which no longer has the
                        // pointer: the tabs that kept their width get it.
                        self.bar.left(&self.tabs);
                    }
                }
            }
            Event::Wheel {
                delta, horizontal, ..
            } => self.bar.wheel(&self.tabs, delta, horizontal),
            _ => {}
        }
        window.set_pointer(if self.bar.is_on_edge() {
            Pointer::Resize
        } else {
            Pointer::Arrow
        });
        self.follow_edge();
        response.redraw |= self.bar.wants_frame();
        response
    }

    /// A mouse event while the menu is open: it gets all of them, and the
    /// window captures the mouse while a button is down in it.
    fn menu_mouse(&mut self, window: &Window, event: &Event) -> Response {
        let pressed = self.menu.is_pressed();
        let mut tab = None;
        match *event {
            Event::MouseMoved { at, .. } => {
                window.set_pointer(Pointer::Arrow);
                if self.menu.moved(at, Instant::now()) {
                    window.track_mouse_leave();
                }
            }
            Event::MouseDown { button, at, .. } => {
                self.bar.forget_clicks();
                self.menu.down(button, at);
            }
            Event::MouseUp { button, at, .. } => tab = self.menu.up(button, at),
            Event::Wheel {
                at,
                delta,
                horizontal,
                ..
            } => {
                if self.menu.wheel(at, delta, horizontal, Instant::now()) {
                    window.track_mouse_leave();
                }
            }
            Event::MouseLeft => self.menu.left(),
            Event::CaptureLost => self.menu.capture_lost(),
            _ => {}
        }
        match (pressed, self.menu.is_pressed()) {
            (false, true) => window.capture_mouse(),
            (true, false) if *event != Event::CaptureLost => {
                window.release_mouse();
                // Holding the mouse may have ended the tracking of its
                // leave. If the pointer is out of the window, Windows tells
                // it at once.
                if self.menu.is_open() {
                    window.track_mouse_leave();
                }
            }
            _ => {}
        }
        Response {
            // A frame that draws nothing takes the end of the pause of the
            // pointer, if one waits, for the frame timer.
            redraw: self.menu.has_damage() || self.menu.is_waiting(),
            tab,
            ..Response::default()
        }
    }

    /// A mouse event while the panel of the explorer is open: as with the
    /// menu, it gets all of them, and the window captures the mouse while a
    /// button is down in it. A button that goes down outside it closes it,
    /// and does nothing else.
    fn explorer_mouse(&mut self, window: &Window, event: &Event) -> Response {
        let pressed = self.explorer.is_pressed();
        let now = Instant::now();
        let mut dialog = false;
        match *event {
            Event::MouseMoved { at, .. } => {
                window.set_pointer(Pointer::Arrow);
                if self.explorer.moved(at, now) {
                    window.track_mouse_leave();
                }
            }
            Event::MouseDown { button, at, .. } => {
                self.bar.forget_clicks();
                self.pending = None;
                self.explorer.down(button, at, now);
                dialog = self.explorer_action(window, now);
                self.explorer_closed();
            }
            Event::MouseUp { button, at, .. } => {
                self.explorer.up(button, at, now);
                dialog = self.explorer_action(window, now);
            }
            Event::Wheel {
                at,
                delta,
                horizontal,
                ..
            } => self.explorer.wheel(at, delta, horizontal),
            Event::MouseLeft => self.explorer.left(),
            Event::CaptureLost => self.explorer.capture_lost(),
            _ => {}
        }
        match (pressed, self.explorer.is_pressed()) {
            (false, true) => window.capture_mouse(),
            (true, false) if *event != Event::CaptureLost => {
                window.release_mouse();
                // Holding the mouse may have ended the tracking of its
                // leave.
                if self.explorer.is_open() {
                    window.track_mouse_leave();
                }
            }
            _ => {}
        }
        Response {
            redraw: self.explorer.wants_frame() || self.bar.has_damage(),
            dialog,
            ..Response::default()
        }
    }

    /// A mouse event while the settings page is open: on the bar, it is for
    /// the bar, and elsewhere for the page, or for the one of the two where
    /// a button is down. The window captures the mouse while one is down in
    /// the page. A button that goes down on the bar leaves the list of a
    /// setting, and the keys that the page waits for, as one that goes down
    /// elsewhere on the page.
    fn settings_mouse(&mut self, window: &Window, event: &Event) -> Response {
        let at = match *event {
            Event::MouseDown { at, .. }
            | Event::MouseUp { at, .. }
            | Event::MouseMoved { at, .. }
            | Event::Wheel { at, .. } => at,
            Event::MouseLeft => {
                self.bar.left(&self.tabs);
                self.settings.left();
                return self.answer_settings(window, None);
            }
            Event::CaptureLost => {
                self.bar.capture_lost(&self.tabs);
                self.follow_edge();
                self.settings.capture_lost();
                return self.answer_settings(window, None);
            }
            _ => return Response::default(),
        };
        let pressed = self.settings.is_pressed();
        if !pressed && (self.bar.is_pressed() || self.bar.contains(at)) {
            self.settings.left();
            if let Event::MouseDown { .. } = event {
                self.settings.blur();
            }
            let mut response = self.bar_mouse(window, event, at);
            response.redraw |= self.settings.has_damage();
            return response;
        }
        self.bar.left(&self.tabs);
        let now = Instant::now();
        let mut asked = None;
        match *event {
            Event::MouseDown { button, .. } => {
                self.bar.forget_clicks();
                self.settings.down(button, at, now);
            }
            Event::MouseUp { button, .. } => asked = self.settings.up(button, at),
            Event::Wheel {
                delta, horizontal, ..
            } => self.settings.wheel(at, delta, horizontal, now),
            _ => {
                window.set_pointer(Pointer::Arrow);
                if self.settings.moved(at, now) {
                    window.track_mouse_leave();
                }
            }
        }
        match (pressed, self.settings.is_pressed()) {
            (false, true) => window.capture_mouse(),
            (true, false) => {
                window.release_mouse();
                // Holding the mouse may have ended the tracking of its
                // leave.
                window.track_mouse_leave();
            }
            _ => {}
        }
        self.answer_settings(window, asked)
    }
}

impl Scene for Tabs {
    fn update(
        &mut self,
        window: &Window,
        now: Instant,
        damage: &mut dyn FnMut(Rect),
    ) -> Option<Instant> {
        // A bell that the program of the tab that is shown rang in a
        // synchronized update that ends now warns now, before the view draws
        // its flash (subphase 8.4).
        if self.view.take_bell(now) {
            self.ring(window, true, now);
        }
        let origin = Point::new(self.area.left, self.area.top);
        // What changes in the bar and in the terminal under the menu, all
        // inside it, is not drawn: it shows when the menu closes, which
        // draws again all that it covered. Under the panel of the explorer,
        // which is as high as the terminal, only what changes on its right
        // is drawn, and under the settings page, which covers all of it,
        // nothing. The view gives its areas from its own top-left corner,
        // and the whole window when it draws all of it, with the bar: when
        // it shows another tab, or the colours of the terminal change.
        //
        // The rows of the text of the terminal only move when nothing covers
        // them, now or in the last frame, whose pixels would move too.
        let covered = self.covered || self.covers_terminal();
        let menu = &self.menu;
        let panel = self.explorer.panel();
        let page = self.settings.is_open();
        let shown = self
            .view
            .update(window, now, (!covered).then_some(origin), &mut |area| {
                if area == frames::ALL {
                    damage(area);
                    return;
                }
                if page {
                    return;
                }
                let area = area.offset(origin);
                let area = match panel {
                    Some(panel) if area.right <= panel.right => return,
                    Some(panel) => Rect {
                        left: area.left.max(panel.right),
                        ..area
                    },
                    None => area,
                };
                if !menu.covers(area) {
                    damage(area);
                }
            });
        // After the view, which may have ended a synchronized update with
        // a title in it.
        let pending = self.view.pending();
        if pending.title {
            self.retitle_active(window);
        }
        let hidden = self.end_hidden_syncs(window, now);
        self.retitle_hidden();
        let working = self.update_work(pending.work, now);
        // The tab that is shown comes into view, and the tabs scroll again
        // while a button that scrolls them stays down, or while the pointer
        // pushes a dragged tab against a side of their strip.
        self.bar.settle(&self.tabs);
        let repeat = self.bar.tick(&self.tabs, now);
        // Once the bar knows what each tab and each label tells.
        let turning = self.bar.spin(&self.tabs, now);
        // The pause of the pointer may open or close a submenu.
        let submenu = self.menu.tick(now);
        // Once the bar is settled: the field of a name that is edited follows
        // the title of its tab.
        let editing = self.update_editor(now);
        // Before the panel of the explorer gives its damage: the command that
        // waits for a new prompt may close it.
        let waiting = self.update_pending(window, now);
        let saving = self.save_if_due(window, now);
        let exploring = self.explorer.update(now);
        let setting = self.settings.update(now);
        // The link under a still pointer may have changed with the output
        // or the view: its tooltip, inside the terminal (subphase 8.5).
        self.follow_link(None);
        let terminal = self.area;
        let link = self.link_tip.tick(
            now,
            window.dpi(),
            self.bar.cell(),
            terminal,
            meiga_win::link::ascii_host,
        );
        let menu = &self.menu;
        self.bar.take_damage(&mut |area| {
            if !menu.covers(area) {
                damage(area);
            }
        });
        self.link_tip.take_damage(&mut |area| {
            if !menu.covers(area) {
                damage(area);
            }
        });
        self.settings.take_damage(&mut |area| {
            if !menu.covers(area) {
                damage(area);
            }
        });
        self.menu.take_damage(damage);
        self.explorer.take_damage(damage);
        [
            shown, hidden, working, repeat, turning, link, editing, exploring, waiting, submenu,
            setting, saving,
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn take_moved(&mut self, moved: &mut Moved) -> bool {
        self.view.take_moved(moved)
    }

    fn screens_passed(&self) -> usize {
        self.view.screens_passed()
    }

    fn update_hidden(&mut self, window: &Window, now: Instant) -> Option<Instant> {
        // As in the frames: a bell in a synchronized update that ends now
        // warns now, also in the taskbar.
        if self.view.take_bell(now) {
            self.ring(window, true, now);
        }
        let shown = self.view.update_hidden(window, now);
        let hidden = self.end_hidden_syncs(window, now);
        // The title of the active tab goes to the window, which the taskbar
        // shows, at most once per frame interval. The bar waits until the
        // window is restored.
        let title = if !self.view.pending().title {
            None
        } else if let Some(next) = self
            .retitled_at
            .and_then(|at| at.checked_add(frames::interval()))
            .filter(|&next| now < next)
        {
            Some(next)
        } else {
            self.retitled_at = Some(now);
            self.retitle_active(window);
            None
        };
        // The command that waits for a new prompt goes too: the panel that it
        // closes is drawn when the window is restored.
        let waiting = self.update_pending(window, now);
        let saving = self.save_if_due(window, now);
        earliest(
            earliest(shown, hidden),
            earliest(earliest(title, waiting), saving),
        )
    }

    fn draw(&mut self, canvas: &mut Canvas<'_>) {
        self.covered = self.covers_terminal();
        // Under the menu there is only the menu, which covers all of it, and
        // under the panel of the explorer, or the settings page, only them.
        let clip = canvas.clip();
        if !self.menu.covers(clip) && !self.explorer.covers(clip) && !self.settings.covers(clip) {
            let Self {
                editor, tabs, bar, ..
            } = self;
            let editing = editor.as_mut().and_then(|editor| {
                let edited = match editor.owner() {
                    Owner::Tab(id) => Edited::Tab(tabs.index_of(id)?),
                    Owner::Group(group) => Edited::Label(group_index(tabs, group)?),
                };
                Some((edited, editor.view()))
            });
            bar.draw(canvas, tabs, &self.view.tab_palette(), editing);
            let Rect { left, top, .. } = self.area;
            let mut terminal = canvas.region(Rect {
                left,
                top,
                ..Rect::from_size(canvas.size())
            });
            if !terminal.clip().is_empty() && !self.settings.is_open() {
                self.view.draw(&mut terminal);
            }
            // Over the terminal (subphase 8.5).
            self.link_tip.draw(canvas, self.bar.font_mut());
        }
        self.explorer.draw(canvas, self.bar.font_mut());
        if !self.menu.covers(clip) {
            self.settings.draw(canvas, self.bar.font_mut());
        }
        // Over the terminal, which is below it (subphase 8.3).
        self.bar.draw_tip(canvas);
        self.menu.draw(canvas, self.bar.font_mut());
    }
}

impl Tabs {
    /// Whether something is drawn over a part of the terminal: the menu, the
    /// panel of the explorer, the settings page, or a tooltip.
    fn covers_terminal(&self) -> bool {
        self.menu.is_open()
            || self.explorer.is_open()
            || self.settings.is_open()
            || self.link_tip.is_shown()
            || self.bar.shows_tip()
    }

    /// Brings the editing of a name up to date at `now`: its field follows
    /// the place of the title of its tab, or of the name of its group, and
    /// its caret blinks. Returns when to come back.
    fn update_editor(&mut self, now: Instant) -> Option<Instant> {
        let Self {
            editor, tabs, bar, ..
        } = self;
        let editor = editor.as_mut()?;
        let edited = match editor.owner() {
            Owner::Tab(id) => {
                let index = tabs.index_of(id)?;
                let tab = tabs.get(id)?;
                editor.place(Place {
                    area: bar.text_area(index, tab),
                    cell: bar.cell(),
                });
                Edited::Tab(index)
            }
            Owner::Group(group) => {
                let at = group_index(tabs, group)?;
                editor.place(Place {
                    area: bar.label_text_area(at),
                    cell: bar.cell(),
                });
                Edited::Label(at)
            }
        };
        let (changed, next) = editor.update(now);
        if changed {
            match edited {
                Edited::Tab(index) => bar.label_changed(index, false),
                Edited::Label(at) => bar.group_label_changed(at),
            }
        }
        next
    }
}

/// The index of `group` in the groups of `tabs`, in the order of the bar,
/// if it is there.
fn group_index<T>(tabs: &model::Window<T>, group: GroupId) -> Option<usize> {
    tabs.groups().iter().position(|other| other.id() == group)
}

/// The group whose menu the keyboard opens (ADR 0046): the group of the
/// tab that is shown or, if it is in none, the nearest group on its right,
/// or else on its left. None without groups.
fn keyboard_group<T>(tabs: &model::Window<T>) -> Option<GroupId> {
    if let Some(group) = tabs.active().group() {
        return Some(group);
    }
    let active = tabs.active_index();
    let start = |group: &&Group| tabs.group_range(group.id()).map_or(0, |range| range.start);
    let groups = tabs.groups();
    groups
        .iter()
        .find(|group| start(group) > active)
        .or_else(|| groups.iter().rev().find(|group| start(group) < active))
        .map(Group::id)
}

/// The group before `group` in the bar, or after it, as `neighbour` says,
/// round from the first one to the last one, and from the last one to the
/// first one: the menus of the groups are as a menu bar (ADR 0046).
fn neighbour_group<T>(
    tabs: &model::Window<T>,
    group: GroupId,
    neighbour: Neighbour,
) -> Option<GroupId> {
    let groups = tabs.groups();
    let at = groups.iter().position(|other| other.id() == group)?;
    let count = groups.len();
    let other = match neighbour {
        Neighbour::Previous => (at + count - 1) % count,
        Neighbour::Next => (at + 1) % count,
    };
    Some(groups[other].id())
}

/// How many grapheme clusters of the title of the first tab of a group
/// without a name its menus show, as many characters as Chrome shows.
const TITLE_CLUSTERS: usize = 30;

/// How the menus call `group` (ADR 0046): by its name or, without one, as
/// Chrome, by the title of its first tab, in quotes, and how many other
/// tabs it has. The title is cut to [`TITLE_CLUSTERS`] at its end, as the
/// titles of the tabs, where Chrome cuts it in the middle.
fn group_title<T: Label>(tabs: &model::Window<T>, group: &Group) -> String {
    if text::width(group.name()) > 0 {
        return group.name().to_owned();
    }
    let Some(range) = tabs.group_range(group.id()) else {
        return String::new();
    };
    let first = tabs.tabs()[range.start].content().label();
    let title = text::elide(first, TITLE_CLUSTERS);
    match range.len() - 1 {
        0 => format!("\"{title}\""),
        1 => phrase!("\"{title}\" and 1 other tab", "\"{title}\" e 1 tab máis"),
        others => phrase!(
            "\"{title}\" and {others} other tabs",
            "\"{title}\" e {others} tabs máis"
        ),
    }
}

/// The question before closing a group named `name`, with `tabs` tabs, the
/// shells of `running` of which run a command (ADR 0046): it always asks.
fn group_close_question(name: &str, tabs: usize, running: usize) -> String {
    let group = if text::width(name) > 0 {
        phrase!("the group \"{name}\"", "o grupo \"{name}\"")
    } else {
        language::pick("the group", "o grupo").to_owned()
    };
    let its = if tabs == 1 {
        language::pick("its tab", "a súa tab").to_owned()
    } else {
        phrase!("its {tabs} tabs", "as súas {tabs} tabs")
    };
    let commands = match (running, tabs) {
        (0, _) => String::new(),
        (_, 1) => language::pick(
            " A command is running in it.",
            " Estase a executar un comando nela.",
        )
        .to_owned(),
        (1, _) => language::pick(
            " A command is running in one of them.",
            " Estase a executar un comando nunha delas.",
        )
        .to_owned(),
        (running, _) => phrase!(
            " Commands are running in {running} of them.",
            " Estanse a executar comandos en {running} delas."
        ),
    };
    phrase!(
        "Close {group} and {its}?{commands}",
        "Queres pechar {group} e {its}?{commands}"
    )
}

/// The name of a colour of a group in its menu, as in Chrome: `Blue`.
fn color_name(color: GroupColor) -> &'static str {
    match color {
        GroupColor::Blue => language::pick("Blue", "Azul"),
        GroupColor::Purple => language::pick("Purple", "Violeta"),
        GroupColor::Pink => language::pick("Pink", "Rosa"),
        GroupColor::Red => language::pick("Red", "Vermello"),
        GroupColor::Orange => language::pick("Orange", "Laranxa"),
        GroupColor::Yellow => language::pick("Yellow", "Amarelo"),
        GroupColor::Green => language::pick("Green", "Verde"),
        GroupColor::Cyan => language::pick("Cyan", "Cian"),
    }
}

/// The colours of the submenu "Colour" of the group `group`, in the order
/// of Chrome, each one with its square, as `ui`, the colours of the window,
/// shows it, and `current`, the colour of the group, in bold (ADR 0046).
fn colour_entries(group: GroupId, current: GroupColor, ui: &Ui) -> Vec<Entry<TabAction>> {
    GroupColor::ALL
        .into_iter()
        .map(|color| {
            let item = Entry::item(
                color_name(color),
                TabAction::RecolorGroup(group, color),
                true,
            )
            .swatch(ui.group(color));
            if color == current { item.bold() } else { item }
        })
        .collect()
}

/// What the menu of the profiles has of `favorites`, after the profiles: a
/// separator, and each one by its name, with the folder that has it on its
/// right, dimmer (subphase 11.1). Nothing without favourites.
fn favorite_entries(favorites: &Favorites) -> Vec<Entry<TabAction>> {
    let items = favorites
        .list()
        .iter()
        .enumerate()
        .map(|(index, favorite)| {
            let action = TabAction::OpenFavorite(index);
            let item = Entry::item(favorite.name().to_owned(), action, true);
            match favorite.parent() {
                "" => item,
                parent => item.detail(text::elide_start(parent, PARENT_COLUMNS)),
            }
        });
    let separator = (!favorites.list().is_empty()).then_some(Entry::Separator);
    separator.into_iter().chain(items).collect()
}

/// Where the terminal is in a client area of `client` pixels: below `bar`,
/// and on the right of the column of the tabs, if they are in one.
fn beside_tabs(client: Size, bar: &TabBar) -> Rect {
    Rect {
        left: coordinate(bar.column_width()),
        top: coordinate(bar.height()),
        ..Rect::from_size(client)
    }
}

/// How the text mixes with its background, as `appearance` says.
const fn blending(appearance: &Appearance) -> Blending {
    Blending {
        gamma: appearance.gamma,
        contrast: appearance.contrast,
    }
}

/// The font of the terminal that `appearance` asks for (subphase 8.4).
fn font_choice(appearance: &Appearance) -> FontChoice {
    FontChoice {
        family: appearance.font.as_ref().map(|font| font.value.clone()),
        size: appearance.size,
    }
}

/// The problem of the font of `appearance`, if it asks for a family that is
/// not installed: the view draws with `found`, another one, which it says.
fn font_problem(appearance: &Appearance, found: &str) -> Option<Problem> {
    let font = appearance.font.as_ref()?;
    (font.value != found).then(|| {
        Problem::new(
            Some(font.at),
            phrase!(
                "`{}` is not installed: meiga uses {found}",
                "`{}` non está instalada: meiga usa {found}",
                font.value
            ),
        )
    })
}

/// What the bar needs to know of the frame of `window` at `dpi`: whether
/// the bar has the buttons of the window, the band above the tabs where
/// Windows resizes the window, and whether it is maximized.
fn frame(window: &Window, dpi: u32) -> Frame {
    Frame {
        buttons: window.has_title_bar(),
        band: window.resize_band(dpi),
        maximized: window.is_maximized(),
    }
}

/// `event`, with its point from the top-left corner of `area`.
fn within(event: &Event, area: Rect) -> Event {
    let mut event = *event;
    if let Event::MouseDown { at, .. }
    | Event::MouseUp { at, .. }
    | Event::MouseMoved { at, .. }
    | Event::Wheel { at, .. } = &mut event
    {
        at.x = at.x.saturating_sub(area.left);
        at.y = at.y.saturating_sub(area.top);
    }
    event
}

/// The height of the bar, or the width of the column of the tabs, as a
/// coordinate: some hundreds of pixels at most.
fn coordinate(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

/// The groups and the tabs of `tabs` in the saved session (ADR 0049): the
/// tabs in the order of the bar, and the groups in the order of their first
/// tabs, which the file needs, whatever the order in which the model keeps
/// them.
fn saved_tabs(tabs: &model::Window<Tab>) -> (Vec<saved::Group>, Vec<saved::Tab>) {
    let mut ids = Vec::<GroupId>::new();
    let mut groups = Vec::new();
    let mut saved = Vec::with_capacity(tabs.tab_count());
    for tab in tabs.tabs() {
        let group = match tab.group() {
            Some(id) => match ids.iter().position(|&known| known == id) {
                Some(index) => Some(index),
                None => tabs.group(id).map(|group| {
                    ids.push(id);
                    groups.push(saved::Group {
                        name: group.name().to_owned(),
                        color: group.color(),
                        collapsed: group.is_collapsed(),
                    });
                    groups.len() - 1
                }),
            },
            None => None,
        };
        saved.push(tab.content().saved(group));
    }
    (groups, saved)
}

/// The tabs of `session`, the saved session (ADR 0050), in its order, in its
/// groups, and with its active tab: each one runs what `launch` says for its
/// program, and waits to start until it is shown ([`Tab::restored`]), with
/// `home` as the home folder of Windows. `None` without tabs; also if the
/// model refused them, which [`saved::parse`] already checked.
fn restored_tabs(
    session: &Session,
    launch: impl Fn(&saved::Program) -> Launch,
    home: Option<&str>,
) -> Option<model::Window<Tab>> {
    let tabs = session
        .tabs
        .iter()
        .map(|tab| (Tab::restored(tab, launch(&tab.program), home), tab.group))
        .collect();
    let groups = session
        .groups
        .iter()
        .map(|group| RestoredGroup {
            name: group.name.clone(),
            color: group.color,
            collapsed: group.collapsed,
        })
        .collect();
    model::Window::restore(tabs, groups, session.active?).ok()
}

/// The earlier of two moments, if there is one.
fn earliest(first: Option<Instant>, second: Option<Instant>) -> Option<Instant> {
    first.into_iter().chain(second).min()
}

#[cfg(test)]
mod tests {
    use meiga_core::config;
    use meiga_core::mouse::Modifiers;
    use meiga_core::profile::{self, Profile};
    use meiga_core::shell::Integration;
    use meiga_core::theme;

    use super::*;

    const HOME: Option<&str> = Some(r"C:\Users\ana");
    const SYSTEM: &str = r"C:\WINDOWS\system32";
    const PWSH: &str = r#""C:\Program Files\PowerShell\7\pwsh.exe""#;

    /// A tab whose program does not run, as far as it knows, with what
    /// `launch` says, as its session runs it.
    fn tab(launch: Launch) -> Tab {
        Tab {
            shared: Some(Arc::new(Mutex::new(Shared::new(Terminal::new(
                GridSize::new(20, 2),
            ))))),
            linux_start: linux_start(&launch, None),
            ..Tab::waiting(launch)
        }
    }

    /// What a tab of a profile named `name`, that runs `command` in the home
    /// folder, runs.
    fn launch(name: &str, command: &str) -> Launch {
        let profile = Profile {
            name: name.to_owned(),
            command: command.to_owned(),
            folder: profile::Folder::Home,
        };
        profile.launch(HOME, SYSTEM, Integration::default())
    }

    fn windows(path: &str) -> Folder {
        Folder::Windows(path.to_owned())
    }

    fn linux(path: &str) -> Folder {
        Folder::Url {
            host: "ana-pc".to_owned(),
            path: path.to_owned(),
        }
    }

    /// `folder`, as the window takes it from a shell that started there.
    fn taken(folder: Folder) -> NewFolder {
        let first_path = match &folder {
            Folder::Url { path, .. } => Some(path.clone()),
            Folder::Windows(_) => None,
        };
        NewFolder {
            folder,
            first_path,
            distribution: None,
        }
    }

    /// Feeds `output` to the terminal of `tab`, as its reader does.
    fn feed(tab: &Tab, output: &[u8]) {
        let mut shared = lock(tab.shared.as_ref().unwrap());
        let changes = shared.terminal.feed(output);
        shared.note(changes);
    }

    #[test]
    fn the_text_mixes_as_in_windows_terminal_unless_the_configuration_says_another_way() {
        assert_eq!(blending(&Appearance::default()), meiga_render::BLENDING);
        let appearance = Appearance {
            gamma: 2.2,
            contrast: 0.0,
            ..Appearance::default()
        };
        assert_eq!(
            blending(&appearance),
            Blending {
                gamma: 2.2,
                contrast: 0.0
            }
        );
    }

    #[test]
    fn the_terminal_goes_below_the_bar_and_beside_the_column_of_the_tabs() {
        let fonts = FontSystem::new().unwrap();
        let client = Size::new(1079, 600);
        let (tabs, _) = titled(&["pwsh", "cmd"]);
        let frame = Frame {
            buttons: true,
            band: 0,
            maximized: true,
        };
        let place = config::Tabs::default();
        let mut bar = TabBar::new(&fonts, 96, client, 2, frame, place).unwrap();
        assert_eq!(beside_tabs(client, &bar), Rect::new(0, 32, 1079, 600));
        let place = config::Tabs {
            layout: config::TabLayout::Vertical,
            ..place
        };
        bar.set_place(&tabs, place);
        let area = beside_tabs(client, &bar);
        assert_eq!(area, Rect::new(200, 32, 1079, 600));
        // What the mouse does there goes to it from its own corner; the rest
        // of the events have no place.
        let at = |x: i32, y: i32| Event::MouseMoved {
            at: Point::new(x, y),
            button: None,
            modifiers: Modifiers::default(),
        };
        assert_eq!(within(&at(250, 50), area), at(50, 18));
        assert_eq!(within(&at(190, 20), area), at(-10, -12));
        assert_eq!(within(&Event::CaptureLost, area), Event::CaptureLost);
    }

    #[test]
    fn a_font_of_the_configuration_that_is_not_installed_is_a_problem_in_its_place() {
        let at = meiga_core::config::Position { line: 3, column: 8 };
        let font = |family: &str| Appearance {
            font: Some(meiga_core::config::Setting {
                value: family.to_owned(),
                at,
            }),
            size: 14,
            ..Appearance::default()
        };
        assert_eq!(font_choice(&Appearance::default()), FontChoice::default());
        assert_eq!(
            font_choice(&font("Fira Code")),
            FontChoice {
                family: Some("Fira Code".to_owned()),
                size: 14
            }
        );
        // Without a family, or with the one that the view draws with, none.
        assert_eq!(font_problem(&Appearance::default(), "Consolas"), None);
        assert_eq!(font_problem(&font("Consolas"), "Consolas"), None);
        assert_eq!(
            font_problem(&font("Fira Code"), "Cascadia Mono"),
            Some(Problem::new(
                Some(at),
                "`Fira Code` is not installed: meiga uses Cascadia Mono"
            ))
        );
    }

    #[test]
    fn a_tab_takes_the_colours_the_ends_and_the_history_of_a_new_configuration() {
        let noite = &theme::NOITE.palette;
        let waiting = Tab::waiting(launch("PowerShell", PWSH));
        // A tab that waits has no terminal yet: it takes them when it starts.
        waiting.configure(noite, CloseOnExit::Never, 1);
        assert!(waiting.shared.is_none());
        let tab = tab(launch("PowerShell", PWSH));
        // The colour that its program changed stays.
        feed(&tab, b"\x1b]11;rgb:01/02/03\x07");
        feed(&tab, b"1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8\r\n9");
        assert_eq!(
            lock(tab.shared.as_ref().unwrap()).terminal.history().rows,
            7
        );
        tab.configure(noite, CloseOnExit::Always, 1);
        let shared = lock(tab.shared.as_ref().unwrap());
        let palette = shared.terminal.palette();
        assert_eq!(palette.foreground, noite.foreground);
        assert_eq!(palette.background, meiga_core::color::Rgb::new(1, 2, 3));
        assert_eq!(shared.close_on_exit, CloseOnExit::Always);
        assert_eq!(shared.terminal.history().rows, 1);
    }

    #[test]
    fn a_hidden_tab_learns_a_bell_for_the_window_to_warn_at_most_once_a_second() {
        let mut tab = tab(launch("PowerShell", PWSH));
        let mut answers = Vec::new();
        feed(&tab, b"\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(tab.bell);
        assert!(tab.take_bell());
        assert!(!tab.take_bell());
        // The next bell within a second does not warn: its reader drops it.
        feed(&tab, b"\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(!tab.take_bell());
        // A second later, the next one, with the indicator already there,
        // also warns.
        lock(tab.shared.as_ref().unwrap()).let_a_second_pass();
        feed(&tab, b"\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(tab.take_bell());
        // Without a bell, nothing.
        feed(&tab, b"ola");
        tab.learn(Instant::now(), &mut answers);
        assert!(!tab.take_bell());
        // Hidden again, the bell that it did not warn of yet stays.
        lock(tab.shared.as_ref().unwrap()).let_a_second_pass();
        feed(&tab, b"\x07");
        tab.hide(Instant::now(), &mut answers);
        assert!(tab.take_bell());
    }

    #[test]
    fn the_explorer_opens_in_the_folder_of_the_shell_as_a_path_of_windows() {
        let mut ubuntu = tab(launch("Ubuntu", r"C:\WINDOWS\system32\wsl.exe -d Ubuntu"));
        assert_eq!(ubuntu.windows_folder(), None);
        // A folder of Linux, without the distribution that its bash says, has
        // none; with it, the one of its share, or of its drive.
        ubuntu.set_folder(taken(linux("/home/ana")), HOME);
        assert_eq!(ubuntu.windows_folder(), None);
        let distribution = Distribution::new("Ubuntu", Some("/mnt/"));
        for (path, windows) in [
            ("/home/ana", r"\\wsl.localhost\Ubuntu\home\ana"),
            ("/mnt/c/Users/ana", r"C:\Users\ana"),
        ] {
            let new = NewFolder {
                distribution: distribution.clone(),
                ..taken(linux(path))
            };
            ubuntu.set_folder(new, HOME);
            assert_eq!(ubuntu.windows_folder().as_deref(), Some(windows), "{path}");
        }
        // One of Windows, as it is, also after a bash of WSL.
        ubuntu.set_folder(taken(windows(r"D:\x")), HOME);
        assert_eq!(ubuntu.windows_folder().as_deref(), Some(r"D:\x"));
    }

    #[test]
    fn a_tab_keeps_what_it_runs_its_name_and_its_folder_in_the_saved_session() {
        let mut pwsh = tab(launch("PowerShell", PWSH));
        // Without a folder of its shell, none.
        assert_eq!(
            pwsh.saved(None),
            saved::Tab {
                program: saved::Program::Profile("PowerShell".to_owned()),
                name: None,
                folder: None,
                home: None,
                group: None,
            }
        );
        pwsh.name = Some("build".to_owned());
        pwsh.set_folder(taken(windows(r"C:\src\meiga")), HOME);
        assert_eq!(
            pwsh.saved(Some(2)),
            saved::Tab {
                program: saved::Program::Profile("PowerShell".to_owned()),
                name: Some("build".to_owned()),
                folder: Some(saved::Folder::Windows(r"C:\src\meiga".to_owned())),
                home: None,
                group: Some(2),
            }
        );
        // One of Windows that starts with /, which the file would take for
        // one of Linux, is none; and so is an empty one.
        pwsh.set_folder(taken(windows("/odd")), HOME);
        assert_eq!(pwsh.saved(None).folder, None);
        pwsh.folder = Some(windows(""));
        assert_eq!(pwsh.saved(None).folder, None);
        // One of Linux, with the distribution that its bash said, if it said
        // it.
        let mut ubuntu = tab(launch("Ubuntu", r"C:\WINDOWS\system32\wsl.exe -d Ubuntu"));
        ubuntu.set_folder(taken(linux("/home/ana/web")), HOME);
        assert_eq!(
            ubuntu.saved(None).folder,
            Some(saved::Folder::Linux {
                path: "/home/ana/web".to_owned(),
                distribution: None,
            })
        );
        let new = NewFolder {
            distribution: Distribution::new("Ubuntu", Some("/mnt/")),
            ..taken(linux("/home/ana"))
        };
        ubuntu.set_folder(new, HOME);
        assert_eq!(
            ubuntu.saved(None).folder,
            Some(saved::Folder::Linux {
                path: "/home/ana".to_owned(),
                distribution: Some("Ubuntu".to_owned()),
            })
        );
        // With its home folder of Linux (ADR 0051): where its shell started,
        // the first folder that it gave, which the tab knows since its
        // profile starts there.
        assert_eq!(ubuntu.saved(None).home.as_deref(), Some("/home/ana/web"));
        // Only one that starts with /, which a shell of Linux always gives.
        ubuntu.linux_home = Some("home/ana".to_owned());
        assert_eq!(ubuntu.saved(None).home, None);
        ubuntu.linux_home = Some("/home/ana".to_owned());
        assert_eq!(ubuntu.saved(None).home.as_deref(), Some("/home/ana"));
        // A tab that does not know it saves none.
        let mut line = tab(Launch::command_line("wsl", Integration::default()));
        line.set_folder(taken(linux("/home/ana")), HOME);
        assert_eq!(
            (line.saved(None).folder.is_some(), line.saved(None).home),
            (true, None)
        );
        // One of Linux that does not start with /, which the file would take
        // for one of Windows, is none, and so is its home folder.
        ubuntu.folder = Some(linux("home/ana"));
        assert_eq!(ubuntu.saved(None).folder, None);
        assert_eq!(ubuntu.saved(None).home, None);
        // Nor has a folder of Windows a home folder of Linux.
        ubuntu.set_folder(taken(windows(r"C:\src")), HOME);
        assert_eq!(ubuntu.saved(None).home, None);
        // The program of the command line of meiga: its command line, as it
        // gave it.
        let line = tab(Launch::command_line(
            "vim notas.txt",
            Integration::default(),
        ));
        assert_eq!(
            line.saved(None).program,
            saved::Program::Command("vim notas.txt".to_owned())
        );
    }

    #[test]
    fn the_saved_groups_go_in_the_order_of_their_tabs() {
        let mut tabs = model::Window::new(tab(launch("PowerShell", PWSH)));
        let ids: Vec<TabId> = (0..4)
            .map(|_| tabs.open(tab(launch("cmd", "cmd.exe"))))
            .collect();
        let back = tabs.new_group(ids[2]).unwrap();
        tabs.add_to_group(ids[3], back).unwrap();
        let front = tabs.new_group(ids[0]).unwrap();
        tabs.rename_group(back, "back").unwrap();
        tabs.rename_group(front, "front").unwrap();
        tabs.recolor_group(front, GroupColor::Green).unwrap();
        tabs.collapse_group(back).unwrap();
        let group = |name: &str, color, collapsed| saved::Group {
            name: name.to_owned(),
            color,
            collapsed,
        };
        let (groups, saved) = saved_tabs(&tabs);
        assert_eq!(
            groups,
            [
                group("front", GroupColor::Green, false),
                group("back", GroupColor::Blue, true),
            ]
        );
        let numbers = |saved: &[saved::Tab]| saved.iter().map(|tab| tab.group).collect::<Vec<_>>();
        assert_eq!(numbers(&saved), [None, Some(0), None, Some(1), Some(1)]);
        // Once "front" goes to the end of the bar, it comes after "back".
        tabs.move_group(front, 4).unwrap();
        let (groups, saved) = saved_tabs(&tabs);
        assert_eq!(
            groups,
            [
                group("back", GroupColor::Blue, true),
                group("front", GroupColor::Green, false),
            ]
        );
        assert_eq!(numbers(&saved), [None, None, Some(0), Some(0), Some(1)]);
    }

    #[test]
    fn a_restored_tab_waits_with_its_name_and_its_folder() {
        let ubuntu_wsl = r"C:\WINDOWS\system32\wsl.exe -d Ubuntu";
        let saved = |profile: &str, name: Option<&str>, folder| saved::Tab {
            program: saved::Program::Profile(profile.to_owned()),
            name: name.map(str::to_owned),
            folder,
            home: None,
            group: None,
        };
        let windows_folder = |path: &str| Some(saved::Folder::Windows(path.to_owned()));
        let linux_folder = |path: &str, distribution: &str| {
            Some(saved::Folder::Linux {
                path: path.to_owned(),
                distribution: Some(distribution.to_owned()),
            })
        };
        // Without a folder, the name of its profile. It runs nothing yet:
        // no indicator, no command, no prompt, no terminal, nothing to learn.
        let plain = saved("PowerShell", None, None);
        let mut waiting = Tab::restored(&plain, launch("PowerShell", PWSH), HOME);
        assert!(waiting.waits() && !waiting.stopped());
        assert_eq!(
            (waiting.label(), waiting.window_title()),
            ("PowerShell", TITLE)
        );
        assert_eq!(waiting.indicator(), None);
        assert!(!waiting.runs_command(true));
        assert!(matches!(waiting.at_prompt(), Err(Cannot::Ended)));
        assert!(waiting.terminal().is_none());
        assert!(!waiting.learn(Instant::now(), &mut Vec::new()));
        assert!(!waiting.take_folder_now(HOME, true));
        assert_eq!(waiting.launch_here(SYSTEM), None);
        // Unlike a tab whose program ended, which can start it again.
        let ended = tab(launch("PowerShell", PWSH));
        assert!(ended.stopped() && !ended.waits());
        assert_eq!(ended.indicator(), Some(Indicator::Ended));
        // The name of its folder of Windows, `~` for the home folder, and
        // the name that the user gave it before it; it starts there.
        let src = saved("PowerShell", None, windows_folder(r"C:\Users\ana\src"));
        let tab_of = |saved: &saved::Tab, launch| Tab::restored(saved, launch, HOME);
        let restored = tab_of(&src, launch("PowerShell", PWSH));
        assert_eq!((restored.label(), restored.window_title()), ("src", "src"));
        assert_eq!(
            restored.launch_here(SYSTEM).unwrap().preferred.as_deref(),
            Some(r"C:\Users\ana\src")
        );
        let home = saved("PowerShell", None, windows_folder(r"C:\Users\ana"));
        assert_eq!(tab_of(&home, launch("PowerShell", PWSH)).label(), "~");
        let named = saved("PowerShell", Some("build"), windows_folder(r"C:\src"));
        let restored = tab_of(&named, launch("PowerShell", PWSH));
        assert_eq!(
            (restored.label(), restored.window_title()),
            ("build", "build")
        );
        // One of Linux: the last part of its path, also of the home folder,
        // which the tab does not know; with its distribution, which says
        // where the explorer goes once its bash says where it mounts the
        // drives; and it starts there, in WSL.
        let linux = saved("Ubuntu", None, linux_folder("/home/ana", "Ubuntu"));
        let restored = tab_of(&linux, launch("Ubuntu", ubuntu_wsl));
        assert_eq!(restored.label(), "ana");
        assert_eq!(restored.distribution, Distribution::new("Ubuntu", None));
        assert_eq!(
            restored.launch_here(SYSTEM).unwrap().command,
            r#""C:\WINDOWS\system32\wsl.exe" --cd "/home/ana" -d Ubuntu"#
        );
        // Not in the folder of another distribution, as of a bash that ran
        // inside it.
        let debian = saved("Ubuntu", None, linux_folder("/srv", "Debian"));
        assert_eq!(
            tab_of(&debian, launch("Ubuntu", ubuntu_wsl)).launch_here(SYSTEM),
            None
        );
        // With the home folder of Linux that the session saved, `~` for it
        // (ADR 0051).
        let at_home = saved::Tab {
            home: Some("/home/ana".to_owned()),
            ..saved("Ubuntu", None, linux_folder("/home/ana", "Ubuntu"))
        };
        let restored = tab_of(&at_home, launch("Ubuntu", ubuntu_wsl));
        assert_eq!(restored.label(), "~");
        assert_eq!(restored.linux_home.as_deref(), Some("/home/ana"));
        let web = saved::Tab {
            home: Some("/home/ana".to_owned()),
            ..saved("Ubuntu", None, linux_folder("/home/ana/web", "Ubuntu"))
        };
        assert_eq!(tab_of(&web, launch("Ubuntu", ubuntu_wsl)).label(), "web");
        // Each one is saved as it came.
        for (saved, profile, command) in [
            (&plain, "PowerShell", PWSH),
            (&src, "PowerShell", PWSH),
            (&named, "PowerShell", PWSH),
            (&linux, "Ubuntu", ubuntu_wsl),
            (&debian, "Ubuntu", ubuntu_wsl),
            (&at_home, "Ubuntu", ubuntu_wsl),
            (&web, "Ubuntu", ubuntu_wsl),
        ] {
            let restored = tab_of(saved, launch(profile, command));
            assert_eq!(&restored.saved(None), saved);
        }
    }

    #[test]
    fn the_tabs_of_a_saved_session_wait_in_its_groups_and_are_saved_as_they_came() {
        let profile = |name: &str| saved::Program::Profile(name.to_owned());
        let tab_of = |program, name: Option<&str>, folder, group| saved::Tab {
            program,
            name: name.map(str::to_owned),
            folder,
            home: None,
            group,
        };
        let group = |name: &str, color, collapsed| saved::Group {
            name: name.to_owned(),
            color,
            collapsed,
        };
        let session = Session {
            window: saved::Placement {
                x: 10,
                y: 20,
                width: 800,
                height: 600,
                dpi: Some(144),
                maximized: false,
            },
            groups: vec![
                group("web", GroupColor::Blue, false),
                group("", GroupColor::Red, true),
            ],
            tabs: vec![
                tab_of(profile("PowerShell"), None, None, None),
                tab_of(
                    profile("PowerShell"),
                    Some("build"),
                    Some(saved::Folder::Windows(r"C:\src\web".to_owned())),
                    Some(0),
                ),
                saved::Tab {
                    home: Some("/home/ana".to_owned()),
                    ..tab_of(
                        profile("Ubuntu"),
                        None,
                        Some(saved::Folder::Linux {
                            path: "/home/ana/web".to_owned(),
                            distribution: Some("Ubuntu".to_owned()),
                        }),
                        Some(0),
                    )
                },
                tab_of(
                    saved::Program::Command("vim notas.txt".to_owned()),
                    None,
                    None,
                    Some(1),
                ),
                tab_of(profile("Gone"), None, None, None),
            ],
            active: Some(3),
        };
        // A profile that is not there any more runs the default one.
        let launch_of = |program: &saved::Program| match program {
            saved::Program::Profile(name) if name == "Ubuntu" => {
                launch(name, r"C:\WINDOWS\system32\wsl.exe -d Ubuntu")
            }
            saved::Program::Profile(name) if name == "PowerShell" => launch(name, PWSH),
            saved::Program::Profile(_) => launch("PowerShell", PWSH),
            saved::Program::Command(line) => Launch::command_line(line, Integration::default()),
        };
        let tabs = restored_tabs(&session, launch_of, HOME).unwrap();
        let labels: Vec<&str> = tabs
            .tabs()
            .iter()
            .map(|tab| tab.content().label())
            .collect();
        assert_eq!(labels, ["PowerShell", "build", "web", "vim", "PowerShell"]);
        assert!(tabs.tabs().iter().all(|tab| tab.content().waits()));
        assert_eq!(tabs.active_index(), 3);
        // As the bar shows them, with the groups, and saved as they came,
        // with the default profile for the one that is gone.
        let (groups, saved) = saved_tabs(&tabs);
        assert_eq!(groups, session.groups);
        let mut expected = session.tabs.clone();
        expected[4].program = profile("PowerShell");
        assert_eq!(saved, expected);
        // Without tabs, none: the window opens with a new one.
        let empty = Session {
            groups: Vec::new(),
            tabs: Vec::new(),
            active: None,
            ..session.clone()
        };
        assert!(restored_tabs(&empty, launch_of, HOME).is_none());
        // Nor what the model refuses, which the file never has: a group
        // without tabs.
        let mut wrong = session;
        wrong.groups.push(group("empty", GroupColor::Cyan, false));
        assert!(restored_tabs(&wrong, launch_of, HOME).is_none());
    }

    #[test]
    fn the_end_goes_before_the_bell_the_work_and_what_the_program_wrote_in_this_order() {
        let activity = indicator(true, false, false, true);
        assert_eq!(indicator(true, false, false, false), None);
        assert_eq!(activity, Some(Indicator::Activity));
        // While something works, it writes: the ring tells more.
        let working = indicator(true, false, true, true);
        assert_eq!(working, Some(Indicator::Working));
        assert_eq!(indicator(true, true, true, true), Some(Indicator::Bell));
        // The end shows also while the tab is shown, which clears the bell
        // and what the program wrote.
        let ended = Some(Indicator::Ended);
        assert_eq!(indicator(false, false, false, false), ended);
        assert_eq!(indicator(false, true, true, true), ended);
    }

    #[test]
    fn without_a_title_of_its_program_a_tab_shows_the_name_of_the_folder_of_its_shell() {
        let mut pwsh = tab(launch("PowerShell", PWSH));
        let mut cmd = tab(launch("Command Prompt", r"C:\WINDOWS\system32\cmd.exe"));
        assert_eq!((pwsh.label(), pwsh.window_title()), ("PowerShell", TITLE));
        // The path of the program, which a console leaves as its title, is
        // no title.
        pwsh.title = Some(r"C:\Program Files\PowerShell\7\pwsh.exe".to_owned());
        assert_eq!((pwsh.label(), pwsh.window_title()), ("PowerShell", TITLE));
        assert!(pwsh.set_folder(taken(windows(r"C:\Users\ana\src")), HOME));
        assert_eq!((pwsh.label(), pwsh.window_title()), ("src", "src"));
        assert_eq!(pwsh.folder(), Some(r"~\src"));
        // Another folder with the same name: the label stays, but not its
        // path, which goes below it in a column of two lines.
        assert!(pwsh.set_folder(taken(windows(r"D:\src")), HOME));
        assert_eq!((pwsh.label(), pwsh.folder()), ("src", Some(r"D:\src")));
        assert_eq!(pwsh.folder, Some(windows(r"D:\src")));
        assert!(!pwsh.set_folder(taken(windows(r"D:\src")), HOME));
        assert!(pwsh.set_folder(taken(windows(r"C:\Users\ana")), HOME));
        assert_eq!((pwsh.label(), pwsh.window_title()), ("~", "~"));
        // A title of the program, and a name, go before it.
        pwsh.title = Some("vim".to_owned());
        assert_eq!((pwsh.label(), pwsh.window_title()), ("vim", "vim"));
        pwsh.name = Some("work".to_owned());
        assert_eq!((pwsh.label(), pwsh.window_title()), ("work", "work"));
        // cmd leaves its path too, but not while it runs a command, after it.
        cmd.set_folder(taken(windows(r"C:\src")), HOME);
        cmd.title = Some(r"Administrator: C:\WINDOWS\system32\cmd.exe".to_owned());
        assert_eq!(cmd.label(), "src");
        let running = r"C:\WINDOWS\system32\cmd.exe - ping  -n 9 ::1";
        cmd.title = Some(running.to_owned());
        assert_eq!((cmd.label(), cmd.window_title()), (running, running));
    }

    #[test]
    fn where_a_wsl_that_starts_in_the_home_folder_of_linux_started_is_that_one() {
        let mut ubuntu = tab(launch("Ubuntu", r"C:\WINDOWS\system32\wsl.exe -d Ubuntu"));
        // Also if the shell gave another folder before the window took the
        // first one.
        let src = NewFolder {
            folder: linux("/home/ana/src"),
            first_path: Some("/home/ana".to_owned()),
            distribution: None,
        };
        ubuntu.set_folder(src, HOME);
        assert_eq!(ubuntu.label(), "src");
        ubuntu.set_folder(taken(linux("/home/ana")), HOME);
        assert_eq!(ubuntu.label(), "~");
        // The home folder of Windows is not the one of Linux.
        ubuntu.set_folder(taken(linux("/mnt/c/Users/ana")), HOME);
        assert_eq!(ubuntu.label(), "ana");
        assert_eq!(ubuntu.linux_home.as_deref(), Some("/home/ana"));
        // Neither a wsl.exe that starts somewhere else, nor a copy in another
        // folder, know it.
        let mut line = tab(Launch::command_line("wsl", Integration::default()));
        line.set_folder(taken(linux("/home/ana")), HOME);
        assert_eq!((line.label(), line.linux_home.as_deref()), ("ana", None));
        let here = ubuntu
            .launch
            .in_folder(&linux("/home/ana/src"), SYSTEM, None);
        let mut copy = tab(ubuntu.launch.clone());
        copy.linux_start = linux_start(&copy.launch, here.as_ref());
        copy.set_folder(taken(linux("/home/ana")), HOME);
        assert_eq!((copy.label(), copy.linux_home.as_deref()), ("ana", None));
    }

    #[test]
    fn a_hidden_tab_takes_the_title_of_its_program_and_the_folder_of_its_shell_at_the_next_frame() {
        let mut tab = tab(launch("PowerShell", PWSH));
        let mut answers = Vec::new();
        feed(&tab, b"\x1b]9;9;C:\\Users\\ana\\src\x07");
        assert!(!tab.learn(Instant::now(), &mut answers));
        assert!(tab.folder_due);
        assert!(tab.retitle(HOME, false));
        assert_eq!((tab.label(), tab.folder_due), ("src", false));
        // Until the shell gives another one, there is nothing to take.
        assert!(!tab.retitle(HOME, false));
        // Nor if it gives the same one again.
        feed(&tab, b"\x1b]9;9;C:\\Users\\ana\\src\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(!tab.retitle(HOME, false));
        // Nor with a title that is only the path of its program, as the one
        // that PowerShell gives as an administrator: the label stays.
        feed(
            &tab,
            b"\x1b]0;Administrator: C:\\Program Files\\PowerShell\\7\\pwsh.exe\x07",
        );
        tab.learn(Instant::now(), &mut answers);
        assert!(!tab.retitle(HOME, false));
        assert_eq!((tab.label(), tab.title_due), ("src", false));
        // Another title shows, also alone.
        feed(&tab, b"\x1b]0;vim\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(tab.retitle(HOME, false));
        assert_eq!((tab.label(), tab.title_due), ("vim", false));
    }

    #[test]
    fn a_hidden_tab_tells_its_new_folder_if_the_tabs_show_them_below_their_titles() {
        let mut tab = tab(launch("PowerShell", PWSH));
        let mut answers = Vec::new();
        let mut take = |tab: &mut Tab, bytes: &[u8]| {
            feed(tab, bytes);
            tab.learn(Instant::now(), &mut answers);
        };
        let src: &[u8] = b"\x1b]9;9;C:\\Users\\ana\\src\x07";
        let web: &[u8] = b"\x1b]9;9;C:\\Users\\ana\\web\x07";
        // The title of its program goes before the name of the folder: another
        // folder changes only the line below it.
        take(&mut tab, b"\x1b]0;vim\x07");
        take(&mut tab, src);
        assert!(tab.retitle(HOME, false));
        assert_eq!((tab.label(), tab.folder()), ("vim", Some(r"~\src")));
        take(&mut tab, web);
        assert!(!tab.retitle(HOME, false));
        assert_eq!((tab.label(), tab.folder()), ("vim", Some(r"~\web")));
        take(&mut tab, src);
        assert!(tab.retitle(HOME, true));
        // So does the name that the user gave it, also for the saved session.
        tab.name = Some("work".to_owned());
        take(&mut tab, web);
        assert!(!tab.refolder(HOME, false));
        take(&mut tab, src);
        assert!(tab.refolder(HOME, true));
        assert_eq!((tab.label(), tab.folder()), ("work", Some(r"~\src")));
        // Neither the same folder again nor a title change anything then.
        take(&mut tab, b"\x1b]0;top\x07");
        take(&mut tab, src);
        assert!(!tab.retitle(HOME, true));
    }

    #[test]
    fn a_tab_asks_whether_it_works_at_the_next_frame_and_tells_it_if_it_still_does_later() {
        // The tab, whose program does not run, tells its end, and not its
        // spinner: what the spinner does says it here.
        let mut tab = tab(launch("PowerShell", PWSH));
        let mut answers = Vec::new();
        let start = Instant::now();
        let prompt = b"\x1b]133;D\x07\x1b]133;A\x07\x1b]133;B;meiga=powershell\x07";
        feed(&tab, prompt);
        feed(&tab, b"\x1b]133;C\x07");
        tab.learn(start, &mut answers);
        assert!(tab.awaits_frame() && !tab.works);
        let (_, due) = tab.update_work(true, true, start);
        let due = due.unwrap();
        assert!(due > start);
        assert!(tab.works && !tab.spinner.shows() && !tab.awaits_frame());
        // Another frame meanwhile, for what the command writes, leaves it at
        // the same moment.
        let middle = start + (due - start) / 2;
        feed(&tab, b"\x1b]0;npm run dev\x07");
        tab.learn(middle, &mut answers);
        assert_eq!(tab.update_work(true, true, middle), (false, Some(due)));
        assert!(!tab.spinner.shows());
        assert_eq!(tab.update_work(true, true, due), (false, None));
        assert!(tab.spinner.shows());
        // The end of the command hides it at the next frame.
        feed(&tab, prompt);
        tab.learn(due, &mut answers);
        assert_eq!(tab.update_work(true, true, due).1, None);
        assert!(!tab.works && !tab.spinner.shows());
    }

    #[test]
    fn a_tab_without_spinner_knows_that_it_works_for_when_the_file_turns_it_on() {
        let mut tab = tab(launch("PowerShell", PWSH));
        let start = Instant::now();
        feed(&tab, b"\x1b]7501;state=working\x07");
        // The tab that is shown: what the view says, without a wake-up.
        tab.work_due = true;
        assert_eq!(tab.update_work(false, false, start).1, None);
        assert!(tab.works);
        // Turned on, it waits as if the work started now.
        let due = tab.update_work(false, true, start).1.unwrap();
        assert_eq!(tab.update_work(false, true, due).1, None);
        assert!(tab.spinner.shows());
        // Turned off, it hides at once.
        tab.update_work(false, false, due);
        assert!(!tab.spinner.shows());
        // Another program in the tab works by itself, whatever the last one
        // said.
        tab.update_work(false, true, due);
        tab.update_work(false, true, due + (due - start));
        assert!(tab.spinner.shows());
        feed(&tab, b"\x1b]7501;state=idle\x07");
        tab.learn(due, &mut Vec::new());
        tab.rest();
        assert!(!tab.works && !tab.spinner.shows() && !tab.awaits_frame());
    }

    #[test]
    fn a_hidden_tab_takes_only_the_folder_of_its_shell_for_the_saved_session() {
        let mut tab = tab(launch("PowerShell", PWSH));
        let mut answers = Vec::new();
        let folder = |path: &str| Some(saved::Folder::Windows(path.to_owned()));
        feed(&tab, b"\x1b]0;vim\x07\x1b]9;9;C:\\Users\\ana\\src\x07");
        tab.learn(Instant::now(), &mut answers);
        assert_eq!((tab.title_due, tab.folder_due), (true, true));
        // The folder, which the label shows, without the title, which waits
        // for the next frame.
        assert!(tab.refolder(HOME, false));
        assert_eq!(
            (tab.label(), tab.title_due, tab.folder_due),
            ("src", true, false)
        );
        assert_eq!(tab.saved(None).folder, folder(r"C:\Users\ana\src"));
        // Until the shell gives another one, there is nothing to take.
        assert!(!tab.refolder(HOME, false));
        assert!(tab.retitle(HOME, false));
        assert_eq!(tab.label(), "vim");
        // While the label shows the title, another folder leaves the label,
        // but goes in the saved session.
        feed(&tab, b"\x1b]9;9;C:\\Users\\ana\\web\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(!tab.refolder(HOME, false));
        assert_eq!(
            (tab.label(), tab.saved(None).folder),
            ("vim", folder(r"C:\Users\ana\web"))
        );
        // The same folder again is nothing new.
        feed(&tab, b"\x1b]9;9;C:\\Users\\ana\\web\x07");
        tab.learn(Instant::now(), &mut answers);
        assert!(!tab.refolder(HOME, false));
        assert!(!tab.folder_due);
    }

    #[test]
    fn a_hidden_tab_takes_for_the_saved_session_also_a_folder_whose_wake_up_waits() {
        let mut tab = tab(launch("PowerShell", PWSH));
        let mut answers = Vec::new();
        // The shell gave a folder, and its reader woke the window up; but the
        // end of the session of the user came before the wake-up.
        feed(&tab, b"\x1b]9;9;C:\\Users\\ana\\src\x07");
        assert!(!tab.folder_due);
        assert!(tab.refolder(HOME, false));
        assert_eq!(
            (tab.label(), tab.saved(None).folder),
            (
                "src",
                Some(saved::Folder::Windows(r"C:\Users\ana\src".to_owned()))
            )
        );
        // The wake-up, when it comes, finds nothing more to take.
        assert!(!tab.learn(Instant::now(), &mut answers));
        assert!(!tab.folder_due);
        assert!(!tab.refolder(HOME, false));
    }

    #[test]
    fn a_copy_prefers_the_folder_that_the_shell_gave_also_before_the_frame() {
        let mut tab = tab(launch("PowerShell", PWSH));
        assert_eq!(tab.launch_here(SYSTEM), None);
        // No frame took it yet: the copy takes it now.
        feed(&tab, b"\x1b]9;9;C:\\Users\\ana\\src\x07");
        assert!(tab.take_folder_now(HOME, false));
        assert_eq!(tab.label(), "src");
        let here = tab.launch_here(SYSTEM).unwrap();
        // The session tries it first, and otherwise starts in the folder of
        // the profile.
        assert_eq!(here.preferred.as_deref(), Some(r"C:\Users\ana\src"));
        assert_eq!(here.folder, tab.launch.folder);
        assert_eq!(here.command, tab.launch.command);
        assert!(!tab.take_folder_now(HOME, false));
        // A folder of Linux is not for PowerShell.
        feed(&tab, b"\x1b]7;file://ana-pc/home/ana\x07");
        assert!(tab.take_folder_now(HOME, false));
        assert_eq!(tab.launch_here(SYSTEM), None);
        // A program that does not run runs no command.
        assert!(!tab.runs_command(false));
    }

    #[test]
    fn the_question_before_closing_says_in_how_many_tabs_a_command_runs() {
        assert_eq!(close_question(0, true), None);
        assert_eq!(close_question(0, false), None);
        assert_eq!(
            close_question(1, true).as_deref(),
            Some("A command is running in this tab. Close it?")
        );
        assert_eq!(
            close_question(1, false).as_deref(),
            Some("A command is running in one of the tabs. Close them?")
        );
        assert_eq!(
            close_question(3, false).as_deref(),
            Some("Commands are running in 3 tabs. Close them?")
        );
    }

    #[test]
    fn the_questions_are_in_the_language_of_meiga() {
        language::with(language::Language::Galician, || {
            assert_eq!(
                close_question(2, false).unwrap(),
                "Estanse a executar comandos en 2 tabs. Queres pechalas?"
            );
            assert_eq!(
                group_close_question("web", 1, 1),
                "Queres pechar o grupo \"web\" e a súa tab? Estase a executar un comando nela."
            );
        });
    }

    #[test]
    fn what_goes_to_a_tab_closes_the_settings_page_and_what_shows_on_the_bar_does_not() {
        let tab = model::Window::new('a').active().id();
        for action in [
            TabAction::New,
            TabAction::Next,
            TabAction::Activate(tab),
            TabAction::Rename(tab),
            TabAction::OpenFavorite(0),
            TabAction::Explorer,
        ] {
            assert!(action.leaves_settings(), "{action:?}");
        }
        for action in [
            TabAction::Move(tab, 0, None),
            TabAction::CloseTab(tab),
            TabAction::Menu(tab, Point::new(0, 0)),
            TabAction::SwitchMode,
            TabAction::Settings,
            TabAction::OpenConfig,
            TabAction::ToggleMaximize,
        ] {
            assert!(!action.leaves_settings(), "{action:?}");
        }
    }

    #[test]
    fn several_tabs_close_all_but_one_or_the_ones_on_its_right() {
        let mut tabs = model::Window::new('a');
        let a = tabs.active().id();
        let b = tabs.open('b');
        let c = tabs.open('c');
        assert_eq!(Several::Others(b).ids(&tabs), [a, c]);
        assert_eq!(Several::Others(a).ids(&tabs), [b, c]);
        assert_eq!(Several::ToTheRight(a).ids(&tabs), [b, c]);
        assert_eq!(Several::ToTheRight(b).ids(&tabs), [c]);
        assert!(Several::ToTheRight(c).ids(&tabs).is_empty());
        // A tab that closed meanwhile.
        let _ = tabs.close(c);
        assert!(Several::Others(c).ids(&tabs).is_empty());
    }

    /// A tab that only has its title, for the groups of the menus.
    struct Title(&'static str);

    impl Label for Title {
        fn label(&self) -> &str {
            self.0
        }
    }

    /// A window of tabs with `titles`, the first one active, and their
    /// identifiers.
    fn titled(titles: &[&'static str]) -> (model::Window<Title>, Vec<TabId>) {
        let mut tabs = model::Window::new(Title(titles[0]));
        for title in &titles[1..] {
            tabs.open(Title(title));
        }
        let ids = tabs.tabs().iter().map(model::Tab::id).collect();
        (tabs, ids)
    }

    #[test]
    fn the_keyboard_opens_the_menu_of_the_group_of_the_tab_or_of_the_nearest_one() {
        // a [b c] d [e] f
        let (mut tabs, ids) = titled(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(keyboard_group(&tabs), None);
        let first = tabs.new_group(ids[1]).unwrap();
        tabs.add_to_group(ids[2], first).unwrap();
        let second = tabs.new_group(ids[4]).unwrap();
        // a: the nearest one on its right.
        assert_eq!(keyboard_group(&tabs), Some(first));
        // In a group: its own.
        tabs.activate(ids[2]).unwrap();
        assert_eq!(keyboard_group(&tabs), Some(first));
        tabs.activate(ids[4]).unwrap();
        assert_eq!(keyboard_group(&tabs), Some(second));
        // d, between them: the one on its right.
        tabs.activate(ids[3]).unwrap();
        assert_eq!(keyboard_group(&tabs), Some(second));
        // f, after them: the one on its left.
        tabs.activate(ids[5]).unwrap();
        assert_eq!(keyboard_group(&tabs), Some(second));
    }

    #[test]
    fn the_menus_of_the_groups_go_round_with_the_side_arrows() {
        let (mut tabs, ids) = titled(&["a", "b", "c"]);
        let groups: Vec<GroupId> = ids.iter().map(|&id| tabs.new_group(id).unwrap()).collect();
        let next =
            |tabs: &model::Window<Title>, group| neighbour_group(tabs, group, Neighbour::Next);
        let previous =
            |tabs: &model::Window<Title>, group| neighbour_group(tabs, group, Neighbour::Previous);
        assert_eq!(next(&tabs, groups[0]), Some(groups[1]));
        assert_eq!(next(&tabs, groups[2]), Some(groups[0]));
        assert_eq!(previous(&tabs, groups[0]), Some(groups[2]));
        assert_eq!(previous(&tabs, groups[1]), Some(groups[0]));
        // A group that went has none; the others skip it.
        tabs.ungroup(groups[1]).unwrap();
        assert_eq!(next(&tabs, groups[1]), None);
        assert_eq!(next(&tabs, groups[0]), Some(groups[2]));
        // A group alone is its own neighbour.
        tabs.ungroup(groups[2]).unwrap();
        assert_eq!(next(&tabs, groups[0]), Some(groups[0]));
    }

    #[test]
    fn a_group_without_a_name_is_called_by_its_first_tab_in_the_menus() {
        let long = "a title that is longer than thirty characters";
        let (mut tabs, ids) = titled(&["pwsh", "logs", long, "x"]);
        let group = tabs.new_group(ids[1]).unwrap();
        let title =
            |tabs: &model::Window<Title>, group| group_title(tabs, tabs.group(group).unwrap());
        assert_eq!(title(&tabs, group), "\"logs\"");
        tabs.add_to_group(ids[2], group).unwrap();
        assert_eq!(title(&tabs, group), "\"logs\" and 1 other tab");
        tabs.add_to_group(ids[3], group).unwrap();
        assert_eq!(title(&tabs, group), "\"logs\" and 2 other tabs");
        // A name of no width, as U+200B, is none; a name, as it is.
        tabs.rename_group(group, "\u{200b}").unwrap();
        assert_eq!(title(&tabs, group), "\"logs\" and 2 other tabs");
        tabs.rename_group(group, "build").unwrap();
        assert_eq!(title(&tabs, group), "build");
        // The title of the first tab, cut to 30 clusters with an ellipsis.
        let other = tabs.new_group(ids[2]).unwrap();
        assert_eq!(title(&tabs, other), "\"a title that is longer than t…\"");
    }

    #[test]
    fn closing_a_group_always_asks_and_says_if_commands_run() {
        assert_eq!(
            group_close_question("build", 3, 0),
            "Close the group \"build\" and its 3 tabs?"
        );
        assert_eq!(
            group_close_question("", 1, 0),
            "Close the group and its tab?"
        );
        assert_eq!(
            group_close_question("\u{200b}", 2, 0),
            "Close the group and its 2 tabs?"
        );
        assert_eq!(
            group_close_question("build", 1, 1),
            "Close the group \"build\" and its tab? A command is running in it."
        );
        assert_eq!(
            group_close_question("", 3, 1),
            "Close the group and its 3 tabs? A command is running in one of them."
        );
        assert_eq!(
            group_close_question("logs", 4, 2),
            "Close the group \"logs\" and its 4 tabs? Commands are running in 2 of them."
        );
    }

    #[test]
    fn the_colours_of_the_groups_have_their_names_in_their_menu() {
        let names = GroupColor::ALL.map(color_name);
        assert_eq!(
            names,
            [
                "Blue", "Purple", "Pink", "Red", "Orange", "Yellow", "Green", "Cyan"
            ]
        );
    }

    #[test]
    fn the_colour_of_a_group_is_the_bold_one_of_its_submenu() {
        let (mut tabs, ids) = titled(&["a"]);
        let group = tabs.new_group(ids[0]).unwrap();
        for current in GroupColor::ALL {
            let entries = colour_entries(group, current, &theme::DEFAULT.ui);
            assert_eq!(entries.len(), GroupColor::ALL.len());
            for (entry, color) in entries.iter().zip(GroupColor::ALL) {
                assert!(
                    matches!(
                        entry,
                        Entry::Item { action: TabAction::RecolorGroup(of, to), enabled: true, bold, .. }
                            if *of == group && *to == color && *bold == (color == current)
                    ),
                    "{color:?} with {current:?}"
                );
            }
        }
        // Their squares have the colours that the bar has, dark or light.
        for ui in [theme::DEFAULT.ui, theme::DEFAULT_LIGHT.ui] {
            let entries = colour_entries(group, GroupColor::Blue, &ui);
            let squares: Vec<_> = entries.iter().map(Entry::color).collect();
            assert_eq!(squares, GroupColor::ALL.map(|color| Some(ui.group(color))));
        }
    }

    #[test]
    fn the_menu_of_the_profiles_has_the_favourites_after_a_separator() {
        use meiga_core::environment::Environment;

        let entries = |texts: &[&str]| {
            let texts: Vec<String> = texts.iter().map(|&text| text.to_owned()).collect();
            favorite_entries(&Favorites::new(&texts, HOME, &Environment::default()))
        };
        assert_eq!(entries(&[]), []);
        let long = format!(r"D:\{}\repos\x", "a".repeat(40));
        let item =
            |name: &str, index| Entry::item(name.to_owned(), TabAction::OpenFavorite(index), true);
        assert_eq!(
            entries(&["~/src/meiga", r"D:\", &long]),
            [
                Entry::Separator,
                item("meiga", 0).detail(r"~\src".to_owned()),
                // A root is its whole path.
                item(r"D:\", 1),
                item("x", 2).detail(format!(r"…{}\repos", "a".repeat(33))),
            ]
        );
    }

    #[test]
    fn a_group_is_found_by_its_place_among_the_groups() {
        let (mut tabs, ids) = titled(&["a", "b", "c"]);
        let first = tabs.new_group(ids[0]).unwrap();
        let second = tabs.new_group(ids[2]).unwrap();
        assert_eq!(group_index(&tabs, first), Some(0));
        assert_eq!(group_index(&tabs, second), Some(1));
        tabs.ungroup(first).unwrap();
        assert_eq!(group_index(&tabs, first), None);
        assert_eq!(group_index(&tabs, second), Some(0));
    }
}
