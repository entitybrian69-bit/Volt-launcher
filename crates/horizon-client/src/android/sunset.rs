//! The Volt Launcher sunset.
//!
//! Volt Launcher is retired in favour of **Volt +**, and the whole migration
//! is driven by two fixed instants rather than by when somebody happens to
//! update. Everyone reads the same clock, so a player who updates late sees a
//! shorter window, and nobody can reset it by reinstalling.
//!
//! Both instants are 5:00 PM Nepal time (UTC+05:45):
//!
//! * [`NOTICE_EPOCH`] — 28 November 2026: the 24-hour countdown starts.
//! * [`CLOSE_EPOCH`]  — 29 November 2026: Volt + is released, and this
//!   launcher stops running.
//!
//! The watermark file is a high-water mark of observed time, so moving the
//! device clock backwards cannot reopen a closed launcher.
use std::cell::Cell;
use std::path::{Path, PathBuf};

/// 28 November 2026, 17:00 NPT = 11:15 UTC.
const NOTICE_EPOCH: u64 = 1_795_864_500;
/// 29 November 2026, 17:00 NPT = 11:15 UTC.
const CLOSE_EPOCH: u64 = 1_795_950_900;

/// Which side of the sunset we are on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    /// Before the notice: the retirement has been announced but not counted down.
    Upcoming,
    /// Inside the 24-hour window: playable, with a live countdown.
    Countdown,
    /// The window has closed: the launcher no longer runs.
    Closed,
}

/// The retirement clock and the modal state that follows from it.
pub(crate) struct Sunset {
    watermark_path: PathBuf,
    announced_path: PathBuf,
    /// Highest instant ever observed on this install.
    watermark: Cell<u64>,
    /// Whether this launch has already raised its notice.
    raised: bool,
    /// Whether the retirement window is on screen right now.
    pub(crate) open: bool,
}

impl Sunset {
    pub(crate) fn load(home: &Path) -> Self {
        let watermark_path = home.join("sunset-watermark");
        let watermark = std::fs::read_to_string(&watermark_path)
            .ok()
            .and_then(|text| text.trim().parse::<u64>().ok())
            .unwrap_or(0);
        Self {
            announced_path: home.join("sunset-announced"),
            watermark_path,
            watermark: Cell::new(watermark),
            raised: false,
            open: false,
        }
    }

    /// Time as this install understands it: never earlier than anything it has
    /// already seen, so a rolled-back clock stays inside the window it left.
    pub(crate) fn now(&self) -> u64 {
        let seen = system_now();
        let mark = self.watermark.get();
        if seen > mark {
            if seen > mark.saturating_add(300) {
                let _ = std::fs::write(&self.watermark_path, seen.to_string());
            }
            self.watermark.set(seen);
            seen
        } else {
            mark
        }
    }

    pub(crate) fn phase(&self) -> Phase {
        let now = self.now();
        if now >= CLOSE_EPOCH {
            Phase::Closed
        } else if now >= NOTICE_EPOCH {
            Phase::Countdown
        } else {
            Phase::Upcoming
        }
    }

    /// Seconds left in the 24-hour window; zero once it has closed.
    pub(crate) fn remaining(&self) -> u64 {
        CLOSE_EPOCH.saturating_sub(self.now())
    }

    /// The launcher refuses to start a session once the window has closed.
    pub(crate) fn blocks_play(&self) -> bool {
        self.phase() == Phase::Closed
    }

    /// Decides, once per launch, whether the notice should be on screen.
    pub(crate) fn tick(&mut self) {
        match self.phase() {
            Phase::Closed => self.open = true,
            Phase::Countdown => {
                if !self.raised {
                    self.raised = true;
                    self.open = true;
                }
            }
            Phase::Upcoming => {
                if !self.raised && !self.announced() {
                    self.raised = true;
                    self.open = true;
                }
            }
        }
    }

    /// Closes the notice. Ignored once the window has closed: there is nowhere
    /// left to go, so the modal stays until the app is left.
    pub(crate) fn dismiss(&mut self) {
        match self.phase() {
            Phase::Closed => self.open = true,
            Phase::Upcoming => {
                self.open = false;
                self.mark_announced();
            }
            Phase::Countdown => self.open = false,
        }
    }

    fn announced(&self) -> bool {
        self.announced_path.exists()
    }

    fn mark_announced(&self) {
        let _ = std::fs::write(&self.announced_path, b"1");
    }
}

fn system_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `1d 04:32:11` while a day remains, `04:32:11` inside the last one.
pub(crate) fn format_remaining(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let minutes = (secs % 3_600) / 60;
    let seconds = secs % 60;
    if days > 0 {
        format!("{days}d {hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_instants_are_five_pm_nepal_time() {
        // 5:00 PM NPT is 11:15 UTC, so both instants sit on 15 past the hour.
        assert_eq!((NOTICE_EPOCH / 60) % 60, 15);
        assert_eq!((CLOSE_EPOCH / 60) % 60, 15);
        assert_eq!(CLOSE_EPOCH - NOTICE_EPOCH, 86_400);
    }

    #[test]
    fn remaining_reads_as_a_clock() {
        assert_eq!(format_remaining(86_399), "23:59:59");
        assert_eq!(format_remaining(86_400), "1d 00:00:00");
        assert_eq!(format_remaining(0), "00:00:00");
    }
}
