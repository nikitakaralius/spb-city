in vA: vec2f;
uniform uWx: vec4f;
uniform uPour: f32;
out O: vec4f;

fn main() {
  let k = 1.0 - vA.y * vA.y;
  O = vec4f(
    uAmbT * 1.25 + uHor * 0.9 + vec3f(1.0, 0.72, 0.45) * uNight * 0.3 + vec3f(0.7, 0.8, 1.0) * uWx.y * 2.0,
    vA.x * k * uPour * (0.3 + 0.16 * uNight)
  );
}
