in vP: vec3f;
in vN: vec3f;
in vC: vec3f;
out O: vec4f;

fn main() {
  let N = normalize(vN);
  var c: vec3f;
  if (max(vC.r, vC.g) > 1.0) {
    c = vC;
  } else {
    c = lit(vC, N, vP, 1.0, 1.0) + vC * 0.03;
  }
  O = vec4f(c, 1.0);
}
