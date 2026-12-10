//! Spindle: keys that control playback while another app (a game) has the
//! focus. Ctrl+Alt with Space plays or pauses, Right and Left skip, and Up
//! and Down change the volume. Windows and macOS only; Settings > Playback
//! turns them off for games that claim the same keys.

use crate::model::Action;

/// What each key does: the key, then the action it pushes.
#[cfg(any(windows, target_os = "macos"))]
const KEYS: [(global_hotkey::hotkey::Code, fn() -> Action); 5] = {
    use global_hotkey::hotkey::Code;
    [
        // macOS keeps Control+Option+Space for switching input sources.
        #[cfg(windows)]
        (Code::Space, || Action::TogglePlay),
        #[cfg(target_os = "macos")]
        (Code::KeyP, || Action::TogglePlay),
        (Code::ArrowRight, || Action::Next),
        (Code::ArrowLeft, || Action::Previous),
        (Code::ArrowUp, || Action::VolumeBy(5)),
        (Code::ArrowDown, || Action::VolumeBy(-5)),
    ]
};

/// The label Settings shows for the keys.
#[cfg(not(target_os = "macos"))]
pub const DESCRIPTION: &str =
    "Ctrl+Alt+Space plays or pauses, Ctrl+Alt+Right and Left skip, Ctrl+Alt+Up and Down change the volume. They work while a game has the focus.";
#[cfg(target_os = "macos")]
pub const DESCRIPTION: &str =
    "Control+Option+P plays or pauses, Control+Option+Right and Left skip, Control+Option+Up and Down change the volume. They work while a game has the focus.";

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
    pub fn set(&mut self, enabled: bool) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            if !enabled {
                // Turning the setting off and on again tries once more.
                self.failed = false;
            }
            if enabled == self.on.is_some() || (enabled && self.failed) {
                return;
            }
            if !enabled {
                if let Some(on) = self.on.take() {
                    let keys: Vec<_> = on.keys.iter().map(|(key, _)| *key).collect();
                    let _ = on.manager.unregister_all(&keys);
                }
                return;
            }
            self.on = register(self.wake.clone());
            self.failed = self.on.is_none();
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = enabled;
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
fn register(wake: Option<Wake>) -> Option<On> {
    use global_hotkey::hotkey::{HotKey, Modifiers};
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
    let mods = Modifiers::CONTROL | Modifiers::ALT;
    let mut keys = Vec::new();
    for (code, action) in KEYS {
        let key = HotKey::new(Some(mods), code);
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
