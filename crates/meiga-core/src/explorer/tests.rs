use std::cmp::{Ordering, Reverse};

use proptest::prelude::*;

use super::path::{THIS_PC, is_root, join, normalize, parent, root_len};
use super::*;

const FILE: Kind = Kind {
    folder: false,
    link: false,
    hidden: false,
    lossy: false,
};

const FOLDER: Kind = Kind {
    folder: true,
    ..FILE
};

const fn hidden(kind: Kind) -> Kind {
    Kind {
        hidden: true,
        ..kind
    }
}

/// A listing of `entries`, in their order.
fn listing(entries: &[(&str, Kind)]) -> Listing {
    let mut listing = Listing::new();
    for &(name, kind) in entries {
        listing.push(name, kind);
    }
    listing
}

/// An explorer that shows `folder`, with `entries`.
fn showing(folder: &str, entries: &[(&str, Kind)], show_hidden: bool) -> Explorer {
    let mut explorer = Explorer::new(show_hidden);
    let request = explorer.open(folder);
    assert!(explorer.listed(request.ticket, Ok(listing(entries))));
    explorer
}

/// The names of the entries that `explorer` shows.
fn names(explorer: &Explorer) -> Vec<&str> {
    explorer.entries().map(|entry| entry.name).collect()
}

fn selected_name(explorer: &Explorer) -> Option<&str> {
    explorer.selected_entry().map(|entry| entry.name)
}

