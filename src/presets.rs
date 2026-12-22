//! The library: effect definitions, and the presets built from them.
use crate::model::*;

#[derive(Clone, Copy, PartialEq)]
pub enum FxKind {
    Motion,
    Pass,
}
pub struct P(pub &'static str, pub f32, pub f32, pub f32); // name, min, max, default
pub struct FxDef {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: FxKind,
    pub p: &'static [P],
    pub c: &'static [(&'static str, [f32; 3])],
}

pub const fn hex(h: u32) -> [f32; 3] {
    [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
}
const BLUR: P = P("Motion blur", 0.0, 4.0, 1.0);
const RGB: P = P("Colour split", 0.0, 1.0, 0.0);
const FALL: P = P("Fall-off", 0.0, 20.0, 0.0);

macro_rules! fx {
    ($id:literal, $name:literal, $k:ident, [$($p:expr),*], [$($c:expr),*]) => {
        FxDef { id: $id, name: $name, kind: FxKind::$k, p: &[$($p),*], c: &[$($c),*] }
    };
}
pub static FX: &[FxDef] = &[
    // the last two settings of every movement are always blur and colour split
    fx!(
        "shake",
        "Shake",
        Motion,
        [
            P("Strength", 0.0, 3.0, 1.0),
            P("Speed", 1.0, 40.0, 14.0),
            P("Roll", 0.0, 3.0, 0.6),
            P("Zoom punch", -1.0, 2.0, 0.3),
            P("Fall-off", 0.0, 20.0, 5.0),
            BLUR,
            RGB
        ],
        []
    ),
    fx!(
        "recoil",
        "Recoil",
        Motion,
        [
            P("Strength", 0.0, 3.0, 1.0),
            P("Speed", 1.0, 20.0, 7.0),
            P("Angle", -180.0, 180.0, 90.0),
            P("Fall-off", 0.0, 20.0, 7.0),
            BLUR,
            RGB
        ],
        []
    ),
    fx!(
        "punch",
        "Zoom punch",
        Motion,
        [P("Zoom", -0.6, 2.0, 0.35), P("Roll", -45.0, 45.0, 0.0), P("Fall-off", 0.0, 20.0, 7.0), BLUR, RGB],
        []
    ),
    fx!(
        "pulse",
        "Beat pulse",
        Motion,
        [
            P("BPM", 40.0, 240.0, 140.0),
            P("Zoom", 0.0, 0.6, 0.12),
            P("Roll", 0.0, 15.0, 1.0),
            P("Sharpness", 1.0, 25.0, 9.0),
            BLUR,
            RGB
        ],
        []
    ),
    fx!(
        "swing",
        "3D swing",
        Motion,
        [P("Angle", -70.0, 70.0, 32.0), P("Speed", 0.2, 8.0, 1.6), P("Fall-off", 0.0, 10.0, 2.4), BLUR, RGB],
        []
    ),
    fx!("handheld", "Handheld", Motion, [P("Amount", 0.0, 4.0, 1.0), P("Speed", 0.2, 6.0, 1.6), BLUR, RGB], []),
    fx!("push", "Slow push", Motion, [P("From", 1.0, 3.0, 1.0), P("To", 1.0, 3.0, 1.15), BLUR, RGB], []),
    fx!("spin", "Spin in", Motion, [P("Turns", -3.0, 3.0, 1.0), P("Settle", 0.05, 2.0, 0.6), BLUR, RGB], []),
    fx!(
        "whip",
        "Whip in",
        Motion,
        [P("Distance", 0.0, 8.0, 3.5), P("Angle", -180.0, 180.0, 0.0), P("Settle", 0.05, 2.0, 0.45), BLUR, RGB],
        []
    ),
    fx!("stutter", "Stutter", Motion, [P("Jumps / s", 2.0, 30.0, 10.0), P("Size", 0.0, 2.0, 0.35), BLUR, RGB], []),
    fx!("heart", "Heartbeat", Motion, [P("Beats / s", 0.3, 5.0, 1.4), P("Size", 0.0, 1.0, 0.16), BLUR, RGB], []),
    fx!("gauss", "Blur", Pass, [P("Radius", 0.0, 0.12, 0.012), FALL], []),
    fx!(
        "zoomblur",
        "Zoom blur",
        Pass,
        [P("Amount", 0.0, 1.0, 0.25), P("Centre X", -1.0, 1.0, 0.0), P("Centre Y", -1.0, 1.0, 0.0), FALL],
        []
    ),
    fx!("spinblur", "Spin blur", Pass, [P("Amount", 0.0, 1.0, 0.2), FALL], []),
    fx!("dirblur", "Directional blur", Pass, [P("Angle", -180.0, 180.0, 0.0), P("Amount", 0.0, 0.6, 0.1), FALL], []),
    fx!("lensblur", "Lens blur", Pass, [P("Radius", 0.0, 0.08, 0.02), P("Highlights", 0.0, 1.0, 0.6), FALL], []),
    fx!(
        "tilt",
        "Tilt shift",
        Pass,
        [P("Focus", -0.5, 0.5, 0.0), P("Width", 0.0, 0.6, 0.14), P("Blur", 0.0, 0.05, 0.016)],
        []
    ),
    fx!(
        "glow",
        "Deep glow",
        Pass,
        [P("Threshold", 0.0, 1.0, 0.55), P("Intensity", 0.0, 4.0, 0.9), P("Spread", 0.0, 1.0, 0.65), FALL],
        [("Tint", hex(0xffffff))]
    ),
    fx!(
        "rays",
        "Light rays",
        Pass,
        [
            P("Threshold", 0.0, 1.0, 0.6),
            P("Length", 0.0, 1.0, 0.6),
            P("Intensity", 0.0, 4.0, 1.2),
            P("Centre X", -1.0, 1.0, 0.0),
            P("Centre Y", -1.0, 1.0, 0.3),
            FALL
        ],
        [("Tint", hex(0xffe9c8))]
    ),
    fx!(
        "streaks",
        "Anamorphic streaks",
        Pass,
        [P("Threshold", 0.0, 1.0, 0.72), P("Length", 0.0, 1.0, 0.5), P("Intensity", 0.0, 4.0, 1.2), FALL],
        [("Tint", hex(0x6fa8ff))]
    ),
    fx!(
        "leak",
        "Light leak",
        Pass,
        [P("Intensity", 0.0, 2.0, 0.9), P("Speed", 0.0, 4.0, 1.0)],
        [("Colour", hex(0xff5a1e)), ("Core", hex(0xffd27a))]
    ),
    fx!(
        "burn",
        "Film burn",
        Pass,
        [P("Amount", 0.0, 2.0, 1.0), P("Speed", 0.1, 4.0, 1.4), P("Fall-off", 0.0, 20.0, 3.0)],
        []
    ),
    fx!(
        "flash",
        "Flash",
        Pass,
        [P("Strength", 0.0, 3.0, 1.0), P("Fall-off", 0.0, 30.0, 9.0)],
        [("Colour", hex(0xffffff))]
    ),
    fx!("strobe", "Strobe", Pass, [P("Flashes / s", 1.0, 30.0, 12.0), P("Strength", 0.0, 1.0, 0.8)], []),
    fx!(
        "drain",
        "Drain",
        Pass,
        [
            P("To black", 0.0, 1.0, 1.0),
            P("To grey", 0.0, 1.0, 0.25),
            P("Neon", 0.0, 1.0, 0.0),
            P("Hold back", 0.3, 8.0, 1.5)
        ],
        [("Neon top", hex(0xa9e6ff)), ("Neon bottom", hex(0xff9fc4))]
    ),
    fx!(
        "blast",
        "Exposure blast",
        Pass,
        [
            P("Exposure", 0.0, 6.0, 2.1),
            P("Colour", 0.0, 3.0, 0.55),
            P("Contrast", 0.0, 1.5, 0.3),
            P("Settle time", 0.1, 4.0, 1.25)
        ],
        []
    ),
    fx!(
        "grade",
        "Colour",
        Pass,
        [
            P("Exposure", -3.0, 3.0, 0.0),
            P("Contrast", -1.0, 1.0, 0.0),
            P("Saturation", -1.0, 1.0, 0.0),
            P("Vibrance", -1.0, 1.0, 0.0),
            P("Temperature", -1.0, 1.0, 0.0),
            P("Tint", -1.0, 1.0, 0.0),
            P("Highlights", -1.0, 1.0, 0.0),
            P("Shadows", -1.0, 1.0, 0.0),
            P("Fade", 0.0, 1.0, 0.0),
            P("Split tone", 0.0, 1.0, 0.0)
        ],
        [("Shadow tone", hex(0x1f4e63)), ("Highlight tone", hex(0xffb074))]
    ),
    fx!(
        "duo",
        "Duotone",
        Pass,
        [P("Mix", 0.0, 1.0, 1.0), P("Contrast", 0.0, 2.0, 1.1)],
        [("Dark", hex(0x140a24)), ("Light", hex(0xff5b3a))]
    ),
    fx!("bw", "Black & white", Pass, [P("Contrast", 0.0, 3.0, 1.3), P("Mix", 0.0, 1.0, 1.0), FALL], []),
    fx!(
        "impact",
        "Impact frame",
        Pass,
        [
            P("White frames", 0.0, 8.0, 2.0),
            P("Ink frames", 0.0, 12.0, 3.0),
            P("Punch length", 0.0, 1.5, 0.28),
            P("Contrast", 0.5, 4.0, 2.2)
        ],
        []
    ),
    fx!(
        "ink",
        "Ink",
        Pass,
        [P("Threshold", 0.0, 1.0, 0.42), P("Softness", 0.0, 0.5, 0.03), P("Outline", 0.0, 1.0, 0.6)],
        [("Ink", hex(0x0c0a0d)), ("Paper", hex(0xf4efe6))]
    ),
    fx!("invert", "Invert", Pass, [P("Mix", 0.0, 1.0, 1.0), P("Fall-off", 0.0, 30.0, 0.0)], []),
    fx!("chroma", "Lens fringe", Pass, [P("Amount", 0.0, 1.0, 0.25), FALL], []),
    fx!("rgb", "RGB split", Pass, [P("Amount", 0.0, 0.2, 0.012), P("Angle", -180.0, 180.0, 0.0), FALL], []),
    fx!(
        "bulge",
        "Lens punch",
        Pass,
        [P("Amount", -1.5, 1.5, 0.5), P("Fall-off", 0.0, 20.0, 6.0), P("Wobble", 0.0, 12.0, 0.0)],
        []
    ),
    fx!(
        "heat",
        "Heat haze",
        Pass,
        [P("Amount", 0.0, 1.0, 0.25), P("Scale", 1.0, 30.0, 9.0), P("Speed", 0.0, 6.0, 1.5)],
        []
    ),
    fx!(
        "liquid",
        "Liquid warp",
        Pass,
        [P("Amount", 0.0, 1.0, 0.4), P("Scale", 0.5, 8.0, 2.2), P("Speed", 0.0, 4.0, 1.0), FALL],
        []
    ),
    fx!(
        "swirl",
        "Swirl",
        Pass,
        [P("Amount", -6.0, 6.0, 2.0), P("Radius", 0.1, 1.5, 0.8), P("Fall-off", 0.0, 20.0, 5.0)],
        []
    ),
    fx!(
        "kaleido",
        "Kaleidoscope",
        Pass,
        [P("Segments", 2.0, 16.0, 6.0), P("Spin", -2.0, 2.0, 0.15), P("Zoom", 0.3, 3.0, 1.0)],
        []
    ),
    fx!("mirror", "Mirror", Pass, [P("Angle", -180.0, 180.0, 0.0), P("Centre", -0.5, 0.5, 0.0)], []),
    fx!("pixel", "Pixelate", Pass, [P("Size", 0.002, 0.15, 0.02), FALL], []),
    fx!(
        "glitch",
        "Digital glitch",
        Pass,
        [
            P("Amount", 0.0, 1.0, 0.45),
            P("Rate", 2.0, 30.0, 14.0),
            P("Blocks", 4.0, 60.0, 18.0),
            P("Colour split", 0.0, 1.0, 0.5),
            FALL
        ],
        []
    ),
    fx!(
        "smear",
        "Datamosh",
        Pass,
        [P("Amount", 0.0, 1.0, 0.5), P("Block size", 0.01, 0.12, 0.035), P("Fall-off", 0.0, 20.0, 0.0)],
        []
    ),
    fx!(
        "sort",
        "Pixel sort",
        Pass,
        [P("Threshold", 0.0, 1.0, 0.45), P("Length", 0.0, 1.0, 0.4), P("Angle", -180.0, 180.0, 90.0), FALL],
        []
    ),
    fx!(
        "vhs",
        "VHS",
        Pass,
        [P("Amount", 0.0, 1.0, 0.7), P("Tracking", 0.0, 1.0, 0.4), P("Colour bleed", 0.0, 1.0, 0.6)],
        []
    ),
    fx!("crt", "CRT", Pass, [P("Scanlines", 0.0, 1.0, 0.5), P("Curve", 0.0, 1.0, 0.35), P("Mask", 0.0, 1.0, 0.4)], []),
    fx!("grain", "Film grain", Pass, [P("Amount", 0.0, 1.0, 0.25), P("Size", 0.5, 4.0, 1.3)], []),
    fx!("vignette", "Vignette", Pass, [P("Amount", 0.0, 1.0, 0.45), P("Softness", 0.05, 1.0, 0.6)], []),
    fx!(
        "bars",
        "Cinema bars",
        Pass,
        [P("Ratio", 1.4, 3.0, 2.39), P("Slide in", 0.0, 2.0, 0.5)],
        [("Colour", hex(0x000000))]
    ),
    fx!(
        "film",
        "Old film",
        Pass,
        [
            P("Dust", 0.0, 1.0, 0.5),
            P("Scratches", 0.0, 1.0, 0.4),
            P("Gate weave", 0.0, 1.0, 0.4),
            P("Flicker", 0.0, 1.0, 0.35)
        ],
        []
    ),
    fx!(
        "halftone",
        "Halftone",
        Pass,
        [P("Dot size", 0.003, 0.04, 0.009), P("Mix", 0.0, 1.0, 1.0), P("Angle", -90.0, 90.0, 30.0)],
        [("Ink", hex(0x141016)), ("Paper", hex(0xf5ead2))]
    ),
    fx!(
        "comic",
        "Comic",
        Pass,
        [P("Levels", 2.0, 10.0, 4.0), P("Outline", 0.0, 2.0, 1.0), P("Dots", 0.0, 1.0, 0.5)],
        []
    ),
    fx!(
        "edges",
        "Neon edges",
        Pass,
        [P("Strength", 0.0, 4.0, 1.6), P("Darken", 0.0, 1.0, 0.75), FALL],
        [("Colour", hex(0x57e0ff))]
    ),
    fx!(
        "lines",
        "Speed lines",
        Pass,
        [P("Amount", 0.0, 1.0, 0.6), P("Density", 20.0, 300.0, 120.0), P("Clear centre", 0.0, 1.0, 0.5), FALL],
        [("Colour", hex(0xffffff))]
    ),
    fx!(
        "embers",
        "Embers",
        Pass,
        [P("Amount", 0.0, 1.0, 0.5), P("Size", 0.2, 3.0, 1.0), P("Speed", 0.0, 4.0, 1.0)],
        [("Colour", hex(0xff8a3c))]
    ),
    fx!("sharpen", "Sharpen", Pass, [P("Amount", 0.0, 2.0, 0.5)], []),
    fx!(
        "flip",
        "3D flip",
        Motion,
        [P("Turns", -3.0, 3.0, 1.0), P("Upright", 0.0, 1.0, 0.0), P("Settle", 0.1, 3.0, 0.8), BLUR, RGB],
        []
    ),
    fx!(
        "jelly",
        "Jelly",
        Motion,
        [P("Strength", 0.0, 2.0, 0.6), P("Speed", 0.5, 12.0, 3.4), P("Fall-off", 0.0, 15.0, 4.0), BLUR, RGB],
        []
    ),
    fx!(
        "parallax",
        "3D camera",
        Motion,
        [P("Turn", 0.0, 45.0, 12.0), P("Tilt", 0.0, 45.0, 6.0), P("Speed", 0.05, 4.0, 0.5), BLUR, RGB],
        []
    ),
    fx!(
        "pound",
        "Slam down",
        Motion,
        [P("Height", 0.0, 6.0, 2.0), P("Impact", 0.0, 3.0, 1.0), P("Fall time", 0.03, 0.8, 0.16), BLUR, RGB],
        []
    ),
    fx!(
        "pendulum",
        "Pendulum",
        Motion,
        [P("Angle", 0.0, 45.0, 9.0), P("Speed", 0.1, 6.0, 1.0), P("Fall-off", 0.0, 10.0, 0.0), BLUR, RGB],
        []
    ),
    fx!(
        "snapzoom",
        "Snap zooms",
        Motion,
        [P("BPM", 40.0, 240.0, 140.0), P("Zoom", 0.0, 1.0, 0.18), P("Steps", 1.0, 8.0, 4.0), BLUR, RGB],
        []
    ),
    fx!(
        "fluted",
        "Ribbed glass",
        Pass,
        [P("Ribs", 4.0, 90.0, 26.0), P("Strength", 0.0, 2.0, 0.8), P("Angle", -180.0, 180.0, 0.0), FALL],
        []
    ),
    fx!(
        "dither",
        "Dither",
        Pass,
        [P("Pixel size", 1.0, 16.0, 4.0), P("Levels", 1.0, 8.0, 1.0), P("Mix", 0.0, 1.0, 1.0)],
        [("Dark", hex(0x0d0c10)), ("Light", hex(0xf2ead8))]
    ),
    fx!(
        "ascii",
        "ASCII",
        Pass,
        [P("Size", 0.006, 0.05, 0.014), P("Mix", 0.0, 1.0, 1.0), P("Own colours", 0.0, 1.0, 0.0)],
        [("Colour", hex(0x6dff9c))]
    ),
    fx!("thermal", "Heat vision", Pass, [P("Mix", 0.0, 1.0, 1.0)], []),
    fx!(
        "sheen",
        "Light sweep",
        Pass,
        [P("Angle", -180.0, 180.0, 20.0), P("Width", 0.02, 0.8, 0.16), P("Strength", 0.0, 3.0, 1.0)],
        [("Colour", hex(0xffffff))]
    ),
    fx!(
        "snow",
        "Snow",
        Pass,
        [P("Amount", 0.0, 1.0, 0.5), P("Size", 0.2, 3.0, 1.0), P("Speed", 0.0, 4.0, 1.0), P("Wind", -3.0, 3.0, 0.5)],
        [("Colour", hex(0xffffff))]
    ),
    fx!(
        "dust",
        "Dust",
        Pass,
        [P("Amount", 0.0, 1.0, 0.5), P("Size", 0.2, 3.0, 1.0), P("Speed", 0.0, 4.0, 1.0)],
        [("Colour", hex(0xffe6bf))]
    ),
    fx!(
        "clones",
        "Clones",
        Pass,
        [P("Copies", 1.0, 9.0, 3.0), P("Mirror", 0.0, 1.0, 1.0), P("Speed", 0.0, 20.0, 0.0)],
        []
    ),
    fx!(
        "panels",
        "Panels",
        Pass,
        [
            P("Panels", 2.0, 9.0, 3.0),
            P("Difference", 0.0, 1.0, 0.5),
            P("Gap", 0.0, 0.03, 0.005),
            P("Slant", -1.0, 1.0, 0.25)
        ],
        []
    ),
    fx!("holo", "Hologram", Pass, [P("Mix", 0.0, 1.0, 1.0)], [("Colour", hex(0x59d8ff))]),
    fx!(
        "star",
        "Star glints",
        Pass,
        [
            P("Threshold", 0.0, 1.0, 0.8),
            P("Length", 0.0, 1.5, 0.6),
            P("Intensity", 0.0, 4.0, 1.3),
            P("Points", 2.0, 8.0, 4.0),
            P("Angle", -90.0, 90.0, 45.0),
            FALL
        ],
        [("Tint", hex(0xfff3e0))]
    ),
    fx!(
        "prism",
        "Prism",
        Pass,
        [P("Amount", 0.0, 1.0, 0.35), P("Copies", 2.0, 9.0, 6.0), P("Spin", -3.0, 3.0, 0.3), FALL],
        []
    ),
    fx!(
        "wavewarp",
        "Wave",
        Pass,
        [
            P("Amount", 0.0, 2.0, 0.4),
            P("Waves", 0.2, 12.0, 1.6),
            P("Speed", 0.0, 6.0, 1.0),
            P("Angle", -180.0, 180.0, 90.0),
            FALL
        ],
        []
    ),
    fx!("zoomrgb", "Spectral zoom", Pass, [P("Amount", 0.0, 1.0, 0.4), FALL], []),
    fx!("frost", "Frosted glass", Pass, [P("Amount", 0.0, 3.0, 1.0), P("Grain", 1.0, 6.0, 1.0), FALL], []),
    fx!(
        "lightning",
        "Lightning",
        Pass,
        [P("Strength", 0.0, 3.0, 1.2), P("Shape", 0.0, 50.0, 3.0), P("Fall-off", 0.0, 15.0, 3.2)],
        [("Colour", hex(0x7fa8ff))]
    ),
    fx!(
        "crack",
        "Cracked glass",
        Pass,
        [
            P("Amount", 0.0, 2.0, 1.0),
            P("Shards", 5.0, 40.0, 14.0),
            P("Centre X", -1.0, 1.0, 0.0),
            P("Centre Y", -1.0, 1.0, 0.0),
            FALL
        ],
        []
    ),
    fx!(
        "hurt",
        "Tunnel",
        Pass,
        [P("Amount", 0.0, 1.5, 0.9), P("BPM", 0.0, 240.0, 0.0), FALL],
        [("Colour", hex(0xd6120c))]
    ),
    fx!(
        "wash",
        "Colour wash",
        Pass,
        [P("Mix", 0.0, 1.0, 0.7), P("Speed", 0.0, 6.0, 1.0)],
        [("One", hex(0xff4d2e)), ("Two", hex(0x3a49ff)), ("Three", hex(0xffb14a))]
    ),
    fx!(
        "slash",
        "Slash",
        Pass,
        [P("Angle", -180.0, 180.0, 24.0), P("Slip", 0.0, 1.0, 0.22), P("Fall-off", 0.0, 20.0, 4.0)],
        [("Colour", hex(0xffffff))]
    ),
    fx!(
        "rainbow",
        "Rainbow",
        Pass,
        [
            P("Tint", 0.0, 1.0, 0.6),
            P("Lit edges", 0.0, 1.0, 0.0),
            P("Speed", 0.0, 4.0, 0.6),
            P("Bands", 0.1, 4.0, 0.8),
            P("Angle", -180.0, 180.0, 25.0),
            FALL
        ],
        []
    ),
];
pub fn fx_def(id: &str) -> Option<&'static FxDef> {
    FX.iter().find(|f| f.id == id)
}
pub fn make_fx(id: &str, p: &[f32], c: &[u32]) -> Fx {
    let d = fx_def(id).unwrap_or_else(|| panic!("no effect called {id}"));
    Fx {
        id: id.into(),
        on: true,
        when: When::All,
        p: d.p.iter().enumerate().map(|(i, x)| Prop::new(p.get(i).copied().unwrap_or(x.3))).collect(),
        c: d.c.iter().enumerate().map(|(i, x)| c.get(i).map(|h| hex(*h)).unwrap_or(x.1)).collect(),
    }
}

