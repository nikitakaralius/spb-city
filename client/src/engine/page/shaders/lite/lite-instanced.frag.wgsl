in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
flat in vS: f32;
out O: vec4f;
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  var N = normalize(vN);
  var c = vK.rgb;
  var a = vec3f(0);
  let w = vK.w;
  if (dot(N, uCam - vP) < 0.0) { N = -N; }
  if (abs(w - 0.23) < 0.01) {
    c = vec3f(floor(vS / 65536.0), floor(cycle(vS, 65536.0) / 256.0), cycle(vS, 256.0)) / 255.0;
    c *= c;
  } else if (abs(w - 0.66) < 0.015) {
    c = vec3f(0.35);
  } else if (w > 0.85) {
    a = c * 0.4;
    c = vec3f(0.02);
  } else if (w > 0.6 && w < 0.8) { a = c * mix(0.4, 9.0, uNight); }
  if (uWinter > 0.0 && N.y > 0.7 && w < 0.6) { c = mix(c, vec3f(0.8, 0.85, 0.93), uWinter * 0.8); }
  O = vec4f(l1(c, N, 1.0) + a, 1);
}
