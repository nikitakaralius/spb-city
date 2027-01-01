fn f4(p_in: vec2f, s: i32) -> f32 {
  var p = p_in;
  var a = 0.5;
  var r = 0.0;
  var q = 16;
  for (var i = 0; i < 4; i++) {
    r += a * vn(p, vec2i(q), s + i);
    p *= 2.0;
    q *= 2;
    a *= 0.5;
  }
  return r;
}

fn L(u: vec2f) -> vec4f {
  let p = u * 16.0;
  return vec4f(f4(p, 1), f4(p, 11), vn(p, vec2i(16), 21), vn(p * 4.0, vec2i(64), 31));
}
