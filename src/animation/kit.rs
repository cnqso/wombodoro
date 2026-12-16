//! Shared tools for the scenes that follow the session: a colour canvas, sprites and light.

use super::{Cue, PixBuf, hash};
use ratatui::style::Color;

/// Colour with room to add light before it is clamped. Channels are 0..255.
pub type C = [f32; 3];

pub fn c(hex: u32) -> C { [(hex >> 16 & 255) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32] }
pub fn mix(a: C, b: C, t: f32) -> C { let t = t.clamp(0.0, 1.0); [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t) }
pub fn scale(a: C, k: f32) -> C { a.map(|v| v * k) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Fixed random number in 0..1 for each (i, k).
pub fn rnd(i: i64, k: u64) -> f32 { (hash((i as u64).wrapping_mul(0x9E37_79B9).wrapping_add(k << 40)) % 10_000) as f32 / 10_000.0 }

/// Smooth 1-D noise in 0..1.
pub fn wander(x: f32, k: u64) -> f32 {
    let i = x.floor();
    let t = x - i;
    lerp(rnd(i as i64, k), rnd(i as i64 + 1, k), t * t * (3.0 - 2.0 * t))
}

/// Smooth 2-D noise in 0..1.
pub fn noise(x: f32, y: f32, k: u64) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let at = |dx: i64, dy: i64| rnd((ix as i64 + dx) + (iy as i64 + dy) * 7919, k);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (ease(x - ix), ease(y - iy));
    lerp(lerp(at(0, 0), at(1, 0), tx), lerp(at(0, 1), at(1, 1), tx), ty)
}

/// Two layers of noise: shapes with ragged edges.
pub fn rough(x: f32, y: f32, k: u64) -> f32 { noise(x, y, k) * 0.66 + noise(x * 2.3, y * 2.3, k + 1) * 0.34 }

/// 0 below `a`, 1 above `b`, smooth between.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Colour along a list of evenly spaced stops.
pub fn ramp(stops: &[C], v: f32) -> C {
    let x = v.clamp(0.0, 0.9999) * (stops.len() - 1) as f32;
    mix(stops[x as usize], stops[x as usize + 1], x.fract())
}

/// Cut a smooth value into `n` flat steps, with a dithered pattern where they meet.
pub fn band(v: f32, n: f32, px: i32, py: i32) -> f32 {
    const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
    let d = BAYER[((py & 3) * 4 + (px & 3)) as usize] / 16.0;
    ((v * n + (d - 0.5) * 0.8).round() / n).clamp(0.0, 1.0)
}

/// Pixels per unit of artwork: scenes are drawn for about 84 rows and doubled on big screens.
pub fn unit(h: usize) -> i32 { ((h as f32 / 84.0).round() as i32).max(1) }

/// Digits for the clock, 7 by 11.
const DIGITS: [[&str; 11]; 10] = [
    [".#####.", "#######", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", "#######", ".#####."],
    ["...##..", "..###..", ".####..", "...##..", "...##..", "...##..", "...##..", "...##..", "...##..", ".######", ".######"],
    [".#####.", "#######", "##...##", ".....##", "....###", "...###.", "..###..", ".###...", "###....", "#######", "#######"],
    [".#####.", "#######", "##...##", ".....##", "..####.", "..####.", ".....##", ".....##", "##...##", "#######", ".#####."],
    ["....###", "...####", "..##.##", ".##..##", "##...##", "##...##", "#######", "#######", ".....##", ".....##", ".....##"],
    ["#######", "#######", "##.....", "##.....", "######.", "#######", ".....##", ".....##", "##...##", "#######", ".#####."],
    ["..####.", ".#####.", "###....", "##.....", "######.", "#######", "##...##", "##...##", "##...##", "#######", ".#####."],
    ["#######", "#######", ".....##", "....##.", "....##.", "...##..", "...##..", "..##...", "..##...", "..##...", "..##..."],
    [".#####.", "#######", "##...##", "##...##", ".#####.", ".#####.", "##...##", "##...##", "##...##", "#######", ".#####."],
    [".#####.", "#######", "##...##", "##...##", "##...##", "#######", ".######", ".....##", "....###", ".#####.", ".####.."],
];
const COLON: [&str; 11] = ["..", "..", "..", "##", "##", "..", "..", "##", "##", "..", ".."];
pub const DIGIT_H: i32 = 11;

fn glyph(ch: char) -> &'static [&'static str; 11] { ch.to_digit(10).map_or(&COLON, |d| &DIGITS[d as usize]) }

