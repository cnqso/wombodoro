//! A crooked old street in the rain. Windows light up one by one as you work; on breaks the
//! clouds part, the moon comes out, and so does the neighbourhood cat.

use super::{Cue, PixBuf, kit::*};

/// Facing right, down to the hem of the coat. Legs are drawn live.
const WALKER: [&str; 15] = [
    ".....u.....", "...uuuuu...", "..uuuUuuu..", ".uuuuUuuuu.", "uuUuuUuuUuu", "......k....", "...jjjk....", "...jhhk....", "...jhhk....",
    "...ccck....", "..cccch....", "..ccccc....", "..ccccc....", "..ccccc....", "..ccccc....",
];

pub(super) fn fill_rain(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let street = h * 0.78;
    let evening = journey(cue);
    // Rain holds through focus and stops soon after a break begins
    let wet = if cue.resting { 1.0 - ease(0.02, 0.16, cue.progress) + ease(0.94, 1.0, cue.progress) } else { 1.0 };
    let clear = 1.0 - wet;
    let storm = t % 53.0;
    let flash = if wet > 0.9 && ((30.0..30.2).contains(&storm) || (30.5..30.9).contains(&storm)) { 1.0 } else { 0.0 };

    cv.fill(|px, py| {
        let v = band(py as f32 / street, 9.0, px / size, py / size);
        let mut col = ramp(&[c(0x141A34), c(0x242C50), c(0x3E4066), c(0x5A4C6E)], v);
        let id = px as i64 + py as i64 * 4099;
        if rnd(id, 1) > 0.990 { col = mix(col, c(0xFFFFFF), clear * (0.3 + 0.5 * wander(t * 0.8, id as u64 % 71 + 300))); }
        // Cloud: heavy while it rains, torn open afterwards
        let x = px as f32 / k + t * 0.9;
        let puff = rough(x / 30.0, py as f32 / k / 9.0, 4);
        let cut = lerp(0.30, 0.66, clear);
        if puff > cut { col = mix(col, if rough(x / 30.0, (py as f32 / k + 2.0) / 9.0, 4) < cut { c(0x6A6C94) } else { c(0x333A60) }, 0.75 - 0.3 * clear); }
        mix(col, c(0xC8D4FF), flash * 0.55)
    });
    if clear > 0.0 {
        let (mx, my) = (w * 0.62, h * 0.11);
        cv.glow(mx, my, 22.0 * k, c(0xB8C4FF), 0.34 * clear);
        for py in (my - 7.0 * k) as i32..=(my + 7.0 * k) as i32 { for px in (mx - 7.0 * k) as i32..=(mx + 7.0 * k) as i32 {
            let d = ((px as f32 - mx).powi(2) + (py as f32 - my).powi(2)).sqrt() / k;
            let bite = ((px as f32 - mx + 3.0 * k).powi(2) + (py as f32 - my + 1.5 * k).powi(2)).sqrt() / k;
            if d < 6.0 && bite > 5.0 { cv.blend(px, py, c(0xFFF6D8), clear); }
        } }
    }
    // Rooftops further off
    let mut x = -5 * size;
    let mut i = 0i64;
    while x < cv.w {
        let wide = 8 + (rnd(i, 10) * 9.0) as i32;
        let top = street as i32 - (36.0 + 17.0 * rnd(i, 11)) as i32 * size;
        for j in 0..wide / 2 + 1 { cv.rect(x + j * size, top - j * size, (wide - 2 * j) * size, size, c(0x2A2E50)); }
        cv.rect(x, top, wide * size, street as i32 - top, c(0x2A2E50));
        if rnd(i, 12) < 0.2 + 0.6 * evening { cv.rect(x + (wide / 2) * size, top + 3 * size, size, 2 * size, c(0xD89A50)); }
        x += (wide - 1) * size;
        i += 1;
    }

    // Street lamps first, so their light can fall on the walls
    let lamps: Vec<f32> = (0..(w / (62.0 * k)).round().max(1.0) as i32).map(|n| (n as f32 * 62.0 + 33.0) * k).collect();
    let warmth = |x: f32, y: f32| lamps.iter().map(|l| 1.0 / (1.0 + ((x - l).powi(2) + (y - street + 27.0 * k).powi(2)) / (150.0 * k * k))).sum::<f32>();
    let mut x = -6 * size;
    let mut i = 0i64;
    let mut roof = (f32::MAX, 0, 0); // distance from where the sign wants to be, ridge x, ridge y
    while x < cv.w {
        let wide = 25 + (rnd(i, 20) * 12.0) as i32;
        let peak = house(&mut cv, i, x, wide, street as i32, size, t, evening, wet, &warmth);
        let middle = x + wide * size / 2;
        let away = (middle as f32 - w * 0.36).abs() + if peak < 21 * size { w } else { 0.0 };
        if away < roof.0 { roof = (away, middle, peak); }
        x += wide * size;
        i += 1;
    }
    if let Some(time) = &cue.clock { neon(&mut cv, time, roof.1, roof.2, size, t, cue); }
    for &lx in &lamps {
        let (x, y) = (lx as i32, street as i32);
        cv.rect(x, y - 24 * size, size, 25 * size, c(0x14162A));
        cv.rect(x - size, y - 3 * size, 3 * size, 4 * size, c(0x14162A));
        cv.rect(x - size, y - 25 * size, 3 * size, size, c(0x14162A));
        cv.rect(x - size, y - 29 * size, 3 * size, 4 * size, c(0xFFE6A0));
        cv.rect(x - 2 * size, y - 30 * size, 5 * size, size, c(0x14162A));
        cv.rect(x, y - 31 * size, size, size, c(0x14162A));
        cv.glow(lx + 0.5 * k, street - 27.0 * k, 24.0 * k, c(0xFFB048), 0.40);
    }
    cv.rect(0, street as i32, cv.w, 2 * size, c(0x4A4C6C));

    // Wet cobbles: the street mirrored in broken rows
    let ground = street as i32 + 2 * size;
    cv.reflect(ground, 1.9, 0.80, c(0x1C2040), 0.22, |x, d| {
        let (ax, ay) = (x / size, d / size);
        k * ((ay as f32 * 1.3 + t * 2.0).sin() * (0.4 + ay as f32 * 0.05) * (0.3 + 0.7 * wet) + (rnd((ax / 5) as i64 + (ay / 2) as i64 * 601, 30) - 0.5) * 2.0)
    });
    for py in ground..cv.h { for px in 0..cv.w {
        let d = (py - ground) as f32 / k;
        let row = (d / 2.5).floor();
        let u = ((px as f32 - w * 0.5) / k / (5.0 + d * 0.25) + if row as i32 % 2 == 0 { 0.5 } else { 0.0 } + 100.0).fract();
        if (d / 2.5).fract() < 0.30 || u < 0.10 { cv.blend(px, py, c(0x10132A), 0.34); }
    } }
    walker(&mut cv, w, street, k, size, t, wet);
    if cue.resting && clear > 0.5 { cat(&mut cv, lamps.get(lamps.len() / 2).map_or(w * 0.5, |l| l + 5.0 * k), street, size, t); }

    if wet > 0.0 {
        for i in 0..(w * 0.14 / k * wet) as i64 {
            let life = t * 2.2 + rnd(i, 41) * 5.0;
            let (n, u) = (life as i64, life.fract());
            let (x, y) = ((rnd(i + n * 211, 42) * w) as i32, street as i32 + (2.0 * k + rnd(i + n * 211, 43) * (h - street - 2.0 * k)) as i32);
            let r = (u * 3.0) as i32 + 1;
            for d in [-r, r] { cv.blend(x + d * size, y, c(0xC0D0F4), 0.6 * (1.0 - u)); }
            if u < 0.35 { cv.blend(x, y - size, c(0xE0EAFF), 0.7); }
        }
        // Rain at three distances: longer, faster, brighter as it nears
        for (layer, count, len, speed, a) in [(0i64, 0.9, 2, 62.0, 0.22), (1, 0.55, 4, 88.0, 0.32), (2, 0.18, 6, 120.0, 0.46)] {
            for i in 0..(w / k * count * wet) as i64 {
                let id = i + layer * 5000;
                let fall = t * speed + rnd(id, 50) * 400.0;
                let span = h / k + 12.0;
                let y = fall % span - 8.0;
                let x = rnd(id + (fall / span) as i64 * 77, 51) * (w / k + 20.0) - y * 0.16;
                let near = warmth(x * k, y * k).min(1.0);
                for j in 0..len { for dx in 0..size { for dy in 0..size { cv.blend(((x - j as f32 * 0.16) * k) as i32 + dx, ((y + j as f32) * k) as i32 + dy, mix(c(0x9CB4E8), c(0xFFDCA0), near), a); } } }
            }
        }
    }
    cv.into_buf(buf);
}

