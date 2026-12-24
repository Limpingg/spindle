//! Spindle: where the seconds go, at INFO level in the ordinary log, so a
//! log from Nick's PC answers "what is slow" without a verbose run.
//!
//! Three kinds of lines:
//! - `startup: <milestone> at <ms> ms`, once per milestone, measured from
//!   the process start: first frame, signed in, playback session ready,
//!   playlists listed, home loaded, friends loaded.
//! - `play: sound after <ms> ms (<what>)` for every play the user starts:
//!   from the click to the first second of audio reported by the player.
//! - `frame: <step> took <ms> ms` for a step of a frame that froze the
//!   window for a moment.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static STARTED: OnceLock<Instant> = OnceLock::new();
static SEEN: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
type Play = Option<(Instant, String)>;
#[cfg(not(test))]
static PLAY: Mutex<Play> = Mutex::new(None);

/// The play being timed.
#[cfg(not(test))]
fn with_play<T>(run: impl FnOnce(&mut Play) -> T) -> Option<T> {
    PLAY.lock().ok().map(|mut play| run(&mut play))
}

/// Tests run side by side, and each has a clock of its own.
#[cfg(test)]
fn with_play<T>(run: impl FnOnce(&mut Play) -> T) -> Option<T> {
    thread_local!(static PLAY: std::cell::RefCell<Play> = const { std::cell::RefCell::new(None) });
    Some(PLAY.with_borrow_mut(run))
}

/// Marks the process start. Called first thing; later calls change nothing.
pub fn start() {
    STARTED.get_or_init(Instant::now);
}

/// A step of one frame this long is worth a line.
const LONG_STEP: std::time::Duration = std::time::Duration::from_millis(80);

/// Runs one step of a frame and logs it when it holds the window up:
/// `frame: <step> took <ms> ms`. The stall warning says that the window
/// froze; this says where.
pub fn step<T>(name: &'static str, run: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let result = run();
    let took = started.elapsed();
    // The first frames load fonts and pictures; `startup:` lines cover them.
    if took >= LONG_STEP && since_start_ms() > 1500 {
        log::info!("frame: {name} took {} ms", took.as_millis());
    }
    result
}

/// Milliseconds since [`start`].
pub fn since_start_ms() -> u128 {
    STARTED.get_or_init(Instant::now).elapsed().as_millis()
}

/// Logs a startup milestone the first time it is reached.
pub fn milestone(name: &'static str) {
    let seen = SEEN.get_or_init(|| Mutex::new(HashSet::new()));
    let first = seen
        .lock()
        .map(|mut seen| seen.insert(name))
        .unwrap_or(false);
    if first {
        log::info!("startup: {name} at {} ms", since_start_ms());
    }
}

/// The user asked for `what` to play; the clock starts.
pub fn play_requested(what: String) {
    with_play(|play| *play = Some((Instant::now(), what)));
}

/// The player reports sound. Logs the wait since the request, once.
pub fn playing() {
    if let Some((at, what)) = with_play(Option::take).flatten() {
        log::info!("play: sound after {} ms ({what})", at.elapsed().as_millis());
    }
}

/// What the clock is running for, if a play is still waiting for sound.
#[cfg(test)]
pub fn pending_play() -> Option<String> {
    with_play(|play| play.as_ref().map(|(_, what)| what.clone())).flatten()
}

/// The request was dropped or superseded: nothing to time.
pub fn play_cancelled() {
    with_play(|play| *play = None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_milestone_is_counted_once_and_a_play_is_timed_once() {
        start();
        milestone("test milestone");
        milestone("test milestone");
        play_requested("spotify:track:x".into());
        assert_eq!(pending_play().as_deref(), Some("spotify:track:x"));
        playing();
        assert_eq!(pending_play(), None);
        assert_eq!(step("a step", || 7), 7);
    }
}
