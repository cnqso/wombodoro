//! A sailing boat on a rolling sea. Evening turns to night as the boat nears the lighthouse;
//! on breaks it sails home towards dawn.

use super::{Cue, PixBuf, kit::*};

const BOAT: [&str; 25] = [
    ".............r............",
    ".............rrrr.........",
    ".............mrr..........",
    "............smS...........",
    "............smSS..........",
    "...........ssmSSS.........",
    "...........ssmSSSS........",
    "..........sssmSSSSS.......",
    "..........sssmSSSSSS......",
    ".........ssssmSSSSSSS.....",
    ".........ssssmSSSSSSSS....",
    "........sssssmSSSSSSSS....",
    "........sssssmSSSSSSSSS...",
    ".......ssssssmSSSSSSSSS...",
    "......sssssssmTTTTTTTTTT..",
    ".....ssssssssmTTTTTTTTTT..",
    "....tttttttttmmmmmmmmmmm..",
    ".l...........m............",
    ".L...........m..........hh",
    "hhhh.........m.......hhhhh",
    "hHHHhhhhhhhhhhhhhhhhhhHHh.",
    ".HHHHHHHHHHHHHHHHHHHHHHH..",
    ".wwwwwwwwwwwwwwwwwwwwww...",
    "..HHHHHHHHHHHHHHHHHHHH....",
    "...HHHHHHHHHHHHHHHHH......",
];
const DOLPHIN: [&str; 6] = ["......dd......", "...ddddddd....", "..dddddddddd..", "ddddlllllddedd", "dd..lll....lll", "d............."];

struct Swell { base: f32, tall: f32, long: f32, speed: f32, shift: f32 }

impl Swell {
    /// Height of the crest line at x. Peaks are sharper than troughs, as on real water.
    fn top(&self, x: f32, t: f32) -> f32 {
        let a = x / self.long * 6.2832 - t * self.speed + self.shift;
        let s = (a.sin() * 0.5 + 0.5).powf(1.8) * 0.78 + ((a * 0.47 + self.shift * 2.0 + t * 0.2).sin() * 0.5 + 0.5) * 0.22;
        self.base - self.tall * s
    }
}

