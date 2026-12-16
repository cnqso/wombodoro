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
