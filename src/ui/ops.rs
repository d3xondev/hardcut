//! Everything that changes the edit.
use super::*;
use crate::presets;
impl App {
    pub fn main_track(&self) -> usize {
        self.p.tracks.iter().position(|t| t.kind == TrackKind::Visual).unwrap_or(0)
    }
    /// With the magnet on, the main track never has gaps.
    pub fn pack(&mut self) {
        if !self.magnet {
            return;
        }
        let m = self.main_track();
        let fps = self.p.fps;
        let t = &mut self.p.tracks[m];
        if t.locked {
            return;
        }
        t.sort();
        let mut at = 0.0;
        for c in &mut t.clips {
            c.start = at;
            at = ((at + c.dur) * fps).round().max((at * fps).round() + 1.0) / fps;
            c.dur = at - c.start;
        }
    }
    pub fn edges(&self) -> Vec<f64> {
        let mut v: Vec<f64> =
            self.p.tracks.iter().flat_map(|t| t.clips.iter().flat_map(|c| [c.start, c.end()])).collect();
        v.push(0.0);
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        v
    }
    /// Nearby times worth sticking to: cuts, markers, the playhead, and musical beats.
    pub fn sticky(&self, skip: &[Id]) -> Vec<f64> {
        let mut v = vec![0.0, self.time()];
        v.extend(&self.p.markers);
        for t in &self.p.tracks {
            for c in t.clips.iter().filter(|c| !skip.contains(&c.id)) {
                v.push(c.start);
                v.push(c.end());
                if let Some(k) = c.kill
                    && k > 0.0
                    && k < c.dur
                {
                    v.push(c.start + k);
                }
                if t.kind == TrackKind::Audio {
                    v.extend(self.beats(c));
                }
            }
        }
        v
    }
    pub fn beats(&self, c: &Clip) -> Vec<f64> {
        let Some(m) = c.media().and_then(|m| self.p.media(m)) else { return vec![] };
        if !c.speed.is_constant() || c.speed.reverse {
            return vec![];
        }
        let s = c.speed.mean();
        m.beats
            .iter()
            .map(|b| c.start + (*b as f64 - c.offset()) / s)
            .filter(|b| *b > c.start && *b < c.end())
            .collect()
    }
    pub fn stick(&mut self, t: f64, reach_px: f32, all: &[f64]) -> f64 {
        self.snap_line = None;
        if self.snap
            && let Some(b) = all.iter().copied().min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
            && ((b - t).abs() as f32 * self.px) < reach_px
        {
            self.snap_line = Some(b);
            return b;
        }
        self.p.snap(t)
    }