/// Width of a glyph, then of a whole time such as "24:59", in art pixels.
pub fn glyph_w(ch: char) -> i32 { glyph(ch)[0].len() as i32 }
pub fn clock_w(text: &str) -> i32 { text.chars().map(|c| glyph_w(c) + 1).sum::<i32>() - 1 }

pub const CAT: [&str; 12] = [
    "........f..f..", "........ffff..", "........fefe..", "........ffffn.", ".......ffff...", "......fffff...",
    ".....ffffff...", "....fffffff...", "....fffffff...", "...ffffffff...", "...ffffffff...", "...ffff.f.ff..",
];
pub const CAT_ASLEEP: [&str; 6] = ["...ffffff.....", "..fffffffff.f.", ".fffffffffffff", "ffffffffffffef", "fFFfffffffffff", ".ffFFFFFFfff.."];

pub struct Canvas { pub w: i32, pub h: i32, px: Vec<C> }

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self { Self { w: w as i32, h: h as i32, px: vec![[0.0; 3]; w * h] } }

    fn at(&mut self, x: i32, y: i32) -> Option<&mut C> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return None; }
        self.px.get_mut((y * self.w + x) as usize)
    }

    pub fn get(&self, x: i32, y: i32) -> C {
        self.px[(y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize]
    }

    pub fn fill(&mut self, f: impl Fn(i32, i32) -> C) {
        for y in 0..self.h { for x in 0..self.w { self.px[(y * self.w + x) as usize] = f(x, y); } }
    }

    pub fn set(&mut self, x: i32, y: i32, col: C) { if let Some(p) = self.at(x, y) { *p = col; } }
    pub fn blend(&mut self, x: i32, y: i32, col: C, a: f32) { if let Some(p) = self.at(x, y) { *p = mix(*p, col, a); } }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: C) {
        for dy in 0..h { for dx in 0..w { self.set(x + dx, y + dy, col); } }
    }

    pub fn disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: C) {
        for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 { for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            if u * u + v * v <= 1.0 { self.set(x, y, col); }
        } }
    }

    pub fn line(&mut self, (x0, y0): (f32, f32), (x1, y1): (f32, f32), col: C) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.set(lerp(x0, x1, t).round() as i32, lerp(y0, y1, t).round() as i32, col);
        }
    }

    /// Light that falls off in visible steps, which suits big pixels better than a blur.
    pub fn glow(&mut self, cx: f32, cy: f32, r: f32, col: C, power: f32) {
        for y in (cy - r) as i32..=(cy + r) as i32 { for x in (cx - r) as i32..=(cx + r) as i32 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() / r;
            if d >= 1.0 { continue; }
            let step = ((1.0 - d) * 6.0).ceil() / 6.0;
            let k = step * step * power;
            if let Some(p) = self.at(x, y) { for i in 0..3 { p[i] += col[i] * k; } }
        } }
    }

    /// Draw rows of characters; `ink` turns each into a colour, or None to leave a gap.
    pub fn sprite(&mut self, x: i32, y: i32, size: i32, flip: bool, rows: &[&str], ink: impl Fn(char) -> Option<C>) {
        for (j, row) in rows.iter().enumerate() {
            let n = row.len() as i32;
            for (i, ch) in row.chars().enumerate() {
                let Some(col) = ink(ch) else { continue };
                let i = if flip { n - 1 - i as i32 } else { i as i32 };
                self.rect(x + i * size, y + j as i32 * size, size, size, col);
            }
        }
    }

    /// As `sprite`, but leaning: each column is shifted by `slope` from the middle out.
    pub fn sprite_on_slope(&mut self, x: i32, y: i32, size: i32, flip: bool, slope: f32, rows: &[&str], ink: impl Fn(char) -> Option<C>) {
        for (j, row) in rows.iter().enumerate() {
            let n = row.len() as i32;
            for (i, ch) in row.chars().enumerate() {
                let Some(col) = ink(ch) else { continue };
                let i = if flip { n - 1 - i as i32 } else { i as i32 };
                let lift = (slope * (i - n / 2) as f32).round() as i32;
                let lean = (slope * (j as i32 - rows.len() as i32) as f32 * -0.6).round() as i32;
                self.rect(x + (i + lean) * size, y + (j as i32 + lift) * size, size, size, col);
            }
        }
    }

    /// One digit (or colon). `ink` gives the colour and opacity for each art pixel of it.
    pub fn digit(&mut self, x: i32, y: i32, size: i32, ch: char, ink: impl Fn(i32, i32) -> (C, f32)) {
        for (j, row) in glyph(ch).iter().enumerate() { for (i, bit) in row.chars().enumerate() {
            if bit != '#' { continue; }
            let (col, a) = ink(i as i32, j as i32);
            for q in 0..size * size { self.blend(x + i as i32 * size + q % size, y + j as i32 * size + q / size, col, a); }
        } }
    }

    /// The whole time with a soft dark edge, so it reads against any sky.
    pub fn clock(&mut self, x: i32, y: i32, size: i32, text: &str, edge: (C, f32), ink: impl Fn(i32, i32) -> (C, f32)) {
        let (w, h) = (clock_w(text) + 2, DIGIT_H + 2);
        let mut solid = vec![false; (w * h) as usize];
        let mut left = 1;
        for ch in text.chars() {
            for (j, row) in glyph(ch).iter().enumerate() { for (i, bit) in row.chars().enumerate() { if bit == '#' { solid[((j as i32 + 1) * w + left + i as i32) as usize] = true; } } }
            left += glyph_w(ch) + 1;
        }
        let on = |i: i32, j: i32| i >= 0 && j >= 0 && i < w && j < h && solid[(j * w + i) as usize];
        for j in 0..h { for i in 0..w {
            let (col, a) = if on(i, j) { ink(i - 1, j - 1) }
                else if (-1..=1).any(|dj| (-1..=1).any(|di| on(i + di, j + dj))) { edge }
                else { continue };
            for q in 0..size * size { self.blend(x + (i - 1) * size + q % size, y + (j - 1) * size + q / size, col, a); }
        } }
    }

    /// Mirror everything above `shore` into the water below it. `shift` bends each row sideways.
    pub fn reflect(&mut self, shore: i32, stretch: f32, dim: f32, tint: C, amount: f32, shift: impl Fn(i32, i32) -> f32) {
        let above = self.px.clone();
        for y in shore.max(0)..self.h {
            let d = y - shore;
            let sy = (shore - 1 - (d as f32 * stretch) as i32).clamp(0, self.h - 1);
            for x in 0..self.w {
                let sx = (x + shift(x, d).round() as i32).clamp(0, self.w - 1);
                let seen = above[(sy * self.w + sx) as usize];
                self.px[(y * self.w + x) as usize] = mix(scale(seen, dim), tint, amount);
            }
        }
    }

    /// A conifer: tiers of branches that widen downwards, with snow on their ledges if asked.
    pub fn pine(&mut self, x: f32, foot: f32, tall: f32, size: i32, dark: C, snow: Option<C>) {
        let k = size as f32;
        let rows = (tall / k) as i32;
        let reach = |j: i32| {
            let u = j as f32 / rows as f32;
            (u * rows as f32 * 0.31 * lerp(0.50, 1.0, (j % 5) as f32 / 4.0)).round() as i32
        };
        for j in 0..rows {
            let (wide, below) = (reach(j), reach(j + 1));
            for d in -wide..=wide {
                let ledge = d.abs() > below || (j % 5 == 3 && d.abs() > below - 2);
                let col = match snow {
                    Some(white) if ledge && (d < 0 || rnd((d + j * 31) as i64, 90) > 0.45) => white,
                    Some(white) if j < 2 => white,
                    _ if d > wide / 2 => scale(dark, 0.72),
                    _ if d < -wide / 3 && (d + j) % 3 == 0 => scale(dark, 1.45),
                    _ => dark,
                };
                self.rect(x as i32 + d * size, (foot - tall) as i32 + j * size, size, size, col);
            }
        }
        self.rect(x as i32, foot as i32 - size, size, 3 * size, scale(dark, 0.55));
    }

    pub fn into_buf(self, buf: &mut PixBuf) {
        for (row, src) in buf.iter_mut().zip(self.px.chunks(self.w as usize)) {
            for (cell, p) in row.iter_mut().zip(src) {
                let [r, g, b] = p.map(|v| v.clamp(0.0, 255.0) as u8);
                *cell = Some(Color::Rgb(r, g, b));
            }
        }
    }
}

/// How far into the journey a scene is: out during focus, back again during a break.
pub fn journey(cue: &Cue) -> f32 { if cue.resting { 1.0 - cue.progress } else { cue.progress } }
