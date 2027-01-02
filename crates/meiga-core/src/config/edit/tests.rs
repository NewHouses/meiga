use proptest::prelude::*;

use super::*;
use crate::config::{self, Appearance, Config, EXAMPLE, MaxFps};
use crate::shortcut::{Action, Entry};

const SIZE: Place = Place::In("appearance", "size");
const FONT: Place = Place::In("appearance", "font");
const FPS: Place = Place::Root("max_fps");

fn chord(text: &str) -> Place {
    Place::Shortcut(Chord::parse(text).unwrap())
}

fn set(place: Place, value: &str) -> Edit {
    Edit {
        place,
        effect: Effect::Set(value.to_owned()),
    }
}

fn without(place: Place) -> Edit {
    Edit {
        place,
        effect: Effect::Remove,
    }
}

const FAVORITES: Place = Place::In("explorer", "favorites");

fn add(item: &str) -> Edit {
    Edit {
        place: FAVORITES,
        effect: Effect::Add(item.to_owned()),
    }
}

fn take(item: &str) -> Edit {
    Edit {
        place: FAVORITES,
        effect: Effect::Take(item.to_owned()),
    }
}

fn edited(text: &str, edits: &[Edit]) -> String {
    String::from_utf8(apply(text.as_bytes(), edits).unwrap()).unwrap()
}

fn refused(text: &str, edit: Edit) -> String {
    apply(text.as_bytes(), &[edit]).unwrap_err().to_string()
}

#[test]
fn a_new_value_goes_where_the_old_one_is_and_nothing_else_changes() {
    assert_eq!(
        edited(
            "# Mine.\n\n[appearance]\n  size=12   # small, but enough\n\ttheme = 'noite'\n",
            &[set(SIZE, "14")]
        ),
        "# Mine.\n\n[appearance]\n  size=14   # small, but enough\n\ttheme = 'noite'\n"
    );
    // The line endings of Windows, the byte order mark and a last line
    // without its ending stay too.
    assert_eq!(
        edited(
            "\u{feff}max_fps = 30 # few\r\nsession = true",
            &[set(FPS, "60")]
        ),
        "\u{feff}max_fps = 60 # few\r\nsession = true"
    );
    // A value that takes several lines goes away whole, and so does one
    // that is wrong.
    assert_eq!(
        edited(
            "bell = [ # both\n  \"audible\",\n  \"taskbar\",\n] # ring\nmax_fps = \"many\"\n",
            &[set(Place::Root("bell"), "\"none\""), set(FPS, "30")]
        ),
        "bell = \"none\" # ring\nmax_fps = 30\n"
    );
}

#[test]
fn a_new_key_goes_below_its_commented_line() {
    let text = "#max_fps = \"auto\"\nsession = false\n\n[appearance]\n#theme = \"fraga\"\n  # size = 12\nfont = \"Consolas\"\n\n[shortcuts]\n";
    assert_eq!(
        edited(text, &[set(SIZE, "14")]),
        "#max_fps = \"auto\"\nsession = false\n\n[appearance]\n#theme = \"fraga\"\n  # size = 12\n  size = 14\nfont = \"Consolas\"\n\n[shortcuts]\n"
    );
    assert_eq!(
        edited(text, &[set(FPS, "30")]),
        "#max_fps = \"auto\"\nmax_fps = 30\nsession = false\n\n[appearance]\n#theme = \"fraga\"\n  # size = 12\nfont = \"Consolas\"\n\n[shortcuts]\n"
    );
    // The last one, if there are several. Only the ones of its table, and of
    // that very key, count.
    assert_eq!(
        edited(
            "#size = 1\n[appearance]\n#size = 2\n# size=3\n#sizes = 4\n# size of 5\n[explorer]\n#size = 6\n",
            &[set(SIZE, "14")]
        ),
        "#size = 1\n[appearance]\n#size = 2\n# size=3\nsize = 14\n#sizes = 4\n# size of 5\n[explorer]\n#size = 6\n"
    );
}

