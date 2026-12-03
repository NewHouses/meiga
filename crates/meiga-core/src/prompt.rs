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

use std::borrow::Cow;

use crate::shell::{self, push_powershell_literal};
use crate::term::Folder;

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
    /// The shell at the prompt of a tab, as `folder`, the last folder that it
    /// gave, if it is one of this computer, says: a folder of Windows comes
    /// from PowerShell or from cmd, when the program of the tab, `command`,
    /// is one of them; and a URL, from a shell of Linux in WSL, when the
    /// program of the tab is `wsl.exe`, or when its computer is this one,
    /// `computer`, as a WSL started from PowerShell or cmd gives it. `None`
    /// for any other shell, as one in another computer, or the bash of Git,
    /// whose folders are not the ones of WSL.
    pub fn at(folder: Option<&Folder>, command: &str, computer: Option<&str>) -> Option<Self> {
        let name = shell::program_name(command);
        match folder? {
            Folder::Windows(_) => {
                if name.eq_ignore_ascii_case("pwsh") || name.eq_ignore_ascii_case("powershell") {
                    Some(Self::PowerShell)
                } else if shell::is_cmd(command) {
                    Some(Self::Cmd)
                } else {
                    None
                }
            }
            Folder::Url { host, .. } => {
                let here = name.eq_ignore_ascii_case("wsl")
                    || host.is_empty()
                    || host.eq_ignore_ascii_case("localhost")
                    || computer.is_some_and(|computer| computer.eq_ignore_ascii_case(host));
                (here && !name.eq_ignore_ascii_case("bash")).then_some(Self::Wsl)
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
/// and has no control characters.
pub fn writable(path: &str) -> bool {
    !path.is_empty() && !path.chars().any(char::is_control)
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
    fn a_folder_of_windows_comes_from_the_powershell_or_the_cmd_of_the_tab() {
        let at = |command| Shell::at(Some(&windows()), command, Some("PC"));
        assert_eq!(at(PWSH), Some(Shell::PowerShell));
        assert_eq!(at(POWERSHELL), Some(Shell::PowerShell));
        assert_eq!(at("pwsh"), Some(Shell::PowerShell));
        assert_eq!(at(CMD), Some(Shell::Cmd));
        assert_eq!(at("CMD.EXE /k echo"), Some(Shell::Cmd));
        // Another program, which cannot be told how to quote.
        assert_eq!(at(r"C:\tools\nu.exe"), None);
        assert_eq!(at(WSL), None);
        assert_eq!(at(GIT_BASH), None);
        // Without a folder, meiga does not know the shell.
        assert_eq!(Shell::at(None, PWSH, Some("PC")), None);
    }

    #[test]
    fn a_url_comes_from_wsl_in_its_tab_or_on_this_computer() {
        // In a tab of WSL, the folder already is one of this computer, also
        // with another name.
        assert_eq!(
            Shell::at(Some(&url("ubuntu-box")), WSL, Some("PC")),
            Some(Shell::Wsl)
        );
        assert_eq!(
            Shell::at(Some(&url("ubuntu-box")), "wsl", None),
            Some(Shell::Wsl)
        );
        // A WSL started from PowerShell or cmd gives the name of the
        // computer, in any case, or none.
        for host in ["PC", "pc", "localhost", ""] {
            for command in [PWSH, CMD] {
                assert_eq!(
                    Shell::at(Some(&url(host)), command, Some("PC")),
                    Some(Shell::Wsl),
                    "{host} {command}"
                );
            }
        }
        // Another computer, as through ssh, or an unknown one.
        assert_eq!(Shell::at(Some(&url("server")), PWSH, Some("PC")), None);
        assert_eq!(Shell::at(Some(&url("PC")), PWSH, None), None);
        // The bash of Git gives its own paths, as /c/Users.
        assert_eq!(Shell::at(Some(&url("PC")), GIT_BASH, Some("PC")), None);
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
            go(r"D:\a b\ñandú\Bob's\[1]\&|<>^()!").as_deref(),
            Some(r#"cd /d "D:\a b\ñandú\Bob's\[1]\&|<>^()!""#)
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
            go(r"D:\a b\ñandú\Bob's\$x\`y`\[1]\*?").as_deref(),
            Some(r"cd '/mnt/d/a b/ñandú/Bob'\''s/$x/`y`/[1]/*?'")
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
}
