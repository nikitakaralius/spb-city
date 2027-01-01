fn k_(i: vec2i, s: i32) -> f32 {
  return h1(i, vec2i(12, 16), s);
}

fn L(u: vec2f) -> vec4f {
  let w = u + vec2f(fb(u, vec2i(14), 3, 3), fb(u, vec2i(14), 3, 8)) * 0.0035;
  let y = w.y * 16.0;
  let j = i32(floor(y));
  let x = w.x * 12.0 + 0.5 * f32(j & 1) + (h1(vec2i(j, 0), vec2i(16, 1), 9) - 0.5) * 0.25;
  let i = i32(floor(x));
  var fx = fract(x);
  let fy = fract(y);
  var l = (k_(vec2i(i, j), 1) - 0.5) * 0.22;
  var r = (k_(vec2i(i + 1, j), 1) - 0.5) * 0.22;
  var I = i;
  if (fx < l) {
    I = i - 1;
    fx += 1.0;
    r = l;
    l = (k_(vec2i(I, j), 1) - 0.5) * 0.22;
  } else if (fx > 1.0 + r) {
    I = i + 1;
    fx -= 1.0;
    l = r;
    r = (k_(vec2i(I + 1, j), 1) - 0.5) * 0.22;
  }
  let id = vec2i(I, j);
  let A = (fx - l) * 0.2;
  let Bq = (1.0 + r - fx) * 0.2;
  let C = (fy - 0.04 * k_(id, 4)) * 0.15;
  let D = (0.99 - 0.05 * k_(id, 5) - fy) * 0.15;
  let rd = 0.022;
  let e = vec2f(min(A, Bq), min(C, D));
  var d = select(min(e.x, e.y), rd - length(rd - e), e.x < rd && e.y < rd);
  let b = fb(u, vec2i(30), 5, 31);
  let g = gr(u, 51);
  let t = k_(id, 7);
  d += b * 0.0035;
  let m = S(0.004, 0.026, d);
  let pk = pt(u, 90, 57, 0.4);
  let top = (k_(id, 11) - 0.5) * 0.007 + (fx - 0.5) * (k_(id, 12) - 0.5) * 0.016 + (fy - 0.5) * (k_(id, 13) - 0.5) * 0.016;
  let st = S(0.003, 0.007, d);
  let h = mix(-0.013 + g * 0.002 + b * 0.003, -0.002 + 0.011 * sqrt(m) + top + b * 0.0034 + g * 0.0009 - pk * 0.0025, st);
  return vec4f(
    h,
    mix(0.17 + g * 0.08 + b * 0.08, 0.3 + 0.38 * t + b * 0.16 + g * 0.13 - pk * 0.1 + 0.08 * (1.0 - m), st),
    mix(0.66, 1.0, st),
    0
  );
}
