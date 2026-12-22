//! Movement. Every shake, punch and letter animation is a smooth function of time, so the
//! renderer can ask where things were at any instant inside the shutter and blur for real.
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub sx: f32,
    pub sy: f32,
    pub rot: f32,
    pub rx: f32,
    pub ry: f32,
    pub opacity: f32,
}
impl Default for Pose {
    fn default() -> Self {
        Pose { x: 0.0, y: 0.0, scale: 1.0, sx: 1.0, sy: 1.0, rot: 0.0, rx: 0.0, ry: 0.0, opacity: 1.0 }
    }
}
impl Pose {
    pub fn then(self, o: Pose) -> Pose {
        Pose {
            x: self.x + o.x,
            y: self.y + o.y,
            scale: self.scale * o.scale,
            sx: self.sx * o.sx,
            sy: self.sy * o.sy,
            rot: self.rot + o.rot,
            rx: self.rx + o.rx,
            ry: self.ry + o.ry,
            opacity: self.opacity * o.opacity,
        }
    }
}

pub fn hash(n: i32, seed: i32) -> f32 {
    let mut h = (n.wrapping_mul(374761393) ^ seed.wrapping_mul(668265263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}
/// Smooth noise in -1..1 with continuous acceleration, so fast shakes still read as one movement.
pub fn noise(x: f32, seed: i32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let n = i as i32;
    let g = |k: i32| hash(n + k, seed) * 2.0 - 1.0;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (a, b) = (g(0) * f, g(1) * (f - 1.0));
    let grad = (a + (b - a) * u) * 1.7;
    let v = g(7) + (g(8) - g(7)) * u;
    grad * 0.45 + v * 0.75
}
fn fbm(x: f32, seed: i32) -> f32 {
    noise(x, seed) * 0.72 + noise(x * 2.13, seed + 31) * 0.28
}

pub fn spring(x: f32, bounce: f32) -> f32 {
    // 0 to 1 with overshoot
    if x <= 0.0 {
        return 0.0;
    }
    let d = 6.5 - bounce * 2.6;
    1.0 - (-d * x * 1.35).exp() * (x * (4.0 + 7.0 * bounce)).cos()
}
fn out_expo(x: f32) -> f32 {
    if x >= 1.0 {
        1.0
    } else if x <= 0.0 {
        0.0
    } else {
        (1.0 - 2f32.powf(-10.0 * x)) / (1.0 - 2f32.powi(-10))
    }
}
fn out_quint(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(5)
}

/// Movement effects. `t` is seconds since the effect began, `p` its settings.
pub fn motion(id: &str, p: &[f32], t: f32, dur: f32) -> Pose {
    let mut o = Pose::default();
    let g = |i: usize| p.get(i).copied().unwrap_or(0.0);
    if t < 0.0 {
        return o;
    }
    let tail = ((dur - t) / 0.12).clamp(0.0, 1.0); // never snap back when the clip ends
    match id {
        // strength, speed, roll, zoom punch, falloff, (blur), (rgb)
        "shake" => {
            let env = (-g(4) * t).exp() * if g(4) > 0.01 { 1.0 } else { tail };
            let a = g(0) * env;
            let f = t * g(1);
            let kick = (t * 90.0).min(1.0); // full force within a frame, but still a movement
            o.x = fbm(f, 11) * a * 0.15 * kick;
            o.y = fbm(f + 40.0, 23) * a * 0.13 * kick;
            o.rot = fbm(f * 0.8 + 9.0, 37) * g(2) * env * 0.12 * kick;
            o.scale = 1.0 + g(3) * env * 0.35 * kick + a * 0.05;
            o.rx = fbm(f * 0.7, 51) * a * 0.16;
            o.ry = fbm(f * 0.7 + 5.0, 67) * a * 0.16;
        }
        // hit straight along one direction and ring out
        "recoil" => {
            let env = (-g(3) * t).exp();
            let w = (t * g(1) * TAU).cos() * env * (t * 120.0).min(1.0);
            let a = g(2).to_radians();
            o.x = a.cos() * w * g(0) * 0.16;
            o.y = -a.sin() * w * g(0) * 0.16;
            o.scale = 1.0 + 0.10 * g(0) * env;
            o.rot = w * 0.03 * g(0);
        }
        // zoom, roll, falloff
        "punch" => {
            let e = (-g(2) * t).exp() * (t * 60.0).min(1.0);
            o.scale = 1.0 + g(0) * e;
            o.rot = g(1).to_radians() * e;
        }
        // bpm, zoom, roll, sharpness
        "pulse" => {
            let beat = 60.0 / g(0).max(20.0);
            let n = (t / beat).floor();
            let x = t - n * beat;
            let e = (-g(3) * x).exp() * (x * 60.0).min(1.0) * tail;
            let side = if n as i32 % 2 == 0 { 1.0 } else { -1.0 };
            o.scale = 1.0 + g(1) * e;
            o.rot = side * g(2).to_radians() * e;
        }
        // angle, speed, falloff
        "swing" => {
            let e = (-g(2) * t).exp() * tail;
            let w = (t * g(1) * TAU).sin() * e;
            o.ry = g(0).to_radians() * w;
            o.rot = g(0).to_radians() * 0.12 * (t * g(1) * TAU).cos() * e * (t * 12.0).min(1.0);
            o.scale = 1.0 + 0.16 * e * (g(0) / 45.0).abs();
        }
        // amount, speed: a tripod that is really a person
        "handheld" => {
            let (a, f) = (g(0), t * g(1));
            o.x = fbm(f, 3) * a * 0.018;
            o.y = fbm(f + 20.0, 5) * a * 0.022;
            o.rot = fbm(f * 0.6, 7) * a * 0.012;
            o.scale = 1.0 + a * 0.05 + noise(f * 0.3, 13) * a * 0.008;
        }
        // from, to
        "push" => {
            let x = (t / dur.max(0.01)).clamp(0.0, 1.0);
            o.scale = g(0) * (g(1) / g(0).max(0.01)).powf(x);
        }
        // turns, settle time
        "spin" => {
            let x = 1.0 - out_expo(t / g(1).max(0.05));
            o.rot = -g(0) * TAU * x;
            o.scale = 1.0 + 0.8 * x * (1.0 - x) * 2.0;
        }
        // distance, angle, settle time: arrive from far away over mirrored edges
        "whip" => {
            let x = 1.0 - out_expo(t / g(2).max(0.05));
            let a = g(1).to_radians();
            o.x = a.cos() * g(0) * x;
            o.y = -a.sin() * g(0) * x;
        }
        // jumps, size: a new framing every few frames
        "stutter" => {
            let n = (t * g(0)).floor() as i32;
            let x = t * g(0) - n as f32;
            let e = (-5.0 * x).exp() * tail;
            o.scale = 1.0 + g(1) * tail * (0.25 + 0.75 * hash(n, 5));
            o.x = (hash(n, 6) - 0.5) * g(1) * 0.5 * tail;
            o.y = (hash(n, 7) - 0.5) * g(1) * 0.4 * tail;
            o.rot = (hash(n, 8) - 0.5) * 0.12 * g(1) * e;
        }
        // turns, axis, settle: the whole picture goes over and lands
        "flip" => {
            let x = (t / g(2).max(0.05)).min(1.0);
            let e = 1.0 - (1.0 - x).powi(4);
            let a = g(0) * TAU * (1.0 - e);
            if g(1) > 0.5 {
                o.rx = a;
            } else {
                o.ry = a;
            }
            o.scale = 1.0 + 0.28 * (x * PI).sin();
        }
        // strength, speed, falloff
        "jelly" => {
            let e = (-g(2) * t).exp() * tail;
            let w = (t * g(1) * TAU).sin() * e * g(0);
            o.sx = 1.0 + 0.16 * w;
            o.sy = 1.0 - 0.16 * w;
            o.scale = 1.0 + 0.17 * e * g(0);
            o.rot = 0.02 * (t * g(1) * 0.7 * TAU).sin() * e * g(0);
        }
        "parallax" => {
            let w = t * g(2) * TAU;
            let a = (t / 0.5).min(1.0);
            let a = a * a * (3.0 - 2.0 * a);
            o.ry = g(0).to_radians() * w.sin() * a;
            o.rx = g(1).to_radians() * (w * 0.7 + 1.0).sin() * a;
            o.scale = 1.0 + (g(0) + g(1)) / 45.0 * 0.32 * a;
        }
        // height, impact, fall time: comes from above the lens and hits
        "pound" => {
            let f = g(2).max(0.02);
            if t < f {
                let x = t / f;
                o.scale = 1.0 + g(0) * (1.0 - x * x);
            } else {
                let s = t - f;
                let e = (-6.5 * s).exp();
                let k = (s * 90.0).min(1.0);
                o.scale = 1.0 - 0.0 * e + 0.05 * g(1) * e;
                o.x = fbm(s * 15.0, 61) * 0.12 * g(1) * e * k;
                o.y = (fbm(s * 15.0 + 7.0, 62) * 0.10 + (s * 40.0).cos() * 0.045) * g(1) * e * k;
                o.rot = fbm(s * 11.0, 63) * 0.05 * g(1) * e * k;
            }
        }
        "pendulum" => {
            let e = (-g(2) * t).exp();
            let a = g(0).to_radians() * (t * g(1) * TAU).sin() * e;
            o.rot = a;
            o.scale = 1.0 + (g(0) / 45.0) * 0.55 * e * (t * 4.0).min(1.0);
        }
        // bpm, zoom, steps: closer on every beat, then all the way back
        "snapzoom" => {
            let b = 60.0 / g(0).max(20.0);
            let n = (t / b).floor();
            let x = t - n * b;
            let c = g(2).round().max(1.0);
            let i = n % c;
            let e = 1.0 - (-16.0 * x).exp();
            let from = if i < 0.5 { if n > 0.5 { c - 1.0 } else { 0.0 } } else { i - 1.0 };
            o.scale = 1.0 + g(1) * (from + (i - from) * e);
        }
        // heartbeats per second, size
        "heart" => {
            let x = (t * g(0)).fract() / g(0).max(0.1);
            let b = |d: f32| if x > d { (-14.0 * (x - d)).exp() * ((x - d) * 50.0).min(1.0) } else { 0.0 };
            o.scale = 1.0 + g(1) * (b(0.0) + 0.6 * b(0.19)) * tail;
        }
        _ => {}
    }
    o
}

/// Clip entrances. `x` runs from 0 (gone) to 1 (in place). Exits play the same thing backwards.
pub fn clip_anim(id: &str, x: f32) -> Pose {
    let mut o = Pose::default();
    let e = out_expo(x);
    let r = 1.0 - e;
    match id {
        "fade" => o.opacity = x.clamp(0.0, 1.0),
        "zoom" => {
            o.scale = 1.0 + 1.4 * r;
            o.opacity = (x * 6.0).min(1.0);
        }
        "grow" => {
            o.scale = 0.25 + 0.75 * spring(x, 0.35);
            o.opacity = (x * 8.0).min(1.0);
        }
        "left" => o.x = -2.1 * r,
        "right" => o.x = 2.1 * r,
        "up" => o.y = 1.25 * r,
        "down" => o.y = -1.25 * r,
        "spin" => {
            o.rot = -PI * r;
            o.scale = 1.0 + 1.1 * r;
            o.opacity = (x * 8.0).min(1.0);
        }
        "flip" => {
            o.ry = -PI * r;
            o.scale = 1.0 - 0.45 * r;
            o.opacity = (x * 9.0).min(1.0);
        }
        "elastic" => {
            let s = spring(x, 1.0);
            o.scale = s.max(0.01);
            o.opacity = (x * 9.0).min(1.0);
        }
        "whip" => {
            let k = 1.0 - out_quint(x * 1.1);
            o.x = 4.5 * k;
        }
        "fall" => {
            let s = spring(x, 0.7);
            o.y = -1.3 * (1.0 - s);
            o.rot = 0.22 * (1.0 - s);
        }
        "far" => {
            o.scale = 0.04 + 0.96 * e;
            o.rot = 1.2 * r;
            o.opacity = (x * 6.0).min(1.0);
        }
        "tilt" => {
            o.ry = -1.35 * r;
            o.x = -0.5 * r;
            o.opacity = (x * 7.0).min(1.0);
        }
        "slam" => {
            let k = 1.0 - out_quint(x * 1.6);
            o.scale = 1.0 + 3.0 * k;
            o.opacity = (x * 7.0).min(1.0);
            let s = (x - 0.3).max(0.0);
            if s > 0.0 {
                let q = (-13.0 * s).exp();
                o.x += noise(s * 26.0, 3) * 0.05 * q;
                o.y += noise(s * 26.0, 4) * 0.05 * q;
            }
        }
        _ => {}
    }
    o
}

/// What an animation does to a single letter.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub rot: f32,
    pub rx: f32,
    pub ry: f32,
    pub opacity: f32,
    pub blur: f32,
    pub mask: f32,
    pub hot: f32,
    /** towards or away from the camera */
    pub z: f32,
    /** shows another letter instead, if above 0 */
    pub swap: f32,
}
impl Default for Glyph {
    fn default() -> Self {
        Glyph {
            x: 0.0,
            y: 0.0,
            sx: 1.0,
            sy: 1.0,
            rot: 0.0,
            rx: 0.0,
            ry: 0.0,
            opacity: 1.0,
            blur: 0.0,
            mask: 0.0,
            hot: 0.0,
            z: 0.0,
            swap: 0.0,
        }
    }
}

/// Text entrances: `x` is this letter's own progress, offsets are in units of the font size.
pub fn text_enter(id: &str, x: f32, i: i32, dist: f32) -> Glyph {
    let mut g = Glyph::default();
    if id == "none" {
        return g;
    }
    let e = out_expo(x);
    let r = 1.0 - e;
    let seen = |k: f32| (x * k).clamp(0.0, 1.0);
    match id {
        "slam" => {
            let k = 1.0 - out_quint(x * 1.25);
            g.sx = 1.0 + 4.0 * k;
            g.sy = g.sx;
            g.x = dist * 4.0 * k;
            g.opacity = seen(5.0);
            g.blur = 0.5 * k;
        }
        "rise" => {
            g.y = 1.15 * r;
            g.mask = 1.0;
            if x <= 0.0 {
                g.opacity = 0.0;
            }
        }
        "fall" => {
            g.y = -1.15 * r;
            g.mask = 1.0;
            if x <= 0.0 {
                g.opacity = 0.0;
            }
        }
        "blur" => {
            let s = 1.0 - (1.0 - x).powi(3);
            g.blur = 1.0 - s;
            g.opacity = seen(1.6);
            g.sx = 1.0 + 0.25 * (1.0 - s);
            g.sy = g.sx;
            g.x = dist * 0.25 * (1.0 - s);
        }
        "type" => g.opacity = if x > 0.0 { 1.0 } else { 0.0 },
        "pop" => {
            let s = spring(x * 1.1, 0.75).max(0.0);
            g.sx = s;
            g.sy = s;
            g.opacity = seen(9.0);
            g.rot = (1.0 - s) * 0.35 * if i % 2 == 0 { 1.0 } else { -1.0 };
        }
        "drop" => {
            let s = spring(x, 0.6);
            g.y = -2.4 * (1.0 - s);
            g.opacity = seen(6.0);
            g.rot = (1.0 - s) * 0.5 * (hash(i, 3) - 0.5);
        }
        "flip" => {
            let s = spring(x, 0.3);
            g.rx = -1.9 * (1.0 - s);
            g.y = 0.35 * (1.0 - s);
            g.opacity = seen(5.0);
        }
        "turn" => {
            g.ry = 2.4 * r;
            g.x = 0.8 * r;
            g.opacity = seen(5.0);
        }
        "scatter" => {
            let a = hash(i, 1) * TAU;
            let d = 1.5 + 3.5 * hash(i, 2);
            g.x = a.cos() * d * r;
            g.y = a.sin() * d * r;
            g.rot = (hash(i, 4) - 0.5) * 7.0 * r;
            g.sx = 1.0 + (hash(i, 5) * 2.0) * r;
            g.sy = g.sx;
            g.opacity = seen(5.0);
        }
        "stretch" => {
            let s = spring(x, 0.45);
            g.sy = 1.0 + 5.0 * (1.0 - s).max(-0.15);
            g.sx = 1.0 - 0.6 * (1.0 - s).clamp(-0.2, 1.0);
            g.opacity = seen(6.0);
        }
        "track" => {
            let s = out_quint(x);
            g.x = dist * 1.3 * (1.0 - s);
            g.opacity = seen(2.2);
            g.blur = 0.35 * (1.0 - s);
        }
        "slide" => {
            g.x = -3.2 * r;
            g.opacity = seen(5.0);
        }
        "flicker" => {
            let n = (x * 11.0).floor() as i32;
            g.opacity = if x >= 1.0 {
                1.0
            } else if x <= 0.0 {
                0.0
            } else if hash(n, i + 50) < x * 1.15 {
                1.0
            } else {
                0.06
            };
            g.hot = (1.0 - x).max(0.0);
        }
        "glitch" => {
            let n = (x * 12.0).floor() as i32;
            let k = if x >= 1.0 || x <= 0.0 { 0.0 } else { 1.0 - x };
            g.x = (hash(n, i / 3 + 9) - 0.5) * 2.6 * k;
            g.y = (hash(n, i + 77) - 0.5) * 0.5 * k;
            g.sx = 1.0 + (hash(n, i / 2 + 5) - 0.3) * 1.6 * k;
            g.opacity = if x <= 0.0 {
                0.0
            } else if k > 0.0 && hash(n, i + 33) < 0.22 {
                0.0
            } else {
                1.0
            };
        }
        "fade" => g.opacity = seen(1.0),
        "fly" => {
            let k = 1.0 - out_quint(x * 1.1);
            g.z = -1.72 * k;
            g.opacity = seen(4.0);
            g.blur = 0.35 * k;
            g.rot = (hash(i, 12) - 0.5) * 1.2 * k;
        }
        "away" => {
            g.z = 9.0 * r;
            g.opacity = seen(3.0);
        }
        "spin3d" => {
            let s = spring(x * 0.9, 0.25);
            g.ry = -TAU * (1.0 - s);
            g.opacity = seen(7.0);
            let k = 0.4 + 0.6 * s.min(1.0);
            g.sx = k;
            g.sy = k;
        }
        "tumble" => {
            g.rx = (hash(i, 21) * 5.0 + 2.0) * r;
            g.ry = (hash(i, 22) - 0.5) * 7.0 * r;
            g.rot = (hash(i, 23) - 0.5) * 4.0 * r;
            g.y = -1.6 * r;
            g.z = -0.9 * r * hash(i, 24);
            g.opacity = seen(6.0);
        }
        "door" => {
            let s = spring(x, 0.35);
            g.ry = 1.65 * (1.0 - s);
            g.x = -0.32 * (1.0 - s);
            g.opacity = seen(6.0);
        }
        "elastic" => {
            let s = spring(x * 0.85, 1.0);
            g.sx = s.max(0.0);
            g.sy = (2.0 - s).clamp(0.0, 2.2) * seen(4.0);
            g.opacity = seen(8.0);
        }
        "squash" => {
            let f = (x / 0.42).min(1.0);
            g.y = -2.2 * (1.0 - f * f);
            let q = if x > 0.42 {
                let s = x - 0.42;
                (-7.0 * s).exp() * (s * 22.0).cos()
            } else {
                -0.35 * f
            };
            g.sy = 1.0 - 0.45 * q;
            g.sx = 1.0 + 0.38 * q;
            if x > 0.42 {
                g.y = 0.18 * q;
            }
            g.opacity = seen(8.0);
        }
        "bounce" => {
            let mut t = x;
            let b = if t < 0.3636 {
                7.5625 * t * t
            } else if t < 0.7272 {
                t -= 0.5454;
                7.5625 * t * t + 0.75
            } else if t < 0.909 {
                t -= 0.8181;
                7.5625 * t * t + 0.9375
            } else {
                t -= 0.9545;
                7.5625 * t * t + 0.984375
            };
            g.y = -2.0 * (1.0 - b);
            g.opacity = seen(9.0);
        }
        "hinge" => {
            let s = spring(x * 0.8, 0.95);
            g.rot = 1.5 * (1.0 - s);
            g.y = 0.35 * (1.0 - s);
            g.opacity = seen(7.0);
        }
        "roll" => {
            g.x = -4.5 * r;
            g.rot = -4.5 * r;
            g.opacity = seen(5.0);
        }
        "whip" => {
            let k = 1.0 - out_quint(x * 1.15);
            g.x = 14.0 * k;
            g.sx = 1.0 + 1.6 * k;
            g.opacity = seen(6.0);
        }
        "decode" => {
            let n = (x * 13.0).floor() as i32;
            g.opacity = if x > 0.0 { 1.0 } else { 0.0 };
            if x < 1.0 {
                g.swap = 1.0 + hash(n, i + 60) * 997.0;
                g.hot = 0.65 * (1.0 - x);
            }
        }
        "unfold" => {
            let s = spring(x, 0.2).max(0.0);
            g.sy = s;
            g.y = -0.36 * (1.0 - s);
            g.opacity = seen(9.0);
        }
        "grow" => {
            let s = spring(x, 0.25).max(0.0);
            g.sx = s;
            g.sy = s;
            g.opacity = seen(9.0);
        }
        "spiral" => {
            let a = 5.0 * r + i as f32 * 0.6;
            let d = 4.0 * r;
            g.x = a.cos() * d;
            g.y = a.sin() * d;
            g.rot = 5.0 * r;
            g.sx = 1.0 - 0.6 * r;
            g.sy = g.sx;
            g.opacity = seen(4.0);
        }
        "wavein" => {
            g.y = 0.9 * r * (x * 9.0).cos();
            g.opacity = seen(3.5);
            g.rot = 0.35 * r;
        }
        "shutter" => {
            g.rx = 1.57 * r;
            g.opacity = seen(9.0);
        }
        "strobe" => {
            let n = (x * 9.0).floor() as i32;
            g.opacity = if x >= 1.0 || (x > 0.0 && n % 2 == 0) { 1.0 } else { 0.0 };
            g.hot = if n % 4 == 0 && x < 1.0 { 1.0 } else { 0.0 };
        }
        "rise_soft" => {
            let s = 1.0 - out_quint(x);
            g.y = 0.55 * s;
            g.blur = 0.6 * s;
            g.opacity = seen(1.8);
        }
        // tiny and tumbling in the middle, then every letter grows and turns into its place
        "gather" => {
            let c = x.clamp(0.0, 1.0);
            let s = 1.0 - (1.0 - c).powf(2.6);
            let r = 1.0 - s;
            let h = |k: i32| hash(i, k) - 0.5;
            let k = s.max(0.0);
            g.sx = k;
            g.sy = k;
            g.x = -dist * r;
            g.y = (0.75 - 0.42 * dist.abs() + 0.5 * h(31)) * r * k * 2.4;
            g.rx = -(0.75 + 0.9 * hash(i, 32)) * r * 1.25;
            g.ry = h(33) * 1.9 * r;
            g.rot = (h(34) * 1.5 + dist * 0.10) * r;
            g.opacity = seen(12.0);
        }
        // every other letter from above, the rest from below
        "split" => {
            let k = 1.0 - out_quint(x * 1.05);
            g.y = if i % 2 == 0 { -2.6 } else { 2.6 } * k;
            g.opacity = seen(4.0);
            g.blur = 0.25 * k;
        }
        // round the back of a circle and into place
        "carousel" => {
            let a = -PI * 1.15 * r;
            g.x = a.sin() * 2.6 - dist * (1.0 - a.cos()) * 0.5;
            g.z = (1.0 - a.cos()) * 2.4;
            g.ry = a * 0.9;
            g.opacity = seen(3.0);
        }
        // stands up from lying flat, and rocks once
        "domino" => {
            let s = spring(x, 0.7);
            let a = 1.5 * (1.0 - s);
            g.rot = a;
            g.x = 0.42 * a.sin();
            g.y = 0.34 * (1.0 - a.cos()).max(0.0) + 0.10 * a.abs();
            g.opacity = seen(7.0);
        }
        // a hand of cards that closes into a line
        "fan" => {
            let s = spring(((x - 0.28) / 0.72).max(0.0), 0.25);
            let k = 1.0 - s;
            g.rot = dist * 0.34 * k;
            g.x = -dist * 0.72 * k;
            g.y = (0.10 * dist * dist + 0.6) * k;
            g.opacity = seen(5.0);
        }
        "swoop" => {
            let a = 2.0 * r;
            g.x = -3.4 * r * a.cos();
            g.y = 1.9 * (a * 1.35).sin() * r.sqrt();
            g.rot = -1.3 * r;
            g.sx = 1.0 - 0.5 * r;
            g.sy = g.sx;
            g.opacity = seen(3.5);
            g.blur = 0.25 * r;
        }
        // flung apart, then pulled together too hard
        "magnet" => {
            let s = spring(x, 0.85);
            g.x = dist * 1.9 * (1.0 - s);
            g.sx = 1.0 + 0.5 * (1.0 - s).clamp(-0.2, 1.0);
            g.opacity = seen(5.0);
        }
        "rain" => {
            let f = (x / 0.45).min(1.0);
            let k = 1.0 - f * f;
            g.y = -5.5 * k;
            g.sy = 1.0 + 1.6 * k;
            g.sx = 1.0 - 0.35 * k;
            g.opacity = seen(6.0);
            if x > 0.45 {
                let s = x - 0.45;
                let q = (-8.0 * s).exp() * (s * 20.0).cos();
                g.sy = 1.0 - 0.32 * q;
                g.sx = 1.0 + 0.22 * q;
                g.y = 0.12 * q;
            }
        }
        // hangs from its top edge and swings out
        "hang" => {
            let a = 1.7 * (-4.2 * x).exp() * (x * 13.0).cos() * if x >= 1.0 { 0.0 } else { 1.0 - x * x * x };
            g.rot = a;
            g.x = -0.72 * a.sin();
            g.y = -0.72 * (1.0 - a.cos());
            g.opacity = seen(8.0);
        }
        "punch" => {
            let s = if x < 0.35 {
                1.55 * (x / 0.35).powf(0.6)
            } else {
                let q = (x - 0.35) / 0.65;
                1.0 + 0.55 * (1.0 - q).powi(3)
            };
            g.sx = s;
            g.sy = s;
            g.opacity = seen(9.0);
            g.rot = 0.12 * (s - 1.0).max(0.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
        }
        // there at once, white-hot, then cools down
        "lit" => {
            g.opacity = if x > 0.0 { 1.0 } else { 0.0 };
            let k = (1.0 - x.clamp(0.0, 1.0)).powi(2);
            g.hot = k;
            g.sx = 1.0 + 0.22 * k;
            g.sy = g.sx;
            g.blur = 0.25 * k;
        }
        // a line of light that opens up
        "tube" => {
            let f = (x / 0.35).min(1.0);
            let q = out_quint(((x - 0.3) / 0.7).max(0.0));
            g.sy = 0.025 + 0.975 * q;
            g.sx = (0.05 + 0.95 * f) * (1.0 + 0.5 * (1.0 - q));
            g.x = dist * 0.5 * (1.0 - q) * f;
            g.hot = 1.0 - q;
            g.opacity = seen(12.0);
        }
        // in too fast, brakes, tips forward
        "skid" => {
            let k = 1.0 - out_quint(x * 1.6);
            g.x = -12.0 * k;
            g.sx = 1.0 + 0.8 * k;
            if x > 0.22 {
                let s = x - 0.22;
                g.rot = 0.20 * (-6.0 * s).exp() * (s * 15.0).sin();
                g.x += 0.30 * (-6.0 * s).exp() * (s * 12.0).sin();
            }
            g.opacity = seen(8.0);
        }
        "smash" => {
            let f = (x / 0.3).min(1.0);
            g.z = -1.5 * (1.0 - f * f * f);
            g.opacity = seen(9.0);
            g.rx = -0.7 * (1.0 - f);
            if x > 0.3 {
                let s = x - 0.3;
                let q = (-9.0 * s).exp();
                g.y = noise(s * 30.0, i + 7) * 0.12 * q;
                g.rot = noise(s * 26.0, i + 19) * 0.12 * q;
            }
        }
        _ => {}
    }
    g
}

/// What letters do while they stay on screen. `beat` is the word index for captions.
pub fn text_idle(id: &str, t: f32, i: i32, n: i32, word: i32, words: i32, dur: f32, said: (f32, f32, f32)) -> Glyph {
    let mut g = Glyph::default();
    match id {
        "jitter" => {
            let k = (t * 15.0).floor() as i32;
            g.x = (hash(k, i * 3) - 0.5) * 0.07;
            g.y = (hash(k, i * 3 + 1) - 0.5) * 0.09;
            g.rot = (hash(k, i * 3 + 2) - 0.5) * 0.09;
        }
        "rumble" => {
            g.x = noise(t * 17.0, i + 3) * 0.035;
            g.y = noise(t * 19.0, i + 90) * 0.045;
            g.rot = noise(t * 13.0, i + 170) * 0.03;
        }
        "wave" => {
            let w = t * 5.0 - i as f32 * 0.45;
            g.y = w.sin() * 0.09;
            g.rot = w.cos() * 0.05;
        }
        "float" => {
            g.y = (t * 1.7 + i as f32 * 0.7).sin() * 0.035;
            g.rot = (t * 1.3 + i as f32).sin() * 0.02;
        }
        "neon" => {
            let k = (t * 24.0) as i32;
            let dead = i == n / 2 && hash(k / 2, 5) < 0.35;
            g.opacity = if dead { 0.25 } else { 0.94 + 0.06 * hash(k, 9) };
        }
        "swell" => {
            let s = 1.0 + 0.05 * t;
            g.sx = s;
            g.sy = s;
        }
        // captions: light up the word being said, and give it a little push
        "words" => {
            let _ = word;
            let x = said.0;
            if (0.0..1.0).contains(&x) {
                g.hot = 1.0;
                let k = 1.0 + 0.09 * (-x * 8.0).exp();
                g.sx = k;
                g.sy = k;
            }
        }
        // one word at a time, each in the place of the last
        "solo" | "solo_in" => {
            let s = said.1;
            let left = if said.0 <= 0.0 { 0.0 } else { s / said.0.max(1e-4) - s };
            let inn = if word == 0 { 1.0 } else { (s / 0.034).clamp(0.0, 1.0) };
            let out = if word == words - 1 { 1.0 } else { 1.0 - (-left / 0.034).clamp(0.0, 1.0) };
            g.opacity = if s < 0.0 { 0.0 } else { inn * out };
            let k = if id == "solo" { 1.0 - 0.13 * (-s.max(0.0) * 15.0).exp() } else { 1.0 } + 0.05 * s.max(0.0);
            g.sx = k;
            g.sy = k;
        }
        "ribbon" => {
            let w = t * 2.4 - i as f32 * 0.55;
            g.ry = w.sin() * 0.55;
            g.y = w.cos() * 0.045;
        }
        "pulsewave" => {
            let w = (t * 4.2 - i as f32 * 0.6).sin().max(0.0).powi(3);
            g.sx = 1.0 + 0.24 * w;
            g.sy = 1.0 + 0.24 * w;
            g.y = -0.05 * w;
        }
        "rattle" => {
            let x = (t * 0.9).fract() / 0.9;
            let e = (-7.0 * x).exp() * (t * 3.0).min(1.0);
            g.x = noise(t * 26.0, i + 3) * 0.10 * e;
            g.y = noise(t * 28.0, i + 90) * 0.12 * e;
            g.rot = noise(t * 22.0, i + 170) * 0.14 * e;
        }
        "breathe" => {
            let s = 1.0 + 0.045 * (t * 2.2).sin();
            g.sx = s;
            g.sy = s;
        }
        "shimmer" => {
            let p = (t * 0.62).fract() * 1.6 - 0.3;
            let d = (i as f32 / n.max(1) as f32 - p) / 0.10;
            g.hot = (-d * d).exp();
        }
        "hop" => {
            let x = (t * 1.5 - i as f32 * 0.09).rem_euclid(1.6);
            if x < 0.5 {
                let k = (x / 0.5 * PI).sin();
                g.y = -0.34 * k;
                g.sy = 1.0 + 0.10 * k;
            } else if x < 0.75 {
                let k = ((x - 0.5) / 0.25 * PI).sin();
                g.sy = 1.0 - 0.16 * k;
                g.sx = 1.0 + 0.10 * k;
                g.y = 0.06 * k;
            }
        }
        "swing" => {
            g.rot = (t * 3.4 + i as f32 * 0.35).sin() * 0.16;
        }
        "glitchy" => {
            let k = (t * 14.0).floor() as i32;
            if hash(k / 5, 71) < 0.38 {
                let a = hash(k, i / 2 + 3);
                g.x = (a - 0.5) * 0.7;
                g.y = (hash(k, i + 41) - 0.5) * 0.14;
                g.sx = 1.0 + (hash(k, i + 9) - 0.4) * 0.8;
                if hash(k, i + 15) < 0.14 {
                    g.opacity = 0.0;
                }
                if hash(k, i + 25) < 0.3 {
                    g.hot = 1.0;
                }
            }
        }
        "spinner" => {
            let x = (t * 0.55 - i as f32 * 0.05).rem_euclid(1.7);
            if x < 0.8 {
                let k = x / 0.8;
                let e = k * k * (3.0 - 2.0 * k);
                g.ry = TAU * e;
            }
        }
        "drift" => {
            let k = (t * 0.10).min(1.0);
            g.x = (i as f32 - (n - 1) as f32 / 2.0) * 0.16 * k;
        }
        "heartbeat" => {
            let x = (t * 1.15).fract() / 1.15;
            let b = |d: f32| if x > d { (-13.0 * (x - d)).exp() * ((x - d) * 45.0).min(1.0) } else { 0.0 };
            let s = 1.0 + 0.16 * (b(0.0) + 0.6 * b(0.18));
            g.sx = s;
            g.sy = s;
        }
        "typo" => {
            let k = (t * 16.0).floor() as i32;
            if hash(k / 7, 83) < 0.3 && hash(k, i + 31) < 0.55 {
                g.swap = 1.0 + hash(k, i + 90) * 997.0;
                g.hot = 0.6;
            }
        }
        "reveal" => {
            let step = dur * 0.8 / words.max(1) as f32;
            let x = if said.2 > 0.5 { said.1 / 0.16 } else { (t / step - word as f32) / 0.35 };
            g.opacity = x.clamp(0.0, 1.0);
            let s = 1.0 + 0.3 * (1.0 - out_expo(x));
            g.sx = s;
            g.sy = s;
        }
        _ => {}
    }
    g
}

/// Movement of the text as one body, for the styles that turn all of it at once.
pub fn text_body(d: &crate::model::TextDoc, t: f32, dur: f32) -> Pose {
    let mut o = match d.idle.as_str() {
        "sway" => Pose { ry: (t * 1.5).sin() * 0.50, rx: (t * 1.1 + 0.8).sin() * 0.13, ..Default::default() },
        "orbit" => Pose { ry: t * 1.9, rx: 0.10, ..Default::default() },
        "push" => Pose { scale: 1.0 + 0.055 * t, ry: (t * 0.7).sin() * 0.035, ..Default::default() },
        "nod" => Pose { rx: (t * 1.7).sin() * 0.42, ry: (t * 0.9).cos() * 0.10, ..Default::default() },
        _ => Pose::default(),
    };
    let mut part = |id: &str, x: f32| {
        let s = spring(x, 0.35);
        let r = 1.0 - s;
        let e = 1.0 - out_expo(x);
        let seen = (x * 7.0).clamp(0.0, 1.0);
        o = o.then(match id {
            "all_swing" => Pose { ry: -1.7 * r, scale: 1.0 + 0.25 * e, opacity: seen, ..Default::default() },
            "all_tilt" => Pose { rx: 1.45 * r, y: 0.16 * r, opacity: seen, ..Default::default() },
            "all_zoom" => Pose {
                scale: 1.0 + 7.0 * (1.0 - out_quint(x * 1.1)),
                rot: 0.18 * e,
                opacity: seen,
                ..Default::default()
            },
            "all_spin" => Pose { ry: -TAU * e, scale: 1.0 - 0.6 * e, opacity: seen, ..Default::default() },
            _ => return,
        });
    };
    if t < d.enter_dur {
        part(&d.enter, (t / d.enter_dur.max(0.01)).max(0.0));
    }
    let left = dur - t;
    if left < d.exit_dur {
        part(&d.exit, (left / d.exit_dur.max(0.01)).max(0.0));
    }
    o
}

/* ---- Projection: poses become 3x3 homographies ---- */
pub type M3 = [f32; 9]; // row major
pub fn mul(a: &M3, b: &M3) -> M3 {
    let mut o = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (0..3).map(|k| a[r * 3 + k] * b[k * 3 + c]).sum();
        }
    }
    o
}
pub fn inverse(m: &M3) -> M3 {
    let c = |a: usize, b: usize, d: usize, e: usize| m[a] * m[e] - m[b] * m[d];
    let (c0, c1, c2) = (c(4, 5, 7, 8), -c(3, 5, 6, 8), c(3, 4, 6, 7));
    let det = m[0] * c0 + m[1] * c1 + m[2] * c2;
    let k = if det.abs() < 1e-12 { 0.0 } else { 1.0 / det };
    [
        c0 * k,
        -c(1, 2, 7, 8) * k,
        c(1, 2, 4, 5) * k,
        c1 * k,
        c(0, 2, 6, 8) * k,
        -c(0, 2, 3, 5) * k,
        c2 * k,
        -c(0, 1, 6, 7) * k,
        c(0, 1, 3, 4) * k,
    ]
}
pub fn apply(m: &M3, x: f32, y: f32) -> (f32, f32) {
    let w = m[6] * x + m[7] * y + m[8];
    let w = if w.abs() < 1e-5 { 1e-5 } else { w };
    ((m[0] * x + m[1] * y + m[2]) / w, (m[3] * x + m[4] * y + m[5]) / w)
}
/// The same turn and scale as `project`, as three columns that also carry depth.
pub fn frame3(p: &Pose) -> [[f32; 3]; 3] {
    let (sz, cz) = p.rot.sin_cos();
    let (sx, cx) = p.rx.sin_cos();
    let (sy, cy) = p.ry.sin_cos();
    let k = |v: f32| if v.abs() < 1e-3 { 1e-3 } else { v };
    let (a, b) = (k(p.scale * p.sx), k(p.scale * p.sy));
    let col = |x: f32, y: f32, z: f32| {
        let (x1, y1) = (cz * x - sz * y, sz * x + cz * y);
        let (y2, z2) = (cx * y1 - sx * z, sx * y1 + cx * z);
        [cy * x1 + sy * z2, y2, -sy * x1 + cy * z2]
    };
    [col(a, 0.0, 0.0), col(0.0, b, 0.0), col(0.0, 0.0, a.abs().min(b.abs()))]
}
pub fn turn3(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|r| m[0][r] * v[0] + m[1][r] * v[1] + m[2][r] * v[2])
}
/// Plane to screen, both measured in picture heights from the centre, seen by a 50 mm-ish lens.
pub fn project(p: &Pose) -> M3 {
    let (sz, cz) = p.rot.sin_cos();
    let (sx, cx) = p.rx.sin_cos();
    let (sy, cy) = p.ry.sin_cos();
    let (a, b) = (p.scale * p.sx, p.scale * p.sy);
    // rotate about z, then x, then y
    let col = |x: f32, y: f32| {
        let (x1, y1) = (cz * x - sz * y, sz * x + cz * y);
        let (y2, z2) = (cx * y1, sx * y1);
        (cy * x1 + sy * z2, y2, -sy * x1 + cy * z2)
    };
    let (ux, uy, uz) = col(a, 0.0);
    let (vx, vy, vz) = col(0.0, b);
    let f = 1.0 / 1.9;
    // screen = (rotated + offset) with w = 1 + z*f; the offset must not be divided away
    [ux + p.x * uz * f, vx + p.x * vz * f, p.x, uy + p.y * uz * f, vy + p.y * vz * f, p.y, uz * f, vz * f, 1.0]
}
