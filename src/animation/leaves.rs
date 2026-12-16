//! An ancient shrine tree in autumn. It sheds while you focus, until the branches are bare and
//! the ground is deep in leaves; on breaks a breeze lifts them back up and a fox comes to sit.

use super::{Cue, PixBuf, kit::*};

const FOX: [&str; 13] = [
    "..........o..o..", "..........oo.oo.", "..........ooooo.", "..........oeoeo.", ".........ooowww.", ".........oowwwn.", "o.......oooww...",
    "oo.....ooooow...", "ooo...oooooow...", "ooo..ooooooww...", "wooo.ooooooww...", ".wwooooooooo....", "...wwokk.okk....",
];
const LANTERN: [&str; 13] = ["....s....", "...sss...", ".sssssss.", "sssssssss", "..sSSSs..", "..sllls..", "..sllls..", "..sSSSs..", ".sssssss.", "...sss...", "...sss...", "...sss...", ".sssssss."];

const REDS: [u32; 5] = [0xE8502C, 0xF07C2E, 0xF6A834, 0xC8382E, 0xFFCB52];

pub(super) fn fill_leaves(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let shed = journey(cue);
    let ground = h * 0.80;
    let cx = w * 0.50;
    let gust = 0.6 + 0.8 * wander(t * 0.16, 1);

    // Morning mist with the sun behind it
    let sun = (w * 0.24, h * 0.20);
    cv.fill(|px, py| {
        let (x, y) = (px as f32, py as f32);
        let v = band(y / ground, 10.0, px / size, py / size);
        let col = ramp(&[c(0x6A4A62), c(0xA8645E), c(0xDC9460), c(0xF6C47E)], v);
        let d = ((x - sun.0).powi(2) + (y - sun.1).powi(2)).sqrt() / k;
        mix(col, c(0xFFE9B0), band((1.0 - d / 60.0).max(0.0).powi(2) * 0.85, 7.0, px / size, py / size))
    });
    cv.disc(sun.0, sun.1, 7.0 * k, 7.0 * k, c(0xFFF8DC));

    // Trees fading into the mist, three rows deep
    for row in 0..3i64 {
        let near = row as f32 / 2.0;
        let haze = |col: C| mix(col, [c(0xE2A870), c(0xC8845C), c(0x9A5A4C)][row as usize], lerp(0.74, 0.38, near));
        let foot = ground - k * lerp(7.0, 1.0, near);
        for i in 0..(w / k / lerp(13.0, 23.0, near)) as i64 + 2 {
            let id = i + row * 100;
            let x = (i as f32 + rnd(id, 2) * 0.7 - 0.3) * lerp(13.0, 23.0, near) * k;
            let wide = lerp(1.0, 3.0, near) * k;
            cv.rect((x - wide * 0.5) as i32, 0, wide as i32 + size - 1, foot as i32, haze(c(0x4A2C2E)));
            cv.rect((x - wide * 0.5) as i32, 0, size, foot as i32, haze(c(0x7A4A3C)));
            for n in 0..5i64 {
                let (bx, by) = (x + (rnd(id * 9 + n, 3) - 0.5) * 21.0 * k, h * lerp(0.04, lerp(0.34, 0.26, near), rnd(id * 9 + n, 4)));
                tuft(&mut cv, bx, by, k * lerp(4.5, 8.0, rnd(id * 9 + n, 5)), size, id * 9 + n, 1.0 - shed * 0.55, t, gust, &haze);
            }
        }
    }
    // Slanting light
    for py in 0..ground as i32 { for px in 0..cv.w {
        let a = (px as f32 - sun.0) / (py as f32 + 34.0 * k) * 9.0;
        let ray = noise(a + t * 0.03, 2.0, 8);
        if ray > 0.60 && px as f32 > sun.0 - 20.0 * k { cv.blend(px, py, c(0xFFE6A8), 0.17 * (1.0 - py as f32 / ground * 0.55)); }
    } }

    // Forest floor, with the fallen leaves piling up
    let mound = |x: f32| ground - k * (1.5 * (x / w * 9.0).sin() + shed * (2.5 + 3.5 * noise(x / k / 12.0, 0.0, 10)) + 3.0 * shed * (1.0 - ((x - cx) / (34.0 * k)).powi(2)).max(0.0));
    for px in 0..cv.w {
        let y0 = mound(px as f32);
        for py in y0 as i32..cv.h {
            let d = (py as f32 - y0) / k;
            let (ax, ay) = (px / size, py / size);
            let id = (ax / 2) as i64 + ay as i64 * 811;
            let moss = mix(c(0x5E6A34), c(0x2E3A28), (d / 15.0).min(1.0));
            let mut col = scale(moss, 0.86 + 0.28 * rnd(id, 11));
            if rnd(id, 12) < 0.10 + 0.86 * shed * (1.0 - d * 0.018) { col = scale(c(REDS[(rnd(id, 13) * 5.0) as usize % 5]), lerp(1.0, 0.48, (d / 17.0).min(1.0)) * (0.80 + 0.3 * rnd(id, 14))); }
            cv.set(px, py, col);
        }
    }
    for fx in [0.17, 0.83] {
        let x = w * fx;
        let y = (mound(x) - 11.5 * k) as i32;
        cv.sprite((x - 4.5 * k) as i32, y, size, false, &LANTERN, |ch| Some(match ch { 's' => c(0x8E8478), 'S' => c(0x5E584E), 'l' => c(0xFFD070), _ => return None }));
        cv.glow(x, y as f32 + 6.0 * k, 13.0 * k, c(0xFFA848), 0.26 + 0.06 * wander(t * 2.0, 15));
    }

    great_tree(&mut cv, cx, &mound, h, k, size, t, shed, gust);

    if let Some(time) = &cue.clock {
        // A carved board, hung from the right-hand bough
        let wide = clock_w(time) + 8;
        let swing = (gust * (t * 0.9).sin() * 1.3).round() as i32;
        let (x, y) = (cx as i32 + 19 * size + swing * size, (h * 0.40) as i32);
        for dx in [5, wide - 6] {
            let drop = y - (h * 0.14) as i32;
            for j in 0..drop { cv.rect(x + dx * size - swing * size * (drop - j) / drop, y - j, size, 1, c(0xD8B070)); }
        }
        for j in 0..17 { for i in 0..wide {
            if (i == 0 || i == wide - 1) && (j == 0 || j == 16) { continue; }
            let grain = noise(i as f32 / 9.0, j as f32 / 1.3, 70);
            let rim = j == 0 || i == 0;
            let col = if rim { c(0xD89A5C) } else if j == 16 || i == wide - 1 { c(0x4A2A22) } else { scale(c(0x9A6240), 0.84 + 0.26 * (grain * 3.0).floor() / 2.0) };
            cv.rect(x + i * size, y + j * size, size, size, col);
        } }
        let mut dx = 4;
        for ch in time.chars() {
            cv.digit(x + dx * size, y + 4 * size, size, ch, |_, _| (c(0x3A1C18), 0.8 * cue.lit()));
            cv.digit(x + dx * size, y + 3 * size, size, ch, |_, j| (mix(c(0xFFF0C0), c(0xF2C070), j as f32 / 10.0), cue.lit()));
            dx += glyph_w(ch) + 1;
        }
    }

    // Leaves in the air: falling while you work, spiralling back up on a break
    let many = (w * h / (200.0 * k * k)) as i64;
    for i in 0..many {
        let speed = lerp(4.0, 9.0, rnd(i, 60));
        let run = t * speed + rnd(i, 61) * 300.0;
        let span = h / k + 8.0;
        let n = (run / span) as i64;
        let fall = run % span;
        let y = if cue.resting { h / k - fall } else { fall - 4.0 };
        let sway = (t * lerp(0.8, 1.7, rnd(i, 62)) + i as f32).sin();
        let x = (rnd(i + n * 331, 63) * (w / k + 30.0) + sway * 5.0 + gust * fall * 0.18).rem_euclid(w / k + 12.0) - 6.0;
        let (px, py) = ((x * k) as i32, (y * k) as i32);
        if py as f32 > mound(px as f32) + 3.0 * k { continue; }
        let col = c(REDS[(i % 5) as usize]);
        // Leaves turn over as they go: flat, edge-on, flat the other way
        match ((t * 2.2 + i as f32 * 0.7) as i64) % 4 {
            0 => { cv.rect(px, py, 2 * size, size, col); cv.rect(px + size, py - size, size, size, scale(col, 1.2)); }
            1 => cv.rect(px, py, size, 2 * size, scale(col, 0.75)),
            2 => { cv.rect(px, py, 2 * size, size, scale(col, 1.15)); cv.rect(px, py + size, size, size, col); }
            _ => cv.rect(px, py, 2 * size, size, scale(col, 0.85)),
        }
    }
    if cue.resting {
        let x = w * 0.29;
        let y = (mound(x + 6.0 * k) - 11.0 * k) as i32;
        let blink = wander(t * 0.7, 64) > 0.85;
        cv.sprite(x as i32, y, size, false, &FOX, |ch| Some(match ch { 'o' => c(0xE8722A), 'w' => c(0xFFF0DC), 'e' if !blink => c(0x1A1014), 'e' => c(0xB85420), 'n' | 'k' => c(0x2A1820), _ => return None }));
        let wag = (t * 1.6).sin() > 0.55;
        if wag { cv.rect(x as i32 - size, y + 5 * size, 2 * size, 2 * size, c(0xE8722A)); }
    }
    cv.into_buf(buf);
}

