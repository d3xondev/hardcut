//! The editor window: state, layout and shortcuts.
mod export_box;
mod inspector;
pub mod kit;
mod library;
mod ops;
mod timeline;
mod viewer;
use crate::model::Id;
use crate::{audio::Player, engine::*, export, gpu, lucide as ic, media::*, model::*};
use egui::*;
use egui::{Frame, Id as EId, Key};
use kit::*;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, mpsc},
    time::Instant,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tab {
    Media,
    Audio,
    Auto,
    Text,
    Effects,
    Transitions,
    Looks,
    AnimIn,
    AnimIdle,
    AnimOut,
}
/// Something being dragged out of the library.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    Media(Id),
    Text(usize),
    Effect(usize),
    Look(usize),
    Trans(usize),
    Auto(usize),
    OwnFx(usize),
    OwnText(usize),
}
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Video,
    Speed,
    Animate,
    Effects,
    Audio,
    Text,
}
pub enum Note {
    Media(Result<Media, String>),
    Files(Vec<PathBuf>),
    Open(PathBuf),
    SaveAs(PathBuf),
    ExportTo(PathBuf),
}

pub struct Card {
    tex: wgpu::Texture,
    id: TextureId,
    live: bool,
    ready: bool,
}
pub struct App {
    pub p: Project,
    kept: Project,
    sent: Option<Project>,
    undo: Vec<Project>,
    redo: Vec<Project>,
    pub path: Option<PathBuf>,
    saved: Option<Project>,
    changed_at: Instant,
    pool: Arc<Pool>,
    eng: Engine,
    rd: Arc<epaint::mutex::RwLock<egui_wgpu::Renderer>>,
    pub player: Player,
    tx: mpsc::Sender<Note>,
    rx: mpsc::Receiver<Note>,
    pub sel: Vec<Id>,
    sel_trans: Option<Id>,
    sel_gap: Option<(Id, f64)>,
    clipboard: Vec<(TrackKind, Clip)>,
    pub snap: bool,
    pub magnet: bool,
    tab: Tab,
    cat: HashMap<Tab, usize>,
    find: String,
    side: Side,
    font_find: String,
    view: Option<(wgpu::Texture, TextureId, [u32; 2])>,
    drawn: Option<(Project, u64, bool, u32, [u32; 2])>,
    still_for: u32,
    cards: HashMap<(Tab, usize), Card>,
    sample: Project,
    thumbs: HashMap<(Id, i64), Option<TextureHandle>>,
    px: f32,
    scroll: Vec2,
    act: Option<timeline::Act>,
    grab: Option<viewer::Grab>,
    snap_line: Option<f64>,
    fit: bool,
    export: export_box::State,
    toast: Option<(String, Instant, bool)>,
    keys_help: bool,
    pub silent: bool,
    data: Option<PathBuf>,
    coming: usize,
    own: crate::presets::Own,
    anim_side: u8,
    auto_len: u32,
}

pub fn data_dir() -> PathBuf {
    let d = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or("/tmp".into())).join(".local/share"))
        .join("hardcut");
    let _ = std::fs::create_dir_all(&d);
    d
}

