in position: vec3f;
out vP: vec3f;
uniform uVP: mat4x4f;

fn main() {
  vP = position;
  clipPosition = uVP * vec4f(position, 1);
}
