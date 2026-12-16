//! Lanternfall: a harbour town sends up paper lanterns, one by one, until the sky is full.
//! The clock tower tells the real time. On breaks the lanterns drift away again.

use super::{Cue, PixBuf, kit::*};

const BOAT: [&str; 6] = ["......k.......", "......kl......", "..pp..k.......", ".pppp.k.......", "bbbbbbbbbbbbbb", ".BBBBBBBBBBBB."];

pub(super) fn fill_lanterns(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = ((h / 84.0).round() as i32).max(1);
    let k = size as f32;
    let quay = h * 0.76;
    let full = journey(cue);

    cv.fill(|px, py| {
        let v = (py as f32 / quay).min(1.0);
        let q = (v * 11.0 + if (px / size + py / size) % 2 == 0 { 0.35 } else { 0.0 }).floor() / 11.0;
        let mut col = if q < 0.55 { mix(c(0x0C0A2A), c(0x2B1F5C), q / 0.55) } else { mix(c(0x2B1F5C), c(0x8A3F72), (q - 0.55) / 0.45) };
        // The more lanterns, the warmer the sky
        for i in 0..3 { col[i] += [34.0, 15.0, 3.0][i] * full * q; }
        let id = px as i64 + py as i64 * 4099;
        if rnd(id, 1) > 0.991 && v < 0.8 { col = mix(col, c(0xFFFFFF), 0.2 + 0.6 * wander(t * 0.6, id as u64 % 83 + 200)); }
        col
    });
    // Far hills
    for px in 0..cv.w {
        let top = quay - k * (9.0 + 15.0 * wander(px as f32 / (33.0 * k), 11) + 3.0 * wander(px as f32 / (8.0 * k), 12));
        for y in top as i32..quay as i32 { cv.set(px, y, c(0x2A1C50)); }
    }

    let total = (w * h / (95.0 * k * k)).clamp(24.0, 260.0) as i64;
    let mut sky: Vec<(f32, f32, f32, f32)> = (0..total).filter_map(|i| lantern(i, total, full, w, quay, k, t)).collect();
    sky.sort_by(|a, b| a.2.total_cmp(&b.2));
    for l in sky.iter().filter(|l| l.2 < 0.45) { draw_lantern(&mut cv, l, k); }
    town(&mut cv, w, quay, k, size, t, cue.hour);
    for l in sky.iter().filter(|l| l.2 >= 0.45) { draw_lantern(&mut cv, l, k); }

    if let Some(time) = &cue.clock {
        // One big lantern for each digit, each riding its own breath of air
        let wide: i32 = time.chars().map(|ch| if ch == ':' { 5 } else { 13 }).sum();
        let mut x = (w * 0.64) as i32 - wide * size / 2;
        for (n, ch) in time.chars().enumerate() {
            let y = (h * 0.13 + 1.6 * k * (t * 0.55 + n as f32 * 1.3).sin()) as i32;
            let lit = cue.lit() * (0.95 + 0.08 * wander(t * 2.0, 60 + n as u64));
            if ch == ':' {
                for dy in [5, 10] { cv.glow(x as f32 + 2.0 * k, y as f32 + (dy as f32 + 1.0) * k, 6.0 * k, c(0xFF8A34), 0.3 * lit); cv.rect(x + size, y + dy * size, 2 * size, 2 * size, scale(c(0xFFD88A), lit)); }
                x += 5 * size;
                continue;
            }
            cv.glow(x as f32 + 6.0 * k, y as f32 + 8.0 * k, 17.0 * k, c(0xFF8A34), 0.30 * lit);
            for j in 0..17 {
                let inset = match j { 0 | 16 => 2, 1 | 15 => 1, _ => 0 };
                let col = if j == 0 || j == 16 { c(0xA04A28) } else { scale(mix(c(0xF28A3C), c(0xFFF0B4), (j as f32 / 15.0).powf(0.8)), lerp(0.62, 1.0, lit)) };
                cv.rect(x + inset * size, y + j * size, (12 - 2 * inset) * size, size, col);
            }
            cv.digit(x + (12 - glyph_w(ch)) / 2 * size, y + 3 * size, size, ch, |_, _| (c(0x7A1C20), 0.92));
            x += 13 * size;
        }
    }

    // The harbour mirrors everything above it, in broken horizontal strokes
    let mirror: Vec<Vec<C>> = (0..cv.h - quay as i32).map(|d| {
        let y = quay as i32 - 1 - (d as f32 * 2.1) as i32;
        (0..cv.w).map(|x| {
            let wob = ((d as f32 / k * 0.9 + t * 1.5).sin() * (0.6 + d as f32 / k * 0.09) * k) as i32;
            cv.get(x + wob, y.max(0))
        }).collect()
    }).collect();
    for (d, row) in mirror.into_iter().enumerate() { for (x, col) in row.into_iter().enumerate() {
        let gap = rnd(x as i64 / (6 * size as i64) + (d as i64 / size as i64) * 419, 20 + cue.tick / 5);
        let dim = if gap > 0.82 { 0.34 } else { 0.66 };
        cv.set(x as i32, quay as i32 + d as i32, mix(scale(col, dim), c(0x120E36), 0.28));
    } }
    for x in 0..cv.w { for d in 0..2 * size { cv.set(x, quay as i32 + d, if d < size { c(0x6B4A58) } else { c(0x2A1A38) }); } }

    // A couple in a rowing boat, under a lantern of their own
    let span = w + 40.0 * k;
    let bx = (w * 0.64 - t * 0.55 * k).rem_euclid(span) - 20.0 * k;
    let by = quay + (h - quay) * 0.42 + 0.8 * k * (t * 0.9).sin();
    cv.glow(bx + 8.0 * k, by + 1.5 * k, 16.0 * k, c(0xFF9A3C), 0.42);
    cv.sprite(bx as i32, by as i32, size, false, &BOAT, |ch| Some(match ch {
        'k' => c(0x2A1A20), 'l' => c(0xFFE08A), 'p' => c(0x1A1228), 'b' => c(0x6A3E2A), 'B' => c(0x452618), _ => return None,
    }));
    cv.into_buf(buf);
}