pub struct Preset {
    pub name: &'static str,
    pub cat: &'static str,
    pub dur: f64,
    /** seconds until the hit, 0 for effects without one */
    pub kill: f64,
    /** how many of the effects lead up to it */
    pub lead: usize,
    pub fx: &'static [(&'static str, &'static [f32], &'static [u32])],
}
/// Something that builds up, and what happens when it hits.
macro_rules! kill {
    (
        $name:literal, $k:literal, $after:literal,
        [$(($b:literal, [$($bp:expr),*] $(, [$($bc:expr),*])?)),*],
        [$(($a:literal, [$($ap:expr),*] $(, [$($ac:expr),*])?)),*]
    ) => {
        Preset {
            name: $name,
            cat: "Kill",
            dur: $k + $after,
            kill: $k,
            lead: {
                const L: &[&str] = &[$($b),*];
                L.len()
            },
            fx: &[
                $(($b, &[$($bp),*], &[$($($bc),*)?]),)*
                $(($a, &[$($ap),*], &[$($($ac),*)?])),*
            ],
        }
    };
}
macro_rules! pre {
    ($cat:literal, $name:literal, $dur:literal, $(($id:literal, [$($p:expr),*] $(, [$($c:expr),*])?)),+) => {
        Preset {
            name: $name,
            cat: $cat,
            dur: $dur,
            kill: 0.0,
            lead: 0,
            fx: &[$(($id, &[$($p),*], &[$($($c),*)?])),+],
        }
    };
}

/// What letters can show instead of a colour: id, name, light colour, deep colour, whether it is the clip behind, glow.
pub static INLAYS: &[(&str, &str, u32, u32, bool, f32)] = &[
    ("edges", "Lit outlines", 0x4fc3ff, 0x16336e, true, 0.4),
    ("glass", "Frosted glass", 0xffffff, 0xffffff, true, 0.0),
    ("invert", "Negative", 0xffffff, 0xffffff, true, 0.0),
    ("water", "Water", 0x5fd0ff, 0x0a3f96, false, 0.18),
    ("smoke", "Smoke", 0xf2f5fa, 0x2a3040, false, 0.0),
    ("fire", "Fire", 0xff7a14, 0xa81604, false, 0.2),
    ("stars", "Night sky", 0xb67cff, 0x1a1450, false, 0.35),
    ("volts", "Electric", 0x6fb4ff, 0x0b1648, false, 0.25),
    ("liquid", "Liquid metal", 0xe9eef5, 0x1c222c, false, 0.0),
];
pub static EFFECT_CATS: &[&str] =
    &["Kill", "Clean", "Shake", "Impact", "Rhythm", "Blur", "Light", "Lens", "Glitch", "Film", "Stylize"];
