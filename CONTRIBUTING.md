# Contributing to wombodoro

## Setup

```sh
git clone https://github.com/cnqso/wombodoro
cd wombodoro
cargo build
```

Run locally with:

```sh
cargo run
```

## Linux (Debian / Ubuntu / Mint)

`alsa-sys` requires ALSA development headers:

```sh
sudo apt install libasound2-dev
```

## Project structure

| File | Purpose |
|------|---------|
| `src/main.rs` | Event loop, input handling, app state |
| `src/audio.rs` | All sound output: ambience, chimes, menu sounds |
| `tools/lanternfall/` | Synth and renderer for `sounds/effects` |
| `src/ui.rs` | All ratatui rendering and popup functions |
| `src/config.rs` | `AppConfig` struct, TOML load, validation, migration |
| `src/history.rs` | Session logging to JSON, history display, daily totals |
| `src/timer.rs` | Timer state machine and config |
| `src/animation/mod.rs` | Pixel buffer, render modes (half/quarter/braille), theme list, `Animation` struct |
| `src/animation/waves.rs` | Waves scene |
| `src/animation/rain.rs` | Rain scene |
| `src/animation/leaves.rs` | Autumn leaves scene |
| `src/animation/stars.rs` | Starfield scene |
| `src/animation/fire.rs` | Fireplace scene |
| `src/animation/aurora.rs` | Aurora borealis scene |
| `src/animation/blossom.rs` | Cherry blossom scene |
| `src/animation/sunset.rs` | Sunset scene |
| `src/animation/kit.rs` | Canvas, sprites and light for the session-aware scenes below |
| `src/animation/burrow.rs` | Wombat burrow scene |
| `src/animation/train.rs` | Night train scene |
| `src/animation/deep.rs` | Deep sea scene |
| `src/animation/lanterns.rs` | Lantern festival scene |
| `tools/ambience/` | Synthesises the ambience for those four scenes |

### Adding a new animation theme

1. Create `src/animation/<name>.rs` with a `pub(super) fn fill_<name>(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue)` function; `cue` has the tick, phase progress and time of day
2. Declare it in `src/animation/mod.rs` with `mod <name>;`
3. Add an entry to the `THEMES` array in `mod.rs`: `Theme { fill: <name>::fill_<name>, color: Color::Rgb(...) }`
4. Add a looping track to `TRACKS` in `src/audio.rs` (it won't compile without one)
5. Preview it: `SCENES=<index> AT=0.1,0.9 OUT=/tmp cargo test dump -- --ignored` writes PPM images

## Checklist before submitting a PR

- [ ] **Help screen updated** — if you added, removed, or rebound a key, update `draw_help` (and `draw_endless_help` if applicable) in `src/ui.rs`
- [ ] **Docs updated** — update `CHANGELOG.md` with a summary of the change; update `README.md` and `ROADMAP.md` if the feature or its scope changed
- [ ] **SUMMARY.md updated** — if bumping the version, update `SUMMARY.md` with concise bullets (≤5 words each) for the what's new popup
- [ ] **Version bumped** — increment the version in `Cargo.toml` following semver (patch for fixes, minor for new features, major for breaking changes)
- [ ] **PR focused** — one feature or fix per PR
- [ ] `cargo clippy` passes
- [ ] Tested in a true-colour terminal (Ghostty, Kitty, WezTerm)

## Planned features

See [ROADMAP.md](ROADMAP.md) for upcoming features open for contribution.

## Reporting issues

Open an issue on [GitHub](https://github.com/cnqso/wombodoro/issues).
