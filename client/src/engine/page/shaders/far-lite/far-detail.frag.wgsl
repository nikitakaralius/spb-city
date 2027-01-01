#include "./vertex-shadow.wgsl"
in vA: vec4f;
in vE: vec4f;
in vK: vec4f;
in vP: vec3f;
in vN: vec3f;
flat in vM: i32;
out O: vec4f;
uniform uRas: texture_2d<f32>;
uniform modelMatrix: mat4x4f;

fn n2t(p: vec2f) -> f32 {
  return nz(p).b;
}

fn fbt(p: vec2f) -> f32 {
  return nz(p).r;
}

#define n2 n2t
#define fbm fbt
var<private> dX_: vec2f;
var<private> dY_: vec2f;
#include "../surface/paving.wgsl"
// зерно асфальта под ногами: слабая карта короткой землёй рисует и ближнюю
fn gr3(z: vec2f, px: f32) -> f32 {
  if (px > 0.06) { return 1.0; }
  let t = mtg(3.0, z * 0.5, dX_ * 0.5, dY_ * 0.5);
  return mix(1.0, 1.18 * (0.42 + 1.35 * t.w) * (0.5 + 0.5 * t.z), smoothstep(0.06, 0.02, px));
}

// полный асфальт рядом темнее на четверть: без этого по границе клетки шёл светлый шаг
fn as3(px: f32) -> f32 {
  return mix(1.0, 0.72, smoothstep(0.9, 0.15, px));
}

// Дворцовая рядом — те же камни, розовые и серые, то же зерно и пятна, что у полной (palW в ground.js): иначе посреди площади стоит
// шов
fn pal3(w: vec2f, px: f32, k: ptr<function, f32>) -> vec3f {
  var c = palace(w, px);
  (*k) = 1.0;
  c *= 1.0 - 0.35 * smoothstep(0.35, 0.7, nz(w * 0.5).b * nz((w + 40.0) * 0.09).b * 1.7);
  if (px > 0.07) { return c; }
  var q = mat2x2f(0.809, 0.588, -0.588, 0.809) * w * vec2f(5.2, 7.6);
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  q = floor(q);
  let fd = smoothstep(0.07, 0.018, px);
  let r = h2(q + 3.0);
  let b = smoothstep(0.2, 0.27, c.r);
  c *= mix(1.0, 0.72 + 0.56 * r, fd * (1.0 - b));
  c = mix(c, c * vec3f(1.25, 0.95, 0.86), step(0.85, r) * fd * 0.7);
  let g = mtg(2.0, (w + q * 0.37) / 1.5, dX_ / 1.5, dY_ / 1.5);
  return c * mix(0.8, (0.5 + g.w) * (0.6 + 0.4 * g.z), smoothstep(0.07, 0.05, px));
}

fn sn3(z: vec2f) -> f32 {
  return 0.8 * smoothstep(0.34, 0.56, nz((z + 20.0) * 0.35).r);
}

