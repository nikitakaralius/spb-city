// запечённые шумы и рельеф для мокрой земли
uniform uPud: f32;

// запечённые слои с заранее посчитанным следом пикселя: ng — шумы (r,g как fbm, b как n2), mg — рельеф
fn ng(p: vec2f, s_in: f32) -> vec4f {
  var s = s_in;
  s *= 0.0625;
  return textureSampleGrad(uMt, uMtSampler, p * s, 13, dX_ * s, dY_ * s);
}

fn mg(l: f32, p: vec2f, m: f32) -> vec4f {
  var t = textureSampleGrad(uMt, uMtSampler, p / m, i32(l), dX_ / m, dY_ / m);
  t = vec4f((t.xy * 255.0 - 128.0) / 127.0, t.zw);
  return t;
}

// где стоит вода: 0..1, порог опускается вместе с uPud
fn pudF(p: vec2f, low: f32) -> vec2f {
  var a = mix(ng(p + 7.0, 0.4).r, ng(p, 0.21).r, uPud) * 0.8 + ng(p, 0.05).b * 0.24 + low;
  a += (ng(p, 1.3).a - 0.5) * 0.012;
  let t = mix(0.762, 0.5, uPud) - 0.03 * uAut + 0.03 * (1.0 - uPud) * step(dot(p, p), 28900.0);
  return smoothstep(vec2f(t - 0.006, t - 0.045), vec2f(t + mix(0.055, 0.016, uPud), t - 0.02), vec2f(a)) * step(0.01, uPud);
}

#ifdef LITE
// вход: те же цвета и запечённый рельеф без заплат, трещин и следов; полная версия собирается после (upg в main.js)
fn asphW(p: vec2f, px: f32, nn: ptr<function, vec2f>, gl: ptr<function, f32>) -> vec3f {
  let a = ng(p, 0.13).r;
  let a2 = ng(p + 97.0, 0.031).b;
  let t3 = mg(3.0, p, 2.0);
  (*nn) += t3.xy * 0.55;
  return mix(vec3f(0.072, 0.073, 0.078), vec3f(0.132, 0.128, 0.121), clamp(a * 0.9 + a2 * 0.5 - 0.25, 0.0, 1.0)) * (0.42
    + 1.35 * t3.w) * (0.5 + 0.5 * t3.z);
}

fn slabW(p: vec2f, px: f32, nn: ptr<function, vec2f>, low: ptr<function, f32>, gl: ptr<function, f32>) -> vec3f {
  let S_ = vec2f(1.9, 2.9);
  var q = p * S_;
  let f = (abs(dX_) + abs(dY_)) * S_;
  let j = jn2(q, vec2f(0.034, 0.05), f);
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  let id = floor(q);
  let fd = smoothstep(1.4, 0.45, max(f.x, f.y));
  let r = mix(0.5, h2(id), fd);
  let r2 = h2(id + 51.7);
  let big = h2(floor(p * S_ / vec2f(6.0, 8.0)) + 7.0);
  let a = ng(p, 0.3).r;
  let t2 = mg(2.0, p + id * 0.37, 1.5);
  let z2 = ng(p + 5.0, 0.43);
  (*nn) += t2.xy * 0.5;
  (*gl) += 0.5 * r * (1.0 - j);
  // рыжие и тёмные плиты и пыль — как в полной версии, лишних выборок нет
  var c = mix(vec3f(0.185, 0.181, 0.176), vec3f(0.232, 0.222, 0.21), r) * (0.84 + 0.14 * big) * (0.72 + 0.5 * a) * (0.5 + t2.w) * (0.6
    + 0.4 * t2.z);
  var chosen: vec3f;
  if (r2 < 0.045) {
    chosen = vec3f(0.68);
  } else if (r2 > 0.8) {
    chosen = vec3f(1.07, 0.96, 0.92);
  } else {
    chosen = vec3f(1.0);
  }
  c *= mix(vec3f(1.0), chosen, fd);
  c *= 1.0 - 0.34 * smoothstep(0.22, 0.7, ng(p, 1.9).b * z2.b);
  return mix(c, vec3f(0.14, 0.125, 0.1), 0.3 * smoothstep(0.5, 0.75, z2.a)) * (1.0 - 0.72 * j);
}

