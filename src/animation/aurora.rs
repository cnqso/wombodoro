//! Northern lights over a frozen lake. They start as a faint glow and build through a focus
//! session; on breaks someone comes out of the cabin with the dog to watch them fade.

use super::{Cue, PixBuf, kit::*};

const CABIN: [&str; 17] = [
    "................CCCC......",
    ".................cc.......",
    "...........ss....cc.......",
    ".........ssssss..cc.......",
    ".......ssssssssss.c.......",
    ".....ssssrrrrrrssss.......",
    "...ssssrrbbbbbbrrssss.....",
    ".ssssrrbbbbyybbbbrrssss...",
    "sssrrbbbbbbyybbbbbbrrsss..",
    "..rbbbbbbbbbbbbbbbbbbr....",
    "..bBBBBBBBBBBBBBBBBBBb....",
    "..bbyyyybbbddddbbyyyyb....",
    "..bByyyyBBBddddBByyyyB....",
    "..bbyyyybbbddddbbyyyyb....",
    "..bByyyyBBBddgdBByyyyB....",
    "..bbbbbbbbbddddbbbbbbb....",
    "..BBBBBBBBBddddBBBBBBB....",
];
const FOLK: [&str; 9] = [".rr........", ".rr........", ".pp........", "jjjj.......", "jjjj....o.o", "jjjj.o..ooo", ".bb..ooooo.", ".bb..ooooo.", ".bb..o.o.o."];

