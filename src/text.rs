//! Text: shaping with real kerning, letters stored as exact distance fields, and per-letter animation.
use crate::{model::*, motion::*};
use rustybuzz::{Face, UnicodeBuffer, ttf_parser};
use std::collections::HashMap;

macro_rules! fonts {
    ($($n:literal $f:literal)*) => {
        pub static BUNDLED: &[(&str, &[u8])] =
            &[$(($n, include_bytes!(concat!("../assets/fonts/", $f, ".ttf")))),*];
    };
}
fonts! {
    "Anton" "Anton-Regular"
    "Archivo Black" "ArchivoBlack-Regular"
    "Bangers" "Bangers-Regular"
    "Bebas Neue" "BebasNeue-Regular"
    "Black Han Sans" "BlackHanSans-Regular"
    "Dela Gothic" "DelaGothicOne-Regular"
    "DM Serif Italic" "DMSerifDisplay-Italic"
    "Instrument Serif" "InstrumentSerif-Regular"
    "Instrument Serif Italic" "InstrumentSerif-Italic"
    "Michroma" "Michroma-Regular"
    "Monoton" "Monoton-Regular"
    "Pirata" "PirataOne-Regular"
    "Poppins Black" "Poppins-Black"
    "Poppins ExtraBold Italic" "Poppins-ExtraBoldItalic"
    "Poppins SemiBold" "Poppins-SemiBold"
    "Rubik Mono" "RubikMonoOne-Regular"
    "Sedgwick" "SedgwickAveDisplay-Regular"
    "Space Mono" "SpaceMono-Bold"
    "Cinzel" "Cinzel-Var"
    "Paytone" "PaytoneOne-Regular"
    "Lilita" "LilitaOne-Regular"
    "Abril" "AbrilFatface-Regular"
    "Unifraktur" "UnifrakturCook-Bold"
    "VT323" "VT323-Regular"
}

const EM: f32 = 176.0;
pub const PAD: f32 = 0.21;
pub const ATLAS: u32 = 4096;

