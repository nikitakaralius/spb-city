// шумы для генерации текстур материалов
out O: vec4f;
uniform uZ: vec2f;
uniform uI: i32;

fn hs(x_in: u32) -> u32 {
  var x = x_in;
  x ^= x >> 16;
  x *= 0x7feb352du;
  x ^= x >> 15;
  x *= 0x846ca68bu;
  x ^= x >> 16;
  return x;
}

fn md(a_in: i32, b: i32) -> i32 {
  var a = a_in;
  a = a % b;
  return select(a, a + b, a < 0);
}

fn hc(c: vec2i, p: vec2i, s: i32) -> u32 {
  return hs(u32(md(c.x, p.x)) + hs(u32(md(c.y, p.y)) + u32(s) * 7919u));
}

// ещё одно случайное из готового. fract(x*7.) не годится: Direct3D считает его от номера клетки нулём
fn rd(x: f32, k: i32) -> f32 {
  return bitcast<f32>((hs(bitcast<u32>(x) + u32(k) * 7919u) >> 9) | 0x3f800000u) - 1.0;
}

fn h1(c: vec2i, p: vec2i, s: i32) -> f32 {
  return bitcast<f32>((hc(c, p, s) >> 9) | 0x3f800000u) - 1.0;
}

fn h2(c: vec2i, p: vec2i, s: i32) -> vec2f {
  let h = hc(c, p, s);
  return bitcast<vec2f>(vec2u((h & 65535u) << 7, (h >> 16) << 7) | vec2u(0x3f800000u)) - 1.0;
}

// шумы с повтором: p в клетках, q — период
fn vn(p: vec2f, q: vec2i, s: i32) -> f32 {
  let i = vec2i(floor(p));
  var f = fract(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return mix(mix(h1(i, q, s), h1(i + vec2i(1, 0), q, s), f.x), mix(h1(i + vec2i(0, 1), q, s), h1(i + vec2i(1, 1), q, s), f.x), f.y);
}

fn gd(c: vec2i, q: vec2i, s: i32, d: vec2f) -> f32 {
  let a = h1(c, q, s) * 6.2832;
  return dot(vec2f(cos(a), sin(a)), d);
}

fn gn(p: vec2f, q: vec2i, s: i32) -> f32 {
  let i = vec2i(floor(p));
  let f = fract(p);
  let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var r = 0.0;
  for (var k = 0; k < 4 + uI; k++) {
    let c = vec2i(k & 1, k >> 1);
    let o = vec2f(c);
    let e = mix(1.0 - w, w, o);
    r += gd(i + c, q, s, f - o) * e.x * e.y;
  }
  return 1.5 * r;
}

// несколько частот: u 0..1, q клеток на плитку, n частот; около −1..1
fn fb(u: vec2f, q_in: vec2i, n: i32, s: i32) -> f32 {
  var q = q_in;
  var a = 0.5;
  var r = 0.0;
  for (var i = 0; i < n + uI; i++) {
    r += a * gn(u * vec2f(q), q, s + i);
    q *= 2;
    a *= 0.5;
  }
  return r * 1.4;
}

// клетки: расстояние до точки, до границы, номер
fn vo(p: vec2f, q: vec2i, s: i32, j: f32) -> vec3f {
  let i = vec2i(floor(p));
  let f = fract(p);
  var b = vec2f(0);
  var m = 9.0;
  var e = 9.0;
  var id = 0.0;
  var g = 0;
  for (var k = 0; k < 9 + uI; k++) {
    let c = vec2i(k % 3, k / 3) - 1;
    let r = vec2f(c) + 0.5 + (h2(i + c, q, s) - 0.5) * j - f;
    let d = dot(r, r);
    if (d < m) {
      m = d;
      b = r;
      g = k;
    }
  }
  id = h1(i + vec2i(g % 3, g / 3) - 1, q, s + 77);
  for (var k = 0; k < 9 + uI; k++) {
    let c = vec2i(k % 3, k / 3) - 1;
    let r = vec2f(c) + 0.5 + (h2(i + c, q, s) - 0.5) * j - f;
    if (k != g) { e = min(e, dot(0.5 * (b + r), normalize(r - b))); }
  }
  return vec3f(sqrt(m), e, id);
}

fn S(a: f32, b: f32, x: f32) -> f32 {
  return smoothstep(a, b, x);
}

// волосяные трещины: нитка там, где искажённый шум проходит через ноль; w — ширина в долях клетки
fn cf(u: vec2f, q: vec2i, w: f32, s: i32, a: f32, b: f32) -> f32 {
  let k = u * vec2f(q) + vec2f(a, b) * 0.17;
  return 1.0 - S(0.0, w, vo(k, q, s, 1.0).y);
}

fn cr(u: vec2f, q: vec2i, w: f32, s: i32) -> f32 {
  return cf(u, q, w, s, fb(u, q * 2, 4, s + 5), fb(u, q * 2, 4, s + 9));
}

// зерно: две решётки, одна под 45°, клеток не видно
fn gr(u: vec2f, s: i32) -> f32 {
  return 0.62 * gn(vec2f(u.x + u.y, u.y - u.x) * 128.0, vec2i(128), s) + 0.55 * gn(u * 236.0, vec2i(236), s + 1);
}

// раковины: рваные, от точки до ямки, больше th не бывает; n клеток
fn pt(u: vec2f, n: i32, s: i32, th: f32) -> f32 {
  let k = u * f32(n) + vec2f(gn(u * f32(n * 3), vec2i(n * 3), s + 3), gn(u * f32(n * 3), vec2i(n * 3), s + 4)) * 0.13;
  let v = vo(k, vec2i(n), s, 1.0);
  let e = S(0.62, 1.0, v.z);
  let r = th * (0.25 + 0.75 * e * e * e);
  return S(r, r * 0.3, v.x) * step(0.62, v.z);
}