pub(super) fn fill_waves(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let way = journey(cue);
    let night = ease(0.12, 0.62, way);
    let horizon = h * 0.45;

    // The sun goes down early on, then the moon comes up
    let sun = (w * 0.66, horizon - 13.0 * k + way * 62.0 * k);
    let rise = ease(0.28, 0.95, way);
    let moon = (w * 0.66, lerp(horizon + 9.0 * k, h * 0.15, rise));
    let lamp_x = if way < 0.28 { sun.0 } else { moon.0 };
    let dusk = if cue.resting { [c(0x3A4C8C), c(0x8C78B0), c(0xF0A0A0), c(0xFFD9A8)] } else { [c(0x38306E), c(0x9A4A86), c(0xF2785C), c(0xFFC46B)] };
    let dark = [c(0x090D28), c(0x121A44), c(0x1E2E66), c(0x35508A)];

    cv.fill(|px, py| {
        let v = band(py as f32 / horizon, 10.0, px / size, py / size);
        let mut col = mix(ramp(&dusk, v), ramp(&dark, v), night);
        let id = px as i64 + py as i64 * 4099;
        if rnd(id, 1) > 0.990 && v < 0.85 { col = mix(col, c(0xFFFFFF), night * (0.25 + 0.6 * wander(t * 0.7, id as u64 % 91 + 300))); }
        // Long flat clouds, lit along their lower edge
        let drift = px as f32 / k + t * 0.6;
        let puff = rough(drift / 34.0, py as f32 / k / 4.2, 5) - 0.30 * (py as f32 / horizon - 0.55).abs();
        if puff > 0.50 {
            let under = rough(drift / 34.0, (py as f32 / k + 1.5) / 4.2, 5) - 0.30 * (py as f32 / horizon - 0.55).abs() < 0.50;
            let body = mix(c(0x9C5A8C), c(0x1C2750), night);
            col = mix(col, if under { mix(c(0xFFB98A), c(0x5C74B4), night) } else { body }, 0.62);
        }
        col
    });
    if sun.1 < horizon + 9.0 * k {
        cv.glow(sun.0, sun.1, 30.0 * k, c(0xFF9A50), 0.42);
        cv.disc(sun.0, sun.1, 8.5 * k, 8.5 * k, c(0xFFE9A8));
    }
    if rise > 0.0 {
        cv.glow(moon.0, moon.1, 26.0 * k, c(0x9FB6FF), 0.30 * rise);
        cv.disc(moon.0, moon.1, 6.5 * k, 6.5 * k, c(0xF3F0DC));
        for (dx, dy, r) in [(-2.0, -1.5, 1.7), (2.0, 1.5, 2.0), (-1.0, 3.2, 1.0)] { cv.disc(moon.0 + dx * k, moon.1 + dy * k, r * k, r * k, c(0xD4D2C4)); }
    }
    if let Some(time) = &cue.clock {
        let x = (w * 0.30) as i32 - clock_w(time) * size / 2;
        cv.clock(x, (h * 0.10) as i32, size, time, (mix(c(0x4A2A66), c(0x070B22), night), 0.45 * cue.lit()), |_, j| {
            let v = j as f32 / 10.0;
            (mix(mix(c(0xFFF6DC), c(0xFFCF96), v), mix(c(0xF2F5FF), c(0xA9BEEE), v), night), 0.95 * cue.lit())
        });
    }
    lighthouse(&mut cv, w, horizon, k, size, t, night);
    if night < 0.6 { gulls(&mut cv, w, h, k, size, t); }

    // Distant water: thin broken lines, and the light's path across them
    let glint = if way < 0.28 { c(0xFFD48A) } else { c(0xE6ECFF) };
    let sea = |d: f32| mix(ramp(&[c(0xC8709A), c(0x5A4A9A), c(0x2E3478)], d), ramp(&[c(0x2C4A86), c(0x17306A), c(0x0E1E4C)], d), night);
    for py in horizon as i32..cv.h { for px in 0..cv.w {
        let d = (py as f32 - horizon) / (h - horizon);
        let row = (py - horizon as i32) / size;
        let long = 3.0 + row as f32 * 0.8;
        let dash = rnd(((px as f32 / k + t * (1.0 + row as f32 * 0.22) * if row % 2 == 0 { 1.0 } else { -0.6 }) / long) as i64 + row as i64 * 977, 10);
        let mut col = sea(d * 2.0);
        if dash > 0.80 { col = scale(col, 1.22); } else if dash < 0.14 { col = scale(col, 0.84); }
        let path = (px as f32 - lamp_x).abs() / k < 3.0 + row as f32 * 0.55 + 3.0 * rnd(row as i64 + cue.tick as i64 / 4 * 37, 11);
        if path && dash > 0.36 { col = mix(col, glint, 0.82); }
        cv.set(px, py, col);
    } }

    // Rolling swells, far to near. The boat rides between two of them.
    let gap = h - horizon;
    let swells: Vec<Swell> = (0..6).map(|i| {
        let u = i as f32 / 5.0;
        Swell { base: horizon + gap * lerp(0.17, 0.96, u.powf(1.15)), tall: k * lerp(2.0, 9.0, u), long: k * lerp(25.0, 92.0, u), speed: lerp(0.55, 1.05, u), shift: i as f32 * 2.4 }
    }).collect();
    let inks = [(0xA45C94, 0x24407E), (0x84508E, 0x1F3874), (0x684688, 0x1A3069), (0x4F3C80, 0x15285B), (0x3B3272, 0x11204D), (0x2B2862, 0x0D193F)];
    let boat_x = w * lerp(0.17, 0.74, way);
    for (i, s) in swells.iter().enumerate() {
        if i == 3 { boat(&mut cv, &swells[2], boat_x, k, size, t, cue.resting, night); }
        if i == 4 { dolphin(&mut cv, w, s, k, size, t, night); }
        let body = mix(c(inks[i].0), c(inks[i].1), night);
        let foam = mix(c(0xFFE3D2), c(0xA9C6EE), night);
        for px in 0..cv.w {
            let x = px as f32;
            let top = s.top(x, t);
            let rising = s.top(x + k, t) < top; // the face turned to the light
            let height = (s.base - top) / s.tall;
            // Crests break here and there, not all along
            let breaking = noise((x / k - t * s.speed * s.long / k / 6.28) / 9.0, i as f32 * 5.0 + t * 0.12, 21);
            let curl = height > 0.62 + 0.55 * (1.0 - breaking) && rnd((x / k) as i64 + i as i64 * 999, 22) > 0.12;
            for py in top as i32..cv.h {
                let d = (py as f32 - top) / k;
                let n = noise((x / k + t * s.speed * s.long / k / 6.28) / 5.0, i as f32 * 9.0 + d * 0.5, 20);
                let mut col = scale(body, 1.14 - 0.045 * band(d / 14.0, 5.0, px / size, py / size) * 8.0);
                if d < 1.0 { col = if curl { foam } else { mix(scale(body, 1.25), foam, 0.16 + 0.26 * height.max(0.0)) }; }
                else if d < 4.5 && curl && n > 0.40 + d * 0.06 { col = mix(foam, body, 0.15 + 0.16 * d); }
                else if d < 3.0 { col = scale(body, if rising { 1.30 } else { 1.12 }); }
                // Foam lines sliding down the back of the wave
                else if ((d - 3.0 - 2.4 * n) / (4.0 + i as f32 * 0.6)).fract() < 0.20 && n > 0.56 && d < 18.0 { col = scale(body, 1.28); }
                let near = (x - lamp_x).abs() / k < 5.0 + i as f32 * 3.6;
                if near && d < 2.0 && rising && rnd((x / k) as i64 + cue.tick as i64 / 3 * 41, 12) > 0.35 { col = mix(col, glint, 0.85); }
                cv.set(px, py, col);
            }
        }
    }
    cv.into_buf(buf);
}

