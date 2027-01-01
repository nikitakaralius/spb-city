// поверхности земли и предметов, мокрые и сухие
in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vM: i32;
out O: vec4f;
uniform uRas: texture_2d<f32>;
uniform uRasS: vec2f;
#ifndef LM
// шумы этого шейдера берём готовыми из слоя 13: вставленные в код n2 и fbm удваивали время его сборки
fn n2t(p: vec2f) -> f32 {
  return textureSampleLevel(uMt, uMtSampler, p * 0.0625, 13, 0.0).b;
}

fn fbt(p: vec2f) -> f32 {
  return textureSampleLevel(uMt, uMtSampler, p * 0.0625, 13, 0.0).r;
}

#define n2 n2t
#define fbm fbt
#endif
#ifdef LM
#include "../materials/env-reflection.wgsl"
#endif
#ifdef WETR
uniform uRefl: texture_2d<f32>;
uniform uRes: vec2f;
uniform uRon: f32;
uniform uSsr: f32;
uniform uLs: array<vec4f, 10>;

// мокрая земля: лужи, круги от капель, отражение улицы
fn wet(col_in: vec3f, V: vec3f, k: f32, d: f32, px: f32, pud_in: f32) -> vec3f {
  var col = col_in;
  var pud = pud_in;
  pud *= k;
  var nn = vec2f(n2(vP.xz * 1.7 + uTime * 0.6) - 0.5, n2(vP.xz * 1.7 - uTime * 0.6 + 7.0) - 0.5) * 0.05;
  if (px < 0.03) {
    for (var i = 0; i < 2; i++) {
      let q = vP.xz * select(3.1, 2.3, i == 0) + f32(i) * 5.3;
      let id = floor(q);
      let f = fract(q) - 0.5;
      let r = h2(id);
      let ph = fract(uTime * (0.9 + r * 0.5) + r * 7.0);
      let l = length(f);
      let w = sin((l - ph * 0.45) * 55.0) * smoothstep(0.09, 0.0, abs(l - ph * 0.45)) * (1.0 - ph);
      nn += f / max(l, 0.03) * w * 0.22;
    }
  }
  let N = normalize(vec3f(nn.x * (1.0 - pud * 0.4), 1.0, nn.y * (1.0 - pud * 0.4)));
  let F = 0.03 + 0.97 * pow(1.0 - max(dot(N, V), 0.0), 5.0);
  var r = reflect(-V, N);
  r.y = abs(r.y);
  var rf = sky(r);
  if (uRon > 0.5) {
    var uv = fragCoord.xy / uRes;
    uv.y = 1.0 - uv.y;
    let o = vec2f(-N.x, -N.z) * vec2f(0.3, 0.5) * min(1.0, 14.0 / d + 0.12);
    let j = h2(fragCoord.xy) - 0.5;
    let sp = mix(0.075, 0.006, pud);
    var a = vec3f(0);
    for (var i = 0; i < 4; i++) {
      a += min(
        textureSample(
          uRefl,
          uReflSampler,
          clamp(
            uv + o + vec2f((h2(fragCoord.yx + f32(i)) - 0.5) * sp * 0.16, (f32(i) - 1.5 + j) / 2.0 * sp),
            vec2f(0.002),
            vec2f(0.998)
          )
        ).rgb,
        vec3f(5.0)
      );
    }
    rf = a * 0.25;
  } else {
    // без зеркального прохода: дома темнее неба, под фонарями тёплые полосы от десяти ближних фонарей (uLs: x, z, высота, цвет)
    // подсвеченные дома вокруг: тёплая полоса у горизонта, рваная по направлению
    rf *= mix(0.5, 1.0, smoothstep(0.02, 0.45, r.y));
    if (uNight > 0.05) {
      let an = atan2(r.x, r.z) * 7.0;
      let hb = mix(h1(floor(an)), h1(floor(an) + 1.0), smoothstep(0.3, 0.7, fract(an)));
      rf += vec3f(1.0, 0.66, 0.34) * uNight * (0.05 + 0.27 * hb) * smoothstep(0.12 + 0.3 * hb, 0.02, r.y);
    }
  }
  // полосы от фонарей нужны и там, где зеркало есть: в плёнке воды зеркальная картинка рвётся рябью и длинных полос не даёт
  if (uNight > 0.05) {
    {
      let r_ = normalize(mix(reflect(-V, vec3f(0, 1, 0)), r, 0.35));
      let l = length(r_.xz) + 1.0e-4;
      let e = r_.y / l;
      let rd = r_.xz / l;
      var a = vec3f(0);
      for (var i = 0; i < 10; i++) {
        let q = uLs[i].xy - vP.xz;
        let L = length(q) + 0.5;
        let c = (q.x * rd.y - q.y * rd.x) / L;
        let d = (uLs[i].z - vP.y) / L - e;
        a += mix(vec3f(1.0, 0.8, 0.55), vec3f(1.0, 0.56, 0.24), uLs[i].w) * exp(-c * c * mix(1100.0, 2400.0, pud)
          - d * d * mix(9.0, select(30.0, 12.0, uRon > 0.5), pud)) * step(0.0, dot(q, rd)) / (1.0 + L * 0.02);
      }
      col += a * (0.1 + F) * uNight * (0.35 + 0.65 * uNight) * k * uWet * mix(6.5, select(11.0, 5.5, uRon > 0.5), pud) * (0.75
        + 0.5 * n2(vP.xz * vec2f(3.1, 2.7)));
    }
  }
  let w_ = clamp(F * mix(0.62, 1.0, pud) + select(0.13, 0.05, uRon > 0.5) * pud, 0.0, 1.0) * k * uWet;
  if (uRon < 0.5) { Rk = max(Rk, w_ * mix(0.4, 1.0, pud)); }
  return mix(col, rf, w_);
}

#endif
// шов шириной w клетки, усреднённый по следу пикселя f: рисунок мощения виден до горизонта и не рябит
var<private> dX_: vec2f;
var<private> dY_: vec2f;

