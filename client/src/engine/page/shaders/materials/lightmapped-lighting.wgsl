var S: f32;
if (dot(Ng, uSun) > 0.0) {
  S = shadow(vP, Ng);
} else {
  S = 0.0;
}
let L0 = lamps(vP, N);
var q = litS(c, N, ao, S, L0) * kl + ad;
if (uWet > 0.01 && wg) {
  ks = max(ks, uWet * 0.8 * smoothstep(-0.2, 0.6, Ng.y + 0.35));
  gz = mix(gz, 90.0, uWet * 0.6);
  f0 = max(f0, vec3f(0.045));
}
// прожекторы снизу: верх полок и щели темнее
if (vK.a < 0.97 && (m == 15 || m == 23 || (m > 33 && m != 36 && m != 38 && m != 41))) {
  q += k * uNight * vec3f(1.5, 1.1, 0.8) * select(0.55, 0.45, m == 23 || m == 35) * 1.5 * clamp(
    0.68 - 0.42 * N.y + 0.2 * (N.x * 0.8 + N.z * 0.6),
    0.12,
    1.2
  ) * mix(0.22, 1.0, ao);
}
if (ks > 0.02) {
  let R = reflect(-V, N);
  var nv = 1.0 - max(dot(N, V), 0.0);
  nv *= nv;
  let F = (f0 + max(vec3f(1.0) - f0, vec3f(0.0)) * nv * nv * sqrt(nv) * select(0.9, 0.5, lm > 0.5)) * ks;
  let ro = clamp(1.0 - gz * 0.006, 0.0, 0.8);
  let s = max(dot(R, uSun), 0.0);
  var e = envL(R, ro);
  if (ro > 0.3) { e = mix(e, mix(uAmbB, uAmbT, R.y * 0.5 + 0.5) * 0.8 + uHor * 0.12, ro * 0.6); }
  // золото не зеленеет от синего неба
  if (f0.r > f0.b * 3.0) { e = mix(e, vec3f(1.04, 1.0, 0.94) * dot(e, vec3f(0.32, 0.46, 0.22)), 0.65); }
  q += F * (e * mix(0.25, 1.0, ao) + min(uSunC * S * pow(s, gz) * (0.35 + gz * 0.05), vec3f(60.0)) + L0 * 0.45 * lm);
  if (lm < 0.5 && gz > 50.0) { A = 1.0 - clamp(F.g, 0.0, 0.95); }
}