#[test]
fn a_new_key_without_a_commented_line_goes_below_the_last_one_of_its_table() {
    assert_eq!(
        edited(
            "[appearance]\n  theme = \"noite\"\n  gradient = [\n    1,\n  ] # wrong\n\n# The keys.\n[shortcuts]\n\"ctrl+t\" = \"new_tab\"\n",
            &[set(SIZE, "14")]
        ),
        "[appearance]\n  theme = \"noite\"\n  gradient = [\n    1,\n  ] # wrong\n  size = 14\n\n# The keys.\n[shortcuts]\n\"ctrl+t\" = \"new_tab\"\n"
    );
    assert_eq!(
        edited(
            "session = false\r\n\r\n[[profiles]]\r\nname = \"a\"\r\n",
            &[set(FPS, "30")]
        ),
        "session = false\r\nmax_fps = 30\r\n\r\n[[profiles]]\r\nname = \"a\"\r\n"
    );
    // Also after the ones of a table that has dotted keys, and no header.
    assert_eq!(
        edited(
            "session = false\nappearance.theme = \"noite\"\nappearance.gamma = 1.8 # soft\n",
            &[set(FPS, "30")]
        ),
        "session = false\nappearance.theme = \"noite\"\nappearance.gamma = 1.8 # soft\nmax_fps = 30\n"
    );
    // The last line gets the ending that it does not have.
    assert_eq!(
        edited("[appearance]\ntheme = \"noite\"", &[set(SIZE, "14")]),
        "[appearance]\ntheme = \"noite\"\nsize = 14\n"
    );
    // Without a key yet, below the header, and the comments that go with it.
    assert_eq!(
        edited(
            "[appearance] # the look\n\n[shortcuts]\n# A chord and its action, as\n#   \"ctrl+t\" = \"new_tab\"\n\n[explorer]\n",
            &[set(SIZE, "14"), set(chord("ctrl+n"), "\"new_tab\"")]
        ),
        "[appearance] # the look\nsize = 14\n\n[shortcuts]\n# A chord and its action, as\n#   \"ctrl+t\" = \"new_tab\"\n\"ctrl+n\" = \"new_tab\"\n\n[explorer]\n"
    );
    assert_eq!(
        edited("[appearance]", &[set(SIZE, "14")]),
        "[appearance]\nsize = 14\n"
    );
}

#[test]
fn a_table_that_the_file_does_not_have_goes_at_its_end() {
    assert_eq!(edited("", &[set(SIZE, "14")]), "[appearance]\nsize = 14\n");
    let with_it = "session = false\n\n[appearance]\nsize = 14\n";
    for text in [
        "session = false",
        "session = false\n",
        "session = false\n\n",
    ] {
        assert_eq!(edited(text, &[set(SIZE, "14")]), with_it, "{text:?}");
    }
    assert_eq!(
        edited("session = false\r\n\r\n", &[set(SIZE, "14")]),
        "session = false\r\n\r\n[appearance]\r\nsize = 14\r\n"
    );
    // The second key goes with the first one.
    assert_eq!(
        edited(
            "[[profiles]]\nname = \"a\"\n",
            &[
                set(chord("ctrl+t"), "\"new_tab\""),
                set(chord("ctrl+6"), "\"none\"")
            ]
        ),
        "[[profiles]]\nname = \"a\"\n\n[shortcuts]\n\"ctrl+t\" = \"new_tab\"\n\"ctrl+6\" = \"none\"\n"
    );
}

#[test]
fn the_first_key_that_is_in_no_table_goes_at_the_start() {
    let fps = |text: &str| edited(text, &[set(FPS, "30")]);
    assert_eq!(fps(""), "max_fps = 30\n");
    assert_eq!(fps("[shortcuts]\n"), "max_fps = 30\n\n[shortcuts]\n");
    assert_eq!(
        fps("\r\n[shortcuts]\r\n"),
        "max_fps = 30\r\n\r\n[shortcuts]\r\n"
    );
    // Below the comment of the whole file, and above the one of its first
    // table.
    assert_eq!(
        fps("# Mine.\n# All of it.\n\n[shortcuts]\n"),
        "# Mine.\n# All of it.\n\nmax_fps = 30\n\n[shortcuts]\n"
    );
    assert_eq!(
        fps("# Mine.\n\n\n[shortcuts]\n"),
        "# Mine.\n\nmax_fps = 30\n\n[shortcuts]\n"
    );
    assert_eq!(
        fps("# The keys.\n[shortcuts]\n"),
        "max_fps = 30\n\n# The keys.\n[shortcuts]\n"
    );
    // A file that is only a comment.
    assert_eq!(fps("# Mine."), "# Mine.\nmax_fps = 30\n");
    assert_eq!(fps("# Mine.\n"), "# Mine.\nmax_fps = 30\n");
    assert_eq!(fps("# Mine.\n\n"), "# Mine.\n\nmax_fps = 30\n");
}