#include "./paving.wgsl"
fn asphalt(p: vec2f, px: f32) -> vec3f {
  let a = fbm(p * 0.13);
  let b = mix(h2(floor(p * 70.0)), 0.5, smoothstep(0.004, 0.016, px));
  var c = vec3f(0.088, 0.088, 0.091) * (0.75 + 0.55 * a + (b - 0.5) * 0.5);
  let pt = smoothstep(0.62, 0.64, n2(floor(p * 0.12) + 0.5 + n2(p * 0.7) * 0.0));
  c *= 1.0 - 0.16 * pt;
  {
    let w = mat2x2f(0.97, 0.24, -0.24, 0.97) * p;
    let g = floor(w / vec2f(9.0, 6.0));
    let h = h2(g + 31.0);
    let q = fract(h * 37.0);
    let z = abs(w - (g + vec2f(0.3 + 0.4 * q, 0.3 + 0.4 * fract(h * 91.0))) * vec2f(9.0, 6.0))
      - vec2f(0.5 + 2.2 * fract(h * 53.0), 0.4 + 1.1 * q);
    let d = max(z.x, z.y);
    let e = max(px, 0.01);
    if (h < 0.34) {
      c = mix(
        c * (1.0 - 0.45 * smoothstep(0.05 + e, 0.03 - e * 0.5, abs(d)) * smoothstep(0.08, 0.02, px)),
        c * select(1.28, 0.72, h < 0.2),
        smoothstep(e, -e, d) * 0.8
      );
    }
    if (px < 0.09) {
      let l = abs(n2(p * 0.1 + n2(p * 0.6) * 0.12 + 40.0) - 0.5) * 8.0;
      c = mix(c, vec3f(0.022), smoothstep(0.05 + px, 0.02, l) * step(0.5, n2(p * 0.07 + 7.0)) * 0.6 * smoothstep(0.09, 0.03, px));
    }
  }
  c = mix(c, vec3f(0.55, 0.58, 0.64) * (0.55 + 0.5 * fbm(p * 0.7)), uWinter * smoothstep(0.42, 0.62, fbm(p * 0.22 + 9.0)) * 0.55);
  let q = floor(p / 15.0);
  let o = (q + 0.15 + 0.7 * vec2f(h2(q + 3.0), h2(q + 9.0))) * 15.0;
  let z = abs(fract((p - o) * 9.0) - 0.5);
  let d = length(p - o);
  let e = max(px, 0.008);
  var l: vec3f;
  if (d > 0.35) {
    l = vec3f(0.02);
  } else {
    var chosen: f32;
    if (d > 0.29) {
      chosen = 0.8;
    } else {
      chosen = 0.5 + 0.5 * mix(step(0.17, min(z.x, z.y)), 0.6, smoothstep(0.01, 0.03, px));
    }
    l = vec3f(0.078, 0.074, 0.07) * chosen;
  }
  return mix(c, l, smoothstep(0.39 + e, 0.39 - e, d) * step(0.35, h2(q + 5.0)) * smoothstep(0.12, 0.05, px));
}

// снег под ногами: натоптанные тропы, следы, на больших площадях полосы от трактора с валиками по краям; g — доля газона
fn snowY(p: vec2f, px: f32, g: f32, c: vec3f) -> vec3f {
  let a = fbm(p * 0.5);
  let t = n2(p * 1.3);
  var s = vec3f(0.7, 0.75, 0.84) * (0.76 + 0.28 * a);
  let w = p + vec2f(n2(p * 0.06), n2(p * 0.06 + 9.0)) * 14.0;
  let u = abs(n2(w * 0.028 + 3.0) - 0.5);
  let v = abs(n2(w * 0.035 + 17.0) - 0.5);
  let e = min(px * 0.03, 0.05);
  var h = (smoothstep(0.05 + e, 0.022 - e * 0.4, u) + smoothstep(0.055 + e, 0.026 - e * 0.4, v) * 0.8) * (1.0 - 0.8 * g);
  h = min(h, 1.0);
  let sq = max(
    max(smoothstep(165.0, 140.0, length(p)), smoothstep(135.0, 115.0, length(p - vec2f(-470.0, 560.0)))),
    smoothstep(110.0, 90.0, length(p - vec2f(480.0, 470.0)))
  ) * (1.0 - smoothstep(0.0, 0.1, g));
  if (sq > 0.0) {
    var q = vec2f(p.x * 0.809 - p.y * 0.588, p.x * 0.588 + p.y * 0.809);
    q.x += (n2(p * 0.35) - 0.5) * 0.5;
    let z = vec2f(q.x / 8.0, q.y / 8.0);
    let f = fract(z);
    let k = max(
      step(h2(vec2f(floor(z.x), 3.0)), 0.42) * smoothstep(0.0, 0.03 + px * 0.1, min(f.x, 1.0 - f.x)),
      step(h2(vec2f(floor(z.y), 8.0)), 0.14) * smoothstep(0.0, 0.03 + px * 0.1, min(f.y, 1.0 - f.y))
    );
    let b = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) * 8.0;
    s = mix(s, vec3f(0.86, 0.9, 0.97), smoothstep(0.9, 0.2, b) * sq * (1.0 - k) * 0.8);
    let st = 0.32 + 0.3 * smoothstep(0.45, 0.75, n2(q * vec2f(0.12, 1.9))) + 0.25 * smoothstep(0.55, 0.7, a);
    h = mix(h, 0.0, k * sq);
    s = mix(s, mix(c, vec3f(0.6, 0.64, 0.71), st), k * sq);
  }
  s = mix(s, mix(c * 0.8 + 0.12, vec3f(0.5, 0.5, 0.52) * (0.8 + 0.4 * t), 0.55 + 0.3 * a), h * 0.8);
  if (px < 0.06) {
    let q = p * vec2f(2.6, 2.2) + vec2f(t, a);
    let f = (fract(q) - 0.5) * vec2f(1.6, 1.0);
    let i = floor(q);
    let r = h2(i);
    if (r > 0.8 - 0.3 * h) {
      s *= 1.0 - 0.26 * smoothstep(0.2, 0.1, length(f + vec2f(r - 0.8, 0.1))) * smoothstep(0.06, 0.02, px);
    }
  }
  return s;
}

fn grass(p: vec2f, px: f32) -> vec3f {
  let a = fbm(p * 0.21);
  let b = mix(n2(p * 13.0) * n2(p * 31.0) * 2.0, 0.46, smoothstep(0.012, 0.075, px))
    + (n2(p * 1.7) - 0.5) * 0.35 * smoothstep(0.7, 0.2, px);
  let d = smoothstep(0.55, 0.8, fbm(p * 0.083 + 3.0));
  var c = mix(vec3f(0.05, 0.076, 0.021), vec3f(0.092, 0.112, 0.036), a);
  c = mix(c, vec3f(0.125, 0.115, 0.05), d * 0.45) * (0.55 + 0.9 * b);
  c = mix(c, c * vec3f(1.45, 1.2, 0.9), smoothstep(0.5, 0.8, n2(p * 0.017 + 2.0)) * 0.6);
  if (px < 0.03) {
    let w = h2(floor(p * 3.1));
    let f = fract(p * 3.1) - 0.5 - (vec2f(h2(floor(p * 3.1) + 7.0), w) - 0.5) * 0.6;
    if (w > 0.93) {
      c = mix(c, vec3f(0.75, 0.6, 0.05), smoothstep(0.11, 0.07, length(f)) * smoothstep(0.03, 0.01, px));
    }
  }
  return mix(c, vec3f(0.72, 0.77, 0.86) * (0.85 + 0.2 * a), uWinter);
}

