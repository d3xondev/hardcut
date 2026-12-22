//! Getting pictures and sound out of files. FFmpeg does the decoding, in its own processes.
//! While editing, frames come from a half-size copy where every frame stands alone, so any
//! frame is a few milliseconds away. Exports always go back to the original file.
use crate::model::*;
use anyhow::{Context, Result, anyhow};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufReader, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdout, Command, Stdio},
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
};

pub const RATE: u32 = 48000;

pub enum Pixels {
    Rgba(Vec<u8>),
    Yuv { data: Vec<u8>, wide: bool },
}
pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub px: Pixels,
}
pub struct Sound {
    pub pcm: Vec<f32>,
    pub peaks: Vec<f32>,
    pub beats: Vec<f32>,
}
pub const PEAK: usize = 512;

fn ff(bin: &str) -> Command {
    let mut c = Command::new(bin);
    c.stdin(Stdio::null()).stderr(Stdio::null());
    if bin == "ffmpeg" {
        c.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    }
    c
}

pub fn probe(path: &Path) -> Result<Media> {
    let out = ff("ffprobe")
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(path)
        .output()
        .context("ffprobe is not installed")?;
    let j: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    let streams = j["streams"].as_array().ok_or_else(|| anyhow!("not a media file"))?;
    let num = |v: &serde_json::Value| v.as_str().and_then(|s| s.parse::<f64>().ok());
    let video = streams.iter().find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1);
    let audio = streams.iter().any(|s| s["codec_type"] == "audio");
    let dur = num(&j["format"]["duration"]).unwrap_or(0.0);
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut m = Media {
        id: 0,
        path: path.canonicalize().unwrap_or(path.into()),
        name,
        kind: MediaKind::Audio,
        w: 0,
        h: 0,
        fps: 0.0,
        dur,
        has_audio: audio,
        ten_bit: false,
        full_range: false,
        bt601: false,
        beats: vec![],
    };
    if let Some(v) = video {
        m.w = v["width"].as_u64().unwrap_or(0) as u32;
        m.h = v["height"].as_u64().unwrap_or(0) as u32;
        let turn =
            v["side_data_list"].as_array().and_then(|l| l.iter().find_map(|s| s["rotation"].as_f64())).unwrap_or(0.0);
        if (turn.abs() as i64) % 180 == 90 {
            std::mem::swap(&mut m.w, &mut m.h);
        }
        let rate = |k: &str| {
            v[k].as_str().and_then(|s| {
                let (a, b) = s.split_once('/')?;
                let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
                (b > 0.0 && a > 0.0).then(|| a / b)
            })
        };
        let fps = rate("avg_frame_rate").or(rate("r_frame_rate")).unwrap_or(30.0);
        let near = [23.976, 24.0, 25.0, 29.97, 30.0, 48.0, 50.0, 59.94, 60.0, 90.0, 100.0, 120.0, 144.0]
            .into_iter()
            .min_by(|a, b| (a - fps).abs().total_cmp(&(b - fps).abs()))
            .unwrap_or(fps);
        m.fps = (if (near - fps).abs() < 0.35 { near } else { fps }).min(if dur > 120.0 { 60.0 } else { 150.0 });
        let pf = v["pix_fmt"].as_str().unwrap_or("");
        m.ten_bit = pf.contains("10") || pf.contains("12") || pf.contains("p16");
        m.full_range = v["color_range"] == "pc" || pf.starts_with("yuvj");
        let cs = v["color_space"].as_str().unwrap_or("unknown");
        m.bt601 = cs.starts_with("smpte170") || cs == "bt470bg" || (cs == "unknown" && m.h < 720);
        let still = ["png", "mjpeg", "webp", "bmp", "tiff", "gif"].contains(&v["codec_name"].as_str().unwrap_or(""))
            && (dur < 0.2
                || v["nb_frames"] == "1"
                || j["format"]["format_name"].as_str().unwrap_or("").contains("pipe")
                || j["format"]["format_name"] == "image2");
        m.kind = if still { MediaKind::Image } else { MediaKind::Video };
        if still {
            m.dur = 0.0;
            m.fps = 1.0;
        }
    } else if !audio {
        return Err(anyhow!("no picture or sound in {}", m.name));
    }
    if m.w == 0 && m.kind != MediaKind::Audio {
        return Err(anyhow!("could not read {}", m.name));
    }
    Ok(m)
}

