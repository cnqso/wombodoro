//! All sound output: looping ambience, phase chimes and menu sounds.
//!
//! One thread owns the output stream. Effects are mixed on top of each other, so a fast
//! run of key presses overlaps instead of queueing, and ambience dips under the chimes.

use std::{
    io::Cursor,
    sync::mpsc,
    time::{Duration, Instant},
};

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

use crate::{animation::THEME_COUNT, timer::Phase};

macro_rules! fx {
    ($name:literal) => { include_bytes!(concat!("../sounds/effects/", $name, ".flac")) };
}
macro_rules! track {
    ($name:literal) => { include_bytes!(concat!("../sounds/tracks/", $name, ".ogg")) };
}

/// Takes of the break chime. It is partly random, like a real potion, so rotate them.
const HEAL: [&[u8]; 4] = [fx!("heal0"), fx!("heal1"), fx!("heal2"), fx!("heal3")];

/// D misheberakh, low to high.
const TICKS: [&[u8]; 11] = [
    fx!("tick0"), fx!("tick1"), fx!("tick2"), fx!("tick3"), fx!("tick4"), fx!("tick5"),
    fx!("tick6"), fx!("tick7"), fx!("tick8"), fx!("tick9"), fx!("tick10"),
];

/// One loop per theme, in THEMES order. Adding a theme without a track won't compile.
const TRACKS: [&[u8]; THEME_COUNT] = [
    track!("waves"), track!("rain"), track!("leaves"), track!("stars"),
    track!("fire"), track!("aurora"), track!("blossom"), track!("sunset"),
    track!("burrow"), track!("train"), track!("deep"), track!("lanterns"),
];

const DUCK_LEVEL: f32 = 0.3;
const DUCK_HOLD: Duration = Duration::from_millis(1900);
const DUCK_RELEASE: Duration = Duration::from_millis(900);

/// Menu sounds, named after the Lanternfall menu actions they come from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sfx {
    Cursor,
    Confirm,
    Cancel,
    Decide,
    Open,
    Close,
    Tab,
    Equip,
    Unequip,
    Error,
    Start,
    /// A step on the scale. Steps past the top start again from the bottom.
    Tick(u64),
}

impl Sfx {
    fn bytes(self) -> &'static [u8] {
        match self {
            Sfx::Cursor => fx!("cursor"),
            Sfx::Confirm => fx!("confirm"),
            Sfx::Cancel => fx!("cancel"),
            Sfx::Decide => fx!("decide"),
            Sfx::Open => fx!("open"),
            Sfx::Close => fx!("close"),
            Sfx::Tab => fx!("tab"),
            Sfx::Equip => fx!("equip"),
            Sfx::Unequip => fx!("unequip"),
            Sfx::Error => fx!("error"),
            Sfx::Start => fx!("start"),
            Sfx::Tick(step) => TICKS[(step % TICKS.len() as u64) as usize],
        }
    }
}

enum Clip {
    Embedded(&'static [u8]),
    File(String),
}

enum Cmd {
    Ambience(Option<&'static [u8]>),
    AmbienceVolume(f32),
    Play { clip: Clip, volume: f32, duck: bool },
}

pub struct Audio {
    tx: mpsc::Sender<Cmd>,
    pub sfx_volume: f32,
    menu_sounds: bool,
    bell_sound: Option<String>,
    beep_sound: Option<String>,
    heal_take: usize,
    pub sfx_muted: bool,
}

impl Audio {
    pub fn new(volume: f32, sfx_volume: f32, menu_sounds: bool, bell_sound: Option<String>, beep_sound: Option<String>) -> Self {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || output_thread(rx, volume));
        let heal_take = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_millis() as usize);
        Self { tx, sfx_volume, menu_sounds, bell_sound, beep_sound, heal_take, sfx_muted: false }
    }

    /// Loop the track for a theme, or stop with `None`.
    pub fn ambience(&self, theme: Option<usize>) {
        let track = theme.and_then(|i| TRACKS.get(i).copied());
        let _ = self.tx.send(Cmd::Ambience(track));
    }

    pub fn ambience_volume(&self, volume: f32) {
        let _ = self.tx.send(Cmd::AmbienceVolume(volume));
    }

    /// Feedback for a key press. Silent when `menu_sounds = false`.
    pub fn menu(&self, sfx: Sfx) {
        if self.menu_sounds {
            self.play(&format!("menu {sfx:?}"), Clip::Embedded(sfx.bytes()), false);
        }
    }

    /// Volume keys: climbs the scale with the level, buzzes when already at the end.
    pub fn volume_step(&self, before: f32, after: f32) {
        if before == after {
            self.menu(Sfx::Error);
        } else {
            self.menu(Sfx::Tick((after * 10.0).round() as u64));
        }
    }

    /// The timer has just moved into `phase`: a potion for a break, game start for work.
    pub fn phase_chime(&mut self, phase: &Phase) {
        let clip = match (&self.bell_sound, phase) {
            (Some(path), _) => Clip::File(path.clone()),
            (None, Phase::Work) => Clip::Embedded(Sfx::Start.bytes()),
            (None, Phase::ShortBreak | Phase::LongBreak) => {
                self.heal_take = (self.heal_take + 1) % HEAL.len();
                Clip::Embedded(HEAL[self.heal_take])
            }
        };
        self.play(&format!("chime {phase:?}"), clip, true);
    }