    pub fn make(&mut self, it: Item, at: f64) -> Option<(Clip, TrackKind)> {
        let id = self.p.new_id();
        let at = self.p.snap(at.max(0.0));
        Some(match it {
            Item::Media(m) => {
                let m = self.p.media(m)?.clone();
                let d = if m.kind == MediaKind::Image {
                    3.0
                } else {
                    self.p.snap(m.dur - 0.5 / self.p.fps).max(1.0 / self.p.fps)
                };
                let mut c = Clip::new(id, &m.name, at, d, ClipKind::Media { media: m.id, offset: 0.0 });
                let (a, b) = (m.w as f32 / m.h.max(1) as f32, self.p.w as f32 / self.p.h as f32);
                c.fill = (a / b).max(b / a) < 1.25;
                (c, if m.kind == MediaKind::Audio { TrackKind::Audio } else { TrackKind::Visual })
            }
            Item::Text(i) => {
                let x = &presets::TEXTS[i];
                let (d, f) = (x.make)();
                let mut c = Clip::new(id, x.name, at, x.dur, ClipKind::Text(d));
                c.tf.y.v = presets::home_y(x.name);
                if let ClipKind::Text(d) = &c.kind {
                    let asp = self.p.w as f32 / self.p.h as f32;
                    let w = self.eng.text_size(d, asp).0;
                    if w > asp * 0.46 {
                        c.tf.scale.v = asp * 0.46 / w;
                    }
                }
                c.fx = f.iter().map(|(a, b, c)| presets::make_fx(a, b, c)).collect();
                (c, TrackKind::Visual)
            }
            Item::Effect(i) | Item::Look(i) => {
                let look = matches!(it, Item::Look(_));
                let x = if look { &presets::LOOKS[i] } else { &presets::EFFECTS[i] };
                let d = if look { (self.p.dur() - at).max(3.0) } else { x.dur };
                let mut c = presets::clip_of(x, id, at, self.p.snap(d));
                self.aim(&mut c, at);
                (c, TrackKind::Visual)
            }
            Item::OwnFx(i) => {
                let x = self.own.fx.get(i)?.clone();
                let mut c = Clip::new(id, &x.name, at, self.p.snap(x.dur), ClipKind::Effect);
                c.fx = x.fx;
                c.kill = x.kill;
                self.aim(&mut c, at);
                (c, TrackKind::Visual)
            }
            Item::OwnText(i) => {
                let x = self.own.text.get(i)?.clone();
                let mut c = Clip::new(id, &x.name, at, self.p.snap(x.dur), ClipKind::Text(x.doc));
                c.fx = x.fx;
                c.tf.y.v = x.y;
                (c, TrackKind::Visual)
            }
            Item::Trans(_) | Item::Auto(_) => return None,
        })
    }
    /// Slide a clip with a kill in it so that the kill lands on `at`.
    fn aim(&self, c: &mut Clip, at: f64) {
        let Some(k) = c.kill.filter(|k| *k > 0.0) else { return };
        let k = self.p.snap(k);
        c.set_kill(k);
        if at >= k {
            c.start = self.p.snap(at - k);
        } else if at > 0.15 {
            c.start = 0.0;
            c.set_kill(at);
            c.dur = self.p.snap(c.dur - k + at);
        }
    }
    /// The + button and double-click: put it where it makes sense.
    pub fn add(&mut self, it: Item) {
        let t = self.time();
        match it {
            Item::Trans(i) => {
                let mut best: Option<(f64, Id)> = None;
                for (k, tr) in self.p.tracks.iter().enumerate() {
                    if tr.kind != TrackKind::Visual || tr.locked {
                        continue;
                    }
                    for (i, c) in tr.clips.iter().enumerate() {
                        if tr.before(i).is_some() {
                            let picked = self.sel.contains(&c.id) as i32 as f64;
                            let d = (c.start - t).abs() - picked * 1e6 + (k != self.main_track()) as i32 as f64 * 0.01;
                            if best.is_none_or(|b| d < b.0) {
                                best = Some((d, c.id));
                            }
                        }
                    }
                }
                match best {
                    Some((_, id)) => self.set_trans(id, i),
                    None => self.say("A transition needs two clips that touch.", true),
                }
            }
            Item::Auto(i) => {
                self.auto(i);
                return;
            }
            Item::Media(m) if self.p.media(m).is_some_and(|m| m.kind != MediaKind::Audio) => {
                let k = self.main_track();
                let end = self.p.tracks[k].clips.iter().map(|c| c.end()).fold(0.0, f64::max);
                if let Some((c, kind)) = self.make(it, end) {
                    let id = self.p.place(c, Some(k), kind);
                    self.pack();
                    self.sel = vec![id];
                    if self.p.tracks[k].clips.len() < 3 {
                        self.fit = true;
                    }
                }
            }
            _ => {
                if let Some((c, kind)) = self.make(it, t) {
                    let above = if kind == TrackKind::Visual { self.main_track() + 1 } else { 0 };
                    let id = if kind == TrackKind::Visual && above >= self.p.tracks.len() {
                        self.p.add_track(kind, above);
                        self.p.place(c, Some(above), kind)
                    } else {
                        self.p.place(c, Some(above), kind)
                    };
                    self.sel = vec![id];
                    if let Some(c) = self.p.clip(id)
                        && c.kill.is_some_and(|k| (c.start + k - t).abs() < 0.02)
                    {
                        self.say("The hit lands on the playhead. Drag the line on the clip to move it.", false);
                    }
                    if self.p.clip(id).is_some_and(|c| matches!(&c.kind, ClipKind::Text(d) if d.idle == "solo")) {
                        self.words_on_beat(id, false);
                    }
                    if let Some(c) = self.p.clip(id)
                        && let ClipKind::Text(d) = &c.kind
                    {
                        let n = d
                            .blocks
                            .iter()
                            .map(|b| match d.per {
                                Per::Char => b.text.chars().count(),
                                Per::Word => b.text.split_whitespace().count(),
                                Per::Line => b.text.lines().count(),
                            })
                            .max()
                            .unwrap_or(1) as f32;
                        let shown = (d.enter_dur + d.stagger * n) as f64
                            + d.blocks.iter().map(|b| b.delay as f64).fold(0.0, f64::max);
                        let to = c.start + shown.min(c.dur * 0.5);
                        self.go(to);
                    }
                    self.side = match it {
                        Item::Text(_) | Item::OwnText(_) => Side::Text,
                        Item::Media(_) => Side::Audio,
                        _ => Side::Effects,
                    };
                }
            }
        }
        if !matches!(it, Item::Trans(_)) {
            self.sel_trans = None;
        }
        self.p.prune_tracks();
    }
    pub fn set_trans(&mut self, id: Id, i: usize) {
        let d = &presets::TRANSITIONS[i];
        let Some((k, n)) = self.p.find(id) else { return };
        let tr = &self.p.tracks[k];
        let Some(b) = tr.before(n) else { return };
        let max = tr.clips[b].dur.min(tr.clips[n].dur) * 1.0;
        let dur = self.p.snap(d.dur.min(max)).max(2.0 / self.p.fps);
        self.p.tracks[k].clips[n].trans = Some(Transition { id: d.id.into(), dur });
        self.sel.clear();
        self.sel_trans = Some(id);
    }
    pub fn give(&mut self, id: Id, it: Item) {
        let x = match it {
            Item::Effect(i) => &presets::EFFECTS[i],
            Item::Look(i) => &presets::LOOKS[i],
            Item::OwnFx(i) => {
                let Some(x) = self.own.fx.get(i).cloned() else { return };
                let t = self.time();
                if let Some(c) = self.p.clip_mut(id) {
                    let k = x.kill.map(|k| if t > c.start + 0.1 && t < c.end() { t - c.start } else { k });
                    if let (Some(was), Some(to)) = (x.kill, k) {
                        let mut tmp = Clip::new(0, "", 0.0, 1.0, ClipKind::Effect);
                        tmp.kill = Some(was);
                        tmp.fx = x.fx;
                        tmp.set_kill(c.kill.unwrap_or(to));
                        c.kill = tmp.kill;
                        c.fx.extend(tmp.fx);
                    } else {
                        c.fx.extend(x.fx);
                    }
                }
                self.sel = vec![id];
                self.side = Side::Effects;
                return;
            }
            _ => return,
        };
        let t = self.time();
        if let Some(c) = self.p.clip_mut(id) {
            let mut n = presets::clip_of(x, 0, 0.0, x.dur);
            if let Some(k) = n.kill {
                n.set_kill(c.kill.unwrap_or(if t > c.start + 0.1 && t < c.end() { t - c.start } else { k }));
                c.kill = n.kill;
            }
            c.fx.extend(n.fx);
        }
        self.sel = vec![id];
        self.side = Side::Effects;
        self.say(&format!("{} added to the clip.", x.name), false);
    }

