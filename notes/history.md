# Spindle history

What was built, found and tested, by release, moved word for word out of
CLAUDE.md on 2026-12-21. Read the section you need before changing that
area. A later release can override an earlier note, and the rules that hold
today are in CLAUDE.md. Add new release notes here, not in CLAUDE.md.

## What changed from upstream

- The rename is scripts/rename-upstream.py (see above): Spotifast ->
  Spindle, spotifast -> spindle, bundle id com.nickaustin.spindle, bin
  src/spindle.rs, assets/skins/spindle.wsz, contrib/omarchy/spindle*.
  Upstream links (spotifast.rocks, github.com/crmne/spotifast), the credit
  and the translation template's name stay.
- Home: a Made for you or New releases shelf whose only content is a rate
  limit or Development Mode quota failure is hidden (`ui/home.rs`
  `shelf_state`) instead of showing an error row with Retry; the next Home
  refresh reads it again. The PC log showed 150 shared-app rate limit hits
  in 8 minutes with the Retry buttons in play.
- Spotifast 0.14.1 merged (the sink queues 200 ms of sound measured in
  time, not twelve packets). The PC log had nine WASAPI underruns and one
  "audio queue ran dry" on the GoXLR before it.
- Windows resources when cross compiling: build.rs (app and installer)
  writes an .rc with the icon and version info, compiles it with `zig rc`
  (or `python3 -m ziglang rc`, or whatever SPINDLE_RC names) and links the
  .res with `cargo:rustc-link-arg-bins`. winresource only runs on a Windows
  host, which is why the first PC build had no taskbar icon.
- About shows "Spindle is a fork of Spotifast by Carmine Paolino, MIT".
- `App::next_pass`: progress repaint 1000 ms when the window is unfocused
  (upstream 250 ms always).
- `theme::spinner`: Spotifast's own since 0.18 (fastframe-ui's Progress,
  10 fps, still in a background window), which covers what Spindle's
  15 fps version was for. Before, upstream ran 30 fps whenever visible. Measured on the Mac: a paused app with the library
  spinner showing sat at 17 to 20 percent CPU and 5 percent GPU; after the
  change 1.9 percent CPU with the spinner on screen. The top bar spinner
  stays up for minutes whenever Spotify throttles the shared connection, so
  this was the whole idle cost.
- Toast countdown repaint 250 ms when unfocused (upstream 33 ms).
- .cargo/config.toml links MediaPlayer for aarch64-apple-darwin.
- packaging/macos/bundle-linux.sh bundles without sips/iconutil/codesign;
  sign with `rcodesign sign`.

## Facts from the live test (Mac, 2026-10-20)

- Sign in, playback enable and personal app authorization each open the
  browser once. Personal app redirect is http://127.0.0.1:8989/login (the
  old from-scratch Spindle used 8898).
- Playlists load in full through the session (732 songs), lyrics sync,
  friends feed works, EQ is under Settings > Equalizer.
- While the window is covered by other windows, screenshots are stale;
  take a display screenshot (which uncovers the app) before judging state.

## Speed work (0.14.103)

- `timeline.rs` logs at INFO: `startup: <milestone> at N ms` (first frame,
  signed in, playback session ready, playlists listed, home loaded, friends
  loaded), `play: sound after N ms (<uri>)` per play, and the backend logs
  `slow: <ApiRequest kind> answered after N ms` for any read over 700 ms.
  Read Nick's spindle.log for these before guessing at what is slow.
- Sign in: the first /me check runs `api::client::impatient`, so a throttled
  shared app answers at once and the remembered account
  (verified_user_<source>.json in the data folder) signs in instantly; the
  PC log showed the old path waiting 32 s inside the client's own retries
  before the remembered account was even consulted. The remembered file is
  keyed on the client id only (PKCE rotates the refresh token on every
  refresh, so a key with it matched only after short runs) and deleted on
  sign out and when a grant is forgotten.
- Reads the personal app serves wait up to 5 s for its sign-in verdict
  (`ApiGateway::client_for`) instead of going to the throttled shared app
  when the shared app signed in first from the remembered account.
- The setup program takes its version from the root Cargo.toml (build.rs
  sets SPINDLE_VERSION); installer/Cargo.toml's own version is 0.0.0 and
  never bumped. Uninstall deletes the updater's .spindle-update-* staging
  folders and removes itself through a batch file in the temp folder.
- Friends: polled every 15 s with the panel open (and, until 1.0.15, every
  45 s with it closed while the session is up), refreshed the moment the session comes
  up or back. A read the session's end cut short now answers with a
  failure; before, `friends_in_flight` stayed set forever and the panel
  never refreshed again after a reconnect.
- Session reads fall back to the Web API after 10 s, not 30.

## Search, the Keychain and releases (Mac, 2026-10-21)

- Search goes through Pathfinder's `searchDesktop` (src/session_search.rs,
  hash from the web player build of 2026-10-21). Spotify answered it for a
  playback session started from the browser approval and refused it (403
  "Client/request not allowed") in every request form for the same
  session restored from its saved login. So the approval's refresh token
  is kept in `search-grant.json` in the state folder (saved by a playback
  browser approval or by Settings > Turn on full search, which runs the
  same approval without touching the playback session; Reconnect only
  restarts the session from its saved login), and search asks with
  an access token from it first, then with Login5. Without either, the Web
  API search answers (personal app for the playlist half while the shared
  app is throttled).
- Each build is signed anew, so after an update macOS shows a Keychain
  prompt before handing over the saved grants. Credential reads wait five
  minutes for it (credentials.rs TIMEOUT); at 20 seconds two of the three
  grants timed out and playback and the personal app had to be approved
  again.
