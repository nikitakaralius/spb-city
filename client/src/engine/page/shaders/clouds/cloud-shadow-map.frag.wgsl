in vU: vec2f;
out O: vec4f;
uniform uSp: vec4f;
#include "./cloud-density.wgsl"

fn main() {
  let g = uSp.xy + (vU - 0.5) * uSp.z;
  var s = 0.0;
  for (var i = 0; i < 6; i++) {
    let h = 0.06 + 0.1 * f32(i);
    s += dn(vec3f(g.x, mix(uK0.x, uK0.y, h), g.y), false);
  }
  O = vec4f(smoothstep(0.45, 1.0, 1.0 - exp(-s * (uK0.y - uK0.x) * 0.1 * 0.2)));
}