    /// Give the copied clip's effects, position and blending to whatever is selected.
    pub fn paste_look(&mut self) {
        let Some((_, from)) = self.clipboard.first().cloned() else {
            self.say("Copy a clip first, then paste its effects onto others.", true);
            return;
        };
        let ids: Vec<Id> = self.sel.iter().copied().filter(|i| self.unlocked(*i)).collect();
        if ids.is_empty() {
            self.say("Select the clips that should get the effects.", true);
            return;
        }
        let n = ids.len();
        for id in ids {
            if let Some(c) = self.p.clip_mut(id) {
                c.fx = from.fx.clone();
                c.kill = from.kill;
                c.tf = from.tf.clone();
                c.blend = from.blend;
                if matches!(c.kind, ClipKind::Media { .. }) == matches!(from.kind, ClipKind::Media { .. }) {
                    c.enter = from.enter.clone();
                    c.exit = from.exit.clone();
                }
            }
        }
        self.say(&format!("Effects pasted onto {n} clip{}.", if n == 1 { "" } else { "s" }), false);
    }
    pub(super) fn keep_own(&mut self) {
        self.cards.retain(|k, _| k.1 < library::OWN);
        if let Some(d) = &self.data
            && let Ok(s) = serde_json::to_vec_pretty(&self.own)
        {
            let _ = std::fs::write(d.join("presets.json"), s);
        }
    }
    pub fn save_own(&mut self, id: Id) {
        let Some(c) = self.p.clip(id).cloned() else { return };
        let label = |n: usize| {
            if c.name.is_empty() || matches!(c.kind, ClipKind::Media { .. }) {
                format!("Mine {}", n + 1)
            } else {
                format!("My {}", c.name.to_lowercase())
            }
        };
        if let ClipKind::Text(d) = &c.kind {
            let n = label(self.own.text.len());
            self.own.text.push(presets::OwnText { name: n, dur: c.dur, doc: d.clone(), fx: c.fx.clone(), y: c.tf.y.v });
            self.cat.insert(Tab::Text, presets::TEXT_CATS.len() + 1);
            self.tab = Tab::Text;
        } else {
            if c.fx.is_empty() {
                self.say("This clip has no effects to save.", true);
                return;
            }
            let n = label(self.own.fx.len());
            let dur = if matches!(c.kind, ClipKind::Effect) { c.dur } else { 2.0 };
            self.own.fx.push(presets::OwnFx { name: n, dur, fx: c.fx.clone(), kill: c.kill });
            self.cat.insert(Tab::Effects, presets::EFFECT_CATS.len() + 1);
            self.tab = Tab::Effects;
        }
        self.find.clear();
        self.keep_own();
        self.say("Saved. It is under Mine in the library.", false);
    }
    /// Clips and a song in, a finished edit out.
    pub fn auto(&mut self, i: usize) {
        use crate::auto::*;
        let st = &STYLES[i];
        if self.busy() {
            self.say("One moment, the files are still being read.", false);
            return;
        }
        let main = self.main_track();
        let mut src: Vec<Source> = vec![];
        let add = |m: Media, a: f64, b: f64, pool: &Pool, src: &mut Vec<Source>| {
            let s = if m.has_audio { pool.loaded_sound(m.id) } else { None };
            let (a, b) = if m.kind == MediaKind::Image { (0.0, 60.0) } else { (a, b.min(m.dur)) };
            let moments = if m.kind == MediaKind::Image { vec![(1.0, 0.01)] } else { moments(s.as_deref(), a, b) };
            src.push(Source { m, from: a, to: b, moments })
        };
        // what is on the main track wins; with an empty timeline take everything in the library
        for c in &self.p.tracks[main].clips {
            if let Some(m) = c.media().and_then(|m| self.p.media(m)).filter(|m| m.kind != MediaKind::Audio) {
                let (a, b) = (c.offset(), c.offset() + c.dur * c.speed.mean());
                if let Some(s) = src.iter_mut().find(|s| s.m.id == m.id) {
                    s.from = s.from.min(a);
                    s.to = s.to.max(b);
                } else {
                    add(m.clone(), a, b, &self.pool, &mut src);
                }
            }
        }
        if src.is_empty() {
            for m in self.p.media.iter().filter(|m| m.kind != MediaKind::Audio) {
                add(m.clone(), 0.0, m.dur, &self.pool, &mut src);
            }
        }
        for s in &mut src {
            if s.m.kind != MediaKind::Image {
                let snd = if s.m.has_audio { self.pool.loaded_sound(s.m.id) } else { None };
                s.moments = moments(snd.as_deref(), s.from, s.to);
            }
        }
        if src.is_empty() {
            self.say("Import some clips first.", true);
            return;
        }
        let song = self
            .p
            .tracks
            .iter()
            .filter(|t| t.kind == TrackKind::Audio)
            .flat_map(|t| &t.clips)
            .filter_map(|c| c.media())
            .filter_map(|m| self.p.media(m))
            .chain(self.p.media.iter())
            .find(|m| m.kind == MediaKind::Audio && m.beats.len() > 8)
            .cloned();
        let Some(song) = song else {
            self.say("Import a song too. The edit is cut to its beat.", true);
            return;
        };
        let Some(snd) = self.pool.loaded_sound(song.id) else { return };
        let want = if self.auto_len == 0 { 1e9 } else { self.auto_len as f64 };
        let drop = drop_beat(&snd, &song.beats);
        match build(&mut self.p, &mut src, &song, drop, st, want) {
            Some(t) => {
                let n = t[0].clips.len();
                self.p.tracks = t;
                self.p.markers.clear();
                self.sel.clear();
                self.sel_trans = None;
                self.fit = true;
                self.go(0.0);
                self.say(
                    &format!("{} cuts, {:.0} seconds. Change anything, or Ctrl Z to go back.", n - 1, self.p.dur()),
                    false,
                );
            }
            None => self.say("This song is too short to cut to.", true),
        }
    }