- Since 0.14.129 each release also carries plain named copies for people
  downloading by hand: Spindle-Setup.exe, Spindle-Windows-Portable.zip and
  Spindle-Mac.dmg, without a version so
  /releases/latest/download/<name> (the README's Download links) always
  works. The updater's spindle-v<version>-... names must never change:
  fastframe-update matches assets by exact name. Every file is uploaded
  with a label (file#label), the notes are written for testers, and both
  exes carry CompanyName "Nick Austin" in their version info.
- Two releases dispatched close together publish in either order, and
  GitHub marks the last published as Latest: check that the newest version
  is Latest (edit the release, Set as the latest) or the updater offers
  the older one.
- Releases from 0.14.107 and older know the repository as
  Nicolasaustin/spindle and reject assets GitHub now serves from
  Limpingg/spindle ("Update asset does not belong to this release"); such a
  copy needs one manual install.

## Spotify look (0.14.124, 2026-10-21)

Nick asked for Spotify's own layout:
- Top bar: round Home button before a centered search field (dropped on a
  tight bar so `least_width` is unchanged); Listening activity sits beside
  the profile picture in place of the gear (Settings is in the profile
  menu). The player bar no longer has the friends button.
- Lyrics button uses the tilted vocal mic (assets/icons/mic-vocal.svg).
- The speaker button opens Connect as a right side panel
  (`devices::side_panel`, shares the Queue width): the playing device in a
  green card with this computer's sound output under its name, the arrow
  for the output list, the Jam line (or Start a Jam), the other devices,
  and Spotify's two help links. While another device plays, the output
  row moves under the list.
- A green strip under the player bar while a Jam runs or the music plays
  on another device (`player_bar::connect_strip`): the Jam opens the Jam
  box, the device opens Connect. Two old geometry tests set
  `hide_connect_strip`, since the demo data plays on another device.
- Jam box: the link copies on click and a QR code (qrcode crate, drawn as
  squares) sits under it.
- The setup program runs `ie4uinit.exe -show` so Windows redraws the new
  icon instead of its cached one.

- Player bar (0.14.128): Nick keeps his songs in playlists and does not
  use Liked Songs, so the heart by the title is a plus (Icon::CirclePlus,
  "Add to playlist") that opens the playlist picker on every song and
  never likes or unlikes. Song rows and menus keep their own like toggles.

## Council improvements (0.18.2, 2026-12-09)

Four reviewers (reliability, features, ease of use, visual) looked at
0.18.1. Built from their picks:
- src/game_mode.rs: while another app fills the screen (the Windows
  notification state says fullscreen D3D or busy, or the foreground window
  covers its monitor) and Spindle is not focused, `sync_power` treats the
  window as hidden (background budget) and `next_pass` drops the 1 s
  progress repaint. Looked at every 2 s.
- src/hotkeys.rs (global-hotkey 0.7, Windows and macOS): Ctrl+Alt+Space,
  Right, Left, Up, Down for play/pause, skip and volume while a game has
  the focus (on the Mac Control+Option+P plays, since macOS keeps
  Control+Option+Space for input sources). Keys wake the app through its
  Waker, which ends the tray's 30 s sleep; a repaint request did not. Setting `global_hotkeys` (Playback rows index 16), on by
  default; a key another app holds is skipped with a log line.
- http.rs: connect timeout 8 s, TCP keepalive 30 s, pooled connections
  dropped after 30 s idle, so reads after sleep fail fast.
- session_search.rs: each searchDesktop attempt gives up after 3 s and
  ends the session search (the Web API answers, and the backoff starts).
- Connect panel output list remembers being open (`connect_outputs_open`).
- Song table: the default order's "#" sort mark is grey, not green.
- Lyrics: 8 px solid plus 32 px fade at the panel top, first line 24 px
  down, so a line scrolled under the header never shows a flat cut.
- Not done: "Next: <song>" as the Next tooltip renamed the button for
  screen readers (a test guards its name).

0.18.3 (same day) built the rest of the list:
- Playlist picker (one song, no checks): playlists that already hold the
  song carry a check and a click takes it out (`UpdatePlaylists` remove);
  `settings.recent_playlists` (5, newest first) leads the list. Tests
  expect "Late night focus" as a CheckBox in the picker for that reason.
- Song rows: `settings.row_plus` (on, Playback rows index 17) swaps the
  Like heart for a plus that opens `widgets::row_picker`, an Area at the
  row drawn after the dialogs. Tests that look for row hearts set it off.
- src/sleep.rs and the moon in the Queue header: 15/30/45/60 minutes or
  end of this song; `handle_sleep` pauses and toasts.
- Player bar: "Not in history" badge while the built-in player plays here
  (its plays never reach Recently played, checked 2026-11-24); a toast
  when Soloist playback falls back to the built-in player.
- Tray: a greyed now playing line on top and "Add to <last playlist>".
- Enter in the search field plays the Top result (`search::top_result_play`)
  when that query's results are on screen.
- Search grant refresh runs on its own task behind a mutex, and a refused
  refresh retries once if the file holds a newer token.
- The # column's default ascending mark is grey; only a chosen order is
  green.
Still open: wake from sleep handling (WM_POWERBROADCAST), "Next: <song>"
tooltip without renaming the button.

0.18.4: Spotify's playlist menu and the memory saver.
- Playlist menus (`context_menu_items`): Make private / Make public for an
  owned playlist (`UpdatePlaylist` with `public: Some(..)`), and for any
  playlist `playlist_menu_extras`: Add to other playlist (every song, once
  the page has loaded in full), Create playlist, and Pin playlist outside
  the sidebar (whose own menu adds Pin; `SIDEBAR_MENU` tells them apart).
  Delete for an owned playlist was already there (checked on the Mac).
- src/lean.rs: `memory_saver` (None follows the computer: on with 8.5 GB of
  RAM or less, sysinfo) caps held artwork at 24 MB instead of 64
  (`images::set_lean`). Whether on or not, a window hidden for 60 s
  lets all artwork and stale pages go (not behind a game since 0.18.5:
  the page there still drew and loaded every cover again at once)
  (`ArtLoader::release_all`) and on macOS calls
  `malloc_zone_pressure_relief`. Playback rows index 18.

## Two rounds of bug hunting (0.18.5, 2026-12-09)

Five reviewers over 0.18.2 to 0.18.4. Fixed:
- game_mode counts a fullscreen app only on Spindle's own monitor
  (`remember_window` from entrypoint.rs) and skips maximized windows with
  a frame; a game on monitor 1 froze Spindle on monitor 2.
- Add to other playlist: `add_playlist_items` posts 100 at a time (a 732
  song copy failed with 400), local files left out. Pin only for library
  playlists. Make public hidden for collaborative playlists.
- Sleep timer "End of this song" pauses when repeat one starts the song
  over (judged by the clock since the last look) and polls only while
  playing.
- Session search: a timeout backs off 30 s, a refusal 600 s; the grant
  refresh waits 3 s and a failed one is not retried for 30 s.
- Row picker ignores the press on its first frame (a tap); taking a song
  out does not reorder recent playlists; `last_playlist` skips dead ids;
  the tray sets its menu on the first pass and hides Add for episodes.
- Soloist fallback toast waits up to 15 s for the built-in player and
  stays quiet after a Connect pick of another device.
- egui's scroll fade is off where Spindle paints its own (page, lyrics,
  sidebar chips, which restore the sidebar's setting).

## History, sharing and collaboration (0.18.6, 2026-12-09)

Nick wants every play to count for Recently played, On Repeat and Wrapped,
collaboration allowed, and nothing private unless he marks it private.
- librespot (the built-in player) never reports plays: it has no event
  service client, and go-librespot ships its event manager as a dummy on
  purpose (the real one is a private plugin). Do not build one. Plays
  count through Soloist (Spotify's own player, held for while it starts,
  never handed to the built-in player while `soloist_enabled`) or through
  a Spotify app driven over Connect. The "Not in history" badge now opens
  Soloist setup on click. Spindle has no private session switch anywhere.
- Every new playlist starts public (create dialog, Save queue, Save radio,
  the Winamp skin's save); the switch in the dialog makes one private.
- Playlist menu for owned playlists: Invite collaborators / Stop
  collaborating (`Action::SetPlaylistCollaborative`, Web API
  `collaborative`; turning it on copies the link to send and sends
  `public: false`, which Spotify requires of collaborative playlists).

## Spindle 1.0 (2026-12-10)

Nick's list for 1.0, all of it but Apple notarization:
- fastframe-update never downloads a new major version on its own: 0.18.x
  copies offer 1.0.0 and wait for a click, and the next Spotifast major
  (Spindle 2.x) will do the same. Two update tests use "1.999.0" for a
  release newer than 1.0.0 within the major.
- Soloist stays forced for everyone (Nick said so after I suggested
  forcing it for his account only); README and release notes say a
  Soloist key is needed.
- Wake: `after_wake` on fastframe-power's `Event::Resumed`, or when two
  passes are more than 120 s apart by the wall clock (the tray sleeps at
  most 30 s), sends `Command::Reconnect` and asks for devices and the
  playback state; once per 30 s.
- Home already showed the last run's shelves at startup (upstream
  `HomeSnapshot` in the account cache); nothing to build.
- Next's tooltip gets a second line "Song · Artist" from the queue read
  when it matches the song playing (`player_bar::up_next`); the button's
  name stays "Next".
- Settings > About > Save log (`Action::SaveLog`): spindle.log,
  spindle.1.log, panic.log and each Soloist account's soloist-output.log
  (already redacted) in one file, "Spindle <version> log.txt" in
  Downloads, then the folder opens.
- Windows signing: scripts/sign-windows.sh signs spindle.exe (before the
  setup program embeds it) and spindle-setup.exe with Azure Trusted
  Signing through jsign 7.1, when the AZURE_TENANT_ID, AZURE_CLIENT_ID,
  AZURE_CLIENT_SECRET, TRUSTED_SIGNING_ENDPOINT, TRUSTED_SIGNING_ACCOUNT
  and TRUSTED_SIGNING_PROFILE secrets exist; without them it logs a line
  and leaves the files unsigned. The release notes drop the SmartScreen
  advice once signing is on. Never tried with a real account yet.

## Listening line (1.0.1, 2026-12-10)

Nick asked for a tracker of songs and minutes, for the session and
overall, as text across the bottom of the app. src/listening.rs counts
time while a song plays (any device Spindle shows, 35 s at most per look
so a sleep adds nothing) and a song once it has played 30 s; totals by
local date (jiff) in `listening.json` in the state folder, written through
`App::files` every minute and at shutdown, never in demo. Field
`App::listened` (`plays` and `listening` were taken: upstream's
history.rs keeps the last 500 local plays for Recently played).
`player_bar::listening_strip`, a 20 px panel under the connect strip:
This session, Today, the year, All time; pieces drop from the right when
the window is narrow. Setting `listening_line` (Playback rows index 19)
defaults to on, off under cfg(test) so layout tests keep their sizes.

## Social, Jam and placement (1.0.2, 2026-12-10)

From Nick's screenshots of Spotify:
- Listening stats: right-click (`player_bar::listening_menu`) moves them
  to the sidebar foot (`listening_in_sidebar`, Playback rows index 20) or
  hides them; profile menu > Listening stats opens `Dialog::ListeningStats`.
- Friends (`friends::menus`): the avatar and name get Unfollow
  (`ApiRequest::FollowUser`, Web API /me/following type=user), Copy link to
  profile and Open profile in Spotify (Block and Report have no API); the
  song and artist get `item_menu` plus Start a Jam; where it plays from
  gets `context_menu_items`.
- Jam: started on Soloist's device when Soloist plays (`Command::StartJam`
  carries it, `local_device_id` in social-connect), never tried live.
  `jam::queue_header` puts Spotify's Jam header in the Queue panel (host's
  Jam, people as letter tiles, Invite, End, an invite card with Copy link
  and QR) and an "In this Jam" list. `Command::CheckJam` reads
  /social-connect/v2/sessions/current (read only, never starts one) every
  15 s with the panel open and 30 s otherwise, so a Jam started on the
  phone or a TV shows; its "no Jam" ends the Jam here only after the same
  check has once seen it running (`jam_check_works`), in case the path is
  wrong. Clicking the Jam in the green strip opens the Queue panel.
