#![no_main]

//! What a paste sends (subphase 8.7, ADR 0058): whatever the clipboard has,
//! no control character but the tab and CR, so that it cannot send a key
//! such as Esc nor end a bracketed paste before its time, and no Enter
//! that the clipboard did not have.

use libfuzzer_sys::fuzz_target;
use meiga_core::paste::Paste;
use meiga_core::term::Modes;
use meiga_fuzz::run;

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        // The first byte says whether the program asked for bracketed
        // paste; the rest is the clipboard.
        let Some((&flags, clipboard)) = data.split_first() else {
            return;
        };
        let clipboard = String::from_utf8_lossy(clipboard);
        let modes = Modes {
            bracketed_paste: flags & 1 != 0,
            ..Modes::default()
        };
        let paste = Paste::new(&clipboard, &modes);
        assert_eq!(paste.bracketed, modes.bracketed_paste);
        assert!(
            !paste
                .text
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\t' | '\r')),
            "{paste:?}"
        );
        let ends = clipboard.matches(['\r', '\n']).count();
        assert!(paste.text.matches('\r').count() <= ends, "{paste:?}");
        let mut out = Vec::new();
        paste.write_to(&mut out);
        let text = if paste.bracketed {
            out.strip_prefix(b"\x1b[200~")
                .and_then(|out| out.strip_suffix(b"\x1b[201~"))
                .expect("the marks of the bracketed paste")
        } else {
            &out
        };
        assert_eq!(text, paste.text.as_bytes());
    });
});
