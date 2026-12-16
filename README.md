# wombodoro

A terminal Pomodoro timer with animated backgrounds.

This is [cnqso](https://github.com/cnqso)'s fork of [linuskelsey/tomodoro](https://github.com/linuskelsey/tomodoro), with a new sound set. See the [changelog](CHANGELOG.md) for what differs.

![demo](demo.gif)

![Rust](https://img.shields.io/badge/rust-stable-orange)

## Install

```sh
cargo install --git https://github.com/cnqso/wombodoro --locked
```

To always run the newest code from a checkout, link the launcher onto your PATH instead. It rebuilds when the source has changed, and falls back to the last good build if that fails:

```sh
ln -sfn "$PWD/tools/wombodoro" ~/.local/bin/wombodoro
```

Requires Rust — install via [rustup](https://rustup.rs) if you don't have it.

**Debian / Ubuntu / Mint:** audio requires `libasound2-dev`. If the build fails, install it first:

```sh
sudo apt install libasound2-dev
```

## Usage

On launch, if you have profiles defined in config a picker lets you choose one — or select Custom to set durations manually. Use `Tab` / `Shift+Tab` to move between fields, `↑`/`↓` to change the value, or type a number directly. The four fields are Focus, Short Break, Long Break, and Sessions/LB (sessions before a long break). After confirming, a label prompt appears — press `Enter` again to skip it. Press `Esc` to quit.

| Key | Action |
|-----|--------|
| `Space` | Start / pause |
| `n` | Skip to next phase |
| `r` / `gg` | Reset current phase |
| `p` | Switch profile / edit timers |
| `t` | Set task label |
| `[` / `]` | Ambience volume down / up |
| `m` | Mute / unmute ambience |
| `M` | Mute / unmute sound effects |
| `←, h` / `→, l` | Cycle animation themes |
| `↑, k` / `↓, j` | Cycle render modes (Half → Quarter → Braille) |
| `?` | Toggle help overlay |
| `Esc` | Cancel edit / quit |
| `q` / `Ctrl+C` | Quit |

### CLI flags

```sh
wombodoro --help                 # list flags and subcommands
wombodoro --version              # print version
wombodoro --endless              # endless animation mode (also -E)
wombodoro --pause                # pause or resume the running session (IPC)
wombodoro --skip                 # skip to the next phase (IPC)
wombodoro history                # show session history (last 20 rows)
wombodoro history --full         # show complete session history
wombodoro completions bash       # print bash completion script
wombodoro completions zsh        # print zsh completion script
wombodoro completions fish       # print fish completion script
```

To enable tab completion, pipe the output into your shell's completion setup. Examples:

```sh
# bash
wombodoro completions bash > ~/.bash_completion
echo 'source ~/.bash_completion' >> ~/.bashrc

# zsh
mkdir -p ~/.zfunc
wombodoro completions zsh > ~/.zfunc/_wombodoro
echo 'fpath=(~/.zfunc $fpath)' >> ~/.zshrc

# fish
wombodoro completions fish > ~/.config/fish/completions/wombodoro.fish
```

### Endless mode

`wombodoro -E` runs the animated background full-screen with no timer, no session indicators, no progress bar, and no sounds — pure ambient display.

| Key | Action |
|-----|--------|
| `Space` | Pause / resume animation |
| `[` / `]` | Volume down / up |
| `m` | Mute / unmute ambience |
| `M` | Mute / unmute sound effects |
| `←, h` / `→, l` | Cycle animation themes |
| `↑, k` / `↓, j` | Cycle render modes |
| `?` | Show help overlay |
| `q` / `Esc` / `Ctrl+C` | Quit |

## Config

On first launch, `~/.config/wombodoro/config.toml` is created with all options commented out (respects `$XDG_CONFIG_HOME` if set). The generated file is the authoritative reference — every key is documented inline. Open it to explore and uncomment what you need.

Timer profiles are defined as TOML tables and appear in the startup picker:

```toml
[profiles.deep]
focus = 50
short_break = 10
long_break = 30
long_break_interval = 6

[profiles.quick]
focus = 15
short_break = 3
long_break = 10
```

Any field can be omitted — missing values fall back to the scalar defaults above. `long_break_interval` can be set per profile independently of the global value. Custom audio files can be placed in `~/.config/wombodoro/sounds/effects/` (created automatically on first launch).

## Bar integration

Set `bar_path` in config to a file path — wombodoro writes a JSON status object there when state changes while running, and deletes it on exit:

```toml
bar_path = "/tmp/wombodoro.json"
```

Output format:

```json
{"text":"F 24:13 2/4","tooltip":"task label","class":"focus"}
```

`class` is `focus`, `short-break`, or `long-break`; `["focus","paused"]` when paused.

Use `--pause` and `--skip` flags to control the running session from outside (waybar clicks, keybinds, scripts, etc.).

### Waybar

```json
"custom/wombodoro": {
    "exec": "cat /tmp/wombodoro.json 2>/dev/null",
    "return-type": "json",
    "interval": 1,
    "signal": 5,
    "on-click": "wombodoro --pause",
    "on-click-right": "wombodoro --skip"
}
```

For instant updates on every state change, add `bar_signal = 5` to your wombodoro config — wombodoro sends `SIGRTMIN+5` to waybar after each write and the module refreshes immediately. The `interval: 1` acts as a 1s fallback.

The `signal` value in waybar must match `bar_signal` in wombodoro config. Any number 1–31 works; pick one that doesn't conflict with other waybar modules.

The module is hidden automatically when wombodoro isn't running (file absent → empty output).

CSS classes:

```css
#custom-wombodoro { color: #e67e80; }
#custom-wombodoro.short-break { color: #a7c080; }
#custom-wombodoro.long-break  { color: #7fbbb3; }
#custom-wombodoro.paused      { opacity: 0.5; }
```

### Polybar

```ini
[module/wombodoro]
type = custom/script
exec = cat /tmp/wombodoro.json | jq -r '.text'
interval = 1
click-left = wombodoro --pause
click-right = wombodoro --skip
```

### eww

```lisp
(deflisten wombodoro :initial "" "tail -f /tmp/wombodoro.json | jq -r '.text'")
```

## Features

- **Custom durations** — set focus, short break, and long break times on startup or mid-session with `p`/Custom; type values directly or use arrow keys
- **Volume control** — adjust ambience with `[`/`]`, displayed in the header; chimes and menu sounds have their own level, `sfx_volume`
- **Session tracker** — dots in the top-right show progress toward a long break; count follows each profile's `long_break_interval` (default 4)
- **Config file** — `~/.config/wombodoro/config.toml` auto-created on first launch; set persistent defaults for themes, durations, volume, and more; invalid or unrecognised values are reset to defaults with an in-app warning; new keys added by updates are merged in automatically without overwriting existing settings
- **Desktop notifications** — optional `notify-send` alerts on phase end; enable with `notifications = true` in config
- **Task labeling** — press `t` mid-session to name the current task; shown in the header; logged with each completed session
- **Session history** — completed focus sessions saved to `~/.local/share/wombodoro/history.json` (respects `$XDG_DATA_HOME`); run `wombodoro history` to see a grouped table by day and task (start time, end time, focus duration, session count) with dashed separators between days and summary stats (avg session length, avg sessions per day, best day); shows last 20 rows by default — pass `--full` for complete history; skipping a focus phase with `n` logs a session if ≥50% of the duration elapsed; quitting mid-focus with `q`/`Esc`/`Ctrl+C` also logs if ≥50% elapsed
- **12 animated themes** — waves, rain, falling leaves, starfield, fireplace, aurora borealis, cherry blossom, sunset, wombat burrow, night train, deep sea, lantern festival; every scene changes as your session goes on, and again on breaks; all AI-crafted scenes with detailed foreground elements; set different themes for focus and break phases
- **3 render modes** — half-block, quarter-block, or braille; increasing pixel density per terminal cell
- **Coloured progress bar** — matches the current theme; uses braille dots in braille mode
- **Ambient audio** — looping background track per scene; all 12 themes covered; plays while the timer runs; volume follows `[`/`]`
- **Chimes** — a potion when a focus session ends, a game-start flourish when a break ends, and a countdown up a klezmer scale for the last N seconds of a break (configurable)
- **Menu sounds** — every key press has a small synthesised sound; turn off with `menu_sounds = false`
- **Phase indicators** — `F` (focus), `B` (short break), `LB` (long break)
- **Endless mode** — `wombodoro -E` runs animations full-screen with no timer, sounds, or UI chrome; `[`/`]` control ambient volume, `m` mutes/unmutes, `?` shows available controls
- **Update check** — off in this fork; `update_check = true` checks crates.io on startup for a newer upstream version
- **Timer profiles** — define named presets in config as `[profiles.name]`; startup shows a picker when profiles exist; selecting a profile auto-labels the session; `default_profile` loads one silently (pairs with `auto_start = true`); press `p` mid-session to switch profiles; switching during a break defers the change until the break ends (shown as `→ name` in the header) — disable with `defer_profile_switch = false`
- **Phase colours** — configure the colour of the phase label (`F`/`B`/`LB`), timer, and session dots per phase via `focus_color`, `short_break_color`, `long_break_color` in config; accepts `#rrggbb`, `#rgb`, `rgb(r,g,b)`, or named colours; import from a TOML or waybar CSS theme file with `color_scheme` and `*_color_key` keys
- **Custom effect sounds** — override the phase chimes and countdown with any ogg, mp3, wav, or flac file via `bell_sound` and `beep_sound` in config; place files in `~/.config/wombodoro/sounds/effects/`
- **Bar style** — lock the progress bar to `half`, `quarter`, or `braille` via `bar_style` in config, independent of the animation render mode
- **Daily focus goal** — set `daily_goal_mins` in config to a target number of focus minutes per day; progress shown in the header alongside the session dots; turns green when the goal is met; resets at midnight
- **Fortune popup** — shows a short quote from `fortune` as an overlay at the end of each focus session; dismissible with any key; silently skipped if `fortune` is not installed
- **What's new popup** — on the first launch after an update, a popup shows the key changes for the new version; dismissible with any key; scrollable with `↑`/`↓` or `j`/`k`
- **Shell completions** — `wombodoro completions <bash|zsh|fish>` prints a completion script; pipe into your shell's completion setup for tab completion
- **Version management** — install and switch between old releases with `wombodoro install`, `list`, and `--use`

## Version management

Install a specific older version alongside the current one:

```sh
wombodoro install 0.2.2
```

This pulls that version of the original tomodoro from crates.io and stores it at `~/.local/share/wombodoro/0.2.2/bin/tomodoro`. It does not affect the current binary on your PATH.

List all installed versions:

```sh
wombodoro list
```

Run a specific version:

```sh
wombodoro --use 0.2.2
```

To remove an old version, delete its directory:

```sh
rm -rf ~/.local/share/wombodoro/0.2.2
```

## Requirements

- A terminal with true colour and Unicode support (Ghostty, Kitty, WezTerm, etc.)
- **Linux (Debian/Ubuntu/Mint):** `libasound2-dev` required for audio — install with `sudo apt install libasound2-dev`

## Contributing

Contributions welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).
