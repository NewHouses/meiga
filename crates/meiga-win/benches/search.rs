//! What searching below a folder costs (ADR 0040): the first entries that
//! the search of the explorer finds have to come in less than 100 ms in
//! `source\repos`, the gate of subphase 5.4, and through 9P, below `/usr`,
//! the ones of the name near the folder (ADR 0043): if the ones of the
//! folder that it makes up, or those, come later, or if it finds none in
//! that folder, it fails, with the exit code 1, also in CI, which has no
//! WSL (subphase 5.7).
//!
//! ```text
//! cargo bench -p meiga-win --bench search -- [--rounds <n>] [<folder>...]
//! ```
//!
//! It makes up a folder of twelve repositories in the temporary folder, as
//! a `source\repos`, each with its sources five folders down, and with the
//! folders that the search skips, `.git` and `target` or `node_modules`;
//! and removes it at the end. Then it searches below it, below `/usr` of
//! the default distribution of WSL, if there is one, which Windows reads
//! through 9P (ADR 0042), and below the folders given, as the explorer
//! does: on a thread of its own ([`Searcher`]), which walks the folders
//! below, without the hidden entries nor the folders to ignore of meiga
//! ([`IGNORED`]), and filters what it walks.
//!
//! It searches four names: one that a few entries have near the folder, one
//! that many have deep below, one that only a folder has, deep below, and
//! letters that no entry has, which walk all. It measures each one in three
//! ways, from a key to the first entries found for it, and to the end of
//! its search:
//!
//! - pasted, all at once: the walk starts with the whole name, the worst
//!   case for a name found deep below, which the walk reaches last;
//! - again, with the walk done, as when the filter changes: it filters what
//!   the search walked, without walking again;
//! - typed, a key every 100 ms, faster than most people type: the walk
//!   starts with the first letter, as in the explorer, and each key filters
//!   what it walked so far and what comes; of the keys that find some
//!   entries, the slowest, up to its first entries or, if the next key
//!   came before them, up to the first ones of a later key, which are also
//!   its; and the last one.
//!
//! Each round measures each name once in each way, after a round that is
//! not counted; it shows the median of the rounds, as the keys of a typing
//! take their time, and the lowest and the highest time: of 11 rounds
//! unless `--rounds` says otherwise, or of 3 through 9P, where each search
//! below `/usr` walks up to its limit of 5 s. The gate is the slowest first
//! entries of a name that some entries have, typed and pasted; only a run
//! with `source\repos` measures the budget, and the folder that it makes
//! up, the same work in less. Through 9P, only the first name, near the
//! folder, has the budget: the ones deep below take seconds, and the limit
//! of 5 s bounds them (ADR 0043).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use meiga_core::explorer::{Batch, Explorer, IGNORED, Listing, Progress, Search, Ticket};
use meiga_core::wsl;
use meiga_win::profiles;
use meiga_win::walk::Searcher;

const USAGE: &str = "Usage: search [--rounds <n>] [<folder>...]";

/// What the gate of subphase 5.4 allows for the first entries found, and,
/// since subphase 5.7, through 9P, for the ones near the folder (ADR 0043).
const BUDGET: Duration = Duration::from_millis(100);

/// How long between two keys of a typing: ten keys a second.
const TYPING: Duration = Duration::from_millis(100);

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

/// The folders of each folder of the sources, down to the fourth below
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
#[derive(Clone, Copy, Default)]
struct Times {
    first: Option<Duration>,
    end: Duration,
    walked: usize,
    matching: usize,
}

/// Of a name typed a key every [`TYPING`]: the slowest wait after a key for
/// entries found ([`Keys::waits`]), of the keys that find some, and the one
/// of the last key.
#[derive(Clone, Copy, Default)]
struct Typed {
    slowest: Option<Duration>,
    last: Option<Duration>,
}

/// What a round measures of a name.
#[derive(Clone, Copy, Default)]
struct Round {
    pasted: Times,
    again: Times,
    typed: Typed,
}

