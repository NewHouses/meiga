//! The links of the output, OSC 8 (subphase 8.5, ADR 0056): what a link
//! opens, if meiga opens it. As in Windows Terminal, `http` and `https` go
//! to the default browser, with the URI as the program wrote it, and `file`
//! opens a path of this computer, with a drive letter, or one of WSL; but
//! unlike it, no other scheme opens, not even after asking, and a URI with
//! a space, a quote, a control character or one that changes the direction
//! of the text, which could take apart the command line of the program that
//! opens it, or hide what it says, does not open either.
//!
//! A `file:` URI becomes a path here, and not with `PathCreateFromUrlW`, as
//! in Windows Terminal: only its forms with a drive letter, as Windows
//! takes them (`file:///C:/…`, `file://localhost/C:/…`, `file:/C:/…`,
//! `file:C:/…` and `file://C:/…`), and the ones of WSL
//! (`file://wsl$/…` and `file://wsl.localhost/…`). Its query and its
//! fragment are not part of the path, as RFC 3986 says: `PathCreateFromUrlW`
//! keeps the fragment, so `#` names another file. The bytes of its
//! percent-encoding have to be UTF-8, and cannot give characters that hide
//! what the path says either.

use std::ops::Range;

/// What a link opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A web page, in the default browser: the URI, as the program wrote it.
    Web(String),
    /// A file or a folder, as a double click in the Explorer opens it: its
    /// path, from a `file:` URI.
    File(String),
}

/// Why a link does not open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Its scheme is not `http`, `https` or `file`, or it has none.
    Scheme,
    /// A `file:` URI whose path is not one of this computer with a drive
    /// letter, nor one of WSL.
    Place,
    /// It has a space, a quote or a control character, or it is not well
    /// formed: an `http` URI without `//` or without a host, or with a
    /// percent-encoding in its host; or a percent-encoding that is not of
    /// UTF-8.
    Malformed,
}

/// What the link to `uri` opens, or why it does not open.
pub fn target(uri: &str) -> Result<Target, Refusal> {
    if !safe(uri) {
        return Err(Refusal::Malformed);
    }
    let (scheme, rest) = scheme(uri).ok_or(Refusal::Scheme)?;
    if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") {
        // The tooltip shows the host where the browser goes: a link
        // without one, or with one that the browser would decode first,
        // does not open.
        let host = web_host(uri).ok_or(Refusal::Malformed)?;
        if uri[host].contains('%') {
            return Err(Refusal::Malformed);
        }
        return Ok(Target::Web(uri.to_owned()));
    }
    if scheme.eq_ignore_ascii_case("file") {
        return file_path(rest).map(Target::File);
    }
    Err(Refusal::Scheme)
}

/// Whether `uri` has none of the characters that could take apart the
/// command line of the program that opens it, or hide what it says: the
/// control characters, the spaces, the double quote, and the ones that
/// change the direction of the text ([`hides`]).
fn safe(uri: &str) -> bool {
    !uri.chars()
        .any(|c| hides(c) || c.is_whitespace() || c == '"')
}

/// Whether `c` can hide what a text says: a control character (C0, DEL and
/// C1), or one that changes the direction of the text (U+061C, U+200E,
/// U+200F, U+202A–U+202E and U+2066–U+2069), as U+202E, with which
/// `a\u{202e}txt.exe` shows as `aexe.txt`.
fn hides(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// `uri` as meiga shows it, in a tooltip or in a message box: each
/// character that could hide what it says (`hides`) as U+FFFD (`�`).
pub fn shown(uri: &str) -> String {
    uri.chars()
        .map(|c| {
            if hides(c) {
                char::REPLACEMENT_CHARACTER
            } else {
                c
            }
        })
        .collect()
}

/// The scheme of `uri` and what follows its colon, if it has one: a letter,
/// and letters, digits, `+`, `-` or `.` (RFC 3986).
fn scheme(uri: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = uri.split_once(':')?;
    let mut chars = scheme.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    valid.then_some((scheme, rest))
}

/// The path of Windows of a `file:` URI, of which `rest` is what follows
/// `file:`.
fn file_path(rest: &str) -> Result<String, Refusal> {
    // The query and the fragment are not part of the path.
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let (host, path) = match rest.strip_prefix("//") {
        Some(after) => {
            let end = after.find(['/', '\\']).unwrap_or(after.len());
            let (host, path) = after.split_at(end);
            // `file://C:/…`: a drive letter where the host goes, as Windows
            // takes it.
            if is_drive(host.as_bytes()) {
                ("", after)
            } else {
                (host, path)
            }
        }
        None => ("", rest),
    };
    let decoded = decode(path)?;
    if host.eq_ignore_ascii_case("wsl$") || host.eq_ignore_ascii_case("wsl.localhost") {
        // The distribution and its path: `\\wsl$\Ubuntu\home`.
        if decoded.len() < 2 || !decoded.starts_with(['/', '\\']) {
            return Err(Refusal::Place);
        }
        return Ok(format!("\\\\{host}{}", decoded.replace('/', "\\")));
    }
    if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
        return Err(Refusal::Place);
    }
    // A drive letter, a colon and a slash, after the slash of the URI, if
    // it has one: an absolute path, and not one relative to the folder of a
    // drive, as `C:x`.
    let path = decoded.strip_prefix(['/', '\\']).unwrap_or(&decoded);
    let bytes = path.as_bytes();
    if !(bytes.len() >= 3 && is_drive(&bytes[..2]) && matches!(bytes[2], b'/' | b'\\')) {
        return Err(Refusal::Place);
    }
    Ok(path.replace('/', "\\"))
}

