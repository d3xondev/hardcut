//! Thin helpers over wgpu: textures that get reused, pipelines that get built once.
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wgpu::*;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
const COMMON: &str = include_str!("shaders/common.wgsl");

pub struct Tex {
    pub t: Texture,
    pub v: TextureView,
    pub w: u32,
    pub h: u32,
    pub levels: Vec<TextureView>,
    key: (u32, u32, u32),
}
pub type T = Rc<Tex>;

/// Settings shared by every full-screen pass.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default, Debug)]
pub struct Set {
    pub res: [f32; 2],
    pub t: f32,
    pub dur: f32,
    pub frame: f32,
    pub seed: f32,
    pub aspect: f32,
    pub n: f32,
    pub p: [f32; 16],
    pub c: [[f32; 4]; 3],
}

pub struct Gpu {
    pub dev: Device,
    pub q: Queue,
    pub linear: Sampler,
    pub mirror: Sampler,
    pub two: BindGroupLayout,
    two_pl: PipelineLayout,
    pub yuv: BindGroupLayout,
    yuv_pl: PipelineLayout,
    pub glyphs: BindGroupLayout,
    glyph_pl: PipelineLayout,
    mods: HashMap<&'static str, ShaderModule>,
    pipes: RefCell<HashMap<(String, TextureFormat, bool), Rc<RenderPipeline>>>,
    free: RefCell<HashMap<(u32, u32, u32), Vec<Texture>>>,
    pub black: TextureView,
    pub norm16: bool,
}

fn layout(dev: &Device, textures: u32, samplers: u32) -> BindGroupLayout {
    let mut e = vec![BindGroupLayoutEntry {
        binding: 0,
        visibility: ShaderStages::VERTEX_FRAGMENT,
        ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }];
    for i in 0..samplers {
        e.push(BindGroupLayoutEntry {
            binding: 1 + i,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Sampler(SamplerBindingType::Filtering),
            count: None,
        });
    }
    for i in 0..textures {
        e.push(BindGroupLayoutEntry {
            binding: 1 + samplers + i,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
    }
    dev.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &e })
}

