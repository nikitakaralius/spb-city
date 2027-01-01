uniform uGhi: vec3f;
uniform uGsh: vec3f;
uniform uSat: f32;

fn grade(c_in: vec3f) -> vec3f {
  var c = c_in;
  // лёгкое подмешивание каналов: яркое уходит в свой тёплый белый, а не в ядовитый чистый цвет
  c = max(c, vec3f(0.0));
  c = vec3f(dot(c, vec3f(0.88, 0.09, 0.03)), dot(c, vec3f(0.05, 0.9, 0.05)), dot(c, vec3f(0.03, 0.09, 0.88)));
  // кривая: плотные тени, прямая середина, длинное мягкое плечо (по Лоттсу: контраст 1.35, белое при 7)
  // яркое сжимаем целиком, а не по каналам: жёлтая стена против низкого солнца остаётся золотой, а не лимонно-белой
  {
    let m = max(c.r, max(c.g, c.b));
    let e = max(m - 0.9, 0.0);
    c *= (min(m, 0.9) + e / (1.0 + e * 0.35)) / max(m, 1.0e-4);
  }
  var x = pow(c, vec3f(1.35)) / (pow(c, vec3f(1.323)) * 1.0177 + 0.4757);
  x = pow(clamp(x, vec3f(0.0), vec3f(1.0)), vec3f(1.0 / 2.2));
  let l = dot(x, vec3f(0.27, 0.62, 0.11));
  x = mix(vec3f(l), x, uSat * (1.0 - 0.16 * smoothstep(0.75, 1.0, l)));
  x *= mix(uGsh, uGhi, smoothstep(0.12, 0.72, l));
  return clamp(x, vec3f(0.0), vec3f(1.0));
}
