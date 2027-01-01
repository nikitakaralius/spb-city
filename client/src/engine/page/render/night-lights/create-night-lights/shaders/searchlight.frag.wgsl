in vQ: vec2f;
in vC: vec3f;
out O: vec4f;

fn main() {
  let x = 1.0 - abs(vQ.x);
  O = vec4f(vC * x * x * (0.42 * exp(-vQ.y * 3.6) + 0.02) * smoothstep(1.0, 0.6, vQ.y) * smoothstep(0.0, 0.004, vQ.y), 1);
}