#[allow(clippy::too_many_arguments)]
fn house(cv: &mut Canvas, i: i64, x: i32, wide: i32, street: i32, size: i32, t: f32, evening: f32, wet: f32, warmth: &impl Fn(f32, f32) -> f32) -> i32 {
    let floors = 2 + (rnd(i, 21) > 0.25) as i32 + (rnd(i, 21) > 0.80) as i32;
    let tall = floors * 12 + 1;
    let top = street - tall * size;
    let wall = [c(0xD8BE98), c(0xC89A84), c(0xA8B49C), c(0xD4AA78), c(0xB09AB0)][(rnd(i, 22) * 5.0) as usize % 5];
    let beam = c(0x4A2E28);
    let stone = c(0x7C7A8C);
    let part = |cv: &mut Canvas, dx: i32, dy: i32, w: i32, h: i32, col: C| {
        for py in dy..dy + h { for px in dx..dx + w {
            let (sx, sy) = (x + px * size, top + py * size);
            let l = warmth(sx as f32, sy as f32);
            let step = (l * 6.0).round() / 6.0;
            cv.rect(sx, sy, size, size, [col[0] * (0.30 + 0.78 * step), col[1] * (0.33 + 0.55 * step), col[2] * (0.50 + 0.22 * step)]);
        } }
    };
    for py in 0..tall { for px in 0..wide {
        let ground = py >= tall - 12;
        let mut col = if ground { stone } else { wall };
        if ground {
            let off = px + (py / 3 % 2) * 3;
            col = scale(col, if py % 3 == 2 || off % 6 == 5 { 0.62 } else { 0.85 + 0.25 * rnd((off / 6 + py / 3 * 71) as i64 + i * 500, 23) });
        } else if rnd((px + py * 91) as i64 + i * 700, 24) > 0.93 { col = scale(col, 0.88); }
        part(cv, px, py, 1, 1, col);
    } }
    // Timber frame
    part(cv, 0, 0, 1, tall, scale(beam, 0.8));
    part(cv, wide - 1, 0, 1, tall, beam);
    for f in 0..floors { part(cv, 0, f * 12, wide, 1, beam); part(cv, 0, f * 12 + 11, wide, 1, scale(beam, 1.3)); }
    for f in 0..floors - 1 { for j in 0..6 { part(cv, 1 + j / 2, f * 12 + 5 + j, 1, 1, beam); part(cv, wide - 2 - j / 2, f * 12 + 5 + j, 1, 1, beam); } }
    // Roof
    let tile = [c(0x8A4A4A), c(0x4E5A7E), c(0x6A5A52), c(0x7A4A68)][(rnd(i, 25) * 4.0) as usize % 4];
    let rise = wide * 2 / 5;
    for j in 0..rise {
        let inset = (j as f32 * wide as f32 / 2.0 / rise as f32) as i32 - 1;
        for px in inset..wide - inset { part(cv, px, -j - 1, 1, 1, scale(tile, if (px + j / 2 * 2) % 4 == 0 { 0.60 } else if j % 2 == 0 { 0.95 } else { 0.76 })); }
        // Wet highlight along the left slope
        if wet > 0.3 { part(cv, inset, -j - 1, 1, 1, scale(c(0xA8B8E8), 0.9)); }
    }
    if rnd(i, 26) > 0.3 {
        let cx = wide * 3 / 4 - 2;
        part(cv, cx, -rise + 1, 4, 7, c(0x8A5A50));
        part(cv, cx - 1, -rise, 6, 1, c(0xA87868));
        // Smoke: puffs that leave the pot together, then spread and lean with the wind
        let (px, py) = (x + (cx + 2) * size, top - (rise + 1) * size);
        for n in 0..22 {
            let age = n as f32 + (t * 1.5).fract();
            let id = n as i64 - (t * 1.5) as i64;
            let u = age / 22.0;
            let k = size as f32;
            let (sx, sy) = (px as f32 + (u * u * 15.0 + 2.5 * u * (u * 7.0 - t * 0.4 + i as f32).sin()) * k, py as f32 - u * 20.0 * k);
            let r = k * (0.9 + 2.2 * u);
            for yy in (sy - r) as i32..=(sy + r) as i32 { for xx in (sx - r) as i32..=(sx + r) as i32 {
                if (xx as f32 - sx).powi(2) + (yy as f32 - sy).powi(2) < r * r && rnd((xx / size + yy / size * 211) as i64 + id * 5, 27) > u * 0.8 { cv.blend(xx, yy, c(0xA4A6CC), 0.38 * (1.0 - u)); }
            } }
        }
    }
    // Windows: each has its own moment to light up
    let lit = |id: i64| rnd(id, 28) < 0.16 + 0.84 * evening;
    let pane = |cv: &mut Canvas, id: i64, dx: i32, dy: i32, w: i32, h: i32| {
        part(cv, dx - 1, dy - 1, w + 2, h + 2, scale(beam, 1.5));
        let on = lit(id);
        let hue = [c(0xFFC85A), c(0xFFB044), c(0xFFDC8A)][(rnd(id, 29) * 3.0) as usize % 3];
        for py in 0..h { for px in 0..w {
            let bar = px == w / 2 || py == h / 2;
            let col = if on { if bar { scale(hue, 0.50) } else { scale(hue, 1.08 - 0.05 * py as f32) } } else if bar { c(0x2E2A40) } else if px + py < 3 { c(0x6A7AA8) } else { c(0x343E66) };
            cv.rect(x + (dx + px) * size, top + (dy + py) * size, size, size, col);
        } }
        if on {
            cv.glow(x as f32 + (dx as f32 + w as f32 * 0.5) * size as f32, top as f32 + (dy as f32 + h as f32 * 0.5) * size as f32, 8.0 * size as f32, c(0xFFA040), 0.20);
            // Somebody is home
            let pace = wander(t * 0.12, 600 + id as u64);
            if rnd(id, 31) > 0.62 && pace > 0.35 {
                let px = ((pace - 0.35) * 1.5 * (w - 2) as f32) as i32;
                cv.rect(x + (dx + px) * size, top + (dy + h - 3) * size, 2 * size, 3 * size, c(0x6A3A30));
                cv.rect(x + (dx + px) * size, top + (dy + h - 4) * size, 2 * size, size, c(0x7A4838));
            }
        }
        if rnd(id, 32) > 0.5 {
            part(cv, dx - 1, dy + h + 1, w + 2, 1, c(0x8A5A3A));
            for px in 0..w + 2 { if rnd(id * 20 + px as i64, 33) > 0.25 { part(cv, dx - 1 + px, dy + h, 1, 1, [c(0x5A9A4A), c(0xE85A6A), c(0xF2C04A)][(rnd(id * 20 + px as i64, 34) * 3.0) as usize % 3]); } }
        }
    };
    let cols = (wide - 4) / 10;
    let gap = (wide - cols * 5) / (cols + 1);
    for f in 0..floors - 1 { for n in 0..cols { pane(cv, i * 40 + (f * 5 + n) as i64, gap + n * (5 + gap), f * 12 + 3, 5, 6); } }
    let y = (floors - 1) * 12 + 2;
    // Shop front or front door
    if rnd(i, 35) > 0.5 {
        pane(cv, i * 40 + 30, 3, y + 2, wide - 14, 6);
        let cloth = [c(0xC84A48), c(0x3E7A6A), c(0xD89A3A)][(rnd(i, 36) * 3.0) as usize % 3];
        for px in 0..wide - 12 { let col = if px / 2 % 2 == 0 { cloth } else { c(0xE8DCC8) }; part(cv, 2 + px, y - 1, 1, 2, col); if px / 2 % 2 == 0 { part(cv, 2 + px, y + 1, 1, 1, scale(col, 0.8)); } }
    } else {
        pane(cv, i * 40 + 31, 4, y + 2, 5, 5);
    }
    let door = [c(0x7A3A34), c(0x34586A), c(0x4E6A3E)][(rnd(i, 37) * 3.0) as usize % 3];
    part(cv, wide - 9, y, 6, 10, beam);
    part(cv, wide - 8, y + 1, 4, 9, door);
    part(cv, wide - 8, y + 1, 4, 2, c(0xC89A50));
    part(cv, wide - 5, y + 6, 1, 1, c(0xF2D080));
    top - rise * size
}

