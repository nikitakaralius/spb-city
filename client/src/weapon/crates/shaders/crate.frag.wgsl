in vP: vec3f;
in vN: vec3f;
in vC: vec3f;
out O: vec4f;

fn main() {
  let N = normalize(vN);
  let pulse = 0.5 + 0.5 * sin(uTime * 3.0);
  let c = lit(vC, N, vP, 1.0, 1.0) + vC * (0.05 + 0.12 * pulse);
  O = vec4f(c, 1.0);
}
