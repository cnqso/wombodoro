//! A lake below the mountains. The sun sets as your session runs; on breaks there is a tent,
//! a campfire and fireflies, and the night slowly pales.

use super::{Cue, PixBuf, kit::*};

const CAMPER: [&str; 9] = ["..hhh...", "..hhh...", "..pp....", ".jjjj...", ".jjjjj..", ".jjjjpp.", ".bbbbbb.", "bbb..bb.", "......b."];
const DOG: [&str; 7] = [".......d.", "......ddd", "d....dddk", ".d..dddd.", "..ddddd..", "..dddddd.", "..dd..dd."];

pub(super) fn fill_sunset(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let shore = h * 0.58;
    // 0 is golden hour, 1 is just after dark; breaks stay in the night and drift towards dawn
    let late = if cue.resting { 1.0 } else { cue.progress };
    let dawn = if cue.resting { ease(0.45, 1.0, cue.progress) } else { 0.0 };
    let night = if cue.resting { 1.0 } else { ease(0.80, 1.0, late) };

    let gold = [c(0x5A8AC4), c(0xA8B4CC), c(0xF6CC90), c(0xFFE6A0)];
    let fire = [c(0x3E2C6E), c(0xA83E78), c(0xF2643E), c(0xFFC24E)];
    let dusk = [c(0x0E1034), c(0x241C54), c(0x5A2E6A), c(0xA84A68)];
    let deep = [c(0x070A20), c(0x0C1436), c(0x14224E), c(0x243866)];
    let pale = [c(0x1E2A5C), c(0x4A4A88), c(0xB0708C), c(0xF2B090)];
    let sky = |v: f32| {
        let day = if late < 0.5 { mix(ramp(&gold, v), ramp(&fire, v), ease(0.0, 0.5, late)) } else { mix(ramp(&fire, v), ramp(&dusk, v), ease(0.5, 0.95, late)) };
        mix(mix(day, ramp(&deep, v), if cue.resting { 1.0 } else { 0.0 }), ramp(&pale, v), dawn)
    };
    let sun = (w * 0.56, lerp(h * 0.17, shore + 8.0 * k, (late / 0.86).min(1.2)));
    let glow = (1.0 - ease(0.80, 1.0, late)) * !cue.resting as i32 as f32;

    cv.fill(|px, py| {
        let v = band(py as f32 / shore, 12.0, px / size, py / size);
        let mut col = sky(v);
        let id = px as i64 + py as i64 * 4099;
        if night > 0.0 && rnd(id, 1) > 0.989 { col = mix(col, c(0xFFFFFF), night * (1.0 - dawn) * (0.25 + 0.65 * wander(t * 0.7, id as u64 % 93 + 300))); }
        // Streaks of cloud, burning from below
        let x = px as f32 / k + t * 0.30;
        let at = |y: f32| rough(x / 38.0, y / 3.6, 3) - 0.34 * (y * k / shore - 0.50).abs();
        let y = py as f32 / k;
        if at(y) > 0.50 {
            let under = at(y + 1.3) < 0.50;
            let body = mix(sky((v - 0.28).max(0.0)), c(0x2A2048), 0.20);
            col = mix(col, if under { mix(sky(0.98), c(0xFFF2C0), 0.45 * glow) } else { body }, 0.80);
        }
        col
    });
    if glow > 0.0 {
        let hot = mix(c(0xFFD890), c(0xFF6A30), late);
        cv.glow(sun.0, sun.1, 46.0 * k, hot, 0.40 * glow);
        cv.disc(sun.0, sun.1, 9.0 * k, 9.0 * k, mix(c(0xFFFBE0), c(0xFFC060), late));
    }
    if cue.resting {
        let (mx, my) = (w * lerp(0.62, 0.76, cue.progress), h * 0.16);
        cv.glow(mx, my, 24.0 * k, c(0xA8BCFF), 0.30 * (1.0 - dawn));
        cv.disc(mx, my, 6.0 * k, 6.0 * k, mix(c(0xF4F0DC), c(0xE8C8C8), dawn));
        for (dx, dy, r) in [(-2.0, -1.0, 1.6), (1.6, 1.8, 1.8)] { cv.disc(mx + dx * k, my + dy * k, r * k, r * k, c(0xD0CCC0)); }
    } else if late < 0.75 { birds(&mut cv, w, h, k, size, t); }

    if let Some(time) = &cue.clock {
        let x = (w * 0.24) as i32 - clock_w(time) * size / 2;
        let edge = mix(mix(c(0x6A5A86), c(0x2E1646), ease(0.0, 0.5, late)), c(0x060818), night);
        let (top, bottom) = (mix(c(0xFFFDEE), c(0xE8ECFF), night), mix(mix(c(0xFFE8AE), c(0xFFAE70), late), c(0x9FB2E6), night));
        cv.clock(x, (h * 0.09) as i32, size, time, (edge, 0.45 * cue.lit()), |_, j| (mix(top, bottom, j as f32 / 10.0), 0.95 * cue.lit()));
    }

    // Ranges of mountains; each nearer one is darker and crisper
    for (n, (base, tall, wide, haze)) in [(0.555, 0.30, 31.0, 0.62), (0.575, 0.21, 22.0, 0.38), (0.585, 0.11, 13.0, 0.14)].into_iter().enumerate() {
        let top = |x: f32| {
            let p = noise(x / wide + n as f32 * 17.0, 2.0, 10 + n as u64);
            let valley = 1.0 - 0.72 * (-((x * k - sun.0) / (25.0 * k)).powi(2)).exp();
            h * (base - tall * valley * (1.0 - (2.0 * p - 1.0).abs()).powf(1.25)) - 2.2 * k * noise(x / 3.4, 0.0, 14)
        };
        let dark = mix(c(0x2A1C48), c(0x0A0E26), night);
        for px in 0..cv.w {
            let x = (px / size) as f32;
            let y0 = top(x);
            let facing = (top(x + 1.0) - y0) * (sun.0 - px as f32).signum() > 0.0;
            for py in y0 as i32..=shore as i32 {
                let d = (py as f32 - y0) / k;
                let body = mix(dark, sky(0.92), haze);
                let ridge = facing && noise(x / 2.4 + d * 0.3, d / 6.0, 15) > 0.42 + d * 0.02;
                let mist = ease(0.35, 1.0, (py as f32 - y0) / (shore - y0 + 1.0)) * 0.30;
                cv.set(px, py, mix(if d < 1.0 && facing { mix(body, sky(1.0), 0.45) } else if ridge { scale(body, 1.22) } else { body }, sky(1.0), mist));
            }
        }
    }
    for i in 0..(w / (2.6 * k)) as i64 {
        let tall = (3.0 + 6.0 * noise(i as f32 / 6.0, 0.0, 16) + 2.0 * rnd(i, 17)) as i32;
        let x = (i as f32 * 2.6 * k) as i32;
        for j in 0..tall { let r = j * 2 / 5; cv.rect(x - r * size, shore as i32 - (tall - j) * size, (2 * r + 1) * size, size, mix(c(0x1C1434), c(0x080C20), night)); }
    }

    // The lake
    cv.reflect(shore as i32, 1.25, 0.82, sky(0.45), 0.14, |x, d| {
        let row = (d / size) as f32;
        k * ((row * 1.1 - t * 1.6).sin() * (0.3 + row * 0.055) + (noise(x as f32 / k / 9.0, row * 0.9 + t * 0.5, 20) - 0.5) * (0.8 + row * 0.10))
    });
    let bright = if cue.resting { c(0xD8E0FF) } else { mix(c(0xFFF0B0), c(0xFF8A48), late) };
    let light_x = if cue.resting { w * lerp(0.62, 0.76, cue.progress) } else { sun.0 };
    for py in shore as i32..cv.h { for px in 0..cv.w {
        let row = (py - shore as i32) / size;
        let dash = rnd(((px as f32 / k + t * (0.6 + row as f32 * 0.05) * if row % 2 == 0 { 1.0 } else { -1.0 }) / (3.0 + row as f32 * 0.35)) as i64 + row as i64 * 733, 21);
        let path = (px as f32 - light_x).abs() / k < 2.5 + row as f32 * 0.42 + 3.0 * rnd(row as i64 + cue.tick as i64 / 4 * 19, 22);
        if path && dash > 0.42 { cv.blend(px, py, bright, 0.78 * if cue.resting { 1.0 - dawn * 0.5 } else { glow.max(0.15) }); }
        else if dash > 0.90 { cv.blend(px, py, sky(0.9), 0.35); }
    } }

    // Grassy rise in front, with somebody enjoying the view
    let turf = |x: f32| h * 0.895 - 7.0 * k * (-((x - w * 0.20) / (36.0 * k)).powi(2)).exp() - 2.0 * k * (x / w * 7.0).sin();
    let grass = mix(mix(c(0x4A5A34), c(0x3A2A38), ease(0.0, 0.6, late)), c(0x101A26), night);
    let rim = mix(c(0xE8C860), c(0xD8603E), ease(0.0, 0.6, late));
    for px in 0..cv.w {
        let y0 = turf(px as f32);
        for py in y0 as i32..cv.h {
            let d = (py as f32 - y0) / k;
            cv.set(px, py, scale(grass, (1.10 - d * 0.035) * (0.88 + 0.24 * rnd((px / size) as i64 + (py / size) as i64 * 607, 25))));
        }
        if px % size == 0 {
            let a = px / size;
            let blade = (2.0 + 5.0 * rnd(a as i64, 26).powi(2)) as i32;
            let lean = (1.3 * (t * 1.1 + a as f32 * 0.12).sin() + 0.6 * (t * 2.3 + a as f32 * 0.5).sin()).round() as i32;
            for j in 0..blade { cv.rect((a + lean * j / 4) * size, y0 as i32 - j * size, size, size, if j == blade - 1 { mix(grass, rim, 0.72 * glow) } else { grass }); }
        }
    }
    camp(&mut cv, w, &turf, k, size, t, cue, night, glow, rim);
    if night > 0.2 {
        for i in 0..(w / (7.0 * k)) as i64 {
            let x = w * rnd(i, 30) + 9.0 * k * (t * 0.22 + i as f32 * 1.7).sin();
            let y = h * lerp(0.70, 0.95, rnd(i, 31)) + 4.0 * k * (t * 0.31 + i as f32).sin();
            let pulse = (t * 1.1 + rnd(i, 32) * 9.0).sin().max(0.0).powi(2) * night;
            if pulse > 0.1 { cv.glow(x, y, 4.0 * k, c(0xB8E850), 0.42 * pulse); cv.rect(x as i32, y as i32, size, size, mix(c(0x6A8A3A), c(0xF2FFA0), pulse)); }
        }
    }
    cv.into_buf(buf);
}