- Queue panel header: underlined tabs Queue and Recently played (tests look
  for "Recently played" as a Button).
- Add to playlist marks collaborative playlists with Icon::Users.
- Device name names Soloist too (no hash suffix unless it is still
  "Spindle"); the built-in player's Connect device is "<name> (built-in)".
  Soloist takes it at its next start.

Same release, after Nick's "Finish it all":
- Profiles: `Page::Profile(user id)` (encoded "profile:<id>",
  `Page::from_uri` takes spotify:user:<id>) drawn by ui/profile.rs with the
  shared `collection::hero`: Public Playlists, Recently played artists,
  Followers, Following, Follow/Following and Copy link. Data from
  librespot's spclient `get_user_profile` (50 playlists, 10 artists),
  `get_user_followers`, `get_user_following` (user-profile-view v3) in
  `session_reads::profile_view`, `Command::Profile`, `App::profiles`.
  Friend names, the friend menu, the profile menu and a playlist owner's
  name open it.
- Shared with: the playlist byline's "and N others" (`Hero::shared_with`)
  opens `Dialog::SharedWith(id)`: the creator and everyone who added songs,
  with counts from the loaded rows' added_by; a click opens the profile.
- Shortcuts: src/shortcuts.rs lists the app commands (`APP`) and game keys
  (`GAME`) with defaults; `settings.key_bindings` keeps only changes ("" for
  none). keys.rs answers changed keys first and swallows a changed
  command's default. `Dialog::EditShortcuts` (Settings > Playback >
  Keyboard shortcuts, row index 21, or Customize in the shortcuts list)
  records the next key press (`keys::capture`); game keys need a modifier
  or an F key and are re-registered when they change (`Hotkeys::set` takes
  the bindings; while one is being chosen they let go).

## Council and bug hunt on 1.0.2 (1.0.3, 2026-12-10)

Eight reviewers on four models (Fable, Opus, Sonnet, Haiku). Fixed:
- Quiet (`App::quiet`: behind a game, hidden or in the tray): `next_pass`
  waits for the real playback poll (15 s) instead of upstream's 4 s remote
  pass, which forced Soloist had turned on for every gaming session; the
  friends poll and the idle Jam check stop. The idle Jam check is every
  30 s with the Queue or Connect panel open, else every 2 minutes.
- Jam: checks carry an epoch (`jam_epoch`), so a late answer never brings
  back a Jam just ended or ends one just started; a check with no engine
  still answers; a new Jam resets the invite card and people view; Start
  during a live Jam keeps its device.
- Forced Soloist: setup shows "Not now"; with Soloist away, controls and
  Transfer still reach a phone or TV (`elsewhere` in `apply`);
  `redirect_built_in` pauses after two failed moves and toasts when
  Soloist is away; Soloist's failure texts no longer point at the built-in
  player.
- Shortcuts: overrides match modifiers exactly (`keys::take_exact`), run
  before any default is let go, and leave caret keys to text fields; a
  game key must parse for global-hotkey (`hotkeys::valid`), and the letter
  F alone is refused.
- `WakeReconnect` clears the drop count; an unreadable listening.json is
  renamed aside, not overwritten; a failed follow rereads the profile;
  profile ids are percent encoded; sign-windows.sh needs all six secrets;
  sleep timer offers 5 and 10 minutes.
Not done: listening counts a song once when repeated back to back; no
Pause command (the built-in player is paused with Toggle); tests for
game_mode, hotkeys, after_wake, check_jam and redirect_built_in.

## Council picks built (1.0.4, 2026-12-10)

Nick said "lets do all" to the council's list. Built so far:
- `Action::AddPlayingToLastPlaylist`: an app command (no default key) and
  a game key (Ctrl+Alt+A, Control+Option+A on the Mac).
- Settings: Playback rows 16 to 21 draw in their own section, "Gaming and
  extras", after Playback (same `playback_rows` indexes).
- Listening stats: `Listening::credit` counts plays per song per year
  (`songs` in listening.json); the dialog lists the year's top 5 songs and
  artists and says the counts are this computer's only.
- Appearance > Accent colour: `settings.accent` (seven swatches, any
  colour, or Theme) replaces the palette's accent in `sync_theme`.
