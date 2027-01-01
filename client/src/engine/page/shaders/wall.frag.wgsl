// фасады: окна, витрины, двери, балконы
// FAST — полный вариант для лёгкой графики: что считать, решается при сборке, а не в каждом пикселе
#ifdef FAST
#define UF true
#elif defined(LITE)
#define UF (uFast > 0.5)
#else
#define UF false
#endif
#include "./common/building-palette.wgsl"
in vP: vec3f;
in vU: vec2f;
flat in vD: vec4f;
flat in vC: vec4f;
flat in vF: vec4f;
flat in vN: vec3f;
flat in vA: f32;
out O: vec4f;
uniform uSsr: f32;
#include "./facade/layout.wgsl"
// жилые дома: ty — тип (kind в worker.js), bay — выносная лоджия, tw — глухой торец, dr — балконная дверь слева от окна
var<private> ty: f32;
var<private> xo: f32;
var<private> v7 = 0.0;
var<private> bay: bool;
var<private> tw: bool;
var<private> en: bool;
var<private> dr = false;

// v7 — вид новостройки, sg7 — свет вывесок
var<private> sg7 = vec3f(0);

// окна лестницы горят всю ночь: ровный дежурный свет, свой у каждого дома
fn ldr() -> bool {
  return kind == 0 && en && cycle(ii, 6.0) == 2.0 && (ty > 0.5 || st == 2.0) && nf > 4.0;
}

fn ldc() -> vec3f {
  return select(vec3f(1.0, 0.8, 0.5), vec3f(0.8, 0.95, 0.78), sd < 0.45);
}

#include "./facade/stairs.wgsl"

fn bl(i: f32) -> bool {
  let m = cycle(i, 6.0);
  return ty < 2.5
    && ty > 0.5
    && !tw
    && sd > 0.1
    && L > 14.0
    && i > 0.5
    && i < nb - 1.5
    && select(m == 1.0 || m == 4.0, m == 0.0 || m == 4.0, en);
}

// клетка сетки; окна лестницы сдвинуты на пол-этажа
fn cel(p: vec2f, i: ptr<function, f32>, j: ptr<function, f32>) -> vec2f {
  var v = p.y - bs;
  (*i) = floor(p.x / bw);
  (*j) = floor(v / fh);
  if (v > fh && stc((*i))) {
    v -= fh * 0.5;
    (*j) = floor(v / fh);
    if ((*j) < 1.0) { (*j) = -1.0; }
  }
  return vec2f(p.x - ((*i) + 0.5) * bw, v - select((*j), 0.0, (*j) < 0.0) * fh);
}

// без ранних выходов: каждый return внутри вставки удорожает сборку
fn home(i: f32, j: f32) {
  if (bay) {
    kind = 3;
    wh = bw * 0.5 - 0.07;
    sy = 0.0;
    hh = fh - 0.17;
  } else if (stc(i)) {
    if (j == 0.0) {
      kind = 2;
      wh = 0.72;
      sy = -0.6;
      hh = 2.75;
    } else {
      kind = select(-1, 0, j < nf - 1.0);
      wh = select(0.68, 0.45, ty < 3.0);
      sy = 0.55;
      hh = 1.6;
    }
  } else if (ty == 7.0) {
    if (j == 0.0 && vD.y < 1.0) {
      kind = 1;
      wh = bw * 0.45;
      sy = 0.1;
      hh = fh * 0.76;
      if (cycle(i + floor(ehs * 8.0), 8.0) == 4.0) {
        kind = 2;
        wh = 0.95;
        sy = -0.25;
        hh = 2.55;
      }
    } else if ((v7 == 1.0 && cycle(i + floor(ehs * 4.0), 4.0) < 2.0) || (v7 == 3.0 && cycle(i + floor(ehs * 4.0), 4.0) != 3.0)) {
      kind = 3;
      wh = bw * 0.5 - 0.03;
      sy = 0.0;
      hh = fh - 0.03;
    } else if (v7 == 2.0) {
      wh = bw * 0.34;
      sy = 0.4;
      hh = 2.1;
    } else if (v7 == 4.0) {
      wh = bw * 0.44;
      sy = 0.9;
      hh = 1.65;
    } else {
      wh = select(0.78, min(1.3, bw * 0.42), cycle(i + floor(sd * 4.0), 3.0) < 1.0);
      sy = 0.55;
      hh = 1.75;
    }
  } else if (tw) {
    kind = select(-1, 0, ty != 5.0 && sd > 0.4 && i == floor(nb * 0.5));
    wh = 0.7;
    sy = 0.85;
    hh = 1.45;
  } else {
    sy = 0.85;
    hh = 1.47;
    if (ty == 3.0) {
      wh = bw * 0.43;
      sy = 0.8;
      hh = 1.5;
    } else if (ty == 4.0) {
      wh = select(0.68, 1.0, cycle(i, 2.0) < 1.0);
    } else if (ty == 5.0) {
      wh = select(1.02, 0.7, cycle(i, 3.0) == 0.0);
    } else if (ty == 6.0) {
      wh = select(0.7, 1.0, cycle(i, 2.0) < 1.0);
      hh = 1.55;
    } else {
      wh = select(0.68, 0.98, cycle(i, 3.0) == 1.0);
    }
    if (bl(i) && j > 0.0) {
      dr = true;
      wh = 0.66;
      xo = 0.36;
    }
  }
}

#include "./facade/other-buildings.wgsl"

fn winK(i: f32, j: f32, r: f32) {
  let en = (i32(vF.x) & 128) != 0;
  let m = floor(nb * 0.5);
  if (st == 4.0 && k_ == 1.0) {
    let s = floor(i / 5.0);
    let q = h2(vec2f(s + ehs * 31.0, sd * 7.0));
    kind = -1;
    if ((en || (street && L > 40.0)) && abs(i - m) < 1.5) {
      kind = 1;
      wh = bw * 0.5 - 0.03;
      sy = -0.25;
      hh = min(fh - 1.7, 10.0);
    } else if ((en || street || q > 0.75) && q > 0.3) {
      kind = 1;
      wh = bw * 0.47;
      sy = 0.2;
      hh = 2.35;
    } else if (!street && !en && r < 0.14 && bw > 4.0) {
      kind = 2;
      wh = 1.7;
      sy = -0.25;
      hh = 3.5;
    }
  } else if (st == 4.0 && k_ == 2.0) {
    wh = bw * 0.5 - 0.02;
    sy = 0.9;
    hh = fh - 0.92;
    if (sd > 0.75) {
      wh = bw * select(0.37, 0.24, r < 0.45);
      sy = 0.35;
      hh = fh - 0.7;
    }
    if (j == 0.0 && vD.y < 1.0 && (street || en)) {
      kind = 1;
      wh = bw * 0.5 - 0.04;
      sy = -0.2;
      hh = fh - 0.4;
    } else if (nf > 6.0 && j == nf - 1.0) { kind = -1; }
  } else if (st == 4.0) {
    wh = bw * 0.42;
    sy = 0.9;
    hh = fh - 1.7;
    if (j == 0.0 && vD.y < 1.0) {
      if (street || en || ehs > 0.6) {
        kind = 1;
        wh = bw * 0.45;
        sy = 0.15;
        hh = 2.35;
      } else if (r < 0.12) {
        kind = 2;
        wh = 0.6;
        sy = -0.25;
        hh = 2.3;
      } else if (r < 0.6) { kind = -1; }
    }
  } else if (st == 5.0) {
    if (k_ == 7.0) {
      wh = bw * 0.5 - 0.03;
      sy = 0.0;
      hh = fh;
    } else if (k_ == 2.0) {
      kind = -1;
      if (en && cycle(i, 3.0) < 2.0) {
        kind = 2;
        wh = 1.6;
        sy = -0.3;
        hh = 3.6;
      } else if (ehs > 0.35) {
        kind = 0;
        wh = bw * 0.5;
        sy = fh - 2.6;
        hh = 1.3;
      }
    } else {
      wh = select(bw * 0.5 - 0.13, bw * 0.34, k_ == 1.0);
      sy = 1.4;
      hh = select(fh - 2.5, fh * 0.55, k_ == 1.0);
      if (j == 0.0 && vD.y < 1.0 && select(r < 0.04, cycle(i + floor(sd * 5.0), 5.0) == 2.0, en)) {
        kind = 2;
        wh = min(1.9, bw * 0.42);
        sy = -0.3;
        hh = min(4.1, fh - 0.8);
      }
    }
  } else if (st == 7.0) {
    kind = 2;
    if (k_ == 1.0) {
      wh = min(1.3, bw * 0.42);
      sy = 0.02;
      hh = min(2.25, H - 0.7);
    } else if (k_ == 2.0) {
      wh = 0.55;
      sy = 0.12;
      hh = 2.1;
      if (cycle(i, 2.0) == 1.0) {
        sy = H - 1.25;
        hh = 0.5;
        wh = 0.5;
      }
    } else if (k_ == 3.0) {
      kind = 1;
      wh = bw * 0.44;
      sy = 0.85;
      hh = H - 1.75;
    } else {
      kind = 0;
      wh = bw * 0.5 - 0.03;
      sy = 0.0;
      hh = fh;
    }
  } else {
    wh = min(0.62, bw * 0.28);
    sy = 0.75;
    hh = 1.4;
    if (en && j == 0.0 && vD.y < 1.0 && i == m) {
      kind = 2;
      wh = 0.52;
      sy = -0.45;
      hh = 2.5;
    } else if (r < 0.12 && L < 9.0) { kind = -1; }
  }
}

fn win(i: f32, j: f32) {
  kind = 0;
  arched = false;
  dr = false;
  xo = 0.0;
  let r = h2(vec2f(i + ehs * 71.0, j + sd * 131.0));
  if (j < 0.0 || j >= nf || i < 0.0 || i >= nb) {
    kind = -1;
    hh = 0.0;
    sy = 0.0;
    wh = 0.0;
  } else if (ty > 0.5) {
    home(i, j);
  } else if (k_ > 0.0) {
    winK(i, j, r);
  } else {
    if (old) {
      var w = select(wk, 0.85, st == 6.0);
      if (rz && abs(i - nb * 0.5 + 0.5) < 1.6) { w *= 1.12; }
      wh = min(w, bw * 0.3);
      sy = 0.72;
      hh = fh * hk;
      if (j == 1.0) {
        hh = fh * 0.66;
        arched = rz && w > wk && st == 0.0;
      }
      if (j == nf - 1.0 && nf > 3.0) { hh = fh * 0.5; }
      if (j == 0.0 && vD.y < 1.0) {
        sy = 1.0;
        hh = fh * 0.52;
        arched = sd > 0.6;
        if (shop) {
          if (h2(vec2f(floor(i / 3.0), sd * 77.0)) < 0.8) {
            kind = 1;
            wh = bw * 0.36;
            sy = 0.45;
            hh = fh * 0.68;
            arched = sd > 0.72;
          }
        }
        var isSo = street;
        if (isSo) {
          var chosen: bool;
          if (nb > 5.5) {
            chosen = cycle(i + floor(sd * 6.0), 6.0) == 3.0;
          } else {
            chosen = nb > 2.5 && h2(vec2f(i, sd * 31.0)) < 0.12;
          }
          isSo = chosen;
        }
        if (isSo) {
          kind = 2;
          wh = 0.85;
          sy = -0.5;
          hh = 3.2;
          arched = sd > 0.45;
        }
      }
      if (!street && st != 6.0 && j == 0.0 && vD.y < 1.0 && nb > 2.5 && ehs < 0.62 && i == floor(ehs * 1.6 * nb)) {
        kind = 2;
        wh = 0.62;
        sy = -0.55;
        hh = 2.6;
        arched = false;
      }
      if (st == 6.0) {
        arched = j == 0.0 || sd > 0.5;
        hh = fh * 0.6;
      }
      if (arc && street) {
        kind = 1;
        arched = true;
        wh = bw * 0.33;
        sy = select(0.35, 0.0, j == 0.0);
        hh = fh * select(0.74, 0.84, j == 0.0);
      }
    } else if (st == 2.0) {
      wh = select(0.72, 0.95, cycle(i, 3.0) == 1.0);
      sy = 0.85;
      hh = 1.45;
      if (cycle(i + floor(sd * 3.0), 4.0) == 1.0 && j > 0.0) {
        kind = 3;
        wh = bw * 0.47;
        sy = 0.06;
        hh = fh - 0.22;
      }
      if (j == 0.0 && (i32(vF.x) & 128) != 0) {
        let m = cycle(i, 6.0);
        if (m == 2.0 && nb - i > 1.0) {
          kind = 2;
          wh = 0.72;
          sy = -0.6;
          hh = 2.75;
        }
      } else if (j < nf - 0.5 && j > 0.0 && (i32(vF.x) & 128) != 0 && cycle(i, 6.0) == 2.0 && nb - i > 1.0) {
        kind = 0;
        sy = 1.6;
        hh = 0.75;
        wh = 0.8;
      }
    } else if (st == 3.0) {
      wh = bw * 0.36;
      sy = 0.6;
      hh = 1.85;
      if (cycle(i + floor(sd * 4.0), 3.0) == 1.0) {
        kind = 3;
        wh = bw * 0.47;
        sy = 0.05;
        hh = fh - 0.15;
      }
      if (j == 0.0) {
        kind = 1;
        wh = bw * 0.42;
        sy = 0.2;
        hh = fh * 0.8;
      }
    } else if (st == 4.0) {
      wh = bw * 0.47;
      sy = 0.55;
      hh = fh - 0.8;
      if (j == 0.0) {
        sy = 0.1;
        hh = fh - 0.4;
        kind = 1;
      }
    } else if (st == 5.0) {
      wh = bw * 0.34;
      sy = 1.4;
      hh = fh * 0.55;
      if (r < 0.12 && j == 0.0) {
        kind = 2;
        wh = 1.6;
        sy = -0.4;
        hh = 3.4;
      }
    } else if (st == 7.0) {
      kind = -1;
      if (j == 0.0 && bw > 2.4 && L > 2.5 && r < 0.7) {
        kind = 2;
        wh = 1.15;
        sy = -0.5;
        hh = 2.6;
      }
    } else if (st == 8.0) {
      let m = cycle(i, 6.0);
      let en = (i32(vF.x) & 128) != 0;
      if (nf < 4.0) {
        wh = min(1.05, bw * 0.35);
        sy = 0.8;
        hh = min(1.75, fh - 1.0);
      } else {
        wh = select(0.66, 0.88, m == 1.0 || m == 3.0);
        sy = 0.85;
        hh = 1.45;
        if (j > 0.0 && (m == 4.0 || m == 0.0) && sd < 0.75) {
          kind = 3;
          wh = bw * 0.45;
          sy = 0.06;
          hh = fh - 0.24;
        }
      }
      if (en && m == 2.0 && nb - i > 1.0) {
        if (j == 0.0) {
          kind = 2;
          wh = 0.72;
          sy = -0.6;
          hh = 2.75;
        } else if (j < nf - 0.5) {
          kind = 0;
          wh = 0.75;
          sy = 1.5;
          hh = 0.95;
        }
      }
    } else {
      wh = min(0.65, bw * 0.26);
      sy = 0.9;
      hh = 1.4;
      if (j == 0.0 && select(r < 0.07, cycle(i + floor(sd * 8.0), 8.0) == 3.0, street && nb > 7.5)) {
        kind = 2;
        wh = 0.6;
        sy = -0.4;
        hh = 2.5;
      }
    }
    if (kind == 0 && old && !street && r < 0.05) { kind = -1; }
    if (bT.x + bT.y > 0.0 && j > 0.0) {
      let x = (i + 0.5) * bw;
      if (x - wh < bT.x || x + wh > L - bT.y) { kind = -1; }
    }
  }
}

