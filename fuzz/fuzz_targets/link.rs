#![no_main]

//! The links of the output (subphase 8.7, ADR 0058). Neither a link that
//! opens nor what meiga shows of one can have a character that hides what
//! it says, and a link that opens in the browser cannot take apart the
//! command line of the program that opens it either. A path opens only on
//! this computer, with a drive letter, or in WSL.

use libfuzzer_sys::fuzz_target;
use meiga_core::link::{self, Target};
use meiga_fuzz::run;

/// Whether `c` can hide what a text says: a control character, or one that
/// changes the direction of the text.
fn hides(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Whether `path` is one of this computer with a drive letter (`C:\…`) or
/// one of WSL (`\\wsl$\…`, `\\wsl.localhost\…`).
fn local(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    matches!(path.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic())
        || lower.starts_with(r"\\wsl$\")
        || lower.starts_with(r"\\wsl.localhost\")
}

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let Ok(uri) = std::str::from_utf8(data) else {
            return;
        };
        assert!(!link::shown(uri).chars().any(hides));
        let host = link::web_host(uri);
        if let Some(host) = &host {
            assert!(
                uri.get(host.clone()).is_some_and(|host| !host.is_empty()),
                "{host:?}"
            );
        }
        match link::target(uri) {
            Ok(Target::Web(web)) => {
                assert_eq!(web, uri);
                assert!(
                    !uri.chars()
                        .any(|c| hides(c) || c.is_whitespace() || c == '"')
                );
                let host = host.expect("the host of a web link");
                assert!(!uri[host].contains('%'));
            }
            Ok(Target::File(path)) => {
                assert!(!path.chars().any(hides) && !path.contains('/'), "{path:?}");
                assert!(local(&path), "{path:?}");
            }
            Err(_) => {}
        }
        if let Some(extension) = link::extension(uri) {
            assert!(extension.len() > 1 && link::trimmed(uri).ends_with(extension));
        }
        let _ = link::in_pathext(
            uri,
            ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC;.CPL",
        );
    });
});
