in vP: vec3f;
in vT: vec2f;
out O: vec4f;

fn main() {
  let a = vT.x * (1.0 - smoothstep(45.0, 60.0, uTime - vT.y));
  if (a < 0.01) { discard; return; }
  O = vec4f(lit(vec3f(0.012), vec3f(0, 1, 0), vP, 1.0, 1.0), a);
}
