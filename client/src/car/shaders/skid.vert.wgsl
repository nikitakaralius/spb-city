in position: vec3f;
in aT: vec2f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vT: vec2f;

fn main() {
  vP = position;
  vT = aT;
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
  clipPosition.z -= 0.00002 * clipPosition.w + 0.0004;
}
