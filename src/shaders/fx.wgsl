fn P(i: i32) -> f32 { return u.p[i / 4][i % 4]; }
fn fall(k: f32) -> f32 { return exp(-k * u.t); }
fn uvof(p: vec4f) -> vec2f { return p.xy / u.res; }
fn asp() -> vec2f { return vec2f(u.aspect, 1.); }
const GA = 2.39996323;

@fragment fn copy(@builtin(position) p: vec4f) -> @location(0) vec4f { return textureSampleLevel(A, cl, uvof(p), 0.); }
@fragment fn down(@builtin(position) p: vec4f) -> @location(0) vec4f { // 13 taps, no shimmer
  let uv = uvof(p); let d = 1. / vec2f(textureDimensions(A)); var s = textureSampleLevel(A, cl, uv, 0.) * .125;
  for (var i = 0; i < 4; i++) { let o = vec2f(f32(i & 1) * 2. - 1., f32(i >> 1) * 2. - 1.); s += textureSampleLevel(A, cl, uv + o * d, 0.) * .125; s += textureSampleLevel(A, cl, uv + o * d * 2., 0.) * .03125; }
  s += (textureSampleLevel(A, cl, uv + vec2f(2., 0.) * d, 0.) + textureSampleLevel(A, cl, uv - vec2f(2., 0.) * d, 0.) + textureSampleLevel(A, cl, uv + vec2f(0., 2.) * d, 0.) + textureSampleLevel(A, cl, uv - vec2f(0., 2.) * d, 0.)) * .0625;
  return s;
}
@fragment fn up(@builtin(position) p: vec4f) -> @location(0) vec4f { // A: the smaller, blurrier level. B: this level.
  let uv = uvof(p); let d = 1. / vec2f(textureDimensions(A)); var s = vec4f(0.);
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { s += textureSampleLevel(A, cl, uv + vec2f(f32(x), f32(y)) * d, 0.) * f32((2 - abs(x)) * (2 - abs(y))) / 16.; } }
  return textureSampleLevel(B, cl, uv, 0.) + s * P(0);
}
@fragment fn glow_pre(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let c = textureSampleLevel(A, cl, uvof(p), 0.); let l = max(c.r, max(c.g, c.b)); let t = P(0) * P(0); let k = .6 * t + .02;
  let s = clamp(l - t + k, 0., 2. * k); let w = max(s * s / (4. * k), l - t) / max(l, 1e-4); return vec4f(c.rgb * w, 0.);
}
@fragment fn glow_mix(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let c = textureSampleLevel(A, cl, uvof(p), 0.); let g = textureSampleLevel(B, cl, uvof(p), 0.).rgb * u.c[0].rgb; return vec4f(c.rgb + g * P(1) * fall(P(3)), c.a);
}
@fragment fn gauss(@builtin(position) p: vec4f) -> @location(0) vec4f { // p[3].xy is the direction
  let uv = uvof(p); let r = P(0) * fall(P(1)) * 1.6; let d = u.p[3].xy * r / asp(); let l = log2(max(r * u.res.y / 20., 1.)); var s = vec4f(0.); var w = 0.;
  for (var i = -20; i <= 20; i++) { let x = f32(i) / 20.; let g = exp(-4.5 * x * x); s += sl(uv + d * x, l) * g; w += g; } return s / w;
}
@fragment fn zoomblur(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let c = vec2f(P(1), -P(2)) * .5 + .5; let a = P(0) * fall(P(3)); var s = vec4f(0.); let j = ign(p.xy);
  for (var i = 0; i < 48; i++) { let k = (f32(i) + j) / 48.; s += hot(sa(c + (uv - c) * (1. - a * k * .8))); } return cool(s / 48.);
}
@fragment fn spinblur(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let q = (uvof(p) - .5) * asp(); let a = P(0) * fall(P(1)); var s = vec4f(0.); let j = ign(p.xy);
  for (var i = 0; i < 48; i++) { let k = (f32(i) + j) / 48. - .5; s += hot(sa(rot(a * k) * q / asp() + .5)); } return cool(s / 48.);
}
@fragment fn dirblur(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let a = radians(P(0)); let d = vec2f(cos(a), -sin(a)) / asp() * P(1) * fall(P(2)); var s = vec4f(0.); let j = ign(p.xy);
  for (var i = 0; i < 48; i++) { let k = (f32(i) + j) / 48. - .5; s += hot(sa(uvof(p) + d * k)); } return cool(s / 48.);
}
fn bokeh(uv: vec2f, r: f32, hl: f32) -> vec4f {
  let px = r * u.res.y; if (px < .4) { return sa(uv); } let l = max(log2(px / 7.), 0.); var s = vec4f(0.); var w = 0.;
  for (var i = 0; i < 110; i++) { let k = sqrt((f32(i) + .5) / 110.); let a = f32(i) * GA; let c = sl(uv + vec2f(cos(a), sin(a)) * k * r / asp(), l); let g = 1. + hl * 14. * pow(clamp(luma(c.rgb), 0., 1.), 4.); s += c * g; w += g; }
  return s / w;
}
@fragment fn lensblur(@builtin(position) p: vec4f) -> @location(0) vec4f { return bokeh(uvof(p), P(0) * fall(P(2)), P(1)); }
@fragment fn tilt(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let d = abs(uv.y - .5 - P(0)); return bokeh(uv, P(2) * smoothstep(P(1) * .5, P(1) * .5 + .35, d), .4); }
@fragment fn rays(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let c = vec2f(P(3), -P(4)) * .5 + .5; let j = ign(p.xy); var s = vec3f(0.); var w = 0.; let t = P(0) * P(0);
  for (var i = 0; i < 72; i++) { let k = (f32(i) + j) / 72.; let g = exp(-2.6 * k); let x = sl(mix(uv, c, k * P(1)), 2.5).rgb; s += x * smoothstep(t, t + .35, luma(x)) * g; w += g; }
  let o = sa(uv); return vec4f(o.rgb + s / w * u.c[0].rgb * P(2) * 3.4 * fall(P(5)), o.a);
}
@fragment fn streaks(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); var s = vec3f(0.); var w = 0.; let t = P(0) * P(0); let j = ign(p.xy) - .5;
  for (var i = -48; i <= 48; i++) { let k = (f32(i) + j) / 48.; let g = exp(-4. * abs(k)); let x = sl(uv + vec2f(k * P(1) * .7, 0.), 2.).rgb; s += x * smoothstep(t, t + .3, luma(x)) * g; w += g; }
  let o = sa(uv); return vec4f(o.rgb + s / w * u.c[0].rgb * P(2) * 2.5 * fall(P(3)), o.a);
}
@fragment fn leak(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let q = uv * asp(); let t = u.t * P(1) * .35; let o = sa(uv);
  let side = smoothstep(.75, 0., uv.x + .25 * fbm(vec2f(uv.y * 1.3, t)) - .15 * sin(t * 2.)) + smoothstep(.55, 1.15, uv.x + .3 * fbm(vec2f(uv.y * 1.1 + 9., t * 1.3))) * .8;
  let b = pow(fbm(q * .8 + vec2f(t * 1.7, -t)), 2.) * 2.2 * side; let l = u.c[0].rgb * b + u.c[1].rgb * b * b * .9;
  return vec4f(o.rgb + l * P(0) * o.a * smoothstep(0., .25, min(u.t, u.dur - u.t)), o.a);
}
fn fire(x: f32) -> vec3f { return vec3f(3.2, 1.05, .22) * smoothstep(0., .45, x) + vec3f(1.5, 2.2, 1.5) * smoothstep(.35, 1., x); }
@fragment fn burn(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let q = (uv - .5) * asp(); let t = u.t * P(1); let o = sa(uv);
  let n = fbm(q * 1.3 + vec2f(t * .9, t * .4)) + .45 * fbm(q * 3.7 - vec2f(t * 1.4, 0.)); let e = length(q) * .75 + n * .85; let k = P(0) * fall(P(2));
  return vec4f(o.rgb + fire(clamp((e - 1.5 + min(k, 1.3) * .62) * 1.5, 0., 1.)) * min(k * 1.4, 1.) * o.a, o.a);
}
@fragment fn flash(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); let k = P(0) * fall(P(1)); return vec4f(o.rgb * (1. + 2.5 * k) + u.c[0].rgb * k * k * .9 * o.a, o.a); }
@fragment fn strobe(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); let on = step(.5, fract(u.t * P(0) * .5)); return vec4f(mix(o.rgb, mix(o.rgb * .03, o.rgb * 2.2 + .35 * o.a, on), P(1)), o.a); }

