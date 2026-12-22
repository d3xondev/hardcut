//! The right panel: settings for whatever is selected.
use super::*;
use crate::{presets::*, text::BUNDLED};
impl App {
    pub(super) fn inspector(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let mut u = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(14.0, 6.0))));
        let ui = &mut u;
        if let Some(id) = self.sel_trans {
            self.trans_side(ui, id);
            return;
        }
        let Some(id) = self.sel.first().copied().filter(|i| self.p.clip(*i).is_some()) else {
            self.project_side(ui);
            return;
        };
        if self.sel.len() > 1 {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{} clips selected", self.sel.len())).font(medium(14.0)));
            hint(ui, "Move, copy or delete them together on the timeline.");
            ui.add_space(8.0);
            if ui.button("Delete them").clicked() {
                self.delete();
            }
            return;
        }
        let Some((k, i)) = self.p.find(id) else { return };
        let audio = self.p.tracks[k].kind == TrackKind::Audio;
        let mut c = self.p.tracks[k].clips[i].clone();
        let locked = self.p.tracks[k].locked;
        let m = c.media().and_then(|m| self.p.media(m)).cloned();
        let has_sound = m.as_ref().is_some_and(|m| m.has_audio);
        let still = m.as_ref().is_some_and(|m| m.kind == MediaKind::Image);
        let all: Vec<(Side, &str)> = match &c.kind {
            ClipKind::Effect => vec![(Side::Effects, "Effects")],
            ClipKind::Text(_) => vec![
                (Side::Text, "Text"),
                (Side::Animate, "Animation"),
                (Side::Video, "Position"),
                (Side::Effects, "Effects"),
            ],
            _ if audio => vec![(Side::Audio, "Sound"), (Side::Speed, "Speed")],
            _ => {
                let mut v = vec![(Side::Video, "Video")];
                if !still {
                    v.push((Side::Speed, "Speed"));
                }
                v.push((Side::Animate, "Motion"));
                v.push((Side::Effects, "Effects"));
                if has_sound {
                    v.push((Side::Audio, "Sound"));
                }
                v
            }
        };
        if !all.iter().any(|a| a.0 == self.side) {
            self.side = all[0].0;
        }
        tabs(ui, &mut self.side, &all);
        let y = ui.cursor().top() - 6.0;
        ui.painter().hline(r.x_range(), y, Stroke::new(1.0, Color32::from_gray(33)));
        let lt = self.time() - c.start;
        let len = c.dur;
        let mut retime: Option<Speed> = None;
        let mut own = false;
        let mut beat = false;
        ui.add_space(2.0);
        ui.add_enabled_ui(!locked, |ui| {
            ScrollArea::vertical().id_salt((id, self.side as u8)).auto_shrink(false).show(ui, |ui| {
                ui.set_width(ui.available_width() - 6.0);
                ui.spacing_mut().item_spacing.y = 5.0;
                match self.side {
                    Side::Video => {
                        head(ui, "Place");
                        let t = &mut c.tf;
                        let asp = self.p.w as f32 / self.p.h as f32;
                        prop(ui, "Scale", &mut t.scale, lt, len, 0.0, 4.0, "%", 100.0, 1.0);
                        prop(ui, "Across", &mut t.x, lt, len, -asp, asp, "", 100.0, 0.0);
                        prop(ui, "Down", &mut t.y, lt, len, -1.0, 1.0, "", 100.0, 0.0);
                        prop(ui, "Rotate", &mut t.rot, lt, len, -180.0, 180.0, "°", 1.0, 0.0);
                        head(ui, "Tilt in 3D");
                        prop(ui, "Tilt", &mut t.rx, lt, len, -85.0, 85.0, "°", 1.0, 0.0);
                        prop(ui, "Turn", &mut t.ry, lt, len, -85.0, 85.0, "°", 1.0, 0.0);
                        head(ui, "Blend");
                        prop(ui, "Opacity", &mut t.opacity, lt, len, 0.0, 1.0, "%", 100.0, 1.0);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(88.0, 24.0), Sense::hover());
                            ui.painter().text(
                                r.left_center(),
                                Align2::LEFT_CENTER,
                                "Mode",
                                FontId::proportional(12.0),
                                DIM,
                            );
                            ComboBox::from_id_salt("blend")
                                .width(ui.available_width() - 4.0)
                                .selected_text(format!("{:?}", c.blend).replace("SoftLight", "Soft light"))
                                .show_ui(ui, |ui| {
                                    for b in Blend::ALL {
                                        ui.selectable_value(
                                            &mut c.blend,
                                            b,
                                            format!("{b:?}").replace("SoftLight", "Soft light"),
                                        );
                                    }
                                });
                        });
                        if m.is_some() {
                            let mut f = if c.fill {
                                0
                            } else if c.backdrop {
                                2
                            } else {
                                1
                            };
                            ui.add_space(6.0);
                            if choose(ui, &mut f, &[(0, "Fill"), (1, "Show all"), (2, "Blurred edges")]) {
                                c.fill = f == 0;
                                c.backdrop = f == 2;
                            }
                            head(ui, "Edges");
                            slide(ui, "Round corners", &mut c.round, 0.0, 0.5, "", 200.0, 0.0);
                            slide(ui, "Shadow", &mut c.shadow, 0.0, 1.0, "%", 100.0, 0.0);
                        }
                        ui.add_space(6.0);
                        if ui.button("Reset").clicked() {
                            let y = c.tf.y.v;
                            c.tf = Transform::default();
                            if matches!(c.kind, ClipKind::Text(_)) {
                                c.tf.y.v = if home_y(&c.name) != 0.0 { home_y(&c.name) } else { y * 0.0 };
                            }
                        }
                    }
                    Side::Speed => {
                        head(ui, "Constant");
                        let con = c.speed.is_constant();
                        let mut v = c.speed.mean() as f32;
                        let mut l = v.log2();
                        let y0 = ui.cursor().top();
                        let moved = slide(ui, "Speed", &mut l, -4.0, 4.0, "", 1.0, 0.0);
                        let nr = Rect::from_min_size(
                            pos2(ui.max_rect().left() + ui.available_width() - 58.0, y0),
                            vec2(58.0, 24.0),
                        );
                        ui.painter().rect_filled(nr, 5.0, PANEL);
                        let typed = ui
                            .put(
                                nr,
                                DragValue::new(&mut v).speed(0.01).range(0.06..=16.0).suffix("×").fixed_decimals(2),
                            )
                            .changed();
                        if moved || typed {
                            if !typed {
                                v = 2f32.powf(l);
                            }
                            retime = Some(Speed { points: vec![(0.0, v), (1.0, v)], reverse: c.speed.reverse });
                        }
                        ui.horizontal(|ui| {
                            for s in [0.25f32, 0.5, 1.0, 2.0, 4.0] {
                                let on = con && (v - s).abs() < 0.01;
                                if ui
                                    .add(
                                        Button::new(RichText::new(format!("{}×", tidy(s as f64))).size(12.0))
                                            .fill(if on { ACCENT } else { RAISED }),
                                    )
                                    .clicked()
                                {
                                    retime = Some(Speed { points: vec![(0.0, s), (1.0, s)], reverse: c.speed.reverse });
                                }
                            }
                        });
                        let mut rev = c.speed.reverse;
                        if ui.checkbox(&mut rev, "Play backwards").changed() {
                            c.speed.reverse = rev;
                        }
                        head(ui, "Ramp");
                        if let Some(p) = curve(ui, &c.speed, (lt / len) as f32) {
                            retime = Some(Speed { points: p, reverse: c.speed.reverse });
                        }
                        hint(
                            ui,
                            "Drag points. Double-click adds one, \
 right-click removes it.",
                        );
                        ui.add_space(2.0);
                        let w = (ui.available_width() - 8.0) / 2.0;
                        Grid::new("ramps").num_columns(2).spacing(vec2(8.0, 8.0)).show(ui, |ui| {
                            for (i, (n, p)) in SPEEDS.iter().enumerate() {
                                let (r, s) = ui.allocate_exact_size(vec2(w, 54.0), Sense::click());
                                let on = c.speed.points.as_slice() == *p;
                                ui.painter().rect_filled(r, 5.0, if s.hovered() { HOVER } else { RAISED });
                                if on {
                                    ui.painter().rect_stroke(r, 5.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
                                }
                                let g = r.shrink2(vec2(9.0, 8.0)).with_max_y(r.bottom() - 21.0);
                                ui.painter().add(Shape::line(
                                    p.iter()
                                        .map(|q| pos2(g.left() + q.0 * g.width(), g.bottom() - level(q.1) * g.height()))
                                        .collect(),
                                    Stroke::new(1.6, Color32::from_rgb(255, 208, 92)),
                                ));
                                ui.painter().text(
                                    r.left_bottom() + vec2(9.0, -5.0),
                                    Align2::LEFT_BOTTOM,
                                    *n,
                                    FontId::proportional(11.5),
                                    TEXT,
                                );
                                if s.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    retime = Some(Speed { points: p.to_vec(), reverse: c.speed.reverse });
                                }
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                        if !audio {
                            ui.add_space(6.0);
                            ui.checkbox(&mut c.frame_blend, "Blend frames when sped up").on_hover_text(
                                "Averages every source frame the shutter would have seen, \
 so fast parts smear like real camera motion.",
                            );
                        }
                    }
                    Side::Animate => {
                        if let ClipKind::Text(d) = &mut c.kind {
                            ui.add_space(4.0);
                            let mut a = self.anim_side;
                            if choose(ui, &mut a, &[(0, "In"), (1, "While it stays"), (2, "Out")]) {
                                self.anim_side = a;
                            }
                            ui.add_space(3.0);
                            let start = self.p.clip(id).map_or(0.0, |c| c.start);
                            match a {
                                0 => {
                                    slide(ui, "Length", &mut d.enter_dur, 0.05, 2.0, "s", 1.0, 0.4);
                                    slide(ui, "Delay each", &mut d.stagger, 0.0, 0.4, "s", 1.0, 0.03);
                                    ui.add_space(3.0);
                                    let mut p = d.per;
                                    if choose(
                                        ui,
                                        &mut p,
                                        &[(Per::Char, "Letters"), (Per::Word, "Words"), (Per::Line, "Lines")],
                                    ) {
                                        d.per = p;
                                    }
                                    hint(ui, "Who goes first");
                                    let mut o = d.order;
                                    if choose(ui, &mut o, ORDERS) {
                                        d.order = o;
                                    }
                                }
                                2 => {
                                    slide(ui, "Length ", &mut d.exit_dur, 0.05, 2.0, "s", 1.0, 0.25);
                                }
                                _ => {
                                    if matches!(d.idle.as_str(), "solo" | "words" | "reveal") {
                                        ui.horizontal(|ui| {
                                            if ui.button("Time words to the beat").clicked() {
                                                beat = true;
                                            }
                                            if !d.times.is_empty() && ui.button("Spread evenly").clicked() {
                                                d.times.clear();
                                            }
                                        });
                                    }
                                }
                            }
                            ui.add_space(6.0);
                            let now = match a {
                                0 => d.enter.clone(),
                                1 => d.idle.clone(),
                                _ => d.exit.clone(),
                            };
                            if let Some(x) =
                                self.anim_grid(ui, [Tab::AnimIn, Tab::AnimIdle, Tab::AnimOut][a.min(2) as usize], &now)
                            {
                                match a {
                                    0 => {
                                        d.enter = x.into();
                                        if x != "none" && d.stagger == 0.0 && d.per != Per::Line {
                                            d.stagger = 0.03;
                                        }
                                    }
                                    1 => d.idle = x.into(),
                                    _ => d.exit = x.into(),
                                }
                                let t = match a {
                                    2 => start + (len - d.exit_dur as f64 - 0.25).max(0.0),
                                    _ => start,
                                };
                                self.player.seek(t + 1e-4);
                                if self.p.dur() > 0.0 {
                                    self.player.play();
                                }
                            }
                        } else {
                            let mut list = vec![("", "None")];
                            list.extend(CLIP_ANIMS);
                            for (n, a, key) in [("In", &mut c.enter, "ein"), ("Out", &mut c.exit, "eout")] {
                                head(ui, n);
                                let mut now = a.as_ref().map(|a| a.id.clone()).unwrap_or_default();
                                if pick(ui, key, "Style", &mut now, &list) {
                                    *a = (!now.is_empty())
                                        .then(|| AnimRef { id: now, dur: a.as_ref().map_or(0.4, |a| a.dur) });
                                }
                                if let Some(a) = a {
                                    let mut v = a.dur as f32;
                                    if slide(ui, "Length", &mut v, 0.05, (len as f32).min(3.0), "s", 1.0, 0.4) {
                                        a.dur = v as f64;
                                    }
                                }
                            }
                            ui.add_space(4.0);
                            hint(
                                ui,
                                "For anything more, set keyframes \
 with the diamonds in the Video tab.",
                            );
                        }
                    }
                    Side::Effects => {
                        if let Some(k) = c.kill {
                            head(ui, "Kill");
                            let mut v = k as f32;
                            if slide(ui, "Happens at", &mut v, 0.0, len as f32, "s", 1.0, (len * 0.5) as f32) {
                                c.set_kill(v as f64);
                            }
                            ui.horizontal(|ui| {
                                if ui.button("Move to the playhead").clicked() && lt > 0.02 && lt < len {
                                    c.set_kill(lt);
                                }
                                if ui.button("Remove").clicked() {
                                    c.kill = None;
                                    for f in &mut c.fx {
                                        f.when = When::All;
                                    }
                                }
                            });
                        }
                        let kill = c.kill.is_some();
                        let mut gone = None;
                        let mut swap = None;
                        let n = c.fx.len();
                        for i in 0..n {
                            let f = &mut c.fx[i];
                            let Some(d) = fx_def(&f.id) else { continue };
                            ui.push_id(i, |ui| {
                                ui.add_space(3.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    ui.label(RichText::new(d.name).font(medium(13.0)).color(if f.on {
                                        TEXT
                                    } else {
                                        FAINT
                                    }));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if icon(ui, ic::TRASH, "Remove", true, false).clicked() {
                                            gone = Some(i);
                                        }
                                        if icon(
                                            ui,
                                            if f.on { ic::EYE } else { ic::EYE_OFF },
                                            "Turn on or off",
                                            true,
                                            !f.on,
                                        )
                                        .clicked()
                                        {
                                            f.on = !f.on;
                                        }
                                        if n > 1 && icon(ui, ic::CHEVRON_DOWN, "Move down", i + 1 < n, false).clicked()
                                        {
                                            swap = Some(i);
                                        }
                                    });
                                });
                                if f.on && kill {
                                    choose(
                                        ui,
                                        &mut f.when,
                                        &[
                                            (When::All, "Whole clip"),
                                            (When::Before, "Before"),
                                            (When::After, "On the kill"),
                                        ],
                                    );
                                }
                                if f.on {
                                    for (q, v) in d.p.iter().zip(f.p.iter_mut()) {
                                        prop(ui, q.0, v, lt, len, q.1, q.2, "", 1.0, q.3);
                                    }
                                    for (q, v) in d.c.iter().zip(f.c.iter_mut()) {
                                        colour(ui, q.0, v);
                                    }
                                }
                                ui.add_space(3.0);
                                let y = ui.cursor().top();
                                ui.painter().hline(
                                    ui.max_rect().x_range(),
                                    y,
                                    Stroke::new(1.0, Color32::from_gray(35)),
                                );
                            });
                        }
                        if let Some(i) = gone {
                            c.fx.remove(i);
                        }
                        if let Some(i) = swap {
                            c.fx.swap(i, i + 1);
                        }
                        if n == 0 {
                            ui.add_space(8.0);
                            hint(
                                ui,
                                "Drag an effect or a look onto this clip \
 and its settings show up here.",
                            );
                        } else if ui.button("Save as preset").clicked() {
                            own = true;
                        }
                        if n > 0
                            && !kill
                            && ui
                                .button("Add a kill moment")
                                .on_hover_text(
                                    "Lets each effect work before the kill, \
 or start on it.",
                                )
                                .clicked()
                        {
                            c.kill = Some(if lt > 0.05 && lt < len { lt } else { len * 0.5 });
                        }
                        ui.add_space(6.0);
                        ui.menu_button("Add an effect", |ui| {
                            ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                                for d in FX {
                                    if ui.button(d.name).clicked() {
                                        c.fx.push(make_fx(d.id, &[], &[]));
                                        ui.close();
                                    }
                                }
                            });
                        });
                    }
                    Side::Audio => {
                        head(ui, "Volume");
                        prop(ui, "Volume", &mut c.volume, lt, len, 0.0, 2.0, "%", 100.0, 1.0);
                        let max = (len as f32).min(8.0);
                        let (mut a, mut b) = (c.fade_in as f32, c.fade_out as f32);
                        if slide(ui, "Fade in", &mut a, 0.0, max, "s", 1.0, 0.0) {
                            c.fade_in = (a as f64).min(len - c.fade_out);
                        }
                        if slide(ui, "Fade out", &mut b, 0.0, max, "s", 1.0, 0.0) {
                            c.fade_out = (b as f64).min(len - c.fade_in);
                        }
                        if let Some(m) = &m
                            && audio
                        {
                            head(ui, "Beats");
                            hint(
                                ui,
                                &if m.beats.is_empty() {
                                    "No beats found.".into()
                                } else {
                                    let mut g: Vec<f32> = m.beats.windows(2).map(|w| w[1] - w[0]).collect();
                                    g.sort_by(f32::total_cmp);
                                    let s = g.get(g.len() / 2).copied().unwrap_or(0.5);
                                    format!(
                                        "{} beats found, about {:.0} BPM. Clips snap to the yellow dots.",
                                        m.beats.len(),
                                        60.0 / s
                                    )
                                },
                            );
                        }
                    }
                    Side::Text => {
                        if let ClipKind::Text(d) = &mut c.kind {
                            self.text_side(ui, d);
                            if ui.button("Save as preset").clicked() {
                                own = true;
                            }
                        }
                    }
                }
            })
        });
        if let Some(x) = self.p.clip_mut(id)
            && *x != c
        {
            *x = c;
        }
        if beat {
            self.words_on_beat(id, true);
        }
        if let Some(s) = retime {
            self.retime(id, s);
            self.pack();
        }
        if own {
            self.save_own(id);
        }
    }
    fn text_side(&mut self, ui: &mut Ui, d: &mut TextDoc) {
        let n = d.blocks.len();
        let mut gone = None;
        for i in 0..n {
            let b = &mut d.blocks[i];
            ui.push_id(i, |ui| {
                if n > 1 {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Line {}", i + 1)).font(medium(12.5)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon(ui, ic::TRASH, "Remove this line", true, false).clicked() {
                                gone = Some(i);
                            }
                        });
                    });
                } else {
                    ui.add_space(4.0);
                }
                ui.add(
                    TextEdit::multiline(&mut b.text)
                        .id(EId::new(format!("words-{i}")))
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(14.0))
                        .margin(Margin::same(8)),
                );
                let s = &mut b.style;
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(88.0, 24.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "Font", FontId::proportional(12.0), DIM);
                    ComboBox::from_id_salt("font")
                        .width(ui.available_width() - 4.0)
                        .height(380.0)
                        .selected_text(s.font.as_str())
                        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                        .show_ui(ui, |ui| {
                            ui.add(TextEdit::singleline(&mut self.font_find).hint_text("Search fonts"));
                            let q = self.font_find.to_lowercase();
                            for (f, own) in BUNDLED
                                .iter()
                                .map(|b| (b.0.to_string(), true))
                                .chain(self.eng.ty.system.iter().map(|f| (f.0.clone(), false)))
                                .filter(|f| f.0.to_lowercase().contains(&q))
                                .take(240)
                            {
                                if ui
                                    .selectable_label(
                                        s.font == f,
                                        RichText::new(&f).color(if own { TEXT } else { DIM }),
                                    )
                                    .clicked()
                                {
                                    s.font = f;
                                    ui.close();
                                }
                            }
                        });
                });
                slide(ui, "Size", &mut s.size, 0.02, 0.8, "", 100.0, 0.12);
                slide(ui, "Spacing", &mut s.tracking, -0.15, 0.8, "", 100.0, 0.0);
                slide(ui, "Line height", &mut s.leading, 0.6, 2.2, "", 1.0, 1.0);
                slide(ui, "Slant", &mut s.skew, -0.5, 0.5, "", 100.0, 0.0);
                slide(ui, "Big ends", &mut s.ends, 0.0, 0.6, "%", 100.0, 0.0);
                let mut a = s.align;
                if choose(ui, &mut a, &[(-1, "Left"), (0, "Centre"), (1, "Right")]) {
                    s.align = a;
                }
                ui.checkbox(&mut s.upper, "All capitals");
                if s.solid.is_none() {
                    head(ui, "Inside the letters");
                    let mut now = s.inlay.clone();
                    let mut list = vec![("", "Colour")];
                    list.extend(INLAYS.iter().map(|x| (x.0, x.1)));
                    if pick(ui, "inlay", "Shows", &mut now, &list) {
                        if let Some(x) = INLAYS.iter().find(|x| x.0 == now) {
                            s.fill = hex(x.2);
                            s.fill2 = hex(x.3);
                            if s.emboss == 0.0 {
                                s.emboss = 0.035;
                            }
                        }
                        s.inlay = now;
                    }
                    if INLAYS.iter().any(|x| x.0 == s.inlay && x.4) {
                        hint(ui, "The clip behind the text shows through the letters.");
                    }
                    slide(ui, "Raised edge", &mut s.emboss, 0.0, 0.12, "", 1000.0, 0.0);
                }
                head(ui, "Colour");
                let inside = !s.inlay.is_empty() && s.solid.is_none();
                let one = s.fill == s.fill2 && !inside;
                colour(ui, if inside { "Light" } else { "Top" }, &mut s.fill);
                if one {
                    let same = s.fill;
                    let mut g = false;
                    if ui.checkbox(&mut g, "Fade into a second colour").changed() {
                        s.fill2 = same.map(|x| x * 0.55 + 0.02);
                    } else {
                        s.fill2 = same;
                    }
                } else {
                    colour(ui, if inside { "Deep" } else { "Bottom" }, &mut s.fill2);
                    if !inside && ui.small_button("One colour").clicked() {
                        s.fill2 = s.fill;
                    }
                }
                head(ui, "3D");
                let mut on = s.solid.is_some();
                if ui.checkbox(&mut on, "Real depth, lit and bevelled").changed() {
                    s.solid = on.then(Solid::default);
                    if on && s.extrude_c == [0.0; 3] {
                        s.extrude_c = s.fill.map(|x| x * 0.45);
                    }
                }
                if s.solid.is_some() {
                    let w = (ui.available_width() - 15.0) / 4.0;
                    for row in MATERIALS.chunks(4) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            for m in row {
                                let (r, q) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
                                let q = q.on_hover_cursor(CursorIcon::PointingHand);
                                let h = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
                                ui.painter().rect_filled(r, 5.0, if q.hovered() { HOVER } else { RAISED });
                                let b = Rect::from_min_size(r.min + vec2(6.0, 6.0), vec2(w - 12.0, 13.0));
                                ui.painter().rect_filled(b.translate(vec2(2.0, 2.5)), 2.0, h(m.3));
                                ui.painter().rect_filled(b, 2.0, h(m.1));
                                ui.painter().rect_filled(b.with_min_y(b.center().y), 2.0, h(m.2));
                                ui.painter().text(
                                    r.center_bottom() - vec2(0.0, 4.0),
                                    Align2::CENTER_BOTTOM,
                                    m.0,
                                    FontId::proportional(11.0),
                                    TEXT,
                                );
                                if q.clicked() {
                                    let keep = s.solid.map(|k| k.depth);
                                    solid(s, m.0);
                                    if let (Some(k), Some(d)) = (&mut s.solid, keep) {
                                        k.depth = d;
                                    }
                                }
                            }
                        });
                    }
                    if let Some(k) = &mut s.solid {
                        slide(ui, "Thickness", &mut k.depth, 0.02, 1.5, "", 100.0, 0.28);
                        slide(ui, "Bevel", &mut k.bevel, 0.0, 0.12, "", 100.0, 0.025);
                        slide(ui, "Shine", &mut k.gloss, 0.0, 1.0, "", 100.0, 0.55);
                        slide(ui, "Metal", &mut k.metal, 0.0, 1.0, "", 100.0, 0.0);
                        slide(ui, "Lit from inside", &mut k.emit, 0.0, 2.0, "", 100.0, 0.0);
                        slide(ui, "Moving light", &mut k.sweep, 0.0, 3.0, "", 1.0, 0.0);
                        slide(ui, "Bright rim", &mut k.rim, 0.0, 1.0, "", 100.0, 0.0);
                        slide(ui, "Mirror sky", &mut k.sky, 0.0, 1.0, "", 100.0, 0.0);
                        slide(ui, "Glint", &mut k.glint, 0.0, 3.0, "", 1.0, 0.0);
                    }
                    colour(ui, "Sides", &mut s.extrude_c);
                    hint(ui, "Turn it with Tilt and Turn under Position, or pick 3D sway or orbit under Animation.");
                }
                if s.solid.is_none() {
                    head(ui, "Outline");
                    slide(ui, "Width", &mut s.stroke, 0.0, 0.2, "", 100.0, 0.0);
                    if s.stroke > 0.0 {
                        colour(ui, "Colour", &mut s.stroke_c);
                    }
                    ui.checkbox(&mut s.outline_only, "Outline only");
                }
                head(ui, "Shadow");
                slide(ui, "Distance", &mut s.shadow, 0.0, 0.2, "", 100.0, 0.0);
                slide(ui, "Softness", &mut s.shadow_blur, 0.0, 0.6, "", 100.0, 0.0);
                if s.shadow > 0.0 || s.shadow_blur > 0.0 {
                    colour(ui, "Colour ", &mut s.shadow_c);
                }
                head(ui, "Glow");
                slide(ui, "Strength", &mut s.glow, 0.0, 2.0, "", 100.0, 0.0);
                colour(ui, if d.idle == "words" { "Highlight" } else { "Colour  " }, &mut s.glow_c);
                if s.solid.is_none() {
                    head(ui, "Flat depth");
                    slide(ui, "Depth", &mut s.extrude, 0.0, 0.4, "", 100.0, 0.0);
                    if s.extrude > 0.0 {
                        colour(ui, "Side", &mut s.extrude_c);
                    }
                }
                head(ui, "Box");
                ui.checkbox(&mut s.boxed, "Box behind the text");
                if s.boxed {
                    colour(ui, "Colour   ", &mut s.box_c);
                }
                if n > 1 || b.delay > 0.0 {
                    slide(ui, "Starts after", &mut b.delay, 0.0, 3.0, "s", 1.0, 0.0);
                }
                ui.add_space(8.0);
            });
        }
        if let Some(i) = gone {
            d.blocks.remove(i);
        }
        if ui.button("Add a line").clicked() {
            let mut b = d.blocks.last().cloned().unwrap_or(TextBlock {
                text: String::new(),
                style: Default::default(),
                delay: 0.0,
            });
            b.text = "New line".into();
            b.delay += 0.15;
            d.blocks.push(b);
        }
    }
    fn trans_side(&mut self, ui: &mut Ui, id: Id) {
        let Some((k, i)) = self.p.find(id) else {
            self.sel_trans = None;
            return;
        };
        let cl = &self.p.tracks[k].clips;
        let max = cl[i].dur.min(cl[i.max(1) - 1].dur) as f32;
        let Some(t) = cl[i].trans.clone() else {
            self.sel_trans = None;
            return;
        };
        let d = trans_def(&t.id);
        ui.add_space(6.0);
        ui.label(RichText::new(d.map_or("Transition", |d| d.name)).font(medium(15.0)));
        ui.add_space(4.0);
        let mut v = t.dur as f32;
        if slide(ui, "Length", &mut v, 2.0 / self.p.fps as f32, max.min(3.0), "s", 1.0, d.map_or(0.5, |d| d.dur as f32))
        {
            let v = self.p.snap(v as f64);
            if let Some(x) = &mut self.p.tracks[k].clips[i].trans {
                x.dur = v;
            }
        }
        ui.add_space(6.0);
        hint(ui, "It is centred on the cut and borrows footage from past the edges of both clips.");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Use on every cut").clicked() {
                let fps = self.p.fps;
                let tr = &mut self.p.tracks[k];
                for i in 1..tr.clips.len() {
                    if tr.before(i).is_some() {
                        let m = tr.clips[i].dur.min(tr.clips[i - 1].dur);
                        tr.clips[i].trans =
                            Some(Transition { id: t.id.clone(), dur: ((t.dur.min(m)) * fps).round() / fps });
                    }
                }
            }
            if ui.button("Remove").clicked() {
                self.p.tracks[k].clips[i].trans = None;
                self.sel_trans = None;
            }
        });
    }
    fn mark_side(&mut self, ui: &mut Ui) {
        head(ui, "Watermark");
        ui.checkbox(&mut self.p.mark.on, "Show a watermark on the whole edit");
        if !self.p.mark.on {
            return;
        }
        let pics: Vec<(Id, String)> =
            self.p.media.iter().filter(|m| m.kind == MediaKind::Image).map(|m| (m.id, m.name.clone())).collect();
        let k = &mut self.p.mark;
        ui.add_space(2.0);
        ComboBox::from_id_salt("mark-kind")
            .width(ui.available_width() - 4.0)
            .selected_text(k.media.and_then(|i| pics.iter().find(|p| p.0 == i)).map_or("Text".into(), |p| p.1.clone()))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut k.media, None, "Text");
                for (i, n) in &pics {
                    ui.selectable_value(&mut k.media, Some(*i), n);
                }
                if pics.is_empty() {
                    hint(ui, "Import a logo and it shows up here.");
                }
            });
        if k.media.is_none() {
            ui.add(TextEdit::singleline(&mut k.text).desired_width(f32::INFINITY).margin(Margin::same(7)));
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(88.0, 24.0), Sense::hover());
                ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "Font", FontId::proportional(12.0), DIM);
                ComboBox::from_id_salt("mark-font")
                    .width(ui.available_width() - 4.0)
                    .height(300.0)
                    .selected_text(k.font.as_str())
                    .show_ui(ui, |ui| {
                        for (n, _) in BUNDLED {
                            ui.selectable_value(&mut k.font, n.to_string(), *n);
                        }
                    });
            });
            colour(ui, "Colour", &mut k.colour);
        }
        slide(ui, "Size", &mut k.size, 0.015, 0.4, "", 100.0, 0.04);
        slide(ui, "Opacity", &mut k.opacity, 0.02, 1.0, "%", 100.0, 0.55);
        slide(ui, "Angle", &mut k.angle, -90.0, 90.0, "°", 1.0, 0.0);
        ui.add_space(3.0);
        let mut t = k.tiled;
        if choose(ui, &mut t, &[(false, "One"), (true, "All over")]) {
            k.tiled = t;
            if t && k.angle == 0.0 {
                k.angle = -24.0;
                k.opacity = k.opacity.min(0.16);
            } else if !t && k.angle == -24.0 {
                k.angle = 0.0;
                k.opacity = 0.55;
            }
        }
        if k.tiled {
            slide(ui, "Spacing", &mut k.gap, 0.0, 1.0, "", 100.0, 0.18);
        } else {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(88.0, 58.0), Sense::hover());
                ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "Place", FontId::proportional(12.0), DIM);
                let (b, _) = ui.allocate_exact_size(vec2(96.0, 54.0), Sense::hover());
                ui.painter().rect_filled(b, 5.0, Color32::from_gray(14));
                for i in 0..9u8 {
                    let q = Rect::from_min_size(
                        b.min + vec2((i % 3) as f32 * 32.0, (i / 3) as f32 * 18.0),
                        vec2(32.0, 18.0),
                    );
                    let s = ui
                        .interact(q, ui.id().with(("spot", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        q.shrink2(vec2(5.0, 5.0)),
                        2.0,
                        if k.place == i {
                            ACCENT
                        } else if s.hovered() {
                            DIM
                        } else {
                            HOVER
                        },
                    );
                    if s.clicked() {
                        k.place = i;
                    }
                }
            });
        }
        ui.add_space(2.0);
        let mut m = k.moves;
        if choose(
            ui,
            &mut m,
            if k.tiled {
                &[(MarkMove::Still, "Still"), (MarkMove::Drift, "Moving")][..]
            } else {
                &[
                    (MarkMove::Still, "Still"),
                    (MarkMove::Drift, "Drift"),
                    (MarkMove::Corners, "Corners"),
                    (MarkMove::Bounce, "Bounce"),
                ][..]
            },
        ) {
            k.moves = m;
        }
        if !k.tiled && k.moves != MarkMove::Still {
            hint(ui, "A mark that moves cannot be cropped out.");
        }
        ui.add_space(3.0);
        if ui.button("Use on every new project").clicked() {
            let mut keep = self.p.mark.clone();
            keep.media = None;
            if let Some(d) = &self.data
                && let Ok(s) = serde_json::to_vec_pretty(&keep)
            {
                let _ = std::fs::write(d.join("watermark.json"), s);
            }
            self.say("New projects will start with this watermark.", false);
        }
    }
    fn project_side(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().id_salt("project").auto_shrink(false).show(ui, |ui| {
            ui.set_width(ui.available_width() - 6.0);
            ui.spacing_mut().item_spacing.y = 5.0;
            self.project_rows(ui);
            self.mark_side(ui);
            ui.add_space(14.0);
            hint(ui, "Select a clip to change it.");
        });
    }
    fn project_rows(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.label(RichText::new("Project").font(medium(15.0)));
        head(ui, "Shape");
        let shapes: [(&str, u32, u32); 6] =
            [("16:9", 16, 9), ("9:16", 9, 16), ("1:1", 1, 1), ("4:5", 4, 5), ("4:3", 4, 3), ("21:9", 64, 27)];
        let short = self.p.w.min(self.p.h);
        let w = (ui.available_width() - 30.0) / 6.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (n, a, b) in shapes {
                let (r, s) = ui.allocate_exact_size(vec2(w, 56.0), Sense::click());
                let on = (self.p.w as f32 / self.p.h as f32 - a as f32 / b as f32).abs() < 0.02;
                ui.painter().rect_filled(r, 5.0, if on || s.hovered() { HOVER } else { RAISED });
                let k = 21.0 / a.max(b) as f32;
                ui.painter().rect_stroke(
                    Rect::from_center_size(r.center() - vec2(0.0, 9.0), vec2(a as f32 * k, b as f32 * k)),
                    2.0,
                    Stroke::new(1.4, if on { ACCENT } else { DIM }),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    r.center_bottom() - vec2(0.0, 5.0),
                    Align2::CENTER_BOTTOM,
                    n,
                    FontId::proportional(11.0),
                    if on { TEXT } else { DIM },
                );
                if s.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    let e = |v: f64| (v / 2.0).round() as u32 * 2;
                    if a >= b {
                        self.p.h = short;
                        self.p.w = e(short as f64 * a as f64 / b as f64);
                    } else {
                        self.p.w = short;
                        self.p.h = e(short as f64 * b as f64 / a as f64);
                    }
                }
            }
        });
        head(ui, "Size");
        let mut s = short;
        if choose(ui, &mut s, &[(720, "720p"), (1080, "1080p"), (1440, "1440p"), (2160, "4K")]) {
            let e = |v: u32| ((v as f64 * s as f64 / short as f64 / 2.0).round() as u32) * 2;
            (self.p.w, self.p.h) = (e(self.p.w), e(self.p.h));
        }
        head(ui, "Frames per second");
        let mut f = self.p.fps.round() as u32;
        if choose(ui, &mut f, &[(24, "24"), (25, "25"), (30, "30"), (50, "50"), (60, "60"), (120, "120")]) {
            self.p.fps = f as f64;
        }
        head(ui, "Motion blur");
        slide(ui, "Shutter", &mut self.p.shutter, 0.0, 360.0, "°", 1.0, 200.0);
        hint(
            ui,
            "How long the virtual shutter stays open. 180° is film, 360° smears the most. Every shake, move and transition uses it.",
        );
    }
}
fn level(v: f32) -> f32 {
    ((v.max(0.06).log2() + 4.06) / 7.38).clamp(0.0, 1.0)
}
fn unlevel(k: f32) -> f32 {
    2f32.powf(k * 7.38 - 4.06).clamp(0.06, 10.0)
}
/// The speed graph. Speeds are on a doubling scale, so half and twice are the same distance from normal.
fn curve(ui: &mut Ui, s: &Speed, now: f32) -> Option<Vec<(f32, f32)>> {
    let (r, bg) = ui.allocate_exact_size(vec2(ui.available_width(), 136.0), Sense::click());
    let p = ui.painter().clone();
    p.rect_filled(r, 6.0, Color32::from_gray(14));
    let g = r.shrink2(vec2(12.0, 10.0));
    let at = |q: (f32, f32)| pos2(g.left() + q.0 * g.width(), g.bottom() - level(q.1) * g.height());
    let inv = |m: Pos2| {
        (((m.x - g.left()) / g.width()).clamp(0.0, 1.0), unlevel(((g.bottom() - m.y) / g.height()).clamp(0.0, 1.0)))
    };
    for (v, n) in [(0.1, "0.1×"), (1.0, "1×"), (10.0, "10×")] {
        let y = at((0.0, v)).y;
        p.hline(r.x_range(), y, Stroke::new(1.0, Color32::from_gray(if v == 1.0 { 52 } else { 30 })));
        p.text(pos2(r.right() - 6.0, y - 1.0), Align2::RIGHT_BOTTOM, n, FontId::monospace(9.5), FAINT);
    }
    if (0.0..=1.0).contains(&now) {
        p.vline(at((now, 1.0)).x, r.y_range(), Stroke::new(1.0, DIM));
    }
    let line: Vec<Pos2> = (0..=100)
        .map(|i| {
            let x = i as f32 / 100.0;
            at((x, s.at(x)))
        })
        .chain(s.points.iter().map(|q| at(*q)))
        .collect();
    let mut line = line;
    line.sort_by(|a, b| a.x.total_cmp(&b.x));
    p.add(Shape::line(line, Stroke::new(2.0, Color32::from_rgb(255, 208, 92))));
    let mut out = s.points.clone();
    let mut hit = false;
    let n = out.len();
    for i in 0..n {
        let c = at(s.points[i]);
        let q = ui.interact(Rect::from_center_size(c, vec2(18.0, 18.0)), bg.id.with(i), Sense::click_and_drag());
        p.circle(c, if q.hovered() || q.dragged() { 6.0 } else { 4.6 }, TEXT, Stroke::NONE);
        if q.dragged()
            && let Some(m) = q.interact_pointer_pos()
        {
            let (mut x, mut v) = inv(m);
            if (v - 1.0).abs() < 0.06 {
                v = 1.0;
            }
            x = if i == 0 {
                0.0
            } else if i == n - 1 {
                1.0
            } else {
                x.min(s.points[i + 1].0 - 0.01).max(s.points[i - 1].0 + 0.01)
            };
            if out[i] != (x, v) {
                out[i] = (x, v);
                hit = true;
            }
            p.text(c - vec2(0.0, 12.0), Align2::CENTER_BOTTOM, format!("{v:.2}×"), FontId::monospace(11.0), TEXT);
        }
        if q.secondary_clicked() && i > 0 && i < n - 1 {
            out.remove(i);
            return Some(out);
        }
    }
    if twice(&bg)
        && let Some(m) = bg.interact_pointer_pos()
    {
        let (x, _) = inv(m);
        if x > 0.01 && x < 0.99 {
            out.push((x, s.at(x)));
            out.sort_by(|a, b| a.0.total_cmp(&b.0));
            hit = true;
        }
    }
    hit.then_some(out)
}
