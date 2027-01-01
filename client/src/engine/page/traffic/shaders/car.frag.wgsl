// фрагментный шейдер машин: краска, стёкла, номера
in vP: vec3f;
in vN: vec3f;
in vL: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: f32;
flat in vA: vec4f;
out O: vec4f;
#ifndef DEPTH
const FN = array<i32, 22>(PLATE_GLYPHS);

// цвета потока: белый, чёрный, серебро и серый — три четверти машин
const PC = array<vec3f, 16>(
  vec3f(0.56, 0.565, 0.56),
  vec3f(0.011, 0.011, 0.013),
  vec3f(0.36, 0.37, 0.385),
  vec3f(0.58, 0.585, 0.58),
  vec3f(0.1, 0.105, 0.115),
  vec3f(0.235, 0.014, 0.014),
  vec3f(0.022, 0.045, 0.115),
  vec3f(0.2, 0.205, 0.215),
  vec3f(0.54, 0.54, 0.52),
  vec3f(0.017, 0.016, 0.019),
  vec3f(0.4, 0.41, 0.42),
  vec3f(0.27, 0.275, 0.285),
  vec3f(0.55, 0.55, 0.54),
  vec3f(0.05, 0.053, 0.06),
  vec3f(0.15, 0.125, 0.1),
  vec3f(0.07, 0.105, 0.15)
);

// отражение улицы: небо, под ним ряд домов с окнами, ниже асфальт
#ifdef LITE
// одно отражение на всю машину: его считает main
var<private> sr_: vec3f;
#endif

fn streetOf(r: vec3f, ro: f32) -> vec3f {
  let a = atan2(r.x, r.z) * 3.82 + dot(vP.xz, vec2f(0.021, 0.017));
  let k = floor(a);
  let q = h1(k + 7.0);
  let h = 0.13 + 0.3 * q;
  let e = 0.02 + ro;
  let up = sky(vec3f(r.x, abs(r.y), r.z));
  let f = fract(a);
  var b = mix(vec3f(0.5, 0.42, 0.29), vec3f(0.42, 0.4, 0.38), h1(k + 31.0)) * (uAmbT * 0.8
    + uAmbB * 0.6
    + uSunC * 0.2 * max(0.0, -dot(normalize(vec2f(r.x, r.z) + 1.0e-4), normalize(uSun.xz)) + 0.35));
  if (ro < 0.2) {
    let w = vec2f(fract(a * 7.0), fract(r.y * 17.0));
    let i = floor(vec2f(a * 7.0, r.y * 17.0));
    let g = smoothstep(0.08, 0.5, w.x) * smoothstep(0.98, 0.56, w.x) * smoothstep(0.05, 0.45, w.y) * smoothstep(1.0, 0.6, w.y) * (0.5
      + 0.5 * h2(i * 1.7 + k));
    let fw = 1.0 - smoothstep(0.25, 0.9, max(fwidth(r.y) * 17.0, fwidth(r.x + r.z) * 20.0));
    b = mix(b, b * 0.74, g * fw * (1.0 - smoothstep(0.15, 0.45, abs(r.y - 0.1))));
    b += vec3f(1.0, 0.62, 0.26) * uNight * 1.6 * step(0.6, h2(i + k)) * g * max(fw, 0.25);
  }
  b = mix(b, b * 0.5 + vec3f(1.0, 0.6, 0.28) * uNight * 0.55, smoothstep(0.1, 0.0, r.y));
  var g = vec3f(0.13, 0.128, 0.125) * (uAmbT + uSunC * max(uSun.y, 0.0) * 0.45 + vec3f(1.0, 0.62, 0.32) * uNight * 0.5);
  g = mix(g, vec3f(0.7, 0.74, 0.8) * (uAmbT + uSunC * max(uSun.y, 0.0) * 0.4), uWinter * 0.55);
  return mix(
    g,
    mix(b, up, smoothstep(h - e, h + e, r.y + select(0.02 * step(0.5, f), 0.0, ro > 0.2))),
    smoothstep(-0.02 - e, 0.02 + e, r.y)
  );
}

fn street(r: vec3f, ro: f32) -> vec3f {
#ifdef LITE
  return sr_;
#else
  return streetOf(r, ro);
#endif
}

fn gly(c: i32, u: vec2f) -> f32 {
  if (u.x < 0.0 || u.y < 0.0 || u.x >= 1.0 || u.y >= 1.0) { return 0.0; }
  let i = i32(u.x * 3.0);
  let j = i32((1.0 - u.y) * 5.0);
  return f32((FN[c] >> u32(14 - j * 3 - i)) & 1);
}

