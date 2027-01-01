in position: vec3f;
in aT: vec2f;
out vP: vec3f;
out vT: vec2f;

fn main() {
  vP = position;
  vT = aT;
  clipPosition = project(vP);
  clipPosition.z -= 0.00002 * clipPosition.w + 0.0004;
}
