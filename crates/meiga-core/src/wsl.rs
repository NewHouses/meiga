//! The folders of WSL as paths of Windows, and back (subphase 5.6, ADR 0042).
//!
//! A shell of Linux in WSL gives its folder as a path of Linux, as
//! `/home/ana` (OSC 7), and the explorer goes through folders of Windows. The
//! shell integration of bash says in its mark B the distribution where it
//! runs, from `$WSL_DISTRO_NAME`, and where it mounts the drives of Windows,
//! as `/mnt/`, the root of `[automount]` in `/etc/wsl.conf`
//! ([`Distribution`]): with them, a folder of Linux below where it mounts the
//! drives is a folder of the drive, as `/mnt/c/Users` is `C:\Users`, and
//! any other one is reached through `\\wsl.localhost\<distribution>\`, where
//! Windows serves the files of the distribution over 9P. And back, for the
//! paths that the explorer writes at the prompt of bash.
//!
//! Windows does not allow some characters in names that Linux allows: `"`,
//! `*`, `:`, `<`, `>`, `?`, `\`, `|` and the control characters. WSL gives
//! each one to Windows as the character `U+F000` plus its code, in the area
//! for private use, as `a:b` → `a\u{F03A}b`, both through its share and in
//! the drives that it mounts, and takes them back: so do these paths.
//!
//! The 9P server of WSL does not serve the folders where it mounts the
//! drives (`\\wsl.localhost\Ubuntu\mnt\c` is denied), nor follows the links
//! of Linux: a folder below one, as `~/code` → `/mnt/c/Users/ana/code`,
//! cannot be read through `\\wsl.localhost`. So the integration of bash gives
//! its folder without links, and the explorer goes to the drive itself.

/// The servers through which Windows reaches the files of the distributions:
/// the one of Windows 11 and Windows 10 since its build 21354, and the one of
/// before, which still works.
const SERVERS: [&str; 2] = ["wsl.localhost", "wsl$"];

/// The first character of the area for private use where WSL gives the
/// characters that Windows does not allow in names: each one is this one plus
/// its code.
const ESCAPED: u32 = 0xF000;

/// A distribution of WSL, as the shell integration of meiga in its bash says
/// it (ADR 0042).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Distribution {
    /// Its name, as `Ubuntu`.
    name: String,
    /// Where it mounts the drives of Windows, as `/mnt/`, with a `/` at the
    /// end: `None` if it mounts none.
    drives: Option<String>,
}

