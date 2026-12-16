//! A brick hearth. The fire burns down to embers while you focus and is rekindled on breaks.
//! The mantel clock tells the real time, and there is a cat.

use super::{Cue, PixBuf, kit::*};

const FERN: [&str; 9] = ["..l...l....", "l..l.l..ll.", ".ll.ll.l...", "...lLl..ll.", ".ll.Lll.l..", "l..lLl.l...", "..ppppp....", "..pPPPp....", "...PPP....."];

pub(super) fn fill_fire(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let burnt = journey(cue);
    let vigour = lerp(1.0, 0.30, ease(0.0, 1.0, burnt));
    let cx = w * 0.5;

    // Everything is measured from the middle of the hearth
    let half = (27.0 * k).min(w * 0.36);
    let floor = h - 17.0 * k;
    let lintel = floor - 41.0 * k;
    let shelf = lintel - 12.0 * k;
    let arch = |x: f32| lintel + 6.0 * k * ((x - cx) / half).powi(2);
    let inside = |x: f32, y: f32| (x - cx).abs() < half && y > arch(x) && y < floor;

    let flick = 0.86 + 0.20 * wander(t * 2.6, 1) + 0.08 * wander(t * 9.0, 2);
    let blaze = vigour.powf(0.6) * flick;
    let seat = (cx + 2.0 * k * (wander(t * 1.4, 3) - 0.5), floor - 10.0 * k);

    cv.fill(|px, py| {
        let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
        let (ax, ay) = (px.div_euclid(size), py.div_euclid(size));
        let d = (((x - seat.0) * 0.8).powi(2) + (y - seat.1).powi(2)).sqrt() / k;
        // Firelight on the room, in soft steps
        let reach = band((1.30 * blaze / (1.0 + (d / 34.0).powi(2))).min(1.0), 12.0, ax, ay);
        let room = c(0x423C58);
        let light = |col: C, gain: f32| { let l = reach * gain; [col[0] * (room[0] / 255.0 + l * 1.30), col[1] * (room[1] / 255.0 + l * 0.86), col[2] * (room[2] / 255.0 + l * 0.46)] };
        let brick = |bx: i32, by: i32, dark: f32| {
            let row = by.div_euclid(5);
            let off = bx + if row % 2 == 0 { 0 } else { 5 };
            let (u, v) = (off.rem_euclid(10), by.rem_euclid(5));
            let id = off.div_euclid(10) as i64 + row as i64 * 613;
            if u == 9 || v == 4 { return scale(c(0x5A4A48), dark); }
            let tone = [c(0xA85440), c(0x964838), c(0xB86248), c(0x8A4440)][(rnd(id, 4) * 4.0) as usize % 4];
            let speck = if rnd(bx as i64 + by as i64 * 733, 5) > 0.90 { 0.86 } else { 1.0 };
            // Lit from below: the lower edge of each brick is brighter
            scale(tone, dark * speck * if v == 3 { 1.16 } else if v == 0 { 0.84 } else { 1.0 })
        };
        if inside(x, y) {
            let soot = lerp(0.34, 0.72, ((y - lintel) / (floor - lintel)).clamp(0.0, 1.0));
            return light(brick(ax + 3, ay + 2, soot), 0.95);
        }
        if y >= floor + 3.0 * k {
            // Floorboards, narrowing with distance
            let depth = (y - floor + 5.0 * k) / (20.0 * k);
            let plank = ((x - cx) / k / (0.55 + depth) / 11.0 + 100.0).floor();
            let seam = ((x - cx) / k / (0.55 + depth) / 11.0 + 100.0).fract() < 0.09;
            let grain = noise((x - cx) / k / 14.0 + plank * 7.0, y / k * 0.9, 6);
            return light(scale(c(0x9A6038), if seam { 0.45 } else { 0.72 + 0.16 * rnd(plank as i64, 7) + 0.30 * (grain * 3.0).floor() / 3.0 }), 0.92);
        }
        if y >= floor {
            let slab = ((x - cx) / k / 13.0 + 50.0).fract() < 0.08;
            return light(scale(c(0x9C9298), if slab { 0.5 } else if y < floor + k { 1.15 } else { 0.85 }), 1.05);
        }
        // Stone surround: voussoirs over the arch, quoins down the sides
        let edge = if y < arch(x) { arch(x) - y } else { (x - cx).abs() - half };
        if (x - cx).abs() < half + 5.0 * k && edge >= 0.0 && edge < 5.0 * k && y > shelf + 4.0 * k {
            let along = if y < arch(x) && (x - cx).abs() < half { (x - cx) / k / 6.0 + 40.0 } else { y / k / 6.0 + 40.0 };
            let gap = along.fract() < 0.16 || edge > 4.2 * k;
            return light(scale(c(0xB0A6A4), if gap { 0.5 } else { 0.78 + 0.22 * rnd(along as i64, 8) }), 0.80);
        }
        let shade = if y < shelf { 0.60 } else if y < shelf + 9.0 * k { 0.78 } else { 1.0 };
        light(brick(ax, ay, 1.0), 0.72 * shade)
    });

    flames(&mut cv, cx, floor, arch(cx), k, size, t, vigour, &inside);
    logs(&mut cv, cx, floor, k, size, t, burnt);
    // Small flames licking in front of the logs
    for px in (cx - 17.0 * k) as i32..(cx + 17.0 * k) as i32 {
        let x = (px - cx as i32).div_euclid(size) as f32;
        let tall = vigour * (9.0 * noise(x / 3.2, t * 2.2, 30) - 1.5) * (1.0 - (x / 17.0).powi(2));
        for j in 0..(tall.max(0.0) * k) as i32 {
            let u = j as f32 / (tall * k);
            cv.blend(px, (floor - 2.5 * k) as i32 - j, if u < 0.4 { c(0xFFE27A) } else if u < 0.75 { c(0xFF9A2E) } else { c(0xE2481E) }, 0.85);
        }
    }
    grate(&mut cv, cx, floor, k, size, blaze);
    for i in 0..22i64 {
        let life = t * lerp(0.35, 0.7, rnd(i, 40)) + rnd(i, 41) * 7.0;
        let (n, u) = (life as i64, life.fract());
        if rnd(i * 60 + n, 42) > 0.25 + 0.75 * vigour { continue; }
        let x = cx + (rnd(i * 60 + n, 43) - 0.5) * 30.0 * k + 3.0 * k * (u * 7.0 + i as f32).sin();
        let y = floor - 10.0 * k - u * 34.0 * k;
        if inside(x, y) { cv.rect(x as i32, y as i32, size, size, mix(c(0xFFE9A0), c(0xC2381A), u)); }
    }
    mantel(&mut cv, cx, shelf, half, k, size, t, cue, blaze);
    rug_and_cat(&mut cv, cx, h, floor, k, size, t, cue, blaze);
    cv.into_buf(buf);
}

