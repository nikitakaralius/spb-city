in vP: vec3f;
in vU: vec2f;
flat in vD: vec4f;
flat in vC: vec4f;
flat in vF: vec4f;
flat in vN: vec3f;
flat in vA: f32;
out O: vec4f;
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  var N = normalize(cross(dpdx(vP), dpdy(vP)));
  if (dot(N, uCam - vP) < 0.0) { N = -N; }
  let px = max(length(dpdx(vP)), length(dpdy(vP)));
  let t = vU.y - vD.z;
  var c = mix(lin(vC.rgb), vec3f(0.78, 0.75, 0.68), 0.55) * 0.9;
  if (t > 0.002) {
    c = lin(vec3f(0.47, 0.46, 0.45));
  } else if (vP.y > vD.z - 1.0) {
    c *= mix(1.0, 0.62, smoothstep(-0.42, -0.8, t) * 0.6);
    let st = (i32(vF.x) & 4) != 0;
    if (st && t > -0.67 && t < -0.56) {
      c *= 1.0 - 0.5 * step(0.55, fract(vU.x / 0.15)) * smoothstep(0.06, 0.02, px);
    } else if (st && t > -0.55 && t < -0.33 && px < 0.14 && fract(vU.x / 0.46) > 0.43) { c *= 0.5; }
  }
  c = mix(c, vec3f(0.9, 0.93, 1.0), uWinter * smoothstep(0.6, 0.9, N.y));
  O = vec4f(l1(c, N, 1.0) * 0.85, 1);
}