#ifdef WETR
#include "../puddle-layers.wgsl"
#endif
#ifdef DECAL
#include "../road-decal.wgsl"
#endif
#include "../../water/shaders/caustics.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  dX_ = dpdx(vP.xz);
  dY_ = dpdy(vP.xz);
  let pa = length(dpdx(vP));
  let pb = length(dpdy(vP));
  var px = max(pa, pb);
  if (abs(N.y) > 0.7) { px = min(px, 1.6 * sqrt(pa * pb)); }
  var k = lin(vK.rgb);
  var c = k;
  var ao = 1.0;
  var wk = 1.0;
  let m = vM;
  // итог: c·свет·kl + металл(mc)·km + небо в отражении·ke + ad; wg — может ли намокнуть
  var ad = vec3f(0);
  var mc = vec3f(0);
  let rv = reflect(-V, N);
  var kl = 1.0;
  var km = 0.0;
  var ro = 0.1;
  var ke = 0.0;
  var A = 1.0;
  var ro_ = 0.0;
  var wg = true;
  // решётки оград: в альфе рисунок*64 + высота*20 — 0 парковая с пиками, 1 сварная, 2 трезубцы
  if (m == 10 && vK.a < 0.99) {
    // лицо и изнанка лежат в одной плоскости: рисуем только сторону к зрителю, иначе мелькают
    if (dot(N, V) < 0.0) { discard; return; }
    let q = floor(vK.a * 255.0 + 0.5);
    let t = floor(q / 64.0);
    let H = (q - t * 64.0) * 0.05;
    let u = vT.x;
    let h = vT.y;
    var w = 0.01 + px * 0.35;
    var e = w + 0.012 + px * 0.3;
    var s: f32;
    if (t < 0.5) {
      s = 0.15;
    } else if (t < 1.5) {
      s = 0.1;
    } else {
      s = 0.34;
    }
    let x = abs(fract(u / s) - 0.5) * s;
    var a = 0.0;
    var b = w;
    if (t < 0.5) {
      b = select(w, mix(w * 0.2, w + 0.016, clamp((H - h) * 9.0, 0.0, 1.0)) * step(h, H - 0.02), h > H - 0.2);
    }
    // завитки Михайловского сада
    if (t > 2.5) {
      let s = 1.12;
      let g = floor(h / s);
      let X = (fract(u / s) - 0.5) * s;
      let Y = h - (g + 0.5) * s;
      let r = length(vec2f(X, Y));
      let f = atan2(Y, X) * mix(1.0, -1.0, cycle(floor(u / s) + g, 2.0));
      let d = abs(fract(r / 0.2 - f * 0.15915) - 0.5) * 0.2;
      w = 0.02 + px * 0.35;
      e = w + 0.02;
      a = smoothstep(e, w, min(select(abs(r - 0.52), d, r < 0.5), min(abs(r - 0.52), abs(h - 0.03))));
      a = max(a, smoothstep(0.1, 0.08, r));
    } else {
      a = smoothstep(b + 0.012 + px * 0.3, b, x);
      if (t > 1.5) {
        let y = (h - H * 0.4) / (H * 0.4);
        if (y > 0.0 && y < 1.0) { a = max(a, smoothstep(e, w, abs(x - 0.1 * sqrt(y)))); }
        a = max(a, smoothstep(e, w, abs(h - 0.05)));
        a = max(a, smoothstep(e, w, abs(h - H * 0.4)));
      } else {
        // пояс колец под пиками
        a = max(a, smoothstep(e + 0.008, w + 0.008, abs(h - 0.14)));
        a = max(a, smoothstep(e + 0.008, w + 0.008, abs(h - H + select(0.03, 0.32, t < 0.5))));
      }
      if (t < 0.5 && H > 2.1) {
        a = max(a, smoothstep(e + 0.006, w + 0.006, abs(length(vec2f(fract(u / 0.4) - 0.5, (h - H + 0.54) / 0.4)) - 0.42) * 0.4));
        a = max(a, smoothstep(e + 0.008, w + 0.008, abs(h - H + 0.76)));
      }
    }
    a *= mix(1.0, 0.5, smoothstep(0.02, 0.1, px));
    if (a < 0.5 && (px < 0.05 || h2(fragCoord.xy) > a)) { discard; return; }
  } else if (m == 10) {
    // рисунок: 0 кольца, 1 Мойка — сплетённые овалы, 2 прямые прутья
    let zz = floor(vT.y * 0.5 + 0.1);
    let u = vT.x;
    let h = vT.y - zz * 2.0;
    let H = 1.05;
    let post = abs(fract(u / 2.4) - 0.5) * 2.4;
    var a = 0.0;
    let w = 0.012 + px * 0.35;
    a = max(a, step(1.2 - 0.05 - w, post));
    a = max(a, smoothstep(w + 0.03, w, abs(h - 0.95)));
    a = max(a, smoothstep(w + 0.02, w, abs(h - 0.12)));
    a = max(a, smoothstep(w + 0.02, w, abs(h - 0.78)));
    var q = vec2f(fract(u / 0.36) - 0.5, (h - 0.45) / 0.36);
    var b = abs(length(q) - 0.42) * 0.36;
    if (zz == 1.0) {
      let y = 0.3 * cos(u * 10.472);
      let d = 1.0 / sqrt(1.0 + 9.87 * (1.0 - y * y * 11.11));
      b = min(abs(h - 0.45 - y), abs(h - 0.45 + y)) * d;
      q = vec2f(fract(u / 0.15) - 0.5, (h - 0.865) / 0.15);
      b = min(b - 0.006, abs(length(q) - 0.4) * 0.15);
      a = max(a, smoothstep(w + 0.016, w, b));
    } else {
      var chosen: f32;
      if (vK.r > 0.3 || zz == 2.0) {
        chosen = smoothstep(w + 0.012, w, abs(fract(u / 0.15) - 0.5) * 0.15);
      } else {
        chosen = max(smoothstep(w + 0.012, w, b), smoothstep(w + 0.012, w, abs(q.x) * 0.36));
      }
      a = max(a, chosen);
    }
    a *= mix(1.0, 0.55, smoothstep(0.03, 0.12, px));
    if (a < 0.5 && (px < 0.06 || h2(fragCoord.xy) > a)) { discard; return; }
  }
  if (m == 31) {
    if (px > 0.06) { discard; return; }
    let q = vT.x / 0.12;
    let i = floor(q);
    let r = h1(i + floor(vP.x + vP.z) * 0.0);
    let l = vT.y / (0.15 + 0.75 * r * n2(vec2f(vT.x * 0.55, 3.0)));
    if (l > 1.0 || abs(fract(q) - 0.5) > 0.46 * (1.0 - l * l) || r < 0.25) { discard; return; }
  }
#ifdef DEPTH
  O = vec4f(1);
#else
#ifdef DECAL
  if (m == 25) {
    O = vec4f(
      vec3f(0.012, 0.013, 0.016) + uAmbT * 0.02,
      min(1.0, vT.x * 1.5) * clamp((1.0 - abs(vT.y)) / max(fwidth(vT.y), 1.0e-4), 0.0, 1.0)
    );
    return;
  }
#endif
  // каждый вариант собирает только свои материалы: DECAL — разметка и провода, WETR — земля, LM — памятники, без метки — город
