//! Spindle: the sleep timer. Music pauses after a set time, or when the
//! song playing now ends. Set from the moon in the Queue panel's header.

use std::time::{Duration, Instant};

/// When the music pauses.
#[derive(Clone, Debug, PartialEq)]
pub enum SleepTimer {
    /// At this moment.
    At(Instant),
    /// When the song with this URI stops being the one playing.
    AfterSong(String),
}

/// The minutes the menu offers.
pub const CHOICES: [u64; 4] = [15, 30, 45, 60];

impl SleepTimer {
    pub fn in_minutes(minutes: u64) -> Self {
        Self::At(Instant::now() + Duration::from_secs(minutes * 60))
    }

    /// Whether it is time to pause, given the song playing now.
    pub fn due(&self, playing_uri: Option<&str>) -> bool {
        match self {
            Self::At(at) => Instant::now() >= *at,
            Self::AfterSong(uri) => playing_uri.is_some_and(|now| now != uri),
        }
    }

    /// Whole minutes left, rounded up, for a timer set in minutes.
    pub fn minutes_left(&self) -> Option<u64> {
        match self {
            Self::At(at) => {
                let left = at.saturating_duration_since(Instant::now()).as_millis() as u64;
                Some(left.div_ceil(60_000))
            }
            Self::AfterSong(_) => None,
        }
    }

    /// How long to wait before looking again.
    pub fn next_look(&self) -> Duration {
        match self {
            Self::At(at) => at
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(30)),
            Self::AfterSong(_) => Duration::from_secs(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timer_in_the_past_is_due() {
        let timer = SleepTimer::At(Instant::now() - Duration::from_secs(1));
        assert!(timer.due(None));
        assert_eq!(timer.minutes_left(), Some(0));
    }

    #[test]
    fn after_song_waits_for_another_song() {
        let timer = SleepTimer::AfterSong("spotify:track:a".into());
        assert!(!timer.due(Some("spotify:track:a")));
        assert!(!timer.due(None));
        assert!(timer.due(Some("spotify:track:b")));
    }

    #[test]
    fn minutes_round_up() {
        let timer = SleepTimer::At(Instant::now() + Duration::from_secs(61));
        assert_eq!(timer.minutes_left(), Some(2));
    }
}
