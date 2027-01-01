#include "./light-dot-vertex-common.wgsl"
#include "./lamp-color.wgsl"
in aP: vec2f;
in aL: vec4f;
uniform uNr: vec4f;

fn main() {
  clipPosition = vec4f(2, 2, 2, 1);
  pointSize = 1.0;
  vC = vec3f(0);
  if (uNight < 0.05) { return; }
  let k = floor(aL.y * 255.0 + 0.5);
  let dc = distance(aP, uNr.xy);
  var a: f32;
  if (k > 2.5) {
    a = 1.0;
  } else {
    a = smoothstep(uNr.z, uNr.w, dc);
  }
  if (a <= 0.0) { return; }
  var p = vec3f(aP.x, aL.x * 63.75, aP.y);
  let d = distance(p, uCam);
  p.y += min(5.0, d * 0.0016);
  var chosen: f32;
  if (k > 2.5) {
    if (k > 3.5) {
      chosen = 3.8;
    } else {
      chosen = 3.0 * (0.35 + 0.65 * step(0.45, fract(uTime * 0.5 + aL.z)));
    }
  } else {
    chosen = 5.0;
  }
  dot_(p, lc(k, aL.z) * a * uNight * chosen, select(1.15, 0.8, k > 2.5), 1300.0);
}