    fn unlocked(&self, id: Id) -> bool {
        self.p.find(id).is_some_and(|(t, _)| !self.p.tracks[t].locked)
    }
    pub fn split(&mut self) {
        let t = self.time();
        let mut ids: Vec<Id> =
            self.sel.iter().copied().filter(|i| self.p.clip(*i).is_some_and(|c| c.covers(t))).collect();
        if ids.is_empty() {
            let k = self.main_track();
            ids = self.p.tracks[k].clips.iter().filter(|c| c.covers(t)).map(|c| c.id).collect();
        }
        let new: Vec<Id> =
            ids.into_iter().filter_map(|i| if self.unlocked(i) { self.p.split(i, t) } else { None }).collect();
        if !new.is_empty() {
            self.sel = new;
            self.sel_trans = None;
        }
    }
    pub fn trim_to(&mut self, front: bool) {
        let t = self.time();
        let mut ids = self.sel.clone();
        if ids.is_empty() {
            let k = self.main_track();
            ids = self.p.tracks[k].clips.iter().filter(|c| c.covers(t)).map(|c| c.id).collect();
        }
        let mut to = None;
        for id in ids {
            if !self.unlocked(id) {
                continue;
            }
            let main = self.p.find(id).is_some_and(|f| f.0 == self.main_track());
            let Some(c) = self.p.clip_mut(id) else { continue };
            if t <= c.start + 0.01 || t >= c.end() - 0.01 {
                continue;
            }
            if front {
                let s = c.start;
                c.trim_front(t - s);
                if main && self.magnet {
                    to = Some(s);
                }
            } else {
                c.trim_back(t - c.start);
            }
        }
        self.pack();
        if let Some(t) = to {
            self.go(t);
        }
    }
    pub fn delete(&mut self) {
        if let Some(id) = self.sel_trans.take() {
            if let Some(c) = self.p.clip_mut(id) {
                c.trans = None;
            }
            return;
        }
        if let Some((track, at)) = self.sel_gap.take() {
            if let Some(t) = self.p.tracks.iter_mut().find(|t| t.id == track && !t.locked) {
                let a = t.clips.iter().map(|c| c.end()).filter(|e| *e <= at).fold(0.0, f64::max);
                let b = t.clips.iter().map(|c| c.start).filter(|s| *s >= at).fold(f64::MAX, f64::min);
                if b < f64::MAX {
                    for c in t.clips.iter_mut().filter(|c| c.start >= at) {
                        c.start -= b - a;
                    }
                }
            }
            return;
        }
        let gone: Vec<Id> = self.sel.iter().copied().filter(|i| self.unlocked(*i)).collect();
        if gone.is_empty() {
            return;
        }
        for t in &mut self.p.tracks {
            t.clips.retain(|c| !gone.contains(&c.id));
        }
        self.sel.clear();
        self.pack();
        self.p.prune_tracks();
        let t = self.time();
        if t > self.p.dur() {
            let d = self.p.dur();
            self.go(d);
        }
    }
    pub fn copy(&mut self) {
        let c: Vec<_> = self
            .p
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter().filter(|c| self.sel.contains(&c.id)).map(|c| (t.kind, c.clone())))
            .collect();
        if !c.is_empty() {
            self.clipboard = c;
        }
    }
    pub fn paste(&mut self, after: bool) {
        if self.clipboard.is_empty() {
            return;
        }
        let from = self.clipboard.iter().map(|c| c.1.start).fold(f64::MAX, f64::min);
        let to = if after { self.clipboard.iter().map(|c| c.1.end()).fold(0.0, f64::max) } else { self.time() };
        let mut new = vec![];
        let list = self.clipboard.clone();
        let main = self.main_track();
        for (kind, mut c) in list {
            if let Some(m) = c.media()
                && self.p.media(m).is_none()
            {
                continue;
            }
            let was = c.id;
            c.id = self.p.new_id();
            c.start = self.p.snap(to + c.start - from);
            c.trans = None;
            let home = if after {
                self.p.find(was).map(|f| f.0)
            } else if kind == TrackKind::Visual {
                Some(main)
            } else {
                None
            };
            // on the magnetic track a copy goes in between instead of on top
            if after && self.magnet && home == Some(main) {
                c.start -= 1e-3;
                let id = c.id;
                self.p.tracks[main].clips.push(c);
                self.pack();
                new.push(id);
            } else {
                new.push(self.p.place(c, home, kind));
            }
        }
        self.sel = new;
        self.sel_trans = None;
    }
    /// Change speed while keeping the same footage: the clip gets longer or shorter and later clips follow.
    pub fn retime(&mut self, id: Id, s: Speed) {
        let Some((k, i)) = self.p.find(id) else { return };
        let fps = self.p.fps;
        let c = &mut self.p.tracks[k].clips[i];
        let span = c.dur * c.speed.mean();
        let (old, start) = (c.dur, c.start);
        let dur = (((span / s.mean()) * fps).round() / fps).max(1.0 / fps);
        let r = dur / old;
        let keep: Vec<f64> = vec![r];
        c.speed = s;
        c.dur = dur;
        for p in c.tf.props() {
            for q in &mut p.keys {
                q.t *= keep[0];
            }
        }
        for p in &mut c.volume.keys {
            p.t *= keep[0];
        }
        if let Some(k) = &mut c.kill {
            *k *= keep[0];
        }
        for f in &mut c.fx {
            for p in &mut f.p {
                for q in &mut p.keys {
                    q.t *= keep[0];
                }
            }
        }
        let by = dur - old;
        for c in self.p.tracks[k].clips.iter_mut().filter(|c| c.start > start + 1e-6) {
            c.start += by;
        }
    }
    pub fn detach_sound(&mut self, id: Id) {
        let Some(c) = self.p.clip(id).cloned() else { return };
        let mut a = c.clone();
        a.id = self.p.new_id();
        a.fx.clear();
        a.trans = None;
        a.enter = None;
        a.exit = None;
        a.tf = Transform::default();
        let nid = self.p.place(a, None, TrackKind::Audio);
        if let Some(c) = self.p.clip_mut(id) {
            c.volume = Prop::new(0.0);
        }
        self.sel = vec![nid];
    }
    /// Cut the selected clip on every beat of the music under it.
    pub fn cut_on_beats(&mut self, id: Id, every: usize) {
        let Some(c) = self.p.clip(id) else { return };
        let (a, b) = (c.start, c.end());
        let mut v: Vec<f64> = self
            .p
            .tracks
            .iter()
            .filter(|t| t.kind == TrackKind::Audio)
            .flat_map(|t| t.clips.iter().flat_map(|c| self.beats(c)))
            .filter(|t| *t > a + 0.05 && *t < b - 0.05)
            .collect();
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            self.say("Put a song on an audio track under this clip first.", true);
            return;
        }
        let mut at = id;
        let mut n = 0;
        for t in v.into_iter().step_by(every) {
            let t = self.p.snap(t);
            if let Some(x) = self.p.split(at, t) {
                at = x;
                n += 1;
            }
        }
        self.say(&format!("Cut in {} places.", n), false);
    }
    /// Start each word of a text on a beat of the song under it. The clip grows or shrinks to fit.
    pub fn words_on_beat(&mut self, id: Id, tell: bool) {
        let Some(c) = self.p.clip(id) else { return };
        let ClipKind::Text(d) = &c.kind else { return };
        let start = c.start;
        let n = d.blocks.iter().map(|b| b.text.split_whitespace().count()).sum::<usize>();
        let mut v: Vec<f64> = self
            .p
            .tracks
            .iter()
            .filter(|t| t.kind == TrackKind::Audio && !t.muted)
            .flat_map(|t| t.clips.iter().flat_map(|c| self.beats(c)))
            .filter(|t| *t > start + 0.12)
            .collect();
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        if n == 0 || v.len() < n {
            if tell {
                self.say("Put a song on an audio track under this text first.", true);
            }
            return;
        }
        let near = v[..n].windows(2).map(|w| w[1] - w[0]).sum::<f64>() / (n.max(2) - 1) as f64;
        let skip = if n > 1 && near < 0.30 { 2 } else { 1 };
        let v: Vec<f64> = v.into_iter().step_by(skip).collect();
        if v.len() < n {
            return;
        }
        let mut times = vec![0.0f32];
        times.extend(v[..n - 1].iter().map(|t| (self.p.snap(*t) - start) as f32));
        let end = self.p.snap(v[n - 1]);
        if let Some(c) = self.p.clip_mut(id) {
            c.dur = end - start;
            if let ClipKind::Text(d) = &mut c.kind {
                d.times = times;
            }
        }
        if tell {
            self.say(&format!("{n} words, one per beat."), false);
        }
    }
    pub fn zoom(&mut self, k: f32) {
        let t = self.time();
        let x = t as f32 * self.px - self.scroll.x;
        self.px = (self.px * k).clamp(4.0, 2400.0);
        self.scroll.x = (t as f32 * self.px - x).max(0.0);
    }
}