#[test]
fn roots_end_where_windows_says() {
    for (path, root) in [
        (r"C:\", 3),
        (r"C:\Users\ana", 3),
        ("c:", 2),
        ("C:a", 2),
        (r"\\server\share\folder", 15),
        (r"\\server\share", 14),
        (r"\\server\", 9),
        (r"\\server", 8),
        (r"\\wsl.localhost\Ubuntu\home", 23),
        (r"\\?\C:\folder", 7),
        (r"\\?\UNC\server\share\folder", 21),
        (r"\\?\unc\s\h", 11),
        (r"\\?\Volume{1234}\folder", 17),
        (r"\\.\C:\", 7),
        (r"\\?\", 4),
        // Not cut in the middle of a character of more than one byte.
        (r"\\?\añ\b", 8),
        (r"\\?\aññ", 9),
        (r"\", 1),
        (r"\folder", 1),
        (r"folder\sub", 0),
        ("ñ:", 0),
        ("", 0),
    ] {
        assert_eq!(root_len(path), root, "{path}");
    }
}

#[test]
fn paths_are_kept_with_a_separator_at_the_end_only_on_roots() {
    for (path, normal) in [
        (r"C:/Users//ana/", r"C:\Users\ana"),
        ("c:", r"c:\"),
        // As the drive alone, its root.
        ("C:a", r"C:\a"),
        (r"C:\", r"C:\"),
        (r"C:\a\.\b\..\c", r"C:\a\c"),
        (r"C:\..\..", r"C:\"),
        (r"\\server\share", r"\\server\share\"),
        ("//server/share/folder/", r"\\server\share\folder"),
        (r"\\?\C:\a\", r"\\?\C:\a"),
        (
            r"\\wsl.localhost\Ubuntu\home\",
            r"\\wsl.localhost\Ubuntu\home",
        ),
        (r"C:\canción\Ñ", r"C:\canción\Ñ"),
        // Relative paths stay as they are.
        ("a/b/", r"a\b\"),
        (r".\C:", r".\C:"),
        ("", ""),
    ] {
        assert_eq!(normalize(path), normal, "{path}");
    }
}

#[test]
fn each_path_but_a_root_has_a_folder() {
    for (path, folder) in [
        (r"C:\a", Some((r"C:\", "a"))),
        (r"C:\a\b c", Some((r"C:\a", "b c"))),
        (r"C:\", None),
        (r"\\server\share\a", Some((r"\\server\share\", "a"))),
        (r"\\server\share\", None),
        (r"\\?\C:\a", Some((r"\\?\C:\", "a"))),
        (r"\\?\UNC\s\h\a\b", Some((r"\\?\UNC\s\h\a", "b"))),
        (r"\a", Some((r"\", "a"))),
        (r"a\b", None),
        ("", None),
    ] {
        assert_eq!(parent(path), folder, "{path}");
    }
}

#[test]
fn the_path_of_an_entry_has_one_separator_before_its_name() {
    assert_eq!(join(r"C:\", "a"), r"C:\a");
    assert_eq!(join(r"C:\a", "b c"), r"C:\a\b c");
    assert_eq!(join(r"\\server\share\", "x"), r"\\server\share\x");
    // In This PC, the name is the root of a drive.
    assert_eq!(join(THIS_PC, r"D:\"), r"D:\");
}

#[test]
fn only_a_whole_root_is_a_root() {
    for (path, root) in [
        (r"C:\", true),
        (r"\\server\share\", true),
        (r"\\?\C:\", true),
        (r"\", true),
        // A root that is cut short is the whole path.
        (r"\\server", true),
        (r"C:\a", false),
        (r"\\server\share\a", false),
        (r"a\b", false),
        (THIS_PC, false),
    ] {
        assert_eq!(is_root(path), root, "{path}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// A normalized path stays the same when it is normalized again, and
    /// its folder and its name make it again.
    #[test]
    fn normalized_paths_go_up_and_come_back(path in r"[aC:/.?ñ \\]{0,24}") {
        let normal = normalize(&path);
        prop_assert_eq!(normalize(&normal), normal.clone());
        if let Some((folder, name)) = parent(&normal) {
            prop_assert!(!name.is_empty() && !name.contains('\\'), "{:?}", name);
            prop_assert_eq!(normalize(folder), folder);
            prop_assert_eq!(join(folder, name), normal);
        }
    }
}

#[test]
fn a_listing_keeps_its_entries_in_order() {
    let mut listing = Listing::with_capacity(3, 24);
    assert!(listing.is_empty());
    listing.push("src", FOLDER);
    listing.push("Cargo.toml", FILE);
    listing.push("canción", hidden(FILE));
    assert!(!listing.is_empty());
    assert_eq!(listing.len(), 3);
    assert_eq!(
        listing.get(1),
        Some(Entry {
            name: "Cargo.toml",
            kind: FILE,
            folder: "",
        })
    );
    assert_eq!(listing.get(3), None);
    let names: Vec<&str> = listing.iter().map(|entry| entry.name).collect();
    assert_eq!(names, ["src", "Cargo.toml", "canción"]);
    assert_eq!(listing.position("canción"), Some(2));
    // Only the exact name.
    assert_eq!(listing.position("Canción"), None);
}

#[test]
fn sorting_puts_the_folders_first_in_the_order_that_it_is_given() {
    let mut listing = listing(&[
        ("b", FILE),
        ("z", FOLDER),
        ("a", hidden(FILE)),
        ("y", FOLDER),
        ("c", FILE),
    ]);
    // The keys of the entries by their places before sorting, as the sort
    // keys of Windows.
    let keys = [2, 9, 1, 8, 3];
    listing.sort_by(|a, b| keys[a].cmp(&keys[b]));
    let sorted: Vec<(&str, Kind)> = listing
        .iter()
        .map(|entry| (entry.name, entry.kind))
        .collect();
    assert_eq!(
        sorted,
        [
            ("y", FOLDER),
            ("z", FOLDER),
            ("a", hidden(FILE)),
            ("b", FILE),
            ("c", FILE)
        ]
    );
    assert_eq!(listing.position("z"), Some(1));
}

#[test]
fn entries_that_the_order_finds_equal_go_by_their_code_points() {
    let mut listing = listing(&[("b", FILE), ("á", FILE), ("B", FILE), ("a", FILE)]);
    listing.sort_by(|_, _| Ordering::Equal);
    let names: Vec<&str> = listing.iter().map(|entry| entry.name).collect();
    assert_eq!(names, ["B", "a", "b", "á"]);
}

#[test]
fn a_new_explorer_shows_nothing() {
    let mut explorer = Explorer::new(false);
    assert_eq!(explorer.folder(), None);
    assert_eq!(explorer.target(), None);
    assert_eq!(explorer.reading(), None);
    assert_eq!(explorer.failure(), None);
    assert_eq!(explorer.listing(), None);
    assert!(explorer.is_empty());
    assert_eq!(explorer.entries().count(), 0);
    assert_eq!(explorer.selected(), None);
    assert_eq!(explorer.get(0), None);
    assert_eq!(explorer.enter(), None);
    assert_eq!(explorer.parent(), None);
    assert_eq!(explorer.refresh(), None);
    assert!(!explorer.select(0));
    assert!(!explorer.select_by(1));
    assert!(!explorer.select_first());
    assert!(!explorer.select_last());
    assert!(!explorer.show_hidden());
    // Nothing that it shows changes, but it will show the hidden entries.
    assert!(!explorer.set_show_hidden(true));
    assert!(explorer.show_hidden());
    assert!(Explorer::new(true).show_hidden());
}

#[test]
fn it_shows_a_folder_when_its_listing_comes() {
    let mut explorer = Explorer::new(false);
    let request = explorer.open("C:/Users/ana/");
    assert_eq!(request.folder, r"C:\Users\ana");
    assert_eq!(explorer.target(), Some(r"C:\Users\ana"));
    assert_eq!(explorer.reading(), Some(&request));
    assert_eq!(explorer.folder(), None);
    assert!(explorer.listed(
        request.ticket,
        Ok(listing(&[
            ("Documents", FOLDER),
            ("AppData", hidden(FOLDER)),
            ("notes.txt", FILE)
        ]))
    ));
    assert_eq!(explorer.folder(), Some(r"C:\Users\ana"));
    assert_eq!(explorer.target(), Some(r"C:\Users\ana"));
    assert_eq!(explorer.reading(), None);
    assert_eq!(explorer.failure(), None);
    assert_eq!(names(&explorer), ["Documents", "notes.txt"]);
    assert_eq!(explorer.len(), 2);
    assert!(!explorer.is_empty());
    assert_eq!(explorer.selected(), Some(0));
    assert_eq!(explorer.listing().map(Listing::len), Some(3));
    // The same answer, again, is not waited for.
    assert!(!explorer.listed(request.ticket, Ok(Listing::new())));
    assert_eq!(explorer.len(), 2);
}

#[test]
fn only_the_answer_to_the_last_request_counts() {
    let mut explorer = Explorer::new(false);
    let first = explorer.open(r"C:\a");
    let second = explorer.open(r"C:\b");
    assert_eq!(second.ticket.get(), first.ticket.get() + 1);
    assert!(!explorer.listed(first.ticket, Ok(listing(&[("x", FILE)]))));
    assert_eq!(explorer.folder(), None);
    assert_eq!(explorer.reading(), Some(&second));
    assert!(explorer.listed(second.ticket, Ok(listing(&[("y", FILE)]))));
    assert_eq!(explorer.folder(), Some(r"C:\b"));
    assert_eq!(names(&explorer), ["y"]);
}

#[test]
fn while_it_reads_it_keeps_showing_what_it_showed() {
    let mut explorer = showing(r"C:\a", &[("x", FILE), ("y", FILE)], false);
    assert!(explorer.select(1));
    let request = explorer.open(r"C:\b");
    assert_eq!(explorer.folder(), Some(r"C:\a"));
    assert_eq!(explorer.target(), Some(r"C:\b"));
    assert_eq!(names(&explorer), ["x", "y"]);
    assert_eq!(explorer.selected(), Some(1));
    assert!(explorer.listed(request.ticket, Ok(Listing::new())));
    assert_eq!(explorer.folder(), Some(r"C:\b"));
    assert!(explorer.is_empty());
    assert_eq!(explorer.selected(), None);
}

#[test]
fn a_folder_that_could_not_be_read_says_why() {
    let mut explorer = Explorer::new(false);
    let request = explorer.open(r"C:\System Volume Information");
    assert!(explorer.listed(request.ticket, Err("Access is denied.".to_owned())));
    assert_eq!(explorer.folder(), Some(r"C:\System Volume Information"));
    assert_eq!(explorer.failure(), Some("Access is denied."));
    assert!(explorer.is_empty());
    assert_eq!(explorer.listing().map(Listing::len), Some(0));
    assert_eq!(explorer.selected(), None);
    assert_eq!(explorer.selected_path(), None);
    assert_eq!(explorer.enter(), None);
    // It can go up from it, and the folder where it was is selected.
    let up = explorer.parent().expect("a folder below the root");
    assert_eq!(up.folder, r"C:\");
    assert!(explorer.listed(
        up.ticket,
        Ok(listing(&[
            ("System Volume Information", FOLDER),
            ("Users", FOLDER)
        ]))
    ));
    assert_eq!(explorer.failure(), None);
    assert_eq!(selected_name(&explorer), Some("System Volume Information"));
}

#[test]
fn it_enters_only_the_folders_that_it_can_open() {
    let lossy_folder = Kind {
        lossy: true,
        ..FOLDER
    };
    let link = Kind {
        link: true,
        ..FOLDER
    };
    let mut explorer = showing(
        r"C:\",
        &[
            ("Users", FOLDER),
            ("Bad\u{FFFD}", lossy_folder),
            ("Documents and Settings", hidden(link)),
            ("pagefile.sys", hidden(FILE)),
            ("notes.txt", FILE),
        ],
        true,
    );
    for (index, folder) in [
        (1, None),
        (2, Some(r"C:\Documents and Settings")),
        (3, None),
        (4, None),
        (0, Some(r"C:\Users")),
    ] {
        explorer.select(index);
        let request = explorer.enter();
        assert_eq!(
            request.as_ref().map(|request| request.folder.as_str()),
            folder,
            "{index}"
        );
        if let Some(request) = request {
            assert_eq!(explorer.reading(), Some(&request));
        }
    }
    let request = explorer.reading().expect("C:\\Users").clone();
    assert!(explorer.listed(
        request.ticket,
        Ok(listing(&[("ana", FOLDER), ("Public", FOLDER)]))
    ));
    assert_eq!(explorer.folder(), Some(r"C:\Users"));
    assert_eq!(selected_name(&explorer), Some("ana"));
}

#[test]
fn going_up_selects_the_folder_where_it_was() {
    let mut explorer = showing(r"C:\Users\ana\source", &[("meiga", FOLDER)], false);
    let up = explorer.parent().expect("a folder below the root");
    assert_eq!(up.folder, r"C:\Users\ana");
    assert!(explorer.listed(
        up.ticket,
        Ok(listing(&[
            ("Desktop", FOLDER),
            ("Documents", FOLDER),
            ("source", FOLDER),
            ("notes.txt", FILE)
        ]))
    ));
    assert_eq!(explorer.selected(), Some(2));
    assert_eq!(selected_name(&explorer), Some("source"));
}

#[test]
fn going_to_a_folder_above_selects_the_one_on_the_way() {
    let mut explorer = showing(r"C:\Users\ana\src", &[], false);
    let up = explorer.open_at(r"C:\Users\", "ana");
    assert_eq!(up.folder, r"C:\Users");
    assert!(explorer.listed(
        up.ticket,
        Ok(listing(&[("Public", FOLDER), ("ana", FOLDER)]))
    ));
    assert_eq!(selected_name(&explorer), Some("ana"));
    // If it is not there, the first one.
    let up = explorer.open_at(r"C:\", "gone");
    assert!(explorer.listed(up.ticket, Ok(listing(&[("Users", FOLDER)]))));
    assert_eq!(selected_name(&explorer), Some("Users"));
}

#[test]
fn going_up_twice_before_the_answer_goes_up_twice() {
    let mut explorer = showing(r"C:\a\b\c", &[], false);
    let first = explorer.parent().expect("C:\\a\\b");
    assert_eq!(first.folder, r"C:\a\b");
    let second = explorer.parent().expect("C:\\a");
    assert_eq!(second.folder, r"C:\a");
    assert!(!explorer.listed(first.ticket, Ok(listing(&[("c", FOLDER)]))));
    assert!(explorer.listed(second.ticket, Ok(listing(&[("a1", FOLDER), ("b", FOLDER)]))));
    assert_eq!(selected_name(&explorer), Some("b"));
}

#[test]
fn a_root_goes_up_to_this_pc_which_has_nowhere_to_go() {
    let roots = [
        (r"C:\", FOLDER),
        (r"D:\", FOLDER),
        (r"\\wsl.localhost\Ubuntu\", FOLDER),
    ];
    for (root, selected) in [
        (r"D:\", r"D:\"),
        // The letter in upper case, as This PC has it.
        (r"d:\", r"D:\"),
        // A distribution of WSL, as This PC lists it, also through \\wsl$.
        (r"\\wsl.localhost\Ubuntu", r"\\wsl.localhost\Ubuntu\"),
        (r"\\WSL$\Ubuntu\", r"\\wsl.localhost\Ubuntu\"),
        (r"\\?\UNC\wsl.localhost\Ubuntu\", r"\\wsl.localhost\Ubuntu\"),
        // Not one that This PC lists: the first one.
        (r"\\server\share", r"C:\"),
        (r"\\?\D:\", r"C:\"),
        (r"\\wsl.localhost\Debian\", r"C:\"),
    ] {
        let mut explorer = showing(root, &[("x", FOLDER)], false);
        let up = explorer.parent().expect("This PC");
        assert_eq!(up.folder, THIS_PC, "{root}");
        assert!(explorer.listed(up.ticket, Ok(listing(&roots))));
        assert_eq!(explorer.folder(), Some(THIS_PC));
        assert_eq!(selected_name(&explorer), Some(selected), "{root}");
        assert_eq!(explorer.parent(), None, "{root}");
        assert_eq!(explorer.reading(), None);
    }
}

#[test]
fn the_folders_where_the_distribution_of_the_tab_mounts_the_drives_are_the_drives() {
    let mnt = [("c", FOLDER), ("wslg", FOLDER)];
    // Without the distribution of the tab, the share, which denies them.
    let mut explorer = showing(r"\\wsl.localhost\Ubuntu\mnt", &mnt, false);
    assert_eq!(
        explorer.enter().map(|request| request.folder).as_deref(),
        Some(r"\\wsl.localhost\Ubuntu\mnt\c")
    );
    explorer.set_distribution(Distribution::new("Ubuntu", Some("/mnt/")));
    let request = explorer.open(r"\\wsl.localhost\Ubuntu\mnt");
    assert!(explorer.listed(request.ticket, Ok(listing(&mnt))));
    assert_eq!(
        explorer.enter().map(|request| request.folder).as_deref(),
        Some(r"C:\")
    );
    // Also below a drive, through \\wsl$; and not the other folders, nor
    // the ones of another distribution.
    for (folder, goes) in [
        (r"\\wsl$\Ubuntu\mnt\d\a b", r"D:\a b"),
        (
            r"\\wsl.localhost\Ubuntu\mnt\wslg",
            r"\\wsl.localhost\Ubuntu\mnt\wslg",
        ),
        (
            r"\\wsl.localhost\Ubuntu\home",
            r"\\wsl.localhost\Ubuntu\home",
        ),
        (
            r"\\wsl.localhost\Debian\mnt\c",
            r"\\wsl.localhost\Debian\mnt\c",
        ),
    ] {
        assert_eq!(explorer.open(folder).folder, goes, "{folder}");
    }
    explorer.set_distribution(None);
    assert_eq!(
        explorer.open(r"\\wsl.localhost\Ubuntu\mnt\c").folder,
        r"\\wsl.localhost\Ubuntu\mnt\c"
    );
}

#[test]
fn the_folder_where_it_was_may_be_hidden_or_gone() {
    for (entries, selected) in [
        // Hidden, while the hidden entries are not shown.
        (
            [("AppData", hidden(FOLDER)), ("Documents", FOLDER)],
            "Documents",
        ),
        // Gone.
        ([("Desktop", FOLDER), ("Documents", FOLDER)], "Desktop"),
        // Another one with the same name in other case, which is another
        // entry.
        ([("a", FOLDER), ("appdata", FOLDER)], "a"),
    ] {
        let mut explorer = showing(r"C:\Users\ana\AppData", &[], false);
        let up = explorer.parent().expect("a folder below the root");
        assert!(explorer.listed(up.ticket, Ok(listing(&entries))));
        assert_eq!(selected_name(&explorer), Some(selected));
    }
}

#[test]
fn reading_again_keeps_the_entry_that_was_selected() {
    let mut explorer = showing(r"C:\a", &[("x", FILE), ("y", FILE), ("z", FILE)], false);
    assert!(explorer.select(1));
    let again = explorer.refresh().expect("a folder");
    assert_eq!(again.folder, r"C:\a");
    // An entry before it moves it, but it stays selected.
    assert!(explorer.listed(
        again.ticket,
        Ok(listing(&[
            ("w", FILE),
            ("x", FILE),
            ("y", FILE),
            ("z", FILE)
        ]))
    ));
    assert_eq!(explorer.selected(), Some(2));
    assert_eq!(selected_name(&explorer), Some("y"));
    // If it went away, the first one.
    let again = explorer.refresh().expect("a folder");
    assert!(explorer.listed(again.ticket, Ok(listing(&[("w", FILE), ("z", FILE)]))));
    assert_eq!(explorer.selected(), Some(0));
}

#[test]
fn reading_again_while_it_reads_asks_again_for_the_same() {
    let mut explorer = showing(r"C:\a\b", &[], false);
    let up = explorer.parent().expect("C:\\a");
    let again = explorer.refresh().expect("a folder");
    assert_eq!(again.folder, up.folder);
    assert_ne!(again.ticket, up.ticket);
    assert!(!explorer.listed(up.ticket, Ok(listing(&[("b", FOLDER)]))));
    assert!(explorer.listed(again.ticket, Ok(listing(&[("a", FOLDER), ("b", FOLDER)]))));
    assert_eq!(selected_name(&explorer), Some("b"));
}

#[test]
fn an_entry_selected_while_it_reads_again_stays_selected() {
    let mut explorer = showing(r"C:\a", &[("x", FILE), ("y", FILE), ("z", FILE)], false);
    assert_eq!(selected_name(&explorer), Some("x"));
    let again = explorer.refresh().expect("a folder");
    // While it reads, the user selects another entry: that one stays.
    assert!(explorer.select(2));
    assert!(explorer.listed(
        again.ticket,
        Ok(listing(&[
            ("w", FILE),
            ("x", FILE),
            ("y", FILE),
            ("z", FILE)
        ]))
    ));
    assert_eq!(selected_name(&explorer), Some("z"));
    // Pressed twice, F5 keeps it too.
    assert!(explorer.select(1));
    let first = explorer.refresh().expect("a folder");
    let again = explorer.refresh().expect("a folder");
    assert_ne!(first.ticket, again.ticket);
    assert!(explorer.select(3));
    assert!(explorer.listed(
        again.ticket,
        Ok(listing(&[
            ("w", FILE),
            ("x", FILE),
            ("y", FILE),
            ("z", FILE)
        ]))
    ));
    assert_eq!(selected_name(&explorer), Some("z"));
    // F5 while it already goes to the folder that it shows keeps it too.
    let open = explorer.open(r"C:\a");
    let again = explorer.refresh().expect("a folder");
    assert_ne!(open.ticket, again.ticket);
    assert!(explorer.select(2));
    assert!(explorer.listed(
        again.ticket,
        Ok(listing(&[
            ("w", FILE),
            ("x", FILE),
            ("y", FILE),
            ("z", FILE)
        ]))
    ));
    assert_eq!(selected_name(&explorer), Some("y"));
    // If it went away, the one selected when F5 was pressed.
    assert!(explorer.select(1));
    let again = explorer.refresh().expect("a folder");
    assert!(explorer.select(3));
    assert!(explorer.listed(
        again.ticket,
        Ok(listing(&[("w", FILE), ("x", FILE), ("y", FILE)]))
    ));
    assert_eq!(selected_name(&explorer), Some("x"));
    // Going up, the selection moved in the folder below does not count.
    let mut explorer = showing(r"C:\a\b", &[("x", FILE), ("y", FILE)], false);
    let up = explorer.parent().expect("C:\\a");
    assert!(explorer.select(1));
    assert!(explorer.listed(
        up.ticket,
        Ok(listing(&[("a", FOLDER), ("b", FOLDER), ("y", FILE)]))
    ));
    assert_eq!(selected_name(&explorer), Some("b"));
}

#[test]
fn opening_the_folder_that_it_shows_selects_its_first_entry() {
    // Only F5 keeps an entry that the user selects while it reads: opening
    // the same folder again selects its first one, as any other folder.
    let mut explorer = showing(r"C:\a", &[("x", FILE), ("y", FILE), ("z", FILE)], false);
    let open = explorer.open(r"C:\a");
    assert!(explorer.select(2));
    assert!(explorer.listed(
        open.ticket,
        Ok(listing(&[("x", FILE), ("y", FILE), ("z", FILE)]))
    ));
    assert_eq!(selected_name(&explorer), Some("x"));
}

#[test]
fn the_selection_moves_without_going_past_the_ends() {
    let mut explorer = showing(
        r"C:\",
        &[("a", FILE), ("b", FILE), ("c", FILE), ("d", FILE)],
        false,
    );
    assert_eq!(explorer.selected(), Some(0));
    assert!(!explorer.select_by(-1));
    assert!(!explorer.select_by(0));
    assert!(explorer.select_by(2));
    assert_eq!(explorer.selected(), Some(2));
    assert!(explorer.select_by(10));
    assert_eq!(explorer.selected(), Some(3));
    assert!(!explorer.select_by(1));
    assert!(explorer.select_by(-2));
    assert_eq!(explorer.selected(), Some(1));
    assert!(explorer.select_by(isize::MIN));
    assert_eq!(explorer.selected(), Some(0));
    assert!(explorer.select_by(isize::MAX));
    assert_eq!(explorer.selected(), Some(3));
    assert!(!explorer.select_last());
    assert!(explorer.select_first());
    assert!(!explorer.select_first());
    assert!(explorer.select_last());
    assert_eq!(explorer.selected(), Some(3));
    assert!(explorer.select(2));
    assert!(!explorer.select(2));
    assert!(!explorer.select(4));
    assert_eq!(explorer.selected(), Some(2));
    assert_eq!(explorer.get(2).map(|entry| entry.name), Some("c"));
    assert_eq!(explorer.get(4), None);
}

#[test]
fn an_empty_folder_has_nothing_to_select() {
    let mut explorer = showing(r"C:\empty", &[("h", hidden(FILE))], false);
    assert!(explorer.is_empty());
    assert_eq!(explorer.selected(), None);
    assert!(!explorer.select(0));
    assert!(!explorer.select_by(1));
    assert!(!explorer.select_first());
    assert!(!explorer.select_last());
    assert_eq!(explorer.selected_entry(), None);
    assert_eq!(explorer.selected_path(), None);
    assert_eq!(explorer.enter(), None);
    assert_eq!(explorer.reading(), None);
}

#[test]
fn hiding_the_hidden_entries_keeps_the_selection_or_takes_the_next_one() {
    let entries = [
        ("a", FILE),
        ("b", hidden(FILE)),
        ("c", FILE),
        ("d", hidden(FILE)),
    ];
    let mut explorer = showing(r"C:\", &entries, true);
    assert_eq!(names(&explorer), ["a", "b", "c", "d"]);
    // Still shown: it stays.
    assert!(explorer.select(2));
    assert!(explorer.set_show_hidden(false));
    assert!(!explorer.show_hidden());
    assert_eq!(names(&explorer), ["a", "c"]);
    assert_eq!(selected_name(&explorer), Some("c"));
    assert!(!explorer.set_show_hidden(false));
    assert!(explorer.set_show_hidden(true));
    assert_eq!(selected_name(&explorer), Some("c"));
    // Hidden: the next one that is shown.
    assert!(explorer.select(1));
    assert!(explorer.set_show_hidden(false));
    assert_eq!(selected_name(&explorer), Some("c"));
    // Hidden, and the last one: the last one that is shown.
    assert!(explorer.set_show_hidden(true));
    assert!(explorer.select(3));
    assert!(explorer.set_show_hidden(false));
    assert_eq!(selected_name(&explorer), Some("c"));
    assert_eq!(explorer.selected(), Some(1));
}

#[test]
fn a_folder_with_only_hidden_entries_selects_one_when_they_are_shown() {
    let mut explorer = showing(
        r"C:\",
        &[("h1", hidden(FILE)), ("h2", hidden(FOLDER))],
        false,
    );
    assert_eq!(explorer.selected(), None);
    assert!(explorer.set_show_hidden(true));
    assert_eq!(selected_name(&explorer), Some("h1"));
    assert!(explorer.select(1));
    assert!(explorer.set_show_hidden(false));
    assert_eq!(explorer.selected(), None);
    assert!(explorer.is_empty());
}

#[test]
fn a_folder_without_hidden_entries_shows_the_same_with_them() {
    let mut explorer = showing(r"C:\", &[("a", FILE)], false);
    assert!(!explorer.set_show_hidden(true));
    assert!(explorer.show_hidden());
    assert_eq!(names(&explorer), ["a"]);
}

#[test]
fn the_path_of_the_selected_entry() {
    let lossy_file = Kind {
        lossy: true,
        ..FILE
    };
    let mut explorer = showing(
        r"C:\",
        &[("Program Files", FOLDER), ("a\u{FFFD}b", lossy_file)],
        false,
    );
    assert_eq!(
        explorer.selected_path().as_deref(),
        Some(r"C:\Program Files")
    );
    assert!(explorer.select(1));
    assert_eq!(selected_name(&explorer), Some("a\u{FFFD}b"));
    assert_eq!(explorer.selected_path(), None);
    let explorer = showing(r"\\wsl.localhost\Ubuntu\home", &[("ana", FOLDER)], false);
    assert_eq!(
        explorer.selected_path().as_deref(),
        Some(r"\\wsl.localhost\Ubuntu\home\ana")
    );
    // In This PC, the root of the drive, which it enters.
    let mut explorer = showing(THIS_PC, &[(r"C:\", FOLDER)], false);
    assert_eq!(explorer.selected_path().as_deref(), Some(r"C:\"));
    assert_eq!(
        explorer.enter().map(|request| request.folder).as_deref(),
        Some(r"C:\")
    );
}

/// The explorer of the tests of the filter: in `C:\x`, two folders and
/// four files, one of them hidden, none selected yet but the first one.
fn filtering() -> Explorer {
    showing(
        r"C:\x",
        &[
            ("build", FOLDER),
            ("src", FOLDER),
            ("canción.mp3", FILE),
            ("notes.txt", FILE),
            ("Src-old.txt", FILE),
            ("src.bak", hidden(FILE)),
        ],
        false,
    )
}

#[test]
fn a_filter_shows_the_entries_that_match_from_the_best_score_down() {
    let mut explorer = filtering();
    assert!(explorer.select(3));
    assert!(explorer.set_filter("sr"));
    assert_eq!(explorer.filter(), "sr");
    // The same score: the order of the listing, the folders first; and the
    // best one is selected.
    assert_eq!(names(&explorer), ["src", "Src-old.txt"]);
    assert_eq!(selected_name(&explorer), Some("src"));
    assert_eq!(explorer.filtered(), Some((2, 5)));
    assert_eq!(explorer.total(), 5);
    // A better score first: "o" after a sign in "Src-old.txt", and in the
    // middle of a word in the others.
    assert!(explorer.set_filter("o"));
    assert_eq!(
        names(&explorer),
        ["Src-old.txt", "canción.mp3", "notes.txt"]
    );
    assert_eq!(selected_name(&explorer), Some("Src-old.txt"));
    // Without accents nor case.
    assert!(explorer.set_filter("CANCION"));
    assert_eq!(names(&explorer), ["canción.mp3"]);
}

#[test]
fn without_the_filter_the_selected_entry_stays() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("not"));
    assert_eq!(selected_name(&explorer), Some("notes.txt"));
    assert!(explorer.set_filter(""));
    assert_eq!(
        names(&explorer),
        ["build", "src", "canción.mp3", "notes.txt", "Src-old.txt"]
    );
    assert_eq!(selected_name(&explorer), Some("notes.txt"));
    assert_eq!(explorer.filtered(), None);
    assert!(!explorer.set_filter(""));
}

#[test]
fn the_best_entry_is_selected_after_each_change() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("s"));
    assert_eq!(explorer.selected(), Some(0));
    assert!(explorer.select_last());
    assert!(explorer.set_filter("sr"));
    assert_eq!(explorer.selected(), Some(0));
    assert!(explorer.select(1));
    // Another letter that leaves the same entries still selects the best.
    assert!(explorer.set_filter("src"));
    assert_eq!(explorer.selected(), Some(0));
}

#[test]
fn a_filter_of_the_same_letters_changes_nothing() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("sr"));
    assert!(explorer.select(1));
    // Other case, and an accent apart: the same query.
    assert!(!explorer.set_filter("SR"));
    assert!(!explorer.set_filter("SR\u{301}"));
    assert_eq!(explorer.filter(), "SR\u{301}");
    assert_eq!(explorer.selected(), Some(1));
}

#[test]
fn a_filter_that_nothing_matches_shows_nothing() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("zzz"));
    assert!(explorer.is_empty());
    assert_eq!(explorer.selected(), None);
    assert_eq!(explorer.filtered(), Some((0, 5)));
    assert_eq!(explorer.total(), 5);
    assert!(!explorer.select_by(1));
    assert!(!explorer.select_first());
    assert_eq!(explorer.enter(), None);
    // Back to the entries, the first one selected.
    assert!(explorer.set_filter(""));
    assert_eq!(selected_name(&explorer), Some("build"));
}

#[test]
fn the_hidden_entries_follow_the_filter() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("src"));
    assert_eq!(names(&explorer), ["src", "Src-old.txt"]);
    assert!(explorer.set_show_hidden(true));
    assert_eq!(names(&explorer), ["src", "Src-old.txt", "src.bak"]);
    assert_eq!(explorer.filtered(), Some((3, 6)));
    // The selected entry stays, while it is shown.
    assert!(explorer.select(1));
    assert!(explorer.set_show_hidden(false));
    assert_eq!(selected_name(&explorer), Some("Src-old.txt"));
    assert!(explorer.set_show_hidden(true));
    assert_eq!(selected_name(&explorer), Some("Src-old.txt"));
    // A hidden one that goes away: the best one.
    assert!(explorer.select(2));
    assert!(explorer.set_show_hidden(false));
    assert_eq!(selected_name(&explorer), Some("src"));
}

#[test]
fn the_positions_of_the_letters_of_the_filter() {
    let mut explorer = filtering();
    let mut positions = vec![99];
    assert!(!explorer.positions(0, &mut positions));
    assert!(positions.is_empty());
    assert!(explorer.set_filter("cnc"));
    assert!(explorer.positions(0, &mut positions));
    assert_eq!(positions, [0, 2, 3]);
    assert!(!explorer.positions(1, &mut positions));
    assert!(positions.is_empty());
    assert!(!Explorer::new(false).positions(0, &mut positions));
}

#[test]
fn going_to_another_folder_starts_without_a_filter() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("src"));
    let request = explorer.enter().expect("src");
    assert_eq!(request.folder, r"C:\x\src");
    assert_eq!(explorer.filter(), "");
    // Meanwhile, it shows what it showed, without saying how many pass a
    // filter that is not the one of the folder that it goes to.
    assert_eq!(names(&explorer), ["src", "Src-old.txt"]);
    assert_eq!(explorer.filtered(), None);
    assert!(explorer.listed(request.ticket, Ok(listing(&[("main.rs", FILE)]))));
    assert_eq!(names(&explorer), ["main.rs"]);
    let goes: [fn(&mut Explorer) -> Option<Request>; 2] =
        [Explorer::parent, |explorer| Some(explorer.open(r"C:\y"))];
    for go in goes {
        explorer.set_filter("m");
        assert_eq!(explorer.filter(), "m");
        assert!(go(&mut explorer).is_some());
        assert_eq!(explorer.filter(), "");
    }
    explorer.set_filter("m");
    explorer.open_at(r"C:\x", "src");
    assert_eq!(explorer.filter(), "");
}

#[test]
fn this_pc_selects_the_drive_where_it_was() {
    let mut explorer = showing(r"C:\Users\ana", &[("a", FILE)], false);
    assert!(explorer.set_filter("a"));
    let request = explorer.this_pc().expect("This PC");
    assert_eq!(request.folder, THIS_PC);
    assert_eq!(explorer.filter(), "");
    let drives = [(r"A:\", FOLDER), (r"C:\", FOLDER), (r"D:\", FOLDER)];
    assert!(explorer.listed(request.ticket, Ok(listing(&drives))));
    assert_eq!(selected_name(&explorer), Some(r"C:\"));
    // From This PC, nowhere.
    assert_eq!(explorer.this_pc(), None);
    // From the folder that it goes to, in lower case; from a distribution
    // of WSL, as This PC lists it; and from a share, which This PC does not
    // list, the first drive.
    let roots = [
        (r"A:\", FOLDER),
        (r"C:\", FOLDER),
        (r"D:\", FOLDER),
        (r"\\wsl.localhost\Ubuntu\", FOLDER),
    ];
    for (from, selected) in [
        (r"d:\x", r"D:\"),
        (r"\\wsl$\Ubuntu\home\ana", r"\\wsl.localhost\Ubuntu\"),
        (r"\\server\share\x", r"A:\"),
    ] {
        explorer.open(from);
        let request = explorer.this_pc().expect("This PC");
        assert!(explorer.listed(request.ticket, Ok(listing(&roots))));
        assert_eq!(selected_name(&explorer), Some(selected), "{from}");
    }
    assert_eq!(Explorer::new(false).this_pc(), None);
}

#[test]
fn going_again_to_the_folder_that_it_shows_shows_all_its_entries() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("src"));
    assert!(explorer.select(1));
    explorer.open_at(r"C:\x", "notes.txt");
    assert_eq!(explorer.filter(), "");
    assert_eq!(explorer.len(), 5);
    assert_eq!(selected_name(&explorer), Some("Src-old.txt"));
    assert_eq!(explorer.filtered(), None);
}

#[test]
fn reading_again_keeps_the_filter_and_the_selection() {
    let mut explorer = filtering();
    assert!(explorer.set_filter("t"));
    assert!(explorer.select(1));
    let selected = selected_name(&explorer).map(str::to_owned);
    let request = explorer.refresh().expect("C:\\x");
    assert_eq!(explorer.filter(), "t");
    assert_eq!(explorer.filtered(), Some((explorer.len(), 5)));
    let entries = [
        ("build", FOLDER),
        ("src", FOLDER),
        ("canción.mp3", FILE),
        ("notes.txt", FILE),
        ("Src-old.txt", FILE),
        ("new.txt", FILE),
    ];
    assert!(explorer.listed(request.ticket, Ok(listing(&entries))));
    assert_eq!(explorer.filter(), "t");
    assert_eq!(selected_name(&explorer).map(str::to_owned), selected);
    // While it reads it again, the filter goes on.
    let request = explorer.refresh().expect("C:\\x");
    assert!(explorer.set_filter("tx"));
    assert_eq!(explorer.filtered(), Some((explorer.len(), 6)));
    assert!(explorer.listed(request.ticket, Ok(listing(&entries))));
    assert_eq!(explorer.filter(), "tx");
    // And without the filter, while it reads it again, the entry that it
    // kept selected stays so when the folder comes.
    assert!(explorer.set_filter("not"));
    assert_eq!(selected_name(&explorer), Some("notes.txt"));
    let request = explorer.refresh().expect("C:\\x");
    assert!(explorer.set_filter(""));
    assert_eq!(selected_name(&explorer), Some("notes.txt"));
    assert!(explorer.listed(request.ticket, Ok(listing(&entries))));
    assert_eq!(selected_name(&explorer), Some("notes.txt"));
}

#[test]
fn letters_typed_while_it_reads_another_folder_filter_it_when_it_comes() {
    let mut explorer = showing(r"C:\a\xc", &[("x", FILE)], false);
    let request = explorer.parent().expect("C:\\a");
    // The folder that it shows stays as it was.
    assert!(!explorer.set_filter("c"));
    assert_eq!(names(&explorer), ["x"]);
    assert_eq!(explorer.filtered(), None);
    let entries = [("a0", FOLDER), ("xc", FOLDER), ("c1", FOLDER), ("c2", FILE)];
    assert!(explorer.listed(request.ticket, Ok(listing(&entries))));
    assert_eq!(names(&explorer), ["c1", "c2", "xc"]);
    // The best one, and not the folder where it was.
    assert_eq!(selected_name(&explorer), Some("c1"));
    assert_eq!(explorer.filtered(), Some((3, 4)));
    // Typed and deleted: without letters, the folder where it was is not
    // selected either.
    let mut explorer = showing(r"C:\a\xc", &[("x", FILE)], false);
    let request = explorer.parent().expect("C:\\a");
    assert!(!explorer.set_filter("c"));
    assert!(!explorer.set_filter(""));
    assert!(explorer.listed(request.ticket, Ok(listing(&entries))));
    assert_eq!(selected_name(&explorer), Some("a0"));
}

/// A step of the explorer, for the test of its promises.
#[derive(Clone, Debug)]
enum Step {
    Open(u8),
    Enter,
    Parent,
    Refresh,
    /// The answer to one of the last eight requests, counting back from the
    /// last one, which is the one that the explorer waits for: entries,
    /// hidden or not and folders or not, or a failure.
    Answer {
        back: usize,
        entries: Vec<(bool, bool)>,
        fails: bool,
    },
    Select(usize),
    By(i8),
    First,
    Last,
    Hidden(bool),
    /// One of [`FILTERS`], for the names of the answers, `e0`, `x.e1`, `e2`…
    Filter(usize),
    /// A part of the answer to one of the last three searches below the
    /// folder, counting back from the last one: entries found below, with
    /// their scores, folders or not, and whether a limit stopped it.
    Found {
        back: usize,
        entries: Vec<(i8, bool)>,
        limited: bool,
    },
}

/// The filters of the test of the promises: none, one that all the names
/// match, with a better score at the start than after a sign, a few that
/// some match, and one that none does.
const FILTERS: [&str; 5] = ["", "e", "1", "E2", "z"];

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        (0u8..4).prop_map(Step::Open),
        Just(Step::Enter),
        Just(Step::Parent),
        Just(Step::Refresh),
        (
            0usize..8,
            prop::collection::vec((any::<bool>(), any::<bool>()), 0..6),
            any::<bool>()
        )
            .prop_map(|(back, entries, fails)| Step::Answer {
                back,
                entries,
                fails
            }),
        (0usize..8).prop_map(Step::Select),
        any::<i8>().prop_map(Step::By),
        Just(Step::First),
        Just(Step::Last),
        any::<bool>().prop_map(Step::Hidden),
        (0..FILTERS.len()).prop_map(Step::Filter),
        (
            0usize..3,
            prop::collection::vec((any::<i8>(), any::<bool>()), 0..5),
            any::<bool>()
        )
            .prop_map(|(back, entries, limited)| Step::Found {
                back,
                entries,
                limited
            }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1_000))]

    /// Whatever it is asked, and whatever the answers, the explorer shows
    /// the entries of its listing that it should, among the ones found
    /// below by their scores, selects one of them if it shows any, takes
    /// only the answers that it waits for, asks for a search below when it
    /// should, and says whether the selection changed.
    #[test]
    fn the_explorer_keeps_its_promises(
        show_hidden in any::<bool>(),
        steps in prop::collection::vec(step(), 0..40),
    ) {
        let mut explorer = Explorer::new(show_hidden);
        let mut requests: Vec<Request> = Vec::new();
        let mut searches: Vec<Ticket> = Vec::new();
        let mut order = 0_u32;
        for step in steps {
            let before = explorer.selected();
            match step {
                Step::Open(number) => requests.push(explorer.open(&format!(r"C:\f{number}\g"))),
                Step::Enter => requests.extend(explorer.enter()),
                Step::Parent => requests.extend(explorer.parent()),
                Step::Refresh => requests.extend(explorer.refresh()),
                Step::Answer { back, entries, fails } => {
                    if let Some(request) = requests.iter().rev().nth(back % requests.len().max(1)).cloned() {
                        let waited = explorer.reading().map(|waited| waited.ticket) == Some(request.ticket);
                        let answer = if fails {
                            Err("It failed.".to_owned())
                        } else {
                            let mut listing = Listing::new();
                            for (place, (hidden, folder)) in entries.into_iter().enumerate() {
                                let name = if place % 2 == 0 { format!("e{place}") } else { format!("x.e{place}") };
                                listing.push(&name, Kind { folder, hidden, ..FILE });
                            }
                            Ok(listing)
                        };
                        prop_assert_eq!(explorer.listed(request.ticket, answer), waited);
                        if waited {
                            prop_assert_eq!(explorer.folder(), Some(request.folder.as_str()));
                            prop_assert_eq!(explorer.reading(), None);
                        }
                    }
                }
                Step::Select(index) => {
                    let changed = explorer.select(index);
                    prop_assert_eq!(changed, explorer.selected() != before);
                }
                Step::By(delta) => {
                    let changed = explorer.select_by(isize::from(delta));
                    prop_assert_eq!(changed, explorer.selected() != before);
                }
                Step::First => {
                    let changed = explorer.select_first();
                    prop_assert_eq!(changed, explorer.selected() != before);
                }
                Step::Last => {
                    let changed = explorer.select_last();
                    prop_assert_eq!(changed, explorer.selected() != before);
                }
                Step::Hidden(show) => {
                    explorer.set_show_hidden(show);
                    prop_assert_eq!(explorer.show_hidden(), show);
                }
                Step::Filter(index) => {
                    explorer.set_filter(FILTERS[index]);
                    prop_assert_eq!(explorer.filter(), FILTERS[index]);
                }
                Step::Found { back, entries, limited } => {
                    if let Some(&ticket) = searches.iter().rev().nth(back % searches.len().max(1)) {
                        let current = explorer.search().map(|search| search.ticket) == Some(ticket);
                        let found: Vec<Found> = entries
                            .into_iter()
                            .map(|(score, folder)| {
                                order += 1;
                                let depth = u16::try_from(1 + order % 3).unwrap();
                                let kind = Kind { folder, ..FILE };
                                found(&format!(r"d{order}\e{order}"), kind, depth, order, i32::from(score))
                            })
                            .collect();
                        let progress = if limited { Progress::Limited } else { Progress::Searching };
                        let walked = order as usize;
                        let batch = Batch { ticket, found, searched: walked * 2, matched: walked, progress };
                        let changed = explorer.found(batch);
                        if !current {
                            prop_assert_eq!(changed, Change::Nothing);
                        }
                    }
                }
            }
            if let Some(search) = explorer.search()
                && searches.last() != Some(&search.ticket)
            {
                searches.push(search.ticket);
            }
            let len = explorer.len();
            prop_assert_eq!(explorer.entries().count(), len);
            prop_assert_eq!(explorer.selected().is_some(), len > 0);
            prop_assert!(explorer.selected().is_none_or(|selected| selected < len));
            if let Some(shown) = &explorer.shown {
                // The entries that pass the filter of what it shows, from
                // the best score down, the same ones in their order.
                let mut matcher = Matcher::new();
                let mut expected: Vec<(i32, &str)> = shown
                    .listing
                    .iter()
                    .filter(|entry| explorer.show_hidden() || !entry.kind.hidden)
                    .filter_map(|entry| {
                        matcher.score(&shown.query, entry.name).map(|score| (score, entry.name))
                    })
                    .collect();
                expected.sort_by_key(|&(score, _)| Reverse(score));
                let expected: Vec<&str> = expected.into_iter().map(|(_, name)| name).collect();
                let here: Vec<&str> = explorer
                    .entries()
                    .filter(|entry| entry.folder.is_empty())
                    .map(|entry| entry.name)
                    .collect();
                prop_assert_eq!(here, expected);
                // Among them, the ones found below, at most the best KEPT,
                // and never one before a better one, nor one found below
                // before one of the folder with the same score.
                prop_assert!(explorer.entries().filter(|entry| !entry.folder.is_empty()).count() <= KEPT);
                if !shown.query.is_empty() {
                    let scores: Vec<(i32, bool)> = shown
                        .visible
                        .iter()
                        .map(|&item| match item {
                            Item::Here(place) => {
                                let name = shown.listing.get(place as usize).expect("an entry").name;
                                (matcher.score(&shown.query, name).expect("a match"), false)
                            }
                            Item::Below(index) => {
                                let below = shown.below.as_ref().expect("a search");
                                (below.found[index as usize].score, true)
                            }
                        })
                        .collect();
                    for pair in scores.windows(2) {
                        prop_assert!(pair[0].0 > pair[1].0 || (pair[0].0 == pair[1].0 && (!pair[0].1 || pair[1].1)));
                    }
                }
                let other = explorer
                    .reading()
                    .is_some_and(|request| request.folder != shown.folder);
                let (searched, matched) = shown
                    .below
                    .as_ref()
                    .map_or((0, 0), |below| (below.searched, below.matched));
                prop_assert_eq!(
                    explorer.filtered(),
                    (!shown.query.is_empty() && !other)
                        .then_some((shown.here.len() + matched, explorer.total() + searched))
                );
                prop_assert_eq!(
                    explorer.search().is_some(),
                    !shown.query.is_empty() && !other && shown.folder != THIS_PC && shown.failure.is_none()
                );
                if !other {
                    prop_assert_eq!(&shown.query, &Query::new(explorer.filter()));
                }
            }
            prop_assert_eq!(
                explorer.target(),
                explorer.reading().map(|request| request.folder.as_str()).or(explorer.folder())
            );
        }
    }
}

/// An entry found below the folder, at `path`, `depth` folders down, the
/// `order`-th of the walk, with `score`.
fn found(path: &str, kind: Kind, depth: u16, order: u32, score: i32) -> Found {
    Found {
        path: path.to_owned(),
        name: path.rfind('\\').map_or(0, |separator| separator + 1),
        kind,
        depth,
        order,
        score,
    }
}

/// A part of the answer to the search of `explorer`, with `found`.
fn batch(
    explorer: &Explorer,
    found: Vec<Found>,
    searched: usize,
    matched: usize,
    progress: Progress,
) -> Batch {
    Batch {
        ticket: explorer.search().expect("a search").ticket,
        found,
        searched,
        matched,
        progress,
    }
}

/// The entries that `explorer` shows, with the folders of the ones found
/// below, as `src\mod.rs`.
fn paths(explorer: &Explorer) -> Vec<String> {
    explorer
        .entries()
        .map(|entry| {
            if entry.folder.is_empty() {
                entry.name.to_owned()
            } else {
                format!(r"{}\{}", entry.folder, entry.name)
            }
        })
        .collect()
}

fn score(filter: &str, name: &str) -> i32 {
    Matcher::new()
        .score(&Query::new(filter), name)
        .expect("a match")
}

#[test]
fn a_filter_asks_for_a_search_below_the_folder() {
    let mut explorer = showing(r"C:\src", &[("meiga", FOLDER), ("notes.txt", FILE)], false);
    assert_eq!(explorer.search(), None);
    explorer.set_filter("me");
    let search = explorer.search().expect("a search").clone();
    assert_eq!(search.folder, r"C:\src");
    assert_eq!(search.filter, "me");
    assert!(!search.show_hidden);
    assert_ne!(search.ticket, search.reading);
    // Another letter is another search, below the same reading.
    explorer.set_filter("mei");
    let next = explorer.search().expect("a search").clone();
    assert_ne!(next.ticket, search.ticket);
    assert_eq!(next.reading, search.reading);
    assert_eq!(next.filter, "mei");
    // The same letters in upper case are the same filter.
    explorer.set_filter("MEI");
    assert_eq!(
        explorer.search().map(|search| search.ticket),
        Some(next.ticket)
    );
    // Without letters, none.
    explorer.set_filter("");
    assert_eq!(explorer.search(), None);
    assert_eq!(explorer.progress(), None);
}

#[test]
fn there_is_no_search_below_this_pc_nor_below_a_folder_that_could_not_be_read() {
    let mut explorer = showing(THIS_PC, &[(r"C:\", FOLDER), (r"D:\", FOLDER)], false);
    explorer.set_filter("c");
    assert_eq!(explorer.search(), None);
    assert_eq!(explorer.filtered(), Some((1, 2)));
    assert_eq!(explorer.progress(), None);
    let mut explorer = Explorer::new(false);
    let request = explorer.open(r"C:\locked");
    explorer.listed(request.ticket, Err("Access is denied.".to_owned()));
    explorer.set_filter("a");
    assert_eq!(explorer.search(), None);
}

#[test]
fn reading_the_folder_again_or_the_hidden_entries_search_again() {
    let mut explorer = showing(r"C:\src", &[("meiga", FOLDER)], false);
    explorer.set_filter("m");
    let first = explorer.search().expect("a search").clone();
    // While it reads the same folder again, it goes on searching below it.
    let request = explorer.refresh().expect("a request");
    assert_eq!(explorer.search(), Some(&first));
    explorer.listed(request.ticket, Ok(listing(&[("meiga", FOLDER)])));
    let again = explorer.search().expect("a search").clone();
    assert_eq!(again.reading, request.ticket);
    assert_ne!(again.ticket, first.ticket);
    assert_eq!(again.filter, "m");
    // With the hidden entries, another search, which counts them.
    explorer.set_show_hidden(true);
    let hidden = explorer.search().expect("a search");
    assert!(hidden.show_hidden);
    assert_ne!(hidden.ticket, again.ticket);
}

#[test]
fn showing_the_hidden_entries_drops_the_ones_found_below() {
    let hidden = Kind {
        hidden: true,
        ..FILE
    };
    let mut explorer = showing(r"C:\src", &[("meiga", FOLDER), (".meiga", hidden)], false);
    explorer.set_filter("meiga");
    let below = vec![found(
        r"sub\meiga.txt",
        FILE,
        1,
        0,
        score("meiga", "meiga.txt"),
    )];
    assert_eq!(
        explorer.found(batch(&explorer, below, 1, 1, Progress::Done)),
        Change::Entries
    );
    assert_eq!(paths(&explorer), ["meiga", r"sub\meiga.txt"]);
    // As many entries, but others.
    assert!(explorer.set_show_hidden(true));
    assert_eq!(paths(&explorer), ["meiga", ".meiga"]);
}

#[test]
fn without_letters_the_folder_on_the_way_to_an_entry_found_below_is_selected() {
    let mut explorer = showing(
        r"C:\src",
        &[("alpha", FOLDER), ("beta", FOLDER), ("notes", FILE)],
        false,
    );
    explorer.set_filter("info");
    let below = vec![found(
        r"beta\deep\info.log",
        FILE,
        2,
        0,
        score("info", "info.log"),
    )];
    explorer.found(batch(&explorer, below, 3, 1, Progress::Done));
    assert_eq!(selected_name(&explorer), Some("info.log"));
    explorer.set_filter("");
    assert_eq!(selected_name(&explorer), Some("beta"));
}

#[test]
fn reading_again_keeps_the_entry_that_the_user_selected_while_the_search_comes_again() {
    let entries = [("main.rs", FILE), ("mod.rs", FILE)];
    let mut explorer = showing(r"C:\src", &entries, false);
    explorer.set_filter("m");
    assert_eq!(selected_name(&explorer), Some("main.rs"));
    assert!(explorer.select_by(1));
    let request = explorer.refresh().expect("a request");
    explorer.listed(request.ticket, Ok(listing(&entries)));
    assert_eq!(selected_name(&explorer), Some("mod.rs"));
    // The entries found below come again, and the selection stays.
    let better = vec![found(r"a\m", FILE, 1, 0, score("m", "main.rs") + 10)];
    explorer.found(batch(&explorer, better, 1, 1, Progress::Done));
    assert_eq!(selected_name(&explorer), Some("mod.rs"));
}

#[test]
fn showing_the_hidden_entries_follows_the_best_one_if_the_selected_one_goes() {
    let mut explorer = showing(r"C:\src", &[("model", FOLDER)], false);
    explorer.set_filter("mod");
    let below = vec![found(r"a\mod.rs", FILE, 1, 0, score("mod", "mod.rs"))];
    explorer.found(batch(&explorer, below, 1, 1, Progress::Searching));
    let index = paths(&explorer)
        .iter()
        .position(|path| path == r"a\mod.rs")
        .unwrap();
    assert!(explorer.select(index));
    // The entry found below goes with its search: the best one is selected,
    // and followed while the next search finds a better one.
    explorer.set_show_hidden(true);
    assert_eq!(selected_name(&explorer), Some("model"));
    let better = vec![found(r"b\mod", FOLDER, 1, 0, score("mod", "model") + 10)];
    explorer.found(batch(&explorer, better, 1, 1, Progress::Done));
    assert_eq!(selected_name(&explorer), Some("mod"));
}

#[test]
fn going_to_another_folder_stops_the_search() {
    let mut explorer = showing(r"C:\src", &[("meiga", FOLDER), ("notes", FOLDER)], false);
    explorer.set_filter("me");
    let ticket = explorer.search().expect("a search").ticket;
    let request = explorer.enter().expect("a request");
    // It waits for another folder: no search, nor counts, and the parts of
    // the answer to the one before, which may still come, are dropped.
    assert_eq!(explorer.search(), None);
    assert_eq!(explorer.filtered(), None);
    let late = Batch {
        ticket,
        found: vec![found(r"a\meiga", FOLDER, 1, 0, 40)],
        searched: 5,
        matched: 1,
        progress: Progress::Done,
    };
    assert_eq!(explorer.found(late), Change::Nothing);
    assert_eq!(names(&explorer), ["meiga"]);
    explorer.listed(request.ticket, Ok(listing(&[("crates", FOLDER)])));
    assert_eq!(explorer.search(), None);
}

#[test]
fn the_entries_found_below_go_among_the_ones_of_the_folder_by_their_scores() {
    let mut explorer = showing(r"C:\src", &[("mod.rs", FILE), ("model", FOLDER)], false);
    explorer.set_filter("mod");
    let here = score("mod", "mod.rs");
    assert_eq!(score("mod", "model"), here);
    let found = vec![
        // The same score as the ones of the folder: after them, the less
        // deep first, and then the first that came.
        found(r"b\c\mod.rs", FILE, 2, 0, here),
        found(r"c\mod.rs", FILE, 1, 2, here),
        found(r"a\mod.rs", FILE, 1, 1, here),
        // Better than all, and worse than all.
        found(r"a\b\mod", FOLDER, 2, 3, here + 10),
        found(r"x\m_o_d", FILE, 1, 4, here - 30),
    ];
    assert_eq!(
        explorer.found(batch(&explorer, found, 40, 5, Progress::Searching)),
        Change::Entries
    );
    assert_eq!(
        paths(&explorer),
        [
            r"a\b\mod",
            "mod.rs",
            "model",
            r"a\mod.rs",
            r"c\mod.rs",
            r"b\c\mod.rs",
            r"x\m_o_d",
        ]
    );
    // The entries found below have their folders, and the best one is
    // selected.
    assert_eq!(
        explorer
            .get(0)
            .map(|entry| (entry.name, entry.folder, entry.kind)),
        Some(("mod", r"a\b", FOLDER))
    );
    assert_eq!(explorer.selected(), Some(0));
    // The counts: the two of the folder and the five found below, of the
    // two of the folder and the forty below.
    assert_eq!(explorer.filtered(), Some((7, 42)));
    assert_eq!(explorer.progress(), Some(Progress::Searching));
    // The letters of the filter go in the name.
    let mut positions = Vec::new();
    assert!(explorer.positions(3, &mut positions));
    assert_eq!(positions, [0, 1, 2]);
}

#[test]
fn only_the_answer_to_the_last_search_counts() {
    let mut explorer = showing(r"C:\src", &[("notes", FOLDER)], false);
    explorer.set_filter("m");
    let old = explorer.search().expect("a search").ticket;
    explorer.set_filter("mo");
    let stale = Batch {
        ticket: old,
        found: vec![found(r"a\mod.rs", FILE, 1, 0, 50)],
        searched: 10,
        matched: 1,
        progress: Progress::Done,
    };
    assert_eq!(explorer.found(stale.clone()), Change::Nothing);
    assert_eq!(explorer.len(), 0);
    assert_eq!(explorer.filtered(), Some((0, 1)));
    // Nor without a filter.
    explorer.set_filter("");
    assert_eq!(explorer.found(stale), Change::Nothing);
    assert_eq!(explorer.len(), 1);
}

#[test]
fn a_part_without_entries_changes_only_the_counts() {
    let mut explorer = showing(r"C:\src", &[("notes", FOLDER)], false);
    explorer.set_filter("x");
    let searching = batch(&explorer, vec![], 100, 0, Progress::Searching);
    assert_eq!(explorer.found(searching.clone()), Change::Counts);
    assert_eq!(explorer.filtered(), Some((0, 101)));
    assert_eq!(explorer.found(searching), Change::Nothing);
    let limited = batch(&explorer, vec![], 100, 0, Progress::Limited);
    assert_eq!(explorer.found(limited), Change::Counts);
    assert_eq!(explorer.progress(), Some(Progress::Limited));
}

#[test]
fn it_keeps_the_best_entries_found_below() {
    let mut explorer = showing(r"C:\src", &[], false);
    explorer.set_filter("a");
    let count = u32::try_from(KEPT).unwrap() + 10;
    let many: Vec<Found> = (0..count)
        .map(|order| {
            let score = i32::try_from(order).unwrap();
            found(&format!(r"d\a{order}"), FILE, 1, order, score)
        })
        .collect();
    assert_eq!(
        explorer.found(batch(&explorer, many, 5000, 1010, Progress::Done)),
        Change::Entries
    );
    assert_eq!(explorer.len(), KEPT);
    // The best first: the last ones of the walk, which score the most.
    assert_eq!(
        explorer.get(0).map(|entry| entry.name.to_owned()),
        Some(format!("a{}", count - 1))
    );
    assert_eq!(
        explorer.get(KEPT - 1).map(|entry| entry.name.to_owned()),
        Some("a10".to_owned())
    );
    // One worse than all the kept ones is left out, but counted; a better
    // one goes in, first.
    let worse = vec![found(r"d\worse", FILE, 1, 2000, 0)];
    assert_eq!(
        explorer.found(batch(&explorer, worse, 5001, 1011, Progress::Done)),
        Change::Counts
    );
    assert_eq!(explorer.len(), KEPT);
    assert!(!paths(&explorer).contains(&r"d\worse".to_owned()));
    let best = vec![found(r"d\best", FILE, 1, 2001, 10_000)];
    assert_eq!(
        explorer.found(batch(&explorer, best, 5002, 1012, Progress::Done)),
        Change::Entries
    );
    assert_eq!(explorer.len(), KEPT);
    assert_eq!(explorer.get(0).map(|entry| entry.name), Some("best"));
    assert_eq!(explorer.filtered(), Some((1012, 5002)));
}

#[test]
fn the_best_entry_stays_selected_until_the_user_moves_the_selection() {
    let mut explorer = showing(r"C:\src", &[("main.rs", FILE)], false);
    explorer.set_filter("main");
    let here = score("main", "main.rs");
    // A better one comes: it is the one selected.
    let better = vec![found(r"a\main", FOLDER, 1, 0, here + 1)];
    explorer.found(batch(&explorer, better, 10, 1, Progress::Searching));
    assert_eq!(explorer.selected(), Some(0));
    assert_eq!(
        explorer.selected_entry().map(|entry| entry.folder),
        Some("a")
    );
    // The user selects main.rs: it stays selected while better ones come.
    assert!(explorer.select(1));
    let more = vec![found(r"b\main", FOLDER, 1, 1, here + 2)];
    explorer.found(batch(&explorer, more, 20, 2, Progress::Searching));
    assert_eq!(explorer.selected(), Some(2));
    assert_eq!(
        explorer
            .selected_entry()
            .map(|entry| (entry.name, entry.folder)),
        Some(("main.rs", ""))
    );
    // And one found below, by its path.
    assert!(explorer.select(1));
    let even = vec![found(r"c\main", FOLDER, 1, 2, here + 3)];
    explorer.found(batch(&explorer, even, 30, 3, Progress::Done));
    assert_eq!(explorer.selected(), Some(2));
    assert_eq!(
        explorer
            .selected_entry()
            .map(|entry| (entry.name, entry.folder)),
        Some(("main", "a"))
    );
    // Another letter: the best one again.
    explorer.set_filter("mai");
    assert_eq!(explorer.selected(), Some(0));
}

#[test]
fn a_selected_entry_that_is_no_longer_kept_gives_way_to_the_best_one() {
    let mut explorer = showing(r"C:\src", &[], false);
    explorer.set_filter("a");
    let two = vec![found(r"d\a", FILE, 1, 0, 2), found(r"d\b", FILE, 1, 1, 1)];
    explorer.found(batch(&explorer, two, 2, 2, Progress::Searching));
    assert!(explorer.select(1));
    let better: Vec<Found> = (0..u32::try_from(KEPT).unwrap())
        .map(|order| found(&format!(r"e\a{order}"), FILE, 1, order + 2, 5))
        .collect();
    explorer.found(batch(&explorer, better, 1002, 1002, Progress::Searching));
    assert_eq!(explorer.selected(), Some(0));
    // From then on, it follows the best one.
    let top = vec![found(r"f\top", FILE, 1, 2000, 9)];
    explorer.found(batch(&explorer, top, 1003, 1003, Progress::Done));
    assert_eq!(
        explorer.selected_entry().map(|entry| entry.name),
        Some("top")
    );
}

#[test]
fn enter_goes_into_a_folder_found_below_or_to_the_folder_of_a_file() {
    let entries = || {
        vec![
            found(r"crates\explorer", FOLDER, 1, 0, 50),
            found(r"crates\explorer\mod.rs", FILE, 2, 1, 40),
            found(
                "crates\\a\\\u{FFFD}",
                Kind {
                    lossy: true,
                    ..FOLDER
                },
                2,
                2,
                30,
            ),
        ]
    };
    let mut explorer = showing(r"C:\src", &[], false);
    explorer.set_filter("mod");
    explorer.found(batch(&explorer, entries(), 10, 3, Progress::Done));
    assert_eq!(
        explorer.selected_path().as_deref(),
        Some(r"C:\src\crates\explorer")
    );
    let request = explorer.enter().expect("a request");
    assert_eq!(request.folder, r"C:\src\crates\explorer");
    assert_eq!(explorer.filter(), "");
    explorer.listed(request.ticket, Ok(listing(&[("mod.rs", FILE)])));
    assert_eq!(selected_name(&explorer), Some("mod.rs"));

    // A file: its folder, with it selected.
    let mut explorer = showing(r"C:\src", &[], false);
    explorer.set_filter("mod");
    explorer.found(batch(&explorer, entries(), 10, 3, Progress::Done));
    assert!(explorer.select(1));
    assert_eq!(
        explorer.selected_path().as_deref(),
        Some(r"C:\src\crates\explorer\mod.rs")
    );
    let request = explorer.enter().expect("a request");
    assert_eq!(request.folder, r"C:\src\crates\explorer");
    assert_eq!(explorer.filter(), "");
    explorer.listed(
        request.ticket,
        Ok(listing(&[("lib.rs", FILE), ("mod.rs", FILE)])),
    );
    assert_eq!(selected_name(&explorer), Some("mod.rs"));

    // One whose name is not valid UTF-16 cannot be opened.
    let mut explorer = showing(r"C:\src", &[], false);
    explorer.set_filter("mod");
    explorer.found(batch(&explorer, entries(), 10, 3, Progress::Done));
    assert!(explorer.select(2));
    assert_eq!(explorer.selected_path(), None);
    assert_eq!(explorer.enter(), None);
}

#[test]
fn reading_again_with_an_entry_found_below_selected_selects_the_best() {
    let mut explorer = showing(r"C:\src", &[("main.rs", FILE)], false);
    explorer.set_filter("main");
    let below = vec![found(r"a\main", FOLDER, 1, 0, score("main", "main.rs") + 1)];
    explorer.found(batch(&explorer, below, 10, 1, Progress::Done));
    assert_eq!(
        explorer.selected_entry().map(|entry| entry.folder),
        Some("a")
    );
    // Selected by the user too.
    assert!(!explorer.select(0));
    // Its name is not one of the folder: F5 does not look for it there,
    // and selects the best one, also if the folder has one with that name.
    let request = explorer.refresh().expect("a request");
    explorer.listed(
        request.ticket,
        Ok(listing(&[("main.rs", FILE), ("main", FILE)])),
    );
    assert_eq!(score("main", "main"), score("main", "main.rs"));
    assert_eq!(explorer.selected(), Some(0));
    assert_eq!(selected_name(&explorer), Some("main.rs"));
    // And the selection follows the best one again.
    let better = vec![found(r"b\main", FOLDER, 1, 0, score("main", "main.rs") + 2)];
    explorer.found(batch(&explorer, better, 10, 1, Progress::Done));
    assert_eq!(
        explorer.selected_entry().map(|entry| entry.folder),
        Some("b")
    );
}

#[test]
fn showing_the_hidden_entries_does_not_keep_the_folder_on_the_way_to_the_selected_entry() {
    let mut explorer = showing(r"C:\src", &[("model", FOLDER), ("mods", FOLDER)], false);
    explorer.set_filter("mod");
    let below = vec![found(r"mods\mod.rs", FILE, 1, 0, score("mod", "mod.rs"))];
    explorer.found(batch(&explorer, below, 1, 1, Progress::Searching));
    let index = paths(&explorer)
        .iter()
        .position(|path| path == r"mods\mod.rs")
        .unwrap();
    assert!(explorer.select(index));
    // Ctrl+H: the folder on the way, mods, matches, but the user did not
    // select it: the selection follows the best one.
    explorer.set_show_hidden(true);
    let better = vec![found(r"b\mod", FOLDER, 1, 0, score("mod", "model") + 10)];
    explorer.found(batch(&explorer, better, 1, 1, Progress::Done));
    assert_eq!(selected_name(&explorer), Some("mod"));
}
