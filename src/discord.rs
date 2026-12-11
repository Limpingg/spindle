//! Spindle: Discord Rich Presence. The song playing shows on the listener's
//! Discord card as "Listening to Spindle" with the title, artist, cover and
//! a progress bar.
//!
//! Discord's desktop app listens on a local pipe (`discord-ipc-0` to `9`): a
//! named pipe on Windows, a socket in the temp folder elsewhere. Frames are
//! an opcode and a length (both u32, little endian) and then JSON. Nothing
//! leaves the computer from here; Discord itself publishes the card.
//!
//! One thread owns the pipe. It connects when there is something to show,
//! tries again every 30 s while Discord is closed, and costs nothing while
//! the setting is off or no application ID is set.

use std::io::{Read, Write};
use std::sync::mpsc;
use std::time::Duration;

/// The Discord application the card is published under, made by Nick on
/// discord.com/developers and named "Spindle" (the name Discord prints
/// after "Listening to"), made 2026-12-10. An ID is public, not a secret.
pub const DEFAULT_APP_ID: &str = "1580769921929973895";

/// The application ID in force: the listener's own when it looks like one
/// (Discord's IDs are 17 to 20 digits), else the default.
pub fn app_id(own: &str) -> &str {
    let own = own.trim();
    if (17..=20).contains(&own.len()) && own.bytes().all(|byte| byte.is_ascii_digit()) {
        own
    } else {
        DEFAULT_APP_ID
    }
}

/// What the card shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: Option<String>,
    /// When the song started and will end, in Unix milliseconds.
    pub started_ms: u64,
    pub ends_ms: u64,
}

enum Message {
    /// Show this, or clear the card with `None`.
    Show(Option<Activity>),
    /// The application ID changed (or presence was turned off with "").
    AppId(String),
}

/// The handle the app keeps. Dropping it clears the card and ends the thread.
pub struct Presence {
    sender: mpsc::Sender<Message>,
    shown: Option<Activity>,
    app_id: String,
    /// Discord takes five updates in 20 s; a song scrubbed back and forth
    /// is sent once in five.
    sent_at: Option<std::time::Instant>,
}

impl Presence {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("discord-presence".into())
            .spawn(move || run(&receiver));
        Self {
            sender,
            shown: None,
            app_id: String::new(),
            sent_at: None,
        }
    }

    /// Sets what the card shows; cheap to call every pass, since only a
    /// change is sent. An empty `app_id` turns presence off.
    pub fn set(&mut self, app_id: &str, activity: Option<Activity>) {
        if self.app_id != app_id {
            self.app_id = app_id.to_string();
            self.shown = None;
            let _ = self.sender.send(Message::AppId(app_id.to_string()));
            if activity.is_none() {
                return;
            }
        }
        if app_id.is_empty() || !changed(self.shown.as_ref(), activity.as_ref()) {
            return;
        }
        let same_song = matches!((&self.shown, &activity), (Some(shown), Some(wanted))
            if shown.title == wanted.title && shown.artist == wanted.artist);
        if same_song
            && self
                .sent_at
                .is_some_and(|at| at.elapsed() < Duration::from_secs(5))
        {
            return;
        }
        self.sent_at = Some(std::time::Instant::now());
        self.shown = activity.clone();
        let _ = self.sender.send(Message::Show(activity));
    }
}

