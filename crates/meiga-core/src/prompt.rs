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
//! - A shell of Linux in WSL, as bash: `cd '…'`, with the path of Linux of
//!   the folder in its distribution ([`crate::wsl`], ADR 0042): on a drive,
//!   where the distribution mounts it, as `/mnt/c/…`, and in the
//!   distribution, through `\\wsl.localhost` or `\\wsl$`, its own, as
//!   `/home/ana`. Between single quotes, a POSIX shell reads a text as it
//!   is, and a `'` goes as `'\''`. A folder of the network, or of another
//!   distribution, has no such path.
//!
//! A path with a control character, which Windows allows in a name from DEL
//! on, cannot be written: the shells read the keys of those characters,
//! and meiga sends no control characters as text ([`crate::paste`]). Nor can
//! one in WSL with the characters that WSL gives for the control characters
//! of Linux, which it would turn into them.
//!
//! The shell is the one that the mark B says, which the shell integration of
//! meiga writes at the end of each prompt ([`IntegratedShell`], ADR 0041), also
//! inside another shell, and for bash, its distribution too: with the quotes
//! of another one, a name could run something, as `&` does in cmd, and ’ in
//! PowerShell. And the path has to be one that Windows can have: the folder
//! that a shell gave can be any text, also one with a `"`, which would close
//! the quotes of cmd.

use std::borrow::Cow;

use crate::shell::push_powershell_literal;
use crate::term::IntegratedShell;
use crate::wsl::Distribution;

/// A shell at its prompt, as meiga writes to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shell {
    /// PowerShell 7 or Windows PowerShell.
    PowerShell,
    Cmd,
    /// A shell of Linux in WSL, as bash, in its distribution.
    Wsl(Distribution),
}

impl Shell {
    /// The shell at the prompt of a tab, as `integration`, the shell that the
    /// last mark B says, tells: PowerShell and cmd, as they are; and bash,
    /// only in WSL, with `distribution`, the distribution that its B says
    /// too (ADR 0042), in any tab. `None` for a bash whose B does not say it:
    /// one in another computer, as through ssh, or one whose environment
    /// lost it, as after `su -`. The bash of Git, whose folders are not the
    /// ones of WSL, never says it: the script of meiga does nothing in it
    /// (ADR 0041).
    pub fn at(integration: IntegratedShell, distribution: Option<&Distribution>) -> Option<Self> {
        match integration {
            IntegratedShell::PowerShell => Some(Self::PowerShell),
            IntegratedShell::Cmd => Some(Self::Cmd),
            IntegratedShell::Bash => distribution.cloned().map(Self::Wsl),
        }
    }

