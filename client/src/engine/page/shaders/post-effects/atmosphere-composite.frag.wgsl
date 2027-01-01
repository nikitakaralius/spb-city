in vU: vec2f;
out O: vec4f;
uniform tC: texture_2d<f32>;
uniform uNight: f32;
uniform uHr2: vec3f;
uniform uHor: vec3f;
uniform uGlow: vec3f;
#include <effects>
#ifndef SHF
uniform uFd3: vec3f;
uniform uFdx: vec3f;
uniform uFdy: vec3f;
uniform uSu: vec3f;
#endif
#include "./depth-read.wgsl"
#include "./composite-effects.wgsl"
// к низкому солнцу небо у горизонта ярче предела для огней: предел поднимаем до цвета неба у горизонта, иначе даль темнее неба и
// шов
fn hzL() -> f32 {
  let v = normalize(uFd3 + uFdx * (vU.x * 2.0 - 1.0) + uFdy * (vU.y * 2.0 - 1.0));
  let a = dot(normalize(v.xz), normalize(uSu.xz + 1.0e-4));
  let s = max(dot(normalize(vec3f(v.x, max(v.y, 0.015), v.z)), uSu), 0.0);
  let w = smoothstep(0.0, 1.0, 0.5 + 0.5 * a);
  let h = mix(uHr2, uHor, w * w) + uGlow * 0.42 * pow(s, 6.0);
  return max(h.r, max(h.g, h.b)) * 1.15 * smoothstep(0.45, 0.2, uSu.y) * smoothstep(-0.5, 0.3, a) * (1.0 - uNight);
}

// облака под камерой, weather.js
// номер идущего человека
fn main() {
  let q = textureLoad(tC, vec2i(fragCoord.xy), 0);
  // далёкие огни мельче точки кадра: без предела рябят белым
  var c = comp(vU, q);
  {
    let d = z(vU);
    if (d > 700.0 && d < uNF.y * 0.97) {
      let l = max(c.r, max(c.g, c.b));
      c /= 1.0
        + max(l - max(mix(0.5, 0.1, uNight), hzL()), 0.0) * smoothstep(900.0, 4500.0, d) * mix(1.6, 6.0, uNight) * (1.0
        - smoothstep(1.004, 1.02, q.a));
    }
  }
  if (!(c.r + c.g + c.b < 1.0e5)) { c = vec3f(0); }
  O = vec4f(min(c, vec3f(400)), select(clamp(q.a * 4.0 - 4.0, 0.0, 1.0), q.a, q.a > 1.9));
}
