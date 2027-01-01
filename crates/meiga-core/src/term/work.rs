//! What the programs of a tab say of their work, for the tab to show that
//! they work (subphase 10.3, ADR 0068): with OSC 7501, the protocol of the
//! status of a program, or with OSC 9;4, the progress of ConEmu. The scanner
//! finds it in the output ([`super::scanner`]), and the terminal keeps it
//! here until they say something else, or the shell shows its prompt.
//!
//! An OSC 7501 has pairs of a key and its value, as
//! `state=working:id=build/test`. It gives the state of a record, the one of
//! its `id`, or, without one, the root one, which is the program itself, and
//! replaces what the record said before. meiga only tells that something
//! works: it reads `state` and `id`, and not the other keys, as the message,
//! which it neither checks.

/// The most records that a terminal keeps, which every terminal has to keep
/// at least: one more drops the one that was given longest ago.
const MAX_RECORDS: usize = 64;

/// The longest text of an OSC 7501: a whole one has at most 4096 bytes. A
/// longer one is ignored.
const MAX_STATUS: usize = 4096 - b"\x1b]7501;\x1b\\".len();

/// The longest `id`, and its most segments, with the longest one.
const MAX_ID: usize = 128;
const MAX_SEGMENTS: usize = 8;
const MAX_SEGMENT: usize = 32;

/// The answer to the question of OSC 7501: meiga reads it, with the states
/// of its first version, which an answer without them means.
pub(super) const ANSWER: &str = "\x1b]7501;?\x1b\\";

/// What the programs of a terminal tell of their work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Work {
    /// Nothing: only the shell can tell whether one runs.
    #[default]
    Unknown,
    /// One of them works.
    Working,
    /// None of them works: they wait for the user, or finished.
    Resting,
}

/// What a program says of its work: an OSC 7501, or an OSC 9;4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// It asks whether the terminal reads OSC 7501.
    Question,
    /// The record `id` works, or is in another state: it waits, finished or
    /// failed. The root one has an empty `id`.
    Record { id: String, works: bool },
    /// The record `id` goes, with the ones below it; or all of them, if it is
    /// empty.
    Clear { id: String },
    /// It shows a progress that goes on, or not: none, a paused one, or one
    /// that failed.
    Progress(bool),
}

/// What the text of an OSC 7501 says. `None` for one that the protocol
/// ignores: without a state, or with one that it does not have, or with an
/// `id` that it does not allow, which is not the root record.
pub(super) fn status(text: &[u8]) -> Option<Status> {
    if text == b"?" {
        return Some(Status::Question);
    }
    if text.len() > MAX_STATUS {
        return None;
    }
    let (mut state, mut id) = (None, None);
    for pair in text.split(|&byte| byte == b':') {
        if let Some(equals) = memchr::memchr(b'=', pair) {
            let value = pair[equals + 1..].trim_ascii();
            // The last one of each key counts.
            match pair[..equals].trim_ascii() {
                b"state" => state = Some(value),
                b"id" => id = Some(value),
                _ => {}
            }
        }
    }
    let id = id.map_or_else(|| Some(String::new()), record_id)?;
    match state? {
        b"working" => Some(Status::Record { id, works: true }),
        b"idle" | b"done" | b"blocked" | b"error" => Some(Status::Record { id, works: false }),
        b"clear" => Some(Status::Clear { id }),
        _ => None,
    }
}

/// The `id` of a record: names with a `/` between them, if the protocol
/// allows it.
fn record_id(value: &[u8]) -> Option<String> {
    let name = |byte: &u8| byte.is_ascii_alphanumeric() || b"_.+-".contains(byte);
    let valid = value.len() <= MAX_ID
        && value.split(|&byte| byte == b'/').count() <= MAX_SEGMENTS
        && value
            .split(|&byte| byte == b'/')
            .all(|segment| (1..=MAX_SEGMENT).contains(&segment.len()) && segment.iter().all(name));
    valid
        .then(|| String::from_utf8(value.to_vec()).ok())
        .flatten()
}