#ifdef DECAL
  // люк с паром
  if (m == 35) {
    if (N.y > 0.5) {
      let d = length(vT) * 0.55;
      if (d > 0.5) { discard; return; }
      let z = abs(fract(vP.xz * 9.0) - 0.5);
      c = mix(vec3f(0.02), vec3f(0.12, 0.108, 0.1), smoothstep(0.16, 0.24, min(z.x, z.y))) * smoothstep(0.0, 0.02, abs(d - 0.33));
      A = smoothstep(0.4 + px, 0.39, d);
      A = max(A, 0.5 * smoothstep(0.5, 0.4, d));
      wg = false;
    } else {
      let y = vT.y;
      let t = uTime * 0.55 + vK.r * 40.0;
      let n = fbm(vec2f(vP.x + vP.z + y * y * 0.8 * sin(t * 0.3), y * 2.1 - t) * 1.5);
      let w = 0.3 + 0.6 * y;
      let xx = (vT.x + 0.3 * sin(y * 3.0 + t * 0.7) * y + (n - 0.5) * 0.5 * y) / w;
      let a = exp(-xx * xx * 2.2) * smoothstep(1.0, 0.8, abs(vT.x)) * (0.15 + 0.85 * smoothstep(0.25, 0.7, n)) * smoothstep(
        0.0,
        0.12,
        y
      ) * smoothstep(1.0, 0.35, y) * abs(dot(N, V)) * (0.06 + 0.08 * uNight + 0.4 * uWinter + 0.2 * uWet) * smoothstep(
        0.8,
        3.0,
        length(uCam - vP)
      );
      if (a < 0.004) { discard; return; }
      O = vec4f(uAmbT * 0.9 + uSunC * 0.12 + lamps(vP, vec3f(0, 1, 0)) * 0.55, a);
      return;
    }
  } else if (m == 5) {
    let hw = abs(vK.r * 255.0 / 10.0 * 3.4) * 0.5;
    let ln = floor(vK.r * 25.5 + 0.5);
    var W = 0.0;
    let s = vT.x;
    let o = vT.y;
    let ow = vK.g > 0.5;
    let w = 0.075 + px * 0.3;
    let full = hw;
    let x = o;
    let rw = max(ln, 1.0);
    let bt = i32(vK.g * 255.0 + 0.5);
    let lw = select(3.4, vK.b * 255.0 / (8.0 * rw), (bt & 16) != 0);
    var lq: f32;
    var rq = road5(s, o, vK.b * 255.0 / 16.0, rw, lw, px, select(bt & 32, bt & 64, o > 0.0) != 0, &lq);
    rq *= vK.a;
    let pos = x / lw + rw * 0.5;
    let e = abs(pos - floor(pos + 0.5)) * lw;
    let id = floor(pos + 0.5);
    if (id > 0.5 && id < rw - 0.5) {
      let mid = !ow && abs(id - select(rw * 0.5, f32(bt & 15), (bt & 16) != 0)) < 0.3;
      let mode = i32(vK.r * 255.0 + 0.5) % 10;
      let customLine = mode == 2 || (mode == 1 && mid);
      var dsh: f32;
      if (customLine) {
        dsh = 0.0;
      } else {
        dsh = step(fract(s / select(12.0, 9.0, mid)), select(0.33, 0.66, mid));
      }
      W = smoothstep(w + px * 0.4, w - px * 0.4, e) * dsh;
    }
    W *= 0.55 + 0.45 * n2(vP.xz * 3.0);
    W *= smoothstep(0.35, 0.12, px);
    W *= 0.75 + 0.3 * n2(vP.xz * 0.7);
    W *= 1.0 - uWinter * 0.7 * fbm(vP.xz * 0.4);
    if (W < 0.03 && lq < 0.01) {
      if (rq.a < 0.02) { discard; return; }
      O = vec4f(vec3f(0), rq.a * (1.0 - 0.6 * uWet));
      return;
    }
    ov(&rq, vec3f(0.5, 0.5, 0.48), W);
    if (rq.a < 0.02) { discard; return; }
    c = rq.rgb / rq.a;
    A = rq.a;
    wg = false;
  } else if (m == 60) {
    c = vec3f(0.86, 0.86, 0.82);
    A = 0.96 * (1.0 - smoothstep(125.0, 275.0, length(uCam - vP))) * (1.0 - uWinter * 0.35);
    wg = false;
  } else if (m == 61) {
    let f = abs(fract(vT.y) - 0.5);
    c = select(vec3f(0.85, 0.85, 0.82), vec3f(0.79, 0.55, 0.09), vT.x > 0.5 && cycle(floor(vT.y), 2.0) > 0.5);
    let band = 1.0 - smoothstep(0.2, 0.29, f);
    A = band * 0.96 * (1.0 - smoothstep(125.0, 275.0, length(uCam - vP))) * (1.0 - uWinter * 0.35);
    wg = false;
  } else if (m == 6) {
    let z = fract(vT.y / 1.0);
    var W = smoothstep(0.02 + px, 0.0, abs(z - 0.5) - 0.25);
    let ye = cycle(floor(vT.y), 2.0) > 0.5;
    W *= 0.5 + 0.5 * n2(vP.xz * 2.5);
    W *= smoothstep(0.5, 0.2, px) * 0.8 + 0.2;
    W *= 1.0 - uWinter * 0.6 * fbm(vP.xz * 0.5);
    if (W < 0.03) { discard; return; }
    c = select(vec3f(0.66), vec3f(0.65, 0.5, 0.12), ye);
    A = W;
    wg = false;
  } else if (m == 7 || m == 13) {
    let o = abs(vT.y);
    let e = abs(o - 0.76);
    let r = smoothstep(0.04 + px * 0.5, 0.03, e);
    var g = select(vec3f(0.16, 0.14, 0.12), vec3f(0.12, 0.115, 0.11), m == 7);
    if (m == 7) {
      let q = vec2f(vT.x / 1.2, vT.y / 0.8);
      let f = fract(q);
      g *= (0.75 + 0.3 * h2(floor(q))) * select(
        1.0,
        0.6,
        min(min(f.x, 1.0 - f.x) * 1.2, min(f.y, 1.0 - f.y) * 0.8) < 0.02 + px * 0.3
      );
    } else {
      g *= 0.6 + 0.8 * h2(floor(vP.xz * 9.0));
      if (fract(vT.x / 0.6) < 0.4 && o < 1.3) { g = vec3f(0.2, 0.19, 0.18); }
    }
    if (m == 7) {
      if (o < 1.25) {
        A = 0.85;
      } else {
        A = 0.0;
      }
    } else {
      A = 1.0;
    }
    if (m == 7) {
      c = g * (0.55 + 0.45 * smoothstep(0.045, 0.115, e));
    } else {
      c = g;
    }
    kl = 1.0 - r;
    km = r;
    mc = select(vec3f(0.55), vec3f(0.21, 0.22, 0.23), m == 7);
    A = max(A * smoothstep(0.6, 0.2, px), r);
    wg = false;
  }
#elif defined(LM)
#include "../materials/lightmapped-material.wgsl"
#else
  var As = vec3f(0);
  var Sl = vec3f(0);
#if !defined(WETR) && !defined(LM)
  var Gr: vec3f;
  if (m == 8 || m == 12) {
    Gr = grass(vP.xz, px);
  } else {
    Gr = vec3f(0);
  }
