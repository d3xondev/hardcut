//! Command line: `hardcut export`, plus contact sheets of every preset for checking them by eye.
use crate::{engine::*, export::*, gpu, media::*, model::*, presets};
use anyhow::{Result, anyhow};
use std::{path::Path, sync::Arc, time::Instant};

pub fn png(path: &str, w: u32, h: u32, d: &[u8]) -> Result<()> {
    let f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut e = png::Encoder::new(f, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    e.write_header()?.write_image_data(d)?;
    Ok(())
}
fn engine(mode: Mode) -> Result<Engine> {
    let (d, q) = gpu::headless()?;
    Ok(Engine::new(d, q, Arc::new(Pool::default()), mode))
}
pub fn load(path: &str) -> Result<Project> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
fn shoot(e: &mut Engine, p: &Project, t: f64, w: u32, h: u32) -> Vec<u8> {
    let x = e.render(p, t, w, h);
    let mut r = Reader::new(e, w, h, wgpu::TextureFormat::Rgba8Unorm, 1);
    r.push(e, &x, 0.0, false);
    e.g.recycle(x);
    r.pop().unwrap()
}

pub fn run(a: &[String]) -> Result<()> {
    let s = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or("");
    match s(0) {
        "export" => {
            let p = load(s(1))?;
            let codec = match s(3) {
                "hevc" => Codec::Hevc,
                "av1" => Codec::Av1,
                "prores" => Codec::ProRes,
                _ => Codec::H264,
            };
            let j = Job {
                path: s(2).into(),
                w: p.w,
                h: p.h,
                fps: p.fps,
                codec,
                quality: Quality::Master,
                gpu: s(4) == "gpu",
            };
            let st = Status::default();
            let t = Instant::now();
            let o = run_job(&p, &j, &st)?;
            let n = st.total.load(std::sync::atomic::Ordering::Relaxed);
            println!("{o}: {n} frames, {:.1} fps", n as f64 / t.elapsed().as_secs_f64());
        }
        "frame" => {
            let p = load(s(1))?;
            let (w, h) = (p.w, p.h);
            let mut e = engine(Mode::Export)?;
            let d = shoot(&mut e, &p, s(2).parse()?, w, h);
            png(s(3), w, h, &d)?;
        }
        // every preset as data, for writing projects by script
        "presets" => {
            let fx = |v: &[presets::Preset]| {
                v.iter()
                    .map(|x| {
                        serde_json::json!({
                        "name": x.name,
                        "cat": x.cat,
                        "dur": x.dur,
                        "kill": x.kill,
                        "fx": presets::build(x),
                        })
                    })
                    .collect::<Vec<_>>()
            };
            let transitions: Vec<_> = presets::TRANSITIONS
                .iter()
                .map(|t| serde_json::json!({ "id": t.id, "name": t.name, "dur": t.dur }))
                .collect();
            let speeds: Vec<_> =
                presets::SPEEDS.iter().map(|s| serde_json::json!({ "name": s.0, "points": s.1 })).collect();
            let text = presets::TEXTS.iter().map(|x| { let (d, f) = (x.make)(); let fx: Vec<_> = f.iter().map(|(a, b, c)| presets::make_fx(a, b, c)).collect();
serde_json::json!({ "name": x.name, "dur": x.dur, "y": presets::home_y(x.name), "doc": d, "fx": fx }) }).collect::<Vec<_>>();
            println!(
                "{}",
                serde_json::json!({
                    "effects": fx(presets::EFFECTS),
                    "looks": fx(presets::LOOKS),
                    "texts": text,
                    "transitions": transitions,
                    "speeds": speeds,
                })
            );
        }
        // sheet <fx|look|trans|text> <out.png> <from> <to> <clip> <clip b> <times...>
        "sheet" => {
            let (from, to): (usize, usize) = (s(3).parse()?, s(4).parse()?);
            let (cw, ch) = (480u32, 270u32);
            let mut e = engine(Mode::Export)?;
            let mut p = Project::default();
            let mut ids = vec![];
            for f in [s(5), s(6)] {
                let mut m = probe(Path::new(f))?;
                m.id = p.new_id();
                ids.push(m.id);
                p.media.push(m);
            }
            let times: Vec<f64> = a[7..].iter().filter_map(|x| x.parse().ok()).collect();
            let names: Vec<&str> = match s(1) {
                "fx" => presets::EFFECTS.iter().map(|p| p.name).collect(),
                "look" => presets::LOOKS.iter().map(|p| p.name).collect(),
                "trans" => presets::TRANSITIONS.iter().map(|p| p.name).collect(),
                _ => presets::TEXTS.iter().map(|p| p.name).collect(),
            };
            let to = to.min(names.len());
            if from >= to {
                return Err(anyhow!("nothing in that range"));
            }
            let (gw, gh) = (cw * times.len() as u32, ch * (to - from) as u32);
            let mut img = vec![0u8; (gw * gh * 4) as usize];
            for (row, i) in (from..to).enumerate() {
                let mut q = p.clone();
                q.tracks[0].clips.clear();
                let mut c = Clip::new(900, "a", 0.0, 4.0, ClipKind::Media { media: ids[0], offset: 5.0 });
                let mut base = 0.0;
                match s(1) {
                    "fx" | "look" => {
                        let x = if s(1) == "fx" { &presets::EFFECTS[i] } else { &presets::LOOKS[i] };
                        q.tracks[0].clips.push(c);
                        let f = presets::clip_of(x, 901, 0.0, x.dur);
                        q.add_track(TrackKind::Visual, 1);
                        q.tracks[1].clips.push(f);
                    }
                    "trans" => {
                        let d = &presets::TRANSITIONS[i];
                        c.dur = 1.0;
                        q.tracks[0].clips.push(c);
                        let mut b = Clip::new(902, "b", 1.0, 3.0, ClipKind::Media { media: ids[1], offset: 4.0 });
                        b.trans = Some(Transition { id: d.id.into(), dur: d.dur });
                        q.tracks[0].clips.push(b);
                        base = 1.0 - d.dur / 2.0;
                    }
                    _ => {
                        let x = &presets::TEXTS[i];
                        let (d, f) = (x.make)();
                        q.tracks[0].clips.push(c);
                        let mut t = Clip::new(903, "t", 0.0, x.dur, ClipKind::Text(d));
                        t.tf.y.v = presets::home_y(x.name);
                        t.fx = f.iter().map(|(a, b, c)| presets::make_fx(a, b, c)).collect();
                        q.add_track(TrackKind::Visual, 1);
                        q.tracks[1].clips.push(t);
                    }
                }
                for (col, t) in times.iter().enumerate() {
                    let t = if s(1) == "trans" { base + t * presets::TRANSITIONS[i].dur } else { *t };
                    let d = shoot(&mut e, &q, t, cw, ch);
                    for y in 0..ch {
                        let o = (((row as u32 * ch + y) * gw + col as u32 * cw) * 4) as usize;
                        img[o..o + (cw * 4) as usize]
                            .copy_from_slice(&d[(y * cw * 4) as usize..((y + 1) * cw * 4) as usize]);
                    }
                }
            }
            png(s(2), gw, gh, &img)?;
            println!("{}", names[from..to].join(" | "));
        }
        _ => {
            return Err(anyhow!(
                "usage: hardcut [project.hardcut]\n       \
hardcut export <project> <out> [h264|hevc|av1|prores] [gpu]\n       \
hardcut frame <project> <seconds> <out.png>"
            ));
        }
    }
    Ok(())
}
fn run_job(p: &Project, j: &Job, st: &Status) -> Result<String> {
    crate::export::run(engine(Mode::Export)?, p, j, st)
}