/// Whether `bytes` are a drive letter and its colon.
fn is_drive(bytes: &[u8]) -> bool {
    matches!(bytes, [letter, b':'] if letter.is_ascii_alphabetic())
}

/// `text` without its percent-encoding, whose bytes have to be of UTF-8,
/// and without characters that hide what it says ([`hides`]).
fn decode(text: &str) -> Result<String, Refusal> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        if byte == b'%' {
            let [high, low, ..] = *after else {
                return Err(Refusal::Malformed);
            };
            let (Some(high), Some(low)) = (hex(high), hex(low)) else {
                return Err(Refusal::Malformed);
            };
            bytes.push((high << 4) | low);
            rest = &after[2..];
        } else {
            bytes.push(byte);
            rest = after;
        }
    }
    let decoded = String::from_utf8(bytes).map_err(|_| Refusal::Malformed)?;
    if decoded.chars().any(hides) {
        return Err(Refusal::Malformed);
    }
    Ok(decoded)
}

/// The value of a hexadecimal digit.
const fn hex(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}

/// `path` as Windows reads it: without the spaces, the dots and the slashes
/// at its end, which Windows drops (as Windows Terminal,
/// microsoft/terminal#20923).
pub fn trimmed(path: &str) -> &str {
    path.trim_end_matches([' ', '.', '\\', '/'])
}

/// The extension of the file of `path`, with its dot, if it has one: of
/// its last part, as Windows opens it ([`trimmed`]).
pub fn extension(path: &str) -> Option<&str> {
    let path = trimmed(path);
    let name = &path[path.rfind(['\\', '/']).map_or(0, |slash| slash + 1)..];
    let dot = name.rfind('.')?;
    (dot + 1 < name.len()).then(|| &name[dot..])
}

/// Whether `path` ends with one of the extensions of `pathext`, a list as
/// the variable `PATHEXT` gives it (`.COM;.EXE;.BAT;…`), whatever their
/// case: Windows runs it as a program. As Windows Terminal, it compares
/// the end of the path as Windows opens it ([`trimmed`]), and the
/// extensions as they are, so `.EXE` matches `a.exe` and `x.y.exe`.
pub fn in_pathext(path: &str, pathext: &str) -> bool {
    let path = trimmed(path).as_bytes();
    pathext
        .split(';')
        .filter(|extension| !extension.is_empty())
        .any(|extension| {
            let extension = extension.as_bytes();
            path.len() >= extension.len()
                && path[path.len() - extension.len()..].eq_ignore_ascii_case(extension)
        })
}

