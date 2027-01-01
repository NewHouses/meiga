//! The terminal of `alacritty_terminal` as the parser sees it: it passes
//! the actions of the output to it, and when the program leaves the
//! alternate screen, or resets the terminal, it gives back the primary
//! screen that a resize set aside ([`super::resize`]).
//!
//! It has to be there at the moment the program leaves the alternate
//! screen: the output that comes after it, in the same read or in the same
//! synchronized update (`?2026`), already goes to the primary screen.
//!
//! It also keeps the view of the history where it is when a scrolling
//! region that starts below the first row of the screen scrolls: its rows do
//! not go into the history, but `alacritty_terminal` moves the view up as if
//! they did.
//!
//! And the title of the program, and the ones that it saves, go to the
//! terminal, which keeps them ([`super::title`]), and not to
//! `alacritty_terminal`, which empties them on a reset.
//!
//! win32-input-mode (`?9001`), which ConPTY turns on when it starts and
//! again after each reset, so that meiga sends it whole key events
//! ([`crate::input`]), is followed here too: `alacritty_terminal` ignores
//! it. `vte` gives it here in its order, with the other modes and the reset
//! (ADR 0032). So are the flags of the kitty keyboard protocol, which the
//! programs ask for ([`super::keyboard`]).
//!
//! And so is what the programs ask about the theme, which only meiga knows
//! (subphase 10.2, ADR 0067): whether it is dark or light (`CSI ? 996 n`),
//! and that it tells them when it changes (`?2031`), which the terminal does
//! ([`super::Terminal::set_theme`]).
//!
//! The reset also drops what the programs said of their work
//! ([`super::work`]), which the scanner reads.

use std::sync::Mutex;

use alacritty_terminal::grid::{Dimensions, Grid, Scroll};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Term, TermMode};
use alacritty_terminal::vte::ansi::cursor_icon::CursorIcon;
use alacritty_terminal::vte::ansi::{
    Attr, CharsetIndex, ClearMode, CursorShape, CursorStyle, Handler, Hyperlink, KeyboardModes,
    KeyboardModesApplyBehavior, LineClearMode, Mode, ModifyOtherKeys, NamedPrivateMode,
    PrivateMode, Rgb, ScpCharPath, ScpUpdateMode, StandardCharset, TabulationClearMode,
};

use super::cluster::{self, Run};
use super::keyboard::{self, Keyboard};
use super::title::Titles;
use super::work::Statuses;
use super::{Listener, Pending, link, lock, resize, scheme_report};
use crate::color::Palette;

/// The private mode of win32-input-mode.
const WIN32_INPUT_MODE: u16 = 9001;

/// The private mode of a program that wants to know when the theme changes.
const SCHEME_REPORTS: u16 = 2031;

/// The question of a program that wants to know whether the theme is dark
/// or light, which [`super::limit`] passes on without its `?`.
const SCHEME_QUESTION: usize = 996;

/// `?1049`: the alternate screen, which also saves and gives back the
/// cursor.
const ALTERNATE_SCREEN: PrivateMode =
    PrivateMode::Named(NamedPrivateMode::SwapScreenAndSetRestoreCursor);

/// `?7`: autowrap.
const AUTOWRAP: PrivateMode = PrivateMode::Named(NamedPrivateMode::LineWrap);

/// What ConPTY shows for SUB: ␦, the symbol for substitute form two.
const SUBSTITUTE: char = '\u{2426}';

