//! Auto edit: clips and a song in, a finished cut out. Everything it makes is an ordinary clip that can be changed afterwards.
use crate::{media::*, model::*, presets::*};

/// How one style cuts. `pattern` is in beats per shot.
pub struct Style {
    pub name: &'static str,
    pub about: &'static str,
    pub pattern: &'static [usize],
    pub intro: usize,
    pub ramp: bool,
    pub calm: f32,
    pub drop: &'static str,
    pub hits: &'static [&'static str],
    pub trans: &'static [&'static str],
    pub every: usize,
    pub look: &'static str,
    pub over: &'static [&'static str],
    pub before: &'static [&'static str],
}
pub static STYLES: &[Style] = &[
    Style {
        name: "Smooth kills",
        about: "Drains before the kill, blows out on it, soft fades. No shake",
        pattern: &[4, 4, 4, 2, 4],
        intro: 4,
        ramp: true,
        calm: 1.0,
        drop: "White out hit",
        hits: &["Clean hit", "Colour hit", "White out hit"],
        trans: &["Crossfade"],
        every: 1,
        look: "Clean punch",
        over: &[],
        before: &["Fade to kill", "Neon to kill", "Grey to kill"],
    },
    Style {
        name: "Montage",
        about: "Hard hits on the beat, whips in between",
        pattern: &[2, 2, 1, 1, 2, 2, 2, 1, 1],
        intro: 4,
        ramp: true,
        calm: 1.0,
        drop: "Kill hit",
        hits: &["Heavy hit", "Lens punch", "RGB shake", "Slash", "Recoil side", "Spectral punch"],
        trans: &["Whip left", "Zoom through", "Glitch cut", "Spin right", "Whip up"],
        every: 2,
        look: "Clean punch",
        over: &[],
        before: &[],
    },
    Style {
        name: "Velocity",
        about: "Every shot rushes in, then hangs on the hit",
        pattern: &[2],
        intro: 4,
        ramp: true,
        calm: 1.0,
        drop: "Smash zoom",
        hits: &["Lens punch", "Smash zoom", "Hit shake"],
        trans: &["Chroma zoom", "Chroma back", "Deep zoom"],
        every: 2,
        look: "Teal & amber",
        over: &[],
        before: &[],
    },
    Style {
        name: "Manga",
        about: "Ink frames, slashes, black and white",
        pattern: &[2, 1, 1, 2, 2],
        intro: 4,
        ramp: true,
        calm: 1.0,
        drop: "Manga hit",
        hits: &["Dark slash", "Impact frame", "Melee", "Negative hit"],
        trans: &["Ink cut", "Negative cut", "Whip corner"],
        every: 3,
        look: "Punchy black",
        over: &[],
        before: &[],
    },
    Style {
        name: "Glitch",
        about: "Fast cuts, broken signal, datamosh",
        pattern: &[1, 1, 2, 1, 1, 2, 2],
        intro: 4,
        ramp: false,
        calm: 1.0,
        drop: "Mosh hit",
        hits: &["Glitch burst", "RGB shake", "RGB snap", "Mosh hit"],
        trans: &["Glitch cut", "Datamosh", "Tape skip", "RGB smear"],
        every: 2,
        look: "Night cyan",
        over: &[],
        before: &[],
    },
    Style {
        name: "Cinematic",
        about: "Long shots, slow moves, letterbox",
        pattern: &[4, 4, 4, 2, 2],
        intro: 8,
        ramp: false,
        calm: 0.8,
        drop: "Flash punch",
        hits: &["Slow push in", "Slow pull out"],
        trans: &["Light sweep", "Crossfade", "Film burn", "Lens flare"],
        every: 1,
        look: "Blockbuster",
        over: &["Cinema bars"],
        before: &[],
    },
    Style {
        name: "Memories",
        about: "Super 8, light leaks, soft cuts",
        pattern: &[4, 2, 2],
        intro: 4,
        ramp: false,
        calm: 0.75,
        drop: "Film burn",
        hits: &["Slow push in", "Slow pull out"],
        trans: &["Overexpose", "Crossfade", "Film burn", "Smoke"],
        every: 1,
        look: "Washed film",
        over: &["Super 8"],
        before: &[],
    },
    Style {
        name: "Winter",
        about: "Snow, cold light, clean hits",
        pattern: &[2, 2, 2, 1, 1],
        intro: 4,
        ramp: true,
        calm: 0.9,
        drop: "Glass break",
        hits: &["Hit shake", "Lens punch", "Star hit"],
        trans: &["Whip left", "Ribbed glass", "Zoom through"],
        every: 2,
        look: "Winter",
        over: &["Snowfall"],
        before: &[],
    },
    Style {
        name: "Clean",
        about: "Only cuts on the beat. Yours to decorate",
        pattern: &[2, 2, 2, 2, 4],
        intro: 4,
        ramp: false,
        calm: 1.0,
        drop: "",
        hits: &[],
        trans: &[],
        every: 1,
        look: "",
        over: &[],
        before: &[],
    },
];

