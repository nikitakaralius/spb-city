#include "./vertex-lighting.wgsl"
#include "./shadow-offset.wgsl"
var<private> vD: vec4f;
var<private> vF: vec4f;
#include "./facade-window.wgsl"
in aE: vec4f;
in aY: vec4f;
in aC: vec4f;
in aF: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vA: vec4f;
out vG: vec4f;
out vS_: vec3f;
out vU: vec2f;
flat out fN: vec3f;
flat out fW: vec4f;
flat out fG: vec4f;
flat out fO: vec4f;
flat out fB: vec4f;
flat out fR: vec4f;
flat out fX: vec4f;
flat out fL: vec3f;

fn main() {
  let e = aE * 0.05;
  let y0 = aY.x * 0.05;
  let y1 = aY.y * 0.05;
  let id = vertexIndex;
  var d = e.zw - e.xy;
  L = length(d);
  d /= L;
  let N = vec3f(-d.y, 0.0, d.x);
  let s = select(0.0, 1.0, id == 1 || id == 2);
  let t = select(0.0, 1.0, id > 1);
  var q2 = mix(e.xy, e.zw, s);
  let y = mix(select(y0, -0.3, y0 < 0.5), y1, t);
  let z_ = fract(aY.w * 0.618) * 0.05;
  q2 += N.xz * z_ + d * (s * 2.0 - 1.0) * z_;
  let P = vec3f(q2.x, y, q2.y) + modelMatrix[3].xyz;
  clipPosition = uVP * vec4f(P, 1);
  vD = vec4f(L, y0, y1, aY.w);
  vF = vec4f(aF.x, aF.y / 255.0, aF.z, aF.w);
  H = y1 - y0;
  st = aC.w;
  sd = vF.y;
  let V = normalize(uCam - P);
  if (st == 2.0 || st == 3.0 || st == 8.0) {
    ty = vF.z;
    bay = vF.w > 1.5;
    tw = vF.w == 1.0;
  } else {
    ty = 0.0;
    tw = false;
    bay = false;
  }
  let fl = i32(vF.x);
  en = (fl & 128) != 0;
  if (st == 10.0) {
    st = 6.0;
    arc = true;
  }
  street = (fl & 4) != 0;
  shop = (fl & 8) != 0;
  yard = (fl & 16) != 0;
  if (ty == 7.0) { v7 = floor(sd * 5.0 + 0.004); }
  let part = (fl & 32) != 0;
  let gold = (fl & 64) != 0;
  old = st == 0.0 || st == 1.0 || st == 6.0;
  let bm = old && en;
  ehs = h2(floor(vec2f(L * 7.0, N.x * 50.0 + N.z * 91.0)));
  let base = lin(aC.rgb / 255.0);
  var fh0: f32;
  if (st == 0.0) {
    fh0 = 3.7;
  } else if (st == 1.0) {
    fh0 = 3.5;
  } else if (st == 2.0) {
    fh0 = 2.8;
  } else if (st == 3.0) {
    fh0 = 3.0;
  } else if (st == 4.0) {
    fh0 = 3.6;
  } else if (st == 5.0) {
    fh0 = 5.0;
  } else if (st == 6.0) {
    fh0 = 4.6;
  } else {
    fh0 = 3.0;
  }
  if (old) {
    co = 1.0;
  } else if (st == 7.0) {
    co = 0.1;
  } else {
    co = 0.7;
  }
  if (y0 < 1.0) {
    if (old) {
      bs = 0.6;
    } else if (st == 2.0 || st == 8.0) {
      bs = 0.9;
    } else {
      bs = 0.3;
    }
  } else {
    bs = 0.0;
  }
  if (H < 4.0) {
    co = 0.2;
    bs = 0.1;
  }
  var b0: f32;
  if (st == 0.0) {
    b0 = 2.35 + sd * 0.75;
  } else if (st == 1.0) {
    b0 = 3.3;
  } else if (st == 2.0) {
    b0 = 3.2;
  } else if (st == 3.0) {
    b0 = 3.4;
  } else if (st == 4.0) {
    b0 = 1.5 + sd * 2.0;
  } else if (st == 5.0) {
    b0 = 4.5;
  } else if (st == 6.0) {
    b0 = 4.0;
  } else {
    b0 = 3.0;
  }
  if (ty > 0.5) {
    if (ty == 7.0) {
      bs = 0.3;
    } else if (ty > 2.0 && ty < 6.0) {
      bs = 0.7;
    } else {
      bs = 0.9;
    }
    co = select(0.7, 1.5, ty > 2.0 && ty < 6.0);
    if (ty == 7.0 || ty == 2.0 || ty == 6.0) {
      fh0 = 3.0;
    } else if (ty == 1.0) {
      fh0 = 2.8;
    } else {
      fh0 = 2.7;
    }
    if (ty == 7.0) {
      b0 = 3.3;
    } else if (ty == 4.0 || ty == 5.0) {
      b0 = 3.2;
    } else {
      b0 = 3.0;
    }
    if (bay) {
      co = 0.0;
      bs = 0.0;
    }
    if (y0 >= 1.0) { bs = 0.0; }
  }
  nf = max(1.0, floor((H - co - bs) / fh0 + 0.5));
  fh = (H - co - bs) / nf;
  nb = max(1.0, floor(L / b0 + 0.35));
  bw = L / nb;
  nowin = (L < 1.7 && !arc)
    || H < 2.2
    || (part && (H < 4.0 || L < 2.0))
    || (old && st != 6.0 && !street && !part && L > 5.0 && L < 13.0 && ehs < 0.18);
  if (st == 11.0 || bm || (st == 7.0 && (part || (!street && ehs < 0.5)))) { nowin = true; }
  k_ = select(0.0, vF.z, st == 4.0 || st == 5.0 || st == 7.0 || st == 9.0);
  rs_ = fract(sd * 17.3);
  if (k_ > 0.0) { gridK(); }
  {
    let q = fract(sd * 11.3);
    wk = select(0.56 + 0.17 * q, 0.7, st == 1.0);
    hk = 0.55 + 0.08 * fract(sd * 5.7);
    rz = false;
  }
  let w1 = win1();
  wh = w1.x;
  sy = w1.y;
  hh = w1.z;
  if (nowin) { hh = 0.0; }
  var wa = wh * 2.0 * hh / (bw * fh);
  if (tw) { wa *= 0.5; }
  if (ty == 7.0 && (v7 == 1.0 || v7 == 3.0)) { wa = 0.7; }
  if (k_ == 1.0 && st == 4.0) { wa *= 0.5; }
  // цвет стены, первого этажа и пояса
  let bw_ = st == 0.0 && nowin && !street && !part && select(L > 9.0 && ehs < 0.1, fract(sd * 7.9) < 0.45, bm);
  var w = base;
  var w0: vec3f;
  var lm: f32;
  if (old && !street && !part) {
    w = mix(base, lin(mix(vec3f(0.8, 0.68, 0.47), vec3f(0.72, 0.66, 0.58), fract(sd * 6.1))), select(0.6, 0.75, bm)) * 0.86;
  }
  if (bw_) { w = mix(lin(vec3f(0.6, 0.47, 0.39)), base, 0.3) * 0.67; }
  if (st == 11.0) { w = base * 0.9; }
  if (st == 2.0 && ty < 0.5 && sd > 0.55) { w *= vec3f(0.93, 0.95, 0.97); }
  fR = vec4f(0);
  fB = fR;
  if (ty > 0.5) {
    var s1 = fract(sd * 7.31);
    var s2 = fract(sd * 17.7);
    if (bay) {
      if (ty < 7.0) { w = mix(w, vec3f(0.5, 0.49, 0.46), 0.6); }
    } else if (ty == 7.0) {
      s1 = fract(fract(sd * 5.0) * 7.31);
      s2 = fract(fract(sd * 5.0) * 17.7);
      var a: vec3f;
      if (s2 < 0.2) {
        a = vec3f(0.42, 0.17, 0.09);
      } else if (s2 < 0.38) {
        a = vec3f(0.5, 0.33, 0.1);
      } else if (s2 < 0.55) {
        a = vec3f(0.16, 0.23, 0.31);
      } else if (s2 < 0.7) {
        a = vec3f(0.3, 0.41, 0.1);
      } else if (s2 < 0.85) {
        a = vec3f(0.17, 0.13, 0.11);
      } else {
        a = vec3f(0.3, 0.31, 0.32);
      }
      if (v7 < 0.5 && s1 < 0.55) {
        fB = vec4f(a, 0.85);
        fR = vec4f(0, 99, 5.0, 2.0);
      } else if (v7 == 2.0) {
        fB = vec4f(select(a, vec3f(0.07), s2 < 0.6), 0.8);
        fR = vec4f(0.4, 2.5, 2.0, 1.0);
      } else if (v7 == 4.0) {
        var chosen: vec3f;
        if (s2 < 0.4) {
          chosen = vec3f(0.62, 0.46, 0.13);
        } else if (s2 < 0.7) {
          chosen = vec3f(0.62, 0.6, 0.54);
        } else {
          chosen = vec3f(0.48, 0.1, 0.07);
        }
        fB = vec4f(chosen, 0.9);
        fR = vec4f(0, 0.62, 1.0, 1.0);
      } else if (s1 >= 0.8 && v7 < 0.5) {
        fB = vec4f(0.62, 0.6, 0.56, 0.7);
        fR = vec4f(0, 0.32, 1.0, 1.0);
      }
    } else if (ty == 6.0) {
      fB = vec4f(select(vec3f(0.56, 0.53, 0.47), w * 0.62, s1 < 0.5), 0.65);
      fR = vec4f(0, 0.85, 1.0, 1.0);
    } else if (ty == 3.0) {
      var chosen2: vec3f;
      if (s1 < 0.4) {
        chosen2 = vec3f(0.19, 0.17, 0.155);
      } else if (s1 < 0.65) {
        chosen2 = vec3f(0.15, 0.2, 0.25);
      } else if (s1 < 0.85) {
        chosen2 = vec3f(0.3, 0.18, 0.12);
      } else {
        chosen2 = vec3f(0.17, 0.22, 0.18);
      }
      fB = vec4f(chosen2, 0.8);
      fR = vec4f(0.72, 2.38, 1.0, 1.0);
    } else if (ty == 4.0) {
      fB = vec4f(w * select(vec3f(0.86, 0.72, 0.6), vec3f(0.74, 0.76, 0.8), s1 < 0.5), 1.0);
      fR = vec4f(0, 99, 2.0, 1.0);
    }
    if (tw) { fB.a = 0.0; }
  }
  if (st != 11.0 && !(st == 4.0 && k_ == 2.0) && ty != 7.0) {
    var gr: f32;
    if (st == 6.0) {
      gr = 0.15;
    } else if (old) {
      if (street) {
        gr = 0.2 + 0.6 * pow(fract(sd * 83.1), 1.5);
      } else {
        gr = 1.0;
      }
    } else {
      gr = 0.8;
    }
    if (old && street) { w *= 1.12; }
    lm = dot(w, vec3f(0.3, 0.59, 0.11));
    w = mix(w, vec3f(lm) * vec3f(1.12, 1.07, 0.98), gr * 0.16) * (1.0 - 0.05 * gr);
  }
  w *= 0.95 * (1.0 - uWet * 0.16);
  w0 = w;
  if (y0 < 1.0) {
    if (old && street && !part) {
      let q = fract(sd * 5.31);
      if (q < 0.22) {
        w0 = lin(vec3f(0.56, 0.52, 0.49)) * 0.9;
      } else if (q < 0.5) { w0 = w * vec3f(0.74, 0.72, 0.72); }
    }
    if (ty == 7.0) { w0 = vec3f(0.13); }
    if (st == 3.0 && ty < 0.5) { w0 = lin(vec3f(0.35, 0.34, 0.34)); }
    w0 *= 0.88;
  }
  if (gold) {
    w0 = vec3f(1.0, 0.68, 0.24);
    w = w0;
    hh = 0.0;
  }
  // свет
  amb_(P, N);
  let l0 = lamps0(P, N);
  var A = ambL(N) + l0;
  let rv = env(reflect(-V, N));
  let nl = max(dot(N, uSun), 0.0) * cSh(P);
  if (y0 < 1.0) {
    A += uSunC * max(0.3 - 0.7 * dot(uSun, N), 0.0) * vec3f(0.135, 0.106, 0.073) * select(0.45, 1.0, old);
  }
  if (gold) { A = rv * 1.4; }
  let gl = 0.17 + 0.55 * pow(1.0 - max(dot(V, N), 0.0), 4.5);
  vG = vec4f(mix(vec3f(0.05, 0.047, 0.042) * (uAmbT * 1.5 + uSunC * 0.12), rv, gl), 1.0 - gl);
  vA = vec4f(A, nl);
  vS_ = P;
  fN = N;
  fS = off_();
  vU = vec2f(s * L, y - select(y0, 0.0, y0 < 1.0));
  var chosen3: f32;
  if (old && street && !yard) {
    if (st == 6.0) {
      chosen3 = 0.55;
    } else if (shop) {
      chosen3 = 0.36;
    } else if (sd > 0.7) {
      chosen3 = 0.16;
    } else {
      chosen3 = 0.05;
    }
  } else if (st == 11.0) {
    chosen3 = -1.0;
  } else {
    chosen3 = 0.0;
  }
  fW = vec4f(w, chosen3);
  fL = w0;
  fG = vec4f(bw, fh, bs, nf);
  fO = vec4f(wh, sy + hh * 0.5, hh * 0.5, wa);
  var chosen4: f32;
  if (y0 < 1.0) {
    if (street || !old) {
      chosen4 = 0.86;
    } else {
      chosen4 = 0.66;
    }
  } else {
    chosen4 = 1.0;
  }
  var chosen5: f32;
  if (ty < 2.5 && ty > 0.5 && !tw && !bay && sd > 0.1 && L > 14.0) {
    if (en) {
      chosen5 = 2.0;
    } else {
      chosen5 = 1.0;
    }
  } else {
    chosen5 = 0.0;
  }
  fX = vec4f(sd, ehs, chosen4, chosen5);
  if (hh <= 0.0) { fO.w = 0.0; }
}
