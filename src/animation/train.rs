//! The night train over a viaduct. The moon crosses the sky with the session, and on breaks
//! the train heads back towards dawn.

use super::{Cue, PixBuf, kit::*};

const ENGINE: [&str; 15] = [
    "..............................kkk...",
    "..............................kkk...",
    "kkkkkkkkkkk...........ggg.....kkk...",
    ".kkkkkkkkk............ggg......k....",
    ".kwwwkwwwk..kkk......kkkkk....kkk...",
    ".kwwwkwwwk.kkkkkkkkkkkkkkkkkkkkkkk..",
    ".kwwwkwwwkrrrrrrrrrrrrrrrrrrrrrrrkk.",
    ".rrrrrrrrrrRRRgRRRRRRgRRRRRRgRRRRkyy",
    ".rRRRRRRRRRRRRgRRRRRRgRRRRRRgRRRRkyy",
    ".rRRRRRRRRRRRRgRRRRRRgRRRRRRgRRRRkk.",
    ".rggggggggggggggggggggggggggggggggk.",
    ".kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk",
    "..kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk.kk",
    "....................................",
    "....................................",
];

pub(super) fn fill_train(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = ((h / 84.0).round() as i32).max(1);
    let k = size as f32;
    let way = journey(cue);
    // Distance travelled; breaks run the line the other way
    let gone = t * 26.0 * k;
    let dir = if cue.resting { -1.0 } else { 1.0 };
    let dawn = if cue.resting { cue.progress * 0.8 } else { 0.0 };

    let rail = h * 0.60;
    let water = h * 0.90;
    let moon = (w * lerp(0.12, 0.88, way), h * (0.34 - 0.22 * (way * 3.14159).sin()));

    cv.fill(|px, py| {
        let v = (py as f32 / (h * 0.62)).min(1.0);
        // Eight flat bands of sky
        let band = (v * 9.0 + if (px + py) % 2 == 0 { 0.30 } else { 0.0 }).floor() / 9.0;
        let night = mix(c(0x0B0F2E), c(0x3D3F7F), band);
        let early = mix(c(0x3A4A86), c(0xF2A07A), band);
        let sky = mix(night, early, dawn);
        let id = px as i64 + py as i64 * 4099;
        if rnd(id, 1) > 0.990 && v < 0.85 { return mix(sky, c(0xFFFFFF), (0.25 + 0.6 * wander(t * 0.7, id as u64 % 89 + 300)) * (1.0 - dawn)); }
        sky
    });
    cv.glow(moon.0, moon.1, 24.0 * k, c(0xBFCBFF), 0.30);
    cv.disc(moon.0, moon.1, 6.5 * k, 6.5 * k, c(0xF4EFD2));
    for (dx, dy, r) in [(-2.0, -1.5, 1.6), (2.2, 1.0, 2.0), (-0.8, 3.0, 1.1)] { cv.disc(moon.0 + dx * k, moon.1 + dy * k, r * k, r * k, c(0xD8D0AE)); }

    // Clouds, mountains and hills, each passing at its own speed
    for i in 0..5i64 {
        let x = (rnd(i, 2) * (w + 60.0 * k) - dir * gone * 0.035).rem_euclid(w + 60.0 * k) - 30.0 * k;
        let y = h * lerp(0.08, 0.30, rnd(i, 3));
        for j in 0..4 {
            let len = k * lerp(10.0, 26.0, rnd(i * 9 + j, 4));
            let off = k * (rnd(i * 9 + j, 5) - 0.5) * 16.0;
            for p in 0..len as i32 { for d in 0..size { cv.blend((x + off) as i32 + p, (y + j as f32 * 1.6 * k) as i32 + d, mix(c(0x7F86C4), c(0xFFD2B0), dawn), 0.30); } }
        }
    }
    let ridge = |x: f32, seed: u64, wide: f32| 0.65 * wander(x / wide, seed) + 0.25 * wander(x / wide * 2.7, seed + 1) + 0.10 * wander(x / wide * 7.0, seed + 2);
    for px in 0..pw as i32 {
        let x = px as f32 + dir * gone * 0.06 + 9000.0;
        let top = h * (0.52 - 0.44 * ridge(x, 20, 21.0 * k).powf(1.6));
        let next = h * (0.52 - 0.44 * ridge(x + k, 20, 21.0 * k).powf(1.6));
        for y in top as i32..h as i32 {
            let deep = (y as f32 - top) / k;
            let snow = (y as f32) < h * 0.335 + 2.5 * k * rnd((x / k) as i64, 24) - deep * 0.15 * k;
            let sunny = next > top;
            let col = if snow { if sunny { c(0xC9D0F2) } else { c(0x9098CC) } } else if sunny { c(0x3A3F78) } else { c(0x2E3266) };
            cv.set(px, y, mix(col, c(0xD98F86), dawn * 0.35));
        }
    }
    for px in 0..pw as i32 {
        let x = px as f32 + dir * gone * 0.20 + 9000.0;
        let cell = (x / k).floor() as i64;
        let top = h * (0.585 - 0.13 * ridge(x, 30, 30.0 * k)) - if rnd(cell, 33) > 0.5 { k } else { 0.0 };
        for y in top as i32..h as i32 {
            let shade = if (y as f32 - top) < 2.0 * k { c(0x2C4468) } else { c(0x1F3152) };
            cv.set(px, y, mix(shade, c(0x8A6A7A), dawn * 0.3));
        }
    }
    // Villages on the hills
    for i in 0..9i64 {
        let span = w + 40.0 * k;
        let lap = rnd(i, 41) * span - dir * gone * 0.20;
        let x = lap.rem_euclid(span) - 20.0 * k;
        let seed = i * 100 + (lap / span).floor() as i64;
        let y = h * lerp(0.715, 0.80, rnd(seed, 44)); // seen through the arches
        for j in 0..(2.0 + rnd(seed, 42) * 4.0) as i64 {
            let (hx, hy) = ((x + j as f32 * 5.0 * k) as i32, (y + rnd(seed + j, 43) * 5.0 * k) as i32);
            cv.rect(hx, hy, 4 * size, 3 * size, c(0x141C36));
            cv.rect(hx + size, hy - size, 2 * size, size, c(0x141C36));
            cv.rect(hx + size, hy + size, size, size, c(0xFFC766));
        }
    }

    // River, with the moon in it
    for y in water as i32..h as i32 { for px in 0..pw as i32 {
        let d = y as f32 - water;
        let base = mix(c(0x1B2A5A), c(0x0D1638), d / (h - water));
        let x = px as f32 + dir * gone * 0.75;
        let ripple = rnd((x / (5.0 * k)) as i64 + (y / size) as i64 * 531, 50 + cue.tick / 6);
        let near = (1.0 - (px as f32 - moon.0).abs() / (9.0 * k + d * 1.5)).max(0.0);
        let col = if ripple > 0.80 { mix(base, c(0x4A5FA8), 0.5) } else { base };
        cv.set(px, y, mix(mix(col, c(0xF4EFD2), if ripple > 0.45 { near * 0.8 } else { 0.0 }), c(0xF2A07A), dawn * 0.35));
    } }

    // Viaduct: stone deck on tall arches
    let arch = 30.0 * k;
    let (deck, spring) = (rail + 2.0 * k, rail + 13.0 * k);
    for px in 0..pw as i32 {
        let x = px as f32 + dir * gone * 0.75;
        let u = x.rem_euclid(arch) / arch * 2.0 - 1.0; // -1..1 across one arch
        let pier = u.abs() > 0.78;
        let crown = spring - 9.0 * k * (1.0 - (u / 0.78).powi(2)).max(0.0).sqrt() + 1.0;
        for y in deck as i32..h as i32 {
            let fy = y as f32;
            if !pier && fy > crown { continue; }
            if fy > water + 2.0 * k { continue; }
            let course = (fy / (2.0 * k)).floor() as i64;
            let block = ((x / (4.0 * k)) + if course % 2 == 0 { 0.5 } else { 0.0 }).floor() as i64;
            let mut col = scale(c(0x6A6890), 0.72 + 0.34 * rnd(block + course * 701, 51));
            if fy < deck + 2.0 * k { col = c(0x8E8CB4); }
            if !pier && fy > crown - 2.0 * k { col = c(0x55537A); }
            if pier && u > 0.78 && u < 0.86 { col = scale(col, 1.25); }
            if pier && u < -0.78 { col = scale(col, 0.75); }
            cv.set(px, y, mix(col, c(0xE0A090), dawn * 0.30));
        }
    }
    cv.rect(0, rail as i32 + size, pw as i32, size, c(0x2B2A40));

    train(&mut cv, w, rail, k, size, t, cue, dawn);

    // Pines rushing past in front
    for i in 0..8i64 {
        let span = w + 80.0 * k;
        let lap = i as f32 / 8.0 * span + rnd(i, 61) * 18.0 * k - dir * gone * 2.1;
        let x = lap.rem_euclid(span) - 40.0 * k;
        let seed = i * 100 + (lap / span).floor() as i64;
        let tall = k * lerp(15.0, 30.0, rnd(seed, 62));
        for j in 0..tall as i32 {
            let u = j as f32 / tall;
            let reach = (u * 7.5 + (j / size % 4) as f32 * 0.8) * k * (tall / (30.0 * k));
            for d in -(reach as i32)..=reach as i32 { cv.set(x as i32 + d, h as i32 - tall as i32 + j, c(0x070B1C)); }
        }
    }
    cv.into_buf(buf);
}

