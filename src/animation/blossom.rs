//! A veranda facing Mount Fuji, under a cherry tree that comes into bloom as you focus. On
//! breaks the petals let go, tea is poured, and the cat naps. The sky matches the real hour.

use super::{Cue, PixBuf, kit::*};

pub(super) fn fill_blossom(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = unit(ph);
    let k = size as f32;
    let bloom = if cue.resting { 1.0 } else { lerp(0.10, 1.0, ease(0.0, 0.95, cue.progress)) };
    let breeze = 0.5 + wander(t * 0.2, 1);

    // Sun height from the clock: 1 at noon, 0 at six, -1 at midnight
    let sun = ((cue.hour - 6.0) / 12.0 * 3.14159).sin();
    let (day, dark) = (ease(0.05, 0.42, sun), ease(0.02, -0.28, sun));
    let sky = |v: f32| {
        let low = ramp(&[c(0x4A5A9C), c(0xA878AC), c(0xF09C98), c(0xFFD6A4)], v);
        let noon = ramp(&[c(0x4A94D8), c(0x7CBCEA), c(0xB4DEF2), c(0xF0F2E4)], v);
        let late = ramp(&[c(0x0A1030), c(0x141E4C), c(0x26346C), c(0x46508A)], v);
        mix(mix(low, noon, day), late, dark)
    };
    let tint = |col: C| { let m = mix(col, [col[0] * 0.30, col[1] * 0.36, col[2] * 0.62], dark); mix(m, [m[0] * 1.06, m[1] * 0.86, m[2] * 0.86], (1.0 - day) * (1.0 - dark)) };
    let floor = h * 0.80;
    let land = h * 0.66;

    cv.fill(|px, py| {
        let v = band(py as f32 / land, 11.0, px / size, py / size);
        let mut col = sky(v);
        let id = px as i64 + py as i64 * 4099;
        if dark > 0.0 && rnd(id, 2) > 0.990 { col = mix(col, c(0xFFFFFF), dark * (0.3 + 0.6 * wander(t * 0.7, id as u64 % 77 + 300))); }
        let x = px as f32 / k + t * 0.35;
        let puff = rough(x / 27.0, py as f32 / k / 5.5, 4) - 0.28 * (py as f32 / land - 0.42).abs();
        if puff > 0.56 { let top = rough(x / 27.0, (py as f32 / k - 1.6) / 5.5, 4) - 0.28 * (py as f32 / land - 0.42).abs() < 0.56; col = mix(col, tint(if top { c(0xFFFFFF) } else { c(0xDCD8EC) }), 0.78); }
        col
    });
    // Sun or moon on its arc
    let arc = if sun >= 0.0 { (cue.hour - 6.0) / 12.0 } else { ((cue.hour + 6.0) % 24.0) / 12.0 };
    let (ox, oy) = (w * lerp(0.14, 0.66, arc), h * (0.48 - 0.36 * (arc * 3.14159).sin()));
    cv.glow(ox, oy, 24.0 * k, if dark > 0.5 { c(0xAABCFF) } else { c(0xFFDC98) }, 0.34);
    cv.disc(ox, oy, 5.5 * k, 5.5 * k, if dark > 0.5 { c(0xF4F2E0) } else { c(0xFFF6D0) });

    // Fuji
    let (fx, peak) = (w * 0.37, h * 0.25);
    for px in 0..cv.w {
        let d = (px as f32 - fx) / k;
        let top = peak + k * (((d.abs() - 4.5).max(0.0) / 1.0).powf(0.90) * 0.92 + 0.8 * noise(d / 2.0, 0.0, 10));
        for py in top as i32..land as i32 {
            let down = (py as f32 - peak) / k;
            let gully = noise(d / (1.5 + down * 0.07) + 40.0, down / 16.0, 11);
            let snow = down < 11.0 + 13.0 * gully;
            let lit = d < -1.0 + 5.0 * (gully - 0.5);
            let col = if snow { if lit { c(0xFFFFFF) } else { c(0xC2CCE8) } } else if lit { c(0x7A86B4) } else { c(0x5C689C) };
            cv.set(px, py, mix(tint(col), sky(0.95), ease(0.2, 1.0, (py as f32 - top) / (land - peak)) * 0.45));
        }
    }
    // Low hills, then an orchard in matching bloom
    for (n, (base, tall, hue)) in [(0.63, 8.0, 0x7C9AA0), (0.675, 6.0, 0x5E8A6C)].into_iter().enumerate() {
        for px in 0..cv.w {
            let top = h * base - tall * k * noise(px as f32 / k / 23.0, n as f32 * 5.0, 12);
            for py in top as i32..floor as i32 + size { let d = (py as f32 - top) / k; cv.set(px, py, tint(scale(c(hue), if d < 1.0 { 1.16 } else { 1.0 - 0.012 * d }))); }
        }
    }
    for i in 0..(w / (8.5 * k)) as i64 + 1 {
        let x = (i as f32 * 8.5 + rnd(i, 13) * 5.0) * k;
        let y = h * 0.705 + 4.0 * k * rnd(i, 14);
        cv.rect(x as i32, y as i32, size, 4 * size, tint(c(0x5A3E3C)));
        cluster(&mut cv, x, y - 1.5 * k, 4.2 * k, size, i + 900, bloom, &tint);
    }

    tree(&mut cv, w, h, k, size, t, bloom, breeze, &tint);

    // Veranda: boards, rail and post
    for py in floor as i32..cv.h { for px in 0..cv.w {
        let d = (py as f32 - floor) / k;
        let plank = (px as f32 - w * 0.5) / k / (6.0 + d * 0.55) + 80.0;
        let grain = noise(plank.floor() * 5.0 + (px as f32 / k) / 11.0, d * 0.8, 15);
        let col = if d < 1.0 { c(0xD89C68) } else { scale(c(0xB07848), if plank.fract() < 0.07 { 0.56 } else { 0.84 + 0.22 * (grain * 3.0).floor() / 2.0 - 0.006 * d }) };
        cv.set(px, py, tint(col));
    } }
    let rail = (floor - 13.0 * k) as i32;
    for (dy, tall) in [(0, 2), (6, 1)] { cv.rect(0, rail + dy * size, cv.w, tall * size, tint(c(0x9A5C3C))); cv.rect(0, rail + dy * size, cv.w, size, tint(c(0xC88454))); }
    let mut x = 6.0 * k;
    while x < w { cv.rect(x as i32, rail, 2 * size, 13 * size, tint(c(0x8A5036))); cv.rect(x as i32, rail, size, 13 * size, tint(c(0xB8744A))); x += 23.0 * k; }

    // Post, eave and a glass wind chime
    let post = (w * 0.055) as i32;
    cv.rect(post, 0, 4 * size, floor as i32 + 2 * size, tint(c(0x7E4A34)));
    cv.rect(post, 0, size, floor as i32 + 2 * size, tint(c(0xB8744A)));
    cv.rect(0, 0, cv.w, 3 * size, tint(c(0x5E3630)));
    cv.rect(0, 3 * size, cv.w, size, tint(c(0x9A5C3C)));
    if let Some(time) = &cue.clock {
        // A split cloth banner, one panel per digit, stirring at the hem
        let wide = clock_w(time) + 8;
        let x = (w * 0.335) as i32 - wide * size / 2;
        cv.rect(x - 2 * size, 5 * size, (wide + 4) * size, size, tint(c(0xC88454)));
        let cloth = if cue.resting { [c(0x8E3A54), c(0xB04E66)] } else { [c(0x24406E), c(0x345488)] };
        for i in 0..wide {
            let slit = (i - wide / 2).rem_euclid(9) == 0 && i > 2 && i < wide - 3;
            let hem = 17 + (breeze * (t * 1.4 + i as f32 * 0.35).sin() * 0.9).round() as i32;
            for j in 0..hem {
                if slit && j > 14 { continue; }
                let fold = (i as f32 * 0.7 + t * 1.1 + j as f32 * 0.12).sin() > 0.55;
                cv.rect(x + i * size, (6 + j) * size, size, size, tint(if j == hem - 1 { scale(cloth[0], 0.75) } else { cloth[fold as usize] }));
            }
        }
        let mut dx = 4;
        for ch in time.chars() {
            cv.digit(x + dx * size, 8 * size, size, ch, |_, _| (mix(tint(c(0xFFF8EC)), c(0xFFF0D0), 0.75 * dark), cue.lit()));
            dx += glyph_w(ch) + 1;
        }
    }
    let bell = (w * 0.155, 10.0 * k);
    let swing = (breeze * (t * 1.9).sin() * 2.2).round() as i32;
    cv.rect(bell.0 as i32, 4 * size, size, 6 * size, tint(c(0xE8DCC8)));
    cv.sprite((bell.0 - 3.0 * k) as i32, bell.1 as i32, size, false, &[".bbbbb.", "bWbrbbb", "bbrrrbb", "bbbrbbb", ".b...b."], |ch| Some(tint(match ch { 'b' => c(0xA8DCE8), 'W' => c(0xFFFFFF), 'r' => c(0xE85A5A), _ => return None })));
    for j in 0..12 { let dx = swing * j / 8; if j < 4 { cv.rect(bell.0 as i32 + dx * size, (bell.1 + (5 + j) as f32 * k) as i32, size, size, tint(c(0xE8DCC8))); } else { cv.rect(bell.0 as i32 + (dx - 1) * size, (bell.1 + (5 + j) as f32 * k) as i32, 3 * size, size, tint(if j == 7 || j == 8 { c(0xE88AA0) } else { c(0xFFF6EA) })); } }

    still_life(&mut cv, w, floor, k, size, t, cue, dark, &tint);

    // Petals: a few during focus, a flurry on the break
    let many = w * h / (k * k) / if cue.resting { 85.0 } else { lerp(700.0, 240.0, bloom) };
    for i in 0..many as i64 {
        let speed = lerp(3.0, 7.0, rnd(i, 60));
        let run = t * speed + rnd(i, 61) * 300.0;
        let span = h / k + 6.0;
        let (n, y) = ((run / span) as i64, run % span - 3.0);
        let x = (rnd(i + n * 331, 62) * (w / k + 60.0) - y * (0.5 + 0.5 * breeze) + 4.0 * (t * 1.1 + i as f32).sin()).rem_euclid(w / k + 10.0) - 5.0;
        let col = tint([c(0xFFE4EC), c(0xFFC4D6), c(0xF8A4C0)][(i % 3) as usize]);
        let (px, py) = ((x * k) as i32, (y * k) as i32);
        if (t * 2.0 + i as f32) as i64 % 3 == 0 { cv.rect(px, py, size, size, col); } else { cv.rect(px, py, 2 * size, size, col); }
    }
    cv.into_buf(buf);
}

