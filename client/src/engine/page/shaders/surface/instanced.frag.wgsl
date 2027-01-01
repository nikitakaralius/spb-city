// освещение инстансов
#include "../common/building-palette.wgsl"
in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: f32;
out O: vec4f;

fn main() {
#include "../common/clip-discard.wgsl"
#ifdef DEPTH
  O = vec4f(1);
#else
  // свет и небо в отражении вставлены в код по одному разу: каждая копия — лишние доли секунды сборки шейдера. Ветки только готовят
  // слагаемые: (свет·qk + ad) + небо·ew
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  var c = vK.rgb;
  var ad = vec3f(0);
  var ew = vec3f(0);
  var ao = 1.0;
  var qk = 1.0;
  var ro = 0.0;
  var lt = true;
  var un = true;
#if !defined(TREE) && !defined(MAN) && !defined(CAR) && !defined(HOME)
  var tr_ = 0.0;
  if (abs(vK.w - 0.23) < 0.01) {
    c = vec3f(floor(vS / 65536.0), floor(cycle(vS, 65536.0) / 256.0), cycle(vS, 256.0)) / 255.0;
    c *= c;
    let m = mtP(0.0, vP, &N, 2.0, 0.6);
    c *= (1.0 + 0.5 * (m.w - 0.5)) * 1.22 * mix(1.0, m.z, 0.45);
    c *= mix(1.0, 0.72, max(-vN.y, 0.0));
    if (vN.y > 0.7) { c *= 0.85; }
    tr_ = 1.0;
  }
#endif
#ifdef HOME
  if (vK.w > 0.25 && vK.w < 0.35) {
    let F = 0.1 + 0.8 * pow(1.0 - max(dot(N, V), 0.0), 4.0);
    c = vec3f(0.07, 0.075, 0.08);
    ao = 0.8;
    qk = 1.0 - F;
    ad = vec3f(1.0, 0.6, 0.28) * uNight * 0.5 * step(fract(vS * 7.7), 0.4) * qk;
    ew = vec3f(F);
    un = false;
  }
  if (vK.w > 0.1 && vK.w < 0.25) {
    c = bpal(vS) * (0.85 + 0.15 * step(0.12, fract(select(0.0, dot(vP.xz, vec2f(N.z, -N.x)), abs(N.z) + abs(N.x) > 0.5) * 6.0)));
  }
#endif
  if (abs(vK.w - 0.66) < 0.015) {
    let u = vK.xy;
    let q = fract(vS * vec3f(7.3, 17.1, 29.7) + vK.z * 3.3);
    let a = lin(0.25 + 0.65 * q);
    let b = lin(0.9 - 0.6 * q.yzx);
    c = mix(a, b, smoothstep(0.01, -0.01, length(vec2f(u.x - 0.35 - 0.3 * q.y, (u.y - 0.62) * 1.6)) - 0.2 - 0.18 * q.x));
    if (u.y < 0.34) {
      c = mix(
        a * 0.6,
        vec3f(0.75),
        step(abs(fract(u.y * 11.0) - 0.5), 0.2) * step(0.1, u.x) * step(
          u.x,
          0.35 + 0.55 * fract(q.z * 9.0 + floor(u.y * 11.0) * 0.37)
        )
      );
    }
    ad = c * uNight * 1.2;
    un = false;
  }
  if (vK.w > 0.85) {
    let t = fract(uTime / 30.0 + vS);
    let r = vK.r > 0.5;
    let g = vK.g > 0.5;
    var on: bool;
    if (r && !g) {
      on = t < 0.5;
    } else if (g && !r) {
      on = t > 0.54 && t < 0.94;
    } else {
      on = (t >= 0.5 && t <= 0.54) || t >= 0.94;
    }
    ad = c * select(0.05, mix(3.0, 6.0, uNight), on);
    un = false;
    lt = false;
  }
  if (vK.w > 0.6 && vK.w < 0.8 && un) {
    ad = c * mix(0.8, 9.0, uNight);
    un = false;
    lt = false;
  }
  if (un) {
    if (abs(vK.w - 0.4) < 0.02) {
      let px = max(length(dpdx(vP)), length(dpdy(vP)));
      var q = vec2f(select(vP.x, vP.z, abs(N.x) > abs(N.z)), vP.y) * vec2f(3.9, 13.0);
      q.x += 0.5 * cycle(floor(q.y), 2.0);
      let f = fract(q);
      let j = min(min(f.x, 1.0 - f.x) * 3.3, min(f.y, 1.0 - f.y));
      let r = h2(floor(q));
      let b = mix(vec3f(0.3, 0.13, 0.08), vec3f(0.42, 0.24, 0.15), r) * (0.7 + 0.5 * n2(vP.xy * 2.0 + vP.z));
      if (vS > 0.94) {
        c = vec3f(0.34, 0.33, 0.315) * (0.8 + 0.35 * n2(vP.xy * 1.3 + vP.z));
      } else {
        c = mix(mix(vec3f(0.42, 0.38, 0.33), b, smoothstep(0.05, 0.16, j)), vec3f(0.33, 0.2, 0.14), smoothstep(0.02, 0.08, px));
      }
    }
    if (uWinter > 0.0 && N.y > 0.7 && (vK.w < 0.3 || vK.w > 0.6 || abs(vK.w - 0.4) < 0.02)) {
      c = mix(c, vec3f(0.8, 0.85, 0.93), uWinter * 0.8);
    }
    if (abs(vK.w - 0.51) < 0.01) {
      let m = mtP(2.0, vP, &N, 1.4, 0.25);
      c *= (0.45 + 1.0 * m.w) * mix(0.6, 1.0, smoothstep(0.0, 0.9, vP.y));
    }
    if (abs(vK.w - 0.48) < 0.01) {
      let m = mtP(0.0, vP, &N, 1.6, 0.5);
      let g = smoothstep(0.35, 0.8, m.w * 0.6 + 0.3 * N.y + 0.25);
      c = mix(c * 0.6, vec3f(0.16, 0.27, 0.22), g * 0.6) * (0.6 + 0.7 * m.w) * mix(1.0, 0.5, max(-N.y, 0.0));
    }
    // уличная мелочь: потёртая краска, грязь у земли и блик
#if !defined(TREE) && !defined(MAN) && !defined(CAR) && !defined(HOME)
    if (tr_ > 0.5) {
      let h = length(N.xz);
      ao = 0.92;
      var chosen: f32;
      if (h > 0.3) {
        chosen = max(0.3 - 0.7 * dot(N.xz / h, uSun.xz), 0.0);
      } else if (N.y < 0.0) {
        chosen = 0.6;
      } else {
        chosen = 0.3;
      }
      ad = c * uSunC * vec3f(0.118, 0.094, 0.065) * chosen;
    } else if (vK.w < 0.3) {
      let w = nz(vec2f(vP.x + vP.z, vP.y) * 3.1);
      c *= (0.72 + 0.5 * w.r) * mix(0.62, 1.0, smoothstep(-0.1, 0.55, vP.y + (w.g - 0.5) * 0.7));
      ro = mix(0.3 + 0.35 * w.g, 0.22, uWet);
      ew = vec3f(glR(N, V, ro, 0.045, 1.0));
    }
#endif
    if (abs(vK.w - 0.48) < 0.01) {
      qk = 0.8;
      ew = vec3f(0.13, 0.11, 0.08) * (0.4 + 0.6 * smoothstep(-0.3, 0.4, reflect(-V, N).y));
    }
    if (abs(vK.w - 0.55) < 0.02) {
      ad += c * vec3f(1.0, 0.8, 0.55) * uNight * (0.1 + 0.1 * N.y + 0.12 * max(0.0, -N.y));
    }
  }
  var q_ = ad;
  if (lt) {
    var S: f32;
    if (dot(N, uSun) > 0.0) {
      S = shadow(vP, N);
    } else {
      S = 0.0;
    }
    q_ += litS(c, N, ao, S, lamps(vP, N)) * qk;
    if (ro > 0.0) { q_ += uSunC * (glS(N, V, ro, 0.045) * S); }
    if (ew.r > 0.0) { q_ += env(normalize(reflect(-V, N) + N * ro * ro)) * ew; }
  }
  O = vec4f(q_, 1.0 - min(Rk, 0.95));
#endif
}
