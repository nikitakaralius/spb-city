// вода: отражения, рябь, лёд, следы
in vP: vec3f;
in vW: vec4f;
out O: vec4f;
uniform uRefl: texture_2d<f32>;
uniform uReB: texture_2d<f32>;
uniform uRip: texture_2d<f32>;
uniform uShr: texture_2d<f32>;
uniform uWk: texture_2d<f32>;
uniform uRes: vec2f;
uniform uShO: vec4f;
uniform uWkO: vec4f;
uniform uPn: array<vec4f, 4>;
uniform uPw: vec4f;
uniform uMVP: mat4x4f;
uniform uPx: f32;
#include <waves>
// отражение: r — куда ушёл луч, b — насколько размыто. Зеркало (uSt.w>0) или панорама, снятая из-под воды на четыре стороны
fn refl(r: vec3f, b: f32, sk: vec3f) -> vec3f {
  var u: vec2f;
  var w = 1.0;
  if (uSt.w > 0.5) {
    let q = uMVP * vec4f(r, 0.0);
    u = q.xy / max(q.w, 0.001) * 0.5 + 0.5;
    let e = abs(u - 0.5);
    w = 1.0 - smoothstep(0.485, 0.5, e.x);
    u = clamp(u, vec2f(0.003), vec2f(0.997));
  } else {
    var f: i32;
    if (abs(r.x) > abs(r.z)) {
      if (r.x > 0.0) {
        f = 1;
      } else {
        f = 3;
      }
    } else if (r.z < 0.0) {
      f = 0;
    } else {
      f = 2;
    }
    let n = uPn[f];
    if (uPw[f] <= 0.0) { return sk; }
    let d = normalize(r) * 150.0 + vec3f(uCam.x, 2.0 * uWl - uCam.y, uCam.z) - n.xyz;
    var F: vec2f;
    if (f == 0) {
      F = vec2f(0, -1);
    } else if (f == 1) {
      F = vec2f(1, 0);
    } else if (f == 2) {
      F = vec2f(0, 1);
    } else {
      F = vec2f(-1, 0);
    }
    let R = vec2f(-F.y, F.x);
    let z = max(dot(d.xz, F), 1.0);
    let x = clamp(dot(d.xz, R) / z, -0.996, 0.996);
    let y = (d.y / z + 0.015) / (n.w + 0.015);
    w = uPw[f] * (1.0 - smoothstep(0.8, 1.0, y));
    u = vec2f((f32(f) + x * 0.5 + 0.5) * 0.25, clamp(y, 0.004, 0.996));
  }
  let c = mix(textureSample(uRefl, uReflSampler, u).rgb, textureSample(uReB, uReBSampler, u).rgb, b);
  return mix(sk, min(c, vec3f(14.0)), w);
}

fn rip(u: vec2f) -> vec2f {
  return textureSample(uRip, uRipSampler, u).rg * 2.0 - 1.0;
}

// круги от капель
fn ring(p_in: vec2f, t: f32, s: f32) -> vec2f {
  var p = p_in;
  p *= s;
  let i = floor(p);
  var f = fract(p) - 0.5;
  let h = h2(i);
  let a = fract(t * 1.3 + h * 7.0);
  let k = h2(i + floor(t * 1.3 + h * 7.0) * 3.7);
  f -= (vec2f(k, fract(k * 37.0)) - 0.5) * 0.5;
  let d = length(f);
  let w = d - a * 0.42;
  return f / (d + 0.01) * sin(w * 44.0) * exp(-w * w * 420.0) * (1.0 - a) * step(k, 0.8);
}

// ледяное поле: x — край между льдинами, y — номер льдины
fn vor(p: vec2f) -> vec2f {
  let n = floor(p);
  let f = fract(p);
  var a = 8.0;
  var b = 8.0;
  var id = 0.0;
  for (var j = -1; j < 2; j++) {
    for (var i = -1; i < 2; i++) {
      let g = vec2f(f32(i), f32(j));
      let o = vec2f(h2(n + g), h2(n + g + 41.3)) * 0.8 + 0.1;
      let r = g + o - f;
      let d = dot(r, r);
      if (d < a) {
        b = a;
        a = d;
        id = h2(n + g + 7.7);
      } else {
        b = min(b, d);
      }
    }
  }
  return vec2f(sqrt(b) - sqrt(a), id);
}

