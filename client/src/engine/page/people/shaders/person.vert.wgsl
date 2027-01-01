in position: vec3f;
in normal: vec3f;
in color: vec4f;
in aB: vec3f;
in aT: vec2f;
uniform uBn: texture_2d<f32>;
uniform uW: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vK: vec4f;
out vT: vec2f;
out vH: f32;
out vR: vec3f;
flat out vG: f32;

fn bn(i: f32) -> mat4x4f {
  let y = i32(i + 0.5);
  return mat4x4f(
    textureLoad(uBn, vec2i(0, y), 0),
    textureLoad(uBn, vec2i(1, y), 0),
    textureLoad(uBn, vec2i(2, y), 0),
    textureLoad(uBn, vec2i(3, y), 0)
  );
}

fn main() {
  var m = bn(aB.x);
  if (aB.z > 0.001) { m = m * (1.0 - aB.z) + bn(aB.y) * aB.z; }
  vK = color;
  vG = bn(aB.x)[1][3];
#ifdef AIR
  let f = 1.0 - bn(aB.x)[0][3];
  vK.w = select(color.w * f, 1.0 + (color.w - 1.0) * f, color.w > 1.0);
#endif
  vT = aT;
  vR = position;
  vH = (m * vec4f(position, 1)).y + select(0.0, 9.0, aB.x + aB.z > 0.5);
  let r = mat3x3f(uW[0].xyz, uW[1].xyz, uW[2].xyz) * (m * vec4f(position, 1)).xyz + (uW[3].xyz - uCam);
  vP = r + uCam;
  vN = mat3x3f(uW[0].xyz, uW[1].xyz, uW[2].xyz) * mat3x3f(m[0].xyz, m[1].xyz, m[2].xyz) * normal;
  clipPosition = uVP * vec4f(r, 0) + uVP * vec4f(uCam, 1);
}