fn wd(c: vec2f) -> f32 {
  let t = sy + hh;
  if (kind < 0) { return 9.0; }
  if (arched && c.y > t - wh) { return length(vec2f(c.x, c.y - t + wh)) - wh; }
  var d = max(abs(c.x) - wh, max(sy - c.y, c.y - t));
  if (dr) { d = min(d, max(abs(c.x + wh + 0.36) - 0.36, max(0.08 - c.y, c.y - t))); }
  return d;
}

// половина ширины полосы под окном башни; экраны лоджий; краска балконов
fn wh_(i: f32) -> f32 {
  return select(0.74, 1.04, cycle(i, 2.0) < 1.0);
}

fn hpw() -> vec3f {
  let a = fract(sd * 11.3);
  if (ty == 5.0) {
    if (a < 0.25) { return vec3f(0.2, 0.29, 0.4); }
    if (a < 0.45) { return vec3f(0.42, 0.22, 0.13); }
    if (a < 0.65) { return vec3f(0.47, 0.36, 0.17); }
    return select(vec3f(0.55, 0.54, 0.5), vec3f(0.23, 0.31, 0.24), a < 0.8);
  }
  if (ty == 7.0 && v7 > 0.0) {
    let r = fract(sd * 5.0);
    let q = fract(r * 7.3);
    let h = h2(vec2f(ii * 3.0 + ehs * 41.0, jj + r * 77.0));
    let w = vec3f(0.55, 0.55, 0.52);
    if (v7 == 3.0) {
      if (h < 0.86) { return mix(vec3f(0.33, 0.42, 0.41), vec3f(0.5, 0.52, 0.53), step(0.5, q)); }
      if (q < 0.35) { return vec3f(0.62, 0.2, 0.04); }
      return select(w, vec3f(0.5, 0.07, 0.05), q < 0.7);
    }
    if (q < 0.22) {
      if (h < 0.45) { return vec3f(0.05, 0.15, 0.42); }
      return select(w, vec3f(0.62, 0.42, 0.06), h < 0.7);
    }
    if (q < 0.42) {
      if (h < 0.5) { return vec3f(0.14, 0.34, 0.09); }
      return select(w, vec3f(0.38, 0.5, 0.1), h < 0.75);
    }
    if (q < 0.64) {
      if (h < 0.4) { return vec3f(0.66, 0.22, 0.04); }
      return select(w, vec3f(0.25, 0.26, 0.27), h < 0.6);
    }
    if (q < 0.82) {
      if (h < 0.5) { return vec3f(0.38, 0.07, 0.05); }
      return select(w, vec3f(0.55, 0.45, 0.3), h < 0.7);
    }
    return select(w, vec3f(0.2, 0.3, 0.42), h < 0.6);
  }
  if (ty == 7.0) {
    if (a < 0.4) { return vec3f(0.1, 0.12, 0.14); }
    return select(vec3f(0.24, 0.16, 0.12), vec3f(0.5, 0.51, 0.52), a < 0.7);
  }
  if (a < 0.5) { return vec3f(0.56, 0.55, 0.51); }
  return select(vec3f(0.5, 0.42, 0.3), vec3f(0.36, 0.42, 0.46), a < 0.75);
}

var<private> deco: bool;
var<private> pil: bool;
var<private> ped: bool;
var<private> gj: f32;
var<private> or_: f32;
var<private> tr_: f32;
var<private> trm: vec3f;

fn acc(h: f32) -> vec3f {
  var chosen: vec3f;
  if (h < 0.25) {
    chosen = vec3f(0.62, 0.24, 0.2);
  } else if (h < 0.45) {
    chosen = vec3f(0.24, 0.35, 0.5);
  } else if (h < 0.6) {
    chosen = vec3f(0.27, 0.44, 0.34);
  } else if (h < 0.8) {
    chosen = vec3f(0.8, 0.54, 0.26);
  } else {
    chosen = vec3f(0.26, 0.27, 0.3);
  }
  return lin(chosen);
}

// облицовка нежилых домов: кассеты, профлист, фриз с вывесками, доска; e — свет вывески, r — блеск
fn matK(w: ptr<function, vec3f>, e: ptr<function, vec3f>, r: ptr<function, f32>, p: vec2f, c: vec2f, px: f32, d: f32) {
  let f = smoothstep(0.12, 0.03, px);
  let gnd = step(vD.y, 1.0);
  let y = H - p.y;
  if (st == 4.0) {
    var J = 0.0;
    if (k_ == 1.0) {
      let s = floor(ii / 5.0);
      let q = h2(vec2f(s + ehs * 31.0, sd * 7.0));
      let fr = step(2.9, p.y) * step(p.y, 3.85) * gnd;
      let g = vec2f(p.x / bw * 2.0, p.y / 1.15);
      J = min(abs(fract(g.x) - 0.5) * -1.0 + 0.5, 1.0) * bw * 0.5;
      J = min(J, min(fract(g.y), 1.0 - fract(g.y)) * 1.15);
      (*w) *= 0.94 + 0.1 * h2(floor(g) + sd * 9.0);
      if (q > 0.82 && p.y > 3.85) { (*w) = mix((*w), acc(rs_), 0.6); }
      (*w) *= 1.0 - 0.4 * smoothstep(0.025 + px * 0.5, 0.01, J) * f;
      let en = (i32(vF.x) & 128) != 0;
      let m = abs(ii - floor(nb * 0.5)) < 1.5;
      if (fr > 0.0 && (en || street || q > 0.75) && q > 0.3 && !(m && (en || (street && L > 40.0)))) {
        (*w) = mix(acc(fract(rs_ + s * 0.37)), vec3f(0.75), step(0.6, fract(q * 9.0)));
        (*e) = (*w) * uNight * 0.5;
      }
      if ((en || (street && L > 40.0)) && m && d > 0.0 && p.y > bs + hh - 0.1 && y > 0.35) {
        (*w) = acc(rs_);
        (*e) = (*w) * uNight * 0.8;
      }
    } else if (k_ == 2.0) {
      if (nf > 6.0 && jj == nf - 1.0) {
        (*w) = vec3f(0.05, 0.055, 0.06) * mix(1.0, 0.55 + 0.9 * step(0.5, fract(c.y * 4.0)), f);
      } else if (sd < 0.45) {
        (*r) = select(0.1, 0.42, jj < nf);
        (*w) *= 0.5;
      } else if (sd < 0.75) {
        J = min(fract(p.x / bw), 1.0 - fract(p.x / bw)) * bw;
        (*w) *= 1.0 - 0.3 * smoothstep(0.02 + px * 0.5, 0.008, J) * f;
      }
    } else if (p.y > 2.75 && p.y < 3.7 && gnd > 0.0 && (street || (i32(vF.x) & 128) != 0 || ehs > 0.6)) {
      let s = floor(ii / 2.0);
      (*w) = mix(acc(fract(rs_ + s * 0.37)), vec3f(0.7), step(0.7, h2(vec2f(s, sd * 9.0))));
      (*e) = (*w) * uNight * 0.45;
    } else {
      let g = vec2f(p.x / 1.2, p.y / 2.4);
      J = min(min(fract(g.x), 1.0 - fract(g.x)) * 1.2, min(fract(g.y), 1.0 - fract(g.y)) * 2.4);
      (*w) *= 1.0 - 0.22 * smoothstep(0.02 + px * 0.5, 0.006, J) * f * step(0.4, rs_);
    }
    if (y < 0.22) { (*w) = mix((*w) * 0.6, vec3f(0.12), 0.4); }
  } else if (st == 5.0 && k_ == 2.0) {
    (*w) *= 1.0 - 0.13 * (0.5 + 0.5 * cos(p.x * 25.0)) * smoothstep(0.09, 0.03, px);
    if (y < 1.1 || (p.y < 1.2 && gnd > 0.0)) { (*w) = mix((*w), acc(rs_) * 0.8, select(0.0, 0.9, y < 1.1)); }
    if (p.y < 0.45 && gnd > 0.0) { (*w) = vec3f(0.2, 0.195, 0.19); }
  } else if (st == 5.0 && k_ == 7.0) {
    (*w) = vec3f(0.4);
  } else if (st == 7.0) {
    if (k_ == 1.0) {
      if (y < 0.16) {
        (*w) = vec3f(0.13, 0.13, 0.135);
      } else {
        (*w) *= 1.0 - 0.35 * smoothstep(0.06, 0.02, min(fract(p.x / bw), 1.0 - fract(p.x / bw)) * bw) * f * step(0.55, rs_);
      }
    } else if (k_ == 2.0 && d > 0.0 && d < 0.05) {
      (*w) *= 0.6;
    } else if (k_ == 3.0 && y < 0.6) {
      (*w) = acc(rs_);
      (*e) = (*w) * uNight * 0.4;
    } else if (k_ == 6.0) {
      (*w) *= select(1.0, 0.7, y < 0.12 && H > 0.6);
      if (H > 0.6) { (*e) = (*w) * uNight * 0.9; }
    } else if (k_ == 5.0) { (*w) = vec3f(0.5); }
  } else if (st == 9.0) {
    if (k_ == 1.0) {
      (*w) *= 1.0 - 0.4 * smoothstep(0.022 + px * 0.5, 0.004, fract(p.y / 0.16) * 0.16) * smoothstep(0.06, 0.015, px);
    }
    if (kind == 0 && d > 0.0 && d < 0.12) {
      (*w) = mix((*w), select((*w) * 1.25, vec3f(0.66, 0.65, 0.6), k_ == 1.0), smoothstep(0.09, 0.04, px));
    }
    if (p.y < bs && gnd > 0.0) {
      (*w) = lin(vec3f(0.4, 0.38, 0.37)) * (0.75 + 0.4 * h2(floor(p * vec2f(2.6, 5.0))));
    }
  }
}

// плитка лепнины k из uFa (facade.js), u 0..1, высота в метрах
uniform uFa: texture_2d<f32>;
var<private> lo_ = 0.0;

// рельеф стены в метрах; окно клетки уже посчитано win(i,j)
fn rel(p: vec2f, c_in: vec2f, i: f32, j: f32) -> f32 {
  var c = c_in;
  var r = 0.0;
  let v = p.y - bs;
  let ax = abs(c.x);
  c.x -= xo;
  let d = wd(c);
  let t = sy + hh;
  let x = abs(c.x);
  let gd = step(vD.y, 1.0);
  if (p.y < bs) {
    if (st == 8.0) {
      r = 0.05;
    } else if (old) {
      r = 0.1 - 0.05 * smoothstep(0.09, 0.0, bs - p.y);
    } else {
      r = 0.08;
    }
  }
  if (old && street) {
    let W = wh + fw_;
    let y = c.y - t;
    var k = -1.0;
    var u = vec2f(c.x / W * 0.37 + 0.5, y);
    // руст: лента, блоки с фаской или «бриллиант»
    if ((j == 0.0 || (st == 1.0 && j == 1.0 && nf > 3.0)) && vD.y < 1.0 && p.y > bs) {
      let a = fract(v / 0.46);
      let b = fract(p.x / 0.92 + 0.5 * cycle(floor(v / 0.46), 2.0));
      var m = min(a, 1.0 - a) * 0.46;
      if (gj > 0.35) { m = min(m, min(b, 1.0 - b) * 0.92); }
      if (gj > 0.8 && d > 0.25) {
        r = 0.012 + 0.17 * min(m, 0.2);
      } else {
        r = 0.032 * smoothstep(0.008, 0.026, m);
      }
      if (kind >= 0 && y > 0.0 && y < 0.6 && x < select(W * 1.3, 0.22, arched)) { k = 14.0; }
    }
    // наличник двумя полками
    if (d > 0.0 && d < fw_ && kind < 2 && (kind == 0 || arched || y < 0.0)) {
      r = max(r, 0.045 + 0.03 * smoothstep(fw_ * 0.62, fw_ * 0.55, d));
    }
    if (deco && j > 0.0 && j < nf && kind == 0) {
      let m = cycle(j + floor(or_ * 3.0), 3.0);
      let g = bw * 0.5 - x;
      let K = min(bw * 0.5 - W - 0.04, 0.42);
      let be = j == 1.0 && nf > 2.0;
      if (y > 0.0) {
        if (be) {
          if (ped) {
            k = 0.0;
          } else if (or_ < 0.45) {
            k = 1.0;
          } else {
            k = 2.0;
          }
        } else if (j < nf - 1.0 || nf < 4.0) {
          if (m < 1.0) {
            k = 7.0;
          } else if (or_ < 0.35) {
            k = 3.0;
          } else if (or_ < 0.65) {
            k = 4.0;
          } else {
            k = 5.0;
          }
        } else if (or_ > 0.55) {
          k = 6.0;
        } else {
          k = 5.0;
        }
      } else if (c.y < sy - 0.1) {
        if (be) {
          if (or_ > 0.5) {
            k = 8.0;
          } else {
            k = 9.0;
          }
        } else if (m < 1.0) {
          k = 10.0;
        } else {
          k = 9.0;
        }
        u.y = (c.y - 0.08) / (sy - 0.18);
      }
      if (be && !pil && K > 0.2 && x > W + 0.15 && y < 0.4) {
        if (or_ < 0.3) {
          k = 11.0;
        } else if (or_ > 0.72) {
          k = 12.0;
        } else {
          k = -1.0;
        }
        u = vec2f(-sign(c.x) * g / K * 0.5 + 0.5, (y + 0.35) / K * 0.5 + 0.5);
      }
      if ((x > W * 1.35 && k < 11.0) || u.y < 0.0 || u.y > 1.0) { k = -1.0; }
      if (c.y < sy && c.y > sy - 0.1 && x < W + 0.07) { r = 0.13; }
    }
    let z = abs(p.x - L * 0.5) / bw;
    if (rz && j > 0.0 && z < 1.5) { r += 0.06; }
    if (j > 0.0 && c.y > 0.0 && c.y < 0.2 && (j == 1.0 || select(j == 2.0, j == nf - 1.0 && nf > 3.0, bs_ > 0.45))) {
      r = max(r, 0.06 + 0.05 * step(0.06, c.y) + 0.04 * step(0.13, c.y));
    }
    if (quo && j > 0.0) {
      let e = min(p.x, L - p.x);
      let q = v / 0.42;
      if (e < 0.5 + 0.26 * cycle(floor(q), 2.0) && fract(q) > 0.1) { r = max(r, 0.052); }
    }
    if (pil && j > 0.0 && (!rz || z < 1.6)) {
      let g = bw * 0.5 - x;
      let q = H - 1.0 - p.y;
      if (g < 0.27) {
        r = max(r, 0.13 - 0.03 * step(abs(fract(g / 0.108 + 0.5) - 0.5), 0.3) * step(g, 0.22) * step(0.4, v - fh));
      }
      if (v - fh < 0.35 && g < 0.36) { r = 0.17; }
      if (g < 0.42 && q > 0.0 && q < 0.72) {
        k = 13.0;
        u = vec2f(-sign(c.x) * g * 1.15 + 0.5, 1.0 - q / 0.72);
      }
    }
    if (k > -1.0) {
      u = clamp(u, vec2f(0.01), vec2f(0.99));
      let h = textureSampleLevel(uFa, uFaSampler, (vec2f(cycle(k, 4.0), floor(k * 0.25)) + u) * vec2f(0.25, 1.0 / 12.0), lo_).r * 0.35
        - 0.05;
      r = select(max(r, h), h, k == 8.0);
    }
  } else if (old && kind == 0 && !street) {
    if (c.y < sy && c.y > sy - 0.08 && x < wh + 0.08) { r = 0.06; }
  }
  let q = L - 0.45 - p.x;
  if (abs(q) < 0.075 && L > 6.0 && old) { r = max(r, 0.09 + 0.05 * sqrt(max(0.0, 1.0 - q * q / 0.0057))); }
  if (st == 8.0 || st == 5.0) {
    if (kind == 0 && c.y < sy && c.y > sy - 0.11 && x < wh + 0.09) { r = 0.075; }
    if (kind == 0 && st == 8.0 && c.y > t && c.y < t + 0.2 && x < wh + 0.14) { r = 0.035; }
    if (H - p.y < 0.42) {
      r = select(0.07, 0.13, H - p.y < 0.2);
    } else if (st == 5.0 && x > bw * 0.5 - 0.24) {
      r = 0.11;
    } else if (st == 8.0 && sd > 0.45 && j > 0.0 && c.y > 0.0 && c.y < 0.2 && j < nf) { r = max(r, 0.045); }
  }
  if (st == 2.0 && !bay && p.y > bs) {
    let a = bw * 0.5 - ax;
    let b = min(c.y, fh - c.y);
    if (min(a, b) < 0.025) { r = -0.03; }
    if (ty > 0.0 && ty < 3.0 && H - p.y < 0.25) { r = 0.1; }
  }
  return r;
}

