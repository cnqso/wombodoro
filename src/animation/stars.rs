//! A rocket crosses deep space. The planet ahead grows for as long as you focus; on breaks
//! you have landed on its moon. A saucer passes by now and then, rarely alone.

use super::{Cue, PixBuf, kit::*};

const ROCKET: [&str; 15] = [
    "..rrr.................", "..rrrr................", "...rrrr...............", "...rrrrr..............", "....wwwwwwwwwwwr......", "..kwwwwwwwwwwwwwrr....", ".kkwwwwwwbbbwwwwrrrr..",
    ".kkwwwwwwbBbwwwwrrrrrr", ".kkWWWWWWbbbWWWWRRRR..", "..kWWWWWWWWWWWWWRR....", "....WWWWWWWWWWWR......", "...RRRRR..............", "...RRRR...............", "..RRRR................", "..RRR.................",
];
const LANDED: [&str; 22] = [
    ".....r.....", ".....r.....", "....rrr....", "....rrr....", "...rrrrr...", "...wwwWW...", "..wwwwWWW..", "..wwbbbWW..", "..wwbBbWW..", "..wwbbbWW..", "..wwwwWWW..",
    "..wwwwWWW..", "..wwwwWWW..", "..wwwwWWW..", ".rwwwwWWWR.", ".rwwwwWWWR.", "rrwwwwWWWRR", "rrrwwwWWRRR", "rr..kkk..RR", "r...kkk...R", "r.........R", "r.........R",
];
const ASTRONAUT: [&str; 11] = ["..www...", ".wwwww..", ".wyyyyw.", ".wyyYyw.", ".wwwwww.", "..wwwwg.", "gwwWwwg.", "gwwwww..", ".wwwwwww", ".wwwwwgg", "........"];
const SAUCER: [&str; 8] = ["......bbbb......", ".....bBbbbb.....", "....bBbggbbb....", "..ssssssssssss..", "ssSSSSSSSSSSSSss", "dlddlddlddlddldd", "..dddddddddddd..", "......yyyy......"];
const COW: [&str; 8] = ["...........h.", "o.wwwwwwwwwww", "o.wkkwwwwkwew", "owwkkkwwwwwpp", ".wwwkwwkkwwpp", ".wwwwwwkkww..", ".w.w....w.w..", ".k.k....k.k.."];