pub(super) fn fill_aurora(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let power = lerp(0.22, 1.0, ease(0.0, 0.9, journey(cue)));
    let shore = h * 0.64;

    cv.fill(|px, py| {
        let v = band(py as f32 / shore, 10.0, px / size, py / size);
        let col = ramp(&[c(0x050818), c(0x0A1230), c(0x13224C), c(0x1F3A66)], v);
        let id = px as i64 + py as i64 * 4099;
        if rnd(id, 1) > 0.988 { return mix(col, c(0xFFFFFF), 0.2 + 0.65 * wander(t * 0.8, id as u64 % 97 + 300)); }
        col
    });

    // Curtains: each column of sky carries a ray that rises from a drifting, folded hem
    let tints = [c(0xD8FFD0), c(0x5CFFA0), c(0x2CE0A0), c(0x22A8B8), c(0x5A64E0), c(0x9A44D0)];
    for curtain in 0..3u64 {
        let i = curtain as f32;
        let strength = power * [1.0, 0.80, 0.62][curtain as usize] * ease(i * 0.22, i * 0.22 + 0.30, power);
        if strength <= 0.01 { continue; }
        for col in 0..=cv.w / size {
            let x = col as f32;
            let slow = t * 0.10;
            // Folds bunch the rays up where the curtain turns away from us
            let fold = (x / (21.0 + 6.0 * i) + i * 2.0 + slow * 0.8 + 1.3 * (x / 47.0 - slow * 0.5 + i).sin()).sin();
            let hem = h / k * (0.50 - 0.115 * i) + 5.5 * fold + 8.0 * (noise(x / 40.0 + slow * 0.4, i * 7.0, 10) - 0.5);
            let ray = noise(x / 1.7 + i * 50.0, t * 0.55, 11 + curtain) * 0.55 + noise(x / 6.0 - slow * 2.0, t * 0.25, 14 + curtain) * 0.45;
            let patch = ease(0.22, 0.62, noise(x / 33.0 - slow * 0.7, i * 3.0 + t * 0.035, 17));
            let tall = h / k * (0.20 + 0.36 * ray) * (0.75 + 0.35 * power);
            let glow = strength * patch * (0.35 + 0.85 * ray) * (1.0 + 0.35 * fold.abs());
            for j in 0..tall as i32 {
                let v = j as f32 / tall;
                let a = glow * (1.0 - v).powf(1.35) * if j == 0 { 0.65 } else { 1.0 };
                let py = (hem * k) as i32 - j * size;
                let a = band(a.min(1.0) * 0.92, 9.0, col, py.div_euclid(size));
                if a <= 0.0 { continue; }
                let tint = ramp(&tints, (v * 1.15).min(1.0));
                for dy in 0..size { for dx in 0..size { cv.blend(col * size + dx, py + dy, tint, a); } }
            }
        }
    }

    // Drawn before the land, so the lake mirrors it
    if let Some(time) = &cue.clock {
        let x = (w * 0.5) as i32 - clock_w(time) * size / 2;
        cv.clock(x, (h * 0.10) as i32, size, time, (c(0x061020), 0.55 * cue.lit()), |_, j| (mix(c(0xFFFFFF), c(0xB4FFDC), j as f32 / 10.0), 0.95 * cue.lit()));
    }

    // Two ranges of snowy mountains, tinted by the light above
    let wash = mix(c(0x8FA8D8), c(0x8FF0D0), power * 0.55);
    for (n, (base, tall, wide)) in [(0.60, 0.25, 25.0), (0.645, 0.15, 15.0)].into_iter().enumerate() {
        let top = |x: f32| {
            let p = noise(x / wide, 3.0, 30 + n as u64);
            h * (base - tall * (1.0 - (2.0 * p - 1.0).abs()).powf(1.5)) - 2.0 * k * noise(x / 3.0, 0.0, 33)
        };
        for px in 0..cv.w {
            let x = (px / size) as f32 + 200.0;
            let y0 = top(x);
            let lit = top(x + 1.0) < y0; // faces left, towards the brighter sky
            for py in y0 as i32..=shore as i32 {
                let d = (py as f32 - y0) / k;
                let streak = noise(x / 2.2 + d * if lit { 0.35 } else { -0.35 }, d / 5.0, 36);
                let snowy = streak > 0.16 + d * 0.030;
                let col = if snowy { scale(wash, if lit { 0.78 } else { 0.50 }) } else { scale(c(0x2C3A62), if lit { 0.95 } else { 0.72 }) };
                cv.set(px, py, mix(col, c(0x1F3A66), if n == 0 { 0.38 } else { 0.12 }));
            }
        }
    }
    // Forest along the far shore
    for i in 0..(w / (3.4 * k)) as i64 {
        let x = i as f32 * 3.4 * k + 2.0 * k * rnd(i, 40);
        let tall = lerp(4.0, 10.0, noise(i as f32 / 4.0, 0.0, 41)) as i32;
        for j in 0..tall { let r = j * 2 / 5; cv.rect(x as i32 - r * size, shore as i32 - (tall - j) * size, (2 * r + 1) * size, size, c(0x101F36)); }
    }

    // Frozen lake
    cv.reflect(shore as i32, 1.7, 0.74, c(0x16284C), 0.22, |x, d| 1.6 * k * (noise(x as f32 / k / 11.0, d as f32 / k * 0.8, 45) - 0.5) * (1.0 + d as f32 / k * 0.06));
    for py in shore as i32..cv.h { for px in 0..cv.w {
        let d = (py as f32 - shore) / k;
        let x = (px as f32 - w * 0.5) / k / (0.5 + d * 0.045);
        if rough(x / 13.0, d / 2.6, 46) > 0.66 { cv.blend(px, py, scale(wash, 0.62), 0.62); }
        else if (noise(x / 9.0, d / 4.0, 48) - 0.5).abs() < 0.012 { cv.blend(px, py, c(0xB8E8F0), 0.35); }
    } }

    // Near bank
    let bank = |x: f32| h * 0.865 - 3.0 * k * (x / w * 5.0 + 0.6).sin() - 2.0 * k * noise(x / k / 15.0, 0.0, 50);
    for px in 0..cv.w {
        let y0 = bank(px as f32);
        for py in y0 as i32..cv.h {
            let d = (py as f32 - y0) / k;
            let drift = noise(px as f32 / k / 17.0, d / 3.2, 51);
            let col = scale(wash, if d < 1.0 { 0.98 } else { 0.62 + 0.22 * band(drift, 3.0, px / size, py / size) - d * 0.010 });
            cv.set(px, py, mix(col, c(0x3A4A86), 0.22));
        }
    }
    for (i, fx) in [0.03, 0.10, 0.185, 0.27, 0.80, 0.885, 0.96].into_iter().enumerate() {
        let x = w * fx;
        cv.pine(x, bank(x) + k * (2.0 + 5.0 * rnd(i as i64, 55)), k * lerp(19.0, 38.0, rnd(i as i64, 56)), size, c(0x0F2230), Some(scale(wash, 0.86)));
    }
    cabin(&mut cv, w, &bank, k, size, t, cue, wash);

    for i in 0..(w * h / (260.0 * k * k)) as i64 {
        let near = rnd(i, 70);
        let fall = t * lerp(2.0, 5.5, near) + rnd(i, 71) * h / k;
        let x = rnd(i, 72) * w + 3.0 * k * (t * 0.5 + i as f32).sin();
        cv.blend(x as i32, ((fall * k) % h) as i32, c(0xF0F8FF), lerp(0.30, 0.85, near));
    }
    cv.into_buf(buf);
}

