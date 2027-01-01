in position: vec3f;
in normal: vec3f;
in base: f32;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
flat out vK: vec2f;

fn main() {
  var s = sin(iB.x);
  var c = cos(iB.x);
  let tumble = mat3x3f(1, 0, 0, 0, c, s, 0, -s, c);
  s = sin(iA.w);
  c = cos(iA.w);
  let turn0 = mat3x3f(c, 0, -s, 0, 1, 0, s, 0, c);
  vP = iA.xyz + turn0 * tumble * (position * vec3f(iB.y, iB.y, iB.z));
  vN = turn0 * tumble * normal;
  vK = vec2f(base, iB.w);
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
