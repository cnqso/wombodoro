# wombodoro

A Pomodoro timer for the terminal, with pixel-art scenes that follow your session.

![All twelve scenes](demo.gif)

The boat reaches the lighthouse as you focus, the fire burns down to embers, the wombat digs towards his tomato. Breaks have their own version of every scene. Each comes with its own ambient sound.

## Install

You need [Rust](https://rustup.rs) and a true-colour terminal such as Ghostty, Kitty or WezTerm. On Debian or Ubuntu, also install `libasound2-dev`.

```sh
cargo install --git https://github.com/cnqso/wombodoro --locked
```

Working from a checkout? Link the launcher instead, and it will always run your newest code:

```sh
ln -sfn "$PWD/tools/wombodoro" ~/.local/bin/wombodoro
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

`wombodoro -E` shows just the scenery, with no timer. `wombodoro history` lists past sessions, and `wombodoro --help` covers the rest.

## Config

Everything is set in `~/.config/wombodoro/config.toml`, which is created on first launch with each option explained. A few to start with:

```toml
focus_theme = 8        # 0-11: waves, rain, leaves, stars, fire, aurora, blossom, sunset, burrow, train, deep, lanterns
break_theme = 4
volume = 0.4           # ambience
sfx_volume = 1.0       # chimes and menu sounds
daily_goal_mins = 120

[profiles.deep]        # offered at startup
focus = 50
short_break = 10
```

**Status bars:** set `bar_path = "/tmp/wombodoro.json"` and wombodoro keeps a line like `{"text":"F 24:13 2/4","tooltip":"task","class":"focus"}` there while it runs. `wombodoro --pause` and `--skip` then control it from outside.

## Credits

A fork of [linuskelsey/tomodoro](https://github.com/linuskelsey/tomodoro), with new scenes and sounds. See the [changelog](CHANGELOG.md) for what changed and [CONTRIBUTING.md](CONTRIBUTING.md) for how to add a scene.
