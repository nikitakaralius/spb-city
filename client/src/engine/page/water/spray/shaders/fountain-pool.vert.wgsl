in position: vec4f;
in aR: f32;
out vP: vec3f;
out vL: vec3f;

fn main() {
  vP = vec3f(position.x + position.z, 0.47, -position.y - position.w);
  vL = vec3f(position.z, -position.w, aR);
  clipPosition = project(vP);
}
