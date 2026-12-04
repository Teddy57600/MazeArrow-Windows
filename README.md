<div align="center">

<img src="docs/icon.png" alt="MazeArrow icon" width="128" height="128">

# MazeArrow

**A calm arrow-escape puzzle for Windows: tap the arrows out of the maze, in the right order.**

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4)
![.NET](https://img.shields.io/badge/.NET%2010-WPF-512BD4)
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
- [Two implementations](#two-implementations)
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

Ready-to-run executables are on the [Releases page](https://github.com/Teddy57600/MazeArrow-Windows/releases/latest).
Download either one and run it: there is nothing to install.

| File | Version | Size |
|---|---|---|
| `MazeArrow.exe` | .NET (WPF) | about 59 MB |
| `MazeArrowRust.exe` | Rust (egui) | about 9 MB |

The executables are not code-signed, so Windows SmartScreen may show a warning on first launch.

## Features

- **Endless levels**, always solvable, and always the same for a given level number.
- **Guided tutorial** on first launch: three short steps on a small practice board. It can be
  skipped, and replayed later from the options.
- **Level selection screen**: every level reached can be replayed, with its best star rating and
  best time.
- **Undo for the last mistake**, once per level: the life and the star are given back.
- **Silhouette levels**: every third level is a shape (heart, star, cat, house, fir tree, fish,
  moon, mushroom, ring and more) instead of a rectangle.
- **Five difficulty settings**: progressive (the default), easy, medium, hard and expert, each with
  its own progress.
- **Two error modes**: three lives per level, or a zen mode with no lives.
- **Unlimited, useful hints**: the hint points at the arrow that frees the most other arrows, and
  brings it back into view when the board is zoomed or panned away. A preview of any arrow's path
  is also shown while the right mouse button is held.
- **Level progress bar** under the top bar: it fills up as the arrows leave the board.
- **Light and dark themes**, with coloured or single-colour arrows.
- **Zoom and pan** for large boards.
- **Stars and time** at the end of each level, based on the number of mistakes.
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
| Zoom | Mouse wheel |
| Pan | Drag with the left mouse button |
| Reset the view | `0` or `Home` |
| Hint (the arrow that frees the most others) | `H` |
| Undo the last mistake (once per level) | `Ctrl+Z` |
| Restart the level | `R` |
| Choose a level | `N`, or click the level name |
| Options | `O` |
| Full screen | `F11` (`Esc` to leave) |
| Next level (after a win) | `Enter` or `Space` |

Clicking a blocked arrow makes it bump into the obstacle, which flashes red. In the three-lives
mode this costs one life; in zen mode it only counts as a mistake for the star rating.

## Two implementations

The repository contains the same game written twice. Both produce a single self-contained
executable.

| | .NET version | Rust version |
|---|---|---|
| Folder | [`MazeArrow/`](MazeArrow) | [`MazeArrowRust/`](MazeArrowRust) |
| UI toolkit | WPF on .NET 10 | egui 0.38 (eframe, wgpu renderer) |
| Executable | `MazeArrow.exe`, about 59 MB | `MazeArrowRust.exe`, about 9 MB |
| Text font | Segoe UI Variable | Segoe UI |

Both versions generate exactly the same levels: the Rust version reimplements the seeded
`System.Random` generator of .NET, and a self-test compares a fingerprint of 750 levels between
the two. Because the levels match, both versions share the same save file.

## Building

Requirements:

- Windows 10 or 11, 64-bit.
- For the .NET version: the .NET 10 SDK or later.
- For the Rust version: a recent stable Rust toolchain for `x86_64-pc-windows-msvc`, with the
  Visual Studio C++ build tools and the Windows SDK.

The scripts write the executables to a `dist` folder at the root of the repository. Each script
replaces only its own executable.

```powershell
.\scripts\publish.ps1        # dist\MazeArrow.exe      (.NET)
.\scripts\publish-rust.ps1   # dist\MazeArrowRust.exe  (Rust)
```

The icon is generated by `scripts\make-icon.ps1`. The generated files are committed, so the script
only needs to run again if the icon design changes.

## Testing

Both executables accept two hidden command-line switches.

| Switch | What it does |
|---|---|
| `--selftest <report file>` | Generates 150 levels per difficulty, checks that every one can be cleared, and writes a fingerprint of the levels. |
| `--autotest <folder>` | Runs a scripted tour of the real interface (tutorial, blocked arrow, undo, hint, options, dark theme, win, level selection, out of lives), saves screenshots and writes a log. It does not read or change the saved settings. |

The fingerprints written by the two versions must be identical, and so must the two tour logs.

`scripts\test-fenetre.ps1` checks on the real executable that the window comes back at the same
place and size, and that `F11` toggles full screen. It backs up the save file and restores it.

If the level generator changes,
change it in both versions and increment the generator version so that old saved games are
discarded.

## How levels are generated

A level is a set of arrows, each one a path of adjacent cells with a head at one end. An arrow can
leave only when every cell between its head and the edge of the board is empty.

The generator fills the board with random walks and gives each one a direction. It keeps a
dependency graph in which an arrow depends on every arrow that lies on its exit path. A new arrow
is accepted only if this graph stays free of cycles, so there is always at least one arrow that
can leave, and the level can always be cleared.

The seed is derived from the difficulty and the level number, which makes each level reproducible.

## Project layout

```
MazeArrow/          .NET version (WPF)
  Game/             level model, generator, level factory, self-test
  BoardView.cs      board rendering, animations, mouse input
  MainWindow.xaml   top bar, cards, options
MazeArrowRust/      Rust version (egui)
  src/game.rs       level model, generator, level factory, self-test
  src/board.rs      board rendering, animations, mouse input
  src/app.rs        top bar, cards, options, scripted tour
scripts/            publish, icon and screenshot scripts
docs/               images used in this README
```

## Save data

Settings, progress, best results and the window placement are stored in
`%AppData%\MazeArrow\settings.json`. Both versions read and write this file. If both are open at
the same time, the one closed last overwrites the progress of the other.

Use the same release of both executables: an older executable does not know the fields added by a
newer one and drops them when it saves.

## License

MazeArrow is released under the [MIT License](LICENSE).