#[derive(Clone, Copy)]
struct Cell {
    uv: [f32; 4],
    box_: [f32; 4],
} // box in ems, y down, from the pen on the baseline
pub struct Upload {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub data: Vec<u16>,
}
#[derive(Clone, Copy)]
pub struct Put {
    font: usize,
    gid: u16,
    x: f32,
    base: f32,
    size: f32,
    adv: f32,
    block: usize,
    line: usize,
    word: i32,
    ch: i32,
}
#[derive(Clone, Copy, Default)]
pub struct Line {
    x0: f32,
    x1: f32,
    base: f32,
    size: f32,
    block: usize,
}
pub struct Laid {
    puts: Vec<Put>,
    lines: Vec<Line>,
    words: i32,
    pub half_w: f32,
    pub half_h: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Inst {
    r0: [f32; 4],
    r1: [f32; 4],
    r2: [f32; 4],
    uv: [f32; 4],
    c0: [f32; 4],
    c1: [f32; 4],
    k: [f32; 4],
    box_: [f32; 4],
    /** raised edge, look number from 1, spare, spare */
    pub e: [f32; 4],
}

/// One solid letter: its place in space, its cell, colours and material.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Inst3(pub [[f32; 4]; 12]);

#[derive(Default)]
pub struct Type {
    faces: Vec<Face<'static>>,
    by_name: HashMap<String, usize>,
    pub system: Vec<(String, String)>,
    cells: HashMap<(usize, u16), Option<Cell>>,
    pen: (u32, u32, u32),
    pub uploads: Vec<Upload>,
}

struct Flat {
    segs: Vec<[f32; 4]>,
    at: (f32, f32),
    start: (f32, f32),
}
impl Flat {
    fn to(&mut self, x: f32, y: f32) {
        if (x, y) != self.at {
            self.segs.push([self.at.0, self.at.1, x, y]);
        }
        self.at = (x, y);
    }
}
impl ttf_parser::OutlineBuilder for Flat {
    fn move_to(&mut self, x: f32, y: f32) {
        self.at = (x, y);
        self.start = (x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let a = self.at;
        for i in 1..=7 {
            let t = i as f32 / 7.0;
            let u = 1.0 - t;
            self.to(u * u * a.0 + 2.0 * u * t * x1 + t * t * x, u * u * a.1 + 2.0 * u * t * y1 + t * t * y);
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let a = self.at;
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let u = 1.0 - t;
            let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.to(b0 * a.0 + b1 * x1 + b2 * x2 + b3 * x, b0 * a.1 + b1 * y1 + b2 * y2 + b3 * y);
        }
    }
    fn close(&mut self) {
        let s = self.start;
        self.to(s.0, s.1);
    }
}
fn winding(segs: &[[f32; 4]], x: f32, y: f32) -> i32 {
    let mut w = 0;
    for s in segs {
        if (s[1] <= y) != (s[3] <= y) {
            let c = (s[2] - s[0]) * (y - s[1]) - (s[3] - s[1]) * (x - s[0]);
            if s[3] > s[1] {
                if c > 0.0 {
                    w += 1;
                }
            } else if c < 0.0 {
                w -= 1;
            }
        }
    }
    w
}
/// Some fonts draw a letter from overlapping strokes. Keep only the line around all of it.
fn outside(segs: Vec<[f32; 4]>) -> Vec<[f32; 4]> {
    let mut out = vec![];
    let mut hidden = false;
    for s in &segs {
        let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
        let l = dx.hypot(dy).max(1e-6);
        let n = (l / 0.8).ceil().max(1.0) as usize;
        let (nx, ny) = (-dy / l * 0.12, dx / l * 0.12);
        let mut from: Option<usize> = None;
        for i in 0..=n {
            let edge = i < n && {
                let t = (i as f32 + 0.5) / n as f32;
                let (x, y) = (s[0] + dx * t, s[1] + dy * t);
                (winding(&segs, x + nx, y + ny) != 0) != (winding(&segs, x - nx, y - ny) != 0)
            };
            if edge {
                from.get_or_insert(i);
            } else {
                if i < n {
                    hidden = true;
                }
                if let Some(a) = from.take() {
                    let (a, b) = (a as f32 / n as f32, i as f32 / n as f32);
                    out.push([s[0] + dx * a, s[1] + dy * a, s[0] + dx * b, s[1] + dy * b]);
                }
            }
        }
    }
    if hidden && !out.is_empty() { out } else { segs }
}
fn half(x: f32) -> u16 {
    // f32 to f16, enough for distances
    let b = x.to_bits();
    let s = ((b >> 16) & 0x8000) as u16;
    let e = ((b >> 23) & 255) as i32 - 112;
    if e <= 0 {
        s
    } else if e >= 31 {
        s | 0x7bff
    } else {
        s | ((e as u16) << 10) | ((b >> 13) & 0x3ff) as u16
    }
}
pub fn lin(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| if x < 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) })
}

