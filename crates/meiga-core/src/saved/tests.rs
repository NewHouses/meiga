use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::*;

/// The example of the module: four tabs, the second one active, and the two
/// in the middle in the group "web".
const EXAMPLE: &str = r#"version = 2

[window]
x = 104
y = 64
width = 1280
height = 800
dpi = 144
maximized = false
active = 2

[[group]]
name = "web"
color = "blue"
collapsed = false

[[tab]]
profile = "PowerShell"
folder = 'C:\Users\ana\src\meiga'

[[tab]]
profile = "PowerShell"
name = "build"
folder = 'C:\Users\ana\src\web'
group = 1

[[tab]]
profile = "Ubuntu"
folder = "/home/ana/web"
distribution = "Ubuntu"
home = "/home/ana"
group = 1

[[tab]]
command = "vim notas.txt"
"#;

/// The example as version 1 of the file had it, of subphases 7.1 and 7.2:
/// without `dpi` nor `home`.
const VERSION_1: &str = r#"version = 1

[window]
x = 104
y = 64
width = 1280
height = 800
maximized = false
active = 2

[[group]]
name = "web"
color = "blue"
collapsed = false

[[tab]]
profile = "PowerShell"
folder = 'C:\Users\ana\src\meiga'

[[tab]]
profile = "PowerShell"
name = "build"
folder = 'C:\Users\ana\src\web'
group = 1

[[tab]]
profile = "Ubuntu"
folder = "/home/ana/web"
distribution = "Ubuntu"
group = 1

[[tab]]
command = "vim notas.txt"
"#;

/// The window of the example.
const WINDOW: Placement = Placement {
    x: 104,
    y: 64,
    width: 1280,
    height: 800,
    dpi: Some(144),
    maximized: false,
};

fn tab(program: Program) -> Tab {
    Tab {
        program,
        name: None,
        folder: None,
        home: None,
        group: None,
    }
}

fn profile(name: &str) -> Program {
    Program::Profile(name.to_owned())
}

fn windows(path: &str) -> Option<Folder> {
    Some(Folder::Windows(path.to_owned()))
}

/// The session of the example.
fn example() -> Session {
    Session {
        window: WINDOW,
        groups: vec![Group {
            name: "web".to_owned(),
            color: GroupColor::Blue,
            collapsed: false,
        }],
        tabs: vec![
            Tab {
                folder: windows(r"C:\Users\ana\src\meiga"),
                ..tab(profile("PowerShell"))
            },
            Tab {
                name: Some("build".to_owned()),
                folder: windows(r"C:\Users\ana\src\web"),
                group: Some(0),
                ..tab(profile("PowerShell"))
            },
            Tab {
                folder: Some(Folder::Linux {
                    path: "/home/ana/web".to_owned(),
                    distribution: Some("Ubuntu".to_owned()),
                }),
                home: Some("/home/ana".to_owned()),
                group: Some(0),
                ..tab(profile("Ubuntu"))
            },
            tab(Program::Command("vim notas.txt".to_owned())),
        ],
        active: Some(1),
    }
}

/// The problem of the file `text`, with its line and its column.
fn problem(text: &str) -> String {
    parse(text.as_bytes()).unwrap_err().to_string()
}

/// The text of the example with `old` replaced by `new`, which has to be
/// there once.
fn changed(old: &str, new: &str) -> String {
    assert_eq!(EXAMPLE.matches(old).count(), 1, "{old:?}");
    EXAMPLE.replace(old, new)
}

/// A file with a window and the tables `rest`, which the tests of the
/// tabs and the groups change: of the last version, without `dpi`.
fn with(rest: &str) -> String {
    format!(
        "version = 2\n\n[window]\nx = 0\ny = 0\nwidth = 640\nheight = 480\nmaximized = false\n{rest}"
    )
}

#[test]
fn the_example_is_written_as_the_module_shows_it() {
    assert_eq!(example().to_toml(), EXAMPLE);
}

#[test]
fn the_example_is_read_as_it_was_written() {
    assert_eq!(parse(EXAMPLE.as_bytes()), Ok(example()));
}

#[test]
fn a_file_of_version_1_is_read_as_one_of_version_2_without_its_new_keys() {
    // Its step to version 2: the window without its dots per inch, which is
    // not scaled, and the tab of Linux without its home folder.
    let mut session = example();
    session.window.dpi = None;
    session.tabs[2].home = None;
    assert_eq!(parse(VERSION_1.as_bytes()), Ok(session.clone()));
    // Saved again, it is of version 2.
    assert!(session.to_toml().starts_with("version = 2\n"));
}

