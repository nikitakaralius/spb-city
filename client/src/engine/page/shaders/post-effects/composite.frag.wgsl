#include <effects>
in vU: vec2f;
out O: vec4f;
uniform tC: texture_2d<f32>;
uniform tB: texture_2d<f32>;
uniform tEv: texture_2d<f32>;
uniform uExp: f32;
uniform uBl: f32;
uniform uT2: f32;
uniform uSh: f32;
uniform uTint: vec3f;
uniform uLn: vec3f;
uniform uFg: vec3f;
uniform uFl: vec3f;
uniform uFk: vec4f;
uniform uPx: vec2f;
#include "./depth-read.wgsl"
#include "./composite-effects.wgsl"
#include "../color-grade.wgsl"
#ifdef STARS
uniform tST: texture_2d<f32>;
#endif
#ifdef BL2
uniform tB2: texture_2d<f32>;
uniform uB2: vec4f;
#endif
#ifdef SUNF
uniform uSp: vec3f;
uniform uSuC: vec3f;
flat in vS: f32;
#endif
#ifdef DROP
uniform tDrop: texture_2d<f32>;
uniform uDrop: f32;
#endif
var<private> w_: vec2f;

fn g(o: vec2f) -> vec3f {
  let q = textureSample(tC, tCSampler, w_ + o * uPx).rgb;
  return q / (1.0 + max(q.r, max(q.g, q.b)));
}

fn main() {
  w_ = vU;
#ifdef DROP
  let dr_ = (textureSample(tDrop, tDropSampler, vU).xy - 0.5) * uDrop;
  w_ += dr_ * 0.035;
#endif
  var q = textureSample(tC, tCSampler, w_);
  let v = vU - 0.5;
  let r2 = dot(v, v);
#ifdef CHR
  {
    let e = v * smoothstep(0.2, 0.5, r2) * uLn.x * 0.0013;
    q.r = textureSample(tC, tCSampler, w_ + e).r;
    q.b = textureSample(tC, tCSampler, w_ - e).b;
  }
#endif
  var c = q.rgb;
#ifdef SHP
  {
    var m = c / (1.0 + max(c.r, max(c.g, c.b)));
    let a = g(vec2f(0, 1));
    let b = g(vec2f(0, -1));
    let d = g(vec2f(1, 0));
    let e = g(vec2f(-1, 0));
    let lo = min(m, min(min(a, b), min(d, e)));
    let hi = max(m, max(max(a, b), max(d, e)));
    let x = (hi - lo) * 0.12;
    m = clamp(m + (m * 4.0 - a - b - d - e) * uSh, max(lo - x, vec3f(0)), min(hi + x, vec3f(0.997)));
    c = m / (1.0 - max(m.r, max(m.g, m.b)));
  }
#endif
#ifdef COMPO
  c = comp(w_, vec4f(c, q.a));
#endif
#ifdef BL2
  // широкое свечение — из 1/16 кадра, кубический сплайн четырьмя выборками
  {
    let p = w_ * uB2.xy - 0.5;
    let i = floor(p);
    let f = p - i;
    let f2 = f * f;
    let f3 = f2 * f;
    let a = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
    let b = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
    let d = (1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
    let e = f3 / 6.0;
    let g = a + b;
    let h = d + e;
    let u = (i - 0.5 + b / g) * uB2.zw;
    let v = (i + 1.5 + e / h) * uB2.zw;
    c += ((textureSample(tB2, tB2Sampler, u).rgb * g.x + textureSample(tB2, tB2Sampler, vec2f(v.x, u.y)).rgb * h.x) * g.y
      + (textureSample(tB2, tB2Sampler, vec2f(u.x, v.y)).rgb * g.x + textureSample(tB2, tB2Sampler, v).rgb * h.x) * h.y) * uBl;
  }
#endif
  c += textureSample(tB, tBSampler, w_).rgb * uBl;
#ifdef DROP
  {
    let k = smoothstep(0.015, 0.07, length(dr_));
    if (k > 0.0) {
      var a = vec3f(0);
      for (var i = 0; i < 8; i++) {
        let t = f32(i) * 2.4 + vU.x * 900.0;
        a += min(textureSample(tC, tCSampler, w_ + vec2f(cos(t), sin(t)) * sqrt(f32(i) + 0.5) * uPx * 4.5).rgb, vec3f(4));
      }
      a *= 0.125;
      c = mix(c, a * (1.0 + clamp(dr_.y * 0.6, -0.12, 0.4)), k * 0.85);
    }
  }
#endif
#ifdef STARS
  c += textureSample(tST, tSTSampler, vU).rgb * uLn.y;
#endif
#ifdef SUNF
  if (vS > 0.0) {
    let a = (vU - uSp.xy) * vec2f(uPx.y / uPx.x, 1);
    let d = length(a) + 0.001;
    let t = atan2(a.y, a.x);
    var f = vec3f(0.012 / (d * d * 8.0 + 0.012)) * 0.35
      + pow(abs(cos(t * 3.0 + 0.35)), 90.0) * 0.05 / (d * 3.0 + 0.06) * smoothstep(0.6, 0.0, d);
    for (var i = 0; i < 4; i++) {
      let k = f32(i);
      let s = 1.0 - (0.55 + k * 0.42) * select(1.0, -0.6, k == 2.0) - 0.0;
      let p = (vU - 0.5 - (uSp.xy - 0.5) * (s - 0.35 * k)) * vec2f(uPx.y / uPx.x, 1);
      let R = 0.018 + 0.022 * k;
      var chosen: vec3f;
      if (k == 1.0) {
        chosen = vec3f(0.4, 0.9, 1.0);
      } else if (k == 3.0) {
        chosen = vec3f(1.0, 0.5, 0.35);
      } else {
        chosen = vec3f(0.7, 1.0, 0.6);
      }
      f += smoothstep(R, R * 0.75, length(p)) * 0.018 * chosen;
    }
    c += uSuC * f * vS * uLn.y;
  }
#endif
  c *= uExp * textureSample(tEv, tEvSampler, vec2f(0.5)).r * uTint;
  c *= 1.0 - r2 * (0.3 + uLn.x * 0.55 + uFk.w);
  c = grade(c);
#ifdef FILM
  c = mix(vec3f(dot(c, vec3f(0.3, 0.59, 0.11))), c, uFk.x);
  c = (c - 0.5) * uFk.y + 0.5;
  c = c * uFg + uFl * (1.0 - c);
#endif
  let n = fract(sin(dot(fragCoord.xy + uT2, vec2f(12.9898, 78.233))) * 43758.5) - 0.5;
  c += n * (1.0 / 170.0 + (uLn.z + uFk.z * 0.06) * (1.0 - 0.6 * dot(c, vec3f(0.33))));
  O = vec4f(c, 1);
}