/// Where lantern `i` is now: x, y, nearness, brightness. None until its turn comes.
fn lantern(i: i64, total: i64, full: f32, w: f32, quay: f32, k: f32, t: f32) -> Option<(f32, f32, f32, f32)> {
    // Each has its own moment in the session; a few are up from the start
    let turn = (i as f32 + 0.5) / total as f32 * 0.96 - 0.05;
    if turn > full { return None; }
    let near = rnd(i, 31).powf(1.6);
    let height = quay + 14.0 * k;
    let climb = t * k * lerp(0.45, 1.5, near) + rnd(i, 32) * height * 3.0;
    let y = quay - 6.0 * k - climb.rem_euclid(height);
    let lap = (climb / height).floor() as i64;
    let drift = 5.0 * k * (t * 0.13 + i as f32).sin() + (quay - y) * 0.10 * (rnd(i, 33) - 0.3);
    let x = rnd(i + lap * 997, 34) * w + drift;
    Some((x, y, near, 0.82 + 0.30 * wander(t * 1.8, 500 + i as u64)))
}

fn draw_lantern(cv: &mut Canvas, &(x, y, near, lit): &(f32, f32, f32, f32), k: f32) {
    let (px, py) = (x as i32, y as i32);
    let s = k as i32;
    if near < 0.25 {
        cv.rect(px, py, s, s, scale(c(0xFFB25A), lit));
        cv.rect(px, py + s, s, s, scale(c(0xE8702E), lit * 0.8));
        return;
    }
    let half = if near < 0.60 { 1 } else { 2 };
    let tall = if near < 0.60 { 4 } else { 6 };
    cv.glow(x + 0.5 * k, y + tall as f32 * 0.5 * k, k * lerp(6.0, 13.0, near), c(0xFF8A34), 0.21 * lit);
    for j in 0..tall {
        let v = j as f32 / (tall - 1) as f32;
        let inset = if j == 0 || j == tall - 1 { 1 } else { 0 };
        let col = scale(mix(c(0xE85A2A), c(0xFFE9A0), v.powf(0.8)), lit);
        cv.rect(px - (half - inset) * s, py + j * s, (2 * (half - inset) + 1) * s, s, col);
    }
    cv.rect(px, py + tall * s, s, s, scale(c(0xB0401C), lit));
}