/// Blossom on a twig. Buds at first, then clusters that fill out.
#[allow(clippy::too_many_arguments)]
fn cluster(cv: &mut Canvas, x: f32, y: f32, r: f32, size: i32, id: i64, bloom: f32, tint: &dyn Fn(C) -> C) {
    let k = size as f32;
    let open = ease(rnd(id, 20) * 0.55, rnd(id, 20) * 0.55 + 0.45, bloom);
    let r = r * lerp(0.35, 1.0, open);
    let n = (r / k * 1.4) as i32 + 1;
    for j in -n..=n { for i in -n..=n {
        let (u, v) = (i as f32 * k / r / 1.25, j as f32 * k / r);
        let cell = i as i64 + j as i64 * 97 + id * 3001;
        if (u * u + v * v).sqrt() + 0.42 * (rnd(cell, 21) - 0.5) > 0.92 || rnd(cell, 22) > 0.30 + 0.68 * open { continue; }
        let light = -0.60 * v - 0.25 * u + 0.60 * (rnd(cell, 23) - 0.5);
        let col = if open < 0.25 { c(0xD8688C) } else if light > 0.36 { c(0xFFF2F6) } else if light > 0.02 { c(0xFFCBDB) } else if light > -0.34 { c(0xF4A2BE) } else { c(0xD07A9E) };
        cv.rect(x as i32 + i * size, y as i32 + j * size, size, size, tint(col));
    } }
}