impl Distribution {
    /// The distribution `name`, which mounts the drives of Windows in
    /// `drives`, a folder of Linux, as `/mnt/` or `/mnt`, or none. `None` for
    /// a name that cannot go in a path of Windows, as an empty one, or one
    /// with a `\`; and a folder that is not absolute is none.
    pub fn new(name: &str, drives: Option<&str>) -> Option<Self> {
        if name.is_empty()
            || name
                .chars()
                .any(|c| c == '/' || c == '\0' || needs_escape(c))
        {
            return None;
        }
        let drives = drives
            .filter(|drives| drives.starts_with('/'))
            .map(|drives| {
                let mut drives = drives.to_owned();
                if !drives.ends_with('/') {
                    drives.push('/');
                }
                drives
            });
        Some(Self {
            name: name.to_owned(),
            drives,
        })
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where it mounts the drives of Windows, as `/mnt/`, if it mounts them.
    pub fn drives(&self) -> Option<&str> {
        self.drives.as_deref()
    }

    /// `path`, an absolute path of Linux in the distribution, as a path of
    /// Windows: below where it mounts the drives, the one of the drive, as
    /// `/mnt/c/Users` → `C:\Users` and `/mnt/c` → `C:\`; otherwise, through
    /// its share, as `/home/ana` → `\\wsl.localhost\Ubuntu\home\ana` and
    /// `/` → `\\wsl.localhost\Ubuntu\`. The characters that Windows does not
    /// allow in names go as WSL gives them.
    pub fn windows_path(&self, path: &str) -> String {
        if let Some(rest) = self
            .drives
            .as_deref()
            .and_then(|drives| path.strip_prefix(drives))
            && let [letter, after @ ..] = rest.as_bytes()
            && letter.is_ascii_alphabetic()
            && matches!(after, [] | [b'/', ..])
        {
            let mut windows = format!("{}:\\", char::from(letter.to_ascii_uppercase()));
            push_windows(&mut windows, &rest[1..]);
            return windows;
        }
        let mut windows = root(&self.name);
        push_windows(&mut windows, path);
        windows
    }

    /// `path`, a path of Windows, as a path of Linux in the distribution:
    /// one on a drive, where it mounts the drive, as `C:\Users` →
    /// `/mnt/c/Users`; and one of the distribution, through
    /// `\\wsl.localhost` or `\\wsl$`, as its path, as
    /// `\\wsl.localhost\Ubuntu\home` → `/home`; with the characters that WSL
    /// gives for the ones that Windows does not allow, these ones. `None`
    /// for another one: of another distribution, of the network, a device,
    /// or on a drive, if it mounts none.
    pub fn linux_path(&self, path: &str) -> Option<String> {
        if let Some((name, rest)) = split(path) {
            if !name.eq_ignore_ascii_case(&self.name) {
                return None;
            }
            let mut linux = String::with_capacity(rest.len() + 1);
            push_linux(&mut linux, rest);
            if linux.is_empty() {
                linux.push('/');
            }
            return Some(linux);
        }
        let drives = self.drives.as_deref()?;
        let path = path.strip_prefix(r"\\?\").unwrap_or(path);
        let [letter, b':', after @ ..] = path.as_bytes() else {
            return None;
        };
        if !letter.is_ascii_alphabetic() || !matches!(after, [] | [b'\\', ..]) {
            return None;
        }
        let mut linux = String::with_capacity(drives.len() + path.len());
        linux.push_str(drives);
        linux.push(char::from(letter.to_ascii_lowercase()));
        push_linux(&mut linux, &path[2..]);
        Some(linux)
    }

    /// The path of `path` on its drive, if it is a path of the distribution
    /// through its share below where it mounts the drives, which its share
    /// does not serve: as `\\wsl.localhost\Ubuntu\mnt\c\x` → `C:\x`.
    pub fn drive_path(&self, path: &str) -> Option<String> {
        split(path)?;
        let windows = self.windows_path(&self.linux_path(path)?);
        (!windows.starts_with(r"\\")).then_some(windows)
    }
}

/// The root of the distribution `name`, as Windows reaches it:
/// `\\wsl.localhost\Ubuntu\`.
pub fn root(name: &str) -> String {
    format!(r"\\{}\{name}\", SERVERS[0])
}

/// The name of the distribution of `path`, a path of Windows, if it is a
/// path of one: after `\\wsl.localhost\` or `\\wsl$\`, also with `\\?\UNC\`
/// before them, in any case.
pub fn distribution(path: &str) -> Option<&str> {
    split(path).map(|(name, _)| name)
}

/// Whether `path`, a path of Windows, is a path of a distribution of WSL
/// ([`distribution`]).
pub fn is_wsl(path: &str) -> bool {
    split(path).is_some()
}

/// The name of the distribution of `path` and the rest of the path after
/// it, without its `\`, if it is a path of a distribution.
fn split(path: &str) -> Option<(&str, &str)> {
    let share = match path.strip_prefix(r"\\?\") {
        Some(rest) => rest
            .get(..4)
            .filter(|unc| unc.eq_ignore_ascii_case(r"UNC\"))
            .map(|unc| &rest[unc.len()..])?,
        None => path.strip_prefix(r"\\")?,
    };
    let (server, rest) = share.split_once('\\')?;
    if !SERVERS
        .iter()
        .any(|known| known.eq_ignore_ascii_case(server))
    {
        return None;
    }
    let (name, rest) = rest.split_once('\\').unwrap_or((rest, ""));
    (!name.is_empty()).then_some((name, rest))
}

/// Whether Windows does not allow `c` in names, so that WSL gives it as
/// another character: not NUL, which no name of Linux has, so that the
/// character of NUL, `U+F000`, stays itself, as WSL leaves it.
fn needs_escape(c: char) -> bool {
    ('\x01'..='\x1f').contains(&c) || matches!(c, '"' | '*' | ':' | '<' | '>' | '?' | '\\' | '|')
}

/// Adds to `windows`, a path of Windows that ends with `\`, the parts of
/// `linux`, a path of Linux, with `\` between them, and the characters that
/// Windows does not allow as WSL gives them.
fn push_windows(windows: &mut String, linux: &str) {
    for (index, part) in linux.split('/').filter(|part| !part.is_empty()).enumerate() {
        if index > 0 {
            windows.push('\\');
        }
        windows.extend(part.chars().map(|c| {
            if needs_escape(c) {
                char::from_u32(ESCAPED + u32::from(c)).unwrap_or(c)
            } else {
                c
            }
        }));
    }
}

/// Adds to `linux` each part of `windows`, the rest of a path of Windows,
/// after a `/`, with the characters that WSL gives for the ones that Windows
/// does not allow as these ones.
fn push_linux(linux: &mut String, windows: &str) {
    for part in windows.split('\\').filter(|part| !part.is_empty()) {
        linux.push('/');
        linux.extend(part.chars().map(|c| {
            u32::from(c)
                .checked_sub(ESCAPED)
                .and_then(char::from_u32)
                .filter(|&escaped| needs_escape(escaped))
                .unwrap_or(c)
        }));
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn ubuntu() -> Distribution {
        Distribution::new("Ubuntu", Some("/mnt/")).unwrap()
    }

    #[test]
    fn a_distribution_has_a_name_that_a_path_can_have() {
        let made = |name, drives| Distribution::new(name, drives);
        assert_eq!(
            made("Ubuntu-24.04", Some("/mnt")),
            Distribution::new("Ubuntu-24.04", Some("/mnt/"))
        );
        assert_eq!(
            made("Ubuntu", Some("/mnt")).unwrap().drives(),
            Some("/mnt/")
        );
        assert_eq!(made("Ubuntu", Some("/")).unwrap().drives(), Some("/"));
        // A folder of the drives that is not absolute is none.
        assert_eq!(made("Ubuntu", Some("mnt/")).unwrap().drives(), None);
        assert_eq!(made("Ubuntu", None).unwrap().drives(), None);
        for name in ["", "a/b", r"a\b", "a:b", "a\tb", "a?", "a\0b"] {
            assert_eq!(made(name, Some("/mnt/")), None, "{name:?}");
        }
    }

    #[test]
    fn a_folder_of_linux_is_on_its_drive_or_in_the_share_of_the_distribution() {
        let ubuntu = ubuntu();
        let windows = |path| ubuntu.windows_path(path);
        assert_eq!(windows("/"), r"\\wsl.localhost\Ubuntu\");
        assert_eq!(windows("/home/ana"), r"\\wsl.localhost\Ubuntu\home\ana");
        assert_eq!(windows("/mnt/c"), r"C:\");
        assert_eq!(windows("/mnt/c/"), r"C:\");
        assert_eq!(windows("/mnt/d/Users/ana"), r"D:\Users\ana");
        // Not a drive: the folder of the drives, and other names in it.
        assert_eq!(windows("/mnt"), r"\\wsl.localhost\Ubuntu\mnt");
        assert_eq!(windows("/mnt/wslg"), r"\\wsl.localhost\Ubuntu\mnt\wslg");
        assert_eq!(windows("/mnt/c1/x"), r"\\wsl.localhost\Ubuntu\mnt\c1\x");
        // Without drives, all go through the share; and with another root.
        let none = Distribution::new("Debian", None).unwrap();
        assert_eq!(
            none.windows_path("/mnt/c/x"),
            r"\\wsl.localhost\Debian\mnt\c\x"
        );
        let top = Distribution::new("Arch", Some("/")).unwrap();
        assert_eq!(top.windows_path("/c/Users"), r"C:\Users");
        assert_eq!(top.windows_path("/home"), r"\\wsl.localhost\Arch\home");
        assert_eq!(top.windows_path("/"), r"\\wsl.localhost\Arch\");
    }

    #[test]
    fn the_characters_that_windows_does_not_allow_go_as_wsl_gives_them() {
        let ubuntu = ubuntu();
        assert_eq!(
            ubuntu.windows_path("/tmp/a:b/\"q\"/x*?/<y>|/back\\slash/t\tab"),
            "\\\\wsl.localhost\\Ubuntu\\tmp\\a\u{F03A}b\\\u{F022}q\u{F022}\\x\u{F02A}\u{F03F}\\\u{F03C}y\u{F03E}\u{F07C}\\back\u{F05C}slash\\t\u{F009}ab"
        );
        assert_eq!(ubuntu.windows_path("/mnt/c/a:b"), "C:\\a\u{F03A}b");
        // The others stay: DEL, which Windows allows, and the ones of
        // Windows that a name can have; and the character of NUL, which no
        // name of Linux has, both ways.
        assert_eq!(
            ubuntu.windows_path("/a\u{7f}b/c d'e%f~g.é/\u{F000}"),
            "\\\\wsl.localhost\\Ubuntu\\a\u{7f}b\\c d'e%f~g.é\\\u{F000}"
        );
        assert_eq!(
            ubuntu
                .linux_path("\\\\wsl.localhost\\Ubuntu\\a\u{F000}b")
                .as_deref(),
            Some("/a\u{F000}b")
        );
    }

    #[test]
    fn a_path_of_windows_is_one_of_linux_on_a_drive_or_in_the_distribution() {
        let ubuntu = ubuntu();
        let linux = |path| ubuntu.linux_path(path);
        assert_eq!(linux(r"C:\Users\ana").as_deref(), Some("/mnt/c/Users/ana"));
        assert_eq!(linux(r"C:\").as_deref(), Some("/mnt/c"));
        assert_eq!(linux("D:").as_deref(), Some("/mnt/d"));
        assert_eq!(linux(r"\\?\E:\x\").as_deref(), Some("/mnt/e/x"));
        assert_eq!(
            linux(r"\\wsl.localhost\Ubuntu\home\ana").as_deref(),
            Some("/home/ana")
        );
        assert_eq!(linux(r"\\wsl.localhost\Ubuntu\").as_deref(), Some("/"));
        assert_eq!(linux(r"\\wsl.localhost\Ubuntu").as_deref(), Some("/"));
        assert_eq!(linux(r"\\wsl$\Ubuntu\tmp").as_deref(), Some("/tmp"));
        assert_eq!(
            linux(r"\\WSL.LocalHost\ubuntu\tmp").as_deref(),
            Some("/tmp")
        );
        assert_eq!(
            linux(r"\\?\UNC\wsl.localhost\Ubuntu\srv").as_deref(),
            Some("/srv")
        );
        assert_eq!(linux(r"\\?\unc\wsl$\Ubuntu").as_deref(), Some("/"));
        assert_eq!(
            linux("\\\\wsl.localhost\\Ubuntu\\tmp\\a\u{F03A}b\\back\u{F05C}slash\\t\u{F009}ab")
                .as_deref(),
            Some("/tmp/a:b/back\\slash/t\tab")
        );
        assert_eq!(linux("C:\\a\u{F03A}b").as_deref(), Some("/mnt/c/a:b"));
        // A character of the private area that WSL does not give stays.
        assert_eq!(
            linux("C:\\a\u{F041}b\u{F07F}").as_deref(),
            Some("/mnt/c/a\u{F041}b\u{F07F}")
        );
        // Another distribution, the network, a device, a volume, and a
        // relative path.
        for path in [
            r"\\wsl.localhost\Debian\home",
            r"\\wsl.localhost\",
            r"\\wsl$",
            r"\\server\share\x",
            r"\\?\UNC\server\share",
            r"\\.\pipe\x",
            r"\\?\Volume{0b1a}\x",
            r"C:x",
            "x",
            "",
        ] {
            assert_eq!(linux(path), None, "{path}");
        }
        // Without drives, none on a drive.
        let none = Distribution::new("Ubuntu", None).unwrap();
        assert_eq!(none.linux_path(r"C:\x"), None);
        assert_eq!(
            none.linux_path(r"\\wsl.localhost\Ubuntu\x").as_deref(),
            Some("/x")
        );
        let top = Distribution::new("Arch", Some("/")).unwrap();
        assert_eq!(top.linux_path(r"C:\Users").as_deref(), Some("/c/Users"));
    }

    #[test]
    fn a_folder_of_the_drives_through_the_share_is_the_drive() {
        let ubuntu = ubuntu();
        let drive = |path| ubuntu.drive_path(path);
        assert_eq!(
            drive(r"\\wsl.localhost\Ubuntu\mnt\c").as_deref(),
            Some(r"C:\")
        );
        assert_eq!(
            drive(r"\\wsl$\ubuntu\mnt\d\x y").as_deref(),
            Some(r"D:\x y")
        );
        for path in [
            r"\\wsl.localhost\Ubuntu\mnt",
            r"\\wsl.localhost\Ubuntu\mnt\wslg",
            r"\\wsl.localhost\Ubuntu\home",
            r"\\wsl.localhost\Debian\mnt\c",
            r"C:\x",
        ] {
            assert_eq!(drive(path), None, "{path}");
        }
    }

    #[test]
    fn a_path_of_windows_says_its_distribution() {
        assert_eq!(distribution(r"\\wsl.localhost\Ubuntu\home"), Some("Ubuntu"));
        assert_eq!(distribution(r"\\wsl$\Debian"), Some("Debian"));
        assert_eq!(distribution(r"\\?\UNC\WSL.LOCALHOST\Arch\"), Some("Arch"));
        for path in [
            r"\\wsl.localhost\",
            r"\\wsl.localhost",
            r"\\server\share",
            r"C:\wsl.localhost\x",
            r"\\?\C:\x",
        ] {
            assert_eq!(distribution(path), None, "{path}");
            assert!(!is_wsl(path), "{path}");
        }
        assert!(is_wsl(r"\\wsl.localhost\Ubuntu\"));
        assert_eq!(root("Ubuntu"), r"\\wsl.localhost\Ubuntu\");
    }

    proptest! {
        // Without the characters of the area for private use that WSL gives
        // for the ones that Windows does not allow, as `U+F03A`: a name of
        // Linux that has one comes back as the character that it stands for,
        // as with WSL itself, which gives both the same way.
        #[test]
        fn a_folder_of_linux_goes_and_comes_back(
            parts in proptest::collection::vec("[a-z:*?\"<>|\\\\\t\u{1}\u{7f} é.%'~-]{1,6}", 0..5),
            drive in proptest::option::of("[a-z]"),
        ) {
            let ubuntu = ubuntu();
            let mut path = drive.map_or_else(String::new, |letter| format!("/mnt/{letter}"));
            for part in &parts {
                path.push('/');
                path.push_str(part);
            }
            if path.is_empty() {
                path.push('/');
            }
            let windows = ubuntu.windows_path(&path);
            prop_assert_eq!(ubuntu.linux_path(&windows), Some(path));
        }
    }
}
