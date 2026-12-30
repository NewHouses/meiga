//! When to draw the next frame: at most one per interval, as decided in ADR
//! 0005 (`docs/adr/0005-fios-e-fotogramas.md`).

use std::time::{Duration, Instant};

use crate::config::MaxFps;

/// The interval between frames with `max_fps`, in a remote session or not.
/// With `auto`, 30 frames per second in remote sessions (Remote Desktop) and
/// 60 locally, as decided in ADR 0017
/// (`docs/adr/0017-os-fotogramas-por-escritorio-remoto.md`) with the
/// measurements of subphase 1.10; 30 or 60 are the same in any session
/// (subphase 8.4).
pub const fn interval(max_fps: MaxFps, remote: bool) -> Duration {
    Duration::from_nanos(1_000_000_000 / max_fps.fps(remote) as u64)
}

/// The interval between frames while the output goes by too fast to read
/// ([`Flood`]).
const FLOOD_INTERVAL: Duration = Duration::from_millis(100);
/// How many times the output has to go over the whole screen between two
/// frames, and in how many frames in a row, to go by too fast.
const FLOOD_SCREENS: usize = 2;
const FLOOD_FRAMES: u32 = 3;
/// How long the frames come at their usual pace after the user does
/// something in the window.
const ATTENTION: Duration = Duration::from_secs(1);

/// Tells when the output goes by too fast to read, as when a program prints a
/// big file: some of it was never on the screen in the last frames, and
/// nothing of each one was in the next one. Then 10 frames per second are
/// enough. Each one costs the whole window to meiga, to DWM and, above all,
/// to the Remote Desktop (ADR 0060).
///
/// As the `fastScroll` of xterm, which does not draw while the output scrolls
/// everything out of the screen. The frames come at their usual pace again as
/// soon as something of the one before is still there, and while the user
/// does something in the window, such as typing or scrolling.
#[derive(Clone, Debug, Default)]
pub struct Flood {
    /// How many frames in a row came after the output went over the whole
    /// screen enough times.
    frames: u32,
    /// When the user last did something in the window.
    touched: Option<Instant>,
}

impl Flood {
    pub const fn new() -> Self {
        Self {
            frames: 0,
            touched: None,
        }
    }

    /// A frame shows an output that went over the whole screen `screens`
    /// times since the frame before.
    pub fn updated(&mut self, screens: usize) {
        self.frames = if screens >= FLOOD_SCREENS {
            self.frames.saturating_add(1)
        } else {
            0
        };
    }

    /// The user did something in the window at `now`.
    pub fn touched(&mut self, now: Instant) {
        self.touched = Some(now);
    }

    /// The interval between frames at `now`, which is usually `interval`.
    pub fn interval(&self, now: Instant, interval: Duration) -> Duration {
        let attended = (self.touched)
            .is_some_and(|touched| now.saturating_duration_since(touched) < ATTENTION);
        if self.frames >= FLOOD_FRAMES && !attended {
            interval.max(FLOOD_INTERVAL)
        } else {
            interval
        }
    }
}

/// What to do after a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// Draw the frame now.
    Now,
    /// Draw it after this time: start a timer.
    After(Duration),
    /// A frame is already scheduled, and it will show the change too.
    Scheduled,
}

/// Decides when to draw, so that there is at most one frame per interval and
/// the first change after a pause is drawn at once. A frame counts even if
/// it finds nothing to draw.
#[derive(Clone, Debug, Default)]
pub struct FramePacer {
    last_frame: Option<Instant>,
    due: Option<Instant>,
}

impl FramePacer {
    pub const fn new() -> Self {
        Self {
            last_frame: None,
            due: None,
        }
    }

    /// Something changed at `now`: when should the frame that shows it be
    /// drawn?
    pub fn request(&mut self, now: Instant, interval: Duration) -> Pace {
        if let Some(due) = self.due {
            // The timer is late, for example because messages kept arriving
            // and it never got its turn: do not wait for it.
            return if now >= due {
                Pace::Now
            } else {
                Pace::Scheduled
            };
        }
        let Some(due) = self.last_frame.and_then(|last| last.checked_add(interval)) else {
            return Pace::Now;
        };
        if now >= due {
            return Pace::Now;
        }
        self.due = Some(due);
        Pace::After(due - now)
    }

    /// From `now` on, the frames come at `interval`: if the one that is
    /// scheduled would come later than that, it comes when it says. Returns
    /// how long to wait for it now, to start the timer again.
    pub fn hurry(&mut self, now: Instant, interval: Duration) -> Option<Duration> {
        let due = self.last_frame?.checked_add(interval)?;
        if self.due? <= due {
            return None;
        }
        self.due = Some(due);
        Some(due.saturating_duration_since(now))
    }

    /// Whether a frame is scheduled.
    pub const fn is_scheduled(&self) -> bool {
        self.due.is_some()
    }

    /// Forgets the scheduled frame, for example because the window was
    /// minimized.
    pub fn cancel(&mut self) {
        self.due = None;
    }