/// What the text of an OSC 9 says of the progress, `4;state;percent`: it
/// goes on with a percentage, 1, or without one, 3. `None` for another
/// OSC 9.
pub(super) fn progress(text: &[u8]) -> Option<Status> {
    let state = text.strip_prefix(b"4;")?;
    let state = state.split(|&byte| byte == b';').next()?;
    Some(Status::Progress(matches!(state, b"1" | b"3")))
}

/// What the programs of a terminal said of their work.
#[derive(Clone, Debug, Default)]
pub(super) struct Statuses {
    /// The records of OSC 7501, by their `id`, and whether each one works:
    /// the one that was given last, at the end.
    records: Vec<(String, bool)>,
    /// The progress of OSC 9;4 goes on.
    progress: bool,
}

impl Statuses {
    /// Takes what a program said.
    pub fn apply(&mut self, status: Status) {
        match status {
            Status::Question => {}
            Status::Record { id, works } => {
                self.records.retain(|(record, _)| *record != id);
                if self.records.len() == MAX_RECORDS {
                    self.records.remove(0);
                }
                self.records.push((id, works));
            }
            Status::Clear { id } if id.is_empty() => self.records.clear(),
            Status::Clear { id } => self.records.retain(|(record, _)| {
                record
                    .strip_prefix(&id)
                    .is_none_or(|below| !below.is_empty() && !below.starts_with('/'))
            }),
            Status::Progress(works) => self.progress = works,
        }
    }

