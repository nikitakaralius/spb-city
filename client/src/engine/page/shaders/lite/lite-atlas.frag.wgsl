in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vG: f32;
out O: vec4f;
uniform uAt: texture_2d<f32>;
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  var c = vK.rgb;
  var N = normalize(vN);
  var a = vec3f(0);
  var w = vK.w;
  if (vT.x < -1.5) {
    w = 0.0;
  } else if (vT.x > -0.5) {
    let t = textureSample(uAt, uAtSampler, vT);
    if (t.a < 0.45) { discard; return; }
    c *= t.rgb * t.rgb;
  }
  if (dot(N, uCam - vP) < 0.0) { N = -N; }
  if (w > 0.6) {
    a = c * select(mix(0.35, 4.0, uNight), mix(1.4, 4.0, uNight), w > 0.85);
  } else if (w > 0.22 && w < 0.38) { c = vec3f(0.03); }
  O = vec4f(l1(c, N, select(1.0, 0.0, w > 0.85)) + a, select(1.0, 2.0 + vG, vG > 0.5));
}