    /// Countdown at the end of a break; `step` counts up from 0.
    pub fn countdown(&self, step: u64) {
        let clip = match &self.beep_sound {
            Some(path) => Clip::File(path.clone()),
            None => Clip::Embedded(Sfx::Tick(step).bytes()),
        };
        self.play(&format!("countdown {step}"), clip, false);
    }

    fn play(&self, what: &str, clip: Clip, duck: bool) {
        trace(what, self.sfx_muted);
        if !self.sfx_muted && self.sfx_volume > 0.0 {
            let _ = self.tx.send(Cmd::Play { clip, volume: self.sfx_volume, duck });
        }
    }
}

/// Debug builds append every effect to the file named by WOMBODORO_TRACE_SFX.
fn trace(what: &str, muted: bool) {
    if cfg!(debug_assertions) {
        use std::io::Write;
        let Ok(path) = std::env::var("WOMBODORO_TRACE_SFX") else { return };
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{what}{}", if muted { " (muted)" } else { "" });
        }
    }
}

fn output_thread(rx: mpsc::Receiver<Cmd>, mut volume: f32) {
    let Ok((_stream, handle)) = OutputStream::try_default() else { return };
    let mut ambience: Option<Sink> = None;
    let mut ducked_at: Option<Instant> = None;
    loop {
        let cmd = if ducked_at.is_some() {
            match rx.recv_timeout(Duration::from_millis(30)) {
                Ok(cmd) => Some(cmd),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        } else {
            match rx.recv() {
                Ok(cmd) => Some(cmd),
                Err(_) => return,
            }
        };
        match cmd {
            Some(Cmd::Ambience(track)) => {
                if let Some(old) = ambience.take() { old.stop(); }
                ambience = track.and_then(|bytes| loop_track(&handle, bytes));
            }
            Some(Cmd::AmbienceVolume(v)) => volume = v,
            Some(Cmd::Play { clip, volume, duck }) => {
                play_clip(&handle, clip, volume);
                if duck { ducked_at = Some(Instant::now()); }
            }
            None => {}
        }
        let gain = ducked_at.map_or(1.0, |t| duck_gain(t.elapsed()));
        if gain >= 1.0 { ducked_at = None; }
        if let Some(ref sink) = ambience { sink.set_volume(volume * gain); }
    }
}

/// Ambience level while a chime plays: held down, then eased back to full.
fn duck_gain(since: Duration) -> f32 {
    let release = since.saturating_sub(DUCK_HOLD).as_secs_f32() / DUCK_RELEASE.as_secs_f32();
    DUCK_LEVEL + (1.0 - DUCK_LEVEL) * release.min(1.0)
}

fn loop_track(handle: &OutputStreamHandle, bytes: &'static [u8]) -> Option<Sink> {
    let sink = Sink::try_new(handle).ok()?;
    sink.set_volume(0.0); // the caller sets the real level straight after
    sink.append(Decoder::new(Cursor::new(bytes)).ok()?.repeat_infinite());
    Some(sink)
}

fn play_clip(handle: &OutputStreamHandle, clip: Clip, volume: f32) {
    let Ok(sink) = Sink::try_new(handle) else { return };
    sink.set_volume(volume);
    match clip {
        Clip::Embedded(bytes) => {
            let Ok(source) = Decoder::new(Cursor::new(bytes)) else { return };
            sink.append(source);
        }
        Clip::File(path) => {
            let Ok(file) = std::fs::File::open(crate::expand_tilde(&path)) else { return };
            let Ok(source) = Decoder::new(std::io::BufReader::new(file)) else { return };
            sink.append(source);
        }
    }
    sink.detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(bytes: &'static [u8]) -> f32 {
        let d = Decoder::new(Cursor::new(bytes)).expect("decodes");
        let per_sec = d.sample_rate() as f32 * d.channels() as f32;
        let samples: Vec<i16> = d.collect();
        assert!(samples.iter().any(|s| s.unsigned_abs() > 3000), "silent clip");
        samples.len() as f32 / per_sec
    }

    #[test]
    fn every_effect_decodes_and_is_audible() {
        use Sfx::*;
        for s in [Cursor, Confirm, Cancel, Decide, Open, Close, Tab, Equip, Unequip, Error, Start] {
            let len = seconds(s.bytes());
            assert!((0.2..1.0).contains(&len), "{s:?} is {len}s");
        }
        for step in 0..11 { assert!(seconds(Tick(step).bytes()) < 0.5); }
        for take in HEAL { assert!((1.5..3.0).contains(&seconds(take))); }
    }

    #[test]
    fn every_track_decodes_and_is_audible() {
        for (i, track) in TRACKS.iter().enumerate() {
            let d = Decoder::new(Cursor::new(*track)).expect("decodes");
            let ten_seconds = d.sample_rate() as usize * d.channels() as usize * 10;
            assert!(d.take(ten_seconds).any(|s| s.unsigned_abs() > 300), "track {i} is silent");
        }
    }

    #[test]
    fn ticks_wrap_past_the_top_of_the_scale() {
        assert_eq!(Sfx::Tick(11).bytes(), Sfx::Tick(0).bytes());
        assert_ne!(Sfx::Tick(10).bytes(), Sfx::Tick(0).bytes());
    }

    #[test]
    fn ambience_ducks_then_recovers() {
        assert_eq!(duck_gain(Duration::ZERO), DUCK_LEVEL);
        assert_eq!(duck_gain(DUCK_HOLD), DUCK_LEVEL);
        assert_eq!(duck_gain(DUCK_HOLD + DUCK_RELEASE), 1.0);
    }
}
