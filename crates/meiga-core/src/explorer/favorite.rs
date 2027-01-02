//! The favourite folders (subphase 11.1, ADR 0070): the ones that the user
//! wants at hand, above the entries of the explorer and in the menu of the
//! profiles, where a click opens a tab in each one.
//!
//! `config.toml` has them, in `favorites` in `[explorer]`, as the user writes
//! them, or as the star of the explorer does: whole paths of Windows, which can
//! start with a `%NAME%` variable, or with `~`, the home folder. The ones
//! whose variables this computer does not have are left out, without a
//! problem, as the profiles without their shell: the same file can go to
//! several computers.

use crate::config::edit::{Edit, Effect, Place};
use crate::environment::Environment;
use crate::explorer::path;
use crate::prompt;
use crate::term::Folder;
use crate::wsl;

/// Where `config.toml` has the favourites.
const PLACE: Place = Place::In("explorer", "favorites");

/// A favourite folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Favorite {
    /// Its path, as the explorer keeps it ([`path::normalize`]).
    path: String,
    /// The path of the folder that has it, from `~` if it is in the home one.
    parent: String,
    /// As `config.toml` writes it, each time that it has it.
    texts: Vec<String>,
}

impl Favorite {
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The last part of its path, or all of it if it is a root.
    pub fn name(&self) -> &str {
        path::parent(&self.path).map_or(&self.path, |(_, name)| name)
    }

    /// The path of the folder that has it, from `~` for the home folder, as the
    /// tabs show theirs: what tells it from another one of the same name.
    /// Empty for a root.
    pub fn parent(&self) -> &str {
        &self.parent
    }
}

/// The favourites, in the order of `config.toml`, each folder once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Favorites {
    list: Vec<Favorite>,
}

impl Favorites {
    /// The ones that `config.toml` writes as `texts`, with `home` as the home
    /// folder, and the variables of `environment`.
    pub fn new(texts: &[String], home: Option<&str>, environment: &Environment) -> Self {
        let mut favorites = Self::default();
        for text in texts {
            let Some(path) = whole(text, home, environment) else {
                continue;
            };
            if let Some(index) = favorites.index_of(&path) {
                favorites.list[index].texts.push(text.clone());
                continue;
            }
            let parent = path::parent(&path).map_or_else(String::new, |(parent, _)| {
                Folder::Windows(parent.to_owned()).path(home)
            });
            favorites.list.push(Favorite {
                path,
                parent,
                texts: vec![text.clone()],
            });
        }
        favorites
    }

    pub fn list(&self) -> &[Favorite] {
        &self.list
    }

    /// Whether `folder`, a path of the explorer, is one of them.
    pub fn has(&self, folder: &str) -> bool {
        self.index_of(folder).is_some()
    }

    /// What the star of `folder`, a path of the explorer, writes in
    /// `config.toml`: it is the last of the favourites from then on, or none
    /// of them if it is one already.
    pub fn toggle(&self, folder: &str) -> Vec<Edit> {
        let edit = |effect| Edit {
            place: PLACE,
            effect,
        };
        match self.index_of(folder) {
            Some(index) => {
                let texts = self.list[index].texts.iter();
                texts.map(|text| edit(Effect::Take(text.clone()))).collect()
            }
            None => vec![edit(Effect::Add(folder.to_owned()))],
        }
    }

    fn index_of(&self, folder: &str) -> Option<usize> {
        self.list
            .iter()
            .position(|favorite| same(&favorite.path, folder))
    }
}

/// Whether `text`, of `config.toml`, can be the path of a favourite: a whole
/// one, or one that starts with a variable or with the home folder, which are
/// known later; without the characters that no path of Windows has.
pub fn is_path(text: &str) -> bool {
    let starts_later = text.starts_with('%') || after_home(text).is_some();
    is_folder(&path::normalize(text)) || starts_later && is_possible(text)
}

