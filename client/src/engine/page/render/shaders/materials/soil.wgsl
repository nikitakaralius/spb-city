fn L(u: vec2f) -> vec4f {
  let w = u + vec2f(fb(u, vec2i(4), 3, 3), fb(u, vec2i(4), 3, 8)) * 0.05;
  let a = fb(w, vec2i(3, 5), 5, 1);
  let b = fb(u, vec2i(26), 5, 31);
  let g = gr(u, 51);
  let r = fb(w, vec2i(4, 17), 3, 13);
  let z = vo(u * 236.0, vec2i(236), 71, 1.0);
  let cl = pt(u, 14, 61, 0.4) * S(0.0, 0.4, b + a);
  let h = a * 0.012 + r * 0.0035 + b * 0.003 + g * 0.0012 + cl * 0.006;
  return vec4f(h, 0.46 + a * 0.1 + b * 0.07 + g * 0.03 + 0.5 * step(0.968, z.z) * S(0.45, 0.1, z.x), 1.0, 0);
}