#[test]
fn the_keys_of_version_2_are_not_in_a_file_of_version_1() {
    let file = VERSION_1.replace("height = 800\n", "height = 800\ndpi = 96\n");
    assert_eq!(
        problem(&file),
        "Line 8, column 1: `dpi` came in version 2 of the file, and this one is version 1"
    );
    let file = VERSION_1.replace(
        "distribution = \"Ubuntu\"\n",
        "distribution = \"Ubuntu\"\nhome = \"/home/ana\"\n",
    );
    // The tabs, which meiga reads before the version, in the order of the
    // names of the tables, know it too.
    assert_eq!(
        problem(&file),
        "Line 30, column 1: `home` came in version 2 of the file, and this one is version 1"
    );
    // Also in a table inline.
    let inline = "window = { x = 0, y = 0, width = 1, height = 1, dpi = 96, maximized = false }\n";
    let column = inline.find("dpi").unwrap() + 1;
    assert_eq!(
        problem(&format!("version = 1\n{inline}")),
        format!(
            "Line 2, column {column}: `dpi` came in version 2 of the file, and this one is \
             version 1"
        )
    );
}

#[test]
fn a_window_without_tabs_keeps_only_its_place() {
    // Once the last tab closed it (ADR 0049).
    let session = Session {
        window: Placement {
            x: -1907,
            y: -8,
            width: 1,
            height: u32::MAX,
            dpi: None,
            maximized: true,
        },
        groups: Vec::new(),
        tabs: Vec::new(),
        active: None,
    };
    let text = session.to_toml();
    // Without its dots per inch, which a file of version 1 did not have.
    assert_eq!(
        text,
        "version = 2\n\n[window]\nx = -1907\ny = -8\nwidth = 1\nheight = 4294967295\nmaximized = true\n"
    );
    assert_eq!(parse(text.as_bytes()), Ok(session));
}