// след прямоугольника со сглаживанием
fn bx(q_in: vec2f, h: vec2f, px: f32) -> f32 {
  var q = q_in;
  q = h - abs(q);
  return clamp(q.x / px + 0.5, 0.0, 1.0) * clamp(q.y / px + 0.5, 0.0, 1.0);
}

// отражение: небо с облаками, а ниже крыш — дома напротив, освещённые с другой стороны
#if defined(FAST) || defined(LITE)
// лёгкая графика: дома в стекле без окон, небо одно на всё окно
fn oppo(p: vec2f, r: vec3f, N: vec3f, T: vec3f, k: vec3f) -> vec3f {
  var D: f32;
  if (old) {
    if (street) {
      D = 19.0;
    } else {
      D = 9.0;
    }
  } else {
    D = 38.0;
  }
  let rn = max(dot(r, N), 0.07);
  let o = vec2f(p.x - dot(r, T) / rn * D, vP.y + r.y / rn * D);
  let i = floor(o.x / 21.0 + sd * 7.0);
  let h = h1(i + sd * 31.0);
  var top: f32;
  if (old) {
    top = select(15.0, 13.0, street) + 7.0 * h;
  } else {
    top = 7.0 + 16.0 * step(0.5, h) * h;
  }
  let e = abs(fract(o / vec2f(2.7, 3.6)) - vec2f(0.5, 0.48));
  let w = select(vec3f(0.4, 0.34, 0.24), mix(vec3f(0.55, 0.45, 0.3), vec3f(0.42, 0.4, 0.36), h), street) * mix(
    0.55,
    1.0,
    smoothstep(0.2, 0.31, max(e.x * 1.3, e.y))
  );
  return mix(
    k,
    w * (uAmbT * 0.75 + uSunC * max(-dot(N, uSun), 0.0) * 0.6 + uNight * vec3f(0.1, 0.06, 0.03)),
    smoothstep(top + 0.3, top - 0.3, o.y)
  );
}

#else

fn oppo(p: vec2f, r: vec3f, N: vec3f, T: vec3f, kk: vec3f) -> vec3f {
  var k = env(r);
  if (r.y > 0.03) {
    let u = r.xz / (r.y + 0.12) * 0.9 + uTime * 0.004;
    let c = textureSampleLevel(uMt, uMtSampler, u * 0.13, 13, 2.0).r;
    k = mix(k, (uAmbT * 0.9 + uSunC * 0.22) * mix(0.55, 1.0, c), smoothstep(0.48, 0.66, c) * 0.85 * smoothstep(0.03, 0.2, r.y));
  }
  var D: f32;
  if (old) {
    if (street) {
      D = 19.0;
    } else {
      D = 9.0;
    }
  } else {
    D = 38.0;
  }
  let rn = max(dot(r, N), 0.07);
  let o = vec2f(p.x - dot(r, T) / rn * D, vP.y + r.y / rn * D);
  let i = floor(o.x / 21.0 + sd * 7.0);
  let h = h1(i + sd * 31.0);
  let g = fract(h * 7.7);
  var top: f32;
  if (old) {
    top = select(15.0, 13.0, street) + 7.0 * h;
  } else {
    top = 7.0 + 16.0 * step(0.5, h) * h;
  }
  let u = fract(o.x / 21.0 + sd * 7.0) * 21.0;
  top += step(abs(u - 4.0 - 12.0 * g), 0.7) * 1.6;
  var w: vec3f;
  if (old) {
    if (street) {
      w = mix(
        mix(vec3f(0.62, 0.46, 0.2), vec3f(0.6, 0.56, 0.47), step(0.3, h)),
        mix(vec3f(0.5, 0.3, 0.22), vec3f(0.36, 0.45, 0.4), step(0.8, h)),
        step(0.6, h)
      );
    } else {
      w = vec3f(0.47, 0.38, 0.23) * (0.8 + 0.4 * g);
    }
  } else {
    w = mix(vec3f(0.05, 0.085, 0.03), vec3f(0.45, 0.43, 0.4), step(0.5, h));
  }
  let e = abs(fract(o / vec2f(2.7, 3.6)) - vec2f(0.5, 0.48));
  let a = max(e.x * 1.3, e.y);
  var wi = smoothstep(0.2, 0.31, a);
  let id = h2(floor(o / vec2f(2.7, 3.6)) + i);
  if (!old && h < 0.5) { wi = 1.0; }
  w *= mix(0.55, 1.0, wi) * (1.0 - 0.45 * step(fract((o.y - 0.6) / 3.6), 0.05));
  w *= uAmbT * 0.75
    + uSunC * max(-dot(N, uSun), 0.0) * 0.62 * smoothstep(-1.0, select(16.0, 7.0, street), o.y)
    + uNight * vec3f(1.0, 0.6, 0.3) * 0.1 * smoothstep(12.0, 0.0, o.y);
  w += vec3f(1.0, 0.6, 0.25) * uNight * 0.5 * (1.0 - wi) * step(id, uLit * 0.5);
  if (o.y < 0.0) { w = uAmbT * 0.1 + uNight * vec3f(0.1, 0.06, 0.03); }
  return mix(k, w, smoothstep(top + 0.5, top - 0.5, o.y));
}

#endif
#ifndef LITE
// комната-ящик: стены, пол, мебель, люстра, люди. q — точка на стекле, on — яркость света, tv — мерцание экрана.
// sg>0 — магазин: один зал на три окна, xw — где это окно от его середины; что продают, решает sg (плитки 8–15 в uFa и витрина к
// ним)
fn room(q: vec2f, Vt: vec3f, id: f32, on: f32, wc: vec3f, tv: f32, day: vec3f, px: f32, sg: f32, xw: f32, y0_: f32) -> vec3f {
  let mg = sg > 0.0;
  let ty_ = floor(sg * 8.0);
  let lr = clamp(log2(px / 0.02), 0.0, 3.0);
  let W = select(bw * 0.5 + 1.3 * fract(id * 5.3), bw * 1.5, mg);
  let H_ = fh - 0.3;
  let D = select(3.0 + 2.6 * fract(id * 9.7), 5.2, mg);
  let d = vec3f(-Vt.x, -Vt.y, max(Vt.z, 0.05));
  var b = vec3f(q, 0);
  b.x += select((fract(id * 19.0) - 0.5) * (W * 2.0 - bw) * 0.9, xw, mg);
  let v = 1.0 / (abs(d) + 1.0e-4);
  let tx = (W - b.x * sign(d.x)) * v.x;
  let yy = select(b.y, H_ - b.y, d.y > 0.0) * v.y;
  let tz = D * v.z;
  let t = min(min(tx, yy), tz);
  var lit_ = uNight * on;
  let h = b + d * t;
  var a: vec3f;
  if (mg) {
    a = lin(mix(vec3f(0.82, 0.76, 0.66), 0.55 + 0.3 * cos(6.28 * (sg * 3.0 + vec3f(0, 0.12, 0.25))), 0.42));
  } else {
    a = lin(mix(
      vec3f(0.72, 0.66, 0.54),
      vec3f(0.35 + 0.45 * fract(id * 37.0), 0.4 + 0.35 * fract(id * 53.0), 0.35 + 0.4 * fract(id * 71.0)),
      0.6
    ));
  }
  var c: vec3f;
  let u = select(vec2f(h.z / D, h.y / H_), vec2f(h.x / W * 0.5 + 0.5, h.y / H_), t == tz);
  var n: f32;
  if (mg) {
    n = ty_ + 4.0 * step(t, tz - 0.001) * step(0.5, fract(sg * 37.0));
  } else {
    n = floor(fract(id * select(171.0, 113.0, t == tz)) * 8.0);
  }
  if (mg) { n = cycle(n, 8.0); }
  var z = textureSampleLevel(
    uFa,
    uFaSampler,
    (vec2f(cycle(n, 4.0), floor(n * 0.25) + select(4.0, 8.0, mg)) + clamp(u, vec2f(0.01), vec2f(0.99))) * vec2f(0.25, 1.0 / 12.0),
    lr
  );
  if (t == yy) {
    if (d.y > 0.0) {
      a = vec3f(0.7, 0.68, 0.64);
    } else {
      a = select(vec3f(0.2, 0.11, 0.055), mix(vec3f(0.3, 0.29, 0.27), vec3f(0.24, 0.13, 0.07), step(0.5, fract(sg * 13.0))), mg) * (0.8
        + 0.4 * step(0.5, fract(h.x * 3.0 + 0.5 * floor(h.z * 1.3))));
    }
  } else {
    a = mix(select(a, vec3f(0.6, 0.58, 0.54), u.y > 0.965 || u.y < 0.03), z.rgb * z.rgb, z.a);
  }
  // свет рядами под потолком, на полу его отражение
  if (mg) {
    let L = mix(0.34, 2.6, uNight) * on;
    let m = (fract(h.xz / vec2f(1.3, 1.5)) - 0.5) * 1.4;
    let l = length(m);
    c = a * (wc * L * (1.05 - 0.09 * h.z) * select(0.75 + 0.25 * u.y, 0.7, t == yy) + day * 0.6 * exp(-h.z * 0.6));
    if (t == yy) {
      var chosen: f32;
      if (d.y > 0.0) {
        chosen = 3.4 * smoothstep(0.17 + px, 0.13 - px, l);
      } else {
        chosen = 0.22 * smoothstep(0.45, 0.0, l);
      }
      c += wc * L * chosen;
    }
    lit_ = L;
  } else {
    let l = vec3f(0, H_ - 0.85, D * 0.45);
    let e = h - l;
    c = a * (wc * lit_ * (1.9 / (0.55 + dot(e, e) * 0.38) + 0.1)
      + day * 0.55 * exp(-h.z * 0.75) * select(1.0, 1.6, t == yy && d.y < 0.0)
      + uNight * tv * vec3f(0.16, 0.3, 0.62) * 1.5 / (1.0
      + 0.25 * dot(h - vec3f(W * 0.6, 1.0, 0.6), h - vec3f(W * 0.6, 1.0, 0.6))));
    // люстра висит посередине
    let s = l.z * v.z;
    if (s < t) {
      let k = b.xy + d.xy * s - l.xy;
      let y = select(max(abs(k.x) - 0.12, abs(k.y) - 0.07) + 0.12, length(k * vec2f(0.75, 1.5)), fract(id * 23.0) < 0.5);
      c += wc * lit_ * (3.2 * smoothstep(0.2 + px * 0.4, 0.14 - px * 0.2, y) + 0.3 * exp(-dot(k, k) * 5.0));
      c = mix(
        c,
        vec3f(0.02),
        max(step(on, 0.1) * step(y, 0.17), step(abs(k.x), 0.012 + px * 0.4) * step(0.0, k.y) * 0.8) * smoothstep(0.12, 0.03, px)
      );
    }
  }
  // плоские фигуры от дальней к ближней: мебель зала, человек (или ёлка, фикус, торшер), выкладка на витрине либо подоконник
  for (var i = select(1, 0, mg); i < 3; i++) {
    var chosen2: f32;
    if (i == 0) {
      chosen2 = 61.7;
    } else if (i == 1) {
      chosen2 = 41.3;
    } else {
      chosen2 = 61.3;
    }
    let r = fract(select(id, sg, mg && i < 2) * chosen2);
    var chosen3: f32;
    if (i == 0) {
      chosen3 = 3.1;
    } else if (i == 1) {
      if (mg) {
        chosen3 = 1.9;
      } else {
        chosen3 = 0.7 + 1.3 * fract(id * 3.1);
      }
    } else if (mg) {
      chosen3 = 0.5;
    } else {
      chosen3 = 0.16;
    }
    let s = chosen3 * v.z;
    var k: f32;
    if (i == 2) {
      if (mg) {
        k = 1.75;
      } else {
        k = 1.28;
      }
    } else {
      k = 1.9;
    }
    if (s < t && (mg || r < select(0.5, 0.42, i == 1))) {
      var m = select(q, b.xy, mg && i < 2) + d.xy * s;
      var chosen4: f32;
      if (i == 2) {
        chosen4 = 0.0;
      } else if (mg) {
        var chosen5: f32;
        if (i == 1) {
          chosen5 = 0.35 * sin(uTime * 0.17 + sg * 90.0);
        } else {
          chosen5 = 0.0;
        }
        chosen4 = (r - 0.5) * W * 1.3 + chosen5;
      } else {
        var chosen6: f32;
        if (r < 0.26) {
          chosen6 = 0.14 * sin(uTime * 0.21 + id * 90.0);
        } else {
          chosen6 = 0.0;
        }
        chosen4 = (fract(id * 71.0) - 0.5) * 1.2 + chosen6;
      }
      m.x -= chosen4;
      if (i == 2) { m.y -= y0_; }
      m = m / k + vec2f(0.5, 0);
      if (max(abs(m.x - 0.5), abs(m.y - 0.5)) < 0.49) {
        var g: f32;
        if (mg) {
          if (i == 1) {
            g = floor(r * 4.99);
          } else {
            g = ty_;
          }
        } else {
          g = floor(r * select(16.0, 19.0, i == 1));
        }
        var chosen7: f32;
        if (mg && i != 1) {
          if (i == 0) {
            chosen7 = 11.0;
          } else {
            chosen7 = 10.0;
          }
        } else {
          chosen7 = 5.0 + f32(i);
        }
        z = textureSampleLevel(uFa, uFaSampler, (vec2f(g, chosen7) + m) * vec2f(0.125, 1.0 / 12.0), lr);
        var chosen8: vec3f;
        if (mg) {
          chosen8 = wc * lit_ * select(0.85, 1.15, i == 2) + day * select(0.4, 0.9, i == 2);
        } else {
          var chosen9: f32;
          if (i == 2) {
            chosen9 = 0.45;
          } else if (g > 4.5) {
            chosen9 = 1.3;
          } else {
            chosen9 = 0.55;
          }
          var chosen10: f32;
          if (i == 1 && g == 5.0) {
            chosen10 = 0.25;
          } else if (i == 2) {
            chosen10 = 0.1;
          } else {
            chosen10 = 0.0;
          }
          chosen8 = day * select(0.5, 1.1, i == 2) + uNight * (wc * on * chosen9 + tv * vec3f(0.1, 0.2, 0.4) + chosen10);
        }
        c = mix(c, z.rgb * z.rgb * chosen8, z.a);
      }
    }
  }
  return c;
}