impl Default for Presence {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether the card needs sending again: another song, or the same song
/// moved by more than a few seconds (a seek). Discord draws the progress
/// bar itself, so a song playing on needs nothing.
fn changed(shown: Option<&Activity>, wanted: Option<&Activity>) -> bool {
    match (shown, wanted) {
        (None, None) => false,
        (Some(shown), Some(wanted)) => {
            shown.title != wanted.title
                || shown.artist != wanted.artist
                || shown.art_url != wanted.art_url
                || shown.started_ms.abs_diff(wanted.started_ms) > 4_000
        }
        _ => true,
    }
}

fn run(receiver: &mpsc::Receiver<Message>) {
    let mut app_id = String::new();
    let mut wanted: Option<Activity> = None;
    let mut pipe: Option<Pipe> = None;
    let mut dirty = false;
    loop {
        // With a card to show and no Discord, look for Discord every 30 s;
        // otherwise sleep until the app says something.
        let message = if dirty && pipe.is_none() && wanted.is_some() {
            match receiver.recv_timeout(Duration::from_secs(30)) {
                Ok(message) => Some(message),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match receiver.recv() {
                Ok(message) => Some(message),
                Err(_) => break,
            }
        };
        match message {
            Some(Message::AppId(id)) => {
                // Another application: the old connection shows the old one.
                if let Some(mut old) = pipe.take() {
                    let _ = old.send(1, &activity_frame(None));
                }
                app_id = id;
                wanted = None;
                dirty = false;
                continue;
            }
            Some(Message::Show(activity)) => {
                wanted = activity;
                dirty = true;
            }
            None => {}
        }
        if app_id.is_empty() {
            continue;
        }
        if pipe.is_none() {
            // Nothing to show and no connection: nothing to clear either.
            if wanted.is_none() {
                dirty = false;
                continue;
            }
            pipe = Pipe::connect(&app_id);
        }
        if let Some(open) = &mut pipe {
            if open.send(1, &activity_frame(wanted.as_ref())).is_ok() {
                dirty = false;
            } else {
                // Discord closed: the next look connects again.
                pipe = None;
            }
        }
    }
    if let Some(mut open) = pipe {
        let _ = open.send(1, &activity_frame(None));
    }
}

/// The SET_ACTIVITY command for `activity` (or one that clears the card).
fn activity_frame(activity: Option<&Activity>) -> serde_json::Value {
    let activity = activity.map(|activity| {
        // Discord wants 2 to 128 characters in each line.
        let line = |text: &str| {
            let mut text: String = text.chars().take(128).collect();
            while text.chars().count() < 2 {
                text.push(' ');
            }
            text
        };
        let mut json = serde_json::json!({
            // 2 is "Listening to".
            "type": 2,
            "details": line(&activity.title),
            "state": line(&activity.artist),
            "timestamps": { "start": activity.started_ms, "end": activity.ends_ms },
        });
        if let Some(url) = &activity.art_url {
            json["assets"] = serde_json::json!({
                "large_image": url,
                "large_text": line(&activity.album),
            });
        }
        json
    });
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": activity },
        "nonce": format!("{:x}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos())),
    })
}

/// The open connection to Discord.
struct Pipe {
    #[cfg(unix)]
    stream: std::os::unix::net::UnixStream,
    #[cfg(windows)]
    stream: std::fs::File,
}

impl Pipe {
    /// Tries Discord's ten pipes in order and says hello on the first open.
    fn connect(app_id: &str) -> Option<Self> {
        for number in 0..10 {
            let Some(mut pipe) = Self::open(number) else {
                continue;
            };
            let hello = serde_json::json!({ "v": 1, "client_id": app_id });
            if pipe.send(0, &hello).is_ok() {
                log::info!("discord: connected on pipe {number}");
                return Some(pipe);
            }
        }
        None
    }

    #[cfg(unix)]
    fn open(number: u8) -> Option<Self> {
        // Discord puts the socket in the first of these that exists.
        let folders = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
            .iter()
            .filter_map(|name| std::env::var_os(name))
            .map(std::path::PathBuf::from)
            .chain([std::path::PathBuf::from("/tmp")]);
        for folder in folders {
            if let Ok(stream) =
                std::os::unix::net::UnixStream::connect(folder.join(format!("discord-ipc-{number}")))
            {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
                return Some(Self { stream });
            }
        }
        None
    }

    #[cfg(windows)]
    fn open(number: u8) -> Option<Self> {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!(r"\\.\pipe\discord-ipc-{number}"))
            .ok()
            .map(|stream| Self { stream })
    }

    #[cfg(not(any(unix, windows)))]
    fn open(_number: u8) -> Option<Self> {
        None
    }