#else
// асфальт: заплаты, вскрытые траншеи, залитые битумом трещины, сетка трещин, люки
fn asphW(p: vec2f, px: f32, nn: ptr<function, vec2f>, gl: ptr<function, f32>) -> vec3f {
  let a = ng(p, 0.13).r;
  let a2 = ng(p + 97.0, 0.031).b;
  var t3 = mg(3.0, p, 2.0);
  if (uMq > 1.5) {
    let b = mg(3.0, mat2x2f(0.8, 0.6, -0.6, 0.8) * p + 0.37, 3.1);
    t3.w = clamp(t3.w + (b.w - 0.5) * 0.8, 0.0, 1.0);
    t3.z *= mix(1.0, b.z, 0.5);
  }
  (*nn) += t3.xy * 0.55;
  var c = mix(vec3f(0.072, 0.073, 0.078), vec3f(0.132, 0.128, 0.121), clamp(a * 0.9 + a2 * 0.5 - 0.25, 0.0, 1.0)) * (0.42
    + 1.35 * t3.w) * (0.5 + 0.5 * t3.z);
  let w = mat2x2f(0.97, 0.24, -0.24, 0.97) * p;
  for (var i = 0; i < 2; i++) {
    let C_ = select(vec2f(23.0, 31.0), vec2f(9.0, 6.0), i == 0);
    let id = floor(w / C_);
    let h = h2(id + 31.0 + f32(i) * 7.0);
    let q = fract(h * 37.0);
    let hs = select(vec2f(0.42, 7.0 + 7.0 * q), vec2f(0.5 + 2.2 * fract(h * 53.0), 0.4 + 1.3 * q), i == 0);
    let z = abs(w - (id + vec2f(0.3 + 0.4 * q, 0.3 + 0.4 * fract(h * 91.0))) * C_) - hs;
    let d = max(z.x, z.y) + (ng(p, 3.0).b - 0.5) * 0.05;
    let e = max(px, 0.012);
    if (h < select(0.5, 0.4, i == 0)) {
      let in_ = smoothstep(e, -e, d);
      let k = select(1.42, 0.5, h < 0.24);
      c = mix(c, c * k, in_ * 0.85);
      (*gl) += in_ * select(0.0, 0.14, h < 0.24);
      c *= 1.0 - 0.62 * smoothstep(0.07 + e, 0.02, abs(d)) * smoothstep(0.16, 0.03, px);
      (*nn) += select(vec2f(0.0, 1.0), vec2f(sign(w.x), 0.0), z.x > z.y) * 0.12 * smoothstep(0.05, 0.0, abs(d)) * smoothstep(
        0.05,
        0.02,
        px
      );
    }
  }
  // слой 16: длинные ветвистые трещины почти везде, «крокодил» пятнами, часть залита битумом
  if (px < 0.12) {
    let f = smoothstep(0.12, 0.04, px);
    let b = ng(p + 100.0, 0.07).b;
    let s = smoothstep(0.36, 0.6, b);
    let zz = smoothstep(0.65, 0.77, ng(p + 230.0, 0.09).b);
    if (s + zz > 0.0) {
      let t = mg(16.0, mat2x2f(0.94, 0.34, -0.34, 0.94) * p, 8.0);
      let l = (1.0 - t.z) * s * f;
      let k = (1.0 - t.w) * zz * f;
      let h = step(0.66, b);
      c *= 1.0 - 0.72 * l - 0.55 * k * (1.0 - l);
      c = mix(c, vec3f(0.016), l * h * 0.6);
      (*nn) += t.xy * (s * 0.5 + zz * 0.35) * f * (1.0 - h * 0.6);
    }
  }
  {
    let q = floor(p / 15.0);
    let o = (q + 0.15 + 0.7 * vec2f(h2(q + 3.0), h2(q + 9.0))) * 15.0;
    let r = p - o;
    let d = length(r);
    let e = max(px, 0.008);
    if (d < 0.75 && h2(q + 5.0) > 0.3) {
      let z = abs(fract(r * 9.0) - 0.5);
      let b = smoothstep(0.17, 0.17 + 0.05 + px * 9.0, min(z.x, z.y));
      var chosen: f32;
      if (d > 0.3) {
        chosen = 1.0;
      } else {
        chosen = mix(0.55, b, smoothstep(0.03, 0.01, px));
      }
      var l = mix(vec3f(0.028), vec3f(0.125, 0.112, 0.1) * (0.7 + 0.6 * h2(q)), chosen);
      l *= 1.0 - 0.85 * smoothstep(0.035 + e, 0.012, abs(d - 0.33));
      c *= mix(1.0, 0.6, smoothstep(0.7, 0.42, d));
      c = mix(c, l, smoothstep(0.4 + e, 0.4 - e, d));
      let k = smoothstep(0.4, 0.36, d);
      (*gl) = mix((*gl), 1.1, k);
      (*nn) = mix((*nn), (z - 0.25) * 0.5 * step(d, 0.3), k * smoothstep(0.02, 0.006, px));
    }
  }
  return c;
}