#[allow(clippy::too_many_arguments)]
fn town(cv: &mut Canvas, w: f32, quay: f32, k: f32, size: i32, t: f32, hour: f32) {
    let base = quay as i32;
    let mut x = -4 * size;
    let mut i = 0i64;
    while x < cv.w {
        let wide = (9.0 + 8.0 * rnd(i, 41)) as i32;
        let tall = (12.0 + 15.0 * rnd(i, 42)) as i32;
        let wall = [c(0x4A3358), c(0x5C3A4E), c(0x3C3560), c(0x6A4450)][(rnd(i, 43) * 4.0) as usize % 4];
        let top = base - tall * size;
        cv.rect(x, top, wide * size, tall * size, wall);
        cv.rect(x, top, size, tall * size, scale(wall, 1.22));
        let roof = [c(0x8A3A44), c(0x34507A), c(0x6A3A6A)][(rnd(i, 44) * 3.0) as usize % 3];
        let rise = wide / 2 + 1;
        for j in 0..rise { cv.rect(x + (j - 1) * size, top - (j + 1) * size, (wide + 2 - 2 * j) * size, size, if j % 2 == 0 { roof } else { scale(roof, 0.82) }); }
        if rnd(i, 45) > 0.5 { cv.rect(x + (wide - 4) * size, top - (rise - 1) * size, 2 * size, 4 * size, scale(wall, 0.8)); }
        for fy in 0..(tall - 3) / 5 { for fx in 0..(wide - 2) / 4 {
            let id = i * 100 + (fy * 10 + fx) as i64;
            let on = rnd(id, 46) > 0.30 && wander(t * 0.04 + rnd(id, 47) * 50.0, 48) > 0.22;
            let (wx, wy) = (x + (2 + fx * 4) * size, top + (2 + fy * 5) * size);
            cv.rect(wx, wy, 2 * size, 3 * size, if on { c(0xFFC45E) } else { c(0x241A3C) });
            if on { cv.rect(wx, wy, 2 * size, size, c(0xFFE6A8)); }
        } }
        x += wide * size;
        i += 1;
    }
    // Strings of festival lights along the quay
    for px in 0..cv.w {
        let u = (px as f32 / (22.0 * k)).fract();
        let y = quay - 8.5 * k + 4.5 * k * (1.0 - (2.0 * u - 1.0).powi(2));
        cv.set(px, y as i32, c(0x1A1228));
        if px / size % 4 == 0 && px % size == 0 {
            let n = (px / size / 4) as usize;
            let col = [c(0xFF6A5A), c(0xFFD35C), c(0x7CE0C0), c(0xF59AD0)][n % 4];
            let b = 0.7 + 0.4 * wander(t * 1.5, 700 + n as u64);
            cv.rect(px, y as i32 + size, size, size, scale(col, b));
        }
    }

    // Clock tower, with the real time on it
    let cx = (w * 0.27) as i32;
    let tall = 47;
    let (stone, pale) = (c(0x564370), c(0x75609A));
    let top = base - tall * size;
    cv.rect(cx - 7 * size, top, 15 * size, tall * size, stone);
    cv.rect(cx - 7 * size, top, 2 * size, tall * size, pale);
    cv.rect(cx + 6 * size, top, 2 * size, tall * size, scale(stone, 0.72));
    for j in [0, 18, 19] { cv.rect(cx - 8 * size, top + j * size, 17 * size, size, if j == 18 { pale } else { c(0x8A74AE) }); }
    for j in 0..14 { let half = (14 - j) * 8 / 14; cv.rect(cx - half * size, top - (j + 1) * size, (2 * half + 1) * size, size, if j % 3 == 0 { c(0x2B4468) } else { c(0x3A5C8A) }); }
    cv.rect(cx, top - 18 * size, size, 4 * size, c(0xE0B45A));
    for y in [24, 32] { for dx in [-3, 2] { cv.rect(cx + dx * size, top + y * size, 2 * size, 4 * size, c(0xFFC45E)); } }
    let (fx, fy) = (cx as f32 + 0.5 * k, top as f32 + 9.5 * k);
    cv.glow(fx, fy, 15.0 * k, c(0xFFD890), 0.34);
    cv.disc(fx, fy, 7.0 * k, 7.0 * k, c(0x8A6A3A));
    cv.disc(fx, fy, 6.0 * k, 6.0 * k, c(0xFFF2CC));
    for n in 0..4 { let (s, co) = (n as f32 * 1.5708).sin_cos(); cv.rect((fx + s * 5.0 * k - 0.5 * k).round() as i32, (fy - co * 5.0 * k - 0.5 * k).round() as i32, size, size, c(0xB08A50)); }
    for (turn, len, col) in [(hour.fract(), 4.6, c(0x3A2A4A)), (hour / 12.0, 2.9, c(0x8A2A3A))] {
        let (s, co) = (turn * 6.28319).sin_cos();
        for d in 0..size { cv.line((fx - 0.5, fy - 0.5 + d as f32), (fx - 0.5 + s * len * k, fy - 0.5 + d as f32 - co * len * k), col); }
    }
}