#[allow(clippy::too_many_arguments)]
fn train(cv: &mut Canvas, w: f32, rail: f32, k: f32, size: i32, t: f32, cue: &Cue, dawn: f32) {
    let back = cue.resting;
    let jolt = if (t * 1.6).fract() < 0.12 { size } else { 0 };
    let top = rail as i32 + size - 17 * size;
    // Where each carriage starts, then the engine. The middle one carries the time if there is one.
    let board = cue.clock.as_ref().map_or(33, |time| clock_w(time) + 11);
    let start = [0, 33, 33 + board, 66 + board];
    let front = start[3];
    let length = 36 + front;
    // x within the train, 0 at its tail; mirrored when running back
    let origin = (w * 0.5) as i32 - length * size / 2;
    let place = |u: i32, wide: i32| origin + if back { length - u - wide } else { u } * size;

    // Smoke trails from the funnel and thins out
    let funnel = place(front + 31, 1) as f32;
    let away = if back { 1.0 } else { -1.0 };
    for i in 0..34 {
        let age = i as f32 + (t * 5.0).fract();
        let id = i as i64 - (t * 5.0) as i64;
        let u = age / 34.0;
        let x = funnel + away * (age * 4.1 * k + 4.0 * k * rnd(id, 71) * (age / 4.0).min(1.0));
        let y = top as f32 - k * (1.0 + 15.0 * u.sqrt() + 3.0 * rnd(id, 72) * (age / 4.0).min(1.0));
        let r = k * (1.6 + 5.0 * u.sqrt()) * lerp(0.8, 1.2, rnd(id, 73));
        let col = mix(mix(c(0xE9E4F4), c(0x8A88B8), u), c(0xFFD9C0), dawn * 0.5);
        for yy in (y - r) as i32..=(y + r) as i32 { for xx in (x - r) as i32..=(x + r) as i32 {
            let d = ((xx as f32 - x).powi(2) + (yy as f32 - y).powi(2)).sqrt() / r;
            // Dither the edge and the tail so the puffs break up
            if d < 1.0 && rnd(xx as i64 / size as i64 + (yy / size) as i64 * 311 + id * 7, 74) > u * 0.75 + d * 0.35 {
                cv.blend(xx, yy, if yy as f32 > y + r * 0.2 { scale(col, 0.78) } else { col }, 0.80 - 0.45 * u);
            }
        } }
    }

    for car in 0..3i32 {
        let u0 = start[car as usize];
        if let (1, Some(time)) = (car, &cue.clock) {
            wagon(cv, time, place(u0, board - 1), top + 4 * size, board - 1, size, t, cue);
            continue;
        }
        let body = [c(0x24506B), c(0x7B2B38), c(0x24506B)][car as usize];
        let y = top + 4 * size + if car % 2 == 0 { jolt } else { 0 };
        let mut part = |du: i32, dy: i32, wide: i32, tall: i32, col: C| cv.rect(place(u0 + du, wide), y + dy * size, wide * size, tall * size, col);
        part(1, 0, 30, 1, c(0x39375A));
        part(0, 1, 32, 1, c(0x232136));
        part(0, 2, 32, 8, body);
        part(0, 3, 32, 1, c(0xE0B45A));
        part(0, 8, 32, 1, scale(body, 0.72));
        part(0, 9, 32, 1, c(0x191728));
        part(32, 8, 2, 1, c(0x191728));
        for i in 0..6 {
            let id = (car * 10 + i) as i64;
            let lit = rnd(id, 81) > 0.12;
            let glass = if lit { scale(c(0xFFD27A), 0.92 + 0.12 * wander(t * 0.5, 82 + id as u64)) } else { c(0x2B3050) };
            part(2 + i * 5, 4, 3, 3, glass);
            if lit && rnd(id, 83) > 0.45 {
                let nod = (wander(t * 0.25, 90 + id as u64) > 0.6) as i32;
                part(3 + i * 5 - nod, 5, 1, 1, c(0x5A3A30));
                part(3 + i * 5 - nod, 6, 2, 1, c(0x3A2838));
            }
        }
        // Window light on the stonework below
        for i in (0..6).filter(|i| rnd((car * 10 + i) as i64, 81) > 0.12) {
            let x = place(u0 + 2 + i * 5, 3);
            for d in 0..5 * size { for dx in 0..3 * size { cv.blend(x + dx, rail as i32 + 2 * size + d, c(0xFFC766), 0.30 - 0.055 * (d / size) as f32); } }
        }
    }
    let ex = place(front, 36);
    cv.sprite(ex, top, size, back, &ENGINE, |ch| Some(match ch {
        'k' => c(0x1B1A2E), 'r' => c(0x3E8A5E), 'R' => c(0x2A6B48), 'g' => c(0xE0B45A),
        'w' => c(0xFFB84A), 'y' => c(0xFFF6C8), _ => return None,
    }));
    // Headlight
    let lamp = (place(front + 35, 1) as f32, top as f32 + 8.0 * k);
    cv.glow(lamp.0, lamp.1, 12.0 * k, c(0xFFF0B0), 0.55 * (1.0 - dawn * 0.6));
    for d in 0..(60.0 * k) as i32 {
        let u = d as f32 / (60.0 * k);
        let half = k * (1.0 + 7.0 * u);
        for y in (lamp.1 - half * 0.5) as i32..=(lamp.1 + half) as i32 { cv.blend(lamp.0 as i32 - away as i32 * (d + 2 * size), y, c(0xFFF0B0), 0.26 * (1.0 - u)); }
    }
    // Wheels and the rod that joins them
    let spin = t * 7.0;
    let axle = rail + k - 2.0 * k;
    let mut wheel = |u: i32, r: f32, red: bool| {
        let x = place(u, 1) as f32 + 0.5 * k;
        cv.disc(x, axle + 2.0 * k - r, r, r, c(0x14121F));
        cv.disc(x, axle + 2.0 * k - r, r * 0.62, r * 0.62, if red { c(0xA83A3A) } else { c(0x6E6C8C) });
        let (s, co) = spin.sin_cos();
        cv.line((x - co * r * 0.7, axle + 2.0 * k - r - s * r * 0.7), (x + co * r * 0.7, axle + 2.0 * k - r + s * r * 0.7), c(0x14121F));
    };
    for car in 0..3 { for u in [4, 9, 22, 27] { if car != 1 || cue.clock.is_none() { wheel(start[car] + u, 1.9 * k, false); } } }
    if cue.clock.is_some() { for u in [4, 9, board - 11, board - 6] { wheel(start[1] + u, 1.9 * k, false); } }
    for u in [6, 14, 22] { wheel(front + u, 3.2 * k, true); }
    for u in [28, 32] { wheel(front + u, 1.9 * k, true); }
    let (s, co) = spin.sin_cos();
    let rod = |u: i32| (place(front + u, 1) as f32 + co * 1.6 * k, axle - 1.2 * k + s * 1.6 * k);
    for d in 0..size { let (a, b) = (rod(6), rod(22)); cv.line((a.0, a.1 + d as f32), (b.0, b.1 + d as f32), c(0xD8D6EC)); }
}

