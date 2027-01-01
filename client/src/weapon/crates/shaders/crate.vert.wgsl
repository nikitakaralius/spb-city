in position: vec3f;
in normal: vec3f;
in color: vec3f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vC: vec3f;

fn main() {
  let s = sin(iA.w);
  let c = cos(iA.w);
  let turn0 = mat3x3f(c, 0, -s, 0, 1, 0, s, 0, c);
  vP = iA.xyz + turn0 * position * iB.x;
  vN = turn0 * normal;
  vC = color;
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