pub(super) fn fill_stars(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let cruise = if cue.resting { 0.0 } else { 1.0 };

    cv.fill(|px, py| {
        let (x, y) = (px as f32 / k, py as f32 / k);
        // A river of gas across the sky, in a few flat colours
        let drift = x + t * 0.25 * cruise;
        let river = 1.0 - ((y - h / k * 0.46 + (drift - w / k * 0.5) * 0.22) / (h / k * 0.42)).abs();
        let gas = rough(drift / 25.0 + noise(drift / 14.0, y / 10.0, 6) * 1.4, y / 16.0, 4) * 0.75 + river * 0.45;
        let v = band(((gas - 0.50) * 1.9).clamp(0.0, 1.0), 7.0, px / size, py / size);
        ramp(&[c(0x070818), c(0x15123A), c(0x36205E), c(0x6A2E78), c(0xA84A80)], v)
    });
    // Stars at three depths. While the rocket flies, the nearest smear into short streaks.
    for (layer, count, speed) in [(0i64, 1.3, 0.35), (1, 0.45, 2.4), (2, 0.14, 9.0)] {
        for i in 0..(w / k * count) as i64 {
            let id = i + layer * 4000;
            let span = w / k + 12.0;
            let run = rnd(id, 10) * span - t * speed * cruise;
            let x = run.rem_euclid(span) - 6.0;
            let y = rnd(id + (run / span).floor() as i64 * 131, 11) * h / k;
            let twinkle = 0.45 + 0.55 * wander(t * 0.9, 1000 + id as u64);
            let col = scale([c(0xFFFFFF), c(0xAEC8FF), c(0xFFD8A8)][(id % 3) as usize], lerp(0.45, 1.0, layer as f32 / 2.0) * twinkle.max(0.5 * layer as f32));
            let long = if cruise > 0.0 { 1 + layer as i32 * 2 - (layer == 1) as i32 } else { 1 };
            for j in 0..long { cv.rect((x * k) as i32 + j * size, (y * k) as i32, size, size, scale(col, 1.0 - 0.28 * j as f32)); }
        }
    }
    if rnd((t / 11.0) as i64, 12) > 0.4 {
        let u = (t / 11.0).fract() * 11.0 / 0.9;
        if u < 1.0 {
            let n = (t / 11.0) as i64;
            let (x, y) = (w * lerp(0.35, 0.95, rnd(n, 13)) - u * 45.0 * k, h * 0.35 * rnd(n, 14) + u * 18.0 * k);
            for j in 0..9 { cv.blend((x + j as f32 * 2.0 * k) as i32, (y - j as f32 * 0.8 * k) as i32, c(0xFFFFFF), (1.0 - j as f32 / 9.0) * (1.0 - u)); }
        }
    }

    if let Some(time) = &cue.clock {
        // A constellation: every point a star with its own twinkle
        let (x, y) = ((w * 0.36) as i32 - clock_w(time) * size / 2, (h * 0.20) as i32);
        cv.glow(w * 0.36, h * 0.20 + 5.5 * k, 27.0 * k, c(0x5A6AD8), 0.16 * cue.lit());
        cv.clock(x, y, size, time, (c(0x05061A), 0.50 * cue.lit()), |i, j| {
            let id = (i + j * 60) as i64;
            let shine = 0.82 + 0.22 * wander(t * 1.4 + rnd(id, 50) * 20.0, 51);
            (scale(if rnd(id, 52) > 0.9 { c(0xFFE6BC) } else { c(0xDCE6FF) }, shine), cue.lit())
        });
    }

    if cue.resting {
        // Seen from its moon, the planet slowly sets
        planet(&mut cv, w * 0.70, h * lerp(0.34, 0.50, cue.progress), 23.0 * k, k, size, t);
        surface(&mut cv, w, h, k, size, t);
    } else {
        let near = ease(0.0, 1.0, cue.progress);
        planet(&mut cv, w * lerp(0.86, 0.80, near), h * lerp(0.32, 0.46, near), k * lerp(3.0, 29.0, near.powf(1.3)), k, size, t);
        rocket(&mut cv, w, h, k, size, t);
    }
    saucer(&mut cv, w, h, k, size, t);
    cv.into_buf(buf);
}

fn planet(cv: &mut Canvas, cx: f32, cy: f32, r: f32, k: f32, size: i32, t: f32) {
    let tones = [c(0x3A2858), c(0x7A3E68), c(0xC8645E), c(0xF09A62), c(0xFFD08A), c(0xFFF0C0)];
    let ring = |cv: &mut Canvas, front: bool| {
        for py in (cy - r) as i32..=(cy + r) as i32 { for px in (cx - 2.3 * r) as i32..=(cx + 2.3 * r) as i32 {
            let (x, y) = ((px as f32 + 0.5 - cx) / r, (py as f32 + 0.5 - cy) / r);
            let (u, v) = (x * 0.966 + y * 0.259, (y * 0.966 - x * 0.259) / 0.23);
            if (v > 0.0) != front { continue; }
            let d = (u * u + v * v).sqrt();
            if !(1.35..2.15).contains(&d) || (1.74..1.82).contains(&d) { continue; }
            let groove = noise(d * 16.0, 1.0, 20);
            let dark = !front && u > 0.15 && u < 1.5;
            cv.blend(px, py, scale(mix(c(0xB07A80), c(0xFFE2B0), (groove * 4.0).floor() / 3.0), if dark { 0.35 } else { 1.0 }), 0.88);
        } }
    };
    ring(cv, false);
    cv.glow(cx, cy, r * 1.5, c(0xFF9A70), 0.16);
    for py in (cy - r) as i32 - 1..=(cy + r) as i32 + 1 { for px in (cx - r) as i32 - 1..=(cx + r) as i32 + 1 {
        let (x, y) = ((px as f32 + 0.5 - cx) / r, (py as f32 + 0.5 - cy) / r);
        let d = x * x + y * y;
        if d > 1.0 { continue; }
        let z = (1.0 - d).sqrt();
        let (u, v) = (x * 0.966 + y * 0.259, y * 0.966 - x * 0.259);
        let lon = (u / (z + 0.6)) * 2.0 + t * 0.03;
        let cloud = noise(lon * 1.6, v * 9.0 + 0.8 * noise(lon * 2.0, v * 4.0, 22), 21) * 0.42;
        let light = (-0.60 * x - 0.45 * y + 0.66 * z).max(0.0);
        let spot = ((u - 0.15) * 2.6).powi(2) + ((v - 0.32) * 7.0).powi(2) < 0.16;
        let tone = band((light * (0.62 + cloud) + 0.04).clamp(0.0, 1.0), 6.0, px / size, py / size);
        let col = ramp(&tones, tone);
        cv.set(px, py, if spot && light > 0.15 { mix(col, c(0xD8403A), 0.55) } else { col });
    } }
    if r > 5.0 * k { ring(cv, true); }
}

