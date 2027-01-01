#include "./light-dot-vertex-common.wgsl"
#include "./lamp-color.wgsl"
in aP: vec3f;
in aL: vec4f;

fn main() {
  clipPosition = vec4f(2, 2, 2, 1);
  pointSize = 1.0;
  vC = vec3f(0);
  if (uNight < 0.05 || aL.w > 0.5) { return; }
  let k = floor(aL.x * 255.0 + 0.5);
  let t = uTime;
  var c: vec3f;
  if (k > 4.5) {
    c = 0.5 + 0.5 * cos(aP.y * 0.016 - t * 0.35 + vec3f(0.0, 1.1, 2.4) + 0.6 * sin(t * 0.07));
  } else {
    c = lc(k, aL.y);
  }
  var b: f32;
  if (k > 4.5) {
    b = 11.0 * (0.55 + 0.45 * sin(aP.y * 0.05 - t * 1.3 + aL.y * 3.0));
  } else if (k > 2.5 && k < 3.5) {
    b = 6.0 * (0.25 + 0.75 * smoothstep(0.2, 0.9, sin(t * 2.2 + aL.y * 6.3)));
  } else {
    b = 4.0;
  }
  dot_(aP, c * b * uNight, 0.2 + aL.z * 2.0 + select(0.0, 1.6, k > 4.5), select(1500.0, 2600.0, k > 2.5 && k < 3.5));
}