- First run: the register card says Step 1 of 3 (it must stay short: a
  test fits the sign-in card in 760x520), Soloist's welcome says why it
  exists (plays count), one term "Soloist key", pairing names Spotify's
  desktop app, Mac install notes say Apple silicon and the Done step.
Left from the list: tests for the new background paths, Discord Rich
Presence, a Now Playing panel, pairing Soloist without Spotify's app,
crossfade (unknown whether Soloist has it), the mini player (hidden on
purpose; ask Nick).
Live test on the Mac (2026-12-10, 21:25, a 1.0.2 or 1.0.3 copy with
Soloist playing): Queue and its Recently played tab, the Connect panel,
Listening activity, the profile menu, Listening stats, a friend's profile
page (followers, following), Start a Jam on Soloist (box with link and QR,
green strip, the Jam header in the Queue panel, still there after 35 s of
CheckJam, End) all worked. Background computer use (computer_app_click)
does nothing in Spindle: egui answers the press with a selection only, so
ask Nick for full control and click by coordinate. The Listening stats
dialog's switch has no label beside it.
The daily Spotifast check runs (last 2026-12-11, by hand as a test:
"v0.18.0 is already in main").

## Discord Rich Presence (1.0.5, 2026-12-10)

src/discord.rs: one thread speaks Discord's local pipe (discord-ipc-0 to
9; a named pipe on Windows, a socket in TMPDIR or XDG_RUNTIME_DIR
elsewhere): handshake, then SET_ACTIVITY type 2 (Listening) with title,
artist, the cover's https URL and start and end times, so Discord draws
the progress bar. `App::sync_discord` runs each pass and `Presence::set`
sends only a new song, a seek (start moved over 4 s, once per 5 s) or a
clear (paused, episode, switch off). Looks for Discord every 30 s while
there is a song and no pipe. Never in demo (`offline`).
Settings > Gaming and extras: "Show my song on Discord"
(`discord_presence`, on by default, Playback rows index 22). The card is
published under Nick's Discord application "Spindle", ID
1580769921929973895 (`discord::DEFAULT_APP_ID`, made in his developer
portal 2026-12-10; the name is what follows "Listening to"). The ID field
(`discord_app_id`, index 23) shows only if the default is ever empty.
Never tried against a real Discord.

## Font and themes (1.0.6, 2026-12-11)

Nick: the app looks like Spotify but the thin font ruins it, and he wants
better themes.
- Bolder text (`settings.bolder_text`, on by default, off under cfg(test)
  since every layout test was measured in Inter; Settings > Appearance):
  `theme::set_bolder` installs Figtree (assets/fonts/Figtree.ttf, OFL,
  variable, a fastframe `LocalFont` leading Inter) and `regular`, `medium`
  and `semibold` each answer one weight heavier; egui's own text styles
  lead with the medium faces. Spotify's own face (Spotify Mix) is theirs
  and never shipped.
- src/spindle_themes.rs: ten palette files in assets/themes (Blackout,
  Midnight, Neon, Sunset, Crimson, Ocean, Gold, Mono, Daylight, Sakura),
  written into the themes folder once (`.installed-spindle-themes`), where
  the picker lists them beside the eight shared ones. A test holds each to
  7:1 text and 4.5:1 secondary and dim. `--demo-show theme-midnight`
  shows one. A light theme with its own accent colours the play button.
  Four more take their colours from records Nick named (palettes only,
  never the artwork): Nitrous (white and blue, guessed from a thumbnail),
  Igor (pink), Call Me If You Get Lost (cream and green), Flower Boy
  (sunset orange and sunflower yellow), Pompeii Utility (ash, terracotta
  and ember, made from the title: the cover was never seen here). Nick
  asked for the record's own pictures in that theme; they are not shipped
  (the artwork is the label's and the repository is public). A theme
  backdrop drawn from the cover Spotify serves at run time, or from a
  picture of his own in the themes folder, is the open idea.
- 1.0.8: seven more record palettes, from the covers Spotify serves
  (looked at here, never shipped): Oh Yeah (Steve Lacy: navy and hot
  pink), Melt (Not For Radio: black and forest green), Gap Year (Laila!:
  cobalt), Liim Lasalle Loves You (wall green and brick), The Melodic
  Blue (Baby Keem: slate and coral), Charm (Clairo: cream and rust, from
  her artist picture since the album was not served) and Samara Cyn (film
  greys, from her artist picture). Nitrous (white and black) and Pompeii
  Utility (cream, brown and tiger orange) were redone from their real
  covers; `spindle_themes::OLD` lets `install` replace a file that still
  holds earlier colours. Covers are reachable with curl from i.scdn.co
  once the Spotify connector's search gives the address. "Radio" in
  Nick's list was never identified.
- Background picture (1.0.7, Settings > Appearance, `settings.backdrop`
  Off / Song playing / Keep this cover with `backdrop_url`, off by
  default): `ui::page_backdrop` paints the cover behind the page pane
  under a veil of the pane's colour (thicker downwards) in place of the
  header wash. `App::page_backdrop` is a second `LyricsBackdrop` made 900
  px and barely blurred (`LyricsBackdrop::page`). The cover is read from
  Spotify at run time, which is how Nick gets a record's picture behind a
  theme without the app shipping artwork. `--demo-show backdrop`. A
  picture file of his own is not built. Light themes with their own
  window colour now fill the panes with it (`Palette::pane`).
- Sign-in with fewer steps (asked 2026-12-11, then dropped by Nick the
  same night; nothing built): Spotify allows
  a Development Mode Client ID five users and a developer one ID, so a
  Client ID of Nick's built in would cover him and four friends he adds
  in the dashboard; the Soloist key is per account and stays while Soloist
  is forced.

## Mac icon and the Keychain prompt (1.0.9, 2026-12-11)

- Mac icon: Nick found the picture dim and blurred in the Dock and asked
  for headphones alone, no head. `make-icons.py` `mac()` draws bold neon
  headphones and one wave on a lit green tile (sheen, soft shadow) for
  spindle-mac-1024.png, packaging/macos/icon-1024.png and spindle.icns.
  Windows, the tray and the in-app logo keep his picture and the small
  drawing. Rerunning the script rewrites the other files with different
  bytes; restore them with git unless the picture changed.
- Nick hates typing the Mac's password after every update. Cause: each
  release is signed ad hoc, a new signer each time, and the Keychain ties
  the saved grants to the signer. The Release workflow now imports a
  self-signed code signing certificate from the SPINDLE_MAC_CERT_P12 and
  SPINDLE_MAC_CERT_PASSWORD secrets when they exist and bundle.sh signs
  with it (`SPINDLE_SIGN_HASH`), falling back to ad hoc. Nick made the
  certificate on his Mac and added both secrets on 2026-12-11 (GitHub's
  secrets API is closed from here, and a key is never typed into a form
  for him). 1.0.9 is the first release signed with it: its log says "1
  identity imported" and "signed with Spindle's own certificate" (SHA-1
  6011ED59...7724, good to 2036). The update to 1.0.9 asks one last time
  (Always Allow); whether 1.0.10 then stays quiet is not yet seen. Never
  commit the certificate's key: any app signed with it would read
  Spindle's saved sign-ins.

## Mac sign-ins in files (1.0.11, 2026-12-11)