/// The time in neon, on a frame bolted to the roof ridge.
fn neon(cv: &mut Canvas, time: &str, middle: i32, ridge: i32, size: i32, t: f32, cue: &Cue) {
    let wide = clock_w(time) + 6;
    let x = middle - wide * size / 2;
    let y = (ridge - 18 * size).max(size);
    for dx in [4, wide - 5] { cv.rect(x + dx * size, y + 15 * size, size, ridge + 9 * size - y - 15 * size, c(0x1A1C30)); }
    cv.rect(x, y, wide * size, 15 * size, c(0x12142A));
    for (dx, dy, w, h) in [(0, 0, wide, 1), (0, 14, wide, 1), (0, 0, 1, 15), (wide - 1, 0, 1, 15)] { cv.rect(x + dx * size, y + dy * size, w * size, h * size, c(0x3A3E60)); }
    let tube = if cue.resting { c(0x58F0E0) } else { c(0xFF5A8C) };
    // An old sign: now and then it stutters
    let buzz = if wander(t * 0.6, 70) > 0.93 && (t * 10.0) as i32 % 3 == 0 { 0.55 } else { 1.0 };
    let on = cue.lit() * buzz;
    cv.glow(middle as f32, y as f32 + 7.5 * size as f32, 31.0 * size as f32, tube, 0.34 * on);
    let mut dx = 3;
    for ch in time.chars() {
        cv.digit(x + dx * size, y + 2 * size, size, ch, |_, j| (mix(mix(tube, c(0xFFFFFF), 0.55), tube, j as f32 / 12.0), on));
        dx += glyph_w(ch) + 1;
    }
}

