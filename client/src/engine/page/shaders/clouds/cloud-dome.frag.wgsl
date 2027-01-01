// трассировка облаков на куполе неба
in vU: vec2f;
out O: vec4f;
uniform uK2: vec4f;
uniform uJ: f32;
uniform uNs: i32;
uniform uAc: vec4f;
uniform uPv: texture_2d<f32>;
#include "./cloud-density.wgsl"

fn hg(c: f32, g: f32) -> f32 {
  return (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
}

fn main() {
  let q = (vU - 0.5) / 0.49;
  let r2 = dot(q, q);
  if (r2 > 1.06) {
    O = vec4f(0);
    return;
  }
  var d = vec3f(2.0 * q.x, 1.0 - r2, 2.0 * q.y) / (1.0 + r2);
  d.y = max(d.y, 0.004);
  d = normalize(d);
  let j = fract(52.9829189 * fract(dot(fragCoord.xy + uJ * 5.588, vec2f(0.06711056, 0.00583715))));
  let cs = dot(d, uSun);
  var L = vec3f(0);
  var Tr = 1.0;
  // свет солнца внутри облака: три порядка рассеяния из одной толщины
  let p0 = mix(hg(cs, 0.78), hg(cs, -0.15), 0.45);
  let p1 = mix(hg(cs, 0.42), 1.0, 0.5);
  let p2 = 1.0;
  var S = vec3f(uSun.x, max(uSun.y, 0.13), uSun.z);
  S = normalize(S);
  let t0 = (uK0.x - uO.y) / d.y;
  let t1 = min((uK0.y - uO.y) / d.y, t0 + 16000.0);
  let far = 46000.0;
  var amT = mix(uAmbT, uZen, 0.35) * 0.95 + uHor * 0.15;
  var amB = (uAmbB * 0.55 + uHor * 0.34) * (1.0 - uK1.w * 0.35);
  let city = vec3f(1.0, 0.62, 0.42) * uNight * uNight * 0.017;
  let lo = smoothstep(0.42, 0.08, uSun.y) * (1.0 - uNight);
  let sc = uSunC * mix(vec3f(1), vec3f(1.12, 0.86, 0.66), lo) * mix(vec3f(1), vec3f(0.27, 0.34, 0.5), uNight);
  amT *= 1.0 - 0.45 * uNight;
  amB *= 1.0 - 0.35 * uNight;
  amB *= mix(vec3f(1), vec3f(0.52, 0.5, 0.66), lo);
  amT *= mix(vec3f(1), vec3f(0.62, 0.6, 0.78), lo);
  var tm = 0.0;
  var tw = 0.0;
  if (t0 < far) {
    let ds = (t1 - t0) / f32(uNs);
    var t = t0 + ds * j;
    let miss = 0;
    for (var i = 0; i < uNs; i++) {
      if (Tr < 0.015 || t > far) { break; }
      let p = uO + d * t;
      let e = dn(p, true) * smoothstep(far, far * 0.55, t);
      if (e > 1.0e-5) {
        let h = (p.y - uK0.x) / (uK0.y - uK0.x);
        var od = 0.0;
        var s = 0.0;
        var a = 45.0;
        for (var k = 0; k < 5; k++) {
          s += a;
          od += dn(p + S * (s - a * 0.4), k < 2) * a;
          a *= 1.85;
        }
        let pw = 1.0 - 0.65 * exp(-od * 3.0 - e * 160.0);
        var su = sc * (p0 * exp(-od) * 0.95
          + p1 * exp(-od * 0.3) * mix(0.42, 0.3, lo)
          + p2 * exp(-od * 0.09) * mix(0.17, 0.07, lo)) * pw * 0.66;
        var am = mix(amB, amT, clamp(h * 0.9 + 0.1, 0.0, 1.0)) * (0.45 + 0.55 * h)
          + city * (1.0 - h) * (1.0 - h) * exp(-dot(p.xz - uK2.zw, p.xz - uK2.zw) / 9.0e7);
        // пасмурно: рисунок даёт толщина облака над точкой
        if (uK1.x > 0.1 || uK1.w > 0.1) {
          let up = dn(p + vec3f(0, 260, 0), false) * 300.0 + dn(p + vec3f(0, 760, 0), false) * 650.0;
          am *= mix(1.0, 0.5 + 2.1 * exp(-up * 0.042), max(uK1.x, uK1.w) * 0.95);
        }
        su *= 1.0 - uK1.w * 0.75;
        let x = exp(-e * ds);
        L += Tr * (1.0 - x) * (su + am * 1.05);
        tm += t * Tr * (1.0 - x);
        tw += Tr * (1.0 - x);
        Tr *= x;
      }
      t += ds;
    }
  }
  // даль: облака у горизонта сливаются с небом
  if (tw > 0.0) {
    let k = 1.0 - exp(-tm / tw * 3.1e-5);
    L = mix(L, sky(d) * (1.0 - Tr), k);
  }
  // дальний край слоя сходит на нет, иначе над горизонтом тёмный пунктир
  {
    let w = smoothstep(far * 0.8, far * mix(0.3, 0.08, uK1.x), t0);
    L *= w;
    Tr = mix(1.0, Tr, w);
  }
  // перистые: тонкий слой на 8 км
  if (uK1.z > 0.01) {
    let t = (8200.0 - uO.y) / d.y;
    let p = uO.xz * 0.6 + d.xz * t;
    if (t < 90000.0) {
      var a = vec2f(p.x * 0.85 + p.y * 0.53, p.y * 0.85 - p.x * 0.53);
      let w = textureSampleLevel(uN3, uN3Sampler, vec3f(p / 70000.0, 0.7), 0.0).b;
      let w2 = textureSampleLevel(uN3, uN3Sampler, vec3f(p / 90000.0, 0.13), 0.0).b;
      a.y += (w2 - 0.5) * 7000.0;
      let f = textureSampleLevel(uN3, uN3Sampler, vec3f(a / vec2f(70000.0, 16000.0), 0.2), 0.0).b * 0.42
        + textureSampleLevel(uN3, uN3Sampler, vec3f(a / vec2f(31000.0, 5200.0), 0.6), 0.0).b * 0.33
        + textureSampleLevel(uN3, uN3Sampler, vec3f(a / vec2f(12000.0, 1700.0), 0.9), 0.0).b * 0.17
        + textureSampleLevel(uN3, uN3Sampler, vec3f(a / vec2f(5000.0, 900.0), 0.33), 0.0).b * 0.1;
      let k = smoothstep(0.47, 0.92, f + (w - 0.5) * 1.1) * uK1.z * smoothstep(90000.0, 35000.0, t);
      var c = uSunC * (0.2 + 0.22 * hg(cs, 0.6) * 0.4) * 0.8 + uAmbT * 0.35 + uHor * 0.12;
      c = mix(c, sky(d), 1.0 - exp(-t * 1.4e-5));
      L += Tr * k * c;
      Tr *= 1.0 - k;
    }
  }
  var E = vec3f(0);
  // Млечный Путь
  if (uNight > 0.6) {
    let n = normalize(vec3f(0.62, 0.38, -0.68));
    let b = dot(d, n);
    let m = textureSampleLevel(uN3, uN3Sampler, d * 0.55 + 0.2, 0.0).rgb;
    let m2 = textureSampleLevel(uN3, uN3Sampler, d * 1.7, 0.0).rgb;
    var k = exp(-b * b * 22.0) * (0.35 + m.b) * smoothstep(0.25, 0.75, m2.r * 0.5 + m.r * 0.5 + 0.1);
    k *= 1.0 - 0.75 * exp(-pow(b + 0.05 * (m.g - 0.5), 2.0) * 260.0) * smoothstep(0.35, 0.6, m2.b);
    E += vec3f(0.62, 0.68, 0.95) * k * 0.05 * (uNight - 0.6) * 2.5 * smoothstep(0.05, 0.5, d.y);
  }
  // полярное сияние: занавеси на высоте 100–300 км
  if (uK2.x > 0.01) {
    var A = vec3f(0);
    let T_ = uK2.y;
    for (var i = 0; i < 48; i++) {
      let h = (f32(i) + j) / 48.0;
      let H = 1.0 + h * h * 1.5 + h * 0.35;
      var p = d.xz * H / (d.y + 0.16);
      p.y += 1.1;
      let w = textureSampleLevel(uN3, uN3Sampler, vec3f(p * 0.055 + T_ * 0.0021, T_ * 0.0016), 0.0).br - 0.5;
      let u = p + w.yx * 2.6 + w * 1.5;
      let f = textureSampleLevel(uN3, uN3Sampler, vec3f(u * vec2f(0.05, 0.13) + 3.3, T_ * 0.003), 0.0).b - 0.5;
      let g = textureSampleLevel(uN3, uN3Sampler, vec3f(u * vec2f(0.031, 0.1) + 7.7, T_ * 0.0024 + 0.5), 0.0).b - 0.5;
      let ray = 0.12
        + 1.9 * smoothstep(
          0.36,
          0.74,
          textureSampleLevel(uN3, uN3Sampler, vec3f(u * vec2f(1.3, 0.4), T_ * 0.011), 0.0).b * 0.65
          + textureSampleLevel(uN3, uN3Sampler, vec3f(u * vec2f(3.7, 1.1), T_ * 0.017), 0.0).b * 0.35
        );
      let v = (exp(-abs(f) * 70.0) + 0.6 * exp(-abs(g) * 85.0)) * ray * smoothstep(0.0, 0.05, h) * exp(-h * 3.4);
      A += v * mix(
        mix(vec3f(0.12, 1.0, 0.42), vec3f(0.16, 0.75, 0.75), smoothstep(0.1, 0.35, h)),
        vec3f(0.75, 0.18, 0.62),
        smoothstep(0.3, 0.8, h)
      );
    }
    E += A * uK2.x * 0.13 * smoothstep(0.015, 0.2, d.y) * smoothstep(1.35, 0.1, length(d.xz - vec2f(-0.05, -0.85)));
  }
  L += E * Tr;
  O = vec4f(sqrt(clamp(L * 0.125, vec3f(0.0), vec3f(1.0))), 1.0 - Tr);
  // копим по кругам: зерно марша тает, а прошлый купол сдвинут на ветер и камеру
  if (uAc.w > 0.0) {
    let a = normalize(d + uAc.xyz * d.y);
    O = mix(O, textureSample(uPv, uPvSampler, a.xz / (1.0 + a.y) * 0.49 + 0.5), uAc.w);
  }
}
