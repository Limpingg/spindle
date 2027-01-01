# Spindle (fork of Spotifast)

This tree is crmne/spotifast (MIT), renamed to Spindle for Nick. AGENTS.md
is spotifast's own agent guide and still applies to the code; this file
adds what is different here.

Writing rule from Nick: no em dashes or en dashes anywhere, ever.

Never run `cargo fmt` over the whole tree: it reformats Spotifast's lines
and every reformatted line conflicts at the next merge. Format only files
Spindle owns (`rustfmt src/session_search.rs`), or none.

## Rules that hold everywhere

Playback and history
- Soloist (Spotify's own player) stays forced for everyone. Every play must
  count for Recently played, On Repeat and Wrapped, and librespot, the
  built-in player, never reports plays. Don't build an event service for
  it, and never hand a play to it while `soloist_enabled`.
- Nothing is private unless Nick marks it private: new playlists start
  public, and there is no private session switch.

Behind a game
- Spindle must cost next to nothing while a game has the screen. Anything
  that polls, repaints, downloads or restyles checks `App::quiet()` or
  `game_covered` first. No painting, reveal fades or theme changes there.

vendor/eframe
- It is a copy of crmne/egui's eframe at the revision in SPINDLE_EGUI_REV,
  made with `cargo package`. When Spotifast moves the revision, repackage it
  and carry two changes over: on Windows an overdue redraw runs
  `run_ui_and_paint` (src/native/run.rs), and `set_paint_paused`
  (winit_integration.rs, exported from lib.rs, used in the glow and wgpu
  `run_ui_and_paint`). Then update SPINDLE_EGUI_REV.

Releases
- The updater matches assets by exact name, so the
  spindle-v<version>-... names never change. Each release also carries
  Spindle-Setup.exe, Spindle-Windows-Portable.zip and Spindle-Mac.dmg for
  the README's links.
- After publishing, check that the newest version is marked Latest. Two
  releases dispatched close together can finish in either order.

Private things and artwork (this repository is public)
- Never ship record covers, Spotify's marks or font, or a studio's
  characters. Palettes are fine; pictures are read at run time or picked by
  the listener.
- Never commit the Mac certificate's key or any other secret, and never
  type a key into a form for Nick.
- On the Mac, sign-ins live in files, not the Keychain (credentials.rs).
  Write nothing new to the Keychain: it asks for the password after every
  update.

Settled with Nick, ask before changing
- The player bar has a plus (Add to playlist), not a heart. He doesn't use
  Liked Songs.
- The mini player and MilkDrop stay hidden.
- The sign-in with fewer steps (a built in Client ID) was dropped.
- Turning on `soloist-native-audio` in releases was never built with zig.

Design
- notes/design.md says which gap, corner, edge and control to use and why;
  the numbers are in src/theme.rs. Read it before adding or moving anything
  on screen, and run `python3 scripts/design-check.py` after.

Tests
- `cargo +1.98.0 test --no-default-features --lib --bins --tests`.
  examples/ still name the `spotifast` crate and do not build.
- Known failures: tests/branding.rs on two upstream guide pages under
  docs/_guide.
- Don't edit Spotifast's own tests to make a change pass: they conflict at
  every merge.
- New settings that move the layout default to off under cfg(test).

Looking into a problem
- Read Nick's spindle.log before guessing. On Windows it is in
  %LOCALAPPDATA%\paolino\spindle\data; settings.json is in
  %APPDATA%\paolino\spindle\config. `startup:`, `play:`, `slow:` and
  `frame:` lines carry the timings.
- Background clicks do nothing in Spindle on the Mac. Ask Nick for full
  control and click by coordinate, and uncover the window before judging a
  screenshot.
- Say so when a change was only tested by unit tests and never seen on a
  screen.

## How Spotifast releases flow in (rename, then merge)

History: Spotifast's commits, then "Rename Spotifast to Spindle" (the
mechanical rename by scripts/rename-upstream.py, branch spotifast-renamed),
then Nick's changes on main. Each Spotifast release is renamed the same way
and committed on spotifast-renamed with the release as a second parent,
then merged into main. Both sides carry identical renames, so merges
conflict only where Spindle's own changes meet Spotifast's.

- `scripts/sync-spotifast.sh [vX.Y.Z]` does one release. Exit 2 means
  conflicts are left in the tree to resolve and commit (or Cargo.lock on
  main differs from Spotifast's beyond the version line, which the script
  refuses to resolve blindly). Spotifast's tags are fetched under
  refs/tags/spotifast/ so they never mix or collide with Spindle's own v*
  tags (Spindle's v0.15.1 versus Spotifast's v0.15.1).
- `.github/workflows/spindle-sync-spotifast.yml` runs it daily, pushes a
  clean merge, and dispatches the Release workflow; conflicts become an
  issue titled "Spotifast merge needs a hand" for a person to run the
  script locally.
- `.github/workflows/spindle-release.yml` builds the Windows setup program
  and portable zip (cross compiled with Zig, like here) and the macOS dmg,
  writes checksums.txt and publishes the GitHub release the app's updater
  reads. It runs on a `v*` tag or by dispatch.
