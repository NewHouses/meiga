use super::*;
use crate::config::edit::apply;
use crate::config::{EXAMPLE, parse};
use crate::environment::Environment;
use crate::profile::{Folder, Profile};

const FONT: &str = "Cascadia Mono";

/// What a file with this text says: it has nothing wrong.
fn read(text: &str) -> Config {
    let (config, problems) = parse(text.as_bytes()).unwrap();
    assert_eq!(problems, [], "{text}");
    config
}

/// The text of the file after these changes.
fn write(text: &str, edits: &[Edit]) -> String {
    String::from_utf8(apply(text.as_bytes(), edits).unwrap()).unwrap()
}

/// The value that `edit` gives its key, or `None` if it takes it out of the
/// file: the page does nothing else with one.
fn written(edit: Edit) -> Option<String> {
    match edit.effect {
        Effect::Set(value) => Some(value),
        Effect::Remove => None,
        Effect::Add(_) | Effect::Take(_) => unreachable!(),
    }
}

/// The profiles of a computer with three, with what `config` says of them.
fn profiles(config: &Config) -> Profiles {
    let found = ["PowerShell", "Command Prompt", "Ubuntu \"24\""].map(|name| Profile {
        name: name.to_owned(),
        command: "cmd.exe".to_owned(),
        folder: Folder::Home,
    });
    let (profiles, problems) = Profiles::merge(found.to_vec(), config, &Environment::default());
    assert_eq!(problems, []);
    profiles
}

/// The rows of `section` with a file with this text.
fn rows(text: &str, section: Section) -> Vec<Row> {
    let config = read(text);
    let settings = Settings {
        config: &config,
        profiles: &profiles(&config),
        font: FONT,
    };
    settings.rows(section)
}

/// The row with this label.
fn row_of(text: &str, label: &str) -> Row {
    Section::ALL
        .into_iter()
        .flat_map(|section| rows(text, section))
        .find(|row| row.label == label)
        .unwrap()
}

/// What a control says to who looks at it.
fn shown(control: &Control) -> String {
    match control {
        Control::Switch { on, .. } => on.to_string(),
        Control::Number { text, .. } => text.clone(),
        Control::List { chosen, .. } => chosen.clone(),
        Control::Themes(cards) => {
            let chosen: Vec<&str> = cards
                .iter()
                .filter(|card| card.chosen)
                .map(|card| card.name.as_str())
                .collect();
            chosen.join(" ")
        }
        Control::Keys { chords, .. } => {
            let chords: Vec<String> = chords.iter().map(Chord::to_string).collect();
            chords.join(" ")
        }
    }
}

