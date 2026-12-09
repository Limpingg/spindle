//! Spindle: the memory saver, for computers with little RAM (a base Mac
//! with 8 GB shares it with the GPU, so every cover on screen costs RAM).
//!
//! With it on, artwork held in memory is capped at 24 MB instead of 64.
//! Whether it is on or not, a window nobody has seen for a minute (hidden,
//! minimized to the tray or behind a fullscreen game) lets go of all its
//! artwork and old pages, and on macOS hands the freed memory back to the
//! system; it all loads again from the disk cache when the window shows.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Computers with this much RAM or less get the memory saver by default.
const SMALL_RAM: u64 = 8 * 1024 * 1024 * 1024 + 512 * 1024 * 1024;

/// How long the window goes unseen before its artwork is let go.
pub const UNSEEN_FOR: Duration = Duration::from_secs(60);

/// Whether this computer's RAM is small enough for the saver by default.
pub fn small_ram() -> bool {
    static SMALL: OnceLock<bool> = OnceLock::new();
    *SMALL.get_or_init(|| {
        let mut system = sysinfo::System::new();
        system.refresh_memory();
        let total = system.total_memory();
        total > 0 && total <= SMALL_RAM
    })
}

/// When the window was last seen, and whether its memory went back since.
#[derive(Default)]
pub struct Unseen {
    since: Option<Instant>,
    released: bool,
}

impl Unseen {
    /// Called each pass with whether the window is unseen; true once, when
    /// it has been unseen long enough to let its memory go.
    pub fn release_now(&mut self, unseen: bool) -> bool {
        if !unseen {
            self.since = None;
            self.released = false;
            return false;
        }
        let since = *self.since.get_or_insert_with(Instant::now);
        if !self.released && since.elapsed() >= UNSEEN_FOR {
            self.released = true;
            return true;
        }
        false
    }

    /// How long until `release_now` is due, for the pass to wake then.
    pub fn due_in(&self) -> Option<Duration> {
        let since = self.since?;
        (!self.released).then(|| UNSEEN_FOR.saturating_sub(since.elapsed()))
    }
}

/// Hands memory the app has freed back to the system. macOS keeps freed
/// pages in the process until asked; elsewhere this does nothing.
pub fn return_memory() {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
        }
        // SAFETY: a null zone asks every zone; a goal of 0 means as much as
        // it can. The call only returns free pages.
        let freed = unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
        log::info!("memory saver: returned {} KB to macOS", freed / 1024);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_waits_for_a_minute_unseen_and_comes_once() {
        let mut unseen = Unseen::default();
        assert!(!unseen.release_now(true));
        assert!(unseen.due_in().is_some());
        unseen.since = Some(Instant::now() - UNSEEN_FOR);
        assert!(unseen.release_now(true));
        assert!(!unseen.release_now(true));
        assert_eq!(unseen.due_in(), None);
        assert!(!unseen.release_now(false));
        assert!(!unseen.release_now(true));
    }
}