@fragment fn grade(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let o = sa(uvof(p)); var c = plain(o) * exp2(P(0)); let w = vec3f(1. + .30 * P(4), 1. - .22 * P(5), 1. - .34 * P(4) + .1 * P(5)); c *= w / luma(w);
  let over = max(max(c.r, max(c.g, c.b)), 1.); var g = enc(c / over);
  var l = luma(g); g += P(7) * .55 * (1. - l) * (1. - l) * l * 2.2; g += P(6) * .5 * l * l * (1. - g);
  let k = P(1); let piv = .42; let s = 1. + 1.5 * max(k, 0.); let hi = select(piv * pow(max(g, vec3f(0.)) / piv, vec3f(s)), 1. - (1. - piv) * pow(max(1. - g, vec3f(0.)) / (1. - piv), vec3f(s)), g > vec3f(piv)); g = select(mix(g, vec3f(piv), -k * .75), hi, k > 0.);
  l = luma(g); let mx = max(g.r, max(g.g, g.b)); let mn = min(g.r, min(g.g, g.b)); g = max(mix(vec3f(l), g, 1. + P(2) + P(3) * (1. - (mx - mn)) * .9), vec3f(0.));
  l = luma(g); let a = u.c[0].rgb; let b = u.c[1].rgb; let ta = a / max(luma(a), .02); let tb = b / max(luma(b), .02);
  g *= mix(vec3f(1.), ta, P(9) * pow(1. - l, 1.6) * .62) * mix(vec3f(1.), tb, P(9) * smoothstep(.2, .8, l) * (1. - .82 * smoothstep(.62, 1., l)) * .62); g = mix(g, vec3f(l) , 0.); g += P(9) * a * .10 * pow(1. - l, 4.);
  g = g * (1. - P(8) * .26) + P(8) * .13; return vec4f(dec(g) * over * o.a, o.a);
}
@fragment fn duo(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); let l = clamp((luma(enc(plain(o))) - .5) * P(1) + .5, 0., 1.); return vec4f(mix(o.rgb, mix(u.c[0].rgb, u.c[1].rgb, smoothstep(0., 1., l)) * o.a, P(0)), o.a); }
fn mono(c: vec3f, k: f32) -> vec3f { let l = luma(enc(c)); let x = clamp((l - .42) * k + .42, 0., 1.); return dec(vec3f(mix(x, smoothstep(0., 1., x), clamp(k - 1., 0., 1.)))); }
@fragment fn bw(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); return vec4f(mix(o.rgb, mono(plain(o), P(0)) * o.a, P(1) * fall(P(2))), o.a); }
fn sob(uv: vec2f, r: f32) -> vec2f { let d = r * vec2f(u.res.y / 1080.) / u.res; var g = vec2f(0.);
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { if (x == 0 && y == 0) { continue; } let v = vec2f(f32(x), f32(y)); g += v * luma(enc(sa(uv + v * d).rgb)) / dot(v, v); } } return g * .5; }
@fragment fn impact(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); let f = u.t * 60. + .01; let a = P(0); let b = a + P(1); let l = luma(enc(plain(o)));
  let e = smoothstep(.10, .30, length(sob(uv, 1.6)));
  if (f < a) { return vec4f(vec3f(1.) - vec3f(.10, .09, .07) * smoothstep(.45, .2, l) - vec3f(.55) * e, 1.) * o.a; }
  if (f < b) { let k = i32(floor((f - a) / 2.)); var x = smoothstep(.30, .36, l); x = min(x, 1. - e); if (k % 2 == 0) { x = 1. - x; } return vec4f(vec3f(x * .97 + .005) * o.a, o.a); }
  let k = clamp(1. - (u.t - b / 60.) / max(P(2), .01), 0., 1.); let m = mono(plain(o), P(3)); return vec4f(mix(o.rgb, m * o.a, smoothstep(0., .6, k)) + vec3f(.42 * k * k * k) * o.a, o.a);
}
@fragment fn ink(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let o = sa(uv); let l = luma(enc(plain(o))); var x = smoothstep(P(0) - P(1) - .004, P(0) + P(1) + .004, l); let e = smoothstep(.09, .24, length(sob(uv, 1.5))) * P(2); x = abs(x - e * step(.5, x)); return vec4f(mix(u.c[0].rgb, u.c[1].rgb, x) * o.a, o.a); }
@fragment fn invert(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); let c = dec(1. - clamp(enc(plain(o)), vec3f(0.), vec3f(1.))); return vec4f(mix(o.rgb, c * o.a, P(0) * fall(P(1))), o.a); }

