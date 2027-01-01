// цвет неба, тени и рассеянный свет
fn sky(d: vec3f) -> vec3f {
  let y = max(d.y, 0.0);
  let s = max(dot(d, uSun), 0.0);
  let w = smoothstep(0.0, 1.0, 0.5 + 0.5 * dot(d.xz, uSun.xz) / (length(uSun.xz) + 0.001));
  let c = mix(mix(uHr2, uHor, w * w), uZen, 1.0 - exp(-y * 4.2));
  return c + uGlow * (pow(s, 6.0) * 0.42 * exp(-y * 2.6) + pow(s, 56.0) * 0.6);
}

fn ign(p: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}

// k — сколько картинки приходится на метр. Мягкие тени: по трём отступам в глубину узнаём, далеко ли то, что заслоняет, и во
// столько же раз шире край
// Почти везде точка целиком на солнце или целиком в тени: это видно по первым пробам, остальные нужны только на краю
// у ближней карты отрезок вдоль луча короче (desk_sh.js)
var<private> zk_ = 1.0;

fn sm(s: texture_depth_2d, sSampler: sampler_comparison, q: vec3f, r_in: f32, k: f32) -> f32 {
  var r = r_in;
#ifdef PHL
  return (textureSampleCompareLevel(s, sSampler, q.xy + vec2f(0.6, 0.25) * r, q.z)
    + textureSampleCompareLevel(s, sSampler, q.xy - vec2f(0.6, 0.25) * r, q.z)) * 0.5;
#elif defined(S1)
  return textureSampleCompareLevel(s, sSampler, q.xy, q.z);
#else
  // лёгкая: одна проба, карта сама смешивает четыре соседние клетки. Вторая стоила шестую часть всей отрисовки города
  if (uShm < 1.5) { return textureSampleCompareLevel(s, sSampler, q.xy, q.z); }
  // средняя и высокая, а дальняя карта всегда: четыре пробы, между клетками смешивает сама карта — та же ширина края, что у сетки
  // 3×3, и без зерна. Дальняя зовёт с k=0, и мягкий путь из её копии выпадает: функция вписывается трижды, каждая строка здесь
  // удорожает сборку земли и стен до входа (tools/prog_time.py)
  if (uShm < 2.5 || k <= 0.0) {
    var e = vec2f(select(0.6, 1.02, zk_ > 1.0), 0) / f32(vec2i(textureDimensions(s)).x);
    e.y = -e.x;
    return (textureSampleCompareLevel(s, sSampler, q.xy + e.xx, q.z)
      + textureSampleCompareLevel(s, sSampler, q.xy + e.xy, q.z)
      + textureSampleCompareLevel(s, sSampler, q.xy + e.yx, q.z)
      + textureSampleCompareLevel(s, sSampler, q.xy + e.yy, q.z)) * 0.25;
  }
  let rot = ign(fragCoord.xy + uFr * 5.37) * 6.283;
  var a = 0.0;
  {
    var e = vec2f(cos(rot), sin(rot));
    var o = vec2f(-e.y, e.x);
    let e_ = e * k * 0.35;
    e *= k * 0.9;
    o *= k * 0.35;
    let A = q.xy + e;
    let B = q.xy + vec2f(-e.y, e.x);
    let C = q.xy - e_;
    let D = q.xy - o;
    let x = vec4f(
      textureSampleCompareLevel(s, sSampler, A, q.z),
      textureSampleCompareLevel(s, sSampler, B, q.z),
      textureSampleCompareLevel(s, sSampler, C, q.z),
      textureSampleCompareLevel(s, sSampler, D, q.z)
    );
    let z = 4.0 - dot(x, vec4f(1));
    if (z < 0.01) { return 1.0; }
    let y = 4.0
      - textureSampleCompareLevel(s, sSampler, A, q.z - 0.0025 * zk_)
      - textureSampleCompareLevel(s, sSampler, B, q.z - 0.0025 * zk_)
      - textureSampleCompareLevel(s, sSampler, C, q.z - 0.0025 * zk_)
      - textureSampleCompareLevel(s, sSampler, D, q.z - 0.0025 * zk_);
    var w: f32;
    if (y < 0.01) {
      w = 0.0;
    } else {
      w = 4.0
        - textureSampleCompareLevel(s, sSampler, A, q.z - 0.011 * zk_)
        - textureSampleCompareLevel(s, sSampler, B, q.z - 0.011 * zk_)
        - textureSampleCompareLevel(s, sSampler, C, q.z - 0.011 * zk_)
        - textureSampleCompareLevel(s, sSampler, D, q.z - 0.011 * zk_);
    }
    r = max(r, k * min((0.06 * z + 0.3 * y + 0.85 * w) / z, 1.3));
  }
  // сперва четыре пробы у края круга: сошлись — ответ готов
  for (var i = 0; i < 4; i++) {
    let t = rot + f32(i) * 1.571;
    a += textureSampleCompareLevel(s, sSampler, q.xy + vec2f(cos(t), sin(t)) * r * select(0.6, 0.92, i < 2), q.z);
  }
  if (a < 0.01 || a > 3.99) { return a * 0.25; }
  const n = 8;
  for (var i = 0; i < n; i++) {
    let t = rot + 0.7 + f32(i) * 2.4;
    a += textureSampleCompareLevel(s, sSampler, q.xy + vec2f(cos(t), sin(t)) * r * sqrt((f32(i) + 0.5) / f32(n)), q.z);
  }
  return a / f32(n + 4);
#endif
}