// плиты тротуара: каждая чуть перекошена, другого тона, с фаской; часть просела, часть заменена
fn slabW(p: vec2f, px: f32, nn: ptr<function, vec2f>, low: ptr<function, f32>, gl: ptr<function, f32>) -> vec3f {
  let S_ = vec2f(1.9, 2.9);
  var q = p * S_;
  let f = (abs(dX_) + abs(dY_)) * S_;
  let j = jn2(q, vec2f(0.034, 0.05), f);
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  let id = floor(q);
  let u = fract(q) - 0.5;
  let fd = smoothstep(1.4, 0.45, max(f.x, f.y));
  let r = mix(0.5, h2(id), fd);
  let r2 = h2(id + 51.7);
  let big = h2(floor(p * S_ / vec2f(6.0, 8.0)) + 7.0);
  let a = ng(p, 0.3).r;
  let z2 = ng(p + 5.0, 0.43);
  let st = ng(p, 1.9).b * z2.b;
  let t2 = mg(2.0, p + id * 0.37, 1.5);
  (*nn) += ((vec2f(r2, h2(id + 9.3)) - 0.5) * 0.08
    + sign(u) * smoothstep(vec2f(0.4), vec2f(0.5), abs(u)) * 0.17 * smoothstep(0.05, 0.015, px)) * fd
    + t2.xy * 0.5;
  var c = mix(vec3f(0.185, 0.181, 0.176), vec3f(0.232, 0.222, 0.21), r) * (0.84 + 0.14 * big) * (0.72 + 0.5 * a) * (0.5 + t2.w) * (0.6
    + 0.4 * t2.z);
  if (fd > 0.01) {
    c = mix(c, c * vec3f(1.1, 0.94, 0.88), step(0.8, r2) * fd * 0.7);
    c = mix(c, c * 0.68, step(r2, 0.045) * fd);
    // просевший кусок три на две плиты: наклон к середине, там же стоит вода
    let gq = (id + 0.5 + u) / vec2f(3.0, 2.0);
    let gu = fract(gq) - 0.5;
    let sn = step(0.94, h2(floor(gq) + 13.0));
    if (sn > 0.0) {
      (*nn) += gu * 0.22 * fd;
      c *= 1.0 - 0.2 * fd;
      (*low) += 0.12 * smoothstep(0.5, 0.25, max(abs(gu.x), abs(gu.y)));
    }
  }
  let sk = smoothstep(0.62, 0.78, ng(p + 190.0, 0.16).b);
  (*low) += sk * 0.1;
  c *= 1.0 - 0.34 * smoothstep(0.22, 0.7, st);
  c = mix(c, vec3f(0.14, 0.125, 0.1), 0.3 * smoothstep(0.5, 0.75, z2.a));
  if (px < 0.014) {
    let g = floor(p * 1.7);
    let o = fract(p * 1.7) - 0.5 - (vec2f(h2(g), h2(g + 7.0)) - 0.5) * 0.8;
    c *= 1.0 - 0.6 * smoothstep(0.055, 0.035, length(o)) * step(0.35, h2(g + 2.0)) * smoothstep(0.014, 0.006, px);
  }
  (*gl) += 0.5 * r * (1.0 - j);
  return c * (1.0 - 0.72 * j);
}