#[test]
fn the_texts_take_the_quotes_that_they_need() {
    let quoted = |text: &str| Quoted(text).to_string();
    // Without anything to escape, between double quotes.
    assert_eq!(quoted("web"), r#""web""#);
    assert_eq!(quoted(""), r#""""#);
    assert_eq!(quoted("/home/ana/O'Brien"), r#""/home/ana/O'Brien""#);
    assert_eq!(quoted("Ñandú 😀"), r#""Ñandú 😀""#);
    // A backslash or a double quote, without a single quote, between single
    // quotes: a path of Windows keeps its backslashes as they are.
    assert_eq!(quoted(r"C:\Users\ana"), r"'C:\Users\ana'");
    assert_eq!(
        quoted(r#""C:\Program Files\PowerShell\7\pwsh.exe" -NoLogo"#),
        r#"'"C:\Program Files\PowerShell\7\pwsh.exe" -NoLogo'"#
    );
    // With a single quote too, or with a control character, between double
    // quotes, with the escapes.
    assert_eq!(quoted(r"C:\Users\O'Brien"), r#""C:\\Users\\O'Brien""#);
    assert_eq!(quoted("say \"hi\" 'there'"), r#""say \"hi\" 'there'""#);
    assert_eq!(
        quoted("a\u{8}\t\n\u{c}\r\u{0}\u{1b}\u{7f}\u{85}\u{9f}\u{a0}b"),
        "\"a\\b\\t\\n\\f\\r\\u0000\\u001B\\u007F\\u0085\\u009F\u{a0}b\""
    );
    assert_eq!(quoted("tab\there"), r#""tab\there""#);
}

#[test]
fn each_value_comes_back_as_it_was() {
    // The texts that need each kind of quotes, in every place.
    let names = [
        "web",
        r"C:\Users\ana",
        r"C:\Users\O'Brien",
        "a\nb",
        "\u{1b}[31m",
        "´`\"'\\",
    ];
    for name in names {
        let session = Session {
            window: WINDOW,
            groups: vec![Group {
                name: name.to_owned(),
                color: GroupColor::Cyan,
                collapsed: true,
            }],
            tabs: vec![
                Tab {
                    name: Some(name.to_owned()),
                    folder: Some(Folder::Windows(name.to_owned())),
                    group: Some(0),
                    ..tab(Program::Command(name.to_owned()))
                },
                Tab {
                    folder: Some(Folder::Linux {
                        path: format!("/{name}"),
                        distribution: Some(name.to_owned()),
                    }),
                    home: Some(format!("/{name}")),
                    ..tab(Program::Profile(name.to_owned()))
                },
                Tab {
                    folder: Some(Folder::Linux {
                        path: "/".to_owned(),
                        distribution: None,
                    }),
                    ..tab(profile("Ubuntu"))
                },
            ],
            active: Some(2),
        };
        assert_eq!(parse(session.to_toml().as_bytes()), Ok(session), "{name:?}");
    }
}

#[test]
fn a_group_without_a_name_has_no_name_in_the_file() {
    let session = Session {
        window: WINDOW,
        groups: vec![
            Group {
                name: String::new(),
                color: GroupColor::Orange,
                collapsed: true,
            },
            Group {
                name: "docs".to_owned(),
                color: GroupColor::Green,
                collapsed: false,
            },
        ],
        tabs: vec![
            Tab {
                group: Some(0),
                ..tab(profile("cmd"))
            },
            Tab {
                group: Some(1),
                ..tab(profile("cmd"))
            },
        ],
        active: Some(0),
    };
    let text = session.to_toml();
    assert!(
        text.contains("[[group]]\ncolor = \"orange\"\ncollapsed = true\n"),
        "{text}"
    );
    assert_eq!(parse(text.as_bytes()), Ok(session));
    // An empty name in the file is no name too.
    let empty = text.replace(
        "[[group]]\ncolor = \"orange\"",
        "[[group]]\nname = ''\ncolor = \"orange\"",
    );
    assert_eq!(parse(empty.as_bytes()).unwrap().groups[0].name, "");
}

#[test]
fn the_file_may_have_what_toml_allows() {
    // A byte order mark, comments, another order, integers in hexadecimal,
    // with underscores and with a sign, colours in capitals, and the tables
    // inline.
    let text = "\u{feff}# A session.\n\
        [[tab]]\n\
        group = +1\n\
        profile = 'cmd'\n\
        \n\
        [window]\n\
        active = 0x1\n\
        maximized = true\n\
        x = -1_000\n\
        y = 0o17\n\
        width = 1_920\n\
        height = 0b1010\n\
        \n\
        [[group]]\n\
        collapsed = false\n\
        color = 'CYAN'\n\
        \n\
        version = 1\n";
    // `version` after a table belongs to the table, not to the file.
    assert_eq!(problem(text), "Line 18, column 1: unknown key `version`");
    let text = text
        .replace("\nversion = 1\n", "\n")
        .replace("\u{feff}", "\u{feff}version = 1\n");
    assert_eq!(
        parse(text.as_bytes()),
        Ok(Session {
            window: Placement {
                x: -1000,
                y: 15,
                width: 1920,
                height: 10,
                dpi: None,
                maximized: true,
            },
            groups: vec![Group {
                name: String::new(),
                color: GroupColor::Cyan,
                collapsed: false,
            }],
            tabs: vec![Tab {
                group: Some(0),
                ..tab(profile("cmd"))
            }],
            active: Some(0),
        })
    );
    let inline = "version = 1\n\
        window = { x = 0, y = 0, width = 1, height = 1, maximized = false, active = 1 }\n\
        tab = [{ command = 'pwsh' }]\n";
    assert_eq!(
        parse(inline.as_bytes()).map(|session| session.tabs),
        Ok(vec![tab(Program::Command("pwsh".to_owned()))])
    );
}

#[test]
fn a_file_that_is_not_toml_says_where() {
    assert_eq!(
        parse(b"version = 1\n\xff\n").unwrap_err().to_string(),
        "Line 2, column 1: the file is not UTF-8 text"
    );
    assert!(
        problem("version = 1\n[window\n").starts_with("Line 2, column 8: "),
        "{}",
        problem("version = 1\n[window\n")
    );
    // A key twice.
    assert!(
        problem("version = 1\nversion = 1\n").starts_with("Line 2, column 1: "),
        "{}",
        problem("version = 1\nversion = 1\n")
    );
}

#[test]
fn a_file_of_more_than_1_mib_is_refused() {
    // The example, and blank lines after it.
    let mut large = EXAMPLE.as_bytes().to_vec();
    large.resize(MAX_SIZE + 1, b'\n');
    assert_eq!(
        parse(&large).unwrap_err().to_string(),
        "the file has more than 1 MiB"
    );
    large.truncate(MAX_SIZE);
    assert_eq!(parse(&large), Ok(example()));
}

#[test]
fn the_file_needs_its_version_and_its_window() {
    assert_eq!(problem(""), "`version` is missing");
    assert_eq!(problem("# Nothing.\n"), "`version` is missing");
    assert_eq!(problem("version = 1\n"), "`[window]` is missing");
    assert_eq!(problem("version = 2\n"), "`[window]` is missing");
    assert_eq!(
        problem(&changed("version = 2\n", "")),
        "`version` is missing"
    );
}

#[test]
fn a_later_version_is_of_a_newer_meiga() {
    let newer = |file: &str| parse(file.as_bytes());
    assert_eq!(
        newer(&changed("version = 2", "version = 3")),
        Err(Unreadable::Newer(3))
    );
    assert_eq!(
        problem(&changed("version = 2", "version = 3")),
        "the file is of version 3, of a newer meiga: this one reads up to version 2"
    );
    // Whatever else the file has: it is for that meiga, which may know it.
    assert_eq!(
        newer(&changed("version = 2", "version = 3\ntheme = 'dark'")),
        Err(Unreadable::Newer(3))
    );
    assert_eq!(
        newer(&changed("version = 2", "theme = 'dark'\nversion = 9")),
        Err(Unreadable::Newer(9))
    );
    assert_eq!(
        newer("version = 3\n[window]\nx = 'a'\n"),
        Err(Unreadable::Newer(3))
    );
    assert_eq!(newer("version = 3\n"), Err(Unreadable::Newer(3)));
}

#[test]
fn a_version_before_the_first_one_is_wrong() {
    assert_eq!(
        problem(&changed("version = 2", "version = 0")),
        "Line 1, column 11: `version` has to be from 1 to 2, not 0"
    );
    // Before the other problems of the file, also the ones before it.
    assert_eq!(
        problem(&changed("version = 2", "theme = 'dark'\nversion = -1")),
        "Line 2, column 11: `version` has to be from 1 to 2, not -1"
    );
    assert_eq!(
        problem(&changed("version = 2", "version = '2'")),
        "Line 1, column 11: `version` has to be an integer, not a string"
    );
    assert_eq!(
        problem(&changed("version = 2", "version = 99999999999999999999")),
        "Line 1, column 11: `version` is too large"
    );
}

#[test]
fn a_key_that_meiga_does_not_know_is_refused() {
    assert_eq!(
        problem(&changed("version = 2\n", "version = 2\ntheme = 'dark'\n")),
        "Line 2, column 1: unknown key `theme`"
    );
    assert_eq!(
        problem(&changed(
            "maximized = false\n",
            "maximized = false\nzoom = 2\n"
        )),
        "Line 10, column 1: unknown key `zoom`"
    );
    assert_eq!(
        problem(&changed(
            "collapsed = false\n",
            "collapsed = false\nhidden = true\n"
        )),
        "Line 16, column 1: unknown key `hidden`"
    );
    assert_eq!(
        problem(&changed(
            "command = \"vim notas.txt\"\n",
            "command = \"vim notas.txt\"\ntitle = \"vim\"\n"
        )),
        "Line 36, column 1: unknown key `title`"
    );
}

#[test]
fn the_window_is_checked() {
    assert_eq!(
        problem("version = 1\nwindow = 3\n"),
        "Line 2, column 10: `window` has to be a table ([window]), not an integer"
    );
    assert_eq!(
        problem(&changed("x = 104", "x = '104'")),
        "Line 4, column 5: `x` has to be an integer, not a string"
    );
    assert_eq!(
        problem(&changed("x = 104", "x = 2147483648")),
        "Line 4, column 5: `x` has to be from -2147483648 to 2147483647, not 2147483648"
    );
    assert_eq!(
        problem(&changed("y = 64", "y = -2147483649")),
        "Line 5, column 5: `y` has to be from -2147483648 to 2147483647, not -2147483649"
    );
    assert_eq!(
        problem(&changed("width = 1280", "width = 0")),
        "Line 6, column 9: `width` has to be from 1 to 4294967295, not 0"
    );
    assert_eq!(
        problem(&changed("height = 800", "height = 4294967296")),
        "Line 7, column 10: `height` has to be from 1 to 4294967295, not 4294967296"
    );
    assert_eq!(
        problem(&changed("height = 800", "height = 1.5")),
        "Line 7, column 10: `height` has to be an integer, not a float"
    );
    assert_eq!(
        problem(&changed("maximized = false", "maximized = 0")),
        "Line 9, column 13: `maximized` has to be true or false, not an integer"
    );
    // The dots per inch, from half of 100 % to twice 500 %.
    assert_eq!(
        problem(&changed("dpi = 144", "dpi = 47")),
        "Line 8, column 7: `dpi` has to be from 48 to 960, not 47"
    );
    assert_eq!(
        problem(&changed("dpi = 144", "dpi = 961")),
        "Line 8, column 7: `dpi` has to be from 48 to 960, not 961"
    );
    assert_eq!(
        problem(&changed("dpi = 144", "dpi = -96")),
        "Line 8, column 7: `dpi` has to be from 48 to 960, not -96"
    );
    assert_eq!(
        problem(&changed("dpi = 144", "dpi = '144'")),
        "Line 8, column 7: `dpi` has to be an integer, not a string"
    );
    for dpi in [48, 96, 960] {
        let file = changed("dpi = 144", &format!("dpi = {dpi}"));
        assert_eq!(parse(file.as_bytes()).unwrap().window.dpi, Some(dpi));
    }
    // Without it, the window is not scaled.
    let file = changed("dpi = 144\n", "");
    assert_eq!(parse(file.as_bytes()).unwrap().window.dpi, None);
    // Each key that is missing, where the window starts.
    for key in [
        "x = 104\n",
        "y = 64\n",
        "width = 1280\n",
        "height = 800\n",
        "maximized = false\n",
    ] {
        let name = &key[..key.find(' ').unwrap()];
        assert_eq!(
            problem(&changed(key, "")),
            format!("Line 3, column 1: [window] needs `{name}`")
        );
    }
    // A wrong value is not a missing one too: its problem comes first,
    // although the window starts before it.
    assert_eq!(
        problem(&changed("x = 104", "x = true")),
        "Line 4, column 5: `x` has to be an integer, not a boolean"
    );
}

#[test]
fn the_active_tab_is_one_of_the_tabs() {
    assert_eq!(
        problem(&changed("active = 2", "active = 0")),
        "Line 10, column 10: `active` has to be from 1 to 4, the number of tabs, not 0"
    );
    assert_eq!(
        problem(&changed("active = 2", "active = 5")),
        "Line 10, column 10: `active` has to be from 1 to 4, the number of tabs, not 5"
    );
    assert_eq!(
        problem(&changed("active = 2", "active = -1")),
        "Line 10, column 10: `active` has to be from 1 to 4, the number of tabs, not -1"
    );
    assert_eq!(
        problem(&changed("active = 2", "active = 'two'")),
        "Line 10, column 10: `active` has to be an integer, not a string"
    );
    assert_eq!(
        problem(&changed("active = 2\n", "")),
        "Line 3, column 1: `active` is missing: the window has 4 tabs"
    );
    assert_eq!(
        problem(&with("[[tab]]\nprofile = 'cmd'\n")),
        "Line 3, column 1: `active` is missing: the window has 1 tab"
    );
    assert_eq!(
        problem(&with("active = 1\n")),
        "Line 9, column 10: the window has no tabs: `active` cannot be there"
    );
}

#[test]
fn a_tab_runs_a_profile_or_a_command() {
    assert_eq!(
        problem(&with("active = 1\n\n[[tab]]\nname = 'build'\n")),
        "Line 11, column 1: a tab needs a `profile` or a `command`"
    );
    assert_eq!(
        problem(&with(
            "active = 1\n\n[[tab]]\nprofile = 'cmd'\ncommand = 'cmd'\n"
        )),
        "Line 11, column 1: a tab cannot have both a `profile` and a `command`"
    );
    assert_eq!(
        problem(&changed("command = \"vim notas.txt\"", "command = \"\"")),
        "Line 35, column 11: `command` cannot be empty"
    );
    assert_eq!(
        problem(&changed("profile = \"Ubuntu\"", "profile = 7")),
        "Line 28, column 11: `profile` has to be a string, not an integer"
    );
    assert_eq!(
        problem(&changed("name = \"build\"", "name = ''")),
        "Line 23, column 8: `name` cannot be empty"
    );
    assert_eq!(
        problem(&changed(
            "folder = 'C:\\Users\\ana\\src\\meiga'",
            "folder = ''"
        )),
        "Line 19, column 10: `folder` cannot be empty"
    );
    assert_eq!(
        problem("version = 1\ntab = 'cmd'\n"),
        "Line 2, column 7: `tab` has to be an array of tables ([[tab]]), not a string"
    );
    assert_eq!(
        problem("version = 1\ntab = ['cmd']\n"),
        "Line 2, column 8: a tab has to be a table, not a string"
    );
}

#[test]
fn only_a_folder_of_linux_has_a_distribution() {
    assert_eq!(
        problem(&changed(
            "folder = 'C:\\Users\\ana\\src\\meiga'",
            "folder = 'C:\\Users\\ana\\src\\meiga'\ndistribution = \"Ubuntu\""
        )),
        "Line 20, column 16: `distribution` needs a `folder` of Linux, which starts with /"
    );
    assert_eq!(
        problem(&changed("folder = \"/home/ana/web\"\n", "")),
        "Line 29, column 16: `distribution` needs a `folder` of Linux, which starts with /"
    );
    assert_eq!(
        problem(&changed("distribution = \"Ubuntu\"", "distribution = \"\"")),
        "Line 30, column 16: `distribution` cannot be empty"
    );
    // A wrong `folder` tells only its own problem, also after
    // `distribution`, which may be right for the folder that it meant.
    assert_eq!(
        problem(&changed(
            "folder = \"/home/ana/web\"\ndistribution = \"Ubuntu\"",
            "distribution = \"Ubuntu\"\nfolder = 7"
        )),
        "Line 30, column 10: `folder` has to be a string, not an integer"
    );
}

#[test]
fn only_a_folder_of_linux_has_a_home_folder_of_linux() {
    assert_eq!(
        problem(&changed(
            "folder = 'C:\\Users\\ana\\src\\meiga'",
            "folder = 'C:\\Users\\ana\\src\\meiga'\nhome = \"/home/ana\""
        )),
        "Line 20, column 8: `home` needs a `folder` of Linux, which starts with /"
    );
    // Without a folder.
    assert_eq!(
        problem(&changed(
            "folder = \"/home/ana/web\"\ndistribution = \"Ubuntu\"\n",
            ""
        )),
        "Line 29, column 8: `home` needs a `folder` of Linux, which starts with /"
    );
    assert_eq!(
        problem(&changed("home = \"/home/ana\"", "home = 'ana'")),
        "Line 31, column 8: `home` has to be a folder of Linux, which starts with /"
    );
    assert_eq!(
        problem(&changed("home = \"/home/ana\"", "home = ''")),
        "Line 31, column 8: `home` cannot be empty"
    );
    assert_eq!(
        problem(&changed("home = \"/home/ana\"", "home = 7")),
        "Line 31, column 8: `home` has to be a string, not an integer"
    );
    // A wrong `folder` tells only its own problem, also after `home`.
    assert_eq!(
        problem(&changed(
            "folder = \"/home/ana/web\"\ndistribution = \"Ubuntu\"\nhome = \"/home/ana\"",
            "home = \"/home/ana\"\nfolder = 7"
        )),
        "Line 30, column 10: `folder` has to be a string, not an integer"
    );
    // Without it, the tab does not know it.
    let file = changed("home = \"/home/ana\"\n", "");
    assert_eq!(parse(file.as_bytes()).unwrap().tabs[2].home, None);
}

#[test]
fn the_groups_are_checked() {
    assert_eq!(
        problem(&changed("color = \"blue\"", "color = \"grey\"")),
        "Line 14, column 9: `grey` is not a colour of a group: blue, purple, pink, red, orange, \
         yellow, green or cyan"
    );
    assert_eq!(
        problem(&changed("color = \"blue\"\n", "")),
        "Line 12, column 1: a group needs `color`"
    );
    assert_eq!(
        problem(&changed("collapsed = false\n", "")),
        "Line 12, column 1: a group needs `collapsed`"
    );
    assert_eq!(
        problem(&changed("name = \"web\"", "name = 1")),
        "Line 13, column 8: `name` has to be a string, not an integer"
    );
    assert_eq!(
        problem("version = 1\ngroup = [1]\n"),
        "Line 2, column 10: a group has to be a table, not an integer"
    );
    assert_eq!(
        problem("version = 1\n[group]\n"),
        "Line 2, column 1: `group` has to be an array of tables ([[group]]), not a table"
    );
}

#[test]
fn each_tab_of_a_group_is_in_one_of_the_groups() {
    assert_eq!(
        problem(&changed(
            "home = \"/home/ana\"\ngroup = 1",
            "home = \"/home/ana\"\ngroup = 2"
        )),
        "Line 32, column 9: `group` has to be from 1 to 1, the number of groups, not 2"
    );
    assert_eq!(
        problem(&changed(
            "name = \"build\"\nfolder = 'C:\\Users\\ana\\src\\web'\ngroup = 1",
            "name = \"build\"\nfolder = 'C:\\Users\\ana\\src\\web'\ngroup = 0"
        )),
        "Line 25, column 9: `group` has to be from 1 to 1, the number of groups, not 0"
    );
    assert_eq!(
        problem(&with("active = 1\n\n[[tab]]\nprofile = 'cmd'\ngroup = 1\n")),
        "Line 13, column 9: the file has no groups: `group` cannot be there"
    );
    assert_eq!(
        problem(&changed(
            "group = 1\n\n[[tab]]\nprofile = \"Ubuntu\"",
            "group = 'web'\n\n[[tab]]\nprofile = \"Ubuntu\""
        )),
        "Line 25, column 9: `group` has to be an integer, not a string"
    );
}

#[test]
fn the_tabs_of_a_group_go_together() {
    let group =
        |name: &str| format!("\n[[group]]\nname = '{name}'\ncolor = 'blue'\ncollapsed = false\n");
    let tab = |group: Option<usize>| match group {
        Some(group) => format!("\n[[tab]]\nprofile = 'cmd'\ngroup = {group}\n"),
        None => "\n[[tab]]\nprofile = 'cmd'\n".to_owned(),
    };
    let file = |groups: &[&str], tabs: &[Option<usize>]| {
        let groups: String = groups.iter().map(|name| group(name)).collect();
        let tabs: String = tabs.iter().map(|&number| tab(number)).collect();
        with(&format!("active = 1\n{groups}{tabs}"))
    };
    // Right: two groups side by side, and tabs out of them around.
    let right = file(&["a", "b"], &[None, Some(1), Some(1), Some(2), None, None]);
    let session = parse(right.as_bytes()).unwrap();
    assert_eq!(
        session.tabs.iter().map(|tab| tab.group).collect::<Vec<_>>(),
        [None, Some(0), Some(0), Some(1), None, None]
    );
    // A tab out of the group between two of its tabs, where the third one
    // starts.
    assert_eq!(
        problem(&file(&["a"], &[Some(1), None, Some(1)])),
        "Line 23, column 1: the tabs of the group 1 have to go together"
    );
    // Another group between them.
    assert_eq!(
        problem(&file(&["a", "b"], &[Some(1), Some(2), Some(1)])),
        "Line 29, column 1: the tabs of the group 1 have to go together"
    );
    // The groups go in the order of their first tabs.
    assert_eq!(
        problem(&file(&["a", "b"], &[Some(2), Some(1)])),
        "Line 21, column 1: the group 2 cannot start before the group 1: the groups go in \
         the order of their tabs"
    );
    // Each group has tabs.
    assert_eq!(
        problem(&file(&["a", "b"], &[Some(1), None])),
        "Line 16, column 1: a group has to have tabs"
    );
    assert_eq!(
        problem(&with("\n[[group]]\ncolor = 'red'\ncollapsed = false\n")),
        "Line 10, column 1: a group has to have tabs"
    );
    // But a wrong number of a group says only its own problem, although the
    // group that it meant has no tabs then.
    assert_eq!(
        problem(&file(&["a", "b"], &[Some(1), Some(3)])),
        "Line 27, column 9: `group` has to be from 1 to 2, the number of groups, not 3"
    );
}

#[test]
fn the_first_problem_of_the_file_is_the_one_told() {
    // Both wrong: the one of the window comes first in the file.
    let text = changed("width = 1280", "width = 0").replace("color = \"blue\"", "color = \"grey\"");
    assert_eq!(
        problem(&text),
        "Line 6, column 9: `width` has to be from 1 to 4294967295, not 0"
    );
    // The checks across the tables tell their problems also when a tab is
    // wrong: the active tab comes first in the file.
    let wrong = "command = 7";
    let text = changed("active = 2", "active = 9").replace("command = \"vim notas.txt\"", wrong);
    assert_eq!(
        problem(&text),
        "Line 10, column 10: `active` has to be from 1 to 4, the number of tabs, not 9"
    );
    // Also when the window is wrong after it, or the file has no version,
    // whose problem has no line.
    assert_eq!(
        problem(
            "version = 1\n\n[window]\nactive = 9\nx = 'a'\ny = 0\nwidth = 640\nheight = 480\n\
             maximized = false\n\n[[tab]]\nprofile = 'cmd'\n"
        ),
        "Line 4, column 10: `active` has to be from 1 to 1, the number of tabs, not 9"
    );
    assert_eq!(
        problem(&changed("version = 2\n", "").replace("active = 2", "active = 9")),
        "Line 9, column 10: `active` has to be from 1 to 4, the number of tabs, not 9"
    );
    // The number of the group of a tab, before a wrong tab.
    let text = changed(
        "home = \"/home/ana\"\ngroup = 1",
        "home = \"/home/ana\"\ngroup = 2",
    )
    .replace("command = \"vim notas.txt\"", wrong);
    assert_eq!(
        problem(&text),
        "Line 32, column 9: `group` has to be from 1 to 1, the number of groups, not 2"
    );
    // A group without tabs, before a wrong tab.
    let text = changed(
        "folder = 'C:\\Users\\ana\\src\\web'\ngroup = 1",
        "folder = 'C:\\Users\\ana\\src\\web'",
    )
    .replace("home = \"/home/ana\"\ngroup = 1", "home = \"/home/ana\"")
    .replace("command = \"vim notas.txt\"", wrong);
    assert_eq!(
        problem(&text),
        "Line 12, column 1: a group has to have tabs"
    );
}

#[test]
fn a_tab_whose_group_is_not_known_tells_only_its_own_problem() {
    // The only tab of the group says its group with a string: then the group
    // seems to have no tabs, but only the problem of the tab is told.
    assert_eq!(
        problem(&with(
            "active = 1\n\n[[group]]\ncolor = 'red'\ncollapsed = false\n\n[[tab]]\n\
             profile = 'cmd'\ngroup = '1'\n"
        )),
        "Line 17, column 9: `group` has to be an integer, not a string"
    );
    // A tab that is not a table, whose group is not known either.
    assert_eq!(
        problem(
            "version = 1\ngroup = [{ color = 'red', collapsed = false }]\ntab = ['cmd']\n\n\
             [window]\nx = 0\ny = 0\nwidth = 640\nheight = 480\nmaximized = false\nactive = 1\n"
        ),
        "Line 3, column 8: a tab has to be a table, not a string"
    );
}

#[test]
fn the_clock_saves_2_s_after_the_first_change() {
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    let mut clock = Clock::default();
    assert_eq!(clock.due(), None);
    assert!(!clock.take(at(5_000)));
    clock.changed(at(100));
    assert_eq!(clock.due(), Some(at(2_100)));
    // The changes that come meanwhile do not move it.
    clock.changed(at(1_900));
    clock.changed(at(2_099));
    assert_eq!(clock.due(), Some(at(2_100)));
    assert!(!clock.take(at(2_099)));
    assert_eq!(clock.due(), Some(at(2_100)));
    assert!(clock.take(at(2_100)));
    // Then it waits for the next change.
    assert_eq!(clock.due(), None);
    assert!(!clock.take(at(9_000)));
    clock.changed(at(2_100));
    assert_eq!(clock.due(), Some(at(4_100)));
    assert!(clock.take(at(9_000)));
    assert_eq!(clock.due(), None);
}

/// A text of any characters, and of the ones that need quotes or escapes
/// most often.
fn text() -> impl Strategy<Value = String> {
    let special = prop::sample::select(vec![
        '"',
        '\'',
        '\\',
        '/',
        ':',
        ' ',
        'a',
        'Z',
        '0',
        '\t',
        '\n',
        '\r',
        '\u{0}',
        '\u{8}',
        '\u{c}',
        '\u{1b}',
        '\u{1f}',
        '\u{7f}',
        '\u{85}',
        '\u{9f}',
        '\u{a0}',
        'á',
        'Ñ',
        '😀',
        '\u{2028}',
        '\u{feff}',
        '\u{10ffff}',
    ]);
    prop_oneof![
        any::<String>(),
        prop::collection::vec(special, 0..16).prop_map(|chars| chars.into_iter().collect()),
    ]
}

fn nonempty() -> impl Strategy<Value = String> {
    text().prop_filter("not empty", |text| !text.is_empty())
}

fn folder() -> impl Strategy<Value = Option<Folder>> {
    prop_oneof![
        Just(None),
        nonempty()
            .prop_filter("not of Linux", |path| !path.starts_with('/'))
            .prop_map(|path| Some(Folder::Windows(path))),
        (text(), proptest::option::of(nonempty())).prop_map(|(path, distribution)| {
            Some(Folder::Linux {
                path: format!("/{path}"),
                distribution,
            })
        }),
    ]
}

fn any_tab() -> impl Strategy<Value = Tab> {
    (
        prop_oneof![
            nonempty().prop_map(Program::Profile),
            nonempty().prop_map(Program::Command),
        ],
        proptest::option::of(nonempty()),
        folder(),
        proptest::option::of(text()),
    )
        .prop_map(|(program, name, folder, home)| {
            // Only a folder of Linux has a home folder of Linux.
            let home = match folder {
                Some(Folder::Linux { .. }) => home.map(|home| format!("/{home}")),
                _ => None,
            };
            Tab {
                program,
                name,
                folder,
                home,
                group: None,
            }
        })
}

fn any_group() -> impl Strategy<Value = Group> {
    (
        text(),
        prop::sample::select(GroupColor::ALL.to_vec()),
        any::<bool>(),
    )
        .prop_map(|(name, color, collapsed)| Group {
            name,
            color,
            collapsed,
        })
}

/// The tabs of the bar: some alone, and some in groups, which go in the
/// order of their tabs.
fn session() -> impl Strategy<Value = Session> {
    let part = prop_oneof![
        any_tab().prop_map(|tab| (None, vec![tab])),
        (any_group(), prop::collection::vec(any_tab(), 1..4))
            .prop_map(|(group, tabs)| (Some(group), tabs)),
    ];
    (
        (
            any::<i32>(),
            any::<i32>(),
            1..=u32::MAX,
            1..=u32::MAX,
            proptest::option::of(DPIS),
            any::<bool>(),
        ),
        prop::collection::vec(part, 0..8),
        any::<prop::sample::Index>(),
    )
        .prop_map(|((x, y, width, height, dpi, maximized), parts, active)| {
            let mut groups = Vec::new();
            let mut tabs = Vec::new();
            for (group, part) in parts {
                let index = group.map(|group| {
                    groups.push(group);
                    groups.len() - 1
                });
                tabs.extend(part.into_iter().map(|tab| Tab {
                    group: index,
                    ..tab
                }));
            }
            let active = (!tabs.is_empty()).then(|| active.index(tabs.len()));
            Session {
                window: Placement {
                    x,
                    y,
                    width,
                    height,
                    dpi,
                    maximized,
                },
                groups,
                tabs,
                active,
            }
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn any_session_comes_back_as_it_was_written(session in session()) {
        let text = session.to_toml();
        prop_assert_eq!(parse(text.as_bytes()), Ok(session), "{}", text);
    }
}
