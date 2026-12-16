//! A yellow submarine sinks from the sunlit shallows to the sea floor over a focus session,
//! and comes back up for the break.

use super::{Cue, PixBuf, kit::*};

const SUB: [&str; 13] = [
    "...........kk...........",
    "...........k............",
    "..........yyyy..........",
    ".........yYYYYy.........",
    "r.....yyyyyyyyyyyyy.....",
    "rr..yyyyyyyyyyyyyyyyyy..",
    "RrkyyyoooyyoooyyoooyyyY.",
    "RRkYyoWwoyoWwoyoWwoyyYYl",
    "RRkYYowwoYowwoYowwoYYYYl",
    "Rrk.YYoooYYoooYYoooYYYY.",
    "rr...YYYYYYYYYYYYYYYYY..",
    "r......dddddddddddd.....",
    ".........d......d.......",
];
const FISH: [&str; 4] = ["k.ooo.", "kooowo", "kooooo", "k.ooo."];
const ANGLER: [&str; 11] = [
    "........kkk........",
    ".......k...k.......",
    "......k.....k......",
    "....bbbbbb...k.....",
    "r.bbbbbbbbbb..g....",
    "rrbbbbbbbbbwwb.....",
    ".rbbbbbbbbbwkbb....",
    "rrbbbbbbbbbbbbb....",
    "r.bbbbbbbtttttt....",
    "...bbbbbb..........",
    "....bbbbbttttt.....",
];
const CHEST: [&str; 8] = ["..bbbbbbb..", ".bBBBBBBBb.", "bbbbbgbbbbb", ".yGyyGyGyy.", "bbbbbgbbbbb", "bBBBBgBBBBb", "bBBBBBBBBBb", "bbbbbbbbbbb"];

/// How many screens deep the sea is.
const FATHOMS: f32 = 5.2;

pub(super) fn fill_deep(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = ((h / 84.0).round() as i32).max(1);
    let k = size as f32;
    let way = journey(cue);
    // Depth of the top edge of the view, measured in screens
    let dive = way * (FATHOMS - 1.0);
    let depth = |y: f32| (dive + y / h) / FATHOMS;
    let screen = |d: f32| (d - dive) * h;

    let hues = [c(0x5FD3E0), c(0x2A9BC8), c(0x1A63A6), c(0x143C7C), c(0x0D2150), c(0x080F2C), c(0x04060F)];
    let sea = |d: f32| {
        let x = d.clamp(0.0, 0.999) * 6.0;
        mix(hues[x as usize], hues[x as usize + 1], x.fract())
    };
    cv.fill(|px, py| {
        let (x, y) = (px as f32, py as f32);
        let d = depth(y);
        // Bands, dithered where they meet
        let q = d * 64.0 + if (px / size + py / size) % 2 == 0 { 0.35 } else { 0.0 };
        let mut col = sea(q.floor() / 64.0);
        let sun = (1.0 - d * 2.6).max(0.0);
        if sun > 0.0 {
            let slant = (x - y * 0.45 - dive * h * 0.45) / (13.0 * k);
            let ray = wander(slant + t * 0.12, 5) * wander(slant * 2.3 - t * 0.09, 6);
            if ray > 0.30 { col = mix(col, c(0xC8FFF4), sun * 0.34 * ((ray * 7.0).floor() / 4.0).min(1.0)); }
        }
        let surface = 3.0 * k + 1.5 * k * ((x / k * 0.16 + t * 1.3).sin() + (x / k * 0.07 - t).sin());
        let fy = y + dive * h;
        if fy < surface { col = c(0xE9FFFB); } else if fy < surface + 1.5 * k { col = c(0xA6F2EE); }
        col
    });

    let dark = ((depth(h * 0.5) - 0.45) * 3.0).clamp(0.0, 1.0);
    // Drifting specks
    for i in 0..(w * h / (90.0 * k * k)) as i64 {
        let x = (rnd(i, 11) * w + 3.0 * k * (t * 0.3 + i as f32).sin()) as i32;
        let y = ((rnd(i, 12) * h + t * k * lerp(0.5, 1.6, rnd(i, 13)) - dive * h * 0.9).rem_euclid(h)) as i32;
        cv.blend(x, y, c(0xCFEFFF), lerp(0.10, 0.38, rnd(i, 14)));
    }
    whale(&mut cv, w, screen(2.35), k, t, size);
    schools(&mut cv, w, h, k, t, size, &screen);
    for i in 0..9i64 {
        let d = lerp(2.2, 4.3, rnd(i, 31));
        let x = w * rnd(i, 32) + 7.0 * k * (t * 0.11 + i as f32 * 2.0).sin();
        jelly(&mut cv, x, screen(d) + 4.0 * k * (t * 0.23 + i as f32).sin(), k * lerp(4.0, 8.5, rnd(i, 33)), k, t + i as f32 * 1.7, i);
    }
    floor(&mut cv, w, h, k, t, size, screen(FATHOMS - 0.17));

    // An anglerfish, mostly a light until you are close
    let (ax, ay) = (w * 0.72 - 20.0 * k * (t * 0.06).sin(), screen(4.12) + 2.5 * k * (t * 0.4).sin());
    let left = (t * 0.06).cos() > 0.0;
    cv.sprite(ax as i32, ay as i32, size, left, &ANGLER, |ch| Some(match ch {
        'b' => c(0x2A2238), 'k' => c(0x3A304C), 'r' => c(0x3D2A48), 't' => c(0xD8D4C0), 'w' => c(0xC8E8D8), 'g' => c(0xE8FFF0), _ => return None,
    }));
    let lure = if left { ax + 4.5 * k } else { ax + 14.5 * k };
    cv.glow(lure, ay + 4.5 * k, 15.0 * k, c(0x5FE0C0), 0.26 + 0.10 * (t * 1.9).sin());

    sub(&mut cv, w, h, k, t, size, cue, dark);
    cv.into_buf(buf);
}