/// A clump of leaves with a lit top and a ragged edge; `full` thins it out.
#[allow(clippy::too_many_arguments)]
fn tuft(cv: &mut Canvas, x: f32, y: f32, r: f32, size: i32, id: i64, full: f32, t: f32, gust: f32, shade: &dyn Fn(C) -> C) {
    let k = size as f32;
    let hue = c(REDS[(rnd(id, 20) * 5.0) as usize % 5]);
    let (n, sway) = ((r / k * 1.4) as i32, (gust * (t * 1.3 + id as f32).sin() * 0.8).round() as i32);
    for j in -n..=n { for i in -n..=n {
        let (u, v) = (i as f32 * k / r / 1.35, j as f32 * k / r);
        let d = (u * u + v * v).sqrt();
        let cell = i as i64 + j as i64 * 97 + id * 3001;
        let ragged = d + 0.34 * (rnd(cell, 21) - 0.5);
        if ragged > 0.95 || rnd(cell, 22) > full * 1.06 { continue; }
        let light = -0.55 * v - 0.30 * u + 0.45 * (rnd(cell, 23) - 0.5);
        let col = if light > 0.34 { mix(hue, c(0xFFE890), 0.42) } else if light > 0.0 { hue } else if light > -0.34 { scale(hue, 0.76) } else { scale(hue, 0.54) };
        let drift = if j < 0 { sway } else { 0 };
        cv.rect(x as i32 + (i + drift) * size, y as i32 + j * size, size, size, shade(col));
    } }
}