/// Tongues of fire: noise streams upwards and is cut into five flat colours.
#[allow(clippy::too_many_arguments)]
fn flames(cv: &mut Canvas, cx: f32, floor: f32, top: f32, k: f32, size: i32, t: f32, vigour: f32, inside: &impl Fn(f32, f32) -> bool) {
    let tall = (floor - top) / k * lerp(0.26, 1.12, vigour);
    let wide = lerp(14.0, 21.5, vigour);
    let inks = [c(0x8E1F1C), c(0xD23A1C), c(0xF2701E), c(0xFFB030), c(0xFFE878), c(0xFFFBE0)];
    for py in top as i32..floor as i32 { for px in (cx - 26.0 * k) as i32..(cx + 26.0 * k) as i32 {
        if !inside(px as f32, py as f32) { continue; }
        let x = (px - cx as i32).div_euclid(size) as f32;
        let up = (floor as i32 - py).div_euclid(size) as f32 - 3.0;
        let v = up / tall;
        if !(-0.05..1.1).contains(&v) { continue; }
        // The whole column leans and curls more the higher it gets
        let curl = (noise(x / 15.0 + 3.0, v * 2.6 - t * 1.5, 10) - 0.5) * 15.0 * v.max(0.0).sqrt();
        let u = (x + curl) / wide;
        // Three peaks of different heights that trade places
        let peak = |c0: f32, r: f32, i: u64| (1.0 - ((u - c0) / r).powi(2)).max(0.0) * lerp(0.70, 1.08, wander(t * 0.9, 12 + i));
        let outline = peak(0.0, 0.62, 0).max(peak(-0.50, 0.46, 1) * 0.78).max(peak(0.48, 0.48, 2) * 0.84);
        let body = noise(x / 4.6 + curl * 0.10, up / 7.5 - t * 3.6, 15) * 0.62 + noise(x / 2.2, up / 3.6 - t * 5.4, 16) * 0.38;
        let heat = (outline - v) * 1.75 + (body - 0.44) * lerp(0.80, 1.45, v.clamp(0.0, 1.0));
        if heat < 0.10 { continue; }
        let step = ((heat - 0.10) * 4.6) as usize;
        cv.set(px, py, inks[step.min(5)]);
    } }
    cv.glow(cx, floor - tall * 0.35 * k, tall * 1.05 * k, c(0xFF7A28), 0.22 * vigour + 0.05);
}