#[allow(clippy::too_many_arguments)]
fn sub(cv: &mut Canvas, w: f32, h: f32, k: f32, t: f32, size: i32, cue: &Cue, dark: f32) {
    let x = w * 0.40 - 12.0 * k + 5.0 * k * (t * 0.17).sin();
    let y = h * 0.44 - 6.0 * k + 2.2 * k * (t * 0.55).sin();
    // Headlight: a widening beam, strongest in the dark
    let (lx, ly) = (x + 24.0 * k, y + 8.0 * k);
    for d in 0..(78.0 * k) as i32 {
        let u = d as f32 / (78.0 * k);
        let half = k * (1.5 + 17.0 * u);
        let fade = ((1.0 - u) * 9.0).floor() / 9.0;
        for yy in (ly - half * 0.6) as i32..(ly + half) as i32 { cv.blend(lx as i32 + d, yy, c(0xFFF4B8), 0.36 * fade * (0.12 + 0.88 * dark)); }
    }
    let lit = 0.62 + 0.38 * (1.0 - dark);
    cv.sprite(x as i32, y as i32, size, false, &SUB, |ch| Some(match ch {
        'y' => scale(c(0xFFD23E), lit), 'Y' => scale(c(0xD99A1E), lit), 'd' => scale(c(0x8A5A18), lit),
        'o' => scale(c(0xB7C4CC), lit), 'w' => c(0xFFB94A), 'W' => c(0xFFF0C0), 'k' => scale(c(0x4A5560), lit),
        'l' => c(0xFFFBE0), 'r' | 'R' => return None, _ => return None,
    }));
    // Propeller
    let blade = [4, 2, 1, 2][(cue.tick % 4) as usize];
    cv.rect(x as i32, y as i32 + (8 - blade) * size, size, 2 * blade * size, scale(c(0xD05A4A), lit));
    cv.glow(x + 13.0 * k, y + 7.5 * k, 15.0 * k, c(0xFFC860), 0.12 + 0.16 * dark);
    if let Some(time) = &cue.clock {
        // Blown in bubbles, hanging over the hatch
        let tx = (x + 12.0 * k) as i32 - clock_w(time) * size / 2;
        let ty = (y - 19.0 * k + 1.2 * k * (t * 0.8 + 1.0).sin()) as i32;
        cv.clock(tx, ty, size, time, (mix(c(0x0E5A86), c(0x050A22), dark), 0.50 * cue.lit()), |i, j| {
            let film = (i + j * 2 + (t * 1.5) as i32).rem_euclid(6) == 0;
            (if film { c(0xFFFFFF) } else { mix(c(0xE6FFFF), c(0xA6ECF8), j as f32 / 10.0) }, 0.95 * cue.lit())
        });
        for i in 0..5 {
            let u = (t * 0.35 + i as f32 / 5.0).fract();
            cv.blend((x + (12.0 + 2.0 * (u * 6.0 + i as f32).sin()) * k) as i32, (y - u * 7.0 * k) as i32, c(0xE4FBFF), 0.8);
        }
    }
    for i in 0..10i64 {
        let life = t * 0.5 + rnd(i, 51) * 4.0;
        let (n, u) = (life as i64, life.fract());
        let bx = x - k * (1.0 + 11.0 * u) + 2.0 * k * (u * 9.0 + i as f32).sin();
        let by = y + 7.0 * k + (rnd(i + n * 20, 52) - 0.5) * 6.0 * k - 24.0 * k * u * if cue.resting { -0.2 } else { 1.0 };
        cv.blend(bx as i32, by as i32, c(0xE4FBFF), 0.85 * (1.0 - u));
    }
}