#endif
// водостоки, кондиционеры, закрашенные надписи, теги, продухи в цоколе, строительная сетка
fn wear(w: ptr<function, vec3f>, p: vec2f, c: vec2f, px: f32, part: bool) {
  let gnd = step(vD.y, 1.0);
  let y = H - p.y;
  if (old && st != 6.0 && !part && L > 6.0) {
    let k = floor(p.x / bw + 0.5);
    var q: f32;
    if (abs(p.x - L + 0.45) < 0.3) {
      q = p.x - L + 0.45;
    } else if (cycle(k + floor(sd * 7.0), 6.0) == 0.0 && k > 1.0 && k < nb - 1.0) {
      q = p.x - k * bw;
    } else {
      q = 9.0;
    }
    let r = select(0.068, 0.15, y < 1.1 && y > 0.72);
    if (abs(q) < 0.4) {
      let a = clamp((r - abs(q)) / px + 0.5, 0.0, 1.0) * min(1.0, r * 2.0 / px) * step(0.28, p.y) * step(0.6, y);
      let z = clamp(q / r, -1.0, 1.0);
      (*w) *= 1.0 - 0.35 * smoothstep(0.2, 0.07, abs(q - 0.06)) * smoothstep(0.1, 0.03, px);
      var pc = select((*w) * 1.1, vec3f(0.33, 0.34, 0.35), fract(sd * 41.0) < 0.5);
      pc *= (0.45 + 0.75 * sqrt(1.0 - z * z * 0.96)) * select(1.0, 0.6, abs(fract(p.y / 1.9) - 0.5) > 0.485);
      if (uWinter > 0.0 && p.y < 0.75) { pc = mix(pc, vec3f(0.75, 0.82, 0.9), uWinter * 0.8); }
      (*w) = mix((*w), pc, a);
    }
  }
  if (px < 0.09) {
    let f = smoothstep(0.09, 0.05, px);
    if (jj > 0.0 && !nowin && bw > 2.2) {
      let k = floor(p.x / bw + 0.5);
      let a = h2(vec2f(k * 7.0 + ehs * 13.0, jj * 3.0 + sd * 77.0));
      var chosen: f32;
      if (street && old) {
        chosen = 0.018;
      } else if (st == 6.0) {
        chosen = 0.0;
      } else {
        chosen = 0.07;
      }
      if (a < chosen && k > 0.5 && k < nb - 0.5) {
        let z = vec2f(p.x - k * bw, c.y - sy - 0.1 - a * 4.0);
        let b = bx(z, vec2f(0.38, 0.27), px);
        let l = length(z - vec2f(0.1, 0.0));
        (*w) = mix(
          (*w) * (1.0 - 0.4 * bx(z + vec2f(0, 0.12), vec2f(0.42, 0.33), px * 4.0) * f),
          vec3f(0.62, 0.62, 0.6) * select(1.0, 0.45 + 0.25 * step(0.5, fract(l * 22.0)), l < 0.2),
          b * f
        );
      }
    }
    if (gnd > 0.0 && p.y < 2.6 && st != 6.0 && st != 11.0 && st != 9.0 && st != 4.0) {
      let g = floor(p.x / 2.3);
      let a = h2(vec2f(g + ehs * 37.0, sd * 53.0));
      let b = fract(a * 17.0);
      let q = fract(a * 131.0);
      var z = p - vec2f((g + 0.35 + 0.3 * b) * 2.3, 1.15 + q * 0.5);
      // закрашенные коммунальщиками пятна чуть другого тона
      if (a < select(0.4, 0.16, street)) {
        (*w) = mix(
          (*w),
          (*w) * mix(vec3f(0.72, 0.73, 0.75), vec3f(1.12, 1.08, 0.98), step(0.45, b)),
          0.85 * f * bx(z, vec2f(0.5 + 0.5 * b, 0.25 + 0.4 * q), px * 2.0)
        );
      }
      if (a > select(0.84, 0.965, street) && px < 0.04) {
        let e = fract(a * 977.0);
        z /= vec2f(0.35 + 0.6 * e, 0.2 + 0.3 * b);
        let u = z.x * 3.1416;
        let t = sin(u * (1.0 + 2.0 * e) + a * 90.0) * 0.55 + sin(u * (3.0 + 3.0 * b) + b * 40.0) * 0.3 * e;
        let s = cos(u * (1.0 + 2.0 * e) + a * 90.0) * 0.55 * (1.0 + 2.0 * e)
          + cos(u * (3.0 + 3.0 * b) + b * 40.0) * 0.3 * e * (3.0 + 3.0 * b);
        var l = abs(z.y - t) / sqrt(1.0 + s * s * 2.0);
        l = min(l, abs(length(z - vec2f(e - 0.5, -0.1)) - 0.34) * select(9.0, 1.0, e < 0.6));
        l = min(l, abs(z.y + 0.95 + z.x * 0.12) * select(9.0, 1.0, b > 0.6));
        var chosen2: vec3f;
        if (q < 0.6) {
          chosen2 = vec3f(0.02);
        } else if (q < 0.75) {
          chosen2 = vec3f(0.03, 0.07, 0.3);
        } else if (q < 0.88) {
          chosen2 = vec3f(0.35, 0.03, 0.04);
        } else {
          chosen2 = vec3f(0.6);
        }
        (*w) = mix((*w), chosen2, smoothstep(0.1 + px * 2.0, 0.06, l) * step(abs(z.x), 1.0) * 0.85 * smoothstep(0.04, 0.02, px));
      }
      if (old && p.y < bs && street) {
        let k = h2(vec2f(ii, sd * 71.0));
        let q = vec2f(c.x, p.y - 0.3);
        if (k < 0.55) {
          let e = bx(q, vec2f(0.34, 0.17), px);
          (*w) = mix((*w), select(vec3f(0.012), vec3f(0.06), abs(fract(q.x / 0.12) - 0.5) < 0.12 + px), e * f);
        }
      }
    }
  }
}

// мансардный ремонт: леса под сеткой, внизу забор
fn net(p: vec2f, px: f32, w: vec3f) -> vec3f {
  let y = H - p.y;
  var c = select(vec3f(0.42, 0.43, 0.41), vec3f(0.19, 0.27, 0.22), fract(sd * 97.0) < 0.5);
  c *= 0.95 + 0.12 * sin(p.x * 3.1 + 2.0 * sin(p.y * 0.4 + sd * 9.0));
  let a = min(abs(fract(p.x / 2.5) - 0.5) * 2.5, abs(fract(p.y / 2.0) - 0.5) * 2.0);
  c *= 1.0 - 0.4 * smoothstep(0.05 + px * 0.6, 0.02, a) * smoothstep(0.4, 0.1, px);
  if (p.y < 2.4 && vD.y < 1.0) {
    c = vec3f(0.16, 0.24, 0.42) * (1.0 - 0.25 * step(0.5, fract(p.x * 4.0)) * smoothstep(0.12, 0.04, px));
  }
  return select(c, w, y < 0.5);
}

