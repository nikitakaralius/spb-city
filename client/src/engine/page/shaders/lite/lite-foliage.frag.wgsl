#include "../../props/shaders/wind-gust.wgsl"
in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: vec4f;
out O: vec4f;
uniform uTa: texture_2d<f32>;
uniform uMs: f32;
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  if (vK.w > 1.5 || (vS.w < 1.0 && ign(fragCoord.xy) >= vS.w)) { discard; return; }
  var b = 0.12;
  var lf = 0.0;
  let cd = vK.w > 0.05;
  if (cd) {
    let x = textureSample(uTa, uTaSampler, vT);
    if (x.a < 0.4) { discard; return; }
    b = x.b / x.a;
    if (uWinter > 0.5 && vS.x != 4.0) { b += 0.2; }
  }
  var c = tcol(vS.x, vS.y, b, &lf);
  if (vS.z == 9.0 && b > 0.72 && uWinter < 0.5) {
    c = mix(vec3f(0.34, 0.16, 0.42), vec3f(0.65, 0.56, 0.7), (b - 0.7) * 3.0);
  }
  if (vS.z == 15.0 && b > 0.72) {
    let q = fract(vS.y * 13.0 + step(0.15, vK.w) * 0.31 + step(0.25, vK.w) * 0.4);
    var chosen: vec3f;
    if (q < 0.36) {
      chosen = vec3f(0.68, 0.2, 0.03);
    } else if (q < 0.52) {
      chosen = vec3f(0.72, 0.7, 0.66);
    } else if (q < 0.7) {
      chosen = vec3f(0.3, 0.07, 0.42);
    } else {
      chosen = vec3f(0.7, 0.16, 0.25);
    }
    c = chosen * (0.2 + 0.45 * (b - 0.2));
  }
  if (!cd) { c *= 0.7; }
  c *= mix(vec3f(1), vec3f(1.7, 1.75, 1.25), lf * (1.0 - 0.55 * uNight));
  let N = normalize(vN);
  var chosen2: vec3f;
  if (cd) {
    chosen2 = normalize(N * 0.6 + vec3f(0, 0.6, 0) + uSun * 1.4 * lf);
  } else {
    chosen2 = N;
  }
  O = vec4f(l1(c, chosen2, select(1.0, 0.75, cd)) * select(0.8, 0.45 + 0.55 * vK.z, cd), 1);
}