#[allow(clippy::too_many_arguments)]
fn great_tree(cv: &mut Canvas, cx: f32, mound: &impl Fn(f32) -> f32, h: f32, k: f32, size: i32, t: f32, shed: f32, gust: f32) {
    let foot = mound(cx) + 2.0 * k;
    // Trunk: half-width in units at a given height above the ground
    let girth = |up: f32| 10.5 + 13.0 * (-up / 6.0).exp() + 2.0 * (up / 13.0).sin() + (up - 45.0).max(0.0) * 0.16;
    for py in 0..foot as i32 {
        let up = (foot - py as f32) / k;
        let g = girth(up);
        for i in -(g as i32) - 1..=g as i32 + 1 {
            let u = i as f32 / g;
            let ragged = u.abs() + 0.10 * (noise(up / 3.0, if i < 0 { 0.0 } else { 9.0 }, 30) - 0.5);
            if ragged > 1.0 { continue; }
            // Bark: long twisting ridges, lit from the left
            let twist = i as f32 + 2.5 * noise(up / 13.0, i as f32 / 9.0, 31);
            let ridge = noise(twist / 1.9, up / 12.0, 32);
            let light = 0.80 - 0.50 * u + (ridge - 0.5) * 0.95;
            let tone = band(light.clamp(0.0, 1.0), 5.0, i, py / size);
            let mut col = ramp(&[c(0x1E1018), c(0x3C2226), c(0x5E382E), c(0x84543A), c(0xA87048)], tone);
            if ragged > 0.90 { col = scale(col, if u < 0.0 { 0.62 } else { 0.50 }); }
            if up < 15.0 && u < 0.2 && noise(i as f32 / 4.0, up / 5.0, 33) > 0.45 + up * 0.026 { col = mix(col, c(0x8A9A40), 0.62); }
            cv.rect(cx as i32 + i * size, py, size, 1, col);
        }
    }
    let knot = (foot - 24.0 * k) as i32;
    for (dx, dy, wide, col) in [(3, -2, 4, 0x3A2226), (2, -1, 6, 0x2A1820), (2, 0, 6, 0x1C1018), (2, 1, 6, 0x2A1820), (3, 2, 4, 0xB67C50)] { cv.rect(cx as i32 + dx * size, knot + dy * size, wide * size, size, c(col)); }

    // Boughs
    for (n, (side, up, long, rise)) in [(-1.0f32, 47.0, 48.0, 17.0), (1.0, 49.0, 50.0, 15.0), (-1.0, 57.0, 34.0, 18.0), (1.0, 60.0, 32.0, 18.0)].into_iter().enumerate() {
        for i in 0..(long as i32) {
            let u = i as f32 / long;
            let x = cx + side * (8.0 + i as f32) * k;
            let y = foot - (up + rise * u.powf(0.7) + 2.0 * (u * 7.0 + n as f32).sin()) * k;
            let thick = lerp(6.0, 1.0, u.powf(0.7)) as i32;
            for d in 0..thick.max(1) { cv.rect(x as i32, y as i32 + d * size, size, size, if d == 0 { c(0xB67C50) } else if d < thick / 2 + 1 { c(0x6A3E34) } else { c(0x3A2226) }); }
            if i % 9 == 5 { for j in 0..6 { cv.rect((x + side * j as f32 * 0.6 * k) as i32, y as i32 - j * size, size, size, c(0x5A3430)); } }
        }
    }
    // Sacred rope with paper streamers
    let rope = foot - 33.0 * k;
    let g = girth(33.0) as i32 + 1;
    for i in -g..=g {
        let sag = 2.2 * (1.0 - (i as f32 / g as f32).powi(2));
        for d in 0..4 {
            let strand = (i + d).rem_euclid(4);
            let col = [c(0xF6DC98), c(0xE0B868), c(0xB88A44), c(0xE0B868)][strand as usize];
            cv.rect(cx as i32 + i * size, (rope + sag * k) as i32 + d * size, size, size, if d == 3 { scale(col, 0.72) } else { col });
        }
    }
    for n in -2..=2i32 {
        let x = cx as i32 + (n * 5) * size;
        let y = (rope + (6.0 - 0.35 * (n * n) as f32) * k) as i32;
        let sway = (gust * (t * 1.5 + n as f32 * 0.8).sin() * 1.4).round() as i32;
        for (j, dx) in [0, 0, 1, 1, 0, 0, 1, 1].into_iter().enumerate() {
            let swing = sway * j as i32 / 5;
            cv.rect(x + (dx + swing - 1) * size, y + j as i32 * size, 2 * size, size, if dx == 0 { c(0xFFFDF4) } else { c(0xD8D0D4) });
        }
    }
    // Crown. Clumps empty out one after another as the session goes on.
    let plain = |col: C| col;
    let total = 44i64;
    for i in 0..total {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let out = rnd(i, 40);
        let x = cx + side * (4.0 + out * 56.0) * k;
        let y = h * (0.02 + 0.20 * rnd(i, 41)) + k * (1.0 - out) * 2.0;
        let turn = rnd(i, 42) * 0.65;
        let full = 1.0 - ease(turn, turn + 0.35, shed) * 0.97;
        tuft(cv, x, y, k * lerp(6.0, 10.5, rnd(i, 43)), size, i + 5000, full, t, gust, &plain);
    }
}