fn main() {
  var c = vK.rgb;
  let z = vP.xz;
  let m = vM & 63;
  let ny = vN.y;
  dX_ = dpdx(z);
  dY_ = dpdy(z);
  var px = max(length(dX_), length(dY_));
  px = min(px, 1.6 * sqrt(length(dX_) * length(dY_)));
  if (m == 1 || m == 12) {
    let r_ = z - modelMatrix[3].xz;
    let t = textureSample(uRas, uRasSampler, vec2f(r_.x / 500.0, 1.0 + r_.y / 500.0)).rgb;
    let b = nz(z * 0.09);
    let b2 = nz(z * 0.017 + 4.0);
    let n = (nz(z * 3.3).b - 0.5) * 0.17;
    var w = smoothstep(vec3f(0.32), vec3f(0.68), t + n * vec3f(1, 0, 1) * step(vec3f(0.02), t) * step(t, vec3f(0.98)));
    w.g = smoothstep(0.44, 0.56, t.g);
    w.r = min(w.r, 1.0 - w.g);
    let g = w.r;
    let a = w.g;
    let s = w.b;
    let tt = g + a + s;
    // эта земля на 15 см ниже подробной: камни ставим туда, где они лежат у соседней
    var ps = vec3f(0.2, 0.192, 0.184) * 0.93 * (0.8 + 0.4 * b.r);
    var k_ = 1.0;
    let rr = length(z);
    if (px < 1.2 && t.g < 0.9) {
      if (px < 0.5 && rr > 160.0) { ps = slab(z, px); }
      if (rr < 175.0) {
        ps = mix(
          ps,
          pal3(select(z, mix(z, uCam.xz, 0.15 / uCam.y), m == 12 && uCam.y > 0.5), px, &k_),
          smoothstep(175.0, 160.0, rr)
        );
      }
    }
    if (px < 0.12 && rr > 160.0) {
      let f = nz(z * 2.3).b;
      k_ = mix(1.0, 0.62 + 0.76 * f, smoothstep(0.12, 0.04, px) * (1.0 - 0.7 * smoothstep(0.05, 0.02, px)));
    }
    if (a > 0.01) { k_ *= mix(1.0, gr3(z, px) * as3(px), a); }
    c = mix(
      ps,
      vec3f(0.115, 0.113, 0.112),
      smoothstep(0.45, 0.6, b2.r) * smoothstep(1000.0, 1250.0, length(z - vec2f(300.0, 150.0)))
    );
    if (tt > 0.01) {
      var G = mix(vec3f(0.05, 0.076, 0.021), vec3f(0.092, 0.112, 0.036), b.r);
      G = mix(G, vec3f(0.125, 0.115, 0.05), 0.25 * b.b) * 0.97;
      G = mix(G, vec3f(0.72, 0.77, 0.86) * 0.95, uWinter);
      c = mix(
        c,
        (vec3f(0.24, 0.19, 0.13) * 0.95 * s + vec3f(0.112, 0.112, 0.111) * (0.7 + 0.6 * b.r) * a + G * g) / tt,
        smoothstep(0.0, 0.55, tt)
      );
    }
    // на асфальте снег пятнами, как вблизи
    if (uWinter > 0.0) {
      var w_ = vec3f(0.62, 0.665, 0.745) * (0.76 + 0.4 * b.r);
      // рядом — снег полной земли: светлее и мельче пятнами
      let q = smoothstep(0.3, 0.12, px);
      let s_ = nz((z + 20.0) * 0.35).r;
      if (q > 0.0) { w_ = mix(w_, vec3f(0.79, 0.84, 0.92) * (0.8 + 0.32 * nz(z * 0.5).r), q); }
      c = mix(
        c * k_,
        w_ * mix(k_, 1.0, q),
        uWinter * mix(mix(0.88, 0.7 + 0.3 * smoothstep(0.3, 0.55, s_), q), 0.8 * smoothstep(0.34, 0.56, s_), a)
      );
    } else {
      c *= k_;
    }
    if (px < 0.12) {
      c = mix(
        c,
        vec3f(0.25, 0.243, 0.232) * k_,
        smoothstep(0.16, 0.05, abs(t.g - 0.47)) * smoothstep(0.12, 0.05, px) * (1.0 - 0.6 * uWinter)
      );
    }
    c *= 1.0 - 0.22 * uWet;
    let P = vP;
    let N = vec3f(0, 1, 0);
    let L = lamps(P, N);
    c = litS(c, N, 1.0, shF(P, N) * cSh(P), L);
#ifdef PHL
    // дождь: небо в мокрой мостовой, рядом с полным шейдером (wet)
    if (uWet > 0.01) {
      let V = normalize(uCam - P);
      let pu = smoothstep(0.5, 0.6, nz(z * 0.13).r);
      c = mix(
        c,
        env(vec3f(-V.x, max(V.y, 0.02), -V.z)),
        clamp((0.02 + 0.98 * pow(1.0 - max(V.y, 0.0), 5.0)) * mix(0.62, 1.0, pu) + 0.1 * pu, 0.0, 1.0) * (1.0 - g) * uWet
      );
    }
#endif
    O = vec4f(c, 1);
    return;
  }
  if (m == 3 || m == 4) {
    let b = nz(z * 0.22);
    let b2 = nz(z * 0.04 + 4.0);
    if (m == 3) {
      let nw = step(vK.a, 0.97);
      let rs = smoothstep(0.49, 0.68, b2.b * 0.55 + b.r * 0.35 + 0.12 - nw * 0.35);
      c *= 0.77 * (0.55 + 0.75 * b.r) * 0.92;
      c = mix(c, mix(vec3f(0.2, 0.075, 0.03), vec3f(0.1, 0.05, 0.032), b.g) * 0.95, rs * 0.85);
      c = mix(c, vec3f(0.86, 0.9, 0.98) * (0.9 + 0.15 * b.r), uWinter * smoothstep(0.25, 0.5, ny + (b.r - 0.5) * 0.3));
    } else {
      c *= 0.42 * (0.5 + 0.75 * b.r) * 1.13;
      c = mix(c, c * vec3f(1.9, 1.8, 1.65) + 0.012, smoothstep(0.52, 0.6, b2.r + (b.g - 0.5) * 0.25) * 0.6);
      c *= 1.0 - 0.45 * smoothstep(0.56, 0.62, b2.g + (b.r - 0.5) * 0.3);
      c = mix(c, vec3f(0.86, 0.9, 0.98) * (0.8 + 0.3 * b.r), uWinter * 0.95);
    }
  } else if (m == 0) {
    let sl = vK.r > 0.13;
    if (sl) {
      c = vec3f(0.19, 0.182, 0.175);
    } else {
      c = vec3f(0.112, 0.112, 0.111) * (0.7 + 0.6 * nz(z * 0.09).r);
    }
    if (px < 0.12) {
      c *= mix(1.0, 0.62 + 0.76 * nz(z * 2.3).b, smoothstep(0.12, 0.04, px) * (1.0 - 0.7 * smoothstep(0.05, 0.02, px)));
    }
    // свет по точкам: у проезжей треугольники длиннее фонарного пятна
    if (ny > 0.7) {
      if (!sl) { c *= gr3(z, px) * as3(px); }
      if (uWinter > 0.0) {
        var chosen: f32;
        if (sl) {
          chosen = 0.88;
        } else {
          chosen = sn3(z);
        }
        c = mix(c, vec3f(0.55, 0.58, 0.66) * (0.8 + 0.4 * nz(z * 1.7).b), uWinter * chosen);
      }
      c *= 1.0 - 0.22 * uWet;
      let P = vP;
      let N = vec3f(0, 1, 0);
      O = vec4f(litS(c, N, 1.0, shF(P, N) * cSh(P), lamps(P, N)), 1);
      return;
    }
  } else if (m == 8) {
    c = mix(vec3f(0.07, 0.088, 0.03), vec3f(0.085, 0.066, 0.043) * 0.95, smoothstep(-0.75, -1.25, vP.y));
    c = mix(c, vec3f(0.7, 0.75, 0.84), uWinter * 0.6);
  } else if (uWinter > 0.0 && (m == 9 || m == 14 || m == 15 || m == 2)) {
    c = mix(c, vec3f(0.83, 0.87, 0.95), uWinter * smoothstep(0.55, 0.8, ny));
  }
  // 64 — крышка вместо крыши: она ниже настоящей и лежала бы в её тени
  var S: f32;
  if (vA.w + vE.w > 0.0) {
    if (vM > 63) {
      S = 1.0;
    } else {
      S = shF(vP, vN);
    }
  } else {
    S = 0.0;
  }
  O = vec4f(c * (uSunC * (vA.w * S) + vA.rgb) + uSunC * (vE.w * S) + vE.rgb, 1);
}
