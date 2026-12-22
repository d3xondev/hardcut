//! Turns a project and a moment into a picture.
use crate::{
    gpu::*,
    media::*,
    model::*,
    motion::*,
    presets::{self, FxKind},
    text::*,
};
use std::{collections::HashMap, sync::Arc};
use wgpu::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Play,
    Still,
    Export,
}
struct Kept {
    tex: T,
    used: u64,
}

pub struct Engine {
    pub g: Gpu,
    pub pool: Arc<Pool>,
    pub ty: Type,
    dec: Decoder,
    atlas: Texture,
    atlas_v: TextureView,
    seen: HashMap<(Id, i64, bool), Kept>,
    clock: u64,
    pub mode: Mode,
    laid: HashMap<Id, (TextDoc, u32, Laid)>,
    deep: Option<(u32, u32, TextureView)>,
}
struct Ctx<'a> {
    p: &'a Project,
    w: u32,
    h: u32,
    shutter: f64,
    enc: CommandEncoder,
}

/// How the movement effects of a list place the picture at an instant.
fn pose_of(fx: &[Fx], kill: Option<f64>, t: f64, dur: f64) -> Pose {
    let mut o = Pose::default();
    for f in fx.iter().filter(|f| f.on && presets::fx_def(&f.id).is_some_and(|d| d.kind == FxKind::Motion)) {
        let Some((lt, ld)) = f.clock(kill, t, dur) else { continue };
        let v: Vec<f32> = f.p.iter().map(|p| p.at(t)).collect();
        o = o.then(motion(&f.id, &v, lt as f32, ld as f32));
    }
    o
}
/// Extra shutter and colour split asked for by the movement effects.
fn smear_of(fx: &[Fx], kill: Option<f64>, t: f64) -> (f32, f32, bool) {
    let mut o = (1.0f32, 0.0f32, false);
    for f in fx.iter().filter(|f| f.on && presets::fx_def(&f.id).is_some_and(|d| d.kind == FxKind::Motion)) {
        if f.clock(kill, t, 1.0).is_none() {
            continue;
        }
        let n = f.p.len();
        let b = f.p[n - 2].at(t);
        o.0 = if o.2 { o.0.max(b) } else { b };
        o.1 = o.1.max(f.p[n - 1].at(t));
        o.2 = true;
    }
    o
}
fn anim_of(c: &Clip, t: f64) -> Pose {
    let mut o = Pose::default();
    if let Some(a) = &c.enter
        && t < a.dur
    {
        o = o.then(clip_anim(&a.id, (t / a.dur) as f32));
    }
    if let Some(a) = &c.exit
        && c.dur - t < a.dur
    {
        o = o.then(clip_anim(&a.id, ((c.dur - t) / a.dur) as f32));
    }
    o
}
pub fn base_pose(tf: &Transform, t: f64) -> Pose {
    Pose {
        x: tf.x.at(t),
        y: tf.y.at(t),
        scale: tf.scale.at(t).max(0.0001),
        rot: tf.rot.at(t).to_radians(),
        rx: tf.rx.at(t).to_radians(),
        ry: tf.ry.at(t).to_radians(),
        opacity: tf.opacity.at(t),
        ..Default::default()
    }
}
/// Size of a clip on the picture, in picture heights.
pub fn placed(w: f32, h: f32, aspect: f32, fill: bool) -> (f32, f32) {
    let a = w / h;
    if (a > aspect) != fill { (aspect, aspect / a) } else { (a, 1.0) }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Comp {
    canvas: [f32; 2],
    n: f32,
    edge: f32,
    src: [f32; 2],
    blend: f32,
    split: f32,
    lod: f32,
    opacity: f32,
    pad: [f32; 2],
    m: [[f32; 4]; 576],
}

impl Engine {
    pub fn new(dev: Device, q: Queue, pool: Arc<Pool>, mode: Mode) -> Self {
        let g = Gpu::new(dev, q);
        let atlas = g.dev.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: ATLAS, height: ATLAS, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R16Float,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let atlas_v = atlas.create_view(&Default::default());
        Engine {
            g,
            pool,
            ty: Type::new(),
            dec: Decoder::default(),
            atlas,
            atlas_v,
            seen: HashMap::new(),
            clock: 0,
            mode,
            laid: HashMap::new(),
            deep: None,
        }
    }
    fn set(&self, c: &Ctx, t: f64, dur: f64) -> Set {
        Set {
            res: [c.w as f32, c.h as f32],
            t: t as f32,
            dur: dur as f32,
            frame: (t * c.p.fps).round() as f32,
            aspect: c.w as f32 / c.h as f32,
            n: 1.0,
            ..Default::default()
        }
    }

    /* ---- Frames ---- */
    fn upload(&mut self, c: &mut Ctx, m: &Media, list: &[(Arc<Frame>, f32)]) -> T {
        let f0 = &list[0].0;
        let out = self.g.tex(f0.w, f0.h, 8);
        for (n, (f, share)) in list.iter().enumerate() {
            let tex = |w: u32, h: u32, fmt: TextureFormat, bpp: u32, data: &[u8]| {
                let s = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
                let t = self.g.dev.create_texture(&TextureDescriptor {
                    label: None,
                    size: s,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: fmt,
                    usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                self.g.q.write_texture(
                    TexelCopyTextureInfo {
                        texture: &t,
                        mip_level: 0,
                        origin: Origin3d::ZERO,
                        aspect: TextureAspect::All,
                    },
                    data,
                    TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * bpp), rows_per_image: Some(h) },
                    s,
                );
                t.create_view(&Default::default())
            };
            let (w, h) = (f.w, f.h);
            let mut k = [m.bt601 as u32 as f32, m.full_range as u32 as f32, 1.0, 0.0];
            let v = match &f.px {
                Pixels::Rgba(d) => {
                    k[3] = 1.0;
                    let a = tex(w, h, TextureFormat::Rgba8Unorm, 4, d);
                    [a.clone(), a.clone(), a]
                }
                Pixels::Yuv { data, wide } => {
                    let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
                    let b = if *wide { 2 } else { 1 };
                    let (y, c) = ((w * h * b) as usize, (cw * ch * b) as usize);
                    if *wide && self.g.norm16 {
                        k[2] = 65535.0 / 1023.0 * (1023.0 / 1020.0);
                        let r = TextureFormat::R16Unorm;
                        [
                            tex(w, h, r, 2, &data[..y]),
                            tex(cw, ch, r, 2, &data[y..y + c]),
                            tex(cw, ch, r, 2, &data[y + c..]),
                        ]
                    } else {
                        let eight: Vec<u8>;
                        let (d, y, c) = if *wide {
                            eight =
                                data.chunks_exact(2).map(|b| (u16::from_le_bytes([b[0], b[1]]) >> 2) as u8).collect();
                            (&eight[..], y / 2, c / 2)
                        } else {
                            (&data[..], y, c)
                        };
                        let r = TextureFormat::R8Unorm;
                        [tex(w, h, r, 1, &d[..y]), tex(cw, ch, r, 1, &d[y..y + c]), tex(cw, ch, r, 1, &d[y + c..])]
                    }
                }
            };
            let ub = self.g.uniform(bytemuck::cast_slice(&[k, [*share, 0.0, 0.0, 0.0]]));
            let bg = self.g.dev.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.g.yuv,
                entries: &[
                    BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                    BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.g.linear) },
                    BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&v[0]) },
                    BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&v[1]) },
                    BindGroupEntry { binding: 4, resource: BindingResource::TextureView(&v[2]) },
                ],
            });
            let pipe = self.g.pipe("yuv", "fs", HDR, true);
            let mut p = self.g.pass(&mut c.enc, &out.levels[0], n == 0);
            p.set_pipeline(&pipe);
            p.set_bind_group(0, &bg, &[]);
            p.draw(0..3, 0..1);
        }
        self.g.mips(&mut c.enc, &out);
        out
    }
    fn source(&mut self, c: &mut Ctx, clip: &Clip, m: &Media, t: f64) -> Option<T> {
        if m.kind == MediaKind::Image {
            let k = (m.id, -1, true);
            if let Some(s) = self.seen.get_mut(&k) {
                s.used = self.clock;
                return Some(s.tex.clone());
            }
            let f = self.pool.image(m, self.mode == Mode::Export)?;
            let tex = self.upload(c, m, &[(f, 1.0)]);
            self.seen.insert(k, Kept { tex: tex.clone(), used: self.clock });
            return Some(tex);
        }
        // which source frames were in front of the lens while the shutter was open
        let last = (m.dur * m.fps).ceil() as i64 - 1;
        let at = |t: f64| clip.source_time(t).clamp(0.0, m.dur) * m.fps + 0.02;
        let i0 = (at(t).floor() as i64).clamp(0, last.max(0));
        let mut want = vec![(i0, 1.0f32)];
        let open = c.shutter / 360.0 / c.p.fps;
        let (a, b) = {
            let (x, y) = (at(t), at(t + open));
            (x.min(y), x.max(y))
        };
        if clip.frame_blend && b - a > 1.25 {
            let n = (b.floor() - a.floor()) as i64 + 1;
            let max = match self.mode {
                Mode::Play => 3,
                Mode::Still => 8,
                Mode::Export => 24,
            };
            let step = (n as f64 / max as f64).max(1.0);
            let cnt = (n as f64 / step).floor() as i64;
            want = (0..cnt)
                .map(|k| ((a.floor() as i64 + (k as f64 * step) as i64).clamp(0, last.max(0)), 1.0 / cnt as f32))
                .collect();
            want.dedup_by(|x, y| {
                if x.0 == y.0 {
                    y.1 += x.1;
                    true
                } else {
                    false
                }
            });
        }
        if want.len() == 1 && self.mode != Mode::Export {
            let i = want[0].0;
            if self.mode == Mode::Still {
                let k = (m.id, i, true);
                if let Some(s) = self.seen.get_mut(&k) {
                    s.used = self.clock;
                    return Some(s.tex.clone());
                }
                if let Some(f) = self.pool.still(m, i) {
                    let tex = self.upload(c, m, &[(f, 1.0)]);
                    self.seen.insert(k, Kept { tex: tex.clone(), used: self.clock });
                    return Some(tex);
                }
            }
            let k = (m.id, i, false);
            if let Some(s) = self.seen.get_mut(&k) {
                s.used = self.clock;
                return Some(s.tex.clone());
            }
        }
        let frames: Vec<(Arc<Frame>, f32)> = if self.mode == Mode::Export {
            want.iter().filter_map(|w| Some((self.dec.frame(m, clip.id, w.0)?, w.1))).collect()
        } else {
            let p = self.pool.proxy(m)?;
            if want.len() == 1 {
                vec![(Arc::new(p.read(want[0].0)?), 1.0)]
            } else {
                std::thread::scope(|s| {
                    let h: Vec<_> = want
                        .iter()
                        .map(|w| {
                            let p = &p;
                            s.spawn(move || Some((Arc::new(p.read(w.0)?), w.1)))
                        })
                        .collect();
                    h.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
                })
            }
        };
        if frames.is_empty() {
            return None;
        }
        let tex = self.upload(c, m, &frames);
        if want.len() == 1 && self.mode != Mode::Export {
            self.seen.insert((m.id, want[0].0, false), Kept { tex: tex.clone(), used: self.clock });
        }
        Some(tex)
    }

    /* ---- Effects ---- */
    fn passes(&mut self, c: &mut Ctx, mut tex: T, fx: &[Fx], kill: Option<f64>, t: f64, dur: f64) -> T {
        for f in fx.iter().filter(|f| f.on) {
            let Some(d) = presets::fx_def(&f.id) else { continue };
            if d.kind != FxKind::Pass {
                continue;
            }
            let Some((lt, ld)) = f.clock(kill, t, dur) else { continue };
            let mut s = self.set(c, lt, ld);
            for (i, p) in f.p.iter().enumerate().take(12) {
                s.p[i] = p.at(t);
            }
            for (i, k) in f.c.iter().enumerate().take(3) {
                let k = lin(*k);
                s.c[i] = [k[0], k[1], k[2], 1.0];
            }
            let g = &self.g;
            let (w, h) = (c.w, c.h);
            let out = match f.id.as_str() {
                "glow" => {
                    // eight octaves of blur added together: a tight core and a long, soft tail
                    let mut lv: Vec<T> = vec![];
                    let sz = |i: u32| ((w >> i).max(2), (h >> i).max(2));
                    let n = 8.min(31 - h.leading_zeros()).max(3) as usize;
                    for i in 0..n {
                        let (a, b) = sz(i as u32 + 1);
                        let o = g.tex(a, b, 1);
                        let s2 = Set { res: [a as f32, b as f32], ..s };
                        if i == 0 {
                            let hot = g.tex(w, h, 1);
                            g.fx(&mut c.enc, "glow_pre", &s, &tex.levels[0], None, &hot.levels[0]);
                            g.fx(&mut c.enc, "down", &s2, &hot.levels[0], None, &o.levels[0]);
                            g.recycle(hot);
                        } else {
                            g.fx(&mut c.enc, "down", &s2, &lv[i - 1].levels[0], None, &o.levels[0]);
                        }
                        lv.push(o);
                    }
                    let spread = 0.35 + 0.75 * s.p[2];
                    let mut sum = 1.0;
                    let mut acc = lv.pop().unwrap();
                    for l in lv.into_iter().rev() {
                        let o = g.tex(l.w, l.h, 1);
                        let mut s2 = Set { res: [l.w as f32, l.h as f32], ..s };
                        s2.p[0] = spread;
                        g.fx(&mut c.enc, "up", &s2, &acc.levels[0], Some(&l.levels[0]), &o.levels[0]);
                        sum = sum * spread + 1.0;
                        g.recycle(acc);
                        g.recycle(l);
                        acc = o;
                    }
                    let mut s2 = s;
                    s2.p[1] = s.p[1] / sum * 2.6;
                    let o = g.tex(w, h, 1);
                    g.fx(&mut c.enc, "glow_mix", &s2, &tex.levels[0], Some(&acc.levels[0]), &o.levels[0]);
                    g.recycle(acc);
                    o
                }
                "gauss" => {
                    let m = g.with_mips(&mut c.enc, &tex);
                    let a = g.tex(w, h, 8);
                    s.p[12] = 1.0;
                    g.fx(&mut c.enc, "gauss", &s, &m.v, None, &a.levels[0]);
                    g.mips(&mut c.enc, &a);
                    s.p[12] = 0.0;
                    s.p[13] = 1.0;
                    let o = g.tex(w, h, 1);
                    g.fx(&mut c.enc, "gauss", &s, &a.v, None, &o.levels[0]);
                    g.recycle(a);
                    g.recycle(m);
                    o
                }
                id => {
                    let deep =
                        matches!(id, "lensblur" | "tilt" | "rays" | "streaks" | "pixel" | "smear" | "vhs" | "halftone");
                    let o = g.tex(w, h, 1);
                    if deep {
                        let m = g.with_mips(&mut c.enc, &tex);
                        g.fx(&mut c.enc, d.id, &s, &m.v, None, &o.levels[0]);
                        g.recycle(m);
                    } else {
                        g.fx(&mut c.enc, d.id, &s, &tex.levels[0], None, &o.levels[0]);
                    }
                    o
                }
            };
            let old = std::mem::replace(&mut tex, out);
            self.g.recycle(old);
        }
        tex
    }

    /* ---- Placing a layer ---- */
    /// `pose` gives the layer's position at an offset in seconds from the frame. `size` is its size in picture heights.
    #[allow(clippy::too_many_arguments)]
    fn place(
        &mut self,
        c: &mut Ctx,
        src: &Tex,
        dst: T,
        size: (f32, f32),
        shutter: f64,
        split: f32,
        edge: bool,
        blend: Blend,
        pose: &dyn Fn(f64) -> Pose,
    ) -> T {
        let asp = c.w as f32 / c.h as f32;
        let to_uv: M3 = [1.0 / size.0, 0.0, 0.5, 0.0, 1.0 / size.1, 0.5, 0.0, 0.0, 1.0];
        let open = shutter / 360.0 / c.p.fps;
        let lag = split as f64 * 0.022;
        let fwd = |o: f64| project(&pose(o));
        // sample as densely as the movement needs: about one sample per 1.6 pixels travelled
        let corner = |m: &M3| {
            [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.0, 0.0)].map(|(x, y)| {
                let (u, v) = apply(m, x * size.0, y * size.1);
                (u.clamp(-asp * 1.5, asp * 1.5), v.clamp(-1.5, 1.5))
            })
        };
        let mut far = 0.0f32;
        let mut prev = corner(&fwd(0.0));
        for i in 1..=4 {
            let q = corner(&fwd(open * i as f64 / 4.0));
            far += q.iter().zip(&prev).map(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1)).fold(0.0, f32::max);
            prev = q;
        }
        let max = match self.mode {
            Mode::Play => 14,
            Mode::Still => 40,
            Mode::Export => 64,
        };
        let n = ((far * c.h as f32 / 1.6).ceil() as usize).clamp(1, max);
        let mut u = Comp {
            canvas: [c.w as f32, c.h as f32],
            n: n as f32,
            edge: edge as u32 as f32,
            src: [src.w as f32, src.h as f32],
            blend: Blend::ALL.iter().position(|b| *b == blend).unwrap_or(0) as f32,
            split: (split > 0.001) as u32 as f32,
            lod: 0.0,
            opacity: 1.0,
            pad: [0.0; 2],
            m: [[0.0; 4]; 576],
        };
        let p0 = pose(0.0);
        let scale = p0.scale * p0.sx.min(p0.sy);
        let per_px = src.h as f32 / (size.1 * scale.max(1e-4) * c.h as f32);
        u.lod =
            if src.levels.len() > 1 { (per_px.log2() - 0.15).clamp(0.0, src.levels.len() as f32 - 1.0) } else { 0.0 };
        for i in 0..n {
            let o = if n == 1 { 0.0 } else { open * (i as f64 + 0.5) / n as f64 };
            for ch in 0..3 {
                let q = pose(o + lag * (ch as f64 - 1.0) * if split > 0.001 { 1.0 } else { 0.0 });
                let m = mul(&to_uv, &inverse(&project(&q)));
                for r in 0..3 {
                    u.m[i * 9 + ch * 3 + r] = [m[r * 3], m[r * 3 + 1], m[r * 3 + 2], q.opacity.clamp(0.0, 1.0)];
                }
            }
        }
        let out = self.g.tex(c.w, c.h, 1);
        let pipe = self.g.pipe("comp", "fs", HDR, false);
        self.g.draw(&mut c.enc, &pipe, bytemuck::bytes_of(&u), &src.v, Some(&dst.levels[0]), &out.levels[0], true);
        self.g.recycle(dst);
        out
    }
    fn empty(&self, c: &mut Ctx, black: bool) -> T {
        let t = self.g.tex(c.w, c.h, 1);
        c.enc.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &t.levels[0],
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(if black { Color::BLACK } else { Color::TRANSPARENT }),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        t
    }

    /* ---- Text ---- */
    fn letters(&mut self, c: &mut Ctx, clip: &Clip, doc: &TextDoc, t: f64, under: Option<&Tex>) -> T {
        let asp = c.w as f32 / c.h as f32;
        let key = asp.to_bits();
        if self.laid.get(&clip.id).is_none_or(|l| l.0 != *doc || l.1 != key) {
            let l = self.ty.lay(doc, asp);
            if self.laid.len() > 200 {
                self.laid.clear();
            }
            self.laid.insert(clip.id, (doc.clone(), key, l));
        }
        let laid = &self.laid[&clip.id].2;
        let open = c.shutter / 360.0 / c.p.fps;
        let pose = |o: f64| {
            base_pose(&clip.tf, t + o).then(anim_of(clip, t + o)).then(text_body(doc, (t + o) as f32, clip.dur as f32))
        };
        let has_solid = doc.blocks.iter().any(|b| b.style.solid.is_some());
        let moving = t < (doc.enter_dur + doc.stagger * 40.0) as f64 + 1.0
            || clip.dur - t < doc.exit_dur as f64 + 0.1
            || clip.enter.is_some()
            || clip.exit.is_some()
            || doc.idle != "none"
            || !clip.key_times().is_empty();
        let n = if has_solid {
            match self.mode {
                Mode::Play => 8,
                Mode::Still => 24,
                Mode::Export => 40,
            }
        } else if !moving {
            1
        } else {
            match self.mode {
                Mode::Play => 6,
                Mode::Still => 16,
                Mode::Export => 32,
            }
        };
        let mut sets: Vec<Vec<Inst>> = vec![];
        let mut solids: Vec<Vec<Inst3>> = vec![];
        let mut overs: Vec<Vec<Inst>> = vec![];
        for i in 0..n {
            let o = if n == 1 { 0.0 } else { open * (i as f64 + 0.5) / n as f64 };
            let mut v = vec![];
            self.ty.draw(
                doc,
                laid,
                (t + o) as f32,
                clip.dur as f32,
                &pose(o),
                &mut v,
                {
                    solids.push(vec![]);
                    solids.last_mut().unwrap()
                },
                {
                    overs.push(vec![]);
                    overs.last_mut().unwrap()
                },
            );
            sets.push(v);
        }
        if n > 1
            && !has_solid
            && sets[1..].iter().all(|s| bytemuck::cast_slice::<_, u8>(s) == bytemuck::cast_slice::<_, u8>(&sets[0]))
        {
            sets.truncate(1);
        } // standing still
        for up in self.ty.uploads.drain(..) {
            self.g.q.write_texture(
                TexelCopyTextureInfo {
                    texture: &self.atlas,
                    mip_level: 0,
                    origin: Origin3d { x: up.x, y: up.y, z: 0 },
                    aspect: TextureAspect::All,
                },
                bytemuck::cast_slice(&up.data),
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(up.w * 2), rows_per_image: Some(up.h) },
                Extent3d { width: up.w, height: up.h, depth_or_array_layers: 1 },
            );
        }
        let inlays: Vec<T> =
            looks_of(doc).into_iter().map(|b| self.inlay(c, &doc.blocks[b].style, under, t, clip.dur)).collect();
        let ub = self.g.uniform(bytemuck::cast_slice(&[asp, 1.0f32, c.w as f32, c.h as f32]));
        let bgs: Vec<BindGroup> = (0..=inlays.len())
            .map(|i| {
                self.g.dev.create_bind_group(&BindGroupDescriptor {
                    label: None,
                    layout: &self.g.glyphs,
                    entries: &[
                        BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                        BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.g.linear) },
                        BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&self.atlas_v) },
                        BindGroupEntry {
                            binding: 3,
                            resource: BindingResource::TextureView(if i == 0 {
                                &self.g.black
                            } else {
                                &inlays[i - 1].levels[0]
                            }),
                        },
                    ],
                })
            })
            .collect();
        let pipe = self.g.pipe("text", "fs", HDR, false);
        let acc = self.empty(c, false);
        let one = self.g.tex(c.w, c.h, 1);
        let n = sets.len();
        if has_solid && self.deep.as_ref().is_none_or(|d| (d.0, d.1) != (c.w, c.h)) {
            let t = self.g.dev.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d { width: c.w, height: c.h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Depth32Float,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.deep = Some((c.w, c.h, t.create_view(&Default::default())));
        }
        for (si, s) in sets.iter().enumerate() {
            let to = if n == 1 { &acc } else { &one };
            let up = |s: &[Inst]| {
                (!s.is_empty()).then(|| {
                    let b = self.g.dev.create_buffer(&BufferDescriptor {
                        label: None,
                        size: (s.len() * 144) as u64,
                        usage: BufferUsages::VERTEX,
                        mapped_at_creation: true,
                    });
                    if let Ok(mut m) = b.get_mapped_range_mut(..) {
                        m.copy_from_slice(bytemuck::cast_slice(s));
                    }
                    b.unmap();
                    b
                })
            };
            let buf = up(s);
            {
                let mut p = self.g.pass(&mut c.enc, &to.levels[0], true);
                if let Some(b) = &buf {
                    p.set_pipeline(&pipe);
                    p.set_vertex_buffer(0, b.slice(..));
                    let mut a = 0;
                    while a < s.len() {
                        let k = s[a].e[1];
                        let z = a + s[a..].iter().take_while(|x| x.e[1] == k).count();
                        p.set_bind_group(0, &bgs[(k as usize).min(inlays.len())], &[]);
                        p.draw(0..4, a as u32..z as u32);
                        a = z;
                    }
                }
            }
            if let Some(z) = solids.get(si).filter(|z| !z.is_empty())
                && let Some(deep) = &self.deep
            {
                // depth-tested, each pass a slightly different instant and sub-pixel: motion blur and smooth edges in one
                let k = si as f32 + 0.5;
                let ub = self.g.uniform(bytemuck::cast_slice(&[
                    c.w as f32,
                    c.h as f32,
                    (k * 0.754_877_7).fract() * 1.3 - 0.65,
                    (k * 0.569_840_3).fract() * 1.3 - 0.65,
                ]));
                let bg = self.g.dev.create_bind_group(&BindGroupDescriptor {
                    label: None,
                    layout: &self.g.glyphs,
                    entries: &[
                        BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                        BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.g.linear) },
                        BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&self.atlas_v) },
                        BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&self.g.black) },
                    ],
                });
                let b = self.g.dev.create_buffer(&BufferDescriptor {
                    label: None,
                    size: (z.len() * 192) as u64,
                    usage: BufferUsages::VERTEX,
                    mapped_at_creation: true,
                });
                if let Ok(mut m) = b.get_mapped_range_mut(..) {
                    m.copy_from_slice(bytemuck::cast_slice(z));
                }
                b.unmap();
                let pipe = self.g.pipe("solid", "fs", HDR, false);
                let mut p = c.enc.begin_render_pass(&RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(RenderPassColorAttachment {
                        view: &to.levels[0],
                        depth_slice: None,
                        resolve_target: None,
                        ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                        view: &deep.2,
                        depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Discard }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                p.set_pipeline(&pipe);
                p.set_bind_group(0, &bg, &[]);
                p.set_vertex_buffer(0, b.slice(..));
                p.draw(0..4, 0..z.len() as u32);
            }
            if let Some(v) = overs.get(si)
                && let Some(b) = up(v)
            {
                let mut p = self.g.pass(&mut c.enc, &to.levels[0], false);
                p.set_pipeline(&pipe);
                p.set_bind_group(0, &bgs[0], &[]);
                p.set_vertex_buffer(0, b.slice(..));
                p.draw(0..4, 0..v.len() as u32);
            }
            if n > 1 {
                let mut set = Set { res: [c.w as f32, c.h as f32], ..Default::default() };
                set.p[0] = 1.0 / n as f32;
                self.g.draw(
                    &mut c.enc,
                    &self.g.pipe("fx", "share", HDR, true),
                    bytemuck::bytes_of(&set),
                    &one.levels[0],
                    None,
                    &acc.levels[0],
                    false,
                );
            }
        }
        self.g.recycle(one);
        drop(bgs);
        for x in inlays {
            self.g.recycle(x);
        }
        acc
    }
    /// The picture that shows through letters: the clip behind them, treated, or a moving texture.
    fn inlay(&mut self, c: &mut Ctx, st: &TextStyle, under: Option<&Tex>, t: f64, dur: f64) -> T {
        let Some(k) = presets::INLAYS.iter().position(|x| x.0 == st.inlay) else { return self.empty(c, true) };
        let mut s = self.set(c, t, dur);
        let (a, b) = (lin(st.fill), lin(st.fill2));
        s.p[0] = k as f32;
        s.c[0] = [a[0], a[1], a[2], 1.0];
        s.c[1] = [b[0], b[1], b[2], 1.0];
        let blank = if under.is_none() { Some(self.empty(c, true)) } else { None };
        let src = match (under, &blank) {
            (Some(u), _) => u,
            (_, Some(b)) => b,
            _ => unreachable!(),
        };
        let m = self.g.with_mips(&mut c.enc, src);
        if let Some(b) = blank {
            self.g.recycle(b);
        }
        let o = self.g.tex(c.w, c.h, 1);
        self.g.fx(&mut c.enc, "inlay", &s, &m.v, None, &o.levels[0]);
        self.g.recycle(m);
        let shine = presets::INLAYS[k].5;
        if shine > 0.0 {
            self.passes(c, o, &[presets::make_fx("glow", &[0.62, shine, 0.35, 0.0], &[])], None, 0.0, 1.0)
        } else {
            o
        }
    }
    pub fn text_size(&mut self, doc: &TextDoc, aspect: f32) -> (f32, f32) {
        let l = self.ty.lay(doc, aspect);
        (l.half_w, l.half_h)
    }

    /* ---- Clips ---- */
    /// One clip on a full-size canvas, or straight onto `dst` if that is given.
    fn clip(&mut self, c: &mut Ctx, clip: &Clip, t: f64, dst: Option<T>) -> Option<T> {
        let (b, split, moves) = smear_of(&clip.fx, clip.kill, t);
        let shutter = c.shutter * if moves { b as f64 } else { 1.0 };
        let asp = c.w as f32 / c.h as f32;
        let has_pass = clip.fx.iter().any(|f| f.on && presets::fx_def(&f.id).is_some_and(|d| d.kind == FxKind::Pass))
            || clip.shadow > 0.0;
        let fxp = |o: f64| pose_of(&clip.fx, clip.kill, t + o, clip.dur);
        let base = match dst {
            Some(d) => d,
            None => self.empty(c, false),
        };
        match &clip.kind {
            ClipKind::Text(doc) => {
                let l = self.letters(c, clip, doc, t, Some(&*base));
                let l = self.passes(c, l, &clip.fx, clip.kill, t, clip.dur);
                let o = self.place(c, &l, base, (asp, 1.0), shutter, split, false, clip.blend, &fxp);
                self.g.recycle(l);
                Some(o)
            }
            ClipKind::Media { media, .. } => {
                let m = c.p.media(*media)?.clone();
                let Some(mut src) = self.source(c, clip, &m, t) else { return Some(base) };
                let mut base = base;
                if clip.round > 0.0 {
                    let mut s = self.set(c, t, clip.dur);
                    s.res = [src.w as f32, src.h as f32];
                    s.p[0] = clip.round;
                    s.p[1] = m.w as f32 / m.h.max(1) as f32;
                    let o = self.g.tex(src.w, src.h, 1);
                    self.g.fx(&mut c.enc, "card", &s, &src.v, None, &o.levels[0]);
                    let x = self.g.with_mips(&mut c.enc, &o);
                    self.g.recycle(o);
                    let old = std::mem::replace(&mut src, x);
                    self.g.recycle(old);
                }
                if clip.backdrop && !clip.fill {
                    let (e, wide) = (self.empty(c, true), placed(m.w as f32, m.h as f32, asp, true));
                    let b =
                        self.place(c, &src, e, (wide.0 * 1.06, wide.1 * 1.06), 0.0, 0.0, false, Blend::Normal, &|_| {
                            Pose::default()
                        });
                    let b = self.passes(
                        c,
                        b,
                        &[presets::make_fx("gauss", &[0.045], &[]), presets::make_fx("grade", &[-0.9], &[])],
                        None,
                        0.0,
                        1.0,
                    );
                    let old = std::mem::replace(&mut base, b);
                    self.g.recycle(old);
                }
                let size = placed(m.w as f32, m.h as f32, asp, clip.fill);
                let still = |o: f64| base_pose(&clip.tf, t + o).then(anim_of(clip, t + o));
                let p = still(0.0);
                let covers = size.0 * p.scale >= asp - 0.01
                    && size.1 * p.scale >= 0.99
                    && p.rx == 0.0
                    && p.ry == 0.0
                    && clip.enter.is_none()
                    && clip.exit.is_none();
                if has_pass {
                    let e = self.empty(c, false);
                    let l = self.place(c, &src, e, size, c.shutter, 0.0, false, Blend::Normal, &still);
                    let mut l = self.passes(c, l, &clip.fx, clip.kill, t, clip.dur);
                    if clip.shadow > 0.0 {
                        let mut s = self.set(c, t, clip.dur);
                        s.p[0] = clip.shadow;
                        let m = self.g.with_mips(&mut c.enc, &l);
                        let x = self.g.tex(c.w, c.h, 1);
                        self.g.fx(&mut c.enc, "drop", &s, &m.v, None, &x.levels[0]);
                        self.g.recycle(m);
                        let old = std::mem::replace(&mut l, x);
                        self.g.recycle(old);
                    }
                    let o = self.place(c, &l, base, (asp, 1.0), shutter, split, covers, clip.blend, &fxp);
                    self.g.recycle(l);
                    self.g.recycle(src);
                    return Some(o);
                }
                let o = self.place(c, &src, base, size, shutter, split, covers, clip.blend, &|o| still(o).then(fxp(o)));
                self.g.recycle(src);
                Some(o)
            }
            ClipKind::Effect => Some(base),
        }
    }

    fn mark(&mut self, c: &mut Ctx, dst: T, t: f64) -> T {
        let k = c.p.mark.clone();
        let asp = c.w as f32 / c.h as f32;
        let mut s = self.set(c, t, 1.0);
        let (tex, half) =
            if let Some(m) = k.media.and_then(|m| c.p.media(m)).filter(|m| m.kind == MediaKind::Image).cloned() {
                let blank = Clip::new(u64::MAX - 8, "", 0.0, 1.0, ClipKind::Effect);
                let Some(x) = self.source(c, &blank, &m, 0.0) else { return dst };
                let h = k.size * 1.3;
                s.p[3] = 1.0;
                s.p[9] = (x.h as f32 / (h * 2.0 * c.h as f32)).log2().max(0.0);
                let w = h * m.w as f32 / m.h.max(1) as f32;
                (x, (w, h))
            } else {
                if k.text.trim().is_empty() {
                    return dst;
                }
                let st = TextStyle {
                    font: k.font.clone(),
                    size: k.size,
                    fill: k.colour,
                    fill2: k.colour,
                    shadow: 0.03,
                    shadow_blur: 0.16,
                    ..Default::default()
                };
                let d = TextDoc {
                    blocks: vec![TextBlock { text: k.text.clone(), style: st, delay: 0.0 }],
                    per: Per::Line,
                    enter: "none".into(),
                    enter_dur: 0.1,
                    stagger: 0.0,
                    idle: "none".into(),
                    exit: "none".into(),
                    exit_dur: 0.1,
                    order: First::Forward,
                    times: vec![],
                };
                let clip = Clip::new(u64::MAX - 9, "", 0.0, 1e9, ClipKind::Text(d.clone()));
                let x = self.letters(c, &clip, &d, 5.0, None);
                let z = self.text_size(&d, asp);
                (x, (z.0 + k.size * 0.25, z.1 + k.size * 0.35))
            };
        let (mx, my) = ((asp / 2.0 - 0.04 - half.0).max(0.0), (0.46 - half.1).max(0.0));
        let spot = |i: u8| ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0);
        let (mut x, mut y) = {
            let (a, b) = spot(k.place.min(8));
            (a * mx, b * my)
        };
        let mut op = k.opacity;
        let tf = t as f32;
        match k.moves {
            MarkMove::Still => {}
            MarkMove::Drift => {
                x += (tf * 0.31).sin() * 0.03;
                y += (tf * 0.43).cos() * 0.02;
            }
            MarkMove::Corners => {
                let n = (tf / 4.0).floor();
                let u = tf / 4.0 - n;
                let (a, b) = spot([8, 0, 6, 2][n as usize % 4]);
                x = a * mx;
                y = b * my;
                op *= (u * 9.0).min((1.0 - u) * 9.0).min(1.0);
            }
            MarkMove::Bounce => {
                let tri = |v: f32, m: f32| {
                    let l = (4.0 * m).max(1e-3);
                    let u = v.rem_euclid(l) / l;
                    m * (if u < 0.5 { 4.0 * u - 1.0 } else { 3.0 - 4.0 * u })
                };
                x = tri(tf * 0.21 + 0.3, mx);
                y = tri(tf * 0.16 + 0.1, my);
            }
        }
        s.p[0] = k.tiled as u32 as f32;
        s.p[1] = k.angle;
        s.p[2] = op;
        s.p[4] = x;
        s.p[5] = y;
        s.p[6] = half.0;
        s.p[7] = half.1;
        s.p[8] = k.gap;
        s.p[10] = if k.moves == MarkMove::Still { 0.0 } else { tf * 0.03 };
        let o = self.g.tex(c.w, c.h, 1);
        self.g.fx(&mut c.enc, "mark", &s, &tex.v, Some(&dst.levels[0]), &o.levels[0]);
        self.g.recycle(tex);
        self.g.recycle(dst);
        o
    }

    /// The picture at time `t`, in linear light.
    pub fn render(&mut self, p: &Project, t: f64, w: u32, h: u32) -> T {
        self.clock += 1;
        let enc = self.g.dev.create_command_encoder(&Default::default());
        let mut c = Ctx { p, w, h, shutter: p.shutter as f64, enc };
        let mut acc = self.empty(&mut c, true);
        let asp = w as f32 / h as f32;
        for tr in p.tracks.iter().filter(|t| t.kind == TrackKind::Visual && !t.hidden) {
            // a transition sits centred on the cut
            let cut = tr.clips.iter().enumerate().find_map(|(i, b)| {
                let x = b.trans.as_ref()?;
                let a = tr.before(i)?;
                ((t - b.start).abs() < x.dur / 2.0).then_some((a, i, x))
            });
            if let Some((a, b, x)) = cut
                && let Some(d) = presets::trans_def(&x.id)
            {
                let (ca, cb) = (&tr.clips[a], &tr.clips[b]);
                let mut sides = vec![];
                for k in [ca, cb] {
                    let base =
                        if k.blend == Blend::Normal { self.empty(&mut c, true) } else { self.empty(&mut c, true) };
                    if let Some(o) = self.clip(&mut c, k, t - k.start, Some(base)) {
                        sides.push(o);
                    }
                }
                if sides.len() < 2 {
                    continue;
                }
                let p0 = (t - (b_start(cb) - x.dur / 2.0)) / x.dur;
                let open = c.shutter / 360.0 / p.fps / x.dur;
                let mut s = self.set(&c, 0.0, 0.0);
                s.t = p0 as f32;
                s.dur = (p0 + open) as f32;
                s.seed = d.kind as f32;
                s.n = match self.mode {
                    Mode::Play => 8.0,
                    Mode::Still => 24.0,
                    Mode::Export => 40.0,
                };
                s.p[..4].copy_from_slice(&d.p);
                let o = self.g.tex(w, h, 1);
                let pipe = self.g.pipe("trans", "trans", HDR, false);
                self.g.draw(
                    &mut c.enc,
                    &pipe,
                    bytemuck::bytes_of(&s),
                    &sides[0].levels[0],
                    Some(&sides[1].levels[0]),
                    &o.levels[0],
                    true,
                );
                for k in sides {
                    self.g.recycle(k);
                }
                self.g.recycle(acc);
                acc = o;
                continue;
            }
            let Some(k) = tr.clips.iter().find(|k| k.covers(t)) else { continue };
            let lt = t - k.start;
            if let ClipKind::Effect = k.kind {
                acc = self.passes(&mut c, acc, &k.fx, k.kill, lt, k.dur);
                let (b, split, moves) = smear_of(&k.fx, k.kill, lt);
                if moves {
                    let src = acc;
                    let dst = self.empty(&mut c, true);
                    acc = self.place(
                        &mut c,
                        &src,
                        dst,
                        (asp, 1.0),
                        p.shutter as f64 * b as f64,
                        split,
                        true,
                        Blend::Normal,
                        &|o| pose_of(&k.fx, k.kill, lt + o, k.dur),
                    );
                    self.g.recycle(src);
                }
            } else if let Some(o) = self.clip(&mut c, k, lt, Some(acc)) {
                acc = o;
            } else {
                acc = self.empty(&mut c, true);
            }
        }
        if p.mark.on {
            acc = self.mark(&mut c, acc, t);
        }
        self.g.q.submit([c.enc.finish()]);
        // forget frames that have not been looked at for a while
        if self.seen.len() > 90 {
            let mut u: Vec<u64> = self.seen.values().map(|k| k.used).collect();
            u.sort();
            let cut = u[u.len() - 60];
            let old: Vec<_> = self.seen.iter().filter(|k| k.1.used < cut).map(|k| *k.0).collect();
            for k in old {
                if let Some(x) = self.seen.remove(&k) {
                    self.g.recycle(x.tex);
                }
            }
        }
        if self.mode == Mode::Export {
            let live = p
                .tracks
                .iter()
                .flat_map(|k| &k.clips)
                .filter(|k| t >= k.start - 1.0 && t < k.end() + 1.0)
                .map(|k| k.id)
                .collect();
            self.dec.retain(&live);
        }
        acc
    }
    /// Copy into a display texture.
    pub fn present(
        &self,
        src: &Tex,
        to: &TextureView,
        fmt: TextureFormat,
        w: u32,
        h: u32,
        frame: f32,
        codes: f32,
        alpha: bool,
    ) {
        let mut enc = self.g.dev.create_command_encoder(&Default::default());
        let mut s = Set { res: [w as f32, h as f32], frame, n: codes, ..Default::default() };
        s.p[0] = alpha as u32 as f32;
        self.g.draw(
            &mut enc,
            &self.g.pipe("fx", "present", fmt, false),
            bytemuck::bytes_of(&s),
            &src.levels[0],
            None,
            to,
            true,
        );
        self.g.q.submit([enc.finish()]);
    }
}
fn b_start(c: &Clip) -> f64 {
    c.start
}