impl Type {
    pub fn new() -> Self {
        let mut t = Type::default();
        for (n, d) in BUNDLED {
            if let Some(mut f) = Face::from_slice(d, 0) {
                if *n == "Cinzel" {
                    f.set_variation(ttf_parser::Tag::from_bytes(b"wght"), 900.0);
                }
                t.by_name.insert(n.to_string(), t.faces.len());
                t.faces.push(f);
            }
        }
        if let Ok(o) = std::process::Command::new("fc-list")
            .args([":fontformat=TrueType", "-f", "%{fullname[0]}|%{file}\n"])
            .output()
        {
            t.system = String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| l.split_once('|'))
                .filter(|(n, _)| !n.is_empty() && !n.starts_with("Noto Sans ") || n.len() < 16)
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect();
            t.system.sort();
            t.system.dedup_by(|a, b| a.0 == b.0);
        }
        t.pen = (2, 2, 0);
        t
    }
    fn face(&mut self, name: &str) -> usize {
        if let Some(i) = self.by_name.get(name) {
            return *i;
        }
        let loaded = self
            .system
            .iter()
            .find(|s| s.0 == name)
            .and_then(|s| std::fs::read(&s.1).ok())
            .and_then(|d| Face::from_slice(Box::leak(d.into_boxed_slice()), 0));
        let i = match loaded {
            Some(f) => {
                self.faces.push(f);
                self.faces.len() - 1
            }
            None => self.by_name["Poppins SemiBold"],
        };
        self.by_name.insert(name.into(), i);
        i
    }
    fn cell(&mut self, font: usize, gid: u16) -> Option<Cell> {
        if let Some(c) = self.cells.get(&(font, gid)) {
            return *c;
        }
        let f = &self.faces[font];
        let k = EM / f.units_per_em() as f32;
        let mut o = Flat { segs: vec![], at: (0.0, 0.0), start: (0.0, 0.0) };
        let bb = f.outline_glyph(ttf_parser::GlyphId(gid), &mut o);
        let made = bb.map(|b| {
            let pad = PAD * EM;
            let x0 = b.x_min as f32 * k - pad;
            let y0 = -(b.y_max as f32) * k - pad;
            let w = ((b.x_max - b.x_min) as f32 * k + 2.0 * pad).ceil() as u32;
            let h = ((b.y_max - b.y_min) as f32 * k + 2.0 * pad).ceil() as u32;
            let full: Vec<[f32; 4]> =
                o.segs.iter().map(|s| [s[0] * k - x0, -s[1] * k - y0, s[2] * k - x0, -s[3] * k - y0]).collect();
            let segs = outside(full.clone());
            let mut data = vec![0u16; (w * h) as usize];
            let rows = (h as usize).div_ceil(8);
            std::thread::scope(|sc| {
                for (n, part) in data.chunks_mut(rows * w as usize).enumerate() {
                    let (segs, full) = (&segs, &full);
                    sc.spawn(move || {
                        for (i, px) in part.iter_mut().enumerate() {
                            let x = (i % w as usize) as f32 + 0.5;
                            let y = (n * rows + i / w as usize) as f32 + 0.5;
                            let mut best = f32::MAX;
                            let wind = winding(full, x, y);
                            for s in segs {
                                let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
                                let (px, py) = (x - s[0], y - s[1]);
                                let t = ((px * dx + py * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                                let (ex, ey) = (px - t * dx, py - t * dy);
                                best = best.min(ex * ex + ey * ey);
                            }
                            let d = best.sqrt() / EM;
                            *px = half(if wind != 0 { d } else { -d });
                        }
                    });
                }
            });
            if self.pen.0 + w + 2 > ATLAS {
                self.pen = (2, self.pen.1 + self.pen.2 + 2, 0);
            }
            if self.pen.1 + h + 2 > ATLAS {
                self.cells.clear();
                self.pen = (2, 2, 0);
            } // start over; everything still in use comes straight back
            let (px, py) = (self.pen.0, self.pen.1);
            self.pen.0 += w + 2;
            self.pen.2 = self.pen.2.max(h);
            self.uploads.push(Upload { x: px, y: py, w, h, data });
            let a = ATLAS as f32;
            Cell {
                uv: [px as f32 / a, py as f32 / a, (px + w) as f32 / a, (py + h) as f32 / a],
                box_: [x0 / EM, y0 / EM, (x0 + w as f32) / EM, (y0 + h as f32) / EM],
            }
        });
        self.cells.insert((font, gid), made);
        made
    }

    /// Break into lines, kern, and centre around (0, 0). Units are picture heights.
    pub fn lay(&mut self, d: &TextDoc, aspect: f32) -> Laid {
        let mut puts = vec![];
        let mut lines: Vec<Line> = vec![];
        let mut y = 0.0;
        let mut word = 0;
        let mut ch = 0;
        let mut top = None;
        for (bi, b) in d.blocks.iter().enumerate() {
            let s = &b.style;
            let fi = self.face(&s.font);
            let upm = self.faces[fi].units_per_em() as f32;
            let cap = self.faces[fi].capital_height().filter(|c| *c > 0).unwrap_or((upm * 0.7) as i16) as f32 / upm;
            let text = if s.upper { b.text.to_uppercase() } else { b.text.clone() };
            for para in text.split('\n') {
                // shape word by word so lines can wrap
                let mut line: Vec<Put> = vec![];
                let mut x = 0.0f32;
                let space = self.shape(fi, " ", s).1 * if d.idle == "words" { 1.35 } else { 1.0 };
                let mut flush = |line: &mut Vec<Put>, w: f32, y: &mut f32| {
                    let lead = s.size * s.leading * 1.02;
                    if lines.is_empty() {
                        top = Some(-cap * s.size);
                    } else {
                        *y += lead;
                    }
                    let x0 = match s.align {
                        -1 => -aspect * 0.42,
                        1 => aspect * 0.42 - w,
                        _ => -w / 2.0,
                    };
                    for p in line.iter_mut() {
                        p.x += x0;
                        p.base += *y;
                        p.line = lines.len();
                    }
                    lines.push(Line { x0, x1: x0 + w, base: *y, size: s.size, block: bi });
                    puts.append(line);
                };
                for (wi, w) in para.split(' ').enumerate() {
                    let (gl, adv) = self.shape(fi, w, s);
                    let gap = if wi > 0 { space } else { 0.0 };
                    if !line.is_empty() && x + gap + adv > aspect * 0.92 {
                        flush(&mut line, x, &mut y);
                        x = 0.0;
                    } else {
                        x += gap;
                    }
                    let count = gl.len();
                    let mut wide = 0.0;
                    for (gi, (gid, gx, ga)) in gl.into_iter().enumerate() {
                        let big =
                            if s.ends > 0.0 && count > 2 && (gi == 0 || gi == count - 1) { 1.0 + s.ends } else { 1.0 };
                        line.push(Put {
                            font: fi,
                            gid,
                            x: x + gx + wide,
                            base: cap * s.size * (big - 1.0) * 0.38,
                            size: s.size * big,
                            adv: ga * big,
                            block: bi,
                            line: 0,
                            word,
                            ch,
                        });
                        ch += 1;
                        wide += ga * (big - 1.0);
                    }
                    let adv = adv + wide;
                    if !w.is_empty() {
                        word += 1;
                    }
                    x += adv;
                }
                flush(&mut line, (x - s.tracking * s.size).max(0.0), &mut y);
            }
        }
        if d.idle == "solo" {
            // every word sits alone in the middle, small enough to fit
            let mut wide = 0.02f32;
            let mut tall = 0.02f32;
            for w in 0..word {
                let mut x = (f32::MAX, f32::MIN);
                let mut base = 0.0;
                for p in puts.iter().filter(|p| p.word == w) {
                    x = (x.0.min(p.x), x.1.max(p.x + p.adv));
                    base = lines[p.line].base;
                }
                if x.1 <= x.0 {
                    continue;
                }
                let k = (aspect * 0.9 / (x.1 - x.0)).min(1.0);
                let c = (x.0 + x.1) / 2.0;
                for p in puts.iter_mut().filter(|p| p.word == w) {
                    let s = lines[p.line].size;
                    p.x = (p.x - c) * k;
                    p.base = (p.base - base) * k + s * k * 0.36;
                    p.size *= k;
                    p.adv *= k;
                    p.line = 0;
                    tall = tall.max(s * k * 0.36);
                }
                wide = wide.max((x.1 - x.0) * k / 2.0);
            }
            let first = lines.first().copied().unwrap_or_default();
            return Laid {
                puts,
                lines: vec![Line { x0: -wide, x1: wide, base: first.size * 0.36, ..first }],
                words: word,
                half_w: wide,
                half_h: tall,
            };
        }
        let mid = (top.unwrap_or(0.0) + y) / 2.0;
        for p in &mut puts {
            p.base -= mid;
        }
        for l in &mut lines {
            l.base -= mid;
        }
        let hw = lines.iter().map(|l| l.x0.abs().max(l.x1.abs())).fold(0.02, f32::max);
        Laid { puts, lines, words: word, half_w: hw, half_h: ((y - top.unwrap_or(0.0)) / 2.0).max(0.02) }
    }
    fn shape(&self, fi: usize, w: &str, s: &TextStyle) -> (Vec<(u16, f32, f32)>, f32) {
        let f = &self.faces[fi];
        let k = s.size / f.units_per_em() as f32;
        let mut b = UnicodeBuffer::new();
        b.push_str(w);
        let g = rustybuzz::shape(f, &[], b);
        let mut x = 0.0;
        let mut out = vec![];
        for (i, p) in g.glyph_infos().iter().zip(g.glyph_positions()) {
            let a = p.x_advance as f32 * k;
            out.push((i.glyph_id as u16, x + p.x_offset as f32 * k, a));
            x += a + s.tracking * s.size;
        }
        (out, x)
    }

    /// Everything to draw at one instant, back to front.
    pub fn draw(
        &mut self,
        d: &TextDoc,
        l: &Laid,
        t: f32,
        dur: f32,
        clip: &Pose,
        out: &mut Vec<Inst>,
        solid: &mut Vec<Inst3>,
        over: &mut Vec<Inst>,
    ) {
        let looks = looks_of(d);
        let cam = project(clip);
        let n = l.puts.len() as i32;
        struct G {
            m: M3,
            g: Glyph,
            cell: Cell,
        }
        let mut ready: Vec<Option<G>> = Vec::with_capacity(l.puts.len());
        let units = match d.per {
            Per::Char => n,
            Per::Word => l.words,
            Per::Line => l.lines.len() as i32,
        }
        .max(1);
        let turn_of = |u: i32| {
            let (u, m) = (u as f32, (units - 1) as f32);
            match d.order {
                First::Forward => u,
                First::Backward => m - u,
                First::Centre => (u - m / 2.0).abs(),
                First::Edges => m / 2.0 - (u - m / 2.0).abs(),
                First::Random => hash(u as i32, 57) * m,
            }
        };
        // with one word at a time, every word plays the entrance again
        let solo = d.idle == "solo" && d.enter != "none";
        let idle = if solo { "solo_in" } else { d.idle.as_str() };
        let mut first: HashMap<i32, (i32, i32)> = HashMap::new();
        if solo {
            for p in &l.puts {
                let e = first.entry(p.word).or_insert((p.ch, p.ch));
                e.0 = e.0.min(p.ch);
                e.1 = e.1.max(p.ch);
            }
        }
        let anim = |unit: i32, i: i32, word: i32, delay: f32, dist: f32| {
            let x = if solo {
                let (a, b) = first.get(&word).copied().unwrap_or_default();
                let k = if d.per == Per::Char {
                    let u = (i - a) as f32;
                    let m = (b - a) as f32;
                    (match d.order {
                        First::Forward => u,
                        First::Backward => m - u,
                        First::Centre => (u - m / 2.0).abs(),
                        First::Edges => m / 2.0 - (u - m / 2.0).abs(),
                        First::Random => hash(i, 57) * m,
                    }) * d.stagger
                } else {
                    0.0
                };
                (said(d, word, l.words, t, dur).1 - k) / d.enter_dur.max(0.01)
            } else {
                (t - delay - turn_of(unit) * d.stagger) / d.enter_dur.max(0.01)
            };
            let mut g = text_enter(&d.enter, if d.enter == "none" { 1.0 } else { x.min(1.0) }, i, dist);
            if t < delay {
                g.opacity = 0.0;
            }
            let left = (dur - t) / d.exit_dur.max(0.01);
            if d.exit != "none" && left < 1.0 {
                let e = text_enter(&d.exit, left.max(0.0), i + 500, dist);
                g.x += e.x;
                g.y += e.y;
                g.sx *= e.sx;
                g.sy *= e.sy;
                g.rot += e.rot;
                g.rx += e.rx;
                g.ry += e.ry;
                g.opacity *= e.opacity;
                g.blur = g.blur.max(e.blur);
                g.mask = g.mask.max(e.mask);
                g.z += e.z;
                g.swap = g.swap.max(e.swap);
                g.hot = g.hot.max(e.hot);
            }
            let e = text_idle(idle, t, i, n, word, l.words, dur, said(d, word, l.words, t, dur));
            g.x += e.x;
            g.y += e.y;
            g.sx *= e.sx;
            g.sy *= e.sy;
            g.rot += e.rot;
            g.ry += e.ry;
            g.opacity *= e.opacity * clip.opacity;
            g.hot = g.hot.max(e.hot);
            g.swap = g.swap.max(e.swap);
            g
        };
        let place = |g: &Glyph, px: f32, py: f32, size: f32| {
            let local = project(&Pose {
                x: px + g.x * size,
                y: py + g.y * size,
                scale: 1.0 / (1.0 + g.z / 1.9).max(0.08),
                sx: g.sx,
                sy: g.sy,
                rot: g.rot,
                rx: g.rx,
                ry: g.ry,
                ..Default::default()
            });
            mul(&cam, &mul(&local, &[1.0, 0.0, -px, 0.0, 1.0, -py, 0.0, 0.0, 1.0]))
        };
        // where each word and line has its centre
        let mut wc: HashMap<i32, (f32, f32)> = HashMap::new();
        for p in &l.puts {
            let e = wc.entry(p.word).or_insert((p.x, p.x + p.adv));
            e.0 = e.0.min(p.x);
            e.1 = e.1.max(p.x + p.adv);
        }
        for p in &l.puts {
            let ln = &l.lines[p.line];
            let by_word = matches!(d.idle.as_str(), "words" | "reveal" | "solo") && !(solo && d.per == Per::Char);
            let (unit, px) = match d.per {
                Per::Char if !by_word => (p.ch, p.x + p.adv / 2.0),
                Per::Line if !by_word => (p.line as i32, (ln.x0 + ln.x1) / 2.0),
                _ => {
                    let w = wc[&p.word];
                    (p.word, (w.0 + w.1) / 2.0)
                }
            };
            let py = p.base - p.size * 0.35;
            let mid = (ln.x0 + ln.x1) / 2.0;
            let g = anim(
                unit,
                if d.per == Per::Char { p.ch } else { unit },
                p.word,
                d.blocks[p.block].delay,
                (px - mid) / p.size,
            );
            let gid = if g.swap > 0.0 {
                let o = &l.puts[(g.swap * 7.3) as usize % l.puts.len()];
                if o.font == p.font { o.gid } else { p.gid }
            } else {
                p.gid
            };
            let cell = if g.opacity > 0.002 { self.cell(p.font, gid) } else { None };
            let s = &d.blocks[p.block].style;
            if let (Some(k), Some(cell)) = (&s.solid, &cell) {
                let (rc, rg) = (
                    frame3(clip),
                    frame3(&Pose { sx: g.sx, sy: g.sy, rot: g.rot, rx: g.rx, ry: g.ry, ..Default::default() }),
                );
                let sz = p.size;
                let back = turn3(&rg, [px, py, 0.0]);
                let at = turn3(&rc, [px + g.x * sz - back[0], py + g.y * sz - back[1], g.z - back[2]]);
                let mut m = [turn3(&rc, rg[0]), turn3(&rc, rg[1]), turn3(&rc, rg[2])];
                let mut at = at;
                if s.skew != 0.0 {
                    for r in 0..3 {
                        at[r] += m[0][r] * s.skew * p.base;
                        m[1][r] -= m[0][r] * s.skew;
                    }
                }
                let b = cell.box_;
                let bx = [p.x + b[0] * sz, p.base + b[1] * sz, p.x + b[2] * sz, p.base + b[3] * sz];
                let hot = |a: [f32; 3]| lin([0, 1, 2].map(|i| a[i] + (s.glow_c[i] - a[i]) * g.hot));
                let (c0, c1, c2) = (hot(s.fill), hot(s.fill2), lin(s.extrude_c));
                let (top, bot) =
                    if g.mask > 0.5 { (p.base - sz * 1.02, p.base + sz * 0.30) } else { (p.base - sz * 0.74, p.base) };
                let v = |a: [f32; 3], w: f32| [a[0], a[1], a[2], w];
                let sweep = if k.sweep > 0.0 { (t * k.sweep * 0.55 + 0.15).fract() * 5.0 - 2.2 } else { -9.0 };
                solid.push(Inst3([
                    v(m[0], at[0]),
                    v(m[1], at[1]),
                    v(m[2], at[2]),
                    cell.uv,
                    bx,
                    v(c0, g.opacity * (1.0 - g.blur * 0.6)),
                    v(c1, k.gloss.clamp(0.0, 1.0)),
                    v(c2, k.metal.clamp(0.0, 1.0)),
                    [
                        (k.depth * sz / 2.0).max(0.002),
                        (k.bevel * sz).clamp(0.0005, (k.depth * sz / 2.0).max(0.001)),
                        sz,
                        k.emit + g.hot * 0.35,
                    ],
                    [clip.x, clip.y, top, bot],
                    [g.y * sz, g.mask, sweep, 0.0],
                    [k.rim, k.sky, glint_at(k.glint, t, ln).map_or(-99.0, |x| x.0), t],
                ]));
            }
            ready.push(cell.map(|cell| G { m: place(&g, px, py, p.size), g, cell }));
        }
        let rows =
            |m: &M3, a: f32, b: f32, c: f32| ([m[0], m[1], m[2], a], [m[3], m[4], m[5], b], [m[6], m[7], m[8], c]);
        for (i, ln) in l.lines.iter().enumerate() {
            let s = &d.blocks[ln.block].style;
            if !s.boxed || ln.x1 - ln.x0 < 1e-4 {
                continue;
            }
            let px = (ln.x0 + ln.x1) / 2.0;
            let py = ln.base - ln.size * 0.35;
            let g = anim(if d.per == Per::Line { i as i32 } else { 0 }, i as i32, 0, d.blocks[ln.block].delay, 0.0);
            if g.opacity <= 0.002 {
                continue;
            }
            let m = place(&g, px, py, ln.size);
            let (px, py) = (0.38 * ln.size, 0.26 * ln.size);
            let bx = [ln.x0 - px, ln.base - ln.size * 0.74 - py, ln.x1 + px, ln.base + ln.size * 0.04 + py];
            let c = lin(s.box_c);
            let c = [c[0], c[1], c[2], g.opacity];
            let (r0, r1, r2) = rows(&m, bx[1], bx[3], g.y * ln.size);
            out.push(Inst {
                r0,
                r1,
                r2,
                uv: [0.0; 4],
                c0: c,
                c1: [c[0], c[1], c[2], g.mask],
                k: [0.0, 0.0, 1.0, 1.0],
                box_: bx,
                e: [0.0; 4],
            });
        }
        let mut layer =
            |pick: &dyn Fn(&TextStyle, &Glyph) -> Option<([f32; 3], [f32; 3], f32, f32, f32, (f32, f32), f32)>| {
                for (p, r) in l.puts.iter().zip(&ready) {
                    let Some(r) = r else { continue };
                    let s = &d.blocks[p.block].style;
                    let Some((c0, c1, grow, soft, shape, off, alpha)) = pick(s, &r.g) else { continue };
                    let sz = p.size;
                    let (ox, oy) = (off.0 * sz, off.1 * sz);
                    let b = r.cell.box_;
                    let bx =
                        [p.x + b[0] * sz + ox, p.base + b[1] * sz + oy, p.x + b[2] * sz + ox, p.base + b[3] * sz + oy];
                    let sk = s.skew;
                    let m =
                        if sk != 0.0 { mul(&r.m, &[1.0, -sk, sk * p.base, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]) } else { r.m };
                    let (top, bot) = if r.g.mask > 0.5 {
                        (p.base - sz * 1.02, p.base + sz * 0.30)
                    } else {
                        (p.base - sz * 0.74, p.base)
                    };
                    let (r0, r1, r2) = rows(&m, top, bot, r.g.y * sz);
                    let a = r.g.opacity * alpha;
                    let soft = soft.max(r.g.blur * 0.2);
                    let a = a * (1.0 - r.g.blur * 0.35);
                    let (c0, c1) = (lin(c0), lin(c1));
                    out.push(Inst {
                        r0,
                        r1,
                        r2,
                        uv: r.cell.uv,
                        c0: [c0[0], c0[1], c0[2], a],
                        c1: [c1[0], c1[1], c1[2], r.g.mask],
                        k: [grow * sz, soft * sz, shape, sz],
                        box_: bx,
                        e: if shape == 0.0
                            && grow == 0.0
                            && soft <= r.g.blur * 0.2
                            && off == (0.0, 0.0)
                            && s.solid.is_none()
                        {
                            [s.emboss, looks.iter().position(|b| *b == p.block).map_or(0.0, |i| i as f32 + 1.0), t, 0.0]
                        } else {
                            [0.0; 4]
                        },
                    });
                }
            };
        let any = |f: &dyn Fn(&TextStyle) -> bool| d.blocks.iter().any(|b| f(&b.style));
        if any(&|s| s.shadow > 0.0) {
            layer(&|s, _| {
                (s.shadow > 0.0).then_some((
                    s.shadow_c,
                    s.shadow_c,
                    s.stroke,
                    s.shadow_blur * 0.9,
                    0.0,
                    (s.shadow * 0.7, s.shadow),
                    if s.shadow_blur > 0.0 { 0.85 } else { 1.0 },
                ))
            });
        }
        if any(&|s| s.glow > 0.0) {
            layer(&|s, _| {
                (s.glow > 0.0).then_some((s.glow_c, s.glow_c, 0.0, s.glow.min(PAD - 0.02), 0.0, (0.0, 0.0), 0.75))
            });
        }
        if any(&|s| s.extrude > 0.0 && s.solid.is_none()) {
            for i in (1..=18).rev() {
                let x = i as f32 / 18.0;
                layer(&|s, _| {
                    (s.extrude > 0.0 && s.solid.is_none()).then(|| {
                        let c = s.extrude_c.map(|c| c * (1.15 - 0.4 * x));
                        (c, c, s.stroke, 0.0, 0.0, (s.extrude * 0.55 * x, s.extrude * x), 1.0)
                    })
                });
            }
        }
        if any(&|s| s.stroke > 0.0 && s.solid.is_none()) {
            layer(&|s, _| {
                (s.stroke > 0.0 && s.solid.is_none()).then_some((
                    s.stroke_c,
                    s.stroke_c,
                    if s.outline_only { s.stroke / 2.0 } else { s.stroke },
                    0.0,
                    if s.outline_only { 2.0 } else { 0.0 },
                    (0.0, 0.0),
                    1.0,
                ))
            });
        }
        layer(&|s, g| {
            (!s.outline_only && s.solid.is_none()).then(|| {
                let h = g.hot;
                let m = |a: [f32; 3]| [0, 1, 2].map(|i| a[i] + (s.glow_c[i] - a[i]) * h);
                (m(s.fill), m(s.fill2), 0.0, 0.0, 0.0, (0.0, 0.0), 1.0)
            })
        });
        // the star of light, in front of everything
        for ln in &l.lines {
            let s = &d.blocks[ln.block].style;
            let Some(k) = &s.solid else { continue };
            if let Some((x, u, a)) = glint_at(k.glint, t, ln)
                && ln.x1 - ln.x0 > 1e-4
            {
                let seen = ready
                    .iter()
                    .zip(&l.puts)
                    .filter(|(r, p)| r.is_some() && p.line < l.lines.len() && std::ptr::eq(&l.lines[p.line], ln))
                    .map(|(r, _)| {
                        r.as_ref().map_or(0.0, |r| r.g.opacity * if (r.g.sx - 1.0).abs() < 0.12 { 1.0 } else { 0.0 })
                    })
                    .fold(0.0, f32::max);
                let y = ln.base - ln.size * (0.36 + 0.36 * (u * std::f32::consts::TAU).cos());
                let h = ln.size * 1.1;
                let bx = [x - h, y - h, x + h, y + h];
                let (r0, r1, r2) = rows(&cam, 0.0, 1.0, 0.0);
                let c = lin(s.fill);
                let c = [c[0] * 0.5 + 0.5, c[1] * 0.5 + 0.5, c[2] * 0.5 + 0.5, a * seen];
                if a * seen > 0.003 {
                    over.push(Inst {
                        r0,
                        r1,
                        r2,
                        uv: [0.0; 4],
                        c0: c,
                        c1: [c[0], c[1], c[2], 0.0],
                        k: [0.0, 0.0, 3.0, ln.size],
                        box_: bx,
                        e: [0.0; 4],
                    });
                }
            }
        }
    }
}

/// The blocks whose letters show something else than a colour, in the order the engine prepares them.
pub fn looks_of(d: &TextDoc) -> Vec<usize> {
    d.blocks
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.style.inlay.is_empty() && b.style.solid.is_none() && !b.style.outline_only)
        .map(|b| b.0)
        .collect()
}
/// How far a word has been said (0 to 1), for how many seconds, and whether its times were set by hand.
fn said(d: &TextDoc, word: i32, words: i32, t: f32, dur: f32) -> (f32, f32, f32) {
    let w = word.max(0) as usize;
    let n = d.times.len();
    let set = n > 0;
    let step = dur / words.max(1) as f32;
    let at = |i: usize| {
        if !set {
            i as f32 * step
        } else if i < n {
            d.times[i]
        } else {
            let last = d.times[n - 1];
            let gap = if n > 1 { (last - d.times[0]) / (n - 1) as f32 } else { step };
            last + gap * (i + 1 - n) as f32
        }
    };
    let a = at(w);
    let z = if w + 1 >= words.max(1) as usize { dur.max(a + 0.05) } else { at(w + 1).max(a + 0.02) };
    ((t - a) / (z - a), t - a, set as u32 as f32)
}
/// Where the travelling light is: across the line, how far along, and how bright.
fn glint_at(speed: f32, t: f32, ln: &Line) -> Option<(f32, f32, f32)> {
    if speed <= 0.0 {
        return None;
    }
    let u = ((t - 0.55) * speed * 0.42).rem_euclid(1.35);
    if t < 0.55 || u > 1.0 {
        return None;
    }
    let e = u * u * (3.0 - 2.0 * u) * 0.35 + u * 0.65;
    Some((ln.x0 + (ln.x1 - ln.x0) * (e * 1.02 - 0.01), u, (u * 9.0).min((1.0 - u) * 9.0).min(1.0)))
}
