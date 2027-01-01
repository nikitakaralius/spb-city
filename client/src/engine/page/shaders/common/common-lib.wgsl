// общие функции: шум, небо, свет
#include "../clouds/cloud-shadow.wgsl"

fn h1(p_in: f32) -> f32 {
  var p = p_in;
  p = fract(p * 0.1031);
  p *= p + 33.33;
  p *= p + p;
  return fract(p);
}

fn h2(p: vec2f) -> f32 {
  var q = fract(p.xyx * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

// четыре h2() разом
fn n2(p: vec2f) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  var x = fract((i.x + vec4f(0, 1, 0, 1)) * 0.1031);
  var y = fract((i.y + vec4f(0, 0, 1, 1)) * 0.1031);
  let d = x * (y + 33.33) + y * (x + 33.33) + x * (x + 33.33);
  x += d;
  y += d;
  x = fract((x + y) * x);
  return mix(mix(x.x, x.y, f.x), mix(x.z, x.w, f.x), f.y);
}

fn n3(p: vec3f) -> f32 {
  let i = floor(p.z);
  var f = fract(p.z);
  f = f * f * (3.0 - 2.0 * f);
  return mix(n2(p.xy + i * 37.1), n2(p.xy + i * 37.1 + 37.1), f);
}

fn f3(p: vec3f) -> f32 {
  return n3(p) * 0.62 + n3(p * 2.3 + 9.0) * 0.38;
}

#ifdef PHL
// тот же шум, запечённый в слой 13
fn fbm(p: vec2f) -> f32 {
  return textureSample(uMt, uMtSampler, p * 0.0625, 13).r;
}

#else

fn fbm(p_in: vec2f) -> f32 {
  var p = p_in;
  var a = 0.5;
  var s = 0.0;
  let n_ = select(4, 1, uTime < -1.0);
  for (var i = 0; i < n_; i++) {
    s += a * n2(p);
    p = p * 2.03 + 17.3;
    a *= 0.5;
  }
  return s;
}

#endif

fn lin(c: vec3f) -> vec3f {
  return c * c * (c * 0.3 + 0.7);
}

#include "../sky-light.wgsl"
// треть окон живёт: у каждого свой миг, раз в полторы минуты свет может зажечься или погаснуть
fn liv(r: f32) -> f32 {
  return fract(r * 7.13 + step(fract(r * 37.7), 0.33) * 0.618 * floor(uTime * 0.011 + r * 91.0));
}

// подсветка снизу; высокие шпили и купола держат свой луч
fn flood(h: f32, N: vec3f) -> vec3f {
  return vec3f(1.0, 0.73, 0.42) * uNight * uNight * (0.85 * exp(-h * 0.045) + 0.14 + 0.5 * smoothstep(24.0, 55.0, h)) * (1.0
    - 0.9 * max(N.y, 0.0));
}

// uLamp — точные пятна фонарей рядом (цвет), uLampF — улицы на 4 км вокруг (r тёплый, g белый), дальше — ровное зарево
fn lamps0(P: vec3f, N: vec3f) -> vec3f {
  if (uNight < 0.01) { return vec3f(0); }
  let wk = 1.0 - 0.42 * uWinter;
  let u = (P.xz - uLampO.xy) / uLampO.z;
  let w = (P.xz - uLampG.xy) / uLampG.z;
  let e = max(abs(u.x - 0.5), abs(u.y - 0.5));
  let g = max(abs(w.x - 0.5), abs(w.y - 0.5));
  let k = N.y * 0.45 + 0.55;
  let h = max(P.y - 3.0, 0.0);
  var f = vec3f(1.0, 0.55, 0.24) * 0.1;
  if (e > 0.3) {
    if (g < 0.5) {
      let q = textureSample(uLampF, uLampFSampler, w).rg;
      f = mix(
        (vec3f(1.0, 0.52, 0.2) * q.r + vec3f(1.0, 0.8, 0.55) * q.g) * 3.4 * exp(-h * 0.07) * k + vec3f(1.0, 0.55, 0.24) * 0.035,
        f,
        smoothstep(0.4, 0.5, g)
      );
    }
    if (e > 0.5) { return f * uNight * wk; }
  }
  var q = textureSample(uLamp, uLampSampler, u).rgb;
  // между фонарями темно: слабый свет гасим сильнее, под фонарём не выжигаем
  let m = max(q.r, max(q.g, q.b));
  q *= vec3f(1.08, 0.95, 0.78) * (m * m * 3.0 / ((m * m + 0.1) * (1.0 + m * 1.5)) * (1.0 - 0.5 * uWinter));
  return mix(q * 3.0 * exp(-h * 0.19) * k, f, smoothstep(0.3, 0.5, e)) * uNight * wk;
}

// мигалки кортежа: пятно света вокруг первой и последней машины
fn siren(P: vec3f, N: vec3f) -> vec3f {
  let t = fract(uTime * 1.7);
  let b = t >= 0.5;
  if (fract(t * 4.0) > 0.6) { return vec3f(0); }
  let a = P.xz - uSir.xy;
  let c = P.xz - uSir.zw;
  let d = min(dot(a, a), dot(c, c));
  if (d > 1600.0) { return vec3f(0); }
  let q = select(c, a, dot(a, a) < dot(c, c));
  let L = normalize(vec3f(-q.x, 1.7 - P.y, -q.y));
  return select(vec3f(1.0, 0.08, 0.05), vec3f(0.1, 0.25, 1.0), b) * uNight * 7.0 * (0.25 * smoothstep(7.0, 1.0, P.y)
    + 0.75 * max(dot(N, L), 0.0)) / (1.0 + d * 0.035) * smoothstep(1600.0, 500.0, d);
}

fn lamps(P: vec3f, N: vec3f) -> vec3f {
  amb_(P, N);
  var l = lamps0(P, N);
  if (uSir.y < 9.0e5 && uNight > 0.05) { l += siren(P, N); }
  {
    let w = length(uCar.zw);
    if (w > 0.05) {
      let q = P.xz - uCar.xy;
      let d = length(q) + 0.01;
      let k = dot(q / d, uCar.zw / w);
      if (k > 0.8 && d < 70.0) {
        let L = normalize(vec3f(-q.x, 0.7 - P.y, -q.y));
        l += vec3f(1.0, 0.93, 0.78) * w * 9.0 * smoothstep(0.86, 0.985, k) * smoothstep(0.0, 3.0, d) * smoothstep(70.0, 20.0, d) / (1.0
          + d * d * 0.006) * smoothstep(4.0 + d * 0.05, 0.5, P.y) * (0.35 + 0.65 * max(dot(N, L), 0.0));
      }
    }
  }
#ifdef LM
  // в новостройках прожекторов нет
  if (distance(P.xz, vec2f(7060.0, -12395.0)) < 160.0 || (P.x < 9700.0 && P.z > -10400.0 && !(P.z > 12000.0 && P.x > 2500.0))) {
    l += flood(max(P.y, 0.0), N) * (0.5 + 0.5 * smoothstep(0.0, 2.0, P.y));
  }
#endif
  return l;
}

// S — тень, L — фонари: в больших шейдерах считаются один раз, иначе видеокарта собирает их по 20 секунд
fn litS(alb: vec3f, N: vec3f, ao: f32, S: f32, L: vec3f) -> vec3f {
  return alb * (uSunC * max(dot(N, uSun), 0.0) * S
    + ((mix(uAmbB, uAmbT, N.y * 0.5 + 0.5) + uHor * 0.2 * max(dot(N, normalize(vec3f(uSun.x, 0.15, uSun.z))), 0.0)) * sk_
    + gi_
    + L) * ao)
    + uSunC * (S * sp_ * ao);
}

fn lit(alb: vec3f, N: vec3f, P: vec3f, ao: f32, sh_in: f32) -> vec3f {
  var sh = sh_in;
  if (dot(N, uSun) > 0.0 && sh > 0.0) { sh *= shadow(P, N); }
  return litS(alb, N, ao, sh, lamps(P, N));
}

fn env(r: vec3f) -> vec3f {
  let s = sky(vec3f(r.x, abs(r.y), r.z)) + uSunC * (pow(max(dot(r, uSun), 0.0), 140.0) * 1.3 * smoothstep(0.5, 0.95, sk_));
  return mix((mix(uAmbB, uHr2, 0.3) * sk_ + gi_) * 0.6, s, smoothstep(0.02, 0.3, r.y));
}

fn metalE(c: vec3f, N: vec3f, r: vec3f, e_in: vec3f, S: f32, L: vec3f) -> vec3f {
  var e = e_in;
  let s = max(dot(r, uSun), 0.0);
  // золото синего неба не отражает, иначе зеленит
  e = mix(e, vec3f(dot(e, vec3f(0.3, 0.55, 0.15))), 0.8 * (1.0 - c.b / max(c.r, 0.01)));
  return c * (e * 1.15 + uSunC * S * (pow(s, 40.0) * 2.2 + pow(s, 5.0) * 0.7 + pow(max(dot(N, uSun), 0.0), 2.0) * 0.4) + L * 0.5);
}

fn metalS(c: vec3f, N: vec3f, V: vec3f, ro: f32, S: f32, L: vec3f) -> vec3f {
  let r = reflect(-V, N);
  return metalE(c, N, r, env(normalize(r + N * ro)), S, L);
}

fn metal(c: vec3f, N: vec3f, P: vec3f, V: vec3f, ro: f32) -> vec3f {
  var chosen: f32;
  if (dot(N, uSun) > 0.0) {
    chosen = shadow(P, N);
  } else {
    chosen = 0.0;
  }
  return metalS(c, N, V, ro, chosen, lamps(P, N));
}

#include "../clouds/cloud-sample.wgsl"
// запечённый слой: xy — наклон (−1..1), z — впадины (0 глубоко, 1 верх), w — пятна около .5. Метров в плитке: 0 штукатурка 3, 1
// облупленная 4 (w<.4 краски нет, <.15 кирпич), 2 гранит 1.5, 3 асфальт 2, 4 брусчатка 2.4, 5 плитка 3, 6 кирпич 3 (сетка
// p*vec2(4.,13.333)),
// 7 кровельное железо 2.4 (w>.7 ржавчина), 8 бетон 3, 9 подтёки 4 (w — вниз по стене, z — пыль), 10 трава 2 (w<.25 земля), 11 снег
// 2, 12 вода 4, 14 кора 1, 15 мрамор 2. uv = метры/плитка. Внутри if и циклов брать mtg() с dFdx/dFdy, посчитанными снаружи
fn mt(l: f32, u: vec2f) -> vec4f {
  var t = textureSample(uMt, uMtSampler, u, i32(l));
  t = vec4f((t.xy * 255.0 - 128.0) / 127.0, t.zw);
  return t;
}

fn mtg(l: f32, u: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  var t = textureSampleGrad(uMt, uMtSampler, u, i32(l), dx, dy);
  t = vec4f((t.xy * 255.0 - 128.0) / 127.0, t.zw);
  return t;
}

// два масштаба с поворотом: повтора не видно. Для слоёв без рисунка кладки (0–3, 8, 10, 11, 15)
fn mt2(l: f32, u: vec2f) -> vec4f {
  let a = mt(l, u);
  var b = mt(l, mat2x2f(0.292, 0.225, -0.225, 0.292) * u + 0.37);
  b = vec4f(mat2x2f(0.792, -0.61, 0.61, 0.792) * b.xy, b.zw);
  return vec4f(a.xy + b.xy * 0.7, a.z * mix(1.0, b.z, 0.6), clamp(a.w + (b.w - 0.5) * 0.8, 0.0, 1.0));
}

fn mtN(m: vec4f, N: vec3f, T: vec3f, B: vec3f, k: f32) -> vec3f {
  return normalize(N + (T * m.x + B * m.y) * k);
}

// для чего угодно без развёртки: плоскость выбирается по нормали, s — метров в плитке; N меняется на месте
fn mtP(l: f32, P_in: vec3f, N: ptr<function, vec3f>, s: f32, k: f32) -> vec4f {
  var P = P_in;
  let a = abs((*N));
  var T: vec3f;
  var B: vec3f;
  let dx = dpdx(P) / s;
  let dy = dpdy(P) / s;
  P /= s;
  var m: vec4f;
  if (a.y > 0.7) {
    T = vec3f(1, 0, 0);
    B = vec3f(0, 0, 1);
    m = mtg(l, P.xz, dx.xz, dy.xz);
  } else if (a.x > a.z) {
    T = vec3f(0, 0, 1);
    B = vec3f(0, 1, 0);
    m = mtg(l, P.zy, dx.zy, dy.zy);
  } else {
    T = vec3f(1, 0, 0);
    B = vec3f(0, 1, 0);
    m = mtg(l, P.xy, dx.xy, dy.xy);
  }
  (*N) = normalize((*N) + (T * m.x + B * m.y) * k);
  return m;
}

// шумы слоя 13 одной выборкой: nz(p) — r как fbm(p), g другой fbm, b как n2(p), a мелкий; повтор через 16 клеток
fn nz(p: vec2f) -> vec4f {
  return textureSample(uMt, uMtSampler, p * 0.0625, 13);
}

// блик солнца GGX: ro — шероховатость (.08 полировка, .3 мокрое, .5 краска, .8 камень), f0 — .04 камень и краска, .6–.9 металл.
// Умножать на тень S
fn spec1(N: vec3f, V: vec3f, ro: f32, f0: f32) -> f32 {
  let nl = dot(N, uSun);
  if (nl <= 0.0) { return 0.0; }
  let H = normalize(V + uSun);
  let a = max(ro * ro, 0.004);
  let nv = max(dot(N, V), 0.02);
  let nh = max(dot(N, H), 0.0);
  let d = nh * nh * (a * a - 1.0) + 1.0;
  return min(
    a * a / (d * d) * 0.5 / (mix(2.0 * nl * nv, nl + nv, a) + 1.0e-4) * (f0 + (1.0 - f0) * pow(1.0 - max(dot(V, H), 0.0), 5.0)) * nl,
    40.0
  );
}

fn spec(N: vec3f, V: vec3f, ro: f32, f0: f32) -> vec3f {
  return uSunC * spec1(N, V, ro, f0);
}

// блик и отражённое небо вместе; ao гасит отражение во впадинах
// доля зеркала для отражений по кадру: O.a=1.-Rk
var<private> Rk = 0.0;

fn glR(N: vec3f, V: vec3f, ro: f32, f0: f32, ao: f32) -> f32 {
  let e = exp2(-9.28 * max(dot(N, V), 0.0));
  let k = 1.0 - ro;
  let R = (f0 + (max(k, f0) - f0) * e * k) * ao;
  Rk = max(Rk, R * smoothstep(0.55, 0.2, ro));
  return R;
}

fn glS(N: vec3f, V: vec3f, ro: f32, f0: f32) -> f32 {
  let g = spec1(N, V, ro, f0);
  // шершавое не ярче освещённой стены: иначе скат против солнца — белая дыра
  return g / (1.0 + g * ro * 7.0);
}

fn gloss(N: vec3f, V: vec3f, ro: f32, f0: f32, S: f32, ao: f32) -> vec3f {
  let R = glR(N, V, ro, f0, ao);
  return uSunC * (glS(N, V, ro, f0) * S) + env(normalize(reflect(-V, N) + N * ro * ro)) * R;
}
