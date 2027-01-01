// фрагментный шейдер всех материалов метро и освещения
uniform uI: i32;
in vP: vec3f;
in vN: vec3f;
in vL: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vM: i32;
out O: vec4f;
uniform uCam: vec3f;
uniform uCa: vec3f;
uniform uCb: vec3f;
uniform uRf: texture_2d<f32>;
uniform uSg: texture_2d<f32>;
uniform uEx: texture_2d<f32>;
uniform uLn: texture_2d<f32>;
uniform uRes: vec2f;
uniform uSun: vec3f;
uniform uSunC: vec3f;
uniform uAmbT: vec3f;
uniform uAmbB: vec3f;
uniform uZen: vec3f;
uniform uHor: vec3f;
uniform uNight: f32;
uniform uWinter: f32;
uniform uOut: f32;
uniform uRon: f32;
uniform uClip: f32;
uniform uIn: f32;
uniform uGl: f32;
uniform uSh: f32;
uniform uGls: f32;
uniform uOne: f32;
uniform uPt: vec4f;
uniform uFc: vec3f;
uniform uAc: vec3f;
uniform uVa: vec3f;
uniform uWf: vec3f;
uniform uRb: vec3f;
uniform uEn: texture_2d<f32>;
uniform uMd: texture_2d<f32>;
uniform uPn: texture_2d<f32>;

fn h2(p_in: vec2f) -> f32 {
  var p = p_in;
  p = fract(p * vec2f(0.1031, 0.103));
  p += dot(p, p.yx + 33.33);
  return fract((p.x + p.y) * p.x * 1.7);
}

fn n2(p: vec2f) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2f(1, 0)), f.x), mix(h2(i + vec2f(0, 1)), h2(i + vec2f(1, 1)), f.x), f.y);
}

fn fb(p: vec2f) -> f32 {
  var r = 0.0;
  var s = vec4f(1.0, 2.1, 4.3, 8.7);
  var o = vec4f(0.0, 7.0, 3.0, 0.0);
  var w = vec4f(0.5, 0.27, 0.15, 0.08);
  for (var i = 0; i < 4 + uI; i++) {
    r += n2(p * s.x + o.x) * w.x;
    s = s.yzwx;
    o = o.yzwx;
    w = w.yzwx;
  }
  return r;
}

fn marble(c: vec3f, q: vec2f, k: f32) -> vec3f {
  let w = fb(q * 0.9);
  let v = abs(fb(q * 1.6 + w * 2.4) - 0.5);
  return c * (0.8 + 0.36 * w) + mix(vec3f(0.5), c, 0.5) * smoothstep(0.04, 0.0, v) * k * w;
}

const W = vec3f(1.0, 0.86, 0.66);

// смальта: кубики s метров, цвет чуть гуляет, издали сливаются
fn smalt(c: vec3f, q: vec2f, s: f32, d: f32) -> vec3f {
  let i = floor(q / s);
  let f = abs(fract(q / s) - 0.5);
  let r = h2(i);
  let k = smoothstep(0.0009, 0.004, s / max(d, 0.5) * 0.06);
  let a = c * (0.62 + 0.8 * r) + 0.03 * step(0.93, r);
  return mix(c, a * mix(0.45, 1.0, smoothstep(0.49, 0.4, max(f.x, f.y))), k);
}

fn lin(c: vec3f) -> vec3f {
  return pow(c, vec3f(2.2));
}