fn logs(cv: &mut Canvas, cx: f32, floor: f32, k: f32, size: i32, t: f32, burnt: f32) {
    // Ember bed
    for i in -18..=18i32 {
        let tall = (3.2 - (i as f32 / 9.5).powi(2) * 0.8).max(0.0) + rnd(i as i64, 20);
        for j in 0..tall as i32 {
            let heat = wander(t * 0.5 + i as f32 * 0.7, 21 + j as u64) * lerp(0.8, 1.25, burnt);
            cv.rect(cx as i32 + i * size, floor as i32 - (j + 1) * size, size, size, ramp(&[c(0x2A1214), c(0x8E2418), c(0xF2581E), c(0xFFC050)], heat));
        }
    }
    // Two logs side by side and one across the top, which sinks as it is eaten away
    let gone = ease(0.15, 1.0, burnt);
    for (n, (x, y, long, r)) in [(-9.0, 5.0, 23.0, 3.0), (9.5, 4.8, 22.0, 2.9), (0.5, 9.8 - 3.4 * gone, 25.0, 2.9)].into_iter().enumerate() {
        let r: f32 = r * (1.0 - 0.28 * gone);
        let long: f32 = long * if n == 2 { 1.0 - 0.36 * gone } else { 1.0 - 0.10 * gone };
        for i in 0..long as i32 { for j in -(r as i32) - 1..=r as i32 {
            let v = (j as f32 + 0.5) / r;
            if v.abs() > 1.0 { continue; }
            let (px, py) = ((cx + (x - long * 0.5 + i as f32) * k) as i32, (floor - (y - j as f32) * k) as i32);
            let cap = i < 2 && n != 1 || i as f32 >= long.floor() - 2.0 && n == 1;
            let id = i as i64 + j as i64 * 57 + n as i64 * 4000;
            let bark = if cap { if j.rem_euclid(2) == 0 { c(0xD89A5C) } else { c(0xA86A3C) } }
                else if v < -0.5 { c(0x8A5232) } else if v > 0.45 { c(0x3A1E18) } else { c(0x64382A) };
            let char = rnd(id, 24) < 0.12 + 0.62 * gone;
            let pulse = wander(t * 0.7 + rnd(id / 3, 25) * 9.0, 26);
            let col = if char && rnd(id, 27) < 0.30 + 0.25 * v { ramp(&[c(0x6A1A14), c(0xF2541C), c(0xFFC458)], pulse) } else if char { c(0x2A1818) } else { bark };
            cv.rect(px, py, size, size, col);
        } }
    }
}

fn grate(cv: &mut Canvas, cx: f32, floor: f32, k: f32, size: i32, blaze: f32) {
    let iron = mix(c(0x15121C), c(0x7A3A20), 0.25 * blaze);
    let shine = mix(c(0x3A3244), c(0xFF9A50), 0.55 * blaze);
    let y = (floor - 5.0 * k) as i32;
    cv.rect((cx - 21.0 * k) as i32, y, 43 * size, size, shine);
    cv.rect((cx - 21.0 * k) as i32, y + size, 43 * size, size, iron);
    for i in 0..8 { cv.rect((cx - 20.0 * k) as i32 + i * 6 * size - size, y - size, size, 7 * size, iron); }
    for s in [-1.0, 1.0] {
        let x = (cx + s * 22.0 * k) as i32;
        cv.rect(x, y - 5 * size, 2 * size, 12 * size, iron);
        cv.rect(x - size / 2, y - 7 * size, 2 * size + size, 2 * size, c(0xC08A3A));
    }
}

