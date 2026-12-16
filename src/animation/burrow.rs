//! A wombat with a miner's helmet digs towards a golden tomato while you focus, and naps
//! beside it while you rest.

use super::{Cue, PixBuf, kit::*};

const WOMBAT: [&str; 13] = [
    "..................yyyyy.....",
    ".................yyyyyyy....",
    "......BBBBBBBB.bYyyyyyyyw...",
    "...BBBBBBBBBBBbbkYYYYYYYw...",
    "..BBbbbbbbbbbbbBBBBBBBBk....",
    ".Bbbbbbbbbbbbbbbbbbbbebbb...",
    ".bbbbbbbbbbbbbbbbbbbbbbbbnn.",
    "bbbbbbbbbbbbbbbbbbbbbbbbbnn.",
    "dbbbbbbbbbbbbbbbbbbbbbblll..",
    "dbbbbbbbbbbbbbbbbbbbblll....",
    "ddbbbbbbbbbbbbbbbbbddd......",
    ".dddbbbbllllllbbbbddd.......",
    "..dddddllllllldddddd........",
];

const ASLEEP: [&str; 10] = [
    "........BBBBBBBB............",
    ".....BBBBBBBBBBBBBB.........",
    "...BBBbbbbbbbbbbbbBBB.......",
    "..BBbbbbbbbbbbbbbbbbBBBkk...",
    ".BBbbbbbbbbbbbbbbbbbbBBBBB..",
    ".bbbbbbbbbbbbbbbbbbbbbbbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbeebbbnn",
    "dbbbbbbbbbbbbbbbbbbbbbbbbbnn",
    "ddbbbbbbbbbbbbbbbbbddlllll..",
    ".ddddddddddddddddddddddd....",
];

const TOMATO: [&str; 9] = [
    "....g.g.....",
    "..gggGggg...",
    ".rrgggggrr..",
    "rwrrrgrrrrr.",
    "rwwrrrrrrrrr",
    "rwrrrrrrrrrr",
    "rrrrrrrrrrRr",
    ".rrrrrrrrRR.",
    "...RRRRRR...",
];

const FOSSIL: [&str; 7] = ["..oooo...", ".oOOOOo..", "oOooooOo.", "oOoOOoOo.", "oOoooOOo.", ".oOOOOo.o", "..oooooo."];
const BONE: [&str; 5] = ["oo.......oo", "oooooooooOo", ".OoooooooO.", "oooooooooOo", "oo.......oo"];
const GEMS: [&str; 7] = ["...v.....", "..vVv..c.", "..vVv.cCc", ".vvVv.cCc", ".vVVvvcCc", ".vVVvvCCc", "..vv..cc."];

fn fur(ch: char, shut: bool) -> Option<C> {
    Some(match ch {
        'B' => c(0xA87B58), 'b' => c(0x86603F), 'd' => c(0x5E4029), 'l' => c(0xB99573),
        'n' => c(0x2A1C1A), 'k' => c(0x4A3022),
        'e' => if shut { c(0x3A251A) } else { c(0x120C0A) },
        'y' => c(0xF2B632), 'Y' => c(0xB97F1C), 'w' => c(0xFFFBE0),
        _ => return None,
    })
}

