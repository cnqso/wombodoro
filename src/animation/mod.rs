use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};

mod waves;
mod rain;
mod leaves;
mod stars;
mod fire;
mod aurora;
mod blossom;
mod sunset;
mod kit;
mod burrow;
mod train;
mod deep;
mod lanterns;

// ── Pixel buffer ──────────────────────────────────────────────────────────────

type PixBuf = Vec<Vec<Option<Color>>>;

fn new_buf(pw: usize, ph: usize) -> PixBuf {
    vec![vec![None; pw]; ph]
}

fn px(buf: &PixBuf, x: usize, y: usize) -> Option<Color> {
    buf.get(y).and_then(|r| r.get(x)).copied().flatten()
}

fn lum(c: Option<Color>) -> f32 {
    match c {
        Some(Color::Rgb(r, g, b)) => 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32,
        _ => 0.0,
    }
}

// ── Render mode ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum RenderMode { Half, Quarter, Braille }

impl RenderMode {
    fn next(self) -> Self {
        match self { Self::Half => Self::Quarter, Self::Quarter => Self::Braille, Self::Braille => Self::Half }
    }
    fn prev(self) -> Self {
        match self { Self::Half => Self::Braille, Self::Quarter => Self::Half, Self::Braille => Self::Quarter }
    }
    // Pixel dimensions for a char_w × char_h terminal area
    fn pw(self, char_w: usize) -> usize {
        match self { Self::Half => char_w, Self::Quarter | Self::Braille => char_w * 2 }
    }
    fn ph(self, char_h: usize) -> usize {
        match self { Self::Half | Self::Quarter => char_h * 2, Self::Braille => char_h * 4 }
    }
}

// ── Half-block renderer (1×2 pixels per char) ─────────────────────────────────

fn render_half(buf: &PixBuf, char_w: usize, char_h: usize) -> Vec<Line<'static>> {
    to_lines(char_w, char_h, |col, row| {
        let t = px(buf, col, row * 2);
        let b = px(buf, col, row * 2 + 1);
        match (t, b) {
            (None,    None   ) => (' ', Style::new()),
            (Some(c), None   ) => ('▀', Style::new().fg(c)),
            (None,    Some(c)) => ('▄', Style::new().fg(c)),
            (Some(a), Some(b)) if a == b => ('█', Style::new().fg(a)),
            (Some(a), Some(b)) => ('▀', Style::new().fg(a).bg(b)),
        }
    })
}

// ── Quarter-block renderer (2×2 pixels per char) ──────────────────────────────

// Bit order: [3]=TL [2]=TR [1]=BL [0]=BR
const Q: [char; 16] = [
    ' ', '▗', '▖', '▄', '▝', '▐', '▞', '▟',
    '▘', '▚', '▌', '▙', '▀', '▜', '▛', '█',
];

fn render_quarter(buf: &PixBuf, char_w: usize, char_h: usize) -> Vec<Line<'static>> {
    to_lines(char_w, char_h, |col, row| {
        let tl = px(buf, col*2,   row*2);
        let tr = px(buf, col*2+1, row*2);
        let bl = px(buf, col*2,   row*2+1);
        let br = px(buf, col*2+1, row*2+1);
        let pixels = [tl, tr, bl, br];
        let ls = pixels.map(lum);

        // Median split: 2 brightest → fg, 2 darkest → bg
        let mut s = ls;
        s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let thresh = (s[1] + s[2]) / 2.0;
        let on = ls.map(|l| l > thresh || (l == thresh && l > 0.0));

        let idx = (on[0] as usize)<<3 | (on[1] as usize)<<2 | (on[2] as usize)<<1 | on[3] as usize;
        let ch = Q[idx];

        let (mut fr, mut fg, mut fb, mut fn_) = (0u32, 0, 0, 0);
        let (mut br_, mut bg, mut bb, mut bn) = (0u32, 0, 0, 0);
        for (i, c) in pixels.iter().enumerate() {
            if let Some(Color::Rgb(r, g, b)) = c {
                if on[i] { fr += *r as u32; fg += *g as u32; fb += *b as u32; fn_ += 1; }
                else      { br_ += *r as u32; bg += *g as u32; bb += *b as u32; bn += 1; }
            }
        }
        let style = match (fn_ > 0, bn > 0) {
            (true,  true ) => Style::new()
                .fg(Color::Rgb((fr/fn_) as u8, (fg/fn_) as u8, (fb/fn_) as u8))
                .bg(Color::Rgb((br_/bn) as u8, (bg/bn)  as u8, (bb/bn)  as u8)),
            (true,  false) => Style::new()
                .fg(Color::Rgb((fr/fn_) as u8, (fg/fn_) as u8, (fb/fn_) as u8)),
            (false, true ) => Style::new()
                .bg(Color::Rgb((br_/bn) as u8, (bg/bn)  as u8, (bb/bn)  as u8)),
            (false, false) => Style::new(),
        };
        (ch, style)
    })
}

