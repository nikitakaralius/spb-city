in vC: vec3f;
out O: vec4f;

fn main() {
  let d = length(pointCoord - 0.5) * 2.0;
  let a = max(0.0, 1.0 - d);
  O = vec4f(vC * (a * a * 1.1 + smoothstep(0.45, 0.25, d) * 0.7), 1);
}