pub static EFFECTS: &[Preset] = &[
    // Kill: a build-up, then the hit. The numbers are seconds before and after it
    kill!(
        "Grey kill",
        1.0,
        1.0,
        [("drain", [0.35, 1.0, 0.0, 1.1]), ("push", [1.0, 1.09, 1.0, 0.0])],
        [("blast", [1.5, 0.6, 0.3, 1.0]), ("flash", [0.8, 12.0]), ("shake", [1.2, 15.0, 0.6, 0.5, 5.5, 1.3, 0.2])]
    ),
    kill!(
        "Grey kill heavy",
        1.2,
        1.1,
        [("drain", [0.6, 1.0, 0.0, 1.3]), ("handheld", [1.7, 5.0, 1.0, 0.0])],
        [("blast", [2.3, 0.8, 0.45, 1.1]), ("flash", [1.2, 9.0]), ("shake", [2.2, 13.0, 1.2, 0.9, 4.6, 1.6, 0.4])]
    ),
    kill!(
        "Black kill",
        1.0,
        1.0,
        [("drain", [1.0, 0.4, 0.0, 1.6])],
        [("blast", [1.9, 0.7, 0.4, 1.0]), ("flash", [1.0, 13.0]), ("shake", [1.4, 15.0, 0.7, 0.6, 5.5, 1.4, 0.25])]
    ),
    kill!(
        "Rainbow kill",
        1.2,
        1.4,
        [("drain", [0.35, 0.9, 0.0, 1.2]), ("rainbow", [0.0, 1.0, 0.5, 0.7, 25.0, 0.0])],
        [
            ("blast", [1.7, 1.0, 0.4, 1.2]),
            ("rainbow", [0.95, 0.0, 0.9, 0.7, 25.0, 2.2]),
            ("flash", [0.8, 12.0]),
            ("shake", [1.4, 15.0, 0.7, 0.55, 5.0, 1.4, 0.55])
        ]
    ),
    kill!(
        "Rainbow burst",
        0.9,
        1.4,
        [("drain", [0.25, 1.0, 0.0, 1.1]), ("push", [1.0, 1.10, 1.0, 0.0])],
        [
            ("blast", [1.0, 0.5, 0.2, 0.8]),
            ("rainbow", [1.0, 0.55, 1.6, 1.3, 25.0, 2.6]),
            ("flash", [1.0, 11.0]),
            ("punch", [0.38, 3.0, 6.0, 1.5, 0.35])
        ]
    ),
    kill!(
        "Rainbow clean",
        1.0,
        1.5,
        [("drain", [0.15, 0.85, 0.0, 1.2])],
        [("rainbow", [0.6, 0.0, 0.5, 0.45, 25.0, 1.9]), ("blast", [1.4, 0.8, 0.25, 1.3])]
    ),
    kill!(
        "Clean kill",
        1.0,
        1.3,
        [("drain", [0.18, 0.6, 0.0, 1.4])],
        [("blast", [1.6, 0.55, 0.28, 1.25]), ("glow", [0.8, 0.3, 0.6, 2.4])]
    ),
    kill!(
        "Clean push",
        1.0,
        1.2,
        [("push", [1.0, 1.16, 1.0, 0.0]), ("vignette", [0.45, 0.6])],
        [("blast", [1.1, 0.5, 0.25, 1.1]), ("punch", [0.18, 0.0, 4.5, 1.2, 0.0])]
    ),
    kill!(
        "Clean focus",
        0.8,
        1.2,
        [("lensblur", [0.024, 0.7, 0.0]), ("drain", [0.2, 0.4, 0.0, 1.3])],
        [("blast", [1.5, 0.6, 0.3, 1.1])]
    ),
    kill!(
        "Clean cold to warm",
        1.0,
        1.4,
        [("grade", [-0.9, 0.12, -0.55, 0.0, -0.55, 0.0, 0.0, -0.05, 0.0, 0.4], [0x12325a, 0xcfe4ff])],
        [("blast", [1.5, 0.9, 0.3, 1.3]), ("glow", [0.75, 0.55, 0.7, 2.4], [0xffc890])]
    ),
    kill!(
        "Neon kill",
        1.2,
        1.1,
        [("drain", [0.8, 0.15, 1.0, 5.0]), ("glow", [0.85, 0.7, 0.7, 0.0])],
        [("blast", [2.0, 0.8, 0.4, 1.1]), ("flash", [1.0, 10.0]), ("shake", [1.4, 15.0, 0.7, 0.6, 5.2, 1.4, 0.3])]
    ),
    kill!(
        "Heartbeat kill",
        1.5,
        1.0,
        [("heart", [1.7, 0.08, 1.2, 0.0]), ("drain", [0.35, 0.9, 0.0, 0.9]), ("vignette", [0.75, 0.5])],
        [("flash", [1.0, 10.0]), ("blast", [1.8, 0.7, 0.4, 1.0]), ("shake", [1.6, 14.0, 0.8, 0.7, 5.2, 1.4, 0.3])]
    ),
    kill!(
        "Red kill",
        1.0,
        1.1,
        [("bw", [1.7, 0.92, 0.0]), ("hurt", [0.95, 0.0, 0.0])],
        [
            ("flash", [1.1, 9.0], [0xff2a1a]),
            ("blast", [1.3, 1.0, 0.5, 1.0]),
            ("shake", [1.7, 14.0, 0.9, 0.6, 5.0, 1.4, 0.3])
        ]
    ),
    kill!(
        "Ice kill",
        1.1,
        1.2,
        [
            ("grade", [-0.3, 0.12, -0.5, 0.0, -0.6, 0.0, 0.0, 0.05, 0.05, 0.4], [0x1b4470, 0xeaf6ff]),
            ("frost", [1.1, 1.0, 0.0])
        ],
        [
            ("crack", [1.1, 15.0, 0.0, 0.0, 1.6]),
            ("flash", [0.8, 13.0], [0xdff2ff]),
            ("shake", [1.3, 15.0, 0.6, 0.45, 5.6, 1.2, 0.2])
        ]
    ),
    kill!(
        "Storm kill",
        1.2,
        1.2,
        [
            ("grade", [-1.1, 0.2, -0.35, 0.0, -0.45, 0.0, 0.0, -0.05, 0.0, 0.3], [0x14284a, 0xcfe0ff]),
            ("handheld", [1.4, 4.0, 1.0, 0.0])
        ],
        [
            ("lightning", [1.7, 3.0, 2.8]),
            ("flash", [0.9, 11.0], [0xcfe0ff]),
            ("shake", [1.5, 16.0, 0.7, 0.45, 5.0, 1.2, 0.25]),
            ("glow", [0.6, 0.9, 0.8, 3.6])
        ]
    ),
    kill!(
        "Golden kill",
        1.0,
        1.4,
        [("grade", [-0.55, 0.15, -0.35, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.3], [0x2a1a10, 0xffd59a])],
        [("burn", [1.2, 1.8, 2.8]), ("blast", [1.3, 0.8, 0.3, 1.2]), ("shake", [1.0, 14.0, 0.5, 0.45, 5.5, 1.3, 0.1])]
    ),
    kill!(
        "Manga kill",
        0.8,
        1.0,
        [("bw", [1.9, 1.0, 0.0]), ("lines", [0.75, 150.0, 0.55, 0.0])],
        [
            ("impact", [2.0, 5.0, 0.2, 2.8]),
            ("lines", [0.8, 150.0, 0.5, 4.5], [0x000000]),
            ("shake", [1.6, 18.0, 0.7, 0.6, 6.2, 0.9, 0.0])
        ]
    ),
    kill!(
        "Negative kill",
        0.9,
        0.9,
        [("drain", [0.45, 1.0, 0.0, 1.2])],
        [("invert", [1.0, 14.0]), ("blast", [1.2, 0.6, 0.6, 0.8]), ("shake", [1.4, 17.0, 0.6, 0.5, 6.2, 1.1, 0.2])]
    ),
    kill!(
        "Glitch kill",
        1.0,
        0.9,
        [("vhs", [0.9, 0.6, 0.8]), ("drain", [0.3, 0.6, 0.0, 1.3])],
        [
            ("glitch", [0.9, 20.0, 16.0, 0.9, 4.0]),
            ("flash", [0.7, 13.0]),
            ("shake", [1.4, 16.0, 0.7, 0.4, 5.6, 1.2, 0.9])
        ]
    ),
    kill!(
        "Mosh kill",
        0.9,
        1.0,
        [("smear", [0.75, 0.04, 0.0])],
        [
            ("smear", [0.7, 0.05, 7.0]),
            ("blast", [1.4, 0.7, 0.35, 0.9]),
            ("shake", [1.5, 14.0, 0.7, 0.45, 5.6, 1.2, 0.6])
        ]
    ),
    kill!(
        "Pixel kill",
        0.8,
        0.9,
        [("pixel", [0.05, 0.0]), ("drain", [0.2, 0.7, 0.0, 1.2])],
        [("flash", [1.0, 11.0]), ("blast", [1.2, 0.7, 0.3, 0.9]), ("punch", [0.42, 0.0, 6.5, 1.4, 0.3])]
    ),
    kill!(
        "Speed kill",
        0.8,
        0.9,
        [("lines", [0.7, 130.0, 0.55, 0.0]), ("zoomblur", [0.3, 0.0, 0.0, 0.0]), ("push", [1.0, 1.22, 1.0, 0.0])],
        [("flash", [1.0, 11.0]), ("zoomblur", [0.6, 0.0, 0.0, 9.0]), ("shake", [1.7, 15.0, 0.8, 0.8, 5.4, 1.4, 0.3])]
    ),
    kill!(
        "Spin kill",
        0.8,
        1.0,
        [("spinblur", [0.3, 0.0]), ("drain", [0.3, 0.7, 0.0, 1.2])],
        [("spin", [1.0, 0.65, 1.3, 0.1]), ("flash", [0.9, 11.0]), ("blast", [1.2, 0.6, 0.3, 1.0])]
    ),
    kill!(
        "3D kill",
        1.2,
        1.2,
        [("parallax", [16.0, 8.0, 0.55, 1.0, 0.0]), ("drain", [0.3, 0.8, 0.0, 1.2])],
        [
            ("swing", [26.0, 3.2, 3.8, 1.3, 0.25]),
            ("shake", [1.0, 13.0, 0.5, 0.4, 5.2, 1.0, 0.2]),
            ("flash", [0.9, 11.0]),
            ("blast", [1.3, 0.6, 0.3, 1.0])
        ]
    ),
    kill!(
        "Strobe kill",
        0.9,
        0.9,
        [("drain", [0.4, 1.0, 0.0, 1.1])],
        [("strobe", [16.0, 0.75]), ("blast", [1.2, 0.6, 0.4, 0.8]), ("shake", [1.7, 16.0, 0.8, 0.5, 5.2, 1.2, 0.3])]
    ),
    kill!(
        "Star kill",
        1.0,
        1.1,
        [("drain", [0.55, 0.8, 0.0, 1.3])],
        [("star", [0.55, 0.95, 2.2, 6.0, 30.0, 3.2]), ("flash", [0.8, 12.0]), ("punch", [0.32, 0.0, 6.0, 1.4, 0.1])]
    ),
    kill!(
        "Slash kill",
        0.9,
        1.0,
        [("drain", [0.35, 1.0, 0.0, 1.1]), ("push", [1.0, 1.08, 1.0, 0.0])],
        [
            ("slash", [28.0, 0.28, 3.4]),
            ("blast", [1.3, 0.7, 0.35, 0.9]),
            ("shake", [1.0, 17.0, 0.5, 0.2, 5.6, 1.1, 0.25])
        ]
    ),
    kill!(
        "Heat kill",
        1.0,
        1.1,
        [("thermal", [1.0])],
        [
            ("blast", [1.8, 0.9, 0.4, 1.0]),
            ("flash", [0.9, 11.0], [0xffb060]),
            ("shake", [1.4, 15.0, 0.7, 0.5, 5.4, 1.3, 0.25])
        ]
    ),
    // Clean: drain before the kill, blast on it, nothing else
    pre!("Clean", "Clean hit", 1.3, ("blast", [2.1, 0.55, 0.30, 1.25]), ("glow", [0.8, 0.30, 0.6, 2.2])),
    pre!("Clean", "White out hit", 1.5, ("blast", [3.0, 0.7, 0.45, 1.3]), ("glow", [0.75, 0.45, 0.8, 3.5])),
    pre!("Clean", "Colour hit", 1.4, ("blast", [1.3, 1.1, 0.6, 1.4]), ("glow", [0.85, 0.25, 0.7, 3.0])),
    pre!("Clean", "Tap", 0.6, ("blast", [1.2, 0.35, 0.18, 0.55])),
    pre!("Clean", "Fade to kill", 1.0, ("drain", [1.0, 0.25, 0.0, 1.5])),
    pre!("Clean", "Grey to kill", 1.0, ("drain", [0.35, 1.0, 0.0, 1.0])),
    pre!("Clean", "Neon to kill", 1.4, ("drain", [1.0, 0.15, 1.0, 5.0]), ("glow", [0.85, 0.8, 0.7, 0.0])),
    // Shake
    pre!("Shake", "Hit shake", 0.7, ("shake", [1.0, 15.0, 0.6, 0.35, 5.5, 1.2, 0.12])),
    pre!("Shake", "Heavy hit", 0.9, ("shake", [2.1, 13.0, 1.3, 0.8, 5.0, 1.6, 0.3])),
    pre!("Shake", "Sharp tap", 0.4, ("shake", [0.6, 22.0, 0.3, 0.18, 10.0, 1.0, 0.0])),
    pre!("Shake", "Earthquake", 1.6, ("shake", [0.9, 11.0, 0.9, 0.15, 0.0, 1.3, 0.1])),
    pre!("Shake", "Rumble", 1.6, ("shake", [0.32, 24.0, 0.2, 0.05, 0.0, 1.2, 0.0])),
    pre!("Shake", "Recoil up", 0.6, ("recoil", [1.1, 6.5, 90.0, 7.5, 1.3, 0.1])),
    pre!("Shake", "Recoil side", 0.6, ("recoil", [1.3, 6.0, 0.0, 7.0, 1.4, 0.15])),
    pre!("Shake", "RGB shake", 0.8, ("shake", [1.2, 14.0, 0.7, 0.3, 4.2, 1.3, 0.9])),
    pre!("Shake", "3D swing", 1.3, ("swing", [36.0, 1.5, 2.6, 1.2, 0.0])),
    pre!("Shake", "Handheld", 4.0, ("handheld", [1.0, 1.5, 1.0, 0.0])),
    pre!("Shake", "Nervous camera", 3.0, ("handheld", [2.6, 3.6, 1.2, 0.0])),
    pre!("Shake", "Drunk", 3.0, ("handheld", [3.6, 0.9, 1.0, 0.5]), ("liquid", [0.16, 1.2, 0.7, 0.0])),
    pre!("Shake", "Jelly hit", 1.0, ("jelly", [0.9, 3.6, 4.4, 1.2, 0.1])),
    pre!("Shake", "Slam down", 0.8, ("pound", [2.2, 1.3, 0.14, 1.5, 0.15])),
    pre!("Shake", "Aftershock", 1.4, ("pound", [1.2, 2.2, 0.10, 1.4, 0.3]), ("handheld", [2.0, 6.0, 1.0, 0.0])),
    pre!("Shake", "Pendulum", 3.0, ("pendulum", [8.0, 0.8, 0.0, 1.2, 0.0])),
    pre!("Shake", "3D camera", 5.0, ("parallax", [13.0, 7.0, 0.45, 1.0, 0.0])),
    pre!(
        "Shake",
        "3D shake",
        0.9,
        ("swing", [22.0, 4.5, 4.5, 1.3, 0.4]),
        ("shake", [1.0, 13.0, 0.5, 0.4, 5.0, 1.0, 0.2])
    ),
    // Impact: several effects working on the same hit
    pre!(
        "Impact",
        "Kill hit",
        0.8,
        ("impact", [2.0, 0.0, 0.3, 2.0]),
        ("shake", [1.5, 14.0, 0.8, 0.7, 5.5, 1.5, 0.35]),
        ("glow", [0.6, 1.4, 0.7, 6.0])
    ),
    pre!(
        "Impact",
        "Impact frame",
        0.7,
        ("impact", [2.0, 3.0, 0.22, 2.6]),
        ("shake", [1.2, 17.0, 0.6, 0.5, 7.0, 1.2, 0.0])
    ),
    pre!(
        "Impact",
        "Manga hit",
        0.8,
        ("impact", [1.0, 6.0, 0.1, 3.0]),
        ("lines", [0.8, 150.0, 0.5, 5.0], [0x000000]),
        ("shake", [1.6, 18.0, 0.7, 0.6, 6.5, 0.8, 0.0])
    ),
    pre!("Impact", "Flash punch", 0.6, ("flash", [0.9, 10.0]), ("punch", [0.45, 0.0, 7.5, 1.6, 0.2])),
    pre!(
        "Impact",
        "Bass drop",
        1.2,
        ("bulge", [0.95, 4.5, 3.0]),
        ("shake", [1.3, 11.0, 0.7, 0.5, 3.8, 1.5, 0.5]),
        ("glow", [0.45, 1.6, 0.8, 3.2])
    ),
    pre!("Impact", "Lens punch", 0.7, ("bulge", [0.9, 7.0, 0.0]), ("chroma", [0.9, 6.0])),
    pre!(
        "Impact",
        "Negative hit",
        0.6,
        ("invert", [1.0, 0.0]),
        ("bw", [1.8, 1.0, 0.0]),
        ("shake", [1.0, 18.0, 0.5, 0.4, 7.0, 1.0, 0.0])
    ),
    pre!("Impact", "Burn hit", 1.1, ("burn", [1.5, 2.0, 3.2]), ("shake", [1.1, 13.0, 0.6, 0.5, 5.0, 1.4, 0.2])),
    pre!(
        "Impact",
        "Smash zoom",
        0.7,
        ("zoomblur", [0.7, 0.0, 0.0, 9.0]),
        ("punch", [0.7, 5.0, 8.5, 1.0, 0.3]),
        ("flash", [0.35, 14.0])
    ),
    pre!("Impact", "Mosh hit", 0.8, ("smear", [1.0, 0.045, 5.0]), ("shake", [1.0, 14.0, 0.5, 0.3, 6.0, 1.0, 0.7])),
    pre!(
        "Impact",
        "Glass break",
        1.1,
        ("crack", [1.1, 15.0, 0.0, 0.0, 1.0]),
        ("shake", [1.3, 15.0, 0.7, 0.4, 6.0, 1.2, 0.2]),
        ("flash", [0.5, 16.0])
    ),
    pre!("Impact", "Slash", 0.9, ("slash", [28.0, 0.26, 3.6]), ("shake", [0.7, 17.0, 0.4, 0.1, 6.0, 1.0, 0.2])),
    pre!(
        "Impact",
        "Dark slash",
        0.9,
        ("slash", [-34.0, 0.34, 3.2], [0xff2a1a]),
        ("bw", [1.9, 1.0, 3.5]),
        ("shake", [0.9, 16.0, 0.5, 0.2, 5.5, 1.2, 0.3])
    ),
    pre!(
        "Impact",
        "Lightning strike",
        1.0,
        ("lightning", [1.6, 3.0, 3.0]),
        ("shake", [1.2, 16.0, 0.6, 0.35, 5.5, 1.1, 0.25]),
        ("glow", [0.6, 1.0, 0.8, 4.0])
    ),
    pre!("Impact", "Spectral punch", 0.7, ("zoomrgb", [0.75, 6.5]), ("punch", [0.4, -3.0, 7.0, 1.0, 0.0])),
    pre!("Impact", "Prism hit", 0.8, ("prism", [0.9, 7.0, 2.0, 5.0]), ("shake", [0.9, 14.0, 0.5, 0.4, 5.5, 1.1, 0.0])),
    pre!(
        "Impact",
        "Star hit",
        0.9,
        ("star", [0.5, 1.0, 2.6, 6.0, 30.0, 3.6]),
        ("flash", [0.6, 12.0]),
        ("punch", [0.3, 0.0, 7.0, 1.4, 0.1])
    ),
    pre!(
        "Impact",
        "Melee",
        0.8,
        ("impact", [1.0, 4.0, 0.2, 2.6]),
        ("slash", [18.0, 0.18, 5.0]),
        ("recoil", [1.1, 7.0, 18.0, 7.0, 1.3, 0.2])
    ),
    pre!("Impact", "Hurt", 0.9, ("hurt", [1.2, 0.0, 2.6]), ("shake", [0.8, 16.0, 0.6, 0.15, 6.0, 1.0, 0.25])),
    // Rhythm
    pre!("Rhythm", "Snap zooms", 3.4, ("snapzoom", [140.0, 0.16, 4.0, 1.4, 0.12])),
    pre!(
        "Rhythm",
        "Beat glass",
        3.4,
        ("pulse", [140.0, 0.10, 1.5, 8.0, 1.2, 0.35]),
        ("fluted", [20.0, 0.35, 0.0, 0.0])
    ),
    pre!("Rhythm", "3D flip", 1.0, ("flip", [1.0, 0.0, 0.85, 1.3, 0.05])),
    pre!("Rhythm", "Barrel flip", 1.0, ("flip", [1.0, 1.0, 0.85, 1.3, 0.05])),
    pre!("Rhythm", "Danger", 4.0, ("hurt", [1.0, 110.0, 0.0]), ("heart", [1.83, 0.07, 1.0, 0.0])),
    pre!("Rhythm", "Beat pulse", 4.0, ("pulse", [140.0, 0.12, 0.0, 9.0, 1.2, 0.0])),
    pre!("Rhythm", "Beat rock", 4.0, ("pulse", [140.0, 0.14, 3.2, 8.0, 1.3, 0.1])),
    pre!("Rhythm", "Heartbeat", 4.0, ("heart", [1.2, 0.15, 1.3, 0.0]), ("vignette", [0.55, 0.6])),
    pre!("Rhythm", "Stutter cut", 1.0, ("stutter", [10.0, 0.45, 0.5, 0.15])),
    pre!("Rhythm", "Strobe", 0.6, ("strobe", [14.0, 0.9])),
    pre!("Rhythm", "Slow push in", 4.0, ("push", [1.0, 1.18, 1.0, 0.0])),
    pre!("Rhythm", "Slow pull out", 4.0, ("push", [1.2, 1.0, 1.0, 0.0])),
    pre!("Rhythm", "Spin landing", 0.9, ("spin", [1.0, 0.7, 1.4, 0.1])),
    pre!("Rhythm", "Whip landing", 0.7, ("whip", [4.0, 0.0, 0.5, 1.6, 0.1])),
    // Blur
    pre!("Blur", "Focus pull", 0.9, ("lensblur", [0.05, 0.8, 4.0])),
    pre!("Blur", "Bokeh", 3.0, ("lensblur", [0.028, 0.9, 0.0])),
    pre!("Blur", "Zoom blur", 0.6, ("zoomblur", [0.5, 0.0, 0.0, 6.0])),
    pre!("Blur", "Spin blur", 0.7, ("spinblur", [0.5, 5.0])),
    pre!("Blur", "Speed blur", 1.0, ("dirblur", [0.0, 0.12, 0.0])),
    pre!("Blur", "Tilt shift", 4.0, ("tilt", [0.0, 0.14, 0.018])),
    pre!("Blur", "Soft blur", 3.0, ("gauss", [0.014, 0.0])),
    pre!("Blur", "Frosted glass", 3.0, ("frost", [1.1, 1.0, 0.0])),
    pre!("Blur", "Frost clear", 1.0, ("frost", [2.6, 1.0, 4.0])),
    // Light
    pre!("Light", "Star glints", 4.0, ("star", [0.78, 0.65, 1.5, 4.0, 45.0, 0.0])),
    pre!("Light", "Light sweep", 1.2, ("sheen", [18.0, 0.14, 1.1])),
    pre!(
        "Light",
        "Storm",
        3.0,
        ("lightning", [1.3, 11.0, 0.35]),
        ("grade", [-0.6, 0.2, -0.25, 0.0, -0.4, 0.0, 0.0, -0.05, 0.0, 0.3], [0x14284a, 0xcfe0ff])
    ),
    pre!("Light", "Snowfall", 6.0, ("snow", [0.5, 1.0, 1.0, 0.45])),
    pre!(
        "Light",
        "Blizzard",
        6.0,
        ("snow", [0.95, 0.9, 2.6, 2.4]),
        ("grade", [0.05, -0.06, -0.3, 0.0, -0.25, 0.0, 0.0, 0.1, 0.18, 0.0])
    ),
    pre!("Light", "Dust in light", 6.0, ("dust", [0.55, 1.0, 1.0]), ("glow", [0.7, 0.5, 0.6, 0.0], [0xffdfb0])),
    pre!("Light", "Colour wash", 5.0, ("wash", [0.7, 1.2])),
    pre!("Light", "Ocean wash", 5.0, ("wash", [0.7, 0.9], [0x0fb5a6, 0x1734c9, 0xbff3ff])),
    pre!("Light", "Deep glow", 4.0, ("glow", [0.55, 0.9, 0.7, 0.0])),
    pre!(
        "Light",
        "Dream",
        4.0,
        ("glow", [0.18, 0.62, 0.9, 0.0]),
        ("grade", [-0.1, -0.12, -0.08, 0.1, 0.05, 0.05, 0.0, 0.1, 0.25, 0.0])
    ),
    pre!("Light", "Halation", 4.0, ("glow", [0.66, 0.9, 0.42, 0.0], [0xff4a1c]), ("grain", [0.16, 1.3])),
    pre!("Light", "Anamorphic", 4.0, ("streaks", [0.7, 0.6, 1.5, 0.0]), ("chroma", [0.12, 0.0])),
    pre!("Light", "Light rays", 4.0, ("rays", [0.5, 0.9, 1.5, 0.0, 0.35, 0.0])),
    pre!("Light", "Light leak", 3.0, ("leak", [0.95, 1.0])),
    pre!("Light", "Film burn", 1.4, ("burn", [1.3, 1.5, 1.4])),
    pre!("Light", "Flash", 0.5, ("flash", [1.0, 9.0])),
    pre!("Light", "Embers", 4.0, ("embers", [0.6, 1.0, 1.0]), ("glow", [0.7, 0.8, 0.5, 0.0], [0xffb27a])),
    // Lens
    pre!("Lens", "Lens fringe", 3.0, ("chroma", [0.38, 0.0])),
    pre!("Lens", "RGB split", 1.0, ("rgb", [0.022, 0.0, 0.0])),
    pre!("Lens", "RGB snap", 0.5, ("rgb", [0.07, 0.0, 8.0])),
    pre!("Lens", "Heat haze", 3.0, ("heat", [0.3, 9.0, 1.6])),
    pre!("Lens", "Liquid", 1.2, ("liquid", [0.8, 1.8, 1.2, 2.6])),
    pre!("Lens", "Swirl", 0.9, ("swirl", [3.4, 1.0, 5.0])),
    pre!("Lens", "Kaleidoscope", 2.0, ("kaleido", [6.0, 0.2, 1.0])),
    pre!("Lens", "Mirror", 2.0, ("mirror", [0.0, 0.0])),
    pre!("Lens", "Fisheye", 3.0, ("bulge", [0.55, 0.0, 0.0]), ("chroma", [0.3, 0.0]), ("vignette", [0.5, 0.5])),
    pre!("Lens", "Ribbed glass", 3.0, ("fluted", [26.0, 0.85, 0.0, 0.0])),
    pre!("Lens", "Prism", 3.0, ("prism", [0.34, 6.0, 0.35, 0.0])),
    pre!("Lens", "Wave", 3.0, ("wavewarp", [0.35, 1.4, 0.8, 90.0, 0.0])),
    pre!("Lens", "Wave hit", 1.0, ("wavewarp", [1.5, 1.1, 2.4, 90.0, 4.0])),
    pre!("Lens", "Clones", 2.0, ("clones", [3.0, 1.0, 0.0])),
    pre!("Lens", "Clone burst", 1.0, ("clones", [3.0, 1.0, 14.0]), ("flash", [0.35, 12.0])),
    pre!("Lens", "Panels", 2.0, ("panels", [3.0, 0.5, 0.005, 0.25])),
    pre!("Lens", "Shard panels", 2.0, ("panels", [6.0, 0.8, 0.003, 0.7]), ("chroma", [0.3, 0.0])),
    // Glitch
    pre!("Glitch", "Hologram", 3.0, ("holo", [1.0]), ("glow", [0.4, 0.8, 0.5, 0.0])),
    pre!("Glitch", "Terminal", 3.0, ("ascii", [0.014, 1.0, 0.0]), ("glow", [0.4, 0.7, 0.5, 0.0], [0x8dffb0])),
    pre!("Glitch", "Glitch burst", 0.6, ("glitch", [0.85, 18.0, 16.0, 0.8, 3.0])),
    pre!("Glitch", "Signal loss", 1.6, ("glitch", [0.42, 12.0, 26.0, 0.5, 0.0]), ("crt", [0.35, 0.0, 0.2])),
    pre!("Glitch", "Datamosh", 1.2, ("smear", [0.8, 0.035, 0.0])),
    pre!("Glitch", "Pixel sort", 1.2, ("sort", [0.42, 0.55, 90.0, 0.0])),
    pre!("Glitch", "Pixel melt", 0.9, ("sort", [0.25, 1.0, -90.0, 3.4])),
    pre!("Glitch", "Pixelate", 0.7, ("pixel", [0.06, 4.0])),
    pre!("Glitch", "VHS", 4.0, ("vhs", [0.75, 0.4, 0.65])),
    pre!("Glitch", "CRT screen", 4.0, ("crt", [0.55, 0.4, 0.5]), ("glow", [0.5, 0.6, 0.4, 0.0])),
    // Film
    pre!(
        "Film",
        "35 mm",
        4.0,
        ("grade", [0.02, 0.12, -0.06, 0.12, 0.08, 0.0, -0.2, 0.06, 0.12, 0.25]),
        ("glow", [0.7, 0.55, 0.4, 0.0], [0xff5a2a]),
        ("grain", [0.3, 1.4])
    ),
    pre!(
        "Film",
        "Super 8",
        4.0,
        ("grade", [0.1, 0.16, -0.12, 0.0, 0.35, 0.05, -0.1, 0.1, 0.3, 0.35], [0x3a3320, 0xffc27a]),
        ("film", [0.6, 0.4, 0.7, 0.5]),
        ("grain", [0.5, 2.2]),
        ("vignette", [0.55, 0.6])
    ),
    pre!(
        "Film",
        "Silent film",
        4.0,
        ("bw", [1.35, 1.0, 0.0]),
        ("film", [0.9, 0.8, 0.8, 0.8]),
        ("grain", [0.5, 1.8]),
        ("vignette", [0.7, 0.5])
    ),
    pre!("Film", "Cinema bars", 4.0, ("bars", [2.39, 0.5])),
    pre!("Film", "Grain", 4.0, ("grain", [0.32, 1.3])),
    pre!("Film", "Vignette", 4.0, ("vignette", [0.5, 0.6])),
    // Stylize
    pre!("Stylize", "Ink", 1.0, ("ink", [0.4, 0.03, 0.7])),
    pre!("Stylize", "Comic", 2.0, ("comic", [4.0, 1.1, 0.5])),
    pre!("Stylize", "Speed lines", 1.0, ("lines", [0.7, 130.0, 0.5, 0.0])),
    pre!("Stylize", "Halftone", 2.0, ("halftone", [0.009, 1.0, 30.0])),
    pre!("Stylize", "Duotone", 2.0, ("duo", [1.0, 1.15])),
    pre!("Stylize", "Neon edges", 2.0, ("edges", [1.8, 0.8, 0.0]), ("glow", [0.3, 1.2, 0.6, 0.0])),
    pre!("Stylize", "1-bit dither", 3.0, ("dither", [4.0, 1.0, 1.0])),
    pre!("Stylize", "Amber screen", 3.0, ("dither", [5.0, 3.0, 1.0], [0x1a0a02, 0xffa31a])),
    pre!("Stylize", "ASCII colour", 3.0, ("ascii", [0.012, 1.0, 1.0])),
    pre!("Stylize", "Heat vision", 3.0, ("thermal", [1.0]), ("glow", [0.6, 0.5, 0.5, 0.0])),
    pre!("Stylize", "Newsprint", 3.0, ("halftone", [0.0065, 1.0, 18.0], [0x17140f, 0xe9e1cd]), ("grain", [0.25, 1.6])),
    pre!("Stylize", "Red alert", 2.0, ("duo", [1.0, 1.3], [0x0a0203, 0xff2413]), ("grain", [0.3, 1.2])),
    pre!("Stylize", "Negative", 0.5, ("invert", [1.0, 0.0])),
];

