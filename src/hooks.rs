//! Shell commands that run when the session changes state, for music and the like.

use std::{os::unix::process::CommandExt, process::{Command, Stdio}};

use crate::{config::AppConfig, timer::{Phase, Timer}};

#[derive(Clone, Copy, PartialEq)]
enum State { Paused, Focus, Break }

pub struct Hooks { state: State, on_focus: Option<String>, on_break: Option<String>, on_pause: Option<String> }

impl Hooks {
    pub fn new(cfg: &AppConfig) -> Self {
        Self { state: State::Paused, on_focus: cfg.on_focus.clone(), on_break: cfg.on_break.clone(), on_pause: cfg.on_pause.clone() }
    }

    /// Call often; runs a command only when the state has changed.
    pub fn update(&mut self, timer: &Timer) {
        self.enter(match (timer.running, &timer.phase) {
            (false, _) => State::Paused,
            (true, Phase::Work) => State::Focus,
            (true, _) => State::Break,
        });
    }

    fn enter(&mut self, state: State) {
        if state == self.state { return; }
        self.state = state;
        let command = match state { State::Focus => &self.on_focus, State::Break => &self.on_break, State::Paused => &self.on_pause };
        let Some(command) = command else { return };
        // Its own process group, or the terminal would take the last command down with us on quit
        let child = Command::new("sh").args(["-c", command]).process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        if let Ok(mut child) = child { std::thread::spawn(move || child.wait()); }
    }
}

/// Quitting counts as pausing, so music does not play on after the timer is gone.
impl Drop for Hooks {
    fn drop(&mut self) { self.enter(State::Paused); }
}
