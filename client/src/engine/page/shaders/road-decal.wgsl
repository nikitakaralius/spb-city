fn ov(q: ptr<function, vec4f>, c: vec3f, a_in: f32) {
  var a = a_in;
  a = clamp(a, 0.0, 1.0);
  (*q) = vec4f(mix((*q).rgb, c, a), 1.0 - (1.0 - (*q).a) * (1.0 - a));
}

fn road5(s: f32, o: f32, hw: f32, rw: f32, lw: f32, px: f32, in_: bool, lit_: ptr<function, f32>) -> vec4f {
  var q = vec4f(0);
  (*lit_) = 0.0;
  let eb = select(hw - abs(o), 9.0, in_);
  let ps = o / lw + rw * 0.5;
  let ln = floor(ps);
  let lx = select(9.0, (fract(ps) - 0.5) * lw, ps > 0.0 && ps < rw);
  let dx = vec2f(dpdx(s), dpdx(o));
  let dy = vec2f(dpdy(s), dpdy(o));
  let place = vec3f(s * 0.0069, o * 0.0687, 13.0);
  let t1 = textureSampleGrad(uMt, uMtSampler, place.xy, i32(place.z), dx * vec2f(0.0069, 0.0687), dy * vec2f(0.0069, 0.0687));
  let place2 = vec3f(s * 0.106, o * 0.144, 13.0);
  let t2 = textureSampleGrad(uMt, uMtSampler, place2.xy, i32(place2.z), dx * vec2f(0.106, 0.144), dy * vec2f(0.106, 0.144));
  var n = t1.b;
  var n1 = mix(t2.b, t2.r, 0.5);
  let W = uWinter;
  var tr = smoothstep(mix(0.42, 0.66, W), 0.1, abs(abs(lx) - 0.8 + W * (n1 - 0.5) * 0.35));
  let sg = ln * 7.3;
  if (W < 0.5) {
    var a = tr * (0.12 + 0.3 * n)
      + smoothstep(0.5, 0.05, abs(lx)) * (0.1 + 0.36 * smoothstep(0.35, 0.7, n2(vec2f(s * 0.05 + sg, 3.0)))) * (0.5 + 0.8 * n1);
    if (px < 0.12) {
      let c = vec2f(s / 1.9, ln);
      let i = floor(c);
      let h = h2(i + 3.0);
      let d = vec2f((fract(c.x) - 0.5) * 1.9 - (h - 0.5), lx - (h2(i + 8.0) - 0.5) * 0.9);
      let r = 0.05 + 0.26 * fract(h * 17.0) * fract(h * 17.0);
      a = max(a, 0.72 * step(h, 0.5) * smoothstep(r + px, r * 0.55, length(d) + 0.05 * (n1 - 0.5)));
      let u = s / 8.0;
      let k = floor(u);
      let x = abs((fract(u) - 0.2 - 0.6 * h1(k + hw)) * 8.0 + (n2(vec2f(o * 0.6, k)) - 0.5) * 1.1 + (n1 - 0.5) * 0.12);
      a = max(a, 0.85 * step(h1(k * 3.0 + hw), 0.6) * smoothstep(0.022 + px * 0.6, 0.004, x) * smoothstep(0.12, 0.03, px));
    }
    ov(&q, vec3f(0.012), a * 0.75);
    if (eb < 1.1) {
      let d = smoothstep(0.75, 0.02, eb + (n1 - 0.5) * 0.4);
      ov(&q, vec3f(0.155, 0.135, 0.108) * (0.7 + 0.5 * n1), d * 0.62);
      let fl = smoothstep(0.55, 0.75, t1.g * 0.6 + n1 * 0.5) * smoothstep(0.3, 0.02, eb + (t2.a - 0.5) * 0.3);
      ov(&q, vec3f(0.34, 0.33, 0.3), fl * 0.45 * smoothstep(0.1, 0.02, px));
      (*lit_) = max(d, fl);
    }
  } else {
    let place3 = vec3f(s * 0.37, o * 0.37, 11.0);
    let t3 = textureSampleGrad(uMt, uMtSampler, place3.xy, i32(place3.z), dx * 0.37, dy * 0.37);
    let dn = (t3.z - 0.55) * 0.55 + (t3.w - 0.5) * 0.5;
    n1 = clamp(n1 + dn, 0.0, 1.0);
    tr = clamp(tr + dn * tr * (1.0 - tr) * 3.0, 0.0, 1.0);
    n = clamp(n + dn * 0.6, 0.0, 1.0);
    let e = smoothstep(1.5, 0.25, eb + (n - 0.5) * 1.2);
    let b = (1.0 - tr * 0.85) * (0.45 + 0.55 * n) * step(abs(lx), 2.0) * smoothstep(0.12, 0.5, n1 + n * 0.35);
    ov(&q, mix(vec3f(0.3, 0.29, 0.285), vec3f(0.6, 0.63, 0.7), n1) * (0.7 + 0.5 * t2.a), b * 0.9);
    ov(&q, vec3f(0.66, 0.7, 0.78) * (0.6 + 0.55 * n1), e);
    ov(
      &q,
      mix(vec3f(0.05), vec3f(0.2, 0.19, 0.182), t2.g),
      tr * (1.0 - 0.8 * smoothstep(0.35, 0.65, t1.g)) * (1.0 - e) * (0.35 + 0.45 * smoothstep(0.25, 0.6, n1))
    );
    (*lit_) = 1.0;
  }
  {
    let g = vec2f((fract(s / 27.0) - 0.5) * 27.0, eb - 0.27);
    if (abs(g.x) < 0.4 && abs(g.y) < 0.26 && px < 0.1) {
      let in_ = smoothstep(px, -px, max(abs(g.x) - 0.3, abs(g.y) - 0.19));
      let b = smoothstep(0.3, 0.42, abs(fract(g.x * 11.0) - 0.5));
      let c = mix(vec3f(0.006), vec3f(0.1, 0.09, 0.082), max(b, step(0.15, abs(g.y)) * 0.9));
      ov(&q, mix(c, vec3f(0.05), smoothstep(0.015, 0.04, px)), in_);
      (*lit_) = max((*lit_), in_);
    }
  }
  return q;
}
