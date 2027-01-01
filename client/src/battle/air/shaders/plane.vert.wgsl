in position: vec3f;
in normal: vec3f;
in aLook: vec4f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vL: vec3f;
out vS: vec3f;
flat out vC: vec3f;
flat out vK: f32;
#include "./plane-stand.wgsl"

fn main() {
  var p = position;
  var n = normal;
  vK = aLook.w;
  vC = aLook.rgb;
  vS = normal;
  if (vK > BLADE_KIND_FROM && vK < BLADE_KIND_TO) {
    let t = uTime * 31.0;
    let s = sin(t);
    let c = cos(t);
    let m = mat2x2f(c, s, -s, c);
    p = vec3f(m * p.xy, p.z);
    n = vec3f(m * n.xy, n.z);
  }
  let m = stand(iA, iB);
  vL = p;
  vP = iA.xyz + m * p * iB.x;
  vN = m * n;
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
