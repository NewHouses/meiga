//! What searching below a folder costs (ADR 0040): the first entries that
//! the search of the explorer finds have to come in less than 100 ms in
//! `source\repos`, the gate of subphase 5.4.
//!
//! ```text
//! cargo bench -p meiga-win --bench search -- [--rounds <n>] [<folder>...]
//! ```
//!
//! It makes up a folder of twelve repositories in the temporary folder, as
//! a `source\repos`, each with its sources five folders down, and with the
//! folders that the search skips, `.git` and `target` or `node_modules`;
//! and removes it at the end. Then it searches below it, and below the
//! folders given, as the explorer does: on a thread of its own
//! ([`Searcher`]), which walks the folders below, without the hidden
//! entries nor the folders to ignore of meiga ([`IGNORED`]), and filters
//! what it walks.
//!
//! It searches four names: one that a few entries have near the folder, one
//! that many have deep below, one that only a folder has, deep below, and
//! letters that no entry has, which walk all. Of each one, from the start
//! of its search, it measures when the first entries found come, and when
//! the search ends; and then, with the walk done, the same when it filters
//! what it walked again, as when the filter changes. Each round searches
//! each name once, after a round that is not counted; it shows the median
//! of the rounds, 21 unless `--rounds` says otherwise, and the lowest and
//! the highest time. The gate is the slowest first entries of a name that
//! some entries have; only a run with `source\repos` measures the budget,
//! and the folder that it makes up, the same work in less.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use meiga_core::explorer::{Batch, Explorer, IGNORED, Listing, Progress, Search};
use meiga_win::walk::Searcher;

const USAGE: &str = "Usage: search [--rounds <n>] [<folder>...]";

/// What the gate of subphase 5.4 allows for the first entries found.
const BUDGET: Duration = Duration::from_millis(100);

/// The names that it searches, and where the entries that have them are.
const NAMES: [(&str, &str); 4] = [
    ("readme", "a few, near the folder"),
    ("mod.rs", "many, deep below"),
    ("explorer", "a folder, deep below"),
    ("zqzq", "none"),
];

/// The repositories of the folder that it makes up.
const REPOSITORIES: [&str; 12] = [
    "meiga", "crus", "cva", "api", "web", "tools", "docs", "infra", "mobile", "sdk", "bots", "data",
];

/// The folders of each folder of the sources, down to the fifth below
/// `src`, and the files of each one.
const MODULES: [&str; 3] = ["core", "ui", "net"];
const SOURCES: [&str; 6] = [
    "mod.rs",
    "tests.rs",
    "types.rs",
    "util.rs",
    "error.rs",
    "config.rs",
];
const DEPTH: usize = 4;

/// When the first entries found came, and when the search ended, from its
/// start; how many entries it walked, and how many of them match.
#[derive(Clone, Copy)]
struct Times {
    first: Option<Duration>,
    end: Duration,
    walked: usize,
    matching: usize,
}

/// Makes the folder of the benchmark.
fn make(folder: &Path) -> std::io::Result<()> {
    for (index, repository) in REPOSITORIES.iter().enumerate() {
        let root = folder.join(repository);
        fs::create_dir_all(&root)?;
        for file in ["README.md", "Cargo.toml", ".gitignore", "LICENSE"] {
            fs::write(root.join(file), b"")?;
        }
        // What the search skips.
        for number in 0..16 {
            let objects = root.join(format!(r".git\objects\{number:02x}"));
            fs::create_dir_all(&objects)?;
            for file in 0..4 {
                fs::write(objects.join(format!("{number:02x}{file:038x}")), b"")?;
            }
        }
        let built = if index % 2 == 0 {
            "target"
        } else {
            "node_modules"
        };
        for number in 0..10 {
            let part = root.join(format!(r"{built}\part{number}"));
            fs::create_dir_all(&part)?;
            for file in 0..10 {
                fs::write(part.join(format!("mod{file}.rs")), b"")?;
            }
        }
        sources(&root.join("src"), DEPTH)?;
    }
    let explorer = folder.join(r"meiga\crates\meiga\src\explorer");
    fs::create_dir_all(&explorer)?;
    fs::write(explorer.join("tests.rs"), b"")?;
    Ok(())
}

/// Makes the folder of sources `folder`, with its folders `depth` more
/// folders down.
fn sources(folder: &Path, depth: usize) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    for file in SOURCES {
        fs::write(folder.join(file), b"")?;
    }
    if depth > 0 {
        for module in MODULES {
            sources(&folder.join(module), depth - 1)?;
        }
    }
    Ok(())
}

/// An explorer that shows `folder`, whose entries do not matter here.
fn explorer(folder: &str) -> Explorer {
    let mut explorer = Explorer::new(false);
    let request = explorer.open(folder);
    explorer.listed(request.ticket, Ok(Listing::new()));
    explorer
}

/// Takes the parts of the answer to `search` that come to `receiver`, until
/// the last one, since `start`.
fn take(receiver: &Receiver<(Instant, Batch)>, search: &Search, start: Instant) -> Times {
    let mut first = None;
    loop {
        let Ok((at, batch)) = receiver.recv() else {
            return Times {
                first,
                end: start.elapsed(),
                walked: 0,
                matching: 0,
            };
        };
        if batch.ticket != search.ticket {
            continue;
        }
        if first.is_none() && !batch.found.is_empty() {
            first = Some(at.duration_since(start));
        }
        if batch.progress != Progress::Searching {
            return Times {
                first,
                end: at.duration_since(start),
                walked: batch.searched,
                matching: batch.matched,
            };
        }
    }
}

