in position: vec3f;
uniform uVP: mat4x4f;
uniform uB: vec4f;
uniform uC: vec4f;
out vA: vec4f;
out vW: vec3f;

fn main() {
  let u = position.x;
  let v = position.y;
  let g = position.z;
  let k = uC.x;
  let t = max(0.0, 1.0 - g * uC.y * 0.8);
  let z = uC.z + 0.4 - u * 6.8;
  let hb = 1.24 * sqrt(clamp((3.8 - z) / 3.0, 0.0, 1.0));
  let s = smoothstep(0.0, 0.16, u) * (1.0 - u * u);
  let W = (0.9 + 3.6 * u) * (0.3 + 0.7 * k) * t;
  let H = (0.16 + 0.86 * k) * t * s * (0.75 + 0.5 * sin((uB.w + z) * 1.7 + g * 2.0) * sin((uB.w + z) * 0.63));
  let o = hb - 0.12 * (1.0 - v) + v * W;
  let y = H * (v * (1.12 - v) * 3.1 + 0.22 * (1.0 - v))
    - 0.07
    + (0.06 * sin((uB.w + z) * 5.0 + g) + 0.1 * sin((uB.w + z) * 9.0 - v * 7.0 + g * 3.0) * v) * v * s * k;
  let f = vec2f(sin(uB.z), -cos(uB.z));
  let r = vec2f(cos(uB.z), sin(uB.z));
  let p = uB.xy + f * z + r * g * o;
  vW = vec3f(p.x, uC.w + y, p.y);
  vA = vec4f(u, v, uB.w + z + g * 37.0, k * t);
  clipPosition = uVP * vec4f(vW, 1);
}
