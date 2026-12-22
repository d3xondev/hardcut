struct G { view: vec2f, res: vec2f }
struct I { @location(0) r0: vec4f, @location(1) r1: vec4f, @location(2) r2: vec4f, @location(3) uv: vec4f, @location(4) c0: vec4f, @location(5) c1: vec4f, @location(6) k: vec4f, @location(7) box: vec4f, @location(8) e: vec4f }
struct V { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) l: vec2f, @location(2) c0: vec4f, @location(3) c1: vec4f, @location(4) k: vec4f, @location(5) box: vec4f, @location(6) ly: vec2f, @location(7) cut: vec2f, @location(8) @interpolate(flat) e: vec4f }
@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var sm: sampler;
@group(0) @binding(2) var atlas: texture_2d<f32>;
@group(0) @binding(3) var look: texture_2d<f32>;
// r0..r2: letter plane to screen. box: plane rectangle. k: distance offset, softness, shape (0 letter, 1 rectangle, 2 outline), font size. cut: how far the letter moved, and whether its line hides it
@vertex fn vs(@builtin(vertex_index) v: u32, i: I) -> V {
  let c = vec2f(f32(v & 1u), f32(v >> 1u)); let q = mix(i.box.xy, i.box.zw, c); let h = vec3f(q, 1.); var o: V;
  let w = max(dot(i.r2.xyz, h), 1e-3); o.pos = vec4f(dot(i.r0.xyz, h) * 2. / g.view.x, -dot(i.r1.xyz, h) * 2., 0., w);
  o.uv = mix(i.uv.xy, i.uv.zw, c); o.l = q; o.c0 = i.c0; o.c1 = i.c1; o.k = i.k; o.box = i.box; o.ly = vec2f(i.r0.w, i.r1.w); o.cut = vec2f(i.r2.w, i.c1.w); o.e = i.e; return o;
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  if (v.k.z > 2.5) { // a star: hot core, long thin rays
    let q = (v.l - (v.box.xy + v.box.zw) * .5) / v.k.w; let r = length(q); let f = max(1. - r / 1.05, 0.); let c = cos(.30); let s = sin(.30); let e = vec2f(q.x * c - q.y * s, q.x * s + q.y * c);
    let a = 1.6 * exp(-r * r * 260.) + .34 * exp(-r * 9.) * f + .9 * exp(-abs(q.y) * 150.) * exp(-abs(q.x) * 4.2) * f + .55 * exp(-abs(q.x) * 170.) * exp(-abs(q.y) * 8.) * f + .16 * (exp(-abs(e.y) * 190.) * exp(-abs(e.x) * 9.) + exp(-abs(e.x) * 190.) * exp(-abs(e.y) * 9.)) * f;
    return vec4f(v.c0.rgb * a * 1.7, min(a * .5, 1.)) * v.c0.a;
  }
  var d: f32; // distance inside the shape, in picture heights
  if (v.k.z > .5 && v.k.z < 1.5) { let c = (v.box.xy + v.box.zw) * .5; let h = (v.box.zw - v.box.xy) * .5; let r = min(h.x, h.y) * 0.12; let q = abs(v.l - c) - h + r; d = r - length(max(q, vec2f(0.))) - min(max(q.x, q.y), 0.); }
  else { d = textureSampleLevel(atlas, sm, v.uv, 0.).r * v.k.w; }
  if (v.k.z > 1.5) { d = -abs(d); }
  let aa = max(length(vec2f(dpdx(v.l.x), dpdy(v.l.x))) + length(vec2f(dpdx(v.l.y), dpdy(v.l.y))), 1e-5) * .5; let x = d + v.k.x; let s = max(v.k.y, aa); var a: f32;
  if (v.k.y > aa * 2.) { a = smoothstep(-s, s * .6, x); a = a * a; } else { a = clamp(x / (2. * aa) + .5, 0., 1.); }
  if (v.cut.y > .5) { let my = v.l.y + v.cut.x; a *= clamp((my - v.ly.x) / aa, 0., 1.) * clamp((v.ly.y - my) / aa, 0., 1.); }
  var col = mix(v.c0, v.c1, clamp((v.l.y - v.ly.x) / max(v.ly.y - v.ly.x, 1e-4), 0., 1.));
  if (v.e.y > .5) { col = vec4f(textureSampleLevel(look, sm, v.pos.xy / g.res, 0.).rgb, 1.); }
  if (v.e.x > 0.) { // raised edges, lit from the top left
    let o = 1.6 / 4096.; let n = vec2f(textureSampleLevel(atlas, sm, v.uv + vec2f(o, 0.), 0.).r - textureSampleLevel(atlas, sm, v.uv - vec2f(o, 0.), 0.).r, textureSampleLevel(atlas, sm, v.uv + vec2f(0., o), 0.).r - textureSampleLevel(atlas, sm, v.uv - vec2f(0., o), 0.).r);
    let lit = dot(n / max(length(n), 1e-5), normalize(vec2f(.55, .83))); let u = clamp(d / (v.e.x * v.k.w), 0., 1.); let k = 1. - u; let line = smoothstep(1., .55, u) * smoothstep(0., .18, u);
    let hi = max(lit, 0.) * (.55 * line + .30 * k * k); let lo = max(-lit, 0.) * (.80 * k + .1 * line); col = vec4f(col.rgb * (1. - lo) + (col.rgb * 1.4 + vec3f(.55, .60, .68)) * hi, 1.);
  }
  return vec4f(col.rgb, 1.) * v.c0.a * a;
}