@fragment fn chroma(@builtin(position) p: vec4f) -> @location(0) vec4f { // sixteen wavelengths instead of three ghosts
  let uv = uvof(p); let q = (uv - .5) * asp(); let d = q * dot(q, q) * P(0) * fall(P(1)) * .22 / asp(); var s = vec4f(0.); var w = vec4f(0.); let j = ign(p.xy);
  for (var i = 0; i < 16; i++) { let x = (f32(i) + j) / 16.; let k = vec3f(smoothstep(.62, 0., x) , max(0., 1. - abs(x - .5) * 3.2), smoothstep(.38, 1., x)); let c = sa(uv + d * (x - .5) * 2.); s += c * vec4f(k, 1.); w += vec4f(k, 1.); } return s / w;
}
@fragment fn rgb(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let a = radians(P(1)); let d = vec2f(cos(a), -sin(a)) * P(0) * fall(P(2)) / asp(); let r = sa(uv - d); let g = sa(uv); let b = sa(uv + d); return vec4f(r.r, g.g, b.b, max(g.a, max(r.a, b.a) * .85)); }
@fragment fn bulge(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let q = (uvof(p) - .5) * asp(); var s = vec4f(0.); let r2 = dot(q, q);
  for (var i = 0; i < 6; i++) { let tt = max(u.t + (f32(i) / 5. - .5) * .009, 0.); let k = P(0) * exp(-P(1) * tt) * mix(1., cos(tt * P(2) * TAU), step(.01, P(2))) * smoothstep(0., .02, tt + step(P(1), .01)); let f = 1. - k * .62 * exp(-r2 * 2.4) + max(-k, 0.) * .15; s += sa(q * f / asp() + .5); } return s / 6.;
}
@fragment fn heat(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let q = uv * asp() * P(1); let t = u.t * P(2); let d = vec2f(fbm(q + vec2f(0., t * 1.6)) - .5, fbm(q * 1.2 + vec2f(5.2, t * 2.1)) - .5); return sa(uv + d * P(0) * .09 / asp()); }
@fragment fn liquid(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let q = uv * asp() * P(1); let t = u.t * P(2); let a = vec2f(fbm(q + t * .5), fbm(q + vec2f(5.2, 1.3) - t * .4)); let b = vec2f(fbm(q + 3. * a + vec2f(1.7, 9.2)), fbm(q + 3. * a + vec2f(8.3, 2.8))) - .5; return sa(uv + b * P(0) * fall(P(3)) * .75 / asp()); }
@fragment fn swirl(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = (uvof(p) - .5) * asp(); let k = pow(max(1. - length(q) / P(1), 0.), 2.); var s = vec4f(0.); for (var i = 0; i < 10; i++) { let a = P(0) * exp(-P(2) * (u.t + f32(i) * .0012)); s += sa(rot(a * k) * q / asp() + .5); } return s / 10.; }
@fragment fn kaleido(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = (uvof(p) - .5) * asp(); let n = floor(P(0)); let w = TAU / n; var a = atan2(q.y, q.x) + u.t * P(1); a = abs(a - w * floor(a / w) - w * .5); let r = length(q) / P(2); return sa(vec2f(cos(a), sin(a)) * r / asp() + .5); }
@fragment fn mirror(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = (uvof(p) - .5) * asp(); let a = radians(P(0)); let n = vec2f(cos(a), -sin(a)); let d = dot(q, n) - P(1); return sa((q - n * 2. * max(d, 0.)) / asp() + .5); }
@fragment fn pixel(@builtin(position) p: vec4f) -> @location(0) vec4f { let s = max(P(0) * fall(P(1)), 1. / u.res.y); let q = uvof(p) * asp(); return sl((floor(q / s) + .5) * s / asp(), log2(max(s * u.res.y * .5, 1.))); }

@fragment fn glitch(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let k = floor(u.t * P(1)) + u.seed * 17.; let a = P(0) * fall(P(4)); let burst = step(.3, h1(k * 1.7)); let am = a * (.35 + .65 * burst);
  let ly = floor(uv.y * P(2) * (.5 + h1(k))); let r = h2(vec2f(ly, k)); var d = vec2f(0.); if (r < am * .55) { d.x = (h2(vec2f(ly, k + 3.)) - .5) * .34 * am; }
  let bq = floor(uv * vec2f(6., P(2) * .4) + h1(k + 5.) * 7.); let br = h2(bq + k * 3.1); if (br < am * .16) { d += (h22(bq + k) - .5) * vec2f(.5, .16) * am; }
  let fine = floor(uv.y * u.res.y / 3.); d.x += (h2(vec2f(fine, k)) - .5) * .012 * am;
  let sp = P(3) * am * .03 * (1. + 3. * step(r, am * .4)); let x = uv + d;
  let cr = sa(x + vec2f(sp, 0.)); let cg = sa(x); let cb = sa(x - vec2f(sp, 0.)); var c = vec4f(cr.r, cg.g, cb.b, max(cg.a, max(cr.a, cb.a)));
  if (br < am * .05) { c = vec4f(c.gbr * 1.4, c.a); } return c;
}
@fragment fn smear(@builtin(position) p: vec4f) -> @location(0) vec4f { // motion vectors that lost their picture
  let uv = uvof(p); let a = P(0) * select(1., fall(P(2)), P(2) > .01); let q = uv * asp(); let b1 = floor(q / P(1)); let b2 = floor(q / (P(1) * .5)); let split = step(.62, h2(floor(b1 * .5) + 4.)); let b = mix(b1, b2 * .5, split); let g = select(min(u.t * 1.6, 1.), 1., P(2) > .01);
  var v = vec2f(fbm(b * .13 + u.t * .35) - .5, fbm(b * .13 + 31. - u.t * .3) - .5) * 1.7; v *= smoothstep(.12, .5, length(v)); let o = sa(uv - v * a * g * .34 / asp()); let lo = sl(uv - v * a * g * .42 / asp(), 3.); let k = a * smoothstep(.55, .75, vn(b * .21 + floor(u.t * 7.))); return mix(o, lo, k * .7);
}
@fragment fn sort(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let a = radians(P(2)); let d = vec2f(cos(a), sin(a)) / asp(); let L = P(1) * .55 * fall(P(3)); let lane = floor(dot(uv * asp(), vec2f(-sin(a), cos(a))) * u.res.y * .5); let len = L * (.25 + .75 * h1(lane * .37)); let o = sa(uv); if (len < .002) { return o; }
  let st = len / 72.; var n = 0.; for (var i = 1; i <= 72; i++) { let c = sa(uv - d * st * f32(i)); if (luma(enc(c.rgb)) < P(0)) { break; } n = f32(i); }
  if (luma(enc(o.rgb)) < P(0) * .82 && n < 1.) { return o; } let run = n * st; let c = sa(uv - d * run * .94); return mix(o, c, smoothstep(0., .012, run));
}
@fragment fn vhs(@builtin(position) p: vec4f) -> @location(0) vec4f {
  var uv = uvof(p); let a = P(0); let line = floor(uv.y * 480.); let fr = floor(u.t * 30.); uv.x += (h2(vec2f(line, fr)) - .5) * .0022 * a + sin(uv.y * 7. + u.t * 2.3) * .0011 * a;
  let ty = fract(u.t * .13 + .2); let band = smoothstep(.06, 0., abs(uv.y - ty)) * P(1); uv.x += band * (vn(vec2f(line * .3, fr)) - .5) * .12; let foot = smoothstep(.965, 1., uv.y) * a; uv.x += foot * (.05 + .05 * h1(fr + line));
  var y = vec3f(0.); for (var i = -2; i <= 2; i++) { y += enc(sa(uv + vec2f(f32(i) * .0011 * a, 0.)).rgb) * .2; } var ch = vec3f(0.); for (var i = 0; i < 12; i++) { ch += enc(sl(uv + vec2f((f32(i) - 4.) * .0026 * P(2) + .003 * P(2), .001), 1.).rgb); } ch /= 12.;
  var g = vec3f(luma(y)) + (ch - luma(ch)) * (1. + .25 * a); let ns = h2(vec2f(floor(p.x * 640. / u.res.x), line) + fr * 7.1); g += (ns - .5) * .085 * a; g += step(.985 - band * .25, ns) * (band + foot) * .7; g = mix(g, g * .9 + .055, a); return vec4f(dec(g), max(sa(uv).a, 0.));
}
@fragment fn crt(@builtin(position) p: vec4f) -> @location(0) vec4f {
  var q = uvof(p) * 2. - 1.; q *= 1. + P(1) * .16 * vec2f(q.y * q.y, q.x * q.x); let uv = q * .5 + .5; let e = smoothstep(vec2f(0.), vec2f(.006), .5 - abs(uv - .5)); let o = sa(uv); let n = min(270., u.res.y / 4.); let l = fract(uv.y * n) - .5; let br = luma(o.rgb);
  let scan = mix(1., exp(-l * l * mix(14., 5., clamp(br, 0., 1.))) * 1.45, P(0)); let cell = u32(p.x / max(1., round(u.res.y / 1080.))) % 3u; var m = vec3f(1. - P(2) * .6); m[cell] = 1. + P(2) * .9; return vec4f(o.rgb * scan * mix(vec3f(1.), m, P(2)) * (.985 + .015 * sin(u.t * 90.)), o.a) * mix(1., e.x * e.y, step(.001, P(1)));
}