#endif
// Дворцовая: брусчатка с выпуклыми камнями, гранитные полосы
fn palW(w: vec2f, px: f32, V: vec3f, c: ptr<function, vec3f>, nn: ptr<function, vec2f>, gl: ptr<function, f32>, k: f32) {
  let R = mat2x2f(0.809, 0.588, -0.588, 0.809);
  let p = R * w;
  let S_ = vec2f(5.2, 7.6);
  var q = p * S_;
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  let id = floor(q);
  let u = fract(q) - 0.5;
  let fd = smoothstep(0.07, 0.018, px);
  let r = h2(id + 3.0);
  let t = (vec2f(h2(id + 5.0), r) - 0.5) * 0.09 - u * u * u * mix(1.3, 2.8, smoothstep(0.12, 0.5, abs(uSun.y)));
  let b = smoothstep(0.2, 0.27, (*c).r);
  (*nn) += t * R * fd * k * (1.0 - b);
  (*gl) += (0.4 + 0.35 * r) * k;
  (*c) *= mix(1.0, 0.72 + 0.56 * r, fd * k * (1.0 - b));
  (*c) = mix((*c), (*c) * vec3f(1.25, 0.95, 0.86), step(0.85, r) * fd * k * 0.7);
  (*c) *= 1.0 - 0.35 * k * smoothstep(0.35, 0.7, ng(w, 0.5).b * ng(w + 40.0, 0.09).b * 1.7);
  let g = mg(2.0, w + id * 0.37, 1.5);
  (*nn) += g.xy * 0.6 * k;
  (*c) *= mix(1.0, (0.5 + g.w) * (0.6 + 0.4 * g.z), k);
}

// глубина со сдвигом для брусчатки Дворцовой: камень выпуклый, шов ниже на 3 см
fn palP(w: vec2f, V: vec3f, px: f32) -> vec2f {
#ifdef LITE
  return w;
#endif
  if (uMq < 1.5 || px > 0.02 || dot(w, w) > 25600.0) { return w; }
  let o = V.xz / max(V.y, 0.22) * 0.03 * smoothstep(0.02, 0.008, px);
  var s = w;
  let R = mat2x2f(0.809, 0.588, -0.588, 0.809);
  for (var i = 0; i < 3; i++) {
    var q = R * s * vec2f(5.2, 7.6);
    q.x += 0.5 * cycle(floor(q.y), 2.0);
    var u = abs(fract(q) - 0.5) * 2.0;
    u *= u;
    u *= u;
    s = w - o * max(u.x, u.y);
  }
  return s;
}

#ifdef LITE

fn lawnW(p: vec2f, px: f32, nn: ptr<function, vec2f>) -> vec3f {
  let t = mg(10.0, p, 2.0);
  (*nn) += t.xy * 0.5;
  return mix(vec3f(0.05, 0.076, 0.021), vec3f(0.092, 0.112, 0.036), ng(p, 0.21).r) * (0.42 + 0.36 * ng(p, 1.7).b) * 2.0 * (0.35
    + 1.3 * t.w) * (0.45 + 0.55 * t.z) * 0.95;
}

#else
// газон: рельеф, вытоптанные тропинки, опавшие листья
fn lawnW(p: vec2f, px: f32, nn: ptr<function, vec2f>) -> vec3f {
  let t = mg(10.0, p, 2.0);
  var c = grass(p, px) * (0.35 + 1.3 * t.w) * (0.45 + 0.55 * t.z);
  (*nn) += t.xy * 0.5;
  if (uWinter < 0.5) {
    let w = p + vec2f(n2(p * 0.05), n2(p * 0.05 + 9.0)) * 9.0;
    let u = abs(n2(w * 0.031 + 31.0) - 0.5);
    let h = smoothstep(0.026, 0.01, u + (n2(p * 1.1) - 0.5) * 0.012);
    c = mix(c, vec3f(0.15, 0.118, 0.078) * (0.7 + 0.6 * n2(p * 3.0)), h * 0.85);
  }
  (*nn) += (vec2f(n2(p * 2.3), n2(p * 2.3 + 19.0)) - 0.5) * 0.5 * smoothstep(0.2, 0.05, px);
  return c;
}

