// Место, поворот по курсу, крен вправо и нос вверх: iA = место и курс, iB = размер, крен, тангаж.
fn stand(a: vec4f, b: vec4f) -> mat3x3f {
  let s = sin(a.w);
  let c = cos(a.w);
  let r = sin(b.y);
  let k = cos(b.y);
  let p = sin(b.z);
  let q = cos(b.z);
  return mat3x3f(c, 0, s, 0, 1, 0, -s, 0, c) * mat3x3f(1, 0, 0, 0, q, p, 0, -p, q) * mat3x3f(k, -r, 0, r, k, 0, 0, 0, 1);
}
