in vP: vec3f;
in vN: vec3f;
in vL: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: f32;
flat in vA: vec4f;
out O: vec4f;
const PC = array<vec3f, 8>(
  vec3f(0.56),
  vec3f(0.012),
  vec3f(0.36, 0.37, 0.385),
  vec3f(0.58),
  vec3f(0.1, 0.105, 0.115),
  vec3f(0.235, 0.014, 0.014),
  vec3f(0.022, 0.045, 0.115),
  vec3f(0.2)
);
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  let N = normalize(vN);
  let V = normalize(uCam - vP);
  var c = vK.rgb;
  var a = vec3f(0);
  let w = vK.w;
  let F = pow(1.0 - max(dot(N, V), 0.0), 4.0);
  var r = 0.0;
  let n = uNight > 0.2;
  if (w < 0.2) {
    c *= select(PC[i32(vS * 8.2) % 8], vec3f(0.86, 0.52, 0.02), vS > 0.965);
    c *= mix(1.0, 0.3, smoothstep(0.9, 0.2, vL.y));
    r = 0.06 + 0.6 * F;
  } else if (abs(w - 0.3) < 0.01) {
    c = vec3f(0.03);
    r = 0.1 + 0.8 * F;
  } else if (abs(w - 0.52) < 0.004) {
    c = vec3f(0.022);
  } else if (abs(w - 0.53) < 0.005) {
    c = vec3f(0.2);
  } else if (w > 0.5 && w < 0.6) {
    c = vec3f(select(0.04, 0.6, w < 0.57 && w > 0.555));
  } else if (abs(w - 0.93) < 0.004) {
    c = vec3f(0.3);
    if (n) { a = vec3f(6.0, 5.0, 3.8); }
  } else if (abs(w - 0.96) < 0.004) {
    c = vec3f(0.25, 0.008, 0.007);
    if (n) { a = vec3f(1.1, 0.03, 0.02); }
  } else if (w > 0.6 && vA.z > 0.5) { a = c * select(0.4, 3.0, n); }
  O = vec4f(l1(c, N, 1.0) + a + mix(uAmbB, uHr2, smoothstep(-0.1, 0.3, reflect(-V, N).y)) * r * 0.8, 1);
}
