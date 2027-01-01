// временное сглаживание по прошлому кадру
in vU: vec2f;
out O: vec4f;
uniform tC: texture_2d<f32>;
uniform tH: texture_2d<f32>;
uniform uRs: vec4f;
uniform uOs: vec4f;
uniform uJ: vec2f;
uniform uPM: mat4x4f;
uniform uPB: mat4x4f;
uniform uIV: mat4x4f;
uniform uPV: mat4x4f;
uniform uBx: vec4f;
uniform uMa: array<vec4f, 10>;
uniform uMb: array<vec4f, 10>;
uniform uMc: array<vec4f, 10>;
uniform uWk: array<vec4f, 64>;
uniform uMn: i32;
uniform uRe: f32;
#include "./depth-read.wgsl"

fn tm(c: vec3f) -> vec3f {
  return c / (1.0 + max(c.r, max(c.g, c.b)));
}

fn it(c: vec3f) -> vec3f {
  return c / max(1.0 - max(c.r, max(c.g, c.b)), 0.0025);
}

fn yc(c: vec3f) -> vec3f {
  return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), dot(c, vec3f(0.5, 0, -0.5)), dot(c, vec3f(-0.25, 0.5, -0.25)));
}

fn cy(c: vec3f) -> vec3f {
  let t = c.x - c.z;
  return vec3f(t + c.y, c.x + c.z, t - c.y);
}

fn hs(u: vec2f) -> vec4f {
  let p = u * uOs.xy;
  let c = floor(p - 0.5) + 0.5;
  let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w = w1 + w2;
  let o = w2 / w;
  let a = (c - 1.0) * uOs.zw;
  let b = (c + o) * uOs.zw;
  let d = (c + 2.0) * uOs.zw;
  let m = textureSampleLevel(tH, tHSampler, b, 0.0);
  var s = tm(m.rgb) * w.x * w.y;
  var k = w.x * w.y;
  var q: f32;
  q = w.x * w0.y;
  s += tm(textureSampleLevel(tH, tHSampler, vec2f(b.x, a.y), 0.0).rgb) * q;
  k += q;
  q = w0.x * w.y;
  s += tm(textureSampleLevel(tH, tHSampler, vec2f(a.x, b.y), 0.0).rgb) * q;
  k += q;
  q = w3.x * w.y;
  s += tm(textureSampleLevel(tH, tHSampler, vec2f(d.x, b.y), 0.0).rgb) * q;
  k += q;
  q = w.x * w3.y;
  s += tm(textureSampleLevel(tH, tHSampler, vec2f(b.x, d.y), 0.0).rgb) * q;
  k += q;
  return vec4f(max(s / k, vec3f(0)), m.a);
}