#endif
#ifdef WETR
  var gl = 0.0;
  var gA = 0.0;
  var gS = 0.0;
  var low = 0.0;
  var gr_ = 0.0;
  var nA = vec2f(0);
  var nS = nA;
  // asphW и slabW вызываются в одном месте: каждая вставка — лишние секунды сборки
  var t = vec3f(0);
  var sl = 0.0;
  var g = 0.0;
  var a = 0.0;
  var s = 0.0;
  var tt = 0.0;
  var r = 0.0;
  var asz = 0.0;
  var sq = 0.0;
  var qs = m == 0 && vK.r > 0.4;
  var qa = m == 0 && !qs;
  if (m == 1 || m == 12) {
    let ru = vec2f(vT.x / 500.0, 1.0 - vT.y / 500.0);
    t = textureSample(uRas, uRasSampler, ru).rgb;
    if (px < 0.12) {
      let R = vec2f(vec2i(textureDimensions(uRas)));
      let e = 1.3 / R;
      let a = textureSampleLevel(uRas, uRasSampler, ru + e, 0.0).rgb;
      let b = textureSampleLevel(uRas, uRasSampler, ru - e, 0.0).rgb;
      let d = textureSampleLevel(uRas, uRasSampler, ru + vec2f(e.x, -e.y), 0.0).rgb;
      let h = textureSampleLevel(uRas, uRasSampler, ru + vec2f(-e.x, e.y), 0.0).rgb;
      let sm = smoothstep(0.12, 0.08, px);
      sl = length(vec2f(a.g + d.g - b.g - h.g, a.g + h.g - b.g - d.g)) / (4.0 * e.x * 500.0);
      // кубический сплайн вместо билинейного: край асфальта без ступенек
      var q = ru * R - 0.5;
      let f = fract(q);
      q -= f;
      let f2 = f * f;
      let f3 = f2 * f;
      let w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
      let w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
      let w3 = f3 / 6.0;
      let w2 = 1.0 - w0 - w1 - w3;
      let g0 = w0 + w1;
      let g1 = w2 + w3;
      let h0 = (q - 0.5 + w1 / g0) / R;
      let h1_ = (q + 1.5 + w3 / g1) / R;
      let bs = (textureSampleLevel(uRas, uRasSampler, h0, 0.0).rgb * g0.x
        + textureSampleLevel(uRas, uRasSampler, vec2f(h1_.x, h0.y), 0.0).rgb * g1.x) * g0.y
        + (textureSampleLevel(uRas, uRasSampler, vec2f(h0.x, h1_.y), 0.0).rgb * g0.x
        + textureSampleLevel(uRas, uRasSampler, h1_, 0.0).rgb * g1.x) * g1.y;
      t = mix(t, bs, sm);
    }
    let n = (n2(vP.xz * 3.3) - 0.5) * 0.17;
    var w = smoothstep(vec3f(0.32), vec3f(0.68), t + n * vec3f(1, 0, 1) * step(vec3f(0.02), t) * step(t, vec3f(0.98)));
    w.g = smoothstep(0.44, 0.56, t.g);
    w.r = min(w.r, 1.0 - w.g);
    g = w.r;
    a = w.g;
    s = w.b;
    tt = g + a + s;
    wk = 1.0 - smoothstep(0.15, 0.6, g) - 0.4 * s;
    // считаем только то, что видно в этой точке: плиты, асфальт, газон
    r = length(vP.xz);
    // площади и плитка из карты: ровное мощение без асфальтовых пятен (метка в raster, worker.js)
    sq = smoothstep(0.1, 0.17, t.r) * step(t.g, 0.3);
    if (r > 900.0) {
      asz = (1.0 - sq) * smoothstep(0.45, 0.6, ng(vP.xz + 60.0, 0.017).r) * smoothstep(
        1000.0,
        1250.0,
        length(vP.xz - vec2f(300.0, 150.0))
      );
    } else {
      asz = 0.0;
    }
    qa = a > 0.01 || asz > 0.01;
    qs = tt < 0.55 && asz < 0.99 && r > 160.0;
  }
  if (qa) { As = asphW(vP.xz, px, &nA, &gA); }
  if (qs) { Sl = slabW(vP.xz, px, &nS, &low, &gS); }
  if (m == 0) {
    if (qa && uWinter > 0.01) {
      let k = uWinter * 0.8 * smoothstep(0.34, 0.56, ng(vP.xz + 20.0, 0.35).r);
      As = mix(As, vec3f(0.55, 0.58, 0.66) * (0.8 + 0.4 * ng(vP.xz, 1.7).b), k);
      nA *= 1.0 - k * 0.6;
    }
    let next = N.xz + select(nA, nS, qs);
    N = vec3f(next.x, N.y, next.y);
    gl = select(gA, gS, qs);
  }
#else
  // тон как у asphW в ground.js
  if (m == 0 || m == 1 || m == 12) {
    Sl = slab(vP.xz, px);
    // мосты: та же фактура, что у земли рядом
    As = asphalt(vP.xz, px);
    let t = mtg(3.0, vP.xz * 0.5, dX_ * 0.5, dY_ * 0.5);
    As = (As * 0.45 + vec3f(0.073, 0.072, 0.072)) * (0.42 + 1.35 * t.w) * (0.5 + 0.5 * t.z);
    if (m == 0) {
      let g = mtg(13.0, vP.xz * 0.0081, dX_ * 0.0081, dY_ * 0.0081).z;
      As *= mix(0.75, 1.15, g) * select(0.95, 0.66, uMq > 1.5);
      if (uWinter > 0.01) {
        let w = mtg(13.0, (vP.xz + 20.0) * 0.0219, dX_ * 0.0219, dY_ * 0.0219);
        As = mix(As, vec3f(0.55, 0.58, 0.66) * (0.8 + 0.4 * g), uWinter * 0.8 * smoothstep(0.34, 0.56, w.x * 0.498 + 0.502));
      }
      if (vK.g < 0.2) { As *= 0.35; }
      let next2 = N.xz + t.xy * 0.5;
      N = vec3f(next2.x, N.y, next2.y);
    }
  }
#endif
  if (m == 0) { c = select(As, Sl, vK.r > 0.4); }
#if defined(PHL) && !defined(WETR) && !defined(LM)
  // асфальт моста — той же формулой, что короткая земля телефона (pho_far.js)
  if (m == 0 && vK.r <= 0.4) {
    c = vec3f(0.112, 0.112, 0.111) * (0.7 + 0.6 * nz(vP.xz * 0.09).r);
    if (px < 0.12) { c *= mix(1.0, 0.62 + 0.76 * nz(vP.xz * 2.3).b, smoothstep(0.12, 0.04, px)); }
    N = normalize(vN);
    // полосы и цвет: Московская — светлая плита, Ленина — красная с серым
  }
