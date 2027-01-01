fn L(u: vec2f) -> vec4f {
  let w = u + vec2f(fb(u, vec2i(3), 5, 3), fb(u, vec2i(3), 5, 8)) * 0.09;
  let a = fb(w, vec2i(3), 5, 1);
  let v = abs(fb(w, vec2i(2, 4), 4, 21));
  let z = abs(fb(w, vec2i(6, 9), 3, 41));
  let n = S(0.07, 0.0, v) * (0.5 + 0.5 * S(-0.3, 0.4, a));
  let t = S(0.035, 0.0, z) * S(0.0, 0.4, a);
  return vec4f(a * 0.0004 + gr(u, 51) * 0.00004, 0.62 + a * 0.22 - n * 0.42 - t * 0.2, 1.0, 0);
}
