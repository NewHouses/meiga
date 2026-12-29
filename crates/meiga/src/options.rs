//! The command-line options.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use meiga_core::model::GroupColor;
use meiga_core::shell;

/// How to run meiga.
pub const USAGE: &str = "Usage: meiga [--trace-frames <file>] [--marks] [--draw-unseen]
             [--group <name> <colour> <tabs>]... [--] [<program> [<arguments>]]
       meiga [--trace-frames <file>] [--marks] [--draw-unseen]
             --bench partial|full|text|gradient

  <program>              The program to run in the first tab, and its arguments.
                         Without it, the default profile.
  --                     The end of the options: what follows is the program.
  --trace-frames <file>  Write a line per frame to <file> (CSV).
  --marks                Draw a magenta border around the areas that each frame
                         presents.
  --draw-unseen          Draw also while the window cannot be seen, on another
                         virtual desktop, or with the session locked or
                         disconnected: for the measurements away from it.
  --group <name> <colour> <tabs>
                         After the first tab, open <tabs> tabs (1 to 100) with
                         the default profile in a new group, with <name>, which
                         can be empty, and <colour>: blue, purple, pink, red,
                         orange, yellow, green or cyan. It can be repeated.
  --bench partial        Instead of a terminal, move a small square without stopping.
  --bench full           Instead of a terminal, change the whole window without stopping.
  --bench text           Instead of a terminal, fill the whole window with text that
                         changes at every frame.
  --bench gradient       The same text, on the gradient of the background of a theme.";

/// The most tabs that `--group` opens.
const MAX_GROUP_TABS: usize = 100;

/// What to draw instead of a terminal, to measure the cost of the frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchMode {
    /// A frame that presents a small part of the window.
    Partial,
    /// A frame that presents the whole window.
    Full,
    /// A frame that composes the whole window full of text, and presents
    /// it.
    Text,
    /// The same, on the gradient of the background of a theme, which mixes
    /// the text with the colour of each row of pixels (subphase 8.3).
    Gradient,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The file of the frame log.
    pub trace_frames: Option<PathBuf>,
    /// Whether the window shows the areas that each frame presents.
    pub marks: bool,
    /// Whether meiga draws also while the window cannot be seen, although
    /// it is not minimized, as before subphase 8.6: the measurements that
    /// run with the session disconnected or locked draw as before.
    pub draw_unseen: bool,
    pub bench: Option<BenchMode>,
    /// The groups of tabs to open after the first tab, in their order.
    pub groups: Vec<GroupOption>,
    /// The command line of the program of the first tab, quoted for
    /// Windows, or `None` for the default profile.
    pub command: Option<String>,
}

/// A group of tabs that meiga opens at the start, after the first tab, with
/// `--group`: for the checks, and to try the groups before their menus
/// (subphase 6.2, ADR 0045).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupOption {
    /// Its name, which can be empty.
    pub name: String,
    pub color: GroupColor,
    /// How many tabs it opens with the default profile, from 1 to 100.
    pub tabs: usize,
}