#[allow(clippy::too_many_arguments)]
fn mantel(cv: &mut Canvas, cx: f32, shelf: f32, half: f32, k: f32, size: i32, t: f32, cue: &Cue, blaze: f32) {
    let hour = cue.hour;
    let y = shelf as i32;
    let long = (half + if cue.clock.is_some() { 18.0 } else { 15.0 } * k).min(cv.w as f32 * 0.5 - k) as i32;
    let x0 = cx as i32 - long;
    for (dy, tall, col) in [(0, 1, 0xC07E48), (1, 2, 0x8E5630), (3, 1, 0x5C341E)] {
        for x in 0..long * 2 { let g = 0.88 + 0.20 * noise(x as f32 / k / 9.0, dy as f32, 50); cv.rect(x0 + x, y + dy * size, 1, tall * size, scale(c(col), g * (0.62 + 0.28 * blaze))); }
    }
    let dim = 0.58 + 0.30 * blaze;
    let at = |u: f32| (cx + u * k) as i32;
    let spread = if cue.clock.is_some() { 6.0 } else { 0.0 }; // the timer needs more of the shelf
    if let Some(time) = &cue.clock {
        nixie(cv, time, cx as i32, y, size, t, cue, dim);
    } else {
    let (fx, fy) = (cx + 0.5 * k, shelf - 8.0 * k);
    cv.rect(at(-6.0), y - 2 * size, 13 * size, 2 * size, scale(c(0x6E4024), dim));
    cv.disc(fx, fy, 7.5 * k, 7.5 * k, scale(c(0x8E5630), dim));
    cv.disc(fx, fy, 6.5 * k, 6.5 * k, scale(c(0xD8A850), dim));
    cv.disc(fx, fy, 5.5 * k, 5.5 * k, scale(c(0xFFF4D8), 0.75 + 0.25 * blaze));
    for n in 0..4 { let (s, co) = (n as f32 * 1.5708).sin_cos(); cv.rect((fx + s * 4.6 * k - 0.5 * k).round() as i32, (fy - co * 4.6 * k - 0.5 * k).round() as i32, size, size, c(0xA07840)); }
    for (turn, len, col) in [(hour.fract(), 4.2, c(0x2A1E2C)), (hour / 12.0, 2.7, c(0x9A2E2E))] {
        let (s, co) = (turn * 6.28319).sin_cos();
        for d in 0..size { cv.line((fx - 0.5, fy - 0.5 + d as f32), (fx - 0.5 + s * len * k, fy - 0.5 + d as f32 - co * len * k), col); }
    }
    }
    cv.sprite(at(-27.0 - spread), y - 9 * size, size, false, &FERN, |ch| Some(scale(match ch { 'l' => c(0x6AA84A), 'L' => c(0x3E7A3A), 'p' => c(0xC8704A), 'P' => c(0x9A4E34), _ => return None }, dim)));
    let mut x = at(15.0 + spread);
    for (i, col) in [0xB8423A, 0x3A7A74, 0xD8A040, 0x4A5AA0, 0x8A3A62].into_iter().enumerate() {
        let (wide, tall) = (2 + (i % 2) as i32, 8 + [0, 2, 1, 3, 0][i]);
        cv.rect(x, y - tall * size, wide * size, tall * size, scale(c(col), dim));
        cv.rect(x, y - (tall - 2) * size, wide * size, size, scale(c(0xF0DCA0), dim));
        x += wide * size;
    }
    for (u, tall) in [(-36.0 - spread * 0.67, 7), (32.0 + spread * 0.5, 5), (36.0 + spread * 0.67, 8)] {
        let x = at(u);
        if (u.abs() + 2.0) * k > long as f32 { continue; }
        cv.rect(x - size, y - size, 4 * size, size, scale(c(0xC8963C), dim));
        cv.rect(x, y - tall * size, 2 * size, (tall - 1) * size, c(0xE8DCC0));
        cv.rect(x + size, y - tall * size, size, (tall - 1) * size, c(0xB8A88C));
        let lean = ((wander(t * 2.4, 55 + tall as u64) - 0.5) * 2.2) as i32;
        let fy = y - tall * size;
        cv.glow(x as f32 + k, fy as f32 - 2.0 * k, 12.0 * k, c(0xFFA850), 0.34 + 0.08 * wander(t * 6.0, tall as u64));
        cv.rect(x, fy - 2 * size, 2 * size, 2 * size, c(0xFFC850));
        cv.rect(x + lean * size, fy - 4 * size, size, 2 * size, c(0xFFF0B0));
    }
}