pub struct Source {
    pub m: Media,
    pub from: f64,
    pub to: f64,
    pub moments: Vec<(f64, f32)>,
}

/// The loud, sudden instants of a clip. In gameplay that is where the hits are.
pub fn moments(s: Option<&Sound>, from: f64, to: f64) -> Vec<(f64, f32)> {
    let rate = RATE as f64 / PEAK as f64;
    let mut out: Vec<(f64, f32)> = vec![];
    if let Some(s) = s {
        let (a, b) = (((from + 0.4) * rate) as usize, (((to - 0.6) * rate).max(0.0) as usize).min(s.peaks.len()));
        let mut all: Vec<(f64, f32)> = vec![];
        for i in a.max(24)..b {
            let v = s.peaks[i];
            let past = s.peaks[i - 24..i - 2].iter().sum::<f32>() / 22.0;
            let r = v - past;
            if r > 0.05 && s.peaks[i.saturating_sub(6)..(i + 7).min(s.peaks.len())].iter().all(|x| *x <= v) {
                all.push((i as f64 / rate, r + 0.35 * v));
            }
        }
        all.sort_by(|x, y| y.1.total_cmp(&x.1));
        for m in all {
            if out.iter().all(|o| (o.0 - m.0).abs() > 1.1) {
                out.push(m);
            }
            if out.len() >= 16 {
                break;
            }
        }
    }
    // quiet or silent clips: spread evenly
    if out.len() < 2 {
        let n = (((to - from) / 2.0) as usize).clamp(1, 10);
        for i in 0..n {
            let t = from + (to - from) * (i as f64 + 0.5) / n as f64;
            if out.iter().all(|o| (o.0 - t).abs() > 0.8) {
                out.push((t, 0.01));
            }
        }
    }
    out
}

/// The beat where the song opens up: the largest jump in bass from the seconds before to the seconds after.
pub fn drop_beat(s: &Sound, beats: &[f32]) -> usize {
    const W: usize = 4800;
    let mut lo = 0.0f32;
    let e: Vec<f32> = s
        .pcm
        .chunks(W * 2)
        .map(|c| {
            let mut a = 0.0;
            for x in c.chunks_exact(2) {
                lo += ((x[0] + x[1]) * 0.5 - lo) * 0.016;
                a += lo * lo;
            }
            (a / W as f32).sqrt()
        })
        .collect();
    let mean = |a: f32, b: f32| {
        let r = RATE as f32 / W as f32;
        let (i, j) = ((a.max(0.0) * r) as usize, ((b * r) as usize).min(e.len()));
        if j <= i { 0.0 } else { e[i..j].iter().sum::<f32>() / (j - i) as f32 }
    };
    let end = s.pcm.len() as f32 / 2.0 / RATE as f32;
    let mut best = (0.0f32, 0);
    for (i, &b) in beats.iter().enumerate() {
        if b < 1.5 || b + 8.0 > end {
            continue;
        }
        let v = mean(b, b + 5.0) - 1.15 * mean(b - 4.0, b) + 0.8 * (mean(b, b + 0.35) - mean(b - 0.35, b));
        if v > best.0 {
            best = (v, i);
        }
    }
    best.1
}

