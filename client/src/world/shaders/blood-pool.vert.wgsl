#define WALL_DEPTH 1.2
in position: vec2f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vQ: vec2f;
flat out vS: vec3f;
flat out vN: vec3f;

fn main() {
  vQ = position;
  let wall = dot(iB.zw, iB.zw) > 0.5;
  vS = vec3f(iB.x, fract(iB.y) / 0.99, select(-1.0, floor(iB.y) * 0.01, wall));
  vN = select(vec3f(0, 1, 0), vec3f(iB.z, 0, iB.w), wall);
  vP = iA.xyz + select(vec3f(position.x, 0, position.y), vec3f(-iB.w, 0, iB.z) * position.x + vec3f(0, position.y, 0), wall) * iA.w;
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
  clipPosition.z -= 0.00002 * clipPosition.w + 0.0004;
  if (wall) {
    let d = vP - uCam;
    let far = length(d);
    let near = uVP * vec4f(d * max(0.3, 1.0 - WALL_DEPTH / far), 0) + uVP * vec4f(uCam, 1);
    clipPosition.z = near.z / near.w * clipPosition.w;
  }
}
