fn L(u: vec2f) -> vec4f {
  let w = u + vec2f(fb(u, vec2i(5, 3), 4, 3) * 0.05, fb(u, vec2i(6, 4), 3, 8) * 0.05);
  let v = vo(w * vec2f(9.0, 3.0), vec2i(9, 3), 1, 1.0);
  let z = vo(w * vec2f(26.0, 9.0), vec2i(26, 9), 5, 1.0);
  let b = fb(u, vec2i(40, 16), 4, 31);
  let a = fb(u, vec2i(3), 3, 21);
  let r = S(0.02, 0.3, v.y);
  let q = S(0.0, 0.22, z.y);
  let h = r * 0.03 + q * 0.008 * r + b * 0.004 + a * 0.004 - 0.02;
  return vec4f(h, 0.22 + 0.32 * r + 0.14 * q * r + b * 0.12 + a * 0.08 + (v.z - 0.5) * 0.1, 1.0, 0);
}