/// The terminal, and the primary screen that a resize set aside while the
/// alternate one is shown, with what the terminal keeps of the program.
pub(super) struct Hooked<'a> {
    pub term: &'a mut Term<Listener>,
    pub primary: &'a mut Option<Grid<Cell>>,
    /// The scrolling region of the program starts below the first row of the
    /// screen. `alacritty_terminal` does not tell where it starts: it is
    /// followed here.
    pub region_below_top: &'a mut bool,
    /// The title of the program, and the ones that it saved.
    pub titles: &'a mut Titles,
    /// What the programs said of their work.
    pub statuses: &'a mut Statuses,
    /// win32-input-mode is on.
    pub win32_input: &'a mut bool,
    /// What the program asked for with the kitty keyboard protocol.
    pub keyboard: &'a mut Keyboard,
    /// The program wants to know when the theme changes.
    pub scheme_reports: &'a mut bool,
    /// The colours of the theme.
    pub theme: &'a Palette,
    /// Where the answers for the program wait, in order, also the ones of
    /// `alacritty_terminal` ([`Listener`]).
    pub pending: &'a Mutex<Pending>,
    /// The program wrote a character or a new line, which the terminal
    /// clears at each mark B, where the command line of a prompt starts.
    pub written: &'a mut bool,
    /// The run of characters that the output is writing, which any other
    /// action ends.
    pub run: &'a mut Run,
    /// The most lines of history that the terminal keeps.
    pub history_size: usize,
    /// How many rows went out of the top of the screen
    /// ([`super::Terminal::take_scrolled`]).
    pub scrolled: &'a mut usize,
}

impl Hooked<'_> {
    /// How far above the screen the view of the history is, if an action
    /// that scrolls from a row below the first one, `below_top`, could move
    /// it.
    #[inline]
    fn view_to_keep(&self, below_top: bool) -> Option<usize> {
        if !below_top {
            return None;
        }
        let offset = self.term.grid().display_offset();
        (offset != 0).then_some(offset)
    }

    /// Puts the view back at `view`, if the action moved it.
    #[inline]
    fn keep_view(&mut self, view: Option<usize>) {
        let Some(offset) = view else {
            return;
        };
        let moved = self.term.grid().display_offset();
        if moved != offset {
            // Both are at most MAX_SCROLLBACK_LINES: they fit in an i32.
            self.term
                .scroll_display(Scroll::Delta(offset as i32 - moved as i32));
        }
    }

    /// Follows the scrolling region that `alacritty_terminal` sets from the
    /// row `top`, where the first one is 1, to `bottom`, or to the last row:
    /// it ignores it if `top` is not above that row.
    #[inline]
    fn follow_region(&mut self, top: usize, bottom: Option<usize>) {
        if top < bottom.unwrap_or_else(|| self.term.screen_lines()) {
            *self.region_below_top = top > 1;
        }
    }

    /// DECCOLM (`?3h` and `?3l`): `alacritty_terminal` keeps the columns,
    /// but it clears the screen and sets the region to the whole screen, as
    /// `CSI 1 r`, inside the terminal, without this handler.
    #[inline]
    fn follow_column_mode(&mut self, mode: PrivateMode) {
        if matches!(mode, PrivateMode::Named(NamedPrivateMode::ColumnMode)) {
            self.follow_region(1, None);
        }
    }

    /// Drops the wrap that `alacritty_terminal` leaves pending after a
    /// character written in the last column without autowrap, which ConPTY
    /// does not have: without autowrap, only one that DECRC or `?1049l`
    /// gave back is pending in ConPTY, as `?7l` drops any.
    #[inline]
    fn drop_stray_wrap(&mut self) {
        if !self.term.mode().contains(TermMode::LINE_WRAP) && !self.run.restored_wrap {
            self.term.grid_mut().cursor.input_needs_wrap = false;
        }
    }

    /// The row that a line feed leaves no longer goes on in the next one, as
    /// in ConPTY and Windows Terminal (`AdaptDispatch::_DoLineFeed`): the
    /// copy and a new width do not join what the program separated
    /// (subphase 8.6). `alacritty_terminal` keeps it: only the wrapping of
    /// the text marks a row, with `WRAPLINE` on its last cell, and it never
    /// comes through this handler. The cell is read first: a mutable index
    /// counts the whole row as written, and `alacritty_terminal` clears all
    /// of it each time that it uses the row again: an output of short rows
    /// took 50 % longer (the benchmark of the scanner).
    #[inline]
    fn unwrap_cursor_row(&mut self) {
        let grid = self.term.grid_mut();
        let last = Column(grid.columns() - 1);
        let line = grid.cursor.point.line;
        if grid[line][last].flags.contains(Flags::WRAPLINE) {
            grid[line][last].flags.remove(Flags::WRAPLINE);
        }
    }

    /// Counts a line feed that scrolls the whole screen: on its last row,
    /// with all of it as the scrolling region. The end of the region is not
    /// known here: with one that ends before the last row, a line feed there
    /// is counted, although it does nothing.
    #[inline]
    fn count_scrolled(&mut self) {
        let grid = self.term.grid();
        if !*self.region_below_top && grid.cursor.point.line == grid.bottommost_line() {
            *self.scrolled = self.scrolled.saturating_add(1);
        }
    }

    /// The primary screen has nothing, as an erased one, and no history.
    fn blank_without_history(&self) -> bool {
        let grid = self.term.grid();
        !self.term.mode().contains(TermMode::ALT_SCREEN)
            && grid.history_size() == 0
            && (0..grid.screen_lines() as i32).all(|line| grid[Line(line)].is_clear())
    }

    /// Leaves the cursor only the colours of its rendition, as ConPTY, which
    /// makes a new alternate screen with the attributes that it erases with
    /// (`SetStandardErase`): neither the other attributes of SGR nor the
    /// hyperlink, but the colour of the underlines too.
    #[inline]
    fn keep_only_colours(&mut self) {
        for attribute in [
            Attr::CancelBoldDim,
            Attr::CancelItalic,
            Attr::CancelUnderline,
            Attr::CancelReverse,
            Attr::CancelHidden,
            Attr::CancelStrike,
        ] {
            <Term<Listener> as Handler>::terminal_attribute(self.term, attribute);
        }
        <Term<Listener> as Handler>::set_hyperlink(self.term, None);
    }

    /// The flags of the kitty keyboard protocol of the screen that is shown.
    #[inline]
    fn keyboard_flags(&mut self) -> &mut keyboard::Flags {
        let alternate = self.term.mode().contains(TermMode::ALT_SCREEN);
        self.keyboard.of_mut(alternate)
    }
}