fn main() {
  var V = uCam - vP;
  let d = length(V);
  V /= d;
  let p = vec2f(vP.x, -vP.z);
  let t = uTime;
  let fl = uSt.y;
  let S = seaT(p);
  let op = max(S.r, fl * 0.45);
  let am = seaA(S.r);
  var F = S.gb * 2.0 - 1.0;
  let fv = length(F);
  if (fl > 0.0) { F = mix(F, vec2f(0.95, 0.2), fl * (1.0 - S.r)); }
  // берег, стены, быки
  var sh = 0.0;
  var wa = 0.0;
  var br = 0.0;
  {
    let q = (p - uShO.xy) * uShO.z + 0.5;
    let e = 1.0 - smoothstep(0.44, 0.5, max(abs(q.x - 0.5), abs(q.y - 0.5)));
    if (e > 0.0 && uShO.w > 0.0) {
      let s = textureSample(uShr, uShrSampler, q);
      sh = s.r * e;
      wa = s.g * e * fl;
      br = s.b * e;
      if (wa > 0.3) {
        var g = vec2f(
          textureSample(uShr, uShrSampler, q + vec2f(uShO.w, 0)).g - textureSample(uShr, uShrSampler, q - vec2f(uShO.w, 0)).g,
          textureSample(uShr, uShrSampler, q + vec2f(0, uShO.w)).g - textureSample(uShr, uShrSampler, q - vec2f(0, uShO.w)).g
        );
        let l = length(g);
        if (l > 0.02) {
          g /= l;
          F -= g * dot(F, g) * smoothstep(0.3, 0.8, wa);
        }
      }
    }
  }
  // сколько метров воды в точке экрана вдоль взгляда
  let fp = d * uPx / max(abs(V.y), 0.06);
  let w = waveD(p, t, am, fp);
  // рябь двух размеров сносит течением; порывы ветра ложатся пятнами
  let gt = textureSample(uRip, uRipSampler, p.yx * vec2f(1, -1) / 97.0 - vec2f(t * 0.011, t * 0.004));
  var gu = gt.b;
  if (uMq > 0.5) {
    gu = gu * 0.4 + textureSample(uRip, uRipSampler, p / 310.0 + vec2f(t * 0.004, 0)).b * 0.6;
  }
  gu = smoothstep(0.3, 0.72, gu);
  var ra = (0.35 + 0.65 * gu) * (0.5 + 0.5 * op) * (0.55 + 0.45 * min(uSt.x, 2.0));
  if (uWinter > 0.5) { ra *= 0.5; }
  let f0 = fract(t * 0.16);
  let f1 = fract(t * 0.16 + 0.5);
  let k = abs(1.0 - 2.0 * f0);
  let fo = F * (1.1 + fl * 1.6) / 0.16;
  let r1 = mix(rip((p - fo * (f0 - 0.5)) / 13.0), rip((p - fo * (f1 - 0.5)) / 13.0 + 0.37), k);
  let r2 = rip(p.yx * vec2f(1, -1) / 4.3 + vec2f(t * 0.13, t * 0.05));
  var r3 = (gt.gr * 2.0 - 1.0) * vec2f(-1, 1);
  if (uMq > 0.5) { r3 = rip(p / 41.0 - vec2f(t * 0.021, t * 0.009)); }
  var g = w.yz + (r1 * 0.24 + r2.yx * vec2f(-1, 1) * 0.22 + r3 * 0.13) * ra;
  let dr = 0.0;
  if (uWet > 0.03 && d < 45.0) {
    let q = uWet * (1.0 - smoothstep(20.0, 45.0, d));
    g += (ring(p, t, 2.1) + ring(p + 3.3, t + 0.37, 3.4) + ring(p.yx + 8.1, t + 0.71, 1.3)) * 0.55 * q;
  }
  var fo_ = 0.0;
  if (uWkO.w > 0.0) {
    let q = (p - uWkO.xy) * uWkO.z + 0.5;
    if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.495) {
      let s = textureSampleLevel(uWk, uWkSampler, q, 0.0);
      if (s.r + s.g + s.b + s.a > 0.004) {
        let a = textureSampleLevel(uWk, uWkSampler, q + vec2f(uWkO.w, 0), 0.0);
        let b = textureSampleLevel(uWk, uWkSampler, q + vec2f(0, uWkO.w), 0.0);
        let e = 1.0 / (uWkO.w / uWkO.z);
        g += vec2f(a.g - a.b - s.g + s.b, b.g - b.b - s.g + s.b) * e;
        fo_ = s.r;
        g *= 1.0 - 0.55 * min(s.a, 1.0) * smoothstep(0.0, 0.3, s.r);
      }
    }
  }
  // что мельче точки экрана, уходит в шероховатость
  let s2 = 0.0009
    + ra * ra * (0.0055 * smoothstep(0.1, 2.2, fp) + 0.0035 * smoothstep(0.03, 0.7, fp))
    + am * am * 0.02 * smoothstep(1.0, 9.0, fp);
  var N = normalize(vec3f(-g.x, 1.0, g.y));
  let N0 = vec3f(0, 1, 0);
  var nv = dot(N, V);
  if (nv < 0.02) {
    N = normalize(N + V * (0.02 - nv));
    nv = 0.02;
  }
  let sg = sqrt(s2);
  let Fr = 0.02 + 0.98 * pow(1.0 - nv, 5.0 * exp(-2.69 * sg)) / (1.0 + 22.7 * pow(sg, 1.5));
  // луч отклоняем слабее, если берег близко: отражение дома у самой стенки не разлетается
  let Dp = mix(9.0, 240.0, op * op);
  let kd = Dp / (d + Dp);
  let r0 = reflect(-V, N0);
  var r = normalize(mix(r0, reflect(-V, N), mix(0.35, 1.0, kd) * min(1.0, kd * 2.2 + 0.1)));
  r.y = 0.5 * (r.y + sqrt(r.y * r.y + mix(0.0012, 0.004, op) + s2 * 0.6)) + 0.002;
  let sk = skyC(normalize(r + vec3f(0, sg * 1.3, 0)));
  let rf = refl(r, clamp(sg * 9.0 + fp * 0.12 - 0.1, 0.0, 1.0) * mix(0.5, 1.0, kd), sk);
  // толща: свинец с зеленью, в наводнение муть; гребень на просвет
  var deep = mix(vec3f(0.014, 0.022, 0.022), vec3f(0.022, 0.031, 0.027), gu);
  deep = mix(deep, vec3f(0.07, 0.058, 0.04), fl);
  var Sh: f32;
  if (dot(uSunC, vec3f(1)) > 0.05) {
    Sh = shadow(vP, N0);
  } else {
    Sh = 1.0;
  }
  let cr = clamp(w.x / max(am * 0.2, 0.02), -1.0, 1.6);
  let lt = uAmbT * 1.1 + uSunC * (0.12 + max(uSun.y, 0.0)) * Sh * 0.9;
  var c = deep * lt * (1.0 + 0.35 * cr);
  c += vec3f(0.01, 0.018, 0.014) * (1.0 - fl * 0.3) * uSunC * Sh * max(cr, 0.0) * am * (0.35
    + pow(max(dot(-V.xz, normalize(uSun.xz + 1.0e-4)), 0.0), 2.0) * 1.2);
  let LM = lamps(vP, N0);
  c += LM * deep * 0.55;
  c = mix(c, rf, Fr);
  // солнечная дорожка: по наклонам, которые отразили бы солнце прямо в глаз
  if (uSun.y > 0.0) {
    let H = normalize(V + uSun);
    let e = vec2f(-H.x, -H.z) / H.y - vec2f(g.x, -g.y);
    let q = s2 + 0.0012;
    let E = dot(e, e) / (2.0 * q);
    if (E < 34.0) {
      let D = (exp(-E) + exp(-E * 0.17) * 0.05 * smoothstep(0.01, 0.2, fp)) / (6.283 * q);
      let gl = log2(max(fp, 0.25) * 9.0);
      var g0 = floor(gl);
      let k0 = smoothstep(0.6, 1.0, gl - g0);
      g0 = exp2(g0);
      let a1 = vec2f(t * 0.31, -t * 0.17);
      let a2 = vec2f(-t * 0.13, t * 0.23);
      var n0 = textureSampleLevel(uRip, uRipSampler, p / g0 + a1, 1.0).b * 0.55
        + textureSampleLevel(uRip, uRipSampler, p.yx / g0 / 1.63 + a2, 1.0).b * 0.45;
      if (k0 > 0.0 && uMq > 0.5) {
        n0 = mix(
          n0,
          textureSampleLevel(uRip, uRipSampler, p / g0 * 0.5 + a1, 1.0).b * 0.55
          + textureSampleLevel(uRip, uRipSampler, p.yx / g0 / 3.26 + a2, 1.0).b * 0.45,
          k0
        );
      }
      let sp = mix(1.0, 0.1 + smoothstep(0.56, 0.8, n0) * (5.5 + 7.0 * smoothstep(1.0, 9.0, E)), smoothstep(0.0, 0.16, fp));
      let fs = 0.02 + 0.98 * pow(1.0 - max(dot(V, H), 0.0), 5.0);
      c += uSunC * Sh * min(D * fs / (4.0 * H.y * H.y * H.y * H.y * max(V.y, 0.12)), 12.0) * sp * select(0.5, 1.1, uNight > 0.5);
    }
  }
  // пена: у гранита, за быками, на гребнях, за судами
  var I = 0.0;
  let ds = (1.0 - sh) * 16.0;
  let sw = 0.5 + 0.5 * sin(t * 1.1 + p.x * 0.35 + p.y * 0.27) * sin(t * 0.7 - p.x * 0.13 + p.y * 0.2);
  I = max(I, smoothstep(1.0 + 1.3 * sw * min(am, 1.5), 0.0, ds) * (0.3 + 0.35 * min(am, 1.5)) * step(0.01, sh));
  I = max(I, br * (0.95 + 0.25 * sin(t * 1.7 + p.x * 0.4)));
  if (fl > 0.0) {
    let dw = (1.0 - wa) * 16.0;
    I = max(I, step(0.01, wa) * (smoothstep(1.4 + 3.2 * sw, 0.0, dw) * 1.05 + smoothstep(9.0, 1.0, dw) * 0.42) * fl);
    I = max(I, fl * 0.42 * smoothstep(0.42, 0.7, textureSample(uRip, uRipSampler, (p - F * t * 0.7) / vec2f(37.0, 23.0)).b));
  }
  I = max(I, smoothstep(0.62, 1.35, w.x / max(am * 0.2, 0.02)) * clamp((am - 0.8) * 0.75, 0.0, 1.0) * (0.35 + 0.65 * gu));
  I = max(I, fo_);
  if (uSt.z < 0.5) { I *= 0.85; }
  var fm = 0.0;
  var pt = 0.0;
  if (I > 0.015) {
    let l = log2(max(fp * 0.3, d * uPx) * 84.0);
    pt = textureSampleLevel(uRip, uRipSampler, (p - fo * (f0 - 0.5) * 0.5) / 6.1, l).a * (1.0 - k)
      + textureSampleLevel(uRip, uRipSampler, (p - fo * (f1 - 0.5) * 0.5) / 6.1 + 0.5, l).a * k;
    pt = (pt * 0.7 + textureSampleLevel(uRip, uRipSampler, p / 2.1 + vec2f(t * 0.05, 0), l + 1.5).a * 0.3) * 1.45;
    fm = smoothstep(1.0 - I, 1.22 - I * 0.6, pt + 0.12) * smoothstep(0.0, 0.12, I);
  }
  let fa = mix(vec3f(0.62, 0.66, 0.66), vec3f(0.46, 0.42, 0.35), fl) * (0.55 + 0.45 * pt);
  if (uAut > 0.01 && d < 48.0 && uWinter < 0.5) {
    let q = p - vec2f(0.16, 0.06) * t + sin(p.yx * 0.35 + t * 0.2) * 0.25;
    for (var i = 0; i < 2; i++) {
      let u = q * select(3.4, 2.3, i == 0) + f32(i) * 17.3;
      let n = floor(u);
      var z = fract(u) - 0.5;
      let h = h2(n);
      let de = uAut * (0.03 + 0.6 * smoothstep(0.72, 0.97, sh) + 0.34 * smoothstep(0.62, 0.8, gt.b));
      if (h > de) { continue; }
      let a = h2(n + 5.3) * 6.28 + t * 0.12 * (h2(n + 9.1) - 0.5);
      z -= (vec2f(h2(n + 1.7), h2(n + 2.9)) - 0.5) * 0.5;
      z = mat2x2f(cos(a), sin(a), -sin(a), cos(a)) * z;
      let e = length(z * vec2f(1.0, 1.9)) - 0.2 - 0.05 * cos(atan2(z.y, z.x) * 5.0);
      let A = smoothstep(0.05 + fp * 2.0, -0.02, e) * (1.0 - smoothstep(30.0, 48.0, d));
      if (A < 0.01) { continue; }
      let w_ = h2(n + 3.3);
      var lf: vec3f;
      if (w_ < 0.45) {
        lf = vec3f(0.62, 0.36, 0.04);
      } else if (w_ < 0.8) {
        lf = vec3f(0.55, 0.17, 0.03);
      } else {
        lf = vec3f(0.3, 0.16, 0.06);
      }
      lf *= 0.7 + 0.5 * smoothstep(0.03, 0.0, abs(z.y));
      c = mix(c, litS(lf, normalize(vec3f(-g.x * 0.3, 1.0, g.y * 0.3)), 1.0, Sh, LM), A);
    }
  }
  // лёд: льдины с трещинами, забереги у гранита, полыньи по течению
  if (uWinter > 0.0) {
    let ed = iceE(p, S.r, sh);
    let jg = vec2f(n2(p * 0.9), n2(p * 0.9 + 31.0)) - 0.5;
    let v = vor(p * vec2f(0.075, 0.095) + jg * 0.12);
    let v2 = vor(p * 0.42 + jg * 0.3 + 3.1);
    let gp = mix(0.3, 0.022, ed);
    let ic = smoothstep(gp, gp + 0.05 + fp * 0.03, v.x) * step(v.y, 0.35 + ed * 0.9);
    // шуга
    let s_ = smoothstep(0.1, 0.16, v2.x) * step(v2.y, 0.55) * (1.0 - ic);
    let sn = textureSample(uRip, uRipSampler, p / 29.0).b * 0.5 + textureSample(uRip, uRipSampler, p / 7.3).b * 0.5;
    let bl = smoothstep(0.3, 0.56, sn + v.y * 0.16 - 0.05);
    var al = mix(vec3f(0.34, 0.44, 0.49), vec3f(0.76, 0.81, 0.88), bl) * (0.8 + 0.26 * v.y);
    let rd = smoothstep(gp + 0.02, gp + 0.06, v.x) * (1.0 - smoothstep(gp + 0.07, gp + 0.16, v.x));
    al = mix(al, vec3f(0.86, 0.9, 0.95), rd * 0.6);
    let cz = abs(textureSample(uRip, uRipSampler, p / 57.0 + 0.6).b - 0.5);
    al = mix(al, vec3f(0.2, 0.29, 0.34), (1.0 - smoothstep(0.0, 0.006 + fp * 0.004, cz)) * 0.6);
    let ig = r1 * 0.14 + (jg * 0.5 + r2 * 0.3) * rd;
    let In = normalize(vec3f(-ig.x, 1.0, ig.y));
    var q = litS(al, In, 1.0, Sh, LM);
    q = mix(q, rf, (1.0 - bl) * (0.04 + 0.4 * pow(1.0 - max(V.y, 0.0), 5.0)));
    c = mix(c, q, max(ic, s_ * 0.75) * uWinter);
    fm *= 1.0 - ic;
  }
  if (fm > 0.003) {
    c = mix(c, litS(fa, normalize(vec3f(-g.x * 0.6, 1.0, g.y * 0.6)), 1.0, Sh, LM), min(fm, 0.93));
  }
  // отблеск салюта (night)
  if (uFwC.x + uFwC.y + uFwC.z > 0.004) {
    let nq = normalize(vec3f(-g.x * 1.4, 1.0, g.y * 1.4));
    var w = reflect(-V, nq);
    let q = normalize(uFwP - vP);
    w.y = abs(w.y);
    var k = max(dot(normalize(w * vec3f(1, 0.4, 1)), normalize(q * vec3f(1, 0.4, 1))), 0.0);
    k *= k;
    k *= k;
    k *= k;
    var m = k * k;
    m *= m;
    c += uFwC * (m * 0.8 * (0.27 + 0.7 * pow(1.0 - max(dot(nq, V), 0.0), 5.0)) + k * 0.025 + 0.012 * uWinter);
  }
  O = vec4f(c, 1);
}
