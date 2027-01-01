// iA: место плеч и курс. iB: раскрытие, крен, номер расцветки, 1 для параплана, которому нужна простая фигурка, 2 для пустого после
// посадки.
in position: vec3f;
in normal: vec3f;
in aLook: vec4f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vQ: vec2f;
out vK: vec2f;
flat out vA: vec3f;
flat out vB: vec3f;
flat out vC: vec3f;
const COLORS = array<vec3f, COLOR_SETS * 3>(COLOR_LIST);

fn main() {
  let k = aLook.x;
  let w = aLook.w;
  let o = iB.x;
  let e = 1.0 - o;
  var p = position;
  let n = normal;
  let wave = sin(uTime * 13.0 + p.x * 2.3 + p.z * 3.1) * 0.5 + sin(uTime * 21.0 + p.x * 4.7 - p.z) * 0.3;
  p.x *= mix(1.0, mix(0.14, 1.0, o * o * (3.0 - 2.0 * o)), w);
  p.z = mix(p.z, p.z * mix(0.45, 1.0, o) + 2.2 * e * e, w);
  p.y *= mix(1.0, mix(0.5, 1.0, min(1.0, o * 1.7)), w);
  p += vec3f(0.25, 0.3, 0.35) * wave * e * w;
  if (IS_CLOTH) {
    let back = max(0.0, abs(aLook.z) - 0.6);
    p.y += back * back * 0.35 * sin(uTime * 9.0 + p.x * 3.0);
  }
  if ((IS_PILOT && abs(iB.w - 1.0) > 0.5) || (IS_SEAT && iB.w > 1.5)) { p = vec3f(0, -99, 0); }
  let lean = iB.y * mix(0.35, 1.0, w);
  let r = sin(lean);
  let q = cos(lean);
  let s = sin(iA.w);
  let c = cos(iA.w);
  let m = mat3x3f(c, 0, s, 0, 1, 0, -s, 0, c) * mat3x3f(q, -r, 0, r, q, 0, 0, 0, 1);
  vP = iA.xyz + m * p;
  vN = m * n;
  if (IS_LINE || IS_STRAP) {
    let v = vP - uCam;
    let d = length(v);
    let half_ = select(clamp(d * 0.00042, 0.004, 0.03), 0.022, IS_STRAP);
    let a = normalize(cross(normalize(vN), v / d));
    vP += a * aLook.y * half_;
    vN = -v / d;
  }
  let id = i32(iB.z + 0.5);
  let set0 = id % COLOR_SETS * 3;
  vA = COLORS[set0];
  vB = COLORS[set0 + 1];
  vC = COLORS[set0 + 2];
  vK = vec2f(k, aLook.y);
  vQ = vec2f(aLook.z, f32(id / COLOR_SETS % PATTERNS));
  clipPosition = uVP * vec4f(vP - uCam, 0) + uVP * vec4f(uCam, 1);
}