pub static LOOKS: &[Preset] = &[
    //                                  expo  contr  sat   vib   temp  tint  highl shad  fade split
    pre!(
        "Look",
        "Clean punch",
        4.0,
        ("grade", [0.05, 0.22, 0.04, 0.25, 0.0, 0.0, -0.12, 0.08, 0.0, 0.0]),
        ("sharpen", [0.25])
    ),
    pre!(
        "Look",
        "Teal & amber",
        4.0,
        ("grade", [0.0, 0.2, 0.02, 0.2, 0.04, 0.0, -0.1, 0.0, 0.04, 0.6], [0x0f5668, 0xffa860])
    ),
    pre!(
        "Look",
        "Cold steel",
        4.0,
        ("grade", [-0.05, 0.28, -0.32, 0.0, -0.32, 0.0, 0.0, -0.05, 0.03, 0.35], [0x16354f, 0xcfe4ff])
    ),
    pre!(
        "Look",
        "Bleach bypass",
        4.0,
        ("grade", [0.05, 0.55, -0.58, 0.0, -0.05, 0.0, -0.1, 0.0, 0.0, 0.0]),
        ("grain", [0.2, 1.3])
    ),
    pre!(
        "Look",
        "Golden hour",
        4.0,
        ("grade", [0.08, 0.1, 0.05, 0.25, 0.42, 0.05, -0.12, 0.08, 0.06, 0.35], [0x4a2a3f, 0xffc36b])
    ),
    pre!(
        "Look",
        "Night cyan",
        4.0,
        ("grade", [-0.3, 0.26, -0.05, 0.2, -0.45, -0.1, 0.1, -0.1, 0.04, 0.5], [0x06304a, 0x9ff0ff])
    ),
    pre!(
        "Look",
        "Crimson",
        4.0,
        ("grade", [-0.1, 0.36, -0.3, 0.0, 0.2, 0.12, 0.0, -0.1, 0.0, 0.75], [0x2b0710, 0xff9a86])
    ),
    pre!(
        "Look",
        "Washed film",
        4.0,
        ("grade", [0.1, -0.12, -0.18, 0.1, 0.1, 0.02, -0.25, 0.15, 0.5, 0.3], [0x31424a, 0xffe2b8])
    ),
    pre!(
        "Look",
        "Forest",
        4.0,
        ("grade", [-0.05, 0.16, -0.1, 0.1, 0.02, -0.28, -0.1, 0.0, 0.12, 0.45], [0x1d3b2a, 0xf1dfa8])
    ),
    pre!(
        "Look",
        "Candy",
        4.0,
        ("grade", [0.1, 0.06, 0.18, 0.4, 0.05, 0.16, -0.05, 0.14, 0.08, 0.35], [0x5a3a92, 0xffc0cf])
    ),
    pre!(
        "Look",
        "Winter",
        4.0,
        ("grade", [0.12, 0.14, -0.28, 0.05, -0.28, 0.02, -0.08, 0.10, 0.10, 0.4], [0x35567a, 0xeaf6ff])
    ),
    pre!(
        "Look",
        "Blockbuster",
        4.0,
        ("grade", [-0.05, 0.32, 0.0, 0.25, 0.08, 0.0, -0.15, -0.05, 0.0, 0.85], [0x064a63, 0xff9c4a])
    ),
    pre!(
        "Look",
        "Velvet night",
        4.0,
        ("grade", [-0.35, 0.24, 0.05, 0.2, -0.1, 0.18, 0.05, -0.05, 0.05, 0.6], [0x24104a, 0xffb3d0]),
        ("glow", [0.55, 0.6, 0.7, 0.0], [0xd6a8ff])
    ),
    pre!(
        "Look",
        "Desert",
        4.0,
        ("grade", [0.05, 0.18, -0.15, 0.1, 0.35, -0.03, -0.1, 0.05, 0.08, 0.5], [0x5a3216, 0xffdc9c])
    ),
    pre!(
        "Look",
        "Matrix",
        4.0,
        ("grade", [-0.12, 0.3, -0.25, 0.0, -0.05, -0.5, 0.0, -0.05, 0.03, 0.6], [0x062b16, 0xc6ffd0])
    ),
    pre!(
        "Look",
        "Expired film",
        4.0,
        ("grade", [0.08, -0.05, -0.1, 0.15, 0.18, 0.2, -0.2, 0.18, 0.42, 0.55], [0x3f5a3a, 0xffc2a0]),
        ("grain", [0.32, 1.6])
    ),
    pre!(
        "Look",
        "HDR pop",
        4.0,
        ("grade", [0.08, 0.12, 0.05, 0.5, 0.0, 0.0, -0.4, 0.35, 0.0, 0.0]),
        ("sharpen", [0.6])
    ),
    pre!(
        "Look",
        "Moonlight",
        4.0,
        ("grade", [-0.55, 0.18, -0.4, 0.0, -0.5, 0.0, 0.1, 0.05, 0.06, 0.4], [0x122a52, 0xd5e6ff]),
        ("vignette", [0.45, 0.6])
    ),
    pre!(
        "Look",
        "Rose",
        4.0,
        ("grade", [0.1, 0.06, -0.08, 0.15, 0.12, 0.22, -0.1, 0.1, 0.15, 0.4], [0x4a2340, 0xffd3c8])
    ),
    pre!(
        "Look",
        "Punchy black",
        4.0,
        ("grade", [-0.02, 0.5, 0.05, 0.2, 0.0, 0.0, 0.0, -0.3, 0.0, 0.0]),
        ("sharpen", [0.35])
    ),
    pre!(
        "Look",
        "Soft pastel",
        4.0,
        ("grade", [0.22, -0.2, -0.12, 0.25, 0.05, 0.06, -0.15, 0.25, 0.3, 0.2], [0x7a86b8, 0xffe5d6])
    ),
    pre!(
        "Look",
        "Red & black",
        4.0,
        ("bw", [1.6, 0.75, 0.0]),
        ("grade", [0.0, 0.2, 0.3, 0.0, 0.3, 0.2, 0.0, -0.1, 0.0, 0.9], [0x3a0206, 0xff6a55])
    ),
    pre!("Look", "Noir", 4.0, ("bw", [1.75, 1.0, 0.0]), ("vignette", [0.55, 0.6])),
    pre!("Look", "Silver", 4.0, ("bw", [1.05, 1.0, 0.0]), ("glow", [0.6, 0.5, 0.6, 0.0])),
];
/// Which settings of an effect rise from nothing on the way to the kill. The rest follow the time by themselves.
fn rising(id: &str) -> &'static [usize] {
    match id {
        "drain" | "push" | "parallax" | "heart" | "pulse" | "strobe" | "halftone" | "ascii" => &[],
        "grade" => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        "bw" | "glow" | "dirblur" => &[1],
        "star" => &[2],
        "snapzoom" => &[1],
        "rainbow" => &[0, 1],
        _ => &[0],
    }
}
pub fn build(p: &Preset) -> Vec<Fx> {
    p.fx.iter()
        .enumerate()
        .map(|(i, (id, v, c))| {
            let mut f = make_fx(id, v, c);
            if p.kill > 0.0 {
                f.when = if i < p.lead { When::Before } else { When::After };
                if i < p.lead {
                    for &k in rising(id) {
                        let v = f.p[k].v;
                        if v != 0.0 {
                            f.p[k].keys =
                                vec![Key { t: 0.0, v: 0.0, ease: Ease::Rise }, Key { t: p.kill, v, ease: Ease::Rise }];
                        }
                    }
                }
            }
            f
        })
        .collect()
}
/// A preset as a clip of its own.
pub fn clip_of(p: &Preset, id: Id, start: f64, dur: f64) -> Clip {
    let mut c = Clip::new(id, p.name, start, dur, ClipKind::Effect);
    c.fx = build(p);
    c.kill = (p.kill > 0.0).then_some(p.kill);
    c
}

