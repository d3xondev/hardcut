//! Drives the real window code without a window: scripted clicks and keys in, screenshots out.
use crate::{
    audio::{FILM, now},
    gpu,
    ui::App,
};
use anyhow::Result;
use egui::*;
use std::sync::Arc;
#[derive(Debug)]
struct Drop(std::path::PathBuf);
impl DroppedFile for Drop {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> std::result::Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}
/// Drives the editor without a window, for screenshots and tests.
///
/// `hardcut shot <w> <h> <project or -> <step>...`
///
/// Steps: move:x,y click:x,y dbl:x,y right:x,y drag:x,y,x,y key:Name[+ctrl][+shift] text:words
/// wait:frames settle file:path png:path say
pub fn run(a: &[String]) -> Result<()> {
    let (w, h): (u32, u32) = (a[0].parse()?, a[1].parse()?);
    let (dev, q) = gpu::headless()?;
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let rd = Arc::new(epaint::mutex::RwLock::new(egui_wgpu::Renderer::new(&dev, fmt, Default::default())));
    let ctx = Context::default();
    let open = (a[2] != "-").then(|| a[2].clone().into());
    let mut app = App::new(&ctx, (dev.clone(), q.clone(), rd.clone()), open, true, None);
    let tex = dev.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: fmt,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&Default::default());
    let sd = egui_wgpu::ScreenDescriptor { size_in_pixels: [w, h], pixels_per_point: 1.0 };
    let t0 = std::time::Instant::now();
    let stat = std::cell::Cell::new((0u32, 0.0f64, 0.0f64));
    let ppp: f32 = std::env::var("HARDCUT_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let sd = egui_wgpu::ScreenDescriptor { pixels_per_point: ppp, ..sd };
    let rec: std::cell::RefCell<Option<(std::process::Child, std::time::Instant, u64)>> = Default::default();
    let cursor = std::cell::Cell::new((Pos2::ZERO, false));
    let read = || -> Vec<u8> {
        let row = (w * 4).next_multiple_of(256);
        let b = dev.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = dev.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &b,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
            },
            tex.size(),
        );
        q.submit([e.finish()]);
        b.map_async(wgpu::MapMode::Read, .., |_| {});
        let _ = dev.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
        let m = b.get_mapped_range(..).expect("readback");
        let mut d = Vec::with_capacity((w * h * 4) as usize);
        for r in m.chunks(row as usize) {
            d.extend_from_slice(&r[..(w * 4) as usize]);
        }
        d
    };
    let frame = |app: &mut App, ev: Vec<Event>, m: Modifiers, files: Vec<Arc<dyn DroppedFile + Send + Sync>>| {
        let s = std::time::Instant::now();
        for e in &ev {
            match e {
                Event::PointerMoved(p) => cursor.set((*p, cursor.get().1)),
                Event::PointerButton { pressed, .. } => cursor.set((cursor.get().0, *pressed)),
                _ => {}
            }
        }
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32) / ppp)),
            time: Some(now().saturating_duration_since(t0).as_secs_f64()),
            events: std::iter::once(Event::ModifiersChanged(m)).chain(ev).collect(),
            dropped_files: files,
            focused: true,
            max_texture_side: Some(8192),
            ..Default::default()
        };
        input.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        let out = ctx.run_ui(input, |ui| {
            app.ui(ui);
            if rec.borrow().is_some() {
                let (at, down) = cursor.get();
                let k = if down { 1.25 } else { 1.5 };
                let v = |x: f32, y: f32| at + vec2(x, y) * k;
                let g = ui.ctx().layer_painter(LayerId::new(Order::Debug, Id::new("pointer")));
                let (a, b, c, d) = (v(0.0, 0.0), v(0.0, 17.0), v(4.7, 12.9), v(12.2, 12.2));
                let o = Stroke::new(3.0, Color32::from_gray(12));
                g.add(Shape::closed_line(vec![a, b, c, d], o));
                g.add(Shape::convex_polygon(vec![a, b, c], Color32::WHITE, Stroke::NONE));
                g.add(Shape::convex_polygon(vec![a, c, d], Color32::WHITE, Stroke::NONE));
            }
        });
        let jobs = ctx.tessellate(out.shapes, ppp);
        let mut r = rd.write();
        for (id, l) in &out.textures_delta.set {
            for d in l {
                r.update_texture(&dev, &q, *id, d);
            }
        }
        let mut enc = dev.create_command_encoder(&Default::default());
        let extra = r.update_buffers(&dev, &q, &mut enc, &jobs, &sd);
        {
            let mut p = enc
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            r.render(&mut p, &jobs, &sd);
        }
        q.submit(extra.into_iter().chain([enc.finish()]));
        for id in &out.textures_delta.free {
            r.free_texture(id);
        }
        let _ = dev.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
        let ms = s.elapsed().as_secs_f64() * 1000.0;
        let k = stat.get();
        stat.set((k.0 + 1, k.1 + ms, k.2.max(ms)));
        if let Some((c, _, n)) = rec.borrow_mut().as_mut() {
            use std::io::Write;
            let d = read();
            let _ = c.stdin.as_mut().unwrap().write_all(&d);
            *n += 1;
            let t = now() + std::time::Duration::from_nanos(16_666_667);
            *FILM.lock().unwrap() = Some(t);
        } else {
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        ms
    };
    let no = Modifiers::NONE;
    for _ in 0..3 {
        frame(&mut app, vec![], no, vec![]);
    }
    for s in &a[3..] {
        let (k, v) = s.split_once(':').unwrap_or((s, ""));
        let nums: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        let at = |i: usize| pos2(nums[i], nums[i + 1]);
        let but =
            |p: Pos2, b: PointerButton, d: bool| Event::PointerButton { pos: p, button: b, pressed: d, modifiers: no };
        let l = PointerButton::Primary;
        match k {
            // rec:file.mp4 starts a recording with a pointer, rec: ends it. glide:x,y,ms moves, carry:x,y,x,y,ms drags, still:ms waits
            "rec" => {
                if let Some((mut c, _, n)) = rec.borrow_mut().take() {
                    drop(c.stdin.take());
                    c.wait()?;
                    *FILM.lock().unwrap() = None;
                    println!("{n} frames");
                }
                if !v.is_empty() {
                    let c = std::process::Command::new("ffmpeg")
                        .args([
                            "-hide_banner",
                            "-loglevel",
                            "error",
                            "-y",
                            "-f",
                            "rawvideo",
                            "-pix_fmt",
                            "rgba",
                            "-s",
                            &format!("{w}x{h}"),
                            "-r",
                            "60",
                            "-i",
                            "-",
                            "-vf",
                            "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
                            "-c:v",
                            "h264_nvenc",
                            "-preset",
                            "p4",
                            "-rc",
                            "vbr",
                            "-cq",
                            "14",
                            "-b:v",
                            "0",
                            "-g",
                            "30",
                            "-colorspace",
                            "bt709",
                            "-color_primaries",
                            "bt709",
                            "-color_trc",
                            "bt709",
                            v,
                        ])
                        .stdin(std::process::Stdio::piped())
                        .spawn()?;
                    *rec.borrow_mut() = Some((c, std::time::Instant::now(), 0));
                    *FILM.lock().unwrap() = Some(std::time::Instant::now());
                }
            }
            "still" => {
                let t = now();
                while now().saturating_duration_since(t).as_millis() < nums[0] as u128 {
                    frame(&mut app, vec![], no, vec![]);
                }
            }
            "glide" | "carry" => {
                let (from, to, ms) =
                    if k == "glide" { (cursor.get().0, at(0), nums[2]) } else { (at(0), at(2), nums[4]) };
                if k == "carry" {
                    frame(&mut app, vec![Event::PointerMoved(from)], no, vec![]);
                    frame(&mut app, vec![but(from, l, true)], no, vec![]);
                }
                let t = now();
                loop {
                    let x = (now().saturating_duration_since(t).as_secs_f32() * 1000.0 / ms).min(1.0);
                    let e = x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
                    let bow = (x * std::f32::consts::PI).sin() * (to - from).length() * 0.05;
                    let q = from + (to - from) * e + vec2(0.0, -bow);
                    frame(&mut app, vec![Event::PointerMoved(q)], no, vec![]);
                    if x >= 1.0 {
                        break;
                    }
                }
                if k == "carry" {
                    for _ in 0..6 {
                        frame(&mut app, vec![], no, vec![]);
                    }
                    frame(&mut app, vec![but(to, l, false)], no, vec![]);
                    frame(&mut app, vec![], no, vec![]);
                }
            }
            "move" => {
                frame(&mut app, vec![Event::PointerMoved(at(0))], no, vec![]);
                frame(&mut app, vec![], no, vec![]);
            }
            "click" | "dbl" | "right" => {
                let b = if k == "right" { PointerButton::Secondary } else { l };
                frame(&mut app, vec![Event::PointerMoved(at(0))], no, vec![]);
                frame(&mut app, vec![], no, vec![]);
                for _ in 0..if k == "dbl" { 2 } else { 1 } {
                    frame(&mut app, vec![but(at(0), b, true)], no, vec![]);
                    frame(&mut app, vec![but(at(0), b, false)], no, vec![]);
                }
                if k != "dbl" {
                    std::thread::sleep(std::time::Duration::from_millis(320));
                }
                frame(&mut app, vec![], no, vec![]);
            }
            "drag" => {
                let (p, z) = (at(0), at(2));
                frame(&mut app, vec![Event::PointerMoved(p)], no, vec![]);
                frame(&mut app, vec![], no, vec![]);
                frame(&mut app, vec![but(p, l, true)], no, vec![]);
                for i in 1..=12 {
                    frame(&mut app, vec![Event::PointerMoved(p + (z - p) * (i as f32 / 12.0))], no, vec![]);
                }
                if v.ends_with(",hold") {
                    continue;
                }
                frame(&mut app, vec![but(z, l, false)], no, vec![]);
                frame(&mut app, vec![], no, vec![]);
            }
            "key" => {
                let mut it = v.split('+');
                let key = Key::from_name(it.next().unwrap_or("")).ok_or_else(|| anyhow::anyhow!("no key {v}"))?;
                let mut m = no;
                for x in it {
                    if x == "ctrl" {
                        m.ctrl = true;
                        m.command = true;
                    }
                    if x == "shift" {
                        m.shift = true;
                    }
                }
                if m.command && key == Key::C {
                    frame(&mut app, vec![Event::Copy], m, vec![]);
                    continue;
                }
                if m.command && key == Key::V {
                    frame(&mut app, vec![Event::Paste("x".into())], m, vec![]);
                    continue;
                }
                let ev = |d| Event::Key { key, physical_key: None, pressed: d, repeat: false, modifiers: m };
                frame(&mut app, vec![ev(true)], m, vec![]);
                frame(&mut app, vec![ev(false)], no, vec![]);
            }
            "text" => {
                frame(&mut app, vec![Event::Text(v.into())], no, vec![]);
            }
            "file" => {
                let f = Arc::new(Drop(v.into()));
                frame(&mut app, vec![], no, vec![f]);
            }
            "wait" => {
                for _ in 0..v.parse::<u32>().unwrap_or(10) {
                    frame(&mut app, vec![], no, vec![]);
                }
            }
            "settle" => {
                let t = std::time::Instant::now();
                let mut calm = 0;
                while calm < 25 && t.elapsed().as_secs() < 30 {
                    frame(&mut app, vec![], no, vec![]);
                    if app.busy() {
                        calm = 0;
                    } else {
                        calm += 1;
                    }
                }
            }
            "perf" => {
                let k = stat.replace((0, 0.0, 0.0));
                println!("{v}: {} frames, average {:.1} ms, worst {:.1} ms", k.0, k.1 / k.0 as f64, k.2);
            }
            // monkey:seed,seconds clicks, drags and types at random and checks that the edit stays sound
            "monkey" => {
                let mut z = (nums[0] as u64 + 1) * 0x9E37_79B9_7F4A_7C15;
                let mut rnd = move |n: u32| -> u32 {
                    z ^= z << 13;
                    z ^= z >> 7;
                    z ^= z << 17;
                    ((z >> 20) % n.max(1) as u64) as u32
                };
                let t0 = std::time::Instant::now();
                let mut n = 0;
                let mut bad = 0;
                let (w, h) = (w as f32, h as f32);
                while t0.elapsed().as_secs_f32() < nums[1] {
                    n += 1;
                    let mut any = |top: f32| pos2(rnd(w as u32) as f32, top + rnd((h - top) as u32) as f32);
                    let (a, b, c) = (any(46.0), any(h * 0.64), any(h * 0.64));
                    let ctrl = Modifiers { ctrl: true, command: true, ..no };
                    let what = rnd(20);
                    eprintln!("{n} {what} {a:?} {b:?} {c:?}");
                    match what {
                        0..=7 => {
                            let from = if what > 5 { pos2(a.x.min(w * 0.27), a.y.min(h * 0.6)) } else { b };
                            frame(&mut app, vec![Event::PointerMoved(from)], no, vec![]);
                            frame(&mut app, vec![but(from, l, true)], no, vec![]);
                            for to in [c, any2(&mut rnd, w, h), b] {
                                for i in 1..=4 {
                                    frame(
                                        &mut app,
                                        vec![Event::PointerMoved(from + (to - from) * (i as f32 / 4.0))],
                                        no,
                                        vec![],
                                    );
                                }
                                if rnd(9) == 0 {
                                    frame(
                                        &mut app,
                                        vec![Event::Key {
                                            key: Key::Escape,
                                            physical_key: None,
                                            pressed: true,
                                            repeat: false,
                                            modifiers: no,
                                        }],
                                        no,
                                        vec![],
                                    );
                                }
                            }
                            frame(&mut app, vec![but(b, l, false)], no, vec![]);
                        }
                        8..=12 => {
                            let p = if what < 11 { b } else { a };
                            let k = if what == 10 { PointerButton::Secondary } else { l };
                            for e in [Event::PointerMoved(p), but(p, k, true), but(p, k, false)] {
                                frame(&mut app, vec![e], no, vec![]);
                            }
                        }
                        13 => {
                            frame(
                                &mut app,
                                vec![[Event::Copy, Event::Cut, Event::Paste("x".into())][rnd(3) as usize].clone()],
                                no,
                                vec![],
                            );
                        }
                        14 => {
                            frame(&mut app, vec![Event::Zoom(0.7 + rnd(8) as f32 * 0.1)], no, vec![]);
                        }
                        _ => {
                            let (key, m) = [
                                (Key::S, no),
                                (Key::Delete, no),
                                (Key::Q, no),
                                (Key::W, no),
                                (Key::N, no),
                                (Key::M, no),
                                (Key::Space, no),
                                (Key::ArrowLeft, no),
                                (Key::ArrowUp, no),
                                (Key::ArrowDown, no),
                                (Key::Escape, no),
                                (Key::F, no),
                                (Key::Z, ctrl),
                                (Key::Z, ctrl),
                                (Key::Y, ctrl),
                                (Key::D, ctrl),
                                (Key::D, ctrl),
                                (Key::A, ctrl),
                                (Key::B, ctrl),
                            ][rnd(19) as usize];
                            frame(
                                &mut app,
                                vec![Event::Key {
                                    key,
                                    physical_key: None,
                                    pressed: true,
                                    repeat: false,
                                    modifiers: m,
                                }],
                                m,
                                vec![],
                            );
                            frame(
                                &mut app,
                                vec![Event::Key {
                                    key,
                                    physical_key: None,
                                    pressed: false,
                                    repeat: false,
                                    modifiers: m,
                                }],
                                m,
                                vec![],
                            );
                        }
                    }
                    if n % 40 == 0 {
                        frame(
                            &mut app,
                            vec![Event::Key {
                                key: Key::Escape,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: no,
                            }],
                            no,
                            vec![],
                        );
                    }
                    if app.p.tracks.iter().map(|t| t.clips.len()).sum::<usize>() > 60 {
                        while app.p.tracks.iter().map(|t| t.clips.len()).sum::<usize>() > 20 {
                            let t = app.p.tracks.iter().position(|t| !t.clips.is_empty()).unwrap();
                            app.p.tracks[t].clips.pop();
                        }
                    }
                    let mut ids = std::collections::HashSet::new();
                    for t in &app.p.tracks {
                        let mut end = -1e-3;
                        for c in &t.clips {
                            let ok = ids.insert(c.id)
                                && c.start.is_finite()
                                && c.dur.is_finite()
                                && c.dur > 1e-4
                                && c.start >= end - 2e-3;
                            if !ok {
                                bad += 1;
                                if bad < 6 {
                                    println!(
                                        "unsound after {n} ({what}): clip {} {:.4}+{:.4}, before it ends {end:.4}",
                                        c.id, c.start, c.dur
                                    );
                                }
                            }
                            end = c.end();
                        }
                    }
                }
                println!(
                    "monkey {}: {n} actions, {bad} unsound, {} tracks, {:.1} s",
                    nums[0],
                    app.p.tracks.len(),
                    app.p.dur()
                );
            }
            "say" => {
                println!("{v} t={:.3} dur={:.3} sel={:?}", app.time(), app.p.dur(), app.sel);
                for t in &app.p.tracks {
                    println!(
                        "  {:?}: {}",
                        t.kind,
                        t.clips
                            .iter()
                            .map(|c| format!(
                                "[{} {:.3}-{:.3} off {:.3} x{:.2} fx{}{}]",
                                c.name.chars().take(14).collect::<String>(),
                                c.start,
                                c.end(),
                                c.offset(),
                                c.speed.mean(),
                                c.fx.len(),
                                c.trans.as_ref().map(|t| format!(" ~{} {:.3}", t.id, t.dur)).unwrap_or_default()
                            ))
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
            }
            "save" => {
                std::fs::write(v, serde_json::to_vec_pretty(&app.p)?)?;
            }
            "png" => {
                let row = (w * 4).next_multiple_of(256);
                let b = dev.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: (row * h) as u64,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                let mut e = dev.create_command_encoder(&Default::default());
                e.copy_texture_to_buffer(
                    tex.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &b,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(row),
                            rows_per_image: Some(h),
                        },
                    },
                    tex.size(),
                );
                q.submit([e.finish()]);
                b.map_async(wgpu::MapMode::Read, .., |_| {});
                let _ = dev.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
                let m = b.get_mapped_range(..).map_err(|e| anyhow::anyhow!("{e:?}"))?;
                let mut d = Vec::new();
                for r in m.chunks(row as usize) {
                    d.extend_from_slice(&r[..(w * 4) as usize]);
                }
                for p in d.chunks_mut(4) {
                    p[3] = 255;
                }
                crate::cli::png(v, w, h, &d)?;
            }
            _ => anyhow::bail!("unknown step {s}"),
        }
    }
    Ok(())
}
fn any2(rnd: &mut impl FnMut(u32) -> u32, w: f32, h: f32) -> Pos2 {
    pos2(rnd(w as u32) as f32, h * 0.5 + rnd((h * 0.5) as u32) as f32)
}
