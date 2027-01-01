fn L(u: vec2f) -> vec4f {
  var h = 0.0;
  let w = u + vec2f(gn(u * 3.0, vec2i(3), 5), gn(u * 3.0, vec2i(3), 6)) * 0.02;
  for (var i = 0; i < 44 + uI; i++) {
    let r = h2(vec2i(i, 0), vec2i(64, 1), 3);
    let q = h2(vec2i(i, 1), vec2i(64, 2), 5);
    let k = 2.0 + 30.0 * pow(f32(i) / 44.0, 1.7);
    let a = (r.x - 0.5) * 2.5;
    let n = vec2i(round(vec2f(cos(a), sin(a)) * k));
    let l = length(vec2f(n));
    if (l < 1.0) { continue; }
    let s = sin(6.2832 * dot(vec2f(n), w) + q.x * 6.2832);
    h += (exp(s * 0.9) - 1.2) * 0.021 / pow(l, 1.12);
  }
  h += fb(u, vec2i(18), 4, 31) * 0.0035;
  return vec4f(h, 0.5 + h * 7.0, 1.0, 0);
}
