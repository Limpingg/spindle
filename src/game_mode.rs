//! Spindle: whether another app (most often a game) fills the screen.
//!
//! eframe skips painting a window only when Windows reports it hidden or
//! minimized; a window left open behind a fullscreen game counts as shown,
//! so the progress bar and polling kept drawing it every second while Nick
//! played. While another app fills the screen and Spindle is not focused,
//! the app treats its window as unseen: no progress repaints, visualizers
//! off and the background power budget, as when the window is hidden.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

/// Spindle's own window, so a game on another monitor does not count.
static OWN_WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Remembers Spindle's window handle (Windows' HWND) once it exists.
pub fn remember_window(hwnd: isize) {
    OWN_WINDOW.store(hwnd, Ordering::Relaxed);
}

/// How often the foreground is looked at again.
const LOOK_EVERY: Duration = Duration::from_secs(2);

/// Remembers the last answer so a frame costs nothing.
#[derive(Default)]
pub struct GameMode {
    looked_at: Option<Instant>,
    covered: bool,
}

impl GameMode {
    /// Whether another app fills the screen, looked at no more than once
    /// every two seconds.
    pub fn covered(&mut self) -> bool {
        if self
            .looked_at
            .is_none_or(|at| at.elapsed() >= LOOK_EVERY)
        {
            self.looked_at = Some(Instant::now());
            self.covered = other_app_fullscreen();
        }
        self.covered
    }
}

#[cfg(windows)]
fn other_app_fullscreen() -> bool {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    use windows_sys::Win32::UI::Shell::{
        QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
        SHQueryUserNotificationState,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
        GetWindowThreadProcessId, IsZoomed, WS_CAPTION, WS_THICKFRAME,
    };

    /// Whether the foreground window belongs to Spindle itself (its own
    /// full screen view must keep painting).
    unsafe fn foreground_is_ours() -> bool {
        let mut process = 0u32;
        // SAFETY: plain calls with a pointer to a local.
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
        process == std::process::id()
    }

    /// Whether the foreground window sits on the monitor Spindle is on: a
    /// game on another monitor leaves Spindle in plain view. Before
    /// Spindle's window is known, every monitor counts.
    unsafe fn same_monitor_as_ours(window: HWND) -> bool {
        let own = OWN_WINDOW.load(Ordering::Relaxed);
        if own == 0 || window.is_null() {
            return true;
        }
        // SAFETY: MonitorFromWindow takes any handle and answers the
        // nearest monitor, even for a window closed since.
        unsafe {
            MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST)
                == MonitorFromWindow(own as HWND, MONITOR_DEFAULTTONEAREST)
        }
    }

    // SAFETY: every call below takes plain values or pointers to locals
    // that outlive it; a failed call leaves its zeroed output, read as "no".
    unsafe {
        let mut state = 0;
        if SHQueryUserNotificationState(&mut state) == 0
            && matches!(
                state,
                QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
            )
        {
            return !foreground_is_ours() && same_monitor_as_ours(GetForegroundWindow());
        }
        // Borderless windowed games do not change the notification state:
        // look for a foreground window that covers its whole monitor.
        let window: HWND = GetForegroundWindow();
        if window.is_null() || foreground_is_ours() || !same_monitor_as_ours(window) {
            return false;
        }
        let mut class = [0u16; 32];
        let length = GetClassNameW(window, class.as_mut_ptr(), class.len() as i32);
        let class = String::from_utf16_lossy(&class[..length.max(0) as usize]);
        // The desktop itself fills the monitor.
        if matches!(class.as_str(), "Progman" | "WorkerW") {
            return false;
        }
        // A maximized window with a frame (a browser where the taskbar
        // hides itself) overhangs its monitor by that frame. A maximized
        // borderless popup, as some games use, still counts.
        let style = GetWindowLongW(window, GWL_STYLE) as u32;
        if IsZoomed(window) != 0 && style & (WS_CAPTION | WS_THICKFRAME) != 0 {
            return false;
        }
        let mut rect: RECT = std::mem::zeroed();
        if GetWindowRect(window, &mut rect) == 0 {
            return false;
        }
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }
        let screen = info.rcMonitor;
        rect.left <= screen.left
            && rect.top <= screen.top
            && rect.right >= screen.right
            && rect.bottom >= screen.bottom
    }
}

#[cfg(not(windows))]
fn other_app_fullscreen() -> bool {
    false
}