fn pm(m: mat4x4f) -> f32 {
  return length(vec3f(m[0].x, m[1].x, m[2].x));
}

// отступ не меньше клетки карты теней, иначе с высоты по земле идёт рябь
#ifdef PHL
// карта 1024 и 16 бит
#define TXK 1.15
#else
#define TXK 0.7
#endif

fn tx_(k: f32, s: texture_depth_2d, sSampler: sampler_comparison) -> f32 {
  return TXK / (k * f32(vec2i(textureDimensions(s)).x));
}

fn shadow(P: vec3f, N: vec3f) -> f32 {
  if (uShm < 0.5) { return cSh(P); }
  var R = 1.0;
  var k = pm(uM0);
  var q = (uM0 * vec4f(P + N * max(uTx.x, tx_(k, uS0, uS0Sampler) * select(1.0, 3.0, uShm > 1.5)), 1)).xyz;
  if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.48 && q.z < 1.0) {
    zk_ = 2.46;
    R = sm(uS0, uS0Sampler, q, 0.0007, k);
    zk_ = 1.0;
  } else {
    k = pm(uM1);
    q = (uM1 * vec4f(P + N * max(uTx.y, tx_(k, uS1, uS1Sampler)), 1)).xyz;
    if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.48 && q.z < 1.0) {
      R = sm(uS1, uS1Sampler, q, 0.0006, k);
    } else {
      k = pm(uM2);
      q = (uM2 * vec4f(P + N * max(uTx.z, tx_(k, uS2, uS2Sampler)), 1)).xyz;
      let m = max(abs(q.x - 0.5), abs(q.y - 0.5));
      if (m < 0.49 && q.z < 1.0) {
        R = mix(sm(uS2, uS2Sampler, q, 0.0005, 0.0), 1.0, smoothstep(0.4, 0.49, m));
      }
    }
  }
  return mix(1.0, R, 1.0 - 0.5 * uNight * uNight) * cSh(P);
}

// карта города uCt: r — высота домов рядом, g — вокруг, b — доля солнца на земле, a — на высоте третьего этажа. Считает её CityMap
var<private> sk_ = 1.0;
var<private> sp_ = 0.0;
var<private> gi_ = vec3f(0);

fn amb_(P: vec3f, N: vec3f) {
  let u = (P.xz - uCtO.xy) / uCtO.z;
  let e = max(abs(u.x - 0.5), abs(u.y - 0.5));
  let f = vec4f(0.1, 0.1, 0.4, 0.55);
  var m = f;
  if (e < 0.5) { m = mix(textureSample(uCt, uCtSampler, u), f, smoothstep(0.4, 0.49, e)); }
  var x = max((m.r * 0.5 + m.g * 0.9) * 64.0 - P.y, 0.0) * 0.1;
#if !defined(PHL) && !defined(S1)
  // точнее: смотрим, что стоит с четырёх сторон от нормали
  if (uGi > 1.5 && e < 0.4) {
    var a = 0.0;
    var g = vec2f(0);
    let n = normalize(N.xz + vec2f(0.001, 0));
    let t = vec2f(-n.y, n.x);
    let s = 1.0 - 0.8 * abs(N.y);
    for (var i = 0; i < 4; i++) {
      let w = f32(i) - 1.5;
      var d = normalize(n * s + t * w * mix(1.6, 0.9, s)) * select(17.0, 11.0, i == 0 || i == 3);
      if (N.y > 0.7) { d = select(t, n, i < 2) * (f32(i & 1) * 2.0 - 1.0) * 13.0; }
      let z = textureSample(uCt, uCtSampler, u + d / uCtO.z);
      a += max(z.r * 64.0 * 1.35 - P.y, 0.0);
      g += z.ba;
    }
    x = mix(x, a * 0.25 * 0.12, 0.65);
    m = vec4f(m.rg, mix(m.ba, g * 0.25, 0.7));
  }
#endif
  // ночью двор не чёрный
  sk_ = mix(1.0 / (1.0 + x * (0.5 + 0.3 * x)), 1.0, 0.3 * uNight);
  let up = N.y * 0.5 + 0.5;
  let cl = 1.0 - sk_;
  let L = uSun.xz;
  gi_ = select(
    uSunC * (mix(vec3f(0.2, 0.185, 0.16), vec3f(0.6, 0.62, 0.68), uWinter) * uSun.y * m.b * (1.0 - up) * 1.1
    + vec3f(0.3, 0.235, 0.165) * (m.a * cl * (0.16 + 0.55 * max(dot(N.xz, -L), 0.0) + 0.12 * up))),
    vec3f(0),
    uGi < 0.5
  );
  let V = normalize(uCam - P);
  var nv = 1.0 - max(dot(N, V), 0.0);
  let bk = max(-dot(V, uSun), 0.0);
  nv *= nv;
  // контровой: края против солнца светятся заревом
  gi_ += uGlow * (bk * bk * bk * nv * sk_ * 1.3);
  sp_ = pow(max(dot(reflect(-V, N), uSun), 0.0), 48.0) * (0.02 + 0.06 * nv * nv);
}
