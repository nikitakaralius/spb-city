fn L(u: vec2f) -> vec4f {
  let w = u + vec2f(fb(u, vec2i(9), 5, 3), fb(u, vec2i(9), 5, 8)) * 0.013;
  let m = fb(w, vec2i(3), 6, 1) + 0.3 * fb(w, vec2i(14), 5, 12);
  let e = 0.009;
  let p = S(-0.13 - e, -0.13 + e, m);
  let o = S(-0.165 - e, -0.165 + e, m + 0.05 * fb(u, vec2i(20), 3, 90));
  let q = S(-0.4 - e * 1.6, -0.4 + e * 1.6, m);
  let g = gr(u, 21);
  let b = fb(u, vec2i(30), 5, 31);
  var k = u * vec2f(16.0, 54.0);
  k.x += 0.5 * cycle(floor(k.y), 2.0);
  let f = fract(k);
  let d = min(f, 1.0 - f) * vec2f(0.25, 0.074);
  let id = h1(vec2i(floor(k)), vec2i(16, 54), 5);
  let br = S(0.003, 0.012, min(d.x, d.y) + b * 0.003);
  let curl = S(0.08, 0.0, m + 0.13) * p;
  let c = cr(u, vec2i(5), 0.011, 41) * p;
  let fl = pt(u, 60, 44, 0.42) * p * S(0.05, 0.45, fb(u, vec2i(5), 3, 45));
  let cz = cr(u, vec2i(26), 0.03, 47) * p * S(0.1, 0.5, fb(u, vec2i(4), 3, 48));
  let h = q * 0.013
    + o * 0.0018
    + p * 0.0028
    + curl * 0.0015
    + g * 0.0005
    + b * mix(0.0026, 0.0008, p)
    + br * 0.008 * (1.0 - q)
    - c * 0.002
    - fl * 0.003
    - cz * 0.0008;
  let t = mix(
    mix(mix(0.02 + 0.1 * id * br, 0.27 + b * 0.13 + g * 0.05, q), 0.42, o * 0.75),
    0.62 + b * 0.07 + fb(u, vec2i(4), 4, 71) * 0.11 + g * 0.03 - c * 0.2 - fl * 0.24 - cz * 0.08,
    p
  );
  return vec4f(h, t, 1.0 - 0.3 * c, 0);
}
