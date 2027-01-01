in position: vec4f;
uniform uVP: mat4x4f;
uniform uRes: vec2f;
uniform uWind: vec3f;
uniform uWsh: vec2f;
uniform uNr: f32;
out vA: vec2f;

fn main() {
  let B = vec3f(21.0, 15.0, 21.0);
  let r = fract(position.x * 91.7);
  let v = vec3f(uWind.x * (0.8 + 0.4 * r), -(8.2 + 3.0 * r), uWind.y * (0.8 + 0.4 * r));
  let q = cycle3(
    position.xyz * B + vec3f(uWsh.x, -uTime * (8.2 + 3.0 * r), uWsh.y) * vec3f(0.8 + 0.4 * r, 1.0, 0.8 + 0.4 * r) - uCam,
    B
  )
    - B * 0.5;
  let d = length(q);
  let e = step(1.5, position.w);
  let sd = cycle(position.w, 2.0) * 2.0 - 1.0;
  let a = q + v * (e - 0.5) * 0.031;
  let c = uVP * vec4f(q + uCam, 1);
  var p = uVP * vec4f(a + uCam, 1);
  let p2 = uVP * vec4f(a + v * 0.02 + uCam, 1);
  var t = (p2.xy / p2.w - p.xy / p.w) * uRes;
  t = normalize(vec2f(-t.y, t.x) + 1.0e-5);
  let w = max(0.0034 * uRes.y / max(p.w, 0.1), 0.8);
  p = vec4f(p.xy + t * sd * w / uRes * p.w * 2.0, p.zw);
  clipPosition = select(vec4f(2, 2, 2, 1), p, p.w > 0.2);
  vA = vec2f(
    smoothstep(0.5 + uNr, 1.6 + uNr, d) * smoothstep(10.5, 6.0, d) * min(1.0, 0.0034 * uRes.y / max(p.w, 0.1) / 0.8) * (0.45
    + 0.45 * r),
    sd
  );
  if (q.y + uCam.y < max(0.05, uWl) || cab(q.xz + uCam.xz) < 0.5) { vA.x = 0.0; }
}
