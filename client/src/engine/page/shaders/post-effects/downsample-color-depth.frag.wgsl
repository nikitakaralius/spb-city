in vU: vec2f;
out O: vec4f;
uniform tC: texture_2d<f32>;
uniform uPx: vec2f;
#include "./depth-read.wgsl"

fn main() {
  var c: array<vec4f, 4>;
  var d: array<f32, 4>;
  var m = 1.0e9;
  for (var i = 0; i < 4; i++) {
    let u = vU + (vec2f(f32(i & 1), f32(i >> 1)) - 0.5) * 2.0 * uPx;
    d[i] = z(u);
    m = min(m, d[i]);
    c[i] = textureSampleLevel(tC, tCSampler, u, 0.0);
  }
  var s = vec3f(0);
  var w = 1.0e-4;
  for (var i = 0; i < 4; i++) {
    if (d[i] < m * 1.1 + 0.2) {
      var q = max(c[i].rgb, vec3f(0));
      q *= min(1.0, GMX / (max(q.r, max(q.g, q.b)) + 1.0e-4));
      s += q;
      w += 1.0;
    }
  }
  O = vec4f(select(s / w, vec3f(0), m > uNF.y * 0.6), min(m, 3.0e4));
}