- Versions: Spindle 1.0.0 (2026-12-10) carries Spotifast 0.18.0, and
  Spindle only releases on top of it are 1.0.1, 1.0.2. From the next
  Spotifast merge on, Spindle's version is Spotifast's major + 1, its
  minor, and patch * 100 plus Spindle's own revision (Spotifast 0.19.0 is
  Spindle 1.19.1, a Spindle only change on top 1.19.2; Spotifast 1.2.3 is
  2.2.301). sync-spotifast.sh applies it. Before 1.0 the rule had no + 1
  (Spotifast 0.14.1 was Spindle 0.14.101). Every version stays above the
  ones before it, so the updater orders them. The tag must equal
  Cargo.toml's version.
- README.md is Spindle's own: Nick wants only Spindle on the repo page and
  the release notes, nothing about Spotifast (2026-10-25). The sync script
  restores README.md from HEAD after each merge, so Spotifast's README
  changes never come in. LICENSE stays as it is: MIT requires keeping
  Carmine Paolino's copyright notice with the code.
- The sync (since 2026-10-27) merges Cargo.toml three ways and settles
  only its version conflict (scripts/settle-version.py); Cargo.lock starts
  from Spotifast's and `cargo metadata` adds Spindle's extras (qrcode, the
  path eframe). It stops when Spotifast moves the crmne/egui revision away
  from vendor/eframe/SPINDLE_EGUI_REV, and when git refuses the merge (a
  shallow clone gives "unrelated histories"; clone with full history).
  The workflow's gh calls name --repo: the script adds Spotifast as the
  `upstream` remote, which gh otherwise picks.
- A merge with conflicts is picked up by a daily scheduled Claude task,
  "Spindle: merge new Spotifast releases" (6:47 in the morning, New York
  time, made 2026-12-11 at Nick's request): it looks for the open issue,
  and only then clones, runs the script, resolves, tests, pushes and
  releases, or comments on the issue with what blocked it. Its first real
  run merged Spotifast 0.19.0 (2026-12-27). When the egui lines in Cargo.toml
  conflict, the script misses a moved revision: check it by hand. Issue 1 (October, stale) was closed the same
  day so the next conflict opens a new one.
- Never change the rename rules casually: a changed rule makes the next
  renamed base differ from the one main was built on. If a rule must
  change, apply it to main in the same commit.
- Spotifast's own workflows are dropped by the rename script (they would
  run and fail here); Spindle's are the `spindle-*.yml` files.

## Self updates

`updates.rs` points at Limpingg/spindle and requires a publisher key:
fastframe-update v0.16.1 (the Spotifast 0.17 merge) refuses unsigned
releases, so 0.17.201 and 0.17.202 could not update at all and need one
manual install. Since 0.17.203 the Release workflow signs checksums.txt
with the SPINDLE_UPDATE_KEY secret (Ed25519 PEM, raw 64 byte signature in
checksums.txt.sig) and assets/update-public-key.hex holds its public half;
the step fails if the two do not match. To rotate, follow fastframe's
`additional_publisher_keys` steps.
Settings default `check_for_updates: true`. Never point the updater back at
crmne/spotifast: with the PC's "download automatically" on, the app offered
"Update to 0.14.1", which would have installed Spotifast over Spindle.
The setup program accepts Inno Setup's silent flags (/VERYSILENT /DIR=
/LOG=), which is how fastframe-update runs it, and writes
spindle-installer.txt beside the exe so the updater knows the copy was
installed that way. The Mac build is Apple silicon only
(`MacTarget::Arm64Only`, asset spindle-v<version>-macos-arm64.dmg).

## The icon

Nick's own picture, packaging/icons/source.png: neon green headphones on a
head with a sound wave, on a dark green rounded square (it replaced the
mirror ball on 2026-10-21). packaging/icons/make-icons.py cuts the square
out and writes every icon from it: spindle-1024.png (rounded square, clear
corners: window icon, Windows tray, `theme::logo` through
`util::app_icon_rgba`), spindle-mac-1024.png and packaging/macos/icon-1024.png
(Apple's grid), spindle-tray-1024.png (the neon lines alone, the macOS menu
bar template through `util::tray_template_rgba`), spindle.svg (the Linux
tray, a PNG inside an SVG without filters), packaging/windows/spindle.ico,
packaging/macos/spindle.icns and installer/assets/window-icon.png. Rerun it
when the picture changes. No Spotify mark on any icon: it is Spotify's
trademark.

At 16 to 32 px the picture's thin lines run into a round green blob, which
Nick saw as the old mirror ball in the taskbar, Task Manager and Explorer
(the exe and every cache were fine). Since 0.14.126 make-icons.py draws a
simpler version for those sizes (`small()`: the dark green square, neon
headband, ear cups and a short wave; no wave at 16): the .ico's 16, 24 and
32 entries, and spindle-small-256.png, which `util::app_icon_rgba` scales
for 40 px and under (tray, title bar, small in-app logo). On Windows
`window::use_exe_icons` also sets the window's WM_SETICON icons from the
exe's resource 1 at the display's sizes, since winit hands Windows only the
one 128 px picture to shrink.