#[test]
fn without_a_file_the_page_shows_the_values_of_meiga() {
    let shown = |section| {
        rows("", section)
            .iter()
            .map(|row| format!("{}: {}", row.label, shown(&row.control)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        Section::ALL.map(Section::title),
        ["Appearance", "Tabs", "Terminal", "Shortcuts"]
    );
    assert_eq!(
        shown(Section::Appearance),
        [
            "Language: English",
            "Mode: Dark",
            "Dark theme: fraga",
            "Light theme: clareira",
            "Background gradient: false",
            "Font: Cascadia Mono",
            "Font size: 12 pt",
            "Text gamma: 1.5",
            "Text contrast: 0.5",
            "Draw boxes and Powerline symbols: true",
        ]
    );
    assert_eq!(
        shown(Section::Tabs),
        [
            "Layout: Horizontal",
            "Show the folder of each tab: false",
            "Width of the column: 200 px",
            "Show the tabs that are working: true",
        ]
    );
    assert_eq!(
        shown(Section::Terminal),
        [
            "Default profile: PowerShell",
            "Restore the tabs when meiga starts: true",
            "Shell integration: true",
            "Close a tab when its program ends: If it ended well",
            "Bell: sound: false",
            "Bell: flash: false",
            "Bell: taskbar: true",
            "History: 10,000 lines",
            "Frames per second: Automatic",
        ]
    );
    let shortcuts = shown(Section::Shortcuts);
    assert_eq!(shortcuts.len(), Action::all().count());
    assert_eq!(shortcuts[0], "New tab: Ctrl+Shift+T");
    assert!(shortcuts.contains(&"Close other tabs: ".to_owned()));
    assert!(shortcuts.contains(&"Copy: Ctrl+C Ctrl+Shift+C".to_owned()));
}

/// Each change of the page, over the example of meiga: the file that it
/// leaves is right, and the page shows the value that was chosen, in that
/// row and in no other.
#[test]
fn a_change_is_what_the_page_shows_after_it() {
    let check = |section: Section, index: usize, change: &Edit, expected: &str| {
        let text = write(EXAMPLE, std::slice::from_ref(change));
        let (before, after) = (rows(EXAMPLE, section), rows(&text, section));
        assert_eq!(before.len(), after.len());
        for (at, (before, after)) in before.iter().zip(&after).enumerate() {
            let label = &after.label;
            if at == index {
                assert_eq!(shown(&after.control), expected, "{label}: {change:?}");
            } else {
                assert_eq!(shown(&after.control), shown(&before.control), "{label}");
            }
        }
    };
    for section in [Section::Appearance, Section::Tabs, Section::Terminal] {
        for (index, row) in rows(EXAMPLE, section).iter().enumerate() {
            match &row.control {
                Control::Switch { on, change } => {
                    check(section, index, change, &(!on).to_string());
                }
                Control::Number { less, more, .. } => {
                    let expected = match row.label.as_str() {
                        "Font size" => ["11 pt", "13 pt"],
                        "Text gamma" => ["1.4", "1.6"],
                        "Width of the column" => ["180 px", "220 px"],
                        _ => ["0.4", "0.6"],
                    };
                    for (change, expected) in [less, more].into_iter().zip(expected) {
                        check(section, index, change.as_ref().unwrap(), expected);
                    }
                }
                Control::List { list, .. } => {
                    let config = read(EXAMPLE);
                    let settings = Settings {
                        config: &config,
                        profiles: &profiles(&config),
                        font: FONT,
                    };
                    for choice in settings.choices(*list) {
                        check(section, index, &choice.change, &choice.label);
                    }
                }
                Control::Themes(cards) => {
                    for card in cards {
                        check(section, index, &card.change, &card.name);
                    }
                }
                Control::Keys { .. } => unreachable!(),
            }
        }
    }
}

#[test]
fn each_part_of_the_bell_is_on_its_own() {
    let bells = |text: &str| {
        ["Bell: sound", "Bell: flash", "Bell: taskbar"].map(|label| {
            match row_of(text, label).control {
                Control::Switch { on, change } => (on, written(change).unwrap()),
                _ => unreachable!(),
            }
        })
    };
    let turned = |text: &str| bells(text).map(|(_, value)| value);
    assert_eq!(
        turned("bell = \"all\""),
        [
            r#"["window", "taskbar"]"#,
            r#"["audible", "taskbar"]"#,
            r#"["audible", "window"]"#,
        ]
    );
    assert_eq!(
        turned("bell = \"none\""),
        [r#""audible""#, r#""window""#, r#""taskbar""#]
    );
    let two = r#"bell = ["window", "taskbar"]"#;
    assert_eq!(bells(two).map(|(on, _)| on), [false, true, true]);
    assert_eq!(turned(two), [r#""all""#, r#""taskbar""#, r#""window""#]);
    assert_eq!(turned("bell = \"window\"")[1], r#""none""#);
}

#[test]
fn numbers_go_from_tenth_to_tenth_and_stop_at_the_ends() {
    let number = |label: &str, value: &str| {
        let key = label.strip_prefix("Text ").unwrap_or("size");
        match row_of(&format!("appearance.{key} = {value}"), label).control {
            Control::Number { text, less, more } => {
                let value = |edit: Option<Edit>| edit.and_then(written);
                (text, value(less), value(more))
            }
            _ => unreachable!(),
        }
    };
    let some = |text: &str| Some(text.to_owned());
    let gamma = |value| number("Text gamma", value);
    assert_eq!(gamma("1.0"), ("1.0".to_owned(), None, some("1.1")));
    assert_eq!(gamma("2.2"), ("2.2".to_owned(), some("2.1"), None));
    // A value between two tenths, as only the file can say.
    assert_eq!(gamma("1.45"), ("1.45".to_owned(), some("1.4"), some("1.5")));
    assert_eq!(gamma("1.05"), ("1.05".to_owned(), some("1.0"), some("1.1")));
    assert_eq!(gamma("2.15").2, some("2.2"));
    let contrast = |value| number("Text contrast", value);
    assert_eq!(contrast("0.0"), ("0.0".to_owned(), None, some("0.1")));
    assert_eq!(
        contrast("0.05"),
        ("0.05".to_owned(), some("0.0"), some("0.1"))
    );
    assert_eq!(contrast("1.0"), ("1.0".to_owned(), some("0.9"), None));
    let size = |value| number("Font size", value);
    assert_eq!(size("6"), ("6 pt".to_owned(), None, some("7")));
    assert_eq!(size("72"), ("72 pt".to_owned(), some("71"), None));
}

#[test]
fn the_width_of_the_column_goes_from_one_of_the_page_to_the_next() {
    for (width, less, more) in [
        (120, None, Some("140")),
        (121, Some("120"), Some("140")),
        (200, Some("180"), Some("220")),
        (239, Some("220"), Some("240")),
        (241, Some("240"), Some("260")),
        (479, Some("460"), Some("480")),
        (480, Some("460"), None),
    ] {
        let text = format!("[tabs]\nwidth = {width}");
        let change =
            |value: Option<&str>| value.map(|value| set(Place::In("tabs", "width"), value));
        assert_eq!(
            row_of(&text, "Width of the column").control,
            Control::Number {
                text: format!("{width} px"),
                less: change(less),
                more: change(more),
            }
        );
    }
}

#[test]
fn a_history_that_only_the_file_says_is_in_its_place_in_the_list() {
    let labels = |text: &str| {
        let config = read(text);
        let settings = Settings {
            config: &config,
            profiles: &profiles(&config),
            font: FONT,
        };
        settings
            .choices(List::HistorySize)
            .into_iter()
            .map(|choice| {
                let mark = if choice.chosen { "*" } else { "" };
                choice.label.replace(" lines", mark)
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(labels(""), "1,000 5,000 10,000* 50,000 100,000");
    assert_eq!(
        labels("history_size = 20500"),
        "1,000 5,000 10,000 20,500* 50,000 100,000"
    );
    assert_eq!(
        labels("history_size = 0"),
        "0* 1,000 5,000 10,000 50,000 100,000"
    );
}

#[test]
fn the_default_profile_is_the_one_that_meiga_opens() {
    let shown = |text: &str| shown(&row_of(text, "Default profile").control);
    assert_eq!(shown("default_profile = 'Ubuntu \"24\"'"), "Ubuntu \"24\"");
    // One that is hidden is not in the menu, nor here.
    let hidden = "[[profiles]]\nname = \"PowerShell\"\nhidden = true";
    assert_eq!(shown(hidden), "Command Prompt");
}

/// Each theme is in the row of its scheme, and the own ones go after the
/// ones of meiga.
#[test]
fn each_scheme_has_its_themes_and_the_own_ones_go_last() {
    let cards = |text: &str, label: &str| match row_of(text, label).control {
        Control::Themes(cards) => cards,
        _ => unreachable!(),
    };
    let names = |text: &str, label: &str| {
        let names: Vec<String> = cards(text, label)
            .into_iter()
            .map(|card| card.name)
            .collect();
        names.join(" ")
    };
    assert_eq!(names("", "Dark theme"), "fraga noite queimada lousa");
    assert_eq!(names("", "Light theme"), "clareira");

    let text = "appearance = { theme = \"MINE\", light_theme = \"paper\" }\n\
                [[themes]]\nname = \"Paper\"\nbackground = \"#fafafa\"\nforeground = \"#222\"\n\
                [[themes]]\nname = \"Mine\"\nbackground = \"#101010\"\nforeground = \"#eeeeee\"\n";
    assert_eq!(names(text, "Dark theme"), "fraga noite queimada lousa Mine");
    assert_eq!(names(text, "Light theme"), "clareira Paper");
    let look = read(text).appearance;
    for (label, key, name, theme) in [
        ("Dark theme", "theme", "Mine", look.theme),
        ("Light theme", "light_theme", "Paper", look.light_theme),
    ] {
        let cards = cards(text, label);
        assert_eq!(cards.iter().filter(|card| card.chosen).count(), 1);
        let last = cards.last().unwrap();
        assert_eq!((last.name.as_str(), last.chosen), (name, true));
        assert_eq!(
            last.change,
            set(Place::In("appearance", key), format!("\"{name}\""))
        );
        assert_eq!(last.theme, theme);
    }
}

/// The button of the bar and the list of the page write the same.
#[test]
fn the_mode_is_one_of_three() {
    let config = read("appearance.mode = \"system\"");
    let settings = Settings {
        config: &config,
        profiles: &profiles(&config),
        font: FONT,
    };
    let written = |mode| write("appearance.mode = \"system\"", &[in_mode(mode)]);
    let choices = settings.choices(List::Mode);
    let shown: Vec<(&str, bool, String)> = choices
        .iter()
        .map(|choice| {
            let change = std::slice::from_ref(&choice.change);
            (
                choice.label.as_str(),
                choice.chosen,
                write("appearance.mode = \"system\"", change),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Dark", false, written(Mode::Dark)),
            ("Light", false, written(Mode::Light)),
            ("As Windows", true, written(Mode::System)),
        ]
    );
    assert_eq!(written(Mode::Dark), "appearance.mode = \"dark\"");
    assert_eq!(written(Mode::Light), "appearance.mode = \"light\"");
    assert_eq!(written(Mode::System), "appearance.mode = \"system\"");
}

#[test]
fn the_fonts_go_by_their_name_with_the_one_in_use() {
    let installed = ["Fira Code", "consolas", "Cascadia Mono", "Courier New"].map(str::to_owned);
    let fonts = |font: &str| {
        let config = Config::default();
        let settings = Settings {
            config: &config,
            profiles: &profiles(&config),
            font,
        };
        settings.fonts(&installed, FONT)
    };
    let labels = |font: &str| {
        fonts(font)
            .iter()
            .map(|choice| {
                let mark = if choice.chosen { "*" } else { "" };
                format!("{}{mark}", choice.label)
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    assert_eq!(
        labels("cascadia mono"),
        "Cascadia Mono (default)*, consolas, Courier New, Fira Code"
    );
    // One that the file says, though its characters have several widths.
    assert_eq!(
        labels("Comic Sans MS"),
        "Cascadia Mono (default), Comic Sans MS*, consolas, Courier New, Fira Code"
    );
    let values: Vec<Option<String>> = fonts("Consolas")
        .into_iter()
        .map(|choice| {
            assert_eq!(choice.change.place, Place::In("appearance", "font"));
            written(choice.change)
        })
        .collect();
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(
        values,
        [
            None,
            some("\"consolas\""),
            some("\"Courier New\""),
            some("\"Fira Code\""),
        ]
    );
}

fn chord(text: &str) -> Chord {
    Chord::parse(text).unwrap()
}

/// The shortcuts of an action with a file with this text, and whether they
/// are not the ones of meiga.
fn keys(text: &str, action: Action) -> (String, bool) {
    let row = row_of(text, &action.title());
    let Control::Keys { changed, .. } = row.control else {
        unreachable!()
    };
    (shown(&row.control), changed)
}

/// The lines of `[shortcuts]` after `change`, in a file with only `lines`.
fn table(lines: &str, change: impl Fn(&[Entry]) -> Change) -> (String, Vec<(Chord, Action)>) {
    let text = format!("[shortcuts]\n{lines}");
    let Change { edits, taken } = change(&read(&text).shortcuts);
    let after = write(&text, &edits);
    read(&after);
    (after.replace("[shortcuts]\n", ""), taken)
}

#[test]
fn a_chord_goes_to_an_action_and_leaves_the_one_that_it_had() {
    let bind = |lines: &str, action, new: &str, old: Option<&str>| {
        table(lines, |entries| {
            bind(entries, action, chord(new), old.map(chord))
        })
    };
    // Another chord for the action.
    assert_eq!(
        bind("", Action::NewTab, "ctrl+t", None),
        ("\"ctrl+t\" = \"new_tab\"\n".to_owned(), vec![])
    );
    // In place of one of meiga, which is free after it.
    let (lines, taken) = bind("", Action::NewTab, "ctrl+t", Some("ctrl+shift+t"));
    assert_eq!(
        lines,
        "\"ctrl+shift+t\" = \"none\"\n\"ctrl+t\" = \"new_tab\"\n"
    );
    assert_eq!(taken, []);
    let text = format!("[shortcuts]\n{lines}");
    assert_eq!(keys(&text, Action::NewTab), ("Ctrl+T".to_owned(), true));
    // In place of one of the file, whose line goes away.
    assert_eq!(
        bind(
            "\"ctrl+t\" = \"new_tab\"\n",
            Action::NewTab,
            "alt+t",
            Some("ctrl+t")
        )
        .0,
        "\"alt+t\" = \"new_tab\"\n"
    );
    // The one that meiga has for it: the file has nothing to say.
    assert_eq!(
        bind(&lines, Action::NewTab, "ctrl+shift+t", Some("ctrl+t")),
        (String::new(), vec![])
    );
    // The one of another action.
    let (lines, taken) = bind("", Action::Copy, "ctrl+shift+w", None);
    assert_eq!(lines, "\"ctrl+shift+w\" = \"copy\"\n");
    assert_eq!(taken, [(chord("ctrl+shift+w"), Action::CloseTab)]);
    let text = format!("[shortcuts]\n{lines}");
    assert_eq!(keys(&text, Action::CloseTab), (String::new(), true));
    assert_eq!(
        keys(&text, Action::Copy),
        ("Ctrl+C Ctrl+Shift+C Ctrl+Shift+W".to_owned(), true)
    );
    // The one that it already has, in place of itself or of another one.
    let same = |old| bind("", Action::Copy, "ctrl+c", old);
    assert_eq!(same(None), (String::new(), vec![]));
    assert_eq!(same(Some("ctrl+c")), (String::new(), vec![]));
    assert_eq!(
        same(Some("ctrl+shift+c")),
        ("\"ctrl+shift+c\" = \"none\"\n".to_owned(), vec![])
    );
}

#[test]
fn a_chord_that_is_free_goes_to_the_program() {
    let free = |lines: &str, old: &str| table(lines, |entries| free(entries, chord(old)));
    // One of meiga, one of the file, and one of meiga that the file gives to
    // another action.
    let (lines, _) = free("", "ctrl+6");
    assert_eq!(lines, "\"ctrl+6\" = \"none\"\n");
    let text = format!("[shortcuts]\n{lines}");
    assert_eq!(keys(&text, Action::Tab(5)), (String::new(), true));
    assert_eq!(free("\"alt+o\" = \"copy\"\n", "Alt+O").0, "");
    assert_eq!(
        free("\"ctrl+6\" = \"copy\"\n", "ctrl+6").0,
        "\"ctrl+6\" = \"none\"\n"
    );
    // One that does nothing.
    assert_eq!(free("", "alt+o").0, "");
}

#[test]
fn an_action_goes_back_to_the_shortcuts_of_meiga() {
    let reset = |lines: &str, action| table(lines, |entries| reset(entries, action));
    let lines = "\"ctrl+shift+c\" = \"none\" # why\n\
                 \"alt+c\" = \"copy\"\n\
                 \"ctrl+c\" = \"paste\"\n\
                 \"ctrl+t\" = \"new_tab\"\n";
    let text = format!("[shortcuts]\n{lines}");
    assert_eq!(keys(&text, Action::Copy), ("Alt+C".to_owned(), true));
    let (after, taken) = reset(lines, Action::Copy);
    // The comment is of the user.
    assert_eq!(after, "# why\n\"ctrl+t\" = \"new_tab\"\n");
    assert_eq!(taken, [(chord("ctrl+c"), Action::Paste)]);
    let text = format!("[shortcuts]\n{after}");
    assert_eq!(
        keys(&text, Action::Copy),
        ("Ctrl+C Ctrl+Shift+C".to_owned(), false)
    );
    // A chord of another action, which had no other, goes back to it.
    let lines = "\"ctrl+shift+w\" = \"new_tab\"\n";
    assert_eq!(reset(lines, Action::NewTab), (String::new(), vec![]));
}

#[test]
fn an_action_with_the_same_chords_in_another_order_did_not_change() {
    let text = "[shortcuts]\n\"ctrl+c\" = \"copy\"\n";
    assert_eq!(
        keys(text, Action::Copy),
        ("Ctrl+Shift+C Ctrl+C".to_owned(), false)
    );
    // As many chords, but others.
    let text = "[shortcuts]\n\"ctrl+c\" = \"none\"\n\"alt+c\" = \"copy\"\n";
    assert!(keys(text, Action::Copy).1);
}

#[test]
fn the_tabs_and_the_profiles_of_the_file_have_their_rows() {
    let text =
        "[shortcuts]\n\"alt+0\" = \"tab_10\"\n\"alt+9\" = \"tab_10\"\n\"alt+1\" = \"tab_1\"\n";
    let rows = rows(text, Section::Shortcuts);
    assert_eq!(rows.len(), Action::all().count() + 1);
    let last = rows.last().unwrap();
    assert_eq!(last.label, "Tab 10");
    assert_eq!(shown(&last.control), "Alt+0 Alt+9");
}
