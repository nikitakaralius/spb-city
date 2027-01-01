in vP: vec3f;
in vN: vec3f;
in vAcross: f32;
out O: vec4f;

fn main() {
  let color = vec3f(1.0, 0.56, 0.16) * (1.0 - 0.45 * abs(vAcross));
  O = vec4f(lit(color, normalize(vN), vP, 1.0, 1.0) + color * 0.12, 1.0);
}