impl App {
    /// `data` is where the session is remembered; tests pass none.
    pub fn new(
        ctx: &Context,
        rs: (wgpu::Device, wgpu::Queue, Arc<epaint::mutex::RwLock<egui_wgpu::Renderer>>),
        open: Option<PathBuf>,
        silent: bool,
        data: Option<PathBuf>,
    ) -> Self {
        style(ctx);
        let pool = Arc::new(Pool::default());
        let (tx, rx) = mpsc::channel();
        let mut p = Project::default();
        let mut path = None;
        if let Some(f) = &open {
            if let Ok(x) = crate::cli::load(&f.to_string_lossy()) {
                p = x;
                path = Some(f.clone());
            }
        } else if let Some(d) = &data
            && let Ok(x) = crate::cli::load(&d.join("session.hardcut").to_string_lossy())
        {
            p = x;
            path = std::fs::read_to_string(d.join("session.path")).ok().map(PathBuf::from).filter(|p| p.exists());
        }
        for m in &p.media {
            if m.path.exists() {
                pool.load(m);
            }
        }
        if open.is_none()
            && p.media.is_empty()
            && p.dur() == 0.0
            && let Some(m) = data
                .as_ref()
                .and_then(|d| std::fs::read(d.join("watermark.json")).ok())
                .and_then(|d| serde_json::from_slice(&d).ok())
        {
            p.mark = m;
        }
        let own = data
            .as_ref()
            .and_then(|d| std::fs::read(d.join("presets.json")).ok())
            .and_then(|d| serde_json::from_slice(&d).ok())
            .unwrap_or_default();
        let mut a = App {
            own,
            anim_side: 0,
            auto_len: 20,
            kept: p.clone(),
            saved: path.is_some().then(|| p.clone()),
            p,
            sent: None,
            undo: vec![],
            redo: vec![],
            path,
            changed_at: Instant::now(),
            eng: Engine::new(rs.0, rs.1, pool.clone(), Mode::Still),
            rd: rs.2,
            player: Player::new(pool.clone(), silent),
            pool,
            tx,
            rx,
            sel: vec![],
            sel_trans: None,
            sel_gap: None,
            clipboard: vec![],
            snap: true,
            magnet: true,
            tab: Tab::Media,
            cat: HashMap::new(),
            find: String::new(),
            side: Side::Video,
            font_find: String::new(),
            view: None,
            drawn: None,
            still_for: 0,
            cards: HashMap::new(),
            sample: library::sample(),
            thumbs: HashMap::new(),
            px: 90.0,
            scroll: Vec2::ZERO,
            act: None,
            grab: None,
            snap_line: None,
            fit: true,
            export: Default::default(),
            toast: None,
            keys_help: false,
            silent,
            data,
            coming: 0,
        };
        let gone = a.p.media.iter().filter(|m| !m.path.exists()).count();
        if gone > 0 {
            a.say(&format!("{gone} media file{} could not be found.", if gone == 1 { "" } else { "s" }), true);
        }
        a
    }
    pub fn say(&mut self, s: &str, bad: bool) {
        self.toast = Some((s.into(), Instant::now(), bad));
    }
    pub fn time(&self) -> f64 {
        let t = self.player.time();
        (t * self.p.fps + 1e-6).floor() / self.p.fps
    }
    pub fn busy(&self) -> bool {
        self.coming > 0
            || self.pool.stir().1
            || self.p.media.iter().any(|m| m.has_audio && self.pool.loaded_sound(m.id).is_none())
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.incoming(&ctx);
        self.shortcuts(&ctx);
        if self.player.playing() {
            if self.player.time() >= self.p.dur() {
                self.player.pause();
                let d = self.p.dur();
                self.player.seek(d);
            }
            ctx.request_repaint();
        }
        let room = ui.max_rect();
        ui.painter().rect_filled(room, 0.0, BG);
        let gap = 5.0;
        Panel::top("bar")
            .exact_size(44.0)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(12, 0)))
            .show_separator_line(false)
            .show(ui, |ui| self.bar(ui));
        Panel::bottom("time")
            .default_size((room.height() * 0.37).max(220.0))
            .size_range(170.0..=room.height() * 0.65)
            .resizable(true)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin { left: 5, right: 5, top: 5, bottom: 5 }))
            .show(ui, |ui| card(ui, |ui, _| self.timeline(ui)));
        Panel::left("lib")
            .default_size(424.0)
            .size_range(300.0..=620.0)
            .resizable(true)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin { left: 5, right: gap as i8, top: 0, bottom: 0 }))
            .show(ui, |ui| card(ui, |ui, _| self.library(ui)));
        Panel::right("side")
            .default_size(326.0)
            .size_range(290.0..=460.0)
            .resizable(true)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin { left: gap as i8, right: 5, top: 0, bottom: 0 }))
            .show(ui, |ui| card(ui, |ui, _| self.inspector(ui)));
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| card(ui, |ui, _| self.viewer(ui)));
        self.export_box(&ctx);
        self.help_box(&ctx);
        self.toast_ui(&ctx);
        self.ghost(&ctx);
        self.after(&ctx);
    }

    /// Undo steps, autosave and handing the project to the sound thread, all from noticing that something changed.
    fn after(&mut self, ctx: &Context) {
        if self.sent.as_ref() != Some(&self.p) {
            self.player.update(Arc::new(self.p.clone()));
            self.sent = Some(self.p.clone());
            self.changed_at = Instant::now();
        }
        if self.p != self.kept {
            let held = ctx.input(|i| i.pointer.any_down()) || self.act.is_some();
            let typing = ctx.egui_wants_keyboard_input() && self.changed_at.elapsed().as_millis() < 700;
            if held || typing {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            } else {
                self.undo.push(std::mem::replace(&mut self.kept, self.p.clone()));
                if self.undo.len() > 300 {
                    self.undo.remove(0);
                }
                self.redo.clear();
                self.remember();
            }
        }
    }
    fn remember(&self) {
        let Some(d) = self.data.clone() else { return };
        let p = self.p.clone();
        let path = self.path.clone();
        std::thread::spawn(move || {
            if let Ok(s) = serde_json::to_vec(&p) {
                let t = d.join(format!("session.{:?}.tmp", std::thread::current().id()));
                if std::fs::write(&t, s).is_ok() {
                    let _ = std::fs::rename(&t, d.join("session.hardcut"));
                }
            }
            let _ = std::fs::write(d.join("session.path"), path.map(|p| p.display().to_string()).unwrap_or_default());
        });
    }
    pub fn step_back(&mut self) {
        self.settle_now();
        if let Some(u) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.p, u));
            self.kept = self.p.clone();
            self.tidy_selection();
            self.remember();
        }
    }
    pub fn step_forward(&mut self) {
        if let Some(u) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.p, u));
            self.kept = self.p.clone();
            self.tidy_selection();
            self.remember();
        }
    }
    fn settle_now(&mut self) {
        if self.p != self.kept {
            self.undo.push(std::mem::replace(&mut self.kept, self.p.clone()));
            self.redo.clear();
        }
    }
    /// Back to the last finished step after a bug; `further` when that step itself is the trouble.
    fn recover(&mut self, ctx: &Context, further: bool) {
        self.act = None;
        self.snap_line = None;
        self.player.pause();
        DragAndDrop::clear_payload(ctx);
        self.p = self.kept.clone();
        if further && let Some(u) = self.undo.pop() {
            self.p = u;
            self.kept = self.p.clone();
        }
        self.sel.clear();
        self.sel_trans = None;
        self.sel_gap = None;
        self.tidy_selection();
        self.say("Something went wrong, so the last step was undone.", true);
        ctx.request_repaint();
    }
    fn tidy_selection(&mut self) {
        let p = &self.p;
        self.sel.retain(|i| p.find(*i).is_some());
        if self.sel_trans.is_some_and(|t| p.clip(t).is_none_or(|c| c.trans.is_none())) {
            self.sel_trans = None;
        }
        for m in &p.media {
            self.pool.load(m);
        }
    }

    fn incoming(&mut self, ctx: &Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() {
            self.import(dropped, ctx);
        }
        while let Ok(n) = self.rx.try_recv() {
            if let Note::Media(_) = n {
                self.coming = self.coming.saturating_sub(1);
            }
            match n {
                Note::Files(f) => self.import(f, ctx),
                Note::Media(Ok(mut m)) => {
                    if self.p.media.iter().any(|x| x.path == m.path) {
                        continue;
                    }
                    m.id = self.p.new_id();
                    self.pool.load(&m);
                    if self.p.media.is_empty() && m.kind == MediaKind::Video && self.p.dur() == 0.0 {
                        self.p.fps = if m.fps > 40.0 {
                            60.0
                        } else if m.fps < 24.5 {
                            24.0
                        } else if m.fps < 27.0 {
                            25.0
                        } else {
                            30.0
                        };
                        if m.h > m.w {
                            (self.p.w, self.p.h) = (1080, 1920);
                        }
                    }
                    self.tab = if m.kind == MediaKind::Audio { Tab::Audio } else { Tab::Media };
                    self.p.media.push(m);
                }
                Note::Media(Err(e)) => self.say(&e, true),
                Note::Open(f) => self.open(&f),
                Note::SaveAs(f) => {
                    let f = if f.extension().is_none() { f.with_extension("hardcut") } else { f };
                    self.path = Some(f);
                    self.save(ctx);
                }
                Note::ExportTo(d) => self.export.dir = d,
            }
        }
        // beats arrive once the sound has been analysed
        for m in self.p.media.iter_mut().filter(|m| m.has_audio && m.beats.is_empty()) {
            if let Some(s) = self.pool.loaded_sound(m.id)
                && !s.beats.is_empty()
            {
                m.beats = s.beats.clone();
                if let Some(k) = self.kept.media.iter_mut().find(|k| k.id == m.id) {
                    k.beats = s.beats.clone();
                }
            }
        }
    }
    pub fn import(&mut self, files: Vec<PathBuf>, ctx: &Context) {
        if let [f] = &files[..]
            && f.extension().is_some_and(|e| e == "hardcut")
        {
            let f = f.clone();
            self.open(&f);
            return;
        }
        for f in files {
            self.coming += 1;
            let (tx, c) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let _ = tx.send(Note::Media(probe(&f).map_err(|e| format!("{e}"))));
                c.request_repaint();
            });
        }
    }
    pub fn pick_media(&self, ctx: &Context) {
        let (tx, c) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Some(f) = rfd::FileDialog::new()
                .set_title("Import media")
                .add_filter(
                    "Media",
                    &[
                        "mp4", "mov", "mkv", "webm", "avi", "m4v", "ts", "gif", "png", "jpg", "jpeg", "webp", "bmp",
                        "mp3", "wav", "flac", "ogg", "opus", "m4a", "aac",
                    ],
                )
                .pick_files()
            {
                let _ = tx.send(Note::Files(f));
                c.request_repaint();
            }
        });
    }
    pub fn pick_project(&self, ctx: &Context) {
        let (tx, c) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Some(f) =
                rfd::FileDialog::new().set_title("Open project").add_filter("Hardcut project", &["hardcut"]).pick_file()
            {
                let _ = tx.send(Note::Open(f));
                c.request_repaint();
            }
        });
    }
    pub fn save(&mut self, ctx: &Context) {
        let Some(f) = self.path.clone() else {
            let (tx, c, n) = (self.tx.clone(), ctx.clone(), self.p.name.clone());
            std::thread::spawn(move || {
                if let Some(f) =
                    rfd::FileDialog::new().set_title("Save project").set_file_name(format!("{n}.hardcut")).save_file()
                {
                    let _ = tx.send(Note::SaveAs(f));
                    c.request_repaint();
                }
            });
            return;
        };
        if self.p.name == "Untitled"
            && let Some(s) = f.file_stem()
        {
            self.p.name = s.to_string_lossy().into();
        }
        let part = f.with_extension("hardcut.part");
        let r = serde_json::to_vec_pretty(&self.p)
            .map_err(|e| e.to_string())
            .and_then(|s| std::fs::write(&part, s).and_then(|_| std::fs::rename(&part, &f)).map_err(|e| e.to_string()));
        match r {
            Ok(_) => {
                self.saved = Some(self.p.clone());
                self.remember();
                self.say("Project saved.", false)
            }
            Err(e) => self.say(&format!("Could not save: {e}"), true),
        }
    }
    pub fn open(&mut self, f: &std::path::Path) {
        match crate::cli::load(&f.to_string_lossy()) {
            Ok(p) => {
                self.settle_now();
                self.undo.push(self.p.clone());
                self.fresh(p);
                self.path = Some(f.into());
                self.saved = Some(self.p.clone());
                self.remember();
            }
            Err(e) => self.say(&format!("Could not open the project: {e}"), true),
        }
    }
    fn fresh(&mut self, p: Project) {
        self.player.pause();
        self.player.seek(0.0);
        self.pool = Arc::new(Pool::default());
        self.eng = Engine::new(self.eng.g.dev.clone(), self.eng.g.q.clone(), self.pool.clone(), Mode::Still);
        self.player = Player::new(self.pool.clone(), self.silent);
        self.sent = None;
        self.thumbs.clear();
        self.sel.clear();
        self.sel_trans = None;
        self.p = p;
        self.kept = self.p.clone();
        for m in &self.p.media {
            if m.path.exists() {
                self.pool.load(m);
            }
        }
        self.fit = true;
        self.drawn = None;
    }

    fn bar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            logo(ui.painter(), r);
            ui.add_space(4.0);
            ui.menu_button(RichText::new("File").size(13.0), |ui| {
                ui.set_min_width(210.0);
                if menu(ui, "New project", "") {
                    self.settle_now();
                    self.undo.push(self.p.clone());
                    let mut n = Project::default();
                    if let Some(m) = self
                        .data
                        .as_ref()
                        .and_then(|d| std::fs::read(d.join("watermark.json")).ok())
                        .and_then(|d| serde_json::from_slice(&d).ok())
                    {
                        n.mark = m;
                    }
                    self.fresh(n);
                    self.path = None;
                    self.saved = None;
                    self.remember();
                }
                if menu(ui, "Open…", "Ctrl O") {
                    self.pick_project(&ctx);
                }
                if menu(ui, "Save", "Ctrl S") {
                    self.save(&ctx);
                }
                if menu(ui, "Save as…", "Ctrl Shift S") {
                    let old = self.path.take();
                    self.save(&ctx);
                    self.path = old;
                }
                ui.separator();
                if menu(ui, "Import media…", "Ctrl I") {
                    self.pick_media(&ctx);
                }
                if menu(ui, "Export…", "Ctrl E") {
                    self.export.open = true;
                }
                ui.separator();
                if menu(ui, "Keyboard shortcuts", "F1") {
                    self.keys_help = true;
                }
            });
            if icon(ui, ic::UNDO, "Undo  Ctrl Z", !self.undo.is_empty() || self.p != self.kept, false).clicked() {
                self.step_back();
            }
            if icon(ui, ic::REDO, "Redo  Ctrl Shift Z", !self.redo.is_empty(), false).clicked() {
                self.step_forward();
            }
            let w = ui.max_rect();
            let c = pos2(ctx.content_rect().center().x, w.center().y);
            let name = Rect::from_center_size(c, vec2(260.0, 26.0));
            ui.put(
                name,
                TextEdit::singleline(&mut self.p.name)
                    .horizontal_align(Align::Center)
                    .vertical_align(Align::Center)
                    .frame(Frame::NONE)
                    .font(FontId::proportional(13.0))
                    .id_salt("name"),
            );
            if self.path.is_some() && self.saved.as_ref() != Some(&self.p) {
                ui.painter().circle_filled(pos2(name.right() + 2.0, c.y), 2.5, DIM);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent(ui, "Export", ic::DOWNLOAD, true).clicked() {
                    self.export.open = true;
                }
                let stats = format!("{}×{}  {} fps", self.p.w, self.p.h, tidy(self.p.fps));
                ui.add_space(8.0);
                ui.label(RichText::new(stats).size(12.0).color(DIM));
            });
        });
    }

    fn shortcuts(&mut self, ctx: &Context) {
        if ctx.egui_wants_keyboard_input() || self.export.open {
            return;
        }
        let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        let (c, s, n) = (Modifiers::COMMAND, Modifiers::SHIFT, Modifiers::NONE);
        let f = 1.0 / self.p.fps;
        if hit(c | s, Key::Z) || hit(c, Key::Y) {
            self.step_forward();
        }
        if hit(c, Key::Z) {
            self.step_back();
        }
        if ctx.input(|i| {
            i.modifiers.command
                && i.modifiers.shift
                && (i.key_pressed(Key::V) || i.events.iter().any(|e| matches!(e, Event::Paste(_))))
        }) {
            self.paste_look();
            return;
        }
        if hit(c | s, Key::S) {
            let old = self.path.take();
            self.save(ctx);
            self.path = old;
        }
        if hit(c, Key::S) {
            self.save(ctx);
        }
        if hit(c, Key::O) {
            self.pick_project(ctx);
        }
        if hit(c, Key::I) {
            self.pick_media(ctx);
        }
        if hit(c, Key::E) {
            self.export.open = true;
        }
        if hit(c, Key::B) || hit(n, Key::S) {
            self.split();
        }
        if hit(c, Key::D) {
            self.copy();
            self.paste(true);
        }
        if hit(c, Key::A) {
            self.sel = self.p.tracks.iter().filter(|t| !t.locked).flat_map(|t| t.clips.iter().map(|c| c.id)).collect();
        }
        let (cp, cut, pa) = ctx.input(|i| {
            (
                i.events.contains(&Event::Copy),
                i.events.contains(&Event::Cut),
                i.events.iter().any(|e| matches!(e, Event::Paste(_))) || i.key_pressed(Key::V) && i.modifiers.command,
            )
        });
        if cp || cut {
            self.copy();
            if !self.clipboard.is_empty() {
                ctx.copy_text("Hardcut clip".into());
            }
        }
        if cut {
            self.delete();
        }
        if pa {
            self.paste(false);
        }
        if hit(n, Key::Space) {
            self.toggle();
        }
        if hit(n, Key::Delete) || hit(n, Key::Backspace) {
            self.delete();
        }
        if hit(n, Key::Q) {
            self.trim_to(true);
        }
        if hit(n, Key::W) {
            self.trim_to(false);
        }
        if hit(n, Key::N) {
            self.snap = !self.snap;
        }
        if hit(n, Key::F1) {
            self.keys_help = !self.keys_help;
        }
        if hit(n, Key::M) {
            let t = self.time();
            match self.p.markers.iter().position(|m| (m - t).abs() < f * 0.6) {
                Some(i) => {
                    self.p.markers.remove(i);
                }
                None => {
                    self.p.markers.push(t);
                    self.p.markers.sort_by(f64::total_cmp);
                }
            }
        }
        let t = self.time();
        let mut go = None;
        if hit(s, Key::ArrowLeft) {
            go = Some(t - f * 10.0);
        }
        if hit(s, Key::ArrowRight) {
            go = Some(t + f * 10.0);
        }
        if hit(n, Key::ArrowLeft) {
            go = Some(t - f);
        }
        if hit(n, Key::ArrowRight) {
            go = Some(t + f);
        }
        if hit(n, Key::Home) {
            go = Some(0.0);
        }
        if hit(n, Key::End) {
            go = Some(self.p.dur());
        }
        if hit(n, Key::ArrowUp) {
            go = self.edges().into_iter().rev().find(|e| *e < t - f * 0.5);
        }
        if hit(n, Key::ArrowDown) {
            go = self.edges().into_iter().find(|e| *e > t + f * 0.5);
        }
        if let Some(g) = go {
            self.player.pause();
            self.go(g);
        }
        if hit(n, Key::Plus) || hit(n, Key::Equals) {
            self.zoom(1.3);
        }
        if hit(n, Key::Minus) {
            self.zoom(1.0 / 1.3);
        }
        if hit(s, Key::F) || hit(n, Key::F) {
            self.fit = true;
        }
        if hit(n, Key::Escape) {
            self.sel.clear();
            self.sel_trans = None;
        }
    }
    pub fn toggle(&mut self) {
        if self.player.playing() {
            self.player.pause();
            let t = self.time();
            self.player.seek(t);
        } else if self.p.dur() > 0.0 {
            if self.time() >= self.p.dur() - 1.5 / self.p.fps {
                self.player.seek(0.0);
            }
            self.player.play();
        }
    }
    pub fn go(&mut self, t: f64) {
        let t = self.p.snap(t.clamp(0.0, self.p.dur().max(0.0)));
        self.player.seek(t + 1e-4 / self.p.fps);
    }

    fn toast_ui(&mut self, ctx: &Context) {
        let Some((s, t, bad)) = &self.toast else { return };
        let age = t.elapsed().as_secs_f32();
        let life = if *bad { 6.0 } else { 2.6 };
        if age > life {
            self.toast = None;
            return;
        }
        let a = ((life - age) * 4.0).min(1.0);
        Area::new(EId::new("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -26.0))
            .order(Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_opacity(a);
                Frame::NONE
                    .fill(RAISED)
                    .stroke(Stroke::new(1.0, if *bad { ACCENT } else { LINE }))
                    .corner_radius(7.0)
                    .inner_margin(Margin::symmetric(14, 9))
                    .show(ui, |ui| ui.label(RichText::new(s).size(13.0).color(TEXT)))
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
    }
    fn help_box(&mut self, ctx: &Context) {
        if !self.keys_help {
            return;
        }
        let rows = [
            ("Space", "Play or pause"),
            ("S  or  Ctrl B", "Split at the playhead"),
            ("Q  /  W", "Trim the start / end to the playhead"),
            ("Delete", "Delete"),
            ("Ctrl C  /  X  /  V", "Copy, cut, paste"),
            ("Ctrl Shift V", "Paste only the effects and position"),
            ("Ctrl D", "Duplicate"),
            ("← →", "One frame (Shift: ten)"),
            ("↑ ↓", "Previous / next cut"),
            ("Home  /  End", "Start / end"),
            ("M", "Add or remove a marker"),
            ("N", "Snapping on or off"),
            ("+  /  −", "Zoom the timeline (or Ctrl wheel)"),
            ("F", "Fit the whole edit"),
            ("Ctrl Z  /  Ctrl Shift Z", "Undo / redo"),
        ];
        let m = Modal::new(EId::new("help")).frame(dialog()).show(ctx, |ui| {
            ui.set_width(430.0);
            ui.label(RichText::new("Keyboard shortcuts").size(17.0).color(TEXT));
            ui.add_space(10.0);
            for (k, v) in rows {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(170.0, 22.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, k, FontId::monospace(12.0), DIM);
                    ui.label(RichText::new(v).size(13.0));
                });
            }
        });
        if m.should_close() {
            self.keys_help = false;
        }
    }
}

