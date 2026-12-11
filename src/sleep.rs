//! Spindle: the sleep timer. Music pauses after a set time, or when the
//! song playing now ends. Set from the moon in the Queue panel's header.

use std::time::{Duration, Instant};

/// When the music pauses.
#[derive(Clone, Debug, PartialEq)]
pub enum SleepTimer {
    /// At this moment.
    At(Instant),
    /// When the song with this URI stops being the one playing, or starts
    /// over from the top (repeat one). The last look: position, when, and
    /// whether it played.
    AfterSong {
        uri: String,
        last_ms: u32,
        last_at: Instant,
        last_playing: bool,
    },
}

/// What the timer makes of the song playing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Keep waiting.
    Wait,
    /// Pause now.
    Pause,
}

/// A song whose position goes back after it was due to reach within this
/// much of its end has started over.
const NEAR_END_MS: u64 = 3_000;

/// The minutes the menu offers.
pub const CHOICES: [u64; 6] = [5, 10, 15, 30, 45, 60];

impl SleepTimer {
    pub fn in_minutes(minutes: u64) -> Self {
        Self::At(Instant::now() + Duration::from_secs(minutes * 60))
    }

    pub fn after_song(uri: String, position_ms: u32) -> Self {
        Self::AfterSong {
            uri,
            last_ms: position_ms,
            last_at: Instant::now(),
            last_playing: true,
        }
    }

    /// Whether it is time to pause, given the song playing now: its URI,
    /// position, length and whether it plays. Nothing known (a reconnect)
    /// keeps the timer waiting.
    pub fn verdict(&mut self, now: Option<(&str, u32, u32, bool)>) -> Verdict {
        match self {
            Self::At(at) => {
                if Instant::now() >= *at {
                    Verdict::Pause
                } else {
                    Verdict::Wait
                }
            }
            Self::AfterSong {
                uri,
                last_ms,
                last_at,
                last_playing,
            } => {
                let Some((playing_uri, position, duration, playing)) = now else {
                    return Verdict::Wait;
                };
                if playing_uri != uri {
                    return Verdict::Pause;
                }
                // Repeat one: the position went back, and the song had
                // played (by the clock since the last look, which can be
                // far apart behind a game) to its last seconds.
                let reached = u64::from(*last_ms)
                    + if *last_playing {
                        last_at.elapsed().as_millis() as u64
                    } else {
                        0
                    };
                let started_over = duration > 0
                    && u64::from(position) + 1_000 < u64::from(*last_ms).max(reached.min(u64::from(duration)))
                    && reached + NEAR_END_MS >= u64::from(duration);
                if started_over {
                    return Verdict::Pause;
                }
                *last_ms = position;
                *last_at = Instant::now();
                *last_playing = playing;
                Verdict::Wait
            }
        }
    }

    /// Whole minutes left, rounded up, for a timer set in minutes.
    pub fn minutes_left(&self) -> Option<u64> {
        match self {
            Self::At(at) => {
                let left = at.saturating_duration_since(Instant::now()).as_millis() as u64;
                Some(left.div_ceil(60_000))
            }
            Self::AfterSong { .. } => None,
        }
    }

    /// How long to wait before looking again.
    pub fn next_look(&self) -> Duration {
        match self {
            Self::At(at) => at
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(30)),
            Self::AfterSong { .. } => Duration::from_secs(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timer_in_the_past_is_due() {
        let mut timer = SleepTimer::At(Instant::now() - Duration::from_secs(1));
        assert_eq!(timer.verdict(None), Verdict::Pause);
        assert_eq!(timer.minutes_left(), Some(0));
    }

    #[test]
    fn after_song_waits_for_another_song() {
        let mut timer = SleepTimer::after_song("spotify:track:a".into(), 0);
        assert_eq!(timer.verdict(Some(("spotify:track:a", 1_000, 200_000, true))), Verdict::Wait);
        assert_eq!(timer.verdict(Some(("spotify:track:b", 0, 180_000, true))), Verdict::Pause);
    }

    #[test]
    fn after_song_pauses_when_repeat_starts_it_over() {
        let mut timer = SleepTimer::after_song("spotify:track:a".into(), 0);
        assert_eq!(timer.verdict(Some(("spotify:track:a", 60_000, 200_000, true))), Verdict::Wait);
        assert_eq!(
            timer.verdict(Some(("spotify:track:a", 10_000, 200_000, true))),
            Verdict::Wait,
            "a seek back mid song is not the end"
        );
        assert_eq!(timer.verdict(Some(("spotify:track:a", 199_000, 200_000, true))), Verdict::Wait);
        assert_eq!(timer.verdict(Some(("spotify:track:a", 500, 200_000, true))), Verdict::Pause);
    }

    #[test]
    fn after_song_sees_repeat_between_far_apart_looks() {
        let mut timer = SleepTimer::AfterSong {
            uri: "spotify:track:a".into(),
            last_ms: 190_000,
            last_at: Instant::now() - Duration::from_secs(20),
            last_playing: true,
        };
        assert_eq!(timer.verdict(Some(("spotify:track:a", 9_000, 200_000, true))), Verdict::Pause);
    }

    #[test]
    fn after_song_keeps_waiting_through_a_pause_near_the_end() {
        let mut timer = SleepTimer::after_song("spotify:track:a".into(), 0);
        assert_eq!(timer.verdict(Some(("spotify:track:a", 199_000, 200_000, false))), Verdict::Wait);
        assert_eq!(timer.verdict(Some(("spotify:track:a", 199_000, 200_000, false))), Verdict::Wait);
        assert_eq!(timer.verdict(None), Verdict::Wait, "a reconnect keeps it");
        assert_eq!(timer.verdict(Some(("spotify:track:b", 0, 200_000, true))), Verdict::Pause);
    }

    #[test]
    fn minutes_round_up() {
        let timer = SleepTimer::At(Instant::now() + Duration::from_secs(61));
        assert_eq!(timer.minutes_left(), Some(2));
    }
}
