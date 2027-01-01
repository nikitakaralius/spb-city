// функция comp: складывает эффекты с кадром
#ifdef AO
uniform tAO: texture_2d<f32>;
#endif
#ifdef GIC
uniform tGI: texture_2d<f32>;
uniform uGz: vec4f;
#endif
#ifdef RF
uniform tRF: texture_2d<f32>;
#endif
#ifdef SHF
uniform tSH: texture_2d<f32>;
uniform uSS: vec3f;
uniform uSN: vec3f;
uniform uSz: vec4f;
uniform uFd3: vec3f;
uniform uFdx: vec3f;
uniform uFdy: vec3f;
uniform uSu: vec3f;
#endif

fn comp(u: vec2f, q: vec4f) -> vec3f {
  var c = q.rgb;
#ifdef AO
#ifdef AO4
  // лёгкая: узор углов повторяется через 4 точки, четыре выборки его снимают — отдельных проходов размытия нет
  let a0 = textureSample(tAO, tAOSampler, u);
  // на краю предмета глубина смешана и не подходит никто — берём середину
  var a = a0.r * 0.1;
  var aw = 0.1;
  for (var i = 0; i < 4; i++) {
    // в углах точек: четыре выборки — ровно 4×4, узор уходит целиком
    let t = textureSample(tAO, tAOSampler, (floor(u / uAoP + 0.5) + vec2f(f32(i & 1), f32(i >> 1)) * 2.0 - 1.0) * uAoP);
    let k = exp(-abs(t.g - a0.g) / (a0.g * 0.03 + 0.05));
    a += t.r * k;
    aw += k;
  }
  a /= aw;
#else
  var a = textureSample(tAO, tAOSampler, u).r;
#endif
#ifdef GIC
  // свет в углы теперь приносит отскок, а не ровная заливка: тень в углу гуще, зато цветная
  a *= sqrt(a);
#endif
  c *= mix(vec3f(a), vec3f(1), 0.1 + 0.35 * clamp(max(c.r, c.g) - 1.0, 0.0, 1.0));
#endif
#ifdef GIC
  {
    let d = z(u);
    if (d < 140.0) {
      let p = u * uGz.xy - 0.5;
      let i = floor(p);
      let f = p - i;
      var s = vec3f(0);
      var w = 1.0e-5;
      for (var j = 0; j < 4; j++) {
        let o = vec2f(f32(j & 1), f32(j >> 1));
        let t = textureLoad(tGI, vec2i(clamp(i + o, vec2f(0), uGz.xy - 1.0)), 0);
        let b = mix(1.0 - f, f, o);
        let h = (b.x * b.y + 0.002) / (0.01 + abs(t.a - d) / (d + 1.0));
        s += t.rgb * h;
        w += h;
      }
      s /= w;
      // чем точка отвечает на свет, знаем по ней самой: цвет и насколько она темна при этом свете
      let m = max(c.r, max(c.g, c.b)) + 1.0e-4;
      let al = mix(vec3f(1), c / m, 0.65) * clamp(m * uGz.w, 0.1, 0.5);
      // тёмное не белеет: добавка не больше самой точки
      s *= al * uGz.z;
      s /= 1.0 + max(s.r, max(s.g, s.b)) / m;
      c += s * smoothstep(140.0, 70.0, d) * (1.0
        - clamp(abs(1.0 - min(q.a, 1.0)), 0.0, 1.0) * step(0.0, q.a)
        - clamp(-q.a, 0.0, 1.0) * step(q.a, 0.0));
    }
  }
#endif
#ifdef RF
  if (q.a < 0.0) {
    let r = textureSample(tRF, tRFSampler, u);
    c = max(c - q.a * (r.rgb - c * r.a), vec3f(0));
  } else {
    let k = 1.0 - q.a;
    if (k > 0.03) { c = max(c + min(k, 0.95) * textureSample(tRF, tRFSampler, u).rgb, vec3f(0)); }
  }
#endif
#ifdef SHF
  {
    let d = z(u);
    let p = u * uSz.xy - 0.5;
    let i = floor(p);
    let f = p - i;
    var s = vec3f(0);
    var w = 1.0e-4;
    for (var j = 0; j < 4; j++) {
      let o = vec2f(f32(j & 1), f32(j >> 1));
      let t = textureLoad(tSH, vec2i(clamp(i + o, vec2f(0), uSz.xy - 1.0)), 0);
      let b = mix(1.0 - f, f, o);
      let h = (b.x * b.y + 0.002) / (0.02 + abs(t.b - min(d, 3.0e4)) / (d + 1.0));
      s += t.rga * h;
      w += h;
    }
    s /= w;
    let v = normalize(uFd3 + uFdx * (u.x * 2.0 - 1.0) + uFdy * (u.y * 2.0 - 1.0));
    // дальний дом получает столько же света, сколько небо за ним, иначе силуэт против солнца тонет
    let m = max(dot(v, uSu), 0.0);
    var h = 0.19 * pow(1.5 - 1.2 * m, -2.0) - 0.035;
    let sk = mix(1.0, 0.3, smoothstep(120.0, 700.0, d));
    h *= mix(0.4, 1.0, smoothstep(30.0, 350.0, d));
    c = c * exp(-s.z * uSz.z * sk) + uSS * s.x * h * sk + uSN * s.y;
  }
#endif
  return c;
}
