in position: vec3f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
flat out vO: vec3f;

fn main() {
  vO = iA.xyz;
  vP = vec3f(iA.x + position.x * iA.z, position.y, iA.y + position.z * iA.z);
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
