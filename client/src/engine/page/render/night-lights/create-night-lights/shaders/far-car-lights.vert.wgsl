#include "./light-dot-vertex-common.wgsl"
in aA: vec4f;
in aB: vec4f;
uniform uCd: f32;

fn main() {
  clipPosition = vec4f(2, 2, 2, 1);
  pointSize = 1.0;
  vC = vec3f(0);
  if (uNight < 0.05 || fract(aB.z * 91.7) > uCd) { return; }
  let m = vec3f(aA.x + aA.z * 0.5, 0, aA.y + aA.w * 0.5);
  let dc = distance(m.xz, uCam.xz);
  let a = smoothstep(330.0, 480.0, max(dc, uCam.y * 2.0));
  if (a <= 0.0 || dc > 16000.0) { return; }
  let t = fract(aB.z + uTime * aB.w);
  var p = vec3f(aA.x + aA.z * t, mix(aB.x, aB.y, t) + 0.8, aA.y + aA.w * t);
  let v = uCam - p;
  let d = length(v);
  let f = dot(v / d, normalize(vec3f(aA.z, 0.0, aA.w)));
  p.y += min(4.0, d * 0.0014);
  dot_(
    p,
    select(vec3f(1.0, 0.04, 0.02) * (1.6 + 4.0 * f * f), vec3f(1.0, 0.93, 0.78) * (2.0 + 7.0 * f * f), f > 0.0) * a * uNight,
    1.1,
    1300.0
  );
}
