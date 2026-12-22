// Decoded video planes to linear light. k: matrix (0 = 709, 1 = 601), full range, code scale, mode (0 yuv, 1 rgba); w: share of the frame
struct Y { k: vec4f, w: vec4f }
@group(0) @binding(0) var<uniform> y: Y;
@group(0) @binding(1) var sm: sampler;
@group(0) @binding(2) var py: texture_2d<f32>;
@group(0) @binding(3) var pu: texture_2d<f32>;
@group(0) @binding(4) var pv: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4. - 1., 0., 1.); }
fn dec(x: vec3f) -> vec3f { return select(pow((max(x, vec3f(0.)) + .055) / 1.055, vec3f(2.4)), x / 12.92, x < vec3f(.04045)); }
@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let l = textureLoad(py, vec2i(p.xy), 0); if (y.k.w > .5) { return vec4f(dec(l.rgb) * l.a, l.a) * y.w.x; }
  let uv = (p.xy + vec2f(.5, 0.)) / vec2f(textureDimensions(py)); // chroma sits on the left of each pair
  var c = vec3f(l.r, textureSampleLevel(pu, sm, uv, 0.).r, textureSampleLevel(pv, sm, uv, 0.).r) * y.k.z; 
  if (y.k.y > .5) { c -= vec3f(0., 128. / 255., 128. / 255.); } else { c = (c - vec3f(16., 128., 128.) / 255.) * vec3f(255. / 219., 255. / 224., 255. / 224.); }
  var r: vec3f; if (y.k.x > .5) { r = vec3f(c.x + 1.402 * c.z, c.x - .344136 * c.y - .714136 * c.z, c.x + 1.772 * c.y); } else { r = vec3f(c.x + 1.5748 * c.z, c.x - .187324 * c.y - .468124 * c.z, c.x + 1.8556 * c.y); }
  return vec4f(dec(clamp(r, vec3f(0.), vec3f(1.))), 1.) * y.w.x;
}