fn rocket(cv: &mut Canvas, w: f32, h: f32, k: f32, size: i32, t: f32) {
    let x = w * 0.22 + 3.0 * k * (t * 0.31).sin();
    let y = h * 0.60 + 3.5 * k * (t * 0.47).sin();
    let slope = -0.07 + 0.05 * (t * 0.47).cos();
    // Exhaust: a hot core inside a ragged plume
    for j in 0..19 {
        let u = j as f32 / 19.0;
        let half = 3.4 * (1.0 - u).powf(0.7) * (0.75 + 0.5 * wander(t * 9.0 + j as f32 * 0.8, 30));
        for d in -(half as i32)..=half as i32 {
            let heat = 1.0 - u - d.abs() as f32 * 0.13;
            let col = if heat > 0.72 { c(0xFFFCE0) } else if heat > 0.48 { c(0xFFD040) } else if heat > 0.22 { c(0xFF8030) } else { c(0xC83C3C) };
            if rnd((j * 13 + d) as i64 + (t * 10.0) as i64 * 97, 31) > u * 0.75 { cv.rect((x - j as f32 * k) as i32, (y + (7 + d) as f32 * k + slope * -12.0 * k) as i32, size, size, col); }
        }
    }
    cv.glow(x - 3.0 * k, y + 7.5 * k, 15.0 * k, c(0xFF8A3A), 0.40 + 0.12 * wander(t * 8.0, 32));
    cv.sprite_on_slope(x as i32, y as i32, size, false, slope, &ROCKET, |ch| Some(match ch {
        'w' => c(0xF4F0FA), 'W' => c(0xA8A4C8), 'r' => c(0xF05048), 'R' => c(0xA83048), 'k' => c(0x4A4868), 'b' => c(0x4A90C8), 'B' => c(0xD8F4FF), _ => return None,
    }));
    for i in 0..8i64 {
        let u = (t * 0.7 + rnd(i, 33)).fract();
        cv.blend((x - (18.0 + u * 34.0) * k) as i32, (y + 8.0 * k + (rnd(i, 34) - 0.5) * 12.0 * u * k) as i32, c(0xFFB070), 0.7 * (1.0 - u));
    }
}

