//! Colours and small widgets shared by every panel.
use crate::model::{Ease, Prop};
use egui::*;
use std::sync::Arc;
const fn g(v: u8) -> Color32 {
    Color32::from_rgb(v, v, v + 1)
}
pub const BG: Color32 = g(11);
pub const PANEL: Color32 = g(22);
pub const RAISED: Color32 = g(33);
pub const HOVER: Color32 = g(44);
pub const LINE: Color32 = g(46);
pub const TEXT: Color32 = g(232);
pub const DIM: Color32 = g(146);
pub const FAINT: Color32 = g(94);
pub const ACCENT: Color32 = Color32::from_rgb(240, 64, 31);
pub const VIDEO: Color32 = Color32::from_rgb(38, 82, 92);
pub const SOUND: Color32 = Color32::from_rgb(38, 84, 62);
pub const WORDS: Color32 = Color32::from_rgb(146, 88, 38);
pub const EFFECT: Color32 = Color32::from_rgb(132, 52, 72);

pub fn icons(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}
pub fn style(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let mut add = |n: &str, d: &'static [u8]| {
        f.font_data.insert(n.into(), Arc::new(FontData::from_static(d)));
    };
    add("geist", include_bytes!("../../assets/ui/Geist-Regular.ttf"));
    add("geistm", include_bytes!("../../assets/ui/Geist-Medium.ttf"));
    add("mono", include_bytes!("../../assets/ui/GeistMono-Regular.ttf"));
    add("lucide", include_bytes!("../../assets/ui/lucide.ttf"));
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "geist".into());
    f.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "mono".into());
    let rest = f.families[&FontFamily::Proportional].clone();
    f.families.insert(FontFamily::Name("medium".into()), std::iter::once("geistm".to_string()).chain(rest).collect());
    f.families.insert(FontFamily::Name("icons".into()), vec!["lucide".into()]);
    ctx.set_fonts(f);
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|s| {
        for (t, z) in
            [(TextStyle::Body, 13.0), (TextStyle::Button, 13.0), (TextStyle::Small, 11.0), (TextStyle::Heading, 17.0)]
        {
            s.text_styles.insert(t, FontId::proportional(z));
        }
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.0));
        let v = &mut s.visuals;
        v.dark_mode = true;
        v.panel_fill = PANEL;
        v.window_fill = g(27);
        v.window_stroke = Stroke::new(1.0, LINE);
        v.extreme_bg_color = g(14);
        v.faint_bg_color = RAISED;
        v.override_text_color = None;
        v.selection.bg_fill = ACCENT.gamma_multiply(0.55);
        v.selection.stroke = Stroke::new(1.0, TEXT);
        v.hyperlink_color = ACCENT;
        v.window_corner_radius = CornerRadius::same(9);
        v.menu_corner_radius = CornerRadius::same(7);
        v.popup_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(130) };
        v.window_shadow = v.popup_shadow;
        v.slider_trailing_fill = true;
        v.handle_shape = style::HandleShape::Circle;
        v.interact_cursor = Some(CursorIcon::PointingHand);
        let w = &mut v.widgets;
        for (k, bg, fg) in [
            (&mut w.noninteractive, PANEL, TEXT),
            (&mut w.inactive, RAISED, TEXT),
            (&mut w.hovered, HOVER, TEXT),
            (&mut w.active, g(54), TEXT),
            (&mut w.open, HOVER, TEXT),
        ] {
            k.bg_fill = bg;
            k.weak_bg_fill = bg;
            k.bg_stroke = Stroke::NONE;
            k.fg_stroke = Stroke::new(1.0, fg);
            k.corner_radius = CornerRadius::same(5);
            k.expansion = 0.0;
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, g(38));
        w.inactive.bg_fill = g(62);
        w.hovered.bg_fill = g(78);
        s.spacing.item_spacing = vec2(6.0, 6.0);
        s.spacing.button_padding = vec2(9.0, 4.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.scroll = style::ScrollStyle::thin();
        s.spacing.menu_margin = Margin::same(6);
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.45;
    });
}
pub fn dialog() -> Frame {
    Frame::NONE.fill(g(25)).stroke(Stroke::new(1.0, LINE)).corner_radius(11.0).inner_margin(20.0).shadow(Shadow {
        offset: [0, 18],
        blur: 50,
        spread: 0,
        color: Color32::from_black_alpha(170),
    })
}
pub fn card(ui: &mut Ui, f: impl FnOnce(&mut Ui, Rect)) {
    let r = ui.max_rect();
    ui.painter().rect_filled(r, 8.0, PANEL);
    ui.allocate_rect(r, Sense::hover());
    let mut u = ui.new_child(UiBuilder::new().max_rect(r));
    u.set_clip_rect(r.intersect(ui.clip_rect()));
    f(&mut u, r);
}
pub fn logo(p: &Painter, r: Rect) {
    // two halves of a frame, cut and slipped
    let (c, h) = (r.center(), r.height() * 0.42);
    let k = h * 0.42;
    p.add(Shape::convex_polygon(
        vec![c + vec2(-h, -h * 0.7), c + vec2(k - 1.5, -h * 0.7), c + vec2(-k - 1.5, h * 0.7), c + vec2(-h, h * 0.7)],
        ACCENT,
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![c + vec2(k + 1.5, -h), c + vec2(h, -h), c + vec2(h, h * 0.42), c + vec2(-k * 0.52 + 1.5, h * 0.42)],
        TEXT,
        Stroke::NONE,
    ));
}
pub fn icon(ui: &mut Ui, i: &str, tip: &str, on: bool, lit: bool) -> Response {
    let (r, s) = ui.allocate_exact_size(vec2(28.0, 26.0), if on { Sense::click() } else { Sense::hover() });
    if on && s.hovered() {
        ui.painter().rect_filled(r, 5.0, HOVER);
    }
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        i,
        icons(15.0),
        if !on {
            g(70)
        } else if lit {
            ACCENT
        } else {
            g(205)
        },
    );
    if on { s.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand) } else { s }
}
pub fn accent(ui: &mut Ui, t: &str, i: &str, on: bool) -> Response {
    let gl = ui.painter().layout_no_wrap(t.into(), medium(13.0), Color32::WHITE);
    let w = gl.size().x + if i.is_empty() { 28.0 } else { 46.0 };
    let (r, s) = ui.allocate_exact_size(vec2(w, 28.0), if on { Sense::click() } else { Sense::hover() });
    ui.painter().rect_filled(
        r,
        6.0,
        if !on {
            HOVER
        } else if s.hovered() {
            Color32::from_rgb(255, 84, 50)
        } else {
            ACCENT
        },
    );
    let mut x = r.left() + 14.0;
    if !i.is_empty() {
        ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, i, icons(14.0), Color32::WHITE);
        x += 20.0;
    }
    ui.painter().galley(pos2(x, r.center().y - gl.size().y / 2.0), gl, Color32::WHITE);
    s
}
pub fn menu(ui: &mut Ui, t: &str, key: &str) -> bool {
    let b = Button::new(RichText::new(t).size(13.0))
        .fill(Color32::TRANSPARENT)
        .shortcut_text(RichText::new(key).size(11.5).color(FAINT));
    let r = ui.add_sized([ui.available_width(), 25.0], b).clicked();
    if r {
        ui.close();
    }
    r
}
pub fn tidy(v: f64) -> String {
    if (v - v.round()).abs() < 1e-3 { format!("{v:.0}") } else { format!("{v:.2}") }
}
pub fn stamp(t: f64, fps: f64) -> String {
    let f = (t * fps + 1e-3).floor() as i64;
    let r = fps.round().max(1.0) as i64;
    let s = f / r;
    format!("{:02}:{:02}:{:02}", s / 60, s % 60, f % r)
}
pub fn head(ui: &mut Ui, t: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(t).font(medium(12.5)).color(TEXT));
    ui.add_space(1.0);
}
pub fn hint(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).size(12.0).color(DIM));
}
/// Text tabs with an underline.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, now: &mut T, all: &[(T, &str)]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 15.0;
        for (t, n) in all {
            let on = t == now;
            let g0 = ui.painter().layout_no_wrap(n.to_string(), medium(13.0), if on { TEXT } else { DIM });
            let (r, s) = ui.allocate_exact_size(vec2(g0.size().x, 32.0), Sense::click());
            let c = if on || s.hovered() { TEXT } else { DIM };
            ui.painter().galley_with_override_text_color(pos2(r.left(), r.center().y - g0.size().y / 2.0), g0, c);
            if on {
                ui.painter().rect_filled(
                    Rect::from_min_max(pos2(r.left(), r.bottom() - 2.0), r.right_bottom()),
                    1.0,
                    ACCENT,
                );
            }
            if s.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *now = *t;
            }
        }
    });
}
pub fn choose<T: PartialEq + Copy>(ui: &mut Ui, now: &mut T, all: &[(T, &str)]) -> bool {
    // one row of equal buttons
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
    ui.painter().rect_filled(r, 6.0, g(14));
    let n = all.len() as f32;
    let mut hit = false;
    for (i, (t, s)) in all.iter().enumerate() {
        let q = Rect::from_min_size(r.min + vec2(w / n * i as f32, 0.0), vec2(w / n, 26.0)).shrink(2.0);
        let id = ui.id().with((s, i, r.top() as i32));
        let re = ui.interact(q, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let on = t == now;
        if on {
            ui.painter().rect_filled(q, 5.0, g(50));
        }
        ui.painter().with_clip_rect(q).text(
            q.center(),
            Align2::CENTER_CENTER,
            s,
            FontId::proportional(12.0),
            if on || re.hovered() { TEXT } else { DIM },
        );
        if re.clicked() && !on {
            *now = *t;
            hit = true;
        }
    }
    hit
}
/// Label, slider and number. Returns true while it changes.
pub fn slide(ui: &mut Ui, name: &str, v: &mut f32, lo: f32, hi: f32, unit: &str, mul: f32, home: f32) -> bool {
    slide_in(ui, name, v, lo, hi, unit, mul, home, 0.0)
}
#[allow(clippy::too_many_arguments)]
fn slide_in(
    ui: &mut Ui,
    name: &str,
    v: &mut f32,
    lo: f32,
    hi: f32,
    unit: &str,
    mul: f32,
    home: f32,
    right: f32,
) -> bool {
    let old = *v;
    let w = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(w, 25.0), Sense::hover());
    let id = ui.id().with(("s", name, row.top().to_bits()));
    let lab = 88.0;
    let l = ui.interact(Rect::from_min_size(row.min, vec2(lab, 25.0)), id.with("l"), Sense::click());
    ui.painter().with_clip_rect(l.rect).text(
        l.rect.left_center(),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(12.0),
        DIM,
    );
    if twice(&l.on_hover_text("Double-click to reset")) {
        *v = home;
    }
    let num =
        Rect::from_min_max(pos2(row.right() - 58.0 - right, row.top()), pos2(row.right() - right, row.top() + 24.0));
    let tr = Rect::from_min_max(pos2(row.left() + lab + 4.0, row.top()), pos2(num.left() - 10.0, row.bottom()));
    let s = ui.interact(tr, id.with("t"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    if (s.dragged() || s.clicked())
        && let Some(p) = s.interact_pointer_pos()
    {
        let k = ((p.x - tr.left()) / tr.width()).clamp(0.0, 1.0);
        *v = lo + (hi - lo) * k;
        if (*v - home).abs() < (hi - lo) * 0.012 {
            *v = home;
        }
    }
    if twice(&s) {
        *v = home;
    }
    let x = |q: f32| tr.left() + tr.width() * ((q - lo) / (hi - lo)).clamp(0.0, 1.0);
    let y = row.center().y;
    let zero = if lo < 0.0 { x(home) } else { tr.left() };
    let p = ui.painter();
    p.line_segment([pos2(tr.left(), y), pos2(tr.right(), y)], Stroke::new(3.0, g(52)));
    p.line_segment(
        [pos2(zero, y), pos2(x(*v), y)],
        Stroke::new(3.0, if s.hovered() || s.dragged() { ACCENT } else { g(150) }),
    );
    p.circle_filled(pos2(x(*v), y), if s.hovered() || s.dragged() { 6.0 } else { 5.0 }, TEXT);
    let mut n = *v * mul;
    let span = (hi - lo) * mul;
    let d = if span > 60.0 {
        0
    } else if span > 6.0 {
        1
    } else {
        2
    };
    let r = ui.put(num, DragValue::new(&mut n).speed(span / 400.0).suffix(unit).max_decimals(d).min_decimals(d));
    if r.changed() {
        *v = n / mul;
    }
    *v != old
}
/// A slider for a value that can be keyframed, with its diamond.
#[allow(clippy::too_many_arguments)]
pub fn prop(
    ui: &mut Ui,
    name: &str,
    p: &mut Prop,
    t: f64,
    len: f64,
    lo: f32,
    hi: f32,
    unit: &str,
    mul: f32,
    home: f32,
) {
    let t = t.clamp(0.0, len);
    let mut v = p.at(t);
    let y0 = ui.cursor().top();
    if slide_in(ui, name, &mut v, lo, hi, unit, mul, home, 24.0) {
        p.set(t, v);
    }
    let r = Rect::from_min_size(pos2(ui.max_rect().left() + ui.available_width() - 20.0, y0), vec2(20.0, 25.0));
    let here = p.key_at(t);
    let s = ui
        .interact(r, ui.id().with(("k", name, y0.to_bits())), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let c = r.center();
    let k = 4.6;
    let pts = vec![c + vec2(0.0, -k), c + vec2(k, 0.0), c + vec2(0.0, k), c + vec2(-k, 0.0)];
    let col = if here.is_some() || !p.keys.is_empty() {
        ACCENT
    } else if s.hovered() {
        TEXT
    } else {
        FAINT
    };
    ui.painter().add(Shape::convex_polygon(
        pts,
        if here.is_some() { ACCENT } else { Color32::TRANSPARENT },
        Stroke::new(1.3, col),
    ));
    s.context_menu(|ui| {
        ui.set_min_width(150.0);
        if let Some(i) = here {
            hint(ui, "Curve to the next keyframe");
            for e in Ease::ALL {
                if ui.selectable_label(p.keys[i].ease == e, e.name()).clicked() {
                    p.keys[i].ease = e;
                    ui.close();
                }
            }
            ui.separator();
        }
        if !p.keys.is_empty() {
            if menu(ui, "Remove all keyframes", "") {
                p.v = p.at(t);
                p.keys.clear();
            }
        } else {
            hint(ui, "Click to add a keyframe");
        }
    });
    if s.on_hover_text(if here.is_some() { "Remove keyframe. Right-click for curves" } else { "Add keyframe" })
        .clicked()
    {
        p.toggle_key(t);
    }
}
pub fn colour(ui: &mut Ui, name: &str, c: &mut [f32; 3]) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(88.0, 24.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, name, FontId::proportional(12.0), DIM);
        let mut b = c.map(|x| (x * 255.0).round() as u8);
        if ui.color_edit_button_srgb(&mut b).changed() {
            *c = b.map(|x| x as f32 / 255.0);
        }
        let mut s = format!("{:02x}{:02x}{:02x}", b[0], b[1], b[2]);
        if ui
            .add(TextEdit::singleline(&mut s).desired_width(62.0).char_limit(6).font(FontId::monospace(11.5)))
            .changed()
            && let Ok(v) = u32::from_str_radix(&s, 16)
            && s.len() == 6
        {
            *c = [(v >> 16) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0];
        }
    });
}
pub fn pick(ui: &mut Ui, id: &str, name: &str, now: &mut String, all: &[(&str, &str)]) -> bool {
    let mut hit = false;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(88.0, 24.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, name, FontId::proportional(12.0), DIM);
        let t = all.iter().find(|a| a.0 == now).map(|a| a.1).unwrap_or("None");
        ComboBox::from_id_salt(id).width(ui.available_width() - 4.0).height(340.0).selected_text(t).show_ui(ui, |ui| {
            for (i, n) in all {
                if ui.selectable_label(i == now, *n).clicked() {
                    *now = i.to_string();
                    hit = true;
                }
            }
        });
    });
    hit
}
pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    a.lerp_to_gamma(b, k)
}
/// A double-click, even when it comes right after a click somewhere else.
pub fn twice(r: &Response) -> bool {
    r.double_clicked() || r.triple_clicked()
}
