// порывы ветра и смежные функции листвы
// та же фаза, что в wind.js: деревья, трава и флаги качаются вместе
fn gust(b: vec2f) -> f32 {
  let u = dot(b, vec2f(0.86, -0.51));
  let v = dot(b, vec2f(-0.51, -0.86));
  let k = clamp(
    0.62 * sin(u * 0.052 - uTime * 0.46 + sin(v * 0.021 + uTime * 0.11) * 1.7)
    + 0.55 * sin(u * 0.021 - uTime * 0.173 + v * 0.013 + 1.3)
    + 0.05,
    0.0,
    1.0
  );
  return 0.3 + 0.75 * k;
}

// цвет по породе sp, случайности s и коду b из атласа; lf — доля листвы
fn tcol(sp: f32, s: f32, b: f32, lf: ptr<function, f32>) -> vec3f {
  (*lf) = smoothstep(0.3, 0.42, b);
  let l = clamp((b - 0.4) / 0.6, 0.0, 1.0);
  var h = fract(s * 7.31);
  let g = fract(s * 53.7);
  var a: vec3f;
  if (sp < 0.5) {
    a = vec3f(0.066, 0.108, 0.022);
  } else if (sp < 1.5) {
    a = vec3f(0.058, 0.106, 0.026);
  } else if (sp < 2.5) {
    a = vec3f(0.098, 0.132, 0.034);
  } else if (sp < 3.5) {
    a = vec3f(0.068, 0.104, 0.036);
  } else if (sp < 4.5) {
    a = vec3f(0.022, 0.05, 0.028);
  } else if (sp < 5.5) {
    a = vec3f(0.05, 0.094, 0.03);
  } else if (sp < 6.5) {
    a = vec3f(0.036, 0.072, 0.02);
  } else if (sp < 7.5) {
    a = vec3f(0.036, 0.08, 0.022);
  } else {
    a = vec3f(0.055, 0.11, 0.026);
  }
  if (sp > 5.5) { h = 0.4; }
  a *= mix(vec3f(0.82, 0.86, 0.95), vec3f(1.22, 1.12, 0.8), h);
  if (uAut > 0.01 && (sp < 3.5 || sp > 4.5)) {
    var y: vec3f;
    if (sp < 0.5) {
      y = mix(vec3f(0.44, 0.225, 0.018), vec3f(0.36, 0.24, 0.025), h);
    } else if (sp < 1.5) {
      y = mix(vec3f(0.5, 0.1, 0.018), vec3f(0.52, 0.27, 0.02), smoothstep(0.25, 0.75, h));
    } else if (sp < 2.5) {
      y = vec3f(0.52, 0.36, 0.035);
    } else if (sp < 3.5) {
      y = mix(vec3f(0.36, 0.27, 0.03), vec3f(0.2, 0.2, 0.04), h);
    } else if (sp < 6.5) {
      y = vec3f(0.15, 0.14, 0.03);
    } else if (sp < 7.5) {
      y = mix(vec3f(0.34, 0.03, 0.018), vec3f(0.42, 0.12, 0.02), fract(s * 31.0));
    } else {
      y = a;
    }
    y = mix(y, a * 1.5, 0.75 * step(0.92, g));
    a = mix(a, y * (0.8 + 0.45 * l), uAut);
  }
  var k: vec3f;
  if (sp > 1.5 && sp < 2.5) {
    k = vec3f(0.42, 0.41, 0.38);
  } else if (sp > 2.5 && sp < 3.5) {
    k = vec3f(0.12, 0.115, 0.095);
  } else {
    k = vec3f(0.07, 0.055, 0.043);
  }
  if (uWinter > 0.5) {
    let w = smoothstep(0.62, 0.78, b);
    if (sp > 3.5 && sp < 4.5) {
      k = mix(vec3f(0.05, 0.04, 0.03), vec3f(0.024, 0.058, 0.032), (*lf));
    } else if (sp > 1.5 && sp < 2.5) {
      k = vec3f(0.17, 0.13, 0.12);
    } else {
      k = vec3f(0.095, 0.078, 0.068);
    }
    (*lf) = 0.0;
    return mix(
      mix(k * (0.6 + b), vec3f(0.6, 0.65, 0.75), (0.25 + 0.25 * h) * smoothstep(0.36, 0.5, b)),
      vec3f(0.78, 0.83, 0.92),
      w
    );
  }
  return mix(k * (0.5 + 1.7 * b), a * (0.3 + 1.15 * l), (*lf));
}

// fr: на низком солнце дальние кроны теряют просвет и теплеют вместе с городом
fn tlit(c_in: vec3f, lf: f32, N: vec3f, V: vec3f, P: vec3f, Q: vec3f, ao: f32) -> vec3f {
  var c = c_in;
  let lo = 1.0 - smoothstep(0.12, 0.45, uSun.y);
  let fr = lo * lf * (1.0 - uAut) * smoothstep(110.0, 340.0, distance(uCam, P));
  c *= mix(vec3f(1.0), vec3f(0.9, 0.68, 0.76), fr);
  let nl = dot(N, uSun);
  var S: f32;
  if (nl > 0.0 || lf > 0.01) {
    S = shadow(Q, mix(N, uSun, lf));
  } else {
    S = 0.0;
  }
  let v = max(dot(-V, uSun), 0.0);
  S = mix(S, mix(0.28, 0.16, lo) + mix(0.72, 0.84, lo) * S, lf);
  let q = litS(c, N, mix(ao, 0.35 + 1.15 * ao, lf), 0.0, lamps(P, N));
  let t = c * mix(vec3f(1.15, 1.32, 0.42), vec3f(1.9, 1.95, 0.7), lo) * (1.0 - 0.74 * fr);
  return q
    + uSunC * S * (0.45 + 0.55 * ao) * mix(
      c * max(nl, 0.0),
      c * max(nl * 0.8 + 0.2, 0.0) * 0.9 + t * (0.2 + 0.42 * max(-nl, 0.0) + 0.95 * pow(v, 4.0)),
      lf
    );
}
