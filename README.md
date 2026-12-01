# Tessera

A block-placement puzzle game set in a mosaic studio, in Rust with [macroquad](https://macroquad.rs).
It runs on the Linux desktop, played with the mouse, and on Android phones, played with a finger.

## Features

- An 8×8 setting bed and a tray of three pieces from a fixed set of 37 shapes, with no rotation.
  Drag a piece onto the bed: it snaps to the nearest spot it fits, or goes back to the tray.
- Full rows **and** columns set and lift off, several at once.
- When all three pieces are laid, three more are dealt. The game ends when nothing left
  in the tray fits anywhere.
- **Every deal can be played out.** Pieces are drawn by weight from a seeded generator. A
  deal is only offered if all three pieces can be placed in some order, counting the lines
  that clear in between. Every deal is reproducible from the game's seed. The method, and
  why it always finds a deal, is in [docs/DEALING.md](docs/DEALING.md).
- **Scoring:**
  - 10 points per tile laid.
  - A line bonus of 100 × n(n+1)/2 for n lines at once: 100, 300, 600, 1,000…
  - A cross bonus of 200 for each place a cleared row meets a cleared column.
  - A clean-bed bonus of 3,000 when a clear leaves the bed empty.
  - **Gilded tiles:** about one piece in eight comes with a gold tile. A clear that lifts it
    is worth its bonus twice over (three times for two gold tiles, and so on). Which pieces
    are gilded is drawn separately from the pieces themselves, so a seed deals the same
    pieces either way.
  - A combo: for a streak of n clearing placements the bonuses are multiplied by n(n+1)/2,
    so ×1, ×3, ×6, ×10, ×15… with no cap, and a long streak is a jackpot. The streak
    survives two placements in a row that clear nothing and ends on the third; dots beside
    the combo show how many misses it has left. The combo popups grow and warm from chalk
    to ochre to terracotta as the streak climbs.
- **The look:** a mosaic studio, all drawn in code with no image files (design notes in
  [docs/DESIGN.md](docs/DESIGN.md)).
  - The board is a bed of dark grout framed by small tiles.
  - The pieces are glazed tesserae with a hand-cut wobble.
  - Empty sockets carry chalk guide ticks.
  - While you carry a piece, its landing spot is outlined in chalk, and the lines it would
    complete are glazed in its colour.
  - **Themes:** as the score climbs, the studio moves through eight looks: Studio, Garden
    (5,000), Terrazzo (10,000), Azulejo (15,000), Seaglass (25,000), Byzantine (35,000),
    Night Kiln (75,000) and Aurora (150,000). Each washes in over a second, with its name
    over the bed and a chime of its own. A theme reached in a finished game is unlocked, and
    games can start in any unlocked one; they still move on as the score passes later
    milestones.
- **Motion:**
  - Cleared lines flash and lift off tile by tile.
  - Laid tiles press into the bed.
  - A piece that doesn't fit glides back to its slot.
  - The score counts up.
- **Studio sound,** all synthesized in code at startup (no audio files):
  - **Effects:**
    - ceramic clinks when you pick a piece up;
    - a soft press into the mortar when you lay it;
    - a wooden tock when it won't go;
    - pentatonic kiln chimes that grow with the lines set;
    - marimba pings that climb with a combo;
    - clay-pot notes when the panel is full;
    - a quick glitter of high bells when a gilded tile lifts;
    - a slow run of bells over a swelling chord when the studio moves into a new theme.
  - **Music:** an original 30-second loop in four layers: a plucked nylon guitar with
    bass, a marimba, clay-pot percussion and an ocarina tune.
    - The marimba fills out as the score grows.
    - The percussion lifts during a combo.
    - The ocarina comes in past 8,000 points.
    - The music ducks while paused and fades at the end.
- **Screens:**
  - a title screen that lays the name in tiles, with Play, Gallery, Themes, Stats and
    Watch best;
  - **Gallery:** the six best finished panels, each kept as its last board and hung as a
    small framed mosaic in the theme it ended in, with its score and date;
  - **Themes:** every theme as a swatch, the locked ones with the score that opens them;
    tap an unlocked one to start games there;
  - **Stats:** totals and records across every finished panel: best and average score,
    lines, pieces, longest combo, biggest clear, gilded tiles, clean beds, themes unlocked
    and time played;
  - **Watch best:** the best game played back move by move from its seed, with its sounds,
    ending on its results card. Moves come every 0.45 s, quicker for long games so a replay
    takes about 40 seconds, but never faster than 0.25 s;
  - a pause screen with Sound, Music and Motion toggles, and Vibrate on Android;
  - a results card with score, best, lines, pieces, biggest clear, longest combo and time.
- **Reduced motion** makes every change instant. It's on the pause screen (or F), and
  `TESSERA_REDUCED_MOTION=1` (or `0`) overrides it for one run. On Android it starts on
  when the system's "Remove animations" is on.
- **Vibration on Android:** a tick when a piece is laid, a firm click when lines clear, and
  a double click for a clean bed, a combo of 5 or more, or the end of the panel. Vibrate on
  the pause screen turns it off.
- The best score, settings, stats, gallery and best game are saved.
- A resizable window. A tall window, or a phone held upright, gets the tall layout, with
  the tray under the board.

## Build and run

```bash
cargo run --release
```

This needs a Rust toolchain, OpenGL, X11 (it falls back to Wayland) and ALSA for sound.
`cargo test` runs the unit tests, and `cargo clippy --all-targets` should be clean.

To put Tessera in your Linux program list, run `./linux/install.sh`. It builds the game
into `~/.local/bin/tessera` and adds its icon and a menu entry for your user, with no root
needed. Run it again after pulling to update, or with `--uninstall` to remove it. Your
best score and settings stay either way.

## Android

Tessera builds into an APK with [cargo-quad-apk](https://github.com/not-fl3/cargo-quad-apk).
The settings are in `[package.metadata.android]` in `Cargo.toml`:

- the package is `rust.tessera`;
- it targets Android SDK 31;
- it runs fullscreen in portrait;
- it builds for 32- and 64-bit ARM.

Build it in Docker, which has the SDK and NDK:

```bash
./android/build-apk.sh
```

The script builds `android/Dockerfile` first. That file is the `notfl3/cargo-apk` image with
current Rust and cargo-quad-apk from its GitHub master. The image's own Rust 1.79 and
cargo-quad-apk 0.1.4 can't build the game. The first run downloads the image (several GB)
and compiles everything; later runs are quick.

The script also:

- **keeps the debug signing key in `~/.config/tessera-android`**, so each build installs
  over the last one. Set `TESSERA_ANDROID_KEYS` to move it. Under `sudo`, `~` still means
  your home, not root's, so the key stays in the same place either way.
- **gives the build files back to the repo folder's owner.** It reads the owner with
  `ls -n`, which works on Linux, BSD and macOS alike.

The APK lands in `target/android-artifacts/release/apk/`. With USB debugging on, install or
update it and read its log:

```bash
adb install -r target/android-artifacts/release/apk/tessera.apk
adb logcat --pid=$(adb shell pidof -s rust.tessera)
```

### Signing

By default the APK is signed with the debug key the script keeps. That's fine for your own
phone but not for sharing or Google Play. To sign with your own key, make a keystore once
and keep it safe:

```bash
keytool -v -genkey -keystore tessera.keystore -alias tessera -keyalg RSA -validity 10000
```

Then build unsigned and sign it. `zipalign` and `apksigner` come with the Android build
tools, and are also in the image under `/opt/android-sdk-linux/build-tools/`.

```bash
./android/build-apk.sh --nosign
zipalign -f -p 4 target/android-artifacts/release/apk/tessera.apk tessera-aligned.apk
apksigner sign --ks tessera.keystore --ks-key-alias tessera tessera-aligned.apk
apksigner verify tessera-aligned.apk
```

Android only installs an update over an app signed with the same key. Sign every release
with the same keystore, and raise `version_code` in `Cargo.toml` each time. If the key is
lost, players have to uninstall to install a build signed with a new one, which deletes
their best score. The same goes for switching between the debug key and your own.

## Controls

### Mouse and keyboard

Drag a piece from the tray onto the bed with the left mouse button. Let go over a spot
where it fits and it's laid there. Anywhere else, it goes back. The keys work the screens:

| Key | Action |
| --- | --- |
| Enter, Space or a click | Play (title screen), new panel (results) |
| Esc or P | Pause, carry on; from the results, back to the title; back from a menu screen or a replay |
| R | New panel (paused or results) |
| M | Sound on / off |
| N | Music on / off |
| F | Reduced motion on / off |
| Q | Quit |

The on-screen pause button works with the mouse too.

### Touch

Drag a piece from the tray with one finger. While you carry it, it's drawn a little above
your fingertip, so you can see where it's going, and it moves about a third further than your
finger, so a short drag reaches the far side of the board. It lands where it's drawn, not
under your finger. Other fingers are ignored until the first one lifts.

| Gesture | Action |
| --- | --- |
| Drag from the tray | Carry a piece; let go to lay it |
| Tap | The on-screen buttons; stops a replay |
| Pause button (top right) or Back | Pause |

The pause screen has buttons to carry on, start a new panel, and switch Sound, Music,
Motion and Vibrate. The results card has New panel. Back pauses and resumes a game, goes from the
results, a menu screen or a replay to the title screen, and from the title screen sends the app
to the background.
Switching away from the app pauses the game.

## Saves

The best score and settings (sound, music, reduced motion) are stored as `key=value` lines
in `$XDG_DATA_HOME/tessera/save`. The default is `~/.local/share/tessera/save`. On macOS
it's `~/Library/Application Support/tessera`, and on Windows it's `%APPDATA%\tessera`.
On Android it's in the app's private storage, so uninstalling removes it.

Beside it, also as plain text: `progress` (the stats, the furthest theme reached and the
theme games start in), `gallery` (one line per mosaic) and `replay` (the best game's seed
and moves). Only games played to the end count. A replay is played through when it's
loaded and dropped if it no longer comes to its score, as after a change to the rules.

Every write is atomic: the new contents go to `save.tmp`, are flushed to disk and are
renamed over the old file. A crash mid-write leaves the previous save, never half of one.

## Fonts

Text uses Alegreya Sans Regular and Bold by Juan Pablo del Peral (Huerta Tipográfica). It's
built into the game under the SIL Open Font License 1.1, which allows embedding. The
license and notes are in [`assets/fonts/`](assets/fonts/README.md).

## Development

- `TESSERA_SEED=123` fixes the game's seed.
- `TESSERA_SCREENSHOT=shot.png` saves a frame and quits. `shot.png:12` first lays 12 pieces,
  and `shot.png:12:5` takes the frame 5 frames after the last.
- `TESSERA_WINDOW=540x1100` sets the window size, to check the tall layout.
- `TESSERA_PAUSED=1` pauses before the shot.
- `SFX_DUMP_DIR=/some/dir cargo test --release dump_ -- --ignored` writes every sound
  effect and music stem as a `.wav` to listen to.

## Project layout

- `src/core/`: the game's rules, with no graphics dependency. Unit tested with `cargo test`.
  - `shape.rs`: the shapes.
  - `board.rs`: the bitboard.
  - `rng.rs`: the seeded generator.
  - `deal.rs`: solvable dealing.
  - `score.rs`: scoring.
  - `game.rs`: the rules.
- `src/input/`: player input.
  - `mouse.rs` and `touch.rs` are the pointer. `touch.rs` is unit tested.
  - `drag.rs` picks up, lifts and snaps pieces, and is unit tested.
  - `keyboard.rs` has the shortcuts.
  - `mod.rs` brings them together.
- `src/layout.rs`: where everything goes for tall and wide screens (unit tested).
- `src/render.rs`: all drawing.
- `src/fx.rs`: motion: lifting tiles, settling, gliding, popups, the score counter and the
  wash from one theme to the next.
- `src/theme.rs`: the eight themes' palettes and milestones (contrast unit tested).
- `src/progress.rs`: the stats, gallery and best game's replay kept across games (unit
  tested).
- `src/synth.rs`: procedural sound effects and WAV encoding (unit tested).
- `src/music.rs`: procedural music: harmony, melody and the four stems (unit tested).
- `src/audio.rs`: plays effects for game events and mixes the music stems.
- `src/haptics.rs`: which buzz each game event gets (unit tested).
- `src/save.rs`: the best score and settings, written atomically.
- `src/platform.rs`: what differs between desktop and Android: the save folder, touch,
  screen density, reduced motion, Back and vibration. It's the only file that checks for
  Android.
- `src/dev.rs`: the screenshot and seed hooks above.
- `assets/fonts/`: the bundled Alegreya Sans and its license.
- `linux/`: the menu entry (`tessera.desktop`) and `install.sh`.
- `android/`: the launcher icon (`icon.svg`, rendered into `res/`), the build image
  (`Dockerfile`) and `build-apk.sh`.

## License

MIT. See [LICENSE](LICENSE).
