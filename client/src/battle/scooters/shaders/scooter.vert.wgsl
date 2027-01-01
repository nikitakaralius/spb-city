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

fn paint(kind: f32) -> vec3f {
  if (kind < 0.5) { return vec3f(0.2, 0.63, 0.04); }
  return select(vec3f(1.0, 0.64, 0.01), vec3f(0.9, 0.9, 0.86), kind < 1.5);
}

fn main() {
  let s = sin(-iA.w);
  let c = cos(iA.w);
  let ls = sin(iB.x);
  let lc = cos(iB.x);
  let turn0 = mat3x3f(c, 0, -s, 0, 1, 0, s, 0, c) * mat3x3f(lc, -ls, 0, ls, lc, 0, 0, 0, 1);
  vP = iA.xyz + turn0 * (position * vec3f(1.0, iB.z, 1.0) - vec3f(0, 0, iB.w));
  vN = turn0 * normal;
  if (color.r < 0.0) {
    vC = paint(iB.y);
  } else {
    vC = color;
  }
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
