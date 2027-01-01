// position.z: 0 у ореола вокруг вещи, 1 у пятна на земле.
in position: vec3f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vQ: vec2f;
flat out vS: vec4f;
out vSeen: vec2f;

fn main() {
  let middle = iA.xyz + vec3f(0, iB.w * 0.35, 0);
  let to = uCam - middle;
  let far = length(to);
  let size = iB.w * mix(1.0, 1.7, smoothstep(12.0, 50.0, far));
  let side = normalize(vec3f(-to.z, 0, to.x) + vec3f(1.0e-4, 0, 0));
  let up = normalize(cross(to, side));
  vP = select(
    middle + (side * position.x + up * position.y) * size,
    iA.xyz + vec3f(position.x, 0, position.y) * size + vec3f(0, 0.07, 0),
    position.z > 0.5
  );
  vQ = position.xy;
  vS = vec4f(iB.rgb, position.z);
  vSeen = vec2f(far, (vP.y - iA.y) / iB.w);
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
  clipPosition.z -= 0.0004;
}