fn main() {
#include "./common/clip-discard.wgsl"
  let y0 = vD.y;
  let y1 = vD.z;
  H = y1 - y0;
  L = vD.x;
  st = vC.w;
  sd = vF.y;
  if (st == 2.0 || st == 3.0 || st == 8.0) {
    ty = vF.z;
    bay = vF.w > 1.5;
    tw = vF.w == 1.0;
  } else {
    ty = 0.0;
    tw = false;
    bay = false;
  }
  en = (i32(vF.x) & 128) != 0;
  if (st == 10.0) {
    st = 6.0;
    arc = true;
  }
  let fl = i32(vF.x);
  street = (fl & 4) != 0;
  shop = (fl & 8) != 0;
  yard = (fl & 16) != 0;
  if (ty == 7.0) { v7 = floor(sd * 5.0 + 0.004); }
  let part = (fl & 32) != 0;
  let gold = (fl & 64) != 0;
  old = st == 0.0 || st == 1.0 || st == 6.0;
  let bm = old && en;
  let aA = cycle(vA, 4096.0);
  let aB = floor(vA / 4096.0);
  bT = vec2f(select(0.0, 3.3, cycle(aB, 2.0) > 0.5), select(0.0, 3.3, aB > 1.5));
  var N = vN;
  var T = normalize(cross(vec3f(0, 1, 0), N));
  let V = normalize(uCam - vP);
  T = vec3f(-N.z, 0, N.x) * -1.0;
  let p = vec2f(vU.x, vU.y - select(y0, 0.0, y0 < 1.0));
  let px = max(length(dpdx(vP)), length(dpdy(vP)));
  ehs = h2(floor(vec2f(L * 7.0, N.x * 50.0 + N.z * 91.0)));
  if (aA > 0.5) {
    let a = aA - 1.0;
    let w = select(1.8, 1.2, cycle(a, 2.0) > 0.5);
    let u = floor(a / 2.0) / 5.0;
    let q = vec2f(vU.x - u, vU.y);
    let hgt = select(3.0, 3.9, w > 1.5);
    var e = abs(q.x) - w;
    if (q.y > hgt - w * 0.55) { e = length(vec2f(q.x, (q.y - hgt + w * 0.55) / 0.55)) - w; }
    if (e < 0.0 && q.y < hgt + 0.3) { discard; return; }
    if (e < 0.0 && q.y < hgt) { discard; return; }
  }
#ifdef DEPTH
  O = vec4f(1);
#else
  var S = 0.0;
#ifndef CORN
  if (dot(N, uSun) > 0.0) { S = shadow(vP, N); }
#endif
  var L0 = lamps(vP, N);
  // небо в отражении — одна вставка на весь шейдер
  let r0 = reflect(-V, N);
  var chosen: vec3f;
  if (gold) {
    chosen = normalize(r0 + N * 0.05);
  } else {
    chosen = r0;
  }
  let envN = env(chosen);
  var col: vec3f;
  // доля отражения в стекле: уходит в альфу с минусом, post.js кладёт поверх улицу из кадра
  var gk = 0.0;
  if (gold) {
    col = metalE(vec3f(1.0, 0.68, 0.24), N, r0, envN, S, L0);
  } else {
    let base = lin(vC.rgb);
#ifdef CORN
    N = normalize(cross(dpdx(vP), dpdy(vP)));
    if (dot(N, V) < 0.0) { N = -N; }
    var cc = mix(base, vec3f(0.78, 0.75, 0.68), 0.55);
    var ca = 0.8;
    {
      let t = vU.y - y1;
      let f = smoothstep(0.14, 0.05, px);
      var k: f32;
      if (yard) {
        k = 0.6;
      } else if (st == 0.0) {
        k = 0.78 + 0.34 * fract(vF.y * 34.935);
      } else {
        k = 1.0;
      }
      let m = mt(0.0, vec2f(vU.x, vU.y * 1.3) / 3.0);
      let g = mt(9.0, vec2f(vU.x, vU.y * 0.5) / 4.0 + sd * 3.0);
      var gr: f32;
      if (st == 6.0) {
        gr = 0.12;
      } else if (street) {
        gr = 0.35;
      } else {
        gr = 0.8;
      }
      cc *= (0.76 + 0.48 * m.w) * (1.0 - gr * 0.45 * smoothstep(0.35, 0.8, g.w) - gr * 0.25 * (1.0 - g.z));
      if (t > 0.002) {
        cc = lin(vec3f(0.47, 0.46, 0.45));
      } else if (vP.y > y1 - 1.0) {
        cc *= mix(1.0, 0.62, smoothstep(-0.42, -0.8, t) * 0.6);
        // сухарики
        if (street && t > -0.67 && t < -0.56) {
          cc *= 1.0 - 0.5 * step(0.55, fract(vU.x / 0.15)) * smoothstep(0.06, 0.02, px);
        }
        // модульоны: между ними настоящая глубина, луч идёт до боковины, потолка или стены
        if (street && t > -0.55 && t < -0.33 && px < 0.14) {
          let x = fract(vU.x / 0.46) * 0.46;
          let w = 0.2;
          if (x > w) {
            let d = -vec3f(dot(V, T), V.y, dot(V, vN));
            let z = (t + 0.55) * 1.55 * k;
            let tz = z / max(-d.z, 0.02);
            let ty = select(9.0, (-0.33 - t) / d.y, d.y > 0.0);
            let tx = select(x - w, 0.46 - x, d.x > 0.0) / max(abs(d.x), 0.01);
            let q = min(tz, min(tx, ty));
            var n: vec3f;
            if (q == tz) {
              n = vN;
            } else if (q == tx) {
              n = -sign(d.x) * T;
            } else {
              n = vec3f(0, -1, 0);
            }
            N = normalize(mix(N, n, f));
            var chosen2: f32;
            if (q == ty) {
              chosen2 = 0.3;
            } else if (q == tz) {
              chosen2 = 0.38;
            } else {
              chosen2 = 0.55;
            }
            ca = mix(0.8, chosen2, f);
            if (q != tx) { N = normalize(mix(N, vec3f(0, -1, 0) + vN * 0.2, 0.6 * f)); }
          } else {
            ca = mix(0.8, 0.95, f);
          }
        }
      }
    }
    if (uWinter > 0.0) { cc = mix(cc, vec3f(0.9, 0.93, 1.0), uWinter * smoothstep(0.6, 0.9, N.y)); }
    L0 += uSunC * max(-dot(vN, uSun), 0.0) * vec3f(0.13, 0.1, 0.07);
    {
      var S_ = 0.0;
      if (dot(N, uSun) > 0.0) { S_ = shadow(vP, N); }
      O = vec4f(litS(cc, N, ca, S_, L0), 1);
    }
    return;
#endif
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
    nf = max(1.0, floor((H - co - bs) / fh0 + 0.5));
    fh = (H - co - bs) / nf;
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
    } else if (st == 7.0) {
      b0 = 3.0;
    } else {
      b0 = 3.0;
    }
    nb = max(1.0, floor(L / b0 + 0.35));
    bw = L / nb;
    // та же сетка в grid() (worker.js)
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
      nf = max(1.0, floor((H - co - bs) / fh0 + 0.5));
      fh = (H - co - bs) / nf;
      nb = max(1.0, floor(L / b0 + 0.35));
      bw = L / nb;
    }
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
      fw_ = 0.1 + 0.09 * fract(sd * 23.1);
      bs_ = fract(sd * 9.1);
      rz = street && st != 6.0 && y0 < 1.0 && nb > 6.0 && cycle(nb, 2.0) > 0.5 && fract(sd * 3.3) < 0.6;
      quo = street && !part && y0 < 1.0 && L > 8.0 && fract(sd * 17.3) < 0.4;
    }
    trm = mix(lin(vec3f(0.88, 0.86, 0.8)), base * 1.35 + 0.05, step(0.62, fract(sd * 53.9)) * 0.7);
    tr_ = 0.35 + 0.45 * fract(sd * 19.1);
    deco = old && street && sd > 0.12;
    ped = sd > 0.62;
    pil = (st == 6.0 && !part) || (street && old && (sd > 0.86 || (rz && fract(sd * 29.0) < 0.5)));
    gj = fract(sd * 7.7);
    or_ = fract(sd * 41.3);
    let v = p.y - bs;
    var copy: f32;
    var copy2: f32;
    let result = cel(p, &copy, &copy2);
    ii = copy;
    jj = copy2;
    var c = result;
    let cap = ty > 0.5 && !bay && v > fh * nf;
    // цвет стены
    let pX = dpdx(p);
    let pY = dpdy(p);
    let dirt = mt(13.0, p * vec2f(0.022, 0.01) + sd * 5.0).r;
    var wall = base;
    if (old && !street && !part) {
      wall = mix(base, lin(mix(vec3f(0.8, 0.68, 0.47), vec3f(0.72, 0.66, 0.58), fract(sd * 6.1))), select(0.6, 0.75, bm)) * 0.86;
    }
    let bw_ = st == 0.0 && nowin && !street && !part && select(L > 9.0 && ehs < 0.1, fract(sd * 7.9) < 0.45, bm);
    var brick = (st == 5.0 && sd > 0.4) || st == 8.0 || (st == 9.0 && sd > 0.6) || bw_;
    if (k_ > 0.0) {
      brick = (st == 5.0 && k_ == 1.0)
        || (st == 9.0 && k_ == 3.0)
        || (st == 7.0 && ((k_ == 1.0 && rs_ < 0.55) || (k_ == 2.0 && rs_ < 0.5)));
    }
    if (brick && px < 0.1) {
      var q = p * vec2f(4.0, 13.3);
      q.x += 0.5 * cycle(floor(q.y), 2.0);
      let f = fract(q);
      let m = smoothstep(0.0, 0.08, min(f.x, 1.0 - f.x) * 0.33) * smoothstep(0.0, 0.16, min(f.y, 1.0 - f.y));
      wall *= mix(1.0, mix(1.25, 0.82 + 0.3 * h2(floor(q)), m), smoothstep(0.1, 0.03, px));
    }
    // крепостная стена
    if (st == 11.0) {
      let g = abs(base.r - base.b) < 0.1;
      var q = p / select(vec2f(0.28, 0.09), vec2f(1.9, 0.62), g);
      q.x += 0.5 * cycle(floor(q.y), 2.0);
      let f = min(fract(q), 1.0 - fract(q)) * select(vec2f(0.28, 0.09), vec2f(1.9, 0.62), g);
      let w = select(0.008, 0.025, g);
      let m = mix(1.0, smoothstep(0.0, w, min(f.x, f.y)), smoothstep(w * 6.0, w, px));
      wall = base * (0.72 + 0.5 * dirt) * mix(0.62, mix(1.0, 0.8 + 0.4 * h2(floor(q)), smoothstep(0.5, 0.1, px)), m);
      if (H - p.y < 0.9) { wall = mix(wall, lin(vec3f(0.62, 0.6, 0.57)), select(0.2, 0.75, H - p.y < 0.78)); }
    }
    if (bw_) { wall = mix(lin(vec3f(0.6, 0.47, 0.39)), base, 0.3) * (0.75 + 0.45 * dirt); }
    if (old && street && !part && jj == 0.0 && y0 < 1.0 && p.y > bs) {
      let q = fract(sd * 5.31);
      if (q < 0.22) {
        wall = lin(vec3f(0.56, 0.52, 0.49)) * (0.8 + 0.3 * h2(floor(vec2f(p.x / 0.92, v / 0.46))));
      } else if (q < 0.5) { wall *= vec3f(0.74, 0.72, 0.72); }
      if (shop) {
        let g = floor(ii / 3.0);
        let r = h2(vec2f(g, sd * 77.0));
        let u = fract(r * 17.3);
        let top = fh * 0.9;
        let aq = cycle(vA, 4096.0);
        if (r < 0.8
          && (aq < 0.5 || abs(vU.x - floor((aq - 1.0) / 2.0) / 5.0) > 2.5)
          && u < 0.42
          && p.x > g * 3.0 * bw + 0.2
          && p.x < min(L, (g + 1.0) * 3.0 * bw) - 0.2
          && c.y > fh * 0.79
          && c.y < top) {
          if (u < 0.1) {
            wall = lin(vec3f(0.36, 0.37, 0.37));
          } else if (u < 0.18) {
            wall = lin(vec3f(0.55, 0.17, 0.14));
          } else if (u < 0.25) {
            wall = lin(vec3f(0.2, 0.38, 0.31));
          } else if (u < 0.33) {
            wall = lin(vec3f(0.2, 0.28, 0.45));
          } else {
            wall = lin(vec3f(0.8, 0.76, 0.68));
          }
          if (r < 0.36) {
            wall = mix(wall, vec3f(0.7, 0.68, 0.62), step(0.5, fract(p.x * 1.7)) * smoothstep(0.2, 0.08, px));
          }
          wall *= 0.72 + 0.4 * smoothstep(fh * 0.79, top, c.y);
        }
      }
    }
    if (st == 3.0 && ty < 0.5) {
      if (cycle(ii + floor(sd * 5.0), 4.0) < 1.0) { wall = mix(wall, lin(vec3f(0.55, 0.42, 0.32)), 0.7); }
      if (jj < 1.0) { wall = lin(vec3f(0.35, 0.34, 0.34)); }
    }
    if (st == 2.0 && ty < 0.5 && sd > 0.55 && cycle(ii, 4.0) < 2.0) { wall *= vec3f(0.86, 0.9, 0.95); }
    if (ty > 0.5) {
      var s1 = fract(sd * 7.31);
      var s2 = fract(sd * 17.7);
      let far = smoothstep(1.4, 0.5, px);
      let ex = bw * 0.5 - abs(c.x);
      let ey = min(c.y, fh - c.y);
      let sc = stc(ii);
      let wz = !tw && !sc && !cap && jj >= 0.0;
      if (bay) {
        if (ty < 7.0) { wall = mix(wall, vec3f(0.5, 0.49, 0.46), 0.6); }
        // цветные вставки: полосы, пятна, пояса или кирпич с белыми поясами
      } else if (ty == 7.0) {
        {
          s1 = fract(fract(sd * 5.0) * 7.31);
          s2 = fract(fract(sd * 5.0) * 17.7);
        }
        // салатовый Кудрова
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
        let g = nf - jj;
        let o = floor(sd * 5.0);
        var q: bool;
        if (v7 > 0.5) {
          q = false;
        } else if (s1 < 0.3) {
          q = cycle(ii + o, 5.0) < 2.0;
        } else if (s1 < 0.55) {
          q = h2(vec2f(floor((ii + o) / 2.0) + ehs * 9.0, floor(jj / 3.0))) < 0.36;
        } else if (s1 < 0.8) {
          q = jj < 3.0 || (g < 3.5 && nf > 9.0);
        } else {
          q = false;
        }
        if (q) {
          wall = mix(wall, a, 0.85);
        } else if (v7 == 2.0) {
          if (c.y > 0.4 && c.y < 2.5 && c.x * select(-1.0, 1.0, cycle(ii, 2.0) < 1.0) > 0.0) {
            wall = mix(wall, select(a, vec3f(0.07, 0.07, 0.075), s2 < 0.6), 0.9 * far + 0.0);
          } else if (nf - jj < 2.5 && s1 < 0.5) { wall = mix(wall, a, 0.7); }
        } else if (v7 == 4.0) {
          if (c.y < 0.62) {
            var chosen3: vec3f;
            if (s2 < 0.4) {
              chosen3 = vec3f(0.62, 0.46, 0.13);
            } else if (s2 < 0.7) {
              chosen3 = vec3f(0.62, 0.6, 0.54);
            } else {
              chosen3 = vec3f(0.48, 0.1, 0.07);
            }
            wall = mix(wall, chosen3, 0.9);
          }
        } else if (s1 >= 0.8 && v7 < 0.5 && c.y < 0.32) { wall = mix(wall, vec3f(0.62, 0.6, 0.56), 0.8 * far); }
        if (jj < 1.0 && y0 < 1.0) {
          wall = vec3f(0.13, 0.13, 0.135);
          // вывески первого этажа: по три окна на магазин
          if (c.y > fh * 0.8) {
            let g = floor(ii / 3.0);
            let r = h2(vec2f(g + ehs * 17.0, sd * 91.0));
            if (r < 0.6) {
              var k: vec3f;
              if (r < 0.1) {
                k = vec3f(0.5, 0.03, 0.035);
              } else if (r < 0.19) {
                k = vec3f(0.03, 0.24, 0.07);
              } else if (r < 0.27) {
                k = vec3f(0.6, 0.22, 0.03);
              } else if (r < 0.4) {
                k = vec3f(0.6, 0.6, 0.57);
              } else if (r < 0.46) {
                k = vec3f(0.03, 0.09, 0.32);
              } else if (r < 0.51) {
                k = vec3f(0.56, 0.4, 0.05);
              } else {
                k = vec3f(0.05, 0.05, 0.055);
              }
              let u = fract(p.x / (3.0 * bw));
              if (r < 0.1 && u > 0.5) { k = vec3f(0.68); }
              if (u > 0.02 && u < 0.98) {
                wall = k;
                sg7 = k * uNight * 1.1;
              }
            }
          }
        }
      } else if (ty == 6.0) {
        if (wz && abs(c.x) < wh_(ii) && c.y < 0.85) {
          wall = mix(wall, select(vec3f(0.56, 0.53, 0.47), wall * 0.62, s1 < 0.5), 0.75 * far);
        }
      } else if (ty != 2.0) {
        let pn = h2(vec2f(ii + ehs * 31.0, jj + sd * 57.0));
        wall *= 1.0 + (pn - 0.5) * 0.09 * far;
        if (ty == 3.0 && wz && c.y > 0.72 && c.y < 2.38) {
          var chosen4: vec3f;
          if (s1 < 0.4) {
            chosen4 = vec3f(0.19, 0.17, 0.155);
          } else if (s1 < 0.65) {
            chosen4 = vec3f(0.15, 0.2, 0.25);
          } else if (s1 < 0.85) {
            chosen4 = vec3f(0.3, 0.18, 0.12);
          } else {
            chosen4 = vec3f(0.17, 0.22, 0.18);
          }
          wall = mix(wall, chosen4, 0.82 * far);
        }
        if (ty == 4.0 && wz && cycle(ii, 2.0) > 0.5) {
          wall *= mix(vec3f(1), select(vec3f(0.86, 0.72, 0.6), vec3f(0.74, 0.76, 0.8), s1 < 0.5), far);
        }
        if (ty == 5.0) {
          if (px < 0.03) {
            let q = fract(p * vec2f(20.0));
            wall *= 1.0 - 0.16 * smoothstep(0.16, 0.04, min(q.x, q.y)) * smoothstep(0.03, 0.01, px);
          }
          if (tw && abs(p.x - L * 0.5) < L * 0.17 && s1 < 0.6) {
            var chosen5: vec3f;
            if (s2 < 0.4) {
              chosen5 = vec3f(0.2, 0.29, 0.4);
            } else if (s2 < 0.7) {
              chosen5 = vec3f(0.42, 0.22, 0.13);
            } else {
              chosen5 = vec3f(0.45, 0.33, 0.15);
            }
            wall = mix(wall, chosen5, 0.7);
          }
        }
        // швы панелей: замазаны кое-где темнее
        if (p.y > bs) {
          let e = min(ex, ey);
          let w = 0.022 + pn * 0.03;
          wall *= 1.0
            - (0.22 + 0.3 * pn) * smoothstep(w + px * 0.6, w - px * 0.3, e) * min(1.0, w * 2.2 / px) * smoothstep(0.5, 0.1, px);
        }
        if (p.y < bs && y0 < 1.0) { wall = mix(wall, vec3f(0.24, 0.235, 0.23), 0.75); }
      }
      if (cap && ty < 6.0 && ty > 2.0) {
        let z = v - fh * nf;
        wall = mix(wall, wall * 0.8, far);
        if (abs(c.x) < 0.34 && abs(z - 0.62) < 0.17) { wall = vec3f(0.02); }
      }
    }
    // балконы пятиэтажек вдали, где объёмных уже нет
    var fb = 0.0;
    if (jj > 0.0 && jj < nf && bl(ii) && abs(c.x) < 1.4 && c.y < 0.98) {
      fb = smoothstep(130.0, 190.0, length(uCam - vP)) * smoothstep(1.4, 0.6, px);
      wall = mix(wall, bpal(h2(vec2f(ii * 3.0 + sd * 91.0, jj))), fb);
    }
    wall *= 0.82 + 0.26 * dirt;
    wall *= 1.0 - uWet * (0.1 + 0.22 * smoothstep(3.0, 0.0, p.y) * step(y0, 1.0) + 0.12 * dirt);
    if (st == 8.0 && H > 8.0 && sd > 0.45 && jj > 0.0 && c.y < 0.2) {
      var chosen6: vec3f;
      if (sd > 0.72) {
        chosen6 = vec3f(0.62, 0.6, 0.55);
      } else {
        chosen6 = lin(vec3f(0.5, 0.26, 0.18));
      }
      wall = mix(wall, chosen6, 0.55 * smoothstep(0.4, 0.05, px));
    }
    if ((st == 8.0 || st == 5.0) && p.y < bs && y0 < 1.0) {
      wall = lin(vec3f(0.42, 0.41, 0.4)) * (0.75 + 0.4 * n2(p * 9.0));
    }
    if (old && p.y < bs && y0 < 1.0) { wall = lin(vec3f(0.47, 0.43, 0.42)) * (0.75 + 0.4 * n2(p * 9.0)); }
