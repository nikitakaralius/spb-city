in vC: vec3f;
out O: vec4f;

fn main() {
  let d = length(pointCoord - 0.5) * 2.0;
  O = vec4f(vC * smoothstep(1.0, 0.1, d), 1);
}
