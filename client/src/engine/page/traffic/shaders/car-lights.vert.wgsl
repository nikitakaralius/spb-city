// вершинный шейдер теней и пятен света машин
// пятна лежат прямо на кузове и асфальте
const LIFT = 0.0000015;
in position: vec3f;
in iA: vec4f;
in iB: vec4f;
in iC: vec4f;
uniform uO: vec3f;
uniform uFx: f32;
out vU: vec2f;
flat out vC: vec4f;
flat out vM: f32;
out vP: vec3f;

// iA — место и поворот, iB — [полуширина, перёд, зад, высота фар], iC — [огни, скорость, номер, крыша]
fn main() {
  let id = i32(position.z);
  let u = position.xy;
  vU = u;
  vC = vec4f(0);
  vM = 0.0;
  let c = cos(iA.w);
  let s = sin(iA.w);
  let F = vec3f(s, 0.0, c);
  let X = vec3f(c, 0.0, -s);
  let B = iA.xyz + uO;
  var p = B;
  let f = max(i32(iC.x + 0.5) - 2, 0);
  let on = (f & 8) != 0;
  var rear = false;
  clipPosition = vec4f(2, 2, 2, 1);
  let d = distance(B, uCam);
  let nt = uNight;
  let hc = mix(vec3f(1.0, 0.74, 0.45), vec3f(0.8, 0.9, 1.0), step(0.45, fract(iC.z * 57.3)));
  let to = normalize(uCam.xz - B.xz + 1.0e-4);
  // искры на проводе: вспышка и капли
  if (iC.w > 0.5) {
    if (id > 11 || d > 320.0) { return; }
    let T = iC.y;
    let fl = 0.4 + 0.6 * fract(sin(floor(uTime * 38.0) * 7.7 + iC.z) * 437.0);
    let v = normalize(uCam - B);
    let rt = normalize(cross(vec3f(0, 1, 0), v));
    let up = cross(v, rt);
    var z = 1.3 * fl * (1.0 - T * 0.6);
    p = B;
    if (id > 0) {
      let a = f32(id) * 2.4 + iC.z * 9.0;
      let q = fract(sin(f32(id) * 12.9 + iC.z * 78.0) * 437.0);
      p += vec3f(cos(a), 0.6, sin(a)) * T * (0.5 + q) * 1.3;
      p.y -= 4.4 * T * T;
      z = 0.06 * (1.2 - T);
    }
    p += (rt * u.x + up * u.y) * z;
    vC = vec4f(select(vec3f(3.4, 4.6, 6.6) * mix(0.7, 1.3, nt), vec3f(12.0, 6.8, 2.4), id > 0), 0.0);
    vM = 4.0;
    vP = p;
    clipPosition = project(p);
    clipPosition.z -= LIFT * clipPosition.w;
    return;
  }
  if (id == 0) {
    if (d > 160.0) { return; }
    p = B + X * u.x * (iB.x + 0.42) + F * ((iB.y + iB.z) * 0.5 + u.y * ((iB.y - iB.z) * 0.5 + 0.42));
    p.y += 0.018;
    vC = vec4f(0, 0, 0, 0.72 * smoothstep(160.0, 90.0, d));
    vM = 1.0;
  } else if (!on) {
    return;
  } else if (id == 1) {
    if (nt < 0.05 || d > 260.0 || iB.y < 0.1) { return; }
    let l = (u.y + 1.0) * 0.5;
    p = B + F * (iB.y + 0.3 + l * 17.0) + X * u.x * (1.3 + l * 4.2);
    p.y += 0.05;
    vC = vec4f(
      hc * nt * 0.24 * (1.0 - 0.35 * uWinter) * smoothstep(260.0, 150.0, d) * clamp((uCam.y - p.y) * 9.0 / (d + 4.0), 0.18, 1.0),
      0.0
    );
    vM = 2.0;
    // мокрый асфальт: полоса от фонаря к зрителю
  } else if (id < 6) {
    let w = max(uWet, 0.12 * nt);
    rear = id > 3;
    if (select((iB.y < 0.1), iB.z > -0.1, rear)) { return; }
    if (uFx < 0.5 || w < 0.03 || d > 200.0) { return; }
    let sd = select(-1.0, 1.0, (id & 1) == 0);
    let a = B + F * select(iB.y, iB.z, rear) + X * sd * iB.x * 1.1;
    var v = uCam.xz - a.xz;
    let D = length(v);
    v /= D;
    let H = uCam.y - a.y;
    let q = D * iB.w / (H + iB.w);
    let fc = dot(v, F.xz) * select(1.0, -1.0, rear);
    if (fc < 0.02 || H < 0.3 || H > 60.0) { return; }
    let n = vec2f(-v.y, v.x);
    let l = min(q * 0.5 + 1.2, 6.0);
    p = a + vec3f(v.x, 0.0, v.y) * (q + u.y * l) + vec3f(n.x, 0.0, n.y) * u.x * (0.16 + D * 0.0035);
    p.y = B.y + 0.035;
    let br = (f & 1) != 0;
    let day = max(nt, 0.25 * uWet);
    var chosen: vec3f;
    if (rear) {
      chosen = vec3f(1.0, 0.04, 0.02) * select(0.32, 0.8, br);
    } else {
      chosen = hc * 1.05;
    }
    vC = vec4f(chosen * w * day * smoothstep(0.02, 0.4, fc) * smoothstep(200.0, 90.0, d), 0.0);
    vM = 3.0;
  } else if (id < 10) {
    rear = id > 7;
    if (select((iB.y < 0.1), iB.z > -0.1, rear)) { return; }
    if (uFx < 0.5 || d > 900.0) { return; }
    let sd = select(-1.0, 1.0, (id & 1) == 0);
    var a = B
      + F * select(iB.y - 0.14 * step(iB.y, 4.0), iB.z + 0.1 * step(-4.0, iB.z), rear)
      + X * sd * iB.x * select(1.13, 1.16, rear);
    a.y += iB.w + select(0.0, 0.14, rear && iB.y < 2.8);
    var v = uCam - a;
    let D = length(v);
    v /= D;
    let fc = dot(v, F) * select(1.0, -1.0, rear);
    let br = (f & 1) != 0;
    var e: f32;
    if (rear) {
      if (br) {
        e = mix(0.35, 0.9, nt);
      } else {
        e = 0.28 * nt;
      }
    } else {
      e = nt;
    }
    if (fc < 0.05 || e < 0.02) { return; }
    let rt = normalize(cross(vec3f(0, 1, 0), v));
    let up = cross(v, rt);
    let z = select(0.62, 0.32, rear) * (1.0 + D * 0.012);
    p = a + v * 0.25 + (rt * u.x + up * u.y) * z;
    vC = vec4f(select(hc, vec3f(1.0, 0.05, 0.03), rear) * e * smoothstep(0.05, 0.8, fc) * select(1.25, 0.7, rear), 0.0);
    vM = 4.0;
  } else {
    // дымок зимой и брызги в дождь
    if (d > 70.0) { return; }
    let k = f32(id - 10);
    let h = fract(iC.z * 91.7 + k * 0.377);
    let v = iC.y;
    if (uWinter > 0.5) {
      let T = fract(uTime * (0.42 + 0.1 * h) + k / 8.0);
      p = B - X * iB.x * 0.55 + F * iB.z;
      p.y += 0.26;
      p += -F * (0.12 + T * (1.5 + v * 0.35)) + vec3f(sin(k * 2.4 + uTime * 0.7) * 0.3 + 0.5, 0.75, cos(k * 1.7) * 0.25) * T * T;
      let z = 0.07 + T * 0.5;
      let q = normalize(uCam - p);
      let rt = normalize(cross(vec3f(0, 1, 0), q));
      let up = cross(q, rt);
      p += (rt * u.x + up * u.y) * z;
      vC = vec4f(
        uAmbT * 1.1
        + uAmbB * 0.5
        + uSunC * 0.12
        + vec3f(1.0, 0.62, 0.36) * nt * 0.22
        + select(vec3f(0), vec3f(0.5, 0.02, 0.01) * nt * (1.0 - T), (f & 1) != 0),
        0.3 * (1.0 - T) * smoothstep(0.0, 0.1, T) * smoothstep(70.0, 40.0, d)
      );
    } else {
      let w = uWet * smoothstep(2.0, 11.0, v);
      if (w < 0.03) { return; }
      let T = fract(uTime * (1.5 + 0.5 * h) + k / 8.0);
      let sd = select(-1.0, 1.0, (id & 1) == 0);
      p = B + X * sd * (iB.x * 0.9 + T * 0.5) + F * select(iB.y * 0.55, iB.z * 0.6, (id & 2) == 0) - F * T * (0.8 + v * 0.16);
      p.y += 0.1 + T * (1.0 - T) * 1.7 * w;
      let z = 0.12 + T * (0.35 + v * 0.03);
      let q = normalize(uCam - p);
      let rt = normalize(cross(vec3f(0, 1, 0), q));
      let up = cross(q, rt);
      p += (rt * u.x + up * u.y) * z;
      vC = vec4f(uAmbT * 0.9 + uHor * 0.35 + vec3f(1.0, 0.62, 0.36) * nt * 0.25, 0.3 * w * (1.0 - T) * smoothstep(70.0, 40.0, d));
    }
    vC = vec4f(vC.rgb * vC.a, vC.a);
    vM = 5.0;
  }
  vP = p;
  clipPosition = project(p);
  clipPosition.z -= LIFT * clipPosition.w;
}
