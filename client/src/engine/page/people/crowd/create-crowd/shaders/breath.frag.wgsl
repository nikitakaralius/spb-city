in vP: vec3f;
in vQ: vec3f;
out O: vec4f;

fn main() {
  let a = exp(-dot(vQ.xy, vQ.xy) * 3.2) - 0.05;
  if (a * vQ.z < 0.004) { discard; return; }
  O = vec4f(lit(vec3f(0.62), vec3f(0, 1, 0), vP, 1.0, 1.0), a * vQ.z * 0.34);
}