/// A flat wagon carrying the time in light bulbs.
#[allow(clippy::too_many_arguments)]
fn wagon(cv: &mut Canvas, time: &str, x: i32, y: i32, wide: i32, size: i32, t: f32, cue: &Cue) {
    let mut part = |dx: i32, dy: i32, w: i32, h: i32, col: C| cv.rect(x + dx * size, y + dy * size, w * size, h * size, col);
    part(0, 8, wide, 2, c(0x232136));
    part(0, 8, wide, 1, c(0xE0B45A));
    for dx in [3, wide - 5] { part(dx, 5, 2, 3, c(0x39375A)); }
    part(1, -9, wide - 2, 15, c(0x7B2B38));
    part(1, -9, wide - 2, 1, c(0xE0B45A));
    part(1, 5, wide - 2, 1, c(0x4E1C28));
    part(2, -8, wide - 4, 13, c(0x1A1426));
    // Bulbs chasing round the frame
    for i in 0..wide / 3 { for (n, dy) in [(0, -9), (1, 5)] {
        if (i + n + (t * 3.0) as i32) % 3 == 0 && !cue.paused { part(2 + i * 3, dy, 1, 1, c(0xFFF2C0)); }
    } }
    cv.glow(x as f32 + wide as f32 * 0.5 * size as f32, y as f32 - 1.5 * size as f32, 27.0 * size as f32, c(0xFFB040), 0.22 * cue.lit());
    let mut dx = (wide - clock_w(time)) / 2;
    for ch in time.chars() {
        cv.digit(x + dx * size, y - 7 * size, size, ch, |i, j| (if (i + j) % 2 == 0 { c(0xFFE08A) } else { c(0xFFC450) }, cue.lit()));
        dx += glyph_w(ch) + 1;
    }
}
