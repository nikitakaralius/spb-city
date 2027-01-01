fn L(u: vec2f) -> vec4f {
  let j = vec2f(fb(u, vec2i(44), 4, 3), fb(u, vec2i(44), 4, 8));
  let w = u + vec2f(fb(u, vec2i(5), 3, 13), fb(u, vec2i(5), 3, 18)) * 0.018 + j * 0.0045;
  let n = fb(u, vec2i(28), 3, 31) + 0.4 * j.x;
  let G = S(-0.12, 0.22, fb(u, vec2i(3), 3, 51));
  let Q = S(-0.02, 0.3, fb(u, vec2i(4), 3, 57) + 0.35 * G - 0.15);
  let a = vo(w * 3.0, vec2i(3), 1, 1.0).y * 2.667;
  let b = vo(w * 9.0, vec2i(9), 5, 1.0).y * 0.889;
  let k = vo((u + j * 0.0035) * 36.0, vec2i(36), 9, 1.0).y * 0.222;
  let d = (0.0125 + 0.013 * n) * G;
  let e = (0.007 + 0.009 * n) * Q;
  let f = 0.0055 + 0.007 * n;
  let A = 1.0 - S(d * 0.45, d + 0.003, a + (1.0 - step(0.002, d)));
  let E = 1.0 - S(e * 0.4, e + 0.003, b + (1.0 - step(0.002, e)));
  let K = 1.0 - S(f * 0.3, f + 0.0035, k + (1.0 - step(0.001, f)));
  let c = max(A, E * 0.85);
  return vec4f(-c * 0.006 - K * 0.003 + S(0.05, 0.0, a) * G * 0.0015, 1.0 - K, 1.0 - c, 0);
}