/* ---- Transitions ---- */
pub struct TransDef {
    pub id: &'static str,
    pub name: &'static str,
    pub cat: &'static str,
    pub dur: f64,
    pub kind: u32,
    pub p: [f32; 4],
}
const fn tr(id: &'static str, name: &'static str, cat: &'static str, dur: f64, kind: u32, p: [f32; 4]) -> TransDef {
    TransDef { id, name, cat, dur, kind, p }
}
pub static TRANS_CATS: &[&str] = &["Camera", "3D", "Light", "Warp", "Cut-up", "Impact", "Basic"];
pub static TRANSITIONS: &[TransDef] = &[
    tr("whip_l", "Whip left", "Camera", 0.45, 0, [0.0, 3.0, 0.0, 0.0]),
    tr("whip_r", "Whip right", "Camera", 0.45, 0, [180.0, 3.0, 0.0, 0.0]),
    tr("whip_u", "Whip up", "Camera", 0.45, 0, [90.0, 3.0, 0.0, 0.0]),
    tr("whip_d", "Whip down", "Camera", 0.45, 0, [-90.0, 3.0, 0.0, 0.0]),
    tr("whip_x", "Diagonal whip", "Camera", 0.5, 0, [32.0, 3.6, 0.06, 0.0]),
    tr("zoom_in", "Zoom through", "Camera", 0.5, 1, [1.0, 4.5, 0.0, 0.0]),
    tr("zoom_out", "Zoom back", "Camera", 0.5, 1, [-1.0, 4.5, 0.0, 0.0]),
    tr("zoom_spin", "Zoom twist", "Camera", 0.55, 1, [1.0, 4.0, 0.9, 0.0]),
    tr("spin_l", "Spin left", "Camera", 0.55, 2, [1.0, 1.35, 0.0, 0.0]),
    tr("spin_r", "Spin right", "Camera", 0.55, 2, [-1.0, 1.35, 0.0, 0.0]),
    tr("cube", "Cube turn", "3D", 0.6, 3, [1.0, 0.0, 0.0, 0.0]),
    tr("shake", "Shake cut", "Camera", 0.5, 4, [1.0, 0.0, 0.0, 0.0]),
    tr("whip_ul", "Whip corner", "Camera", 0.5, 0, [135.0, 3.6, 0.10, 0.0]),
    tr("whip_long", "Long whip", "Camera", 0.7, 0, [0.0, 7.0, 0.04, 0.0]),
    tr("zoom_far", "Deep zoom", "Camera", 0.65, 1, [1.0, 14.0, 0.0, 0.0]),
    tr("zoom_roll", "Corkscrew", "Camera", 0.7, 1, [1.0, 6.0, 2.4, 0.0]),
    tr("zoom_roll_out", "Corkscrew out", "Camera", 0.7, 1, [-1.0, 6.0, -2.4, 0.0]),
    tr("spin_zoom", "Spin through", "Camera", 0.65, 2, [2.0, 1.9, 0.0, 0.0]),
    tr("bounce_l", "Bounce push", "Camera", 0.8, 28, [0.0, 0.0, 0.0, 0.0]),
    tr("bounce_u", "Bounce up", "Camera", 0.8, 28, [90.0, 0.0, 0.0, 0.0]),
    tr("roll", "Film roll", "Camera", 0.6, 29, [3.0, 0.0, 0.0, 0.0]),
    tr("roll_fast", "Slot machine", "Camera", 0.8, 29, [7.0, 0.0, 0.0, 0.0]),
    tr("hyper", "Hyperspace", "Camera", 0.7, 35, [1.0, 0.0, 0.0, 0.0]),
    tr("chroma_zoom", "Chroma zoom", "Camera", 0.5, 41, [1.0, 5.0, 0.0, 0.0]),
    tr("chroma_back", "Chroma back", "Camera", 0.5, 41, [-1.0, 5.0, 0.0, 0.0]),
    tr("flip", "Card flip", "3D", 0.65, 23, [0.0; 4]),
    tr("flip_up", "Card flip up", "3D", 0.65, 23, [1.0, 0.0, 0.0, 0.0]),
    tr("door", "Door open", "3D", 0.7, 44, [0.0; 4]),
    tr("drop", "Drop away", "3D", 0.75, 43, [1.0, 0.0, 0.0, 0.0]),
    tr("drop_l", "Drop away left", "3D", 0.75, 43, [-1.0, 0.0, 0.0, 0.0]),
    tr("flare", "Lens flare", "Light", 0.8, 42, [0.0; 4]),
    tr("clock", "Clock light", "Light", 0.7, 25, [0.0; 4]),
    tr("flash", "Flash cut", "Light", 0.4, 5, [1.6, 0.0, 0.0, 0.0]),
    tr("burn", "Film burn", "Light", 0.8, 6, [1.0, 0.0, 0.0, 0.0]),
    tr("leak", "Light sweep", "Light", 0.7, 7, [1.0, 0.0, 0.0, 0.0]),
    tr("exposure", "Overexpose", "Light", 0.6, 8, [1.0, 0.0, 0.0, 0.0]),
    tr("lens", "Lens pull", "Warp", 0.55, 9, [1.0, 0.0, 0.0, 0.0]),
    tr("liquid", "Liquid", "Warp", 0.65, 10, [1.0, 0.0, 0.0, 0.0]),
    tr("stretch", "Stretch", "Warp", 0.45, 11, [1.0, 0.0, 0.0, 0.0]),
    tr("swirl", "Swirl", "Warp", 0.65, 12, [1.0, 0.0, 0.0, 0.0]),
    tr("melt", "Luma melt", "Warp", 0.7, 13, [1.0, 0.0, 0.0, 0.0]),
    tr("ribbed", "Ribbed glass", "Warp", 0.8, 27, [0.0; 4]),
    tr("kaleido", "Kaleidoscope", "Warp", 0.8, 40, [0.0; 4]),
    tr("smoke", "Smoke", "Warp", 1.0, 33, [0.0; 4]),
    tr("mosh", "Datamosh", "Warp", 0.8, 36, [0.0; 4]),
    tr("iris", "Lens iris", "Warp", 0.65, 26, [1.0, 0.0, 0.0, 0.0]),
    tr("iris_close", "Iris close", "Warp", 0.65, 26, [-1.0, 0.0, 0.0, 0.0]),
    tr("tear", "Paper tear", "Cut-up", 0.8, 31, [0.0; 4]),
    tr("split", "Split doors", "Cut-up", 0.55, 24, [0.0; 4]),
    tr("split_v", "Split up & down", "Cut-up", 0.55, 24, [1.0, 0.0, 0.0, 0.0]),
    tr("hex", "Hexagons", "Cut-up", 0.8, 34, [7.0, 0.0, 0.0, 0.0]),
    tr("blinds", "Blinds", "Cut-up", 0.7, 45, [9.0, 25.0, 0.0, 0.0]),
    tr("pixels", "Pixel swap", "Cut-up", 0.6, 39, [0.14, 0.0, 0.0, 0.0]),
    tr("vhs", "Tape skip", "Cut-up", 0.55, 30, [0.0; 4]),
    tr("inkcut", "Ink cut", "Impact", 0.4, 38, [0.0; 4]),
    tr("negative", "Negative cut", "Impact", 0.3, 37, [0.0; 4]),
    tr("strobe", "Strobe cut", "Impact", 0.45, 32, [0.0; 4]),
    tr("quake", "Quake cut", "Impact", 0.7, 4, [1.0, 0.0, 0.0, 0.0]),
    tr("glitch", "Glitch cut", "Cut-up", 0.4, 14, [1.0, 0.0, 0.0, 0.0]),
    tr("slices", "Slices", "Cut-up", 0.6, 15, [7.0, 0.0, 0.0, 0.0]),
    tr("slices_v", "Tall slices", "Cut-up", 0.6, 15, [9.0, 1.0, 0.0, 0.0]),
    tr("blocks", "Mosaic flip", "Cut-up", 0.6, 16, [9.0, 0.0, 0.0, 0.0]),
    tr("shards", "Shatter", "Cut-up", 0.7, 17, [7.0, 0.0, 0.0, 0.0]),
    tr("ink", "Ink spread", "Cut-up", 0.8, 18, [1.0, 0.0, 0.0, 0.0]),
    tr("rgb", "RGB smear", "Cut-up", 0.45, 19, [1.0, 0.0, 0.0, 0.0]),
    tr("flash_zoom", "Flash zoom", "Light", 0.5, 47, [1.0, 0.0, 0.0, 0.0]),
    tr("flash_back", "Flash zoom back", "Light", 0.5, 47, [-1.0, 0.0, 0.0, 0.0]),
    tr("grey_hit", "Grey to hit", "Impact", 1.0, 48, [0.45, 1.0, 0.0, 0.0]),
    tr("black_hit", "Black to hit", "Impact", 1.0, 48, [0.0, 1.0, 0.0, 0.0]),
    tr("clean_hit", "Clean hit cut", "Impact", 1.0, 48, [0.7, 0.0, 0.0, 0.0]),
    tr("slash", "Slash cut", "Impact", 0.65, 46, [24.0, 0.0, 0.0, 0.0]),
    tr("slash_down", "Slash down", "Impact", 0.65, 46, [-62.0, 0.0, 0.0, 0.0]),
    tr("elastic", "Elastic zoom", "Camera", 0.8, 57, [0.0; 4]),
    tr("drill", "Drill", "Camera", 0.75, 1, [1.0, 9.0, 4.4, 0.0]),
    tr("prism_whip", "Prism whip", "Camera", 0.55, 61, [0.0; 4]),
    tr("prism_whip_u", "Prism whip up", "Camera", 0.55, 61, [90.0, 0.0, 0.0, 0.0]),
    tr("vinyl", "Vinyl", "Camera", 0.75, 65, [6.0, 0.0, 0.0, 0.0]),
    tr("page", "Page turn", "3D", 0.9, 52, [0.0; 4]),
    tr("cards", "Card swap", "3D", 0.8, 53, [0.0; 4]),
    tr("frame_in", "Into the picture", "3D", 0.8, 54, [1.0, 0.0, 0.0, 0.0]),
    tr("frame_out", "Out of the picture", "3D", 0.8, 54, [-1.0, 0.0, 0.0, 0.0]),
    tr("fold", "Paper fold", "3D", 0.8, 59, [7.0, 0.0, 0.0, 0.0]),
    tr("neon_cut", "Neon cut", "Light", 0.8, 49, [0.0; 4]),
    tr("rainbow_cut", "Rainbow cut", "Light", 0.8, 49, [1.0, 0.0, 0.0, 0.0]),
    tr("scan", "Neon scan", "Light", 0.9, 62, [0.0; 4]),
    tr("tv", "TV off", "Light", 0.7, 63, [0.0; 4]),
    tr("defocus", "Blur through", "Warp", 0.6, 58, [0.0; 4]),
    tr("pane", "Glass pane", "Warp", 0.8, 55, [0.0; 4]),
    tr("aperture", "Camera shutter", "Cut-up", 0.6, 64, [0.0; 4]),
    tr("cols", "Falling columns", "Cut-up", 0.8, 50, [11.0, -1.0, 0.0, 0.0]),
    tr("cols_up", "Rising columns", "Cut-up", 0.8, 50, [7.0, 1.0, 0.0, 0.0]),
    tr("dots", "Dots", "Cut-up", 0.75, 51, [13.0, 0.0, 0.0, 0.0]),
    tr("diamonds", "Diamonds", "Cut-up", 0.75, 51, [8.0, 1.0, 0.0, 0.0]),
    tr("spiral", "Spiral tiles", "Cut-up", 0.9, 60, [0.0; 4]),
    tr("bars", "Colour bars", "Cut-up", 0.7, 56, [0.0; 4]),
    tr("bars_bw", "Black & white bars", "Cut-up", 0.7, 56, [1.0, 0.0, 0.0, 0.0]),
    tr("fade", "Crossfade", "Basic", 0.6, 20, [0.0; 4]),
    tr("black", "Dip to black", "Basic", 0.8, 21, [0.0; 4]),
    tr("white", "Dip to white", "Basic", 0.8, 21, [1.0, 0.0, 0.0, 0.0]),
    tr("wipe", "Soft wipe", "Basic", 0.6, 22, [0.0; 4]),
];
pub fn trans_def(id: &str) -> Option<&'static TransDef> {
    TRANSITIONS.iter().find(|t| t.id == id)
}

pub static CLIP_ANIMS: &[(&str, &str)] = &[
    ("fade", "Fade"),
    ("zoom", "Zoom"),
    ("grow", "Pop"),
    ("slam", "Slam"),
    ("left", "From left"),
    ("right", "From right"),
    ("up", "From below"),
    ("down", "From above"),
    ("spin", "Spin"),
    ("tilt", "Tilt"),
    ("flip", "3D flip"),
    ("elastic", "Elastic"),
    ("whip", "Whip"),
    ("fall", "Fall in"),
    ("far", "From far away"),
];