/// The path of the folder that `text`, of `config.toml`, writes, if it is
/// whole once its variables and the home folder are in their places.
fn whole(text: &str, home: Option<&str>, environment: &Environment) -> Option<String> {
    let text = environment.expand(text);
    let text = match after_home(&text) {
        Some(rest) => format!("{}{rest}", home?),
        None => text,
    };
    let path = path::normalize(&text);
    is_folder(&path).then_some(path)
}

/// What `text` has after `~`, if it is the home folder, or a folder in it.
fn after_home(text: &str) -> Option<&str> {
    text.strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with(['\\', '/']))
}

/// Whether `path`, normalized, can be the one of a folder: on a drive, or on
/// the network, and not on the drive where meiga happens to be.
fn is_folder(path: &str) -> bool {
    path::root_len(path) > 1 && is_possible(path)
}

fn is_possible(path: &str) -> bool {
    prompt::possible(path) && !path.contains(char::is_control)
}

/// Whether `a` and `b`, paths of the explorer, are the same folder: Windows
/// does not tell capital letters from small ones, but Linux does, in the
/// folders of WSL.
fn same(a: &str, b: &str) -> bool {
    let (root, rest) = a.split_at(path::root_len(a));
    let (other_root, other_rest) = b.split_at(path::root_len(b));
    let root_of = path::this_pc_name;
    let is_rest_same = if wsl::is_wsl(root) {
        rest == other_rest
    } else {
        same_name(rest, other_rest)
    };
    is_rest_same && same_name(&root_of(root), &root_of(other_root))
}