#ifndef LITE
// спицы легкосплавного диска и дырки штампованного: 1 — металл
fn spk(u: vec2f, px: f32) -> f32 {
  let hs = fract(vS * 57.3);
  let R = length(u);
  let a = atan2(u.x, u.y) - vT.x;
  var n: f32;
  if (hs < 0.3 || (hs > 0.62 && hs < 0.86)) {
    n = 5.0;
  } else if (hs < 0.48) {
    n = 10.0;
  } else if (hs < 0.62) {
    n = 7.0;
  } else {
    n = 14.0;
  }
  let s = abs(fract(a * n * 0.159155) - 0.5) * 6.2832 / n * R;
  var t: f32;
  if (n > 13.0) {
    t = 1.0 - smoothstep(0.0, px, s - 0.03 * (1.2 - 0.4 * R));
  } else if (n < 6.0) {
    t = 1.0 - smoothstep(0.0, px, abs(s - 0.05 - 0.1 * R) - 0.042 - 0.02 * (1.0 - R));
  } else {
    t = 1.0 - smoothstep(0.0, px, s - select(0.045, 0.075, n < 8.0) * (1.25 - 0.55 * R));
  }
  t = max(t, 1.0 - smoothstep(0.21, 0.21 + px, R));
  let k = abs(fract(a * 0.795775) - 0.5) * 1.25664;
  return t * smoothstep(0.016, 0.016 + px, length(vec2f(R * cos(k) - 0.125, R * sin(k))));
}

fn stl(u: vec2f, px: f32) -> f32 {
  let R = length(u);
  let a = atan2(u.x, u.y) - vT.x;
  let k = abs(fract(a * 1.9099) - 0.5) * 0.5236;
  return smoothstep(0.055, 0.055 + px, length(vec2f(R * cos(k) - 0.7, R * sin(k) * 0.6)));
}

// салон за стеклом: луч ищет водителя, сиденья, руль; что насквозь — улица за дальним стеклом
fn cabin(o: vec3f, d: vec3f, sz: f32, R: f32, ty: f32, drv: bool, amb: vec3f) -> vec3f {
  let dk = vec3f(0.05, 0.047, 0.045) * amb;
  var t = 1.0e3;
  var c = dk;
  let bl = R - 0.55;
  let iv = 1.0 / (d + vec3f(1.0e-5));
  let X = select(0.72, 0.95, R > 1.9);
  let tx = (sign(d.x) * X - o.x) * iv.x;
  let zf = sz + 1.5;
  var zr: f32;
  if (ty > 0.7) {
    zr = sz - 0.45;
  } else if (ty > 0.3) {
    zr = -2.4;
  } else {
    zr = sz - 1.75;
  }
  let tz = (select(zr, zf, d.z > 0.0) - o.z) * iv.z;
  let tr = (R - 0.06 - o.y) * iv.y;
  let tb = (select(bl - 0.35, R - 0.06, d.y > 0.0) - o.y) * iv.y;
  let te = min(min(tx, tz), tb);
  let e = o + d * te;
  if (te < tb - 1.0e-3 && e.y > bl + 0.02 && !(ty > 0.7 && d.z < 0.0 && tz < tx)) {
    c = street(d, 0.05) * 0.62;
  } else if (d.y > 0.0) { c = vec3f(0.2, 0.195, 0.18) * amb; }
  t = te;
  let dx = abs(o.x);
  for (var i = 0; i < 3; i++) {
    let z = select(sz - 0.14 - f32(i) * 0.95, sz - 0.14, i == 0);
    if ((i > 0 && ty > 0.7) || (i == 2 && ty < 0.3)) { break; }
    let q = (z - o.z) * iv.z;
    if (q < 0.02 || q > t) { continue; }
    let p = o + d * q;
    let x = abs(abs(p.x) - 0.36);
    let top = R - 0.47 + 0.02 * f32(i);
    let e = max(p.y - top + 0.16, 0.0) / 0.16;
    var s = (x < 0.245 * sqrt(max(1.0 - e * e * 0.8, 0.0)) && e < 1.0)
      || pow(x / 0.125, 4.0) + pow(abs(p.y - top - 0.085) / 0.075, 4.0) < 1.0
      || (abs(x - 0.045) < 0.008 && p.y > top - 0.02 && p.y < top + 0.03);
    if (i == 1 && ty < 0.3) { s = s || (p.y < top - 0.03 - 0.5 * p.x * p.x * p.x * p.x && abs(p.x) < 0.64); }
    if (s) {
      t = q;
      c = mix(vec3f(0.05, 0.05, 0.055), vec3f(0.17, 0.13, 0.09), step(0.72, fract(vS * 47.0))) * amb * select(0.65, 1.0, d.z < 0.0);
    }
  }
  {
    let q = (sz + 0.5 - o.z) * iv.z;
    if (q > 0.02 && q < t) {
      let p = o + d * q;
      let r = length((p.xy - vec2f(0.36, bl + 0.03)) * vec2f(1.0, 1.12));
      if (abs(r - 0.175) < 0.016 || r < 0.05 || p.y < bl - 0.03) {
        t = q;
        c = vec3f(0.03) * amb;
      }
    }
  }
  for (var i = 0; i < 2; i++) {
    if (!drv || (i == 1 && fract(vS * 83.0) > 0.4)) { break; }
    let x = select(-0.36, 0.36, i == 0);
    var q = o - vec3f(x, R - 0.27, sz + 0.04);
    var s = vec3f(1.0, 0.8, 0.95);
    var a = q * s;
    var b = d * s;
    var A = dot(b, b);
    var B = dot(a, b);
    var C = dot(a, a) - 0.0112;
    var D = B * B - A * C;
    if (D > 0.0) {
      let k = (-B - sqrt(D)) / A;
      if (k > 0.0 && k < t) {
        t = k;
        let h = q + d * k;
        c = select(
          vec3f(0.5, 0.33, 0.25),
          mix(vec3f(0.03, 0.02, 0.015), vec3f(0.2, 0.12, 0.05), fract(vS * 19.0 + f32(i) * 0.37)),
          h.y > 0.045 || h.z < -0.03
        ) * amb * (0.7 + 0.3 * h.y * 8.0);
      }
    }
    q = o - vec3f(x, R - 0.66, sz - 0.0);
    s = vec3f(1.0, 0.78, 1.7);
    a = q * s;
    b = d * s;
    A = dot(b, b);
    B = dot(a, b);
    C = dot(a, a) - 0.056;
    D = B * B - A * C;
    if (D > 0.0) {
      let k = (-B - sqrt(D)) / A;
      if (k > 0.0 && k < t) {
        t = k;
        let u = fract(vS * vec3f(7.1, 13.7, 29.3) + f32(i) * 0.4);
        c = (0.06 + 0.3 * u * u) * amb;
      }
    }
  }
  return c;
}

