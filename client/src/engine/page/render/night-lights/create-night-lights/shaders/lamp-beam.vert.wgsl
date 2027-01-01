#include "./lamp-color.wgsl"
in position: vec2f;
in aL4: vec4f;
uniform uVP: mat4x4f;
out vC: vec3f;
out vU: vec2f;

fn main() {
  let L = vec3f(aL4.x, aL4.y, aL4.z);
  var e = uCam.xz - L.xz;
  let d = length(e);
  let H = aL4.y - aL4.w * 0.0;
  e /= max(d, 0.01);
  let w = mix(3.4, 0.16, position.y);
  let g = fract(aL4.w) * 64.0;
  let h = L.y - g;
  let r = vec2f(-e.y, e.x) * position.x * w * h * 0.2;
  vU = vec2f(position.x, position.y);
  let p = vec3f(L.x + r.x, g + h * position.y, L.z + r.y);
  let up = clamp((uCam.y - L.y) / max(d, 1.0), 0.0, 1.0);
  vC = lc(floor(aL4.w), 0.5) * uNight * (0.075 + uWet * 0.2 + uWinter * 0.06) * smoothstep(140.0, 60.0, d) * smoothstep(
    2.5,
    9.0,
    d
  ) * (1.0 - up);
  clipPosition = uVP * vec4f(p, 1);
}