The certificate did not stop the prompt: Nick still got "Spindle wants to
access key com.nickaustin.spindle, enter the login keychain password"
after it. A prompt that asks for the password is the Keychain's partition
check, which for an app with no Apple team ID is tied to the build's hash,
whatever certificate signed it. Only Apple's developer program (99 dollars
a year) fixes that inside the Keychain. Nick chose files instead.
credentials.rs on macOS is now `FilesOverKeychain`: grants live in
`PrivateFiles` (state folder, credential-storage/<key>.grant, mode 600,
folder 700, plain bytes after a magic line); the Keychain is read only
when a file is missing, and what it returns moves into a file. Nothing new
is written to the Keychain; sign-out deletes from both. So the update to
1.0.11 asks one last time per saved grant, and later ones never. Any
program running as the user can read the files (Spotify grants, never the
password); he was told. The certificate signing stays in the workflow,
harmless. Windows and Linux are unchanged. Not seen on the Mac yet.

## Colours follow the song (1.0.12, 2026-12-12)

Nick asked for the theme colours on the song playing, changing with each
song and its cover. Settings > Appearance > "Colours follow the song"
(`settings.theme_follows_song`, off by default since it replaces the
chosen theme while a song plays): `App::sync_song_theme`, run from
`apply_theme`, makes a whole palette from the playing cover's colours
(`spindle_themes::from_colours` over `art_palettes`, the same dark panes
and bright accent as My Picture through the shared `palette_text`) and
holds it in `App::song_theme`. The last song's colours stay until the next
cover is read; a cover with no colour, or nothing playing, shows the
chosen theme. It is always a dark theme and leads the listener's own
accent colour. `--demo-show song-theme`. Tested by unit tests only; never
seen on a screen here, and Nick has to turn the switch on.

1.0.13: Nick's screenshot showed the player bar and the gap between the
panes still black under a brown song theme (`Palette::gutter` is black
for every dark theme). While a song's colours show, `theme::set_song_gutter`
(a thread local beside the palette, so palette files keep their fields)
makes the gutter a deeper shade of the song's pane colour; the player
bar, the strips under it and the pane corners all read it.

## Speed, networking and bug sweep (1.0.14, 2026-12-12)

Nick asked for a bunch of agents on the best improvements and bug fixes,
then to focus on networking and performance. Four read only reviewers
(speed, bugs, backend, ease of use); built from their reports:
- Repaints: a row's "added 5 minutes ago" asked for a frame every second
  for as long as it was on screen, behind a game too; it now asks for the
  moment its words change (`util::relative_date_next_change`). A toast
  draws at 60 fps only through its fades. `next_pass` asks for a pass
  every 2 s while `game_covered`, so the window wakes when the game goes.
- Per frame work: `last_playlist` builds no list of every playlist; the
  playlist picker's checks use `App::playlist_holds` (no set per playlist
  per frame); the player bar visualizer returns at once when Off;
  `spindle_themes::install` reads only the files named in `OLD` at start.
- Fewer requests: with `row_plus` on, `request_contains` skips a list's
  songs and episodes (two Web API calls per 50 rows that only a song's
  menu read); the song menu and the selection menu ask through
  `request_contains_now`. Devices and queue polls stop while `quiet()`.
  A palette change works the cover tints out again from `art_palettes`
  instead of clearing them, which had every visible cover read again at
  each song while the colours follow the song (`accent_missing` and
  `accent_failed` are no longer cleared by a theme change).
- Connections: `http::build_collection_client` keeps one client per proxy
  setting (a Jam check made a new one, with a new TLS handshake, every
  time); `WakeReconnect` replaces the main client and forgets the kept
  one, since pooled connections are dead after sleep and the idle timer
  does not count time asleep. `ArtLoader`'s `fetch` lets one download of
  a cover run at a time and hands its bytes to the others waiting
  (`Inner::fetching`). `profile_view` sends its three reads together;
  `fetch_user_names` reads four at once with 10 s each; a playlist
  header waits 1.5 s at most for its owner's name; session search waits
  3 s at most for the Login5 token and goes on with the playback grant
  alone when that fails.
- Bugs: a Jam whose end or start failed left `JamState::Failed` set and
  stopped every Jam check (a failed end now toasts and goes back to Off;
  a failed start counts as no Jam once its box is closed); the Jam box
  closes when a check finds the Jam ended elsewhere; Enter in search no
  longer plays a playlist while the songs half is still on its way; a
  cover that cannot be read gives the chosen theme, not the last song's.
- Look: the Connect strip and the Connect card take a tinted theme's own
  colours (stock dark keeps its greens and grey).
Not done from the reports: softened covers held outside the artwork
budget (16.8 MB at most; shrinking them changes the blur), per frame
clones on the profile, friends and listening stats views, the QR code
drawn anew each frame, lyrics asking for frames behind a game,
`WORKING` in session search remembering the bearer, listening.json
written every minute, settings search missing Spindle's Appearance rows,
"You's Jam" for an account with no display name, the bare switch in
Listening stats, Keep this cover with nothing playing. None of this was
measured or seen on a screen: tests and a Windows build only.

## Fifty reviewers on networking and speed (1.0.15, 2026-12-13)

Nick asked for 50 Opus agents on networking and performance. Fifty read
only reviewers, one slice of the code each (20 at a time is the limit);
about 40 had findings. Built:
- Requests that no longer go out: the library is not listed a second time
  at each start when the shared app gave it (`reread_playlists_over_session`
  checks `shared_grant`); the playlist tree is read again after 120 s away,
  not 5 (`ROOTLIST_REFRESH`); friends are polled only with the panel open;
  a Soloist song change sends one queue read, not two; Recommendations are
  not fetched with their shelf hidden; a rate limit longer than the 30 s
  cap is not retried three times into the same ban (api/client.rs
  `beyond_cap`); a receiver being activated is asked after once a second,
  not once per answer; a Soloist that never lists is asked after every
  30 s behind a game, not 12; `session_reads::user_profile` keeps names
  and pictures for the run (2000 at most).
- Faster answers: idle connections live 90 s, not 30 (`http.rs`; wake has
  its own fix); six cover downloads at a time (`DOWNLOADS` in
  `fetch_once`); session playlist pages after the first are 200 rows
  (backend.rs, `PLAYLIST_PAGE_SIZE * 4`); session search asks for its
  three tokens together, remembers which bearer and variables answered,
  keeps its grant token's expiry by the wall clock, and backs off 30 s
  when the backend's 10 s limit cuts it off (`session_search::back_off`);
  `client_for` waits for the personal app's verdict once per sign-in
  round, not once per request.
- Wake and network: `Command::WakeReconnect(bool)` always makes new HTTP
  clients and reconnects the session only when it was up;
  `NetworkStatus(true)` after an outage makes new clients too.
- Wakeups: hidden or in the tray, `next_pass` no longer runs every second
  while music plays (`playing && !quiet()`, with `song_end` as its own
  deadline for the poll at the end of a remote song); `tick_deadline` had
  a deadline for a daily update check `tick` never makes, which woke an
  app open over 24 h every 4 s for good; eviction asks for no wake of its
  own while quiet; the launch update check waits 15 s; Settings measures
  storage every 60 s, not 5; a missing background picture file is not
  retried every 3 s; lyrics ask for no frames while quiet (`quiet` is
  `pub(crate)`).
- Per frame and per pass: `background_frame` works the playing song out
  once (`refresh_frame_now` after `apply_actions`, cleared at the end);
  `current_track_uri` copies only the address; search results and the
  friends list are taken out for the drawing and put back, the profile
  view is an `Arc`, Home's Recently played copies its 16 cards, saved
  episodes copy only rows in view, the queue's Save check builds no list,
  the Jam QR code is kept per link, tooltips for Next and the format badge
  are built on hover, the media cover is looked for on disk every 2 s at
  most (`media_art_miss`), Listening stats sorts by reference.
