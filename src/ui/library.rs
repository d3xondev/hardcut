//! The left panel. Every card is drawn by the same engine that does the export.
use super::*;
use crate::presets::*;
/// Saved presets are numbered from here on.
pub const OWN: usize = 10_000;
use crate::{auto::STYLES, model::TextStyle};
const A: Id = u64::MAX - 1;
const B: Id = u64::MAX - 2;
pub fn sample() -> Project {
    let mut p = Project::default();
    let d = cache_dir();
    for (id, n, b) in [
        (A, "sample-a.jpg", &include_bytes!("../../assets/sample/a.jpg")[..]),
        (B, "sample-b.jpg", &include_bytes!("../../assets/sample/b.jpg")[..]),
    ] {
        let f = d.join(n);
        if std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0) != b.len() as u64 {
            let _ = std::fs::write(&f, b);
        }
        p.media.push(Media {
            id,
            path: f,
            name: n.into(),
            kind: MediaKind::Image,
            w: 640,
            h: 360,
            fps: 1.0,
            dur: 0.0,
            has_audio: false,
            ten_bit: false,
            full_range: true,
            bt601: true,
            beats: vec![],
        });
    }
    p
}
/// A tiny edit that shows one preset, how long it runs, and its most telling moment.
fn demo(base: &Project, tab: Tab, i: usize) -> (Project, f64, f64) {
    let mut p = base.clone();
    let id = u64::MAX / 2 + i as u64 * 4 + tab as u64 * 4000;
    let pic = |k: u64, m: Id, s: f64, d: f64| Clip::new(id + k, "", s, d, ClipKind::Media { media: m, offset: 0.0 });
    match tab {
        Tab::AnimIn | Tab::AnimIdle | Tab::AnimOut => {
            let idle = tab == Tab::AnimIdle;
            let anim = if idle { TEXT_IDLE[i].0 } else { TEXT_ENTER[i].0 };
            let whole = anim.starts_with("all_");
            let st = TextStyle {
                size: 0.40,
                tracking: -0.02,
                fill: [0.93; 3],
                fill2: [0.93; 3],
                glow_c: [1.0, 0.36, 0.2],
                ..Default::default()
            };
            let long = if idle { 2.6 } else { 1.7 };
            let mut d = TextDoc {
                blocks: vec![TextBlock {
                    text: if matches!(anim, "words" | "reveal" | "solo") { "one two".into() } else { "Text".into() },
                    style: st,
                    delay: 0.0,
                }],
                per: if matches!(anim, "words" | "reveal" | "solo") { Per::Word } else { Per::Char },
                enter: "none".into(),
                enter_dur: 0.65,
                stagger: if whole { 0.0 } else { 0.08 },
                idle: "none".into(),
                exit: "none".into(),
                exit_dur: 0.65,
                order: First::Forward,
                times: vec![],
            };
            if d.per == Per::Word {
                d.blocks[0].style.size = 0.24;
            }
            match tab {
                Tab::AnimIn => d.enter = anim.into(),
                Tab::AnimIdle => d.idle = anim.into(),
                _ => d.exit = anim.into(),
            }
            let mut t = Clip::new(id + 1, "", 0.0, if tab == Tab::AnimOut { 1.2 } else { long }, ClipKind::Text(d));
            t.tf.y.v = 0.0;
            p.tracks[0].clips.push(t);
            (
                p,
                long,
                match tab {
                    Tab::AnimIn => 0.24,
                    Tab::AnimIdle => 0.55,
                    _ => 0.85,
                },
            )
        }
        // three shots that show how a style cuts
        Tab::Auto => {
            let s = &STYLES[i];
            let mut at = 0.0;
            let lens = [0.75, 0.75, 0.75, 0.75];
            for (k, d) in lens.iter().enumerate() {
                let mut c = pic(k as u64, if k % 2 == 0 { A } else { B }, at, *d);
                if k > 0 && !s.trans.is_empty() && k != 2 {
                    let t = TRANSITIONS.iter().find(|t| t.name == s.trans[(k / 2) % s.trans.len()]).unwrap();
                    c.trans = Some(Transition { id: t.id.into(), dur: t.dur.min(0.5) });
                }
                p.tracks[0].clips.push(c);
                at += d;
            }
            p.add_track(TrackKind::Visual, 1);
            let put = |p: &mut Project, k: usize, n: &str, a: f64, d: f64| {
                if let Some(x) = EFFECTS.iter().chain(LOOKS).find(|x| x.name == n) {
                    let mut f = Clip::new(id + 900_000 + k as u64, "", a, d, ClipKind::Effect);
                    f.fx = build(x);
                    let t = if d > 2.0 { p.add_track(TrackKind::Visual, 2) } else { 1 };
                    p.tracks[t].clips.push(f);
                }
            };
            put(&mut p, 0, s.drop, 1.5, 0.74);
            if let Some(h) = s.hits.first() {
                put(&mut p, 1, h, 2.45, 0.55);
            }
            put(&mut p, 2, s.look, 0.0, 3.0);
            for (k, n) in s.over.iter().enumerate() {
                put(&mut p, 3 + k, n, 0.0, 3.0);
            }
            (p, 3.0, if s.ramp || s.name == "Glitch" { 1.58 } else { 0.5 })
        }
        Tab::Effects | Tab::Looks => {
            let x = if tab == Tab::Looks { &LOOKS[i] } else { &EFFECTS[i] };
            let d = x.dur.clamp(0.8, 3.0);
            p.tracks[0].clips.push(pic(0, A, 0.0, d + 0.35));
            let f = clip_of(x, id + 1, 0.0, x.dur);
            p.add_track(TrackKind::Visual, 1);
            p.tracks[1].clips.push(f);
            let still = match x.cat {
                "Kill" => {
                    if i % 2 == 0 {
                        x.kill * 0.8
                    } else {
                        x.kill + 0.07
                    }
                }
                "Clean" => {
                    if x.name.ends_with("to kill") {
                        d * 0.55
                    } else {
                        0.12
                    }
                }
                "Shake" => 0.05,
                "Impact" => 0.1,
                "Rhythm" => 0.06,
                "Glitch" => 0.05,
                _ => d * 0.3,
            };
            (p, d + 0.35, still)
        }
        Tab::Transitions => {
            let x = &TRANSITIONS[i];
            let d = x.dur;
            p.tracks[0].clips.push(pic(0, A, 0.0, d / 2.0 + 0.35));
            let mut b = pic(1, B, d / 2.0 + 0.35, d / 2.0 + 0.5);
            b.trans = Some(Transition { id: x.id.into(), dur: d });
            p.tracks[0].clips.push(b);
            (p, d + 0.85, 0.35 + d * if x.cat == "Camera" { 0.36 } else { 0.42 })
        }
        _ => {
            let x = &TEXTS[i];
            let (d, f) = (x.make)();
            p.tracks[0].clips.push(pic(0, A, 0.0, x.dur));
            p.tracks[0].clips[0].fx.push(make_fx("grade", &[-0.9], &[]));
            let mut t = Clip::new(id + 1, "", 0.0, x.dur, ClipKind::Text(d));
            t.fx = f.iter().map(|(a, b, c)| make_fx(a, b, c)).collect();
            p.add_track(TrackKind::Visual, 1);
            p.tracks[1].clips.push(t);
            (p, x.dur, x.dur * 0.55)
        }
    }
}
fn demo_own(base: &Project, own: &Own, tab: Tab, i: usize) -> Option<(Project, f64, f64)> {
    let mut p = base.clone();
    let id = u64::MAX / 2 + 900_000_000 + i as u64 * 4 + tab as u64 * 4000;
    let mut c = Clip::new(id, "", 0.0, 3.0, ClipKind::Media { media: A, offset: 0.0 });
    p.add_track(TrackKind::Visual, 1);
    if tab == Tab::Text {
        let x = own.text.get(i)?;
        c.dur = x.dur;
        c.fx.push(make_fx("grade", &[-0.9], &[]));
        let mut t = Clip::new(id + 1, "", 0.0, x.dur, ClipKind::Text(x.doc.clone()));
        t.fx = x.fx.clone();
        p.tracks[1].clips.push(t);
        p.tracks[0].clips.push(c);
        Some((p, x.dur, x.dur * 0.5))
    } else {
        let x = own.fx.get(i)?;
        let d = x.dur.clamp(0.6, 3.0);
        c.dur = d + 0.35;
        let mut f = Clip::new(id + 1, "", 0.0, x.dur, ClipKind::Effect);
        f.fx = x.fx.clone();
        f.kill = x.kill;
        p.tracks[1].clips.push(f);
        p.tracks[0].clips.push(c);
        Some((p, d + 0.35, 0.07))
    }
}
impl App {
    /// Small live cards for the text animations. Returns the one that was clicked.
    pub(super) fn anim_grid(&mut self, ui: &mut Ui, tab: Tab, now: &str) -> Option<&'static str> {
        let list = if tab == Tab::AnimIdle { TEXT_IDLE } else { TEXT_ENTER };
        let w = ui.available_width();
        let n = 3usize;
        let gap = 6.0;
        let cw = ((w - gap * (n as f32 - 1.0)) / n as f32).floor();
        let ch = (cw * 9.0 / 16.0).round();
        let (area, _) = ui.allocate_exact_size(vec2(w, list.len().div_ceil(n) as f32 * (ch + 21.0)), Sense::hover());
        let mut hit = None;
        let mut budget = 4;
        for (i, (id, name)) in list.iter().enumerate() {
            let q = Rect::from_min_size(
                area.min + vec2((i % n) as f32 * (cw + gap), (i / n) as f32 * (ch + 21.0)),
                vec2(cw, ch),
            );
            if !ui.is_rect_visible(q.expand(20.0)) {
                continue;
            }
            let s = ui
                .interact(q.with_max_y(q.bottom() + 17.0), ui.id().with(("anim", tab, i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let over = s.hovered();
            let on = *id == now;
            let hid = EId::new("anim-since");
            let t = ui.input(|x| x.time);
            let since = if over {
                let v: Option<(Tab, usize, f64)> = ui.data(|d| d.get_temp(hid));
                match v {
                    Some((a, b, s0)) if (a, b) == (tab, i) => Some(t - s0),
                    _ => {
                        ui.data_mut(|d| d.insert_temp(hid, (tab, i, t)));
                        Some(0.0)
                    }
                }
            } else {
                None
            };
            if over {
                ui.ctx().request_repaint();
            }
            if *id == "none" {
                ui.painter().rect_filled(q, 5.0, Color32::from_gray(14));
                ui.painter().text(q.center(), Align2::CENTER_CENTER, "None", FontId::proportional(12.0), DIM);
            } else {
                match self.card_picture(tab, i, since, &mut budget) {
                    Some(id) => Image::from_texture((id, q.size())).corner_radius(5.0).paint_at(ui, q),
                    None => {
                        ui.painter().rect_filled(q, 5.0, RAISED);
                        ui.ctx().request_repaint();
                    }
                }
            }
            if on || over {
                ui.painter().rect_stroke(q, 5.0, Stroke::new(1.5, if on { ACCENT } else { TEXT }), StrokeKind::Inside);
            }
            ui.painter().with_clip_rect(q.expand2(vec2(0.0, 20.0)).intersect(ui.clip_rect())).text(
                q.left_bottom() + vec2(1.0, 3.0),
                Align2::LEFT_TOP,
                *name,
                FontId::proportional(10.5),
                if on || over { TEXT } else { DIM },
            );
            if s.clicked() {
                hit = Some(*id);
            }
        }
        hit
    }
    fn card_picture(&mut self, tab: Tab, i: usize, over: Option<f64>, budget: &mut i32) -> Option<TextureId> {
        let key = (tab, i);
        let (w, h) = (256u32, 144u32);
        if !self.cards.contains_key(&key) {
            let tex = self.eng.g.dev.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let id = self.rd.write().register_native_texture(
                &self.eng.g.dev,
                &tex.create_view(&Default::default()),
                wgpu::FilterMode::Linear,
            );
            self.cards.insert(key, Card { tex, id, live: false, ready: false });
        }
        let c = &self.cards[&key];
        let need = over.is_some() || c.live || !c.ready;
        if need && (over.is_some() || *budget > 0) {
            for m in &self.sample.media {
                self.eng.pool.image(m, true)?;
            }
            let (p, len, still) =
                if i >= OWN { demo_own(&self.sample, &self.own, tab, i - OWN)? } else { demo(&self.sample, tab, i) };
            let t = over.map_or(still, |t| t % len);
            *budget -= 1;
            self.eng.mode = Mode::Play;
            let x = self.eng.render(&p, t, w, h);
            let c = &self.cards[&key];
            self.eng.present(
                &x,
                &c.tex.create_view(&Default::default()),
                wgpu::TextureFormat::Rgba8Unorm,
                w,
                h,
                0.0,
                255.0,
                false,
            );
            self.eng.g.recycle(x);
            let c = self.cards.get_mut(&key).unwrap();
            c.live = over.is_some();
            c.ready = true;
        }
        let c = &self.cards[&key];
        c.ready.then_some(c.id)
    }
    pub(super) fn library(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let all = [
            (Tab::Media, ic::FILM, "Media"),
            (Tab::Audio, ic::MUSIC, "Audio"),
            (Tab::Auto, ic::ZAP, "Auto"),
            (Tab::Text, ic::TYPE, "Text"),
            (Tab::Effects, ic::SPARKLES, "Effects"),
            (Tab::Transitions, ic::BLEND, "Transitions"),
            (Tab::Looks, ic::PALETTE, "Looks"),
        ];
        let w = r.width() / 7.0;
        for (i, (t, ico, n)) in all.iter().enumerate() {
            let q = Rect::from_min_size(r.min + vec2(w * i as f32, 0.0), vec2(w, 54.0));
            let s = ui.interact(q, ui.id().with(n), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let on = self.tab == *t;
            let c = if on {
                ACCENT
            } else if s.hovered() {
                TEXT
            } else {
                DIM
            };
            ui.painter().text(q.center() - vec2(0.0, 8.0), Align2::CENTER_CENTER, ico, icons(17.0), c);
            ui.painter().text(
                q.center() + vec2(0.0, 13.0),
                Align2::CENTER_CENTER,
                n,
                FontId::proportional(11.5),
                if on { TEXT } else { c },
            );
            if s.clicked() {
                self.tab = *t;
                self.find.clear();
            }
        }
        ui.painter().hline(r.x_range(), r.top() + 54.0, Stroke::new(1.0, Color32::from_gray(33)));
        let body = Rect::from_min_max(r.min + vec2(0.0, 55.0), r.max);
        let mut u = ui.new_child(UiBuilder::new().max_rect(body).id_salt(self.tab));
        if matches!(self.tab, Tab::Media | Tab::Audio) { self.media_tab(&mut u) } else { self.preset_tab(&mut u) }
    }
    fn preset_tab(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let tab = self.tab;
        let mut cats: Vec<&str> = match tab {
            Tab::Effects => EFFECT_CATS,
            Tab::Transitions => TRANS_CATS,
            Tab::Text => TEXT_CATS,
            _ => &[],
        }
        .to_vec();
        if matches!(tab, Tab::Effects | Tab::Text) {
            cats.push("Mine");
        }
        let own: Vec<String> = match tab {
            Tab::Effects => self.own.fx.iter().map(|x| x.name.clone()).collect(),
            Tab::Text => self.own.text.iter().map(|x| x.name.clone()).collect(),
            _ => vec![],
        };
        let mut names: Vec<(&str, &str)> = match tab {
            Tab::Auto => STYLES.iter().map(|x| (x.name, "Style")).collect(),
            Tab::Effects => EFFECTS.iter().map(|x| (x.name, x.cat)).collect(),
            Tab::Looks => LOOKS.iter().map(|x| (x.name, x.cat)).collect(),
            Tab::Transitions => TRANSITIONS.iter().map(|x| (x.name, x.cat)).collect(),
            _ => TEXTS.iter().map(|x| (x.name, x.cat)).collect(),
        };
        let stock = names.len();
        names.extend(own.iter().map(|n| (n.as_str(), "Mine")));
        let side = if cats.is_empty() { 0.0 } else { 96.0 };
        let mut now = *self.cat.get(&tab).unwrap_or(&0);
        if side > 0.0 {
            for i in 0..=cats.len() {
                let q = Rect::from_min_size(r.min + vec2(8.0, 9.0 + i as f32 * 29.0), vec2(side - 12.0, 27.0));
                let s =
                    ui.interact(q, ui.id().with(("cat", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let on = now == i && self.find.is_empty();
                if on {
                    ui.painter().rect_filled(q, 5.0, HOVER);
                }
                ui.painter().text(
                    q.left_center() + vec2(9.0, 0.0),
                    Align2::LEFT_CENTER,
                    if i == 0 { "All" } else { cats[i - 1] },
                    FontId::proportional(12.5),
                    if on || s.hovered() { TEXT } else { DIM },
                );
                if s.clicked() {
                    now = i;
                    self.cat.insert(tab, i);
                    self.find.clear();
                }
            }
            ui.painter().vline(r.left() + side, r.y_range(), Stroke::new(1.0, Color32::from_gray(33)));
        }
        let g = Rect::from_min_max(r.min + vec2(side + 10.0, 9.0), r.max - vec2(4.0, 0.0));
        let mut u = ui.new_child(UiBuilder::new().max_rect(g));
        if tab == Tab::Auto {
            u.set_width(u.available_width() - 10.0);
            u.add_space(3.0);
            u.label(RichText::new("Edit it for me").font(medium(14.0)));
            hint(
                &mut u,
                "Import clips and a song, then pick a style. It finds the drop, \
 puts your loudest moments on the beat, and leaves you a normal timeline.",
            );
            u.add_space(4.0);
            let mut l = self.auto_len;
            if choose(&mut u, &mut l, &[(12, "12 s"), (20, "20 s"), (30, "30 s"), (60, "60 s"), (0, "Whole song")]) {
                self.auto_len = l;
            }
            u.add_space(6.0);
        } else {
            u.horizontal(|ui| {
                let (q, _) = ui.allocate_exact_size(vec2(16.0, 26.0), Sense::hover());
                ui.painter().text(q.center(), Align2::CENTER_CENTER, ic::SEARCH, icons(13.0), FAINT);
                ui.add(
                    TextEdit::singleline(&mut self.find)
                        .hint_text(format!(
                            "Search {} {}",
                            names.len(),
                            match tab {
                                Tab::Effects => "effects",
                                Tab::Transitions => "transitions",
                                Tab::Text => "text templates",
                                _ => "looks",
                            }
                        ))
                        .desired_width(ui.available_width() - 14.0)
                        .frame(Frame::NONE),
                );
            });
            u.add_space(3.0);
        }
        let q = self.find.to_lowercase();
        let show: Vec<usize> = (0..names.len())
            .filter(|&i| {
                if q.is_empty() {
                    now == 0 || cats.is_empty() || names[i].1 == cats[now - 1]
                } else {
                    names[i].0.to_lowercase().contains(&q) || names[i].1.to_lowercase().contains(&q)
                }
            })
            .collect();
        ScrollArea::vertical().id_salt((tab, now)).auto_shrink(false).show(&mut u, |ui| {
            let w = ui.available_width() - 10.0;
            let n = (w / 128.0).floor().max(2.0);
            let gap = 8.0;
            let cw = ((w - gap * (n - 1.0)) / n).floor();
            let ch = (cw * 9.0 / 16.0).round();
            let mut budget = 5;
            let rows = show.len().div_ceil(n as usize);
            let (area, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (ch + 28.0) + 10.0), Sense::hover());
            for (k, &ni) in show.iter().enumerate() {
                let i = if ni >= stock { OWN + ni - stock } else { ni };
                let q = Rect::from_min_size(
                    area.min + vec2((k % n as usize) as f32 * (cw + gap), (k / n as usize) as f32 * (ch + 28.0)),
                    vec2(cw, ch),
                );
                if !ui.is_rect_visible(q.expand(20.0)) {
                    continue;
                }
                let it = match tab {
                    Tab::Effects if i >= OWN => Item::OwnFx(i - OWN),
                    Tab::Text if i >= OWN => Item::OwnText(i - OWN),
                    Tab::Auto => Item::Auto(i),
                    Tab::Effects => Item::Effect(i),
                    Tab::Looks => Item::Look(i),
                    Tab::Transitions => Item::Trans(i),
                    _ => Item::Text(i),
                };
                let s = ui
                    .interact(q.with_max_y(q.bottom() + 22.0), ui.id().with(("card", i)), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let over = s.hovered() && !s.dragged();
                let hid = EId::new("hover-since");
                let t = ui.input(|x| x.time);
                let since = if over {
                    let v: Option<(Tab, usize, f64)> = ui.data(|d| d.get_temp(hid));
                    match v {
                        Some((a, b, s0)) if (a, b) == (tab, i) => Some(t - s0),
                        _ => {
                            ui.data_mut(|d| d.insert_temp(hid, (tab, i, t)));
                            Some(0.0)
                        }
                    }
                } else {
                    None
                };
                if over {
                    ui.ctx().request_repaint();
                }
                match self.card_picture(tab, i, since, &mut budget) {
                    Some(id) => Image::from_texture((id, q.size())).corner_radius(5.0).paint_at(ui, q),
                    None => {
                        ui.painter().rect_filled(q, 5.0, RAISED);
                        ui.ctx().request_repaint();
                    }
                }
                if over {
                    ui.painter().rect_stroke(q, 5.0, Stroke::new(1.5, TEXT), StrokeKind::Inside);
                }
                ui.painter().with_clip_rect(q.expand2(vec2(0.0, 24.0)).intersect(ui.clip_rect())).text(
                    q.left_bottom() + vec2(1.0, 5.0),
                    Align2::LEFT_TOP,
                    names[ni].0,
                    FontId::proportional(12.0),
                    if over { TEXT } else { Color32::from_gray(188) },
                );
                let plus = Rect::from_min_size(q.right_bottom() - vec2(27.0, 27.0), vec2(22.0, 22.0));
                if s.contains_pointer() {
                    let p = ui
                        .interact(plus, ui.id().with(("plus", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    ui.painter().circle_filled(plus.center(), 11.0, ACCENT);
                    ui.painter().text(plus.center(), Align2::CENTER_CENTER, ic::PLUS, icons(14.0), Color32::WHITE);
                    if p.on_hover_text(if tab == Tab::Auto { "Make this edit" } else { "Add at the playhead" })
                        .clicked()
                    {
                        self.add(it);
                    }
                }
                if twice(&s) || tab == Tab::Auto && s.clicked() {
                    self.add(it);
                }
                if tab == Tab::Auto {
                    s.on_hover_text(STYLES[i].about);
                    continue;
                }
                s.dnd_set_drag_payload(it);
                s.context_menu(|ui| {
                    ui.set_min_width(170.0);
                    if i >= OWN && menu(ui, "Delete this preset", "") {
                        match tab {
                            Tab::Text => {
                                self.own.text.remove(i - OWN);
                            }
                            _ => {
                                self.own.fx.remove(i - OWN);
                            }
                        }
                        self.keep_own();
                        return;
                    }
                    if menu(ui, "Add at the playhead", "") {
                        self.add(it);
                    }
                    if let Item::Effect(_) | Item::Look(_) | Item::OwnFx(_) = it
                        && let Some(&id) = self.sel.first()
                        && menu(ui, "Add to the selected clip", "")
                    {
                        self.give(id, it);
                    }
                });
            }
            if show.is_empty() {
                ui.add_space(20.0);
                hint(
                    ui,
                    if self.find.is_empty() {
                        "Nothing here yet. Select a clip and press Save as preset on the right."
                    } else {
                        "Nothing matches that search."
                    },
                );
            }
        });
    }
    fn media_tab(&mut self, ui: &mut Ui) {
        let r = ui.max_rect().shrink2(vec2(10.0, 9.0));
        let ctx = ui.ctx().clone();
        let mut u = ui.new_child(UiBuilder::new().max_rect(r));
        let sound = self.tab == Tab::Audio;
        let list: Vec<Media> = self.p.media.iter().filter(|m| (m.kind == MediaKind::Audio) == sound).cloned().collect();
        if list.is_empty() {
            let s = u.interact(r, u.id().with("drop"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let b = r.shrink(2.0);
            let c = if s.hovered() { FAINT } else { LINE };
            u.painter().rect_filled(b, 8.0, Color32::from_gray(18));
            u.painter().rect_stroke(b, 8.0, Stroke::new(1.0, c), StrokeKind::Inside);
            let m = b.center() - vec2(0.0, 24.0);
            u.painter().circle_filled(m, 21.0, ACCENT);
            u.painter().text(m, Align2::CENTER_CENTER, ic::PLUS, icons(21.0), Color32::WHITE);
            u.painter().text(
                m + vec2(0.0, 40.0),
                Align2::CENTER_CENTER,
                if sound { "Import a song" } else { "Import clips" },
                medium(14.0),
                TEXT,
            );
            u.painter().text(
                m + vec2(0.0, 60.0),
                Align2::CENTER_CENTER,
                if sound {
                    "Beats are found for you, and cuts snap to them"
                } else {
                    "or drop video, pictures and music anywhere"
                },
                FontId::proportional(12.0),
                DIM,
            );
            if s.clicked() {
                self.pick_media(&ctx);
            }
            return;
        }
        u.horizontal(|ui| {
            if ui.add(Button::new(RichText::new("Import").size(13.0)).min_size(vec2(86.0, 27.0))).clicked() {
                self.pick_media(&ctx);
            }
            hint(ui, &format!("{} file{}", list.len(), if list.len() == 1 { "" } else { "s" }));
        });
        u.add_space(4.0);
        let used: Vec<Id> = self.p.tracks.iter().flat_map(|t| t.clips.iter().filter_map(|c| c.media())).collect();
        ScrollArea::vertical().id_salt(("m", sound)).auto_shrink(false).show(&mut u, |ui| {
            let w = ui.available_width() - 8.0;
            let n = if sound { 1.0 } else { (w / 122.0).floor().max(2.0) };
            let gap = 8.0;
            let cw = ((w - gap * (n - 1.0)) / n).floor();
            let ch = if sound { 52.0 } else { (cw * 9.0 / 16.0).round() };
            let lab = if sound { 6.0 } else { 26.0 };
            let rows = list.len().div_ceil(n as usize);
            let (area, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (ch + lab)), Sense::hover());
            for (k, m) in list.iter().enumerate() {
                let q = Rect::from_min_size(
                    area.min + vec2((k % n as usize) as f32 * (cw + gap), (k / n as usize) as f32 * (ch + lab)),
                    vec2(cw, ch),
                );
                if !ui.is_rect_visible(q) {
                    continue;
                }
                let s = ui
                    .interact(q, ui.id().with(m.id), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let over = s.contains_pointer();
                let p = ui.painter().with_clip_rect(q.expand2(vec2(1.0, 24.0)).intersect(ui.clip_rect()));
                p.rect_filled(q, 5.0, RAISED);
                if sound {
                    let a = q.shrink2(vec2(10.0, 6.0));
                    p.text(a.left_top(), Align2::LEFT_TOP, &m.name, FontId::proportional(12.0), TEXT);
                    p.text(
                        a.right_top(),
                        Align2::RIGHT_TOP,
                        stamp(m.dur, 100.0).get(..5).unwrap_or(""),
                        FontId::monospace(11.0),
                        DIM,
                    );
                    let wv = a.with_min_y(a.top() + 18.0);
                    if let Some(s) = self.pool.loaded_sound(m.id) {
                        let n = s.peaks.len().max(1);
                        let c = (wv.width() / 3.0) as usize;
                        for i in 0..c {
                            let (x, y) = (i * n / c, ((i + 1) * n / c).max(i * n / c + 1));
                            let v = s.peaks[x..y.min(n)].iter().fold(0f32, |a, b| a.max(*b)).min(1.0);
                            p.vline(
                                wv.left() + i as f32 * 3.0 + 1.0,
                                Rangef::point(wv.center().y).expand(0.8 + v * wv.height() * 0.48),
                                Stroke::new(1.6, Color32::from_rgb(92, 160, 124)),
                            );
                        }
                    } else {
                        p.text(
                            wv.left_center(),
                            Align2::LEFT_CENTER,
                            "Listening for beats",
                            FontId::proportional(11.5),
                            DIM,
                        );
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
                    }
                } else {
                    let at = if over && let Some(x) = ui.input(|i| i.pointer.hover_pos()) {
                        ((x.x - q.left()) / q.width()).clamp(0.0, 1.0) as f64 * m.dur
                    } else {
                        m.dur * 0.3
                    };
                    if let Some(t) = self.thumb(ui.ctx(), m, at, 0.25) {
                        let a = m.w as f32 / m.h as f32;
                        let z = q.width() / q.height();
                        let uv = if a > z {
                            let k = z / a / 2.0;
                            Rect::from_min_max(pos2(0.5 - k, 0.0), pos2(0.5 + k, 1.0))
                        } else {
                            let k = a / z / 2.0;
                            Rect::from_min_max(pos2(0.0, 0.5 - k), pos2(1.0, 0.5 + k))
                        };
                        Image::from_texture((t, q.size())).uv(uv).corner_radius(5.0).paint_at(ui, q);
                    }
                    if m.kind == MediaKind::Video {
                        let t = p.layout_no_wrap(
                            stamp(m.dur, 100.0).get(..5).unwrap_or("").into(),
                            FontId::monospace(10.5),
                            TEXT,
                        );
                        let b = Rect::from_min_size(q.left_bottom() + vec2(5.0, -20.0), t.size() + vec2(8.0, 3.0));
                        p.rect_filled(b, 3.0, Color32::from_black_alpha(165));
                        p.galley(b.min + vec2(4.0, 1.5), t, TEXT);
                        if let Some(x) = self.pool.proxy(m)
                            && x.progress() < 1.0
                        {
                            let b = q.with_min_y(q.bottom() - 3.0);
                            p.rect_filled(b.with_max_x(q.left() + q.width() * x.progress()), 0.0, ACCENT);
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                        }
                    }
                    if used.contains(&m.id) {
                        let b = Rect::from_min_size(q.left_top() + vec2(5.0, 5.0), vec2(38.0, 16.0));
                        p.rect_filled(b, 3.0, Color32::from_black_alpha(165));
                        p.text(b.center(), Align2::CENTER_CENTER, "Used", FontId::proportional(10.5), TEXT);
                    }
                    let g =
                        p.layout(m.name.clone(), FontId::proportional(11.5), Color32::from_gray(188), f32::INFINITY);
                    p.with_clip_rect(Rect::from_min_size(q.left_bottom(), vec2(cw, 24.0)).intersect(ui.clip_rect()))
                        .galley(q.left_bottom() + vec2(1.0, 5.0), g, TEXT);
                }
                if over {
                    ui.painter().rect_stroke(q, 5.0, Stroke::new(1.5, TEXT), StrokeKind::Inside);
                    let plus = Rect::from_min_size(q.right_bottom() - vec2(27.0, 27.0), vec2(22.0, 22.0));
                    let b = ui.interact(plus, ui.id().with(("plus", m.id)), Sense::click());
                    ui.painter().circle_filled(plus.center(), 11.0, ACCENT);
                    ui.painter().text(plus.center(), Align2::CENTER_CENTER, ic::PLUS, icons(14.0), Color32::WHITE);
                    if b.on_hover_text("Add to the timeline").clicked() {
                        self.add(Item::Media(m.id));
                    }
                }
                if twice(&s) {
                    self.add(Item::Media(m.id));
                }
                s.dnd_set_drag_payload(Item::Media(m.id));
                s.context_menu(|ui| {
                    ui.set_min_width(180.0);
                    if menu(ui, "Add to the timeline", "") {
                        self.add(Item::Media(m.id));
                    }
                    if !used.contains(&m.id) && menu(ui, "Remove from project", "") {
                        self.p.media.retain(|x| x.id != m.id);
                    }
                });
            }
        });
    }
    /// A small picture from a clip, loaded a few at a time.
    pub(super) fn thumb(&mut self, ctx: &Context, m: &Media, t: f64, step: f64) -> Option<TextureId> {
        let q =
            if m.kind == MediaKind::Image { 0 } else { ((t.clamp(0.0, m.dur) / step).floor() * step * 1000.0) as i64 };
        let key = (m.id, q);
        if let Some(x) = self.thumbs.get(&key) {
            return x.as_ref().map(|x| x.id());
        }
        let bid = EId::new("thumb-budget");
        let fr = ctx.cumulative_pass_nr();
        let (f, n): (u64, u32) = ctx.data(|d| d.get_temp(bid)).unwrap_or((0, 0));
        let n = if f == fr { n } else { 0 };
        if n >= 5 {
            ctx.request_repaint();
            return None;
        }
        let f = if m.kind == MediaKind::Image {
            self.pool.image(m, false)
        } else {
            self.pool.proxy(m).and_then(|p| p.read((q as f64 / 1000.0 * m.fps) as i64)).map(Arc::new)
        };
        let Some(f) = f else {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
            return None;
        };
        ctx.data_mut(|d| d.insert_temp(bid, (fr, n + 1)));
        let Pixels::Rgba(d) = &f.px else { return None };
        let (w, h) = (160usize, (160 * f.h / f.w.max(1)).clamp(1, 320) as usize);
        let mut px = Vec::with_capacity(w * h);
        let (sx, sy) = (f.w as usize, f.h as usize);
        for y in 0..h {
            let (y0, y1) = (y * sy / h, ((y + 1) * sy / h).max(y * sy / h + 1));
            for x in 0..w {
                let (x0, x1) = (x * sx / w, ((x + 1) * sx / w).max(x * sx / w + 1));
                let mut s = [0u32; 3];
                let mut n = 0;
                for v in (y0..y1.min(sy)).step_by(2) {
                    for u in x0..x1.min(sx) {
                        let i = (v * sx + u) * 4;
                        for k in 0..3 {
                            s[k] += d[i + k] as u32;
                        }
                        n += 1;
                    }
                }
                let n = n.max(1);
                px.push(Color32::from_rgb((s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8));
            }
        }
        let t = ctx.load_texture("thumb", ColorImage::new([w, h], px), TextureOptions::LINEAR);
        if self.thumbs.len() > 900 {
            self.thumbs.clear();
        }
        let id = t.id();
        self.thumbs.insert(key, Some(t));
        Some(id)
    }
    /// The card that follows the pointer while something is dragged out of the library.
    pub(super) fn ghost(&mut self, ctx: &Context) {
        let Some(it) = DragAndDrop::payload::<Item>(ctx) else { return };
        let Some(p) = ctx.pointer_interact_pos() else { return };
        let id = match *it {
            Item::Effect(i) => self.card_picture(Tab::Effects, i, None, &mut 1),
            Item::Look(i) => self.card_picture(Tab::Looks, i, None, &mut 1),
            Item::Trans(i) => self.card_picture(Tab::Transitions, i, None, &mut 1),
            Item::Text(i) => self.card_picture(Tab::Text, i, None, &mut 1),
            Item::OwnFx(i) => self.card_picture(Tab::Effects, OWN + i, None, &mut 1),
            Item::OwnText(i) => self.card_picture(Tab::Text, OWN + i, None, &mut 1),
            Item::Auto(_) => None,
            Item::Media(m) => self
                .p
                .media(m)
                .cloned()
                .filter(|m| m.kind != MediaKind::Audio)
                .and_then(|m| self.thumb(ctx, &m, m.dur * 0.3, 0.25)),
        };
        let pt = ctx.layer_painter(LayerId::new(Order::Tooltip, EId::new("ghost")));
        let r = Rect::from_min_size(p + vec2(12.0, 10.0), vec2(112.0, 63.0));
        if let Some(id) = id {
            pt.image(id, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::from_white_alpha(225));
        } else {
            pt.rect_filled(r, 4.0, SOUND);
        }
        pt.rect_stroke(r, 2.0, Stroke::new(1.5, TEXT), StrokeKind::Outside);
    }
}
