# wombodoro

A terminal Pomodoro timer with pixel-art scenes that follow your session.

![Demo of the twelve scenes](demo.gif)

## Install

Requires [Rust](https://rustup.rs) and a true-colour terminal such as Ghostty, Kitty or WezTerm. Debian and Ubuntu also need `libasound2-dev`.

```sh
cargo install --git https://github.com/cnqso/wombodoro --locked
```

## Keys

| Key | Action |
|-----|--------|
| `Space` | Start / pause |
| `n` | Next phase |
| `r` | Reset phase |
| `p` | Switch profile / edit timers |
| `t` | Name the current task |
| `←` `→` | Change scene |
| `↑` `↓` | Change pixel style |
| `[` `]` | Ambience volume |
| `m` / `M` | Mute ambience / sound effects |
| `?` | Help |
| `q` | Quit |

Run `wombodoro --help` for command-line options.

## Config

Settings are in `~/.config/wombodoro/config.toml`. The file is created on first launch and explains every option.

```toml
focus_theme = 8        # 0-11: waves, rain, leaves, stars, fire, aurora, blossom, sunset, burrow, train, deep, lanterns
break_theme = 4
volume = 0.4           # ambience
sfx_volume = 1.0       # chimes and menu sounds

[profiles.deep]
focus = 50
short_break = 10
```

## Development

`tools/wombodoro` runs the current checkout and rebuilds it when the source has changed. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a scene.

## Credits

wombodoro is a fork of [tomodoro](https://github.com/linuskelsey/tomodoro) by linuskelsey.
