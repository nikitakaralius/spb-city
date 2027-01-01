fn L(u: vec2f) -> vec4f {
  let a = fb(u, vec2i(4), 5, 1);
  let b = fb(u, vec2i(40), 4, 31);
  let e = S(0.16, 0.5, a + 0.25 * b);
  let g = gr(u, 51);
  let v = vo(u * 70.0, vec2i(70), 71, 1.0);
  var h = -0.032 + a * 0.01 + b * 0.006 + g * 0.0015 + S(0.6, 0.2, v.x) * 0.006 * v.z;
  var t = mix(0.36, 0.14, S(0.35, 0.8, e)) + b * 0.08 + g * 0.04 + (v.z - 0.5) * 0.09;
  // девять слоёв тонких стеблей, лежат кустиками
  for (var k = 0; k < 9; k++) {
    let n = 26 + k * 3;
    let p = u * f32(n);
    let i = vec2i(floor(p));
    for (var y = -1; y < 2; y++) {
      for (var x = -1; x < 2; x++) {
        let c = i + vec2i(x, y);
        let r = h2(c, vec2i(n), k * 9 + 2);
        let q = h2(c, vec2i(n), k * 9 + 5);
        if (q.y < e * 1.25) { continue; }
        let an = gn(vec2f(f32(md(c.x, n)), f32(md(c.y, n))) * 6.0 / f32(n), vec2i(6), 91) * 4.0 + (r.x - 0.5) * 4.4 + f32(k) * 0.7;
        let d = p - (vec2f(c) + r);
        let w = vec2f(cos(an), sin(an));
        let s = dot(d, w) / (0.75 + 0.5 * r.y);
        if (s < 0.0 || s > 1.0) { continue; }
        let o = abs(dot(d, vec2f(-w.y, w.x)) - (q.x - 0.5) * 0.8 * s * s);
        let z = 0.06 * (1.0 - s * s * 0.8);
        if (o < z) {
          let H = -0.026 + 0.05 * (s * (1.6 - s)) * (0.45 + 0.8 * q.y) + 0.004 * f32(k) - o * 0.05;
          if (H > h) {
            h = H;
            t = 0.36 + 0.36 * rd(q.x, 7) + 0.2 * s - 0.14 * S(0.5, 1.0, 1.0 - o / z);
          }
        }
      }
    }
  }
  return vec4f(h, t, 1.0, 0);
}
