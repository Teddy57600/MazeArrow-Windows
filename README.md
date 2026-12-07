<div align="center">

<img src="docs/icon.png" alt="MazeArrow icon" width="128" height="128">

# MazeArrow

<img src="docs/banner.png" alt="Every arrow wants out. Only one order sets them all free." width="820">

A calm puzzle for Windows with endless levels: click an arrow and it slides off the board,
unless another one is in its way. Easy to learn in a minute, hard to put down.
One 9 MB file, no install, no ads.

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4)
![Rust](https://img.shields.io/badge/Rust-egui%200.38-B7410E)
![License](https://img.shields.io/badge/license-MIT-green)
![No ads](https://img.shields.io/badge/ads-none-brightgreen)

<img src="docs/screenshot-heart-dark.png" alt="A heart-shaped level in the dark theme" width="820">

</div>

## Table of contents

- [About](#about)
- [Download](#download)
- [Features](#features)
- [Screenshots](#screenshots)
- [How to play](#how-to-play)
- [Implementation](#implementation)
- [Building](#building)
- [Testing](#testing)
- [How levels are generated](#how-levels-are-generated)
- [Project layout](#project-layout)
- [Save data](#save-data)
- [License](#license)

## About

MazeArrow is an original desktop game in the arrow-escape puzzle genre. The board is filled with
winding arrows. Click an arrow whose path to the edge is clear and it slides off the board, which
frees the way for others. Clear the whole board to finish the level.

The game has no ads, no leagues, no timers that punish you and no network access. Levels are
generated on the fly and are endless.

The user interface is in French.

## Download

The ready-to-run executable is on the [Releases page](https://github.com/Teddy57600/MazeArrow-Windows/releases/latest).
Download `MazeArrow.exe` (about 9 MB) and run it: there is nothing to install.

In releases up to 1.2.0 the files are named differently: `MazeArrowRust.exe` is this game, and
`MazeArrow.exe` (about 59 MB) is an earlier .NET version that is no longer maintained.

The executable is not code-signed, so Windows SmartScreen may show a warning on first launch.

## Features

- **Endless levels**, always solvable, and always the same for a given level number.
- **Guided tutorial** on first launch: three short steps on a small practice board. It can be
  skipped, and replayed later from the options.
- **Daily challenge**: one board a day, the same for every player, with a streak of consecutive
  days. The game in progress is set aside and resumed afterwards.
- **Statistics**: levels cleared and stars per difficulty, daily challenges and streaks, arrows
  sent out, mistakes, best combo, hints and time played.
- **Level selection screen**: every level reached can be replayed, with its best star rating and
  best time.
- **Undo for the last mistake**, once per level: the life and the star are given back.
- **Silhouette levels**: one level in two is a shape instead of a rectangle, out of nineteen:
  heart, star, cat, house, fir tree, fish, moon, mushroom, butterfly, crown, clover, lightning bolt
  and more. (At the slow pace and in the four fixed difficulties, it is one level in three, out of
  the first thirteen shapes.)
- **Five difficulty settings**: progressive (the default), easy, medium, hard and expert, each with
  its own progress.
- **Three paces for the progressive difficulty**: slow, normal (the default) or fast. At the normal
  pace the levels reach medium at level 7, hard at level 20 and expert at level 38; the fast pace
  gets to expert at level 20, the slow one at level 65. The level reached is shared, and each pace
  keeps its own best results.
- **Two error modes**: three lives per level, or a zen mode with no lives.
- **Unlimited, useful hints**: the hint points at the arrow that frees the most other arrows, and
  brings it back into view when the board is zoomed or panned away. A preview of any arrow's path
  is also shown while the right mouse button is held.
- **Pause**: the `P` key or the button at the bottom right stops the clock and hides the board
  behind a veil, with a pause symbol that pops up in the middle of the window.
- **Level progress bar** under the top bar: it fills up as the arrows leave the board.
- **French and English interface**: the game follows the display language of Windows (French on
  a French Windows, English otherwise), and the language can be set in the options.
- **Five sound sets**: marimba (the default), water drop, chime, harp, or the original "classic"
  pops. The note rises when arrows leave in quick succession. All sounds are synthesized by the
  game; no audio file is shipped.
- **Five colour themes**: light, dark, pastel, neon and sepia, with coloured or single-colour arrows.
- **Zoom in, zoom out and pan**: the mouse wheel enlarges a large board or shrinks the display.
  A reduced size is kept for the next levels and the next launch; how far the display can shrink
  is set in the options.
- **Stars and time** at the end of each level, based on the number of mistakes.
- **Board animations**: the arrows draw themselves when a level opens, leave a fading trail on
  their way out, and pulse when a move has just freed them; a blocked arrow makes its obstacle
  jolt; quick moves in a row show a combo counter. They can be reduced in the options.
- **Adjustable visual aid**: the short halo on the arrows a move has just freed can be turned
  off, or replaced by a soft, continuous glow on every arrow that is free to leave.
- **Victory animation**: a wave runs across the board, its outline lights up and the empty board
  makes a full turn, with a burst of confetti and stars that light up one by one.
- **Automatic save**: a level in progress is restored on the next launch.
- **Window memory**: size, position, maximized state and full screen are restored on the next launch.
- **Single instance**: launching the game twice brings the existing window to the front.

## Screenshots

| Light theme, expert level | Options, dark theme |
|---|---|
| <img src="docs/screenshot-expert-light.png" alt="Expert disc level in the light theme" width="400"> | <img src="docs/screenshot-options-dark.png" alt="Options panel in the dark theme" width="400"> |

| Tutorial | Level selection |
|---|---|
| <img src="docs/screenshot-tutorial.png" alt="First step of the tutorial" width="400"> | <img src="docs/screenshot-levels-dark.png" alt="Level selection screen in the dark theme" width="400"> |

<div align="center">
<img src="docs/screenshot-window.png" alt="The game window on Windows 11" width="600">
</div>

## How to play

| Action | Control |
|---|---|
| Send an arrow out | Left click on the arrow |
| Preview an arrow's path | Hold the right mouse button on the arrow |
| Zoom in or out | Mouse wheel |
| Pan | Drag with the left mouse button |
| Back to the normal size | `0` or `Home` |
| Hint (the arrow that frees the most others) | `H` |
| Undo the last mistake (once per level) | `Ctrl+Z` |
| Restart the level | `R` |
| Choose a level | `N`, or click the level name |
| Options | `O` |
| Pause | `P` |
| Daily challenge | `D` |
| Statistics | `S` |
| Full screen | `F11` (`Esc` to leave) |
| Next level (after a win) | `Enter` or `Space` |

Clicking a blocked arrow makes it bump into the obstacle, which flashes red. In the three-lives
mode this costs one life; in zen mode it only counts as a mistake for the star rating.

## Implementation

The game is written in Rust with egui 0.38 (eframe, wgpu renderer), in the
[`MazeArrowRust/`](MazeArrowRust) folder. It builds into a single self-contained executable.

The game was first written twice, in .NET (WPF) and in Rust. The .NET version is no longer
maintained and has been removed from the repository; its last source is at the
[`v1.2.0`](https://github.com/Teddy57600/MazeArrow-Windows/tree/v1.2.0) tag. The Rust version
still reimplements the seeded `System.Random` generator of .NET, so that every level, and every
saved game, stays exactly the same.

## Building

Requirements:

- Windows 10 or 11, 64-bit.
- A recent stable Rust toolchain for `x86_64-pc-windows-msvc`, with the Visual Studio C++ build
  tools and the Windows SDK.

The script writes the executable to a `dist` folder at the root of the repository.

```powershell
.\scripts\publish-rust.ps1   # dist\MazeArrow.exe
```

The icon is generated by `scripts\make-icon.ps1`. The generated files are committed, so the script
only needs to run again if the icon design changes.

The screenshots of this README are regenerated by `scripts\captures-readme.ps1`. The banner at the top
is drawn by `scripts\make-banner.ps1`.

## Testing

The executable accepts two hidden command-line switches.

| Switch | What it does |
|---|---|
| `--selftest <report file>` | Generates 150 levels per difficulty and per pace of the progressive difficulty, checks that every one can be cleared, and writes a fingerprint of the levels and of the hints. |
| `--autotest <folder>` | Runs a scripted tour of the real interface (tutorial, blocked arrow, undo, hint, options, dark theme, win, level selection, out of lives), saves screenshots and writes a log. It does not read or change the saved settings. |

`scripts\test-fenetre.ps1` checks on the real executable that the window comes back at the same
place and size, and that `F11` toggles full screen. It backs up the save file and restores it.

`scripts\controles.ps1` runs all three and compares the fingerprints and the tour log with the
reference files in `scripts\reference`.

If the level generator changes, increment the generator version so that old saved games are
discarded, and update the reference with `scripts\controles.ps1 -MajReference`.

## How levels are generated

A level is a set of arrows, each one a path of adjacent cells with a head at one end. An arrow can
leave only when every cell between its head and the edge of the board is empty.

The generator fills the board with random walks and gives each one a direction. It keeps a
dependency graph in which an arrow depends on every arrow that lies on its exit path. A new arrow
is accepted only if this graph stays free of cycles, so there is always at least one arrow that
can leave, and the level can always be cleared.

The seed is derived from the difficulty and the level number, which makes each level reproducible.

In the progressive difficulty, the board size, the arrow length and the difficulty label follow the
level number, along a curve chosen by the pace set in the options. The normal and fast paces rise
quickly at first and then more gently. A silhouette level gets as many cells as the rectangle of
the same rank, so that hollow shapes such as the star are not easier than their neighbours. The
slow pace is the original progression, left unchanged: its levels and best results are the ones
of version 1.4.0 and earlier.

## Project layout

```
MazeArrowRust/      the game (Rust, egui)
  src/game.rs       level model, generator, level factory, self-test
  src/board.rs      board rendering, animations, mouse input
  src/app.rs        top bar, cards, options, scripted tour
  src/settings.rs   settings and progress
  assets/           executable and window icons
scripts/            publish, icon, banner, screenshot and test scripts
  reference/        expected fingerprints and tour log
docs/               images used in this README
```

## Save data

Settings, progress, best results and the window placement are stored in
`%AppData%\MazeArrow\settings.json`.

The earlier .NET executable (the 59 MB `MazeArrow.exe` of releases up to 1.2.0) reads and writes
the same file. Avoid mixing it with a newer release: it does not know the fields added since and
drops them when it saves.

## License

MazeArrow is released under the [MIT License](LICENSE).