fn boat(cv: &mut Canvas, s: &Swell, x: f32, k: f32, size: i32, t: f32, home: bool, night: f32) {
    let y = (s.top(x - 6.0 * k, t) + s.top(x, t) + s.top(x + 6.0 * k, t)) / 3.0;
    let slope = ((s.top(x + 9.0 * k, t) - s.top(x - 9.0 * k, t)) / (18.0 * k)).clamp(-0.22, 0.22);
    let (left, top) = ((x - 13.0 * k) as i32, (y - 21.5 * k) as i32);
    let lit = |day: u32, dark: u32| mix(c(day), c(dark), night);
    let lantern = (x + if home { 11.0 * k } else { -11.0 * k }, y - 4.5 * k);
    cv.sprite_on_slope(left, top, size, home, slope, &BOAT, |ch| Some(match ch {
        's' => lit(0xFFE2C0, 0xA8B4D8), 't' => lit(0xE0A890, 0x7484B4), 'S' => lit(0xFFF3DC, 0xC8D2EE), 'T' => lit(0xEBB79C, 0x8E9CC8),
        'm' => lit(0x6A3A34, 0x33263A), 'r' => lit(0xE2483C, 0x9A3A4C), 'h' => lit(0xA85A3A, 0x6A4A50), 'H' => lit(0x7A3C30, 0x46303E), 'w' => lit(0xF4DCC0, 0x9AA4C4),
        'l' => c(0xFFE9A0), 'L' => c(0xFFB040), _ => return None,
    }));
    cv.glow(lantern.0, lantern.1, 13.0 * k, c(0xFFA040), 0.12 + 0.42 * night);
    // Wake
    for i in 0..9i64 {
        let u = (t * 0.6 + i as f32 / 9.0).fract();
        let wx = x + (12.0 + u * 15.0) * k * if home { 1.0 } else { -1.0 };
        cv.blend(wx as i32, (s.top(wx, t) + k * (i % 3) as f32) as i32, c(0xFFFFFF), 0.7 * (1.0 - u));
    }
}

