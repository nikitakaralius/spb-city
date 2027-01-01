#include "./lamp-color.wgsl"
in position: vec2f;
in aP: vec2f;
in aL: vec4f;
uniform uVP: mat4x4f;
out vC: vec3f;
out vU: vec2f;
out vP: vec3f;
flat out vL: vec3f;

fn main() {
  clipPosition = vec4f(2, 2, 2, 1);
  vC = vec3f(0);
  vU = position;
  vL = vec3f(0);
  vP = vL;
  if (uNight < 0.05) { return; }
  let k = floor(aL.y * 255.0 + 0.5);
  vL = vec3f(aP.x, aL.x * 63.75, aP.y);
  let L = vL;
  var e = L.xz - uCam.xz;
  let d = length(e);
  let hc = uCam.y - uWl;
  let hl = L.y - uWl;
  if (d > 6000.0 || d < 4.0 || hc < 0.5) { return; }
  e /= d;
  let s = hc / (hc + hl) * d;
  let sp = 0.09 + 0.05 * smoothstep(0.0, 300.0, hc);
  let a0 = atan2(hc, s);
  let n = hc / tan(min(a0 + sp * 1.5, 1.5));
  let f = min(hc / tan(max(a0 - sp * 0.8, 0.004)), d * 0.985);
  let y = position.y * 0.5 + 0.5;
  let q = mix(n, f, y);
  let w = max(0.35 + q * 0.006, 1.6 * q / 900.0);
  vP = vec3f(uCam.x + e.x * q - e.y * w * position.x, uWl + 0.02, uCam.z + e.y * q + e.x * w * position.x);
  vC = lc(k, aL.z) * uNight * 1.7 * min(1.0, pow(220.0 / d, 0.8)) * mix(1.0, 0.07, smoothstep(12.0, 240.0, hc)) * 0.75 * (1.0
    - uWinter * 0.75);
  vU.y = (q - s) / select(f - s + 0.01, s - n + 0.01, q < s);
  let up = uVP * vec4f(vP.x, uWl + 0.5 + min(q * 0.004, 1.0), vP.z, 1);
  clipPosition = uVP * vec4f(vP, 1);
  clipPosition.z = up.z / up.w * clipPosition.w;
}
