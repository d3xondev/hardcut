//! Mixing and playback. The same mixer feeds the speakers and the export.
use crate::{media::*, model::*};
use cpal::traits::*;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Instant,
};

pub fn mix(p: &Project, sound: &dyn Fn(&Media) -> Option<Arc<Sound>>, t0: f64, out: &mut [f32]) {
    out.fill(0.0);
    let n = out.len() / 2;
    let r = RATE as f64;
    let t1 = t0 + n as f64 / r;
    for tr in p.tracks.iter().filter(|t| !t.muted) {
        for c in tr.clips.iter().filter(|c| c.start < t1 && c.end() > t0) {
            let Some(m) = c.media().and_then(|m| p.media(m)) else { continue };
            let Some(s) = sound(m) else { continue };
            let len = s.pcm.len() / 2;
            const B: usize = 64;
            let mut i = 0;
            while i < n {
                let e = (i + B).min(n);
                let (la, lb) = (t0 + i as f64 / r - c.start, t0 + e as f64 / r - c.start);
                if lb < 0.0 || la > c.dur {
                    i = e;
                    continue;
                }
                let (sa, sb) = (c.source_time(la.max(0.0)) * r, c.source_time(lb) * r);
                let step = (sb - sa) / (e - i) as f64;
                let wide = (step.abs().ceil() as usize).clamp(1, 12);
                let vol = c.volume.at(la);
                for k in i..e {
                    let l = t0 + k as f64 / r - c.start;
                    if l < 0.0 || l >= c.dur {
                        continue;
                    }
                    let mut g = vol * ((l / 0.004).min(1.0) * ((c.dur - l) / 0.004).min(1.0)) as f32;
                    if c.fade_in > 0.0 {
                        g *= (l / c.fade_in).min(1.0) as f32;
                    }
                    if c.fade_out > 0.0 {
                        g *= ((c.dur - l) / c.fade_out).clamp(0.0, 1.0) as f32;
                    }
                    let x = sa + step * (k - i) as f64;
                    for w in 0..wide {
                        let q = x + step * w as f64 / wide as f64;
                        if q < 0.0 {
                            continue;
                        }
                        let j = q as usize;
                        if j + 1 >= len {
                            continue;
                        }
                        let f = (q - j as f64) as f32;
                        let g = g / wide as f32;
                        for ch in 0..2 {
                            out[k * 2 + ch] += (s.pcm[j * 2 + ch] * (1.0 - f) + s.pcm[j * 2 + 2 + ch] * f) * g;
                        }
                    }
                }
                i = e;
            }
        }
    }
    for x in out.iter_mut() {
        let a = x.abs();
        if a > 0.78 {
            *x = x.signum() * (0.78 + 0.14 * ((a - 0.78) / 0.14).tanh());
        }
    } // catch peaks softly
}

/// While the window is being filmed, time moves by one frame per frame, however long drawing takes.
pub static FILM: Mutex<Option<Instant>> = Mutex::new(None);
pub fn now() -> Instant {
    FILM.lock().unwrap().unwrap_or_else(Instant::now)
}
pub fn filming() -> bool {
    FILM.lock().unwrap().is_some()
}

#[derive(Default)]
struct Live {
    on: AtomicBool,
    jump: AtomicU64,
    level: AtomicU64,
    project: Mutex<Option<Arc<Project>>>,
    start: Mutex<Option<(Instant, f64)>>,
}
pub struct Player {
    live: Arc<Live>,
    _stream: Option<cpal::Stream>,
    at: f64,
    since: Option<Instant>,
}
impl Player {
    pub fn new(pool: Arc<Pool>, silent: bool) -> Self {
        let live = Arc::new(Live::default());
        let s =
            if silent || std::env::var_os("HARDCUT_SILENT").is_some() { None } else { Self::open(live.clone(), pool) };
        Player { live, _stream: s, at: 0.0, since: None }
    }
    fn open(l: Arc<Live>, pool: Arc<Pool>) -> Option<cpal::Stream> {
        let dev = cpal::default_host().default_output_device()?;
        let cfg = cpal::StreamConfig { channels: 2, sample_rate: RATE, buffer_size: cpal::BufferSize::Default };
        let mut pos = 0.0f64;
        let mut seen = u64::MAX;
        let s = dev
            .build_output_stream(
                &cfg,
                move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    if !l.on.load(Relaxed) {
                        out.fill(0.0);
                        return;
                    }
                    let Some((t, at)) = *l.start.lock().unwrap() else {
                        out.fill(0.0);
                        return;
                    };
                    let now = at + t.elapsed().as_secs_f64();
                    let j = l.jump.load(Relaxed);
                    if j != seen || (now - pos).abs() > 0.08 {
                        pos = now;
                        seen = j;
                    }
                    let p = l.project.lock().unwrap().clone();
                    if let Some(p) = p {
                        mix(&p, &|m| pool.sound(m), pos, out);
                    }
                    pos += out.len() as f64 / 2.0 / RATE as f64;
                    let k = out.iter().fold(0f32, |a, b| a.max(b.abs()));
                    l.level.store(k.to_bits() as u64, Relaxed);
                },
                |_| {},
                None,
            )
            .ok()?;
        s.play().ok()?;
        Some(s)
    }
    pub fn update(&self, p: Arc<Project>) {
        *self.live.project.lock().unwrap() = Some(p);
    }
    pub fn playing(&self) -> bool {
        self.since.is_some()
    }
    pub fn time(&self) -> f64 {
        self.at + self.since.map_or(0.0, |s| now().saturating_duration_since(s).as_secs_f64())
    }
    pub fn seek(&mut self, t: f64) {
        self.at = t.max(0.0);
        if self.since.is_some() {
            self.play();
        }
    }
    pub fn play(&mut self) {
        let n = now();
        self.since = Some(n);
        *self.live.start.lock().unwrap() = Some((n, self.at));
        self.live.jump.fetch_add(1, Relaxed);
        self.live.on.store(true, Relaxed);
    }
    pub fn pause(&mut self) {
        self.at = self.time();
        self.since = None;
        self.live.on.store(false, Relaxed);
        self.live.level.store(0, Relaxed);
    }
    pub fn level(&self) -> f32 {
        f32::from_bits(self.live.level.load(Relaxed) as u32)
    }
}
