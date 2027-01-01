in position: vec3f;
out vP: vec3f;

fn main() {
  vP = position;
  clipPosition = project(position);
}