pub(super) fn fill_burrow(buf: &mut PixBuf, pw: usize, ph: usize, cue: &Cue) {
    let mut cv = Canvas::new(pw, ph);
    let (w, h) = (pw as f32, ph as f32);
    let t = cue.tick as f32 * 0.1;
    let size = ((h / 84.0).round() as i32).max(1);
    let k = size as f32;

    let ground = h * 0.25;
    let turf = |x: f32| ground + 2.2 * k * (x / w * 9.0).sin() + 1.4 * k * (x / w * 23.0 + 1.0).sin();
    // The tunnel: down from a hole on the left, then rolling along to the den on the right
    let (mouth, den) = (w * 0.10, w * 0.90);
    let path = |x: f32| {
        let u = ((x - mouth) / (w * 0.36)).clamp(0.0, 1.0);
        let u = u * u * (3.0 - 2.0 * u);
        lerp(ground + 2.0 * k, h * 0.66, u) + 3.0 * k * (x / w * 15.0).sin() * u
    };
    let bore = 9.0 * k;
    let dug = if cue.resting { 1.0 } else { cue.progress };
    let face = lerp(mouth + 27.0 * k, den - 21.0 * k, dug);
    let done = dug >= 0.995;

    let nose = (face + 2.0 * k, path(face));
    // Lanterns go up behind the wombat as the tunnel grows
    let lamps: Vec<(f32, f32)> = (0..9).map(|i| w * (0.20 + 0.085 * i as f32)).filter(|x| *x < face - 24.0 * k)
        .map(|x| (x, path(x) - bore + 3.0 * k)).filter(|(x, y)| *y > turf(*x) + 5.0 * k).collect();
    let den_glow = if done { 1.0 } else { 0.22 + 0.06 * (t * 1.3).sin() };
    let heart = (den, path(den) - 1.0 * k);

    let light = |x: f32, y: f32| {
        let mut l = 0.0;
        for (i, &(lx, ly)) in lamps.iter().enumerate() {
            let flick = 0.92 + 0.12 * wander(t * 3.0, 40 + i as u64);
            l += flick * 105.0 * k * k / ((x - lx).powi(2) + (y - ly).powi(2) + 110.0 * k * k);
        }
        if !cue.resting { l += 100.0 * k * k / ((x - nose.0 - 6.0 * k).powi(2) + (y - nose.1).powi(2) + 90.0 * k * k); }
        l
    };
    let steps = |v: f32| (v * 7.0).round() / 7.0;

    cv.fill(|px, py| {
        let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
        let grass = turf(x);
        let id = (px as i64) + (py as i64) * 4099;
        if y < grass {
            let v = y / ground;
            let sky = mix(c(0x0D1230), c(0x3B3566), v);
            let dusk = mix(sky, c(0xC9697A), ((v - 0.62) / 0.5).clamp(0.0, 1.0) * 0.55);
            if rnd(id, 1) > 0.992 && v < 0.75 { return mix(dusk, c(0xE8E6FF), 0.35 + 0.5 * wander(t * 0.8, 900 + id as u64 % 97)); }
            return dusk;
        }
        // Inside the dug tunnel, or the den at its end
        // `wall` is how far into the earth we are, in units of k: negative means hollow
        let rough = 1.2 * (rnd((x / (2.0 * k)) as i64, 3) - 0.5);
        let slope = (path(x + k) - path(x - k)) / (2.0 * k);
        let tube = (y - path(x)).abs() / k / (1.0 + slope * slope).sqrt() - 9.0 + rough;
        let end = if done { x - den } else { x - face - 3.0 * k } / k;
        // Round off the digging face
        let tube = if end > -6.0 { ((tube + 9.0).max(0.0).powi(2) + ((end + 6.0) * 1.35).powi(2)).sqrt() - 9.0 } else { tube };
        let tube = tube.max((mouth - 5.0 * k - x) / k);
        let (dx, dy) = ((x - den) / (17.0 * k), (y - path(den)) / (12.0 * k));
        let wall = tube.min(((dx * dx + dy * dy).sqrt() - 1.0) * 12.0 + rough);
        let warm = steps(light(x, y));
        let gold = den_glow * 260.0 * k * k / ((x - heart.0).powi(2) + (y - heart.1).powi(2) + 150.0 * k * k);
        if wall < 0.0 {
            let back = scale(c(0x2A1A18), if wall > -1.6 && y < path(x) { 0.55 } else { 0.85 + 0.25 * rnd(id, 4) });
            let lit = |i: usize| back[i] * (0.42 + warm * [2.0, 1.5, 0.9][i] + gold * [2.4, 1.7, 0.7][i]);
            return [lit(0), lit(1), lit(2)];
        }
        // Layers of earth: topsoil, clay, bedrock
        let depth = (y - grass) / (h - ground);
        let wavy = depth + 0.030 * (x / w * 13.0).sin() + 0.016 * (x / w * 31.0).sin();
        if y < grass + 2.0 * k { return scale(if rnd(id, 5) > 0.5 { c(0x4F8A3C) } else { c(0x3C6E33) }, 0.85); }
        let soil = if wavy < 0.13 { c(0x5A3A28) } else if wavy < 0.42 { c(0x7A4A30) } else if wavy < 0.76 { c(0x66413A) } else { c(0x463844) };
        // Chunky speckle: pebbles two pixels wide
        let grit = rnd((px / (2 * size)) as i64 + (py / size) as i64 * 977, 6);
        let mut col = scale(soil, if grit > 0.93 { 1.32 } else if grit < 0.10 { 0.76 } else { 0.96 + 0.08 * rnd(id, 7) });
        if wavy > 0.76 && grit > 0.80 { col = scale(c(0x5B4B5C), 1.0); }
        // Lamplight catches the lip of the tunnel and soaks a little way into the soil
        let soak = if wall < 1.3 { 1.35 } else { 0.55 / (1.0 + wall * 0.09) };
        let l = |i: usize| col[i] * (0.58 + soak * (warm * [1.0, 0.72, 0.42][i] + gold * [1.0, 0.7, 0.2][i]));
        [l(0), l(1), l(2)]
    });

    // Things in the ground, waiting to be noticed
    let bright = |x: f32, y: f32| 0.50 + (light(x, y) * 1.1).min(0.9);
    for (fx, dy, art) in [(0.36, -17.0, &FOSSIL[..]), (if cue.clock.is_some() { 0.64 } else { 0.53 }, 13.5, &GEMS[..]), (0.70, -18.0, &BONE[..]), (if cue.clock.is_some() { 0.16 } else { 0.28 }, 17.0, &BONE[..]), (0.80, 16.0, &FOSSIL[..])] {
        let (x, y) = (w * fx, path(w * fx) + dy * k);
        let b = bright(x, y);
        let shine = 0.85 + 0.35 * wander(t * 1.6, 70);
        cv.sprite(x as i32, y as i32, size, false, art, |ch| Some(match ch {
            'o' => scale(c(0xD9C9A3), b), 'O' => scale(c(0x9C8867), b),
            'v' => scale(c(0x8A4FD0), b * shine), 'V' => scale(c(0xD9A8FF), b * shine),
            'c' => scale(c(0x2FA7A0), b * shine), 'C' => scale(c(0xA6FFF0), b * shine),
            _ => return None,
        }));
    }
    if let Some(time) = &cue.clock {
        // Crystals grown into the bedrock
        let x = (w * 0.42) as i32 - clock_w(time) * size / 2;
        let y = (h - 14.0 * k) as i32;
        cv.glow(w * 0.42, y as f32 + 5.5 * k, 30.0 * k, c(0x7A4AE8), 0.24 * cue.lit());
        cv.clock(x, y, size, time, (c(0x1A1226), 0.85), |i, j| {
            let facet = (i * 2 + j * 3).rem_euclid(7);
            let shine = 0.88 + 0.22 * wander(t * 0.9 + i as f32 * 0.25, 75);
            (scale([c(0xF0DCFF), c(0xC79CFF), c(0xB07CF4), c(0xC79CFF), c(0x9C66E4), c(0xC79CFF), c(0xDDBEFF)][facet as usize], shine), 0.35 + 0.65 * cue.lit())
        });
    }
    // Roots
    for i in 0..9i64 {
        let x = w * (0.16 + 0.095 * i as f32);
        let len = k * lerp(5.0, 15.0, rnd(i, 11));
        for j in 0..len as i32 {
            let u = j as f32 / len;
            let off = 2.2 * k * (u * 5.0 + i as f32).sin() * u;
            if rnd(j as i64 + i * 50, 12) > 0.12 { cv.set((x + off) as i32, (turf(x) + 2.0 * k) as i32 + j, c(0x3E2A1E)); }
        }
    }
    trees(&mut cv, w, k, t, &turf);

    for (i, &(x, y)) in lamps.iter().enumerate() {
        let f = 0.9 + 0.2 * wander(t * 3.0, 40 + i as u64);
        let (px, py) = (x as i32, y as i32);
        cv.rect(px, py - 3 * size, size, 3 * size, c(0x2A1B14));
        cv.rect(px - size, py, 3 * size, size, c(0x6B4A22));
        cv.rect(px - size, py + size, 3 * size, 2 * size, scale(c(0xFFC04D), f));
        cv.set(px, py + size, c(0xFFF3C4));
        cv.rect(px - size, py + 3 * size, 3 * size, size, c(0x6B4A22));
    }

    // The prize
    let floor = path(den) + 10.0 * k;
    let pulse = 0.55 + 0.45 * den_glow + 0.06 * (t * 1.7).sin();
    let tx = den + if cue.resting { 3.0 * k } else { -6.0 * k };
    cv.sprite(tx as i32, (floor - 9.0 * k) as i32, size, false, &TOMATO, |ch| Some(scale(match ch {
        'r' => c(0xFFA928), 'R' => c(0xC9701A), 'w' => c(0xFFF2B8), 'g' => c(0x6FBF4A), 'G' => c(0x3F8A35), _ => return None,
    }, pulse)));

    if cue.resting {
        // Curled up in the den, breathing slowly
        let breath = ((t * 1.1).sin() > 0.2) as i32;
        let (x, y) = ((den - 25.0 * k) as i32, floor as i32 - 10 * size);
        cv.sprite(x, y - breath * size, size, false, &ASLEEP[..5], |ch| fur(ch, true));
        cv.sprite(x, y + 5 * size, size, false, &ASLEEP[5..], |ch| fur(ch, true));
        if breath == 1 { cv.sprite(x, y + 4 * size, size, false, &ASLEEP[4..5], |ch| fur(ch, true)); }
        for i in 0..3 {
            let u = (t * 0.16 + i as f32 / 3.0).fract();
            let (zx, zy) = (den - 1.0 * k + u * 5.0 * k + 1.5 * k * (u * 8.0).sin(), floor - 11.0 * k - u * 15.0 * k);
            let s = if u > 0.5 { size } else { size.max(2) / 2 };
            cv.sprite(zx as i32, zy as i32, s, false, &["zzzz", "..z.", ".z..", "zzzz"], |ch| (ch == 'z').then(|| scale(c(0xCFE0FF), 1.0 - u * 0.6)));
        }
    } else {
        let stride = (cue.tick / 2 % 4) as i32;
        let rock = if stride % 2 == 0 { 0 } else { size };
        let (x, y) = ((face - 24.0 * k) as i32, (path(face - 10.0 * k) + bore) as i32 - 16 * size + rock);
        let foot = y + 13 * size - rock;
        // Back legs brace, front claws take turns
        for (i, lx) in [8, 3].into_iter().enumerate() {
            let col = c(if i == 0 { 0x4A3022 } else { 0x6E4C32 });
            cv.rect(x + lx * size, foot - 2 * size, 4 * size, 4 * size, col);
            cv.rect(x + lx * size, foot + 2 * size, 5 * size, size, scale(col, 0.75));
        }
        cv.sprite(x, y, size, false, &WOMBAT, |ch| fur(ch, false));
        let reach = [[0, 2], [2, 1], [4, -1], [2, 0]][stride as usize];
        for (i, lead) in [0, 2].into_iter().enumerate() {
            let [dx, dy] = if lead == 0 { reach } else { [4 - reach[0], 1 - reach[1]] };
            let (px, py) = (x + (18 + i as i32 * 3 + dx) * size, y + (10 + dy) * size);
            cv.rect(px, py, 4 * size, 2 * size, c(if i == 0 { 0x6E4C32 } else { 0x86603F }));
            cv.rect(px + 4 * size, py, size, 2 * size, c(0xE8DCC0));
        }
        cv.glow(nose.0 + 1.0 * k, y as f32 + 3.0 * k, 13.0 * k, c(0xFFE9A8), 0.34);
        // Dirt flying out behind
        for i in 0..14i64 {
            let life = t * 1.1 + rnd(i, 21) * 3.0;
            let (n, u) = (life as i64, life.fract());
            let x = face + 2.0 * k - u * k * lerp(12.0, 34.0, rnd(i + n * 20, 22));
            let y = nose.1 + 4.0 * k - k * (26.0 * u * lerp(0.5, 1.0, rnd(i + n * 20, 23)) - 30.0 * u * u);
            if y < path(x) + bore { cv.rect(x as i32, y as i32, size, size, c(if i % 3 == 0 { 0xA8714A } else { 0x7A4A30 })); }
        }
    }
    cv.into_buf(buf);
}

