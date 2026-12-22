//! The picture, its transport, and handles for moving things on it.
use super::*;
use crate::motion::{apply, project};
pub struct Grab {
    id: Id,
    how: u8,
    from: Pos2,
    tf: Transform,
    c: Pos2,
}
impl App {
    pub(super) fn viewer(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let foot = 42.0;
        let room = Rect::from_min_max(r.min + vec2(12.0, 12.0), r.max - vec2(12.0, foot + 4.0));
        let asp = self.p.w as f32 / self.p.h as f32;
        let s = if room.width() / room.height() > asp {
            vec2(room.height() * asp, room.height())
        } else {
            vec2(room.width(), room.width() / asp)
        };
        let ppp = ui.ctx().pixels_per_point();
        let pic = Rect::from_center_size(room.center(), s);
        let pic =
            Rect::from_min_size(pos2((pic.left() * ppp).round() / ppp, (pic.top() * ppp).round() / ppp), pic.size());
        self.draw_picture(ui, pic);
        if self.p.dur() == 0.0 {
            ui.painter().rect_filled(pic, 0.0, Color32::BLACK);
            ui.painter().text(
                pic.center(),
                Align2::CENTER_CENTER,
                "Import a clip and add it to the timeline",
                FontId::proportional(13.0),
                FAINT,
            );
        }
        self.handles(ui, room, pic);
        self.transport(ui, Rect::from_min_max(pos2(r.left(), r.bottom() - foot), r.max));
    }
    fn draw_picture(&mut self, ui: &mut Ui, r: Rect) {
        let ppp = ui.ctx().pixels_per_point();
        let mut h = (r.height() * ppp).round().clamp(16.0, self.p.h as f32) as u32;
        let mut w = (r.width() * ppp).round().clamp(16.0, self.p.w as f32) as u32;
        let play = self.player.playing();
        if play && h > 1080 {
            w = w * 1080 / h;
            h = 1080;
        }
        let size = [w, h];
        if self.view.as_ref().is_none_or(|v| v.2 != size) {
            let t = self.eng.g.dev.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let v = t.create_view(&Default::default());
            let mut rd = self.rd.write();
            let id = match &self.view {
                Some(o) => {
                    rd.update_egui_texture_from_wgpu_texture(&self.eng.g.dev, &v, wgpu::FilterMode::Linear, o.1);
                    o.1
                }
                None => rd.register_native_texture(&self.eng.g.dev, &v, wgpu::FilterMode::Linear),
            };
            drop(rd);
            self.view = Some((t, id, size));
            self.eng.g.forget_spares();
            self.drawn = None;
        }
        let t = self.time().min((self.p.dur() - 0.5 / self.p.fps).max(0.0));
        let (news, wait) = self.pool.stir();
        if wait {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
        }
        // while the playhead is being dragged stay on the fast path; settle on the exact picture afterwards
        let busy = play || ui.input(|i| i.pointer.any_down()) || self.act.is_some();
        self.still_for = if busy { 0 } else { self.still_for + 1 };
        let fine = self.still_for > 2;
        if !busy && !fine {
            ui.ctx().request_repaint();
        }
        let same = self
            .drawn
            .as_ref()
            .is_some_and(|d| d.1 == t.to_bits() && d.2 == fine && d.3 == news && d.4 == size && d.0 == self.p);
        if !same {
            self.eng.mode = if crate::audio::filming() {
                Mode::Export
            } else if fine {
                Mode::Still
            } else {
                Mode::Play
            };
            let x = self.eng.render(&self.p, t, w, h);
            if let Some(v) = &self.view {
                self.eng.present(
                    &x,
                    &v.0.create_view(&Default::default()),
                    wgpu::TextureFormat::Rgba8Unorm,
                    w,
                    h,
                    0.0,
                    255.0,
                    false,
                );
            }
            self.eng.g.recycle(x);
            self.drawn = Some((self.p.clone(), t.to_bits(), fine, news, size));
        }
        if let Some(v) = &self.view {
            ui.painter().image(v.1, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
    /// Corners of a clip on the picture.
    fn outline(&mut self, c: &Clip, pic: Rect) -> Option<[Pos2; 4]> {
        let asp = self.p.w as f32 / self.p.h as f32;
        let (hw, hh) = match &c.kind {
            ClipKind::Text(d) => {
                let s = self.eng.text_size(d, asp);
                (s.0 + 0.02, s.1 + 0.03)
            }
            ClipKind::Media { media, .. } => {
                let m = self.p.media(*media)?;
                if m.kind == MediaKind::Audio {
                    return None;
                }
                let s = placed(m.w as f32, m.h as f32, asp, c.fill);
                (s.0 / 2.0, s.1 / 2.0)
            }
            _ => return None,
        };
        let m = project(&base_pose(&c.tf, self.time() - c.start));
        Some([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
            let p = apply(&m, x * hw, y * hh);
            pic.center() + vec2(p.0, p.1) * pic.height()
        }))
    }
    fn handles(&mut self, ui: &mut Ui, room: Rect, pic: Rect) {
        let t = self.time();
        let live: Vec<Clip> = self
            .p
            .tracks
            .iter()
            .filter(|k| k.kind == TrackKind::Visual && !k.hidden && !k.locked)
            .flat_map(|k| k.clips.iter().filter(|c| c.covers(t) && !matches!(c.kind, ClipKind::Effect)).cloned())
            .collect();
        let s = ui.interact(room, ui.id().with("stage"), Sense::click_and_drag());
        let one = live.iter().rev().find(|c| self.sel.contains(&c.id)).cloned();
        let quad = one.as_ref().and_then(|c| self.outline(c, pic));
        let ptr = s.interact_pointer_pos().or(s.hover_pos());
        let corner = |q: &[Pos2; 4], p: Pos2| q.iter().any(|c| c.distance(p) < 11.0);
        let turn = |q: &[Pos2; 4]| {
            let m = q[2] + (q[3] - q[2]) * 0.5;
            let up = (q[3] - q[0]).normalized();
            if m.y + up.y * 20.0 > pic.bottom() + 4.0 { m - up * 22.0 } else { m + up * 20.0 }
        };
        if let (Some(q), Some(p)) = (&quad, ptr) {
            if corner(q, p) {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe);
            } else if turn(q).distance(p) < 11.0 {
                ui.ctx().set_cursor_icon(CursorIcon::Alias);
            } else if inside(q, p) {
                ui.ctx().set_cursor_icon(CursorIcon::Move);
            }
        }
        let press = ui.input(|i| i.pointer.press_origin());
        if s.drag_started()
            && let Some(p) = press
        {
            let mut c = one.clone();
            let mut how = 0;
            if let (Some(_), Some(q)) = (&c, &quad) {
                how = if corner(q, p) {
                    2
                } else if turn(q).distance(p) < 11.0 {
                    3
                } else if inside(q, p) {
                    1
                } else {
                    0
                };
            }
            if how == 0 {
                c = live.iter().rev().find(|c| self.outline(c, pic).is_some_and(|q| inside(&q, p))).cloned();
                how = 1;
            }
            if let Some(c) = c {
                self.player.pause();
                self.sel = vec![c.id];
                self.sel_trans = None;
                let b = base_pose(&c.tf, t - c.start);
                self.grab = Some(Grab {
                    id: c.id,
                    how,
                    from: p,
                    tf: c.tf.clone(),
                    c: pic.center() + vec2(b.x, b.y) * pic.height(),
                });
            }
        }
        if s.dragged()
            && let (Some(g), Some(p)) = (&self.grab, ptr)
        {
            let lt = t - self.p.clip(g.id).map_or(0.0, |c| c.start);
            let mut f = g.tf.clone();
            let h = pic.height();
            let free = ui.input(|i| i.modifiers.alt);
            let mut lines = vec![];
            match g.how {
                1 => {
                    let d = (p - g.from) / h;
                    let (mut x, mut y) = (g.tf.x.at(lt) + d.x, g.tf.y.at(lt) + d.y);
                    if !free {
                        if x.abs() < 0.013 {
                            x = 0.0;
                            lines.push([pic.center_top(), pic.center_bottom()]);
                        }
                        if y.abs() < 0.013 {
                            y = 0.0;
                            lines.push([pic.left_center(), pic.right_center()]);
                        }
                    }
                    f.x.set(lt, x);
                    f.y.set(lt, y);
                }
                2 => {
                    let k = p.distance(g.c) / g.from.distance(g.c).max(4.0);
                    f.scale.set(lt, (g.tf.scale.at(lt) * k).clamp(0.02, 20.0));
                }
                _ => {
                    let a = (p - g.c).angle() - (g.from - g.c).angle();
                    let mut r = g.tf.rot.at(lt) + a.to_degrees();
                    if !free && (r / 45.0 - (r / 45.0).round()).abs() < 0.07 {
                        r = (r / 45.0).round() * 45.0;
                    }
                    f.rot.set(lt, r);
                }
            }
            for l in lines {
                ui.painter().line_segment(l, Stroke::new(1.0, ACCENT));
            }
            let id = g.id;
            if let Some(c) = self.p.clip_mut(id) {
                c.tf = f;
            }
        }
        if s.drag_stopped() {
            self.grab = None;
        }
        if s.clicked()
            && let Some(p) = ptr
        {
            match live.iter().rev().find(|c| self.outline(c, pic).is_some_and(|q| inside(&q, p))) {
                Some(c) => {
                    self.sel = vec![c.id];
                    self.sel_trans = None;
                }
                None => self.sel.clear(),
            }
        }
        if twice(&s) && one.as_ref().is_some_and(|c| matches!(c.kind, ClipKind::Text(_))) {
            self.side = Side::Text;
            ui.memory_mut(|m| m.request_focus(EId::new("words-0")));
        }
        if !self.player.playing()
            && let Some(c) = self.sel.first().and_then(|i| self.p.clip(*i)).filter(|c| c.covers(t)).cloned()
            && let Some(q) = self.outline(&c, pic)
        {
            let p = ui.painter().with_clip_rect(room.expand(8.0));
            p.add(Shape::closed_line(q.to_vec(), Stroke::new(1.3, TEXT)));
            let k = turn(&q);
            p.circle_filled(k, 5.0, TEXT);
            p.circle_filled(k, 2.2, PANEL);
            for c in q {
                p.circle(c, 5.0, TEXT, Stroke::new(1.0, Color32::from_black_alpha(90)));
            }
        }
        if let Some(it) = s.dnd_release_payload::<Item>() {
            self.add(*it);
        }
    }
    fn transport(&mut self, ui: &mut Ui, r: Rect) {
        let t = self.time();
        let y = r.center().y;
        let p = ui.painter();
        let a =
            p.text(pos2(r.left() + 14.0, y), Align2::LEFT_CENTER, stamp(t, self.p.fps), FontId::monospace(12.5), TEXT);
        p.text(
            pos2(a.right() + 8.0, y),
            Align2::LEFT_CENTER,
            stamp(self.p.dur(), self.p.fps),
            FontId::monospace(12.5),
            FAINT,
        );
        let mut u = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_center_size(r.center(), vec2(168.0, 30.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        u.spacing_mut().item_spacing.x = 5.0;
        let f = 1.0 / self.p.fps;
        if icon(&mut u, ic::SKIP_BACK, "To the start  Home", true, false).clicked() {
            self.go(0.0);
        }
        if icon(&mut u, ic::STEP_BACK, "One frame back  ←", true, false).clicked() {
            self.player.pause();
            self.go(t - f);
        }
        let (b, s) = u.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
        u.painter().circle_filled(b.center(), 15.0, if s.hovered() { Color32::WHITE } else { TEXT });
        u.painter().text(
            b.center() + vec2(if self.player.playing() { 0.0 } else { 1.0 }, 0.0),
            Align2::CENTER_CENTER,
            if self.player.playing() { ic::PAUSE } else { ic::PLAY },
            icons(15.0),
            BG,
        );
        if s.on_hover_text("Play  Space").clicked() {
            self.toggle();
        }
        if icon(&mut u, ic::STEP_FORWARD, "One frame on  →", true, false).clicked() {
            self.player.pause();
            self.go(t + f);
        }
        if icon(&mut u, ic::SKIP_FORWARD, "To the end  End", true, false).clicked() {
            let d = self.p.dur();
            self.go(d);
        }
        let v = self.player.level();
        let m = Rect::from_min_size(pos2(r.right() - 84.0, y - 2.0), vec2(70.0, 4.0));
        ui.painter().rect_filled(m, 2.0, RAISED);
        let db = ((20.0 * v.max(1e-4).log10() + 48.0) / 48.0).clamp(0.0, 1.0);
        ui.painter().rect_filled(
            m.with_max_x(m.left() + m.width() * db),
            2.0,
            if v > 0.97 { ACCENT } else { Color32::from_rgb(92, 160, 124) },
        );
    }
}
fn inside(q: &[Pos2; 4], p: Pos2) -> bool {
    let mut s = 0;
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let c = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        s += if c >= 0.0 { 1 } else { -1 };
    }
    s == 4 || s == -4
}