#[test]
fn an_inline_table_and_dotted_keys_keep_their_form() {
    let size = |text: &str| edited(text, &[set(SIZE, "14")]);
    assert_eq!(
        size("appearance = { size = 12, theme = \"noite\" } # look\n"),
        "appearance = { size = 14, theme = \"noite\" } # look\n"
    );
    assert_eq!(
        size("appearance = { theme = \"noite\" }\n"),
        "appearance = { theme = \"noite\", size = 14 }\n"
    );
    assert_eq!(size("appearance = {}\n"), "appearance = { size = 14 }\n");
    assert_eq!(
        size("appearance.size = 12\nsession = true\n"),
        "appearance.size = 14\nsession = true\n"
    );
    // After the last key of the table, wherever its keys are.
    assert_eq!(
        size(
            "appearance.theme = \"noite\"\nsession = true\nappearance.gamma = 1.8 # soft\nmax_fps = 30\n[shortcuts]\n"
        ),
        "appearance.theme = \"noite\"\nsession = true\nappearance.gamma = 1.8 # soft\nappearance.size = 14\nmax_fps = 30\n[shortcuts]\n"
    );
    // A table that only another one names gets its own header.
    assert_eq!(
        size("[appearance.more]\nsize = 1\n"),
        "[appearance.more]\nsize = 1\n\n[appearance]\nsize = 14\n"
    );
    // And the header may come after the one of a table that is in it.
    assert_eq!(
        size("[appearance.more]\nsize = 1\n[appearance]\ntheme = \"noite\"\n[explorer]\n"),
        "[appearance.more]\nsize = 1\n[appearance]\ntheme = \"noite\"\nsize = 14\n[explorer]\n"
    );
}

#[test]
fn a_key_goes_away_with_its_line_but_not_with_its_comment() {
    let gone = |text: &str| edited(text, &[without(FONT)]);
    assert_eq!(
        gone("[appearance]\n#font = \"Fira Code\"\nfont = \"Consolas\"\r\nsize = 12\n"),
        "[appearance]\n#font = \"Fira Code\"\nsize = 12\n"
    );
    assert_eq!(gone("[appearance]\nfont = \"Consolas\""), "[appearance]\n");
    assert_eq!(
        gone("[appearance]\n  font = \"\"\"\nConsolas\"\"\"  # the old one\nsize = 12\n"),
        "[appearance]\n# the old one\nsize = 12\n"
    );
    assert_eq!(
        gone("appearance.font = \"Consolas\"\nsession = true\n"),
        "session = true\n"
    );
    // From an inline table, with the comma that goes with it.
    assert_eq!(
        gone("appearance = { font = \"Consolas\", size = 12 }\n"),
        "appearance = { size = 12 }\n"
    );
    assert_eq!(
        gone("appearance = { font = \"Consolas\" ,  size = 12 }\n"),
        "appearance = { size = 12 }\n"
    );
    assert_eq!(
        gone("appearance = { size = 12, font = \"Consolas\" }\n"),
        "appearance = { size = 12 }\n"
    );
    assert_eq!(
        gone("appearance = {font = \"Consolas\"}\n"),
        "appearance = {}\n"
    );
    // A key that is not there changes nothing, nor does a table.
    for text in ["", "[appearance]\nsize = 12", "session = true\n"] {
        assert_eq!(gone(text), text);
    }
}

