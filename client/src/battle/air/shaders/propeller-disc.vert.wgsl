in position: vec2f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vQ: vec2f;
#include "./plane-stand.wgsl"

fn main() {
  vQ = position;
  vP = iA.xyz + stand(iA, iB) * vec3f(position * DISC_RADIUS, -DISC_AT) * iB.x;
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