/// A part of the answer to a search, and when it came.
type Part = (Instant, Batch);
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
fn take(receiver: &Receiver<Part>, search: &Search, start: Instant) -> Times {
    let mut first = None;
    while let Ok((at, batch)) = receiver.recv() {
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
    Times::default()
}

/// Searches `name` below `folder`, skipping `ignore`, pasted: the times of
/// the walk, and of filtering again what it walked.
fn paste(folder: &str, name: &str, ignore: &[String]) -> (Times, Times) {
    let mut explorer = explorer(folder);
    explorer.set_filter(name);
    let Some(first) = explorer.search().cloned() else {
        return Default::default();
    };
    let (sender, receiver) = mpsc::channel();
    let start = Instant::now();
    let Ok(searcher) = Searcher::spawn(&first, ignore, move |batch| {
        let _ = sender.send((Instant::now(), batch));
    }) else {
        return Default::default();
    };
    let walked = take(&receiver, &first, start);
    explorer.set_filter("");
    explorer.set_filter(name);
    let Some(again) = explorer.search().cloned() else {
        return (walked, Times::default());
    };
    let start = Instant::now();
    searcher.filter(&again);
    let filtered = take(&receiver, &again, start);
    searcher.finish(Duration::from_secs(10));
    (walked, filtered)
}

/// The filters after each key of typing `text`, letter by letter.
fn letters(text: &str) -> Vec<String> {
    text.char_indices()
        .map(|(at, c)| text[..at + c.len_utf8()].to_owned())
        .collect()
}

/// What came for each key of a typing: when its first entries found came,
/// and whether its search ended.
struct Keys {
    /// The ticket of the search of each key, and when it was typed.
    typed: Vec<(Ticket, Instant)>,
    firsts: Vec<Option<Instant>>,
    ended: Vec<bool>,
}

impl Keys {
    fn new(count: usize) -> Self {
        Self {
            typed: Vec::with_capacity(count),
            firsts: vec![None; count],
            ended: vec![false; count],
        }
    }

    /// Notes what `part` brings for its key.
    fn note(&mut self, (at, batch): &Part) {
        let Some(index) = self
            .typed
            .iter()
            .position(|(ticket, _)| *ticket == batch.ticket)
        else {
            return;
        };
        if !batch.found.is_empty() && self.firsts[index].is_none() {
            self.firsts[index] = Some(*at);
        }
        self.ended[index] |= batch.progress != Progress::Searching;
    }

    /// How long the user waited after each key for entries found: up to its
    /// first ones or, if the next key came before them, up to the first ones
    /// of a later key, which are also its; but not after a key whose search
    /// ended without any.
    fn waits(&self) -> Vec<Option<Duration>> {
        self.typed
            .iter()
            .enumerate()
            .map(|(index, &(_, typed))| {
                let first = self.firsts[index].or_else(|| {
                    if self.ended[index] {
                        return None;
                    }
                    self.firsts[index + 1..].iter().flatten().min().copied()
                })?;
                Some(first.duration_since(typed))
            })
            .collect()
    }
}

/// Types `name` below `folder`, skipping `ignore`, a key every [`TYPING`].
fn typing(folder: &str, name: &str, ignore: &[String]) -> Typed {
    let mut explorer = explorer(folder);
    let letters = letters(name);
    let mut keys = Keys::new(letters.len());
    let (sender, receiver) = mpsc::channel();
    let mut searcher: Option<Searcher> = None;
    let start = Instant::now();
    for (index, filter) in letters.iter().enumerate() {
        let due = start + TYPING * u32::try_from(index).unwrap_or(u32::MAX);
        // The parts that come before the key.
        while let Some(left) = due.checked_duration_since(Instant::now()) {
            let Ok(part) = receiver.recv_timeout(left) else {
                break;
            };
            keys.note(&part);
        }
        explorer.set_filter(filter);
        let Some(search) = explorer.search().cloned() else {
            return Typed::default();
        };
        keys.typed.push((search.ticket, Instant::now()));
        if let Some(searcher) = &searcher {
            searcher.filter(&search);
        } else {
            let sender = sender.clone();
            let Ok(spawned) = Searcher::spawn(&search, ignore, move |batch| {
                let _ = sender.send((Instant::now(), batch));
            }) else {
                return Typed::default();
            };
            searcher = Some(spawned);
        }
    }
    drop(sender);
    // The parts of the last key, until its search ends.
    let last = keys.typed.last().map(|(ticket, _)| *ticket);
    while let Ok(part) = receiver.recv() {
        keys.note(&part);
        if Some(part.1.ticket) == last && part.1.progress != Progress::Searching {
            break;
        }
    }
    if let Some(searcher) = searcher {
        searcher.finish(Duration::from_secs(10));
    }
    let waits = keys.waits();
    Typed {
        slowest: waits.iter().flatten().max().copied(),
        last: waits.last().copied().flatten(),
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

/// What each round measured of each name of [`NAMES`] below `folder`.
fn measure(folder: &str, rounds: usize, ignore: &[String]) -> Vec<Vec<Round>> {
    let round = |name| {
        let (pasted, again) = paste(folder, name, ignore);
        let typed = typing(folder, name, ignore);
        Round {
            pasted,
            again,
            typed,
        }
    };
    // A round that is not counted, to have the folders in the cache.
    for (name, _) in NAMES {
        round(name);
    }
    let mut measured = vec![Vec::with_capacity(rounds); NAMES.len()];
    for _ in 0..rounds {
        for (index, (name, _)) in NAMES.iter().enumerate() {
            measured[index].push(round(name));
        }
    }
    measured
}

/// Shows what `measured` says of `folder`, and returns its slowest first
/// entries, typed and pasted: of all the names, or, with `near`, through
/// 9P, only of the first one, near the folder (ADR 0043).
fn show(
    folder: &Path,
    measured: &[Vec<Round>],
    near: bool,
) -> (Option<Duration>, Option<Duration>) {
    let walked = measured
        .iter()
        .flatten()
        .map(|round| round.pasted.walked)
        .max()
        .unwrap_or(0);
    println!("{} ({walked} entries walked)", folder.display());
    let header = |title: &str, first: &str, end: &str| {
        println!(
            "  {title:<32} {:>8}  {first:>10}  {:<17}{end:>10}  Lowest–highest",
            "Matching", "Lowest–highest"
        );
    };
    let row = |(name, place): &(&str, &str), matching: usize, first, end| {
        let name = format!("{name}, {place}");
        println!(
            "  {name:<32} {matching:>8}  {}{}",
            column(first),
            column(end)
        );
    };
    let mut pasted = None;
    for (title, again) in [("Pasted", false), ("Again, filtering what it walked", true)] {
        header(title, "First ms", "End ms");
        for (index, (name, rounds)) in NAMES.iter().zip(measured).enumerate() {
            let times: Vec<Times> = rounds
                .iter()
                .map(|round| if again { round.again } else { round.pasted })
                .collect();
            let firsts: Vec<Duration> = times.iter().filter_map(|times| times.first).collect();
            if !again
                && (!near || index == 0)
                && let Some((median, _, _)) = spread(firsts.clone())
            {
                pasted = pasted.max(Some(median));
            }
            let matching = times.last().map_or(0, |times| times.matching);
            row(
                name,
                matching,
                firsts,
                times.iter().map(|times| times.end).collect(),
            );
        }
    }
    let mut typed = None;
    header(
        &format!("Typed, a key every {} ms", TYPING.as_millis()),
        "Slowest ms",
        "Last ms",
    );
    for (index, (name, rounds)) in NAMES.iter().zip(measured).enumerate() {
        let slowest: Vec<Duration> = rounds
            .iter()
            .filter_map(|round| round.typed.slowest)
            .collect();
        if (!near || index == 0)
            && let Some((median, _, _)) = spread(slowest.clone())
        {
            typed = typed.max(Some(median));
        }
        let matching = rounds.last().map_or(0, |round| round.pasted.matching);
        row(
            name,
            matching,
            slowest,
            rounds.iter().filter_map(|round| round.typed.last).collect(),
        );
    }
    let show = |time: Option<Duration>| {
        time.map_or_else(
            || "–".to_owned(),
            |time| format!("{:.3}", milliseconds(time)),
        )
    };
    if near {
        println!(
            "  The first entries of {}, near the folder: {} ms typed, {} ms pasted, against a budget of {} ms; the ones deep below, without a budget.",
            NAMES[0].0,
            show(typed),
            show(pasted),
            BUDGET.as_millis()
        );
    } else {
        println!(
            "  The slowest first entries: {} ms typed, {} ms pasted, against a budget of {} ms.",
            show(typed),
            show(pasted),
            BUDGET.as_millis()
        );
    }
    (typed, pasted)
}

fn main() -> ExitCode {
    // Through 9P, each search below /usr walks up to its limit of 5 s: fewer
    // rounds there, unless --rounds says how many.
    const ROUNDS: usize = 11;
    const ROUNDS_THROUGH_9P: usize = 3;
    let mut rounds = None;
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
                rounds = Some(n);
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
    let usr = profiles::installed_distributions()
        .into_iter()
        .next()
        .map(|name| PathBuf::from(format!(r"{}usr", wsl::root(&name))));
    match &usr {
        Some(folder) => folders.push(folder.clone()),
        None => println!("No distribution of WSL: the search through 9P is left out."),
    }
    folders.extend(given);
    let mut gate = None;
    let mut near = None;
    for folder in &folders {
        let Some(path) = folder.to_str() else {
            println!("{}: its path is not valid UTF-16", folder.display());
            continue;
        };
        let through_9p = wsl::is_wsl(path);
        let default = if through_9p {
            ROUNDS_THROUGH_9P
        } else {
            ROUNDS
        };
        let slowest = show(
            folder,
            &measure(path, rounds.unwrap_or(default), &ignore),
            through_9p,
        );
        if *folder == made {
            gate = Some(slowest);
        } else if usr.as_ref() == Some(folder) {
            near = Some(slowest);
        }
    }
    let _ = fs::remove_dir_all(&made);
    let mut failed = false;
    match gate {
        Some((Some(typed), Some(pasted))) => {
            println!(
                "The gate of subphase 5.4, made up: the first entries found below {} repositories in {:.3} ms typed and {:.3} ms pasted, against a budget of {} ms in source\\repos.",
                REPOSITORIES.len(),
                milliseconds(typed),
                milliseconds(pasted),
                BUDGET.as_millis()
            );
            if typed.max(pasted) > BUDGET {
                eprintln!("The gate of subphase 5.4 is over its budget.");
                failed = true;
            }
        }
        // Its names are there: a search that finds none of them is broken.
        Some(_) => {
            eprintln!("The search found no entries below the folder that it made up.");
            failed = true;
        }
        None => {}
    }
    match near {
        Some((Some(typed), Some(pasted))) => {
            println!(
                "Through 9P, in WSL: the first entries of {} found near /usr in {:.3} ms typed and {:.3} ms pasted, against a budget of {} ms (subphase 5.7).",
                NAMES[0].0,
                milliseconds(typed),
                milliseconds(pasted),
                BUDGET.as_millis()
            );
            if typed.max(pasted) > BUDGET {
                eprintln!("The search through 9P is over its budget.");
                failed = true;
            }
        }
        Some(_) => println!(
            "Through 9P, in WSL: the search found no first entries of {} below /usr, typed or pasted, so its budget is left out.",
            NAMES[0].0
        ),
        None => {}
    }
    if failed {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
