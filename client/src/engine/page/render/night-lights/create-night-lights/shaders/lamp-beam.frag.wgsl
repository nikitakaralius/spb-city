in vC: vec3f;
in vU: vec2f;
out O: vec4f;

fn main() {
  let x = 1.0 - abs(vU.x);
  O = vec4f(vC * x * x * (3.0 - 2.0 * x) * (0.12 + 1.6 * vU.y * vU.y * vU.y), 1);
}