#endif
#ifdef WETR
  else if (m == 1 || m == 12) {
    if (sq > 0.01) {
      low -= 0.3 * sq;
      if (t.b > 0.1) {
        let p = select(vP.xz, mat2x2f(0.966, -0.259, 0.259, 0.966) * vP.xz, vP.z < 0.0);
        let b = abs(fract(p / vec2f(9.6, 14.4)) - 0.5);
        let f = smoothstep(0.1, 0.17, t.b) * sq;
        let l = smoothstep(0.46 - px * 0.05, 0.465, max(b.x, b.y));
        Sl *= mix(
          vec3f(1.0),
          select(
            mix(vec3f(1.3, 1.24, 1.18), vec3f(0.92, 0.86, 0.82), l),
            mix(vec3f(1.35, 0.78, 0.66), vec3f(1.12), l),
            vP.z < 0.0
          ),
          f
        );
      }
    }
    var pv = mix(Sl, As * 1.12, asz);
    nS = mix(nS, nA, asz);
    gS *= 1.0 - asz;
    {
      if (r < 175.0) {
        let k = smoothstep(175.0, 160.0, r);
        let w_ = palP(vP.xz, V, px);
        var q = palace(w_, px);
        nS *= 1.0 - k;
        gS *= 1.0 - k;
        palW(w_, px, V, &q, &nS, &gS, k);
        pv = mix(pv, q, k);
      }
    }
    {
      let a_ = clamp(a, 0.0, 1.0);
      gr_ = clamp(g + s, 0.0, 1.0);
      nS = mix(nS, nA, a_) * (1.0 - gr_);
      gl = mix(gS, gA, a_) * (1.0 - gr_);
    }
    c = pv;
    if (tt > 0.01) {
      var chosen5: vec3f;
      if (s > 0.01) {
        chosen5 = sandW(vP.xz, px, &nS, s);
      } else {
        chosen5 = vec3f(0);
      }
      var chosen6: vec3f;
      if (g > 0.01) {
        chosen6 = lawnW(vP.xz, px, &nS);
      } else {
        chosen6 = vec3f(0);
      }
      c = mix(pv, (chosen5 * s + As * a + chosen6 * g) / tt, smoothstep(0.0, 0.55, tt));
    }
    if (s > 0.5 && t.g > 0.1) {
      c = mix(
        c * (0.82 + 0.36 * ng(vP.xz, 0.013).b),
        vec3f(0.085, 0.1, 0.036) * (0.6 + 0.8 * ng(vP.xz, 0.9).r),
        0.85 * s * smoothstep(0.1, 0.17, t.g) * smoothstep(
          0.5,
          0.62,
          ng(vP.xz + 70.0, 0.017).r + 0.35 * (ng(vP.xz, 0.31).b - 0.5)
        )
      );
    }
    if (uWinter < 0.5) {
      let e = g * (1.0 - g) * 4.0;
      let d = ng(vP.xz + 30.0, 0.21).b;
      var chosen7: f32;
      if (uAut > 0.01) {
        chosen7 = uAut * smoothstep(0.25, 0.75, d) * (0.25 + 0.6 * max(e, g));
      } else {
        chosen7 = e * 0.35 * smoothstep(0.35, 0.7, d) + 0.012;
      }
      c = leaves(c, vP.xz, px, chosen7);
    } else {
      let ks = ng(vP.xz + 20.0, 0.35).r;
      let k = mix(0.7 + 0.3 * smoothstep(0.3, 0.55, ks), 0.82 * smoothstep(0.36, 0.56, ks), clamp(a, 0.0, 1.0));
      var n_ = vec2f(0);
      var l_ = 0.0;
      c = mix(c, snowW(vP.xz, px, select(0.0, g / tt, tt > 0.01), c, &n_, &l_, V), uWinter * k);
      nS = mix(nS, n_, k);
      gl = mix(gl, l_, k);
    }
    let next3 = N.xz + nS;
    N = vec3f(next3.x, N.y, next3.y);
    if (sl > 0.12 && t.g > 0.05 && t.g < 0.95) {
      let ds = abs(t.g - 0.47) / sl;
      let cu = smoothstep(0.08 + px, 0.08 - px * 0.5, ds) * smoothstep(0.12, 0.05, px) * smoothstep(0.12, 0.25, sl);
      c = mix(c, vec3f(0.25, 0.243, 0.232) * (0.8 + 0.35 * n2(vP.xz * 6.0)), cu * (1.0 - 0.6 * uWinter));
    }
  }
#else
  else if (m == 1) {
    c = mix(
      Sl,
      vec3f(0.115, 0.113, 0.112) * (0.8 + 0.4 * fbm(vP.xz * 0.4)),
      smoothstep(0.45, 0.6, fbm(vP.xz * 0.017 + 4.0)) * smoothstep(1000.0, 1250.0, length(vP.xz - vec2f(300.0, 150.0)))
    );
    if (uWinter > 0.0) {
      c = mix(
        c,
        vec3f(0.68, 0.73, 0.82) * (0.75 + 0.3 * fbm(vP.xz * 0.5)),
        uWinter * (0.45 + 0.55 * smoothstep(0.3, 0.6, fbm(vP.xz * 0.35 + 2.0)))
      );
    }
  }
#endif
  else if (m == 2) {
    var q = vec2f(vT.x / 1.3, vT.y / 0.52);
    if (abs(N.y) > 0.7) { q = vP.xz * vec2f(0.8, 1.2); }
    q.x += 0.5 * cycle(floor(q.y), 2.0);
    let f = fract(q);
    let j = min(min(f.x, 1.0 - f.x) * 1.3, min(f.y, 1.0 - f.y) * 0.52);
    c = k * 0.62 * (0.72 + 0.35 * h2(floor(q)));
    let g = mtP(2.0, vP, &N, 1.5, 0.9);
    c *= (0.45 + 1.1 * g.w) * (0.55 + 0.45 * g.z);
    c *= mix(1.0, smoothstep(0.0, 0.02 + px, j) * 0.45 + 0.55, smoothstep(0.15, 0.03, px));
    c = mix(c, vec3f(0.05, 0.06, 0.035), smoothstep(-0.9, -2.3, vP.y) * 0.75);
    ro_ = mix(0.6, 0.3, uWet);
    if (uWinter > 0.0 && N.y > 0.6) { c = mix(c, vec3f(0.8, 0.84, 0.92), uWinter * 0.8); }
  } else if (m == 9 || m == 14 || m == 15 || m == 29) {
    let t = mtP(0.0, vP, &N, 2.3, 0.7);
    c = k * (0.66 + 0.66 * t.w) * (0.6 + 0.4 * t.z);
    if (uWinter > 0.0) { c = mix(c, vec3f(0.86, 0.9, 0.98), uWinter * smoothstep(0.55, 0.8, N.y)); }
    if (m == 14) {
      ao = 0.55;
    } else {
      ro_ = 0.5;
    }
  }
