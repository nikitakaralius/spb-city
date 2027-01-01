fn L(u: vec2f) -> vec4f {
  let a = fb(u, vec2i(3), 5, 21);
  let b = fb(u, vec2i(28), 4, 31);
  let g = gr(u, 51);
  let cl = fb(u, vec2i(5), 3, 33);
  let p = pt(u, 34, 1, 0.36) * S(-0.05, 0.4, cl);
  let r = pt(u, 80, 5, 0.4) * S(-0.1, 0.35, -cl + 0.1 * b);
  let y = u.y * 10.0;
  let j = i32(floor(y));
  let bd = S(0.022, 0.0, 0.5 - abs(fract(y) - 0.5) + b * 0.01);
  let wd = fb(u, vec2i(7, 120), 3, 61);
  let c = cr(u, vec2i(2), 0.006, 41) * S(0.0, 0.3, fb(u, vec2i(3), 2, 54));
  let dr = fb(u, vec2i(40, 3), 4, 71);
  let ef = S(0.25, 0.7, fb(u, vec2i(6), 5, 81));
  let h = a * 0.0011
    + b * 0.0008
    + g * 0.00045
    + wd * 0.0005
    - p * 0.004
    - r * 0.0018
    - bd * 0.0013
    + (h1(vec2i(j, 0), vec2i(10, 1), 3) - 0.5) * 0.0014
    - c * 0.003;
  return vec4f(
    h,
    0.5
    + a * 0.18
    + b * 0.1
    + dr * 0.1
    + g * 0.05
    + wd * 0.05
    + (h1(vec2i(j, 0), vec2i(10, 1), 9) - 0.5) * 0.09
    + ef * 0.14
    - p * 0.2
    - r * 0.12
    - bd * 0.07
    - c * 0.35,
    1.0 - 0.4 * c,
    0
  );
}