- Memory and disk: a window hidden 60 s also lets the softened covers and
  both backdrops go; the memory saver holds 32 softened covers; a
  backdrop is never enlarged before its blur; the cover folder on disk is
  trimmed to 256 MB at each start (`prune_art_cache`); listening.json is
  saved every 5 minutes and at suspend; Soloist's output is not redacted
  once its log file is full; the system font scan starts on a thread
  before the window is made (entrypoint.rs).
Tried and taken back because upstream tests guard the old behaviour: a
slower poll while a phone plays and nobody looks, and a wait before a
failed Home refresh is tried again.
Reported and not built: Soloist's native audio is off in every release
(`--no-default-features` drops `soloist-native-audio` along with
MilkDrop: no Mac Soloist EQ or volume fader, no Windows visualizers;
adding `--features soloist-native-audio` to spindle-release.yml was never
built with zig, ask Nick); the remembered account could sign in before
/me answers; Home and library snapshots are written with fsync on the
backend's command loop (account_cache.rs); the Web API token refresh can
lose a rotated token when a search is aborted mid refresh, and holds its
lock for a slow refresh (api/client.rs); Jam could ride on the dealer's
`social-connect/v2/session_update` push; the sidebar list is rebuilt
every frame and warms softened covers for every row; artist pages wait
for the header before asking for top songs; EP checks run one at a time;
the personal app's quota refusal is not remembered; lyrics and picked
songs are copied per frame; `play: sound after` is never logged for
Soloist plays; `ArtistListeners` is dead code; fat LTO and
`target-cpu=x86-64-v2`; the Connect output list can stay on "Finding
audio outputs" after a restart; Save log reads on the UI thread.
None of it measured or seen on a screen: tests and a Windows build only.

## Themes cost nothing behind a game (1.0.16, 2026-12-13)

Nick asked that themes never touch FPS, RAM, GPU or CPU while he games.
Four read only reviewers (theme switching, theme pictures, drawing behind
a game, resident cost) agreed on two real costs. Built:
- No painting behind a game. winit never reports a window covered by a
  fullscreen game as occluded on Windows (checked in its source), so every
  pass there (one each 2 s for the game check, plus polls and events)
  drew and presented the whole window on the game's GPU. vendor/eframe now
  has `set_paint_paused` (winit_integration.rs, exported from lib.rs, used
  in glow and wgpu `run_ui_and_paint`): while set, a window without the
  keyboard focus runs `PassMode::LogicOnly` (a screenshot still paints).
  `sync_power` sets it with `game_covered` and asks for a frame the
  moment the game lets go. The focus check is live, so a click that
  brings Spindle forward always gets a full pass (see the dropped clicks
  note). Carry this over whenever eframe is repackaged, like the overdue
  redraw change. winit's WM_PAINT calls DefWindowProcW, so a skipped paint
  does not loop.
- No reveal behind a game. A palette change took a picture of the whole
  window off the GPU and faded over it (fastframe_theme `Transition`,
  screenshot plus a frame request per frame), once per song with Colours
  follow the song. `apply_theme` now reveals only while `!quiet()` and
  the window has focus; otherwise the colours change at once.
- `sync_song_theme` changes nothing while `quiet()`: no cover read, no
  restyle; the new song's colours come when the window is seen. It reads
  the cover's address by reference (`App::now_art`, `now_art_large`) and
  returns early while the held song's cover still plays.
- Background picture: while `quiet()` the picture held stays (no download,
  blur or upload per song). A picture that fails waits 3, 6, 12, 24 s and
  is given up on after five tries until the song changes (it retried every
  3 s for ever). The opaque scan runs off the drawing thread.
- `art_palettes` is let go past 1500 covers (it grew for the whole run);
  a palette change works the tints out in place, no clone per cover;
  `tint_for` builds no String while a cover is pending.
- Bolder text off no longer builds the fonts twice at each start
  (`theme::preset_bolder` before `theme::install`).
Tests: song_colours_wait_while_nobody_looks,
no_reveal_picture_behind_a_game_or_without_focus,
cover_colours_are_capped_and_retinted_in_place,
backdrop_gives_up_on_a_picture_that_never_comes. Not measured on the PC:
the paint pause depends on `game_mode` seeing the game, as before.
`tests/branding.rs` fails on two upstream guide pages under docs/_guide
that still say Spotifast (not from this change); examples/ still name the
`spotifast` crate and do not build, so run tests with `--lib --bins
--tests`.

## Networking: tokens, quota and the command loop (1.0.17, 2026-12-13)

Nick: "focus on networking". Three read only reviewers checked the items
1.0.15 reported and did not build. Built:
- Token refresh on its own task (`WebTokens::access_token` spawns
  `refresh_locked`, a fresh token takes a `try_lock` fast path). Spotify
  hands out a new refresh token with each refresh; a search aborted at the
  next key press, or a read under a timeout, could drop the refresh after
  Spotify answered and before the new token was kept, so the next refresh
  sent a retired token and signed the listener out. `WebTokens::token_url`
  and `auth::refresh_at` let a test point it at a local server
  (a_refresh_finishes_when_its_asker_is_dropped). The lock is still held
  for the refresh itself.
- Quota rest (`ApiClient::quota_rest`): a Development Mode QUOTA_EXCEEDED
  rests that app 60 s, doubled while the first request after each rest is
  refused again, 30 minutes at most, ended by any answered request or a
  new Client ID (each verification makes a new client). While it rests,
  requests return QuotaExhausted without going out and `client_for` sends
  the personal app's reads to the shared app when that is Ready. Before,
  each read went to the refused app first, and listeners with no shared
  grant kept polling it every 15 s (a_quota_refusal_rests_the_app).
- Home, playlist list and Liked Songs snapshots are written by
  `store_account_snapshots`, an ordered writer off the backend's command
  loop (each write's flush held every command up, plays included). Sign
  out queues the folders' removal on the same writer, so a sign-in right
  after still keeps its own; Shutdown drains it.
- Artist pages ask for Popular with the header (the header's answer still
  asks when that could not), one round trip sooner.
- The first sign-in check waits 3 s at most (`SIGN_IN_CHECK_WAIT`) when a
  remembered account is on file, then signs in with it; on a half dead
  network it waited out the 8 s connect and 30 s request timeouts.
Not built: EP checks one at a time (changing it edits Spotifast's own
album_type_lookup tests, which would conflict at every merge), Save log on
a thread (not networking), Jam over the dealer push.
`demo::tests::storage_shows_measured_sizes_and_refreshes_after_clearing`
fails under load (a Windows build alongside) and passes alone.

## Fewer requests at start, playback login renewal (1.0.18, 2026-12-23)

Nick: "keep going until we 20x performance", then "mainly on pc". His
Mac's 1.0.17 log was read (first frame 389 ms, signed in 514 ms, home
loaded 3795 ms); the PC could not be reached. What it showed and what was
built:
- "engine connect failed: Bad credentials": Spotify refused the saved
  playback login, the app did not try again, and the session stayed off
  for that run, so every session read took the Web API. A refused grant
  is now renewed once with the refresh token `session_search` keeps from
  the browser approval (`Worker::renew_playback_grant`,
  `Command::PlaybackRenewed`): same client id, so its access token connects
  as a fresh approval does and the new login is saved. Log lines: "renewing
  it from the approval", then "playback login renewed". Why Spotify refused
  the login is not known. One guess, not checked: the device id is a hash
  of the device name, so a PC and a Mac both named "Spindle" share one.
