//! Copying the selection to the clipboard, and pasting the clipboard into
//! the program.

use std::sync::Mutex;

use meiga_core::paste::Paste;
use meiga_core::phrase;
use meiga_core::term::Scroll;
use meiga_win::clipboard;
use meiga_win::conpty::Input;
use meiga_win::window::Window;

use crate::app::TITLE;
use crate::mouse::Response;
use crate::session::{Shared, lock};

/// The most characters of the text that the question before pasting shows,
/// and the most lines.
const PREVIEW_CHARS: usize = 512;
const PREVIEW_LINES: usize = 10;

/// Copies the text of the selection of the terminal of `shared` to the
/// clipboard, and removes the selection if `clear`. Returns whether there
/// was a selection.
pub fn copy(window: &Window, shared: &Mutex<Shared>, clear: bool) -> bool {
    let text = {
        let mut shared = lock(shared);
        if !shared.terminal.has_selection() {
            return false;
        }
        let text = shared.terminal.selection_text();
        if clear {
            shared.terminal.clear_selection();
        }
        text
    };
    if let Some(text) = text {
        // If another program keeps the clipboard open, the text is not
        // copied: as in Windows Terminal, nobody is told.
        let _ = clipboard::write_text(window, &text);
    }
    true
}

/// Pastes the text of the clipboard into the program of `input`, as the
/// modes of the terminal of `shared` say. If the text has more than one
/// line and the program did not ask for bracketed paste, or if it is long,
/// it asks the user first, in a message box ([`question`]). The view goes
/// back to the screen, where the program writes. Returns whether a frame
/// has to show it, and whether it showed a message box.
pub fn paste(window: &Window, shared: &Mutex<Shared>, input: &Input) -> Response {
    // A clipboard that another program keeps open, or without text.
    let text = clipboard::read_text(window)
        .ok()
        .flatten()
        .unwrap_or_default();
    let modes = lock(shared).terminal.modes();
    let paste = Paste::new(&text, &modes);
    if paste.is_empty() {
        return Response::default();
    }
    let question = question(&paste);
    let dialog = question.is_some();
    if let Some(question) = question
        && !window.confirm(TITLE, &question)
    {
        return Response {
            dialog,
            ..Response::default()
        };
    }
    let redraw = lock(shared).terminal.scroll(Scroll::Bottom);
    let mut bytes = Vec::with_capacity(paste.text.len() + 12);
    paste.write_to(&mut bytes);
    input.write(&bytes);
    Response {
        redraw,
        dialog,
        ..Response::default()
    }
}

/// The question before pasting `paste`, if it needs one: for a text of more
/// than one line without bracketed paste, which the program may run line by
/// line; and, as in Windows Terminal, for a long text, also with bracketed
/// paste. A text that is both gets the first one.
fn question(paste: &Paste) -> Option<String> {
    let multiline = !paste.bracketed && paste.is_multiline();
    if !multiline && !paste.is_long() {
        return None;
    }
    // Its lines end with CR, except maybe the last one.
    let text = &paste.text;
    let mut preview = String::new();
    for (index, line) in text.split_terminator('\r').enumerate() {
        if index == PREVIEW_LINES || preview.chars().count() + line.chars().count() > PREVIEW_CHARS
        {
            preview.push('…');
            break;
        }
        preview.push_str(line);
        preview.push('\n');
    }
    let preview = preview.trim_end_matches('\n');
    Some(if multiline {
        let lines = text.split_terminator('\r').count();
        phrase!(
            "You are about to paste {lines} lines, and the program may run each one as a command \
             as soon as it gets it.\n\n{preview}\n\nPaste them?",
            "Vas pegar {lines} liñas, e o programa pode executar cada unha como un comando en canto a reciba.\n\n{preview}\n\nQueres pegalas?"
        )
    } else {
        let characters = text.chars().count();
        phrase!(
            "You are about to paste a long text, of {characters} characters.\n\n{preview}\n\nPaste it?",
            "Vas pegar un texto longo, de {characters} caracteres.\n\n{preview}\n\nQueres pegalo?"
        )
    })
}

#[cfg(test)]
mod tests {
    use meiga_core::paste::LONG_PASTE;

    use super::*;

    fn plain(text: &str) -> Paste {
        Paste {
            text: text.to_owned(),
            bracketed: false,
        }
    }

    #[test]
    fn the_question_counts_the_lines_and_shows_the_first_ones() {
        assert_eq!(
            question(&plain("ls\rpwd\r")).as_deref(),
            Some(
                "You are about to paste 2 lines, and the program may run each one as a command \
                 as soon as it gets it.\n\nls\npwd\n\nPaste them?"
            )
        );
        let many = "echo\r".repeat(12);
        let asked = question(&plain(&many)).unwrap_or_default();
        assert!(
            asked.starts_with("You are about to paste 12 lines,"),
            "{asked}"
        );
        assert!(
            asked.contains(&format!("{}…\n\nPaste them?", "echo\n".repeat(10))),
            "{asked}"
        );
        let long = format!("{}\r{}", "a".repeat(600), "b");
        let asked = question(&plain(&long)).unwrap_or_default();
        assert!(asked.contains("\n\n…\n\nPaste them?"), "{asked}");
    }

    #[test]
    fn a_long_text_asks_too_also_with_bracketed_paste() {
        assert_eq!(question(&plain(&"a".repeat(LONG_PASTE))), None);
        let long = Paste {
            text: format!("{}\r{}", "b".repeat(LONG_PASTE), "c"),
            bracketed: true,
        };
        let asked = question(&long).unwrap_or_default();
        assert!(
            asked.starts_with("You are about to paste a long text, of 5122 characters.\n\n…"),
            "{asked}"
        );
        assert!(asked.ends_with("\n\nPaste it?"), "{asked}");
        // Without bracketed paste, its lines are what matters.
        let asked = question(&Paste {
            bracketed: false,
            ..long
        })
        .unwrap_or_default();
        assert!(
            asked.starts_with("You are about to paste 2 lines,"),
            "{asked}"
        );
        assert_eq!(question(&plain("ls")), None);
    }
}