/// Presets people save themselves.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Own {
    pub fx: Vec<OwnFx>,
    pub text: Vec<OwnText>,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct OwnFx {
    pub name: String,
    pub dur: f64,
    pub fx: Vec<Fx>,
    #[serde(default)]
    pub kill: Option<f64>,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct OwnText {
    pub name: String,
    pub dur: f64,
    pub doc: TextDoc,
    pub fx: Vec<Fx>,
    pub y: f32,
}
pub static TEXT_ENTER: &[(&str, &str)] = &[
    ("none", "None"),
    ("slam", "Slam"),
    ("rise", "Rise"),
    ("fall", "Fall"),
    ("blur", "Blur in"),
    ("type", "Typewriter"),
    ("pop", "Pop"),
    ("drop", "Drop"),
    ("flip", "Flip up"),
    ("turn", "Turn"),
    ("scatter", "Assemble"),
    ("stretch", "Stretch"),
    ("track", "Tracking"),
    ("slide", "Slide"),
    ("flicker", "Flicker"),
    ("glitch", "Glitch"),
    ("fade", "Fade"),
    ("fly", "Fly past camera"),
    ("away", "From the distance"),
    ("spin3d", "3D spin"),
    ("tumble", "3D tumble"),
    ("door", "3D door"),
    ("elastic", "Elastic"),
    ("squash", "Squash landing"),
    ("bounce", "Bounce"),
    ("hinge", "Hinge"),
    ("roll", "Roll in"),
    ("whip", "Whip"),
    ("decode", "Decode"),
    ("unfold", "Unfold"),
    ("grow", "Grow"),
    ("spiral", "Spiral"),
    ("gather", "Fly together"),
    ("wavein", "Wave in"),
    ("shutter", "Shutter"),
    ("strobe", "Strobe"),
    ("rise_soft", "Soft rise"),
    ("smash", "Smash down"),
    ("split", "Split"),
    ("carousel", "Carousel"),
    ("domino", "Domino"),
    ("fan", "Card fan"),
    ("swoop", "Swoop"),
    ("magnet", "Magnet"),
    ("rain", "Rain"),
    ("hang", "Swing down"),
    ("punch", "Punch"),
    ("lit", "Flash on"),
    ("tube", "TV on"),
    ("skid", "Skid"),
    ("all_swing", "Whole: 3D swing"),
    ("all_tilt", "Whole: tilt up"),
    ("all_zoom", "Whole: zoom through"),
    ("all_spin", "Whole: spin"),
];
pub static TEXT_IDLE: &[(&str, &str)] = &[
    ("none", "None"),
    ("jitter", "Hand-drawn jitter"),
    ("rumble", "Rumble"),
    ("wave", "Wave"),
    ("float", "Float"),
    ("neon", "Neon flicker"),
    ("swell", "Slow swell"),
    ("words", "Highlight words"),
    ("reveal", "Word by word"),
    ("solo", "One word at a time"),
    ("push", "Slow push"),
    ("sway", "3D sway"),
    ("orbit", "3D orbit"),
    ("nod", "3D nod"),
    ("breathe", "Breathe"),
    ("shimmer", "Shimmer"),
    ("hop", "Hop"),
    ("swing", "Swing"),
    ("glitchy", "Glitch bursts"),
    ("spinner", "Letter spins"),
    ("drift", "Drift apart"),
    ("heartbeat", "Heartbeat"),
    ("typo", "Scramble bursts"),
    ("ribbon", "3D ribbon"),
    ("pulsewave", "Size wave"),
    ("rattle", "Rattle bursts"),
];
pub static ORDERS: &[(First, &str)] = &[
    (First::Forward, "First"),
    (First::Backward, "Last"),
    (First::Centre, "Middle"),
    (First::Edges, "Ends"),
    (First::Random, "Mixed"),
];

/* ---- Speed ramps, as (position, speed) ---- */
pub static SPEEDS: &[(&str, &[(f32, f32)])] = &[
    ("Hit on the beat", &[(0.0, 2.6), (0.38, 3.0), (0.5, 0.25), (0.68, 0.25), (0.8, 1.6), (1.0, 1.6)]),
    ("Bullet time", &[(0.0, 4.0), (0.3, 4.0), (0.4, 0.2), (0.62, 0.2), (0.72, 4.0), (1.0, 4.0)]),
    ("Velocity", &[(0.0, 3.0), (0.16, 0.4), (0.33, 3.0), (0.5, 0.4), (0.66, 3.0), (0.83, 0.4), (1.0, 3.0)]),
    ("Slam in", &[(0.0, 5.0), (0.3, 3.0), (0.45, 0.5), (1.0, 0.5)]),
    ("Launch out", &[(0.0, 0.4), (0.55, 0.5), (0.7, 3.0), (1.0, 6.0)]),
    ("Hero moment", &[(0.0, 1.0), (0.28, 1.4), (0.4, 0.3), (0.7, 0.3), (0.82, 1.0), (1.0, 1.0)]),
    ("Jump cut", &[(0.0, 1.0), (0.42, 1.0), (0.48, 7.0), (0.54, 7.0), (0.6, 1.0), (1.0, 1.0)]),
];

/* ---- Text templates ---- */
pub struct TextPreset {
    pub name: &'static str,
    pub cat: &'static str,
    pub dur: f64,
    pub make: fn() -> (TextDoc, &'static [(&'static str, &'static [f32], &'static [u32])]),
}
pub static TEXT_CATS: &[&str] = &["3D", "Montage", "Hype", "Title", "Caption", "Style"];
fn st(font: &str, size: f32, f: impl FnOnce(&mut TextStyle)) -> TextStyle {
    let mut s = TextStyle { font: font.into(), size, ..Default::default() };
    f(&mut s);
    s
}
fn bl(t: &str, style: TextStyle, delay: f32) -> TextBlock {
    TextBlock { text: t.into(), style, delay }
}
fn doc(blocks: Vec<TextBlock>, per: Per, enter: (&str, f32, f32), idle: &str, exit: (&str, f32)) -> TextDoc {
    TextDoc {
        blocks,
        per,
        enter: enter.0.into(),
        enter_dur: enter.1,
        stagger: enter.2,
        idle: idle.into(),
        exit: exit.0.into(),
        exit_dur: exit.1,
        order: First::Forward,
        times: vec![],
    }
}
fn both(s: &mut TextStyle, c: u32) {
    s.fill = hex(c);
    s.fill2 = hex(c);
}