// ── Braille renderer (2×4 pixels per char) ────────────────────────────────────
//
// Braille dot layout (Unicode graphical ordering):
//   col0 col1
//    1    4     row 0
//    2    5     row 1
//    3    6     row 2
//    7    8     row 3
// Codepoint = U+2800 + bitmask

fn render_braille(buf: &PixBuf, char_w: usize, char_h: usize) -> Vec<Line<'static>> {
    // bit positions for each of the 8 sub-pixels in a 2×4 block
    const BIT: [[u8; 2]; 4] = [
        [0x01, 0x08],  // row 0: dot1, dot4
        [0x02, 0x10],  // row 1: dot2, dot5
        [0x04, 0x20],  // row 2: dot3, dot6
        [0x40, 0x80],  // row 3: dot7, dot8
    ];

    to_lines(char_w, char_h, |col, row| {
        let mut mask: u8 = 0;
        let mut fr = 0u32; let mut fg = 0u32; let mut fb = 0u32; let mut fn_ = 0u32;
        let mut dr = 0u32; let mut dg = 0u32; let mut db = 0u32; // avg of all pixels for bg hint
        let mut dn = 0u32;

        let mut lums = [0f32; 8];
        let mut cols = [None::<Color>; 8];
        let mut k = 0;
        for dy in 0..4usize {
            for dx in 0..2usize {
                let c = px(buf, col*2+dx, row*4+dy);
                lums[k] = lum(c);
                cols[k] = c;
                k += 1;
            }
        }

        // Threshold = median of 8 luminances
        let mut s = lums;
        s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let thresh = (s[3] + s[4]) / 2.0;

        for dy in 0..4usize {
            for dx in 0..2usize {
                let i = dy * 2 + dx;
                let c = cols[i];
                if let Some(Color::Rgb(r, g, b)) = c {
                    dr += r as u32; dg += g as u32; db += b as u32; dn += 1;
                }
                if lums[i] > thresh || (lums[i] == thresh && lums[i] > 0.0) {
                    mask |= BIT[dy][dx];
                    if let Some(Color::Rgb(r, g, b)) = c {
                        fr += r as u32; fg += g as u32; fb += b as u32; fn_ += 1;
                    }
                }
            }
        }

        let ch = char::from_u32(0x2800 + mask as u32).unwrap_or(' ');

        // Fg = avg of lit pixels; bg = avg of all pixels (darker, fills gaps)
        let style = if fn_ > 0 && dn > 0 {
            let fg_c = Color::Rgb((fr/fn_) as u8, (fg/fn_) as u8, (fb/fn_) as u8);
            let bg_c = Color::Rgb(
                ((dr/dn) as u16).saturating_sub(30) as u8,
                ((dg/dn) as u16).saturating_sub(30) as u8,
                ((db/dn) as u16).saturating_sub(30) as u8,
            );
            Style::new().fg(fg_c).bg(bg_c)
        } else if fn_ > 0 {
            Style::new().fg(Color::Rgb((fr/fn_) as u8, (fg/fn_) as u8, (fb/fn_) as u8))
        } else {
            Style::new()
        };

        (ch, style)
    })
}

// ── Shared line builder ───────────────────────────────────────────────────────

fn to_lines(
    char_w: usize,
    char_h: usize,
    mut cell: impl FnMut(usize, usize) -> (char, Style),
) -> Vec<Line<'static>> {
    (0..char_h).map(|row| {
        let mut spans: Vec<Span<'static>> = Vec::new();
        let mut run = String::new();
        let mut cur = Style::new();
        for col in 0..char_w {
            let (ch, sty) = cell(col, row);
            if sty == cur { run.push(ch); }
            else {
                if !run.is_empty() { spans.push(Span::styled(run.clone(), cur)); run.clear(); }
                cur = sty;
                run.push(ch);
            }
        }
        if !run.is_empty() { spans.push(Span::styled(run, cur)); }
        Line::from(spans)
    }).collect()
}

// ── Hash helper ───────────────────────────────────────────────────────────────

fn hash(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn dispatch(mode: RenderMode, buf: &PixBuf, char_w: usize, char_h: usize) -> Vec<Line<'static>> {
    match mode {
        RenderMode::Half    => render_half(buf, char_w, char_h),
        RenderMode::Quarter => render_quarter(buf, char_w, char_h),
        RenderMode::Braille => render_braille(buf, char_w, char_h),
    }
}