The Mac icon differs since 1.0.9: headphones and one wave alone, no head,
drawn by `mac()` in make-icons.py. Rerunning the script rewrites the other
files with different bytes, so restore those with git unless the picture
changed.

## Building here (Linux container)

Toolchain 1.98.0 (rust-toolchain.toml). Linux host build fails on libspa
(PipeWire headers), which does not matter: targets are macOS and Windows.
Always `--no-default-features` (drops MilkDrop, a C++ CMake build).

macOS: `. /home/claude/macsdk/env.sh && cargo +1.98.0 build --release
--no-default-features --target aarch64-apple-darwin`. env.sh sets the SDK,
the clang+lld linker wrapper and a CC wrapper for objc2's C helper.
Bundle: `packaging/macos/bundle-linux.sh <bin> "<out>/Spindle X.Y.Z.app" X.Y.Z`
then `rcodesign sign`, tar, device_commit_files to ~/Downloads/SpindleApp,
untar with device_bash (avoids quarantine). Launch via the bundle id.

Windows: `cargo +1.98.0 zigbuild --release --no-default-features --target
x86_64-pc-windows-gnu`, then the installer:

    cd installer && SPINDLE_EXE=$PWD/../target/x86_64-pc-windows-gnu/release/spindle.exe \
      cargo +1.98.0 zigbuild --release --target x86_64-pc-windows-gnu

installer/ is its own small crate (egui, in this repository since the old
workspace that held it was lost): spindle.exe embedded through build.rs,
Nick's picture as the background, per user install to
%LOCALAPPDATA%\Programs\spindle, Start menu and optional desktop shortcut
through WScript.Shell in PowerShell, Apps & features registration through
winreg; the copied uninstall.exe is the same binary run with --uninstall.
Starting with Windows is the app's own setting (fastframe_autostart), so
the installer never touches the Run key. Deliver as
Spindle-<version>-Setup.exe into Nick's Downloads with device_commit_files.
Needs the PipeWire and ALSA headers only to run the test suite on Linux:
`apt-get install libpipewire-0.3-dev libasound2-dev`.

## History

notes/history.md holds what each release built and why, moved out of this
file so it stays short. Search it by feature or file name (`grep -n jam
notes/history.md`) and read the matching section before changing that area:
- What changed from upstream
- Facts from the live test (Mac, 2026-10-20)
- Speed work (0.14.103)
- Search, the Keychain and releases (Mac, 2026-10-21)
- Spotify look (0.14.124, 2026-10-21)
- Council improvements (0.18.2, 2026-12-09)
- Two rounds of bug hunting (0.18.5, 2026-12-09)
- History, sharing and collaboration (0.18.6, 2026-12-09)
- Spindle 1.0 (2026-12-10)
- Listening line (1.0.1, 2026-12-10)
- Social, Jam and placement (1.0.2, 2026-12-10)
- Council and bug hunt on 1.0.2 (1.0.3, 2026-12-10)
- Council picks built (1.0.4, 2026-12-10)
- Discord Rich Presence (1.0.5, 2026-12-10)
- Font and themes (1.0.6, 2026-12-11)
- Mac icon and the Keychain prompt (1.0.9, 2026-12-11)
- Mac sign-ins in files (1.0.11, 2026-12-11)
- Colours follow the song (1.0.12, 2026-12-12)
- Speed, networking and bug sweep (1.0.14, 2026-12-12)
- Fifty reviewers on networking and speed (1.0.15, 2026-12-13)
- Themes cost nothing behind a game (1.0.16, 2026-12-13)
- Networking: tokens, quota and the command loop (1.0.17, 2026-12-13)
- Fewer requests at start, playback login renewal (1.0.18, 2026-12-23)
- Reconnect notice, New releases kept on disk (1.0.19, 2026-12-23)
- Edit details from the page (1.0.10, 2026-12-11)
- Seven text sizes, two icon sizes (1.19.3, 2026-12-28)
- One design system (1.19.2, 2026-12-28)
- Spotifast 0.19.0 (Spindle 1.19.1, 2026-12-27)
- Spotifast 0.17.3 and 0.18.0 (Spindle 0.17.301, 0.18.1, 2026-12-08)
- Spotifast 0.15 to 0.17.2 (Spindle 0.17.201, 2026-11-25)
- Spotifast 0.14.2 (Spindle 0.14.201, 2026-10-27)
- Dropped clicks on Windows (0.14.125, 2026-10-21)
- Live test of 0.14.126 (Windows PC, 2026-10-21)
- Facts from the live test (Windows PC, 2026-10-20)
- The old from-scratch app

## Brain

`brain/` holds project notes that last across sessions. The index loads here:

@brain/index.md

- Read the notes that match the task before acting.
- After a mistake or correction, suggest running `/reflect`. Don't write notes without approval.
