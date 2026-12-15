//! What saving the session costs on the thread of the window (ADR 0049),
//! with 1 tab and with 30: the text of `session.toml`, which the window
//! makes 2 s after the first change and when it closes, and compares with
//! the last one that it gave the thread that writes; and, if it is another
//! one, the copy that it gives that thread. And what reading the file
//! costs, which meiga does when it starts, since subphase 7.2.
//!
//! ```text
//! cargo bench -p meiga-core --bench saved -- [--rounds <n>]
//! ```
//!
//! The sessions are made up, as the window of a developer: the first tab
//! runs a program of the command line of meiga, outside the groups, and the
//! others run profiles, in groups of 6, which alternate a name and none,
//! with folders of Windows and of Linux, these with the home folder of
//! Linux, and some of them with quotes, which the text escapes, and some
//! names; the window keeps its dots per inch, as since subphase 7.3. Each
//! round makes the text, or reads it, 1 000 times; after a round that is
//! not counted, it shows the median of the rounds, 21 unless `--rounds`
//! says otherwise, per time, and the lowest and the highest round.

use std::env;
use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use meiga_core::model::GroupColor;
use meiga_core::saved::{self, Folder, Group, Placement, Program, Session, Tab};

const USAGE: &str = "Usage: saved [--rounds <n>]";

/// How many times each round does what it measures.
const CALLS: u32 = 1_000;

/// The tabs of each group.
const GROUP: usize = 6;

/// The tabs of the sessions that it measures.
const SIZES: [usize; 2] = [1, 30];

/// The session of a window with `tabs` tabs, at `x`.
fn session(tabs: usize, x: i32) -> Session {
    let groups = (0..(tabs - 1).div_ceil(GROUP))
        .map(|index| Group {
            name: if index % 2 == 0 {
                format!("proxecto {index}")
            } else {
                String::new()
            },
            color: GroupColor::ALL[index % GroupColor::ALL.len()],
            collapsed: index % 3 == 2,
        })
        .collect();
    let mut all = vec![Tab {
        program: Program::Command(r#""C:\Program Files\Vim\vim91\vim.exe" notas.txt"#.to_owned()),
        name: None,
        folder: Some(Folder::Windows(r"C:\Users\ana\Documents".to_owned())),
        home: None,
        group: None,
    }];
    all.extend((1..tabs).map(|index| {
        let (profile, folder, home) = match index % 3 {
            0 => (
                "Ubuntu",
                Folder::Linux {
                    path: format!("/home/ana/web/servizo-{index}"),
                    distribution: Some("Ubuntu".to_owned()),
                },
                Some("/home/ana".to_owned()),
            ),
            1 => (
                "PowerShell",
                Folder::Windows(format!(r"C:\Users\ana\source\repos\proxecto-{index}")),
                None,
            ),
            _ => (
                "Command Prompt",
                Folder::Windows(format!(r"D:\O'Brien\datos {index}")),
                None,
            ),
        };
        Tab {
            program: Program::Profile(profile.to_owned()),
            name: (index % 4 == 0).then(|| format!(r#"build "{index}""#)),
            folder: Some(folder),
            home,
            group: Some((index - 1) / GROUP),
        }
    }));
    Session {
        window: Placement {
            x,
            y: 64,
            width: 1280,
            height: 800,
            dpi: Some(144),
            maximized: false,
        },
        groups,
        tabs: all,
        active: Some(tabs / 2),
    }
}

/// The median, the lowest and the highest time of a call of `work`, in
/// `rounds` rounds of `CALLS` calls, after a round that is not counted.
fn measure<T>(rounds: usize, mut work: impl FnMut() -> T) -> (Duration, Duration, Duration) {
    let mut round = || {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(work());
        }
        start.elapsed() / CALLS
    };
    round();
    let mut times: Vec<Duration> = (0..rounds).map(|_| round()).collect();
    times.sort();
    (times[times.len() / 2], times[0], times[times.len() - 1])
}

fn microseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1e6
}

fn main() -> ExitCode {
    let mut rounds = 21;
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
            _ => {
                eprintln!("Unknown argument: {argument}\n{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    for tabs in SIZES {
        let now = session(tabs, 104);
        let text = now.to_toml();
        // The last text that the window gave the thread: the same one, or
        // one with the window a pixel away.
        let same = Some(text.clone());
        let another = Some(session(tabs, 105).to_toml());
        // The file that meiga writes is the one that it reads.
        if saved::parse(text.as_bytes()).as_ref() != Ok(&now) {
            eprintln!("The text of the session of {tabs} tabs does not read as the session.");
            return ExitCode::FAILURE;
        }
        println!(
            "{tabs} {} ({} bytes)",
            if tabs == 1 { "tab" } else { "tabs" },
            text.len()
        );
        println!("  {:<46} {:>9}  Lowest–highest", "What", "Median µs");
        let rows: [(&str, (Duration, Duration, Duration)); 4] = [
            ("The text", measure(rounds, || now.to_toml())),
            (
                "The text, the same as the last one",
                measure(rounds, || {
                    let text = now.to_toml();
                    same.as_ref() == Some(&text)
                }),
            ),
            (
                "The text, another one, and its copy",
                measure(rounds, || {
                    let text = now.to_toml();
                    (another.as_ref() != Some(&text)).then(|| text.clone())
                }),
            ),
            (
                "Reading the file (subphase 7.2)",
                measure(rounds, || saved::parse(text.as_bytes())),
            ),
        ];
        for (what, (median, lowest, highest)) in rows {
            println!(
                "  {:<46} {:>9.3}  {:.3}–{:.3}",
                what,
                microseconds(median),
                microseconds(lowest),
                microseconds(highest),
            );
        }
    }
    ExitCode::SUCCESS
}
