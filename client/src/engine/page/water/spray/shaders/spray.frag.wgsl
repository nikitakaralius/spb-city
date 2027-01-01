in vA: f32;
in vB: f32;
out O: vec4f;

fn main() {
  let q = pointCoord - 0.5;
  let d = length(q) * 2.0;
  let n = n2(pointCoord * 5.0 + vA * 7.0);
  O = vec4f(
    vec3f(0.93, 0.95, 0.95) * (uAmbT * 0.9 + uSunC * 0.35 * max(uSun.y + 0.15, 0.0) + vec3f(1.0, 0.66, 0.36) * uNight * 0.3),
    smoothstep(1.0, 0.05, d + n * 0.6) * vA * vB
  );
}
