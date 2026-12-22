//! The export dialog.
use super::*;
use export::*;
use std::sync::atomic::Ordering::Relaxed;
pub struct State {
    pub open: bool,
    pub dir: PathBuf,
    name: String,
    size: u32,
    fps: u32,
    codec: Codec,
    quality: Quality,
    gpu: bool,
    has: Arc<std::sync::Mutex<Option<[bool; 3]>>>,
    asked: bool,
    run: Option<Arc<Status>>,
    done: Option<Result<String, String>>,
}
impl Default for State {
    fn default() -> Self {
        let h = PathBuf::from(std::env::var("HOME").unwrap_or("/tmp".into()));
        let v = h.join("Videos");
        State {
            open: false,
            dir: if v.is_dir() { v } else { h },
            name: String::new(),
            size: 0,
            fps: 0,
            codec: Codec::H264,
            quality: Quality::Master,
            gpu: false,
            has: Default::default(),
            asked: false,
            run: None,
            done: None,
        }
    }
}
impl App {
    pub(super) fn export_box(&mut self, ctx: &Context) {
        if !self.export.open {
            return;
        }
        if self.player.playing() {
            self.player.pause();
        }
        if !self.export.asked {
            self.export.asked = true;
            self.export.name = self.p.name.clone();
            let h = self.export.has.clone();
            std::thread::spawn(move || {
                let r = std::thread::scope(|s| {
                    ["h264_nvenc", "hevc_nvenc", "av1_nvenc"]
                        .map(|n| s.spawn(move || has_encoder(n)))
                        .map(|t| t.join().unwrap_or(false))
                });
                *h.lock().unwrap() = Some(r);
            });
        }
        let mut close = false;
        let mut go = false;
        let short = self.p.w.min(self.p.h);
        if let Some(r) = &self.export.run {
            let end = r.result.lock().unwrap().take();
            if let Some(x) = end {
                self.export.done = Some(x);
                self.export.run = None;
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
        let m = Modal::new(EId::new("export")).frame(dialog()).show(ctx, |ui| {
            ui.set_width(440.0);
            let e = &mut self.export;
            ui.spacing_mut().item_spacing.y = 7.0;
            ui.label(RichText::new("Export").font(medium(18.0)));
            ui.add_space(4.0);
            if let Some(r) = e.run.clone() {
                let (d, n) = (r.done.load(Relaxed), r.total.load(Relaxed).max(1));
                let k = d as f32 / n as f32;
                let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
                ui.painter().rect_filled(b, 4.0, HOVER);
                ui.painter().rect_filled(b.with_max_x(b.left() + b.width() * k), 4.0, ACCENT);
                let el = r.began.lock().unwrap().map_or(0.0, |t| t.elapsed().as_secs_f64());
                let sp = d as f64 / el.max(0.01);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{:.0}%", k * 100.0)).font(medium(14.0)));
                    hint(
                        ui,
                        &if d == 0 {
                            "Getting ready".into()
                        } else if d < 20 {
                            format!("frame {d} of {n}")
                        } else {
                            format!("frame {d} of {n}, {sp:.0} fps, about {} left", nice((n - d) as f64 / sp))
                        },
                    );
                });
                ui.add_space(8.0);
                if ui.button("Stop").clicked() {
                    r.stop.store(true, Relaxed);
                }
            } else if let Some(d) = &e.done {
                match d {
                    Ok(f) => {
                        let mb = std::fs::metadata(f).map(|m| m.len() as f64 / 1e6).unwrap_or(0.0);
                        ui.label(RichText::new("Done.").size(14.0));
                        hint(ui, &format!("{f}, {mb:.1} MB"));
                        let f = f.clone();
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if accent(ui, "Play it", ic::PLAY, true).clicked() {
                                let _ = std::process::Command::new("xdg-open").arg(&f).spawn();
                            }
                            if ui.add(Button::new("Show in folder").min_size(vec2(0.0, 28.0))).clicked() {
                                let _ = std::process::Command::new("xdg-open")
                                    .arg(std::path::Path::new(&f).parent().unwrap_or(std::path::Path::new("/")))
                                    .spawn();
                            }
                            if ui.add(Button::new("Close").min_size(vec2(0.0, 28.0))).clicked() {
                                close = true;
                            }
                        });
                    }
                    Err(x) => {
                        ui.label(RichText::new(x).size(13.0).color(ACCENT));
                        ui.add_space(8.0);
                        if ui.button("Back").clicked() {
                            close = true;
                        }
                    }
                }
            } else {
                let row = |ui: &mut Ui, n: &str| {
                    let (r, _) = ui.allocate_exact_size(vec2(80.0, 26.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, n, FontId::proportional(12.5), DIM);
                };
                ui.horizontal(|ui| {
                    row(ui, "Name");
                    ui.add(TextEdit::singleline(&mut e.name).desired_width(f32::INFINITY));
                });
                ui.horizontal(|ui| {
                    row(ui, "Folder");
                    let s = e.dir.display().to_string();
                    if ui
                        .add(
                            Button::new(RichText::new(s).size(12.5))
                                .truncate()
                                .min_size(vec2(ui.available_width(), 25.0)),
                        )
                        .clicked()
                    {
                        let (tx, c, d) = (self.tx.clone(), ctx.clone(), e.dir.clone());
                        std::thread::spawn(move || {
                            if let Some(d) = rfd::FileDialog::new().set_directory(d).pick_folder() {
                                let _ = tx.send(Note::ExportTo(d));
                                c.request_repaint();
                            }
                        });
                    }
                });
                let mut s = if e.size == 0 { short } else { e.size };
                ui.horizontal(|ui| {
                    row(ui, "Size");
                    if choose(ui, &mut s, &[(720, "720p"), (1080, "1080p"), (1440, "1440p"), (2160, "4K")]) {
                        e.size = s;
                    }
                });
                let mut f = if e.fps == 0 { self.p.fps.round() as u32 } else { e.fps };
                ui.horizontal(|ui| {
                    row(ui, "Frame rate");
                    if choose(ui, &mut f, &[(24, "24"), (30, "30"), (60, "60"), (120, "120")]) {
                        e.fps = f;
                    }
                });
                ui.horizontal(|ui| {
                    row(ui, "Format");
                    choose(ui, &mut e.codec, &Codec::ALL.map(|c| (c, c.name())));
                });
                if e.codec != Codec::ProRes {
                    ui.horizontal(|ui| {
                        row(ui, "Quality");
                        choose(ui, &mut e.quality, &Quality::ALL.map(|c| (c, c.name())));
                    });
                }
                ui.horizontal(|ui| {
                    ui.add_space(86.0);
                    hint(ui, e.codec.note());
                });
                let can = match (e.codec, *e.has.lock().unwrap()) {
                    (Codec::H264, Some(h)) => h[0],
                    (Codec::Hevc, Some(h)) => h[1],
                    (Codec::Av1, Some(h)) => h[2],
                    _ => false,
                };
                if can {
                    ui.horizontal(|ui| {
                        ui.add_space(86.0);
                        ui.checkbox(&mut e.gpu, "Encode on the graphics card").on_hover_text(
                            "Much faster. The processor's encoder looks a little better at the same file size.",
                        );
                    });
                }
                ui.add_space(8.0);
                let empty = self.p.dur() <= 0.0;
                let file = e.dir.join(format!("{}.{}", clean(&e.name), e.codec.ext()));
                if file.exists() {
                    ui.label(
                        RichText::new("A file with this name exists and will be replaced.")
                            .size(12.0)
                            .color(Color32::from_rgb(255, 208, 92)),
                    );
                }
                ui.horizontal(|ui| {
                    if accent(ui, "Export", ic::DOWNLOAD, !empty).clicked() {
                        go = true;
                    }
                    if ui.add(Button::new("Cancel").min_size(vec2(0.0, 28.0))).clicked() {
                        close = true;
                    }
                    if empty {
                        hint(ui, "The timeline is empty.");
                    }
                });
            }
        });
        if go {
            let e = &self.export;
            let s = if e.size == 0 { short } else { e.size };
            let k = s as f64 / short as f64;
            let ev = |v: u32| ((v as f64 * k / 2.0).round() as u32) * 2;
            let fps = if e.fps == 0 { self.p.fps } else { e.fps as f64 };
            let j = Job {
                path: e.dir.join(format!("{}.{}", clean(&e.name), e.codec.ext())),
                w: ev(self.p.w),
                h: ev(self.p.h),
                fps,
                codec: e.codec,
                quality: e.quality,
                gpu: e.gpu,
            };
            self.export.run = Some(start(self.p.clone(), j));
        }
        if (close || m.should_close()) && self.export.run.is_none() {
            self.export.open = false;
            self.export.done = None;
            self.export.asked = false;
        }
    }
}
fn nice(s: f64) -> String {
    let s = s.ceil() as u64;
    if s >= 90 { format!("{} min", s.div_ceil(60)) } else { format!("{s} s") }
}
fn clean(s: &str) -> String {
    let s: String = s.chars().map(|c| if "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
    let s = s.trim().trim_start_matches('.').to_string();
    if s.is_empty() { "Untitled".into() } else { s }
}
/// Render on its own thread and its own graphics device, so the window stays smooth.
fn start(p: Project, j: Job) -> Arc<Status> {
    let st = Arc::new(Status::default());
    let s = st.clone();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (d, q) = gpu::headless()?;
            run(Engine::new(d, q, Arc::new(Pool::default()), Mode::Export), &p, &j, &s)
        }));
        *s.result.lock().unwrap() = Some(match r {
            Ok(Ok(f)) => Ok(f),
            Ok(Err(e)) => Err(format!("{e:#}")),
            Err(_) => Err("The renderer stopped unexpectedly.".into()),
        });
    });
    st
}