#ifndef LITE
    let nt = st == 0.0 && street && !part && H > 12.0 && fract(sd * 61.7) < 0.016;
    if (st != 11.0) { wear(&wall, p, c, px, part); }
    if (nt) {
      wall = net(p, px, wall);
      nowin = true;
    }
#endif
    var Nn = N;
    var ao = 1.0;
    var sh = 1.0;
    var oc_ = 1.0;
    let Vt = vec3f(dot(V, T), V.y, max(dot(V, N), 0.05));
    let St = vec3f(dot(uSun, T), uSun.y, dot(uSun, N));
    var nr = smoothstep(0.16, 0.05, px);
    // win() вызывается в одном месте, рельеф в лёгкой графике — без цикла: из-за dFdx цикл разворачивается, и сборка втрое дольше
    var wa = 0.0;
#ifdef LITE
    win(ii, jj);
    wa = wh * 2.0 * hh / (bw * fh);
#else
    let n0 = nr;
    // лёгкая графика: рельеф только ближе ~50 м, дальше его место занимает цвет наличника
    if (UF) { nr *= smoothstep(0.06, 0.035, px); }
    let rl = nr > 0.0 && (old || st == 2.0 || st == 8.0 || (st == 5.0 && k_ != 2.0 && k_ != 7.0)) && !nowin;
    let e = max(0.018, px * 0.8);
    var r0 = 0.0;
    var gx = 0.0;
    var gy = 0.0;
    var sa = 1.0;
    var cv = 0.0;
    var up = 0.0;
    var s_ = select(vec2f(0), St.xy / St.z, St.z > 0.02);
    lo_ = clamp(log2(px / 0.0076), 0.0, 3.0);
    win(ii, jj);
    wa = wh * 2.0 * hh / (bw * fh);
    // рельеф: 0 точка, 1–4 наклон, 5 навес сверху, 6–7 к солнцу. Клетка та же: по x заворачиваем, соседнее окно почти такое же
    s_ = clamp(s_, vec2f(-4.0), vec2f(4.0));
#ifdef FAST
    if (rl) {
      r0 = rel(p, c, ii, jj);
      if (St.z > 0.02) {
        let o = s_ * 0.14;
        var z = c + o;
        z.x = cycle(z.x + bw * 0.5, bw) - bw * 0.5;
        sa = smoothstep(0.19, 0.12, rel(p + o, z, ii, jj) - r0);
      }
    }
    // наклон берём снаружи условия, иначе видеокарта считает обе ветки
    let hx = dpdx(r0);
    let hy = dpdy(r0);
#else
    let hx = 0.0;
    let hy = 0.0;
    for (var i = select(8, 0, rl); i < 8; i++) {
      var o: vec2f;
      if (i == 0) {
        o = vec2f(0);
      } else if (i == 1) {
        o = vec2f(e, 0);
      } else if (i == 2) {
        o = vec2f(-e, 0);
      } else if (i == 3) {
        o = vec2f(0, e);
      } else if (i == 4) {
        o = vec2f(0, -e);
      } else if (i == 5) {
        o = vec2f(0, 0.13);
      } else {
        o = s_ * select(0.14, 0.05, i == 6);
      }
      var z = c + o;
      z.x = cycle(z.x + bw * 0.5, bw) - bw * 0.5;
      let r = rel(p + o, z, ii, jj);
      if (i == 0) {
        r0 = r;
      } else if (i < 3) {
        gx += select(-r, r, i == 1);
        cv += r;
      } else if (i < 5) {
        gy += select(-r, r, i == 3);
        cv += r;
      } else if (i == 5) {
        up = r;
      } else if (St.z > 0.02) {
        sa *= smoothstep(select(0.19, 0.075, i == 6), select(0.12, 0.035, i == 6), r - r0);
      }
    }
#endif
    // лёгкая графика: наклон рельефа берём у соседних пикселей
    if (rl) {
      if (UF) {
        // вдали и на резких кромках квадраты 2x2 дают пунктир
        let a = pX;
        let b = pY;
        let h = hx;
        let k = hy;
        let D_ = a.x * b.y - a.y * b.x;
        if (abs(D_) > 1.0e-9) {
          gx = (h * b.y - k * a.y) / D_;
          gy = (k * a.x - h * b.x) / D_;
          let z = smoothstep(0.016, 0.006, px) * smoothstep(6.0, 3.0, abs(gx) + abs(gy)) * 0.55 / max(0.55, length(vec2f(gx, gy)));
          gx *= z;
          gy *= z;
        }
      } else {
        gx /= 2.0 * e;
        gy /= 2.0 * e;
        ao *= 1.0 - nr * (clamp((cv * 0.25 - r0) * 7.0, 0.0, 0.45) + clamp((up - r0) * 3.2, 0.0, 0.5));
      }
      Nn = normalize(N - (T * clamp(gx, -2.0, 2.0) + vec3f(0, 1, 0) * clamp(gy, -2.0, 2.0)) * nr);
      sh = mix(1.0, sa, nr);
      if (r0 > 0.05 && (st != 5.0 || r0 < 0.1)) {
        wall = mix(wall, trm, select(0.45, tr_, old) * nr * smoothstep(0.05, 0.06, r0));
      } else if (old && r0 < 0.0) { wall *= 0.6; }
      if (r0 > 0.12 && abs(L - 0.45 - p.x) < 0.08) { wall = vec3f(0.45); }
    }
    if (UF && old && !nowin && nr < n0) {
      let d = wd(c - vec2f(xo, 0));
      if (p.y < bs || (street && d > 0.0 && d < fw_ && (kind == 0 || (kind == 1 && arched)))) {
        wall = mix(wall, trm, 0.45 * (n0 - nr));
      }
    }
#endif
    if (old && !nowin && !part) { ao *= 1.0 - 0.35 * smoothstep(1.7, 0.9, H - p.y); }
    c.x -= xo;
    var d: f32;
    if (nowin) {
      d = 9.0;
    } else {
      d = wd(c);
    }
    var mask = smoothstep(px * 0.6 + 0.001, -px * 0.6 - 0.001, d);
#ifdef LITE
    if (old && street && (jj == 0.0 || (st == 1.0 && jj == 1.0 && nf > 3.0)) && d > fw_ && vD.y < 1.0 && p.y > bs && px < 0.12) {
      let v = (p.y - bs) / 0.46;
      let a = fract(v);
      let b = fract(p.x / 0.92 + 0.5 * cycle(floor(v), 2.0));
      var m = min(a, 1.0 - a) * 0.46;
      if (gj > 0.35) { m = min(m, min(b, 1.0 - b) * 0.92); }
      wall *= 1.0 - 0.3 * smoothstep(0.026 + px, 0.012, m) * smoothstep(0.12, 0.04, px);
    }
    // цоколь и наличники без рельефа
    if (old && !nowin && (p.y < bs || (street && d > 0.0 && d < fw_ && (kind == 0 || (kind == 1 && arched))))) {
      wall = mix(wall, trm, 0.45 * nr);
    }
#endif
    var mw = vec4f(0, 0, 1, 0.5);
    // износ: gr — сколько грязи, rn — струи, wt — сырость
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
      let gd = step(y0, 1.0);
      let f = smoothstep(0.5, 0.08, px);
      let yt = H - select(0.1, 0.95, old && !part) - p.y;
      let pl = old && p.y < bs && y0 < 1.0;
      var ml: f32;
      if (pl) {
        ml = 2.0;
      } else if (brick) {
        ml = 6.0;
      } else if (old || st == 8.0 || st == 9.0) {
        ml = 0.0;
      } else {
        ml = 8.0;
      }
      {
        let z = select(1.0 / 3.0, 1.0 / 1.5, ml == 2.0);
        mw = mtg(ml, p * z + select(floor(sd * 16.0) * 0.19, 0.0, ml == 2.0 || ml == 6.0), pX * z, pY * z);
        if (!UF && ml == 2.0 && uMq > 0.5) {
          let r = mat2x2f(0.292, 0.225, -0.225, 0.292);
          var b = mtg(2.0, r * p * z + 0.37, r * pX * z, r * pY * z);
          b = vec4f(mat2x2f(0.792, -0.61, 0.61, 0.792) * b.xy, b.zw);
          mw = vec4f(mw.xy + b.xy * 0.7, mw.z * mix(1.0, b.z, 0.6), clamp(mw.w + (b.w - 0.5) * 0.8, 0.0, 1.0));
        }
      }
      if (ml == 0.0) { mw = mix(vec4f(0, 0, 1, 0.5), mw, select(1.0, 0.35 + 0.5 * gr, street)); }
      const zr = vec2f(0.25, 0.15);
      const zc = vec2f(0.032, 0.026);
      let rn = mtg(9.0, p * zr + sd * 9.0, pX * zr, pY * zr);
      let mc = mtg(13.0, p * zc + sd * 3.7, pX * zc, pY * zc);
      let sn_ = smoothstep(0.3, 0.75, rn.w);
      let lum = dot(wall, vec3f(0.3, 0.59, 0.11));
      if (old && street) { wall *= 1.12; }
      // выгорело
      wall = mix(
        wall,
        vec3f(lum) * vec3f(1.12, 1.07, 0.98),
        gr * (0.06 + 0.34 * smoothstep(0.4, 0.75, mc.b) * smoothstep(1.0, H, p.y))
      );
      wall *= 1.0 + (mw.a - 0.5) * select(0.6, 1.3, ml == 2.0) * smoothstep(0.25, 0.05, px) + (mc.g - 0.5) * 0.3 * gr;
      wall *= mix(1.0, mw.b, 0.7 * smoothstep(0.09, 0.02, px));
      if (old && !pl && !brick && (!UF || (!street && px < 0.15))) {
        let k = select(0.3 + 0.4 * fract(sd * 37.7), 0.2, street) * gr + 1.1 * (mc.r - 0.5) + 0.3 * exp(-p.y * 0.5) * gr - 0.25;
        if (k > 0.0) {
          let z = mtg(1.0, p * 0.25 + sd * 7.0, pX * 0.25, pY * 0.25);
          let e = clamp(k * 3.0, 0.0, 1.0);
          let t = mix(0.62, z.w, step(0.5 - e * 0.5, mc.g * 0.6 + 0.2 + 0.2 * e));
          if (t < 0.42) {
            var chosen7: vec3f;
            if (t < 0.17) {
              chosen7 = mix(vec3f(0.23, 0.19, 0.15), vec3f(0.27, 0.125, 0.075) * (0.6 + 4.0 * t), smoothstep(0.02, 0.05, t));
            } else {
              chosen7 = lin(vec3f(0.6, 0.55, 0.47)) * (0.75 + t);
            }
            wall = mix(wall, chosen7, f);
            mw = vec4f(mix(mw.xyz, z.xyz, f), mw.w);
          } else {
            mw = vec4f(mw.xy + z.xy * e, mw.zw);
          }
        }
      }
      // подтёки: под концами и серединой подоконника, под карнизом и у водостока
      var s = 0.0;
      let x = abs(c.x);
      var ys: f32;
      if (c.y < sy) {
        ys = sy - c.y;
      } else if (c.y > sy + hh) {
        ys = fh - c.y + 0.72;
      } else {
        ys = 9.0;
      }
      if (!nowin && kind == 0 && jj >= 0.0 && (c.y < sy || jj < nf - 1.0)) {
        let e = (x - wh - select(0.03, 0.12, old)) * 8.0;
        s = (0.75 * exp(-e * e) * (0.25 + sn_) + 0.6 * smoothstep(wh + 0.1, wh - 0.1, x) * sn_) * exp(-ys * 1.15);
      }
      if (yt > 0.0) {
        s += sn_ * (exp(-yt * 0.4) * 0.9 + 0.12);
      } else {
        s += 0.3 * sn_;
      }
      wall = mix(wall, vec3f(0.3, 0.28, 0.25), (1.0 - rn.z) * 0.35 * gr * f);
      if (old && L > 6.0) { s += 0.45 * exp(-abs(L - 0.45 - p.x) * 4.0) * (0.3 + sn_); }
      wall *= mix(vec3f(1), vec3f(0.42, 0.4, 0.36), clamp(s * gr, 0.0, 0.85) * f);
      // цоколь и низ: брызги, сырость с белой кромкой соли
      if (gd > 0.0) {
        let h = mc.b * 3.4 + mc.a * 1.2 - p.y * 0.75 - 1.55 + select(0.5, 0.0, street);
        let wt = smoothstep(0.0, 0.35, h) * gr;
        wall *= mix(vec3f(1), vec3f(0.56, 0.55, 0.52), wt * 0.75);
        wall *= 1.0 + 0.22 * gr * smoothstep(0.3, 0.0, abs(h + 0.15)) * mw.a;
        wall *= 1.0 - 0.5 * exp(-p.y * 1.7) * (0.5 + 0.7 * mw.a);
      }
      if (ty > 0.5 && ty < 6.5 && jj >= 0.0 && jj < nf && px < 0.4) {
        let a = h2(vec2f(floor(ii * 0.5) + ehs * 37.0, jj + sd * 51.0));
        let b = h2(vec2f(ii + sd * 23.0, jj * 3.0 + ehs * 11.0));
        let g = smoothstep(0.4, 0.12, px);
        let e = min(c.y, fh - c.y);
        let x = min(bw * 0.5 - abs(c.x), 9.0);
        if (a > 0.955 && !bay && st == 2.0) {
          var z: vec3f;
          if (a > 0.985) {
            z = vec3f(0.62, 0.6, 0.55);
          } else if (a > 0.97) {
            z = vec3f(0.5, 0.53, 0.5);
          } else {
            z = vec3f(0.6, 0.52, 0.4);
          }
          wall = mix(wall, z * (0.8 + 0.4 * mw.a), 0.8 * g);
        } else if (st == 2.0 && b > 0.68) {
          wall = mix(
            wall,
            select(vec3f(0.55, 0.54, 0.51), vec3f(0.13, 0.13, 0.135), b > 0.86),
            (1.0 - smoothstep(0.05, 0.075, min(e, x) + 0.03 * mc.a - 0.015)) * 0.75 * g
          );
        }
        var r = sn_ * exp(-(fh - c.y) * 2.2) * smoothstep(0.55, 0.75, mc.g + 0.25 * b);
        if (c.y < sy && kind >= 0) {
          r += 0.8 * sn_ * exp(-(sy - c.y) * 2.6) * step(0.72, fract(b * 7.0)) * smoothstep(wh + 0.1, wh, abs(c.x));
        }
        wall = mix(wall, vec3f(0.3, 0.135, 0.055), clamp(r, 0.0, 0.7) * g);
      }
      // сколы: углы дома, край цоколя, проёмы арок
