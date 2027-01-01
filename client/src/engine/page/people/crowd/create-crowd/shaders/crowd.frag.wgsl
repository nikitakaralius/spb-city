in vP: vec3f;
in vN: vec3f;
in vR: vec3f;
in vK: vec4f;
flat in vS: vec3f;
flat in vG: f32;
out O: vec4f;
#ifndef DEPTH
#include "../../../shaders/human.wgsl"
#endif

fn main() {
#include "../../../../shaders/common/clip-discard.wgsl"
#ifdef DEPTH
  O = vec4f(1);
#else
  var N = normalize(vN);
  if (dot(N, uCam - vP) < 0.0) { N = -N; }
  O = vec4f(hum(vK.rgb, vS.z, vR, vP, N, vK.w, vS.xy), select(1.0, 2.0 + vG, vG > 0.5));
#endif
}
