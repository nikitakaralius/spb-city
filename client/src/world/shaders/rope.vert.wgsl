in position: vec2f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vAcross: f32;

fn main() {
  let place = mix(iA.xyz, iB.xyz, position.y);
  let toEye = uCam - place;
  let far = length(toEye);
  let side = normalize(cross(iB.xyz - iA.xyz, toEye) + vec3f(0.00001));
  vAcross = position.x;
  vN = toEye / max(far, 0.001);
  vP = place + side * position.x * clamp(far * 0.0011, 0.018, 0.12);
  clipPosition = uVP * vec4f(vP - uCam, 0.0) + uVP * vec4f(uCam, 1.0);
}