fn skyc(d: vec3f) -> vec3f {
  let s = max(dot(d, uSun), 0.0);
  let y = max(d.y, 0.0);
  var c = mix(uHor, uZen, pow(y, 0.42));
  c += uSunC * (0.05 * pow(s, 6.0) + 0.22 * pow(s, 60.0)) + uSunC * 8.0 * smoothstep(0.9996, 0.9998, s) * step(uNight, 0.5);
  let p = d.xz / (y + 0.12) * 1.4;
  let f = fb(p + fb(p * 2.0) * 0.4);
  c = mix(c, uHor * 0.8 + uAmbT * 0.3 + uSunC * 0.12, smoothstep(0.48, 0.72, f) * 0.8 * smoothstep(0.02, 0.2, y));
  // дома на горизонте, перед ними деревья
  let a = atan2(d.x, d.z) * 57.3;
  for (var i = 0; i < 2; i++) {
    let w = select(7.7, 5.2, i == 0);
    let k = floor(a / w + f32(i) * 0.4);
    let r = h2(vec2f(k, 3.0 + f32(i)));
    let hh = select(0.028, 0.05, i == 0) + select(0.055, 0.09, i == 0) * r * r;
    let u = fract(a / w + f32(i) * 0.4);
    if (d.y < hh && u > 0.06 * r) {
      var q = mix(vec3f(0.5, 0.48, 0.45), vec3f(0.5, 0.36, 0.27), step(0.7, fract(r * 9.0)));
      q = q * (uAmbT * 0.55 + uSunC * 0.16 * (0.6 + 0.4 * fract(r * 5.0)));
      let g = vec2f(u * w * 3.2, d.y * 230.0 / select(0.7, 1.0, i == 0));
      let e = abs(fract(g) - 0.5);
      let wi = step(e.x, 0.24) * step(e.y, 0.26);
      q *= 1.0 - 0.5 * wi * (1.0 - uNight);
      q += wi * uNight * step(0.62, h2(floor(g) + k * 7.0)) * vec3f(0.75, 0.5, 0.24) * 0.8;
      c = mix(q, uHor, select(0.32, 0.5, i == 0));
    }
  }
  let t = 0.012 + 0.02 * fb(vec2f(a * 0.55, 1.0)) + 0.006 * n2(vec2f(a * 3.0, 2.0));
  if (d.y < t) {
    let q = mix(vec3f(0.05, 0.08, 0.03), vec3f(0.07, 0.065, 0.06), uWinter) * (uAmbT + uSunC * 0.3);
    c = mix(q, uHor, 0.22);
  }
  return c;
}

