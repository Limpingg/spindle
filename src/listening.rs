//! Spindle: how much music the listener played, for the line across the
//! bottom of the window: this session, today, this year and all time.
//!
//! Time counts while a song plays, wherever it plays (this computer or a
//! device Spindle shows), and a song counts once it has played 30 seconds,
//! as Spotify counts a stream. Kept in `listening.json` in the state folder.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Play time after which a song counts as played, as Spotify counts one.
const COUNTS_AFTER_MS: u64 = 30_000;
/// The longest stretch one look adds: passes come at most every 30 s (the
/// tray's longest sleep), and a longer gap is a computer that slept.
const LONGEST_STEP: Duration = Duration::from_secs(35);
/// How often a changed count is written to disk.
const SAVE_EVERY: Duration = Duration::from_secs(300);

/// Songs and play time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub songs: u32,
    pub ms: u64,
}

impl Tally {
    fn add_time(&mut self, ms: u64) {
        self.ms = self.ms.saturating_add(ms);
    }

    fn add_song(&mut self) {
        self.songs = self.songs.saturating_add(1);
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    all: Tally,
    /// By local date, "2026-12-10".
    #[serde(default)]
    days: BTreeMap<String, Tally>,
    /// Plays of each song by year ("2026"), then by URI, for the top lists.
    #[serde(default)]
    songs: BTreeMap<String, BTreeMap<String, Played>>,
}

/// One song's plays in a year.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub title: String,
    pub artist: String,
    pub plays: u32,
}

/// The song playing now, as last seen.
struct Song {
    uri: String,
    ms: u64,
    counted: bool,
}

pub struct Listening {
    saved: Saved,
    session: Tally,
    song: Option<Song>,
    last_look: Option<Instant>,
    dirty: bool,
    saved_at: Instant,
}

impl Listening {
    /// Reads the counts kept at `path`; `None` starts from nothing.
    pub fn load(path: Option<PathBuf>) -> Self {
        // A file that does not read (cut short, or from a newer Spindle) is
        // set aside, not overwritten: the totals in it are years of plays.
        let saved = path
            .as_ref()
            .and_then(|path| Some((path, std::fs::read(path).ok()?)))
            .and_then(|(path, bytes)| match serde_json::from_slice(&bytes) {
                Ok(saved) => Some(saved),
                Err(error) => {
                    let aside = path.with_extension("unreadable.json");
                    log::warn!(
                        "the listening counts did not read ({error}); kept as {}",
                        aside.display()
                    );
                    let _ = std::fs::rename(path, aside);
                    None
                }
            })
            .unwrap_or_default();
        Self {
            saved,
            session: Tally::default(),
            song: None,
            last_look: None,
            dirty: false,
            saved_at: Instant::now(),
        }
    }

    /// One look at what plays: its URI and whether it plays. `today` is the
    /// local date ("2026-12-10").
    ///
    /// True when the song just counted as played (it reached 30 seconds):
    /// the caller then names it with [`Listening::credit`].
    pub fn look(&mut self, playing: Option<(&str, bool)>, today: &str) -> bool {
        self.look_at(playing, today, Instant::now())
    }

    /// Adds one play of a song to its year, for the top songs and artists.
    pub fn credit(&mut self, today: &str, uri: &str, title: &str, artist: &str) {
        let year = today.get(..4).unwrap_or(today).to_string();
        let played = self
            .saved
            .songs
            .entry(year)
            .or_default()
            .entry(uri.to_string())
            .or_default();
        played.title = title.to_string();
        played.artist = artist.to_string();
        played.plays = played.plays.saturating_add(1);
        self.dirty = true;
    }

    /// The year's most played songs, most first.
    pub fn top_songs(&self, today: &str, count: usize) -> Vec<Played> {
        let year = today.get(..4).unwrap_or(today);
        // Sorted by reference: only the few shown are copied, on each
        // frame the stats are open.
        let mut songs: Vec<&Played> = self
            .saved
            .songs
            .get(year)
            .map(|songs| songs.values().collect())
            .unwrap_or_default();
        songs.sort_by(|a, b| b.plays.cmp(&a.plays).then_with(|| a.title.cmp(&b.title)));
        songs.into_iter().take(count).cloned().collect()
    }

    /// The year's most played artists with their plays, most first.
    pub fn top_artists(&self, today: &str, count: usize) -> Vec<(String, u32)> {
        let year = today.get(..4).unwrap_or(today);
        let mut plays: BTreeMap<&str, u32> = BTreeMap::new();
        for song in self.saved.songs.get(year).into_iter().flat_map(BTreeMap::values) {
            if !song.artist.is_empty() {
                *plays.entry(song.artist.as_str()).or_default() += song.plays;
            }
        }
        let mut artists: Vec<(&str, u32)> = plays.into_iter().collect();
        artists.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        artists
            .into_iter()
            .take(count)
            .map(|(artist, plays)| (artist.to_string(), plays))
            .collect()
    }

    fn look_at(&mut self, playing: Option<(&str, bool)>, today: &str, now: Instant) -> bool {
        let step = self
            .last_look
            .map(|last| now.saturating_duration_since(last))
            .filter(|step| *step <= LONGEST_STEP);
        let Some((uri, true)) = playing else {
            self.last_look = None;
            return false;
        };
        self.last_look = Some(now);
        if self.song.as_ref().is_none_or(|song| song.uri != uri) {
            self.song = Some(Song {
                uri: uri.to_string(),
                ms: 0,
                counted: false,
            });
        }
        let Some(step) = step else {
            return false;
        };
        let ms = step.as_millis() as u64;
        if ms == 0 {
            return false;
        }
        let day = self.saved.days.entry(today.to_string()).or_default();
        day.add_time(ms);
        self.saved.all.add_time(ms);
        self.session.add_time(ms);
        let mut counted = false;
        if let Some(song) = &mut self.song {
            song.ms += ms;
            if !song.counted && song.ms >= COUNTS_AFTER_MS {
                song.counted = true;
                counted = true;
                day.add_song();
                self.saved.all.add_song();
                self.session.add_song();
            }
        }
        self.dirty = true;
        counted
    }

