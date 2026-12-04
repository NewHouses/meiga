//! What meiga writes at the prompt of a shell (subphase 5.5, ADR 0041): the
//! command that takes it to a folder, and a path between the quotes with
//! which the shell reads it as it is. The explorer writes them to change the
//! folder of the shell of a tab, and to put the path of a file in its command
//! line.
//!
//! Each shell quotes in its own way:
//!
//! - PowerShell 7 and Windows PowerShell: `Set-Location -LiteralPath '…'`.
//!   Between single quotes, PowerShell reads a text as it is, with each
//!   single quote in it twice, also the typographic ones, ‘ ’ ‚ ‛, which it
//!   reads as `'`; and `-LiteralPath` does not read `[` and `]` as wildcards,
//!   as `-Path` does. `Set-Location`, and not `cd`, which a profile can turn
//!   into another command, as zoxide does.
//! - cmd: `cd /d "…"`, which changes the drive too. Between double quotes,
//!   cmd still expands `%VAR%`, so each `%` goes outside them, as `^%`, which
//!   cmd reads as a `%` and nothing else. cmd cannot be in a folder of the
//!   network: for one, `pushd "…"`, which gives it a free letter of drive
//!   until `popd`, or until cmd ends.
//! - A shell of Linux in WSL, as bash: `cd '…'`, with the path where WSL
//!   mounts the drives of Windows, as `/mnt/c/…`, as Windows Terminal writes
//!   it. Between single quotes, a POSIX shell reads a text as it is, and a
//!   `'` goes as `'\''`. A folder of the network, or of WSL itself, has no
//!   such path (subphase 5.6).
//!
//! A path with a control character, which Windows allows in a name from DEL
//! on, cannot be written: the shells read the keys of those characters,
//! and meiga sends no control characters as text ([`crate::paste`]).
//!
//! The shell is the one that the mark B says, which the shell integration of
//! meiga writes at the end of each prompt ([`IntegratedShell`], ADR 0041), also
//! inside another shell: with the quotes of another one, a name could run
//! something, as `&` does in cmd, and ’ in PowerShell. And the path has to
//! be one that Windows can have: the folder that a shell gave can be any
//! text, also one with a `"`, which would close the quotes of cmd.

use std::borrow::Cow;

use crate::shell::{self, push_powershell_literal};
use crate::term::{Folder, IntegratedShell};

/// A shell at its prompt, as meiga writes to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    /// PowerShell 7 or Windows PowerShell.
    PowerShell,
    Cmd,
    /// A shell of Linux in WSL, as bash.
    Wsl,
}

impl Shell {
    /// The shell at the prompt of a tab, as `integration`, the shell that the
    /// last mark B says, tells: PowerShell and cmd, as they are; and bash,
    /// only in WSL, when `folder`, the last folder that it gave, if it is one
    /// of this computer, is a URL of WSL: in a tab whose program, `command`,
    /// is `wsl.exe`; or, in any tab, without a computer, or of `localhost`,
    /// or with the name of this computer, `computer`, as a WSL started from
    /// PowerShell, cmd or a bash of Windows gives it. `None` for bash in
    /// another computer. The bash of Git, whose folders are not the ones of
    /// WSL, never says it: the script of meiga does nothing in it (ADR 0041).
    pub fn at(
        integration: IntegratedShell,
        folder: Option<&Folder>,
        command: &str,
        computer: Option<&str>,
    ) -> Option<Self> {
        match integration {
            IntegratedShell::PowerShell => Some(Self::PowerShell),
            IntegratedShell::Cmd => Some(Self::Cmd),
            IntegratedShell::Bash => {
                let Folder::Url { host, .. } = folder? else {
                    return None;
                };
                let here = shell::program_name(command).eq_ignore_ascii_case("wsl")
                    || host.is_empty()
                    || host.eq_ignore_ascii_case("localhost")
                    || computer.is_some_and(|computer| computer.eq_ignore_ascii_case(host));
                here.then_some(Self::Wsl)
            }
        }
    }