#[allow(clippy::too_many_arguments)]
fn camp(cv: &mut Canvas, w: f32, turf: &impl Fn(f32) -> f32, k: f32, size: i32, t: f32, cue: &Cue, night: f32, glow: f32, rim: C) {
    let fur = |col: C| mix(col, scale(col, 0.42), night * if cue.resting { 0.35 } else { 1.0 });
    let sit = w * if cue.resting { 0.29 } else { 0.17 };
    let y = turf(sit + 4.0 * k) as i32 - 7 * size;
    if cue.resting {
        // Tent, lit from within
        let tx = (w * 0.02) as i32;
        let base = turf(tx as f32 + 12.0 * k) as i32 + 2 * size;
        for j in 0..15 { for i in -(j + 1i32)..=j + 1 {
            let flap = i.abs() <= j / 4;
            let col = if flap { c(0xFFD888) } else if i < 0 { c(0xE89A48) } else { c(0xC8743A) };
            cv.rect(tx + (12 + i) * size, base - (15 - j) * size, size, size, if i.abs() == j + 1 { scale(col, 0.6) } else { col });
        } }
        cv.glow(tx as f32 + 12.0 * k, base as f32 - 6.0 * k, 17.0 * k, c(0xFFB050), 0.30);
        let fx = sit + 18.0 * k;
        let fy = turf(fx) as i32 + size;
        let flick = 0.85 + 0.3 * wander(t * 4.0, 40);
        cv.glow(fx, fy as f32 - 3.0 * k, 34.0 * k, c(0xFF8A38), 0.46 * flick);
        for i in -4..=4i32 {
            let tall = ((1.0 - (i as f32 / 4.6).powi(2)) * (4.0 + 8.0 * noise(i as f32 / 2.2, t * 2.6, 41))) as i32;
            for j in 0..tall { let u = j as f32 / tall as f32 + i.abs() as f32 * 0.09; cv.rect(fx as i32 + i * size, fy - (j + 2) * size, size, size, if u < 0.35 { c(0xFFF2A8) } else if u < 0.65 { c(0xFFB838) } else if u < 0.9 { c(0xF2702A) } else { c(0xC83A24) }); }
        }
        for i in -5..=5i32 { cv.rect(fx as i32 + i * size, fy - size + (i.abs() > 3) as i32 * size, size, size, if i % 3 == 0 { c(0xF2602A) } else { c(0x4A2A22) }); }
        for i in 0..7i64 {
            let life = t * 0.5 + rnd(i, 42) * 5.0;
            let (n, u) = (life as i64, life.fract());
            cv.blend((fx + (rnd(i + n * 30, 43) - 0.5) * 9.0 * k + 3.0 * k * (u * 6.0).sin()) as i32, fy - ((6.0 + u * 24.0) * k) as i32, c(0xFFC050), 1.0 - u);
        }
    }
    cv.sprite(sit as i32, y, size, false, &CAMPER, |ch| Some(fur(match ch { 'h' => c(0x5A3428), 'p' => c(0xE0A888), 'j' => c(0xC84A4A), 'b' => c(0x3A4468), _ => return None })));
    let wag = ((t * if cue.resting { 4.0 } else { 1.3 }) as i32 % 2) * size;
    let dx = sit as i32 - 12 * size;
    let dy = turf(sit - 8.0 * k) as i32 - 6 * size;
    cv.sprite(dx, dy, size, false, &DOG, |ch| Some(fur(match ch { 'd' => c(0xD8A060), 'k' => c(0x2A1C20), _ => return None })));
    cv.rect(dx, dy + 2 * size - wag, size, size, fur(c(0xD8A060)));
    // Last light along their edges
    for (ox, oy) in [(4, 0), (4, 1), (4, 3), (5, 4), (6, 5)] { cv.blend(sit as i32 + ox * size, y + oy * size, rim, 0.8 * glow); }
}

fn birds(cv: &mut Canvas, w: f32, h: f32, k: f32, size: i32, t: f32) {
    let lead = (t * 2.6 * k).rem_euclid(w + 90.0 * k) - 45.0 * k;
    for i in 0..7i32 {
        let side = if i % 2 == 0 { 1 } else { -1 };
        let n = (i + 1) / 2;
        let (x, y) = (lead - n as f32 * 6.0 * k, h * 0.20 + side as f32 * n as f32 * 2.6 * k + 1.5 * k * (t * 0.4).sin());
        let wing = [-1, 0, 1, 0][((t * 3.5) as i32 + i) as usize % 4];
        for (dx, dy) in [(-2, wing), (-1, wing.min(0)), (0, 0), (1, wing.min(0)), (2, wing)] { cv.rect(x as i32 + dx * size, y as i32 + dy * size, size, size, c(0x2A1C3E)); }
    }
}
