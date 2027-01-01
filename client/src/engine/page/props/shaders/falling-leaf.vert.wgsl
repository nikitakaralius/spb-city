in position: vec3f;
in iA: vec4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vU: vec2f;
flat out vS: f32;

fn main() {
  let s = iA.w;
  let t = uTime;
  let w = vec2f(0.86, -0.51);
  let c = uCam.xz;
  let g = clamp(0.62 * sin(dot(c, w) * 0.052 - t * 0.46) + 0.55 * sin(dot(c, w) * 0.021 - t * 0.173 + 1.3) + 0.05, 0.0, 1.0);
  var q = cycle2(iA.xz * 26.0 + w * (t * (1.1 + 1.5 * s) + 3.0 * sin(t * 0.31 + s * 6.0)) - uCam.xz, vec2f(26.0)) - 13.0;
  q += vec2f(sin(t * 1.7 + s * 50.0), cos(t * 1.3 + s * 90.0)) * 0.25;
  let hop = pow(abs(sin(t * (0.7 + s) + s * 40.0)), 3.0) * (0.12 + 0.9 * g) * step(0.35, fract(s * 17.0));
  let a = t * (1.0 + 5.0 * step(0.05, hop)) * (s - 0.5) * 4.0 + s * 60.0;
  let f = 0.12 + min(hop * 6.0, 1.0) * 1.2 * sin(t * 5.0 + s * 30.0);
  var p = position * (0.075 + 0.045 * fract(s * 7.0));
  p = vec3f(p.x * cos(a) - p.z * sin(a), 0.0, p.x * sin(a) + p.z * cos(a));
  p.y = p.x * sin(f);
  p.x *= cos(f);
  vP = vec3f(uCam.x + q.x, 0.2 + hop, uCam.z + q.y) + p * smoothstep(13.0, 9.0, length(q));
  vU = position.xz;
  vS = s;
  clipPosition = uVP * vec4f(vP, 1);
  if (uCam.y > 14.0) { clipPosition = vec4f(2, 2, 2, 1); }
}