#ifndef PHL
      if (old && px < 0.07 && !pl) {
        let e = min(p.x, L - p.x) + step(3.8, p.y) * 0.12;
        var h = mc.a * 0.28 + mw.a * 0.2 - 0.2 - e;
        h = max(h, select(-1.0, mc.a * 0.5 + mw.a * 0.35 - 0.44 - (p.y - bs) * 0.9, gd > 0.0));
        let k = smoothstep(0.0, 0.025, h) * gr * smoothstep(0.07, 0.03, px);
        if (k > 0.0) {
          var q = p * vec2f(4.0, 13.3);
          q.x += 0.5 * cycle(floor(q.y), 2.0);
          let u = fract(q);
          let m = smoothstep(0.0, 0.1, min(u.x, 1.0 - u.x) * 0.3) * smoothstep(0.0, 0.18, min(u.y, 1.0 - u.y));
          wall = mix(
            wall,
            mix(
              lin(vec3f(0.66, 0.6, 0.52)),
              mix(vec3f(0.24, 0.2, 0.16), mix(vec3f(0.2, 0.08, 0.045), vec3f(0.3, 0.14, 0.08), h2(floor(q))), m),
              smoothstep(0.05, 0.09, h)
            ) * (0.7 + 0.5 * mw.a),
            k
          );
          wall *= 1.0 - 0.45 * smoothstep(0.03, 0.0, abs(h)) * k;
        }
      }