// салон автобуса и трамвая: ряды сидений, поручни, пассажиры, лампы под потолком. Человек — силуэт, повёрнутый к зрителю
fn human(o: vec3f, d: vec3f, a: vec3f, h: f32, amb: vec3f, t: ptr<function, f32>, c: ptr<function, vec3f>) {
  let e = a.xz - o.xz;
  let D = dot(d.xz, d.xz);
  let q = dot(e, d.xz) / D;
  if (q < 0.03 || q > (*t)) { return; }
  let x = (e.x * d.z - e.y * d.x) / sqrt(D);
  let y = o.y + d.y * q - a.y;
  let u = fract(h * vec3f(7.1, 13.7, 29.3));
  if (length(vec2f(x, y - 0.02) * vec2f(1.15, 0.88)) < 0.112) {
    (*t) = q;
    (*c) = select(
      vec3f(0.42, 0.27, 0.19) * (0.8 + 0.25 * y / 0.1),
      vec3f(0.05, 0.035, 0.025) + 0.12 * u.z * u.z,
      y > 0.05 + 0.03 * u.x
    ) * amb;
  } else if (y < -0.12 && y > -1.2 && abs(x) < 0.225 - 0.13 * smoothstep(-0.3, -0.13, y)) {
    (*t) = q;
    let k = 0.04 + 0.27 * u * u;
    (*c) = mix(vec3f(dot(k, vec3f(0.33))), k, 0.45) * amb * (1.0 - 0.5 * smoothstep(0.1, 0.23, abs(x)));
  }
}

fn salon(o: vec3f, d: vec3f, R: f32, dz: f32, lt: f32, am: vec3f, wd: f32) -> vec3f {
  let amb = am * 0.6 + vec3f(1.0, 0.93, 0.8) * lt * 0.95;
  let iv = 1.0 / (d + vec3f(1.0e-5));
  var c: vec3f;
  let tx = (sign(d.x) * wd - o.x) * iv.x;
  let ty = (select(0.95, R - 0.14, d.y > 0.0) - o.y) * iv.y;
  let tz = (select(-dz - 0.5, dz + 0.7, d.z > 0.0) - o.z) * iv.z;
  var t = min(max(tx, 0.01), min(ty, tz));
  let e = o + d * t;
  if (t == ty) {
    if (d.y > 0.0) {
      c = mix(
        vec3f(0.42) * amb,
        vec3f(1.0, 0.95, 0.84) * lt * 5.0,
        smoothstep(0.12, 0.08, abs(abs(e.x) - 0.55)) * step(0.12, fract(e.z * 0.7))
      );
    } else {
      c = vec3f(0.09, 0.09, 0.1) * amb;
    }
  } else {
    var w = smoothstep(1.3, 1.33, e.y) * smoothstep(2.48, 2.45, e.y);
    if (t == tx) { w *= step(0.09, fract(e.z / 1.49 + 0.1)); }
    c = mix(vec3f(0.4, 0.4, 0.38) * amb, street(d, 0.05) * 0.6, w);
  }
  let sc = vec3f(0.028, 0.075, 0.17) * amb;
  for (var i = 0; i < 2; i++) {
    let q = (select(1.0, -1.0, i == 0) * sign(d.x) * select(0.44, wd - 0.08, i == 0) - o.x) * iv.x;
    if (q < 0.01 || q > t) { continue; }
    let p = o + d * q;
    let z = abs(fract(p.z / 0.92 + 0.5) - 0.5) * 0.92;
    if (p.y < 1.62 && (z < 0.06 || p.y < 1.3) && abs(p.z) < dz - 0.3) {
      t = q;
      if (p.y > 1.575) {
        c = vec3f(0.5, 0.3, 0.03) * amb;
      } else {
        c = sc * select(1.0, 0.6, p.y < 1.3);
      }
    }
  }
  let s = sign(d.z);
  var k = floor(o.z / 0.92 + select(1.0, 0.0, s > 0.0));
  human(o, d, vec3f(0.7, 1.98, dz + 0.15), fract(vS * 71.0), amb, &t, &c);
  var i = 0;
  loop {
    if (!(i < 7)) {
      break;
    }
    let z = k * 0.92;
    let q = (z - o.z) * iv.z;
    if ((z - o.z) * s > d.z * s * t + 0.3 || (z - o.z) * s > 6.0) { break; }
    if (abs(z) > dz - 0.3) { continue; }
    if (q > 0.02 && q < t) {
      let p = o + d * q;
      let x = abs(p.x);
      if (abs(x - 0.8) < 0.36 && p.y < 1.62) {
        t = q;
        c = select(sc, vec3f(0.5, 0.3, 0.03) * amb, p.y > 1.575);
      } else if (abs(x - 0.42) < 0.017) {
        t = q;
        c = vec3f(0.7, 0.42, 0.04) * amb;
      }
    }
    for (var j = 0; j < 2; j++) {
      let g = select(-1.0, 1.0, j == 0);
      let h = h1(k * 3.7 + g * 1.3 + vS * 91.0);
      if (h > 0.42) { human(o, d, vec3f(g * select(0.93, 0.62, h > 0.7), 1.96, z + 0.2), h, amb, &t, &c); }
    }
    let m = h1(k * 5.1 + vS * 37.0);
    if (m > 0.74) { human(o, d, vec3f((m - 0.87) * 2.4, 2.34, z + 0.4), m, amb, &t, &c); }
    continuing {
      i++;
      k += s;
    }
  }
  return c;
}

