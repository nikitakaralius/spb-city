fn L(u: vec2f) -> vec4f {
  let b = fb(u, vec2i(40), 4, 31);
  let g = gr(u, 51);
  let a = fb(u, vec2i(3), 5, 21);
  let w = u + vec2f(fb(u, vec2i(36), 2, 3), fb(u, vec2i(36), 2, 8)) * 0.0009;
  var k = w * vec2f(12.0, 40.0);
  k.x += 0.5 * cycle(floor(k.y), 2.0);
  let id = vec2i(floor(k));
  let q = vec2i(12, 40);
  let f = fract(k);
  let e = min(f, 1.0 - f) * vec2f(0.25, 0.075);
  let t = h1(id, q, 1);
  let r = 0.008;
  var d = select(min(e.x, e.y), r - length(r - e), e.x < r && e.y < r);
  d += b * 0.003 - 0.004 * S(0.7, 1.0, h1(id * 2 + vec2i(step(vec2f(0.5), f)), q * 2, 5)) * S(0.03, 0.0, e.x + e.y);
  let s = S(0.0035, 0.0085, d);
  let tl = (h2(id, q, 9) - 0.5) * 0.006;
  let pit = pt(u, 90, 71, 0.4) * step(0.5, rd(t, 9));
  let bu = S(0.55, 0.0, abs(f.x - 0.3 - 0.4 * t)) * S(0.7, 1.0, h1(id, q, 17));
  let h = mix(
    0.002 + b * 0.0016 + g * 0.0011,
    0.0095 + (t - 0.5) * 0.003 + dot(f - 0.5, tl) + b * 0.0015 + g * 0.0007 - pit * 0.0026,
    s
  );
  return vec4f(
    h,
    mix(
      0.86 + b * 0.1 + g * 0.05,
      0.2 + 0.42 * t + b * 0.14 + g * 0.07 + a * 0.07 - pit * 0.1 - bu * 0.14 + 0.05 * S(0.02, 0.004, d),
      s
    ),
    mix(0.9, 1.0, s),
    0
  );
}
