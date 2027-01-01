// материалы поверхностей для ветки LM
var f0 = vec3f(0.03);
var gz = 30.0;
var ks = 0.0;
var lm = 0.0;
if (abs(N.y) > 0.9) {
  lT = vec3f(1, 0, 0);
} else {
  lT = normalize(vec3f(N.z, 0.0, -N.x));
}
lB = cross(N, lT);
var u = vT;
ao = mix(0.2, 1.0, pow(clamp(vO, 0.0, 1.0), 0.8));
let Ng = N;
var gr = mt(9.0, vec2f(u.x, vP.y) * 0.25);
gr.a *= smoothstep(0.95, 0.6, abs(N.y));
let ns = mt(13.0, vec2f(u.x + vP.x * 0.3, vP.y + vP.z * 0.3) * 0.045);
let hid = clamp(1.0 - vO, 0.0, 1.0);
let snow = uWinter * smoothstep(0.5, 0.75, N.y) * smoothstep(0.25, 0.6, vO);
var mf = 0.0;
if (m == 39) {
  let x = fract(u.x) - 0.5;
  let w = smoothstep(0.5, 0.2, fwidth(u.x));
  N = bp(N, vec2f(x * 2.6 * step(abs(x), 0.42), 0.0), w);
  mf = 0.42 * w * smoothstep(0.46, 0.2, abs(x));
  u.x *= 0.24;
  gr.a *= 0.4;
}
// сусальное золото: листы с чуть разным наклоном, солнце горит точкой, в щелях бурое
if (m == 11) {
  let g = u * vec2f(1.7, 1.3);
  let i = floor(g);
  let f = abs(fract(g) - 0.5);
  let w = smoothstep(0.22, 0.05, px);
  let q = vec2f(h2(i), h2(i + 7.3)) - 0.5;
  N = bp(N, q * 0.075 * w + (ns.rg - 0.5) * 0.05, 1.0);
  f0 = mix(vec3f(1.05, 0.6, 0.17), vec3f(1.08, 0.72, 0.3), h2(i + 3.0) * w * 0.6);
  c = vec3f(0.5, 0.24, 0.05);
  f0 *= 1.0 - 0.3 * w * smoothstep(0.45, 0.495, max(f.x, f.y)) - 0.28 * gr.a * smoothstep(0.0, 0.4, hid);
  kl = 0.32;
  ks = 1.0;
  gz = 420.0;
  lm = 1.0;
  wg = false;
  // полированный гранит: зёрна шпата и слюды, зеркальный лак, потёки
} else if (m == 16) {
  let t = mt(2.0, u * 0.66);
  let t2 = mt(2.0, u * 1.9 + 0.37);
  let a = t.a * 0.62 + t2.a * 0.38;
  let sp = smoothstep(0.035, 0.008, px);
  c = k * mix(0.95, 0.1 + 1.8 * a, 0.45 + 0.55 * sp) * (0.84 + 0.3 * ns.r);
  c = mix(c, vec3f(0.03, 0.025, 0.025), smoothstep(0.3, 0.16, t2.a) * 0.7);
  c = mix(c, c * vec3f(0.55, 0.5, 0.46), gr.a * (0.25 + 0.5 * hid));
  f0 = vec3f(0.055);
  ks = (1.0 - 0.45 * gr.a) * (1.0 - 0.35 * gr.b);
  gz = 240.0;
  N = bp(N, t.rg, 0.018);
  // дикий камень
} else if (m == 37) {
  let t = mt(2.0, u * 0.5);
  let t2 = mt(8.0, u * 0.22);
  c = k * (0.25 + 1.05 * t.a) * (0.7 + 0.6 * t2.a);
  N = bp(N, t.rg * 0.7 + t2.rg * 1.5, 1.0);
  ao *= t2.b;
  c = mix(c, vec3f(0.07, 0.08, 0.045), smoothstep(0.55, 0.8, ns.g + 0.3 * hid) * 0.45);
  ks = 0.35;
  gz = 18.0;
  c = mix(c, vec3f(0.8, 0.85, 0.93), snow);
  // кладка из тёсаных блоков
} else if (m == 2) {
  let big = k.r > 0.42;
  var z: vec2f;
  if (k.r > 0.46) {
    z = vec2f(2.7, 1.15);
  } else if (big) {
    z = vec2f(2.1, 0.86);
  } else {
    z = vec2f(1.3, 0.52);
  }
  var q = select(u / z, vP.xz * vec2f(0.8, 1.2), abs(N.y) > 0.7);
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  let f = fract(q);
  let e = min(f, 1.0 - f) * z;
  let r = h2(floor(q));
  let w = smoothstep(0.16, 0.03, px);
  let j = min(e.x, e.y);
  let t = mt(select(2.0, 15.0, big), (u + r * 7.0) * select(0.6, 0.4, big));
  let t2 = mt(2.0, u * 0.45 + r);
  c = k * select(0.62, 0.78, big) * (0.78 + 0.3 * r) * select(0.35 + 1.2 * t.a, 0.55 + 0.7 * t.a, big);
  let s = smoothstep(0.028 + px * 0.6, 0.006, j);
  c *= 1.0 - 0.6 * s * w;
  var chosen2: f32;
  if (e.x < 0.03) {
    if (f.x < 0.5) {
      chosen2 = -1.0;
    } else {
      chosen2 = 1.0;
    }
  } else {
    chosen2 = 0.0;
  }
  var chosen3: f32;
  if (e.y < 0.03) {
    if (f.y < 0.5) {
      chosen3 = -1.0;
    } else {
      chosen3 = 1.0;
    }
  } else {
    chosen3 = 0.0;
  }
  let sl = vec2f(chosen2, chosen3) * w * 0.55 + (vec2f(fract(r * 17.0), fract(r * 31.0)) - 0.5) * 0.05;
  N = bp(N, sl + t2.rg * 0.5, 1.0);
  c = mix(c, c * vec3f(0.45, 0.43, 0.4), clamp(gr.a * 0.25 + hid * 0.35 + smoothstep(1.6, 0.0, vP.y) * 0.2 * gr.b, 0.0, 1.0));
  c = mix(c, vec3f(0.05, 0.06, 0.035), smoothstep(-0.9, -2.3, vP.y) * 0.75);
  ks = select(0.25, 0.5, big);
  gz = select(22.0, 60.0, big);
  f0 = vec3f(0.04);
  c = mix(c, vec3f(0.8, 0.84, 0.92), uWinter * step(0.6, N.y) * 0.8);
  // железная кровля
} else if (m == 3) {
  let t = mt(7.0, select(u * 0.42, vP.xz * 0.42, abs(N.y) > 0.95));
  c = k * (0.5 + 0.95 * min(t.a, 0.62)) * (0.75 + 0.5 * ns.r);
  c = mix(c, vec3f(0.2, 0.085, 0.04), smoothstep(0.7, 0.85, t.a) * 0.2);
  N = bp(N, t.rg, 0.7);
  ao *= t.b;
  f0 = vec3f(0.09);
  ks = 0.55;
  gz = 26.0;
  c = mix(c, vec3f(0.86, 0.9, 0.98) * (0.9 + 0.15 * ns.g), uWinter * smoothstep(0.25, 0.5, Ng.y + (ns.r - 0.5) * 0.4));
  // штукатурка, известняк, лепнина
} else if (m == 15 || m == 39) {
  let hi = max(k.r, max(k.g, k.b));
  let sa = (hi - min(k.r, min(k.g, k.b))) / (hi + 0.001);
  var t = mt(0.0, u * 0.34);
  t.a = max(mix(0.55, t.a, 0.3), 0.5);
  // памятники ухожены: разводы и трещины оставлены старым домам
  c = k * (0.72 + 0.5 * t.a) * (0.95 + 0.1 * ns.r);
  c = mix(c, c * c * 1.5 + 0.02, 0.08 * sa * smoothstep(0.4, 0.75, ns.g));
  let vt = smoothstep(0.75, 0.35, abs(Ng.y));
  var d = gr.a * vt * (0.04 + 0.22 * hid)
    + hid * 0.14 * gr.b
    + smoothstep(0.7, 0.0, vP.y) * (0.08 + 0.16 * gr.b)
    + smoothstep(0.4, 0.9, Ng.y) * 0.08 * gr.b;
  if (m == 39) { d *= 0.45; }
  c = mix(c, c * vec3f(0.42, 0.38, 0.33), clamp(d, 0.0, 0.8));
  let cr = select(0.12, 0.3, m == 39);
  N = bp(N, t.rg, 0.8 * cr);
  ao *= mix(1.0, t.b, 0.6 * cr);
  c *= 1.0 - mf;
  ks = 0.12;
  gz = 14.0;
  c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
  // 34 каменная ткань, 35 бронзовая ткань, 23 бронза
} else if (m == 34 || m == 35 || m == 23) {
  var cv = 1.0;
  if (m > 30) {
    let x = u.x + (mt(13.0, u * vec2f(0.021, 0.012)).b - 0.5) * 2.6 + 0.22 * sin(u.y * 2.1);
    let fw = fwidth(x);
    let w = smoothstep(0.75, 0.25, fw);
    let a = 6.2832 * x;
    let s = sin(a) + 0.45 * sin(a * 2.0 + u.y * 0.8);
    let l = cos(a) + 0.9 * cos(a * 2.0 + u.y * 0.8);
    N = bp(N, vec2f(-l * 0.42, 0.0), w);
    cv = mix(0.86, 0.58 + 0.42 * smoothstep(-1.2, 0.6, s), w);
  }
  if (m == 34) {
    let t = mt(15.0, u * 0.2 + vP.y * 0.13);
    c = k * (0.72 + 0.4 * t.a);
    c = mix(
      c,
      c * vec3f(0.36, 0.33, 0.3),
      clamp(gr.a * 0.5 + hid * 0.55 + (1.0 - cv) * 0.35 + 0.3 * smoothstep(0.2, 0.9, Ng.y) * ns.g, 0.0, 0.85)
    );
    ks = 0.3;
    gz = 24.0;
    f0 = vec3f(0.04);
    ao *= cv;
    c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
  } else {
    let t = mt(0.0, u * 0.45);
    let p = smoothstep(0.42, 0.8, gr.a * 0.5 + hid * 0.45 + (1.0 - cv) * 0.5 + ns.r * 0.42 + 0.22 * Ng.y);
    N = bp(N, t.rg, 0.45);
    let vd = mix(vec3f(0.13, 0.27, 0.215), vec3f(0.2, 0.35, 0.3), t.a);
    c = mix(k * 0.75, vd, p * 0.62) * (0.7 + 0.6 * t.a);
    f0 = mix(k * 1.5 + vec3f(0.05, 0.035, 0.02), vec3f(0.03), p * 0.8) * (0.75 + 0.5 * ns.g);
    kl = 0.62 + 0.3 * p;
    ks = 1.0 - 0.55 * p;
    gz = mix(46.0, 12.0, p);
    lm = 1.0;
    ao *= cv;
    c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
    if (snow > 0.4) { ks *= 0.2; }
  }
  // крашеная сталь корабля: листы, заклёпки, ржавые подтёки
} else if (m == 40) {
  var p = vec2f(select(u.x, vP.x, abs(N.y) > 0.7), select(vP.y, vP.z, abs(N.y) > 0.7)) / vec2f(5.2, 1.35);
  p.x += 0.5 * cycle(floor(p.y), 2.0);
  let f = fract(p);
  let e = min(f, 1.0 - f) * vec2f(5.2, 1.35);
  let r = h2(floor(p));
  let w = smoothstep(0.09, 0.02, px);
  let j = smoothstep(0.03 + px, 0.008, min(e.x, e.y));
  let rv = (1.0
    - smoothstep(
      0.018,
      0.028,
      length(vec2f(fract(select(p.x * 5.2, p.y * 1.35, e.x < 0.1) * 8.0) - 0.5, (min(e.x, e.y) - 0.07) * 8.0) * 0.125)
    )) * smoothstep(0.02, 0.006, px);
  let t = mt(7.0, u * 0.3);
  c = k * (0.9 + 0.09 * r) * (0.92 + 0.12 * ns.r);
  c *= 1.0 - 0.24 * j * w;
  c += c * rv * 0.35;
  c = mix(c, vec3f(0.2, 0.075, 0.03), smoothstep(0.5, 0.95, gr.a * 0.75 + ns.g * 0.35 + j * 0.12) * 0.55);
  N = bp(N, (ns.rg - 0.5) * 0.16 + t.rg * 0.12 * w, 1.0);
  f0 = vec3f(0.05);
  ks = 0.75;
  gz = 55.0;
  kl = 0.95;
  c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
} else if (m == 17) {
  c = k * (0.88 + 0.18 * ns.r);
  c = mix(c, c * vec3f(0.5, 0.45, 0.4), gr.a * 0.15 + hid * 0.3);
  f0 = k * 0.35 + 0.05;
  ks = 0.8;
  gz = 70.0;
  kl = 0.85;
  c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
  // изразцы и смальта глав Спаса: спираль, грани, глазурь
} else if (m == 21) {
  let a = fract(u.x + u.y * vK.a * 2.0);
  var b: f32;
  if (a < 0.33) {
    b = 0.0;
  } else if (a < 0.66) {
    b = 1.0;
  } else {
    b = 2.0;
  }
  let g = fract(a * 3.0);
  if (b < 0.5) {
    c = k;
  } else if (b < 1.5) {
    c = lin(vec3f(0.93, 0.92, 0.88));
  } else {
    c = mix(lin(vec3f(0.12, 0.42, 0.36)), lin(vec3f(0.85, 0.62, 0.16)), step(0.5, fract(u.y * 6.0)));
  }
  let w = smoothstep(0.02, 0.005, fwidth(u.y));
  let v = fract(u.y * 22.0);
  let id = vec2f(floor(u.x + u.y * vK.a * 2.0) * 3.0 + b, floor(u.y * 22.0));
  let r = h2(id);
  N = bp(N, vec2f((g - 0.5) * 0.9, ((0.5 - v) * 0.55 + (r - 0.5) * 0.25) * w), 1.0);
  c *= (0.72 + 0.5 * r * w + 0.14) * (1.0 - 0.45 * smoothstep(0.36, 0.49, abs(g - 0.5))) * (1.0 - 0.35 * w * step(0.88, v));
  c = mix(c, c * 0.5, gr.a * 0.3 + hid * 0.4);
  f0 = vec3f(0.06);
  ks = 1.2;
  gz = 130.0;
  wg = false;
  // кирпич: колокольни и Спас
} else if (m == 22 || m == 27) {
  let t = mt(6.0, u / 3.0);
  c = k * (0.42 + 1.05 * t.a) * (0.82 + 0.35 * ns.r);
  N = bp(N, t.rg, 0.8);
  ao *= t.b;
  var wn = 1.0;
  if (m == 22) {
    let wy = fract(u.y / 4.2);
    if (wy > 0.92 || abs(fract(u.x / 3.0) - 0.5) > 0.455) {
      c = lin(vec3f(0.86, 0.82, 0.74)) * (0.8 + 0.3 * ns.g);
    }
    let w = vec2f(abs(fract(u.x / 3.0) - 0.5) * 3.0, wy * 4.2);
    if (w.x < 0.42 && w.y > 1.1 && w.y < 3.1) {
      c = vec3f(0.03);
      ks = 1.0;
      wn = 0.0;
      N = Ng;
      if (w.x > 0.32 || w.y > 2.95) {
        c = lin(vec3f(0.8, 0.66, 0.4));
        ks = 0.0;
      }
    }
  }
  c = mix(c, c * vec3f(0.42, 0.38, 0.35), clamp(gr.a * 0.5 + hid * 0.45, 0.0, 0.8) * wn);
  gz = 20.0;
  c = mix(c, vec3f(0.85, 0.9, 0.97), snow);
  // мозаичный герб в рамке: u и v −.5..5, рисунок по альфе
} else if (m == 41) {
  let Q = 26.0;
  let w = smoothstep(0.05, 0.012, px / 1.4);
  let q = u * Q;
  let i = floor(q);
  let f = abs(fract(q) - 0.5);
  let p = mix(u, (i + 0.5) / Q, w);
  let r = h2(i);
  let r2 = h2(i + 5.0);
  let v = floor(vK.a * 8.5);
  let ax = abs(p.x);
  let mx = max(ax, abs(p.y));
  let GD = vec3f(0.78, 0.5, 0.1);
  let WT = vec3f(0.72, 0.68, 0.56);
  let BL = vec3f(0.03, 0.1, 0.28);
  let RD = vec3f(0.4, 0.04, 0.03);
  var k2: vec3f;
  if (k.r > k.b) {
    if (k.g > k.r * 0.55) {
      k2 = BL;
    } else {
      k2 = WT;
    }
  } else {
    k2 = GD;
  }
  var g: vec3f;
  g = k * 1.05;
  let sh = max(ax - 0.3, max(p.y - 0.24, -p.y - 0.36 + 1.5 * p.x * p.x));
  if (sh > 0.0) {
    g = mix(k, WT, 0.55) * 0.9;
    if (length(fract(p * 6.0) - 0.5) < 0.24) { g = k2 * 0.8; }
    if (p.y > 0.26 && p.y < 0.36 + 0.05 * step(0.5, fract(p.x * 9.0)) && ax < 0.17) { g = GD; }
  } else if (sh > -0.035) {
    g = GD;
  } else {
    let o = p + vec2f(0.0, 0.04);
    var b = 0.0;
    if (v < 1.0) {
      b = step(min(abs(o.x), abs(o.y)), 0.05);
    } else if (v < 2.0) {
      b = step(abs(o.y + ax * 0.9 - 0.06), 0.055);
    } else if (v < 3.0) {
      b = step(0.5, fract(o.y * 5.0 + 0.2));
    } else if (v < 4.0) {
      b = step(0.0, o.x * sign(o.y));
    } else if (v < 5.0) {
      let a = atan2(o.y, o.x);
      b = step(length(o), 0.12 + 0.05 * cos(a * 5.0));
    } else {
      b = step(max(ax - 0.13, abs(o.y) - 0.09), 0.0) + step(abs(ax - 0.1), 0.035) * step(abs(o.y - 0.1), 0.05);
    }
    if (b > 0.5) { g = k2; }
  }
  if (mx > 0.4) {
    if (mx > 0.43) {
      g = GD;
    } else if (cycle(i.x + i.y, 3.0) < 1.0) {
      g = WT;
    } else {
      g = BL;
    }
  }
  let au = step(0.3, g.r - g.b) * step(0.3, g.g);
  c = g * mix(0.9, 0.6 + 0.7 * r, w) * (0.9 + 0.25 * ns.r);
  N = bp(N, (vec2f(r, r2) - 0.5) * 0.4 * w + (ns.rg - 0.5) * 0.1, 1.0);
  let s = smoothstep(0.4, 0.48, max(f.x, f.y)) * w;
  c *= 1.0 - 0.5 * s;
  c = mix(c, c * 0.5, hid * 0.3);
  f0 = mix(vec3f(0.05), vec3f(0.95, 0.58, 0.18), au);
  kl = 1.0 - 0.55 * au;
  ks = 1.0 - 0.7 * s;
  gz = mix(130.0, 60.0, au);
  lm = au;
  // мозаика: золотая и цветная смальта, каждый кубик чуть повёрнут; 38 — фигура с нимбом, u: ширина −1..1, высота 0..2
} else if (m == 36 || m == 38) {
  let Q = select(24.0, 23.0, m == 38);
  let q = u * Q;
  let i = floor(q);
  let f = abs(fract(q) - 0.5);
  let w = smoothstep(select(0.035, 0.06, m == 38), 0.01, px);
  let r = h2(i);
  let r2 = h2(i + 5.0);
  let e = (i + 0.5) / Q;
  let GD = vec3f(0.75, 0.47, 0.1);
  let BL = vec3f(0.03, 0.11, 0.27);
  let TQ = vec3f(0.05, 0.27, 0.25);
  if (m == 38) {
    let ax = abs(e.x);
    let y = e.y;
    let bg = select(GD, TQ, y < 0.16);
    let bw = mix(0.52, 0.3, smoothstep(0.1, 1.35, y)) + 0.05 * sin(y * 5.0);
    let hd = length((e - vec2f(0.0, 1.62)) * vec2f(1.15, 0.9));
    let ha = length(e - vec2f(0.0, 1.62));
    var rb = select(mix(k.bgr, vec3f(0.62, 0.55, 0.45), 0.35), k, e.x * 0.8 + y * 0.28 > 0.26 + 0.05 * sin(y * 9.0));
    rb *= 0.62 + 0.55 * smoothstep(-0.3, 0.6, sin(e.x * 30.0 + y * 3.0 + sin(y * 4.0)));
    k = bg;
    if (ax > 0.84 || (y > 1.93 && ax < 0.84) || y < 0.06) {
      k = select(vec3f(0.5, 0.08, 0.05), BL, cycle(floor(e.x * 6.0) + floor(y * 6.0), 2.0) < 0.5);
    }
    if (ha < 0.33) { k = select(vec3f(0.95, 0.66, 0.2), vec3f(0.45, 0.07, 0.04), ha > 0.29); }
    if (y < 1.42 && y > 0.08 && ax < bw) { k = rb; }
    if (y > 1.3 && y < 1.42 && ax < 0.12) { k = vec3f(0.55, 0.36, 0.22); }
    if (hd < 0.19) { k = select(vec3f(0.62, 0.41, 0.26), vec3f(0.13, 0.07, 0.035), e.y > 1.7 - 0.25 * ax); }
    if (hd < 0.24 && e.y < 1.54 && e.y > 1.36 && ax < 0.13) { k = vec3f(0.15, 0.08, 0.04); }
    if (length(e - vec2f(-0.2, 1.02)) < 0.075 || length(e - vec2f(0.16, 0.92)) < 0.07) {
      k = vec3f(0.62, 0.41, 0.26);
    }
    if (e.x > 0.1 && e.x < 0.32 && y > 0.72 && y < 0.9) { k = vec3f(0.5, 0.07, 0.05); }
  } else {
    let gd = k.r - k.b > 0.25;
    let o = abs(fract(mix(u, e, w) / 1.15) - 0.5);
    let wo = smoothstep(0.38, 0.1, px);
    let a = atan2(o.y, o.x);
    let l = length(o);
    let ro = l - 0.23 - 0.1 * cos(a * 4.0);
    let k2 = select(GD, BL, gd);
    let k3 = select(vec3f(0.7, 0.67, 0.58), vec3f(0.45, 0.07, 0.05), gd);
    k = mix(k, select(k2, k3, l < 0.09), wo * smoothstep(px * 0.6 + 0.001, -px * 0.6, ro) * step(0.035, abs(ro + 0.05)));
    k = mix(k, k3, wo * smoothstep(0.46 - px * 0.5, 0.46 + px * 0.5, max(o.x, o.y)));
  }
  let au = step(0.3, k.r - k.b) * step(0.3, k.g);
  let nz = mt(13.0, u * 0.31);
  c = k * mix(0.62 + 0.5 * nz.r, 0.55 + 0.75 * r, w) * (0.9 + 0.3 * ns.r);
  N = bp(N, (vec2f(r, r2) - 0.5) * 0.34 * w + (ns.rg - 0.5) * 0.1 + (nz.rg - 0.5) * 0.3 * (1.0 - w), 1.0);
  let s = smoothstep(0.4, 0.48, max(f.x, f.y)) * w;
  c *= 1.0 - 0.55 * s;
  f0 = mix(vec3f(0.05), vec3f(0.95, 0.58, 0.18), au);
  kl = 1.0 - 0.6 * au;
  ks = (1.0 - 0.7 * s) * mix(0.9, 0.85, au);
  gz = mix(120.0, 60.0, au);
  lm = au;
  // асфальт моста: u вдоль, v поперёк от оси; сплошная, пунктир, край, накатанные колеи
} else if (m == 42) {
  var t = mt(3.0, vP.xz * 0.33);
  let t2 = mt(16.0, vP.xz * 0.07);
  t.a = mix(mt(3.0, vP.zx * 0.071).a, t.a, smoothstep(0.05, 0.008, px));
  let a = abs(u.y);
  let fw = fwidth(u.y) * 0.7 + 0.004;
  let q = 0.75 + 0.5 * ns.g;
  let d = smoothstep(0.36, 0.33, abs(fract(u.x / 9.0) - 0.5));
  var l = smoothstep(0.07 + fw, 0.07 - fw, abs(a - 0.17));
  l = max(l, max(smoothstep(0.07 + fw, 0.07 - fw, abs(a - 3.65)), smoothstep(0.07 + fw, 0.07 - fw, abs(a - 7.2))) * d);
  l = max(l, smoothstep(0.07 + fw, 0.07 - fw, abs(a - 10.6)));
  l *= min(1.0, 0.09 / fw);
  let b = mt(13.0, vP.xz * 0.23);
  let b2 = mt(13.0, vP.xz * 0.05 + 0.3);
  c = k * (0.35 + 1.35 * t.a) * (0.6 + 0.4 * t.b) * (0.88 + 0.24 * b.r) * (1.0
    + 0.3 * smoothstep(0.5, 0.62, b2.r + (b.g - 0.5) * 0.25)) * mix(0.55, 1.0, t2.b) * (1.0
    - 0.14 * smoothstep(0.55, 0.1, abs(fract(a / 3.55) * 2.0 - 1.0)));
  c = mix(c, vec3f(0.66, 0.66, 0.63), clamp(l * q, 0.0, 1.0));
  N = bp(N, t.rg, 0.8 * smoothstep(0.3, 0.02, fw));
  ks = 0.1;
  gz = 20.0;
  c = mix(c, vec3f(0.8, 0.84, 0.92), uWinter * 0.35 * (1.0 - smoothstep(0.1, 0.6, abs(fract(a / 3.55) * 2.0 - 1.0)) * 0.8));
  // металлические панели: u и v — номера панелей
} else if (m == 43) {
  let i = floor(u);
  let f = abs(fract(u) - 0.5);
  let fw = fwidth(u);
  let j2 = smoothstep(0.485 - fw, 0.5 - fw * 0.4, f) * smoothstep(vec2f(0.45), vec2f(0.1), fw);
  let r = h2(i);
  let v = smoothstep(0.6, 0.15, max(fw.x, fw.y));
  c = k * (0.95 + 0.08 * (r - 0.5) * v) * (0.94 + 0.08 * ns.r) * (1.0 - 0.36 * max(j2.x, j2.y));
  c = mix(c, c * vec3f(0.66, 0.63, 0.58), hid * 0.3);
  N = bp(N, (vec2f(h2(i + 3.0), h2(i + 9.0)) - 0.5) * 0.05 * v, 1.0);
  f0 = vec3f(0.2);
  ks = 0.9;
  gz = 46.0;
  kl = 0.85;
  c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
} else if (m == 20) {
  c = k * (0.8 + 0.3 * ns.r);
  let f = fract(u * 3.0) - 0.5;
  let a = atan2(f.x, f.y);
  let r = length(f);
  let s = step(r, 0.17 + 0.09 * cos(a * 5.0));
  c = mix(c, vec3f(0.6, 0.32, 0.07), s);
  f0 = mix(vec3f(0.06), vec3f(1.0, 0.65, 0.25), s);
  ks = 0.5 + 0.5 * s;
  gz = 90.0;
  lm = s;
  kl = 1.0 - 0.6 * s;
} else if (m == 18) {
  let q = u;
  let id = floor(q + 0.5);
  let l = min(abs(fract(q.x) - 0.5), abs(fract(q.y) - 0.5));
  let g = smoothstep(0.02, 0.05, l);
  let F = 0.25 + 0.75 * pow(1.0 - max(dot(N, V), 0.0), 4.0);
  let al = k.g < 0.001;
  var chosen4: f32;
  if (al) {
    chosen4 = 1.2 + 0.5 * n2(q * 0.9);
  } else if (abs(vK.a - 0.75) < 0.02) {
    chosen4 = 0.1 + 0.95 * step(h2(floor(q * 0.5 + 0.5) + floor(vP.xz * 0.02)), 0.36);
  } else if (vK.a < 0.98) {
    chosen4 = 0.42 + 0.2 * n2(q * vec2f(0.5, 0.9));
  } else if (vP.x < -6900.0 && vP.z < -4900.0) {
    chosen4 = 0.16 + 0.6 * step(h2(vec2f(floor(vP.y / 4.2), floor((vP.x + vP.z) / 8.0))), 0.42);
  } else {
    chosen4 = (0.22 + 0.95 * smoothstep(0.3, 0.7, n2(vP.xz * 0.21 + vP.y * 0.13))) * (0.88 + 0.24 * h2(id));
  }
  let q3 = (select(k, vec3f(0.05), al) * 0.12 + vec3f(1.0, 0.8, 0.5) * uNight * 0.3 * chosen4) * (1.0 - F);
  let fw = max(length(dpdx(q)), length(dpdy(q)));
  let e = mix(0.9, g, smoothstep(0.45, 0.12, fw));
  N = bp(N, (vec2f(h2(id), h2(id + 3.7)) - 0.5) * 0.07 * smoothstep(0.45, 0.12, fw), 1.0);
  c = vec3f(0.3) * (0.7 + 0.5 * ns.r);
  kl = 1.0 - e;
  f0 = vec3f(0.24);
  ks = e;
  gz = 320.0;
  ad = q3 * e;
  ao = mix(ao, 1.0, 0.5);
  wg = false;
} else if (m == 26) {
  c = k * (0.86 + 0.14 * smoothstep(0.04, 0.1, abs(fract(u.x * 0.62) - 0.5)));
  let sd = dot(normalize(vN), normalize(vec3f(0.55, -0.35, 0.75)));
  ad = k * uNight * 0.95 * (0.22 + 0.78 * sd * sd) * (1.15 - 0.55 * u.y) * (0.75 + 0.25 * n2(u * vec2f(1.4, 0.6)));
  wg = false;
} else if (m == 19) {
  kl = 1.0 - uNight;
  ad = k * 4.5 * uNight;
  ks = 0.6;
  gz = 120.0;
  wg = false;
  // огонь ростральных колонн: u −1..1, v 0..1
} else if (m == 32) {
  let y = u.y;
  let n = fbm(vec2f(u.x * 1.7 + vP.x * 0.3, y * 2.2 - uTime * 1.9));
  let e = 1.0 - abs(u.x + (n - 0.5) * 0.9 * y) / (0.95 - 0.7 * y) - y * y * 0.95 + n * 0.55;
  if (e < 0.3) { discard; return; }
  kl = 0.0;
  ad = mix(vec3f(3.4, 0.75, 0.06), vec3f(9.0, 5.2, 1.7), smoothstep(0.35, 0.95, e));
  wg = false;
} else if (m == 1) {
  c = vec3f(0.2, 0.192, 0.184) * (0.7 + 0.5 * mt(5.0, vP.xz / 3.0).a);
} else if (m == 4 || m == 9 || m == 14 || m == 29) {
  c = k * select(1.0, 0.42, m == 4) * (0.8 + 0.4 * ns.r);
  if (m == 14) { ao *= 0.55; }
  c = mix(c, vec3f(0.86, 0.9, 0.98), snow);
}
