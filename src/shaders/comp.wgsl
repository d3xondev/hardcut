// Place a layer on the picture. Every sample is a different instant inside the shutter.
struct C { canvas: vec2f, n: f32, edge: f32, src: vec2f, blend: f32, split: f32, lod: f32, opacity: f32, pad: vec2f, m: array<vec4f, 576> }
@group(0) @binding(0) var<uniform> c: C;
@group(0) @binding(1) var cl: sampler;
@group(0) @binding(2) var mi: sampler;
@group(0) @binding(3) var S: texture_2d<f32>;
@group(0) @binding(4) var D: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4. - 1., 0., 1.); }
fn hot(c: vec4f) -> vec4f { let m = max(c.r, max(c.g, c.b)); return vec4f(c.rgb / (1. - .8 * min(m, 1.)), c.a); }
fn cool(c: vec4f) -> vec4f { let m = max(c.r, max(c.g, c.b)); return vec4f(select(c.rgb / (1. + .8 * m), c.rgb * .2, m > 5.), c.a); }

fn sharp(uv: vec2f) -> vec4f { // Catmull-Rom in nine fetches, clamped so it cannot ring
  let p = uv * c.src - .5; let i = floor(p); let f = p - i;
  let w0 = f * (-.5 + f * (1. - .5 * f)); let w1 = 1. + f * f * (-2.5 + 1.5 * f); let w2 = f * (.5 + f * (2. - 1.5 * f)); let w3 = f * f * (-.5 + .5 * f);
  let w12 = w1 + w2; let a = (i - .5) / c.src; let b = (i + .5 + w2 / w12) / c.src; let d = (i + 2.5) / c.src;
  var s = vec4f(0.);
  s += textureSampleLevel(S, mi, vec2f(a.x, a.y), 0.) * w0.x * w0.y; s += textureSampleLevel(S, mi, vec2f(b.x, a.y), 0.) * w12.x * w0.y; s += textureSampleLevel(S, mi, vec2f(d.x, a.y), 0.) * w3.x * w0.y;
  s += textureSampleLevel(S, mi, vec2f(a.x, b.y), 0.) * w0.x * w12.y; let mid = textureSampleLevel(S, mi, b, 0.); s += mid * w12.x * w12.y; s += textureSampleLevel(S, mi, vec2f(d.x, b.y), 0.) * w3.x * w12.y;
  s += textureSampleLevel(S, mi, vec2f(a.x, d.y), 0.) * w0.x * w3.y; s += textureSampleLevel(S, mi, vec2f(b.x, d.y), 0.) * w12.x * w3.y; s += textureSampleLevel(S, mi, d, 0.) * w3.x * w3.y;
  return clamp(s, vec4f(0.), mid * 1.6 + .02);
}
fn fetch(q: vec2f, k: u32, px: vec2f) -> vec4f {
  let r0 = c.m[k]; let r1 = c.m[k + 1u]; let r2 = c.m[k + 2u];
  let h = vec3f(q, 1.); let w = dot(r2.xyz, h);
  if (w <= 1e-4) { return vec4f(0.); }
  let uv = vec2f(dot(r0.xyz, h), dot(r1.xyz, h)) / w;
  var s: vec4f;
  if (c.n < 1.5 && c.lod <= .01) { s = sharp(uv); } else { s = textureSampleLevel(S, mi, uv, max(c.lod, 0.)); }
  if (c.edge < .5) { // smooth, sub-pixel edges
    let hx = vec3f(q + vec2f(px.x, 0.), 1.); let hy = vec3f(q + vec2f(0., px.y), 1.);
    let ux = vec2f(dot(r0.xyz, hx), dot(r1.xyz, hx)) / dot(r2.xyz, hx) - uv; let uy = vec2f(dot(r0.xyz, hy), dot(r1.xyz, hy)) / dot(r2.xyz, hy) - uv;
    let g = max(vec2f(length(vec2f(ux.x, uy.x)), length(vec2f(ux.y, uy.y))), vec2f(1e-6));
    let e = clamp((.5 - abs(uv - .5)) / g + .5, vec2f(0.), vec2f(1.)); s *= e.x * e.y;
  }
  return s * r0.w;
}
fn soft(a: vec3f, b: vec3f) -> vec3f { return select(2. * a * b + a * a * (1. - 2. * b), sqrt(max(a, vec3f(0.))) * (2. * b - 1.) + 2. * a * (1. - b), b > vec3f(.5)); }
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let uv = pos.xy / c.canvas; let asp = c.canvas.x / c.canvas.y; let q = (uv - .5) * vec2f(asp, 1.); let px = vec2f(1. / c.canvas.y);
  let n = u32(c.n); var s = vec4f(0.);
  for (var i = 0u; i < n; i++) {
    if (c.split > .5) {
      let r = hot(fetch(q, i * 9u, px)); let g = hot(fetch(q, i * 9u + 3u, px)); let b = hot(fetch(q, i * 9u + 6u, px));
      s += vec4f(r.r, g.g, b.b, max(g.a, (r.a + b.a) * .5));
    } else { s += hot(fetch(q, i * 9u + 3u, px)); }
  }
  s = cool(s / c.n) * c.opacity;
  let d = textureLoad(D, vec2i(pos.xy), 0);
  if (c.blend < .5) { return s + d * (1. - s.a); }
  let a = s.rgb / max(s.a, 1e-4); let b = d.rgb; var o = a; let k = i32(c.blend);
  switch k { case 1: { o = a + b; } case 2: { o = 1. - (1. - min(a, vec3f(1.))) * (1. - min(b, vec3f(1.))); } case 3: { o = a * b; }
    case 4: { let x = sqrt(b); let y = sqrt(a); let z = select(2. * x * y, 1. - 2. * (1. - x) * (1. - y), x > vec3f(.5)); o = z * z; } case 5: { let z = soft(sqrt(b), sqrt(a)); o = z * z; }
    case 6: { o = max(a, b); } case 7: { o = min(a, b); } case 8: { o = abs(a - b); } default: {} }
  return vec4f(mix(b, o, s.a), max(d.a, s.a));
}