fn main() {
  let pr = vU * uRs.xy;
  let ic = vec2i(floor(pr + uJ));
  let mx = vec2i(uRs.xy) - 1;
  let cc = vec2f(ic) + 0.5 - uJ - pr;
  let up = uOs.x * uRs.z;
  let kn = 2.3 * mix(1.0, up * up, 0.6);
  var s = vec3f(0);
  var m1 = vec3f(0);
  var m2 = vec3f(0);
  var mi = vec3f(9);
  var ma = vec3f(f32(-9));
  var sw_ = vec3f(0);
  var ww = 0.0;
  var w = 0.0;
  var re = 0.0;
  var dn = -1.0;
  var df = 2.0;
  var dc = 0.0;
  var dp = ic;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let q = clamp(ic + vec2i(x, y), vec2i(0), mx);
      let c = textureLoad(tC, q, 0);
      let v = yc(tm(c.rgb));
      let o = cc + vec2f(f32(x), f32(y));
      var k = exp(-kn * dot(o, o));
      s += v * k;
      w += k;
      k = exp(-0.8 * dot(o, o));
      sw_ += v * k;
      ww += k;
      re = max(re, select(c.a, 0.0, c.a > 1.9));
      m1 += v;
      m2 += v * v;
      mi = min(mi, v);
      ma = max(ma, v);
      let d = textureLoad(tD, q, 0).r;
      if (d > dn) {
        dn = d;
        dp = q;
      }
      df = min(df, d);
      if (x == 0 && y == 0) { dc = d; }
    }
  }
  s /= w;
  m1 /= 9.0;
  m2 = sqrt(max(m2 / 9.0 - m1 * m1, vec3f(0)));
  let su = (vec2f(dp) + 0.5) * uRs.zw;
  let nd = vec4f(su * 2.0 - 1.0, 1.0 - dn * 2.0, 1);
  var pv = uPM * nd;
  // едущие рядом машины: точка внутри короба машины берётся оттуда, где эта машина была кадр назад
  if (uMn > 0 && lz(dn) < 90.0) {
    let q = uIV * nd;
    let p = q.xyz / q.w;
    for (var i = 0; i < uMn; i++) {
      let A = uMa[i];
      let B = uMb[i];
      let C = uMc[i];
      let r = p.xz - A.xy;
      let f = r.x * B.x - r.y * B.y;
      let g = r.x * B.y + r.y * B.x;
      if (abs(f) < B.w && abs(g) < B.z && p.y > A.z + 0.06 && p.y < A.z + A.w) {
        pv = uPV * vec4f(C.x + f * sin(C.w) + g * cos(C.w), p.y + C.z, C.y - f * cos(C.w) + g * sin(C.w), 1);
        break;
      }
    }
  }
  if (uBx.w > 0.0) {
    let wp = uIV * nd;
    if (distance(wp.xyz / wp.w, uBx.xyz) < uBx.w) { pv = uPB * nd; }
  }
  // люди: в альфе города номер человека (2+номер), по номеру — его сдвиг за кадр; дробное число — поверх человека легло прозрачное
  {
    let a = textureLoad(tC, dp, 0).a - 2.0;
    let i = i32(a + 0.5);
    if (a > 0.5 && i < 64 && abs(a - f32(i)) < 0.02) {
      let q = uIV * nd;
      pv = uPV * vec4f(q.xyz / q.w - uWk[i].xyz, 1);
    }
  }
  let vl = pv.xy / pv.w * 0.5 + 0.5 - (su - uJ * uRs.zw);
  let hu = vU + vl;
  let zn = lz(dn) * pv.w;
  let zf = lz(df) * pv.w;
  var al = 1.0;
  let sp = length(vl * uOs.xy);
  if (uRe < 0.5 && hu.x > 0.0 && hu.x < 1.0 && hu.y > 0.0 && hu.y < 1.0 && pv.w > 0.0) {
    let h = hs(hu);
    let bad = smoothstep(
      0.0,
      1.0,
      max((zn * 0.93 - 0.04 - h.a) / (zn * 0.05 + 0.02), (h.a - zf * 1.07 - 0.04) / (zf * 0.07 + 0.04))
    );
    var hy = yc(h.rgb);
    let e = m2 * mix(1.6, 1.05, min(sp * 0.25, 1.0)) + 0.0015;
    let lo = max(m1 - e, mi - 0.01);
    let hi = min(m1 + e, ma + 0.01);
    let c = (lo + hi) * 0.5;
    let x = (hi - lo) * 0.5;
    let d = hy - c;
    let q = abs(d / x);
    let n = max(q.x, max(q.y, q.z));
    if (n > 1.0 && uRe > -0.5) { hy = c + d / n; }
    let cf = exp(-kn * dot(cc, cc));
    al = mix(0.055, 0.13, min(sp * 0.12, 1.0)) * mix(1.0, cf * 1.6, step(1.02, up));
    al = max(al, max(bad * 0.85, re * 0.75));
    // история чужая (мимо едет машина): верим новому кадру
    al = max(al, smoothstep(2.0, 7.0, n) * 0.5);
    // истории нет: край сглаживают соседи
    al = clamp(al, 0.02, 1.0);
    s = mix(s, sw_ / ww, smoothstep(0.25, 0.6, al));
    let a1 = al / (1.0 + s.x * 1.5);
    let a0 = (1.0 - al) / (1.0 + hy.x * 1.5);
    s = (s * a1 + hy * a0) / (a1 + a0);
  }
  O = vec4f(max(it(cy(s)), vec3f(0)), min(lz(dc), 6.0e4));
}
