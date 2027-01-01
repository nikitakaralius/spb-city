fn caus(p: vec2f, t: f32) -> f32 {
  let a = cycle2(p, vec2f(6.2832)) - 250.0;
  var i = a;
  var c = 1.0;
  for (var n = 0; n < 4; n++) {
    let q = t * (1.0 - 3.5 / f32(n + 1));
    i = a + vec2f(cos(q - i.x) + sin(q + i.y), sin(q - i.y) + cos(q + i.x));
    c += 1.0 / length(vec2f(a.x * 0.005 / sin(i.x + q), a.y * 0.005 / cos(i.y + q)));
  }
  c = 1.17 - pow(c / 4.0, 1.4);
  return min(pow(abs(c), 7.0), 2.5);
}

fn cauL(P: vec3f, N: vec3f, d: f32) -> vec3f {
  let h = P.y - uWl;
  let L = vec3f(uSun.x, -uSun.y, uSun.z);
  let up = N.y < -0.35;
  var chosen: f32;
  if (up) {
    chosen = smoothstep(12.0, 1.0, h);
  } else {
    chosen = smoothstep(5.2, 0.2, h);
  }
  let k = select(max(dot(N, L), 0.0) * 0.75 + 0.3, 1.15, up) * chosen * (1.0 - smoothstep(45.0, 75.0, d)) * (1.0 - uWinter);
  if (k < 0.01 || h < 0.0 || uSun.y < 0.03) { return vec3f(0); }
  var u: vec2f;
  if (up) {
    u = P.xz;
  } else {
    u = vec2f(dot(P.xz, normalize(vec2f(-N.z, N.x) + 1.0e-5)), P.y * 0.62 - P.x * 0.1);
  }
  let W = vec3f(P.x, uWl + 0.1, P.z);
  let Z = vec3f(uSun.x, 0.0, uSun.z);
  let M = Z / max(uSun.y, 0.25) * h;
  var s = shadow(W + select((N * 1.4 + Z * 0.4) * h, M, up), vec3f(0, 1, 0));
  var s2 = s;
#ifndef S1
  if (up) { s2 = shadow(W + M * 2.6, vec3f(0, 1, 0)); }
#endif
  if (up) { s = 0.62 + 0.3 * s + 0.2 * s2; }
  // под сводом свет приходит и от дальней освещённой воды
  return uSunC * k * s * (0.04 + caus(u * select(2.1, 1.7 / (1.0 + h * 0.14), up), uTime * 0.8 + 9.0) * 2.6);
}