#[test]
fn a_new_item_goes_at_the_end_of_its_array_as_the_others_are_written() {
    let with = |text: &str| edited(text, &[add(r"D:\new")]);
    // After the last one, in an array of one line.
    assert_eq!(
        with("[explorer]\nfavorites = ['C:\\a', \"b\"] # mine\nignore = []\n"),
        "[explorer]\nfavorites = ['C:\\a', \"b\", 'D:\\new'] # mine\nignore = []\n"
    );
    assert_eq!(
        with("[explorer]\nfavorites = [ 'a', ]\n"),
        "[explorer]\nfavorites = [ 'a', 'D:\\new', ]\n"
    );
    // In a line of its own, as the last one, with its indentation, and with a
    // comma after it only if that one has it.
    assert_eq!(
        with(
            "[explorer]\r\nfavorites = [\r\n    'a', # one\r\n\t'b', # two\r\n    # none\r\n]\r\n"
        ),
        "[explorer]\r\nfavorites = [\r\n    'a', # one\r\n\t'b', # two\r\n\t'D:\\new',\r\n    # none\r\n]\r\n"
    );
    assert_eq!(
        with("[explorer]\nfavorites = [\n  'a',\n  'b' # two\n]\n"),
        "[explorer]\nfavorites = [\n  'a',\n  'b', # two\n  'D:\\new'\n]\n"
    );
    // The line of the bracket is not its own, nor the one of another item.
    assert_eq!(
        with("[explorer]\nfavorites = ['a',\n             'b']\n"),
        "[explorer]\nfavorites = ['a',\n             'b', 'D:\\new']\n"
    );
    assert_eq!(
        with("[explorer]\nfavorites = ['a'\n]\n"),
        "[explorer]\nfavorites = ['a', 'D:\\new'\n]\n"
    );
    assert_eq!(
        with("[explorer]\nfavorites = [\n  'a', 'b',\n]\n"),
        "[explorer]\nfavorites = [\n  'a', 'b', 'D:\\new',\n]\n"
    );
    // The comma of the last one, in the line below it, goes after the new one.
    assert_eq!(
        with("[explorer]\nfavorites = [\n  'a'\n  ,\n]\n"),
        "[explorer]\nfavorites = [\n  'a',\n  'D:\\new'\n  ,\n]\n"
    );
    // The first one, right after the bracket.
    assert_eq!(
        with("[explorer]\nfavorites = []\n"),
        "[explorer]\nfavorites = ['D:\\new']\n"
    );
    assert_eq!(
        with("[explorer]\nfavorites = [\n  # none yet\n]\n"),
        "[explorer]\nfavorites = ['D:\\new'\n  # none yet\n]\n"
    );
    // Without the key, in its place, and without the table, at the end.
    assert_eq!(
        with("[explorer]\n#   favorites = ['C:\\src']\n#ignore = []\n"),
        "[explorer]\n#   favorites = ['C:\\src']\nfavorites = ['D:\\new']\n#ignore = []\n"
    );
    assert_eq!(
        with("explorer = { ignore = [] }\n"),
        "explorer = { ignore = [], favorites = ['D:\\new'] }\n"
    );
    assert_eq!(with(""), "[explorer]\nfavorites = ['D:\\new']\n");
    // An array that has it already, however it writes it, stays as it is.
    let has = "[explorer]\nfavorites = [\n  \"D:\\\\new\", 'a'\n]\n";
    assert_eq!(with(has), has);
    // What is not an array has no place for it.
    assert_eq!(
        refused("[explorer]\nfavorites = 'a'\n", add("b")),
        "Line 2, column 1: meiga cannot change `favorites` here: change it in the file"
    );
    assert_eq!(
        refused("explorer = 3\n", add("b")),
        "Line 1, column 12: meiga cannot change `favorites` here: change it in the file"
    );
}

#[test]
fn an_item_goes_away_with_its_comma_and_its_line_but_not_with_its_comment() {
    let gone = |text: &str| edited(text, &[take("b")]);
    for (text, without) in [
        ("['a', 'b', 'c']", "['a', 'c']"),
        ("['b' , 'c']", "['c']"),
        ("['a', 'b']", "['a']"),
        ("['a', 'b', ]", "['a', ]"),
        ("['b']", "[]"),
        ("[ 'b', ]", "[ ]"),
        // In a line of its own, all of it, or up to the comment.
        ("[\n  'a',\n  'b',\n  'c',\n]", "[\n  'a',\n  'c',\n]"),
        ("[\r\n  'a',\r\n  'b'\r\n]", "[\r\n  'a',\r\n]"),
        (
            "[\n  'a', # one\n  'b', # two\n  'c', # three\n]",
            "[\n  'a', # one\n  # two\n  'c', # three\n]",
        ),
        ("[\n  'b' # two\n]", "[\n  # two\n]"),
        ("[\n  'a',\n  'b' # two\n]", "[\n  'a',\n  # two\n]"),
        // With another one, or a bracket, in its line, only it.
        ("[\n  'a', 'b',\n  'c',\n]", "[\n  'a', 'c',\n]"),
        ("[\n  'b', 'c',\n]", "[\n  'c',\n]"),
        ("['a',\n 'b']", "['a']"),
        ("['b',\n 'c']", "['c']"),
        // With its comma in the line below it, or in a comment, which has one
        // that is not its.
        ("[\n  'b'\n  ,\n]", "[\n  ]"),
        ("[\n    'b'\n  , 'c'\n]", "[\n    'c'\n]"),
        ("[\n  'a',\n  # 'c',\n  'b']", "[\n  'a',\n  # 'c',\n  ]"),
        // As many times as it is there, however it is written.
        ("['b', \"b\", 'a', '''b''']", "['a']"),
        // The others stay as they are, whatever they are.
        ("[ 3, 'b', ['b'] ]", "[ 3, ['b'] ]"),
        ("['a', 'B']", "['a', 'B']"),
        ("[]", "[]"),
    ] {
        let file =
            |array: &str| format!("[explorer]\nfavorites = {array} # mine\nignore = ['b']\n");
        assert_eq!(gone(&file(text)), file(without), "{text}");
        // And in an inline table.
        let file = |array: &str| format!("explorer = {{ favorites = {array}, ignore = ['b'] }}\n");
        assert_eq!(gone(&file(text)), file(without), "{text}");
    }
    // Without the key, or the table, there is nothing to take.
    for text in ["", "session = true\n", "[explorer]\nignore = ['b']\n"] {
        assert_eq!(gone(text), text);
    }
    assert_eq!(
        refused("[explorer]\nfavorites = 'b'\n", take("b")),
        "Line 2, column 1: meiga cannot change `favorites` here: change it in the file"
    );
}

