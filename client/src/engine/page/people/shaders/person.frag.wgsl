// фрагментный шейдер людей
in vP: vec3f;
in vN: vec3f;
in vR: vec3f;
in vK: vec4f;
in vT: vec2f;
in vH: f32;
flat in vG: f32;
out O: vec4f;
uniform uAt: texture_2d<f32>;
uniform uSn: f32;
#include "./human.wgsl"

fn main() {
#include "../../shaders/common/clip-discard.wgsl"
  var c = vK.rgb;
  var w = vK.w;
  if (vT.x < -1.5) {
    w = 0.0;
  } else if (vT.x > -0.5) {
    let t = textureSample(uAt, uAtSampler, vT);
    if (t.a < 0.45) { discard; return; }
    c *= t.rgb * t.rgb;
  }
#ifdef DEPTH
  if (w > 1.5) { discard; return; }
  O = vec4f(1);
#elif defined(AIR)
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  // красный +4 — клуб: край тает, форма рваная; +8 — кружево пены на воде
  if (dot(N, V) < 0.0) { N = -N; }
  if (c.r > 7.0) {
    c.r -= 8.0;
    w *= 0.12 + 1.15 * smoothstep(0.36, 0.66, n2(vP.xz * 0.55 + uTime * 0.1) * 0.6 + n2(vP.xz * 1.7 - uTime * 0.17) * 0.4);
  } else if (c.r > 3.0) {
    c.r -= 4.0;
    let d = dot(N, V);
    let k = smoothstep(0.05, 0.95, d) * smoothstep(
      0.3,
      0.85,
      n2(vR.xy * 2.3 + vR.z * 1.7) * 0.45 + n2(vR.yz * 4.7 - vR.x * 3.0) * 0.25 + d * 0.42
    );
    w = select(w * k, 1.0 + (w - 1.0) * k, w > 1.0);
    N = normalize(N + vec3f(0, 1.1, 0));
  }
  if (w > 1.0) {
    O = vec4f(c * mix(1.2, 3.2, uNight), w - 1.0);
  } else {
    O = vec4f(lit(c, N, vP, 1.0, 1.0) + c * uNight * 0.12, w);
  }
  if (O.a < 0.004) { discard; return; }
#else
  // номер едущей фигуры для сглаживания по кадрам, post.js
  let A = select(1.0, 2.0 + vG, vG > 0.5);
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  if (dot(N, V) < 0.0) { N = -N; }
  var q = vec3f(0);
  var ad = vec3f(0);
  var lk = 1.0;
  var ek = 0.0;
  // свет в коде один раз
  var un = false;
  if (vT.x < -1.5) {
    q = hum(c, floor(-vT.x - 1.5), vR, vP, N, vK.w, vec2f(fract(vT.y), step(1.5, vT.y)));
    ad = vK.rgb * uNight * (0.1 + 0.08 * max(N.y * 0.4 + 0.6, 0.0));
    lk = 0.0;
  } else if (w > 1.5) {
    ad = c * mix(1.9, 0.8, uNight);
    lk = 0.0;
  } else if (w > 0.85) {
    ad = c * mix(1.4, 5.0, uNight);
    lk = 0.0;
  } else if (w > 0.6) {
    ad = c * mix(0.35, 4.0, uNight);
    lk = 0.6;
  } else if (w > 0.22 && w < 0.38) {
    ek = 0.2 + 0.7 * pow(1.0 - max(dot(N, V), 0.0), 4.0);
    ad = vec3f(0.01) * (1.0 - ek);
    lk = 0.0;
  } else {
    un = true;
  }
  if (un && abs(w - 0.53) < 0.008) {
    let u = c.xy * 2.0 - 1.0;
    let r = length(u);
    let k = fwidth(r) + 0.02;
    let a = atan2(u.x, u.y);
    let sp = abs(fract(a * 0.7957747) - 0.5) * 1.2566 * r;
    let m = max(
      max(smoothstep(0.84 - k, 0.84, r), 1.0 - smoothstep(0.13, 0.13 + k, sp - 0.1 * (1.0 - r))) * (1.0
      - smoothstep(0.98 - k, 0.98, r)),
      1.0 - smoothstep(0.2, 0.2 + k, r)
    );
    c = mix(vec3f(0.02, 0.02, 0.022), vec3f(0.38, 0.39, 0.4), mix(m, 0.45 * step(r, 0.98), clamp(k * 1.6 - 0.25, 0.0, 1.0)));
    w = 0.5;
  }
  // зимой площадка сцены под снегом с протоптанными местами, неподвижные полки и крыши — тоже; людей и предметы на костях, рисунки
  // и блестящее не трогаем
  if (un && uWinter * uSn > 0.0 && w < 0.05 && vT.x < -0.5 && vH < 8.0) {
    let s = uWinter * smoothstep(0.96, 0.99, N.y);
    let n = n2(vP.xz * 1.1) * 0.7 + n2(vP.xz * 5.3) * 0.3;
    var chosen: f32;
    if (vH < 0.2) {
      chosen = 0.55 + 0.45 * smoothstep(0.3, 0.5, n);
    } else {
      chosen = 0.95;
    }
    c = mix(c, vec3f(0.72, 0.77, 0.84), s * chosen);
  }
  if (un) {
    ad = c * uNight * (0.1 + 0.08 * max(N.y * 0.4 + 0.6, 0.0));
    if (w > 0.05 && w < 0.2) { ek = 0.05 + 0.5 * pow(1.0 - max(dot(N, V), 0.0), 5.0); }
  }
  if (lk > 0.0) { q = lit(c, N, vP, 1.0, 1.0) * lk; }
  q += ad;
  // .12 — бронза: отражает тёплым
  if (ek > 0.0) {
    q += env(reflect(-V, N)) * ek * select(vec3f(1), vec3f(1.25, 0.8, 0.46), abs(w - 0.12) < 0.005);
  }
  O = vec4f(q, A);
#endif
}