#[allow(clippy::too_many_arguments)]
fn tree(cv: &mut Canvas, w: f32, h: f32, k: f32, size: i32, t: f32, bloom: f32, breeze: f32, tint: &dyn Fn(C) -> C) {
    let foot = (w * 0.895, h * 0.82);
    let bark = [c(0x3E2830), c(0x6A4644), c(0x9A6E5E)];
    let limb = |cv: &mut Canvas, pts: &[(f32, f32)], thick: f32, thin: f32| {
        let total = (pts.len() - 1) as f32;
        for (s, pair) in pts.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let n = (((b.0 - a.0).abs().max((b.1 - a.1).abs())) * 1.4) as i32 + 1;
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let wide = lerp(thick, thin, (s as f32 + u) / total);
                let (x, y) = (foot.0 + lerp(a.0, b.0, u) * k, foot.1 + lerp(a.1, b.1, u) * k);
                let half = (wide * 0.5).max(0.5);
                for d in 0..(wide.max(1.0)) as i32 { for e in 0..(wide.max(1.0)) as i32 {
                    let shade = if d == 0 || e == 0 { 2 } else if (d + e) as f32 > wide * 1.2 { 0 } else { 1 };
                    cv.rect((x - half * k) as i32 + d * size, (y - half * k) as i32 + e * size, size, size, tint(bark[shade]));
                } }
            }
        }
    };
    limb(cv, &[(0.0, 0.0), (-1.0, -14.0), (2.5, -27.0), (-1.5, -39.0), (3.0, -54.0), (9.0, -66.0)], 11.0, 5.0);
    limb(cv, &[(-1.0, -37.0), (-14.0, -45.0), (-25.0, -45.0), (-40.0, -52.0), (-57.0, -50.0), (-70.0, -55.0)], 6.0, 1.0);
    limb(cv, &[(2.0, -50.0), (-9.0, -59.0), (-23.0, -62.0), (-38.0, -67.0), (-52.0, -65.0)], 5.0, 1.0);
    limb(cv, &[(2.0, -30.0), (12.0, -39.0), (22.0, -41.0)], 5.0, 2.0);
    limb(cv, &[(-25.0, -45.0), (-32.0, -38.0), (-41.0, -36.0)], 3.0, 1.0);
    let spots: [(f32, f32, f32); 25] = [
        (-70.0, -55.0, 5.0), (-62.0, -52.0, 5.5), (-55.0, -55.0, 6.0), (-47.0, -50.0, 6.0), (-40.0, -55.0, 6.5), (-32.0, -49.0, 6.0), (-24.0, -49.0, 5.5), (-41.0, -36.0, 5.0), (-34.0, -38.0, 4.5),
        (-52.0, -65.0, 5.5), (-45.0, -69.0, 6.0), (-36.0, -65.0, 6.5), (-27.0, -67.0, 6.5), (-17.0, -62.0, 6.0), (-9.0, -66.0, 6.5), (0.0, -62.0, 6.0), (8.0, -69.0, 7.0), (14.0, -59.0, 6.5),
        (12.0, -42.0, 6.0), (21.0, -43.0, 6.5), (17.0, -51.0, 6.0), (-13.0, -49.0, 4.5), (-60.0, -61.0, 4.5), (5.0, -76.0, 7.0), (-20.0, -74.0, 6.5),
    ];
    for (i, (x, y, r)) in spots.into_iter().enumerate() {
        let sway = breeze * (t * 1.0 + i as f32 * 0.6).sin() * (-x / 70.0).max(0.0) * 1.3;
        cluster(cv, foot.0 + (x + sway.round()) * k, foot.1 + y * k, r * k, size, i as i64, bloom, tint);
    }
}