/* ---- Proxies ---- */
pub struct Proxy {
    file: File,
    index: RwLock<Vec<(u64, u32)>>,
    pub done: AtomicBool,
    pub total: u32,
    made: AtomicU32,
}
impl Proxy {
    pub fn progress(&self) -> f32 {
        if self.done.load(Relaxed) {
            1.0
        } else {
            (self.made.load(Relaxed) as f32 / self.total.max(1) as f32).min(0.99)
        }
    }
    pub fn read(&self, i: i64) -> Option<Frame> {
        let (at, len) = {
            let ix = self.index.read().ok()?;
            if ix.is_empty() || (i as usize >= ix.len() && !self.done.load(Relaxed)) {
                return None;
            }
            ix[(i.max(0) as usize).min(ix.len() - 1)]
        };
        let mut b = vec![0; len as usize];
        self.file.read_exact_at(&mut b, at).ok()?;
        decode_jpeg(&b)
    }
}
fn decode_jpeg(b: &[u8]) -> Option<Frame> {
    use zune_jpeg::{
        JpegDecoder,
        zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions},
    };
    let mut d = JpegDecoder::new_with_options(
        ZCursor::new(b),
        DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA),
    );
    let px = d.decode().ok()?;
    let i = d.info()?;
    Some(Frame { w: i.width as u32, h: i.height as u32, px: Pixels::Rgba(px) })
}
pub fn cache_dir() -> PathBuf {
    let d = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or("/tmp".into())).join(".cache"))
        .join("hardcut");
    let _ = std::fs::create_dir_all(&d);
    d
}
/// Keep the proxy folder below a size limit by dropping what was used longest ago.
pub fn tidy_cache(limit: u64) {
    let mut v: Vec<_> = std::fs::read_dir(cache_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "proxy" || x == "index"))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((m.modified().ok()?, m.len(), e.path()))
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    let mut sum = 0;
    for (_, n, p) in v {
        sum += n;
        if sum > limit {
            let _ = std::fs::remove_file(p);
        }
    }
}
fn key(m: &Media) -> String {
    let md = std::fs::metadata(&m.path).ok();
    let mut h = 0xcbf29ce484222325u64;
    for b in format!(
        "{}|{:?}|{:?}|{}|3",
        m.path.display(),
        md.as_ref().map(|x| x.len()),
        md.and_then(|x| x.modified().ok()),
        m.fps
    )
    .bytes()
    {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
fn make_proxy(m: &Media) -> Result<Arc<Proxy>> {
    let base = cache_dir().join(key(m));
    let (pf, xf) = (base.with_extension("proxy"), base.with_extension("index"));
    let total = (m.dur * m.fps).ceil() as u32;
    if let (Ok(f), Ok(ix)) = (File::open(&pf), std::fs::read(&xf))
        && !ix.is_empty()
    {
        let _ = File::options().append(true).open(&pf).and_then(|f| f.set_modified(std::time::SystemTime::now()));
        let index = ix
            .chunks_exact(12)
            .map(|c| (u64::from_le_bytes(c[..8].try_into().unwrap()), u32::from_le_bytes(c[8..].try_into().unwrap())))
            .collect();
        return Ok(Arc::new(Proxy {
            file: f,
            index: RwLock::new(index),
            done: AtomicBool::new(true),
            total,
            made: AtomicU32::new(total),
        }));
    }
    let mut out = File::create(&pf)?;
    let p = Arc::new(Proxy {
        file: File::open(&pf)?,
        index: Default::default(),
        done: AtomicBool::new(false),
        total,
        made: AtomicU32::new(0),
    });
    let k = (540.0 / m.w.min(m.h) as f64).min(1.0);
    let even = |x: u32| ((x as f64 * k / 2.0).round() as u32 * 2).max(2);
    let vf = format!(
        "fps={},scale={}:{}:flags=area:in_color_matrix={}:out_color_matrix=bt601:out_range=pc,format=yuvj420p",
        m.fps,
        even(m.w),
        even(m.h),
        if m.bt601 { "bt601" } else { "bt709" }
    );
    let mut ch = ff("ffmpeg")
        .arg("-i")
        .arg(&m.path)
        .args(["-an", "-sn", "-vf", &vf, "-c:v", "mjpeg", "-q:v", "4", "-threads", "6", "-f", "image2pipe", "-"])
        .stdout(Stdio::piped())
        .spawn()?;
    let q = p.clone();
    std::thread::spawn(move || {
        let mut r = BufReader::with_capacity(1 << 20, ch.stdout.take().unwrap());
        let mut buf: Vec<u8> = Vec::new();
        let mut chunk = vec![0; 1 << 18];
        let (mut at, mut scan) = (0u64, 0usize);
        let mut ok = true;
        while let Ok(n) = r.read(&mut chunk) {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            while let Some(e) = buf[scan..].windows(2).position(|w| w == [0xff, 0xd9]).map(|i| scan + i + 2) {
                // end-of-image cannot occur inside a frame
                if out.write_all(&buf[..e]).is_err() {
                    ok = false;
                    break;
                }
                q.index.write().unwrap().push((at, e as u32));
                q.made.fetch_add(1, Relaxed);
                at += e as u64;
                buf.drain(..e);
                scan = 0;
            }
            if !ok {
                let _ = ch.kill();
                break;
            }
            scan = buf.len().saturating_sub(1);
        }
        let good = ch.wait().is_ok_and(|s| s.success()) && ok;
        let ix = q.index.read().unwrap();
        if good && !ix.is_empty() {
            let mut b = Vec::with_capacity(ix.len() * 12);
            for (a, l) in ix.iter() {
                b.extend(a.to_le_bytes());
                b.extend(l.to_le_bytes());
            }
            let _ = std::fs::write(&xf, b);
        }
        q.done.store(true, Relaxed);
    });
    Ok(p)
}

/* ---- Sound ---- */
fn load_sound(m: &Media) -> Option<Sound> {
    let o = ff("ffmpeg")
        .arg("-i")
        .arg(&m.path)
        .args(["-vn", "-sn", "-ac", "2", "-ar", "48000", "-f", "f32le", "-"])
        .output()
        .ok()?;
    let pcm: Vec<f32> = o.stdout.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    if pcm.is_empty() {
        return None;
    }
    let peaks = pcm.chunks(PEAK * 2).map(|c| c.iter().fold(0f32, |a, b| a.max(b.abs()))).collect();
    let beats = find_beats(&pcm);
    Some(Sound { pcm, peaks, beats })
}
/// Hits in the music: sudden rises of the bass and of the whole sound, compared with their surroundings.
pub fn find_beats(pcm: &[f32]) -> Vec<f32> {
    const HOP: usize = 256;
    let n = pcm.len() / 2 / HOP;
    let fps = RATE as f32 / HOP as f32;
    if n < 200 {
        return vec![];
    }
    // how much louder each instant is than the one before, for the kick, the body and the hats
    let (mut lo, mut mid) = (0.0f32, 0.0f32);
    let mut e = vec![[0.0f32; 3]; n];
    for (i, v) in e.iter_mut().enumerate() {
        for k in 0..HOP {
            let x = (pcm[(i * HOP + k) * 2] + pcm[(i * HOP + k) * 2 + 1]) * 0.5;
            lo += (x - lo) * 0.018;
            mid += (x - mid) * 0.22;
            let b = [lo, mid - lo, x - mid];
            for c in 0..3 {
                v[c] += b[c] * b[c];
            }
        }
        for c in v.iter_mut() {
            *c = (*c / HOP as f32 * 1e5 + 1.0).ln();
        }
    }
    let mut on: Vec<f32> = (0..n)
        .map(|i| {
            if i < 4 {
                0.0
            } else {
                (0..3)
                    .map(|c| (e[i][c] - (e[i - 2][c] + e[i - 3][c] + e[i - 4][c]) / 3.0).max(0.0) * [1.6, 0.8, 0.5][c])
                    .sum()
            }
        })
        .collect();
    // judge every hit against its surroundings, so quiet parts count too
    let w = (fps * 1.5) as usize;
    let mut sum = vec![0.0f64; n + 1];
    let mut sq = vec![0.0f64; n + 1];
    for i in 0..n {
        sum[i + 1] = sum[i] + on[i] as f64;
        sq[i + 1] = sq[i] + (on[i] as f64).powi(2);
    }
    on = (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(w), (i + w).min(n));
            let c = (b - a) as f64;
            let m = (sum[b] - sum[a]) / c;
            let d = ((sq[b] - sq[a]) / c - m * m).max(0.0).sqrt();
            (((on[i] as f64 - m) / (d + 0.15)) as f32).clamp(0.0, 5.0)
        })
        .collect();
    // tempo: the spacing at which the song looks most like itself, preferring 80 to 180 BPM
    let ac = |lag: f32| {
        let l = lag as usize;
        let f = lag - l as f32;
        let mut s = 0.0;
        for i in 0..n - l - 1 {
            s += on[i] * (on[i + l] * (1.0 - f) + on[i + l + 1] * f);
        }
        s / (n - l) as f32
    };
    let mut best = (0.0f32, fps * 0.5);
    let mut bpm = 60.0f32;
    while bpm < 210.0 {
        let p = 60.0 * fps / bpm;
        if p * 4.0 + 2.0 < n as f32 {
            let g = (-0.5 * ((bpm / 138.0).log2() / 0.9).powi(2)).exp();
            let v = (ac(p) + 0.6 * ac(p * 2.0) + 0.4 * ac(p * 4.0)) * g;
            if v > best.0 {
                best = (v, p);
            }
        }
        bpm += 0.5;
    }
    let p = best.1;
    if best.0 < 0.02 {
        return vec![];
    }
    // the chain of beats that keeps that spacing and lands on the strongest hits
    let mut score = on.clone();
    let mut from = vec![usize::MAX; n];
    let (near, far) = ((p * 0.6) as usize, (p * 1.6) as usize);
    for i in near..n {
        let mut b = (0.0f32, usize::MAX);
        for l in near.max(1)..=far.min(i) {
            let r = (l as f32 / p).ln();
            let v = score[i - l] - 160.0 * r * r;
            if v > b.0 {
                b = (v, i - l);
            }
        }
        score[i] += b.0;
        from[i] = b.1;
    }
    let mut at = (n.saturating_sub(far)..n).max_by(|a, b| score[*a].total_cmp(&score[*b])).unwrap_or(n - 1);
    let mut out = vec![];
    loop {
        out.push(at);
        if from[at] == usize::MAX {
            break;
        }
        at = from[at];
    }
    out.reverse();
    // drop beats that fall in silence before and after the song
    let loud = |i: usize| e[i.min(n - 1)].iter().fold(0.0f32, |a, b| a.max(*b)) > 0.7;
    out.into_iter()
        .filter(|&i| (i.saturating_sub(40)..(i + 40).min(n)).any(loud))
        .map(|i| (i as f32 - 1.0).max(0.0) / fps)
        .collect()
}

