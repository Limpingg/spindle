# Spindle

Spindle is a fast, lightweight Spotify player for Windows and Mac, built by
Nick Austin to play music next to a game without stutters, hitches or
input lag. It stays light while a game has focus: it redraws less often,
lets go of artwork it does not need, and keeps extra sound queued for the
audio device.

- Every play counts: Spindle plays through Spotify Soloist, Spotify's own
  player, so your songs show in Recently played, On Repeat, Wrapped and
  your friends' feed
- Your playlists, albums, artists and podcasts, with search
- Playlists the way Spotify does them: add to playlist from any song,
  make public or private, invite collaborators, copy a whole playlist
  into another, pin, delete
- Spotify Connect: play here or on any of your devices, and pick the
  sound output (GoXLR channels included)
- Game keys: Ctrl+Alt+Space plays or pauses, Ctrl+Alt+arrows skip and
  change the volume while a game has the focus (Control+Option+P on a
  Mac)
- Discord: your song and artist show on your Discord profile
- Start a Jam and share it with a link or a QR code
- Synced lyrics, the queue, a sleep timer, and what your friends are
  listening to
- Equalizer
- Themes: twenty-three of Spindle's own (Blackout, Midnight, Neon, Igor,
  Flower Boy and more), your own accent colour, a palette file you write,
  colours that follow the cover of each song, and the cover of the song
  playing or a picture of your own behind the page
- Updates itself when a new version comes out

Spindle is not affiliated with Spotify.

## Download

| | |
|---|---|
| **Windows** | [Spindle-Setup.exe](https://github.com/Limpingg/spindle/releases/latest/download/Spindle-Setup.exe) |
| Windows, no install | [Spindle-Windows-Portable.zip](https://github.com/Limpingg/spindle/releases/latest/download/Spindle-Windows-Portable.zip) |
| **Mac** (Apple silicon: M1 and newer) | [Spindle-Mac.dmg](https://github.com/Limpingg/spindle/releases/latest/download/Spindle-Mac.dmg) |

## What you need

- Spotify Premium.
- A free app of your own on Spotify's developer dashboard. The first
  time, Spindle walks you through making one (a few minutes, with each
  step shown on the sign-in screen) and signs you in through your browser.
- A Spotify Soloist key. Setup asks for it once and walks you through the
  rest. Spindle plays only through Soloist, so no listening history is
  lost.

After that it signs in by itself and updates itself.

**Windows:** the setup program installs for your user only (no
administrator prompt), adds a Start menu shortcut and, if you leave the box
checked, a desktop shortcut, and registers in Settings > Apps so you can
remove it the normal way. If Windows SmartScreen warns the first time,
choose "More info", then "Run anyway". Start Spindle normally, not as
administrator.

**Mac:** needs an Apple silicon Mac (M1 or newer). Drag Spindle into
Applications and open it once. macOS blocks that first open because the
app is not notarized: click Done, then open System Settings > Privacy &
Security, scroll down, choose "Open Anyway" and enter your password. If macOS says Spindle is
damaged, run `xattr -dr com.apple.quarantine /Applications/Spindle.app` in
Terminal, then open it again.

Settings and your Spotify sign in are kept under
`%APPDATA%\paolino\spindle` and `%LOCALAPPDATA%\paolino\spindle` on
Windows, so reinstalling or updating keeps them.

## Something wrong?

Open Settings, scroll to About and choose **Save log**. Spindle puts one
file in your Downloads folder with everything needed to look into a stall
or a crash. Send that file to Nick.

## Build

    cargo build --release --no-default-features

MilkDrop is left out on purpose (a C++ visualizer is the opposite of what a
music player next to a game should run). From Linux or macOS, build the
Windows exe and installer with Zig as the linker and resource compiler:

    pip install ziglang && cargo install cargo-zigbuild
    rustup target add x86_64-pc-windows-gnu
    cargo zigbuild --release --no-default-features --target x86_64-pc-windows-gnu
    cd installer && SPINDLE_EXE=$PWD/../target/x86_64-pc-windows-gnu/release/spindle.exe \
      cargo zigbuild --release --target x86_64-pc-windows-gnu

The setup program lands in `installer/target/x86_64-pc-windows-gnu/release/spindle-setup.exe`.

## License

MIT. See [LICENSE](LICENSE).
