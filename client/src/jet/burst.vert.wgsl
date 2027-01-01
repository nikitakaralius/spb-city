in position: vec2f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vQ: vec2f;
out vP: vec3f;
flat out vAge: f32;
flat out vTrail: f32;

fn main() {
  vAge = iA.w;
  vTrail = iB.w;
  vQ = position;
  let toward = normalize(uCam - iB.xyz + vec3f(0.0001));
  let right = normalize(cross(toward, vec3f(0.0001, 1.0, 0.0001)));
  let up = cross(right, toward);
  if (vTrail > 0.5) {
    let axis = iB.xyz - iA.xyz;
    let side = normalize(cross(axis, toward) + 0.00001 * up);
    let t = clamp(0.3 + vAge * 7.0 + position.y * 0.28, 0.025, 1.0);
    vP = iA.xyz + axis * t + side * position.x * 0.21;
  } else {
    let radius = 1.5 + 5.0 * (1.0 - exp(-vAge * 8.0));
    vP = iB.xyz + vec3f(0.0, 1.0 + vAge * 5.0, 0.0) + toward * 0.45 + radius * (right * position.x + up * position.y);
  }
  clipPosition = uVP * vec4f(vP - uCam, 0.0) + uVP * vec4f(uCam, 1.0);
}
