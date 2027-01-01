in position: vec3f;
uniform uVP: mat4x4f;
uniform uRes: vec2f;
uniform uWind: vec3f;
uniform uWsh: vec2f;
uniform uSnow: f32;
uniform uGy: f32;
uniform uNr: f32;
out vA: vec3f;

fn main() {
  var r = fract(position.x * 77.7);
  let k = mix(1.0, 1.5, uSnow);
  var B = vec3f(select(mix(56.0, 34.0, uSnow), 12.0, r < 0.6));
  var q = position * B;
  q.y -= uTime * (1.05 + 0.7 * r) * k;
  let next = q.xz + uWsh * (0.75 + 0.5 * r);
  q = vec3f(next.x, q.y, next.y);
  // позёмка: у земли несёт быстрее
  let lo = step(0.86, r) * uSnow;
  let next2 = q.xz + uWsh * lo * 1.6;
  q = vec3f(next2.x, q.y, next2.y);
  B = mix(B, vec3f(26.0), lo);
  q.x += sin(uTime * (0.7 + r) + position.z * 40.0) * 0.55;
  q.z += cos(uTime * (0.6 + r) + position.y * 40.0) * 0.55;
  q = cycle3(q - uCam, B) - B * 0.5;
  if (lo > 0.5) {
    let e = (q.xz + uCam.xz) * 0.31 - uWsh * 0.5;
    let g = 0.5 + 0.5 * sin(e.x + 2.0 * sin(e.y * 0.7)) * sin(e.y * 1.3 + sin(e.x * 0.6) * 1.7);
    q.y = uGy - uCam.y + 0.04 + pow(position.y, 3.0) * (0.35 + 1.1 * g);
    r = mix(r, 0.0, step(g, 0.42));
  }
  var p = uVP * vec4f(q + uCam, 1);
  if (dot(q, q) < uNr * 1.8) { p = vec4f(2, 2, 2, 1); }
  clipPosition = p;
  let s = (0.012 + 0.018 * fract(r * 7.3)) * mix(1.0, 1.65, uSnow) * mix(1.15, 0.62, lo) * uRes.y / max(p.w, 0.05);
  pointSize = clamp(s, 1.3, uRes.y * 0.045);
  let big = smoothstep(uRes.y * 0.012, uRes.y * 0.045, s);
  vA = vec3f(
    clamp(2.0 - length(q) / (B.x * 0.25), 0.0, 1.0) * smoothstep(0.25, 0.9, p.w) * min(1.0, s / 1.3) * (1.0 - 0.72 * big) * min(
      1.0,
      cab(q.xz + uCam.xz)
    ),
    big,
    r * 6.28 + uTime * (r - 0.5) * 2.0
  );
}