/// The time left, in glowing tubes on a wooden base.
#[allow(clippy::too_many_arguments)]
fn nixie(cv: &mut Canvas, time: &str, cx: i32, shelf: i32, size: i32, t: f32, cue: &Cue, dim: f32) {
    let wide = time.chars().map(|ch| glyph_w(ch) + 2).sum::<i32>() + 2;
    let x = cx - wide * size / 2;
    cv.rect(x, shelf - 3 * size, wide * size, 3 * size, scale(c(0x8E5630), dim));
    cv.rect(x, shelf - 3 * size, wide * size, size, scale(c(0xC88A50), dim));
    let mut dx = 1;
    for (n, ch) in time.chars().enumerate() {
        let w = glyph_w(ch) + 2;
        let (left, top) = (x + dx * size, shelf - 17 * size);
        if ch != ':' {
            cv.rect(left, top + size, w * size, 13 * size, c(0x1E1420));
            cv.rect(left + size, top, (w - 2) * size, size, c(0x4A3A4A));
            cv.rect(left, top + 2 * size, size, 10 * size, c(0x5A4652));
            cv.rect(left, shelf - 4 * size, w * size, size, scale(c(0xC8963C), dim));
            // The unlit wires of the other digits
            cv.digit(left + size, top + 2 * size, size, '8', |_, _| (c(0x6A3A2A), 0.30));
        }
        let hum = cue.lit() * (0.93 + 0.07 * wander(t * 7.0, 80 + n as u64));
        cv.digit(left + size, top + 2 * size, size, ch, |_, j| (mix(c(0xFFE29A), c(0xFF9A38), (j - 5).abs() as f32 / 6.0), hum));
        cv.glow(left as f32 + w as f32 * 0.5 * size as f32, top as f32 + 7.5 * size as f32, 10.0 * size as f32, c(0xFF7A20), 0.26 * hum);
        dx += w;
    }
}

#[allow(clippy::too_many_arguments)]
fn rug_and_cat(cv: &mut Canvas, cx: f32, h: f32, floor: f32, k: f32, size: i32, t: f32, cue: &Cue, blaze: f32) {
    let cy = lerp(floor + 3.0 * k, h, 0.58);
    let (rx, ry) = (31.0 * k, 5.6 * k);
    for py in (cy - ry) as i32..=(cy + ry) as i32 { for px in (cx - rx) as i32..=(cx + rx) as i32 {
        let (u, v) = ((px as f32 - cx) / rx, (py as f32 - cy) / ry);
        let d = (u * u + v * v).sqrt();
        if d > 1.0 { continue; }
        let ring = (d * 6.0) as i32;
        let col = match ring { 5 => c(0xE0B060), 4 => c(0x9A2E34), 3 => if ((u * 22.0) as i32).rem_euclid(2) == 0 { c(0xE0B060) } else { c(0x2E4A62) }, 2 => c(0x2E4A62), _ => c(0xB03A3A) };
        cv.set(px, py, scale(col, 0.42 + 0.55 * blaze * (1.0 - 0.35 * v)));
    } }
    let fur = |ch: char| Some(match ch { 'f' => c(0x66708C), 'F' => c(0x98A2BC), 'e' => c(0xF2C84A), 'n' => c(0xD8A0A0), _ => return None });
    let rim = c(0xFFC890);
    if cue.resting {
        let breath = ((t * 0.9).sin() > 0.3) as i32;
        let (x, y) = ((cx - 7.0 * k) as i32, (cy - 5.0 * k) as i32);
        cv.sprite(x, y - breath * size, size, false, &CAT_ASLEEP[..2], |ch| if ch == 'f' { Some(mix(c(0x66708C), rim, 0.55 * blaze)) } else { None });
        cv.sprite(x, y + size, size, false, &CAT_ASLEEP[1..], |ch| if ch == 'e' { Some(c(0x2E3448)) } else { fur(ch) });
        for (dx, dy) in [(4, 1), (7, 1), (5, 2), (8, 2), (4, 3)] { cv.rect(x + dx * size, y + dy * size, size, size, c(0x444C66)); }
    } else {
        // Sitting with its back to us, tail ticking
        let (x, y) = ((cx - 24.0 * k) as i32, (cy - 11.0 * k) as i32);
        let blink = wander(t * 0.8, 60) > 0.86;
        cv.sprite(x, y, size, false, &CAT, |ch| if ch == 'e' && blink { fur('f') } else { fur(ch) });
        for (j, edge) in [(0, 11), (1, 11), (4, 10), (5, 10), (6, 10), (7, 10), (8, 10)] { cv.rect(x + edge * size, y + j * size, size, size, mix(c(0x66708C), rim, 0.75 * blaze)); }
        for (dx, dy) in [(7, 5), (8, 5), (6, 7), (7, 7), (5, 9), (6, 9)] { cv.rect(x + dx * size, y + dy * size, size, size, c(0x444C66)); }
        let flick = (2.4 * (t * 1.1).sin()).round() as i32;
        for (i, (dx, dy)) in [(2, 11), (1, 11), (0, 10), (-1, 9), (-1, 8)].into_iter().enumerate() { cv.rect(x + (dx - if i > 2 { flick.max(0) } else { 0 }) * size, y + (dy - if i > 2 { flick.abs() / 2 } else { 0 }) * size, size, size, c(if i % 2 == 0 { 0x66708C } else { 0x444C66 })); }
    }
}
