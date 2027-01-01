in position: vec4f;
in aV: vec4f;
uniform uVP: mat4x4f;
uniform uRes: vec2f;
out vA: f32;
out vB: f32;

fn main() {
  let t = cycle(uTime - position.w + 3600.0, 3600.0);
  let L = 0.9 + min(aV.w, 0.2) * 3.0;
  vA = 0.0;
  vB = select(1.0, 0.42, aV.w > 0.15);
  clipPosition = vec4f(2, 2, 2, 1);
  pointSize = 1.0;
  if (t > L) { return; }
  let p = position.xyz + aV.xyz * t * (1.0 - t * 0.12) - vec3f(0, 4.4 * t * t, 0);
  if (p.y < uWl - 0.25) { return; }
  clipPosition = uVP * vec4f(p, 1);
  let k = t / L;
  pointSize = clamp(uRes.y * (aV.w * (1.0 + k * 3.2)) / clipPosition.w, 1.5, 240.0);
  vA = (1.0 - k) * smoothstep(0.0, 0.06, t) * smoothstep(0.5, 2.0, clipPosition.w);
}
