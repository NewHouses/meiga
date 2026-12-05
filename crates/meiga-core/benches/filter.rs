//! What filtering the entries of a folder costs (ADR 0039): each key that
//! changes the filter has to take less than 16 ms with 5 000 entries, the
//! gate of subphase 5.3: over that budget, it fails, with the exit code 1,
//! also in CI (subphase 5.7).
//!
//! ```text
//! cargo bench -p meiga-core --bench filter -- [--rounds <n>] [<folder>...]
//! ```
//!
//! It filters the entries of a folder of 5 000 that it makes up, with the
//! names of the benchmark of the listing of subphase 5.1 (`meiga-win`), 500
//! folders and 4 500 files, with numbers, accents and upper and lower case;
//! then the ones of the folder of the system (`System32`, of about 5 000
//! entries), and those of the folders given. It does not read the entries:
//! only their names, the folders first, as the explorer has them, but each
//! group in the order in which the folder gives them, which only changes
//! the order of the ones that score the same.
//!
//! Each typing is a few keys, each one a change of the filter: a word with
//! an accent, letter by letter; one letter that most names have; letters
//! that none has; a paste, all at once; and Backspace, letter by letter,
//! from a word to nothing. A key is the filter of the explorer
//! ([`Explorer::set_filter`]), which scores all the names, puts them in
//! order and selects the best one, and where its letters go in the first 60
//! entries, the rows of a tall panel, for the highlight. Each round types
//! each typing once, from its filter; after a round that is not
//! counted, it shows for each typing the median of the rounds, 21 unless
//! `--rounds` says otherwise, of its slowest key, and the lowest and the
//! highest time of that key. The gate is the slowest key of the folder that
//! it makes up.

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use std::{env, fs};

use meiga_core::explorer::{Explorer, Kind, Listing};

const USAGE: &str = "Usage: filter [--rounds <n>] [<folder>...]";

/// The entries of the folder that the benchmark makes up: one in ten, a
/// folder.
const ENTRIES: usize = 5_000;

/// The names of its files, with the number of each one, as in the
/// benchmark of the listing.
const FILES: [&str; 10] = [
    "IMG_{n:04}.jpg",
    "informe {n}.docx",
    "canción {n}.mp3",
    "Árbore_{n}.txt",
    "README{n}.md",
    "data-{n}.json",
    "Foto {n} (copia).png",
    "z{n}.log",
    "época {n}.ods",
    "nota{n}.TXT",
];

/// The rows of a tall panel, whose highlight each key works out.
const ROWS: usize = 60;

/// What the gate of subphase 5.3 allows for each key.
const BUDGET: Duration = Duration::from_millis(16);

/// A typing: the filter that it starts from, and the filters after each of
/// its keys.
struct Typing {
    name: &'static str,
    from: &'static str,
    keys: Vec<String>,
}

/// The filters after each key of typing `text`, letter by letter.
fn letters(text: &str) -> Vec<String> {
    text.char_indices()
        .map(|(at, c)| text[..at + c.len_utf8()].to_owned())
        .collect()
}

fn typings() -> Vec<Typing> {
    let mut backspace = letters("cancion");
    backspace.reverse();
    backspace.remove(0);
    backspace.push(String::new());
    vec![
        Typing {
            name: "canción, letter by letter",
            from: "",
            keys: letters("canción"),
        },
        Typing {
            name: "src",
            from: "",
            keys: letters("src"),
        },
        Typing {
            name: "img_12",
            from: "",
            keys: letters("img_12"),
        },
        Typing {
            name: "notepad",
            from: "",
            keys: letters("notepad"),
        },
        Typing {
            name: "e, which most names have",
            from: "",
            keys: letters("e"),
        },
        Typing {
            name: "zqzq, which none has",
            from: "",
            keys: letters("zqzq"),
        },
        Typing {
            name: "a paste of foto 12 (copia)",
            from: "",
            keys: vec!["foto 12 (copia)".to_owned()],
        },
        Typing {
            name: "Backspace from cancion",
            from: "cancion",
            keys: backspace,
        },
    ]
}

/// The folder that the benchmark makes up, as the explorer has it: the
/// folders first.
fn made_up() -> Listing {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    for n in 0..ENTRIES {
        if n % 10 == 0 {
            folders.push(match (n / 10) % 4 {
                0 => format!("Cartafol {n}"),
                1 => format!("src-{n}"),
                2 => format!("Ánxeles {n}"),
                _ => format!("build_{n:05}"),
            });
        } else {
            // The files, counted apart from the folders, take each name in
            // turn.
            let file = n - n / 10 - 1;
            files.push(
                FILES[file % FILES.len()]
                    .replace("{n:04}", &format!("{n:04}"))
                    .replace("{n}", &n.to_string()),
            );
        }
    }
    listing(folders, files)
}