impl Options {
    /// Reads the options from `args`, without the name of the program. The
    /// first argument that is not an option, or the one after `--`, is the
    /// program: it and the ones after it are its command line.
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut options = Options::default();
        let mut args = args.into_iter();
        let mut program = None;
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--trace-frames") => {
                    let path = args
                        .next()
                        .ok_or("--trace-frames needs the path of a file.")?;
                    options.trace_frames = Some(PathBuf::from(path));
                }
                Some("--marks") => options.marks = true,
                Some("--draw-unseen") => options.draw_unseen = true,
                Some("--bench") => {
                    options.bench = Some(match args.next().as_deref().and_then(OsStr::to_str) {
                        Some("partial") => BenchMode::Partial,
                        Some("full") => BenchMode::Full,
                        Some("text") => BenchMode::Text,
                        Some("gradient") => BenchMode::Gradient,
                        _ => {
                            return Err(
                                "--bench needs 'partial', 'full', 'text' or 'gradient'.".into()
                            );
                        }
                    });
                }
                Some("--group") => {
                    let mut value = || {
                        args.next()
                            .ok_or("--group needs a name, a colour and a number of tabs.")
                    };
                    let name = value()?.into_string().map_err(|name| {
                        format!(
                            "The name of a group can only have valid Unicode: {}",
                            name.to_string_lossy()
                        )
                    })?;
                    let color = value()?;
                    let color =
                        color
                            .to_str()
                            .and_then(GroupColor::from_name)
                            .ok_or_else(|| {
                                format!(
                                    "{} is not a colour of a group: blue, purple, pink, red, \
                             orange, yellow, green or cyan.",
                                    color.to_string_lossy()
                                )
                            })?;
                    let tabs = value()?
                        .to_str()
                        .and_then(|tabs| tabs.parse().ok())
                        .filter(|tabs| (1..=MAX_GROUP_TABS).contains(tabs))
                        .ok_or("--group opens from 1 to 100 tabs.")?;
                    options.groups.push(GroupOption { name, color, tabs });
                }
                Some("--") => {
                    program = args.next();
                    break;
                }
                Some(option) if option.starts_with('-') => {
                    return Err(format!("Unknown option: {option}"));
                }
                _ => {
                    program = Some(arg);
                    break;
                }
            }
        }
        if options.bench.is_some() && !options.groups.is_empty() {
            return Err("--bench does not open groups.".into());
        }
        let Some(program) = program else {
            return Ok(options);
        };
        if options.bench.is_some() {
            return Err("--bench does not run a program.".into());
        }
        let text = |arg: OsString| {
            arg.into_string().map_err(|arg| {
                format!(
                    "The command line can only have valid Unicode: {}",
                    arg.to_string_lossy()
                )
            })
        };
        let program = text(program)?;
        let arguments = args.map(text).collect::<Result<Vec<_>, _>>()?;
        let command = shell::command_line(&program, &arguments)
            .ok_or_else(|| format!("The name of a program cannot have quotes: {program}"))?;
        options.command = Some(command);
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use std::os::windows::ffi::OsStringExt as _;

    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        Options::parse(args.iter().map(OsString::from))
    }

    fn command(args: &[&str]) -> Option<String> {
        parse(args).unwrap().command
    }

    #[test]
    fn no_options_run_the_default_shell() {
        assert_eq!(parse(&[]), Ok(Options::default()));
        assert_eq!(parse(&["--"]), Ok(Options::default()));
    }

    #[test]
    fn options_take_their_values() {
        assert_eq!(
            parse(&["--bench", "full", "--trace-frames", r"C:\perf\frames.csv"]),
            Ok(Options {
                trace_frames: Some(PathBuf::from(r"C:\perf\frames.csv")),
                marks: false,
                draw_unseen: false,
                bench: Some(BenchMode::Full),
                groups: Vec::new(),
                command: None,
            })
        );
        assert!(parse(&["--marks", "cmd"]).unwrap().marks);
        assert!(parse(&["--draw-unseen", "cmd"]).unwrap().draw_unseen);
        assert!(!parse(&["cmd", "--draw-unseen"]).unwrap().draw_unseen);
        assert_eq!(
            parse(&["--bench", "partial"]).unwrap().bench,
            Some(BenchMode::Partial)
        );
        assert_eq!(
            parse(&["--bench", "text"]).unwrap().bench,
            Some(BenchMode::Text)
        );
        assert_eq!(
            parse(&["--bench", "gradient"]).unwrap().bench,
            Some(BenchMode::Gradient)
        );
    }

    #[test]
    fn the_program_and_its_arguments_are_the_command_line() {
        let options = parse(&[
            "--trace-frames",
            "frames.csv",
            "pwsh",
            "-NoProfile",
            "-File",
            r"C:\my scripts\spinner.ps1",
        ])
        .unwrap();
        assert_eq!(options.trace_frames, Some(PathBuf::from("frames.csv")));
        assert_eq!(
            options.command.as_deref(),
            Some(r#"pwsh -NoProfile -File "C:\my scripts\spinner.ps1""#)
        );
        // After the program, the options are its own.
        assert_eq!(
            command(&["cmd", "--bench", "full"]).as_deref(),
            Some("cmd --bench full")
        );
        // After --, also a program that starts with a hyphen.
        assert_eq!(command(&["--", "-weird"]).as_deref(), Some("-weird"));
    }

    #[test]
    fn wrong_options_are_errors() {
        assert_eq!(parse(&["--fast"]), Err("Unknown option: --fast".into()));
        assert_eq!(
            parse(&["-NoProfile", "pwsh"]),
            Err("Unknown option: -NoProfile".into())
        );
        assert!(parse(&["--trace-frames"]).is_err());
        assert!(parse(&["--bench"]).is_err());
        assert!(parse(&["--bench", "half"]).is_err());
        assert_eq!(
            parse(&["--bench", "full", "pwsh"]),
            Err("--bench does not run a program.".into())
        );
        assert!(parse(&[r#"C:\a"b.exe"#]).is_err());
    }

    #[test]
    fn the_command_line_can_only_have_valid_unicode() {
        // A lone surrogate, which the command line of Windows can have: in
        // the program, also after --, and in one of its arguments.
        let wrong = OsString::from_wide(&[u16::from(b'a'), 0xD800]);
        let error: Result<Options, String> =
            Err("The command line can only have valid Unicode: a\u{FFFD}".into());
        assert_eq!(Options::parse([wrong.clone()]), error);
        assert_eq!(Options::parse(["--".into(), wrong.clone()]), error);
        assert_eq!(
            Options::parse(["pwsh".into(), "-File".into(), wrong]),
            error
        );
    }

    #[test]
    fn groups_open_after_the_first_tab_in_their_order() {
        let options = parse(&[
            "--group",
            "build logs",
            "Blue",
            "3",
            "--marks",
            "--group",
            "",
            "cyan",
            "100",
            "pwsh",
            "--group",
        ])
        .unwrap();
        assert_eq!(
            options.groups,
            [
                GroupOption {
                    name: "build logs".into(),
                    color: GroupColor::Blue,
                    tabs: 3,
                },
                GroupOption {
                    name: String::new(),
                    color: GroupColor::Cyan,
                    tabs: 100,
                },
            ]
        );
        assert!(options.marks);
        // After the program, the options are its own.
        assert_eq!(options.command.as_deref(), Some("pwsh --group"));
    }

    #[test]
    fn a_wrong_group_is_an_error() {
        let needs = Err("--group needs a name, a colour and a number of tabs.".into());
        assert_eq!(parse(&["--group"]), needs);
        assert_eq!(parse(&["--group", "a", "blue"]), needs);
        assert_eq!(
            parse(&["--group", "a", "grey", "2"]),
            Err(
                "grey is not a colour of a group: blue, purple, pink, red, orange, yellow, \
                 green or cyan."
                    .into()
            )
        );
        let tabs = Err("--group opens from 1 to 100 tabs.".into());
        for count in ["0", "101", "-1", "two", ""] {
            assert_eq!(parse(&["--group", "a", "red", count]), tabs, "{count}");
        }
        assert_eq!(
            parse(&["--bench", "full", "--group", "a", "red", "1"]),
            Err("--bench does not open groups.".into())
        );
        // A name that is not valid Unicode, as one with a lone surrogate,
        // which the command line of Windows can have.
        let name = OsString::from_wide(&[u16::from(b'a'), 0xD800]);
        assert_eq!(
            Options::parse(["--group".into(), name, "red".into(), "1".into()]),
            Err("The name of a group can only have valid Unicode: a\u{FFFD}".into())
        );
    }
}
