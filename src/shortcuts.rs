//! Spindle: keyboard shortcuts the listener can change: the app's own keys
//! (`ui::keys` handles them) and the game keys (`hotkeys`), which work while
//! another app has the focus.
//!
//! A binding is written as the keys joined by "+": "Cmd" is the platform's
//! command key (Ctrl on Windows, Cmd on a Mac), "Ctrl" the Mac's Control key,
//! then "Alt" and "Shift", then egui's key name ("Space", "Left", "P"). An
//! empty binding leaves the command without a key. Settings keep only the
//! bindings that differ from the defaults.

use std::collections::BTreeMap;

use egui::{Key, Modifiers};

use crate::model::{Action, Page};

/// One command that takes a key.
pub struct Command {
    pub id: &'static str,
    /// What it does, as Settings lists it (translated where shown).
    pub label: &'static str,
    /// Its key unless the listener changed it; "" for none.
    pub default: &'static str,
    pub action: fn() -> Action,
}

/// The app's own keys, while Spindle has the focus.
pub const APP: &[Command] = &[
    Command { id: "play_pause", label: "Play or pause", default: "Space", action: || Action::TogglePlay },
    Command { id: "previous", label: "Previous song", default: "Cmd+Left", action: || Action::Previous },
    Command { id: "next", label: "Next song", default: "Cmd+Right", action: || Action::Next },
    Command { id: "seek_back", label: "Back 10 seconds", default: "Shift+Left", action: || Action::SeekBy(-10_000) },
    Command { id: "seek_forward", label: "Forward 10 seconds", default: "Shift+Right", action: || Action::SeekBy(10_000) },
    Command { id: "volume_up", label: "Volume up", default: "Cmd+Up", action: || Action::VolumeBy(5) },
    Command { id: "volume_down", label: "Volume down", default: "Cmd+Down", action: || Action::VolumeBy(-5) },
    Command { id: "mute", label: "Mute or unmute", default: "M", action: || Action::ToggleMute },
    Command { id: "shuffle", label: "Shuffle", default: "S", action: || Action::ToggleShuffle },
    Command { id: "repeat", label: "Repeat", default: "R", action: || Action::CycleRepeat },
    Command { id: "queue", label: "Show the queue", default: "Q", action: || Action::ToggleQueuePanel },
    Command { id: "lyrics", label: "Show the lyrics", default: "L", action: || Action::ToggleLyricsPanel },
    Command { id: "search", label: "Search", default: "Cmd+F", action: || Action::FocusSearch },
    Command { id: "sidebar", label: "Show or hide the sidebar", default: "Cmd+B", action: || Action::ToggleSidebar },
    Command {
        id: "home",
        label: "Go home",
        default: if cfg!(target_os = "macos") { "Cmd+Shift+H" } else { "Cmd+H" },
        action: || Action::Open(Page::Home),
    },
    Command {
        id: "add_to_last",
        label: "Add this song to the last playlist",
        default: "",
        action: || Action::AddPlayingToLastPlaylist,
    },
    Command { id: "devices", label: "Connect: devices and speakers", default: "", action: || Action::ToggleDevicesPopup },
    Command { id: "jam", label: "Start a Jam", default: "", action: || Action::StartJam },
    Command {
        id: "listening_stats",
        label: "Listening stats",
        default: "",
        action: || Action::ShowDialog(crate::model::Dialog::ListeningStats),
    },
];

/// The game keys, which work while a game has the focus. macOS keeps
/// Control+Option+Space for switching input sources, so play is P there.
pub const GAME: &[Command] = &[
    Command {
        id: "game_play_pause",
        label: "Play or pause",
        default: if cfg!(target_os = "macos") { "Ctrl+Alt+P" } else { "Cmd+Alt+Space" },
        action: || Action::TogglePlay,
    },
    Command {
        id: "game_next",
        label: "Next song",
        default: if cfg!(target_os = "macos") { "Ctrl+Alt+Right" } else { "Cmd+Alt+Right" },
        action: || Action::Next,
    },
    Command {
        id: "game_previous",
        label: "Previous song",
        default: if cfg!(target_os = "macos") { "Ctrl+Alt+Left" } else { "Cmd+Alt+Left" },
        action: || Action::Previous,
    },
    Command {
        id: "game_volume_up",
        label: "Volume up",
        default: if cfg!(target_os = "macos") { "Ctrl+Alt+Up" } else { "Cmd+Alt+Up" },
        action: || Action::VolumeBy(5),
    },
    Command {
        id: "game_add_to_last",
        label: "Add this song to the last playlist",
        default: if cfg!(target_os = "macos") { "Ctrl+Alt+A" } else { "Cmd+Alt+A" },
        action: || Action::AddPlayingToLastPlaylist,
    },
    Command {
        id: "game_volume_down",
        label: "Volume down",
        default: if cfg!(target_os = "macos") { "Ctrl+Alt+Down" } else { "Cmd+Alt+Down" },
        action: || Action::VolumeBy(-5),
    },
];

/// The binding in use for `command`: the listener's, else the default.
pub fn binding<'a>(overrides: &'a BTreeMap<String, String>, command: &'a Command) -> &'a str {
    overrides
        .get(command.id)
        .map(String::as_str)
        .unwrap_or(command.default)
}