#[test]
fn a_chord_is_found_however_the_file_writes_it() {
    let text = "[shortcuts]\n\"Shift + Ctrl + T\" = \"new_tab\" # mine\nf5 = \"copy\"\n\"ctrl+shift+t\" = \"paste\"\n";
    // The first one counts, and it is the one that changes.
    assert_eq!(
        edited(text, &[set(chord("ctrl+shift+t"), "\"close_tab\"")]),
        "[shortcuts]\n\"Shift + Ctrl + T\" = \"close_tab\" # mine\nf5 = \"copy\"\n\"ctrl+shift+t\" = \"paste\"\n"
    );
    // Without it the second one would count: all of them go.
    assert_eq!(
        edited(text, &[without(chord("ctrl+shift+t"))]),
        "[shortcuts]\n# mine\nf5 = \"copy\"\n"
    );
    assert_eq!(
        edited(
            text,
            &[without(chord("f5")), set(chord("alt+numpad_7"), "\"none\"")]
        ),
        "[shortcuts]\n\"Shift + Ctrl + T\" = \"new_tab\" # mine\n\"ctrl+shift+t\" = \"paste\"\n\"alt+numpad7\" = \"none\"\n"
    );
    assert_eq!(
        edited(
            "shortcuts = { \"ctrl+t\" = \"new_tab\", \"CTRL+T\" = \"copy\" }\n",
            &[without(chord("ctrl+t"))]
        ),
        "shortcuts = { }\n"
    );
}

#[test]
fn a_commented_line_inside_a_string_takes_no_key() {
    let text = "[appearance]\nfont = \"\"\"\n#size = 12\n\"\"\"\ntheme = \"noite\"\n";
    assert_eq!(
        edited(text, &[set(SIZE, "14")]),
        "[appearance]\nfont = \"\"\"\n#size = 12\n\"\"\"\ntheme = \"noite\"\nsize = 14\n"
    );
}

#[test]
fn a_file_with_no_place_for_the_key_stays_as_it_is() {
    assert_eq!(
        refused("session = true\nappearance = 3\n", set(SIZE, "14")),
        "Line 2, column 14: meiga cannot change `size` here: change it in the file"
    );
    assert_eq!(
        refused("[[shortcuts]]\n", set(chord("ctrl+t"), "\"none\"")),
        "Line 1, column 1: meiga cannot change the shortcut Ctrl+T here: change it in the file"
    );
    // A table where a value has to be.
    assert_eq!(
        refused("\n[max_fps]\nmost = 30\n", set(FPS, "60")),
        "Line 2, column 2: meiga cannot change `max_fps` here: change it in the file"
    );
    // A value that is not TOML, and a key that the file cannot write.
    assert_eq!(
        refused("", set(FPS, "thirty")),
        "meiga cannot change `max_fps` here: change it in the file"
    );
    assert_eq!(
        refused("", set(Place::Shortcut(Chord::new(0, 0xe2)), "\"none\"")),
        "meiga cannot change the shortcut 0xe2 here: change it in the file"
    );
    // One change that is not done leaves out the others too: there is no
    // file with half of them.
    assert!(apply(b"appearance = 3\n", &[set(FPS, "60"), set(SIZE, "14")]).is_err());
}

