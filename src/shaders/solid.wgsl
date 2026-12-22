// Letters as real solids. Each letter's distance field is pushed through space, bevelled, and lit in a small studio.
struct G { res: vec2f, jit: vec2f }
struct I { @location(0) l0: vec4f, @location(1) l1: vec4f, @location(2) l2: vec4f, @location(3) uv: vec4f, @location(4) box: vec4f, @location(5) c0: vec4f, @location(6) c1: vec4f, @location(7) c2: vec4f, @location(8) k: vec4f, @location(9) o: vec4f, @location(10) m: vec4f, @location(11) s: vec4f }
struct V { @builtin(position) pos: vec4f, @location(0) @interpolate(flat) uv: vec4f, @location(1) @interpolate(flat) box: vec4f, @location(2) @interpolate(flat) c0: vec4f, @location(3) @interpolate(flat) c1: vec4f, @location(4) @interpolate(flat) c2: vec4f, @location(5) @interpolate(flat) k: vec4f, @location(6) @interpolate(flat) o: vec4f, @location(7) @interpolate(flat) m: vec4f, @location(8) @interpolate(flat) i0: vec4f, @location(9) @interpolate(flat) i1: vec4f, @location(10) @interpolate(flat) i2: vec4f, @location(11) @interpolate(flat) s: vec4f }
@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var sm: sampler;
@group(0) @binding(2) var atlas: texture_2d<f32>;
const CAM = vec3f(0., 0., -1.9);
// k: half depth, bevel, font size, own light. o: lens shift, top and bottom of the line. m: how far the letter moved, hidden by its line, light sweep
@vertex fn vs(@builtin(vertex_index) v: u32, i: I) -> V {
  let L = mat3x3f(i.l0.xyz, i.l1.xyz, i.l2.xyz); let t = vec3f(i.l0.w, i.l1.w, i.l2.w); let asp = g.res.x / g.res.y; var lo = vec2f(9.); var hi = vec2f(-9.); var near = false;
  for (var n = 0u; n < 8u; n++) { let c = vec3f(select(i.box.x, i.box.z, (n & 1u) == 1u), select(i.box.y, i.box.w, (n & 2u) == 2u), select(-i.k.x, i.k.x, (n & 4u) == 4u)); let p = L * c + t; let w = 1. + p.z / 1.9; if (w < .06) { near = true; } let s = p.xy / max(w, .06) + i.o.xy; lo = min(lo, s); hi = max(hi, s); }
  if (near) { lo = vec2f(-asp, -1.); hi = vec2f(asp, 1.); } let px = 1.5 / g.res.y; let q = mix(lo - px, hi + px, vec2f(f32(v & 1u), f32(v >> 1u)));
  let c0 = cross(L[1], L[2]); let c1 = cross(L[2], L[0]); let c2 = cross(L[0], L[1]); let d = dot(L[0], c0); let id = 1. / select(d, 1e-9, abs(d) < 1e-9); let e = CAM - t;
  var o: V; o.pos = vec4f(q.x * 2. / asp, -q.y * 2., .5, 1.); o.uv = i.uv; o.box = i.box; o.c0 = i.c0; o.c1 = i.c1; o.c2 = i.c2; o.k = i.k; o.o = i.o; o.m = i.m; o.s = i.s;
  o.i0 = vec4f(c0 * id, dot(c0, e) * id); o.i1 = vec4f(c1 * id, dot(c1, e) * id); o.i2 = vec4f(c2 * id, dot(c2, e) * id); return o;
}
fn map(p: vec3f, v: V) -> f32 {
  let f = clamp((p.xy - v.box.xy) / (v.box.zw - v.box.xy), vec2f(0.), vec2f(1.)); let d = textureSampleLevel(atlas, sm, mix(v.uv.xy, v.uv.zw, f), 0.).r * v.k.z; let b = v.k.y;
  let w = vec2f(b - d, abs(p.z) - v.k.x + b); if (v.s.x > 0.) { return max(max(w.x - b, w.y - b), (w.x + w.y - b) * .70710678); } return min(max(w.x, w.y), 0.) + length(max(w, vec2f(0.))) - b;
}
// The studio: a big softbox above, a strip on each side, a warm floor and a dark horizon for metal to bite on.
fn studio(r: vec3f, ro: f32, sweep: f32) -> vec3f {
  let up = -r.y; var c = mix(vec3f(.07, .075, .09), vec3f(.42, .47, .56), smoothstep(-.05, 1., up)); c = mix(c, vec3f(.30, .235, .19), smoothstep(.0, -.9, up)); c *= mix(.45, 1., smoothstep(.0, .22 + ro * .5, abs(up + .06)));
  c += vec3f(4.6, 4.5, 4.3) * smoothstep(.74 - ro * .55, .90 + ro * .06, dot(r, normalize(vec3f(-.42, -.72, -.62)))) * (1. - ro * .55);
  c += vec3f(1.5, 1.9, 2.6) * smoothstep(.17 + ro * .5, .03, abs(r.x - .80)) * smoothstep(-.7, .1, up) * (1. - ro * .5); c += vec3f(1.6, 1.25, .95) * smoothstep(.12 + ro * .5, .02, abs(r.x + .88)) * (1. - ro * .5);
  let x = (r.x + r.y * .45 - sweep) * 5.; return c + vec3f(5.5) * exp(-x * x) * step(-8., sweep);
}
// A face that mirrors an open sky: deep above, brightest right over a hard horizon, dark ground below it.
fn sky(y: f32, x: f32, hi: vec3f, lo: vec3f) -> vec3f {
  let h = .50 + .045 * sin(x * 5.1 + 1.3) + .05 * x; let e = smoothstep(h - .008, h + .008, y); let up = clamp(y / max(h, .05), 0., 1.); let dn = clamp((y - h) / max(1. - h, .05), 0., 1.);
  let top = mix(mix(hi, lo, .62), hi * 1.18 + .03, pow(up, 1.7)); let low = mix(lo * .42, mix(hi, lo, .38) * vec3f(1.05, .92, 1.0), pow(dn, 1.25)); let s = sin(x * 2.9 + .6); return mix(top, low, e) * (1. + .30 * s * s * s);
}
struct O { @location(0) c: vec4f, @builtin(frag_depth) z: f32 }
@fragment fn fs(v: V) -> O {
  let q = ((v.pos.xy + g.jit) / g.res - .5) * vec2f(g.res.x / g.res.y, 1.); let vd = vec3f(q - v.o.xy, 0.) - CAM;
  let ro = vec3f(v.i0.w, v.i1.w, v.i2.w); let rl = vec3f(dot(v.i0.xyz, vd), dot(v.i1.xyz, vd), dot(v.i2.xyz, vd)); let ll = length(rl); let rd = rl / ll;
  let inv = 1. / select(rd, vec3f(1e-7), abs(rd) < vec3f(1e-7)); let a = (vec3f(v.box.xy, -v.k.x) - ro) * inv; let b = (vec3f(v.box.zw, v.k.x) - ro) * inv; let mn = min(a, b); let mx = max(a, b); var t = max(max(mn.x, max(mn.y, mn.z)), 0.); let far = min(mx.x, min(mx.y, mx.z)); if (t > far) { discard; }
  let eps = v.k.z * .0011; var hit = false; for (var i = 0; i < 56; i++) { let d = map(ro + rd * t, v); if (d < eps) { hit = true; break; } t += max(d * .92, eps); if (t > far) { break; } } if (!hit) { discard; }
  let p = ro + rd * t; let my = p.y + v.m.x; if (v.m.y > .5 && (my < v.o.z || my > v.o.w)) { discard; }
  let h = v.k.z * .005; let n = normalize(vec3f(map(p + vec3f(h, 0., 0.), v) - map(p - vec3f(h, 0., 0.), v), map(p + vec3f(0., h, 0.), v) - map(p - vec3f(0., h, 0.), v), map(p + vec3f(0., 0., h), v) - map(p - vec3f(0., 0., h), v)) + 1e-7);
  let N = normalize(v.i0.xyz * n.x + v.i1.xyz * n.y + v.i2.xyz * n.z); let D = normalize(vd); let R = reflect(D, N); let nv = clamp(-dot(N, D), 0., 1.); let gloss = v.c1.w; let rough = 1. - gloss; let metal = v.c2.w;
  let face = smoothstep(.45, .8, abs(n.z)); let grad = clamp((p.y - v.o.z) / max(v.o.w - v.o.z, 1e-4), 0., 1.); let tint = mix(v.c0.rgb, v.c1.rgb, grad); let base = mix(v.c2.rgb, tint, face);
  let ao = mix(.45, 1., clamp(map(p + n * v.k.z * .06, v) / (v.k.z * .06), 0., 1.)) * mix(1., mix(.55, 1., clamp(.5 - p.z / (2. * v.k.x), 0., 1.)), 1. - face);
  let key = max(dot(N, normalize(vec3f(-.42, -.72, -.75))), 0.); let fill = max(dot(N, normalize(vec3f(.8, -.1, -.5))), 0.); let amb = mix(vec3f(.16, .14, .13), vec3f(.30, .32, .36), .5 - .5 * N.y);
  let diff = base * (amb + vec3f(1.02, 1., .95) * key + vec3f(.16, .19, .25) * fill) * ao; let F = mix(vec3f(.045 + .05 * gloss), base, metal); let fr = F + (1. - F) * pow(1. - nv, 5.) * (.15 + .85 * gloss);
  var c = diff * (1. - metal) + studio(normalize(R + vec3f((p.x - .5 * (v.box.x + v.box.z)) / v.k.z * .35 + q.x * .25, (grad - .62) * .95, 0.) * abs(n.z)), rough, v.m.z) * fr * mix(1., ao, .75) * mix(.35 + .65 * gloss, 1., metal); c += tint * v.k.w * 2.6 * face; 
  let nz = abs(n.z); let flatp = smoothstep(.90, .97, nz); let cut = smoothstep(.45, .6, nz) * (1. - flatp); let mid = .5 * (v.o.z + v.o.w); let along = p.x / v.k.z;
  if (v.s.y > 0.) {
    let look = sky(grad + N.y * 1.5 + D.y * .25, along * .42 + N.x * 2.2 + D.x * .5, v.c0.rgb, v.c1.rgb); c = mix(c, look * mix(.85, 1., ao), flatp * v.s.y);
    // the sides: dark metal with one bright band running round them
    let zz = p.z / v.k.x; let band = exp(-pow((zz - .30) * 4.2, 2.)) + .6 * exp(-pow((zz + .62) * 9., 2.)); let side = v.c2.rgb * (.22 + .5 * max(-N.y, 0.)) + mix(v.c2.rgb, v.c0.rgb, .55) * band * (.35 + .45 * sin(along * 7. + p.y / v.k.z * 5.)); c = mix(c, side + .25 * c, (1. - smoothstep(.3, .45, nz)) * v.s.y);
  }
  if (v.s.x > 0.) { // the cut edge: nearly white, with grey streaks where it faces away
    let f = dot(N, normalize(vec3f(-.35, -.62, -.70))); let st = .5 + .5 * sin((R.x * 5.3 + R.y * 7.9 + along * 1.7 + p.y / v.k.z * 3.1) * 1.9); let w = mix(.34, 1.25, smoothstep(.10, .72, f)) * mix(.80, 1.12, smoothstep(.35, .65, st)); let col = mix(vec3f(1.), v.c0.rgb / max(max(v.c0.r, max(v.c0.g, v.c0.b)), .05), .20); c = mix(c, col * w, cut * v.s.x);
  }
  if (v.s.z > -50.) { let q = (p.x + (p.y - mid) * .32 - v.s.z) / v.k.z; let k = exp(-q * q * 30.); c += (v.c0.rgb * .6 + .4) * k * (.95 * flatp + 1.5 * cut + .4) + c * k * 1.2; }
  c = max(c, vec3f(0.));
  let z = 1. + (dot(vec3f(0., 0., 1.), CAM + vd * (t / ll))) / 1.9; return O(vec4f(c, 1.) * v.c0.a, clamp(1. - .05 / max(z, .05), 0., 1.));
}
