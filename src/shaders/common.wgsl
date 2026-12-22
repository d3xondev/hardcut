struct U { res: vec2f, t: f32, dur: f32, frame: f32, seed: f32, aspect: f32, n: f32, p: array<vec4f, 4>, c: array<vec4f, 3> }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var cl: sampler;
@group(0) @binding(2) var mi: sampler;
@group(0) @binding(3) var A: texture_2d<f32>;
@group(0) @binding(4) var B: texture_2d<f32>;
const PI = 3.14159265; const TAU = 6.2831853;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4. - 1., 0., 1.); }

fn h1(x: f32) -> f32 { return fract(sin(x * 127.1 + 11.7) * 43758.5453); }
fn h2(p: vec2f) -> f32 { var q = fract(vec3f(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
fn h22(p: vec2f) -> vec2f { var q = fract(vec3f(p.xyx) * vec3f(.1031, .1030, .0973)); q += dot(q, q.yzx + 33.33); return fract((q.xx + q.yz) * q.zy); }
fn vn(p: vec2f) -> f32 { let i = floor(p); let f = p - i; let w = f * f * f * (f * (f * 6. - 15.) + 10.);
  return mix(mix(h2(i), h2(i + vec2f(1., 0.)), w.x), mix(h2(i + vec2f(0., 1.)), h2(i + vec2f(1., 1.)), w.x), w.y); }
fn fbm(p: vec2f) -> f32 { var s = 0.; var a = .5; var q = p; for (var i = 0; i < 5; i++) { s += a * vn(q); q = mat2x2f(1.6, 1.2, -1.2, 1.6) * q + 7.3; a *= .5; } return s / .97; }
fn ign(p: vec2f) -> f32 { return fract(52.9829189 * fract(dot(p, vec2f(.06711056, .00583715)))); }
fn luma(c: vec3f) -> f32 { return dot(c, vec3f(.2126, .7152, .0722)); }
fn enc(c: vec3f) -> vec3f { let x = max(c, vec3f(0.)); return select(1.055 * pow(x, vec3f(1. / 2.4)) - .055, x * 12.92, x < vec3f(.0031308)); }
fn dec(c: vec3f) -> vec3f { let x = max(c, vec3f(0.)); return select(pow((x + .055) / 1.055, vec3f(2.4)), x / 12.92, x < vec3f(.04045)); }
fn rot(a: f32) -> mat2x2f { let c = cos(a); let s = sin(a); return mat2x2f(c, s, -s, c); }
fn sa(p: vec2f) -> vec4f { return textureSampleLevel(A, mi, p, 0.); }
fn sl(p: vec2f, l: f32) -> vec4f { return textureSampleLevel(A, mi, p, l); }
fn plain(c: vec4f) -> vec3f { return c.rgb / max(c.a, 1e-4); }
// Bright things must stay bright when they are blurred, the way they do on film. The pair is exactly reversible.
fn hot(c: vec4f) -> vec4f { let m = max(c.r, max(c.g, c.b)); return vec4f(c.rgb / (1. - .8 * min(m, 1.)), c.a); }
fn cool(c: vec4f) -> vec4f { let m = max(c.r, max(c.g, c.b)); return vec4f(select(c.rgb / (1. + .8 * m), c.rgb * .2, m > 5.), c.a); }