/// Searches `name` below `folder`, skipping `ignore`: the times of the walk,
/// and of filtering again what it walked.
fn search(folder: &str, name: &str, ignore: &[String]) -> (Times, Times) {
    let mut explorer = explorer(folder);
    explorer.set_filter(name);
    let Some(first) = explorer.search().cloned() else {
        return (Times::none(), Times::none());
    };
    let (sender, receiver) = mpsc::channel();
    let start = Instant::now();
    let Ok(searcher) = Searcher::spawn(&first, ignore, move |batch| {
        let _ = sender.send((Instant::now(), batch));
    }) else {
        return (Times::none(), Times::none());
    };
    let walked = take(&receiver, &first, start);
    explorer.set_filter("");
    explorer.set_filter(name);
    let Some(again) = explorer.search().cloned() else {
        return (walked, Times::none());
    };
    let start = Instant::now();
    searcher.filter(&again);
    let filtered = take(&receiver, &again, start);
    searcher.finish(Duration::from_secs(10));
    (walked, filtered)
}

impl Times {
    const fn none() -> Self {
        Self {
            first: None,
            end: Duration::ZERO,
            walked: 0,
            matching: 0,
        }
    }
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1e3
}

/// The median, the lowest and the highest of `times`, if there are any.
fn spread(mut times: Vec<Duration>) -> Option<(Duration, Duration, Duration)> {
    times.sort();
    Some((
        *times.get(times.len() / 2)?,
        *times.first()?,
        *times.last()?,
    ))
}

/// `spread` as a column: the median, and the lowest and the highest.
fn column(times: Vec<Duration>) -> String {
    spread(times).map_or_else(
        || format!("{:>10}  {:<17}", "–", ""),
        |(median, lowest, highest)| {
            format!(
                "{:>10.3}  {:<17}",
                milliseconds(median),
                format!("{:.3}–{:.3}", milliseconds(lowest), milliseconds(highest)),
            )
        },
    )
}

/// The times of each name of [`NAMES`] below `folder`: of the walk, and of
/// filtering again.
fn measure(folder: &str, rounds: usize, ignore: &[String]) -> Vec<[Vec<Times>; 2]> {
    // A round that is not counted, to have the folders in the cache.
    for (name, _) in NAMES {
        search(folder, name, ignore);
    }
    let mut times = vec![[Vec::with_capacity(rounds), Vec::with_capacity(rounds)]; NAMES.len()];
    for _ in 0..rounds {
        for (index, (name, _)) in NAMES.iter().enumerate() {
            let (walked, filtered) = search(folder, name, ignore);
            times[index][0].push(walked);
            times[index][1].push(filtered);
        }
    }
    times
}

fn main() -> ExitCode {
    let mut rounds = 21;
    let mut given = Vec::new();
    let mut arguments = std::env::args().skip(1);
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
    let made = std::env::temp_dir().join(format!("meiga-search-{}", std::process::id()));
    let _ = fs::remove_dir_all(&made);
    if let Err(error) = make(&made) {
        eprintln!("Could not make {}: {error}", made.display());
        let _ = fs::remove_dir_all(&made);
        return ExitCode::from(1);
    }
    let ignore: Vec<String> = IGNORED.iter().map(|&name| name.to_owned()).collect();
    let mut folders = vec![made.clone()];
    folders.extend(given);
    let mut gate = None;
    for folder in &folders {
        let Some(path) = folder.to_str() else {
            println!("{}: its path is not valid UTF-16", folder.display());
            continue;
        };
        let times = measure(path, rounds, &ignore);
        let walked = times
            .iter()
            .flat_map(|[walk, _]| walk.iter().map(|times| times.walked))
            .max()
            .unwrap_or(0);
        println!("{} ({walked} entries walked)", folder.display());
        let mut slowest = None;
        for (part, title) in ["Walking and filtering", "Filtering again what it walked"]
            .iter()
            .enumerate()
        {
            println!(
                "  {title:<32} {:>8}  {:>10}  {:<17}{:>10}  Lowest–highest",
                "Matching", "First ms", "Lowest–highest", "End ms"
            );
            for ((name, place), measured) in NAMES.iter().zip(&times) {
                let measured = &measured[part];
                let firsts: Vec<Duration> =
                    measured.iter().filter_map(|times| times.first).collect();
                let ends: Vec<Duration> = measured.iter().map(|times| times.end).collect();
                let matching = measured.last().map_or(0, |times| times.matching);
                if part == 0
                    && let Some((median, _, _)) = spread(firsts.clone())
                {
                    slowest = slowest.max(Some(median));
                }
                println!(
                    "  {:<32} {matching:>8}  {}{}",
                    format!("{name}, {place}"),
                    column(firsts),
                    column(ends),
                );
            }
        }
        if let Some(slowest) = slowest {
            println!(
                "  The slowest first entries: {:.3} ms, against a budget of {} ms.",
                milliseconds(slowest),
                BUDGET.as_millis()
            );
        }
        if *folder == made {
            gate = slowest;
        }
    }
    let _ = fs::remove_dir_all(&made);
    if let Some(gate) = gate {
        println!(
            "The gate of subphase 5.4, made up: the first entries found below {} repositories in {:.3} ms, against a budget of {} ms in source\\repos.",
            REPOSITORIES.len(),
            milliseconds(gate),
            BUDGET.as_millis()
        );
    }
    ExitCode::SUCCESS
}