- Home and the playlist list were asked for before the session was up (PC:
  signed in at 196 ms, session at 708 ms). The Web API got New releases'
  stand-in (the followed artists, then one request for each of up to 50)
  and Made for you's (four searches), then the app asked again through the
  session and dropped those answers. `Worker::wait_for_session` holds these
  three reads for the sign-in's first connection, 2.5 s at most
  (`SESSION_WAIT`), and lets them go when it fails. A ready session drops
  them, because `App::handle_playback` asks again.
- That stand-in held one background slot for all its reads and so filled
  the six transport slots: a playlist opened meanwhile queued behind up to
  50 requests. Each read now takes its own (`ApiClient::in_background`,
  four at once).
- The sidebar looked up covers and subtitles for every playlist each frame;
  `bare_playlist_entry` and `dressed` do it for the rows on screen.
- `play: sound after` is now logged for Soloist plays (it never was).
- Settings > Storage showed the old play history size for a minute after
  clearing it (the look came before the background write); it looks again
  after 2 s. The storage test failed on every run because of this.
Measured with src/frame_costs.rs (300 playlists, 3000 songs, two runs each,
Linux server): drawing a still window 10 to 14 percent cheaper (home 855 to
770 us, playlist 662 to 572). The logic pass, all that runs behind a game,
is 8 us every 2 s, unchanged: nothing is left to win there.
Not seen on a screen or against Spotify: the renewal and the held reads
have unit tests only. Read the next log for "renewed" and "home loaded".

## Reconnect notice, New releases kept on disk (1.0.19, 2026-12-23)

Nick's PC log (1.0.18, RTX 4090): first frame 184 ms, signed in 418 ms,
home loaded 2953 ms (1.0.17 the same evening: 248, 816, 4509). Resuming a
song through Soloist took 130 ms from command to sound.
- The PC had the Mac's trouble too: "Bad credentials" at each start, and
  the 1.0.18 renewal failed because Spotify had revoked the browser
  approval as well ("The grant expired or was revoked"). The cause is not
  known. Only a new approval helps, and nothing offered one: "Set up
  playback here" was hidden while Soloist is a device, which is always.
  `App::playback_refused` / `reconnect_due` now show a notice on Home and
  that row in the Connect panel until a session comes up. Demo: `--demo-show
  reconnect`.
- "Spotify quota refused source=personal" two seconds after the second
  start in 20 s: each start without a session asked about up to 50 followed
  artists for New releases, and the answer lived in memory for an hour. It
  is now kept in the state folder (new-releases.json) for 12 hours and
  removed on sign-out.
- The log had "the window stalled for 557 ms in one update" with nothing to
  say why. `timeline::step` now logs `frame: <step> took <ms> ms` for any
  step of a frame over 80 ms. Read it in the next log before guessing.
Seen in the demo only, not against Spotify.

## Edit details from the page (1.0.10, 2026-12-11)

Nick did not know Spindle could change a playlist's cover and description:
Edit details (name, description, cover, private) only sat in the playlist's
menu. On his own playlists the page's cover now shows Spotify's pencil and
"Choose photo" on hover and opens Edit details on a click, and so does the
title (`collection::HeroEdit`, `Hero::edit`); other people's playlists keep
Enlarge cover. Not seen on a real account.