/// Gum trees along the skyline
fn trees(cv: &mut Canvas, w: f32, k: f32, t: f32, turf: &impl Fn(f32) -> f32) {
    for (i, fx) in [0.27, 0.46, 0.60, 0.79, 0.95].into_iter().enumerate() {
        let x = w * fx;
        let foot = turf(x);
        let tall = foot * lerp(0.52, 0.80, rnd(i as i64, 31));
        for j in 0..tall as i32 {
            let bend = 1.6 * k * (j as f32 / tall * 3.0 + i as f32).sin();
            for d in 0..(2.0 * k) as i32 { cv.set((x + bend) as i32 + d, foot as i32 - j, if d == 0 { c(0x8C7F8E) } else { c(0x5A4E66) }); }
        }
        for n in 0..6i64 {
            let id = n + i as i64 * 10;
            let sway = (t * 0.7 + n as f32).sin() * 0.6 * k;
            let (cx, cy) = (x + (rnd(id, 32) - 0.5) * 15.0 * k + sway, foot - tall + (rnd(id, 33) - 0.35) * 8.0 * k);
            let r = k * lerp(2.6, 4.6, rnd(id, 34));
            cv.disc(cx, cy, r * 1.5, r, c([0x1F3A3A, 0x27473F, 0x2F5446][(n % 3) as usize]));
        }
    }
}