#ifndef WETR
  else if (m == 32) {
    let q = n3(vP * 19.0) * smoothstep(0.12, 0.03, px);
    c = k * (0.62 + 0.5 * n3(vP * 5.0) + 0.9 * q * q - 0.25 * smoothstep(0.12, 0.03, px));
    if (uWinter > 0.0) {
      c = mix(
        c,
        mix(
          vec3f(0.12, 0.085, 0.055) * (0.5 + q),
          vec3f(0.8, 0.85, 0.93),
          smoothstep(0.5, 0.8, N.y + 0.5 * n3(vP * 3.0) * step(0.3, N.y))
        ),
        uWinter
      );
    }
  } else if (m == 31) {
    c = vec3f(0.62, 0.72, 0.8);
    ke = 0.35;
    wg = false;
  } else if (m == 30) {
    let t = mtP(11.0, vP, &N, 2.0, 1.1);
    let n = nz(vP.xz * 3.1).r;
    let h = n + (vP.y - 0.3) * 0.6;
    c = k * 0.95 * mix(vec3f(0.42, 0.4, 0.38), vec3f(0.97, 0.98, 1.02), smoothstep(0.2, 0.48, h)) * (0.62 + 0.38 * t.z) * (0.8
      + 0.4 * t.w);
    c += step(0.96, t.w) * 0.5 * smoothstep(0.03, 0.008, px);
    // светится ночью: лампочки, витрина ларька, циферблат
  } else if (m == 34) {
    c = k * 0.8;
    ad = k * uNight * 1.9;
    wg = false;
    // афиша: цвет из номера, крупное пятно, строки
  } else if (m == 33) {
    var q = vK.rgb;
    let g = floor(vT.x);
    let u = vec2f(fract(vT.x), select(vT.y, vT.y / 2.35, vT.y > 1.01));
    q = fract(q + vec3f(0.37, 0.61, 0.17) * g);
    let a = lin(vec3f(0.25 + 0.7 * q.x, 0.25 + 0.6 * q.y, 0.25 + 0.65 * q.z));
    let b = lin(vec3f(0.9 - 0.6 * q.y, 0.85 - 0.7 * q.z, 0.8 - 0.6 * q.x));
    c = mix(a, b, smoothstep(0.01, -0.01, length(vec2f(u.x - 0.3 - 0.4 * q.y, (u.y - 0.62) * 1.6)) - 0.18 - 0.2 * q.x));
    if (u.y < 0.34) {
      c = mix(
        a * 0.6,
        vec3f(0.75),
        step(abs(fract(u.y * 11.0) - 0.5), 0.2) * step(0.1, u.x) * step(
          u.x,
          0.35 + 0.55 * fract(q.z * 9.0 + floor(u.y * 11.0) * 0.37)
        )
      );
    }
    if (min(u.x, 1.0 - u.x) < 0.03 || min(u.y, 1.0 - u.y) < 0.02) { c = vec3f(0.5); }
    ad = c * uNight * 1.1;
    wg = false;
    // кровельное железо: фальцы, листы, ржавчина — слой 7 (mat.js); vK.a<.97 — новая ровная кровля
  } else if (m == 3) {
    let u = vec2f(vT.x / 2.48, vT.y / 2.4);
    let z = vP.xz;
    let id = floor(vec2f(vT.x / 0.62, vT.y / 1.9));
    let t = mt(7.0, u + vec2f(0.0, floor(vT.x / 2.48) * 0.37));
    let b = nz(z * 0.21);
    let b2 = nz(z * 0.037 + 3.0);
    var st: vec4f;
    if (uMq > 0.5) {
      st = mt(9.0, vec2f(vT.x * 0.31, vT.y * 0.17));
    } else {
      st = vec4f(0.5, 0.5, 0.5, 0.3);
    }
    let nw = step(vK.a, 0.97);
    let h_ = h2(id);
    let r_ = b2.b * 0.55 + b.r * 0.35 + st.w * 0.3 + (t.w - 0.45) * 0.7 - nw * 0.35;
    let rs = smoothstep(0.49, 0.68, r_);
    // фальц: тень у стоячего шва и лист чуть другого тона видны и сверху
    let sd = (0.5 - abs(fract(vT.x / 0.62) - 0.5)) * 0.62;
    let l = smoothstep(0.035 + px * 0.75, 0.012, sd) * min(1.0, 0.05 / px + 0.12);
    c = k * mix(0.6 + 0.4 * h_, 0.86, nw * 0.6) * (0.55 + 0.75 * b.r) * (0.72 + 0.6 * min(t.w, 0.6)) * (0.45 + 0.55 * t.z) * (1.0
      - 0.4 * st.w * (1.0 - nw));
    c = mix(c, mix(vec3f(0.2, 0.075, 0.03), vec3f(0.1, 0.05, 0.032), b.g) * (0.6 + 0.8 * h_), rs * 0.85);
    c *= 1.0 - 0.5 * l;
    {
      let h = vec3f(N.x, 0.0, N.z);
      if (dot(h, h) > 0.002) {
        let T = normalize(vec3f(-N.z, 0.0, N.x));
        N = mtN(t, N, T, cross(T, N), 0.9);
      }
    }
    ro_ = mix(0.55, 0.85, rs);
    ao = 0.5 + 0.5 * t.z;
    if (uWinter > 0.0) {
      c = mix(c, vec3f(0.86, 0.9, 0.98) * (0.9 + 0.15 * b.r), uWinter * smoothstep(0.25, 0.5, vN.y + (b.r - 0.5) * 0.3));
      ro_ = mix(ro_, 0.0, uWinter);
    }
  } else if (m == 4) {
    let t = mt(3.0, vP.xz * 0.4);
    let b = nz(vP.xz * 0.23);
    let b2 = nz(vP.xz * 0.05 + 5.0);
    c = k * 0.42 * (0.5 + 0.75 * b.r) * (0.55 + 1.3 * t.w) * (0.6 + 0.4 * t.z);
    c = mix(c, c * vec3f(1.9, 1.8, 1.65) + 0.012, smoothstep(0.52, 0.6, b2.r + (b.g - 0.5) * 0.25) * 0.6);
    c *= 1.0 - 0.45 * smoothstep(0.56, 0.62, b2.g + (b.r - 0.5) * 0.3);
    N = normalize(N + vec3f(t.x, 0.0, t.y) * 0.7);
    if (uWinter > 0.0) { c = mix(c, vec3f(0.86, 0.9, 0.98) * (0.8 + 0.3 * b.r), uWinter * 0.95); }
  } else if (m == 11) {
    kl = 0.0;
    km = 1.0;
    ro = 0.06;
    mc = vec3f(1.0, 0.66, 0.22) * (0.85 + 0.25 * n3(vP * 3.0));
    if (uWinter > 0.0 && N.y > 0.75) {
      km = 1.0 - uWinter * 0.3;
      ad = vec3f(0.8) * uAmbT * uWinter * 0.3;
    }
    wg = false;
    // земля дальней клетки вместе с крышами: то же смешение, что у WETR, без бортов и луж
  }
#ifndef LM
  else if (m == 12) {
    let t = textureSample(uRas, uRasSampler, vec2f(vT.x / 500.0, 1.0 - vT.y / 500.0)).rgb;
    let n = (n2(vP.xz * 3.3) - 0.5) * 0.17;
    var w = smoothstep(vec3f(0.32), vec3f(0.68), t + n * vec3f(1, 0, 1) * step(vec3f(0.02), t) * step(t, vec3f(0.98)));
    w.g = smoothstep(0.44, 0.56, t.g);
    w.r = min(w.r, 1.0 - w.g);
    let g = w.r;
    let a = w.g;
    let s = w.b;
    let tt = g + a + s;
    c = mix(
      Sl,
      vec3f(0.115, 0.113, 0.112) * (0.8 + 0.4 * fbm(vP.xz * 0.4)),
      smoothstep(0.45, 0.6, fbm(vP.xz * 0.017 + 4.0)) * smoothstep(1000.0, 1250.0, length(vP.xz - vec2f(300.0, 150.0)))
    );
    if (tt > 0.01) {
      c = mix(c, (vec3f(0.24, 0.19, 0.13) * (0.75 + 0.4 * fbm(vP.xz * 0.8)) * s + As * a + Gr * g) / tt, smoothstep(0.0, 0.55, tt));
    }
    if (uWinter > 0.0) {
      c = mix(
        c,
        snowY(vP.xz, px, select(0.0, g / tt, tt > 0.01), c),
        uWinter * (1.0 - a) * (0.7 + 0.3 * smoothstep(0.3, 0.55, fbm(vP.xz * 0.35 + 2.0)))
      );
    }
  } else if (m == 8) {
    let q = n2(vP.xz * 1.7);
    let w = vP.y + n2(vP.xz * 0.6) * 0.9 + q * 0.35;
    c = mix(Gr, vec3f(0.085, 0.066, 0.043) * (0.6 + 0.8 * n2(vP.xz * 6.0)), smoothstep(-0.75, -1.25, w));
    c = mix(c, vec3f(0.03, 0.032, 0.02), smoothstep(-1.55, -1.95, vP.y + q * 0.2));
    c = mix(
      c,
      vec3f(0.13, 0.125, 0.115) * (0.7 + 0.6 * q),
      step(0.8, n2(vP.xz * 2.6 + vP.y * 1.9 + 40.0)) * smoothstep(-1.1, -1.5, vP.y) * smoothstep(0.12, 0.04, px)
    );
    if (uWinter > 0.0) {
      c = mix(c, vec3f(0.7, 0.75, 0.84), uWinter * smoothstep(-1.9, -1.4, vP.y) * (0.6 + 0.4 * q));
    }
  } else if (m == 24) {
    let q = textureSample(uRas, uRasSampler, vT * 2.0 / uRasS);
    if (vK.a < 0.5 && q.a < 0.35) { discard; return; }
    let s = lin(q.rgb / max(q.a, 0.2));
    c = s * 0.8;
    ad = s * uNight * 2.4;
    wg = false;
  }
