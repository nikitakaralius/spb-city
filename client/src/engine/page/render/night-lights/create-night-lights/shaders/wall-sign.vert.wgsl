in position: vec2f;
in iA: vec4f;
in iB: vec3f;
uniform uVP: mat4x4f;
out vQ: vec2f;
out vP: vec3f;
flat out vK: vec2f;

// лампа под козырьком подъезда
fn main() {
  let k = iB.z;
  var s = select(0.56, 0.46, k < 1.5);
  let n = vec3f(iA.z, 0, -iA.w);
  if (k < 0.0) {
    let c = vec3f(iA.x, iB.x, -iA.y) + n * select(0.7, 0.24, k < -1.5);
    var e = uCam - c;
    s = max(0.38, length(e) * 0.007);
    e = normalize(cross(vec3f(0, 1, 0), e));
    vP = c + e * position.x * s + vec3f(0, position.y * s, 0);
    vQ = position;
    vK = vec2f(k, iB.y);
    clipPosition = uVP * vec4f(vP, 1);
    return;
  }
  vP = vec3f(iA.x, iB.x, -iA.y) + n * (0.62 + position.x * s) + vec3f(0, position.y * s, 0);
  vQ = position;
  vK = vec2f(k, iB.y);
  clipPosition = uVP * vec4f(vP, 1);
}