/// Whether `a` and `b` are the same for Windows, which compares one character
/// with another, in capital letters: `ß` stays as it is, and is not `SS`.
fn same_name(a: &str, b: &str) -> bool {
    let upper = |c: char| {
        let mut upper = c.to_uppercase();
        match (upper.next(), upper.next()) {
            (Some(one), None) => one,
            _ => c,
        }
    };
    a.chars().map(upper).eq(b.chars().map(upper))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::edit::apply;
    use crate::config::parse;

    const HOME: Option<&str> = Some(r"C:\Users\ana");

    fn environment() -> Environment {
        let mut environment = Environment::default();
        environment.set("USERPROFILE", r"C:\Users\ana");
        environment.set("SRC", r"D:\src\");
        environment
    }

    /// The favourites that a file with these texts has.
    fn favorites(texts: &[&str]) -> Favorites {
        let texts: Vec<String> = texts.iter().map(|&text| text.to_owned()).collect();
        Favorites::new(&texts, HOME, &environment())
    }

    fn paths(favorites: &Favorites) -> Vec<&str> {
        favorites.list().iter().map(Favorite::path).collect()
    }

    #[test]
    fn they_are_whole_paths_with_their_variables_and_the_home_folder() {
        assert_eq!(
            paths(&favorites(&[
                r"C:\src\meiga",
                "d:/music/",
                "C:",
                "~",
                r"~\docs",
                "~/Música",
                r"%userprofile%\Desktop",
                "%SRC%x",
                r"\\server\share\docs",
                r"\\wsl.localhost\Ubuntu\home\ana",
            ])),
            [
                r"C:\src\meiga",
                r"d:\music",
                r"C:\",
                r"C:\Users\ana",
                r"C:\Users\ana\docs",
                r"C:\Users\ana\Música",
                r"C:\Users\ana\Desktop",
                r"D:\src\x",
                r"\\server\share\docs",
                r"\\wsl.localhost\Ubuntu\home\ana",
            ]
        );
        // The ones that are not whole here are left out, as the home folder if
        // Windows gives none.
        let others = [r"%NONE%\x", "%SRC", "~x", "src", r"\src", "/home/ana", ""];
        assert_eq!(paths(&favorites(&others)), [""; 0]);
        let home = Favorites::new(&["~".to_owned()], None, &environment());
        assert_eq!(home, Favorites::default());
    }

    #[test]
    fn the_file_can_have_the_paths_that_are_whole_once_they_expand() {
        for text in [
            r"C:\src",
            "C:/src",
            "c:",
            "~",
            r"~\docs",
            "~/docs",
            "%SRC%",
            r"%NONE%\x",
            r"\\server\share",
            r"\\?\C:\src",
            r"\\wsl$\Ubuntu\home",
        ] {
            assert!(is_path(text), "{text}");
        }
        for text in [
            "",
            "src",
            r".\src",
            r"..\src",
            r"\src",
            "/home/ana",
            "~ana",
            r"C:\a|b",
            r"~\a?",
            "%SRC%\"",
            "C:\\a\tb",
            "~\\a\n",
        ] {
            assert!(!is_path(text), "{text:?}");
        }
    }

    #[test]
    fn each_one_has_its_name_and_the_folder_that_has_it() {
        let all = favorites(&[
            r"C:\Users\ana\src\meiga",
            "~/docs",
            "~",
            r"D:\src",
            r"D:\",
            r"\\server\share\",
            r"\\wsl.localhost\Ubuntu\home\ana",
        ]);
        let shown: Vec<(&str, &str)> = all
            .list()
            .iter()
            .map(|favorite| (favorite.name(), favorite.parent()))
            .collect();
        assert_eq!(
            shown,
            [
                ("meiga", r"~\src"),
                ("docs", "~"),
                ("ana", r"C:\Users"),
                ("src", r"D:\"),
                (r"D:\", ""),
                (r"\\server\share\", ""),
                ("ana", r"\\wsl.localhost\Ubuntu\home"),
            ]
        );
    }

    #[test]
    fn a_folder_is_one_of_them_as_windows_or_linux_compare_it() {
        let all = favorites(&[
            r"C:\Src\Música",
            r"C:\straße",
            r"\\Server\Cançóns\x",
            r"\\wsl$\Ubuntu\home\ana",
        ]);
        for folder in [
            r"C:\Src\Música",
            r"c:\src\MÚSICA",
            r"\\server\CANÇÓNS\X",
            // The same distribution, by its two servers.
            r"\\wsl.localhost\ubuntu\home\ana",
        ] {
            assert!(all.has(folder), "{folder}");
        }
        for folder in [
            r"C:\Src",
            r"C:\Src\Musica",
            r"C:\strasse",
            r"C:\strase",
            r"D:\Src\Música",
            r"\\server\other\x",
            // Linux tells capital letters from small ones.
            r"\\wsl$\Ubuntu\home\Ana",
            r"\\wsl$\Debian\home\ana",
            path::THIS_PC,
        ] {
            assert!(!all.has(folder), "{folder}");
        }
        // Each folder is there once, in its first place.
        let all = favorites(&["~", r"D:\x", r"c:\users\ANA\", "%USERPROFILE%"]);
        assert_eq!(paths(&all), [r"C:\Users\ana", r"D:\x"]);
    }

    #[test]
    fn the_star_puts_a_folder_at_the_end_and_takes_it_away_however_it_is_written() {
        let press = |text: &str, folder: &str| {
            let (config, problems) = parse(text.as_bytes()).unwrap();
            assert_eq!(problems, []);
            let all = Favorites::new(&config.explorer_favorites, HOME, &environment());
            let new = apply(text.as_bytes(), &all.toggle(folder)).unwrap();
            String::from_utf8(new).unwrap()
        };
        let one = "[explorer]\nfavorites = ['~\\docs']\n";
        let two = "[explorer]\nfavorites = ['~\\docs', 'D:\\it''s']\n";
        assert_eq!(
            press("", r"C:\src"),
            "[explorer]\nfavorites = ['C:\\src']\n"
        );
        assert_eq!(
            press(one, r"D:\it's"),
            two.replace("'D:\\it''s'", "\"D:\\\\it's\"")
        );
        assert_eq!(
            press(one, r"c:\USERS\ana\Docs"),
            "[explorer]\nfavorites = []\n"
        );
        // All the times that it is there.
        assert_eq!(
            press(
                "[explorer]\nfavorites = [\n  '~', # home\n  'D:\\x',\n  '%USERPROFILE%',\n]\n",
                r"C:\Users\ana"
            ),
            "[explorer]\nfavorites = [\n  # home\n  'D:\\x',\n]\n"
        );
    }
}