#[test]
fn a_file_that_is_not_toml_is_not_changed() {
    assert_eq!(
        refused("[appearance]\nsize = \n", set(SIZE, "14")),
        config::parse(b"[appearance]\nsize = \n")
            .unwrap_err()
            .to_string()
    );
    let error = |bytes: &[u8]| apply(bytes, &[set(SIZE, "14")]).unwrap_err().to_string();
    assert_eq!(
        error(b"# \xff\n"),
        "Line 1, column 3: the file is not UTF-8 text"
    );
    let mut long = b"#".repeat(MAX_SIZE + 1);
    assert_eq!(error(&long), "the file has more than 1 MiB");
    // Nor one that would be too long after the change; as long as a file can
    // be, it is.
    long.pop();
    assert_eq!(error(&long), "the file would have more than 1 MiB");
    let added = edited("#", &[set(SIZE, "14")]).len() - 1;
    long.truncate(MAX_SIZE - added);
    let changed = apply(&long, &[set(SIZE, "14")]).unwrap();
    assert_eq!(changed.len(), MAX_SIZE);
    assert!(config::parse(&changed).is_ok());
    long.push(b'#');
    assert_eq!(error(&long), "the file would have more than 1 MiB");
}

#[test]
fn the_example_takes_every_setting_below_its_comment() {
    let mut text = EXAMPLE.to_owned();
    let places = [
        (Place::Root("shell_integration"), "false"),
        (Place::Root("session"), "false"),
        (FPS, "30"),
        (Place::Root("close_on_exit"), "\"never\""),
        (Place::Root("bell"), "\"all\""),
        (Place::Root("history_size"), "500"),
        (Place::Root("default_profile"), "\"Build\""),
        (Place::In("appearance", "theme"), "\"noite\""),
        (Place::In("appearance", "gradient"), "true"),
        (Place::In("appearance", "gamma"), "1.8"),
        (Place::In("appearance", "contrast"), "0.7"),
        (FONT, "\"Consolas\""),
        (SIZE, "14"),
        (Place::In("appearance", "builtin_glyphs"), "false"),
    ];
    for (place, value) in places {
        text = edited(&text, &[set(place, value)]);
        let (Place::Root(key) | Place::In(_, key)) = place else {
            unreachable!()
        };
        let lines: Vec<&str> = text.lines().collect();
        let line = format!("{key} = {value}");
        let at = lines.iter().position(|&other| other == line).unwrap();
        let above = lines[at - 1].trim_start_matches(['#', ' ']);
        assert!(above.starts_with(&format!("{key} = ")), "{key}: {above}");
    }
    let (config, problems) = config::parse(text.as_bytes()).unwrap();
    assert_eq!(problems, []);
    assert_eq!(config.max_fps, MaxFps::Thirty);
    assert_eq!(config.appearance.size, 14);
    // Without the new lines, the example again.
    let new = text.lines().filter(|line| !EXAMPLE.contains(line)).count();
    assert_eq!(new, places.len());
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| {
            let is_new = |(place, value): &(Place, &str)| match place {
                Place::Root(key) | Place::In(_, key) => *line == format!("{key} = {value}"),
                Place::Shortcut(_) => false,
            };
            !places.iter().any(is_new)
        })
        .collect();
    assert_eq!(kept, EXAMPLE.lines().collect::<Vec<_>>());
    // Its first shortcut goes below its examples.
    let text = edited(EXAMPLE, &[set(chord("ctrl+shift+w"), "\"none\"")]);
    assert!(
        text.contains(
            "#   \"ctrl+shift+w\" = \"none\"\n\"ctrl+shift+w\" = \"none\"\n\n[explorer]\n"
        )
    );
}