#endif
// песок и гравий дорожек: утоптан, с камешками
fn sandW(p: vec2f, px: f32, nn: ptr<function, vec2f>, s: f32) -> vec3f {
  let t = mg(3.0, p + 0.7, 1.3);
  (*nn) += t.xy * 0.6 * s;
  return vec3f(0.245, 0.198, 0.14) * (0.6 + 0.75 * ng(p, 0.8).r) * (0.55 + 0.9 * t.w) * (0.55 + 0.45 * t.z);
}

#ifdef LITE
// осенью мостовая рыжеет от листьев
fn leaves(c: vec3f, p: vec2f, px: f32, d: f32) -> vec3f {
  if (uAut > 0.01 && d > 0.01) {
    return mix(
      c,
      mix(vec3f(0.3, 0.19, 0.035), vec3f(0.3, 0.1, 0.02), ng(p, 0.9).b),
      clamp(d * 0.75 * smoothstep(0.008, 0.05, px), 0.0, 0.8)
    );
  }
  return c;
}

fn snowW(p: vec2f, px: f32, g: f32, c: vec3f, nn: ptr<function, vec2f>, gl: ptr<function, f32>, V: vec3f) -> vec3f {
  let t = mg(11.0, p, 2.0);
  (*nn) += t.xy * 0.5;
  var s = vec3f(0.68, 0.73, 0.82) * (0.76 + 0.28 * ng(p, 0.5).r) * (0.95 + 0.35 * t.z);
  // одна цепочка следов вместо двух и наледь на натоптанном
  if (px < 0.05) {
    var w = mat2x2f(0.878, 0.479, -0.479, 0.878) * p;
    w.x += n2(w * 0.13) * 1.6;
    let q = vec2f(w.x / 2.7, w.y / 0.68);
    let id = floor(q);
    if (h2(vec2f(id.x, floor(id.y / 40.0))) < 0.6) {
      let o = vec2f(
        (fract(q.x) - 0.5) * 2.7 - (cycle(id.y, 2.0) * 2.0 - 1.0) * 0.12 - (h2(vec2f(id.x, 3.0)) - 0.5) * 1.2,
        (fract(q.y) - 0.5) * 0.68
      );
      let l = length(o * vec2f(13.3, 6.7));
      s *= 1.0 - 0.42 * smoothstep(1.05, 0.8, l) * smoothstep(0.05, 0.02, px);
      (*nn) += normalize(o + 1.0e-4) * (smoothstep(0.75, 1.0, l) * smoothstep(1.4, 1.05, l)) * -0.6;
    }
  }
  let ic = smoothstep(0.62, 0.8, ng(p + 200.0, 0.23).b + 0.06) * (1.0 - g);
  (*nn) *= 1.0 - 0.8 * ic;
  (*gl) += ic;
  return mix(s, vec3f(0.33, 0.38, 0.44), ic * 0.7);
}

#else
// россыпь листьев: d — густота
fn leaves(c_in: vec3f, p: vec2f, px: f32, d: f32) -> vec3f {
  var c = c_in;
  if (d < 0.01) { return c; }
  if (uAut > 0.01) {
    c = mix(
      c,
      mix(vec3f(0.3, 0.19, 0.035), vec3f(0.3, 0.1, 0.02), ng(p, 0.9).b),
      clamp(d * 0.75 * smoothstep(0.008, 0.05, px), 0.0, 0.8)
    );
  }
  if (px > 0.03) { return c; }
  for (var i = 0; i < 2; i++) {
    let q = p * select(8.3, 6.0, i == 0) + f32(i) * 3.7;
    let g = floor(q);
    let h = h2(g + 11.0);
    if (h > d) { continue; }
    var o = fract(q) - 0.5 - (vec2f(h2(g + 1.0), h2(g + 2.0)) - 0.5) * 0.5;
    let a = h2(g + 4.0) * 6.28;
    o = vec2f(o.x * cos(a) + o.y * sin(a), o.y * cos(a) - o.x * sin(a));
    let l = length(o * vec2f(1.0, 1.9));
    let k = h2(g + 8.0);
    var chosen: vec3f;
    if (k < 0.5) {
      chosen = vec3f(0.42, 0.27, 0.035);
    } else if (k < 0.75) {
      chosen = vec3f(0.3, 0.12, 0.03);
    } else {
      chosen = vec3f(0.16, 0.19, 0.04);
    }
    c = mix(c, chosen, smoothstep(0.27, 0.2, l) * smoothstep(0.03, 0.012, px));
    c *= 1.0 - 0.3 * smoothstep(0.05, 0.0, abs(o.y)) * step(l, 0.2);
  }
  return c;
}