    /// A frame brought the scene up to date at `now`, whether it drew
    /// something or not: the next one waits for the interval.
    pub fn updated(&mut self, now: Instant) {
        self.last_frame = Some(now);
        self.due = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INTERVAL: Duration = Duration::from_millis(33);

    fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    #[test]
    fn an_output_too_fast_to_read_makes_fewer_frames_from_the_third_one() {
        let now = Instant::now();
        let mut flood = Flood::new();
        for frames in 1..=5 {
            flood.updated(2 + frames);
            let wanted = if frames < 3 { INTERVAL } else { ms(100) };
            assert_eq!(flood.interval(now, INTERVAL), wanted, "{frames}");
        }
        // A longer interval stays.
        assert_eq!(flood.interval(now, ms(200)), ms(200));
        // Something of the frame before may be still there: it starts again.
        flood.updated(1);
        assert_eq!(flood.interval(now, INTERVAL), INTERVAL);
        flood.updated(9);
        flood.updated(9);
        assert_eq!(flood.interval(now, INTERVAL), INTERVAL);
        flood.updated(9);
        assert_eq!(flood.interval(now, INTERVAL), ms(100));
    }

    #[test]
    fn while_the_user_does_something_the_frames_come_at_their_pace() {
        let start = Instant::now();
        let mut flood = Flood::new();
        (0..5).for_each(|_| flood.updated(9));
        flood.touched(start);
        assert_eq!(flood.interval(start, INTERVAL), INTERVAL);
        assert_eq!(flood.interval(start + ms(999), INTERVAL), INTERVAL);
        assert_eq!(flood.interval(start + ms(1000), INTERVAL), ms(100));
        flood.touched(start + ms(1500));
        assert_eq!(flood.interval(start + ms(2000), INTERVAL), INTERVAL);
        // It came after the frame started.
        assert_eq!(flood.interval(start + ms(1400), INTERVAL), INTERVAL);
    }

    #[test]
    fn a_frame_that_waits_comes_sooner_with_a_shorter_interval() {
        let start = Instant::now();
        let mut pacer = FramePacer::new();
        assert_eq!(pacer.hurry(start, INTERVAL), None);
        pacer.updated(start);
        assert_eq!(pacer.hurry(start, INTERVAL), None);
        assert!(!pacer.is_scheduled());
        let wait = pacer.request(start + ms(10), ms(100));
        assert_eq!(wait, Pace::After(ms(90)));
        let wait = pacer.hurry(start + ms(20), INTERVAL);
        assert_eq!(wait, Some(INTERVAL - ms(20)));
        // It is no longer later than that.
        assert_eq!(pacer.hurry(start + ms(25), INTERVAL), None);
        assert_eq!(pacer.request(start + INTERVAL, INTERVAL), Pace::Now);
        // The moment has already gone by: at once.
        pacer.updated(start);
        pacer.request(start + ms(10), ms(100));
        assert_eq!(pacer.hurry(start + ms(50), INTERVAL), Some(ms(0)));
    }

    #[test]
    fn the_first_change_is_drawn_at_once() {
        let mut pacer = FramePacer::new();
        assert_eq!(pacer.request(Instant::now(), INTERVAL), Pace::Now);
    }

    #[test]
    fn a_change_inside_the_interval_waits_for_the_rest_of_it() {
        let start = Instant::now();
        let mut pacer = FramePacer::new();
        pacer.updated(start);
        assert_eq!(pacer.request(start + ms(10), INTERVAL), Pace::After(ms(23)));
        assert!(pacer.is_scheduled());
        assert_eq!(pacer.request(start + ms(20), INTERVAL), Pace::Scheduled);
    }

    #[test]
    fn a_change_after_the_interval_is_drawn_at_once() {
        let start = Instant::now();
        let mut pacer = FramePacer::new();
        pacer.updated(start);
        assert_eq!(pacer.request(start + ms(33), INTERVAL), Pace::Now);
        assert_eq!(pacer.request(start + ms(500), INTERVAL), Pace::Now);
    }

    #[test]
    fn a_late_timer_does_not_delay_the_frame() {
        let start = Instant::now();
        let mut pacer = FramePacer::new();
        pacer.updated(start);
        assert_eq!(pacer.request(start + ms(1), INTERVAL), Pace::After(ms(32)));
        assert_eq!(pacer.request(start + ms(34), INTERVAL), Pace::Now);
    }

    #[test]
    fn updating_and_cancelling_end_the_wait() {
        let start = Instant::now();
        let mut pacer = FramePacer::new();
        pacer.updated(start);
        pacer.request(start + ms(1), INTERVAL);
        pacer.cancel();
        assert!(!pacer.is_scheduled());
        pacer.request(start + ms(2), INTERVAL);
        pacer.updated(start + ms(33));
        assert!(!pacer.is_scheduled());
        assert_eq!(pacer.request(start + ms(40), INTERVAL), Pace::After(ms(26)));
    }

    #[test]
    fn auto_is_30_fps_in_remote_sessions_and_60_locally() {
        assert_eq!(
            interval(MaxFps::Auto, true),
            Duration::from_nanos(33_333_333)
        );
        assert_eq!(
            interval(MaxFps::Auto, false),
            Duration::from_nanos(16_666_666)
        );
    }

    #[test]
    fn thirty_or_sixty_fps_are_the_same_in_any_session() {
        for remote in [false, true] {
            assert_eq!(
                interval(MaxFps::Thirty, remote),
                Duration::from_nanos(33_333_333)
            );
            assert_eq!(
                interval(MaxFps::Sixty, remote),
                Duration::from_nanos(16_666_666)
            );
        }
    }
}