fn dolphin(cv: &mut Canvas, w: f32, s: &Swell, k: f32, size: i32, t: f32, night: f32) {
    let lap = t / 23.0;
    let u = lap.fract() * 23.0 / 2.6;
    if u > 1.0 { return; }
    let x0 = w * lerp(0.25, 0.65, rnd(lap as i64, 40));
    for i in 0..2 {
        let u = u * 1.35 - i as f32 * 0.35;
        if !(0.0..1.0).contains(&u) { continue; }
        let x = x0 + u * 46.0 * k - i as f32 * 9.0 * k;
        let y = s.base - s.tall * 0.4 - 22.0 * k * (u * 3.1416).sin() + 4.0 * k;
        cv.sprite_on_slope(x as i32, y as i32, size, false, (u - 0.5) * 1.5, &DOLPHIN, |ch| Some(match ch {
            'd' => mix(c(0x5A5A94), c(0x40609A), night), 'l' => mix(c(0xE0B4C0), c(0x8FB0DC), night), 'e' => c(0x10142C), _ => return None,
        }));
    }
}

fn lighthouse(cv: &mut Canvas, w: f32, horizon: f32, k: f32, size: i32, t: f32, night: f32) {
    let x = w * 0.90;
    let rock = mix(c(0x5E3A66), c(0x141C3E), night);
    for px in (x - 24.0 * k) as i32..cv.w {
        let d = (px as f32 - x) / k;
        let tall = (9.0 - d.abs() * if d < 0.0 { 0.38 } else { 0.10 }).max(0.0) + 1.8 * rnd((d / 2.0) as i64, 50) * (d > -20.0) as i32 as f32;
        for j in 0..(tall * k) as i32 { cv.set(px, horizon as i32 - j, if j as f32 > (tall - 1.2) * k { scale(rock, 1.4) } else { rock }); }
    }
    let foot = (horizon - 8.0 * k) as i32;
    let (white, red) = (mix(c(0xFFE8D8), c(0x7E8CBC), night), mix(c(0xD8483E), c(0x6A3458), night));
    for j in 0..20 {
        let half = if j < 8 { 3 } else { 2 };
        let col = if (j / 4) % 2 == 0 { white } else { red };
        for d in -half..=half { cv.rect(x as i32 + d * size, foot - j * size, size, size, if d == half { scale(col, 0.72) } else { col }); }
    }
    let head = (x + 0.5 * k, foot as f32 - 21.5 * k);
    cv.rect(x as i32 - 3 * size, foot - 20 * size, 7 * size, size, c(0x2A2440));
    cv.rect(x as i32 - size, foot - 23 * size, 3 * size, 3 * size, c(0xFFF2B0));
    cv.rect(x as i32 - 2 * size, foot - 24 * size, 5 * size, size, red);
    cv.rect(x as i32, foot - 25 * size, size, size, red);
    // The beam turns: long and thin sideways, a flash when it faces us
    let a = t * 0.5;
    let (side, facing) = (a.cos(), a.sin());
    let reach = side.abs() * 95.0 * k;
    for d in 0..reach as i32 {
        let u = d as f32 / reach;
        let half = 0.6 + 8.0 * u;
        for j in -(half * k) as i32..=(half * k) as i32 { cv.blend((head.0 + side.signum() * d as f32) as i32, head.1 as i32 + j, c(0xFFF2B0), (0.34 * (1.0 - u)) * (0.15 + 0.85 * night)); }
    }
    cv.glow(head.0, head.1, (7.0 + 13.0 * facing.max(0.0).powi(8)) * k, c(0xFFE9A0), 0.45 * (0.3 + 0.7 * night));
}

fn gulls(cv: &mut Canvas, w: f32, h: f32, k: f32, size: i32, t: f32) {
    for i in 0..4i64 {
        let x = ((rnd(i, 61) * w + t * 3.2 * k).rem_euclid(w + 20.0 * k) - 10.0 * k) as i32;
        let y = (h * lerp(0.12, 0.30, rnd(i, 62)) + 2.0 * k * (t * 0.8 + i as f32).sin()) as i32;
        let wing = [-1, 0, 1, 0][((t * 3.0) as i64 + i) as usize % 4];
        for (dx, dy) in [(-3, wing), (-2, wing.min(0)), (-1, 0), (0, 1), (1, 0), (2, wing.min(0)), (3, wing)] { cv.rect(x + dx * size, y + dy * size, size, size, c(0x3A2A5C)); }
    }
}