fn schools(cv: &mut Canvas, w: f32, h: f32, k: f32, t: f32, size: i32, screen: &impl Fn(f32) -> f32) {
    for s in 0..7i64 {
        let d = lerp(0.30, 2.3, (s as f32 + rnd(s, 21) * 0.6) / 7.0);
        let right = s % 2 == 0;
        let span = w + 70.0 * k;
        let lead = (rnd(s, 22) * span + t * k * lerp(3.0, 7.0, rnd(s, 23))).rem_euclid(span) - 35.0 * k;
        let lead = if right { lead } else { w - lead };
        let y0 = screen(d);
        if y0 < -20.0 * k || y0 > h + 20.0 * k { continue; }
        let col = [c(0xFF8A4C), c(0xFFD65C), c(0xF2668B), c(0x9BE8D8)][(s % 4) as usize];
        for i in 0..(5 + s % 3 * 2) {
            let id = s * 40 + i;
            let x = lead + (rnd(id, 24) - 0.5) * 40.0 * k;
            let y = y0 + (rnd(id, 25) - 0.5) * 17.0 * k + k * (t * 1.4 + i as f32).sin();
            let wag = (t * 5.0 + i as f32 * 1.3).sin() > 0.0;
            cv.sprite(x as i32, y as i32, size, !right, &FISH, |ch| Some(match ch {
                'o' => col, 'w' => c(0x14203A), 'k' if wag => scale(col, 0.7), 'k' => scale(col, 0.5), _ => return None,
            }));
        }
    }
}

fn whale(cv: &mut Canvas, w: f32, y: f32, k: f32, t: f32, size: i32) {
    let span = w + 160.0 * k;
    let x = (t * 2.1 * k + w * 0.55).rem_euclid(span) - 80.0 * k;
    if y < -40.0 * k || y > cv.h as f32 + 40.0 * k { return; }
    let y = y + 2.5 * k * (t * 0.25).sin();
    let (body, belly) = (c(0x2B5588), c(0x7FA8CC));
    for i in 0..74 {
        let u = i as f32 / 73.0; // tail to nose
        let wave = 3.0 * k * (t * 0.8 - u * 3.5).sin() * (1.0 - u).powi(2);
        let half = k * (1.0 + 11.5 * (u.powf(0.75) * 3.0).sin().max(0.0).powf(0.8) * if u > 0.86 { (1.0 - ((u - 0.86) / 0.15).powi(2)).max(0.1).sqrt() } else { 1.0 });
        let px = (x - 37.0 * k + i as f32 * k) as i32;
        for d in -(half as i32)..=(half * 0.9) as i32 {
            let v = d as f32 / half;
            let groove = u > 0.5 && (d / size) % 2 == 0;
            let pale = v > 0.30 + 1.1 * (0.72 - u).max(0.0);
            let col = if pale { if groove { scale(belly, 0.78) } else { belly } } else if v < -0.6 { scale(body, 1.22) } else { body };
            for dx in 0..size { cv.blend(px + dx, (y + wave) as i32 + d, col, 0.86); }
        }
    }
    // Flukes, flipper, eye
    let tail = (x - 37.0 * k, y + 3.0 * k * (t * 0.8).sin());
    let lift = 3.0 * k * (t * 0.8 + 0.6).sin();
    for i in 0..11 { let u = i as f32 * k; for s in [-1.0, 1.0] { cv.rect((tail.0 - u * 0.7) as i32, (tail.1 + s * u * 0.45 - lift * i as f32 / 11.0) as i32 - size, size, (3 - i / 5) * size, body); } }
    for i in 0..13 { let u = i as f32 * k; cv.rect((x + 13.0 * k - u * 0.8) as i32, (y + 6.0 * k + u * 0.75 + 1.5 * k * (t * 0.5).sin() * i as f32 / 13.0) as i32, 3 * size, 2 * size, scale(body, 0.75)); }
    cv.rect((x + 23.0 * k) as i32, (y + 1.0 * k) as i32, size, size, c(0x0B1020));
}