struct Window(App, u32);
impl eframe::App for Window {
    /// A bug in one frame should cost one step of the edit, not the whole session.
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.0.ui(ui))) {
            Ok(_) => self.1 = 0,
            Err(e) => {
                self.1 += 1;
                if self.1 > 8 {
                    std::panic::resume_unwind(e);
                }
                self.0.recover(ui.ctx(), self.1 > 2);
            }
        }
    }
}
/// Keeps what went wrong in a file, since there is no terminal to read it from.
fn log_panics(d: PathBuf) {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        old(i);
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("crash.log")) {
            let _ = writeln!(
                f,
                "{:?} {i}\n{}\n",
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t| t.as_secs()),
                std::backtrace::Backtrace::force_capture()
            );
        }
    }));
}
pub fn open(file: Option<PathBuf>) -> anyhow::Result<()> {
    log_panics(data_dir());
    std::thread::spawn(|| tidy_cache(20 << 30));
    let mut wo = egui_wgpu::WgpuConfiguration::default();
    if let egui_wgpu::WgpuSetup::CreateNew(n) = &mut wo.wgpu_setup {
        n.power_preference = wgpu::PowerPreference::HighPerformance;
        n.device_descriptor = Arc::new(|a| wgpu::DeviceDescriptor {
            label: Some("hardcut"),
            required_features: gpu::wanted_features(a),
            required_limits: gpu::wanted_limits(a),
            ..Default::default()
        });
    }
    let o = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Hardcut")
            .with_app_id("hardcut")
            .with_inner_size([1500.0, 900.0])
            .with_min_inner_size([1040.0, 640.0])
            .with_drag_and_drop(true),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: wo,
        ..Default::default()
    };
    eframe::run_native(
        "hardcut",
        o,
        Box::new(move |cc| {
            let r = cc.wgpu_render_state.as_ref().ok_or("no graphics card found")?;
            Ok(Box::new(Window(
                App::new(
                    &cc.egui_ctx,
                    (r.device.clone(), r.queue.clone(), r.renderer.clone()),
                    file,
                    false,
                    Some(data_dir()),
                ),
                0,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