/// Someone walks home now and then; the umbrella closes when the rain does.
fn walker(cv: &mut Canvas, w: f32, street: f32, k: f32, size: i32, t: f32, wet: f32) {
    let lap = (t + 9.0) / 46.0;
    let (n, u) = (lap as i64, lap.fract() * 46.0 / 30.0);
    if u > 1.0 { return; }
    let left = n % 2 == 1;
    let gone = (u * (w / k + 22.0)) as i32; // whole art pixels, so the feet can match the ground
    let x = if left { w as i32 + 8 * size - gone * size } else { gone * size - 14 * size };
    let y = street as i32 - 14 * size;
    // Columns are given as if facing right
    let col = |c: i32| x + if left { 10 - c } else { c } * size;

    // The planted foot slides back exactly as fast as the body moves on; the other swings past it
    let p = gone % 4;
    for (step, lifted, shade) in [(p - 2, p > 0, c(0x1C1A28)), (2 - p, false, c(0x2A2838))] {
        let foot = y + if lifted { 15 } else { 16 } * size;
        cv.rect(col(4 + step.signum()), y + 15 * size, size, size, shade);
        cv.rect(col(4 + step), foot, size, size, c(0x0E0C18));
        cv.rect(col(5 + step), foot, size, size, c(0x0E0C18));
        if step.abs() == 2 { cv.rect(col(4 + step), y + 15 * size, size, size, shade); }
    }
    let tint = [c(0xD84A4A), c(0xE8B040), c(0x4A8AC0)][(rnd(n, 60) * 3.0) as usize % 3];
    cv.sprite(x, y, size, left, &WALKER, |ch| Some(match ch {
        'u' | 'U' | 'k' if wet < 0.3 => return None,
        'u' => tint, 'U' => scale(tint, 0.75), 'k' => c(0x1A1A2A), 'h' => c(0xD8A888), 'j' => c(0x4A2E28), 'c' => c(0x4A4468), _ => return None,
    }));
}

/// Small enough to sit under a shop window; the walker is about twice its height.
fn cat(cv: &mut Canvas, x: f32, street: f32, size: i32, t: f32) {
    const SITTING: [&str; 5] = ["....r.r", "....fef", "...rfnn", "..rffn.", "..ffff."];
    let (x, y) = (x as i32, street as i32 - 3 * size);
    let blink = wander(t * 0.8, 61) > 0.85;
    let coat = c(0xC8763A);
    cv.sprite(x, y, size, false, &SITTING, |ch| Some(match ch { 'e' if !blink => c(0x7E4420), 'f' | 'e' => coat, 'r' => c(0xF0A860), 'n' => c(0xF4E4CC), _ => return None }));
    // Tail: lies along the ground and curls up now and then
    let up = (t * 0.9).sin() > 0.3;
    for (dx, dy) in [(1, 4), (0, if up { 3 } else { 4 }), (if up { 0 } else { -1 }, if up { 2 } else { 4 })] { cv.rect(x + dx * size, y + dy * size, size, size, coat); }
}
