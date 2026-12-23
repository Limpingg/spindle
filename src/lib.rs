//! Spindle's internals, exposed so diagnostics and tests can reach them.

pub mod account_cache;
pub mod api;
pub mod app;
/// Spindle: notices a fullscreen game so the window stops drawing.
pub mod game_mode;
/// Spindle: Ctrl+Alt playback keys that work while a game has the focus.
pub mod hotkeys;
/// Spindle: pauses the music after a set time or at the end of a song.
pub mod sleep;
/// Spindle: the memory saver and letting go of memory while unseen.
pub mod lean;
pub mod discord;
pub mod listening;
pub mod shortcuts;
#[cfg(target_os = "linux")]
pub mod appearance;
pub mod auth;
pub mod autoscroll;
pub mod backend;
pub mod bidi;
pub mod cast;
pub mod credentials;
#[cfg(any(test, feature = "demo"))]
pub mod demo;
#[cfg(test)]
mod frame_costs;
pub mod device_history;
pub mod emoji;
pub mod eq;
pub mod history;
pub mod http;
#[cfg(target_os = "linux")]
pub mod hyprland;
pub mod i18n;
pub mod images;
pub mod liked;
pub mod limiter;
pub mod link;
pub mod local_tags;
pub mod look;
pub mod lyrics;
#[cfg(target_os = "macos")]
pub mod mac_links;
pub mod mac_menu;
#[cfg(target_os = "macos")]
pub mod mac_notch;
#[cfg(target_os = "macos")]
pub mod mac_touchbar_crash_guard;
pub mod made_for_you;
pub mod milkdrop;
pub mod model;
pub mod motion;
pub mod new_releases;
pub mod notch;
pub mod opener;
pub mod paths;
pub mod player;
pub mod playlist_cover;
pub mod power;
pub mod prerelease;
pub mod resample;
pub mod session_reads;
pub mod session_search;
pub mod settings;
pub mod single_instance;
pub mod sink;
pub mod skin;
pub mod spindle_themes;
pub mod skin_previews;
pub mod soloist;
pub mod sonos;
mod storage;
pub mod system_fonts;
pub mod terminate;
pub mod theme;
pub mod timeline;
pub mod thumbbar;
pub mod ui;
pub mod updates;
pub mod util;
pub mod vis;
pub mod winamp;
pub mod window;
pub mod zeroconf;