#endif
#endif
#endif
#ifdef LM
#include "../materials/lightmapped-lighting.wgsl"
#else
#ifdef WETR
  if (uWet > 0.01 && wg) {
    wk = max(wk, 0.0) * (1.0 - 0.85 * uWinter);
    if (m == 2) { wk *= 0.7; }
    c *= 1.0 - uWet * (0.2 + 0.28 * wk);
  }
#else
  if (uWet > 0.01 && wg) {
    c *= 1.0 - uWet * 0.22;
    if (m == 3 || m == 2) { ke = uWet * 0.35 * pow(1.0 - max(dot(N, V), 0.0), 3.0); }
  }
#endif
  if (select(vP.y < -0.12 && N.y < 0.4, vP.y < 9.0, vN.y < -0.7 && distance(vK.rgb * 255.0, vec3f(151, 141, 137)) < 0.4)) {
    ad += c * cauL(vP, normalize(vN), distance(uCam, vP));
  }
#ifdef WETR
  var pu = 0.0;
  if (N.y > 0.5 && m != 2 && wg && uPud > 0.01 && px < 1.2) {
    let h_ = pudF(vP.xz, low) * (1.0 - gr_) * (1.0 - uWinter);
    pu = h_.x;
    let h = h_.y;
    c *= 1.0 - 0.45 * max(h, pu) * (1.0 - uWet);
    N = normalize(mix(N, vec3f(0, 1, 0), pu));
  } else {
    N = normalize(N);
  }
  let gN = normalize(vN);
  var gN2 = gN;
#else
  let gN = N;
#endif
  var S: f32;
  if (dot(N, uSun) > 0.0) {
    S = shadow(vP, gN);
  } else {
    S = 0.0;
  }
  // небо в отражении — одна вставка: направление по тому, что здесь блестит
  let L0 = lamps(vP, N);
  var q = litS(c, N, ao, S, L0) * kl + ad;
  let r0 = reflect(-V, N);
  var r1 = r0;
  if (ro_ > 0.0) {
    ro_ *= 1.0 - 0.35 * uWet;
    r1 = normalize(r0 + N * ro_ * ro_);
  }
  if (ke > 0.0) { r1 = rv; }
  if (km > 0.0) { r1 = normalize(r0 + N * ro); }
#ifdef WETR
  if (pu > 0.01) {
    let r_ = (vec2f(n2(vP.xz * 2.1 + uTime * 0.35), n2(vP.xz * 2.1 - uTime * 0.35 + 7.0)) - 0.5) * 0.012;
    gN2 = normalize(vec3f(r_.x, 1.0, r_.y));
    r1 = reflect(-V, gN2);
    r1.y = abs(r1.y);
  }
#endif
  let e1 = env(r1);
  if (ro_ > 0.0) {
    let R_ = glR(N, V, ro_, 0.045, ao);
    q += uSunC * (glS(N, V, ro_, 0.045) * S) + e1 * R_;
    if (uWet < 0.01 || N.y < 0.9) { A = 1.0 - min(Rk, 0.95); }
  }
  // колонны, эркеры и аттики: тот же отсвет, что у стены
  if (m == 9) {
    let h = length(N.xz);
    if (h > 0.3) {
      q += c * uSunC * vec3f(0.118, 0.094, 0.065) * max(0.3 - 0.7 * dot(N.xz / h, uSun.xz), 0.0);
    }
  }
  if (ke > 0.0) { q += e1 * ke; }
  if (km > 0.0) { q += metalE(mc, N, r0, e1, S, L0) * km; }
#ifdef WETR
  // блик низкого солнца на граните и накатанном асфальте
  if (m != 2 && gl > 0.0 && wg) {
    let F = pow(1.0 - max(dot(N, V), 0.0), 3.0);
    let ro = mix(0.8, 0.32, min(gl, 1.0));
    q += min(spec(N, V, ro, 0.04) * 1.3, uSunC * 0.08) * smoothstep(0.0, 0.6, gl) * S + e1 * F * gl * 0.05;
  }
  if (uWet > 0.01 && wg && gN.y > 0.9 && wk > 0.01) {
    q = wet(q, V, wk, length(uCam - vP), px, pu);
    // без отражения по кадру: внизу тёмные дома, выше небо, переход широкий, иначе в луже виден прямоугольник
  } else if (pu > 0.01) {
    // ночью освещённая стена ярче земли в десять раз: без ослабления лужа читается наклейкой
    let n = gN2;
    var F = (0.04 + 0.96 * pow(1.0 - max(dot(n, V), 0.0), 5.0)) * pu * pu * smoothstep(1.2, 0.5, px) * (1.0 - 0.45 * uNight);
    let R = r1;
    var e_ = e1;
    // ночью небо у горизонта светлое, а напротив лужи стоят дома
    if (uSsr < 0.5) {
      e_ = mix(
        uAmbB * 0.35 + uSunC * 0.02 + uNight * vec3f(0.03, 0.018, 0.008),
        e_ * 0.85,
        smoothstep(0.1, 0.6, R.y + (n2(vP.xz * 1.3) - 0.5) * 0.16)
      );
    } else {
      e_ *= 1.0 - 0.55 * uNight;
    }
    // в тени светлая стена напротив иначе кажется пролитой краской
    F *= 0.55 + 0.45 * S;
    // темним землю до зеркала: post.js вычтет ровно это небо, иначе лужа у тёмной стены рыжая
    q = mix(q * (1.0 - 0.35 * pu * (1.0 - smoothstep(0.0, 0.5, F))), e_, F);
    q += uSunC * S * pow(max(dot(R, uSun), 0.0), 900.0) * 1.5 * pu;
    A = 1.0 - min(F, 0.95);
  }
#endif
#endif
#ifndef DECAL
  // провод: без раннего выхода, он дорог при сборке
  if (m == 25) {
    q = vec3f(0.012, 0.013, 0.016) + uAmbT * 0.02;
    A = min(1.0, vT.x * 1.5) * clamp((1.0 - abs(vT.y)) / max(fwidth(vT.y), 1.0e-4), 0.0, 1.0);
    Rk = 0.0;
  }
#endif
  O = vec4f(q, min(A, 1.0 - min(Rk, 0.95)));
#endif
}