impl Gpu {
    pub fn new(dev: Device, q: Queue) -> Self {
        let samp = |m: AddressMode| {
            dev.create_sampler(&SamplerDescriptor {
                address_mode_u: m,
                address_mode_v: m,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                ..Default::default()
            })
        };
        let (linear, mirror) = (samp(AddressMode::ClampToEdge), samp(AddressMode::MirrorRepeat));
        let two = layout(&dev, 2, 2);
        let yuv = layout(&dev, 3, 1);
        let glyphs = layout(&dev, 2, 1);
        let pl = |l: &BindGroupLayout| {
            dev.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(l)],
                immediate_size: 0,
            })
        };
        let (two_pl, yuv_pl, glyph_pl) = (pl(&two), pl(&yuv), pl(&glyphs));
        let mut mods = HashMap::new();
        for (name, src) in [
            ("fx", format!("{COMMON}{}", include_str!("shaders/fx.wgsl"))),
            ("trans", format!("{COMMON}{}", include_str!("shaders/trans.wgsl"))),
            ("comp", include_str!("shaders/comp.wgsl").into()),
            ("text", include_str!("shaders/text.wgsl").into()),
            ("solid", include_str!("shaders/solid.wgsl").into()),
            ("yuv", include_str!("shaders/yuv.wgsl").into()),
        ] {
            mods.insert(
                name,
                dev.create_shader_module(ShaderModuleDescriptor {
                    label: Some(name),
                    source: ShaderSource::Wgsl(src.into()),
                }),
            );
        }
        let b = dev.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let black = b.create_view(&Default::default());
        let norm16 = dev.features().contains(Features::TEXTURE_FORMAT_16BIT_NORM);
        Gpu {
            dev,
            q,
            linear,
            mirror,
            two,
            two_pl,
            yuv,
            yuv_pl,
            glyphs,
            glyph_pl,
            mods,
            pipes: Default::default(),
            free: Default::default(),
            black,
            norm16,
        }
    }

    /// Borrow a float texture. It goes back to the pool when the last handle is given to `recycle`.
    pub fn tex(&self, w: u32, h: u32, levels: u32) -> T {
        let (w, h) = (w.max(1), h.max(1));
        let levels = levels.min(32 - w.max(h).leading_zeros()).max(1);
        let key = (w, h, levels);
        let t = self.free.borrow_mut().get_mut(&key).and_then(|v| v.pop()).unwrap_or_else(|| {
            self.dev.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: levels,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: HDR,
                usage: TextureUsages::TEXTURE_BINDING
                    | TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::COPY_SRC
                    | TextureUsages::COPY_DST,
                view_formats: &[],
            })
        });
        let v = t.create_view(&Default::default());
        let lv = (0..levels)
            .map(|i| {
                t.create_view(&TextureViewDescriptor {
                    base_mip_level: i,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        Rc::new(Tex { t, v, w, h, levels: lv, key })
    }
    pub fn recycle(&self, t: T) {
        if let Ok(t) = Rc::try_unwrap(t) {
            let mut f = self.free.borrow_mut();
            let v = f.entry(t.key).or_default();
            if v.len() < 6 {
                v.push(t.t);
            }
        }
    }
    pub fn forget_spares(&self) {
        self.free.borrow_mut().clear();
    }

    pub fn pipe(&self, module: &'static str, entry: &str, fmt: TextureFormat, add: bool) -> Rc<RenderPipeline> {
        self.pipes
            .borrow_mut()
            .entry((format!("{module}/{entry}"), fmt, add))
            .or_insert_with(|| {
                let m = &self.mods[module];
                let solid = module == "solid";
                let text = module == "text" || solid;
                let l = match module {
                    "yuv" => &self.yuv_pl,
                    "text" | "solid" => &self.glyph_pl,
                    _ => &self.two_pl,
                };
                let one =
                    |d| BlendComponent { src_factor: BlendFactor::One, dst_factor: d, operation: BlendOperation::Add };
                let blend = if text {
                    Some(BlendState {
                        color: one(BlendFactor::OneMinusSrcAlpha),
                        alpha: one(BlendFactor::OneMinusSrcAlpha),
                    })
                } else if add {
                    Some(BlendState { color: one(BlendFactor::One), alpha: one(BlendFactor::One) })
                } else {
                    None
                };
                let attrs: Vec<VertexAttribute> = (0..if solid { 12 } else { 9 })
                    .map(|i| VertexAttribute {
                        format: VertexFormat::Float32x4,
                        offset: i as u64 * 16,
                        shader_location: i,
                    })
                    .collect();
                let bufs = [Some(VertexBufferLayout {
                    array_stride: if solid { 192 } else { 144 },
                    step_mode: VertexStepMode::Instance,
                    attributes: &attrs,
                })];
                Rc::new(self.dev.create_render_pipeline(&RenderPipelineDescriptor {
                    label: Some(entry),
                    layout: Some(l),
                    vertex: VertexState {
                        module: m,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: if text { &bufs } else { &[] },
                    },
                    primitive: PrimitiveState {
                        topology: if text { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList },
                        ..Default::default()
                    },
                    depth_stencil: solid.then(|| DepthStencilState {
                        format: TextureFormat::Depth32Float,
                        depth_write_enabled: Some(true),
                        depth_compare: Some(CompareFunction::Less),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(FragmentState {
                        module: m,
                        entry_point: Some(entry),
                        compilation_options: Default::default(),
                        targets: &[Some(ColorTargetState { format: fmt, blend, write_mask: ColorWrites::ALL })],
                    }),
                    multiview_mask: None,
                    cache: None,
                }))
            })
            .clone()
    }
    pub fn uniform(&self, data: &[u8]) -> Buffer {
        let b = self.dev.create_buffer(&BufferDescriptor {
            label: None,
            size: data.len() as u64,
            usage: BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        if let Ok(mut m) = b.get_mapped_range_mut(..) {
            m.copy_from_slice(data);
        }
        b.unmap();
        b
    }
    pub fn pass<'e>(&self, enc: &'e mut CommandEncoder, to: &TextureView, clear: bool) -> RenderPass<'e> {
        enc.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: to,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: if clear { LoadOp::Clear(Color::TRANSPARENT) } else { LoadOp::Load },
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
    /// Draw one full-screen pass reading one or two textures.
    pub fn draw(
        &self,
        enc: &mut CommandEncoder,
        pipe: &RenderPipeline,
        set: &[u8],
        a: &TextureView,
        b: Option<&TextureView>,
        to: &TextureView,
        clear: bool,
    ) {
        let ub = self.uniform(set);
        let bg = self.dev.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.two,
            entries: &[
                BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.linear) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.mirror) },
                BindGroupEntry { binding: 3, resource: BindingResource::TextureView(a) },
                BindGroupEntry { binding: 4, resource: BindingResource::TextureView(b.unwrap_or(&self.black)) },
            ],
        });
        let mut p = self.pass(enc, to, clear);
        p.set_pipeline(pipe);
        p.set_bind_group(0, &bg, &[]);
        p.draw(0..3, 0..1);
    }
    pub fn fx(
        &self,
        enc: &mut CommandEncoder,
        entry: &str,
        set: &Set,
        a: &TextureView,
        b: Option<&TextureView>,
        to: &TextureView,
    ) {
        self.draw(enc, &self.pipe("fx", entry, HDR, false), bytemuck::bytes_of(set), a, b, to, true);
    }
    pub fn mips(&self, enc: &mut CommandEncoder, t: &Tex) {
        for i in 1..t.levels.len() {
            let set = Set { res: [(t.w >> i).max(1) as f32, (t.h >> i).max(1) as f32], ..Default::default() };
            self.fx(enc, "copy", &set, &t.levels[i - 1], None, &t.levels[i]);
        }
    }
    /// A copy of `t` with a full mip chain, for effects that read far-away pixels.
    pub fn with_mips(&self, enc: &mut CommandEncoder, t: &Tex) -> T {
        let o = self.tex(t.w, t.h, 8);
        self.fx(
            enc,
            "copy",
            &Set { res: [t.w as f32, t.h as f32], ..Default::default() },
            &t.levels[0],
            None,
            &o.levels[0],
        );
        self.mips(enc, &o);
        o
    }
}

pub fn wanted_features(a: &Adapter) -> Features {
    a.features() & (Features::TEXTURE_FORMAT_16BIT_NORM | Features::FLOAT32_FILTERABLE)
}
pub fn wanted_limits(a: &Adapter) -> Limits {
    Limits {
        max_texture_dimension_2d: a.limits().max_texture_dimension_2d.min(16384),
        max_buffer_size: a.limits().max_buffer_size,
        ..Default::default()
    }
}
pub fn headless() -> anyhow::Result<(Device, Queue)> {
    let inst = Instance::new(InstanceDescriptor::new_without_display_handle());
    let ad = pollster::block_on(inst.request_adapter(&RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        ..Default::default()
    }))?;
    Ok(pollster::block_on(ad.request_device(&DeviceDescriptor {
        required_features: wanted_features(&ad),
        required_limits: wanted_limits(&ad),
        ..Default::default()
    }))?)
}
