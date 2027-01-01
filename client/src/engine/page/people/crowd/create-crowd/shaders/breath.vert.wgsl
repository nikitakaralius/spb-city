// пар изо рта на морозе: три клуба на человека
in position: vec2f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vQ: vec3f;

fn main() {
  let j = floor(f32(vertexIndex) / 4.0);
  let t = fract(uTime / 3.3 + iB.x) * 3.3 - j * 0.16;
  let k = clamp(t / 1.15, 0.0, 1.0);
  let P = iA.xyz + modelMatrix[3].xyz + vec3f(sin(iA.w), 0.12 * k, cos(iA.w)) * (0.1 + 0.42 * (1.0 - exp(-2.4 * k)));
  let s = (0.035 + 0.15 * k) * step(0.001, t) * step(t, 1.149);
  let F = normalize(uCam - P);
  let R = normalize(vec3f(F.z, 0, -F.x));
  let U = cross(F, R);
  vQ = vec3f(position, 0.0);
  vQ.z = (1.0 - k) * min(1.0, t * 7.0);
  vP = P + (R * position.x + U * position.y) * s;
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