/// A binding's modifiers and key; `None` for an empty or unreadable one.
pub fn parse(binding: &str) -> Option<(Modifiers, Key)> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    for part in binding.split('+').map(str::trim).filter(|part| !part.is_empty()) {
        match part {
            "Cmd" => modifiers = modifiers | Modifiers::COMMAND,
            "Ctrl" => modifiers = modifiers | Modifiers::CTRL,
            "Alt" => modifiers = modifiers | Modifiers::ALT,
            "Shift" => modifiers = modifiers | Modifiers::SHIFT,
            name => key = Some(Key::from_name(name)?),
        }
    }
    Some((modifiers, key?))
}

/// The binding for a key pressed with `modifiers`, as Settings records it.
pub fn record(modifiers: Modifiers, key: Key) -> String {
    let mut parts = Vec::new();
    if modifiers.command {
        parts.push("Cmd");
    }
    // On a Mac Control is its own key; elsewhere it is the command key.
    if cfg!(target_os = "macos") && modifiers.ctrl {
        parts.push("Ctrl");
    }
    if modifiers.alt {
        parts.push("Alt");
    }
    if modifiers.shift {
        parts.push("Shift");
    }
    parts.push(key.name());
    parts.join("+")
}

/// A binding as the keyboard prints it: "Ctrl+Alt+Space" on Windows,
/// "Cmd+Shift+H" or "Control+Option+P" on a Mac; "None" for none.
pub fn display(binding: &str) -> String {
    if binding.trim().is_empty() {
        return "None".into();
    }
    binding
        .split('+')
        .map(|part| match part {
            "Cmd" if cfg!(target_os = "macos") => "Cmd",
            "Cmd" => "Ctrl",
            "Ctrl" => "Control",
            "Alt" if cfg!(target_os = "macos") => "Option",
            "Left" => "←",
            "Right" => "→",
            "Up" => "↑",
            "Down" => "↓",
            other => other,
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// The command in `commands` other than `except` that already uses
/// `binding`, for a warning before two commands share a key.
pub fn taken_by<'a>(
    overrides: &BTreeMap<String, String>,
    commands: &'a [Command],
    binding: &str,
    except: &str,
) -> Option<&'a Command> {
    commands
        .iter()
        .find(|command| command.id != except && self::binding(overrides, command) == binding)
}

/// A game key binding as global-hotkey reads it ("ctrl+alt+Space").
pub fn global(binding: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in binding.split('+').map(str::trim).filter(|part| !part.is_empty()) {
        parts.push(match part {
            "Cmd" if cfg!(target_os = "macos") => "super".to_string(),
            "Cmd" | "Ctrl" => "ctrl".to_string(),
            "Alt" => "alt".to_string(),
            "Shift" => "shift".to_string(),
            // egui's names for the keys global-hotkey calls otherwise.
            "Equals" => "Equal".to_string(),
            "Backtick" => "Backquote".to_string(),
            "OpenBracket" => "BracketLeft".to_string(),
            "CloseBracket" => "BracketRight".to_string(),
            key => key.to_string(),
        });
    }
    // A function key (F1 to F24, not the letter F) may stand alone.
    let function_key = |key: &String| {
        key.strip_prefix('F')
            .is_some_and(|number| !number.is_empty() && number.parse::<u8>().is_ok())
    };
    (parts.len() > 1 || parts.first().is_some_and(function_key)).then(|| parts.join("+"))
}

/// Settings keep a binding only when it differs from the default.
pub fn set(
    overrides: &mut BTreeMap<String, String>,
    command: &Command,
    binding: Option<String>,
) {
    match binding {
        Some(binding) if binding != command.default => {
            overrides.insert(command.id.to_string(), binding);
        }
        _ => {
            overrides.remove(command.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bindings_read_back_as_written() {
        let (modifiers, key) = parse("Cmd+Shift+H").unwrap();
        assert_eq!(key, Key::H);
        assert!(modifiers.command && modifiers.shift && !modifiers.alt);
        assert_eq!(record(modifiers, key), "Cmd+Shift+H");
        assert_eq!(parse("Space").unwrap().1, Key::Space);
        assert!(parse("").is_none());
        assert!(parse("Cmd+NotAKey").is_none());
    }

    #[test]
    fn only_changed_bindings_are_kept() {
        let mut overrides = BTreeMap::new();
        let play = &APP[0];
        set(&mut overrides, play, Some("P".into()));
        assert_eq!(binding(&overrides, play), "P");
        set(&mut overrides, play, Some("Space".into()));
        assert!(overrides.is_empty(), "the default is not stored");
        set(&mut overrides, play, Some(String::new()));
        assert_eq!(binding(&overrides, play), "", "no key at all is kept");
    }

    #[test]
    fn a_taken_key_names_its_command() {
        let overrides = BTreeMap::new();
        let taken = taken_by(&overrides, APP, "M", "play_pause").unwrap();
        assert_eq!(taken.id, "mute");
        assert!(taken_by(&overrides, APP, "M", "mute").is_none());
    }

    #[test]
    fn game_keys_need_a_modifier() {
        assert!(global("Cmd+Alt+Space").is_some());
        assert!(global("Space").is_none(), "a bare key would take it from every app");
        assert!(global("F9").is_some());
        assert!(global("F").is_none(), "the letter F is not a function key");
        assert_eq!(global("Cmd+Alt+Equals").as_deref(), Some(if cfg!(target_os = "macos") {
            "super+alt+Equal"
        } else {
            "ctrl+alt+Equal"
        }));
    }

    #[test]
    fn command_ids_are_unique() {
        let mut ids: Vec<_> = APP.iter().chain(GAME).map(|command| command.id).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count);
    }
}
