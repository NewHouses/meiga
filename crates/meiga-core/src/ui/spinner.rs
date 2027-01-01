//! The spinner of a tab, a ring that turns while something works in it
//! (subphase 10.3, ADR 0068): whether it shows, and the step of its turn.

use std::time::{Duration, Instant};

/// How long something works before its tab tells it: most of the commands end
/// before, and their spinner would only flash.
const DELAY: Duration = Duration::from_millis(500);

/// The steps of a turn of the rings, and how long each one lasts: a turn
/// takes about a second.
pub const STEPS: u32 = 12;
const STEP: Duration = Duration::from_millis(80);

/// Whether a tab shows its spinner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spinner {
    /// Nothing works.
    #[default]
    Hidden,
    /// Something works: it shows at this moment, if it still does.
    Waiting(Instant),
    /// Something works since longer ago.
    Shown,
}

impl Spinner {
    /// Something works in the tab since `now` at the latest, or nothing does:
    /// then it hides at once.
    pub fn set(&mut self, works: bool, now: Instant) {
        if !works {
            *self = Self::Hidden;
        } else if *self == Self::Hidden {
            *self = now.checked_add(DELAY).map_or(Self::Shown, Self::Waiting);
        }
    }

    /// The time is `now`: it shows, if it waited until then. Returns when it
    /// has to know the time again, if it still waits.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        match *self {
            Self::Waiting(until) if now < until => Some(until),
            Self::Waiting(_) => {
                *self = Self::Shown;
                None
            }
            Self::Hidden | Self::Shown => None,
        }
    }

    /// Whether the tab shows it.
    pub const fn shows(self) -> bool {
        matches!(self, Self::Shown)
    }
}

/// The turn of the rings that the bar shows, which are all at the same step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    /// Since when they turn, while there is one.
    since: Option<Instant>,
    step: u32,
}

impl Turn {
    /// The step of the rings, from 0 to [`STEPS`], which it does not reach.
    pub const fn step(self) -> u32 {
        self.step
    }

    /// The time is `now`, and the bar shows a ring. Returns whether the rings
    /// are at another step, and when the next one comes: a frame that comes
    /// late skips the steps that it missed.
    pub fn tick(&mut self, now: Instant) -> (bool, Option<Instant>) {
        let since = *self.since.get_or_insert(now);
        let passed = now.saturating_duration_since(since).as_nanos();
        let step = passed / STEP.as_nanos() % u128::from(STEPS);
        // Less than a step.
        let into_step = Duration::from_nanos((passed % STEP.as_nanos()) as u64);
        let old = self.step;
        self.step = step as u32;
        (
            self.step != old,
            now.checked_add(STEP.saturating_sub(into_step)),
        )
    }

    /// The bar shows no ring: the next one starts a turn.
    pub fn stop(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spinner_shows_once_something_works_for_a_while_and_hides_at_once() {
        let start = Instant::now();
        let mut spinner = Spinner::default();
        assert_eq!(spinner.tick(start), None);
        assert!(!spinner.shows());

        spinner.set(true, start);
        let due = start + DELAY;
        assert_eq!(spinner.tick(start), Some(due));
        // Something else that says that it works does not start it again.
        let later = due - Duration::from_millis(1);
        spinner.set(true, later);
        assert_eq!(spinner.tick(later), Some(due));
        assert!(!spinner.shows());
        assert_eq!(spinner.tick(due), None);
        assert!(spinner.shows());
        spinner.set(true, due);
        assert_eq!(spinner.tick(due), None);
        assert!(spinner.shows());

        spinner.set(false, due);
        assert!(!spinner.shows());
        assert_eq!(spinner.tick(due), None);
        // The next command waits again, and one that ends before shows none.
        spinner.set(true, due);
        assert_eq!(spinner.tick(due), Some(due + DELAY));
        spinner.set(false, due);
        assert_eq!(spinner.tick(due + DELAY), None);
        assert!(!spinner.shows());
    }

    #[test]
    fn the_rings_go_a_step_further_each_time_and_around() {
        let start = Instant::now();
        let mut turn = Turn::default();
        assert_eq!(turn.tick(start), (false, Some(start + STEP)));
        // A frame in the middle of a step leaves them there.
        let middle = start + STEP / 4;
        assert_eq!(turn.tick(middle), (false, Some(start + STEP)));
        assert_eq!(turn.step(), 0);
        for step in 1..=STEPS {
            let at = start + STEP * step;
            assert_eq!(turn.tick(at), (true, Some(at + STEP)));
            assert_eq!(turn.step(), step % STEPS);
        }
        // A late frame skips the steps that it missed, and the next one comes
        // at its time.
        let late = start + STEP * (STEPS + 3) + STEP / 2;
        assert_eq!(turn.tick(late), (true, Some(start + STEP * (STEPS + 4))));
        assert_eq!(turn.step(), 3);
        // A whole turn later they look the same.
        let turned = late + STEP * STEPS;
        assert_eq!(turn.tick(turned), (false, Some(turned + STEP / 2)));
    }

    #[test]
    fn a_ring_after_none_starts_a_turn() {
        let start = Instant::now();
        let mut turn = Turn::default();
        turn.tick(start);
        turn.tick(start + STEP * 5);
        assert_eq!(turn.step(), 5);
        turn.stop();
        assert_eq!(turn.step(), 0);
        let later = start + STEP * 7 + STEP / 2;
        assert_eq!(turn.tick(later), (false, Some(later + STEP)));
        assert_eq!(turn.step(), 0);
    }
}