@fragment fn grain(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let o = sa(uvof(p)); let s = P(1) * u.res.y / 1080.; let q = p.xy / s; let f = floor(u.frame) * vec2f(17.3, 9.7); var n = vec3f(0.); for (var i = 0; i < 3; i++) { let z = f + f32(i) * 41.; n[i] = (vn(q + z) + vn(q * 1.9 + z + 5.) * .8 + h2(floor(q * 1.3) + z) * .5) / 2.3 - .5; }
  n = mix(vec3f(n.g), n, .35); var g = enc(o.rgb); let l = luma(g); g += n * P(0) * .62 * (.25 + 1.5 * l * (1.15 - l)) * o.a; return vec4f(dec(g), o.a);
}
@fragment fn vignette(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = (uvof(p) - .5) * mix(vec2f(1.), asp(), .45); let o = sa(uvof(p)); let r = length(q) * 1.45; let k = smoothstep(1.05 - P(1) * .95, 1.12, r); return vec4f(o.rgb * exp2(-k * P(0) * 4.2), o.a); }
@fragment fn bars(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); let h = max(.5 - .5 * u.aspect / P(0), 0.); let e = select(1. - pow(1. - clamp(u.t / P(1), 0., 1.), 4.), 1., P(1) < .01); let y = min(uvof(p).y, 1. - uvof(p).y); let k = clamp((y - h * e) * u.res.y + .5, 0., 1.); return mix(vec4f(u.c[0].rgb, 1.), o, k); }
@fragment fn film(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let fr = floor(u.t * 18.); let w = (vec2f(h1(fr), h1(fr + 50.)) - .5) * .008 * P(2); let uv = uvof(p) + w; let q = uv * asp(); let o = sa(uv); var g = o.rgb * (1. + (h1(fr + 9.) - .5) * .5 * P(3)); var d = 0.;
  for (var i = 0; i < 7; i++) { let s = fr * 7. + f32(i); if (h1(s) > P(0)) { continue; } let c = vec2f(h1(s + .3) * u.aspect, h1(s + .7)); let v = (q - c) * rot(h1(s + .9) * 6.); let r = .0015 + .006 * pow(h1(s + 1.1), 3.); d = max(d, smoothstep(r, r * .5, length(v * vec2f(1., .35 + h1(s + 2.))) + (vn(q * 260. + s) - .5) * r)); }
  g = mix(g, vec3f(step(.5, h1(fr * 3.)) * .9), d); for (var i = 0; i < 3; i++) { let s = floor(u.t * 5.) * 3. + f32(i); if (h1(s + 77.) < P(1) * .8) { let x = h1(s + 5.) * u.aspect + (vn(vec2f(uv.y * 3., s)) - .5) * .02; g += .25 * smoothstep(.0011, 0., abs(q.x - x)) * step(.3, vn(vec2f(uv.y * 9., s + fr))); } } return vec4f(max(g, vec3f(0.)), o.a);
}
@fragment fn halftone(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let o = sa(uv); let q = rot(radians(P(2))) * (uv * asp()) / P(0); let c = floor(q) + .5; let cu = transpose(rot(radians(P(2)))) * (c * P(0)) / asp(); let l = luma(enc(sl(cu, log2(max(P(0) * u.res.y * .5, 1.))).rgb)); let r = sqrt(clamp(1. - l, 0., 1.)) * .74; let px = 1. / (P(0) * u.res.y); let k = smoothstep(r + px * .7, r - px * .7, length(q - c)); return vec4f(mix(o.rgb, mix(u.c[1].rgb, u.c[0].rgb, k) * o.a, P(1)), o.a); }
@fragment fn comic(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); var g = vec3f(0.); for (var i = 0; i < 12; i++) { let a = f32(i) * GA; g += enc(sa(uv + vec2f(cos(a), sin(a)) * sqrt(f32(i) / 12.) * .0035 / asp()).rgb); } g /= 12.; let l = max(luma(g), .001); let n = P(0); let ql = (floor(l * n) + smoothstep(.42, .58, fract(l * n))) / n; g = mix(vec3f(ql), g * ql / l, 1.35);
  let d = .0075; let q = rot(.6) * (uv * asp()) / d; let r = .5 * (1. - smoothstep(.15, .6, l)); let dots = smoothstep(r + .06, r - .06, length(fract(q) - .5)); g = mix(g, g * .55, dots * P(2)); let e = smoothstep(.08, .26, length(sob(uv, 1.5))) * min(P(1), 1.); return vec4f(dec(max(mix(g * 1.08, vec3f(.03, .02, .04), e), vec3f(0.))) * o.a, o.a);
}
@fragment fn edges(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let o = sa(uv); let s = sob(uv, 1.3); let e = smoothstep(.04, .5, length(s)); let k = fall(P(2)); let hue = u.c[0].rgb * mix(vec3f(1.), .6 + .8 * vec3f(.5 + .5 * s.x / (length(s) + .01), .6, .5 - .5 * s.x / (length(s) + .01)), .35); return vec4f(o.rgb * (1. - P(1) * k) + hue * e * P(0) * 1.6 * k * o.a, o.a); }
@fragment fn lines(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let q = (uv - .5) * asp(); let o = sa(uv); let fr = floor(u.t * 20.); let a = (atan2(q.y, q.x) / TAU + .5) * P(1); let i = floor(a); let r = length(q); let h = h2(vec2f(i % P(1), fr)); let st = P(2) * .75 * (.65 + .7 * h2(vec2f(i % P(1), fr + 9.))); let w = .5 * h * smoothstep(st, st + .55, r); let px = P(1) / (TAU * r * u.res.y); let k = smoothstep(w + px, w - px, abs(fract(a) - .5)) * step(1. - P(0) * .85, h2(vec2f(i % P(1), fr + 31.))) * smoothstep(st, st + .04, r); return vec4f(mix(o.rgb, u.c[0].rgb, k * fall(P(3)) * .94), max(o.a, k * fall(P(3))));
}
@fragment fn embers(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); var g = vec3f(0.); let env = smoothstep(0., .3, min(u.t, u.dur - u.t));
  for (var L = 0; L < 5; L++) { let f = f32(L); let sc = 3.2 + f * 2.3; let t = u.t * P(2) * (1.5 - f * .18); var q = uv * asp() * sc + vec2f(f * 3.7 + t * .28 + .35 * sin(t * .7 + f), t * (.9 + .1 * f)); q.x += .22 * sin(q.y * 1.7 + f * 2.); let c = floor(q); for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let id = c + vec2f(f32(x), f32(y)); let h = h22(id + f * 19.); if (h2(id + f * 7.) > P(0) * .7) { continue; } let d = q - id - .15 - h * .7; let s = (.010 + .028 * h.x * h.x) * P(1) * (1. + .3 * f); let v = vec2f(d.x + d.y * .3, d.y * .42); let tw = .35 + .65 * vn(vec2f(u.t * 7. + h.y * 90., f)); g += u.c[0].rgb * tw * (exp(-dot(v, v) / (s * s)) * 3.2 + .10 * exp(-dot(d, d) / (s * s * 26.))); } } }
  return vec4f(o.rgb + (g + vec3f(luma(g) * .25)) * env, o.a);
}
@fragment fn sharpen(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let d = 1. / u.res; let o = sa(uv); let b = (sa(uv + vec2f(d.x, 0.)) + sa(uv - vec2f(d.x, 0.)) + sa(uv + vec2f(0., d.y)) + sa(uv - vec2f(0., d.y))) * .25; let x = enc(o.rgb); let k = clamp(x - enc(b.rgb), vec3f(-.08), vec3f(.08)); return vec4f(dec(max(x + k * P(0) * 1.6, vec3f(0.))), o.a); }


