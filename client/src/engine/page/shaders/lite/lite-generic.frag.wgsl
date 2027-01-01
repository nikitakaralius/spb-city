in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vM: i32;
out O: vec4f;
#ifdef LM
in vO: f32;
#endif
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  let m = vM;
#ifdef LM
  if (m == 32) { discard; return; }
#else
  if (m == 31 || m == 25 || m == 35) { discard; return; }
#endif
  if (m == 10) {
    if (vK.a < 0.99 && dot(vN, uCam - vP) < 0.0) { discard; return; }
    let s = select(0.3, 0.15, vK.a < 0.99 && vK.a < 0.25);
    if (abs(fract(vT.x / s) - 0.5) * s > 0.03 && abs(fract(vT.y / 0.8 + 0.1) - 0.5) * 0.8 > 0.035) { discard; return; }
  }
  let N = normalize(vN);
  var c = lin(vK.rgb);
  var a = vec3f(0);
  let h = vP.y;
#ifdef LM
  if (m == 23 || m == 35) {
    c = mix(c * 0.75, vec3f(0.14, 0.23, 0.19), 0.27) * 0.72;
  } else if (m == 1) {
    c = vec3f(0.18);
  } else if (m == 2) {
    c *= 0.72;
  } else if (m == 4) {
    c *= 0.4;
  } else if (m == 3 || m == 15) { c *= 0.92; }
#else
  if (m == 0 || m == 1 || m == 12) {
    c = vec3f(0.13);
  } else if (m == 2) {
    c *= 0.5;
  } else if (m == 3) {
    c *= 0.46;
  } else if (m == 4) {
    c *= 0.36;
  } else if (m == 8) {
    c = vec3f(0.07, 0.075, 0.035);
  } else if (m == 24) {
    c = vec3f(0.3);
  } else if (m == 34) {
    a = c * uNight * 0.4;
  } else if (m == 23) { c *= 0.8; }
#endif
  if (m == 11) {
    c = vec3f(0.62, 0.31, 0.06);
    a = c * mix(uAmbB, uHr2, 0.6) * 0.9;
  } else if (m == 18) {
    c = vec3f(0.03);
    a = mix(uAmbB, uHr2, 0.5) * (0.06 + 0.5 * pow(1.0 - abs(dot(N, normalize(uCam - vP))), 4.0))
      + vec3f(1.0, 0.75, 0.45) * uNight * 0.12;
  } else if (m == 19) { a = c * 4.5 * uNight; }
  if (uWinter > 0.0 && N.y > 0.6 && m != 11) { c = mix(c, vec3f(0.8, 0.85, 0.93), uWinter * 0.9); }
  c *= 1.0 - 0.2 * uWet;
#ifdef LM
  a += c * uNight * uNight * vec3f(1.0, 0.73, 0.42) * (0.7 * exp(-max(h, 0.0) * 0.045) + 0.14 + 0.4 * smoothstep(24.0, 55.0, h));
  c *= 0.35 + 0.65 * clamp(vO, 0.0, 1.0);
#endif
  O = vec4f(l1(c, N, 1.0) + a, 1);
}
