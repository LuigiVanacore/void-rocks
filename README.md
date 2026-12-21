# Void Rocks

The code of the Udemy course **Rust Game Development with Bevy: Build a 2D Space Shooter**.

Void Rocks is a complete 2D arcade space shooter, written in Rust with [Bevy](https://bevyengine.org) 0.20.1.
The course builds it one lesson at a time, and this repository has the code of every lesson.

## One folder per lesson

Every lesson that writes code has its own folder: `lesson-07`, `lesson-09`, `lesson-12`, and so on,
up to `lesson-75`, the finished game. Each folder is a complete Cargo project with the code at the
**end** of that lesson: everything from the lessons before it, plus what that lesson adds.

- Lessons without code, like the theory lessons, have no folder: they keep the code of the folder
  before them.
- `lesson-45`, `lesson-50`, `lesson-70`, `lesson-71`, `lesson-74` and `lesson-75` have the same
  code as the folder before them: those lessons explain, review or build the game without changing it.

To compare two lessons, compare their folders, for example `lesson-23/src` and `lesson-24/src`.

## Requirements

- **Rust 1.97.1 or newer** (`rustup update` to update).
- **Bevy's system dependencies**: none on Windows and macOS. On Linux, see Bevy's
  [Linux dependencies](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md).

## Run a lesson

```bash
cd lesson-75
cargo run --features dev
```

The `dev` feature links Bevy dynamically, so rebuilds take seconds. The first build compiles all
of Bevy, which takes a few minutes. Use the same command every time: a different set of features
makes Cargo compile a large part of Bevy again.

Every folder has its own `target` folder, so each one would compile Bevy again. To compile Bevy
only once for all the lessons, share one target folder:

```bash
# macOS and Linux
export CARGO_TARGET_DIR="$HOME/void-rocks-target"
# Windows PowerShell
$env:CARGO_TARGET_DIR = "$HOME\void-rocks-target"
```

For an optimized build, as in the last section of the course:

```bash
cargo build --release
```

The executable needs the `assets` folder next to it.

## Controls

| Key | Action |
|---|---|
| Left / Right, or A / D | Rotate the ship |
| Up, or W | Thrust |
| Space (hold) | Fire |
| Enter | Start, or continue |
| P | Pause and resume |
| Esc | Back to the menu |
| F1 | Show the colliders |

## Examples

Four small programs in `examples/` go with some lessons. Each one is in the folder of its lesson
and in every folder after it:

| Example | Lesson | Command |
|---|---|---|
| `tiny_world` | 14 | `cargo run --features dev --example tiny_world` |
| `observers` | 44 | `cargo run --features dev --example observers` |
| `param_set` | 55 | `cargo run --features dev --example param_set` |
| `atlas` | 61 | `cargo run --features dev --example atlas` |

## Layout of a lesson folder

The finished game, in `lesson-75`:

```
src/
  main.rs        the App: plugins and window
  schedule.rs    the phases of every frame (system sets)
  state.rs       game states: menu, playing, game over, pause
  ship.rs        the ship: input, thrust, flame, firing, shield
  bullet.rs      lasers
  asteroid.rs    asteroids: sizes, rock families, waves, splitting (with tests)
  collision.rs   collision checks and their messages
  movement.rs    velocity and screen wrap
  lifetime.rs    entities that expire
  score.rs       score, high score and lives (with tests)
  ui.rs          menu, HUD, game over and pause screens
  assets.rs      every asset handle, loaded once
  sfx.rs         sound effects
  effects.rs     particles, debris, impact flashes, background stars
  camera.rs      the camera and the screen shake
assets/          sprites, fonts and sounds
examples/        the small programs above
```

Earlier folders have fewer files: each lesson adds the ones it needs.

## License

The code is dual-licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option. This is the same license as Bevy. It applies to the code in every folder of this
repository.

The art, fonts and sounds in the `assets/` folders are **not** covered by this license: they are
from Kenney's *Space Shooter Redux* pack, released under CC0. See `CREDITS.md` in each folder.
