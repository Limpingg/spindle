//! Spindle: keys that control playback while another app (a game) has the
//! focus. Ctrl+Alt with Space plays or pauses, Right and Left skip, and Up
//! and Down change the volume. Windows and macOS only; Settings > Playback
//! turns them off for games that claim the same keys.

use crate::model::Action;

/// The label Settings shows for the keys.
pub const DESCRIPTION: &str =
    "Keys that play, skip and change the volume while a game has the focus. Choose them under Keyboard shortcuts.";

/// Whether a game key binding is one the system can register.
pub fn valid(binding: &str) -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    {
        crate::shortcuts::global(binding)
            .is_some_and(|text| text.parse::<global_hotkey::hotkey::HotKey>().is_ok())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        crate::shortcuts::global(binding).is_some()
    }
}

/// What wakes the app when a key is pressed: its event loop waker, which
/// also ends the tray's long sleep (a repaint request alone does not).
pub type Wake = std::sync::Arc<dyn Fn() + Send + Sync>;

/// The registered keys, while they are on.
#[derive(Default)]
pub struct Hotkeys {
    wake: Option<Wake>,
    #[cfg(any(windows, target_os = "macos"))]
    on: Option<On>,
    /// Setting up failed once this run: not tried again on every pass.
    #[cfg(any(windows, target_os = "macos"))]
    failed: bool,
    /// The bindings the keys were registered with, so a change re-registers.
    #[cfg(any(windows, target_os = "macos"))]
    registered: Vec<String>,
}

#[cfg(any(windows, target_os = "macos"))]
struct On {
    manager: global_hotkey::GlobalHotKeyManager,
    keys: Vec<(global_hotkey::hotkey::HotKey, fn() -> Action)>,
    events: std::sync::mpsc::Receiver<global_hotkey::GlobalHotKeyEvent>,
}

impl Hotkeys {
    pub fn new(wake: Wake) -> Self {
        Self {
            wake: Some(wake),
            ..Self::default()
        }
    }

    /// Turns the keys on or off. Must run on the thread with the window's
    /// event loop (the app's own), which delivers the key messages.
    pub fn set(
        &mut self,
        enabled: bool,
        overrides: &std::collections::BTreeMap<String, String>,
    ) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let wanted: Vec<String> = crate::shortcuts::GAME
                .iter()
                .map(|command| crate::shortcuts::binding(overrides, command).to_string())
                .collect();
            // Changed keys let go of the old ones first.
            if self.on.is_some() && wanted != self.registered {
                self.release();
            }
            if !enabled {
                // Turning the setting off and on again tries once more.
                self.failed = false;
            }
            if enabled == self.on.is_some() || (enabled && self.failed) {
                return;
            }
            if !enabled {
                self.release();
                return;
            }
            self.on = register(self.wake.clone(), &wanted);
            self.registered = wanted;
            self.failed = self.on.is_none();
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = (enabled, overrides);
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn release(&mut self) {
        if let Some(on) = self.on.take() {
            let keys: Vec<_> = on.keys.iter().map(|(key, _)| *key).collect();
            let _ = on.manager.unregister_all(&keys);
        }
    }

    /// The actions of the keys pressed since the last call.
    pub fn pressed(&mut self) -> Vec<Action> {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(on) = &self.on {
            return on
                .events
                .try_iter()
                .filter(|event| event.state == global_hotkey::HotKeyState::Pressed)
                .filter_map(|event| {
                    on.keys
                        .iter()
                        .find(|(key, _)| key.id() == event.id)
                        .map(|(_, action)| action())
                })
                .collect();
        }
        Vec::new()
    }
}

#[cfg(any(windows, target_os = "macos"))]
fn register(wake: Option<Wake>, bindings: &[String]) -> Option<On> {
    use global_hotkey::hotkey::HotKey;
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};
    use std::sync::{Mutex, OnceLock, mpsc};

    // The crate takes one handler for the whole process; it hands each
    // event to whichever channel is current and wakes the app, which may
    // be waiting several seconds for its next pass while a game runs.
    static SINK: OnceLock<Mutex<Option<(mpsc::Sender<GlobalHotKeyEvent>, Option<Wake>)>>> =
        OnceLock::new();
    let sink = SINK.get_or_init(|| {
        GlobalHotKeyEvent::set_event_handler(Some(|event: GlobalHotKeyEvent| {
            if let Some(Some((sender, wake))) = SINK.get().map(|sink| sink.lock().ok()).flatten().as_deref() {
                let _ = sender.send(event);
                if let Some(wake) = wake {
                    wake();
                }
            }
        }));
        Mutex::new(None)
    });
    let (sender, events) = mpsc::channel();
    if let Ok(mut slot) = sink.lock() {
        *slot = Some((sender, wake));
    }

    let manager = match GlobalHotKeyManager::new() {
        Ok(manager) => manager,
        Err(error) => {
            log::warn!("global keys are not available: {error}");
            return None;
        }
    };
    let mut keys = Vec::new();
    for (command, binding) in crate::shortcuts::GAME.iter().zip(bindings) {
        let action = command.action;
        if binding.is_empty() {
            continue;
        }
        let Some(key) = crate::shortcuts::global(binding).and_then(|text| text.parse::<HotKey>().ok())
        else {
            log::warn!("game key {binding:?} for {} cannot be registered", command.id);
            continue;
        };
        // A key another app already holds stays with it; the rest work.
        match manager.register(key) {
            Ok(()) => keys.push((key, action)),
            Err(error) => log::warn!("global key {key:?} is taken: {error}"),
        }
    }
    Some(On {
        manager,
        keys,
        events,
    })
}