/* ---- Full quality decoding ---- */
struct Stream {
    child: Child,
    out: BufReader<ChildStdout>,
    next: i64,
    recent: VecDeque<(i64, Arc<Frame>)>,
    ended: bool,
}
impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
#[derive(Default)]
pub struct Decoder {
    streams: HashMap<(Id, Id), Stream>,
}
impl Decoder {
    fn open(m: &Media, at: i64) -> Option<Stream> {
        let mut c = ff("ffmpeg");
        if at > 0 {
            c.args(["-ss", &format!("{:.6}", (at as f64 - 0.25) / m.fps)]);
        }
        let fmt = if m.ten_bit { "yuv420p10le" } else { "yuv420p" };
        let mut ch = c
            .arg("-i")
            .arg(&m.path)
            .args([
                "-an",
                "-sn",
                "-vf",
                &format!("fps={},format={}", m.fps, if m.full_range && !m.ten_bit { "yuvj420p" } else { fmt }),
                "-f",
                "rawvideo",
                "-",
            ])
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let out = BufReader::with_capacity(1 << 22, ch.stdout.take()?);
        Some(Stream { child: ch, out, next: at, recent: VecDeque::new(), ended: false })
    }
    pub fn frame(&mut self, m: &Media, clip: Id, i: i64) -> Option<Arc<Frame>> {
        let i = i.clamp(0, ((m.dur * m.fps).ceil() as i64 - 1).max(0));
        let k = (m.id, clip);
        let bytes = {
            let (w, h) = (m.w as usize, m.h as usize);
            (w * h + 2 * w.div_ceil(2) * h.div_ceil(2)) * if m.ten_bit { 2 } else { 1 }
        };
        if bytes == 0 {
            return None;
        }
        let keep = (400_000_000 / bytes).clamp(6, 48) as i64;
        if let Some(s) = self.streams.get(&k) {
            if let Some(f) = s.recent.iter().find(|f| f.0 == i) {
                return Some(f.1.clone());
            }
            if s.ended && i >= s.next {
                return s.recent.back().map(|f| f.1.clone());
            }
        }
        let reuse = self.streams.get(&k).is_some_and(|s| i >= s.next && i < s.next + (m.fps * 2.0) as i64);
        if !reuse {
            let back = self.streams.get(&k).is_some_and(|s| i < s.next);
            self.streams.remove(&k);
            self.streams.insert(k, Self::open(m, if back { (i - keep + 4).max(0) } else { i })?);
        }
        let s = self.streams.get_mut(&k)?;
        while s.next <= i {
            let mut data = vec![0; bytes];
            if s.out.read_exact(&mut data).is_err() {
                s.ended = true;
                break;
            }
            s.recent.push_back((s.next, Arc::new(Frame { w: m.w, h: m.h, px: Pixels::Yuv { data, wide: m.ten_bit } })));
            s.next += 1;
            while s.recent.len() as i64 > keep {
                s.recent.pop_front();
            }
        }
        s.recent.back().map(|f| f.1.clone())
    }
    pub fn retain(&mut self, live: &HashSet<Id>) {
        self.streams.retain(|k, _| live.contains(&k.1));
    }
}
pub fn load_image(m: &Media) -> Option<Frame> {
    let k = (4096.0 / m.w.max(m.h) as f64).min(1.0);
    let (w, h) = ((m.w as f64 * k).round() as u32, (m.h as f64 * k).round() as u32);
    let o = ff("ffmpeg")
        .arg("-i")
        .arg(&m.path)
        .args([
            "-frames:v",
            "1",
            "-vf",
            &format!("scale={w}:{h}:flags=lanczos"),
            "-pix_fmt",
            "rgba",
            "-f",
            "rawvideo",
            "-",
        ])
        .output()
        .ok()?;
    (o.stdout.len() == (w * h * 4) as usize).then(|| Frame { w, h, px: Pixels::Rgba(o.stdout) })
}

