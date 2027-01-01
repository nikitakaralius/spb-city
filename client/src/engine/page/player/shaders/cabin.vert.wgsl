in position: vec3f;
in normal: vec3f;
in aT: vec3f;
in color: vec4f;
uniform uVR: mat4x4f;
uniform uK: array<mat4x4f, 10>;
out vL: vec3f;
out vR: vec3f;
out vN: vec3f;
out vK: vec4f;
out vT: vec2f;
flat out vS: vec3f;

fn main() {
  let m = uK[i32(aT.x + 0.5)];
  let q = m * vec4f(position, 1);
  vR = q.xyz;
  vN = mat3x3f(m[0].xyz, m[1].xyz, m[2].xyz) * normal;
  vK = color;
  vT = aT.yz;
  let I = transpose(mat3x3f(uK[0][0].xyz, uK[0][1].xyz, uK[0][2].xyz));
  vL = I * (q.xyz - uK[0][3].xyz);
  vS = I * uSun;
  clipPosition = uVR * q;
  clipPosition.z -= clipPosition.w;
}