// рельеф снега: наметённые волны, следы, блёстки. g — газон
fn snowW(p: vec2f, px: f32, g: f32, c: vec3f, nn: ptr<function, vec2f>, gl: ptr<function, f32>, V: vec3f) -> vec3f {
  let t = mg(11.0, p, 2.0);
  let t_ = mg(11.0, mat2x2f(0.8, 0.6, -0.6, 0.8) * p + 0.37, 5.3);
  var s = snowY(p, px, g, c) * (0.95 + 0.35 * t.z * t_.z);
  (*nn) += (t.xy * 0.5 + t_.xy * 0.55) * 0.7;
  let e = 0.12;
  let f = smoothstep(0.25, 0.06, px);
  let a = n2(p * 0.9) + 0.5 * n2(p * 2.3);
  (*nn) += (vec2f(
    n2((p + vec2f(e, 0)) * 0.9) + 0.5 * n2((p + vec2f(e, 0)) * 2.3),
    n2((p + vec2f(0, e)) * 0.9) + 0.5 * n2((p + vec2f(0, e)) * 2.3)
  )
    - a) / e * -0.24 * f;
  if (px < 0.05) {
    let k = smoothstep(0.05, 0.02, px);
    for (var i = 0; i < 2; i++) {
      let t = select(2.1, 0.5, i == 0);
      var w = mat2x2f(cos(t), sin(t), -sin(t), cos(t)) * p;
      w.x += n2(w * 0.13) * 1.6;
      let q = vec2f(w.x / 2.7, w.y / 0.68);
      let id = floor(q);
      let sd = cycle(id.y, 2.0) * 2.0 - 1.0;
      let o = vec2f((fract(q.x) - 0.5) * 2.7 - sd * 0.12 - (h2(vec2f(id.x, 3.0)) - 0.5) * 1.2, (fract(q.y) - 0.5) * 0.68);
      if (h2(vec2f(id.x, floor(id.y / 40.0)) + f32(i) * 9.0) > 0.55) { continue; }
      let l = length(o * vec2f(1.0 / 0.075, 1.0 / 0.15));
      let in_ = smoothstep(1.05, 0.8, l);
      s *= 1.0 - 0.42 * in_ * k;
      (*nn) += normalize(o + 1.0e-4) * (smoothstep(0.75, 1.0, l) * smoothstep(1.4, 1.05, l)) * -0.7 * k;
    }
  }
  // наледь на натоптанном: тёмная и гладкая
  let ic = smoothstep(0.62, 0.8, ng(p + 200.0, 0.23).b + 0.12 * ng(p, 1.7).b) * (1.0 - g);
  s = mix(s, vec3f(0.3, 0.36, 0.42) * (0.7 + 0.3 * a), ic * 0.75);
  (*gl) += ic * 1.1;
  (*nn) *= 1.0 - 0.85 * ic;
  if (px < 0.02) {
    let q = floor(p * 150.0);
    let h = h2(q);
    s += max(step(0.9965, h), step(0.93, t.w) * 0.6) * step(0.4, fract(h * 913.0 + dot(V.xz, vec2f(9.0, 7.0)))) * 2.6 * smoothstep(
      0.02,
      0.006,
      px
    ) * (1.0 - ic);
  }
  return s;
}

#endif