/// Materials for solid letters: name, face top, face bottom, sides, and how it takes the light.
pub static MATERIALS: &[(&str, u32, u32, u32, Solid)] = &[
    (
        "Blue steel",
        0x4db4ff,
        0x0c3a86,
        0x2a6fb8,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Gold crest",
        0xffd267,
        0x8a4a08,
        0xb9771c,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Silver",
        0xdfe8f2,
        0x3b4654,
        0x6d7b8b,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Ruby",
        0xff5a5a,
        0x7a0614,
        0xa81c2c,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Emerald",
        0x5cf0a6,
        0x04573a,
        0x14895c,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Amethyst",
        0xc48bff,
        0x3a1080,
        0x6a3bb8,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Rose steel",
        0xffb0cd,
        0x8c2a5c,
        0xb85a88,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Onyx",
        0x7d8794,
        0x0c0e13,
        0x1c2027,
        Solid {
            depth: 0.24,
            bevel: 0.021,
            metal: 1.0,
            gloss: 0.95,
            emit: 0.0,
            sweep: 0.0,
            rim: 1.0,
            sky: 1.0,
            glint: 1.0,
        },
    ),
    (
        "Clay",
        0xf2efe9,
        0xe4dfd6,
        0xb9b0a4,
        Solid {
            depth: 0.30,
            bevel: 0.035,
            metal: 0.0,
            gloss: 0.12,
            emit: 0.0,
            sweep: 0.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Gloss",
        0xff4a26,
        0xe0250c,
        0x7a1206,
        Solid {
            depth: 0.30,
            bevel: 0.03,
            metal: 0.0,
            gloss: 0.9,
            emit: 0.0,
            sweep: 0.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Gold",
        0xffd36b,
        0xf0a82a,
        0xc9811a,
        Solid {
            depth: 0.26,
            bevel: 0.03,
            metal: 1.0,
            gloss: 0.82,
            emit: 0.0,
            sweep: 1.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Chrome",
        0xf4f7fb,
        0xdfe6ee,
        0xb4bfca,
        Solid {
            depth: 0.26,
            bevel: 0.035,
            metal: 1.0,
            gloss: 1.0,
            emit: 0.0,
            sweep: 1.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Copper",
        0xf2a07a,
        0xd9734a,
        0x9c4526,
        Solid {
            depth: 0.26,
            bevel: 0.03,
            metal: 1.0,
            gloss: 0.7,
            emit: 0.0,
            sweep: 0.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Black",
        0x23252b,
        0x15161a,
        0x0c0d10,
        Solid {
            depth: 0.30,
            bevel: 0.03,
            metal: 0.55,
            gloss: 0.95,
            emit: 0.0,
            sweep: 1.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Lit face",
        0xffffff,
        0xffe9d2,
        0x2a1c18,
        Solid {
            depth: 0.34,
            bevel: 0.012,
            metal: 0.0,
            gloss: 0.4,
            emit: 0.8,
            sweep: 0.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
    (
        "Ice",
        0xd8f4ff,
        0x8fd0f2,
        0x4f93bf,
        Solid {
            depth: 0.34,
            bevel: 0.05,
            metal: 0.35,
            gloss: 1.0,
            emit: 0.06,
            sweep: 0.0,
            rim: 0.0,
            sky: 0.0,
            glint: 0.0,
        },
    ),
];
pub fn solid(s: &mut TextStyle, name: &str) {
    if let Some(m) = MATERIALS.iter().find(|m| m.0 == name) {
        s.fill = hex(m.1);
        s.fill2 = hex(m.2);
        s.extrude_c = hex(m.3);
        s.solid = Some(m.4);
    }
}

/// A cut-metal word mark: bigger first and last letter, letters that fly together, a light that runs along them.
fn crest(
    word: &str,
    mat: &str,
    font: &str,
    size: f32,
    enter: (&str, f32, f32),
    idle: &str,
    exit: (&str, f32),
) -> TextDoc {
    doc(
        vec![bl(
            word,
            st(font, size, |s| {
                s.tracking = 0.035;
                s.ends = 0.16;
                solid(s, mat);
            }),
            0.0,
        )],
        Per::Char,
        enter,
        idle,
        exit,
    )
}
/// One word at a time over the footage, the letters showing something else inside.
fn cut_words(words: &str, font: &str, inlay: &str, per: Per, enter: (&str, f32, f32)) -> TextDoc {
    let k = INLAYS.iter().find(|k| k.0 == inlay);
    doc(
        vec![bl(
            words,
            st(font, 0.27, |s| {
                s.upper = true;
                s.tracking = 0.0;
                s.inlay = inlay.into();
                s.emboss = 0.035;
                s.shadow = 0.012;
                s.shadow_blur = 0.16;
                if let Some(k) = k {
                    s.fill = hex(k.2);
                    s.fill2 = hex(k.3);
                }
            }),
            0.0,
        )],
        per,
        enter,
        "solo",
        ("none", 0.1),
    )
}
/// One word at a time in any style.
fn one_by_one(words: &str, style: TextStyle, per: Per, enter: (&str, f32, f32)) -> TextDoc {
    doc(vec![bl(words, style, 0.0)], per, enter, "solo", ("none", 0.1))
}

pub static TEXTS: &[TextPreset] = &[
    TextPreset {
        name: "Blue steel",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                crest("HARDCUT", "Blue steel", "Cinzel", 0.25, ("gather", 0.95, 0.0), "push", ("gather", 0.5)),
                &[("glow", &[0.55, 0.55, 0.75, 0.0], &[0x9fd2ff])],
            )
        },
    },
    TextPreset {
        name: "Gold crest",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                crest("LEGEND", "Gold crest", "Cinzel", 0.27, ("carousel", 1.1, 0.05), "push", ("fade", 0.3)),
                &[("glow", &[0.55, 0.5, 0.75, 0.0], &[0xffd596])],
            )
        },
    },
    TextPreset {
        name: "Silver crest",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                crest("WINTER", "Silver", "Cinzel", 0.27, ("hang", 1.3, 0.06), "none", ("away", 0.45)),
                &[("glow", &[0.6, 0.45, 0.7, 0.0], &[0xdfeaff])],
            )
        },
    },
    TextPreset {
        name: "Ruby cut",
        cat: "3D",
        dur: 3.0,
        make: || {
            (
                crest("RUTHLESS", "Ruby", "Paytone", 0.2, ("smash", 0.5, 0.06), "rattle", ("fade", 0.15)),
                &[("glow", &[0.5, 0.55, 0.75, 0.0], &[0xff9a9a])],
            )
        },
    },
    TextPreset {
        name: "Emerald cut",
        cat: "3D",
        dur: 3.0,
        make: || {
            (
                crest("SEASON", "Emerald", "Abril", 0.27, ("split", 0.8, 0.05), "float", ("split", 0.4)),
                &[("glow", &[0.5, 0.5, 0.75, 0.0], &[0xa6ffd4])],
            )
        },
    },
    TextPreset {
        name: "Amethyst",
        cat: "3D",
        dur: 3.0,
        make: || {
            (
                crest("VIOLET", "Amethyst", "Archivo Black", 0.22, ("fan", 0.9, 0.0), "sway", ("fan", 0.4)),
                &[("glow", &[0.5, 0.55, 0.8, 0.0], &[0xd9b8ff])],
            )
        },
    },
    TextPreset {
        name: "Rose steel",
        cat: "3D",
        dur: 3.2,
        make: || {
            (
                crest("ROSE", "Rose steel", "Cinzel", 0.32, ("swoop", 1.0, 0.09), "ribbon", ("blur", 0.4)),
                &[("glow", &[0.55, 0.5, 0.75, 0.0], &[0xffc6dc])],
            )
        },
    },
    TextPreset {
        name: "Onyx",
        cat: "3D",
        dur: 3.2,
        make: || {
            (
                crest("VOID", "Onyx", "Dela Gothic", 0.3, ("away", 0.9, 0.10), "nod", ("fly", 0.4)),
                &[("glow", &[0.7, 0.4, 0.7, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Lit outlines",
        cat: "Montage",
        dur: 3.6,
        make: || (cut_words("one word at a time", "Paytone", "edges", Per::Word, ("none", 0.1, 0.0)), &[]),
    },
    TextPreset {
        name: "Water words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("take me under", "Paytone", "water", Per::Char, ("wavein", 0.42, 0.03)), &[]),
    },
    TextPreset {
        name: "Electric words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("feel the rush", "Archivo Black", "volts", Per::Word, ("lit", 0.32, 0.0)), &[]),
    },
    TextPreset {
        name: "Night words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("all night long", "Lilita", "stars", Per::Char, ("fly", 0.30, 0.02)), &[]),
    },
    TextPreset {
        name: "Fire words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("burn it down", "Anton", "fire", Per::Char, ("tube", 0.26, 0.02)), &[]),
    },
    TextPreset {
        name: "Frosted words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("breathe in slow", "Poppins Black", "glass", Per::Char, ("rise_soft", 0.40, 0.02)), &[]),
    },
    TextPreset {
        name: "Negative words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("do not blink", "Archivo Black", "invert", Per::Word, ("slam", 0.22, 0.0)), &[]),
    },
    TextPreset {
        name: "Liquid words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("smooth like that", "Dela Gothic", "liquid", Per::Word, ("elastic", 0.45, 0.0)), &[]),
    },
    TextPreset {
        name: "Smoke words",
        cat: "Montage",
        dur: 3.0,
        make: || (cut_words("gone too fast", "Abril", "smoke", Per::Char, ("blur", 0.36, 0.03)), &[]),
    },
    TextPreset {
        name: "White words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                {
                    let mut d = cut_words("clean and simple", "Paytone", "", Per::Char, ("rise", 0.32, 0.02));
                    d.blocks[0].style.inlay.clear();
                    d.blocks[0].style.fill2 = hex(0xdfe6ee);
                    d
                },
                &[("glow", &[0.7, 0.35, 0.6, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Slam words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "never look back",
                    st("Anton", 0.32, |s| {
                        s.upper = true;
                    }),
                    Per::Word,
                    ("slam", 0.24, 0.0),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Split words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "two of a kind",
                    st("Archivo Black", 0.25, |s| {
                        s.upper = true;
                        s.tracking = -0.03;
                    }),
                    Per::Char,
                    ("split", 0.30, 0.012),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Drop words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "here we go again",
                    st("Paytone", 0.25, |s| {
                        both(s, 0xffe14a);
                        s.shadow = 0.02;
                        s.shadow_blur = 0.12;
                    }),
                    Per::Char,
                    ("rain", 0.34, 0.02),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Punch words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "hit them hard",
                    st("Black Han Sans", 0.3, |s| {
                        s.upper = true;
                        s.stroke = 0.02;
                    }),
                    Per::Word,
                    ("punch", 0.30, 0.0),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Flip words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "turn it around",
                    st("Bebas Neue", 0.34, |s| {
                        s.tracking = 0.02;
                    }),
                    Per::Char,
                    ("flip", 0.36, 0.02),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Glitch words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "lost the signal",
                    st("Space Mono", 0.18, |s| {
                        s.upper = true;
                        both(s, 0xeafcff);
                    }),
                    Per::Char,
                    ("glitch", 0.28, 0.0),
                ),
                &[("rgb", &[0.006, 0.0, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Decode words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "find the way in",
                    st("Space Mono", 0.17, |s| {
                        s.upper = true;
                        both(s, 0xe8fff0);
                        s.glow_c = hex(0x35ff8a);
                    }),
                    Per::Char,
                    ("decode", 0.30, 0.012),
                ),
                &[("glow", &[0.45, 0.6, 0.7, 0.0], &[0x5dffa5])],
            )
        },
    },
    TextPreset {
        name: "Skid words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "cant slow down",
                    st("Poppins Black", 0.23, |s| {
                        s.upper = true;
                        s.skew = 0.16;
                        s.tracking = -0.03;
                    }),
                    Per::Word,
                    ("skid", 0.40, 0.0),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Serif words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "the calm before it",
                    st("Instrument Serif Italic", 0.27, |s| {
                        s.tracking = -0.02;
                    }),
                    Per::Char,
                    ("rise_soft", 0.42, 0.02),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Outline words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "out of my way",
                    st("Archivo Black", 0.25, |s| {
                        s.upper = true;
                        s.outline_only = true;
                        s.stroke = 0.016;
                        s.stroke_c = [1.0; 3];
                    }),
                    Per::Char,
                    ("track", 0.36, 0.0),
                ),
                &[("glow", &[0.6, 0.5, 0.7, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Chrome words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "made of steel",
                    st("Archivo Black", 0.22, |s| {
                        solid(s, "Chrome");
                        s.upper = true;
                    }),
                    Per::Char,
                    ("spin3d", 0.42, 0.02),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Gloss words",
        cat: "Montage",
        dur: 3.0,
        make: || {
            (
                one_by_one(
                    "knock knock",
                    st("Paytone", 0.27, |s| {
                        solid(s, "Gloss");
                    }),
                    Per::Char,
                    ("door", 0.40, 0.03),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Copper domino",
        cat: "3D",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "DOMINO",
                        st("Archivo Black", 0.2, |s| {
                            solid(s, "Copper");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("domino", 0.7, 0.08),
                    "none",
                    ("fade", 0.25),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Ice carousel",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "GLACIER",
                        st("Dela Gothic", 0.18, |s| {
                            solid(s, "Ice");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("carousel", 1.2, 0.06),
                    "nod",
                    ("carousel", 0.6),
                ),
                &[("glow", &[0.6, 0.6, 0.7, 0.0], &[0xa8e4ff])],
            )
        },
    },
    TextPreset {
        name: "Chrome ribbon",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "RIBBON",
                        st("Black Han Sans", 0.24, |s| {
                            solid(s, "Chrome");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("swoop", 0.9, 0.06),
                    "ribbon",
                    ("blur", 0.3),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Ruby drop",
        cat: "3D",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "KO",
                        st("Dela Gothic", 0.42, |s| {
                            solid(s, "Ruby");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("hang", 1.1, 0.14),
                    "none",
                    ("fade", 0.2),
                ),
                &[("glow", &[0.55, 0.5, 0.7, 0.0], &[0xff9a9a])],
            )
        },
    },
    TextPreset {
        name: "Solid gold",
        cat: "3D",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "LEGEND",
                        st("Anton", 0.27, |s| {
                            s.tracking = 0.02;
                            solid(s, "Gold");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("spin3d", 1.0, 0.06),
                    "sway",
                    ("fade", 0.25),
                ),
                &[("glow", &[0.72, 0.5, 0.6, 0.0], &[0xffd9a0])],
            )
        },
    },
    TextPreset {
        name: "Chrome turn",
        cat: "3D",
        dur: 3.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "CHROME",
                        st("Archivo Black", 0.2, |s| {
                            s.tracking = -0.01;
                            solid(s, "Chrome");
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("all_swing", 1.1, 0.0),
                    "sway",
                    ("all_spin", 0.6),
                ),
                &[("glow", &[0.8, 0.45, 0.5, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "3D smash",
        cat: "3D",
        dur: 2.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "ACE",
                        st("Dela Gothic", 0.36, |s| {
                            solid(s, "Gloss");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("smash", 0.55, 0.07),
                    "none",
                    ("fade", 0.15),
                ),
                &[("shake", &[0.7, 15.0, 0.5, 0.0, 4.0, 1.2, 0.2], &[])],
            )
        },
    },
    TextPreset {
        name: "Heavy block",
        cat: "3D",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "WIPED",
                        st("Black Han Sans", 0.26, |s| {
                            solid(s, "Clay");
                            if let Some(k) = &mut s.solid {
                                k.depth = 0.7;
                            }
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("all_tilt", 0.9, 0.0),
                    "nod",
                    ("all_tilt", 0.4),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Lit sign",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "OPEN",
                        st("Bebas Neue", 0.3, |s| {
                            s.tracking = 0.05;
                            solid(s, "Lit face");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("flicker", 0.9, 0.05),
                    "sway",
                    ("flicker", 0.35),
                ),
                &[("glow", &[0.6, 1.0, 0.75, 0.0], &[0xffb98a])],
            )
        },
    },
    TextPreset {
        name: "Tumble",
        cat: "3D",
        dur: 2.8,
        make: || {
            (
                doc(
                    vec![bl(
                        "CLUTCH",
                        st("Rubik Mono", 0.17, |s| {
                            s.tracking = -0.03;
                            solid(s, "Copper");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("tumble", 1.1, 0.05),
                    "none",
                    ("tumble", 0.5),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Black gloss",
        cat: "3D",
        dur: 3.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "after dark",
                        st("Poppins Black", 0.17, |s| {
                            s.tracking = -0.03;
                            solid(s, "Black");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("door", 0.8, 0.04),
                    "sway",
                    ("fade", 0.3),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Ice",
        cat: "3D",
        dur: 3.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "FROZEN",
                        st("Archivo Black", 0.19, |s| {
                            solid(s, "Ice");
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("fly", 0.8, 0.06),
                    "nod",
                    ("away", 0.5),
                ),
                &[("glow", &[0.6, 0.7, 0.7, 0.0], &[0xa8e4ff])],
            )
        },
    },
    TextPreset {
        name: "Full orbit",
        cat: "3D",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "360",
                        st("Anton", 0.4, |s| {
                            s.tracking = 0.03;
                            solid(s, "Gloss");
                            s.fill = hex(0xf4f1ea);
                            s.fill2 = s.fill;
                            if let Some(k) = &mut s.solid {
                                k.depth = 0.5;
                            }
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("all_zoom", 0.6, 0.0),
                    "orbit",
                    ("fade", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Plain",
        cat: "Title",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl("Your text", st("Poppins SemiBold", 0.09, |_| {}), 0.0)],
                    Per::Char,
                    ("none", 0.4, 0.0),
                    "none",
                    ("none", 0.3),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Slam",
        cat: "Hype",
        dur: 1.8,
        make: || {
            (
                doc(
                    vec![bl("DESTROYED", st("Anton", 0.26, |s| s.tracking = 0.01), 0.0)],
                    Per::Line,
                    ("slam", 0.42, 0.0),
                    "none",
                    ("fade", 0.12),
                ),
                &[("shake", &[0.9, 16.0, 0.5, 0.0, 6.5, 1.2, 0.35], &[])],
            )
        },
    },
    TextPreset {
        name: "Letter slam",
        cat: "Hype",
        dur: 2.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "NO MERCY",
                        st("Archivo Black", 0.19, |s| {
                            s.tracking = -0.03;
                            s.upper = true
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("slam", 0.34, 0.045),
                    "rumble",
                    ("blur", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Blackletter",
        cat: "Hype",
        dur: 2.6,
        make: || {
            (
                doc(
                    vec![bl(
                        "Untouchable",
                        st("Unifraktur", 0.23, |s| {
                            s.fill = hex(0xffffff);
                            s.fill2 = hex(0xb9c2cc);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("blur", 0.55, 0.05),
                    "float",
                    ("blur", 0.3),
                ),
                &[("glow", &[0.4, 1.1, 0.75, 0.0], &[0xdfe9ff]), ("chroma", &[0.18, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Extruded",
        cat: "Hype",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "TOO EASY",
                        st("Dela Gothic", 0.2, |s| {
                            s.fill = hex(0xffd84a);
                            s.fill2 = hex(0xff8a1f);
                            s.extrude = 0.16;
                            s.extrude_c = hex(0x5a1406);
                            s.stroke = 0.012;
                            s.stroke_c = hex(0xfff4cf);
                            s.skew = 0.12;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("stretch", 0.6, 0.05),
                    "none",
                    ("fall", 0.25),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Triple kill",
        cat: "Hype",
        dur: 2.0,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "TRIPLE",
                            st("Bebas Neue", 0.15, |s| {
                                s.tracking = 0.34;
                                s.fill = hex(0xff4327);
                                s.fill2 = s.fill;
                            }),
                            0.0,
                        ),
                        bl("KILL", st("Anton", 0.36, |s| s.leading = 0.92), 0.08),
                    ],
                    Per::Line,
                    ("slam", 0.36, 0.0),
                    "none",
                    ("fade", 0.1),
                ),
                &[("shake", &[1.0, 15.0, 0.5, 0.0, 6.0, 1.3, 0.25], &[])],
            )
        },
    },
    TextPreset {
        name: "Graffiti",
        cat: "Hype",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "run it back",
                        st("Sedgwick", 0.24, |s| {
                            both(s, 0xf6ff52);
                            s.shadow = 0.035;
                            s.shadow_c = hex(0x141414);
                            s.skew = 0.08;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("pop", 0.4, 0.035),
                    "jitter",
                    ("fade", 0.15),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Comic hit",
        cat: "Hype",
        dur: 1.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "BOOM!",
                        st("Bangers", 0.34, |s| {
                            s.fill = hex(0xffe14a);
                            s.fill2 = hex(0xff6a2b);
                            s.stroke = 0.045;
                            s.stroke_c = hex(0x17111a);
                            s.extrude = 0.09;
                            s.extrude_c = hex(0x17111a);
                            s.skew = 0.1;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("pop", 0.38, 0.03),
                    "jitter",
                    ("pop", 0.18),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Assemble",
        cat: "Hype",
        dur: 2.8,
        make: || {
            (
                doc(
                    vec![bl("ONE SHOT", st("Rubik Mono", 0.15, |s| s.tracking = -0.04), 0.0)],
                    Per::Char,
                    ("scatter", 0.85, 0.03),
                    "none",
                    ("scatter", 0.4),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Decode",
        cat: "Hype",
        dur: 2.6,
        make: || {
            (
                doc(
                    vec![bl(
                        "ACCESS GRANTED",
                        st("Space Mono", 0.105, |s| {
                            both(s, 0xe8fff0);
                            s.glow_c = hex(0x35ff8a);
                            s.tracking = 0.04;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("decode", 0.7, 0.03),
                    "typo",
                    ("decode", 0.4),
                ),
                &[("glow", &[0.4, 0.7, 0.6, 0.0], &[0x5dffa5])],
            )
        },
    },
    TextPreset {
        name: "Fly through",
        cat: "Hype",
        dur: 2.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "LOCKED IN",
                        st("Archivo Black", 0.19, |s| {
                            s.tracking = -0.03;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("fly", 0.55, 0.04),
                    "none",
                    ("fly", 0.3),
                ),
                &[("chroma", &[0.4, 1.5], &[])],
            )
        },
    },
    TextPreset {
        name: "Glitch bursts",
        cat: "Hype",
        dur: 2.6,
        make: || {
            (
                doc(
                    vec![bl(
                        "NO SIGNAL",
                        st("Black Han Sans", 0.2, |s| {
                            s.glow_c = hex(0xff2e4c);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("glitch", 0.4, 0.01),
                    "glitchy",
                    ("glitch", 0.25),
                ),
                &[("rgb", &[0.006, 0.0, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Rubber",
        cat: "Hype",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "boing",
                        st("Poppins Black", 0.26, |s| {
                            s.tracking = -0.04;
                            both(s, 0xffe14a);
                            s.shadow = 0.04;
                            s.shadow_c = hex(0x1a1408);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("squash", 0.85, 0.07),
                    "hop",
                    ("squash", 0.35),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Counter strike",
        cat: "Hype",
        dur: 1.8,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "HEADSHOT",
                            st("Bebas Neue", 0.25, |s| {
                                s.tracking = 0.02;
                                s.skew = 0.16;
                            }),
                            0.0,
                        ),
                        bl(
                            "+100",
                            st("Space Mono", 0.075, |s| {
                                both(s, 0xffc21a);
                                s.leading = 1.15;
                            }),
                            0.14,
                        ),
                    ],
                    Per::Line,
                    ("whip", 0.4, 0.0),
                    "none",
                    ("whip", 0.2),
                ),
                &[("shake", &[0.4, 18.0, 0.3, 0.0, 8.0, 1.2, 0.2], &[])],
            )
        },
    },
    TextPreset {
        name: "From the middle",
        cat: "Hype",
        dur: 2.2,
        make: || {
            (
                {
                    let mut d = doc(
                        vec![bl("OVERTIME", st("Anton", 0.24, |s| s.tracking = 0.02), 0.0)],
                        Per::Char,
                        ("elastic", 0.8, 0.06),
                        "none",
                        ("fade", 0.15),
                    );
                    d.order = First::Centre;
                    d
                },
                &[],
            )
        },
    },
    TextPreset {
        name: "Domino",
        cat: "Hype",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "TIMBER",
                        st("Anton", 0.28, |s| {
                            s.tracking = 0.02;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("domino", 0.55, 0.06),
                    "none",
                    ("fade", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Magnet",
        cat: "Hype",
        dur: 2.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "SNAPPED",
                        st("Archivo Black", 0.2, |s| {
                            s.tracking = -0.03;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("magnet", 0.7, 0.0),
                    "none",
                    ("magnet", 0.3),
                ),
                &[("shake", &[0.4, 16.0, 0.4, 0.0, 6.5, 1.2, 0.2], &[])],
            )
        },
    },
    TextPreset {
        name: "Card fan",
        cat: "Hype",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "ACES",
                        st("Bebas Neue", 0.34, |s| {
                            s.fill = hex(0xffffff);
                            s.fill2 = hex(0xff5a3a);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("fan", 0.8, 0.0),
                    "none",
                    ("fan", 0.3),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Rain",
        cat: "Hype",
        dur: 2.6,
        make: || {
            (
                {
                    let mut d = doc(
                        vec![bl(
                            "POURING",
                            st("Black Han Sans", 0.24, |s| {
                                s.fill = hex(0xeaf6ff);
                                s.fill2 = hex(0x6fb4ff);
                            }),
                            0.0,
                        )],
                        Per::Char,
                        ("rain", 0.5, 0.05),
                        "none",
                        ("blur", 0.3),
                    );
                    d.order = First::Random;
                    d
                },
                &[],
            )
        },
    },
    TextPreset {
        name: "Flash on",
        cat: "Hype",
        dur: 2.0,
        make: || {
            (
                {
                    let mut d = doc(
                        vec![bl(
                            "LIGHTS OUT",
                            st("Anton", 0.24, |s| {
                                both(s, 0xffd9b8);
                                s.tracking = 0.02;
                            }),
                            0.0,
                        )],
                        Per::Char,
                        ("lit", 0.5, 0.05),
                        "none",
                        ("lit", 0.2),
                    );
                    d.order = First::Random;
                    d
                },
                &[("glow", &[0.5, 0.9, 0.7, 0.0], &[0xffb98a])],
            )
        },
    },
    TextPreset {
        name: "TV on",
        cat: "Hype",
        dur: 2.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "ON AIR",
                        st("Rubik Mono", 0.19, |s| {
                            s.tracking = -0.04;
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("tube", 0.45, 0.0),
                    "none",
                    ("tube", 0.3),
                ),
                &[("glow", &[0.5, 0.7, 0.7, 0.0], &[0xbfe6ff])],
            )
        },
    },
    TextPreset {
        name: "Skid",
        cat: "Hype",
        dur: 2.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "TOO FAST",
                        st("Poppins Black", 0.2, |s| {
                            s.skew = 0.2;
                            s.tracking = -0.03;
                            s.fill2 = hex(0xffc21a);
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("skid", 0.7, 0.0),
                    "none",
                    ("whip", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Double kill",
        cat: "Hype",
        dur: 2.0,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "DOUBLE",
                            st("Anton", 0.26, |s| {
                                s.leading = 0.95;
                            }),
                            0.0,
                        ),
                        bl(
                            "KILL",
                            st("Anton", 0.26, |s| {
                                s.leading = 0.98;
                                both(s, 0xff4327);
                            }),
                            0.12,
                        ),
                    ],
                    Per::Char,
                    ("split", 0.45, 0.02),
                    "none",
                    ("split", 0.2),
                ),
                &[("shake", &[0.6, 16.0, 0.4, 0.0, 6.5, 1.2, 0.2], &[])],
            )
        },
    },
    TextPreset {
        name: "Punch line",
        cat: "Hype",
        dur: 2.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "GET UP",
                        st("Bangers", 0.3, |s| {
                            s.fill = hex(0xffffff);
                            s.fill2 = hex(0x7fe0ff);
                            s.stroke = 0.03;
                            s.stroke_c = hex(0x10131c);
                            s.skew = 0.1;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("punch", 0.4, 0.06),
                    "rattle",
                    ("pop", 0.18),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Countdown",
        cat: "Hype",
        dur: 2.4,
        make: || {
            (
                one_by_one(
                    "3 2 1 GO",
                    st("Anton", 0.42, |s| {
                        s.fill2 = hex(0xffb23e);
                    }),
                    Per::Word,
                    ("away", 0.35, 0.0),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Carousel",
        cat: "Title",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "around again",
                        st("DM Serif Italic", 0.17, |s| {
                            s.tracking = -0.01;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("carousel", 1.2, 0.03),
                    "none",
                    ("blur", 0.5),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Swoop",
        cat: "Title",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "fly away",
                        st("Instrument Serif Italic", 0.24, |s| {
                            s.tracking = -0.02;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("swoop", 0.9, 0.05),
                    "float",
                    ("swoop", 0.5),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Name and role",
        cat: "Title",
        dur: 3.6,
        make: || {
            (
                {
                    let mut d = doc(
                        vec![
                            bl(
                                "NOBODY",
                                st("Bebas Neue", 0.26, |s| {
                                    s.tracking = 0.06;
                                }),
                                0.0,
                            ),
                            bl(
                                "the one who never misses",
                                st("Instrument Serif Italic", 0.07, |s| {
                                    s.leading = 1.35;
                                }),
                                0.35,
                            ),
                        ],
                        Per::Char,
                        ("split", 0.7, 0.03),
                        "none",
                        ("fade", 0.4),
                    );
                    d.order = First::Centre;
                    d
                },
                &[],
            )
        },
    },
    TextPreset {
        name: "Hanging sign",
        cat: "Title",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "CLOSED",
                        st("Abril", 0.2, |s| {
                            s.fill = hex(0xffe9c8);
                            s.fill2 = hex(0xffb86b);
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("hang", 1.5, 0.0),
                    "none",
                    ("fall", 0.35),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Size wave",
        cat: "Title",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "in motion",
                        st("Poppins Black", 0.17, |s| {
                            s.tracking = -0.02;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("grow", 0.6, 0.04),
                    "pulsewave",
                    ("grow", 0.3),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Quiet split",
        cat: "Title",
        dur: 3.2,
        make: || {
            (
                {
                    let mut d = doc(
                        vec![bl(
                            "SILENCE",
                            st("Michroma", 0.09, |s| {
                                s.tracking = 0.3;
                            }),
                            0.0,
                        )],
                        Per::Char,
                        ("split", 1.0, 0.04),
                        "none",
                        ("blur", 0.6),
                    );
                    d.order = First::Edges;
                    d
                },
                &[],
            )
        },
    },
    TextPreset {
        name: "Soft rise",
        cat: "Title",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl("a quiet place", st("Instrument Serif", 0.17, |s| s.tracking = -0.02), 0.0)],
                    Per::Char,
                    ("rise_soft", 1.0, 0.045),
                    "none",
                    ("rise_soft", 0.6),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Chapter",
        cat: "Title",
        dur: 3.6,
        make: || {
            (
                {
                    let mut d = doc(
                        vec![
                            bl(
                                "CHAPTER TWO",
                                st("Michroma", 0.032, |s| {
                                    s.tracking = 0.5;
                                }),
                                0.0,
                            ),
                            bl(
                                "The Descent",
                                st("DM Serif Italic", 0.19, |s| {
                                    s.leading = 1.25;
                                    s.tracking = -0.01;
                                }),
                                0.25,
                            ),
                        ],
                        Per::Char,
                        ("rise_soft", 0.9, 0.03),
                        "none",
                        ("blur", 0.5),
                    );
                    d.order = First::Centre;
                    d
                },
                &[],
            )
        },
    },
    TextPreset {
        name: "Shutter",
        cat: "Title",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl("PART ONE", st("Bebas Neue", 0.24, |s| s.tracking = 0.08), 0.0)],
                    Per::Char,
                    ("shutter", 0.6, 0.05),
                    "none",
                    ("shutter", 0.35),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Big and small",
        cat: "Title",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "not your",
                            st("Poppins SemiBold", 0.075, |s| {
                                s.align = -1;
                            }),
                            0.0,
                        ),
                        bl(
                            "AVERAGE",
                            st("Anton", 0.3, |s| {
                                s.align = -1;
                                s.leading = 0.98;
                            }),
                            0.1,
                        ),
                        bl(
                            "player",
                            st("Instrument Serif Italic", 0.16, |s| {
                                s.align = -1;
                                s.leading = 0.9;
                                both(s, 0xff5a3a);
                            }),
                            0.22,
                        ),
                    ],
                    Per::Char,
                    ("rise", 0.6, 0.02),
                    "none",
                    ("fall", 0.35),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Drift apart",
        cat: "Title",
        dur: 4.0,
        make: || {
            (
                doc(
                    vec![bl("GONE", st("Michroma", 0.13, |s| s.tracking = 0.2), 0.0)],
                    Per::Char,
                    ("fade", 1.0, 0.0),
                    "drift",
                    ("blur", 0.9),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Rise",
        cat: "Title",
        dur: 3.2,
        make: || {
            (
                doc(
                    vec![
                        bl("The last", st("Instrument Serif Italic", 0.14, |_| {}), 0.0),
                        bl(
                            "Crystal",
                            st("Instrument Serif", 0.27, |s| {
                                s.leading = 0.8;
                                s.tracking = -0.02
                            }),
                            0.12,
                        ),
                    ],
                    Per::Char,
                    ("rise", 0.75, 0.028),
                    "none",
                    ("fall", 0.45),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Wide tracking",
        cat: "Title",
        dur: 3.6,
        make: || {
            (
                doc(
                    vec![bl("AFTERMATH", st("Michroma", 0.075, |s| s.tracking = 0.42), 0.0)],
                    Per::Char,
                    ("track", 1.3, 0.0),
                    "swell",
                    ("blur", 0.6),
                ),
                &[("glow", &[0.5, 0.6, 0.7, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Poster",
        cat: "Title",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "season",
                            st("DM Serif Italic", 0.15, |s| {
                                both(s, 0xffd9a0);
                            }),
                            0.0,
                        ),
                        bl(
                            "FINALE",
                            st("Anton", 0.30, |s| {
                                s.leading = 0.86;
                                s.tracking = 0.01
                            }),
                            0.1,
                        ),
                    ],
                    Per::Char,
                    ("flip", 0.65, 0.035),
                    "none",
                    ("fade", 0.25),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Outline",
        cat: "Title",
        dur: 2.8,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "NEXT UP",
                            st("Black Han Sans", 0.17, |s| {
                                s.outline_only = true;
                                s.stroke = 0.014;
                                s.stroke_c = [1.0; 3];
                            }),
                            0.0,
                        ),
                        bl("NEXT UP", st("Black Han Sans", 0.17, |s| s.leading = 0.92), 0.1),
                        bl(
                            "NEXT UP",
                            st("Black Han Sans", 0.17, |s| {
                                s.outline_only = true;
                                s.stroke = 0.014;
                                s.stroke_c = [1.0; 3];
                                s.leading = 0.92;
                            }),
                            0.2,
                        ),
                    ],
                    Per::Line,
                    ("slide", 0.6, 0.0),
                    "none",
                    ("fade", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Blur reveal",
        cat: "Title",
        dur: 3.2,
        make: || {
            (
                doc(
                    vec![bl("wait for it", st("Poppins SemiBold", 0.12, |s| s.tracking = -0.03), 0.0)],
                    Per::Char,
                    ("blur", 0.8, 0.05),
                    "none",
                    ("blur", 0.45),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Lower third",
        cat: "Title",
        dur: 4.0,
        make: || {
            (
                doc(
                    vec![
                        bl(
                            "Player one",
                            st("Poppins Black", 0.07, |s| {
                                s.align = -1;
                                s.boxed = true;
                                s.box_c = hex(0xf0401f);
                                s.fill = hex(0x100c0c);
                                s.fill2 = s.fill;
                            }),
                            0.0,
                        ),
                        bl(
                            "400 CPS and no regrets",
                            st("Poppins SemiBold", 0.036, |s| {
                                s.align = -1;
                                s.leading = 1.55;
                                s.boxed = true;
                                s.box_c = hex(0x100c0c);
                            }),
                            0.14,
                        ),
                    ],
                    Per::Line,
                    ("rise", 0.55, 0.0),
                    "none",
                    ("fall", 0.35),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Word pop",
        cat: "Caption",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "he really thought he was safe",
                        st("Poppins Black", 0.082, |s| {
                            s.upper = true;
                            s.tracking = -0.01;
                            s.stroke = 0.035;
                            s.shadow = 0.02;
                            s.glow_c = hex(0xffd21f);
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("none", 0.1, 0.0),
                    "words",
                    ("none", 0.1),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "One by one",
        cat: "Caption",
        dur: 2.6,
        make: || {
            (
                doc(
                    vec![bl(
                        "and then it happened",
                        st("Poppins ExtraBold Italic", 0.085, |s| {
                            s.stroke = 0.02;
                            s.shadow = 0.03;
                            s.shadow_blur = 0.12;
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("none", 0.1, 0.0),
                    "reveal",
                    ("fade", 0.15),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Subtitle",
        cat: "Caption",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "I have never seen that before.",
                        st("Poppins SemiBold", 0.056, |s| {
                            s.stroke = 0.05;
                            s.shadow = 0.02;
                            s.shadow_blur = 0.25;
                        }),
                        0.0,
                    )],
                    Per::Line,
                    ("fade", 0.12, 0.0),
                    "none",
                    ("fade", 0.12),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Boxed words",
        cat: "Caption",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "wait what just happened",
                        st("Poppins Black", 0.066, |s| {
                            s.boxed = true;
                            s.box_c = hex(0xffffff);
                            both(s, 0x111114);
                            s.glow_c = hex(0xf0401f);
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("none", 0.1, 0.0),
                    "words",
                    ("fade", 0.12),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Bold drop",
        cat: "Caption",
        dur: 2.6,
        make: || {
            (
                doc(
                    vec![bl(
                        "nobody saw it coming",
                        st("Archivo Black", 0.075, |s| {
                            s.upper = true;
                            s.stroke = 0.03;
                            s.shadow = 0.03;
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("bounce", 0.55, 0.12),
                    "none",
                    ("fade", 0.12),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Shimmer",
        cat: "Caption",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "one more thing",
                        st("Poppins SemiBold", 0.095, |s| {
                            both(s, 0x7e848f);
                            s.glow_c = hex(0xffffff);
                            s.tracking = -0.02;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("fade", 0.5, 0.0),
                    "shimmer",
                    ("fade", 0.4),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Rise caption",
        cat: "Caption",
        dur: 2.8,
        make: || {
            (
                doc(
                    vec![bl(
                        "this is where it gets good",
                        st("Poppins Black", 0.075, |s| {
                            s.tracking = -0.02;
                            s.shadow = 0.02;
                            s.shadow_blur = 0.2;
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("rise", 0.35, 0.09),
                    "none",
                    ("fall", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Punch caption",
        cat: "Caption",
        dur: 2.8,
        make: || {
            (
                doc(
                    vec![bl(
                        "dont even think about it",
                        st("Archivo Black", 0.075, |s| {
                            s.upper = true;
                            s.stroke = 0.035;
                            s.tracking = -0.01;
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("punch", 0.32, 0.11),
                    "none",
                    ("fade", 0.1),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Flash caption",
        cat: "Caption",
        dur: 2.8,
        make: || {
            (
                doc(
                    vec![bl(
                        "look at the timer",
                        st("Poppins ExtraBold Italic", 0.085, |s| {
                            both(s, 0xffe14a);
                            s.stroke = 0.03;
                        }),
                        0.0,
                    )],
                    Per::Word,
                    ("lit", 0.35, 0.12),
                    "none",
                    ("fade", 0.1),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Swoop caption",
        cat: "Caption",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "and just like that",
                        st("Instrument Serif Italic", 0.12, |s| {
                            s.shadow = 0.02;
                            s.shadow_blur = 0.25;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("swoop", 0.5, 0.018),
                    "none",
                    ("fade", 0.2),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Typewriter",
        cat: "Caption",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "> connection lost_",
                        st("Space Mono", 0.062, |s| {
                            both(s, 0xb7ffcf);
                            s.glow = 0.10;
                            s.glow_c = hex(0x2bff88);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("type", 0.05, 0.055),
                    "none",
                    ("fade", 0.1),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Neon sign",
        cat: "Style",
        dur: 3.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "Open late",
                        st("Monoton", 0.17, |s| {
                            s.fill = hex(0xffd9e6);
                            s.fill2 = hex(0xffd9e6);
                            s.glow = 0.12;
                            s.glow_c = hex(0xff2d6b);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("flicker", 0.9, 0.03),
                    "neon",
                    ("flicker", 0.4),
                ),
                &[("glow", &[0.35, 1.5, 0.8, 0.0], &[0xff5c8d])],
            )
        },
    },
    TextPreset {
        name: "Chrome",
        cat: "Style",
        dur: 3.0,
        make: || {
            (
                doc(
                    vec![bl(
                        "PLATINUM",
                        st("Archivo Black", 0.17, |s| {
                            s.fill = hex(0xffffff);
                            s.fill2 = hex(0x5d6b7c);
                            s.stroke = 0.01;
                            s.stroke_c = hex(0xe9f1fa);
                            s.extrude = 0.05;
                            s.extrude_c = hex(0x1b222c);
                            s.skew = 0.18;
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("turn", 0.75, 0.05),
                    "none",
                    ("blur", 0.3),
                ),
                &[("streaks", &[0.8, 0.45, 0.9, 0.0], &[0xbcd6ff])],
            )
        },
    },
    TextPreset {
        name: "Glitch",
        cat: "Style",
        dur: 2.4,
        make: || {
            (
                doc(
                    vec![bl(
                        "SYSTEM ERROR",
                        st("VT323", 0.21, |s| {
                            both(s, 0xeafcff);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("glitch", 0.55, 0.012),
                    "none",
                    ("glitch", 0.35),
                ),
                &[("glitch", &[0.30, 12.0, 14.0, 0.7, 0.0], &[]), ("rgb", &[0.005, 0.0, 0.0], &[])],
            )
        },
    },
    TextPreset {
        name: "Arcade",
        cat: "Style",
        dur: 2.6,
        make: || {
            (
                doc(
                    vec![bl(
                        "GG WP",
                        st("Rubik Mono", 0.18, |s| {
                            s.fill = hex(0x8df6ff);
                            s.fill2 = hex(0x4a6bff);
                            s.extrude = 0.12;
                            s.extrude_c = hex(0x24104f);
                            s.stroke = 0.02;
                            s.stroke_c = hex(0xf5fbff);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("drop", 0.75, 0.06),
                    "wave",
                    ("fade", 0.15),
                ),
                &[],
            )
        },
    },
    TextPreset {
        name: "Gothic smoke",
        cat: "Style",
        dur: 3.2,
        make: || {
            (
                doc(
                    vec![bl(
                        "nightfall",
                        st("Pirata", 0.26, |s| {
                            both(s, 0xf3ece2);
                        }),
                        0.0,
                    )],
                    Per::Char,
                    ("blur", 1.0, 0.06),
                    "none",
                    ("blur", 0.7),
                ),
                &[("heat", &[0.10, 7.0, 1.0], &[]), ("glow", &[0.4, 0.8, 0.9, 0.0], &[0xffb98a])],
            )
        },
    },
];

/// Where a template sits on the picture before anyone moves it.
pub fn home_y(name: &str) -> f32 {
    match name {
        "Subtitle" => 0.38,
        "Word pop" | "One by one" | "Boxed words" | "Bold drop" | "Rise caption" | "Punch caption"
        | "Flash caption" | "Swoop caption" => 0.27,
        "Lower third" => 0.33,
        _ => 0.0,
    }
}
