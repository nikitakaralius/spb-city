#include "./wind-gust.wgsl"
in vP: vec3f;
in vX: vec3f;
in vY: vec3f;
in vZ: vec3f;
in vT: vec4f;
flat in vS: vec4f;
flat in vR: vec2f;
out O: vec4f;
uniform uTi: texture_2d<f32>;
uniform uMs: f32;

fn main() {
#include "../../shaders/common/clip-discard.wgsl"
  if (vS.w > 0.0 && ign(fragCoord.xy) < vS.w) { discard; return; }
  var x = mix(textureSample(uTi, uTiSampler, vT.xy), textureSample(uTi, uTiSampler, vT.zw), vS.z);
  x = vec4f(x.rgb / max(x.a, 0.02), x.a);
#ifdef DEPTH
  if (x.a < 0.4) { discard; return; }
  O = vec4f(1);
#else
  let e = vT.xy * vec2f(vec2i(textureDimensions(uTi)));
  let e0 = dpdx(e);
  let e1 = dpdy(e);
  let m = 0.5 * log2(max(dot(e0, e0), dot(e1, e1)));
  var al = x.a * (1.0 + max(m, 0.0) * 0.3);
  if (uWinter > 0.5 && vS.x != 4.0) {
    al = min(1.0, x.a * 1.35);
    if (uMs < 0.5 || uClip > 0.5) { al = select(0.0, 1.0, al > ign(fragCoord.xy + 3.0)); }
  } else {
    al = clamp((al - 0.42) / max(fwidth(al), 0.08) + 0.5, 0.0, 1.0);
  }
  if (al < select(0.5, 0.03, uMs > 0.5 && uClip < 0.5)) { discard; return; }
  let r = x.rg * 2.0 - 1.0;
  let N = normalize(vX * r.x + vY * r.y + vZ * sqrt(max(0.05, 1.0 - dot(r, r))));
  let V = normalize(uCam - vP);
  var lf: f32;
  var c = tcol(vS.x, vS.y, x.b, &lf);
  let ao = 0.35 + 0.65 * clamp((x.b - 0.35) / 0.4, 0.0, 1.0);
  if (vS.x == 5.0 && x.b > 0.8 && uAut < 0.5 && uWinter < 0.5 && fract(vS.y * 97.0) > 0.35) {
    c = vec3f(0.4, 0.26, 0.48);
  }
  O = vec4f(tlit(c, lf, N, V, vP, vP + uSun * vR.x * 0.9, ao), select(1.0, al, uMs > 0.5));
#endif
}
