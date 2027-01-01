in aP: vec4f;
in aN: vec3f;
in aK: vec4f;
in aT: vec2f;
uniform uVP: mat4x4f;
uniform uO: vec3f;
uniform uDoor: f32;
uniform uEsc: f32;
uniform uEt: f32;
uniform uFl: f32;
uniform uPd: vec2f;
out vP: vec3f;
out vN: vec3f;
out vL: vec3f;
out vK: vec4f;
out vT: vec2f;
flat out vM: i32;

fn main() {
  var p = aP.xyz;
  var n = aN;
  vM = i32(aP.w + 0.5);
  if (vM == 23 || vM == 24) { p.z += aK.a * uDoor * 0.6; }
  if (vM == 29) { p.z += aK.a * select(uPd.y, uPd.x, p.x > 0.0) * 0.7; }
  if (vM == 10) {
    var s = -aK.a * uEsc * 0.4;
    s = fract(s / 0.4) * 0.4;
    p.z += s - 0.4;
    p.y += (s - 0.4) * ESCALATOR_SLOPE;
    if (p.y < 0.0) { p.y = max(p.y, -0.02); }
  }
  if (vM == 19) {
    let s = cycle(abs(aK.a) - sign(aK.a) * uEt, 68.0);
    p.z += s;
    p.y += s * ESCALATOR_SLOPE;
  }
  vL = p;
  let next = p.xz * uFl;
  p = vec3f(next.x, p.y, next.y);
  let next2 = n.xz * uFl;
  n = vec3f(next2.x, n.y, next2.y);
  p += uO;
  vP = p;
  vN = n;
  vK = aK;
  vT = aT;
  clipPosition = uVP * vec4f(p, 1);
}