    /// The programs that said it ended, or the terminal was reset.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// What they tell. The records go before the progress, which the
    /// programs that give both also give to the other terminals.
    pub fn work(&self) -> Work {
        if self.records.is_empty() {
            if self.progress {
                Work::Working
            } else {
                Work::Unknown
            }
        } else if self.records.iter().any(|&(_, works)| works) {
            Work::Working
        } else {
            Work::Resting
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str, works: bool) -> Option<Status> {
        let id = id.to_owned();
        Some(Status::Record { id, works })
    }

    fn clear(id: &str) -> Option<Status> {
        Some(Status::Clear { id: id.to_owned() })
    }

    /// What the programs tell after `texts`, the ones of their OSC 7501.
    fn told(texts: &[&str]) -> Work {
        let mut statuses = Statuses::default();
        for text in texts {
            if let Some(status) = status(text.as_bytes()) {
                statuses.apply(status);
            }
        }
        statuses.work()
    }

    #[test]
    fn a_status_has_a_state_and_the_id_of_its_record() {
        for (text, expected) in [
            ("state=working", record("", true)),
            ("state=idle", record("", false)),
            ("state=done", record("", false)),
            ("state=blocked:kind=permission", record("", false)),
            ("state=error", record("", false)),
            ("state=clear", clear("")),
            ("state=clear:id=build", clear("build")),
            (
                "id=build/test_1.2+x-y:state=working",
                record("build/test_1.2+x-y", true),
            ),
            // With spaces around, and with other keys, whatever they say.
            (" state = working : id = a ", record("a", true)),
            ("app=copilot:state=working:msg=!:x", record("", true)),
            // The last one of each key.
            ("state=busy:id=a b:id=c:state=working", record("c", true)),
            ("?", Some(Status::Question)),
        ] {
            assert_eq!(status(text.as_bytes()), expected, "{text}");
        }
    }

    #[test]
    fn what_is_not_a_status_is_ignored() {
        for text in [
            "",
            "working",
            "State=working",
            "state=",
            "state=Working",
            "state=busy",
            // The last one is not a state.
            "state=working:state=busy",
            "id=a",
            "?:state=working2",
            // The root record does not take one with a wrong id.
            "state=working:id=",
            "state=working:id=a b",
            "state=working:id=/a",
            "state=working:id=a/",
            "state=working:id=a//b",
            "state=working:id=a,b",
            "state=working:id=\u{e1}",
        ] {
            assert_eq!(status(text.as_bytes()), None, "{text}");
        }
    }

    #[test]
    fn a_status_has_limits() {
        let with_id = |id: &str| status(format!("state=working:id={id}").as_bytes());
        let segment = "x".repeat(32);
        assert_eq!(with_id(&segment), record(&segment, true));
        assert_eq!(with_id(&"x".repeat(33)), None);
        assert_eq!(with_id("a/b/c/d/e/f/g/h"), record("a/b/c/d/e/f/g/h", true));
        assert_eq!(with_id("a/b/c/d/e/f/g/h/i"), None);
        // 128 bytes, and one more.
        let long = [&segment[..], &segment, &segment, &segment[3..]].join("/");
        assert_eq!(with_id(&long), record(&long, true));
        assert_eq!(with_id(&format!("{long}x")), None);

        // A whole sequence of 4096 bytes, and of one more.
        let of = |len: usize| {
            let rest = len - "\x1b]7501;state=working:msg=\x1b\\".len();
            format!("state=working:msg={}", "x".repeat(rest))
        };
        assert_eq!(status(of(4096).as_bytes()), record("", true));
        assert_eq!(status(of(4097).as_bytes()), None);
    }

    #[test]
    fn a_progress_goes_on_with_or_without_a_percentage() {
        for (text, works) in [
            ("4;1;50", true),
            ("4;3", true),
            ("4;3;0", true),
            ("4;0", false),
            ("4;0;0", false),
            ("4;2;50", false),
            ("4;4;50", false),
            ("4;", false),
            ("4;11", false),
        ] {
            assert_eq!(
                progress(text.as_bytes()),
                Some(Status::Progress(works)),
                "{text}"
            );
        }
        for text in ["", "4", "9;C:\\x", "41;1", "hello"] {
            assert_eq!(progress(text.as_bytes()), None, "{text}");
        }
    }

    #[test]
    fn something_works_while_one_of_the_records_does() {
        assert_eq!(told(&[]), Work::Unknown);
        assert_eq!(told(&["state=working"]), Work::Working);
        assert_eq!(told(&["state=working", "state=idle"]), Work::Resting);
        // A part of the program works while the program waits.
        let part = ["state=working:id=a", "state=idle"];
        assert_eq!(told(&part), Work::Working);
        assert_eq!(
            told(&[&part[..], &["state=done:id=a"]].concat()),
            Work::Resting
        );
        // What is ignored changes nothing.
        assert_eq!(told(&["state=working", "state=idle:id="]), Work::Working);
    }

    #[test]
    fn a_record_goes_with_the_ones_below_it() {
        let with =
            |last: &str| told(&["state=working:id=build/test", "state=idle:id=builder", last]);
        assert_eq!(with("state=clear:id=build"), Work::Resting);
        assert_eq!(with("state=clear:id=build/test"), Work::Resting);
        // Its name starts as the other one, or is below it.
        assert_eq!(with("state=clear:id=buil"), Work::Working);
        assert_eq!(with("state=clear:id=build/test/one"), Work::Working);
        // Without an id, all of them go.
        assert_eq!(with("state=clear"), Work::Unknown);
    }

    #[test]
    fn one_record_more_than_the_maximum_drops_the_oldest() {
        let mut texts = vec!["state=working:id=first".to_owned()];
        texts.extend((1..MAX_RECORDS).map(|n| format!("state=idle:id=r{n}")));
        let told = |texts: &[String]| {
            let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
            self::told(&texts)
        };
        assert_eq!(told(&texts), Work::Working);
        // One that is there is not one more, and becomes the newest.
        texts.push("state=idle:id=r1".to_owned());
        assert_eq!(told(&texts), Work::Working);
        texts.push("state=working:id=first".to_owned());
        texts.push("state=idle:id=last".to_owned());
        assert_eq!(told(&texts), Work::Working);
        texts.extend((1..MAX_RECORDS).map(|n| format!("state=idle:id=s{n}")));
        assert_eq!(told(&texts), Work::Resting);
    }

    #[test]
    fn the_progress_tells_while_there_are_no_records() {
        let mut statuses = Statuses::default();
        statuses.apply(Status::Progress(true));
        assert_eq!(statuses.work(), Work::Working);
        statuses.apply(status(b"state=idle").unwrap());
        assert_eq!(statuses.work(), Work::Resting);
        statuses.apply(status(b"state=clear").unwrap());
        assert_eq!(statuses.work(), Work::Working);
        statuses.apply(Status::Progress(false));
        assert_eq!(statuses.work(), Work::Unknown);
        statuses.apply(Status::Progress(true));
        statuses.apply(status(b"state=working").unwrap());
        statuses.clear();
        assert_eq!(statuses.work(), Work::Unknown);
    }
}