#[allow(clippy::too_many_arguments)]
fn cabin(cv: &mut Canvas, w: f32, bank: &impl Fn(f32) -> f32, k: f32, size: i32, t: f32, cue: &Cue, wash: C) {
    let x = w * 0.60;
    let foot = bank(x + 12.0 * k) + 4.0 * k;
    let (left, top) = (x as i32, foot as i32 - 17 * size);
    for i in 0..26 {
        let u = (i as f32 + (t * 1.6).fract()) / 26.0;
        let id = i as i64 - (t * 1.6) as i64;
        let (sx, sy) = (x + 18.0 * k + (u * u * 22.0 + 3.0 * u.sqrt() * u * (u * 8.0 - t * 0.4).sin()) * k, top as f32 - u * 30.0 * k);
        let r = k * (0.9 + 3.0 * u);
        for py in (sy - r) as i32..=(sy + r) as i32 { for px in (sx - r) as i32..=(sx + r) as i32 {
            if (px as f32 - sx).powi(2) + (py as f32 - sy).powi(2) < r * r && rnd((px / size + py / size * 211) as i64 + id * 5, 60) > u * 0.8 { cv.blend(px, py, c(0x9AACD0), 0.42 * (1.0 - u)); }
        } }
    }
    let flick = 0.93 + 0.10 * wander(t * 2.0, 61);
    let open = cue.resting;
    cv.sprite(left, top, size, false, &CABIN, |ch| Some(match ch {
        's' => scale(wash, 1.02), 'r' => c(0x3A2430), 'b' => c(0x7A4A34), 'B' => c(0x623826), 'c' => c(0x9A8488), 'C' => c(0xD2C2C0),
        'y' => scale(c(0xFFC04A), flick), 'd' | 'g' if open => scale(c(0xFFD070), flick), 'd' => c(0x8A3A30), 'g' => c(0xE8C060), _ => return None,
    }));
    for (dx, wide) in [(4, 4), (17, 4)] { cv.rect(left + dx * size + wide * size / 2, top + 11 * size, 1.max(size / 2), 4 * size, c(0x623826)); }
    for (gx, gy) in [(6.0, 13.0), (19.0, 13.0)] { cv.glow(x + gx * k, top as f32 + gy * k, 11.0 * k, c(0xFFA03A), 0.30 * flick); }
    // Warm light on the snow from the windows, and the door when it is open
    for (dx, wide, on) in [(4, 4, true), (11, 4, open), (17, 4, true)] {
        if !on { continue; }
        for j in 0..6 { for i in 0..(wide + j) * size { cv.blend(left + dx * size + i - j * size / 2, foot as i32 + j * size, c(0xFFB850), 0.40 - 0.06 * j as f32); if size > 1 { cv.blend(left + dx * size + i - j * size / 2, foot as i32 + j * size + 1, c(0xFFB850), 0.40 - 0.06 * j as f32); } } }
    }
    if open {
        let wag = ((t * 4.0) as i32 % 2) * size;
        let (fx, fy) = (left - 15 * size, foot as i32 - 5 * size);
        cv.sprite(fx, fy, size, false, &FOLK, |ch| Some(match ch { 'r' => c(0xD84A44), 'p' => c(0xE8B48C), 'j' => c(0x3A5AA0), 'b' => c(0x2A2438), 'o' => c(0xC88A4A), _ => return None }));
        cv.rect(fx + 4 * size, fy + 5 * size - wag, size, size, c(0xC88A4A));
    }
}