/// The entries of `folder`, the folders first, without reading anything
/// but their names and whether they are folders.
fn read(folder: &Path) -> Option<Listing> {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            folders.push(name);
        } else {
            files.push(name);
        }
    }
    Some(listing(folders, files))
}

fn listing(folders: Vec<String>, files: Vec<String>) -> Listing {
    let mut listing = Listing::new();
    for (names, folder) in [(folders, true), (files, false)] {
        for name in names {
            listing.push(
                &name,
                Kind {
                    folder,
                    ..Kind::default()
                },
            );
        }
    }
    listing
}

/// An explorer that shows `listing`.
fn explorer(listing: Listing) -> Explorer {
    let mut explorer = Explorer::new(true);
    let request = explorer.open(r"C:\benchmark");
    explorer.listed(request.ticket, Ok(listing));
    explorer
}

/// Types `typing` from its filter, and gives the time of each key.
fn time_keys(
    explorer: &mut Explorer,
    typing: &Typing,
    positions: &mut Vec<usize>,
) -> Vec<Duration> {
    explorer.set_filter(typing.from);
    typing
        .keys
        .iter()
        .map(|filter| {
            let start = Instant::now();
            explorer.set_filter(filter);
            for index in 0..ROWS.min(explorer.len()) {
                explorer.positions(index, positions);
            }
            black_box(explorer.selected());
            start.elapsed()
        })
        .collect()
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1e3
}

/// The median of the rounds of each typing of `listing`, for its slowest
/// key, and the lowest and the highest time of that key; and the entries
/// that its last key leaves.
fn measure(listing: Listing, rounds: usize) -> Vec<(Duration, Duration, Duration, usize)> {
    let mut explorer = explorer(listing);
    let typings = typings();
    let mut positions = Vec::new();
    // A round that is not counted.
    for typing in &typings {
        black_box(time_keys(&mut explorer, typing, &mut positions));
    }
    let mut times: Vec<Vec<Vec<Duration>>> = typings
        .iter()
        .map(|typing| vec![Vec::with_capacity(rounds); typing.keys.len()])
        .collect();
    let mut left = vec![0; typings.len()];
    for _ in 0..rounds {
        for (index, typing) in typings.iter().enumerate() {
            for (key, time) in time_keys(&mut explorer, typing, &mut positions)
                .into_iter()
                .enumerate()
            {
                times[index][key].push(time);
            }
            left[index] = explorer.len();
        }
    }
    times
        .into_iter()
        .zip(left)
        .map(|(keys, left)| {
            keys.into_iter()
                .map(|mut key| {
                    key.sort();
                    (key[key.len() / 2], key[0], key[key.len() - 1], left)
                })
                .max()
                .unwrap_or_default()
        })
        .collect()
}

fn main() -> ExitCode {
    let mut rounds = 21;
    let mut given = Vec::new();
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--rounds" => {
                let Some(n) = arguments
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                else {
                    eprintln!("--rounds needs a number greater than 0\n{USAGE}");
                    return ExitCode::from(2);
                };
                rounds = n;
            }
            // What cargo bench gives to every benchmark.
            "--bench" => {}
            _ if argument.starts_with("--") => {
                eprintln!("Unknown option: {argument}\n{USAGE}");
                return ExitCode::from(2);
            }
            folder => given.push(PathBuf::from(folder)),
        }
    }
    let mut folders = vec![("Made up".to_owned(), Some(made_up()))];
    let system = env::var_os("SystemRoot").map(|root| Path::new(&root).join("System32"));
    for folder in system.into_iter().chain(given) {
        folders.push((folder.display().to_string(), read(&folder)));
    }
    let mut gate = None;
    for (index, (folder, listing)) in folders.into_iter().enumerate() {
        let Some(listing) = listing else {
            println!("{folder}: it could not be read");
            continue;
        };
        println!("{folder} ({} entries)", listing.len());
        println!(
            "  {:<30} {:>8} {:>16}  Lowest–highest",
            "Typing", "Left", "Slowest key ms"
        );
        for (typing, (median, lowest, highest, left)) in
            typings().iter().zip(measure(listing, rounds))
        {
            println!(
                "  {:<30} {:>8} {:>16.3}  {:.3}–{:.3}",
                typing.name,
                left,
                milliseconds(median),
                milliseconds(lowest),
                milliseconds(highest),
            );
            if index == 0 {
                gate = gate.max(Some(median));
            }
        }
    }
    if let Some(gate) = gate {
        println!(
            "The gate of subphase 5.3: the slowest key with {ENTRIES} entries in {:.3} ms, against a budget of {} ms.",
            milliseconds(gate),
            BUDGET.as_millis()
        );
        if gate > BUDGET {
            eprintln!("The gate of subphase 5.3 is over its budget.");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
