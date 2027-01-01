#include "./wind-gust.wgsl"
in vP: vec3f;
in vU: vec2f;
flat in vS: f32;
out O: vec4f;

fn main() {
  if (uClip > 0.5) { discard; return; }
  let y = vU.y * 0.5 + 0.5;
  if (abs(vU.x) > 0.92 * sin(3.14 * pow(y, 0.75))) { discard; return; }
  var lf: f32;
  var chosen: f32;
  if (vS < 0.45) {
    chosen = 1.0;
  } else if (vS < 0.6) {
    chosen = 2.0;
  } else {
    chosen = 0.0;
  }
  var c = tcol(chosen, fract(vS * 31.0), 0.85, &lf);
  if (vS > 0.8) { c = vec3f(0.2, 0.11, 0.04); }
  c *= 1.0 - 0.35 * step(abs(vU.x), 0.05);
  O = vec4f(tlit(c, 0.6, vec3f(0, 1, 0), normalize(uCam - vP), vP, vP, 1.0), 1);
}