// ── Theme list ────────────────────────────────────────────────────────────────

/// What a scene can react to.
pub(crate) struct Cue {
    pub tick: u64,
    /// How far the current phase has run, 0..1.
    pub progress: f32,
    /// True on breaks.
    pub resting: bool,
    /// Local time of day, 0..24.
    pub hour: f32,
    /// Time left, such as "24:59", when the scene should show it.
    pub clock: Option<String>,
    pub paused: bool,
}

impl Cue {
    /// How brightly to draw the time: it dims while the timer is paused.
    fn lit(&self) -> f32 { if self.paused { 0.50 } else { 1.0 } }
}

type FillFn = fn(&mut PixBuf, usize, usize, &Cue);

struct Theme { name: &'static str, fill: FillFn, color: Color }

pub const THEME_COUNT: usize = THEMES.len();

const THEMES: &[Theme] = &[
    Theme { name: "waves", fill: waves::fill_waves, color: Color::Rgb(0,   120, 210) },
    Theme { name: "rain", fill: rain::fill_rain, color: Color::Rgb(80,  130, 210) },
    Theme { name: "leaves", fill: leaves::fill_leaves, color: Color::Rgb(210, 95,  15)  },
    Theme { name: "stars", fill: stars::fill_stars, color: Color::Rgb(140, 140, 255) },
    Theme { name: "fire", fill: fire::fill_fire, color: Color::Rgb(255, 90,  0)   },
    Theme { name: "aurora", fill: aurora::fill_aurora, color: Color::Rgb(20,  210, 150) },
    Theme { name: "blossom", fill: blossom::fill_blossom, color: Color::Rgb(245, 170, 195) },
    Theme { name: "sunset", fill: sunset::fill_sunset, color: Color::Rgb(220, 90,  20)  },
    Theme { name: "burrow", fill: burrow::fill_burrow,     color: Color::Rgb(242, 170, 50)  },
    Theme { name: "train", fill: train::fill_train,       color: Color::Rgb(110, 125, 215) },
    Theme { name: "deep", fill: deep::fill_deep,         color: Color::Rgb(40,  160, 200) },
    Theme { name: "lanterns", fill: lanterns::fill_lanterns, color: Color::Rgb(255, 140, 60)  },
];

pub fn scene_names() -> [&'static str; THEME_COUNT] { std::array::from_fn(|i| THEMES[i].name) }

/// Time of day, from the clock plus the zone offset read once at start-up.
fn local_hour() -> f32 {
    static OFFSET: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    let offset = *OFFSET.get_or_init(|| {
        let out = std::process::Command::new("date").arg("+%z").output().ok();
        let zone: i64 = out.and_then(|o| String::from_utf8(o.stdout).ok()?.trim().parse().ok()).unwrap_or(0);
        (zone / 100 * 60 + zone % 100) * 60
    });
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    (now + offset).rem_euclid(86_400) as f32 / 3600.0
}

// ── Public Animation struct ───────────────────────────────────────────────────

pub struct Animation {
    focus_theme: usize,
    break_theme: usize,
    pub render_mode: RenderMode,
    tick_count: u64,
}

impl Animation {
    pub fn new_with(focus_theme: usize, break_theme: usize, render_mode: RenderMode) -> Self {
        Self {
            focus_theme: focus_theme % THEMES.len(),
            break_theme: break_theme % THEMES.len(),
            render_mode,
            tick_count: 0,
        }
    }

    pub fn tick(&mut self) { self.tick_count += 1; }

    pub fn active_theme(&self, phase: &crate::timer::Phase) -> usize {
        match phase {
            crate::timer::Phase::Work => self.focus_theme,
            _ => self.break_theme,
        }
    }

    pub fn next_theme(&mut self, phase: &crate::timer::Phase) {
        let idx = self.active_theme(phase);
        let next = (idx + 1) % THEMES.len();
        match phase {
            crate::timer::Phase::Work => self.focus_theme = next,
            _ => self.break_theme = next,
        }
    }

    pub fn prev_theme(&mut self, phase: &crate::timer::Phase) {
        let idx = self.active_theme(phase);
        let prev = (idx + THEMES.len() - 1) % THEMES.len();
        match phase {
            crate::timer::Phase::Work => self.focus_theme = prev,
            _ => self.break_theme = prev,
        }
    }

    pub fn set_theme(&mut self, phase: &crate::timer::Phase, theme: usize) {
        match phase {
            crate::timer::Phase::Work => self.focus_theme = theme,
            _ => self.break_theme = theme,
        }
    }

    pub fn next_mode(&mut self)  { self.render_mode = self.render_mode.next(); }
    pub fn prev_mode(&mut self)  { self.render_mode = self.render_mode.prev(); }

    pub fn theme_color(&self, phase: &crate::timer::Phase) -> Color {
        THEMES[self.active_theme(phase)].color
    }

    /// Is there room for a readable time inside the scene? Braille loses too much detail for it.
    pub fn clock_fits(&self, char_w: usize, char_h: usize) -> bool {
        let (w, h) = (self.render_mode.pw(char_w), self.render_mode.ph(char_h));
        let k = kit::unit(h) as usize;
        self.render_mode != RenderMode::Braille && w / k >= 110 && h / k >= 56
    }

    pub fn render_lines(&self, timer: &crate::timer::Timer, show_clock: bool, char_w: usize, char_h: usize) -> Vec<Line<'static>> {
        if char_w == 0 || char_h == 0 { return vec![]; }
        let mode = self.render_mode;
        let theme = &THEMES[self.active_theme(&timer.phase)];
        // Endless mode runs past the end of the phase: set off again instead of stopping there
        let journey = timer.elapsed().as_secs_f32() / timer.phase.duration_secs(&timer.config) as f32;
        let cue = Cue {
            tick: self.tick_count,
            progress: if journey > 1.0 { journey.fract() } else { journey },
            resting: timer.phase != crate::timer::Phase::Work,
            hour: local_hour(),
            clock: show_clock.then(|| timer.format_remaining()),
            paused: !timer.running,
        };
        let (pw, ph) = (mode.pw(char_w), mode.ph(char_h));
        let mut buf = new_buf(pw, ph);
        (theme.fill)(&mut buf, pw, ph, &cue);
        dispatch(mode, &buf, char_w, char_h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paint(theme: usize, w: usize, h: usize, cue: &Cue) -> PixBuf {
        let mut buf = new_buf(w, h);
        (THEMES[theme].fill)(&mut buf, w, h, cue);
        buf
    }

    #[test]
    fn scenes_survive_any_window_size() {
        let mut failed = Vec::new();
        for theme in 0..THEMES.len() {
            for (w, h) in [(1, 2), (3, 2), (9, 4), (20, 6), (60, 20), (300, 30), (40, 200)] {
                for (progress, resting) in [(0.0, false), (0.5, false), (1.0, false), (0.5, true)] {
                    for tick in [0, 7, 650, 12_345] {
                        let cue = Cue { tick, progress, resting, hour: 13.5, clock: Some("104:59".into()), paused: false };
                        if std::panic::catch_unwind(|| paint(theme, w, h, &cue)).is_err() { failed.push((theme, w, h, tick)); }
                    }
                }
            }
        }
        failed.dedup();
        assert!(failed.is_empty(), "(theme, width, height, tick): {failed:?}");
    }

    /// Paint scenes to PPM files: SCENES=8,9 AT=0.1,0.9 REST=0.5 TICKS=40 SIZE=170,92 OUT=dir cargo test dump -- --ignored
    #[test]
    #[ignore]
    fn dump() {
        let list = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into()).split(',').filter_map(|v| v.parse::<f32>().ok()).collect::<Vec<_>>();
        let size = list("SIZE", "170,92");
        let (w, h) = (size[0] as usize, size[1] as usize);
        let out = std::env::var("OUT").unwrap_or_else(|_| ".".into());
        for theme in list("SCENES", "8") { for tick in list("TICKS", "40") {
            for (resting, at) in [(false, list("AT", "0.5")), (true, list("REST", ""))] { for progress in at {
                let buf = paint(theme as usize, w, h, &Cue { tick: tick as u64, progress, resting, hour: list("HOUR", "10.2")[0], clock: std::env::var("CLOCK").ok().map(|c| if c == "tick" { let left = 1094 - (tick as u64 / 10).min(1094); format!("{:02}:{:02}", left / 60, left % 60) } else { c }), paused: std::env::var("PAUSED").is_ok() });
                let mut file = format!("P6\n{w} {h}\n255\n").into_bytes();
                for c in buf.iter().flatten() { if let Some(Color::Rgb(r, g, b)) = c { file.extend([r, g, b]); } else { file.extend([0, 0, 0]); } }
                std::fs::write(format!("{out}/s{theme:02}_{}{progress:.2}_t{tick:05}.ppm", if resting { "rest" } else { "at" }), file).unwrap();
            } }
        } }
    }
}
