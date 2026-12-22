//! The timeline.
use super::*;
use crate::presets;
#[derive(Clone, Copy, PartialEq)]
pub enum How {
    Move,
    Front,
    Back,
    Trans,
    FadeIn,
    FadeOut,
    Kill,
}
pub struct Act {
    how: How,
    id: Id,
    base: Project,
    ids: Vec<Id>,
    grab: f64,
    started: bool,
}
const HEAD: f32 = 104.0;
const RULER: f32 = 26.0;
const BAR: f32 = 36.0;
struct Row {
    track: usize,
    id: Id,
    y: f32,
    h: f32,
}
fn kind_col(c: &Clip, audio: bool) -> Color32 {
    match c.kind {
        ClipKind::Text(_) => WORDS,
        ClipKind::Effect => EFFECT,
        _ if audio => SOUND,
        _ => VIDEO,
    }
}
impl App {
    fn rows(&self) -> Vec<Row> {
        let v: Vec<usize> = (0..self.p.tracks.len())
            .rev()
            .filter(|i| self.p.tracks[*i].kind == TrackKind::Visual)
            .chain((0..self.p.tracks.len()).filter(|i| self.p.tracks[*i].kind == TrackKind::Audio))
            .collect();
        let main = self.main_track();
        let mut y = 6.0;
        v.into_iter()
            .map(|t| {
                let k = &self.p.tracks[t];
                let h = if t == main {
                    64.0
                } else if k.kind == TrackKind::Audio {
                    46.0
                } else if k.clips.iter().any(|c| c.media().is_some()) {
                    52.0
                } else {
                    30.0
                };
                let r = Row { track: t, id: k.id, y, h };
                y += h + 5.0;
                r
            })
            .collect()
    }
    pub(super) fn timeline(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        self.tools(ui, Rect::from_min_size(r.min, vec2(r.width(), BAR)));
        let area = Rect::from_min_max(r.min + vec2(HEAD, BAR), r.max);
        let lane = area.with_min_y(area.top() + RULER);
        if self.fit {
            let d = self.p.dur().max(4.0) as f32;
            self.px = ((area.width() - 70.0) / d).clamp(4.0, 2400.0);
            self.scroll.x = 0.0;
            self.fit = false;
        }
        let rows = self.rows();
        let tall = rows.last().map_or(0.0, |r| r.y + r.h) + 30.0;
        if ui.rect_contains_pointer(r) {
            let (z, w, m) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta(), i.modifiers));
            if z != 1.0
                && let Some(p) = ui.input(|i| i.pointer.hover_pos())
            {
                let x = (p.x - area.left()).max(0.0);
                let t = (x + self.scroll.x) / self.px;
                self.px = (self.px * z).clamp(4.0, 2400.0);
                self.scroll.x = t * self.px - x;
            } else if m.shift || tall <= lane.height() {
                self.scroll.x -= w.x + w.y;
            } else {
                self.scroll -= w;
            }
        }
        let end = (self.p.dur() as f32 * self.px + area.width() * 0.6 - 60.0 - area.width())
            .max(0.0)
            .max(if self.player.playing() { self.scroll.x } else { 0.0 });
        self.scroll.x = self.scroll.x.clamp(0.0, end.max(0.0));
        self.scroll.y = self.scroll.y.clamp(0.0, (tall - lane.height()).max(0.0));
        if self.player.playing() {
            let x = self.time() as f32 * self.px - self.scroll.x;
            if x > area.width() * 0.92 || x < 0.0 {
                self.scroll.x = (self.time() as f32 * self.px - area.width() * 0.12).max(0.0);
            }
        }
        let (x0, px) = (area.left() - self.scroll.x, self.px);
        let tx = |t: f64| x0 + t as f32 * px;
        let at = |x: f32| ((x - x0) / px) as f64;
        self.snap_line = None;

        /* lanes */
        let bg = ui.interact(lane, ui.id().with("lane"), Sense::click_and_drag());
        let p = ui.painter().with_clip_rect(lane);
        let top = lane.top() - self.scroll.y;
        let main = self.main_track();
        for w in &rows {
            let q = Rect::from_min_size(pos2(area.left(), top + w.y), vec2(area.width(), w.h));
            p.rect_filled(q, 0.0, if w.track == main { Color32::from_gray(29) } else { Color32::from_gray(25) });
        }
        if self.p.dur() == 0.0 {
            p.text(
                pos2(lane.left() + 20.0, top + rows.iter().find(|w| w.track == main).map_or(30.0, |w| w.y + w.h / 2.0)),
                Align2::LEFT_CENTER,
                "Drop clips here",
                FontId::proportional(13.0),
                FAINT,
            );
        }
        if bg.clicked() || bg.drag_started() {
            let hit = bg.interact_pointer_pos();
            self.sel.clear();
            self.sel_trans = None;
            self.sel_gap = None;
            if bg.clicked()
                && let Some(q) = hit
            {
                let t = at(q.x);
                if let Some(w) = rows.iter().find(|w| (top + w.y..top + w.y + w.h).contains(&q.y)) {
                    self.sel_gap = Some((self.p.tracks[w.track].id, t));
                }
                self.go(t);
            }
        }
        if bg.dragged()
            && let Some(q) = bg.interact_pointer_pos()
        {
            let t = at(q.x);
            self.go(t);
        }

        /* clips */
        let mut hot: Option<(How, Id, Pos2)> = None;
        let shift = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        let over_item = DragAndDrop::has_payload_of_type::<Item>(ui.ctx());
        let mut pop: Option<(Id, u8)> = None;
        for w in &rows {
            let tr = self.p.tracks[w.track].clone();
            let audio = tr.kind == TrackKind::Audio;
            let y = Rangef::new(top + w.y, top + w.y + w.h);
            if y.max < lane.top() || y.min > lane.bottom() {
                continue;
            }
            for c in &tr.clips {
                let q =
                    Rect::from_x_y_ranges(tx(c.start)..=tx(c.end()).max(tx(c.start) + 2.0), y).shrink2(vec2(0.5, 0.0));
                if q.right() < area.left() || q.left() > area.right() {
                    continue;
                }
                let vis = q.intersect(lane);
                if vis.width() <= 0.0 || vis.height() <= 0.0 {
                    continue;
                }
                let id = EId::new(("clip", c.id));
                let s = ui.interact(vis, id, if tr.locked { Sense::hover() } else { Sense::click_and_drag() });
                let on = self.sel.contains(&c.id);
                let dim = tr.hidden || tr.locked;
                self.paint_clip(ui, &p, c, q, w.h, audio, on, dim, area);
                if tr.locked {
                    continue;
                }
                let e = (q.width() * 0.25).clamp(2.0, 8.0);
                let near = s.hover_pos().or(s.interact_pointer_pos());
                let part = |m: Pos2| {
                    if m.x < q.left() + e {
                        How::Front
                    } else if m.x > q.right() - e {
                        How::Back
                    } else {
                        How::Move
                    }
                };
                if let Some(m) = near
                    && part(m) != How::Move
                    && self.act.is_none()
                {
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                }
                if s.clicked() {
                    if shift {
                        if on {
                            self.sel.retain(|i| *i != c.id);
                        } else {
                            self.sel.push(c.id);
                        }
                    } else {
                        self.sel = vec![c.id];
                    }
                    self.sel_trans = None;
                    self.sel_gap = None;
                    if let Some(m) = s.interact_pointer_pos()
                        && !shift
                    {
                        let t = at(m.x);
                        if !c.covers(self.time()) {
                            self.go(t);
                        }
                    }
                }
                if s.drag_started()
                    && let Some(m) = ui.input(|i| i.pointer.press_origin())
                {
                    hot = Some((part(m), c.id, m));
                }
                // sound fades are pulled from the top corners
                if (audio || c.media().is_some_and(|m| self.p.media(m).is_some_and(|m| m.has_audio)))
                    && on
                    && q.width() > 50.0
                {
                    for (h, x) in [
                        (How::FadeIn, q.left() + c.fade_in as f32 * px),
                        (How::FadeOut, q.right() - c.fade_out as f32 * px),
                    ] {
                        let m = pos2(x.clamp(q.left() + 7.0, q.right() - 7.0), q.top() + 6.0);
                        let f = ui
                            .interact(Rect::from_center_size(m, vec2(13.0, 13.0)), id.with(h as u8), Sense::drag())
                            .on_hover_text("Fade the sound");
                        p.circle(
                            m,
                            4.0,
                            if f.hovered() || f.dragged() { ACCENT } else { TEXT },
                            Stroke::new(1.0, Color32::from_black_alpha(120)),
                        );
                        if f.drag_started() {
                            hot = Some((h, c.id, m));
                        }
                    }
                }
                // the kill: a line through the clip with a grip on it
                if let Some(k) = c.kill.filter(|k| *k > 0.0 && *k < c.dur) {
                    let m = pos2(q.left() + k as f32 * px, y.center());
                    if m.x > area.left() && m.x < area.right() {
                        let f = ui
                            .interact(
                                Rect::from_center_size(m, vec2(13.0, w.h)).intersect(lane),
                                id.with("kill"),
                                Sense::click_and_drag(),
                            )
                            .on_hover_text("The kill. Drag it onto the moment it happens.");
                        let lit = f.hovered() || f.dragged();
                        if lit {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                        }
                        p.vline(m.x, y, Stroke::new(if lit { 2.6 } else { 1.8 }, TEXT));
                        p.add(Shape::convex_polygon(
                            vec![m + vec2(0.0, -6.0), m + vec2(6.0, 0.0), m + vec2(0.0, 6.0), m + vec2(-6.0, 0.0)],
                            if lit { ACCENT } else { TEXT },
                            Stroke::new(1.0, Color32::from_black_alpha(150)),
                        ));
                        if f.clicked() {
                            self.sel = vec![c.id];
                            self.sel_trans = None;
                            self.go(c.start + k);
                        }
                        if f.drag_started() {
                            hot = Some((How::Kill, c.id, m));
                        }
                    }
                }
                s.context_menu(|ui| {
                    ui.set_min_width(215.0);
                    if !self.sel.contains(&c.id) {
                        self.sel = vec![c.id];
                        self.sel_trans = None;
                    }
                    if menu(ui, "Split at the playhead", "S") {
                        pop = Some((c.id, 0));
                    }
                    if menu(ui, "Duplicate", "Ctrl D") {
                        pop = Some((c.id, 1));
                    }
                    if menu(ui, "Copy", "Ctrl C") {
                        pop = Some((c.id, 2));
                    }
                    if menu(ui, "Delete", "Del") {
                        pop = Some((c.id, 3));
                    }
                    if let Some(m) = c.media().and_then(|m| self.p.media(m)) {
                        ui.separator();
                        if !audio && m.has_audio && menu(ui, "Separate the sound", "") {
                            pop = Some((c.id, 4));
                        }
                        if !audio {
                            if menu(ui, "Cut on every beat", "") {
                                pop = Some((c.id, 5));
                            }
                            if menu(ui, "Cut on every second beat", "") {
                                pop = Some((c.id, 6));
                            }
                            if menu(ui, "Cut on every fourth beat", "") {
                                pop = Some((c.id, 7));
                            }
                        }
                    }
                });
            }
            /* transitions sit on their cuts */
            for (i, c) in tr.clips.iter().enumerate() {
                let Some(b) = tr.before(i) else { continue };
                if audio {
                    continue;
                }
                let x = tx(c.start);
                if x < area.left() - 60.0 || x > area.right() + 60.0 {
                    continue;
                }
                let cy = y.center();
                if let Some(t) = &c.trans {
                    let hw = (t.dur as f32 * px / 2.0).max(9.0);
                    let q = Rect::from_center_size(pos2(x, cy), vec2(hw * 2.0, (w.h - 12.0).min(30.0)));
                    let on = self.sel_trans == Some(c.id);
                    let id = EId::new(("trans", c.id));
                    let s = ui.interact(q.intersect(lane), id, Sense::click_and_drag());
                    let near = s.hover_pos().is_some_and(|m| (m.x - x).abs() > hw - 7.0);
                    if near {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                    }
                    p.rect_filled(q, 5.0, if on { TEXT } else { Color32::from_rgba_unmultiplied(236, 236, 238, 205) });
                    p.text(q.center(), Align2::CENTER_CENTER, ic::BLEND, icons(13.0), Color32::from_gray(20));
                    if on {
                        p.rect_stroke(q, 5.0, Stroke::new(1.6, ACCENT), StrokeKind::Outside);
                    }
                    if s.clicked() || s.drag_started() {
                        self.sel.clear();
                        self.sel_trans = Some(c.id);
                    }
                    if s.drag_started() {
                        hot = Some((How::Trans, c.id, pos2(x, cy)));
                    }
                    s.on_hover_text(presets::trans_def(&t.id).map_or("Transition", |d| d.name));
                } else if !over_item
                    && q_near(ui, pos2(x, cy))
                    && (tr.clips[b].dur * px as f64) > 30.0
                    && (c.dur * px as f64) > 30.0
                    && self.act.is_none()
                    && !tr.locked
                {
                    let q = Rect::from_center_size(pos2(x, cy), vec2(18.0, 18.0));
                    let s = ui.interact(q, EId::new(("cut", c.id)), Sense::click()).on_hover_text("Add a transition");
                    p.rect_filled(q, 4.0, TEXT);
                    p.text(q.center(), Align2::CENTER_CENTER, ic::PLUS, icons(12.0), BG);
                    if s.clicked() {
                        self.tab = Tab::Transitions;
                        self.sel = vec![c.id];
                        let t = c.start;
                        self.go(t);
                    }
                }
            }
        }
        if let Some((id, k)) = pop {
            self.sel = vec![id];
            match k {
                0 => self.split(),
                1 => {
                    self.copy();
                    self.paste(true);
                }
                2 => self.copy(),
                3 => self.delete(),
                4 => self.detach_sound(id),
                5 => self.cut_on_beats(id, 1),
                6 => self.cut_on_beats(id, 2),
                _ => self.cut_on_beats(id, 4),
            }
        }
        if let Some((how, id, m)) = hot {
            if how == How::Move && !self.sel.contains(&id) {
                self.sel = vec![id];
            }
            if matches!(how, How::Front | How::Back | How::Kill) {
                self.sel = vec![id];
            }
            if how != How::Trans {
                self.sel_trans = None;
            }
            self.player.pause();
            self.act = Some(Act {
                how,
                id,
                base: self.p.clone(),
                ids: if how == How::Move { self.sel.clone() } else { vec![id] },
                grab: at(m.x),
                started: false,
            });
        }
        self.drag(ui, &rows, top, lane, at);
        let rows = self.rows(); // dragging and deleting add and remove tracks

        /* drops from the library */
        if over_item && lane.contains(ui.input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO)) {
            self.drop_item(ui, &p, &rows, top, lane, tx, at);
        }
        let (rows, main) = (self.rows(), self.main_track());

        /* ruler, markers, playhead */
        let rr = Rect::from_min_max(area.min, pos2(area.right(), area.top() + RULER));
        ui.painter().rect_filled(rr, 0.0, PANEL);
        let pr = ui.painter().with_clip_rect(rr);
        let step = [1.0 / self.p.fps, 5.0 / self.p.fps, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 300.0]
            .into_iter()
            .find(|s| *s as f32 * px > 74.0)
            .unwrap_or(600.0);
        let mut i = (at(area.left()) / step).floor() as i64;
        loop {
            let t = i as f64 * step;
            let x = tx(t);
            if x > area.right() {
                break;
            }
            if t >= 0.0 {
                pr.vline(x, Rangef::new(rr.bottom() - 7.0, rr.bottom()), Stroke::new(1.0, FAINT));
                let s = stamp(t, self.p.fps);
                pr.text(
                    pos2(x + 4.0, rr.bottom() - 6.0),
                    Align2::LEFT_BOTTOM,
                    if step >= 1.0 { &s[..5] } else { &s },
                    FontId::monospace(10.0),
                    DIM,
                );
                for k in 1..5 {
                    pr.vline(
                        x + k as f32 * step as f32 * px / 5.0,
                        Rangef::new(rr.bottom() - 3.0, rr.bottom()),
                        Stroke::new(1.0, Color32::from_gray(62)),
                    );
                }
            }
            i += 1;
        }
        let s = ui.interact(rr, ui.id().with("ruler"), Sense::click_and_drag());
        if (s.dragged() || s.clicked() || s.is_pointer_button_down_on())
            && let Some(q) = s.interact_pointer_pos()
        {
            let t = at(q.x);
            self.go(t);
            if q.x > area.right() - 20.0 {
                self.scroll.x += 12.0;
                ui.ctx().request_repaint();
            } else if q.x < area.left() + 20.0 {
                self.scroll.x = (self.scroll.x - 12.0).max(0.0);
                ui.ctx().request_repaint();
            }
        }
        let mut gone = None;
        for (i, m) in self.p.markers.clone().into_iter().enumerate() {
            let x = tx(m);
            if x < area.left() || x > area.right() {
                continue;
            }
            pr.text(pos2(x, rr.top() + 7.0), Align2::CENTER_CENTER, ic::FLAG, icons(11.0), ACCENT);
            p.vline(x, lane.y_range(), Stroke::new(1.0, ACCENT.gamma_multiply(0.35)));
            let s = ui.interact(
                Rect::from_center_size(pos2(x, rr.top() + 7.0), vec2(13.0, 13.0)),
                ui.id().with(("mk", i)),
                Sense::click(),
            );
            if s.on_hover_text("Click to go here, right-click to remove").secondary_clicked() {
                gone = Some(i);
            }
        }
        if let Some(i) = gone {
            self.p.markers.remove(i);
        }
        if let Some(t) = self.snap_line {
            p.vline(tx(t), lane.y_range(), Stroke::new(1.0, Color32::from_rgb(255, 208, 92)));
        }
        let x = tx(self.time());
        if x >= area.left() - 1.0 && x <= area.right() {
            ui.painter().vline(x, Rangef::new(rr.top() + 9.0, r.bottom()), Stroke::new(1.4, TEXT));
            ui.painter().add(Shape::convex_polygon(
                vec![
                    pos2(x - 5.0, rr.top() + 5.0),
                    pos2(x + 5.0, rr.top() + 5.0),
                    pos2(x + 5.0, rr.top() + 13.0),
                    pos2(x, rr.top() + 18.0),
                    pos2(x - 5.0, rr.top() + 13.0),
                ],
                TEXT,
                Stroke::NONE,
            ));
        }

        /* track heads */
        let hr = Rect::from_min_max(pos2(r.left(), lane.top()), pos2(area.left(), r.bottom()));
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(r.left(), area.top()), hr.max).with_max_y(hr.bottom() - 6.0),
            0.0,
            PANEL,
        );
        ui.painter().vline(
            area.left() - 0.5,
            Rangef::new(area.top(), r.bottom()),
            Stroke::new(1.0, Color32::from_gray(33)),
        );
        for w in &rows {
            let q = Rect::from_min_size(pos2(r.left(), top + w.y), vec2(HEAD - 6.0, w.h));
            if q.bottom() < hr.top() || q.top() > hr.bottom() {
                continue;
            }
            let mut u = ui.new_child(
                UiBuilder::new()
                    .max_rect(q)
                    .layout(Layout::left_to_right(Align::Center))
                    .id_salt(("th", self.p.tracks[w.track].id)),
            );
            u.set_clip_rect(hr);
            u.spacing_mut().item_spacing.x = 0.0;
            u.add_space(8.0);
            let main = w.track == main;
            let t = &mut self.p.tracks[w.track];
            if icon(&mut u, if t.locked { ic::LOCK } else { ic::UNLOCK }, "Lock the track", true, t.locked).clicked() {
                t.locked = !t.locked;
            }
            if t.kind == TrackKind::Visual
                && icon(&mut u, if t.hidden { ic::EYE_OFF } else { ic::EYE }, "Hide the track", true, t.hidden)
                    .clicked()
            {
                t.hidden = !t.hidden;
            }
            if (t.kind == TrackKind::Audio || main || w.h > 40.0)
                && icon(&mut u, if t.muted { ic::MUTE } else { ic::VOLUME }, "Mute the track", true, t.muted).clicked()
            {
                t.muted = !t.muted;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_clip(
        &mut self,
        ui: &Ui,
        p: &Painter,
        c: &Clip,
        q: Rect,
        h: f32,
        audio: bool,
        on: bool,
        dim: bool,
        area: Rect,
    ) {
        let base = kind_col(c, audio);
        let px = self.px;
        let see = q.intersect(area.with_min_y(q.top()));
        let p = p.with_clip_rect(p.clip_rect().intersect(q));
        p.rect_filled(q, 5.0, base);
        let m = c.media().and_then(|m| self.p.media(m)).cloned();
        let small = h < 40.0;
        let bar = if small { h } else { 16.0 };
        if let Some(m) = &m {
            if !audio {
                let body = Rect::from_min_max(
                    pos2(q.left(), q.top() + bar),
                    pos2(q.right(), q.bottom() - if m.has_audio { 12.0 } else { 0.0 }),
                );
                let tw = (body.height() * m.w as f32 / m.h.max(1) as f32).max(12.0);
                let step = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0]
                    .into_iter()
                    .find(|s| *s * px as f64 >= tw as f64 * 0.8)
                    .unwrap_or(60.0);
                let mut i = ((see.left() - q.left()) / tw).floor() as i64;
                loop {
                    let x = q.left() + i as f32 * tw;
                    if x > see.right() {
                        break;
                    }
                    let lt = ((x - q.left() + tw * 0.5) / px) as f64;
                    if let Some(t) = self.thumb(ui.ctx(), m, c.source_time(lt.min(c.dur)), step.min(1.0)) {
                        p.image(
                            t,
                            Rect::from_min_size(pos2(x, body.top()), vec2(tw, body.height())),
                            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    i += 1;
                }
            }
            if m.has_audio
                && let Some(s) = self.pool.loaded_sound(m.id)
            {
                let b = if audio { q.with_min_y(q.top() + bar) } else { q.with_min_y(q.bottom() - 12.0) };
                if !audio {
                    p.rect_filled(b, 0.0, mix(base, Color32::BLACK, 0.25));
                }
                let col = mix(base, Color32::WHITE, if audio { 0.5 } else { 0.4 });
                let mut x = (see.left() / 2.0).floor() * 2.0;
                let per = |t: f64| (c.source_time(t) * RATE as f64 / PEAK as f64).max(0.0) as usize;
                while x < see.right() {
                    let lt = ((x - q.left()) / px) as f64;
                    if lt >= 0.0 && lt <= c.dur {
                        let (a, z) = (per(lt), per(lt + 2.0 / px as f64));
                        let (a, z) = (a.min(z), a.max(z).max(a.min(z) + 1));
                        if a < s.peaks.len() {
                            let mut g = c.volume.at(lt);
                            if c.fade_in > 0.0 {
                                g *= (lt / c.fade_in).min(1.0) as f32;
                            }
                            if c.fade_out > 0.0 {
                                g *= ((c.dur - lt) / c.fade_out).min(1.0) as f32;
                            }
                            let v = s.peaks[a..z.min(s.peaks.len())].iter().fold(0f32, |a, b| a.max(*b)) * g;
                            let hh = (v.min(1.0) * (b.height() - 2.0)).max(0.6);
                            p.vline(x + 1.0, Rangef::new(b.bottom() - hh, b.bottom()), Stroke::new(1.5, col));
                        }
                    }
                    x += 2.0;
                }
                if audio {
                    for t in self.beats(c) {
                        let x = q.left() + ((t - c.start) as f32) * px;
                        if x > see.left() - 3.0 && x < see.right() + 3.0 {
                            p.circle_filled(pos2(x, q.bottom() - 4.0), 2.2, Color32::from_rgb(255, 208, 92));
                        }
                    }
                }
            }
            if !m.path.exists() {
                p.rect_filled(q, 5.0, Color32::from_black_alpha(150));
                p.text(
                    pos2(see.left() + 8.0, q.center().y),
                    Align2::LEFT_CENTER,
                    "File is missing",
                    FontId::proportional(12.0),
                    ACCENT,
                );
            }
        }
        let name = match &c.kind {
            ClipKind::Text(d) => d.blocks.iter().map(|b| b.text.replace('\n', " ")).collect::<Vec<_>>().join(" "),
            _ => c.name.clone(),
        };
        let ico = match &c.kind {
            ClipKind::Text(_) => ic::TYPE,
            ClipKind::Effect => ic::SPARKLES,
            _ if audio => ic::MUSIC,
            _ => "",
        };
        let mut x = q.left().max(area.left()) + if on && !small { 15.0 } else { 7.0 };
        let y = if small { q.center().y } else { q.top() + bar / 2.0 };
        if !small && !audio {
            p.rect_filled(q.with_max_y(q.top() + bar), CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }, base);
        }
        if !ico.is_empty() {
            p.text(pos2(x, y), Align2::LEFT_CENTER, ico, icons(11.0), TEXT);
            x += 16.0;
        }
        let a = p.text(pos2(x, y), Align2::LEFT_CENTER, &name, FontId::proportional(11.0), TEXT);
        x = a.right() + 8.0;
        let sp = c.speed.mean();
        if m.is_some() && ((sp - 1.0).abs() > 0.004 || !c.speed.is_constant()) {
            let a = p.text(
                pos2(x, y),
                Align2::LEFT_CENTER,
                if c.speed.is_constant() { format!("{sp:.2}×") } else { "Ramp".into() },
                FontId::proportional(11.0),
                Color32::from_rgb(255, 208, 92),
            );
            x = a.right() + 8.0;
        }
        if m.is_some() && !c.fx.is_empty() {
            p.text(pos2(x, y), Align2::LEFT_CENTER, ic::SPARKLES, icons(11.0), Color32::from_rgb(255, 208, 92));
        }
        if m.is_some() && !audio && !c.speed.is_constant() {
            let mut l = vec![];
            for i in 0..=60 {
                let u = i as f32 / 60.0;
                let v = (c.speed.at(u).max(0.05).log2() + 3.3) / 6.6;
                l.push(pos2(q.left() + u * q.width(), q.bottom() - 14.0 - v.clamp(0.0, 1.0) * (h - bar - 18.0)));
            }
            p.add(Shape::line(l, Stroke::new(1.5, Color32::from_rgb(255, 208, 92))));
        }
        for t in c.key_times() {
            let k = pos2(q.left() + t as f32 * px, q.bottom() - 6.0);
            p.add(Shape::convex_polygon(
                vec![k + vec2(0.0, -4.0), k + vec2(4.0, 0.0), k + vec2(0.0, 4.0), k + vec2(-4.0, 0.0)],
                TEXT,
                Stroke::new(1.0, Color32::from_black_alpha(140)),
            ));
        }
        for (l, a) in [(c.fade_in, true), (c.fade_out, false)] {
            if l > 0.0 {
                let w = l as f32 * px;
                let t = if audio { q.top() } else { q.bottom() - 12.0 };
                let v = if a {
                    vec![pos2(q.left(), q.bottom()), pos2(q.left(), t), pos2(q.left() + w, t)]
                } else {
                    vec![pos2(q.right(), q.bottom()), pos2(q.right() - w, t), pos2(q.right(), t)]
                };
                p.add(Shape::convex_polygon(v, Color32::from_black_alpha(90), Stroke::NONE));
            }
        }
        if dim {
            p.rect_filled(q, 5.0, Color32::from_black_alpha(130));
        }
        if on {
            p.rect_stroke(q, 5.0, Stroke::new(1.8, TEXT), StrokeKind::Inside);
            for x in [q.left() + 3.5, q.right() - 3.5] {
                p.vline(x, Rangef::point(q.center().y).expand(6.0), Stroke::new(2.0, TEXT));
            }
        }
    }

    fn drag(&mut self, ui: &Ui, rows: &[Row], top: f32, lane: Rect, at: impl Fn(f32) -> f64) {
        let Some(mut a) = self.act.take() else { return };
        let down = ui.input(|i| i.pointer.any_down());
        let Some(q) = ui.input(|i| i.pointer.interact_pos()) else { return };
        let t = at(q.x);
        if (t - a.grab).abs() as f32 * self.px > 3.0 {
            a.started = true;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.p = a.base;
            return;
        }
        if a.started
            || q.y > 0.0
                && a.how == How::Move
                && ui.input(|i| i.pointer.press_origin()).is_some_and(|o| (o.y - q.y).abs() > 10.0)
        {
            a.started = true;
            let d = t - a.grab;
            self.p = a.base.clone();
            let all = self.sticky(&a.ids);
            let Some(o) = a.base.clip(a.id).cloned() else { return };
            let fps = self.p.fps;
            match a.how {
                How::Move => {
                    let first = a.ids.iter().filter_map(|i| a.base.clip(*i)).map(|c| c.start).fold(f64::MAX, f64::min);
                    let mut to = (o.start + d).max(o.start - first);
                    let mut best: Option<(f64, f64, f64)> = None;
                    for (at, pull) in [(0.0, 1.0), (o.dur, 1.0)]
                        .into_iter()
                        .chain(o.kill.filter(|k| *k > 0.0 && *k < o.dur).map(|k| (k, 0.4)))
                    {
                        let s = self.stick(to + at, 8.0, &all);
                        if let Some(l) = self.snap_line {
                            let e = (s - to - at).abs() * pull;
                            if best.is_none_or(|b| e < b.0) {
                                best = Some((e, s - at, l));
                            }
                        }
                    }
                    if let Some((_, s, l)) = best {
                        to = s;
                        self.snap_line = Some(l);
                    } else {
                        to = self.p.snap(to);
                        self.snap_line = None;
                    }
                    let by = to - o.start;
                    let home = a.base.find(a.id).map_or(0, |f| f.0);
                    let kind = a.base.tracks[home].kind;
                    let hit = rows.iter().find(|w| q.y >= top + w.y - 3.0 && q.y < top + w.y + w.h + 3.0).map(|w| w.id);
                    let row = hit.and_then(|id| self.p.tracks.iter().position(|t| t.id == id));
                    // a track that only exists while dragging counts as above
                    let above = q.y < top + 4.0 || hit.is_some() && row.is_none();
                    let target = if a.ids.len() > 1 {
                        None
                    } else if above && kind == TrackKind::Visual {
                        Some(usize::MAX)
                    } else {
                        row.filter(|r| self.p.tracks.get(*r).is_some_and(|t| t.kind == kind && !t.locked))
                    };
                    let main = self.main_track();
                    let mut moved = vec![];
                    for id in &a.ids {
                        if let Some((k, i)) = self.p.find(*id) {
                            let tid = self.p.tracks[k].id;
                            let c = self.p.tracks[k].clips.remove(i);
                            moved.push((tid, c));
                        }
                    }
                    if self.magnet && moved.iter().any(|m| m.0 == self.p.tracks[main].id) {
                        self.pack();
                    }
                    for (tid, mut c) in moved {
                        c.start = (c.start + by).max(0.0);
                        let k = self.p.tracks.iter().position(|t| t.id == tid).unwrap_or(0);
                        let id = c.id;
                        match target {
                            Some(usize::MAX) => {
                                let n = self
                                    .p
                                    .tracks
                                    .iter()
                                    .rposition(|t| t.kind == TrackKind::Visual)
                                    .map_or(0, |i| i + 1);
                                let free = self.p.tracks[n - 1].clips.is_empty() && n > 1;
                                let n = if free { n - 1 } else { self.p.add_track(kind, n) };
                                self.p.place(c, Some(n), kind);
                            }
                            _ => {
                                let k = target.unwrap_or(k);
                                if self.magnet && k == main && !matches!(c.kind, ClipKind::Effect) {
                                    // slot in between
                                    c.trans = None;
                                    let mid = t;
                                    let cl = &mut self.p.tracks[main].clips;
                                    let n = cl.iter().position(|x| mid < x.start + x.dur / 2.0).unwrap_or(cl.len());
                                    let s = if n < cl.len() {
                                        cl[n].start - 1e-6
                                    } else {
                                        cl.last().map_or(0.0, |l| l.end() + 1e-6)
                                    };
                                    c.start = s;
                                    cl.insert(n, c);
                                    self.pack();
                                    self.snap_line = self.p.clip(id).map(|c| c.start);
                                } else {
                                    self.p.place(c, Some(k), kind);
                                }
                            }
                        }
                    }
                }
                How::Front => {
                    let to = self.stick(o.start + d, 8.0, &all);
                    let (k, i) = self.p.find(a.id).unwrap_or((0, 0));
                    let magnet = self.magnet && k == self.main_track();
                    let lim = if i > 0 && !magnet {
                        self.p.tracks[k].clips[i - 1].end()
                    } else if magnet {
                        f64::MIN
                    } else {
                        0.0
                    };
                    let mut by = (to - o.start).max(lim - o.start);
                    if let ClipKind::Media { media, offset } = o.kind
                        && self.p.media(media).is_some_and(|m| m.kind != MediaKind::Image)
                    {
                        let room = if o.speed.reverse {
                            self.p.media(media).map_or(0.0, |m| m.dur) - offset - o.dur * o.speed.mean()
                        } else {
                            offset
                        } / o.speed.at(0.0).max(0.01) as f64;
                        by = by.max(-room);
                    }
                    let by = by.min(o.dur - 1.0 / fps);
                    if let Some(c) = self.p.clip_mut(a.id) {
                        if by >= 0.0 {
                            c.trim_front(by);
                        } else {
                            c.start += by;
                            let grow = -by * c.speed.at(0.0) as f64;
                            c.dur -= by;
                            if let ClipKind::Media { offset, .. } = &mut c.kind
                                && !c.speed.reverse
                            {
                                *offset = (*offset - grow).max(0.0);
                            }
                            c.shift_keys(-by);
                        }
                    }
                    self.pack();
                }
                How::Back => {
                    let to = self.stick(o.end() + d, 8.0, &all);
                    let (k, i) = self.p.find(a.id).unwrap_or((0, 0));
                    let magnet = self.magnet && k == self.main_track();
                    let lim = self.p.tracks[k].clips.get(i + 1).filter(|_| !magnet).map_or(f64::MAX, |n| n.start);
                    let mut dur = to.min(lim) - o.start;
                    if let Some(m) = o.media().and_then(|m| self.p.media(m))
                        && m.kind != MediaKind::Image
                    {
                        let left = if o.speed.reverse {
                            o.dur + o.offset() / o.speed.mean()
                        } else {
                            (m.dur - o.offset()) / o.speed.mean()
                        };
                        dur = dur.min((left * fps).floor() / fps);
                    }
                    if let Some(c) = self.p.clip_mut(a.id) {
                        c.trim_back(dur.max(1.0 / fps));
                    }
                    self.pack();
                    let e = self.p.clip(a.id).map(|c| c.end());
                    if self.snap_line.is_some() {
                        self.snap_line = e;
                    }
                }
                How::Trans => {
                    let max = self.p.find(a.id).map_or(1.0, |(k, i)| {
                        let c = &self.p.tracks[k].clips;
                        c[i].dur.min(c[i.max(1) - 1].dur)
                    });
                    let press = ui.input(|i| i.pointer.press_origin()).map_or(q.x, |p| p.x);
                    let was = o.trans.as_ref().map_or(0.5, |t| t.dur);
                    let side = if at(press) < a.grab { -1.0 } else { 1.0 };
                    let v = self.p.snap(within(was + (t - at(press)) * 2.0 * side, 2.0 / fps, max));
                    if let Some(x) = self.p.clip_mut(a.id).and_then(|c| c.trans.as_mut()) {
                        x.dur = v;
                    }
                }
                How::Kill => {
                    let to = self.stick(t, 8.0, &all);
                    let f = 1.0 / fps;
                    if let Some(c) = self.p.clip_mut(a.id) {
                        let k = within(to - c.start, f, c.dur - f);
                        c.set_kill(k);
                    }
                }
                How::FadeIn => {
                    if let Some(c) = self.p.clip_mut(a.id) {
                        c.fade_in = within(t - c.start, 0.0, c.dur - c.fade_out);
                    }
                }
                How::FadeOut => {
                    if let Some(c) = self.p.clip_mut(a.id) {
                        c.fade_out = within(c.end() - t, 0.0, c.dur - c.fade_in);
                    }
                }
            }
            if q.x > lane.right() - 24.0 {
                self.scroll.x += 9.0;
                ui.ctx().request_repaint();
            } else if q.x < lane.left() + 24.0 && self.scroll.x > 0.0 {
                self.scroll.x = (self.scroll.x - 9.0).max(0.0);
                ui.ctx().request_repaint();
            }
        }
        if down {
            self.act = Some(a);
        } else {
            self.p.prune_tracks();
            self.pack();
            self.snap_line = None;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn drop_item(
        &mut self,
        ui: &Ui,
        p: &Painter,
        rows: &[Row],
        top: f32,
        lane: Rect,
        tx: impl Fn(f64) -> f32,
        at: impl Fn(f32) -> f64,
    ) {
        let Some(it) = DragAndDrop::payload::<Item>(ui.ctx()) else { return };
        let Some(q) = ui.input(|i| i.pointer.interact_pos()) else { return };
        let up = ui.input(|i| i.pointer.any_released());
        let t = at(q.x).max(0.0);
        let row = rows.iter().find(|w| q.y >= top + w.y - 2.0 && q.y < top + w.y + w.h + 3.0);
        let mark = |r: Rect| {
            p.rect_filled(r, 5.0, ACCENT.gamma_multiply(0.22));
            p.rect_stroke(r, 5.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
        };
        ui.ctx().request_repaint();
        if up {
            DragAndDrop::clear_payload(ui.ctx());
        }
        match *it {
            Item::Trans(i) => {
                let mut best: Option<(f32, Id, Rect)> = None;
                for w in rows {
                    let tr = &self.p.tracks[w.track];
                    if tr.kind != TrackKind::Visual || tr.locked {
                        continue;
                    }
                    for (n, c) in tr.clips.iter().enumerate() {
                        if tr.before(n).is_none() {
                            continue;
                        }
                        let m = pos2(tx(c.start), top + w.y + w.h / 2.0);
                        let d = m.distance(q);
                        if best.is_none_or(|b| d < b.0) {
                            best = Some((
                                d,
                                c.id,
                                Rect::from_center_size(
                                    m,
                                    vec2((presets::TRANSITIONS[i].dur as f32 * self.px).max(22.0), w.h),
                                ),
                            ));
                        }
                    }
                }
                if let Some((d, id, r)) = best
                    && d < 160.0
                {
                    mark(r);
                    if up {
                        self.set_trans(id, i);
                    }
                } else if up {
                    self.say("Drop transitions on a cut between two clips.", true);
                }
            }
            _ => {
                if let (Item::Effect(_) | Item::Look(_), Some(w)) = (*it, row)
                    && !match *it {
                        Item::Effect(i) => presets::EFFECTS[i].kill > 0.0,
                        Item::OwnFx(i) => self.own.fx.get(i).is_some_and(|x| x.kill.is_some()),
                        _ => false,
                    }
                    && let Some(c) = self.p.tracks[w.track]
                        .clips
                        .iter()
                        .find(|c| c.start <= t && c.end() > t && !matches!(c.kind, ClipKind::Effect))
                        .filter(|_| self.p.tracks[w.track].kind == TrackKind::Visual)
                {
                    let id = c.id;
                    mark(Rect::from_x_y_ranges(tx(c.start)..=tx(c.end()), top + w.y..=top + w.y + w.h));
                    if up {
                        self.give(id, *it);
                    }
                    return;
                }
                let all = self.sticky(&[]);
                let s = self.stick(t, 9.0, &all);
                let nx = self.p.next;
                let Some((c, kind)) = self.make(*it, s) else { return };
                if !up {
                    self.p.next = nx;
                }
                let main = self.main_track();
                let row = row.filter(|w| self.p.tracks[w.track].kind == kind && !self.p.tracks[w.track].locked);
                let slot = self.magnet
                    && c.media().is_some()
                    && kind == TrackKind::Visual
                    && (row.is_some_and(|w| w.track == main) || self.p.tracks[main].clips.is_empty());
                let (y, h) = row.map_or((q.y - top - 20.0, 40.0), |w| (w.y, w.h));
                if slot {
                    let cl = &self.p.tracks[main].clips;
                    let n = cl.iter().position(|x| t < x.start + x.dur / 2.0).unwrap_or(cl.len());
                    let s = if n < cl.len() { cl[n].start } else { cl.last().map_or(0.0, |l| l.end()) };
                    let w = rows.iter().find(|w| w.track == main);
                    if let Some(w) = w {
                        mark(Rect::from_x_y_ranges(tx(s)..=tx(s + c.dur), top + w.y..=top + w.y + w.h));
                    }
                    if up {
                        let empty = cl.is_empty();
                        let mut c = c;
                        c.start = s - 1e-6;
                        let id = c.id;
                        self.p.tracks[main].clips.insert(n, c);
                        self.pack();
                        self.sel = vec![id];
                        if empty {
                            self.fit = true;
                        }
                    }
                } else {
                    mark(Rect::from_x_y_ranges(tx(c.start)..=tx(c.end()), top + y..=top + y + h));
                    if up {
                        let from = match row {
                            Some(w) => w.track,
                            None if kind == TrackKind::Visual => {
                                let n = self
                                    .p
                                    .tracks
                                    .iter()
                                    .rposition(|t| t.kind == TrackKind::Visual)
                                    .map_or(0, |i| i + 1);
                                self.p.add_track(kind, n)
                            }
                            None => 0,
                        };
                        let id = self.p.place(c, Some(from), kind);
                        self.sel = vec![id];
                        self.side = match *it {
                            Item::Text(_) => Side::Text,
                            Item::Media(_) => self.side,
                            _ => Side::Effects,
                        };
                        self.sel_trans = None;
                        self.p.prune_tracks();
                        if self.p.tracks.iter().map(|t| t.clips.len()).sum::<usize>() == 1 {
                            self.fit = true;
                        }
                    }
                }
            }
        }
        let _ = lane;
    }

    fn tools(&mut self, ui: &mut Ui, r: Rect) {
        let mut u = ui.new_child(
            UiBuilder::new().max_rect(r.shrink2(vec2(9.0, 4.0))).layout(Layout::left_to_right(Align::Center)),
        );
        let u = &mut u;
        u.spacing_mut().item_spacing.x = 2.0;
        let any = !self.sel.is_empty() || self.sel_trans.is_some() || self.sel_gap.is_some();
        let some = self.p.dur() > 0.0;
        if icon(u, ic::SCISSORS, "Split at the playhead  S", some, false).clicked() {
            self.split();
        }
        if icon(u, ic::TRASH, "Delete  Del", any, false).clicked() {
            self.delete();
        }
        if icon(u, ic::COPY, "Duplicate  Ctrl D", !self.sel.is_empty(), false).clicked() {
            self.copy();
            self.paste(true);
        }
        if icon(u, ic::FLAG, "Marker at the playhead  M", some, false).clicked() {
            let t = self.time();
            if !self.p.markers.contains(&t) {
                self.p.markers.push(t);
                self.p.markers.sort_by(f64::total_cmp);
            }
        }
        let w = 250.0;
        let mut v = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(pos2(r.right() - w - 9.0, r.top() + 4.0), r.max - vec2(9.0, 4.0)))
                .layout(Layout::right_to_left(Align::Center)),
        );
        let v = &mut v;
        v.spacing_mut().item_spacing.x = 3.0;
        if icon(v, ic::MAXIMIZE, "Fit the whole edit  F", true, false).clicked() {
            self.fit = true;
        }
        if icon(v, ic::ZOOM_IN, "Zoom in  +", true, false).clicked() {
            self.zoom(1.4);
        }
        let (z, s) = v.allocate_exact_size(vec2(84.0, 24.0), Sense::click_and_drag());
        let k = (self.px / 4.0).ln() / 600f32.ln();
        if (s.dragged() || s.clicked())
            && let Some(q) = s.interact_pointer_pos()
        {
            let k2 = ((q.x - z.left()) / z.width()).clamp(0.0, 1.0);
            self.zoom(600f32.powf(k2 - k));
        }
        let y = z.center().y;
        v.painter().line_segment([pos2(z.left(), y), pos2(z.right(), y)], Stroke::new(3.0, HOVER));
        v.painter().circle_filled(pos2(z.left() + z.width() * k.clamp(0.0, 1.0), y), 5.0, TEXT);
        if icon(v, ic::ZOOM_OUT, "Zoom out  −", true, false).clicked() {
            self.zoom(1.0 / 1.4);
        }
        v.add_space(6.0);
        if icon(v, ic::LAYERS, "Keep the main track free of gaps", true, self.magnet).clicked() {
            self.magnet = !self.magnet;
            self.pack();
        }
        if icon(v, ic::MAGNET, "Snap to cuts, markers and beats  N", true, self.snap).clicked() {
            self.snap = !self.snap;
        }
    }
}
/// Like clamp, but does not panic when the range is empty, as on a clip of one frame.
pub(super) fn within(v: f64, lo: f64, hi: f64) -> f64 {
    v.min(hi).max(lo)
}
fn q_near(ui: &Ui, c: Pos2) -> bool {
    ui.input(|i| i.pointer.hover_pos()).is_some_and(|p| (p.x - c.x).abs() < 15.0 && (p.y - c.y).abs() < 26.0)
}