/// The cat, a cushion and the tea things.
#[allow(clippy::too_many_arguments)]
fn still_life(cv: &mut Canvas, w: f32, floor: f32, k: f32, size: i32, t: f32, cue: &Cue, dark: f32, tint: &dyn Fn(C) -> C) {
    let x = (w * 0.30) as i32;
    let y = (floor + 7.0 * k) as i32;
    for (j, (dx, wide)) in [(1, 18), (0, 20), (1, 18)].into_iter().enumerate() { cv.rect(x + (dx - 3) * size, y + j as i32 * size, wide * size, size, tint([c(0xE87868), c(0xC84E50), c(0x8E3440)][j])); }
    let calico = |ch: char, cell: i32| Some(tint(match ch { 'f' | 'F' => if cell % 7 < 2 { c(0x3A3038) } else if cell % 7 == 4 { c(0xE89048) } else { c(0xFFF6EA) }, 'e' => c(0x3A6A3A), 'n' => c(0xF2A0A0), _ => return None }));
    let patch = |rows: &[&str], cv: &mut Canvas, y: i32, shut: bool| for (j, row) in rows.iter().enumerate() { for (i, ch) in row.chars().enumerate() {
        let ch = if shut && ch == 'e' { 'n' } else { ch };
        // Curled up, the patches lie along her back instead
        let cell = if cue.resting { match i { 2..=5 => 4, 6..=8 => 0, _ => 3 } } else { (i as i32 / 3) * 2 + (j as i32 / 3) * 3 };
        if let Some(col) = calico(ch, cell) { cv.rect(x + i as i32 * size, y + j as i32 * size, size, size, col); }
    } };
    if cue.resting {
        let breath = ((t * 0.9).sin() > 0.3) as i32;
        patch(&CAT_ASLEEP[..2], cv, y - (5 + breath) * size, true);
        patch(&CAT_ASLEEP[1..], cv, y - 4 * size, true);
    } else {
        patch(&CAT, cv, y - 11 * size, wander(t * 0.8, 30) > 0.86);
        let flick = (1.6 * (t * 1.2).sin()).round() as i32;
        for (dx, dy) in [(2, -1), (1, -1), (0, -2), (-1, -3 + flick.min(0)), (-1 - flick.max(0), -4)] { cv.rect(x + dx * size, y + dy * size, size, size, tint(c(0x3A3038))); }
    }
    // Tray, pot and cup
    let tx = (w * 0.55) as i32;
    cv.rect(tx - 3 * size, y + size, 24 * size, size, tint(c(0x6A2E2C)));
    cv.rect(tx - 2 * size, y + 2 * size, 22 * size, size, tint(c(0x3E1C20)));
    cv.sprite(tx, y - 7 * size, size, false, &["....kk.....", "..kkkkkk...", ".gggggggg..", "gGggggggggg", "gggggggggg.", ".gggggggg..", "..kkkkkk...", "..........."], |ch| Some(tint(match ch { 'g' => c(0x4E7A72), 'G' => c(0xA8D0C0), 'k' => c(0x2E4A48), _ => return None })));
    cv.sprite(tx + 13 * size, y - 3 * size, size, false, &["wwwww", "wbbww", "wwwww", ".www."], |ch| Some(tint(match ch { 'w' => c(0xF4EEE0), 'b' => c(0x5A8AC0), _ => return None })));
    let warm = if cue.resting { 1.0 } else { 0.25 };
    for i in 0..9 {
        let u = (i as f32 / 9.0 + t * 0.10).fract();
        let sx = tx as f32 + 15.0 * k + 1.8 * k * (u * 7.0 + t * 0.6).sin() * (0.4 + u);
        for q in 0..size * size { cv.blend(sx as i32 + q % size, y - ((4.0 + u * 13.0) * k) as i32 + q / size, c(0xFFFFFF), 0.62 * (1.0 - u) * warm); }
    }
    if dark > 0.3 {
        // Paper lamp for the evenings
        let lx = (w * 0.45) as i32;
        cv.glow(lx as f32 + 2.5 * k, y as f32 - 4.0 * k, 27.0 * k, c(0xFFA850), 0.46 * dark);
        cv.rect(lx, y - 8 * size, 5 * size, 9 * size, c(0xFFDC98));
        for j in [0, 4, 8] { cv.rect(lx, y + (j - 8) * size, 5 * size, size, c(0x7A4A30)); }
    }
}