    pub fn session(&self) -> Tally {
        self.session
    }

    pub fn day(&self, today: &str) -> Tally {
        self.saved.days.get(today).copied().unwrap_or_default()
    }

    /// The days of `today`'s year, added up.
    pub fn year(&self, today: &str) -> Tally {
        let year = today.get(..4).unwrap_or(today);
        self.saved
            .days
            .iter()
            .filter(|(day, _)| day.starts_with(year))
            .fold(Tally::default(), |mut sum, (_, tally)| {
                sum.songs = sum.songs.saturating_add(tally.songs);
                sum.ms = sum.ms.saturating_add(tally.ms);
                sum
            })
    }

    pub fn all(&self) -> Tally {
        self.saved.all
    }

    /// The counts to write, when they changed and a minute has passed (or
    /// at once with `now`). The caller hands the text to the file writer,
    /// which keeps the disk off the UI thread.
    pub fn to_save(&mut self, now: bool) -> Option<String> {
        if !self.dirty || (!now && self.saved_at.elapsed() < SAVE_EVERY) {
            return None;
        }
        self.saved_at = Instant::now();
        self.dirty = false;
        serde_json::to_string(&self.saved)
            .inspect_err(|error| log::warn!("could not save the listening counts: {error}"))
            .ok()
    }
}

/// Today's local date, "2026-12-10".
pub fn today() -> String {
    jiff::ZonedDateTime::now().date().to_string()
}

/// "48 min", "2 hr 5 min", "1,204 hr".
pub fn time(ms: u64) -> String {
    let minutes = ms / 60_000;
    let hours = minutes / 60;
    if hours == 0 {
        format!("{minutes} min")
    } else if hours < 100 {
        format!("{hours} hr {} min", minutes % 60)
    } else {
        format!("{} hr", thousands(hours))
    }
}

/// 1204 as "1,204".
pub fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listen(listening: &mut Listening, uri: &str, seconds: u64, start: Instant) -> Instant {
        // Looks every 10 s, as a slow pass would.
        let mut now = start;
        listening.look_at(Some((uri, true)), "2026-12-10", now);
        for _ in 0..seconds / 10 {
            now += Duration::from_secs(10);
            listening.look_at(Some((uri, true)), "2026-12-10", now);
        }
        now
    }

    #[test]
    fn a_song_counts_after_thirty_seconds_and_once() {
        let mut listening = Listening::load(None);
        let start = Instant::now();
        let now = listen(&mut listening, "spotify:track:a", 20, start);
        assert_eq!(listening.session().songs, 0);
        let now = listen(&mut listening, "spotify:track:a", 200, now);
        assert_eq!(listening.session().songs, 1);
        assert_eq!(listening.session().ms, 220_000);
        listen(&mut listening, "spotify:track:b", 40, now);
        assert_eq!(listening.session().songs, 2);
        assert_eq!(listening.day("2026-12-10").songs, 2);
        assert_eq!(listening.year("2026-12-10").songs, 2);
        assert_eq!(listening.all().songs, 2);
    }

    #[test]
    fn paused_time_and_sleep_do_not_count() {
        let mut listening = Listening::load(None);
        let start = Instant::now();
        let now = listen(&mut listening, "spotify:track:a", 10, start);
        listening.look_at(Some(("spotify:track:a", false)), "2026-12-10", now);
        let later = now + Duration::from_secs(600);
        listening.look_at(Some(("spotify:track:a", true)), "2026-12-10", later);
        assert_eq!(listening.session().ms, 10_000);
        // A computer asleep between two looks while playing.
        let woke = later + Duration::from_secs(3_600);
        listening.look_at(Some(("spotify:track:a", true)), "2026-12-10", woke);
        assert_eq!(listening.session().ms, 10_000);
    }

    #[test]
    fn top_songs_and_artists_rank_by_plays() {
        let mut listening = Listening::load(None);
        for _ in 0..3 {
            listening.credit("2026-12-10", "spotify:track:a", "No Blame", "Baby Keem");
        }
        listening.credit("2026-12-10", "spotify:track:b", "E85", "Don Toliver");
        listening.credit("2026-12-10", "spotify:track:c", "ANGEL", "Don Toliver");
        listening.credit("2025-01-01", "spotify:track:d", "Old", "Someone");
        let songs = listening.top_songs("2026-12-11", 2);
        assert_eq!(songs[0].title, "No Blame");
        assert_eq!(songs[0].plays, 3);
        assert_eq!(songs.len(), 2);
        let artists = listening.top_artists("2026-12-11", 5);
        assert_eq!(artists, [("Baby Keem".to_string(), 3), ("Don Toliver".to_string(), 2)]);
    }

    #[test]
    fn times_and_numbers_read_plainly() {
        assert_eq!(time(48 * 60_000), "48 min");
        assert_eq!(time(125 * 60_000), "2 hr 5 min");
        assert_eq!(time(1_204 * 3_600_000), "1,204 hr");
        assert_eq!(thousands(1_204), "1,204");
        assert_eq!(thousands(999), "999");
    }
}