#endif
      Nn = normalize(Nn - (T * mw.r + vec3f(0, 1, 0) * mw.g) * select(0.9, 1.2, uMq > 1.5) * smoothstep(0.09, 0.02, px));
    }
    // отсвет: солнечная сторона улицы греет теневую; чем ниже и теснее, тем меньше неба
    if (y0 < 1.0) {
      let k = select(0.45, 1.0, old);
      L0 += uSunC * max(0.3 - 0.7 * St.z, 0.0) * vec3f(0.135, 0.106, 0.073) * k * (0.35 + 0.65 * smoothstep(0.0, 7.0, p.y));
      oc_ = mix(select(0.66, 0.86, street || !old), 1.0, smoothstep(0.0, select(max(H, 8.0), 8.0, street), p.y));
      ao *= oc_;
    }
    let cov = smoothstep(0.35, 1.1, px / min(bw, fh) * 2.0);
    if (!nowin && jj >= 0.0 && jj < nf) {
      if (stc(ii) || tw) { wa *= 0.5; }
      if (ty == 7.0 && kind == 3) { wa = 0.94; }
      mask = mix(mask, select(wa, 0.0, kind < 0), cov);
    }
    mask *= 1.0 - fb;
    var gK = sg7;
    var rK = 0.0;
    if (k_ > 0.0) {
      if (k_ == 1.0 && st == 4.0) { mask *= 1.0 - cov * 0.5; }
#ifndef LITE
      matK(&wall, &gK, &rK, p, c, px, d);
#endif
    }
    var fl_ = vec3f(0);
    if (uNight > 0.5 && old && street && !yard) {
      var cs = cos(3.14159 * p.x / bw);
      cs *= cs;
      // прожектор у цоколя: луч узкий внизу, шире к карнизу
      cs = 1.5 * mix(cs * cs * cs * cs, cs, smoothstep(1.0, 15.0, p.y));
      var chosen8: f32;
      if (st == 6.0) {
        chosen8 = 0.55;
      } else if (shop) {
        chosen8 = 0.36;
      } else if (sd > 0.7) {
        chosen8 = 0.16;
      } else {
        chosen8 = 0.05;
      }
      fl_ = vec3f(1.0, 0.72, 0.4) * uNight * chosen8 * (0.14 + cs) * (exp(-p.y * 0.085) + 0.07);
      if (st != 6.0) { fl_ *= smoothstep(2.6, 4.4, p.y); }
    }
    // крепость: редкие прожекторы у подошвы
    if (uNight > 0.5 && st == 11.0) {
      let cs = 0.5 + 0.5 * cos(p.x * 0.63);
      fl_ = vec3f(1.0, 0.7, 0.42) * uNight * 0.42 * (0.3 + cs * cs) * (exp(-p.y * 0.17) + 0.12);
    }
    col = litS(wall, Nn, ao, sh * S, L0 * (Nn.y * 0.43 + 1.0)) + wall * fl_ * ao + gK;
    if (rK > 0.0) { col = mix(col, envN, rK); }
    if (uWinter > 0.0 && Nn.y > 0.3) {
      col = mix(col, litS(vec3f(0.9, 0.93, 1.0), N, 1.0, S, L0), uWinter * 0.75 * smoothstep(0.35, 0.8, Nn.y));
    }
    if (mask > 0.003) {
      var dp: f32;
      if (kind == 3) {
        dp = 0.9;
      } else if (kind == 1) {
        if (arc) {
          dp = 1.5;
        } else {
          dp = 0.35;
        }
      } else if (kind == 2) {
        dp = 0.3;
      } else if (old) {
        dp = 0.3;
      } else {
        dp = 0.16;
      }
      dp *= smoothstep(0.3, 0.08, px);
      var q = c - Vt.xy / Vt.z * dp;
      let d2 = wd(q);
      var g: vec3f;
      let rnd = h2(vec2f(ii + ehs * 71.0, jj + sd * 131.0));
      let r2 = fract(rnd * 37.7);
      var ls = 1.0;
      if (St.z > 0.01 && dp > 0.02) {
        let s = q + St.xy / St.z * dp;
        ls = smoothstep(0.03, -0.03, wd(s));
      } else if (St.z <= 0.01) { ls = 0.0; }
      var gl = true;
#ifdef LITE
      {
        var wc = mix(vec3f(1.0, 0.5, 0.17), mix(vec3f(1.0, 0.7, 0.38), vec3f(0.72, 0.85, 1.0), step(0.9, r2)), fract(rnd * 3.3));
        if (ldr()) { wc = ldc(); }
        var chosen9: f32;
        if (ldr()) {
          chosen9 = 0.75;
        } else {
          var chosen10: f32;
          if (kind == 1) {
            chosen10 = 3.0;
          } else if (st == 5.0 || st == 7.0) {
            chosen10 = 0.12;
          } else if (old && jj < 0.5) {
            chosen10 = 1.2;
          } else if (old && street) {
            chosen10 = 1.05;
          } else {
            chosen10 = 0.8;
          }
          chosen9 = step(liv(rnd), uLit * chosen10);
        }
        var chosen11: vec3f;
        if (px > 0.35) {
          chosen11 = envN;
        } else {
          chosen11 = oppo(p, reflect(-V, N), N, T, envN);
        }
        g = mix(
          vec3f(0.05, 0.047, 0.042) * (uAmbT * 1.5 + uSunC * 0.12)
          + wc * uNight * 2.0 * (0.35 + 0.8 * r2) * (0.7 + 0.5 * smoothstep(sy, sy + hh, c.y)) * chosen9,
          chosen11,
          0.17 + 0.55 * pow(1.0 - max(dot(V, N), 0.0), 4.5)
        );
        // пятна товара на полках
        if (kind == 1) {
          g += select(0.5 * uNight, 0.16, uNight < 0.5) * vec3f(1.0, 0.8, 0.58) * mix(
            1.0,
            0.72 + 0.56 * n2(c * vec2f(5.0, 2.6) + rnd * 9.0),
            smoothstep(0.12, 0.04, px)
          );
        }
        var la = vec3f(0);
        var ln_ = N;
        // освещаемая часть: litS один раз внизу
        var lo = 0.6;
        var ls_ = ls * S;
        var lk = 0.0;
        if (kind == 2) {
          lk = 1.0;
          if (k_ > 0.0) {
            la = vec3f(0.22, 0.23, 0.24);
          } else if (sd < 0.5) {
            la = lin(vec3f(0.3, 0.18, 0.11));
          } else {
            la = lin(vec3f(0.17, 0.21, 0.19));
          }
        }
        // простые рамы и занавески, пока не догрузился полный шейдер
        if (kind == 0) {
          g = mix(
            g,
            vec3f(0.5, 0.47, 0.41) * (uAmbT * 0.42 + uSunC * 0.05)
            + vec3f(1.0, 0.6, 0.3) * uNight * 0.5 * step(liv(rnd), uLit * 0.75),
            step(wh * (0.3 + r2 * 0.6), abs(q.x)) * step(0.3, rnd) * 0.8 * smoothstep(0.5, 0.12, px)
          );
        }
        // открытая лоджия
        if (ty > 0.5 && kind == 3 && ty != 7.0 && st != 3.0 && c.y > 1.05 && h2(vec2f(ii * 3.0 + sd * 17.0, jj)) >= 0.62) {
          lk = 1.0;
          la = wall * 0.8;
          ln_ = vec3f(0, -1, 0);
          lo = 0.35;
          ls_ = 0.0;
        } else if (ty > 0.5 && kind == 3 && (c.y < select(1.05, 0.7, v7 == 3.0) || fract(c.x / 0.8 + 0.5) < 0.08)) {
          lk = 1.0;
          if (c.y < 1.05) {
            la = hpw();
          } else {
            la = vec3f(0.5);
          }
          lo = 1.0;
          ls_ = S;
        }
        // рамы и откос: первые секунды город виден этим вариантом
        if (d2 > 0.0 && dp > 0.03 && kind != 3) {
          lk = 1.0;
          la = wall;
          ln_ = select(N, vec3f(0, 1, 0), q.y < sy);
          lo = select(0.5, 0.6, q.y < sy);
        } else if (kind < 2) {
          let z = vec2f(abs(q.x), q.y - sy);
          var chosen12: f32;
          if (kind == 1) {
            chosen12 = min(abs(z.y - hh * 0.74), abs(z.x - wh * 0.36) + 0.012);
          } else if (old) {
            chosen12 = min(z.x, abs(z.y - hh * 0.68)) - 0.01;
          } else {
            chosen12 = abs(q.x - wh * 0.25) - 0.01;
          }
          let ln = min(-d2, chosen12);
          let fw = 0.045 + px * 0.4;
          if (kind == 1) {
            la = vec3f(0.05);
          } else if (old && fract(sd * 13.0) >= 0.55) {
            la = vec3f(0.09, 0.04, 0.02);
          } else {
            la = vec3f(0.66, 0.65, 0.6);
          }
          lo = 0.75;
          lk = smoothstep(fw + px * 0.5, fw - px * 0.5, ln) * smoothstep(0.5, 0.12, px);
        }
        if (lk > 0.0) { g = mix(g, litS(la, ln_, lo, ls_, L0), lk); }
      }
#else
      var la = vec3f(0);
      var ln_ = N;
      var lo = 0.6;
      var ls_ = ls * S;
      var lk = 1.0;
      var sn = 0.0;
      var rv = 0.0;
      // освещаемая часть окна: litS вызывается один раз внизу
      g = vec3f(0);
      // горит ли окно и каким светом; откос горящего окна тоже тёплый, поэтому считаем до него
      var sg: f32;
      if (kind == 1) {
        sg = 0.01 + 0.98 * h2(vec2f(floor(ii / 3.0) + 3.0, sd * 47.0));
      } else {
        sg = 0.0;
      }
      var on: f32;
      if (kind == 1) {
        on = step(h2(vec2f(floor(ii / 3.0), sd * 19.0)), select(0.93, 0.7, ty == 7.0));
      } else {
        var chosen13: f32;
        if (st == 5.0 || st == 7.0) {
          chosen13 = 0.12;
        } else if (old && jj < 0.5) {
          chosen13 = 1.2;
        } else if (old && street) {
          chosen13 = 1.05;
        } else {
          chosen13 = 0.8;
        }
        on = step(liv(rnd), uLit * chosen13) * mix(1.0, 2.2, uNight);
      }
      let ld = ldr();
      if (ld) { on = uNight * 1.2; }
      var wc = mix(vec3f(1.0, 0.5, 0.17), mix(vec3f(1.0, 0.7, 0.38), vec3f(0.72, 0.85, 1.0), step(0.9, r2)), fract(rnd * 3.3));
      if (st == 4.0) { wc = vec3f(1.0, 0.85, 0.65); }
      if (ld) { wc = ldc(); }
      if (kind == 1) {
        wc = mix(vec3f(1.0, 0.66, 0.33), vec3f(1.0, 0.88, 0.72), step(0.4, fract(sg * 29.0))) * 1.25;
      }
      // откос
      if (d2 > 0.0 && dp > 0.03 && kind != 3) {
        var n: vec3f;
        if (abs(q.x) > wh) {
          n = -sign(q.x) * T;
        } else if (q.y < sy) {
          n = vec3f(0, 1, 0);
        } else {
          n = vec3f(0, -1, 0);
        }
        la = wall * 1.05;
        ln_ = n;
        lo = 0.55;
        rv = select(0.0, 0.26, kind < 2);
      } else {
        if (kind == 2) {
          var w: vec3f;
          if (sd < 0.5) {
            w = lin(vec3f(0.36, 0.22, 0.13));
          } else {
            w = lin(vec3f(0.2, 0.24, 0.22));
          }
          if (st == 7.0) { w = lin(mix(vec3f(0.35, 0.4, 0.42), vec3f(0.45, 0.3, 0.2), r2)); }
          let f = vec2f(fract((q.x + wh) / wh), fract(q.y * 1.1));
          let b = min(min(f.x, 1.0 - f.x) * wh, min(f.y, 1.0 - f.y) * 0.9);
          w *= 0.7 + 0.5 * smoothstep(0.05, 0.1, b);
          if (abs(q.x) < 0.015) { w *= 0.3; }
          if (old && q.y > sy + hh - 0.75) { w = vec3f(0.02, 0.024, 0.03) + uNight * vec3f(0.5, 0.3, 0.12); }
          {
            let e = vec2f(q.x - wh * 0.3, q.y - sy - 1.45);
            let n = floor(e.y / 0.24);
            if (abs(n) < 2.0 && px < 0.05 && h2(vec2f(n, rnd * 77.0)) < 0.45) {
              w = mix(
                w,
                vec3f(0.6, 0.59, 0.55),
                bx(vec2f(e.x - (h2(vec2f(n, rnd)) - 0.5) * 0.2, fract(e.y / 0.24) * 0.24 - 0.12), vec2f(0.075, 0.1), px)
              );
            }
            w = mix(w, vec3f(0.35), bx(vec2f(abs(q.x) - 0.12, q.y - sy - 1.1), vec2f(0.03, 0.12), px));
          }
          la = w;
          gl = false;
        }
        if (kind == 2 && k_ > 0.0 && st != 9.0) {
          var w: vec3f;
          if (st == 7.0) {
            var chosen14: vec3f;
            if (r2 < 0.3) {
              chosen14 = vec3f(0.46, 0.48, 0.5);
            } else if (r2 < 0.55) {
              chosen14 = vec3f(0.36, 0.43, 0.38);
            } else if (r2 < 0.8) {
              chosen14 = vec3f(0.43, 0.33, 0.27);
            } else {
              chosen14 = vec3f(0.36, 0.42, 0.5);
            }
            w = lin(chosen14);
          } else {
            var chosen15: vec3f;
            if (rs_ < 0.4) {
              chosen15 = vec3f(0.8, 0.81, 0.82);
            } else if (rs_ < 0.7) {
              chosen15 = vec3f(0.45, 0.5, 0.56);
            } else {
              chosen15 = vec3f(0.32, 0.4, 0.52);
            }
            w = lin(chosen15);
          }
          var chosen16: f32;
          if (st == 7.0) {
            chosen16 = 1.0
              - 0.35 * smoothstep(-0.03, 0.0, max(abs(abs(q.x) - wh * 0.5) - wh * 0.42, abs(q.y - sy - hh * 0.5) - hh * 0.46));
          } else {
            chosen16 = 1.0 - 0.25 * smoothstep(0.06, 0.02, abs(fract(q.y / 0.5) - 0.5) * 0.5) * smoothstep(0.12, 0.04, px);
          }
          w *= chosen16;
          if (st == 7.0 && abs(q.x) < 0.012 + px * 0.3) { w *= 0.35; }
          la = w * (0.8 + 0.3 * n2(p * 2.0));
          lo = 0.7;
          gl = false;
        }
        if (kind == 3) {
          let gz = st == 3.0 || ty == 7.0 || h2(vec2f(ii * 3.0 + sd * 17.0, jj)) < 0.62;
          var pw: vec3f;
          if (ty > 0.0) {
            pw = hpw();
          } else if (st == 3.0) {
            pw = wall;
          } else {
            pw = mix(vec3f(0.62, 0.64, 0.62), lin(vec3f(h1(sd * 91.0), 0.6, h1(sd * 53.0) + 0.2)), 0.35);
          }
          if (c.y < select(1.05, 0.7, v7 == 3.0)) {
            la = pw * select(1.0, 0.75, fract(c.x * 5.0) < 0.06);
            lo = 1.0;
            ls_ = S;
            gl = false;
          } else if (!gz) {
            la = wall * 0.8;
            if (d2 > 0.0) {
              ln_ = select(vec3f(0, -1, 0), -sign(q.x) * T, abs(q.x) > wh);
              lo = 0.4;
            } else {
              let w = step(abs(q.x + 0.35), 0.42) * step(q.y, 2.2);
              lo = 0.35;
              lk = 1.0 - w;
              g = envN * 0.12 + vec3f(0.012);
              if (px < 0.1 && fract(rnd * 19.0) < 0.55) {
                let n = floor(q.x / 0.42);
                let a = h2(vec2f(n, rnd * 61.0));
                let u = abs(fract(q.x / 0.42) - 0.5) * 0.42;
                let y = 2.25 - q.y;
                if (a > 0.3 && y > 0.0 && y < 0.35 + 0.75 * a && u < 0.19 - 0.04 * fract(a * 9.0)) {
                  la = lin(select(
                    vec3f(0.3 + 0.5 * fract(a * 31.0), 0.35 + 0.3 * fract(a * 47.0), 0.4 + 0.4 * fract(a * 71.0)),
                    vec3f(0.86, 0.85, 0.82),
                    a > 0.65
                  ));
                  lo = 0.7;
                  lk = 1.0;
                }
              }
            }
            gl = false;
          } else {
            q = c;
          }
        }
        if (gl) {
          // переплёт
          let fw = 0.045 + px * 0.4;
          let z = vec2f(q.x, q.y - sy);
          var fr = min(wh - abs(z.x), min(z.y, hh - z.y));
          if (arched) { fr = min(fr, -wd(q)); }
          var ln = fr;
          if (kind == 0 && old) {
            ln = min(ln, abs(z.x) - 0.01);
            ln = min(ln, abs(z.y - hh * 0.68) - 0.01);
          } else if (kind == 1) {
            ln = min(ln, abs(z.y - hh * 0.74));
            ln = min(ln, abs(abs(z.x) - wh * 0.36) + 0.012);
          } else if (kind == 3) {
            ln = min(ln, abs(fract(z.x / 0.75 + 0.5) - 0.5) * 0.75);
            ln = min(ln, abs(z.y - 1.05));
          } else if (st == 4.0) {
            ln = min(ln, 0.5);
          } else if (st == 5.0) {
            ln = min(ln, min(abs(fract(z.x / 0.5) - 0.5) * 0.5, abs(fract(z.y / 0.6) - 0.5) * 0.6) + 0.015);
          } else if (dr && z.x < -wh) {
            let x = 0.36 - abs(z.x + wh + 0.36);
            ln = select(min(x, sy + hh - q.y), 0.0, q.y < 0.8);
          } else {
            ln = min(ln, abs(z.x - wh * 0.25) - 0.01);
          }
          if (k_ == 1.0 && st == 4.0 && hh > 3.0) {
            ln = min(ln, min(abs(fract(z.x / 1.5) - 0.5) * 1.5, abs(fract((z.y - 2.6) / 2.2 + 0.5) - 0.5) * 2.2) + 0.012);
          }
          let f = smoothstep(fw + px * 0.5, fw - px * 0.5, ln) * smoothstep(0.5, 0.12, px);
          var fc: vec3f;
          if (old) {
            if (fract(sd * 13.0) < 0.55) {
              fc = vec3f(0.66, 0.65, 0.6);
            } else {
              fc = lin(vec3f(0.34, 0.22, 0.15));
            }
          } else if (kind == 1) {
            fc = vec3f(0.05);
          } else if (st == 4.0) {
            fc = vec3f(0.1, 0.11, 0.12);
          } else if (st == 5.0) {
            fc = vec3f(0.27, 0.28, 0.28);
          } else {
            fc = vec3f(0.7);
          }
          // каждое стекло стоит со своим наклоном, старое ещё и волнистое: отражение ломается на переплёте
          var pn: vec2f;
          if (kind == 1) {
            pn = vec2f(floor(z.x / wh * 1.39 + 0.5), step(hh * 0.74, z.y));
          } else if (kind == 3) {
            pn = vec2f(floor(z.x / 0.75 + 0.5), step(1.05, z.y));
          } else if (old) {
            pn = vec2f(step(0.0, z.x), step(hh * 0.68, z.y));
          } else {
            pn = vec2f(step(wh * 0.25, z.x), 0.0);
          }
          let od = old && kind == 0;
          let pr = h2(pn + rnd * 97.0);
          let pq = fract(pr * 57.3);
          var chosen17: f32;
          if (od) {
            chosen17 = 0.026;
          } else if (kind == 1) {
            chosen17 = 0.01;
          } else {
            chosen17 = 0.02;
          }
          var tl = (vec2f(pr, pq) - 0.5) * chosen17;
          if (px < 0.12) {
            let w = mtg(13.0, p * select(0.03, 0.075, od) + pr, pX * 0.075, pY * 0.075);
            tl += (w.bg - 0.5) * select(0.004, 0.006, od) * smoothstep(0.12, 0.05, px);
          }
          let nj = normalize(N + T * tl.x + vec3f(0, tl.y, 0));
          let r = reflect(-V, nj);
          var F = 0.17 + 0.83 * pow(1.0 - max(dot(V, nj), 0.0), 4.5);
          if (st == 4.0) { F = max(F, 0.32); }
          F *= 1.0 - 0.55 * uNight * min(on, 1.0);
          var rf: vec3f;
          if (px > 0.35 && UF) {
            rf = envN;
          } else {
            rf = oppo(p, r, N, T, envN);
          }
          if (ls > 0.0) {
            let s = max(dot(r, uSun), 0.0);
            rf += uSunC * S * (pow(s, 900.0) * 5.0 + pow(s, 60.0) * 0.12);
          }
          // комната за стеклом
          let rq = q - Vt.xy / Vt.z * 1.8;
          let dk = smoothstep(3.0, 0.0, abs(rq.x) + abs(rq.y - sy) * 0.5);
          var cu: f32;
          if (kind == 1 || st == 5.0) {
            cu = 0.0;
          } else {
            cu = step(wh * (0.3 + r2 * 0.6), abs(z.x)) * step(0.3, rnd)
              + step(hh * (0.55 + 0.4 * r2), z.y) * step(rnd, 0.2)
              + select(0.0, 0.75, rnd > 0.72);
          }
          cu = min(cu, 1.0);
          // фитолампа над рассадой
          var tv = 0.0;
          if (kind == 0 || kind == 3) {
            if (fract(r2 * 13.7) < 0.022) {
              wc = vec3f(0.95, 0.22, 1.0);
              on *= 1.3;
            } else if (on < 0.3 && fract(r2 * 29.0) < 0.09 * step(0.02, uLit)) {
              let a = uTime * 2.3 + rnd * 90.0;
              tv = 0.35 + 0.65 * mix(h1(floor(a)), h1(floor(a) + 1.0), smoothstep(0.0, 0.3, fract(a)));
            }
          }
          let day = uAmbT * 0.55 + uSunC * (0.05 + 0.2 * ls * max(St.z, 0.0));
          var in_: vec3f;
          if (px > 0.16) {
            in_ = select(
              vec3f(0.03, 0.028, 0.025) * (uAmbT * 1.4 + uSunC * 0.12) * (0.4 + dk)
              + uNight * (wc * on * (0.35 + 1.1 * dk) * (0.45 + 0.55 * fract(rnd * 11.0)) + vec3f(0.12, 0.2, 0.42) * tv),
              wc * on * mix(0.13, 1.5, uNight) * (0.6 + 0.7 * fract(rnd * 11.0)),
              kind == 1
            );
          } else {
            in_ = room(
              q,
              Vt,
              rnd,
              select(on * (0.55 + 0.6 * fract(rnd * 11.0)), on, kind == 1),
              wc,
              tv,
              day,
              px,
              sg,
              (cycle(ii, 3.0) - 1.0) * bw,
              sy
            );
          }
          {
            let fo = 0.5 + 0.5 * sin(z.x * (30.0 + 20.0 * r2) + rnd * 9.0 + sin(z.y * 2.0 + rnd * 7.0) * 0.7);
            let sm_ = smoothstep(0.05, 0.02, px);
            var ct = mix(
              vec3f(0.72, 0.68, 0.6),
              lin(mix(vec3f(0.72, 0.42 + 0.2 * r2, 0.36), vec3f(0.4, 0.5 + 0.2 * rnd, 0.52), step(0.9, r2))),
              step(0.8, r2)
            );
            ct *= mix(0.85, 0.55 + 0.5 * fo, sm_);
            in_ = mix(
              in_,
              ct * (day * 0.75 * oc_ * oc_ + uNight * (wc * on * (0.3 + 0.55 * dk) + vec3f(0.12, 0.2, 0.42) * tv * 0.6)),
              cu * select(0.93, 0.8, rnd > 0.72)
            );
          }
          // гирлянда в окне
          if (kind == 0 && px < 0.05 && st != 5.0) {
            let f = smoothstep(0.05, 0.02, px);
            if (uNight > 0.2 && fract(rnd * 83.0) < 0.13) {
              let g = vec2f(wh - 0.07 - abs(z.x), z.y);
              let u = select(z.x + 3.0, z.y + sign(z.x) * 7.0, g.x < hh - g.y);
              let o = min(g.x, hh - 0.1 - g.y) - 0.03 * sin(u * 9.0) - 0.02;
              let n = floor(u / 0.13);
              let k = vec2f((fract(u / 0.13) - 0.5) * 0.13, o);
              let b = select(1.0, 0.0, fract(rnd * 7.7) < 0.5);
              let tw = 0.45 + 0.55 * step(0.35, fract(h1(n + rnd * 50.0) + uTime * 0.35));
              var l: vec3f;
              if (b < 0.5) {
                l = vec3f(1.0, 0.55, 0.16);
              } else {
                l = lin(0.5 + 0.5 * cos(6.28 * (n * 0.21 + vec3f(0, 0.33, 0.67))));
              }
              in_ += l * tw * uNight * (3.0 * smoothstep(0.028 + px * 0.5, 0.006, length(k))
                + 0.25 * smoothstep(0.14, 0.0, length(k))) * f;
            }
          }
          if (kind == 3 && ty < 6.5 && px < 0.1) {
            let n = floor(q.x / 0.34);
            let a = h2(vec2f(n, rnd * 43.0));
            let y = q.y - 1.05;
            var m: f32;
            if (a > 0.35) {
              m = step(y, (a - 0.3) * select(0.45, 1.3, fract(rnd * 31.0) < 0.4)) * step(
                0.02,
                abs(abs(fract(q.x / 0.34) - 0.5) - 0.5) * 0.34
              );
            } else {
              m = 0.0;
            }
            in_ = mix(
              in_,
              lin(select(
                vec3f(0.25 + 0.6 * fract(a * 17.0), 0.3 + 0.4 * fract(a * 37.0), 0.3 + 0.5 * fract(a * 59.0)),
                vec3f(0.62, 0.47, 0.3),
                a > 0.8
              )) * (day * 0.9 + uNight * (on * wc * 0.4 + 0.01)),
              m * smoothstep(0.1, 0.05, px)
            );
          }
          if (st == 4.0) { in_ += base * 0.05; }
          g = mix(in_, rf, F);
          gk = F * smoothstep(0.45, 0.2, px);
          la = fc;
          lo = 0.75;
          lk = f;
          if (kind == 0 && uWinter > 0.0) { sn = uWinter * 0.6 * smoothstep(0.12, 0.05, z.y); }
          gk *= (1.0 - clamp(lk, 0.0, 1.0)) * (1.0 - clamp(sn, 0.0, 1.0));
        }
      }
      g = mix(g, litS(la, ln_, lo * oc_, ls_, L0 * (ln_.y * 0.43 + 1.0)), lk);
      g = mix(g, vec3f(0.8, 0.85, 0.95) * uAmbT, sn);
      g += wall * wc * (on * uNight * rv);
#endif
#ifndef LITE
      if (v7 > 0.5 && kind == 3 && !bay) {
        let l1 = litS(vec3f(1), N, 1.0, S, L0);
        if (gl) { g += select(vec3f(0.07, 0.075, 0.08), vec3f(0.1, 0.115, 0.12), v7 == 3.0) * l1; }
        let z = smoothstep(0.3, 0.8, px);
        if (z > 0.0) {
          g = mix(
            g,
            mix(
              hpw() * l1,
              mix(vec3f(0.03) * uAmbT * 1.4 + vec3f(1.0, 0.62, 0.3) * uNight * 0.8 * step(liv(rnd), uLit * 0.75), envN, 0.16),
              select(0.58, 0.68, v7 == 3.0)
            ),
            z
          );
        }
      }
#endif
      col = mix(col, g, mask);
      gk *= mask;
    }
    if (uWl > -1.0) {
      let h = vP.y - uWl - 0.25 * n2(vec2f(dot(vP.xz, vec2f(1.3)), uTime * 0.4)) - 0.12;
      col *= mix(0.42, 1.0, smoothstep(0.0, 0.35, h));
    }
  }
  O = vec4f(col, select(1.0, -min(gk, 0.95), uSsr > 0.5 && gk > 0.03));
#endif
}
