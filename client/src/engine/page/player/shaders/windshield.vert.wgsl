in position: vec3f;
in aB: vec2f;
uniform uVR: mat4x4f;
uniform uK0: mat4x4f;
out vG: vec2f;
out vR: vec3f;

fn main() {
  let q = uK0 * vec4f(position, 1);
  vR = q.xyz;
  vG = aB;
  clipPosition = uVR * q;
  clipPosition.z -= clipPosition.w;
}
