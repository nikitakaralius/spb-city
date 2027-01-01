#include "../common/common-uniforms.wgsl"
#include "../common/common-lib.wgsl"
in vU: vec2f;
out O: vec4f;
uniform uIV: mat4x4f;
uniform uFd: vec3f;
uniform uLm: array<vec4f, NLM>;
uniform uLn_: i32;
#include "./depth-read.wgsl"

fn vis(P: vec3f) -> f32 {
  var q = (uM1 * vec4f(P, 1)).xyz;
  if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.49 && q.z < 1.0) {
    return textureSampleCompare(uS1, uS1Sampler, q.xy, q.z);
  }
  q = (uM2 * vec4f(P, 1)).xyz;
  if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.49 && q.z < 1.0) {
    return textureSampleCompare(uS2, uS2Sampler, q.xy, q.z);
  }
  return 1.0;
}

fn main() {
  let d = z(vU);
  let a = uIV * vec4f(vU * 2.0 - 1.0, 1, 1);
  let v = normalize(a.xyz / a.w - uCam);
  let D0 = d / max(dot(v, uFd), 0.05);
  let D = min(D0, STL);
  let r = pgn(fragCoord.xy + 5.588238 * cycle(uFr, 16.0));
  var s = 0.0;
  var l = 0.0;
  var pt = 0.0;
  var fu = 0.0;
  if (uNight < 0.9 || uSun.y > 0.0) {
    for (var i = 0; i < STN; i++) {
      var t = (f32(i) + r) / f32(STN);
      t = D * t * t;
      let dt = t - pt;
      pt = t;
      let p = uCam + v * t;
      let w = dt * exp(-max(p.y, 0.0) * 0.012 - t * 0.0035);
      fu += w;
      s += vis(p) * w;
    }
  }
  for (var i = 0; i < uLn_; i++) {
    let L = uLm[i].xyz - uCam;
    let b = dot(L, v);
    if (b < -4.5) { continue; }
    let h2_ = dot(L, L) - b * b;
    if (h2_ > 20.0) { continue; }
    let h = sqrt(h2_ + 0.02);
    let k = 1.0 - h2_ / 20.0;
    l += (atan((D0 - b) / h) + atan(b / h)) / h * k * k * k * uLm[i].w;
  }
  O = vec4f(s, l, min(d, 3.0e4), fu);
}