fn surface(cv: &mut Canvas, w: f32, h: f32, k: f32, size: i32, t: f32) {
    let ground = |x: f32| h * 0.80 - 5.0 * k * (x / w * 3.6 + 0.4).sin() - 2.0 * k * noise(x / k / 13.0, 0.0, 40);
    for px in 0..cv.w {
        let y0 = ground(px as f32);
        for py in y0 as i32..cv.h {
            let d = (py as f32 - y0) / k;
            let lump = noise(px as f32 / k / 9.0, d / 3.0, 41);
            cv.set(px, py, if d < 1.0 { c(0xD8D0E8) } else { scale(c(0x8A82A8), 1.05 - band(d / 26.0, 5.0, px / size, py / size) * 0.55 - if lump < 0.30 { 0.14 } else { 0.0 }) });
        }
    }
    for i in 0..7i64 {
        let (x, r) = (w * rnd(i, 42), k * lerp(2.5, 7.0, rnd(i, 43)));
        let y = ground(x) + k * lerp(5.0, 15.0, rnd(i, 44));
        cv.disc(x, y, r, r * 0.36, c(0xB4ACCC));
        cv.disc(x + 0.3 * k, y + 0.5 * k, r * 0.84, r * 0.27, c(0x4E4870));
    }
    let x = w * 0.22;
    cv.sprite(x as i32, (ground(x + 5.0 * k) - 20.0 * k) as i32, size, false, &LANDED, |ch| Some(match ch {
        'w' => c(0xF4F0FA), 'W' => c(0xA8A4C8), 'r' => c(0xF05048), 'R' => c(0xA83048), 'k' => c(0x3A3858), 'b' => c(0x4A90C8), 'B' => c(0xD8F4FF), _ => return None,
    }));
    // Flag, stiff as a board, as it should be without air
    let fx = w * 0.36;
    let fy = ground(fx) as i32;
    cv.rect(fx as i32, fy - 13 * size, size, 14 * size, c(0xD8D4E8));
    cv.sprite(fx as i32 + size, fy - 13 * size, size, false, &["rrrrrrrr", "rrrggrrr", "rrrRRrrr", "rrRRRRrr", "rrrRRrrr"], |ch| Some(match ch { 'r' => c(0xFFF0D8), 'R' => c(0xE84A3C), 'g' => c(0x4A9A4A), _ => return None }));
    let ax = w * 0.43;
    let bob = (wander(t * 0.5, 45) > 0.72) as i32 * size;
    cv.sprite(ax as i32, ground(ax + 4.0 * k) as i32 - 9 * size - bob, size, false, &ASTRONAUT, |ch| Some(match ch { 'w' => c(0xF6F4FC), 'W' => c(0xE85A4A), 'g' => c(0xA8A4C0), 'y' => c(0x2E3A6A), 'Y' => c(0xFFC870), _ => return None }));
}

fn saucer(cv: &mut Canvas, w: f32, h: f32, k: f32, size: i32, t: f32) {
    let lap = (t + 22.0) / 58.0;
    let (n, u) = (lap as i64, lap.fract() * 58.0 / 24.0);
    if u > 1.0 { return; }
    let left = n % 2 == 1;
    let x = lerp(-24.0 * k, w + 10.0 * k, if left { 1.0 - u } else { u });
    let y = h * 0.09 + 2.0 * k * (t * 1.2).sin();
    let on = ease(0.15, 0.25, u) * ease(0.88, 0.78, u);
    let beam = 30.0 * on;
    for j in 0..(beam * k) as i32 {
        let v = j as f32 / (30.0 * k);
        let half = (2.0 + 6.0 * v) * k;
        let pulse = ((j as f32 / k - t * 9.0) / 4.0).rem_euclid(1.0) < 0.30;
        for d in -(half as i32)..half as i32 { cv.blend((x + 8.0 * k) as i32 + d, (y + 8.0 * k) as i32 + j, c(0x9CFFC8), (0.40 - 0.22 * v) * if pulse { 1.35 } else { 1.0 }); }
    }
    if on > 0.6 {
        let rise = 17.0 + 3.0 * (t * 0.8).sin();
        cv.sprite_on_slope((x + 1.5 * k) as i32, (y + rise * k) as i32, size, (t * 0.35).sin() > 0.0, 0.18 * (t * 0.9).sin(), &COW, |ch| Some(match ch {
            'w' => c(0xF4FFF4), 'k' => c(0x2A3038), 'p' => c(0xF0A8A8), 'e' => c(0x101418), 'h' => c(0xD8C890), 'o' => c(0xB8C8B8), _ => return None,
        }));
    }
    let chase = (t * 5.0) as usize;
    cv.sprite(x as i32, y as i32, size, false, &SAUCER, |ch| Some(match ch {
        'b' => c(0x58B8D0), 'B' => c(0xE0FFFF), 'g' => c(0x7AE86A), 's' => c(0xE0E4F0), 'S' => c(0xA0A8C0), 'd' => c(0x606884), 'y' => c(0xC8FFE0), 'l' => c(0x606884), _ => return None,
    }));
    for i in 0..5 { let hot = (i + chase) % 5 < 2; cv.rect(x as i32 + (1 + i as i32 * 3) * size, y as i32 + 5 * size, size, size, if hot { [c(0xFFE04A), c(0xFF6A6A)][i % 2] } else { c(0x8A6A5A) }); }
}
