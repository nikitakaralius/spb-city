// лампочка гирлянды: цвет и мигание по её номеру, с TR качается вместе с деревом
in aP: vec3f;
in aL: vec4f;
uniform uVP: mat4x4f;
uniform uRes: vec2f;
uniform uOn: f32;
out vC: vec3f;
#ifdef TR
in iT: vec4f;
in iH: vec2f;
#endif

fn main() {
  clipPosition = vec4f(2, 2, 2, 1);
  pointSize = 1.0;
  vC = vec3f(0);
  if (uOn < 0.02) { return; }
  var p = aP;
  var ph = aL.y;
  var k = floor(aL.x * 255.0 + 0.5);
#ifdef TR
  let ca = cos(iT.w);
  let sa = sin(iT.w);
  // рост, поворот, наклон и ветер — те же, что в TR_V
  {
    var g = dot(iT.xz, vec2f(0.86, -0.51));
    let e = dot(iT.xz, vec2f(-0.51, -0.86));
    let h = p.y * 0.1;
    let s = iH.y;
    let l = iH.x * 0.1;
    let w = 0.86 + 0.3 * fract(s * 5.13);
    g = 0.3
      + 0.75 * clamp(
        0.62 * sin(g * 0.052 - uTime * 0.46 + sin(e * 0.021 + uTime * 0.11) * 1.7)
        + 0.55 * sin(g * 0.021 - uTime * 0.173 + e * 0.013 + 1.3)
        + 0.05,
        0.0,
        1.0
      );
    let next = p.xz + vec2f(0.82, -0.48) * (g * 0.16 + 0.07 * sin(uTime * 1.3 + s * 20.0)) * h * h;
    p = vec3f(next.x, p.y, next.y);
    p *= vec3f(l * w, l, l * w * (0.92 + 0.16 * fract(s * 9.7)));
  }
  p = vec3f(p.x * ca + p.z * sa, p.y, p.z * ca - p.x * sa);
  let next2 = p.xz + (vec2f(fract(iH.y * 71.3), fract(iH.y * 37.9)) - 0.5) * 0.09 * p.y;
  p = vec3f(next2.x, p.y, next2.y);
  p += iT.xyz;
  ph = fract(ph + iT.w);
  if (fract(iT.w * 3.7) < 0.62) {
    k = 0.0;
  } else if (fract(iT.w * 3.7) < 0.85) {
    k = 1.0;
  } else {
    k = 2.0;
  }
#endif
  let v = p - uCam;
  let d = length(v);
  if (d > 9000.0) { return; }
  var c: vec3f;
  if (k < 0.5) {
    c = vec3f(1.0, 0.66, 0.32);
  } else if (k < 1.5) {
    c = vec3f(0.78, 0.88, 1.0);
  } else if (k < 2.5) {
    c = vec3f(0.1, 0.32, 1.0);
  } else if (k < 3.5) {
    c = vec3f(1.0, 0.06, 0.05);
  } else if (k < 4.5) {
    c = vec3f(1.0, 0.5, 0.08);
  } else if (k < 5.5) {
    c = vec3f(0.1, 1.0, 0.3);
  } else if (k < 6.5) {
    c = vec3f(0.1, 0.85, 0.95);
  } else {
    c = vec3f(1.0, 0.25, 0.6);
  }
  let m = floor(aL.z * 255.0 + 0.5);
  let t = uTime;
  var b: f32;
  if (m < 0.5) {
    b = 0.92 + 0.08 * sin(t * 2.0 + ph * 40.0);
  } else if (m < 1.5) {
    b = 0.3 + 0.9 * pow(0.5 + 0.5 * cos((ph - t * 0.22) * 6.283), 4.0);
  } else if (m < 2.5) {
    b = 0.35 + 0.9 * step(0.55, fract(ph * 7.0 + t * 0.5));
  } else {
    b = 0.25 + 1.1 * smoothstep(0.0, 0.25, fract(ph + t * 0.35)) * smoothstep(1.0, 0.35, fract(ph + t * 0.35));
  }
  let R = 0.05 + 0.11 * aL.w;
  let px = uRes.y * R / d * 1.7;
  let mn = max(uRes.y / 900.0, 0.8) * 1.7;
  let q = uVP * vec4f(p, 1);
  clipPosition = q;
  clipPosition.z -= 0.0003 * min(1.0, 30.0 / d);
  pointSize = clamp(px, mn, 26.0);
  vC = c * b * uOn * 5.0 * min(1.0, pow(px / mn, 0.9));
}