/// The methods of [`Handler`] that only pass the action to the terminal, and
/// end the run of characters.
macro_rules! pass {
    ($(fn $name:ident(&mut self $(, $argument:ident: $type:ty)*);)*) => {
        $(
            #[inline]
            fn $name(&mut self $(, $argument: $type)*) {
                self.run.end();
                <Term<Listener> as Handler>::$name(self.term $(, $argument)*);
            }
        )*
    };
}

// A method that Handler adds in a new version would do nothing here, without
// any error: the lint asks for all of them.
#[deny(clippy::missing_trait_methods)]
impl Handler for Hooked<'_> {
    pass! {
        fn set_cursor_style(&mut self, style: Option<CursorStyle>);
        fn set_cursor_shape(&mut self, shape: CursorShape);
        fn goto(&mut self, line: i32, column: usize);
        fn goto_line(&mut self, line: i32);
        fn goto_col(&mut self, column: usize);
        fn insert_blank(&mut self, count: usize);
        fn move_up(&mut self, rows: usize);
        fn move_down(&mut self, rows: usize);
        fn identify_terminal(&mut self, intermediate: Option<char>);
        fn move_forward(&mut self, columns: usize);
        fn move_backward(&mut self, columns: usize);
        fn move_down_and_cr(&mut self, rows: usize);
        fn move_up_and_cr(&mut self, rows: usize);
        fn backspace(&mut self);
        fn carriage_return(&mut self);
        fn bell(&mut self);
        fn set_horizontal_tabstop(&mut self);
        fn scroll_down(&mut self, rows: usize);
        fn insert_blank_lines(&mut self, count: usize);
        fn erase_chars(&mut self, count: usize);
        fn delete_chars(&mut self, count: usize);
        fn move_backward_tabs(&mut self, count: u16);
        fn move_forward_tabs(&mut self, count: u16);
        fn clear_line(&mut self, mode: LineClearMode);
        fn clear_tabs(&mut self, mode: TabulationClearMode);
        fn set_tabs(&mut self, interval: u16);
        fn reverse_index(&mut self);
        fn terminal_attribute(&mut self, attribute: Attr);
        fn set_mode(&mut self, mode: Mode);
        fn unset_mode(&mut self, mode: Mode);
        fn report_mode(&mut self, mode: Mode);
        fn set_keypad_application_mode(&mut self);
        fn unset_keypad_application_mode(&mut self);
        fn configure_charset(&mut self, index: CharsetIndex, charset: StandardCharset);
        fn set_color(&mut self, index: usize, color: Rgb);
        fn dynamic_color_sequence(&mut self, prefix: String, index: usize, terminator: &str);
        fn reset_color(&mut self, index: usize);
        fn clipboard_store(&mut self, clipboard: u8, base64: &[u8]);
        fn clipboard_load(&mut self, clipboard: u8, terminator: &str);
        fn decaln(&mut self);
        fn text_area_size_pixels(&mut self);
        fn text_area_size_chars(&mut self);
        fn set_mouse_cursor_icon(&mut self, icon: CursorIcon);
        fn set_modify_other_keys(&mut self, mode: ModifyOtherKeys);
        fn report_modify_other_keys(&mut self);
        fn set_scp(&mut self, path: ScpCharPath, update: ScpUpdateMode);
    }

    /// DSR: the program asks for the status, or where the cursor is; or,
    /// with `CSI ? 996 n`, whether the theme is dark or light.
    #[inline]
    fn device_status(&mut self, kind: usize) {
        self.run.end();
        if kind == SCHEME_QUESTION {
            lock(self.pending).respond(scheme_report(self.theme));
        } else {
            <Term<Listener> as Handler>::device_status(self.term, kind);
        }
    }

    /// DECRQM, `CSI ? mode $ p`: the program asks whether a mode is on, and
    /// so whether the terminal has it. `alacritty_terminal` has no reports of
    /// the theme.
    #[inline]
    fn report_private_mode(&mut self, mode: PrivateMode) {
        self.run.end();
        if mode == PrivateMode::Unknown(SCHEME_REPORTS) {
            let answer = if *self.scheme_reports {
                "\x1b[?2031;1$y"
            } else {
                "\x1b[?2031;2$y"
            };
            lock(self.pending).respond(answer);
        } else {
            <Term<Listener> as Handler>::report_private_mode(self.term, mode);
        }
    }

    /// `CSI ? u`: the program asks for the flags of the kitty keyboard
    /// protocol, which is also how it learns that the terminal has it. The
    /// answer goes in the order of the questions: a program that asks for
    /// the device attributes after it knows with their answer that there is
    /// no other one to wait for.
    #[inline]
    fn report_keyboard_mode(&mut self) {
        self.run.end();
        let answer = if self.keyboard_flags().disambiguate() {
            "\x1b[?1u"
        } else {
            "\x1b[?0u"
        };
        lock(self.pending).respond(answer);
    }

    /// `CSI > flags u`: the program saves the flags, and puts others.
    #[inline]
    fn push_keyboard_mode(&mut self, flags: KeyboardModes) {
        self.run.end();
        self.keyboard_flags().push(flags);
    }

    /// `CSI < count u`: the program gives back the flags that it saved.
    #[inline]
    fn pop_keyboard_modes(&mut self, count: u16) {
        self.run.end();
        self.keyboard_flags().pop(count);
    }

    /// `CSI = flags ; behavior u`: the program changes the flags in use.
    #[inline]
    fn set_keyboard_mode(&mut self, flags: KeyboardModes, behavior: KeyboardModesApplyBehavior) {
        self.run.end();
        self.keyboard_flags().set(flags, behavior);
    }

    /// OSC 0 and 2: the title of the tab.
    #[inline]
    fn set_title(&mut self, title: Option<String>) {
        self.run.end();
        self.titles.set(title);
    }

    /// OSC 8: the link of the characters that come after it, or none, within
    /// the limits of VTE ([`link::within_limits`]).
    #[inline]
    fn set_hyperlink(&mut self, hyperlink: Option<Hyperlink>) {
        self.run.end();
        <Term<Listener> as Handler>::set_hyperlink(self.term, link::within_limits(hyperlink));
    }

    /// `CSI 22 t`: the program saves its title.
    #[inline]
    fn push_title(&mut self) {
        self.run.end();
        self.titles.push();
    }

    /// `CSI 23 t`: the program gives again the last title that it saved.
    #[inline]
    fn pop_title(&mut self) {
        self.run.end();
        self.titles.pop();
    }

    /// A character. After the last column, it goes to the next row, which
    /// scrolls the region at its bottom. It joins the cluster before it, or
    /// starts one, with the cells that ConPTY gives it, in the run that goes
    /// on ([`cluster`]).
    #[inline]
    fn input(&mut self, c: char) {
        *self.written = true;
        let view = self.view_to_keep(*self.region_below_top);
        cluster::write(self.term, self.run, c);
        self.keep_view(view);
    }

    /// SUB: as ConPTY, ␦ in a run of its own, which ends any other one
    /// before and after it. `alacritty_terminal` shows nothing.
    #[inline]
    fn substitute(&mut self) {
        self.run.end();
        self.input(SUBSTITUTE);
        self.run.end();
    }

    /// A tab after the last column goes to the next row, like a character.
    #[inline]
    fn put_tab(&mut self, count: u16) {
        self.run.end();
        *self.written = true;
        let view = self.view_to_keep(*self.region_below_top);
        <Term<Listener> as Handler>::put_tab(self.term, count);
        self.keep_view(view);
    }

    /// LF, VT, FF, `ESC D` and `ESC E`: at the bottom of the region, it
    /// scrolls. The row that it leaves no longer goes on in the next one.
    #[inline]
    fn linefeed(&mut self) {
        self.run.end();
        *self.written = true;
        self.unwrap_cursor_row();
        self.count_scrolled();
        let view = self.view_to_keep(*self.region_below_top);
        <Term<Listener> as Handler>::linefeed(self.term);
        self.keep_view(view);
    }

    /// A line feed and, in the mode `LNM`, a carriage return. The parser
    /// does not use it.
    #[inline]
    fn newline(&mut self) {
        self.run.end();
        *self.written = true;
        self.unwrap_cursor_row();
        self.count_scrolled();
        let view = self.view_to_keep(*self.region_below_top);
        <Term<Listener> as Handler>::newline(self.term);
        self.keep_view(view);
    }

    /// `CSI 2 J`, on the primary screen, moves its rows, up to the last one
    /// with something, into the history, and erases the screen. On a screen
    /// without anything, and without history, `alacritty_terminal` would move
    /// one blank row there, and reserve the first block of the history: its
    /// search for the last row with something stops on the first one.
    /// ConPTY and Windows Terminal move nothing, and the ConPTY of Windows
    /// writes it at the start of each tab: then, for that moment, the
    /// terminal keeps no history, and the blank row goes away instead
    /// (subphase 8.6). The other ways of erasing pass to the terminal.
    #[inline]
    fn clear_screen(&mut self, mode: ClearMode) {
        self.run.end();
        let blank = matches!(mode, ClearMode::All) && self.blank_without_history();
        if blank {
            self.term.grid_mut().update_history(0);
        }
        <Term<Listener> as Handler>::clear_screen(self.term, mode);
        if blank {
            self.term.grid_mut().update_history(self.history_size);
        }
    }

    /// `CSI n S`: the region scrolls up `rows` rows.
    #[inline]
    fn scroll_up(&mut self, rows: usize) {
        self.run.end();
        let view = self.view_to_keep(*self.region_below_top);
        <Term<Listener> as Handler>::scroll_up(self.term, rows);
        self.keep_view(view);
    }

    /// `CSI n M`: the rows of the region below the cursor move up, from the
    /// row of the cursor.
    #[inline]
    fn delete_lines(&mut self, count: usize) {
        self.run.end();
        let view = self.view_to_keep(self.term.grid().cursor.point.line.0 != 0);
        <Term<Listener> as Handler>::delete_lines(self.term, count);
        self.keep_view(view);
    }

    /// `CSI top ; bottom r`: the scrolling region, from the row `top`, where
    /// the first one is 1.
    #[inline]
    fn set_scrolling_region(&mut self, top: usize, bottom: Option<usize>) {
        self.run.end();
        <Term<Listener> as Handler>::set_scrolling_region(self.term, top, bottom);
        self.follow_region(top, bottom);
    }

    /// DECSC (`ESC 7`) and `CSI s`: the cursor also saves the character set
    /// that maps the characters, one for each screen, as ConPTY, and not a
    /// wrap that only `alacritty_terminal` leaves pending.
    #[inline]
    fn save_cursor_position(&mut self) {
        self.run.end();
        self.drop_stray_wrap();
        let alternate = self.term.mode().contains(TermMode::ALT_SCREEN);
        self.run.save_charset(alternate);
        <Term<Listener> as Handler>::save_cursor_position(self.term);
    }

    /// DECRC (`ESC 8`) and `CSI u`: the cursor gives back the character set
    /// that it saved in this screen, as ConPTY, also to
    /// `alacritty_terminal`, which maps the characters with it too; and the
    /// wrap that it saved stays pending, also without autowrap, as in
    /// ConPTY.
    #[inline]
    fn restore_cursor_position(&mut self) {
        self.run.end();
        let alternate = self.term.mode().contains(TermMode::ALT_SCREEN);
        <Term<Listener> as Handler>::restore_cursor_position(self.term);
        let charset = self.run.restore_charset(alternate);
        <Term<Listener> as Handler>::set_active_charset(self.term, charset);
        self.run.restored_wrap = self.term.grid().cursor.input_needs_wrap;
    }

    /// `?3h` is DECCOLM, which also sets the scrolling region. `?1049h`
    /// saves the character set of the primary screen, as DECSC, and not a
    /// wrap that only `alacritty_terminal` leaves pending; on the alternate
    /// one, where `alacritty_terminal` does nothing, it saves the cursor
    /// there, as DECSC, and clears the screen, as ConPTY, which makes a new
    /// one. Either way, the cursor of the alternate screen has no wrap
    /// pending, and only the colours of its rendition, as in ConPTY. `?7h`
    /// drops a wrap that only `alacritty_terminal` leaves pending, after a
    /// character written in the last column without autowrap, which ConPTY
    /// never delays then; one that DECRC gave back stays. `?9001h` turns
    /// win32-input-mode on, and `?2031h`, the reports of the theme.
    #[inline]
    fn set_private_mode(&mut self, mode: PrivateMode) {
        self.run.end();
        if mode == ALTERNATE_SCREEN {
            if self.term.mode().contains(TermMode::ALT_SCREEN) {
                self.save_cursor_position();
                <Term<Listener> as Handler>::clear_screen(self.term, ClearMode::All);
            } else {
                self.drop_stray_wrap();
                self.run.save_charset(false);
            }
        }
        if mode == AUTOWRAP {
            self.drop_stray_wrap();
        }
        <Term<Listener> as Handler>::set_private_mode(self.term, mode);
        if mode == ALTERNATE_SCREEN {
            self.term.grid_mut().cursor.input_needs_wrap = false;
            self.keep_only_colours();
        }
        self.follow_column_mode(mode);
        match mode {
            PrivateMode::Unknown(WIN32_INPUT_MODE) => *self.win32_input = true,
            PrivateMode::Unknown(SCHEME_REPORTS) => *self.scheme_reports = true,
            _ => {}
        }
    }

    /// `?3l` is DECCOLM, as `?3h`. `?1049l`: back to the primary screen,
    /// with the size of the terminal, and with the character set and the
    /// wrap that it saved, as DECRC, also when the primary screen comes back
    /// from where a resize set it aside; on the primary one, where
    /// `alacritty_terminal` does nothing, it gives the cursor back, as
    /// DECRC, as ConPTY. A new size also resets the scrolling region. The
    /// flags of the keyboard of the alternate screen go with it. `?7l`
    /// drops a pending wrap, as ConPTY. `?9001l` turns win32-input-mode off,
    /// and `?2031l`, the reports of the theme.
    #[inline]
    fn unset_private_mode(&mut self, mode: PrivateMode) {
        self.run.end();
        let alternate = self.term.mode().contains(TermMode::ALT_SCREEN);
        if mode == ALTERNATE_SCREEN && !alternate {
            self.restore_cursor_position();
        }
        <Term<Listener> as Handler>::unset_private_mode(self.term, mode);
        if mode == ALTERNATE_SCREEN && alternate {
            let charset = self.run.restore_charset(false);
            <Term<Listener> as Handler>::set_active_charset(self.term, charset);
            self.keyboard.leave_alternate();
        }
        if mode == AUTOWRAP {
            self.term.grid_mut().cursor.input_needs_wrap = false;
        }
        self.follow_column_mode(mode);
        match mode {
            PrivateMode::Unknown(WIN32_INPUT_MODE) => *self.win32_input = false,
            PrivateMode::Unknown(SCHEME_REPORTS) => *self.scheme_reports = false,
            _ => {}
        }
        if !self.term.mode().contains(TermMode::ALT_SCREEN)
            && let Some(primary) = self.primary.take()
            && resize::bring_back_primary(self.term, primary)
        {
            *self.region_below_top = false;
        }
        if mode == ALTERNATE_SCREEN && alternate {
            self.run.restored_wrap = self.term.grid().cursor.input_needs_wrap;
        }
    }

    /// SI and SO: the character set that maps the characters, which
    /// `alacritty_terminal` keeps to itself, followed for [`cluster`].
    #[inline]
    fn set_active_charset(&mut self, index: CharsetIndex) {
        self.run.end();
        self.run.set_charset(index);
        <Term<Listener> as Handler>::set_active_charset(self.term, index);
    }

    /// `ESC c`: the reset also leaves the alternate screen, and empties the
    /// primary one, history included. The scrolling region is the whole
    /// screen again, and win32-input-mode and the reports of the theme are
    /// off, as every mode, and so are the flags of the keyboard, also the
    /// ones that programs saved; the character set that maps the characters
    /// is G0 again, also the one that the cursor saved in each screen. What
    /// the programs said of their work goes, as its protocol asks (ADR 0068).
    /// The title, and the ones that the program saved, stay. The command line
    /// of the last prompt is not where it was.
    #[inline]
    fn reset_state(&mut self) {
        self.run.end();
        self.run.reset_charsets();
        <Term<Listener> as Handler>::reset_state(self.term);
        *self.region_below_top = false;
        *self.win32_input = false;
        *self.scheme_reports = false;
        *self.keyboard = Keyboard::default();
        self.statuses.clear();
        *self.written = true;
        if self.primary.take().is_some() {
            resize::new_primary(self.term, self.history_size);
        }
    }
}
