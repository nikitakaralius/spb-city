// фрагментный шейдер кроны и коры
#include "./wind-gust.wgsl"
in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: vec4f;
out O: vec4f;
uniform uTa: texture_2d<f32>;
uniform uMs: f32;

// качаются на ветру: сглаживание по кадрам копит их меньше
const uLv = 0.2;
#ifdef BAKE
uniform uBk: mat4x4f;
#endif

fn main() {
  let sp = vS.x;
  let s = vS.y;
  var al = 1.0;
  var sn = 0.0;
#ifndef BAKE
#include "../../shaders/common/clip-discard.wgsl"
  if (vS.w < 1.0 && ign(fragCoord.xy) >= vS.w) { discard; return; }
#endif
  let cd = vK.w > 0.05 && vK.w != 2.0;
  if (vK.w == 2.0 && vS.z > -1.5 && abs(vK.x - 0.5) > 0.46 * sin(3.14 * pow(vK.y, 0.75))) { discard; return; }
  var x = vec4f(0.5, 0.5, 0.2, 1);
  if (cd) {
    x = textureSample(uTa, uTaSampler, vT);
    x = vec4f(x.rgb / max(x.a, 0.02), x.a);
#ifdef DEPTH
    if (x.a < 0.42) { discard; return; }
#else
    let e = vT * f32(vec2i(textureDimensions(uTa)).x);
    let e0 = dpdx(e);
    let e1 = dpdy(e);
    let m = 0.5 * log2(max(dot(e0, e0), dot(e1, e1)));
    al = x.a * (1.0 + max(m, 0.0) * 0.22);
    if (uWinter > 0.5 && sp == 4.0) {
      sn = smoothstep(
        -0.03,
        0.13,
        0.17
        + 0.12 * fract(vK.w * 37.0 + s * 9.0)
        - abs(vK.x - 0.5) * (0.75 + 0.5 * vK.y)
        - 0.16 * vK.y
        + (n2(vT * 70.0 + s * 70.0) - 0.5) * 0.34
        + (n2(vT * 210.0) - 0.5) * 0.16
      );
      al = max(al, sn * smoothstep(0.22, 0.42, textureSampleBias(uTa, uTaSampler, vT, 3.0).a));
    }
#ifndef BAKE
    let gn = normalize(cross(dpdx(vP), dpdy(vP)));
    if (vK.w < 1.5) {
      al *= smoothstep(select(0.1, 0.02, sp == 4.0), select(0.42, 0.09, sp == 4.0), abs(dot(gn, normalize(uCam - vP))));
    }
    al *= smoothstep(0.8, 2.3, distance(uCam, vP));
    al = clamp((al - 0.45) / max(fwidth(al), 0.06) + 0.5, 0.0, 1.0);
    if (al < select(0.5, 0.03, uMs > 0.5 && uClip < 0.5)) { discard; return; }
#else
    if (x.a < select(0.45, 0.32, uWinter > 0.5 && sp != 4.0)) { discard; return; }
#endif
#endif
  }
#ifdef DEPTH
  O = vec4f(1);
#else
  var N = normalize(vN);
  var ao = vK.z;
  var b = x.b;
  var lf = 0.0;
  var c: vec3f;
  // 1 — лист на земле, 2 — летящий, 3 — капля; свет и небо — в конце, один раз на весь шейдер
  var md = 0;
#ifndef BAKE
  if (vK.w > 2.4) {
    N = normalize(vec3f(x.r - 0.5, 1.1, x.g - 0.5));
    let q = fract(s * 17.0 + floor(b * 13.0) * 0.37);
    var chosen: vec3f;
    if (sp == 1.0) {
      chosen = mix(vec3f(0.55, 0.17, 0.03), vec3f(0.62, 0.36, 0.04), q);
    } else if (sp == 2.0) {
      chosen = vec3f(0.5, 0.36, 0.05);
    } else {
      chosen = mix(vec3f(0.6, 0.4, 0.045), vec3f(0.42, 0.24, 0.04), q * q);
    }
    c = chosen * (0.35 + 0.8 * b) * (1.0 - 0.3 * uWet);
    ao = 0.9;
    md = 1;
  }
#endif
#ifdef BAKE
  if (vK.w > 1.5) {
    discard;
    return;
  }
#else
  else if (vK.w > 1.5) {
    md = select(2, 3, vS.z < -1.5);
    ao = 1.0;
  }
#endif
  if (md < 1) {
    if (cd) {
      let q0 = dpdx(vP);
      let q1 = dpdy(vP);
      let t0 = dpdx(vT);
      let t1 = dpdy(vT);
      var Tn = normalize(q0 * t1.y - q1 * t0.y + 1.0e-9);
      var Bn = normalize(q1 * t0.x - q0 * t1.x + 1.0e-9);
      if (t0.x * t1.y - t0.y * t1.x < 0.0) {
        Tn = -Tn;
        Bn = -Bn;
      }
      let r = x.rg * 2.0 - 1.0;
      let W = Tn * r.x - Bn * r.y;
      if (uWinter > 0.5) {
        if (sp != 4.0) {
          b += 0.24;
        } else {
          b = clamp(b * 0.7 + 0.1, 0.41, 0.6);
        }
        let w = smoothstep(0.02, 0.34, W.y);
        var chosen2: f32;
        if (sp == 4.0) {
          chosen2 = 0.84 + 0.14 * n2(vT * 190.0);
        } else {
          chosen2 = 0.95;
        }
        b = mix(b, chosen2, select(w * 0.9, sn, sp == 4.0));
        N = normalize(N * 0.6 + W);
      } else {
        N = normalize(N + W * 0.75);
      }
      if (uWinter < 0.5) {
        let l = smoothstep(0.3, 0.42, b);
        b = mix(b, 0.4 + max(b - 0.4, 0.0) * (0.35 + 0.65 * ao), l);
      }
    } else {
      // кора
      let u = vec2f(vK.x * 6.0, vK.y);
      var r: f32;
      if (sp == 2.0) {
        r = n2(vec2f(vK.x * 5.0, vK.y * 7.0));
        let k = (1.0 - smoothstep(0.5, 1.0, vK.z)) * 0.85
          + smoothstep(0.66, 0.74, r)
          + smoothstep(1.6, 0.2, vK.y) * n2(u * vec2f(3.0, 5.0));
        b = mix(0.3, 0.02, clamp(k, 0.0, 1.0));
      } else {
        r = n2(u * vec2f(4.0, 1.6) + n2(u * 3.0) * 0.8);
        b = 0.05 + 0.3 * r * r;
        N = normalize(N + vec3f(dpdx(r), 0.0, dpdy(r)) * 0.0);
      }
      if (uWinter > 0.5) {
        b = mix(b, 0.95, smoothstep(0.35, 0.7, N.y + 0.25 * n2(vP.xz * 7.0 + vP.y * 3.0)));
      }
    }
  }
#ifdef BAKE
  let n_ = normalize(vec3f(uBk[0][0], uBk[1][0], uBk[2][0])) * 1.0;
  let u_ = normalize(vec3f(uBk[0][1], uBk[1][1], uBk[2][1]));
  O = vec4f(dot(N, n_) * 0.5 + 0.5, dot(N, u_) * 0.5 + 0.5, b, 1);
#else
  if (md != 1) {
    c = tcol(select(sp, 0.0, md > 1 && sp == 4.0), select(s, fract(s + vK.w * 3.1), md > 1), select(b, 0.85, md > 1), &lf);
  }
  if (md == 2) { lf = 1.0; }
  let V = normalize(uCam - vP);
  if (md < 1) {
    if (vS.z == 9.0 && b > 0.72 && uWinter < 0.5) {
      c = mix(
        vec3f(0.34, 0.16, 0.42),
        mix(vec3f(0.62, 0.5, 0.7), vec3f(0.72, 0.7, 0.72), step(0.7, fract(s * 11.0))),
        (b - 0.7) * 3.0
      );
    }
    if (vS.z == 15.0 && b > 0.72) {
      let q = fract(s * 13.0 + step(0.15, vK.w) * 0.31 + step(0.25, vK.w) * 0.4);
      var f: vec3f;
      if (q < 0.2) {
        f = vec3f(0.62, 0.03, 0.03);
      } else if (q < 0.36) {
        f = vec3f(0.75, 0.45, 0.02);
      } else if (q < 0.52) {
        f = vec3f(0.72, 0.7, 0.66);
      } else if (q < 0.7) {
        f = vec3f(0.3, 0.07, 0.42);
      } else if (q < 0.86) {
        f = vec3f(0.7, 0.16, 0.3);
      } else {
        f = vec3f(0.75, 0.22, 0.02);
      }
      c = select(f * (0.35 + 0.8 * (b - 0.2)), vec3f(0.6, 0.4, 0.03), b < 0.79);
    }
    if (!cd && sp < 5.5) {
      var M = N;
      let k = mtP(14.0, vP, &M, select(1.3, 0.9, sp == 2.0), select(1.4, 0.5, sp == 2.0));
      N = normalize(mix(N, M, 1.0 - uWinter * 0.6));
      c *= select(mix(0.3, 1.55, k.z) * (0.75 + 0.5 * k.w), 0.8 + 0.35 * k.z, sp == 2.0);
    }
    // стена шпалеры: сплошная мелкая листва из клетки 14
    if (sp == 6.0 && !cd) {
      var T1: vec3f;
      if (N.y > 0.7) {
        T1 = vec3f(1, 0, 0);
      } else {
        T1 = normalize(vec3f(-N.z, 0.0, N.x) + 1.0e-5);
      }
      let B1 = select(vec3f(0, 1, 0), vec3f(0, 0, 1), N.y > 0.7);
      let u = vec2f(dot(vP, T1), dot(vP, B1)) * 2.7;
      let g0 = dpdx(u) * 0.25;
      let g1 = dpdy(u) * 0.25;
      let f = fract(u);
      var t = textureSampleGrad(uTa, uTaSampler, (vec2f(2.0, 3.0) + 0.004 + 0.992 * f) * 0.25, g0, g1);
      t = vec4f(t.rgb / max(t.a, 0.02), t.a);
      let k = n2(u * 0.8);
      b = mix(0.42, t.b, smoothstep(0.35, 0.65, t.a));
      b = clamp(0.6 + (b - 0.6) * 1.3, 0.3, 1.0);
      N = normalize(N + (T1 * (t.r - 0.5) + B1 * (t.g - 0.5)) * 1.3 + (T1 * (k - 0.5) + B1 * (n2(u * 0.8 + 9.0) - 0.5)) * 0.5);
      lf = 0.75;
      c = mix(vec3f(0.036, 0.074, 0.02), vec3f(0.115, 0.105, 0.024), uAut * (0.55 + 0.45 * k)) * (0.25 + 1.05 * (b - 0.4) * 1.5) * (0.75
        + 0.5 * k) * (0.55 + 0.45 * vK.z * 1.2);
      if (uWinter > 0.01) {
        c = mix(
          c,
          mix(
            vec3f(0.05, 0.036, 0.025) * (0.5 + b),
            vec3f(0.7, 0.76, 0.86),
            max(step(0.8, N.y), smoothstep(0.84, 1.05, b + 0.25 * N.y))
          ),
          uWinter
        );
      }
    }
    if (sp == 8.0 && !cd) { c = vec3f(0.1, 0.068, 0.045) * (0.6 + 0.8 * n2(vP.xz * 9.0)); }
    if (!cd) {
      c *= 1.0 - 0.45 * uWet;
      if (sp != 2.0 && sp < 5.5 && uWinter < 0.5) {
        c = mix(
          c,
          vec3f(0.05, 0.075, 0.02),
          0.7 * smoothstep(1.4, 0.1, vP.y + n2(vP.xz * 5.0 + vP.y * 4.0) * 1.2) * smoothstep(0.0, 0.7, -N.z + 0.3)
        );
      }
    }
    ao = select(0.75, 0.3 + 0.7 * ao, cd);
  }
  var q: vec3f;
  if (md == 3) {
    q = vec3f(0);
  } else {
    q = tlit(c, lf, N, V, vP, vP + uSun * select(0.0, 1.9, md < 1 && cd && sp < 4.5), ao);
  }
  var ek: f32;
  if (md == 3) {
    ek = 0.8;
  } else if (md < 1 && uWet > 0.05) {
    ek = uWet * (0.03 + 0.12 * pow(1.0 - max(dot(N, V), 0.0), 3.0));
  } else {
    ek = 0.0;
  }
  if (ek > 0.0) { q += env(reflect(-V, N)) * ek; }
  var chosen3: f32;
  if (md > 0) {
    if (md == 1) {
      chosen3 = al;
    } else {
      chosen3 = 1.0;
    }
  } else if (uMs > 0.5) {
    chosen3 = al;
  } else {
    chosen3 = 1.0 + uLv * smoothstep(70.0, 6.0, distance(uCam, vP));
  }
  O = vec4f(q, chosen3);
#endif
#endif
}