/* ---- Second shelf ---- */
@fragment fn fluted(@builtin(position) p: vec4f) -> @location(0) vec4f { // ribbed glass
  let r = radians(P(2)); let d = vec2f(cos(r), -sin(r)); let q = (uvof(p) - .5) * asp(); let k = P(1) * fall(P(3)); let x = dot(q, d) * P(0); let f = fract(x) - .5; var s = vec4f(0.); let j = ign(p.xy);
  for (var i = 0; i < 10; i++) { let g = f + ((f32(i) + j) / 10. - .5) * .22; s += sa((q + d * (g * g * g * 5. + g * .8) * k * 3.4 / P(0)) / asp() + .5); } s /= 10.; return vec4f(s.rgb * (1. + k * .32 * sin(f * TAU * .5 + .4)) , s.a);
}
// Round corners. p: radius in clip heights, clip aspect
@fragment fn card(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let c = textureSampleLevel(A, cl, uvof(p), 0.); let h = vec2f(P(1), 1.) * .5; let r = min(P(0), .5 * min(P(1), 1.)); let q = abs((uvof(p) - .5) * vec2f(P(1), 1.)) - h + r; let d = length(max(q, vec2f(0.))) + min(max(q.x, q.y), 0.) - r; return c * clamp(.5 - d * u.res.y, 0., 1.);
}
// A soft shadow under whatever is opaque
@fragment fn drop(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let c = textureSampleLevel(A, cl, uv, 0.); if (c.a > .999) { return c; } var a = 0.; var n = 0.; let j = ign(p.xy) * 6.283;
  for (var i = 0; i < 40; i++) { let r = sqrt((f32(i) + .5) / 40.); let t = f32(i) * GA + j; let w = exp(-2.2 * r * r); a += w * sl(uv - vec2f(0., .028) - vec2f(cos(t), sin(t)) * r * .095 / asp(), log2(u.res.y / 90.)).a; n += w; }
  let s = clamp(a / n * P(0), 0., 1.); return vec4f(c.rgb, c.a + (1. - c.a) * s);
}
// The watermark. A: the mark on its own, B: the picture. p: tiled, angle, opacity, from a picture, centre, half size, gap, mip level, drift
@fragment fn mark(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let d = textureSampleLevel(B, cl, uvof(p), 0.); var q = (uvof(p) - .5) * asp(); let h = vec2f(P(6), P(7)); let r = radians(P(1));
  if (P(0) > .5) { q = rot(r) * q + vec2f(P(10), 0.); let c = 2. * h + vec2f(P(8), P(8) * .8); let row = floor(q.y / c.y + .5); q.x += abs(row % 2.) * .5 * c.x; q = q - c * floor(q / c + .5); } else { q = rot(r) * (q - vec2f(P(4), P(5))); }
  let e = abs(q) - h - select(.0, .004, P(3) < .5); if (e.x > 0. || e.y > 0.) { return d; } let uv = select(q / asp() + .5, q / (2. * h) + .5, P(3) > .5); let m = textureSampleLevel(A, cl, uv, P(9)) * P(2); return m + d * (1. - m.a);
}
fn bayer(p: vec2i) -> f32 { var v = 0; var x = p.x ^ p.y; var y = p.y; for (var i = 0; i < 3; i++) { v = v | ((((x >> u32(i)) & 1) << u32(5 - 2 * i)) | (((y >> u32(i)) & 1) << u32(4 - 2 * i))); } return (f32(v) + .5) / 64.; }
@fragment fn dither(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let s = max(round(P(0) * u.res.y / 1080.), 1.); let c = floor(p.xy / s); let o = sl((c + .5) * s / u.res, log2(max(s, 1.))); let n = max(floor(P(1)), 1.); let l = clamp((luma(enc(plain(o))) - .5) * 1.25 + .5, 0., 1.) * n; let v = clamp(floor(l + bayer(vec2i(c) & vec2i(7))) / n, 0., 1.); return vec4f(mix(sa(uvof(p)).rgb, mix(u.c[0].rgb, u.c[1].rgb, v) * o.a, P(2)), o.a);
}
@fragment fn ascii(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let s = max(P(0) * u.res.y, 5.); let c = floor(p.xy / s); let o = sl((c + .5) * s / u.res, log2(s) - .5); let g = enc(plain(o)); let l = luma(g); var ch = array<i32, 9>(0, 4096, 65600, 332772, 15255086, 23385164, 15252014, 13199452, 11512810); let n = ch[clamp(i32(l * 10. - .4), 0, 8)];
  let q = floor((fract(p.xy / s) - .5) * vec2f(-8., 8.) + 2.5); var on = 0.; if (q.x >= 0. && q.x <= 4. && q.y >= 0. && q.y <= 4.) { on = f32((n >> u32(q.x + 5. * q.y)) & 1); } let col = mix(u.c[0].rgb * (.35 + .9 * l), dec(g) * 1.5 + .04, P(2)); return vec4f(mix(sa(uvof(p)).rgb, (col * on + dec(g) * .05) * o.a, P(1)), o.a);
}
@fragment fn thermal(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sl(uvof(p), 1.); let x = clamp(luma(enc(plain(o))) * .94, 0., 1.); var c = mix(vec3f(.02, .0, .12), vec3f(.35, .0, .62), smoothstep(0., .25, x)); c = mix(c, vec3f(.92, .08, .25), smoothstep(.22, .48, x)); c = mix(c, vec3f(1., .55, .05), smoothstep(.45, .7, x)); c = mix(c, vec3f(1., 1., .72), smoothstep(.7, .97, x)); return vec4f(mix(o.rgb, dec(c) * o.a, P(0)), o.a); }
@fragment fn sheen(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let o = sa(uv); let r = radians(P(0)); let q = (uv - .5) * asp(); let x = dot(q, vec2f(cos(r), -sin(r))); let e = clamp(u.t / max(u.dur, .01), 0., 1.); let c = mix(-1.5, 1.5, e * e * (3. - 2. * e)); let d = (x - c) / P(1); let g = exp(-d * d) + .45 * exp(-pow((x - c + P(1) * 1.9) / (P(1) * .28), 2.)); return vec4f(o.rgb * (1. + g * P(2) * 2.4) + u.c[0].rgb * g * P(2) * .10 * o.a, o.a); }
fn flakes(uv: vec2f, amount: f32, size: f32, speed: f32, wind: f32, near: f32) -> f32 {
  var g = 0.; for (var L = 0; L < 6; L++) { let f = f32(L); let sc = mix(3., 15., f / 5.); let t = u.t * speed; var q = uv * asp() * sc; q.y -= t * (1.5 + 1.1 * h1(f)) * mix(1.8, 2.4, f / 5.); q.x -= t * wind * (1.6 + .3 * f) + .35 * sin(t * .9 + f * 2.); let c = floor(q);
    for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let i = c + vec2f(f32(x), f32(y)); let h = h22(i + f * 31.); if (h2(i + f * 7. + 3.) > amount * .75) { continue; } let ct = i + .5 + (h - .5) * .8 + vec2f(.16 * sin(t * 1.7 + h.x * 9.), 0.); let r = (.05 + .11 * h.y * h.y) * size; let so = mix(near, .25, f / 5.); g += smoothstep(r, r * (1. - so), distance(q, ct)) * mix(.42, .95, f / 5.) * (.4 + .6 * h.x); } } } return min(g, 1.2);
}
@fragment fn snow(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let o = sa(uv); let g = flakes(uv, P(0), P(1), P(2), P(3), .95) * smoothstep(0., .35, min(u.t, u.dur - u.t)); return vec4f(mix(o.rgb, u.c[0].rgb * o.a, clamp(g, 0., 1.) * .92), o.a); }
@fragment fn dust(@builtin(position) p: vec4f) -> @location(0) vec4f { // specks drifting through a beam, some far out of focus
  let uv = uvof(p); let o = sa(uv); var g = 0.; for (var L = 0; L < 5; L++) { let f = f32(L); let sc = 2.4 + f * 1.9; let t = u.t * P(2) * .22; let q = uv * asp() * sc + vec2f(t * (1. + f * .3) + .5 * sin(t * 1.3 + f), t * .5 * sin(f * 2.) + .3 * cos(t + f)); let c = floor(q); for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let i = c + vec2f(f32(x), f32(y)); let h = h22(i + f * 17.); if (h.y > P(0)) { continue; } let r = P(1) * (.010 + .11 * pow(h2(i + 5. + f), 5.)); let d = distance(q, i + .5 + (h - .5) * .9); let tw = .5 + .5 * sin(u.t * (1. + 3. * h.x) + h.y * 20.); g += smoothstep(r, r * .72, d) * tw * min(.012 / r, 1.); } } }
  return vec4f(o.rgb + u.c[0].rgb * g * .8 * o.a * smoothstep(0., .4, min(u.t, u.dur - u.t)), o.a);
}
@fragment fn clones(@builtin(position) p: vec4f) -> @location(0) vec4f { let n = max(round(P(0)), 1.); let e = 1. - exp(-P(2) * u.t); let z = mix(1., n, select(e, 1., P(2) < .01)); let q = (uvof(p) - .5) * z + .5; let i = floor(q); var f = q - i; if (P(1) > .5) { f = select(f, 1. - f, abs(i % 2.) > vec2f(.5)); } return sl(f, log2(z)); }
@fragment fn panels(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let n = max(round(P(0)), 2.); let x = uv.x * n + (uv.y - .5) * P(3); let i = floor(x); let f = x - i; let h = h22(vec2f(i, 4.)); let e = 1. - exp(-(u.t - i * .045) * 9.); let k = clamp(e, 0., 1.); let z = 1. - P(1) * (.35 + .5 * h.x) * k; let v = (uv - .5) * z + .5 + vec2f(0., (h.y - .5) * P(1) * .6 * k); let c = sa(v); let w = fwidth(x); let g = P(2) * .5 * n; let m = smoothstep(g, g + w, min(f, 1. - f)); return vec4f(c.rgb * mix(.0, 1., m), c.a);
}
@fragment fn holo(@builtin(position) p: vec4f) -> @location(0) vec4f {
  var uv = uvof(p); let fr = floor(u.t * 24.); let bl = step(.93, h1(fr)) * (h2(vec2f(floor(uv.y * 24.), fr)) - .5) * .06; uv.x += bl; let o = sa(uv); let l = luma(enc(plain(o))); let e = smoothstep(.05, .5, length(sob(uv, 1.4))); let ln = .72 + .28 * sin(uv.y * u.res.y * TAU / max(4. * u.res.y / 1080., 3.)); let roll = .85 + .5 * exp(-pow((fract(uv.y - u.t * .22) - .5) * 9., 2.)); let c = u.c[0].rgb * (l * l * 1.0 + e * 1.8 + .02) * ln * roll * (.93 + .07 * h1(fr + 3.)); return vec4f(mix(o.rgb, c * o.a, P(0)), o.a);
}
@fragment fn star(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); var s = vec3f(0.); let t = P(0) * P(0); let n = i32(round(P(3))); let j = ign(p.xy);
  for (var k = 0; k < n; k++) { let a = radians(P(4)) + f32(k) * TAU / f32(n); let d = vec2f(cos(a), sin(a)) / asp() * P(1) * .32; for (var i = 0; i < 26; i++) { let f = (f32(i) + j) / 26.; let x = sl(uv + d * f, 1.6).rgb; s += x * smoothstep(t, t + .3, luma(x)) * exp(-4.2 * f) * mix(vec3f(1.), vec3f(1. - f * .6, .85, .7 + f), .7); } }
  return vec4f(o.rgb + s * u.c[0].rgb * P(2) * .085 * fall(P(5)), o.a);
}
@fragment fn prism(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let q = (uvof(p) - .5) * asp(); let n = i32(round(P(1))); let r = P(0) * fall(P(3)) * .34; var s = sa(uvof(p)) * .55; var w = vec3f(.55); let keep = smoothstep(.12, .6, length(q)); for (var i = 0; i < n; i++) { let a = f32(i) * TAU / f32(n) + u.t * P(2); let h = .55 + .55 * cos(TAU * (f32(i) / f32(n)) + vec3f(0., 2.1, 4.2)); let c = sa((q + vec2f(cos(a), sin(a)) * r * (.4 + keep)) / asp() + .5); s += vec4f(c.rgb * h, c.a) / f32(n) * 1.3; w += h / f32(n) * 1.3; }
  let c = vec4f(s.rgb / w, 1.); let o = sa(uvof(p)); return vec4f(mix(o.rgb, c.rgb, .35 + .65 * keep), o.a);
}
@fragment fn wavewarp(@builtin(position) p: vec4f) -> @location(0) vec4f { let r = radians(P(3)); let d = vec2f(cos(r), -sin(r)); let q = (uvof(p) - .5) * asp(); let k = P(0) * fall(P(4)) * .09; let x = dot(q, d); let n = vec2f(-d.y, d.x); let w = sin(x * P(1) * TAU + u.t * P(2) * TAU) + .35 * sin(x * P(1) * 2.3 * TAU - u.t * P(2) * 1.6 * TAU); return sa((q + n * w * k) / asp() + .5); }
@fragment fn zoomrgb(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = uvof(p) - .5; let k = P(0) * fall(P(1)); var s = vec4f(0.); var w = vec3f(0.); let j = ign(p.xy); for (var i = 0; i < 30; i++) { let x = (f32(i) + j) / 30.; let c = hot(sa(q * (1. - k * .55 * x) + .5)); let g = vec3f(smoothstep(.75, .0, x), max(0., 1. - abs(x - .5) * 2.4), smoothstep(.25, 1., x)); s += vec4f(c.rgb * g, c.a / 30.); w += g; } return cool(vec4f(s.rgb / w, s.a)); }
@fragment fn frost(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let q = uv * asp(); let k = P(0) * fall(P(2)); var s = vec4f(0.); for (var i = 0; i < 14; i++) { let z = h22(floor(p.xy / max(P(1) * u.res.y / 1080., 1.)) + f32(i) * 13.7) - .5; let b = vec2f(vn(q * 26. + 3.), vn(q * 26. + 40.)) - .5; s += sl(uv + (z * .055 + b * .03) * k / asp(), 1.); } return s / 14.; }
fn bolt(q: vec2f, sd: f32, w: f32) -> f32 { let y = q.y; let x = .55 * (fbm(vec2f(y * 1.6 + sd, sd * 3.)) - .5) + .20 * (fbm(vec2f(y * 7. + sd * 2., sd)) - .5) + .05 * (vn(vec2f(y * 44., sd)) - .5); return w / max(abs(q.x - x), w * .16); }
@fragment fn lightning(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); let q = (uv - .5) * asp(); let k = floor(u.t * 9.); let ph = fract(u.t * 9.); let on = select(step(.35, h1(k * 3.3 + P(1))), 1., k < 1.); let e = P(0) * fall(P(2)) * on * exp(-ph * 2.); let sd = P(1) * 7.3 + k * 2.7; let off = (h1(sd) - .5) * .8; var g = bolt(q - vec2f(off, 0.), sd, .0030); g += .5 * bolt(rot(.38) * (q - vec2f(off + .05, -.18)), sd + 9., .0016) * step(-.18, q.y) + .4 * bolt(rot(-.45) * (q - vec2f(off - .02, .02)), sd + 21., .0013) * step(.02, q.y);
  return vec4f(o.rgb * (1. + e * .9) + (u.c[0].rgb * min(g, 7.) * .55 + vec3f(min(g * g * .16, 5.))) * e * o.a, o.a);
}
@fragment fn crack(@builtin(position) p: vec4f) -> @location(0) vec4f { // panes of a struck window, each bending the picture its own way
  let uv = uvof(p); let q = (uv - .5) * asp() - vec2f(P(2), -P(3)) * .5; let r = length(q); let a = atan2(q.y, q.x); let grow = smoothstep(0., .07, u.t) * 1.6; let k = P(0) * fall(P(4)); let g = vec2f(a / TAU * P(1), log2(r * 6. + .35) * 2.1); let c = floor(g); var b1 = 9.; var b2 = 9.; var id = vec2f(0.);
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { var i = c + vec2f(f32(x), f32(y)); let w = vec2f((i.x + P(1) * 4.) % P(1), i.y); let pt = i + .5 + (h22(w + 2.) - .5) * .95; let d = distance(g, pt); if (d < b1) { b2 = b1; b1 = d; id = w; } else { b2 = min(b2, d); } } }
  let live = step(r, grow) ; let h = h22(id + 9.) - .5; let c0 = sa(uv + h * .085 * k * live / asp()); let ed = b2 - b1; let w = .02 + .01 / max(r * 3., .2); let ln = smoothstep(w, 0., ed) * live; let sh = smoothstep(w * 5., 0., ed) * live; return vec4f(c0.rgb * (1. + h.x * .55 * k * live) * (1. - sh * .28 * k) + vec3f(.85, .93, 1.) * ln * .62 * min(k * 1.5, 1.) * c0.a, c0.a);
}
@fragment fn hurt(@builtin(position) p: vec4f) -> @location(0) vec4f { let o = sa(uvof(p)); let q = (uvof(p) - .5) * mix(vec2f(1.), asp(), .35); let b = 60. / max(P(1), 1.); let x = fract(u.t / b) * b; let e = select(.35 + .65 * exp(-4.5 * x), 1., P(1) < 1.) * fall(P(2)); let k = smoothstep(.32, .86, length(q) + .10 * (fbm(q * 5. + u.t * .3) - .5)) * P(0) * e; let l = luma(o.rgb); return vec4f(mix(o.rgb, u.c[0].rgb * (l * 1.6 + .16) * o.a, clamp(k, 0., 1.)), o.a); }
@fragment fn wash(@builtin(position) p: vec4f) -> @location(0) vec4f { let uv = uvof(p); let o = sa(uv); let q = uv * asp(); let t = u.t * P(1) * .25; let a = fbm(q * .75 + vec2f(t, -t * .6)); let b = fbm(q * .75 + vec2f(-t * .7, t) + 6.); let c = mix(mix(u.c[0].rgb, u.c[1].rgb, smoothstep(.28, .72, a)), u.c[2].rgb, smoothstep(.42, .72, b)); let g = enc(plain(o)); let e = enc(c); let s = select(1. - 2. * (1. - g) * (1. - e), 2. * g * e, g < vec3f(.5)); return vec4f(mix(o.rgb, dec(mix(g, s, .85)) * o.a + c * .06 * o.a, P(0)), o.a); }
@fragment fn slash(@builtin(position) p: vec4f) -> @location(0) vec4f { // one clean cut: a line flashes, then the halves slip
  let q = (uvof(p) - .5) * asp(); let r = radians(P(0)); let d = vec2f(cos(r), -sin(r)); let n = vec2f(-d.y, d.x); let s = dot(q, n); let sg = select(-1., 1., s > 0.); let t0 = .07; let e = smoothstep(t0, t0 + .12, u.t) * exp(-max(u.t - t0 - .12, 0.) * P(2)); let c = sa((q - d * sg * P(1) * e * .5 - n * sg * P(1) * e * .06) / asp() + .5); let gap = P(1) * e * .06; let inside = smoothstep(gap, gap - .002, abs(s)) * step(.001, gap); let run = smoothstep(-1.2, 1.2, dot(q, d)) ; let fl = exp(-pow(max(u.t - run * .06, 0.) * 11., 1.3)) * step(run * .06, u.t); let w = .0045 * (1. + 2. * fl); return vec4f(c.rgb * (1. - inside) + (u.c[0].rgb * exp(-abs(s) / (w * 5.)) * 1.4 + vec3f(3.) * smoothstep(w, w * .3, abs(s))) * fl * c.a, c.a);
}