fn main() {
  if (uClip > 0.5 && vP.y < 0.012) { discard; return; }
  let V = normalize(uCam - vP);
  var N = normalize(vN);
  if (dot(N, V) < 0.0) { N = -N; }
  var c = vK.rgb;
  var gl = 0.0;
  let az = abs(vP.z);
  let d = length(uCam - vP);
  var m = vM;
  if (uPt.w > 1.5
    && (m == 4 || m == 13)
    && abs(vL.x) < 1.12
    && vL.y > 4.8
    && (vL.y < 6.58 || (abs(vL.x) < 0.06 && abs(cycle(vP.z, 6.0) - 3.0) < 0.3))
    && az < 60.0) { discard; return; }
  var Q = vP;
  Q.x += sign(Q.x) * uSh;
  if (m == 4) {
    O = vec4f(c * uGl * select(1.0, mix(0.22, 0.8, uNight), uOut > 0.5), 1);
    return;
  }
  if (m == 21 && c.r > 0.5) {
    O = vec4f(c * 3.2, 1);
    return;
  }
  let em = vec3f(0);
  var sk = uHor;
  if (m == 30 || m == 34) {
    var chosen: vec3f;
    if (m == 30) {
      chosen = vP - uCam;
    } else {
      chosen = reflect(-V, N) + vec3f(0, 0.1, 0);
    }
    sk = skyc(normalize(chosen));
    if (m == 30) {
      O = vec4f(sk, 1);
      return;
    }
  }
  var mb = uCb;
  {
    var a = vec2f(vT.x + vL.x * 3.0, vT.y * 0.7 + vL.z);
    var k = 0.0;
    if (m == 1) {
      a = vT + floor(vT / vec2f(1.5, 1.1)) * 3.7;
      k = 0.12;
      mb = uCa;
    } else if (m == 14 || m == 15) {
      k = 0.5;
      if (uPt.y > 3.5 && uPt.y < 4.5) {
        if (vL.y < 1.05) {
          mb = uRb;
          a = vec2f(vL.z, vL.y) * 1.3;
          k = 0.35;
        }
      } else if (uPt.y > 5.5 && abs(fract((vL.z + 60.0) / 6.0) - 0.5) * 6.0 < 0.66 && abs(vN.x) > 0.6) {
        mb = uRb;
        a = vec2f(vL.z, vL.y) * 1.4;
        k = 0.3;
      }
    }
    if (k > 0.0) { mb = marble(mb, a, k); }
  }
  if (m == 1) {
    let q = vT;
    let t = vec2f(1.5, 1.1);
    let f = fract(q / t);
    let e = min(f, 1.0 - f) * t;
    let id = floor(q / t);
    c = mb;
    c *= mix(0.72, 1.0, smoothstep(0.004, 0.012 + d * 0.0006, min(e.x, e.y)));
    c *= 0.93 + 0.12 * h2(id);
    gl = 0.35;
    if (uPt.x > 0.5 && uPt.x < 1.5) {
      let g = vec2f(vT.x / 2.4, vL.y);
      let a = abs(fract(g.x) - 0.5) * 2.0;
      c = smalt(uCa * (0.7 + 0.6 * a), vT, 0.035, d);
      c *= mix(0.6, 1.0, smoothstep(0.0, 0.03, a));
      gl = 0.7;
    } else if (uPt.x > 1.5 && uPt.x < 2.5) {
      if (vL.y < 1.12) {
        let u = abs(fract(vT / 0.15) - 0.5);
        c = vec3f(0.028, 0.027, 0.028) * mix(1.8, 1.0, smoothstep(0.49, 0.45, max(u.x, u.y)));
        gl = 0.9;
      }
    } else if (uPt.x > 3.5 && uPt.x < 4.5) {
      if (vL.y > 2.55 && vL.y < 3.2) {
        let g = vec2f(vT.x / 0.62, (vL.y - 2.875) / 0.62);
        let s = abs(g.y - 0.24 * sin(g.x * 3.1416));
        let k = length(vec2f(fract(g.x) - 0.5, g.y + 0.24 * sign(fract(g.x * 0.5) - 0.5)))
          - 0.03 * cos(atan2(g.y + 0.24 * sign(fract(g.x * 0.5) - 0.5), fract(g.x) - 0.5) * 5.0);
        var a = uWf;
        if (s < 0.05) { a = vec3f(0.08, 0.2, 0.07); }
        if (k < 0.17) {
          a = mix(vec3f(0.5, 0.06, 0.04), vec3f(0.1, 0.2, 0.45), step(0.5, fract(floor(g.x) * 0.5)));
        }
        if (k < 0.06) { a = vec3f(0.7, 0.62, 0.4); }
        c = smalt(a, vT, 0.025, d);
        gl = 0.7;
      }
    } else if (uPt.x > 4.5) {
      let s = fract(vT.x / 0.16);
      c = uCa * (0.55 + 0.75 * sin(s * 3.1416)) * (0.9 + 0.2 * h2(floor(vec2f(vT.x / 0.16, vL.y / 0.4))));
      c *= mix(0.7, 1.0, smoothstep(0.0, 0.02, abs(fract(vL.y / 0.4) - 0.5) * 0.4));
      gl = 0.6;
    } else if (uPt.x > 2.5 && vL.y > 2.5) {
      c = smalt(uWf * mix(0.85, 1.25, n2(vT * 0.8)), vT, 0.03, d);
      gl = 0.7;
    }
  } else if (m == 2) {
    let q = vT;
    let t = vec2f(1.0);
    let f = fract(q / t);
    var e = min(f, 1.0 - f);
    let id = floor(q / t);
    let ax = abs(q.x);
    let fm = uPt.z;
    let dk = (fm < 0.5 && abs(ax - 3.0) < 0.5) || ax > 8.96;
    var a: vec3f;
    if (dk) {
      a = uAc;
    } else {
      a = uFc * mix(0.87, 1.13, h2(id));
    }
    if (fm < 0.5 && !dk && cycle(id.y, 6.0) == 0.0) {
      a = select(uCb * 0.55, mix(uFc, uAc, 0.45), uPt.w > 0.5);
    }
    if (fm > 0.5 && ax < 8.96) {
      if (fm < 1.5) {
        if (ax > 2.45) {
          a = uAc * mix(0.88, 1.12, h2(id));
          if (ax < 2.95) {
            let s = (ax - 2.45) / 0.5;
            let z = abs(fract(q.y / 0.5) - 0.5) * 2.0;
            if (s < 0.12 || s > 0.9) {
              a = vec3f(0.62, 0.6, 0.56);
            } else if (z > s) {
              a = vec3f(0.03);
            } else {
              a = vec3f(0.62, 0.6, 0.56);
            }
            e = vec2f(0.5);
          }
        }
      } else if (fm < 2.5) {
        let g = abs(fract(vec2f(q.x / 3.0 + 0.5, q.y / 3.0)) - 0.5);
        if (max(g.x, g.y) < 0.27) { a = uAc * mix(0.85, 1.15, h2(id)); }
      } else if (fm > 3.5 && fm < 4.5) {
        let w = abs(fract((q.y + ax * 1.4) / 2.0) - 0.5);
        if (ax > 2.6 && ax < 3.5 && w < 0.13) { a = uAc; }
        let r = vec2f(q.x, cycle(q.y + 18.0, 36.0) - 18.0);
        let R = length(r);
        let an = atan2(r.y, r.x);
        if (R < 2.3) {
          a = vec3f(0.2, 0.035, 0.03);
          let k8 = abs(fract(an / 6.2832 * 8.0 + 0.5) - 0.5) * 2.0;
          let k4 = abs(fract(an / 6.2832 * 4.0 + 0.5) - 0.5) * 2.0;
          if (R < 1.25 * (1.0 - k8) + 0.25) { a = vec3f(0.08); }
          if (R < 2.05 * pow(1.0 - k4, 1.6) + 0.2) {
            a = select(uAc * 0.7, uAc * 1.25, fract(an / 6.2832 * 4.0) < 0.5);
          }
          if (R > 2.1) { a = uAc; }
          e = vec2f(0.5);
        }
      } else if (fm > 4.5) {
        if ((ax < 0.12 && fract(q.y / 4.0) < 0.6) || abs(ax - 3.2) < 0.07) { a = uAc; }
        if (ax > 1.0 && ax < 2.6 && abs(fract(q.y / 20.0) - 0.5) < 0.1 && fract(ax * 2.5) < 0.5) { a = uAc; }
      }
    }
    c = a * (0.75 + 0.5 * n2(q * 38.0) * n2(q * 21.0)) * mix(0.6, 1.0, smoothstep(0.002, 0.006 + d * 0.0005, min(e.x, e.y)));
    gl = 0.8;
    if (uOut > 0.5) {
      c = select(vec3f(0.36, 0.345, 0.32), vec3f(0.2, 0.19, 0.18), dk) * (0.82 + 0.3 * n2(q * 9.0) * n2(q * 31.0)) * (0.93
        + 0.12 * h2(id)) * mix(0.72, 1.0, smoothstep(0.002, 0.008 + d * 0.0005, min(e.x, e.y)));
      gl = 0.12;
    }
  } else if (m == 3) {
    c = uVa;
    let q = vec2f(fract(vT.x / 6.0) * 6.0, vT.y);
    c *= 0.94 + 0.08 * n2(q * 3.0);
  } else if (m == 14 || m == 15) {
    c = mb;
    if (m == 15) {
      let s = abs(fract(vT.x / 3.1416 * 8.0) - 0.5);
      c *= 0.72 + 0.28 * smoothstep(0.5, 0.3, s);
      if (uGls > 0.5) {
        let q = vec2f(vT.x * 2.2 + vT.y * 1.6, vT.y * 2.6);
        let f = fract(q) - 0.5;
        let k = smoothstep(0.46, 0.3, max(abs(f.x), abs(f.y)));
        let h = h2(floor(q));
        let e = normalize(uCam - vP);
        let sp = pow(max(0.0, sin(dot(e, vec3f(37.0, 53.0, 41.0)) + h * 40.0)), 10.0);
        c = mix(vec3f(0.2, 0.26, 0.27), vec3f(0.62, 0.72, 0.73), k) * (0.6 + 0.5 * h) + sp * k * vec3f(1.6, 1.5, 1.3);
      }
    }
    gl = 0.7;
    if (uPt.y > 1.5) {
      let y = vL.y;
      if (uPt.y < 2.5) {
        c = uCb * (0.75 + 0.3 * n2(vec2f(vL.z * 30.0, y * 2.0)));
        c *= mix(0.45, 1.0, smoothstep(0.0, 0.012, abs(fract(y / 0.92) - 0.5)));
        m = 13;
      } else if (uPt.y < 3.5) {
        var q = vec2f(select(vL.x, vL.z, abs(vN.x) > 0.6), y);
        let t = vec2f(0.62, 0.3);
        q.x += floor(q.y / t.y) * 0.31;
        let id = floor(q / t);
        let e = min(fract(q / t), 1.0 - fract(q / t)) * t;
        let r = h2(id);
        c = uCb * (0.72 + 0.5 * r) * (0.7 + 0.6 * fb(q * vec2f(7.0, 9.0) + r * 9.0));
        c *= mix(0.45, 1.0, smoothstep(0.0, 0.022, min(e.x, e.y)));
        gl = 0.05;
      } else if (uPt.y < 4.5) {
        if (y < 1.05) {
          c = mb;
        } else {
          c = vec3f(0.66, 0.64, 0.6);
          gl = 0.15;
        }
        if (abs(y - 1.09) < 0.05) { c = vec3f(0.7, 0.68, 0.63); }
      } else if (uPt.y > 5.5) {
        let z = abs(fract((vL.z + 60.0) / 6.0) - 0.5) * 6.0;
        if (z < 0.66 && abs(vN.x) > 0.6) { c = mb; }
        if (abs(z - 0.69) < 0.04) { c = vec3f(0.62, 0.6, 0.55); }
      } else {
        c = uCb;
        gl = 0.12;
        if (y < 1.25) {
          let s = abs(fract(select(vL.x, vL.z, abs(vN.x) > 0.6) / 0.11) - 0.5);
          c = vec3f(0.5, 0.51, 0.53) * (0.5 + 0.9 * smoothstep(0.45, 0.1, s));
          gl = 1.0;
        }
      }
    }
  } else if (m == 36) {
    let z = vK.rg;
    var g = vT;
    let k = i32(vK.a + 0.5);
    if (k == 0) {
      let s = z / 0.036;
      let i = floor(vT * s);
      let w = smoothstep(26.0, 9.0, d);
      let r = h2(i);
      g = mix(vT, (i + 0.5) / s, step(0.01, w));
      c = lin(textureSample(uEn, uEnSampler, g).rgb);
      let f = abs(fract(vT * s) - 0.5);
      c = mix(c, c * (0.7 + 0.6 * r) * mix(0.5, 1.0, smoothstep(0.49, 0.4, max(f.x, f.y))), w);
      gl = 0.5;
    } else {
      c = lin(textureSample(uEn, uEnSampler, vT).rgb);
      if (k == 1) {
        c *= 0.94 + 0.12 * n2(vT * z * 40.0);
        c *= 1.35;
      } else if (k == 2) {
        O = vec4f(c * 2.6 + 0.004, 1);
        return;
      } else {
        let l = c.g;
        let o = vec2f(0.003, 0.004);
        let a = lin(textureSample(uEn, uEnSampler, vT + vec2f(o.x, 0)).rgb).g - l;
        let b = lin(textureSample(uEn, uEnSampler, vT + vec2f(0, o.y)).rgb).g - l;
        N = normalize(N + vec3f(-a, -b, 0) * 3.0);
        c = uCb * (0.75 + 0.7 * l);
      }
    }
  } else if (m == 37) {
    let t = textureSample(uMd, uMdSampler, vT);
    if (t.a < 0.5) { discard; return; }
    let x = lin(t.rgb);
    if (vK.r + vK.g + vK.b > 2.9) {
      c = x * 1.15;
      gl = 0.4;
    } else {
      c = vK.rgb * (0.12 + 1.15 * x.g);
      gl = 0.6;
    }
  } else if (m == 38) {
    c = lin(textureSample(uPn, uPnSampler, vT).rgb) * 0.95;
    c *= mix(0.72, 1.0, smoothstep(0.0, 0.004, abs(fract(vL.z / 0.9) - 0.5) * 0.9));
    gl = 0.6;
  } else if (m == 39) {
    let i = floor(vT.x / 1.2);
    let r = h2(vec2f(i, 3.0));
    let y = vT.y;
    var a = mix(vec3f(0.9, 0.32, 0.08), vec3f(0.95, 0.72, 0.25), fract(r * 7.0));
    if (fract(r * 3.0) > 0.6) { a = vec3f(0.16, 0.42, 0.75); }
    if (fract(r * 13.0) > 0.75) { a = vec3f(0.75, 0.1, 0.08); }
    let l = min(abs(fract(vT.x / 1.2) - 0.0), 1.0 - fract(vT.x / 1.2));
    a *= 0.7 + 0.5 * n2(vec2f(vT.x * 2.0, y * 3.0));
    if (abs(y - 0.4 - 0.3 * r) < 0.02) { a *= 0.2; }
    O = vec4f(select(a * 1.5, vec3f(0.05), l < 0.03), 1);
    return;
  } else if (m == 13) {
    gl = 1.0;
  } else if (m == 31) {
    let a = fb(vP.xz * 0.35);
    c = mix(vec3f(0.05, 0.076, 0.021), vec3f(0.11, 0.115, 0.045), a) * (0.6 + 0.8 * n2(vP.xz * 5.0));
    c = mix(c, vec3f(0.7, 0.76, 0.85) * (0.85 + 0.2 * a), uWinter);
  } else if (m == 32) {
    let q = vec2f(vP.z * 0.0 + vL.z, vP.y);
    c *= 0.8 + 0.35 * fb(q * vec2f(0.7, 1.6));
    c *= 0.72 + 0.28 * smoothstep(-1.4, -0.7, vP.y);
    if (uWinter > 0.5 && N.y > 0.7) { c = vec3f(0.72, 0.78, 0.86); }
  } else if (m == 35) {
    c *= 0.7 + 0.4 * n2(vP.zy * vec2f(0.8, 2.0));
    c *= mix(0.55, 1.0, smoothstep(0.0, 0.05, abs(fract(vP.z / 2.0) - 0.5)));
  } else if (m == 33) {
    let r = abs(fract(vT.x / 0.3) - 0.5);
    c *= 0.7 + 0.4 * smoothstep(0.06, 0.14, r);
  } else if (m == 34) {
    gl = 1.0;
    c += sk * 0.12 * (1.0 - uNight) + uNight * vec3f(0.5, 0.38, 0.22);
  } else if (m == 9) {
    let r = abs(fract(vT.x / 1.0) - 0.5);
    c *= 0.6 + 0.6 * smoothstep(0.44, 0.36, r);
    c *= 0.75 + 0.5 * fb(vec2f(vT.x * 0.7, vT.y * 1.3));
  } else if (m == 18) {
    let r = abs(fract(vT.x / 3.0) - 0.5) * 3.0;
    c = vec3f(0.56, 0.52, 0.45) * mix(0.72, 1.0, smoothstep(0.0, 0.05, abs(r - 1.42)));
    c *= 0.9 + 0.15 * n2(vT * 2.0);
  } else if (m == 11) {
    c *= 0.7 + 0.6 * n2(vec2f(vT.x * 1.2, vT.y * 26.0 + n2(vT * 2.0) * 3.0));
    gl = 0.45;
  } else if (m == 10) {
    let s = abs(fract(vT.x / 0.045) - 0.5);
    c *= mix(1.0, 0.45 + 0.9 * smoothstep(0.12, 0.3, s), smoothstep(14.0, 4.0, d));
    if (vT.x < 0.05 || vT.x > 1.15 || (vT.y > 0.39 && vN.y > 0.5)) { c = vec3f(0.5, 0.36, 0.04); }
    gl = 0.3;
  } else if (m == 5) {
    gl = 0.6;
  } else if (m == 6 || m == 23) {
    gl = 0.5;
  } else if (m == 8) {
    let t = textureSample(uSg, uSgSampler, vT);
    if (t.a < 0.35) { discard; return; }
    c = select(vec3f(0.16, 0.09, 0.03), vec3f(0.9, 0.75, 0.4), vK.a > 0.5);
    gl = 1.0;
  } else if (m == 17) {
    let t = textureSample(uEx, uExSampler, vT);
    O = vec4f(t.rgb * 2.2 + 0.004, 1);
    return;
  } else if (m == 25) {
    O = vec4f(textureSample(uLn, uLnSampler, vT).rgb * 1.1, 1);
    return;
  }
  var L = vec3f(0);
  var Sp = vec3f(0);
  let RV = reflect(-V, N);
#include "./station-lamps.wgsl"
  if ((m == 6 || m == 23) && uIn < 0.5) { L += W * 0.05; }
  let fr = 0.04 + 0.5 * pow(1.0 - max(dot(N, V), 0.0), 5.0);
  if (m == 13 || m == 8) {
    c *= 1.15;
    O = vec4f(c * L * 0.75 + c * Sp * 3.0 + c * W * 0.25 * (0.5 + 0.5 * RV.y), 1);
    return;
  }
  var o = c * L + Sp * gl * (0.05 + fr * 0.6);
  if (m == 2 && uRon > 0.5 && uOut < 0.5) {
    var u = fragCoord.xy / uRes;
    u.y = 1.0 - u.y;
    u += (vec2f(n2(vP.xz * 7.0), n2(vP.xz * 7.0 + 9.0)) - 0.5) * 0.004;
    let r = textureSample(uRf, uRfSampler, u).rgb;
    o += min(r, vec3f(4.0)) * (0.09 + 0.55 * pow(1.0 - max(dot(N, V), 0.0), 4.0));
  }
  if (uOut > 0.5 && d > 60.0 && az < 127.7) { o = mix(o, uHor, min(0.55, (d - 60.0) * 0.0018)); }
  O = vec4f(o, 1);
}
