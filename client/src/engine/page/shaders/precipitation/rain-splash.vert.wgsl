in position: vec4f;
uniform uVP: mat4x4f;
uniform uGy: f32;
out vU: vec3f;

fn h_(n: f32) -> f32 {
  return fract(sin(n * 12.9898) * 43758.5453);
}

fn main() {
  let id = floor(position.w);
  let r = h_(id);
  let t = uTime * (2.2 + r) + r * 17.0;
  let cy = floor(t);
  let c = position.xy;
  var q: vec3f;
  let next = cycle2(vec2f(h_(id + cy * 0.37), h_(id * 1.7 + cy * 0.91)) * 26.0 - uCam.xz, vec2f(26.0)) - 13.0;
  q = vec3f(next.x, q.y, next.y);
  let d = length(q.xz);
  vU = vec3f(c, fract(t));
  let s = (0.05 + 0.05 * r) * (0.6 + 0.6 * vU.z);
  let R = normalize(vec3f(-q.z, 0.0, q.x));
  q += R * c.x * s;
  q.y = uGy - uCam.y + 0.012 + (c.y * 0.5 + 0.5) * s * 1.5;
  clipPosition = uVP * vec4f(q + uCam, 1);
  if (d < 0.7 || d > 13.0 || cab(q.xz + uCam.xz) < 0.5) { clipPosition = vec4f(2, 2, 2, 1); }
}