    /// Sends one frame and reads Discord's answer to it, so answers never
    /// pile up in the pipe. An error answer (a wrong application ID) fails.
    fn send(&mut self, opcode: u32, json: &serde_json::Value) -> std::io::Result<()> {
        let body = json.to_string();
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
        frame.extend_from_slice(body.as_bytes());
        self.stream.write_all(&frame)?;
        self.stream.flush()?;
        let mut head = [0u8; 8];
        self.stream.read_exact(&mut head)?;
        let answer_opcode = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
        let length = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let mut answer = vec![0u8; length.min(64 * 1024)];
        self.stream.read_exact(&mut answer)?;
        // 2 is Close: Discord refused (an unknown application ID, mostly).
        if answer_opcode == 2 {
            log::warn!("discord: refused: {}", String::from_utf8_lossy(&answer));
            return Err(std::io::Error::other("discord closed the connection"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(title: &str, started_ms: u64) -> Activity {
        Activity {
            title: title.into(),
            artist: "Steve Lacy".into(),
            album: "Gemini Rights".into(),
            art_url: Some("https://i.scdn.co/image/abc".into()),
            started_ms,
            ends_ms: started_ms + 200_000,
        }
    }

    #[test]
    fn only_a_new_song_or_a_seek_is_sent() {
        let playing = song("Bad Habit", 1_000_000);
        assert!(changed(None, Some(&playing)));
        assert!(!changed(Some(&playing), Some(&song("Bad Habit", 1_001_500))));
        assert!(changed(Some(&playing), Some(&song("Bad Habit", 1_030_000))), "a seek");
        assert!(changed(Some(&playing), Some(&song("Helmet", 1_000_000))));
        assert!(changed(Some(&playing), None), "paused clears the card");
        assert!(!changed(None, None));
    }

    #[test]
    fn the_card_is_a_listening_activity_with_the_cover() {
        let frame = activity_frame(Some(&song("Bad Habit", 1_000_000)));
        let activity = &frame["args"]["activity"];
        assert_eq!(frame["cmd"], "SET_ACTIVITY");
        assert_eq!(activity["type"], 2);
        assert_eq!(activity["details"], "Bad Habit");
        assert_eq!(activity["state"], "Steve Lacy");
        assert_eq!(activity["timestamps"]["end"], 1_200_000);
        assert_eq!(activity["assets"]["large_image"], "https://i.scdn.co/image/abc");
        assert!(activity_frame(None)["args"]["activity"].is_null());
    }

    #[test]
    fn only_a_string_of_digits_is_an_application_id() {
        assert_eq!(app_id(" 1234567890123456789 "), "1234567890123456789");
        assert_eq!(app_id("spindle"), DEFAULT_APP_ID);
        assert_eq!(app_id("12345"), DEFAULT_APP_ID);
    }

    /// A stand-in for Discord on the other end of a socket pair: reads one
    /// frame, answers with `answer_opcode`, and hands back what it read.
    #[cfg(unix)]
    fn talk(opcode: u32, answer_opcode: u32) -> (std::io::Result<()>, u32, serde_json::Value) {
        let (ours, mut theirs) = std::os::unix::net::UnixStream::pair().unwrap();
        let discord = std::thread::spawn(move || {
            let mut head = [0u8; 8];
            theirs.read_exact(&mut head).unwrap();
            let length = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
            let mut body = vec![0u8; length];
            theirs.read_exact(&mut body).unwrap();
            let answer = br#"{"evt":"READY"}"#;
            theirs.write_all(&answer_opcode.to_le_bytes()).unwrap();
            theirs.write_all(&(answer.len() as u32).to_le_bytes()).unwrap();
            theirs.write_all(answer).unwrap();
            (
                u32::from_le_bytes(head[..4].try_into().unwrap()),
                serde_json::from_slice(&body).unwrap(),
            )
        });
        let mut pipe = Pipe { stream: ours };
        let sent = pipe.send(opcode, &serde_json::json!({ "v": 1, "client_id": "1" }));
        let (got_opcode, got) = discord.join().unwrap();
        (sent, got_opcode, got)
    }

    #[cfg(unix)]
    #[test]
    fn a_frame_is_an_opcode_a_length_and_json() {
        let (sent, opcode, json) = talk(0, 1);
        assert!(sent.is_ok());
        assert_eq!(opcode, 0);
        assert_eq!(json["client_id"], "1");
    }

    #[cfg(unix)]
    #[test]
    fn discords_close_frame_ends_the_connection() {
        assert!(talk(0, 2).0.is_err());
    }

    #[test]
    fn one_letter_titles_are_padded_to_discords_minimum() {
        let frame = activity_frame(Some(&song("X", 0)));
        assert_eq!(frame["args"]["activity"]["details"], "X ");
    }
}