/// Lay the edit out. Returns the new tracks.
pub fn build(
    p: &mut Project,
    src: &mut [Source],
    song: &Media,
    drop: usize,
    st: &Style,
    want: f64,
) -> Option<Vec<Track>> {
    let b = &song.beats;
    if src.is_empty() || b.len() < 6 {
        return None;
    }
    let whole = want > 1e8;
    let first = if whole { 0 } else { drop.saturating_sub(st.intro) };
    let lead = drop - first;
    let t0 = b[first] as f64;
    let fps = p.fps;
    let at = |i: usize| (((b[i] as f64 - t0) * fps).round() / fps).max(0.0);
    // where the cuts fall, in beats
    let mut cuts = vec![first];
    if whole {
        cuts.extend((1..drop).filter(|i| (drop - i) % 4 == 0 && *i > 1));
    } else if lead >= 8 {
        cuts.push(first + lead / 2);
    }
    if lead > 0 {
        cuts.push(drop);
    }
    let mut k = 0;
    loop {
        let n = cuts[cuts.len() - 1] + st.pattern[k % st.pattern.len()];
        k += 1;
        if n >= b.len() || at(n) > want {
            break;
        }
        cuts.push(n);
    }
    if cuts.len() < 3 {
        return None;
    }
    let last = cuts.len() - 1;
    let drop_seg = cuts.iter().position(|c| *c == drop).unwrap_or(0);
    let asp = p.w as f32 / p.h as f32;
    // the strongest instant in all the footage belongs on the drop, the next one at the end
    let mut pool: Vec<(usize, f64, f32)> =
        src.iter().enumerate().flat_map(|(i, s)| s.moments.iter().map(move |m| (i, m.0, m.1))).collect();
    pool.sort_by(|a, b| b.2.total_cmp(&a.2));
    let full = pool.clone();
    let mut turn = 0usize;
    let mut used: Vec<(usize, f64)> = vec![];
    let mut pick = |best: bool, pool: &mut Vec<(usize, f64, f32)>| -> (usize, f64) {
        if pool.is_empty() {
            *pool = full.iter().map(|m| (m.0, m.1 + if used.len() % 2 == 0 { 0.7 } else { -0.7 }, m.2)).collect();
        }
        let i = if best {
            0
        } else {
            let n = src.len();
            (0..n).find_map(|q| pool.iter().position(|m| m.0 == (turn + q) % n)).unwrap_or(0)
        };
        let m = pool.remove(i);
        turn = m.0 + 1;
        used.push((m.0, m.1));
        (m.0, m.1)
    };
    let mut plan = vec![(0usize, 0.0f64); last];
    plan[drop_seg.min(last - 1)] = pick(true, &mut pool);
    if last - 1 > drop_seg {
        plan[last - 1] = pick(true, &mut pool);
    }
    for (i, s) in plan.iter_mut().enumerate() {
        if i != drop_seg && !(i == last - 1 && last - 1 > drop_seg) {
            *s = pick(false, &mut pool);
        }
    }
    let track = |p: &mut Project, kind| Track {
        id: p.new_id(),
        kind,
        hidden: false,
        muted: false,
        locked: false,
        clips: vec![],
    };
    let (mut main, mut hits, mut deco, mut sound) =
        (track(p, TrackKind::Visual), track(p, TrackKind::Visual), vec![], track(p, TrackKind::Audio));
    let mut hit_at: Vec<(f64, &str)> = vec![];
    let mut nt = 0;
    let mut nh = 0;
    for i in 0..last {
        let (a, z) = (at(cuts[i]), at(cuts[i + 1]));
        let d = z - a;
        let (si, when) = plan[i];
        let s = &src[si];
        let m = &s.m;
        let body = i >= drop_seg;
        let beats = cuts[i + 1] - cuts[i];
        let on_drop = i == drop_seg && !st.drop.is_empty();
        let hit = if on_drop {
            0.0
        } else if beats >= 2 {
            at(cuts[i] + if st.before.is_empty() { 1 } else { beats / 2 }) - a
        } else {
            0.0
        };
        let h = ((hit / d) as f32).clamp(0.0, 0.9);
        let mut c = Clip::new(p.new_id(), &m.name, a, d, ClipKind::Media { media: m.id, offset: 0.0 });
        c.speed.points = if m.kind == MediaKind::Image {
            vec![(0.0, 1.0), (1.0, 1.0)]
        } else if st.ramp && body {
            if h > 0.05 {
                vec![(0.0, 1.9), (h * 0.8, 2.1), ((h + 0.05).min(0.97), 0.45), (1.0, 0.7)]
            } else {
                vec![(0.0, 0.85), (0.35, 0.5), (1.0, 1.5)]
            }
        } else {
            let v = if body { st.calm } else { st.calm * 0.7 };
            vec![(0.0, v), (1.0, v)]
        };
        let lead_in = if h > 0.05 { hit } else { 0.06 };
        let off = when - d * c.speed.area(lead_in / d);
        let room = s.to - d * c.speed.mean();
        if let ClipKind::Media { offset, .. } = &mut c.kind {
            *offset = off.min(room).max(s.from).max(0.0);
        }
        let r = m.w as f32 / m.h.max(1) as f32;
        c.fill = (r / asp).max(asp / r) < 1.9;
        c.backdrop = !c.fill;
        c.volume = Prop::new(0.0);
        if i > 0 && i != drop_seg && !st.trans.is_empty() && i % st.every == 0 {
            let t = st.trans[nt % st.trans.len()];
            nt += 1;
            if let Some(t) = TRANSITIONS.iter().find(|x| x.name == t) {
                let short = d.min(main.clips.last().map_or(d, |c: &Clip| c.dur));
                c.trans = Some(Transition { id: t.id.into(), dur: ((t.dur.min(short * 0.7)) * fps).round() / fps });
            }
        }
        if i == last - 1 {
            c.exit = Some(AnimRef { id: "fade".into(), dur: (d * 0.5).min(0.8) });
        }
        if !body && !st.before.is_empty() && i + 1 == drop_seg {
            let lead = (d * 0.6).min(1.2);
            hit_at.push((((z - lead) * fps).round() / fps, "Neon to kill"));
        } else if !body && !st.before.is_empty() {
        } else if !body {
            hit_at.push((a, if i % 2 == 0 { "Slow push in" } else { "Slow pull out" }));
        } else if on_drop {
            hit_at.push((a, st.drop));
        } else if !st.hits.is_empty() {
            if !st.before.is_empty() && hit > 0.5 {
                let lead = (hit * 0.62).min(1.0);
                hit_at.push((((a + hit - lead) * fps).round() / fps, st.before[nh % st.before.len()]));
            }
            hit_at.push((a + if st.hits[0].starts_with("Slow") { 0.0 } else { hit }, st.hits[nh % st.hits.len()]));
            nh += 1;
        }
        main.clips.push(c);
    }
    if st.name == "Clean" {
        hit_at.clear();
    }
    let end = at(cuts[last]);
    for (i, (t, n)) in hit_at.iter().enumerate() {
        let Some(x) = EFFECTS.iter().find(|x| x.name == *n) else { continue };
        let next = hit_at.get(i + 1).map_or(end, |h| h.0);
        let mut long = if n.starts_with("Slow") || n.ends_with(" to kill") { next - t } else { x.dur.min(next - t) };
        long = (long * fps).round() / fps;
        if long < 0.05 {
            continue;
        }
        let c = clip_of(x, p.new_id(), *t, long);
        hits.clips.push(c);
    }
    for n in st.over.iter().chain([&st.look]) {
        let Some(x) = EFFECTS.iter().chain(LOOKS).find(|x| x.name == *n) else { continue };
        let mut t = track(p, TrackKind::Visual);
        let mut c = Clip::new(p.new_id(), x.name, 0.0, end, ClipKind::Effect);
        c.fx = crate::presets::build(x);
        t.clips.push(c);
        deco.push(t);
    }
    let mut c = Clip::new(p.new_id(), &song.name, 0.0, end, ClipKind::Media { media: song.id, offset: t0 });
    c.fade_out = 0.9f64.min(end * 0.2);
    c.fade_in = 0.04;
    sound.clips.push(c);
    let mut out = vec![main];
    if !hits.clips.is_empty() {
        out.push(hits);
    }
    deco.reverse();
    out.extend(deco);
    out.push(sound);
    Some(out)
}
