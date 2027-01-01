fn L(u: vec2f) -> vec4f {
  let w = u + vec2f(fb(u, vec2i(20), 3, 3), fb(u, vec2i(20), 3, 8)) * 0.0011;
  var k = w * vec2f(6.0, 8.0);
  k.x += 0.5 * cycle(floor(k.y), 2.0);
  let id = vec2i(floor(k));
  let q = vec2i(6, 8);
  let f = fract(k);
  let e = min(f, 1.0 - f) * vec2f(0.5, 0.375);
  let a = fb(u, vec2i(3), 4, 21);
  let b = fb(u, vec2i(40), 3, 31);
  let g = gr(u, 51);
  let t = h1(id, q, 1);
  let pk = pt(u, 80, 57, 0.34) * step(0.6, h1(id, q, 16));
  let v = vo(u * 236.0, vec2i(236), 61, 1.0);
  let sp = S(0.8, 0.95, v.z) - S(0.2, 0.05, v.z);
  let ch = S(0.02, 0.0, e.x + e.y - 0.03 * S(0.6, 1.0, h1(id * 2 + vec2i(step(vec2f(0.5), f)), q * 2, 5)) - b * 0.008);
  let d = min(e.x, e.y);
  let s = S(0.0035, 0.0085, d);
  let tl = (h2(id, q, 9) - 0.5) * 0.007 * step(0.45, h1(id, q, 10));
  let c = step(0.86, h1(id, q, 14)) * S(0.0035, 0.0, abs(dot(f - 0.5, normalize(h2(id, q, 15) - 0.5)) * 0.42 + b * 0.02));
  let h = s * 0.009
    + dot(f - 0.5, tl) * s
    + (h1(id, q, 12) - 0.5) * 0.003 * s
    + b * 0.0005
    + g * 0.0004
    - pk * 0.0016
    - ch * 0.005 * s
    - c * 0.004
    + a * 0.0006;
  return vec4f(
    h,
    mix(0.12, 0.36 + 0.26 * t + a * 0.12 + b * 0.09 + g * 0.06 + sp * 0.1 - pk * 0.09 - ch * 0.12 - c * 0.25, s),
    1.0 - 0.4 * c,
    0
  );
}
