in position: vec3f;
uniform uVP: mat4x4f;
uniform uK0: vec4f;
out vP: vec3f;

fn main() {
  vP = vec3f(position.x * 40000.0, uK0.y - uCam.y, position.z * 40000.0);
  clipPosition = uVP * vec4f(vP + uCam, 1);
}