#else
// вход: салоны тёмные, полная версия собирается после (upg в main.js)
fn cabin(o: vec3f, d: vec3f, sz: f32, R: f32, ty: f32, drv: bool, amb: vec3f) -> vec3f {
  return vec3f(0.04) * amb;
}

fn salon(o: vec3f, d: vec3f, R: f32, dz: f32, lt: f32, am: vec3f, wd: f32) -> vec3f {
  return vec3f(0.05) * am + vec3f(1.0, 0.9, 0.72) * lt * 0.3;
}

#endif
#endif

fn main() {
#include "../../shaders/common/clip-discard.wgsl"
#ifdef DEPTH
  O = vec4f(1);
#else
  let N = normalize(vN);
  var V = uCam - vP;
  let dist = length(V);
  V /= dist;
  let w = vK.w;
  let nv = max(dot(N, V), 0.0);
  let fr = pow(1.0 - nv, 5.0);
  let fl = vA.z;
  let leg = fl > 0.5 && fl < 1.5;
  let fb = select(max(i32(fl + 0.5) - 2, 0), 8, leg);
  let snowy = fl > 17.5;
  var S: f32;
  if (dot(N, uSun) > 0.0) {
    S = shadow(vP, N);
  } else {
    S = 0.0;
  }
  var L = lamps(vP, N);
  let r = reflect(-V, N);
  var c = vK.rgb;
  var q: vec3f;
  L *= 0.85 / (1.0 + 0.25 * dot(L, vec3f(0.33)));
  var sn = 0.0;
#ifdef LITE
  sr_ = streetOf(r, 0.21);
#endif
  // грязь снизу, зимой светлая от реагентов; снег и иней сверху
  let hs = fract(vS * 57.3);
  var nz: f32;
  if (dist < 60.0) {
    nz = n2(vL.zy * vec2f(3.0, 7.0) + vS * 50.0) * 0.6 + n2(vL.zx * 9.0 + vS * 20.0) * 0.4;
  } else {
    nz = 0.5;
  }
  let dt = smoothstep(0.8, 0.12, vL.y + nz * 0.35 - 0.1) * (0.08 + 0.42 * hs * hs * hs + 0.35 * uWinter + 0.22 * uWet);
  let dc = mix(vec3f(0.13, 0.11, 0.09), vec3f(0.36, 0.36, 0.37), uWinter);
  if (uWinter > 0.0 && w < 0.6 && w != 0.3) {
    let k = select(0.32 * hs, 1.0, snowy);
    sn = uWinter * k * smoothstep(0.45, 0.8, N.y + (nz - 0.5) * 0.7) * step(0.5, vL.y);
  }
  let sun0 = pow(max(dot(r, uSun), 0.0), 700.0) * S;
  // краска: слой цвета с металлическим отливом и лак сверху
  if (w < 0.2 || abs(w - 0.451) < 0.002) {
    if (w < 0.2) {
      let i = i32(vS * 8.2) % 8;
      var chosen: vec3f;
      if (vS > 0.965) {
        chosen = vec3f(0.86, 0.52, 0.02);
      } else {
        chosen = PC[i + select(0, 8, fract(vS * 131.0) > 0.55)];
      }
      c *= chosen;
    }
    var met = select(0.12, 0.55, w < 0.2 && vS <= 0.965);
    c *= mix(1.0, 0.2, smoothstep(-0.35, -0.8, N.y));
    c = mix(c, dc, dt);
    met *= 1.0 - dt;
    let ao = mix(1.0, mix(0.42, 1.0, smoothstep(0.12, 0.85, vL.y)), 1.0 - max(N.y, 0.0));
    q = litS(c, N, ao, S, L) * (1.0 - met * 0.45)
      + c * met * (street(normalize(r + N * 0.7), 0.35) * 1.25 + uSunC * S * pow(max(dot(r, uSun), 0.0), 24.0) * 0.9);
    let gl = (1.0 - dt * 0.9) * (1.0 - sn);
    var rn = r;
    if (uWet > 0.05 && dist < 14.0) {
      let u = vL.xz * 70.0;
      rn = normalize(r + vec3f(n2(u) - 0.5, 0.0, n2(u + 9.0) - 0.5) * 0.35 * uWet);
    }
    q = mix(q, street(rn, 0.012), (0.075 + 0.925 * fr) * gl) + uSunC * sun0 * 14.0 * gl;
    if (sn > 0.0) { q = mix(q, litS(vec3f(0.8, 0.84, 0.9), N, 1.0, S, L), smoothstep(0.15, 0.6, sn)); }
    // стекло
  } else if (abs(w - 0.3) < 0.01) {
    let R = vK.g * 3.0;
    let am = uAmbT * 0.8 + uAmbB * 0.4 + L * 0.3 + uSunC * S * 0.3;
    if (vK.b > 0.7 && vK.b < 0.9) {
      let bt = vK.b > 0.8;
      var d = -V;
      d = vec3f(d.x * vA.x - d.z * vA.y, d.y, d.x * vA.y + d.z * vA.x);
      var lt: f32;
      if (fl > 0.5) {
        lt = max(smoothstep(0.12, 0.35, uNight), 0.35 * uWinter);
      } else {
        lt = 0.0;
      }
      if (dist < select(75.0, 25.0, uFast > 0.5)) {
        q = salon(
          vL - vec3f(0, select(0.0, vK.g * 4.0, bt), 0),
          d,
          select(R, 2.95, bt),
          vK.r * select(8.0, 40.0, bt),
          lt,
          am,
          max(1.14, abs(vL.x) - 0.1)
        );
      } else {
        q = vec3f(0.05) * am + vec3f(1.0, 0.9, 0.72) * lt * 0.3;
      }
      q *= 0.85;
    } else if (R > 0.1) {
      var d = -V;
      let o = vL;
      d = vec3f(d.x * vA.x - d.z * vA.y, d.y, d.x * vA.y + d.z * vA.x);
      if (dist < select(45.0, 16.0, uFast > 0.5)) {
        q = cabin(o, d, vK.r * 6.0 - 3.0, R * vA.w, vK.b, ((fb & 8) != 0 && fl > 1.5) || leg, am);
      } else {
        q = vec3f(0.035) * am;
      }
      let z = vK.r * 6.0 - 3.0;
      q *= select(0.82, 0.3, vK.b < 0.3 && vL.z < z - 0.25 && hs > 0.45);
    } else {
      q = vec3f(0.03) * am;
    }
    let F = 0.085 + 0.915 * fr;
    q = mix(q, street(r, 0.008), F) + uSunC * sun0 * 18.0;
    if (snowy) {
      q = mix(q, litS(vec3f(0.72, 0.77, 0.84), N, 1.0, S, L), uWinter * smoothstep(0.25, 0.6, nz * 0.5 + 0.35 * N.y + 0.1));
    }
    q = mix(q, litS(dc, N, 1.0, S, L), dt * 0.35);
  } else if (abs(w - 0.64) < 0.005) {
    q = c * street(r, 0.03) * 1.15 + uSunC * sun0 * 9.0;
    q = mix(q, litS(dc, N, 1.0, S, L), dt * 0.6);
  } else if (abs(w - 0.52) < 0.004) {
    c = mix(vec3f(0.022), dc * 0.6, min(0.6, dt * 0.45 + 0.1 * hs));
    q = litS(c, N, 1.0, S, L) + street(r, 0.4) * 0.03;
    // диск: спицы в глубине обода, за ними тормоз; рисунок у каждой машины свой, .533 — штампованный с колпаком
  } else if (abs(w - 0.53) < 0.0045) {
    let u = vK.xy * 2.0 - 1.0;
    let R = length(u);
    let px = fwidth(R) + 0.012;
    var m: f32;
    var sd_ = 0.0;
    let st = w > 0.5315;
    var mc = select(mix(vec3f(0.48, 0.49, 0.51), vec3f(0.05), step(0.62, hs) * step(hs, 0.86) * 0.9), vec3f(0.3, 0.305, 0.31), st);
    var bk = vec3f(0.012);
    var far_ = true;
#ifndef LITE
    if (dist < 26.0) {
      far_ = false;
      var d = -V;
      d = vec3f(d.x * vA.x - d.z * vA.y, d.y, d.x * vA.y + d.z * vA.x);
      let of0 = clamp(d.zy / max(abs(d.x), 0.12), vec2f(-3.0), vec2f(3.0));
      let b = u + of0 * 0.34;
      let rb = length(b);
      let z = 1.0 - smoothstep(16.0, 26.0, dist);
      if (st) {
        m = stl(u, px);
      } else {
        m = spk(u, px);
      }
      if (st) {
        sd_ = 0.0;
      } else {
        sd_ = max(spk(u + of0 * 0.09, px) - m, 0.0);
      }
      if (rb < 0.64 && rb > 0.2) {
        bk = vec3f(0.2, 0.19, 0.185) * (0.75 + 0.25 * sin(rb * 90.0));
      } else {
        bk = vec3f(0.012);
      }
      let ca = abs(atan2(b.y, b.x + 0.0001) - select(0.6, 2.5, vL.z > 0.0));
      if (ca < 0.42 && rb > 0.34 && rb < 0.74) {
        bk = select(vec3f(0.075), vec3f(0.3, 0.01, 0.008), hs < 0.07);
      }
      bk *= 0.55 * z;
    }
#endif
    if (far_) { m = 0.52 * step(0.2, R) + step(R, 0.2); }
    m = max(m, smoothstep(0.87 - px, 0.87, R)) * (1.0 - smoothstep(0.985 - px, 0.985, R));
    mc = mix(mc, dc, dt * 0.6);
    let Nr = normalize(N + (vec3f(vA.y, 0.0, vA.x) * u.x + vec3f(0, 1, 0) * u.y) * select(0.35, -0.6, R > 0.86));
    let bc = mix(bk, mc * 0.3, sd_);
    q = mix(litS(bc, N, 0.55, S, L), litS(mc * 0.55, Nr, 0.85, S, L) + mc * street(reflect(-V, Nr), 0.2) * 0.6, m);
    // номер: буква, три цифры, две буквы и регион
  }
#ifndef LITE
  else if (abs(w - 0.56) < 0.002) {
    let u = vK.xy;
    c = vec3f(0.72, 0.73, 0.72);
    if (dist < 22.0) {
      let b = min(u, 1.0 - u) * vec2f(4.6, 1.0);
      var k = step(min(b.x, b.y), 0.05);
      if (abs(u.x - 0.755) < 0.006) { k = 1.0; }
      var t = 0.0;
      if (u.x < 0.75) {
        let x = (u.x - 0.045) / 0.115;
        let i = i32(x);
        if (i < 6 && x > 0.0) {
          let h = h1(vS * 977.0 + f32(i) * 3.1);
          let g = select(i32(h * 9.99), 10 + i32(h * 11.99), i == 0 || i > 3);
          let bg = i > 0 && i < 4;
          t = gly(g, vec2f(fract(x) * 1.3 - 0.12, (u.y - 0.18) / select(0.5, 0.66, bg)));
        }
      } else {
        let x = (u.x - 0.785) / 0.095;
        let i = i32(x);
        if (i < 2 && x > 0.0) {
          var chosen2: i32;
          if (i == 0) {
            if (hs < 0.5) {
              chosen2 = 7;
            } else {
              chosen2 = 9;
            }
          } else {
            chosen2 = 8;
          }
          t = gly(chosen2, vec2f(fract(x) * 1.3 - 0.12, (u.y - 0.42) / 0.42));
        }
        if (u.y > 0.14 && u.y < 0.3 && u.x > 0.8 && u.x < 0.95) { t = max(t, 0.4); }
      }
      k = max(k, t);
      c = mix(c, vec3f(0.02), k * smoothstep(22.0, 12.0, dist));
    }
    c = mix(c, dc, dt * 0.7);
    q = litS(c, N, 1.0, S, L) + c * uNight * select(0.0, 0.35, (fb & 8) != 0);
    // маршрутный указатель: номер и бегущая строка точками
  } else if (abs(w - 0.55) < 0.004) {
    let u = vK.xy * vec2f(64.0, 16.0);
    let f = fract(u) - 0.5;
    let g = (floor(u) + 0.5) / vec2f(64.0, 16.0);
    let n = floor(hs * 89.0) + 1.0;
    var a = 0.0;
    for (var i = 0; i < 2; i++) {
      let dg = select(i32(cycle(n, 10.0)), i32(n / 10.0), i == 0);
      if (i == 0 && dg == 0) { continue; }
      a = max(a, gly(dg, vec2f((g.x - 0.06 - f32(i) * 0.13) / 0.105, (g.y - 0.12) / 0.76)));
    }
    if (g.x > 0.38 && g.x < 0.96) {
      let x = (g.x - 0.38) / 0.047;
      let i = i32(x);
      a = max(
        a,
        gly(10 + i32(h1(f32(i) + hs * 77.0) * 11.0), vec2f(fract(x) * 1.25 - 0.1, (g.y - 0.28) / 0.46)) * step(
          0.12,
          h1(f32(i) * 3.0 + hs * 31.0)
        )
      );
    }
    var dot_: f32;
    if (dist < 16.0) {
      dot_ = smoothstep(0.46, 0.3, length(f));
    } else {
      dot_ = 0.55;
    }
    q = vec3f(0.012) + vec3f(1.0, 0.5, 0.06) * a * dot_ * mix(2.2, 4.0, uNight) * select(0.0, 1.0, fl > 0.5);
    q = mix(q, street(r, 0.02), 0.03 + 0.7 * fr);
    // решётка: ламели, соты или вертикальные прутья
  } else if (abs(w - 0.58) < 0.002) {
    let u = vK.xy;
    let b = vK.z;
    var k: f32;
    let f = fwidth(u) * vec2f(1.0, 8.0) + 0.001;
    if (b < 0.2) {
      let g = fract(u * vec2f(22.0, 5.0));
      k = 0.35 * step(0.25, g.x) * step(0.3, g.y);
      k = 0.3 - k;
    } else if (b < 0.4) {
      let x = abs(fract(u.x * 26.0) - 0.5);
      k = smoothstep(0.2, 0.12, x) * (0.3 + 0.45 * u.y);
    } else {
      let y = fract(u.y * select(6.0, 4.0, b < 0.6));
      k = smoothstep(0.66, 0.74, y) * smoothstep(1.0, 0.93, y) * select(0.6, 0.35, b < 0.6);
    }
    k = mix(k, 0.3, clamp(fwidth(u.x * 20.0) * 1.4 - 0.3, 0.0, 1.0));
    let ed = step(min(min(u.x, 1.0 - u.x) * 7.0, min(u.y, 1.0 - u.y)), 0.09);
    k = max(k, select(0.0, ed, b > 0.65));
    c = mix(vec3f(0.01), select(vec3f(0.06), vec3f(0.5), b > 0.45 || (b > 0.2 && b < 0.4)), k);
    q = litS(c * 0.5, N, 1.0, S, L) + c * street(r, 0.12) * 0.8;
    q = mix(q, litS(dc, N, 1.0, S, L), dt * 0.4);
    // вместо цвета тут координаты рисунка
  }
#else
  else if (abs(w - 0.56) < 0.002 || abs(w - 0.55) < 0.004 || abs(w - 0.58) < 0.002) {
    c = select(vec3f(0.03), vec3f(0.6), abs(w - 0.56) < 0.002);
    q = litS(mix(c, dc, dt * 0.6), N, 1.0, S, L);
  }
#endif
  else if (abs(w - 0.59) < 0.002) {
    let g = floor(vK.xy * vec2f(26.0, 2.0));
    var chosen3: vec3f;
    if (cycle(g.x + g.y, 2.0) < 0.5) {
      chosen3 = vec3f(0.02);
    } else if (c.z > 0.5) {
      chosen3 = c;
    } else {
      chosen3 = vec3f(0.8, 0.5, 0.03);
    }
    q = litS(chosen3, N, 1.0, S, L);
    q = mix(q, street(r, 0.05), 0.05 + 0.9 * fr);
    // фара: отражатель за стеклом
  } else if (abs(w - 0.93) < 0.004) {
    let u = vK.xy;
    let b = vK.z;
    let on = (fb & 8) != 0;
    let nt = uNight > 0.2 || uSun.y < 0.16;
    var em = vec3f(0);
    let hc = mix(vec3f(1.0, 0.8, 0.55), vec3f(0.86, 0.93, 1.0), step(0.45, hs));
    var k: f32;
    if (b > 0.85) {
      let R = length(u - 0.5) * 2.0;
      k = smoothstep(1.0, 0.9, R) * (0.22
        + 0.5 * smoothstep(0.2, 0.95, R) * (0.75 + 0.25 * sin(u.x * 70.0))
        + 0.5 * smoothstep(0.28, 0.2, R) * smoothstep(0.08, 0.16, R)
        + 0.25 * smoothstep(0.1, 0.5, u.y - 0.4 * u.x));
      if (on && (nt || uWinter + uWet > 0.4) && b > 0.95) {
        em = hc * mix(2.0, 16.0, uNight) * smoothstep(1.0, 0.2, R);
      }
      if (R > 0.9) { k = select(1.2, 0.03, b < 0.95); }
    } else {
      // тёмный корпус, линза ближнего, чаша дальнего, полоска ходовых огней: снизу или сверху с загибом
      let a = vec2f((u.x - 0.63) * 3.6, u.y - 0.5);
      let e = vec2f((u.x - 0.33) * 3.6, u.y - 0.52);
      let R = length(a);
      let Q = length(e);
      let D = min(min(u.x * 3.6, (1.0 - u.x) * 3.6), min(u.y, 1.0 - u.y));
      k = 0.035 + 0.1 * smoothstep(0.12, 0.03, D);
      k = mix(k, 0.8 + 0.35 * a.y, smoothstep(0.36, 0.34, R) * smoothstep(0.27, 0.29, R));
      k = mix(k, 0.12 + 0.5 * smoothstep(0.1, -0.25, a.y + a.x * 0.4), smoothstep(0.27, 0.25, R));
      k = mix(k, 0.35 + 0.75 * smoothstep(0.05, 0.3, Q) * (0.6 + 0.4 * sin(atan2(e.y, e.x) * 12.0)), smoothstep(0.3, 0.28, Q));
      let hi = b > 0.31;
      var drl: f32;
      if (hi) {
        drl = max(
          smoothstep(0.05, 0.03, abs(u.y - 0.85)) * step(0.08, u.x),
          smoothstep(0.05, 0.03, abs(u.x * 3.6 - 3.35)) * step(0.2, u.y) * step(u.y, 0.88)
        );
      } else {
        drl = smoothstep(0.055, 0.03, abs(u.y - 0.13)) * step(0.06, u.x) * step(u.x, 0.95);
      }
      k = mix(k, 0.75, drl * 0.8);
      if (on) {
        var chosen4: vec3f;
        if (nt) {
          chosen4 = hc * mix(3.0, 17.0, uNight) * (smoothstep(0.3, 0.05, R) + 0.35 * smoothstep(0.3, 0.05, Q));
        } else {
          chosen4 = hc * 0.5 * smoothstep(0.3, 0.1, R) * uWet;
        }
        em = vec3f(1.0, 0.97, 0.92) * drl * mix(2.6, 3.4, uNight) + chosen4;
      }
    }
    if (uNight > 0.25 && on && (b < 0.85 || b > 0.95)) { em += hc * select(0.8, 0.07, b < 0.85); }
    q = litS(vec3f(0.16) * k, N, 1.0, S, L)
      + vec3f(0.8) * k * k * street(normalize(r + vec3f(u.x - 0.5, u.y - 0.5, 0.0) * 0.7), 0.1) * 0.8;
    q = mix(q, street(r, 0.01), 0.05 + 0.95 * fr) + uSunC * sun0 * 12.0 + em;
    if (on && b < 0.85 && u.x > 0.84) {
      let t = select(4, 2, vL.x > 0.0);
      if ((fb & t) != 0 && fract(uTime * 1.45 + vS) < 0.5) {
        q = vec3f(1.0, 0.42, 0.03) * mix(4.0, 7.0, uNight);
      }
    }
    q = mix(q, litS(dc, N, 1.0, S, L), dt * 0.35);
    // задний фонарь: габарит, стоп, поворотник, задний ход
  } else if (abs(w - 0.96) < 0.004) {
    let u = select(vK.xy, vK.yx, vK.z > 0.5);
    let b = vK.z;
    let on = (fb & 8) != 0;
    let br = on && (fb & 1) != 0;
    let nt = uNight > 0.12 || uSun.y < 0.2 || uWinter + uWet > 0.5;
    let D = min(min(u.x, 1.0 - u.x) * select(1.0, 2.6, b < 0.2), min(u.y, 1.0 - u.y) * select(1.6, 1.0, b < 0.2));
    let rb = 0.8 + 0.2 * sin(u.x * 90.0) * step(dist, 18.0);
    let am = step(0.44, u.y) * step(u.y, 0.6) * step(0.1, D + 0.02) * step(select(0.0, 0.3, b < 0.2), u.x);
    let wt = step(0.14, u.y) * step(u.y, 0.32) * step(u.x, select(0.62, 0.34, b < 0.2)) * step(0.1, D);
    let gd = smoothstep(0.05, 0.09, D) * smoothstep(0.2, 0.15, D);
    if (am > 0.5) {
      c = vec3f(0.33, 0.12, 0.05);
    } else if (wt > 0.5) {
      c = vec3f(0.36, 0.35, 0.35);
    } else {
      c = mix(vec3f(0.16, 0.004, 0.004), vec3f(0.34, 0.01, 0.008), gd);
    }
    q = litS(c * rb, N, 1.0, S, L);
    var em = vec3f(0);
    if (am > 0.5) {
      let t = select(4, 2, vL.x > 0.0);
      if (on && (fb & t) != 0 && fract(uTime * 1.45 + vS) < 0.5) {
        em = vec3f(1.0, 0.4, 0.02) * mix(4.0, 7.0, uNight);
      }
    } else if (wt < 0.5) {
      em = vec3f(1.0, 0.03, 0.018) * (select(0.0, mix(0.8, 1.5, uNight) * (0.35 + 1.5 * gd), on && nt)
        + select(0.0, mix(4.0, 7.5, uNight) * (0.5 + 0.7 * gd), br));
    }
    q = mix(q + em, street(r, 0.02), 0.04 + 0.8 * fr) + uSunC * sun0 * 8.0;
    q = mix(q, litS(dc, N, 1.0, S, L), dt * 0.4);
  } else if (w > 0.6) {
    var e = select(0.9, 7.0, uNight > 0.3);
    if (abs(w - 0.8) < 0.03) {
      let t = fract(uTime * 1.7 + select(0.0, 0.5, c.b > c.r));
      e = select(0.3, mix(5.0, 14.0, uNight), vS > 0.5 && fract(t * 4.0) < 0.6 && t < 0.5);
    } else if (w < 0.75) { e = mix(0.9, 5.0, uNight); }
    if (fl < 0.5 || snowy) { e = 0.5; }
    q = c * e;
  } else {
    c = mix(c, dc, dt * 0.6);
    if (sn > 0.0) { c = mix(c, vec3f(0.8, 0.84, 0.9), sn); }
    q = litS(c, N, 1.0, S, L) + street(r, 0.35) * (0.02 + 0.12 * fr);
  }
  O = vec4f(q, 1);
#endif
}