    /// The command that takes the shell to `folder`, a path of Windows,
    /// without the Enter that runs it: `None` if it cannot go there.
    pub fn go_to(self, folder: &str) -> Option<String> {
        if !writable(folder) {
            return None;
        }
        match self {
            Self::PowerShell => Some(format!(
                "Set-Location -LiteralPath {}",
                powershell_quoted(folder)
            )),
            Self::Cmd => {
                let folder = cmd_path(folder)?;
                let command = if folder.starts_with(r"\\") {
                    "pushd"
                } else {
                    "cd /d"
                };
                Some(format!("{command} {}", cmd_quoted(&folder)))
            }
            Self::Wsl => wsl_path(folder).map(|path| format!("cd {}", posix_quoted(&path))),
        }
    }

    /// `path`, a path of Windows, between the quotes of the shell, as it reads
    /// it: `None` if the shell cannot read it.
    pub fn quote(self, path: &str) -> Option<String> {
        if !writable(path) {
            return None;
        }
        match self {
            Self::PowerShell => Some(powershell_quoted(path)),
            Self::Cmd => cmd_path(path).map(|path| cmd_quoted(&path)),
            Self::Wsl => wsl_path(path).map(|path| posix_quoted(&path)),
        }
    }
}

/// Whether `path` can be written at a prompt: it is not empty, as This PC,
/// it can be a path ([`possible`]), and it has no control characters.
pub fn writable(path: &str) -> bool {
    !path.is_empty() && possible(path) && !path.chars().any(char::is_control)
}