/* ---- The pool: everything loaded, shared between threads ---- */
type Slot<T> = Mutex<HashMap<Id, Option<Arc<T>>>>;
type Still = (Id, i64);
#[derive(Default)]
pub struct Pool {
    proxies: Slot<Proxy>,
    sounds: Slot<Sound>,
    images: Slot<Frame>,
    still_want: Mutex<Option<(Media, i64)>>,
    still: Mutex<HashMap<Still, Arc<Frame>>>,
    busy: AtomicBool,
    news: AtomicU32,
}
impl Pool {
    /// Changes whenever something finished loading, and whether more is on its way.
    pub fn stir(&self) -> (u32, bool) {
        let mut n = self.news.load(Relaxed);
        let mut wait = self.busy.load(Relaxed);
        for p in self.proxies.lock().unwrap().values().flatten() {
            n = n.wrapping_add(p.made.load(Relaxed) / 30);
            if !p.done.load(Relaxed) {
                wait = true;
            } else {
                n = n.wrapping_add(1);
            }
        }
        (n, wait)
    }
    pub fn loaded_sound(&self, id: Id) -> Option<Arc<Sound>> {
        self.sounds.lock().unwrap().get(&id).cloned().flatten()
    }
    pub fn proxy(&self, m: &Media) -> Option<Arc<Proxy>> {
        self.proxies.lock().unwrap().entry(m.id).or_insert_with(|| make_proxy(m).ok()).clone()
    }
    pub fn load(self: &Arc<Self>, m: &Media) {
        if m.kind == MediaKind::Video {
            self.proxy(m);
        }
        if m.has_audio {
            self.sound(m);
        }
        if m.kind == MediaKind::Image {
            self.image(m, false);
        }
    }
    pub fn sound(self: &Arc<Self>, m: &Media) -> Option<Arc<Sound>> {
        if !m.has_audio {
            return None;
        }
        let mut s = self.sounds.lock().unwrap();
        if let Some(x) = s.get(&m.id) {
            return x.clone();
        }
        s.insert(m.id, None);
        let (p, m) = (self.clone(), m.clone());
        std::thread::spawn(move || {
            if let Some(x) = load_sound(&m) {
                p.sounds.lock().unwrap().insert(m.id, Some(Arc::new(x)));
                p.news.fetch_add(1, Relaxed);
            }
        });
        None
    }
    pub fn sound_now(&self, m: &Media) -> Option<Arc<Sound>> {
        if !m.has_audio {
            return None;
        }
        if let Some(Some(x)) = self.sounds.lock().unwrap().get(&m.id) {
            return Some(x.clone());
        }
        let x = Arc::new(load_sound(m)?);
        self.sounds.lock().unwrap().insert(m.id, Some(x.clone()));
        Some(x)
    }
    pub fn image(self: &Arc<Self>, m: &Media, wait: bool) -> Option<Arc<Frame>> {
        {
            let s = self.images.lock().unwrap();
            if let Some(x) = s.get(&m.id)
                && (x.is_some() || !wait)
            {
                return x.clone();
            }
        }
        if wait {
            let x = load_image(m).map(Arc::new);
            self.images.lock().unwrap().insert(m.id, x.clone());
            return x;
        }
        self.images.lock().unwrap().insert(m.id, None);
        let (p, m) = (self.clone(), m.clone());
        std::thread::spawn(move || {
            let x = load_image(&m).map(Arc::new);
            p.images.lock().unwrap().insert(m.id, x);
            p.news.fetch_add(1, Relaxed);
        });
        None
    }
    /// The original frame, for a paused picture. Returns nothing until it has been decoded in the background.
    pub fn still(self: &Arc<Self>, m: &Media, i: i64) -> Option<Arc<Frame>> {
        if let Some(f) = self.still.lock().unwrap().get(&(m.id, i)) {
            return Some(f.clone());
        }
        *self.still_want.lock().unwrap() = Some((m.clone(), i));
        if !self.busy.swap(true, Relaxed) {
            let p = self.clone();
            std::thread::spawn(move || {
                while let Some((m, i)) = {
                    let w = p.still_want.lock().unwrap().take();
                    w
                } {
                    if let Some(f) = Decoder::default().frame(&m, 0, i) {
                        let mut s = p.still.lock().unwrap();
                        if s.len() > 6 {
                            s.clear();
                        }
                        s.insert((m.id, i), f);
                        p.news.fetch_add(1, Relaxed);
                    }
                }
                p.busy.store(false, Relaxed);
            });
        }
        None
    }
}
