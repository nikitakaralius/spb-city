// полоса шириной 2h с краем aa
fn LN(d: f32, h: f32, aa: f32) -> f32 {
  return smoothstep(h + aa, h - aa * 0.5, d) * min(1.0, h * 2.0 / aa);
}

fn jn(x_in: f32, w: f32, f_in: f32) -> f32 {
  var x = x_in;
  var f = f_in;
  x += 0.5 * w;
  f = max(f, 0.002);
  let e = vec2f(x + 0.5 * f, x - 0.5 * f);
  let I = floor(e) * w + min(fract(e), vec2f(w));
  return clamp((I.x - I.y) / f, 0.0, 1.0);
}

fn jn2(q: vec2f, w: vec2f, f: vec2f) -> f32 {
  let o = vec2f(q.x + 0.5 * cycle(floor(q.y), 2.0), q.y);
  let a = mix(jn(o.x, w.x, f.x), w.x, smoothstep(0.5, 1.4, f.y));
  let b = jn(o.y, w.y, f.y);
  return 1.0 - (1.0 - a) * (1.0 - b);
}

// Дворцовая: диабазовая брусчатка и гранитные полосы вокруг колонны
fn palace(w: vec2f, px: f32) -> vec3f {
  let p = vec2f(w.x * 0.809 - w.y * 0.588, w.x * 0.588 + w.y * 0.809);
  let S_ = vec2f(5.2, 7.6);
  var q = p * S_;
  let u = vec2f(dX_.x * 0.809 - dX_.y * 0.588, dX_.x * 0.588 + dX_.y * 0.809);
  let v = vec2f(dY_.x * 0.809 - dY_.y * 0.588, dY_.x * 0.588 + dY_.y * 0.809);
  let f = (abs(u) + abs(v)) * S_;
  let j = jn2(q, vec2f(0.1, 0.14), f);
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  let r = h2(floor(q));
  let c = mix(vec3f(0.105, 0.106, 0.115), vec3f(0.15, 0.143, 0.142), mix(r, 0.5, smoothstep(0.4, 1.3, max(f.x, f.y)))) * (0.75
    + 0.5 * fbm(p * 0.21)) * (1.0 - 0.55 * j);
  let m = max(abs(p.x), abs(p.y));
  let aa = max(px * 1.2, 0.03);
  var b = 0.0;
  let g = abs(fract(p / 18.0 + 0.5) - 0.5) * 18.0;
  if (m > 17.0) {
    b = max(LN(g.x, 0.42, aa), LN(g.y, 0.42, aa));
  } else {
    b = max(LN(abs(m - 16.6), 0.6, aa), LN(abs(m - 9.6), 0.45, aa));
  }
  let e = abs(abs(fract(p / 18.0) - 0.5) * 18.0);
  let dg = abs(e.x + e.y - 5.2) * 0.707;
  let d2 = abs(abs(p.x) - abs(p.y)) * 0.707;
  if (m > 18.0) {
    b = max(b, LN(dg, 0.26, aa) * 0.8);
  } else {
    b = max(b, LN(d2, 0.3, aa));
  }
  let k = fract(vec2f(p.x + p.y, p.x - p.y) * 0.55);
  let jj = mix(1.0, mix(0.72, 1.0, smoothstep(0.0, 0.05, min(k.x, k.y))), smoothstep(0.06, 0.01, px));
  return mix(c, vec3f(0.33, 0.285, 0.265) * (0.82 + 0.3 * fbm(p * 0.8)) * jj, clamp(b, 0.0, 1.0) * 0.92);
}

fn slab(p: vec2f, px: f32) -> vec3f {
  let S_ = vec2f(1.9, 2.9);
  var q = p * S_;
  let f = (abs(dX_) + abs(dY_)) * S_;
  let j = jn2(q, vec2f(0.034, 0.05), f);
  q.x += 0.5 * cycle(floor(q.y), 2.0);
  let r = mix(h2(floor(q)), 0.5, smoothstep(0.4, 1.3, max(f.x, f.y)));
  let big = h2(floor(p * S_ / vec2f(6.0, 8.0)) + 7.0);
  return vec3f(0.2, 0.192, 0.184) * (0.86 + 0.2 * r + 0.07 * big) * (0.8 + 0.4 * fbm(p * 0.3)) * (1.0 - 0.62 * j);
}