Same release: Background picture gets "Choose a picture"
(`Backdrop::Mine`, `settings.backdrop_file`, `Action::ChooseBackdrop`,
`Backend::choose_backdrop` with rfd like the cover's, addresses that start
`images::OWN_PICTURE`). The file stays on the listener's computer. Nick
sent a picture of Homer Simpson and asked for a theme with it inside the
app, calling it fair use: the Homer palette (plum, yellow, cream) ships,
the picture does not (a studio's character in a public repository), and
he picks the file himself with the new button. Choosing a picture also
makes its theme (`spindle_themes::from_picture`: panes in the picture's
widest hue, dark and muted, accent its most vivid other hue), written to
the themes folder as My Picture.json and selected.

## Spotifast 0.19.0 (Spindle 1.19.1, 2026-12-27)

The first merge done by the daily scheduled task (issue 4): 34 files in
conflict. crmne/egui moved to 1b25156; its packaged eframe is identical to
f10a393's, so vendor/eframe only got the new SPINDLE_EGUI_REV. The sync
script did not say so: with a conflict in the egui lines it reads Spindle's
old revision first. Compare MERGE_HEAD's Cargo.toml by hand.
- New from Spotifast: the Go to palette (Ctrl+K), lyrics that fill word by
  word, albums dragged to playlists, an artist's liked songs, several songs
  moved together, sort by artist, the song's format under its artist,
  Indonesian and Vietnamese, many Soloist and Connect fixes.
- Kept as Spindle's: no mini player, MilkDrop, Settings or full screen
  buttons in the bars, the plus with its picker, one size lyrics with
  Spindle's colours, shelf cards that grow to the column (the arrows are now
  Spotifast's, with keyboard and drag), "Not in history" by the volume.
- Two sleep timers now exist: the queue's moon (src/sleep.rs) and
  Spotifast's in the playing song's menu (`App::sleep_timer`). Setting one
  clears the other, and the moon shows and turns off either.
- Behind a game: the open playlist's new recheck waits for `quiet()`, the
  sleep timer countdown asks for no pass a second, toast fades stay at 250 ms.
- Off under cfg(test), where Spotifast's tests expect otherwise: the shelf
  bleed (`CARD_BLEED`), dragging Next up rows (`App::arrange_next_up`, with a
  test of its own in demo.rs), and no key for MilkDrop (Ctrl+Shift+K).
- jiff is 1.0: `Zoned` is `ZonedDateTime`.
Tested by the suite, a Windows cross build, a Mac type check and demo
screenshots on Linux. Not seen on Nick's PC or Mac, nor against Spotify.

## Spotifast 0.17.3 and 0.18.0 (Spindle 0.17.301, 0.18.1, 2026-12-08)

0.18.0 moves egui to 0.38 (crmne/egui f10a393) and draws Spotifast's
controls with fastframe-ui. vendor/eframe was repackaged from f10a393; the
overdue redraw change in run.rs now calls `run_ui_and_paint(..,
PassMode::Full)`. Spindle keeps its own pill and soft buttons, shelf
arrows, setting dividers, row look and active fills; the song table
(column headers), switches, menus and spinner are Spotifast's new ones.
Soloist's Audio quality menu (Lossless included) and the format badge in
the player bar come with 0.18. `autoscroll::show` takes the id salt as its
second argument, and egui's `Id::new` is deprecated for `Id::unique`.

## Spotifast 0.15 to 0.17.2 (Spindle 0.17.201, 2026-11-25)

Merged one release at a time on sync-spotifast-0.17. Soloist (Spotify's
own player, Premium plus a personal Soloist key) joins Spindle's Connect
panel as This computer. Plays from the built-in librespot player do not
show in Nick's Recently played (checked 2026-11-24); Soloist is
Spotify's own code and is expected to report them, which he needs for On
Repeat and Wrapped. Confirm with Recently played after setup. Spindle
keeps its player bar plus (no Liked Songs checklist), its top bar (no
mini player or MilkDrop buttons) and hides the mini player and MilkDrop
settings. Spotifast moved crmne/egui to 96c9740; its eframe crate is
unchanged from 6ce633b, so vendor/eframe carried over. The rename now
also covers the two shipped .wmz skins (files and their text members)
and assets/skins *.wms.

## Spotifast 0.14.2 (Spindle 0.14.201, 2026-10-27)

ncspot's Web API app, which Spotifast used as the shared app, takes no new
sign-ins. New listeners sign in with a personal app of their own, guided on
the sign-in screen; the shared app keeps working only for grants from
before (Nick's). Nick's friends testing Spindle each make their own free
app. Spindle's two gateway changes are carried into Spotifast's new
`client_for`: the wait for the personal app's verdict and the playlist
search on the personal app while the shared one waits.

## Dropped clicks on Windows (0.14.125, 2026-10-21)

On the PC, 0.14.124 drew one frame and then ignored clicks, typing and its
own window buttons, while the logic kept running (session.json kept being
saved). Play showed its tooltip and never played. Cause: crmne/egui's
eframe asks for a redraw and, if `RedrawRequested` has not come within
250 ms (`MISSED_REDRAW_TIMEOUT`, written for Wayland), runs
`App::logic` alone. That pass takes the queued input and drops it, and
nothing is painted. Windows delivers `RedrawRequested` through WM_PAINT,
which comes only when the thread's queue is empty, so a late one is
common there. vendor/eframe is the same revision packaged with `cargo
package` (a standalone manifest), patched in src/native/run.rs so that on
Windows an overdue redraw runs `run_ui_and_paint` instead; it logs one
"RedrawRequested was overdue" warning per run. When Spotifast moves the
crmne/egui revision, repackage eframe from it and carry the change over.

Caveat found after shipping it: the same session showed `taskkill` from the
setup program failing to stop Spindle, which points to Spindle running
elevated that time. Windows blocks input from a normal process (computer
use) to an elevated window, which alone explains tooltips on hover with no
clicks. The eframe change is kept as a guard; confirm the dropped input
with Spindle not elevated before building more on it.

Setup program (0.14.126): `close_running_app` waits up to 10 s for
spindle.exe to leave the task list (it slept a fixed 600 ms), and
`write_replacing` retries for 5 s, then moves a locked file aside to
`<name>.old` (Windows allows that for a running exe). The next install and
the uninstaller delete the `.old` files.

## Live test of 0.14.126 (Windows PC, 2026-10-21)

- Run normally (not elevated), every click and key landed at once, and the
  log had no "RedrawRequested was overdue" line: the dropped input of the
  0.14.124 session came from that copy running elevated.
- Taskbar shows the small headphones drawing. Signed in at 196 ms,
  playback session ready at 708 ms; Made for you and Recommendations took
  60 s behind shared app throttling.
- Connect panel, the GoXLR output list (five channels, Music ticked),
  Start a Jam, the Jam box with QR code, the green strip, End Jam, synced
  lyrics, queue, Listening activity, the round Home button and search all
  work. The Jam description was one truncated line; it wraps since 0.14.127.
- The search text stays in the field after leaving Search. That is
  Spotifast's own behaviour (Back returns to the results), left as is.

## Facts from the live test (Windows PC, 2026-10-20)

- Spindle 0.2.0 playing, window visible, no game: spindle.exe 0.1 percent
  CPU, 150 MB, RTX 4090, GoXLR Music channel through WASAPI.
- Settings live in %APPDATA%\paolino\spindle\config\settings.json, the
  log in %LOCALAPPDATA%\paolino\spindle\data\spindle.log.
- Task Manager runs elevated, so computer use cannot click in it; read the
  Processes list and ask Nick for the GPU column.

## The old from-scratch app

The 0.1.x from-scratch Spindle lived in an earlier workspace that is gone.
Nothing from it is used here.

## One design system (1.19.2, 2026-12-28)

Nick asked for an audit of margins, padding and borders, with The Design of
Everyday Things and Don't Make Me Think as the guide. notes/design.md is the
result to follow; this is what the audit found and changed. src/ui had 105
gaps, paddings and corners off any scale, and 8 are left, all on purpose
(`python3 scripts/design-check.py`).

- egui's `item_spacing.y` went from 6 to 8. It is added after every widget, so
  at 6 the usual gaps of 4, 8, 12 and 16 showed as 10, 14, 18 and 22. Gaps of 6,
  10, 14, 18 and 22 in the code went down by 2, so those look as they did.
- Content started at 22 points in the sidebar and player bar, 24 in the page
  and 16 in the strips. All of it starts at 24 now (`theme::KEYLINE`), and the
  sidebar's heading and the side panels' titles sit on the top bar's middle.
- Card grids (Albums, Artists, Podcasts, search, an artist's page) started 12
  points in from the title. `over_the_margin` lines covers up with it, and often
  fits one more in a row.
- Cards (`card_frame`), hairlines (`rule`) and settings fields were fixed greys
  on every colored theme. They mix from the theme's own colors now; the plain
  dark and light themes keep theirs. Light mode's cards lost their heavy edge.
- Fields to type in are one shape (`input_frame`): square cornered with an edge.
  Settings had pills like its buttons, dialogs had no edge at all.
- Every "pick one of a few" in Settings is the segmented control: tray icon,
  start with the computer, audio buffer, cache size, visualizer and proxy were
  loose pills. The background picture's choice stays loose: it opens a picker.
- Equalizer: each label sat left of its slider, so 170 could belong to either
  neighbor. Labels are centred, and sliders and curve span the card.
- Queue and search rows: 12 points from cover to text, was 6.
- Keyboard shortcuts: a long line ran to the dialog's edge; it wraps now.
- Reconnect notice and Change cover: the button shares the middle of what it is
  for. The update window's Release notes is an outlined button, not grey text.
- Sign in: field and button are one width, and the button is readable while it
  waits for a Client ID.
- Connect: every divider sits midway, and Refresh is as large as Close.

Seen on screen in the demo on Linux: 25 screens, light, four colored themes and
the narrowest window. Not seen on Nick's Mac or PC before the release.

Text sizes and icons were left for Nick to decide, with previews; he took all
four the same night (1.19.3).

## Seven text sizes, two icon sizes (1.19.3, 2026-12-28)

What Nick picked from the audit's previews. notes/design.md has the tables.

- 21 text sizes became 7 and nine icon sizes 2, rounded in one place each
  (`theme::text_size`, `theme::icon_size`) so Spotifast's lines stay as they
  are and what it adds later lands on the scale. The full screen lyrics and a
  coming album's title use `bold_exact`: one grows as it is sung, the other is
  measured to fit.
- Pane titles are 16 (Connect was 18, Library and Queue 15), section titles 20
  (New releases and Your top songs were 17, Settings 18), page titles 28 (Home
  and New releases were 30).
- A Jam is headphones in Connect, the strip, a friend's menu and Create. The
  people icon is left to people. Soloist's setup screens had the headphones and
  took the laptop, as Connect draws it.
- Lyrics use the vocal microphone everywhere; the plain one is podcasts'.
- Queue: in a narrow window "Recently played" ran under the moon and save
  buttons, before this release too. It says Recent there, Spotifast's own word,
  and the buttons sit closer.

Seen on screen in the demo on Linux, down to the narrowest window. Not seen on
Nick's Mac or PC before the release.
