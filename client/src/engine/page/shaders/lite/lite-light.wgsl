fn l1(c: vec3f, N: vec3f, s: f32) -> vec3f {
  let u = (vP.xz - uCtO.xy) / uCtO.z;
  var m: vec4f;
  if (max(abs(u.x - 0.5), abs(u.y - 0.5)) < 0.49) {
    m = textureSample(uCt, uCtSampler, u);
  } else {
    m = vec4f(0.1, 0.1, 0.4, 0.55);
  }
  let x0 = max((m.r * 0.5 + m.g * 0.9) * 64.0 - vP.y, 0.0) * 0.1;
  let k = mix(1.0 / (1.0 + x0 * (0.5 + 0.3 * x0)), 1.0, 0.3 * uNight);
  let up = N.y * 0.5 + 0.5;
  let gi = select(
    uSunC * (mix(vec3f(0.2, 0.185, 0.16), vec3f(0.6, 0.62, 0.68), uWinter) * uSun.y * m.b * (1.0 - up) * 1.1
    + vec3f(0.3, 0.235, 0.165) * (m.a * (1.0 - k) * (0.16 + 0.55 * max(-dot(N.xz, uSun.xz), 0.0) + 0.12 * up))),
    vec3f(0),
    uGi < 0.5
  );
  let wk = 1.0 - 0.42 * uWinter;
  var l = vec3f(1.0, 0.62, 0.3) * (0.12 * wk);
  let w = (vP.xz - uLampO.xy) / uLampO.z;
  if (uNight > 0.01 && max(abs(w.x - 0.5), abs(w.y - 0.5)) < 0.5) {
    l = textureSample(uLamp, uLampSampler, w).rgb;
    let x = max(l.r, max(l.g, l.b));
    l *= vec3f(3.2, 2.8, 2.3) * wk * (1.0 - 0.5 * uWinter) * (x * x * 3.0 / ((x * x + 0.1) * (1.0 + x * 1.5))) * exp(-max(
      vP.y - 3.0,
      0.0
    ) * 0.19) * (N.y * 0.45 + 0.55);
  }
  return c * (uSunC * max(dot(N, uSun), 0.0) * s * shadow(vP, N)
    + (mix(uAmbB, uAmbT, up) + uHor * 0.2 * max(dot(N, normalize(vec3f(uSun.x, 0.15, uSun.z))), 0.0)) * k
    + gi
    + l * uNight);
}
