//! The project: everything that gets saved, and how values change over time.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub type Id = u64;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum Ease {
    Linear,
    #[default]
    Smooth,
    In,
    Out,
    Expo,
    Back,
    Hold,
    /** a steady build-up */
    Rise,
}

impl Ease {
    pub const ALL: [Ease; 8] =
        [Ease::Smooth, Ease::Linear, Ease::In, Ease::Out, Ease::Expo, Ease::Back, Ease::Hold, Ease::Rise];
    pub fn name(self) -> &'static str {
        match self {
            Ease::Linear => "Linear",
            Ease::Smooth => "Smooth",
            Ease::In => "Ease in",
            Ease::Out => "Ease out",
            Ease::Expo => "Snap",
            Ease::Back => "Overshoot",
            Ease::Hold => "Hold",
            Ease::Rise => "Build up",
        }
    }
    pub fn at(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Ease::Linear => x,
            Ease::Smooth => x * x * x * (x * (x * 6.0 - 15.0) + 10.0),
            Ease::In => x * x * x,
            Ease::Rise => x.powf(1.7),
            Ease::Out => 1.0 - (1.0 - x).powi(3),
            Ease::Expo => {
                if x < 0.5 {
                    (2f32.powf(20.0 * x - 10.0) - 2f32.powi(-10)) / 2.0
                } else {
                    1.0 - (2f32.powf(10.0 - 20.0 * x) - 2f32.powi(-10)) / 2.0
                }
            }
            Ease::Back => {
                let c = 1.9;
                1.0 + (c + 1.0) * (x - 1.0).powi(3) + c * (x - 1.0).powi(2)
            }
            Ease::Hold => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Key {
    pub t: f64,
    pub v: f32,
    pub ease: Ease,
}

/// A number that may be keyframed. Key times count from the start of the clip.
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Prop {
    pub v: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<Key>,
}

impl Prop {
    pub fn new(v: f32) -> Self {
        Prop { v, keys: vec![] }
    }
    pub fn at(&self, t: f64) -> f32 {
        let k = &self.keys;
        if k.is_empty() {
            return self.v;
        }
        if t <= k[0].t {
            return k[0].v;
        }
        for w in k.windows(2) {
            if t < w[1].t {
                let x = ((t - w[0].t) / (w[1].t - w[0].t).max(1e-9)) as f32;
                return w[0].v + (w[1].v - w[0].v) * w[0].ease.at(x);
            }
        }
        k[k.len() - 1].v
    }
    pub fn key_at(&self, t: f64) -> Option<usize> {
        self.keys.iter().position(|k| (k.t - t).abs() < 0.004)
    }
    /// Change the value at a time: moves a keyframe if the property has any, else the constant.
    pub fn set(&mut self, t: f64, v: f32) {
        if self.keys.is_empty() {
            self.v = v;
            return;
        }
        match self.key_at(t) {
            Some(i) => self.keys[i].v = v,
            None => self.add_key(t, v),
        }
    }
    pub fn add_key(&mut self, t: f64, v: f32) {
        self.keys.push(Key { t, v, ease: Ease::Smooth });
        self.keys.sort_by(|a, b| a.t.total_cmp(&b.t));
    }
    pub fn toggle_key(&mut self, t: f64) {
        match self.key_at(t) {
            Some(i) => {
                let v = self.at(t);
                self.keys.remove(i);
                if self.keys.is_empty() {
                    self.v = v;
                }
            }
            None => {
                let v = self.at(t);
                self.add_key(t, v);
            }
        }
    }
    fn shift(&mut self, dt: f64) {
        for k in &mut self.keys {
            k.t += dt;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum MediaKind {
    Video,
    Image,
    Audio,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Media {
    pub id: Id,
    pub path: PathBuf,
    pub name: String,
    pub kind: MediaKind,
    pub w: u32,
    pub h: u32,
    pub fps: f64,
    pub dur: f64,
    pub has_audio: bool,
    pub ten_bit: bool,
    pub full_range: bool,
    pub bt601: bool,
    /// Beat times in seconds of the source, found by analysing the audio.
    #[serde(default)]
    pub beats: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Transform {
    pub x: Prop,
    pub y: Prop,
    pub scale: Prop,
    pub rot: Prop,
    pub rx: Prop,
    pub ry: Prop,
    pub opacity: Prop,
}
impl Default for Transform {
    fn default() -> Self {
        let p = Prop::new;
        Transform { x: p(0.0), y: p(0.0), scale: p(1.0), rot: p(0.0), rx: p(0.0), ry: p(0.0), opacity: p(1.0) }
    }
}
impl Transform {
    pub fn props(&mut self) -> [&mut Prop; 7] {
        [&mut self.x, &mut self.y, &mut self.scale, &mut self.rot, &mut self.rx, &mut self.ry, &mut self.opacity]
    }
}

/// One effect with its settings. `id` points at a definition in `presets`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Fx {
    pub id: String,
    pub on: bool,
    pub p: Vec<Prop>,
    #[serde(default)]
    pub c: Vec<[f32; 3]>,
    /** which side of the clip's kill it works on */
    #[serde(default, skip_serializing_if = "When::always")]
    pub when: When,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum When {
    #[default]
    All,
    Before,
    After,
}
impl When {
    pub fn always(&self) -> bool {
        *self == When::All
    }
}
impl Fx {
    /// This effect's own clock at an instant of the clip, or nothing while it rests.
    pub fn clock(&self, kill: Option<f64>, t: f64, dur: f64) -> Option<(f64, f64)> {
        match (self.when, kill) {
            (When::Before, Some(k)) => (t < k).then_some((t, k)),
            (When::After, Some(k)) => (t >= k).then_some((t - k, dur - k)),
            _ => Some((t, dur)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Transition {
    pub id: String,
    pub dur: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AnimRef {
    pub id: String,
    pub dur: f64,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum Blend {
    #[default]
    Normal,
    Add,
    Screen,
    Multiply,
    Overlay,
    SoftLight,
    Lighten,
    Darken,
    Difference,
}
impl Blend {
    pub const ALL: [Blend; 9] = [
        Blend::Normal,
        Blend::Add,
        Blend::Screen,
        Blend::Multiply,
        Blend::Overlay,
        Blend::SoftLight,
        Blend::Lighten,
        Blend::Darken,
        Blend::Difference,
    ];
}

/// Speed over the clip. Points are (position 0..1 on the timeline, speed), joined by straight lines.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Speed {
    pub points: Vec<(f32, f32)>,
    pub reverse: bool,
}
impl Default for Speed {
    fn default() -> Self {
        Speed { points: vec![(0.0, 1.0), (1.0, 1.0)], reverse: false }
    }
}
impl Speed {
    pub fn is_constant(&self) -> bool {
        self.points.iter().all(|p| (p.1 - self.points[0].1).abs() < 1e-4)
    }
    pub fn at(&self, x: f32) -> f32 {
        let p = &self.points;
        if x <= p[0].0 {
            return p[0].1;
        }
        for w in p.windows(2) {
            if x < w[1].0 {
                return w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0).max(1e-6);
            }
        }
        p[p.len() - 1].1
    }
    /// Area under the curve up to x: how much source has played, as a share of the clip length.
    pub fn area(&self, x: f64) -> f64 {
        let p = &self.points;
        let mut sum = 0.0;
        if x < 0.0 {
            return x * p[0].1 as f64;
        }
        for w in p.windows(2) {
            let (a, b) = (w[0].0 as f64, w[1].0 as f64);
            if x <= a {
                break;
            }
            let e = x.min(b);
            sum += (e - a) * (self.at(a as f32 + 1e-6) as f64 + self.at(e as f32 - 1e-6) as f64) / 2.0;
        }
        if x > 1.0 {
            sum += (x - 1.0) * p[p.len() - 1].1 as f64;
        }
        sum
    }
    pub fn mean(&self) -> f64 {
        self.area(1.0).max(0.01)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum Per {
    #[default]
    Char,
    Word,
    Line,
}

/// Which letter goes first.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum First {
    #[default]
    Forward,
    Backward,
    Centre,
    Edges,
    Random,
}

/// Real depth for a letter. Sizes are in units of the font size, the rest runs from 0 to 1.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Solid {
    pub depth: f32,
    pub bevel: f32,
    pub metal: f32,
    pub gloss: f32,
    pub emit: f32,
    pub sweep: f32,
    /// A bright, flat-cut edge around the face.
    #[serde(default)]
    pub rim: f32,
    /// How much of a sky with a hard horizon the face mirrors.
    #[serde(default)]
    pub sky: f32,
    /// A star of light that travels along the word.
    #[serde(default)]
    pub glint: f32,
}
impl Default for Solid {
    fn default() -> Self {
        Solid {
            depth: 0.28,
            bevel: 0.025,
            metal: 0.0,
            gloss: 0.55,
            emit: 0.0,
            sweep: 0.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextStyle {
    pub font: String,
    pub size: f32,
    pub tracking: f32,
    pub leading: f32,
    pub align: i8,
    pub skew: f32,
    pub upper: bool,
    pub fill: [f32; 3],
    pub fill2: [f32; 3],
    pub stroke: f32,
    pub stroke_c: [f32; 3],
    pub shadow: f32,
    pub shadow_c: [f32; 3],
    pub shadow_blur: f32,
    pub glow: f32,
    pub glow_c: [f32; 3],
    pub extrude: f32,
    pub extrude_c: [f32; 3],
    pub boxed: bool,
    pub box_c: [f32; 3],
    pub outline_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid: Option<Solid>,
    /// What shows inside the letters instead of a colour. See `INLAYS`.
    #[serde(default)]
    pub inlay: String,
    /// Raised edges: light along the top left, dark along the bottom right.
    #[serde(default)]
    pub emboss: f32,
    /// First and last letter of a word this much bigger.
    #[serde(default)]
    pub ends: f32,
}
impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            font: "Poppins Black".into(),
            size: 0.12,
            tracking: 0.0,
            leading: 1.0,
            align: 0,
            skew: 0.0,
            upper: false,
            fill: [1.0; 3],
            fill2: [1.0; 3],
            stroke: 0.0,
            stroke_c: [0.0; 3],
            shadow: 0.0,
            shadow_c: [0.0; 3],
            shadow_blur: 0.0,
            glow: 0.0,
            glow_c: [1.0; 3],
            extrude: 0.0,
            extrude_c: [0.0; 3],
            boxed: false,
            box_c: [0.0; 3],
            outline_only: false,
            solid: None,
            inlay: String::new(),
            emboss: 0.0,
            ends: 0.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextBlock {
    pub text: String,
    pub style: TextStyle,
    pub delay: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextDoc {
    pub blocks: Vec<TextBlock>,
    pub per: Per,
    pub enter: String,
    pub enter_dur: f32,
    pub stagger: f32,
    pub idle: String,
    pub exit: String,
    pub exit_dur: f32,
    #[serde(default)]
    pub order: First,
    /// When each word starts, in seconds. Empty means evenly spread.
    #[serde(default)]
    pub times: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ClipKind {
    Media { media: Id, offset: f64 },
    Text(TextDoc),
    Effect,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Clip {
    pub id: Id,
    pub name: String,
    pub start: f64,
    pub dur: f64,
    pub kind: ClipKind,
    pub tf: Transform,
    pub blend: Blend,
    pub fx: Vec<Fx>,
    pub trans: Option<Transition>,
    pub enter: Option<AnimRef>,
    pub exit: Option<AnimRef>,
    pub speed: Speed,
    pub frame_blend: bool,
    pub fill: bool,
    pub volume: Prop,
    pub fade_in: f64,
    pub fade_out: f64,
    /// Fill the empty edges with a blurred copy of the clip.
    #[serde(default)]
    pub backdrop: bool,
    /// Round corners and a soft shadow, for picture in picture.
    #[serde(default)]
    pub round: f32,
    #[serde(default)]
    pub shadow: f32,
    /// The moment everything builds up to, in seconds from the start of the clip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kill: Option<f64>,
}
impl Clip {
    pub fn new(id: Id, name: &str, start: f64, dur: f64, kind: ClipKind) -> Self {
        Clip {
            id,
            name: name.into(),
            start,
            dur,
            kind,
            tf: Transform::default(),
            blend: Blend::Normal,
            fx: vec![],
            trans: None,
            enter: None,
            exit: None,
            speed: Speed::default(),
            frame_blend: true,
            fill: true,
            volume: Prop::new(1.0),
            fade_in: 0.0,
            fade_out: 0.0,
            backdrop: false,
            round: 0.0,
            shadow: 0.0,
            kill: None,
        }
    }
    pub fn end(&self) -> f64 {
        self.start + self.dur
    }
    pub fn covers(&self, t: f64) -> bool {
        t >= self.start - 1e-7 && t < self.end() - 1e-7
    }
    pub fn media(&self) -> Option<Id> {
        if let ClipKind::Media { media, .. } = self.kind { Some(media) } else { None }
    }
    pub fn offset(&self) -> f64 {
        if let ClipKind::Media { offset, .. } = self.kind { offset } else { 0.0 }
    }
    /// Where in the source file a moment of this clip comes from.
    pub fn source_time(&self, local: f64) -> f64 {
        let total = self.dur * self.speed.mean();
        let used = self.dur * self.speed.area(local / self.dur.max(1e-6));
        self.offset() + if self.speed.reverse { total - used } else { used }
    }
    /// Cut `by` seconds off the front.
    pub fn trim_front(&mut self, by: f64) {
        let by = by.min(self.dur - 0.02);
        let at = if self.speed.reverse { self.offset() } else { self.source_time(by) };
        let cut = (by / self.dur) as f32;
        if !self.speed.is_constant() {
            self.speed = slice_speed(&self.speed, cut, 1.0);
        }
        self.start += by;
        self.dur -= by;
        if let ClipKind::Media { offset, .. } = &mut self.kind {
            *offset = at.max(0.0);
        }
        self.shift_keys(-by);
    }
    pub fn trim_back(&mut self, new_dur: f64) {
        let gone = self.dur * self.speed.mean();
        if new_dur < self.dur && !self.speed.is_constant() {
            self.speed = slice_speed(&self.speed, 0.0, (new_dur / self.dur) as f32);
        }
        let left = new_dur * self.speed.mean();
        if self.speed.reverse
            && let ClipKind::Media { offset, .. } = &mut self.kind
        {
            *offset = (*offset + gone - left).max(0.0);
        }
        self.dur = new_dur;
    }
    pub fn shift_keys(&mut self, dt: f64) {
        for p in self.tf.props() {
            p.shift(dt);
        }
        self.volume.shift(dt);
        if let Some(k) = &mut self.kill {
            *k += dt;
        }
        for f in &mut self.fx {
            for p in &mut f.p {
                p.shift(dt);
            }
        }
    }
    /// Move the kill. What leads up to it stretches along.
    pub fn set_kill(&mut self, to: f64) {
        let was = self.kill.replace(to).unwrap_or(0.0);
        if was < 0.02 || to < 0.02 {
            return;
        }
        for f in self.fx.iter_mut().filter(|f| f.when == When::Before) {
            for p in &mut f.p {
                for k in &mut p.keys {
                    k.t *= to / was;
                }
            }
        }
    }
    pub fn key_times(&self) -> Vec<f64> {
        let mut c = self.clone();
        let mut v: Vec<f64> = c.tf.props().iter().flat_map(|p| p.keys.iter().map(|k| k.t)).collect();
        for f in &self.fx {
            for p in &f.p {
                v.extend(p.keys.iter().map(|k| k.t));
            }
        }
        v.extend(self.volume.keys.iter().map(|k| k.t));
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 0.004);
        v
    }
}
fn slice_speed(s: &Speed, a: f32, b: f32) -> Speed {
    let mut p = vec![(0.0, s.at(a))];
    p.extend(s.points.iter().filter(|q| q.0 > a + 1e-3 && q.0 < b - 1e-3).map(|q| ((q.0 - a) / (b - a), q.1)));
    p.push((1.0, s.at(b)));
    Speed { points: p, reverse: s.reverse }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum TrackKind {
    Visual,
    Audio,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Track {
    pub id: Id,
    pub kind: TrackKind,
    pub hidden: bool,
    pub muted: bool,
    pub locked: bool,
    pub clips: Vec<Clip>,
}
impl Track {
    pub fn sort(&mut self) {
        self.clips.sort_by(|a, b| a.start.total_cmp(&b.start));
    }
    pub fn free(&self, start: f64, end: f64, except: &[Id]) -> bool {
        self.clips.iter().all(|c| except.contains(&c.id) || c.end() <= start + 1e-6 || c.start >= end - 1e-6)
    }
    /// The clip that ends exactly where clip `i` starts.
    pub fn before(&self, i: usize) -> Option<usize> {
        (i > 0 && (self.clips[i - 1].end() - self.clips[i].start).abs() < 0.002).then(|| i - 1)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum MarkMove {
    #[default]
    Still,
    Drift,
    Corners,
    Bounce,
}
/// A watermark over the whole edit.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Mark {
    pub on: bool,
    pub text: String,
    pub font: String,
    pub media: Option<Id>,
    pub colour: [f32; 3],
    pub size: f32,
    pub opacity: f32,
    /** 0 to 8, reading order */
    pub place: u8,
    pub tiled: bool,
    pub angle: f32,
    pub gap: f32,
    pub moves: MarkMove,
}
impl Default for Mark {
    fn default() -> Self {
        Mark {
            on: false,
            text: "@yourname".into(),
            font: "Poppins SemiBold".into(),
            media: None,
            colour: [1.0; 3],
            size: 0.04,
            opacity: 0.55,
            place: 8,
            tiled: false,
            angle: 0.0,
            gap: 0.18,
            moves: MarkMove::Still,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub name: String,
    pub w: u32,
    pub h: u32,
    pub fps: f64,
    /// Shutter angle in degrees. 180 is what a film camera does; 360 smears more.
    pub shutter: f32,
    pub tracks: Vec<Track>,
    pub media: Vec<Media>,
    pub markers: Vec<f64>,
    pub next: Id,
    #[serde(default)]
    pub mark: Mark,
}
impl Default for Project {
    fn default() -> Self {
        let mut p = Project {
            name: "Untitled".into(),
            w: 1920,
            h: 1080,
            fps: 60.0,
            shutter: 200.0,
            tracks: vec![],
            media: vec![],
            markers: vec![],
            next: 1,
            mark: Mark::default(),
        };
        p.add_track(TrackKind::Visual, 0);
        p.add_track(TrackKind::Audio, 1);
        p
    }
}
impl Project {
    pub fn new_id(&mut self) -> Id {
        self.next += 1;
        self.next
    }
    pub fn add_track(&mut self, kind: TrackKind, at: usize) -> usize {
        let id = self.new_id();
        let at = at.min(self.tracks.len());
        self.tracks.insert(at, Track { id, kind, hidden: false, muted: false, locked: false, clips: vec![] });
        at
    }
    pub fn dur(&self) -> f64 {
        self.tracks.iter().flat_map(|t| &t.clips).map(|c| c.end()).fold(0.0, f64::max)
    }
    pub fn media(&self, id: Id) -> Option<&Media> {
        self.media.iter().find(|m| m.id == id)
    }
    pub fn find(&self, id: Id) -> Option<(usize, usize)> {
        self.tracks.iter().enumerate().find_map(|(t, k)| k.clips.iter().position(|c| c.id == id).map(|i| (t, i)))
    }
    pub fn clip(&self, id: Id) -> Option<&Clip> {
        self.find(id).map(|(t, i)| &self.tracks[t].clips[i])
    }
    pub fn clip_mut(&mut self, id: Id) -> Option<&mut Clip> {
        let (t, i) = self.find(id)?;
        Some(&mut self.tracks[t].clips[i])
    }
    pub fn snap(&self, t: f64) -> f64 {
        (t * self.fps).round() / self.fps
    }
    /// Put a clip on `track` if it is free there, otherwise on a new or free track above it.
    pub fn place(&mut self, clip: Clip, track: Option<usize>, kind: TrackKind) -> Id {
        let id = clip.id;
        let fits = |t: &Track| t.kind == kind && !t.locked && t.free(clip.start, clip.end(), &[]);
        let from = track.unwrap_or(0);
        let at = match track.filter(|&i| i < self.tracks.len() && fits(&self.tracks[i])) {
            Some(i) => i,
            None => match (from..self.tracks.len()).find(|&i| fits(&self.tracks[i])) {
                Some(i) => i,
                None => {
                    let last = self.tracks.iter().rposition(|t| t.kind == kind).map(|i| i + 1).unwrap_or(0);
                    self.add_track(kind, last)
                }
            },
        };
        self.tracks[at].clips.push(clip);
        self.tracks[at].sort();
        id
    }
    pub fn split(&mut self, id: Id, t: f64) -> Option<Id> {
        let (k, i) = self.find(id)?;
        let c = &self.tracks[k].clips[i];
        if t <= c.start + 0.01 || t >= c.end() - 0.01 {
            return None;
        }
        let nid = self.new_id();
        let c = &mut self.tracks[k].clips[i];
        let cut = t - c.start;
        let mut right = c.clone();
        right.id = nid;
        right.trans = None;
        right.enter = None;
        right.fade_in = 0.0;
        right.trim_front(cut);
        c.trim_back(cut);
        c.exit = None;
        c.fade_out = 0.0;
        self.tracks[k].clips.insert(i + 1, right);
        Some(nid)
    }
    pub fn prune_tracks(&mut self) {
        for kind in [TrackKind::Visual, TrackKind::Audio] {
            while self.tracks.iter().filter(|t| t.kind == kind).count() > 1 {
                match self.tracks.iter().rposition(|t| t.kind == kind && t.clips.is_empty()) {
                    Some(i) => {
                        self.tracks.remove(i);
                    }
                    None => break,
                }
            }
        }
    }
}
