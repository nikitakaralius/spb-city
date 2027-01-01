fn L(u: vec2f) -> vec4f {
  let a = fb(u, vec2i(3), 5, 1);
  var s = 0.0;
  let f = fb(u, vec2i(64, 5), 4, 31);
  let c = fb(u, vec2i(7), 5, 41);
  for (var k = 0; k < 5; k++) {
    var n: i32;
    if (k == 0) {
      n = 9;
    } else if (k == 1) {
      n = 17;
    } else if (k == 2) {
      n = 31;
    } else if (k == 3) {
      n = 55;
    } else {
      n = 90;
    }
    let x = u.x * f32(n) + fb(u, vec2i(5, 8), 3, 90 + k) * 0.4;
    let i = i32(floor(x));
    let r = h2(vec2i(i, 0), vec2i(n, 1), 10 + k);
    let y = fract(r.y - u.y);
    let l = 0.2 + 0.75 * r.x * r.x;
    let w = abs(fract(x) - 0.5);
    let o = y / l;
    // сверху узкая струйка, ниже расплывается и сходит на нет
    var chosen: f32;
    if (k == 0) {
      chosen = 0.35;
    } else if (k == 1) {
      chosen = 0.6;
    } else {
      chosen = 1.0;
    }
    s = max(
      s,
      step(0.38, rd(r.x, 7)) * S(1.0, 0.05, o) * S(0.0, 0.09, o) * S(0.1 + 0.38 * S(0.0, 0.25, o), 0.0, w + f * 0.1) * (0.35
      + 0.65 * rd(r.y, 13)) * (0.6 + 0.6 * S(-0.3, 0.3, f)) * chosen
    );
  }
  return vec4f(0.0, clamp(s * 0.9 + 0.2 * f + 0.14 * c + 0.1, 0.0, 1.0), clamp(0.5 + a * 0.55 + c * 0.3, 0.0, 1.0), 0);
}
