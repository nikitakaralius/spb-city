in position: vec3f;
out vP: vec3f;
out vW: vec4f;
uniform uVP: mat4x4f;
uniform uWk: texture_2d<f32>;
uniform uWkO: vec4f;
#include <waves>

fn main() {
  vP = vec3f(position.x + uCam.x, uWl, position.z + uCam.z);
  let r = length(position.xz);
  vW = vec4f(0);
  if (r < 900.0 && uSt.x > 0.02) {
    let p = vec2f(vP.x, -vP.z);
    let a = seaA(seaT(p).r) * (1.0 - smoothstep(500.0, 900.0, r));
    let w = waveD(p, uTime, a, position.y + r * 0.004);
    vP.y += w.x;
    vW.x = w.x / max(a, 0.02);
    if (uWkO.w > 0.0 && r < 120.0) {
      let q = (p - uWkO.xy) * uWkO.z + 0.5;
      if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.49) {
        let k = textureSampleLevel(uWk, uWkSampler, q, 0.0);
        vP.y += (k.g - k.b) * (1.0 - smoothstep(80.0, 120.0, r));
      }
    }
  }
  clipPosition = uVP * vec4f(vP, 1);
}
