// облака для лёгкой графики
in vU: vec2f;
out O: vec4f;
uniform uK0: vec4f;
uniform uK1: vec4f;
uniform uO: vec3f;

// s — клетка шума в метрах, fp — сколько метров в точке купола: дальше берём уменьшенную копию, иначе край облака идёт гребёнкой
var<private> fp = 1.0;

fn nq(p: vec2f, s: f32, o: f32) -> vec4f {
  return textureSampleLevel(uMt, uMtSampler, (p / s + o) * 0.0625, 13, max(0.0, log2(fp * 16.0 / s)));
}

fn dc(p: vec2f, h: f32) -> f32 {
  let a = nq(p, 1350.0, 0.0).b;
  let w = nq(p, 7000.0, 3.3).b;
  let e = nq(p + vec2f(h * 900.0, -h * 1300.0), 430.0, 0.0).r;
  let n = nq(p, 2600.0, 7.0).r;
  return mix(a * 0.5 + n * 0.3, n * 0.8, uK1.x)
    + e * 0.2
    + (w - 0.5) * 0.22 * (1.0 - uK1.x)
    + uK0.z * mix(0.62, 0.95, uK1.x)
    - 0.8
    - h * h * mix(0.2, 0.05, uK1.x);
}

fn main() {
  let q = (vU - 0.5) / 0.49;
  let r2 = dot(q, q);
  if (r2 > 1.06) {
    O = vec4f(0);
    return;
  }
  var d = vec3f(2.0 * q.x, 1.0 - r2, 2.0 * q.y) / (1.0 + r2);
  d.y = max(d.y, 0.012);
  d = normalize(d);
  let cs = dot(d, uSun);
  let lo = smoothstep(0.42, 0.08, uSun.y) * (1.0 - uNight);
  var Tr = 1.0;
  var tm = 0.0;
  var L = vec3f(0);
  let S = normalize(vec3f(uSun.x, max(uSun.y, 0.13), uSun.z));
  let sc = uSunC * mix(vec3f(1), vec3f(1.12, 0.86, 0.66), lo) * mix(vec3f(1), vec3f(0.27, 0.34, 0.5), uNight) * (1.0
    - uK1.w * 0.75);
  let aT = (mix(uAmbT, uZen, 0.35) * 0.95 + uHor * 0.15) * (1.0 - 0.45 * uNight);
  let aB = (uAmbB * 0.55 + uHor * 0.34) * (1.0 - uK1.w * 0.35) * (1.0 - 0.35 * uNight)
    + vec3f(1.0, 0.62, 0.42) * uNight * uNight * 0.012;
  // у горизонта слои сходятся, иначе видны ступеньки
  let ph = 0.5 + 0.55 * pow(max(cs, 0.0), 6.0);
  let H = (uK0.y - uK0.x) * 0.6 * clamp(d.y * 4.0, 0.12, 1.0);
  // сдвиг слоёв от точки к точке: край облака пушистый, а не гребёнкой
  let j = fract(52.9829189 * fract(dot(fragCoord.xy, vec2f(0.06711056, 0.00583715))));
  for (var i = 0; i < 14; i++) {
    let h = (f32(i) + 0.3 + 0.4 * j) * 0.0714;
    let t = (uK0.x + H * h - uO.y) / d.y;
    let p = uO.xz + d.xz * t;
    fp = t * 0.0022 / d.y;
    var a = smoothstep(0.0, 0.13 + 0.1 * uK1.x + min(fp * 0.0002, 0.12), dc(p, h)) * smoothstep(38000.0, 16000.0, t);
    if (a < 0.004) { continue; }
    let o = max(dc(p + S.xz / max(S.y, 0.35) * 420.0, h + 0.22), 0.0);
    let l = exp(-o * 19.0);
    let c = mix(aB, aT, h * 0.9 + 0.1) * (0.55 + 0.5 * h) + sc * (l * ph * mix(0.6, 1.3, h) + 0.07) * 0.9;
    a *= mix(0.39, 0.53, uK1.w);
    L += Tr * a * c;
    tm += Tr * a * t;
    Tr *= 1.0 - a;
  }
  if (Tr < 0.999) {
    let k = 1.0 - exp(-tm / (1.0 - Tr) * 3.1e-5);
    L = mix(L, sky(d) * (1.0 - Tr), k);
  }
  if (uK1.z > 0.01) {
    let t = (8200.0 - uO.y) / d.y;
    let p = uO.xz * 0.6 + d.xz * t;
    var a = vec2f(p.x * 0.85 + p.y * 0.53, p.y * 0.85 - p.x * 0.53);
    // z — к зениту: там тот же мазок виден снизу во всю длину, полосы сходились веером. Мазок короче, прямее и бледнее
    fp = t * 0.002;
    let z = smoothstep(0.3, 0.75, d.y);
    a.y += (nq(p, 9000.0, 0.0).b - 0.5) * mix(6000.0, 2200.0, z);
    let f = mix(
      nq(a * vec2f(0.173, 1.0), 2600.0, 0.0).r * 0.6 + nq(a * vec2f(0.154, 1.0), 800.0, 0.4).r * 0.4,
      nq(a * vec2f(0.42, 1.0), 2600.0, 0.0).r * 0.6 + nq(a * vec2f(0.4, 1.0), 800.0, 0.4).r * 0.4,
      z
    );
    let k = smoothstep(0.45, 0.85, f + (nq(p, 16000.0, 0.7).b - 0.5) * 0.7) * uK1.z * mix(0.75, 0.42, z) * smoothstep(
      80000.0,
      30000.0,
      t
    );
    let c = mix(uSunC * 0.23 + uAmbT * 0.35 + uHor * 0.12, sky(d), 1.0 - exp(-t * 1.4e-5));
    L += Tr * k * c;
    Tr *= 1.0 - k;
  }
  // байт на цвет: без дрожи в полступени на ровном видны кольца
  O = vec4f(sqrt(clamp(L * 0.125, vec3f(0.0), vec3f(1.0))) + (j - 0.5) / 255.0, 1.0 - Tr);
}