    /// The command that takes the shell to `folder`, a path of Windows,
    /// without the Enter that runs it: `None` if it cannot go there.
    pub fn go_to(&self, folder: &str) -> Option<String> {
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
            Self::Wsl(distribution) => {
                linux_path(distribution, folder).map(|path| format!("cd {}", posix_quoted(&path)))
            }
        }
    }

    /// `path`, a path of Windows, between the quotes of the shell, as it reads
    /// it: `None` if the shell cannot read it.
    pub fn quote(&self, path: &str) -> Option<String> {
        if !writable(path) {
            return None;
        }
        match self {
            Self::PowerShell => Some(powershell_quoted(path)),
            Self::Cmd => cmd_path(path).map(|path| cmd_quoted(&path)),
            Self::Wsl(distribution) => {
                linux_path(distribution, path).map(|path| posix_quoted(&path))
            }
        }
    }

    /// Whether the shell can get `path`, a path of Windows, as far as its
    /// characters go: it is [`writable`] and, in WSL, it has none of the
    /// characters that WSL gives for the control characters of Linux,
    /// `U+F001` to `U+F01F`. One that it can get, but that [`Shell::go_to`]
    /// or [`Shell::quote`] does not give, is one that the shell has no path
    /// for.
    pub fn takes(&self, path: &str) -> bool {
        writable(path)
            && !(matches!(self, Self::Wsl(_))
                && path.chars().any(|c| ('\u{F001}'..='\u{F01F}').contains(&c)))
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

/// `path`, a path of Windows, as a path of Linux in `distribution`
/// ([`Distribution::linux_path`]), without the control characters that the
/// ones that WSL gives for them become: `None` otherwise.
fn linux_path(distribution: &Distribution, path: &str) -> Option<String> {
    distribution
        .linux_path(path)
        .filter(|linux| !linux.chars().any(char::is_control))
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

    fn ubuntu() -> Distribution {
        Distribution::new("Ubuntu", Some("/mnt/")).unwrap()
    }

    /// The three shells, the one of WSL in Ubuntu.
    fn shells() -> [Shell; 3] {
        [Shell::PowerShell, Shell::Cmd, Shell::Wsl(ubuntu())]
    }

    #[test]
    fn powershell_and_cmd_are_the_ones_that_their_mark_says() {
        // Also inside a bash of WSL, whose distribution was the last one.
        for distribution in [Some(ubuntu()), None] {
            let at = |integration| Shell::at(integration, distribution.as_ref());
            assert_eq!(at(IntegratedShell::PowerShell), Some(Shell::PowerShell));
            assert_eq!(at(IntegratedShell::Cmd), Some(Shell::Cmd));
        }
    }

    #[test]
    fn bash_is_the_one_of_wsl_whose_mark_says_its_distribution() {
        assert_eq!(
            Shell::at(IntegratedShell::Bash, Some(&ubuntu())),
            Some(Shell::Wsl(ubuntu()))
        );
        // Without it, as in another computer, it is none.
        assert_eq!(Shell::at(IntegratedShell::Bash, None), None);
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
    fn wsl_goes_to_the_folder_of_linux_on_a_drive_or_in_its_distribution() {
        let go = |folder| Shell::Wsl(ubuntu()).go_to(folder);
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
        // In its distribution, with the characters that WSL gives for the
        // ones that Windows does not allow, these ones.
        assert_eq!(
            go(r"\\wsl.localhost\Ubuntu\home\ana").as_deref(),
            Some("cd '/home/ana'")
        );
        assert_eq!(go(r"\\wsl$\Ubuntu\").as_deref(), Some("cd '/'"));
        assert_eq!(
            go("\\\\wsl.localhost\\Ubuntu\\tmp\\a\u{F03A}b\\it\u{F022}s\u{F05C}x").as_deref(),
            Some("cd '/tmp/a:b/it\"s\\x'")
        );
        // Where it mounts the drives, as it says.
        let arch = Shell::Wsl(Distribution::new("Arch", Some("/")).unwrap());
        assert_eq!(arch.go_to(r"C:\x").as_deref(), Some("cd '/c/x'"));
        // The network, and another distribution, have no path in it; nor do
        // the drives, if it mounts none.
        assert_eq!(go(r"\\server\share\x"), None);
        assert_eq!(go(r"\\?\UNC\server\share"), None);
        assert_eq!(go(r"\\wsl.localhost\Debian\home"), None);
        let none = Shell::Wsl(Distribution::new("Ubuntu", None).unwrap());
        assert_eq!(none.go_to(r"C:\x"), None);
        assert_eq!(
            none.go_to(r"\\wsl.localhost\Ubuntu\x").as_deref(),
            Some("cd '/x'")
        );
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
        let wsl = Shell::Wsl(ubuntu());
        assert_eq!(
            wsl.quote(path).as_deref(),
            Some(r"'/mnt/c/a b/Bob'\''s ‘x’/100%/f.txt'")
        );
        assert_eq!(
            wsl.quote("\\\\wsl.localhost\\Ubuntu\\srv\\a\u{F03A}b.txt")
                .as_deref(),
            Some("'/srv/a:b.txt'")
        );
        assert_eq!(wsl.quote(r"\\server\share\f.txt"), None);
        assert_eq!(
            Shell::Cmd.quote(r"\\?\UNC\server\share\f.txt").as_deref(),
            Some(r#""\\server\share\f.txt""#)
        );
    }

    #[test]
    fn this_pc_and_a_path_with_a_control_character_cannot_be_written() {
        for shell in shells() {
            assert_eq!(shell.go_to(""), None, "{shell:?}");
            assert_eq!(shell.quote(""), None, "{shell:?}");
            assert!(!shell.takes(""), "{shell:?}");
            for path in ["C:\\a\u{7f}b", "C:\\a\u{85}b", "C:\\a\u{9f}"] {
                assert_eq!(shell.go_to(path), None, "{shell:?} {path:?}");
                assert_eq!(shell.quote(path), None, "{shell:?} {path:?}");
                assert!(!shell.takes(path), "{shell:?} {path:?}");
            }
        }
        // In WSL, nor one with the characters that WSL gives for the control
        // characters, which it would turn into them; the other shells take
        // them as they are. The one of NUL, which no name of Linux has, is
        // itself.
        let path = "\\\\wsl.localhost\\Ubuntu\\a\u{F009}b";
        let wsl = Shell::Wsl(ubuntu());
        assert_eq!(wsl.go_to(path), None);
        assert_eq!(wsl.quote("C:\\a\u{F001}"), None);
        assert!(!wsl.takes(path));
        assert!(Shell::PowerShell.takes(path));
        assert!(Shell::PowerShell.go_to(path).is_some());
        assert_eq!(
            wsl.quote("C:\\a\u{F000}").as_deref(),
            Some("'/mnt/c/a\u{F000}'")
        );
        assert!(wsl.takes("C:\\a\u{F000}"));
        // One that it takes, without a path in it.
        assert!(wsl.takes(r"\\server\share"));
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
            for shell in shells() {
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