// Linear light to display, with noise finer than one code value so gradients never band. n: number of code values.
// Pictures for the inside of letters. c[0] is the light colour, c[1] the deep one.
fn sobl(uv: vec2f, r: f32, lod: f32) -> f32 { let d = r / vec2f(1080. * u.aspect, 1080.); var g = vec2f(0.); for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { if (x == 0 && y == 0) { continue; } let v = vec2f(f32(x), f32(y)); g += v * luma(enc(min(sl(uv + v * d, lod).rgb, vec3f(1.)))) / dot(v, v); } } return length(g) * .5; }
fn ridge(p: vec2f) -> f32 { return 1. - abs(2. * fbm(p) - 1.); }
@fragment fn inlay(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let k = i32(P(0)); let q = (uv - .5) * asp(); let hi = u.c[0].rgb; let lo = u.c[1].rgb; let t = u.t; var c = lo;
  switch k {
    case 0: { let o = sl(uv, 1.).rgb; let l = luma(enc(min(o, vec3f(1.)))); let e = smoothstep(.055, .46, sobl(uv, 2.2, 1.3)); let w = smoothstep(.03, .50, sobl(uv, 9., 3.2)); let v = sl(uv, 4.).rgb; let deep = lo * (.30 + .55 * luma(enc(min(v, vec3f(1.))))) + v * .035; c = deep + hi * (e * 1.15 + w * .42 + l * l * .05) + vec3f(e * e * .60); }
    case 1: { let j = (vec2f(vn(uv * asp() * 14.), vn(uv * asp() * 14. + 7.)) - .5) * .03; let o = sl(uv + j, 4.4).rgb; let l = luma(o); let y = enc(vec3f(l)).x; c = mix(vec3f(l), o, 1.35) * .62 + dec(vec3f(.46 + .30 * y)) * mix(vec3f(1.), hi, .5) * .85; }
    case 2: { let o = enc(min(sl(uv, 0.).rgb, vec3f(1.))); c = dec(1. - o); let l = luma(c); c = mix(vec3f(l), c, .55) * mix(vec3f(1.), hi / max(luma(hi), .05), .55); }
    case 3: { var w = q * 5.; var a = 0.; for (var i = 0; i < 3; i++) { let f = f32(i); w += vec2f(sin(w.y * 1.1 + t * 1.3 + f), cos(w.x * 1.2 - t * 1.1 + f * 2.)) * .75; a += pow(ridge(w * (.55 + .22 * f) + t * .12), 16.) * .55; } let d = vn(q * 2.2 + t * .25); c = lo * (.35 + .75 * d) + hi * (a * .85 + .10 * d) + vec3f(a * a * .22); }
    case 4: { let w = vec2f(fbm(q * 2.2 + t * .16), fbm(q * 2.2 + 9. - t * .13)); let n = fbm(q * 2.4 + w * 2.6 + vec2f(0., t * .22)); c = mix(lo * .5, hi, smoothstep(.32, .74, n)); }
    case 5: { let w = q * vec2f(4.2, 2.6) + vec2f(0., t * 1.7); let n = fbm(w + vec2f(fbm(w * 1.5 + t), fbm(w * 1.5 - t + 4.)) * 1.5); let x = clamp((n - .27) * 1.75 + q.y * .9, 0., 1.); c = mix(mix(lo * smoothstep(.0, .40, x) * .8, hi * .92, smoothstep(.32, .70, x)), vec3f(1., .56, .07), smoothstep(.60, .98, x)); }
    case 6: { let n = fbm(q * 2.6 + fbm(q * 3. + t * .05) + 3.); c = lo * (.35 + n) + hi * pow(n, 3.) * 1.1; for (var i = 0; i < 3; i++) { let f = f32(i); let g = q * (26. + 17. * f) + vec2f(t * (.25 + .2 * f), f * 7.); let id = floor(g); let h = h22(id + f * 13.); let d = length(fract(g) - .2 - .6 * h); c += vec3f(1.) * smoothstep(.13, .0, d) * step(.80, h2(id + f * 5.)) * (.5 + .5 * sin(t * 5. + h.x * 40.)) * 1.6; } }
    case 7: { var a = 0.; for (var i = 0; i < 3; i++) { let f = f32(i); let w = q * (2.2 + f * 1.4) + vec2f(t * (.35 - .2 * f), f * 5. - t * .5); let e = abs(fbm(w + .55 * fbm(w * 2.5 + t * 1.4)) - .5); a += (exp(-e * 95.) + .22 * exp(-e * 22.)) * (1. - .22 * f); } let fl = .70 + .30 * step(.35, h1(floor(t * 14.))); c = lo * (.6 + .7 * vn(q * 2.)) + (hi * a * 1.05 + vec3f(pow(a, 3.) * .45)) * fl; }
    default: { var w = q * 3.2; for (var i = 1; i < 5; i++) { let f = f32(i); w += vec2f(sin(w.y * 1.7 * f + t * .7), cos(w.x * 1.5 * f + t * .6)) * .42 / f; } let x = .5 + .5 * sin((w.x + w.y) * 2.6); c = mix(lo, hi * .62, smoothstep(.1, .95, x)) + vec3f(pow(x, 10.) * .75) + hi * .22 * pow(1. - x, 8.); }
  }
  return vec4f(max(c, vec3f(0.)), 1.);
}
// Before a kill: the picture drains away over the length of the clip.
@fragment fn drain(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); let x = clamp((u.t + .5 / 60.) / max(u.dur, .01), 0., 1.); let k = pow(x, max(P(3), .05)); var c = plain(o); let g = clamp(k * 1.5, 0., 1.) * P(1); c = mix(c, vec3f(luma(c)), g);
  let n = P(2) * smoothstep(0., .22, x); if (n > .001) { let s = sob(uv, 1.4); let e = max(smoothstep(.05, .34, sobl(uv, 1.7, .7)), .45 * smoothstep(.03, .25, sobl(uv, 5., 2.4))); let tone = mix(u.c[0].rgb, u.c[1].rgb, smoothstep(.25, .85, uv.y + .25 * s.y)); c = mix(c, c * vec3f(.16, .17, .22) + tone * e * 2.3, n); }
  let dark = smoothstep(.0, 1., k); c *= mix(1., pow(1. - dark, 1.6), P(0)); return vec4f(c * o.a, o.a);
}
// The whole spectrum, laid over the picture in slanted bands. It keeps the light and dark of what is under it.
fn spectrum(h: f32) -> vec3f { let c = .5 + .5 * cos(TAU * (h + vec3f(0., .33, .67))); return pow(c, vec3f(1.7)) * 1.25; }
@fragment fn rainbow(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); var c = plain(o); let q = (uv - .5) * asp(); let a = radians(P(4)); let f = fall(P(5)); let l = luma(c); let h = dot(q, vec2f(cos(a), -sin(a))) * P(3) + u.t * P(2) - luma(enc(min(c, vec3f(1.)))) * .18; let s = spectrum(h);
  let n = P(1) * f; if (n > .001) { let e = max(smoothstep(.05, .34, sobl(uv, 1.7, .7)), .45 * smoothstep(.03, .25, sobl(uv, 5., 2.4))); c = mix(c, c * .14 + s * e * 2.0, n); }
  let t = P(0) * f; let k = s / max(luma(s), .12); c = mix(c, k * (l * .85 + .02) + s * .05, t); return vec4f(max(c, vec3f(0.)) * o.a, o.a);
}
// On the kill: the exposure is thrown wide open and slowly closes again. No shake, nothing on top.
@fragment fn blast(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let uv = uvof(p); let o = sa(uv); let x = clamp(u.t / max(P(3), .02), 0., 1.); let f = pow(1. - x, 2.4); let first = exp(-u.t * 26.); var c = plain(o) * exp2(P(0) * f + P(0) * .42 * first); var g = enc(min(c, vec3f(6.))); g = max((g - .46) * (1. + P(2) * f) + .46, vec3f(0.)); let l = luma(g); let mx = max(g.r, max(g.g, g.b)); let mn = min(g.r, min(g.g, g.b)); let room = 1. - smoothstep(.35, 1., mx - mn); g = max(mix(vec3f(l), g, 1. + P(1) * f * (.25 + .75 * room)), vec3f(0.)); return vec4f(dec(min(g, vec3f(1.5))) * o.a, o.a);
}
@fragment fn present(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let s = textureSampleLevel(A, cl, uvof(p), 0.); var c = max(s.rgb, vec3f(0.)); let m = max(c.r, max(c.g, c.b)); if (m > 1.) { c = mix(c / m, vec3f(1.), 1. - pow(m, -.7)); }
  let a = h2(p.xy + u.frame * 5.3); let b = h2(p.xy + 71. + u.frame * 3.1); return vec4f(enc(c) + (a - b) / u.n, select(s.a, 1., P(0) < .5));
}
@fragment fn share(@builtin(position) p: vec4f) -> @location(0) vec4f { return textureSampleLevel(A, cl, uvof(p), 0.) * P(0); }