/// The bytes of the host of `uri`, a link that opens in the browser
/// ([`Target::Web`]), as the browser reads it (WHATWG URL): after `//`, and
/// any other slashes or backslashes, and after the user, the last `@`;
/// before the port, the path, the query or the fragment, which a backslash
/// starts too. `None` if it has none.
pub fn web_host(uri: &str) -> Option<Range<usize>> {
    let (scheme, rest) = scheme(uri)?;
    let after = rest.strip_prefix("//")?.trim_start_matches(['/', '\\']);
    let start = scheme.len() + 1 + rest.len() - after.len();
    let end = after.find(['/', '?', '#', '\\']).unwrap_or(after.len());
    let authority = &after[..end];
    let host_start = authority.rfind('@').map_or(0, |at| at + 1);
    let host = &authority[host_start..];
    // A port follows the last colon, unless it is inside the brackets of an
    // address of IPv6.
    let host_end = match host.rfind(':') {
        Some(colon) if !host[colon..].contains(']') => colon,
        _ => host.len(),
    };
    let range = start + host_start..start + host_start + host_end;
    (!range.is_empty()).then_some(range)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> Result<Target, Refusal> {
        Ok(Target::File(path.to_owned()))
    }

    #[test]
    fn http_and_https_open_as_they_are_whatever_the_case_of_their_scheme() {
        for uri in [
            "http://example.com",
            "https://example.com/a/b?c=d&e=f#g",
            "HTTPS://Example.com/%41",
            "https://user@example.com:8080/x",
            "https://example.com/á/ü?q=ñ",
        ] {
            assert_eq!(target(uri), Ok(Target::Web(uri.to_owned())), "{uri}");
        }
    }

    #[test]
    fn other_schemes_do_not_open() {
        for uri in [
            "ftp://example.com/a",
            "mailto:someone@example.com",
            "ms-settings:display",
            "javascript:alert(1)",
            "search-ms:query=x",
            "vscode://file/C:/x",
            "httpx://example.com",
            "1http://example.com",
            "example.com",
            "/C:/x",
            ":x",
            "",
        ] {
            assert_eq!(target(uri), Err(Refusal::Scheme), "{uri}");
        }
    }

    #[test]
    fn a_scheme_is_a_letter_and_then_letters_digits_plus_minus_or_dots() {
        assert_eq!(
            scheme("ms-settings:display"),
            Some(("ms-settings", "display"))
        );
        assert_eq!(scheme("a1+b.c-d:x"), Some(("a1+b.c-d", "x")));
        // `target` refuses them as any scheme that it does not open, but
        // they have none.
        for uri in ["1http://example.com", "a_b:x", ":x", "example.com"] {
            assert_eq!(scheme(uri), None, "{uri}");
        }
    }

    #[test]
    fn a_space_a_quote_a_control_or_a_change_of_direction_do_not_open() {
        for uri in [
            "https://example.com/a b",
            "https://example.com/\"--x",
            "https://example.com/a\tb",
            "https://example.com/a\u{7f}",
            "https://example.com/a\u{85}",
            "https://example.com/a\u{a0}b",
            "https://example.com/a\u{3000}b",
            "https://example.com/\u{202e}fdp.exe",
            "https://example.com/\u{2066}x",
            "https://example.com/\u{200f}x",
            "https://example.com/\u{61c}x",
            "file:///C:/a b.txt",
        ] {
            assert_eq!(target(uri), Err(Refusal::Malformed), "{uri:?}");
        }
        // Without `//`, `http` and `https` are not well formed.
        assert_eq!(target("https:example.com"), Err(Refusal::Malformed));
        assert_eq!(target("http:/example.com"), Err(Refusal::Malformed));
    }

    #[test]
    fn a_file_with_a_drive_letter_opens_its_path() {
        assert_eq!(
            target("file:///C:/Users/x/a.txt"),
            file(r"C:\Users\x\a.txt")
        );
        assert_eq!(target("FILE:///d:/x"), file(r"d:\x"));
        assert_eq!(target("file://localhost/C:/x/a.txt"), file(r"C:\x\a.txt"));
        assert_eq!(target("file://LocalHost/C:/x"), file(r"C:\x"));
        // The forms that Windows takes too.
        assert_eq!(target("file:/C:/x/a.txt"), file(r"C:\x\a.txt"));
        assert_eq!(target("file:C:/x/a.txt"), file(r"C:\x\a.txt"));
        assert_eq!(target("file://C:/x/a.txt"), file(r"C:\x\a.txt"));
        assert_eq!(target(r"file:///C:\x\a.txt"), file(r"C:\x\a.txt"));
        // A drive, and a folder.
        assert_eq!(target("file:///C:/"), file(r"C:\"));
        assert_eq!(target("file:///C:/x/"), file(r"C:\x\"));
        // Its dots stay: Windows reads them before meiga opens the file
        // (`GetFullPathNameW`).
        assert_eq!(target("file:///C:/x/../y"), file(r"C:\x\..\y"));
    }

    #[test]
    fn the_path_of_a_file_is_decoded_as_utf_8_without_its_query_and_fragment() {
        assert_eq!(target("file:///c:/x/%C3%A1%20b.txt"), file(r"c:\x\á b.txt"));
        assert_eq!(target("file:///C:/x/a%23b.txt"), file(r"C:\x\a#b.txt"));
        assert_eq!(target("file:///C:/x/a%2Fb.txt"), file(r"C:\x\a\b.txt"));
        assert_eq!(target("file:///C:/x/a%3fb"), file(r"C:\x\a?b"));
        assert_eq!(target("file:///C:/x/a.txt?q=1"), file(r"C:\x\a.txt"));
        assert_eq!(target("file:///C:/x/a.txt#frag"), file(r"C:\x\a.txt"));
        assert_eq!(target("file:///C:/x/á.txt"), file(r"C:\x\á.txt"));
        // A drive letter that only the percent-encoding gives is one too.
        assert_eq!(target("file:///C%3A/x"), file(r"C:\x"));
    }

    #[test]
    fn a_percent_encoding_that_is_not_of_utf_8_or_gives_a_control_does_not_open() {
        for uri in [
            "file:///C:/x/%FF.txt",
            "file:///C:/x/%C3",
            "file:///C:/x/a%00b",
            "file:///C:/x/a%0Ab",
            "file:///C:/x/a%7F",
            "file:///C:/x/a%C2%85",
            "file:///C:/x/a%",
            "file:///C:/x/a%4",
            "file:///C:/x/a%G1",
            // A change of direction, which would show `a\u{202e}txt.exe`
            // as `aexe.txt` in the question before opening it.
            "file:///C:/x/a%E2%80%AEtxt.exe",
            "file:///C:/x/a%E2%81%A6b",
        ] {
            assert_eq!(target(uri), Err(Refusal::Malformed), "{uri}");
        }
    }

    #[test]
    fn what_could_hide_what_a_uri_says_is_shown_as_a_replacement() {
        assert_eq!(shown("https://example.com/á"), "https://example.com/á");
        assert_eq!(
            shown("https://example.com/a\u{202e}txt.exe\u{7}\u{1b}[2J\u{85}\u{2069}"),
            "https://example.com/a\u{fffd}txt.exe\u{fffd}\u{fffd}[2J\u{fffd}\u{fffd}"
        );
        // Spaces and quotes, which do not hide anything, stay.
        assert_eq!(shown("a b\"c"), "a b\"c");
    }

    #[test]
    fn a_file_of_wsl_opens_its_path_in_wsl() {
        assert_eq!(
            target("file://wsl$/Ubuntu/home/a"),
            file(r"\\wsl$\Ubuntu\home\a")
        );
        assert_eq!(
            target("file://wsl.localhost/Ubuntu/home/a%20b"),
            file(r"\\wsl.localhost\Ubuntu\home\a b")
        );
        assert_eq!(target("file://WSL$/Debian/"), file(r"\\WSL$\Debian\"));
        assert_eq!(target("file://wsl$/a"), file(r"\\wsl$\a"));
        // It needs a distribution.
        assert_eq!(target("file://wsl$"), Err(Refusal::Place));
        assert_eq!(target("file://wsl$/"), Err(Refusal::Place));
    }

    #[test]
    fn a_file_of_another_computer_or_without_a_drive_does_not_open() {
        for uri in [
            "file://server/share/a",
            "file://example.com/C:/x",
            "file:////server/share/a",
            "file://///server/share/a",
            "file:///home/a",
            "file:///C:",
            "file:///C:x",
            "file:///C|/x/a.txt",
            "file:///1:/x",
            "file:///./pipe/x",
            "file://?/C:/x",
            "file:",
            "file://",
            "file:///",
            "file:/",
        ] {
            assert_eq!(target(uri), Err(Refusal::Place), "{uri}");
        }
        // `//?/` is a path of devices: the `?` cuts it, and it has no drive.
        assert_eq!(target("file:////?/C:/x"), Err(Refusal::Place));
    }

    #[test]
    fn the_end_that_windows_drops_is_not_compared() {
        assert_eq!(trimmed(r"C:\x\a.exe"), r"C:\x\a.exe");
        assert_eq!(trimmed(r"C:\x\a.exe. . "), r"C:\x\a.exe");
        assert_eq!(trimmed(r"C:\x\a.exe\"), r"C:\x\a.exe");
        assert_eq!(trimmed(r"C:\x\a.exe/./"), r"C:\x\a.exe");
        assert_eq!(trimmed(r"C:\"), "C:");
    }

    #[test]
    fn the_extension_is_the_one_of_the_last_part() {
        assert_eq!(extension(r"C:\x\a.lnk"), Some(".lnk"));
        assert_eq!(extension(r"C:\x\a.b.LNK. "), Some(".LNK"));
        assert_eq!(extension(r"C:\x.y\a"), None);
        assert_eq!(extension(r"C:\x\a."), None);
        assert_eq!(extension(r"C:\x\.hidden"), Some(".hidden"));
        assert_eq!(extension(r"\\wsl$\Ubuntu\home\a.sh"), Some(".sh"));
        // A folder of WSL can end with a dot.
        assert_eq!(extension(r"\\wsl$\Ubuntu\home\v1.\run"), None);
        assert_eq!(extension(r"C:\x\"), None);
        assert_eq!(extension("a.txt"), Some(".txt"));
    }

    #[test]
    fn a_path_runs_a_program_if_it_ends_with_an_extension_of_pathext() {
        let pathext = ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC;.CPL";
        for path in [
            r"C:\x\a.exe",
            r"C:\x\a.EXE",
            r"C:\x\a.Cmd",
            r"C:\x\a.b.bat",
            r"C:\x\a.exe.",
            r"C:\x\a.exe . .",
            r"C:\x\a.exe\",
            r"C:\x\a.exe/",
            r"\\wsl$\Ubuntu\a.cpl",
        ] {
            assert!(in_pathext(path, pathext), "{path}");
        }
        for path in [
            r"C:\x\a.txt",
            r"C:\x\a.exe.txt",
            r"C:\x\exe",
            r"C:\x\aexe",
            r"C:\x\a.ex",
            r"C:\x\a.exe\b",
            r"C:\x\",
        ] {
            assert!(!in_pathext(path, pathext), "{path}");
        }
        // An empty extension, as in `;;` or at the end, matches nothing.
        assert!(!in_pathext(r"C:\x\a.txt", ";;.EXE;"));
        assert!(!in_pathext(r"C:\x\a.txt", ""));
        // The extensions are compared as they are: one without its dot is
        // an end of the name.
        assert!(in_pathext(r"C:\x\aexe", "EXE"));
    }

    #[test]
    fn the_host_of_a_web_link_is_between_its_user_and_its_port() {
        let host = |uri: &str| web_host(uri).map(|range| uri[range].to_owned());
        assert_eq!(host("https://example.com"), Some("example.com".to_owned()));
        assert_eq!(
            host("https://example.com/a"),
            Some("example.com".to_owned())
        );
        assert_eq!(
            host("https://example.com?a"),
            Some("example.com".to_owned())
        );
        assert_eq!(
            host("https://example.com#a"),
            Some("example.com".to_owned())
        );
        assert_eq!(
            host("https://example.com:8080/a"),
            Some("example.com".to_owned())
        );
        assert_eq!(
            host("https://u:p@example.com:1/a@b"),
            Some("example.com".to_owned())
        );
        assert_eq!(host("https://аpple.com/x"), Some("аpple.com".to_owned()));
        assert_eq!(host("https://[::1]:8080/x"), Some("[::1]".to_owned()));
        assert_eq!(host("https://[::1]/x"), Some("[::1]".to_owned()));
        // A user that looks like a host comes before the last `@`, and a
        // backslash ends the host, as the browser reads them.
        assert_eq!(
            host("https://login.example.com:443-x@evil.example/"),
            Some("evil.example".to_owned())
        );
        assert_eq!(
            host(r"https://example.com\@evil.example/"),
            Some("example.com".to_owned())
        );
        // The browser skips any other slashes and backslashes after `//`.
        assert_eq!(host("https:///x"), Some("x".to_owned()));
        assert_eq!(
            host(r"https://\/evil.example/a"),
            Some("evil.example".to_owned())
        );
        assert_eq!(host("https://u@/x"), None);
        assert_eq!(host("https://:80/x"), None);
        assert_eq!(host("https://"), None);
        assert_eq!(host("https:example.com"), None);
        assert_eq!(host("mailto:x"), None);
    }

    #[test]
    fn a_web_link_without_a_host_or_whose_host_the_browser_decodes_does_not_open() {
        for uri in [
            "https://",
            "https:///",
            "https://u@/x",
            "https://:80/x",
            "http://?x",
            "https://%65vil.example/",
            "https://ex%61mple.com/",
        ] {
            assert_eq!(target(uri), Err(Refusal::Malformed), "{uri}");
        }
        // Its user, its path, its query and its fragment can have them: the
        // host after the user is where the browser goes, and the tooltip
        // says it.
        for uri in [
            "https://example.com/%41?b=%42#%43",
            "https://example.com%2F@evil.example/",
        ] {
            assert_eq!(target(uri), Ok(Target::Web(uri.to_owned())), "{uri}");
        }
    }
}