#[test]
fn what_the_page_writes_is_what_meiga_reads() {
    let text = edited(
        EXAMPLE,
        &[
            set(SIZE, "14"),
            set(FONT, &Quoted(r#"The "one" \ 1"#).to_string()),
            set(chord("ctrl+shift+w"), "\"none\""),
            set(chord("ctrl+f4"), "\"close_tab\""),
        ],
    );
    let (config, problems) = config::parse(text.as_bytes()).unwrap();
    assert_eq!(problems, []);
    assert_eq!(config.appearance.size, 14);
    assert_eq!(config.appearance.font.unwrap().value, r#"The "one" \ 1"#);
    let entry = |chord: &str, action| Entry {
        chord: Chord::parse(chord).unwrap(),
        action,
    };
    assert_eq!(
        config.shortcuts,
        [
            entry("ctrl+shift+w", None),
            entry("ctrl+f4", Some(Action::CloseTab))
        ]
    );
}

/// What meiga looks at before it writes a change: the key has its new value,
/// or is not there, and the other ones, of its table and of no table, say the
/// same as before, whatever their values are.
#[test]
fn a_change_is_right_if_its_key_says_it_and_the_other_ones_say_the_same() {
    let holds = |edit: &Edit, old: &str, new: &str| {
        let root = table_of(old).unwrap();
        edit.holds(old, root.get_ref(), new)
    };
    let file = |session: &str, theme: &str, size: &str| {
        format!("session = {session}\n[appearance]\ntheme = {theme}\n{size}\n")
    };
    let old = file("true", "1", "size = 12");
    let edit = set(SIZE, "14");
    assert!(holds(&edit, &old, &file("true", "1", "size = 14")));
    for wrong in ["size = 12", "size = \"14\"", "size = 1.4", "", "size = "] {
        assert!(!holds(&edit, &old, &file("true", "1", wrong)), "{wrong}");
    }
    assert!(holds(&without(SIZE), &old, &file("true", "1", "")));
    assert!(!holds(&without(SIZE), &old, &old));
    let values = [
        "\"a\"",
        "\"b\"",
        "10",
        "11",
        "0x10",
        "1.0",
        "1.5",
        "true",
        "false",
        "2027-01-01",
        "2027-01-02",
        "[1, 2]",
        "[1, 3]",
        "[1]",
        "{ a = 1 }",
        "{ a = 2 }",
        "{ b = 1 }",
        "{ a = 1, b = 1 }",
        "{}",
    ];
    for one in values {
        for other in values {
            let is_same = one == other;
            let root = file(one, "1", "size = 12");
            assert_eq!(
                holds(&edit, &root, &file(other, "1", "size = 14")),
                is_same,
                "session = {one}, and then {other}"
            );
            let table = file("true", one, "size = 12");
            assert_eq!(
                holds(&edit, &table, &file("true", other, "size = 14")),
                is_same,
                "theme = {one}, and then {other}"
            );
        }
    }
}

/// A line of a file: comments, keys of no table, and tables with theirs, as
/// the user could write them.
fn piece() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("# A comment.".to_owned()),
        Just("#max_fps = \"auto\"".to_owned()),
        Just("  #   size = 12".to_owned()),
        Just("#[appearance]".to_owned()),
        Just("# \"ctrl+t\" = \"copy\"".to_owned()),
    ]
}

/// Some of these keys, each with a line of comments above it, or none.
fn keys(keys: &'static [&'static str]) -> impl Strategy<Value = Vec<String>> {
    proptest::sample::subsequence(keys, 0..=keys.len())
        .prop_shuffle()
        .prop_flat_map(|keys| {
            let count = keys.len();
            (Just(keys), proptest::collection::vec(piece(), count))
        })
        .prop_map(|(keys, pieces)| {
            pieces
                .into_iter()
                .zip(keys)
                .flat_map(|(piece, key)| [piece, key.to_owned()])
                .collect()
        })
}

/// A file with some keys of meiga, right or wrong, in any order and form,
/// and with one kind of line ending or the other.
fn file() -> impl Strategy<Value = String> {
    let root = keys(&[
        "max_fps = 30 # few",
        "max_fps.most = 30",
        "session=false",
        "bell = [\n  \"audible\", # loud\n  \"window\",\n]",
        "default_profile = '''\n#max_fps = 60\n'''",
        "[[profiles]]\nname = \"a\"\ncommand = \"\"\"\n[appearance]\n#size = 1\n\"\"\"",
        "[[themes]]\nname = \"b\"\n#size = 3",
    ]);
    let explorer =
        prop_oneof![
        Just(Vec::new()),
        Just(vec!["explorer.favorites = ['C:\\a', \"b\",]".to_owned()]),
        Just(vec!["explorer = { favorites = ['b'], ignore = [] }".to_owned()]),
        keys(&[
            "ignore = []",
            "  favorites = [\n    'C:\\a', # one\n    \"C:\\\\a\",\n    # none\n    'b' # two\n  ]",
        ])
        .prop_map(|keys| [vec!["[explorer]".to_owned()], keys].concat()),
    ];
    let appearance = prop_oneof![
        Just(Vec::new()),
        Just(vec!["appearance = 3".to_owned()]),
        Just(vec!["appearance = { size = 12 }".to_owned()]),
        Just(vec![
            "appearance = { theme = \"noite\", font = \"x\" }".to_owned()
        ]),
        Just(vec![
            "appearance.theme = \"noite\"".to_owned(),
            "appearance.font = \"x\" # y".to_owned()
        ]),
        keys(&[
            "theme = \"noite\" # dark",
            "  size = 12",
            "size.points = 3",
            "font = '''\nx # y\n#size = 3'''",
            "gamma = 9",
        ])
        .prop_map(|keys| [vec!["[appearance]".to_owned()], keys].concat()),
    ];
    let shortcuts = prop_oneof![
        Just(Vec::new()),
        Just(vec![
            "shortcuts = { \"ctrl+t\" = \"copy\", f5 = \"paste\" }".to_owned()
        ]),
        Just(vec!["shortcuts.\"ctrl+t\" = \"copy\"".to_owned()]),
        keys(&[
            "\"ctrl+t\" = \"copy\"",
            "\"Ctrl+T\" = \"paste\" # again",
            "'ctrl + t' = 5",
            "f5 = \"none\"",
        ])
        .prop_map(|keys| [vec!["[shortcuts]".to_owned()], keys].concat()),
    ];
    ((root, appearance, shortcuts, explorer), any::<[bool; 4]>()).prop_map(
        |((root, appearance, shortcuts, explorer), [first, windows, last, mark])| {
            // Keys of no table have to go before the headers.
            let is_table = |lines: &Vec<String>| lines.iter().any(|line| line.starts_with('['));
            let (tables, root): (Vec<String>, Vec<String>) =
                root.into_iter().partition(|line| line.starts_with('['));
            let mut parts = [appearance, explorer, shortcuts];
            if first {
                parts.reverse();
            }
            let (headers, dotted): (Vec<_>, Vec<_>) = parts.into_iter().partition(is_table);
            let mut lines = [dotted.concat(), root, headers.concat(), tables].concat();
            if last {
                lines.push(String::new());
            }
            let text = lines.join("\n");
            let text = if windows {
                text.replace('\n', "\r\n")
            } else {
                text
            };
            if mark {
                format!("\u{feff}{text}")
            } else {
                text
            }
        },
    )
}

fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        (
            prop_oneof![Just(FPS), Just(SIZE), Just(Place::Root("session"))],
            proptest::option::of(prop_oneof![Just("60"), Just("true"), Just("[1, 2]")]),
        ),
        (
            prop_oneof![Just(chord("ctrl+t")), Just(chord("f5")), Just(FONT)],
            proptest::option::of(prop_oneof![Just("\"new_tab\""), Just("'none'")]),
        ),
    ]
    .prop_map(|(place, value)| value.map_or_else(|| without(place), |value| set(place, value)))
    .boxed()
    .prop_union(
        (
            any::<bool>(),
            prop_oneof![Just("C:\\a"), Just("b"), Just("new")],
        )
            .prop_map(|(adds, item)| if adds { add(item) } else { take(item) })
            .boxed(),
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// Whatever the file has, a change does what it says, or nothing: the
    /// comments and the lines of the other keys are all there, in their
    /// order, and the same change again changes nothing.
    #[test]
    fn any_file_keeps_all_but_the_key(text in file(), edit in edit()) {
        let Ok(new) = apply(text.as_bytes(), std::slice::from_ref(&edit)) else {
            // Only a file that is wrong, or whose table is not one.
            prop_assert!(
                config::parse(text.as_bytes()).is_err()
                    || text.contains("appearance = 3")
                    || text.contains("size.points")
                    || text.contains("max_fps.most"),
                "{text}\n{edit:?}"
            );
            return Ok(());
        };
        let new = String::from_utf8(new).unwrap();
        prop_assert_eq!(new.starts_with('\u{feff}'), text.starts_with('\u{feff}'));
        let old = text.trim_start_matches('\u{feff}');
        let root = table_of(old).unwrap();
        prop_assert!(edit.holds(old, root.get_ref(), new.trim_start_matches('\u{feff}')), "{}", new);
        let comments = |text: &str| -> Vec<String> {
            text.split('#').skip(1).map(|rest| rest.lines().next().unwrap_or_default().to_owned()).collect()
        };
        let is_kept = |text: &str| !text.contains("loud") && !text.contains("max_fps = 60") && !text.contains("size = 3");
        if is_kept(&text) {
            prop_assert_eq!(comments(&new), comments(&text), "{}", new);
        }
        let again = apply(new.as_bytes(), std::slice::from_ref(&edit)).unwrap();
        prop_assert_eq!(String::from_utf8(again).unwrap(), new);
    }
}

#[test]
fn the_settings_of_the_page_have_their_place_in_the_default_file() {
    // Each key that `[appearance]` reads, with its default value.
    let default = Appearance::default();
    let text = edited(
        "",
        &[
            set(Place::In("appearance", "theme"), "\"fraga\""),
            set(SIZE, &default.size.to_string()),
        ],
    );
    let (config, problems) = config::parse(text.as_bytes()).unwrap();
    assert_eq!((config, problems), (Config::default(), Vec::new()));
}