fn jelly(cv: &mut Canvas, x: f32, y: f32, r: f32, k: f32, t: f32, i: i64) {
    if y < -40.0 * k || y > cv.h as f32 + 30.0 * k { return; }
    let hue = [c(0xE07CFF), c(0x66E6FF), c(0xFF8FC0)][(i % 3) as usize];
    let beat = (t * 1.5).sin();
    let (rx, ry) = (r * (1.0 + 0.13 * beat), r * (0.82 - 0.12 * beat));
    cv.glow(x, y, r * 2.6, hue, 0.26 + 0.07 * beat);
    for a in 0..7 {
        let u = a as f32 / 6.0 * 2.0 - 1.0;
        let long = r * lerp(1.6, 3.2, rnd(i * 10 + a, 41));
        for j in 0..(long / k) as i32 {
            let v = j as f32 * k / long;
            let wave = 1.9 * k * (t * 1.7 - v * 5.0 + a as f32).sin() * (0.2 + v);
            cv.blend((x + u * rx * 0.8 + wave) as i32, (y + j as f32 * k) as i32, hue, 0.75 * (1.0 - v));
            if k > 1.0 { cv.blend((x + u * rx * 0.8 + wave) as i32 + 1, (y + j as f32 * k) as i32 + 1, hue, 0.75 * (1.0 - v)); }
        }
    }
    for py in (y - ry) as i32 - 1..=y as i32 + (1.0 * k) as i32 { for px in (x - rx) as i32 - 1..=(x + rx) as i32 + 1 {
        let (u, v) = ((px as f32 + 0.5 - x) / rx, (py as f32 + 0.5 - y) / ry);
        let d = u * u + v * v;
        if d > 1.0 || (v > 0.0 && ((u * 7.0).sin() < 0.0 || v > 0.3)) { continue; }
        let col = if d > 0.72 { mix(hue, c(0xFFFFFF), 0.45) } else if v > -0.35 && u.abs() < 0.4 { mix(hue, c(0xFFFFFF), 0.30) } else { scale(hue, 0.72) };
        cv.blend(px, py, col, 0.80);
    } }
}

#[allow(clippy::too_many_arguments)]
fn floor(cv: &mut Canvas, w: f32, h: f32, k: f32, t: f32, size: i32, y0: f32) {
    if y0 > h + 45.0 * k { return; }
    let bed = |x: f32| y0 - 3.5 * k * wander(x / (17.0 * k), 61) - 2.0 * k * wander(x / (5.0 * k), 62);
    // A drowned temple behind everything
    for (i, fx) in [0.09, 0.16, 0.23, 0.30].into_iter().enumerate() {
        let x = (w * fx) as i32;
        let tall = [23, 23, 12, 23][i];
        for j in 0..tall * size { for d in 0..4 * size {
            let y = y0 as i32 - j;
            let flute = if d / size % 2 == 0 { c(0x3E5478) } else { c(0x31446A) };
            cv.set(x + d, y, if j / size > tall - 3 { c(0x4E668C) } else { flute });
        } }
    }
    let lintel = (y0 - 26.0 * k) as i32;
    cv.rect((w * 0.08) as i32, lintel, (w * 0.12) as i32, 3 * size, c(0x4E668C));
    cv.rect((w * 0.08) as i32, lintel + 2 * size, (w * 0.12) as i32, size, c(0x31446A));
    for px in 0..cv.w {
        let top = bed(px as f32);
        for y in top as i32..cv.h {
            let grit = rnd((px / size) as i64 + (y / size) as i64 * 733, 63);
            let col = if (y as f32) < top + 1.5 * k { c(0x50618C) } else { c(0x36446E) };
            cv.set(px, y, scale(col, 0.88 + 0.24 * grit));
        }
    }
    for i in 0..17i64 {
        let x = w * rnd(i, 64);
        let foot = bed(x);
        if i % 3 == 0 {
            // Coral fans
            let col = [c(0xD8567A), c(0xE08A3C), c(0x9A5AD0)][(i / 3 % 3) as usize];
            for b in -3..=3 { for j in 0..(9 - (b as i32).abs()) { cv.rect((x + b as f32 * j as f32 * 0.28 * k) as i32, (foot - j as f32 * k) as i32, size, size, scale(col, 0.62 + 0.05 * j as f32)); } }
        } else {
            // Kelp
            for j in 0..(k * lerp(10.0, 26.0, rnd(i, 65))) as i32 {
                let sway = 2.2 * k * (t * 0.7 + j as f32 / k * 0.16 + i as f32).sin() * (j as f32 / (20.0 * k));
                cv.rect((x + sway) as i32 + if j / (2 * size) % 2 == 0 { 0 } else { size }, foot as i32 - j, size, 1, if i % 2 == 0 { c(0x2A7A68) } else { c(0x1F5E5C) });
            }
        }
    }
    let x = (w * 0.60) as i32;
    cv.sprite(x, bed(w * 0.60 + 5.0 * k) as i32 - 7 * size, size, false, &CHEST, |ch| Some(match ch {
        'b' => c(0x5A3A24), 'B' => c(0x8A5C34), 'g' | 'G' => c(0xFFF0A0), 'y' => c(0xF2B632), _ => return None,
    }));
    cv.glow(x as f32 + 5.5 * k, bed(w * 0.60) - 4.0 * k, 15.0 * k, c(0xFFC84A), 0.36 + 0.08 * (t * 1.6).sin());
}
