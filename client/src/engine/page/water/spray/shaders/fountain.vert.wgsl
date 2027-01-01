in position: vec4f;
in aV: vec4f;
uniform uVP: mat4x4f;
uniform uRes: vec2f;
out vA: f32;
out vB: f32;

fn main() {
  let t = fract(uTime * (0.62 + 0.1 * aV.w) + aV.y);
  let r = position.z;
  let R = r * 0.78;
  let h = 0.9 + r * 0.16;
  var p: vec3f;
  let d = vec2f(cos(aV.x), sin(aV.x));
  if (aV.z < 0.5) {
    let q = R * (1.0 - t * 0.72);
    p = vec3f(d.x * q, 0.45 + 4.0 * h * t * (1.0 - t * 0.75), d.y * q)
      + (fract(sin(vec3f(aV.y, aV.w, aV.y + aV.w) * vec3f(917.3, 533.1, 271.7)) * 437.5) - 0.5) * (0.02 + t * 0.16);
  } else {
    let H = 2.2 + r * 0.34 + position.w;
    let k = t * 2.0;
    p = vec3f(
      d.x * k * k * (0.05 + aV.w * 0.16),
      1.5 - position.w * 1.05 + H * (k * (2.0 - k)) - step(1.0, k) * 0.8 * (k - 1.0) * (k - 1.0),
      d.y * k * k * (0.05 + aV.w * 0.16)
    );
  }
  clipPosition = uVP * vec4f(p.x + position.x, p.y, p.z - position.y, 1);
  pointSize = clamp(
    uRes.y * (0.026 + 0.06 * t * aV.w * aV.w + select(0.052, 0.3, abs(r - 4.0) < 0.1) * aV.z) / clipPosition.w,
    1.2 + aV.z,
    60.0
  );
  vA = (1.0 - smoothstep(0.8, 1.0, t)) * smoothstep(0.0, 0.05, t) * smoothstep(0.4, 1.5, clipPosition.w) * (1.0 - uWinter);
  vB = 0.8;
}