/// Whether `path` can be a path of Windows, as far as its characters go:
/// without any of the ones that Windows does not allow in a name and that
/// can close or end quotes, or a command, `"`, `<`, `>`, `|`, `*` and `?`,
/// after the `\\?\` that can start it. The folder that a shell gave can be
/// any text (ADR 0041). The control characters, which the shells read as
/// keys, are for [`writable`]; and a `:` after the drive, as of a stream of
/// NTFS, quotes as any other character, and the shell says that it cannot
/// go there.
pub fn possible(path: &str) -> bool {
    !path
        .strip_prefix(r"\\?\")
        .unwrap_or(path)
        .contains(['"', '<', '>', '|', '*', '?'])
}

/// `text` between single quotes, as PowerShell reads it.
fn powershell_quoted(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('\'');
    push_powershell_literal(&mut quoted, text);
    quoted.push('\'');
    quoted
}

/// `path` as cmd takes it: without the `\\?\` that tells Windows to read a
/// path as it is, which cmd does not take, as `\\?\C:\…` or
/// `\\?\UNC\server\share\…`. `None` for a path that needs it, as a device.
fn cmd_path(path: &str) -> Option<Cow<'_, str>> {
    let Some(rest) = path.strip_prefix(r"\\?\") else {
        return (!path.starts_with(r"\\.\")).then_some(Cow::Borrowed(path));
    };
    if let Some(share) = rest
        .get(..4)
        .filter(|unc| unc.eq_ignore_ascii_case(r"UNC\"))
        .map(|unc| &rest[unc.len()..])
    {
        return Some(Cow::Owned(format!(r"\\{share}")));
    }
    is_drive_path(rest).then_some(Cow::Borrowed(rest))
}

/// `text` between double quotes, as cmd reads it, with each `%` outside
/// them as `^%`, which cmd does not expand.
fn cmd_quoted(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for c in text.chars() {
        if c == '%' {
            quoted.push_str(r#""^%""#);
        } else {
            quoted.push(c);
        }
    }
    quoted.push('"');
    quoted
}

/// `path`, a path of Windows on a drive, where WSL mounts it, as
/// `/mnt/c/Users`, and a drive alone, as `/mnt/c`: `None` for another path,
/// as one of the network.
fn wsl_path(path: &str) -> Option<String> {
    let path = path.strip_prefix(r"\\?\").unwrap_or(path);
    if !is_drive_path(path) {
        return None;
    }
    let mut linux = String::with_capacity(path.len() + 4);
    linux.push_str("/mnt/");
    linux.push(char::from(path.as_bytes()[0].to_ascii_lowercase()));
    for part in path[3..].split('\\').filter(|part| !part.is_empty()) {
        linux.push('/');
        linux.push_str(part);
    }
    Some(linux)
}

/// Whether `path` is on a drive, as `C:\` or `C:\Users`.
fn is_drive_path(path: &str) -> bool {
    matches!(path.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic())
}

/// `text` between single quotes, as a POSIX shell reads it.
fn posix_quoted(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('\'');
    for c in text.chars() {
        if c == '\'' {
            quoted.push_str(r"'\''");
        } else {
            quoted.push(c);
        }
    }
    quoted.push('\'');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    const PWSH: &str = r#""C:\Program Files\PowerShell\7\pwsh.exe" -NoLogo"#;
    const POWERSHELL: &str = r"C:\WINDOWS\System32\WindowsPowerShell\v1.0\powershell.exe";
    const CMD: &str = r"C:\WINDOWS\system32\cmd.exe";
    const WSL: &str = r#""C:\WINDOWS\system32\wsl.exe" --cd "~" -d Ubuntu"#;
    const GIT_BASH: &str = r#""C:\Program Files\Git\bin\bash.exe" -i -l"#;

    fn windows() -> Folder {
        Folder::Windows(r"C:\Users\ana".to_owned())
    }

    fn url(host: &str) -> Folder {
        Folder::Url {
            host: host.to_owned(),
            path: "/home/ana".to_owned(),
        }
    }

    #[test]
    fn powershell_and_cmd_are_the_ones_that_their_mark_says_in_any_tab() {
        // Also inside another shell, and with a folder of OSC 7, as the
        // one of oh-my-posh, or without one.
        for command in [PWSH, POWERSHELL, CMD, WSL, GIT_BASH, r"C:\tools\nu.exe"] {
            for folder in [Some(windows()), Some(url("PC")), None] {
                let at = |integration| Shell::at(integration, folder.as_ref(), command, Some("PC"));
                assert_eq!(
                    at(IntegratedShell::PowerShell),
                    Some(Shell::PowerShell),
                    "{command} {folder:?}"
                );
                assert_eq!(
                    at(IntegratedShell::Cmd),
                    Some(Shell::Cmd),
                    "{command} {folder:?}"
                );
            }
        }
    }

    #[test]
    fn bash_is_the_one_of_wsl_with_a_url_of_this_computer() {
        let at = |folder: Option<Folder>, command, computer| {
            Shell::at(IntegratedShell::Bash, folder.as_ref(), command, computer)
        };
        // In a tab of WSL, the folder already is one of this computer, also
        // with another name.
        assert_eq!(
            at(Some(url("ubuntu-box")), WSL, Some("PC")),
            Some(Shell::Wsl)
        );
        assert_eq!(at(Some(url("ubuntu-box")), "wsl", None), Some(Shell::Wsl));
        // A WSL started from PowerShell or cmd gives the name of the
        // computer, in any case, or none.
        for host in ["PC", "pc", "localhost", ""] {
            for command in [PWSH, CMD] {
                assert_eq!(
                    at(Some(url(host)), command, Some("PC")),
                    Some(Shell::Wsl),
                    "{host} {command}"
                );
            }
        }
        // Another computer, as through ssh, or an unknown one.
        assert_eq!(at(Some(url("server")), PWSH, Some("PC")), None);
        assert_eq!(at(Some(url("PC")), PWSH, None), None);
        // In a tab of a bash of Windows, as the one of Git, whose own B
        // never says bash, or the one of the system, which starts WSL, a bash
        // of WSL inside it, but not one of another computer.
        for command in [GIT_BASH, r"C:\WINDOWS\system32\bash.exe"] {
            assert_eq!(
                at(Some(url("PC")), command, Some("PC")),
                Some(Shell::Wsl),
                "{command}"
            );
            assert_eq!(at(Some(url("server")), command, Some("PC")), None);
        }
        // A folder of Windows, or none, is not one of WSL.
        assert_eq!(at(Some(windows()), WSL, Some("PC")), None);
        assert_eq!(at(None, WSL, Some("PC")), None);
    }

    #[test]
    fn powershell_goes_to_a_folder_as_it_is_between_single_quotes() {
        let go = |folder| Shell::PowerShell.go_to(folder);
        assert_eq!(
            go(r"C:\Users\ana\src").as_deref(),
            Some(r"Set-Location -LiteralPath 'C:\Users\ana\src'")
        );
        // Spaces, accents, apostrophes, the typographic quotes that it reads
        // as apostrophes, wildcards, variables and the rest, as they are.
        assert_eq!(
            go(r"C:\a b\ñandú\Bob's\‘x’ ‚y‛\[1]\$HOME\`n\%PATH%\!&;(){}@#").as_deref(),
            Some(
                r"Set-Location -LiteralPath 'C:\a b\ñandú\Bob''s\‘‘x’’ ‚‚y‛‛\[1]\$HOME\`n\%PATH%\!&;(){}@#'"
            )
        );
        // A root, a folder of the network, of WSL and a verbatim path.
        assert_eq!(
            go(r"C:\").as_deref(),
            Some(r"Set-Location -LiteralPath 'C:\'")
        );
        assert_eq!(
            go(r"\\server\share\x").as_deref(),
            Some(r"Set-Location -LiteralPath '\\server\share\x'")
        );
        assert_eq!(
            go(r"\\wsl.localhost\Ubuntu\home").as_deref(),
            Some(r"Set-Location -LiteralPath '\\wsl.localhost\Ubuntu\home'")
        );
        assert_eq!(
            go(r"\\?\C:\x").as_deref(),
            Some(r"Set-Location -LiteralPath '\\?\C:\x'")
        );
    }

    #[test]
    fn cmd_goes_to_a_folder_between_double_quotes_with_each_percent_outside() {
        let go = |folder| Shell::Cmd.go_to(folder);
        assert_eq!(
            go(r"C:\Users\ana").as_deref(),
            Some(r#"cd /d "C:\Users\ana""#)
        );
        assert_eq!(
            go(r"D:\a b\ñandú\Bob's\[1]\&^()!").as_deref(),
            Some(r#"cd /d "D:\a b\ñandú\Bob's\[1]\&^()!""#)
        );
        assert_eq!(
            go(r"C:\100%\%PATH%").as_deref(),
            Some(r#"cd /d "C:\100"^%"\"^%"PATH"^%"""#)
        );
        assert_eq!(go(r"C:\").as_deref(), Some(r#"cd /d "C:\""#));
        // Without the \\?\ that cmd does not take.
        assert_eq!(go(r"\\?\C:\x").as_deref(), Some(r#"cd /d "C:\x""#));
        // A folder of the network, also of WSL, with pushd.
        assert_eq!(
            go(r"\\server\share\x y").as_deref(),
            Some(r#"pushd "\\server\share\x y""#)
        );
        assert_eq!(
            go(r"\\?\UNC\server\share\x").as_deref(),
            Some(r#"pushd "\\server\share\x""#)
        );
        assert_eq!(
            go(r"\\?\unc\server\share").as_deref(),
            Some(r#"pushd "\\server\share""#)
        );
        assert_eq!(
            go(r"\\wsl.localhost\Ubuntu\home").as_deref(),
            Some(r#"pushd "\\wsl.localhost\Ubuntu\home""#)
        );
        // A device, and a volume without a drive, which cmd cannot take.
        assert_eq!(go(r"\\.\PhysicalDrive0"), None);
        assert_eq!(go(r"\\?\Volume{0b1a}\x"), None);
    }

    #[test]
    fn wsl_goes_to_the_folder_where_it_mounts_the_drive() {
        let go = |folder| Shell::Wsl.go_to(folder);
        assert_eq!(
            go(r"C:\Users\ana").as_deref(),
            Some("cd '/mnt/c/Users/ana'")
        );
        assert_eq!(
            go(r"D:\a b\ñandú\Bob's\$x\`y`\[1]\~!").as_deref(),
            Some(r"cd '/mnt/d/a b/ñandú/Bob'\''s/$x/`y`/[1]/~!'")
        );
        assert_eq!(go(r"C:\").as_deref(), Some("cd '/mnt/c'"));
        assert_eq!(go(r"\\?\E:\x").as_deref(), Some("cd '/mnt/e/x'"));
        // Not on a drive: until subphase 5.6.
        assert_eq!(go(r"\\server\share\x"), None);
        assert_eq!(go(r"\\wsl.localhost\Ubuntu\home"), None);
        assert_eq!(go(r"\\?\UNC\server\share"), None);
    }

    #[test]
    fn a_path_goes_between_the_quotes_of_each_shell() {
        let path = r"C:\a b\Bob's ‘x’\100%\f.txt";
        assert_eq!(
            Shell::PowerShell.quote(path).as_deref(),
            Some(r"'C:\a b\Bob''s ‘‘x’’\100%\f.txt'")
        );
        assert_eq!(
            Shell::Cmd.quote(path).as_deref(),
            Some(r#""C:\a b\Bob's ‘x’\100"^%"\f.txt""#)
        );
        assert_eq!(
            Shell::Wsl.quote(path).as_deref(),
            Some(r"'/mnt/c/a b/Bob'\''s ‘x’/100%/f.txt'")
        );
        assert_eq!(Shell::Wsl.quote(r"\\server\share\f.txt"), None);
        assert_eq!(
            Shell::Cmd.quote(r"\\?\UNC\server\share\f.txt").as_deref(),
            Some(r#""\\server\share\f.txt""#)
        );
    }

    #[test]
    fn this_pc_and_a_path_with_a_control_character_cannot_be_written() {
        for shell in [Shell::PowerShell, Shell::Cmd, Shell::Wsl] {
            assert_eq!(shell.go_to(""), None, "{shell:?}");
            assert_eq!(shell.quote(""), None, "{shell:?}");
            for path in ["C:\\a\u{7f}b", "C:\\a\u{85}b", "C:\\a\u{9f}"] {
                assert_eq!(shell.go_to(path), None, "{shell:?} {path:?}");
                assert_eq!(shell.quote(path), None, "{shell:?} {path:?}");
            }
        }
    }

    #[test]
    fn a_path_that_windows_cannot_have_is_not_written() {
        // As the folder of a shell can be: a " would close the quotes of
        // cmd, and run what comes after them.
        for path in [
            r#"C:\x" & calc & ""#,
            r"C:\a<b",
            r"C:\a>b",
            r"C:\a|b",
            r"C:\a*",
            r"C:\a?",
            r#"\\?\C:\x""#,
            r"\\?\C:\x?",
        ] {
            assert!(!possible(path), "{path}");
            for shell in [Shell::PowerShell, Shell::Cmd, Shell::Wsl] {
                assert_eq!(shell.go_to(path), None, "{shell:?} {path}");
                assert_eq!(shell.quote(path), None, "{shell:?} {path}");
            }
        }
        // The ? of \\?\, and the other characters of names.
        for path in [
            r"\\?\C:\x",
            r"\\?\UNC\server\share",
            r"C:\a b\Bob's\100%\&^()!$`[]{};,~",
        ] {
            assert!(possible(path), "{path}");
        }
    }
}
