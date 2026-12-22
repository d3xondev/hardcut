//! Final renders: original files in, full motion blur, ten-bit pictures to the encoder.
use crate::{audio, engine::*, media::*, model::*};
use anyhow::{Context, Result, anyhow, bail};
use std::{
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc::sync_channel,
    },
    time::Instant,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Codec {
    H264,
    Hevc,
    Av1,
    ProRes,
}
impl Codec {
    pub const ALL: [Codec; 4] = [Codec::H264, Codec::Hevc, Codec::Av1, Codec::ProRes];
    pub fn name(self) -> &'static str {
        match self {
            Codec::H264 => "H.264",
            Codec::Hevc => "HEVC 10-bit",
            Codec::Av1 => "AV1 10-bit",
            Codec::ProRes => "ProRes 422 HQ",
        }
    }
    pub fn note(self) -> &'static str {
        match self {
            Codec::H264 => "Plays everywhere. Best for Discord, YouTube and TikTok.",
            Codec::Hevc => "Cleaner gradients at half the size. Most phones and players.",
            Codec::Av1 => "Smallest files. Newer devices and YouTube.",
            Codec::ProRes => "Huge, nearly lossless. For editing further.",
        }
    }
    pub fn ext(self) -> &'static str {
        if self == Codec::ProRes { "mov" } else { "mp4" }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Quality {
    Master,
    High,
    Small,
}
impl Quality {
    pub const ALL: [Quality; 3] = [Quality::Master, Quality::High, Quality::Small];
    pub fn name(self) -> &'static str {
        match self {
            Quality::Master => "Master",
            Quality::High => "High",
            Quality::Small => "Small file",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Job {
    pub path: PathBuf,
    pub w: u32,
    pub h: u32,
    pub fps: f64,
    pub codec: Codec,
    pub quality: Quality,
    pub gpu: bool,
}
#[derive(Default)]
pub struct Status {
    pub done: AtomicU32,
    pub total: AtomicU32,
    pub stop: AtomicBool,
    pub result: Mutex<Option<Result<String, String>>>,
    pub began: Mutex<Option<Instant>>,
}

fn encoder(j: &Job) -> Vec<String> {
    let q = match j.quality {
        Quality::Master => 0,
        Quality::High => 1,
        Quality::Small => 2,
    };
    let nv = |c: &str, cq: [u32; 3]| {
        format!(
            "-c:v {c} -preset p7 -tune hq -rc vbr -cq {} -b:v 0 -multipass fullres -spatial-aq 1 -rc-lookahead 32",
            cq[q]
        )
    };
    let s = match (j.codec, j.gpu) {
        (Codec::H264, false) => format!(
            "-c:v libx264 -preset {} -crf {} -x264-params aq-mode=3 -profile:v high -pix_fmt yuv420p",
            if q == 0 { "slow" } else { "medium" },
            [13, 17, 23][q]
        ),
        (Codec::H264, true) => {
            nv("h264_nvenc", [14, 19, 27]) + " -temporal-aq 1 -bf 3 -profile:v high -pix_fmt yuv420p"
        }
        (Codec::Hevc, false) => format!(
            "-c:v libx265 -preset medium -crf {} -x265-params log-level=error -pix_fmt yuv420p10le -tag:v hvc1",
            [14, 18, 24][q]
        ),
        (Codec::Hevc, true) => nv("hevc_nvenc", [15, 20, 28]) + " -profile:v main10 -pix_fmt p010le -tag:v hvc1",
        (Codec::Av1, false) => format!("-c:v libsvtav1 -preset 5 -crf {} -pix_fmt yuv420p10le", [18, 25, 35][q]),
        (Codec::Av1, true) => nv("av1_nvenc", [18, 25, 34]) + " -pix_fmt p010le",
        (Codec::ProRes, _) => "-c:v prores_ks -profile:v 3 -vendor apl0 -pix_fmt yuv422p10le".into(),
    };
    s.split(' ').map(String::from).collect()
}
pub fn has_encoder(name: &str) -> bool {
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=s=256x256:d=0.1",
            "-c:v",
            name,
            "-f",
            "null",
            "-",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn run(mut e: Engine, p: &Project, j: &Job, st: &Status) -> Result<String> {
    let dur = p.dur();
    if dur <= 0.0 {
        bail!("The timeline is empty.");
    }
    let total = (dur * j.fps).round().max(1.0) as u32;
    st.total.store(total, Relaxed);
    *st.began.lock().unwrap() = Some(Instant::now());
    let mut p = p.clone();
    p.fps = j.fps;
    let snd = std::env::temp_dir().join(format!("hardcut-{}.pcm", std::process::id()));
    {
        let pool = e.pool.clone();
        let sounds: std::collections::HashMap<Id, Option<Arc<Sound>>> = p
            .media
            .iter()
            .filter(|m| p.tracks.iter().any(|t| t.clips.iter().any(|c| c.media() == Some(m.id))))
            .map(|m| (m.id, pool.sound_now(m)))
            .collect();
        let mut f = std::io::BufWriter::new(std::fs::File::create(&snd)?);
        let n = (total as f64 / j.fps * RATE as f64) as usize;
        let mut b = vec![0f32; 4800 * 2];
        let mut i = 0;
        while i < n {
            let k = 4800.min(n - i);
            audio::mix(&p, &|m| sounds.get(&m.id).cloned().flatten(), i as f64 / RATE as f64, &mut b[..k * 2]);
            f.write_all(bytemuck::cast_slice(&b[..k * 2]))?;
            i += k;
        }
        f.flush()?;
    }
    let part = j.path.with_extension(format!("part.{}", j.codec.ext()));
    let mut c = Command::new("ffmpeg");
    c.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "x2bgr10le",
        "-s",
        &format!("{}x{}", j.w, j.h),
        "-r",
        &format!("{}", j.fps),
        "-i",
        "-",
        "-f",
        "f32le",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-i",
    ])
    .arg(&snd)
    .args([
        "-map",
        "0:v",
        "-map",
        "1:a",
        "-vf",
        "scale=out_color_matrix=bt709:out_range=tv:flags=lanczos+accurate_rnd+full_chroma_int",
    ])
    .args(encoder(j))
    .args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]);
    if j.codec == Codec::ProRes {
        c.args(["-c:a", "pcm_s16le"]);
    } else {
        c.args(["-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart"]);
    }
    let mut ch =
        c.arg(&part).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().context("ffmpeg is not installed")?;
    let mut pipe = ch.stdin.take().unwrap();
    let mut err = ch.stderr.take().unwrap();
    let errs = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let (tx, rx) = sync_channel::<Vec<u8>>(4);
    let wr = std::thread::spawn(move || {
        for b in rx {
            if pipe.write_all(&b).is_err() {
                return false;
            }
        }
        true
    });
    let mut rd = Reader::new(&e, j.w, j.h, wgpu::TextureFormat::Rgb10a2Unorm, 3);
    let mut ok = true;
    for i in 0..total {
        if st.stop.load(Relaxed) {
            ok = false;
            break;
        }
        let t = i as f64 / j.fps;
        let tex = e.render(&p, t, j.w, j.h);
        rd.push(&e, &tex, i as f32, false);
        e.g.recycle(tex);
        if rd.full()
            && let Some(b) = rd.pop()
            && tx.send(b).is_err()
        {
            ok = false;
            break;
        }
        st.done.store(i + 1, Relaxed);
    }
    while ok && let Some(b) = rd.pop() {
        ok &= tx.send(b).is_ok();
    }
    drop(tx);
    let wrote = wr.join().unwrap_or(false);
    let stopped = st.stop.load(Relaxed);
    if stopped {
        let _ = ch.kill();
    }
    let good = ch.wait()?.success();
    let msg = errs.join().unwrap_or_default();
    let _ = std::fs::remove_file(&snd);
    if stopped {
        let _ = std::fs::remove_file(&part);
        bail!("Stopped.");
    }
    if !good || !wrote {
        let _ = std::fs::remove_file(&part);
        return Err(anyhow!("The encoder failed. {}", msg.lines().last().unwrap_or("")));
    }
    std::fs::rename(&part, &j.path)?;
    Ok(j.path.display().to_string())
}
