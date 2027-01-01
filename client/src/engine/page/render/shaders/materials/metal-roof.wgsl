fn L(u: vec2f) -> vec4f {
  let a = fb(u, vec2i(5, 3), 3, 21);
  let b = fb(u, vec2i(30), 4, 31);
  let x = u.x * 4.0;
  let i = floor(x);
  let f = (fract(x) - 0.5) * 0.6;
  let d = 0.3 - abs(f);
  let y = u.y + h1(vec2i(i32(i), 0), vec2i(4, 1), 3);
  let yy = (fract(y) - 0.5) * 2.4;
  let sm = S(0.013, 0.006, d);
  let lp = S(0.0, 0.004, yy) * S(0.03, 0.022, yy);
  var ru = S(0.25, 0.6, fb(u, vec2i(8, 5), 5, 41) + 0.55 * S(0.05, 0.0, d) + 0.4 * S(0.05, -0.06, abs(yy - 0.02)) - 0.12) + 0.0;
  let dr = S(0.3, 0.75, fb(u, vec2i(44, 3), 3, 61));
  ru = clamp(ru + 0.35 * dr * S(0.2, 0.0, yy) * S(-0.6, 0.0, yy), 0.0, 1.0);
  let h = sm * 0.022 + S(0.03, 0.013, d) * 0.0015 + lp * 0.0045 + a * 0.0034 + b * 0.0004 * ru + ru * 0.0012 * gr(u, 51);
  return vec4f(
    h,
    mix(
      0.45 + a * 0.12 + b * 0.09 + gr(u, 55) * 0.03 + 0.07 * (h1(vec2i(i32(i), i32(floor(y))), vec2i(4, 1), 7) - 0.5),
      0.8 + b * 0.2 + gr(u, 53) * 0.06,
      ru
    ),
    1.0,
    0
  );
}