/// Reads finished pictures back from the graphics card without waiting for each one.
pub struct Reader {
    dev: Device,
    q: Queue,
    w: u32,
    h: u32,
    fmt: TextureFormat,
    slots: Vec<(Texture, Buffer)>,
    waiting: std::collections::VecDeque<(usize, SubmissionIndex)>,
    next: usize,
}
impl Reader {
    pub fn new(e: &Engine, w: u32, h: u32, fmt: TextureFormat, depth: usize) -> Self {
        let row = (w * 4).next_multiple_of(256);
        let slots = (0..depth)
            .map(|_| {
                (
                    e.g.dev.create_texture(&TextureDescriptor {
                        label: None,
                        size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: TextureDimension::D2,
                        format: fmt,
                        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
                        view_formats: &[],
                    }),
                    e.g.dev.create_buffer(&BufferDescriptor {
                        label: None,
                        size: (row * h) as u64,
                        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                        mapped_at_creation: false,
                    }),
                )
            })
            .collect();
        Reader { dev: e.g.dev.clone(), q: e.g.q.clone(), w, h, fmt, slots, waiting: Default::default(), next: 0 }
    }
    pub fn full(&self) -> bool {
        self.waiting.len() == self.slots.len()
    }
    pub fn push(&mut self, e: &Engine, src: &Tex, frame: f32, alpha: bool) {
        let (t, b) = &self.slots[self.next];
        let codes = if self.fmt == TextureFormat::Rgb10a2Unorm { 1023.0 } else { 255.0 };
        e.present(src, &t.create_view(&Default::default()), self.fmt, self.w, self.h, frame, codes, alpha);
        let mut enc = self.dev.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            TexelCopyTextureInfo { texture: t, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
            TexelCopyBufferInfo {
                buffer: b,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some((self.w * 4).next_multiple_of(256)),
                    rows_per_image: Some(self.h),
                },
            },
            Extent3d { width: self.w, height: self.h, depth_or_array_layers: 1 },
        );
        let i = self.q.submit([enc.finish()]);
        b.map_async(MapMode::Read, .., |_| {});
        self.waiting.push_back((self.next, i));
        self.next = (self.next + 1) % self.slots.len();
    }
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        let (k, i) = self.waiting.pop_front()?;
        let _ = self.dev.poll(PollType::Wait { submission_index: Some(i), timeout: None });
        let b = &self.slots[k].1;
        let row = (self.w * 4) as usize;
        let mut out = Vec::with_capacity(row * self.h as usize);
        if let Ok(m) = b.get_mapped_range(..) {
            for r in m.chunks(row.next_multiple_of(256)).take(self.h as usize) {
                out.extend_from_slice(&r[..row]);
            }
        }
        b.unmap();
        Some(out)
    }
}
