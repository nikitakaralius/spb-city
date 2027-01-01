// освещение салона и его приборов
in vL: vec3f;
in vR: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: vec3f;
out O: vec4f;
uniform uK: array<mat4x4f, 10>;
uniform uAt: texture_2d<f32>;
uniform uDl: vec4f;
uniform uRv: array<vec4f, 3>;

// сколько света идёт из салона наружу по лучу: стёкла пропускают, крыша и стойки нет
fn win(p: vec3f, d_in: vec3f) -> f32 {
  var d = d_in;
  d += vec3f(1.0e-4);
  let tr = select(9.0, (1.33 - p.y) / d.y, d.y > 0.0);
  let ts = (select(-0.7, 0.7, d.x > 0.0) - p.x) / d.x;
  let f = p.z + 0.67 - (p.y - 0.92) * 1.2;
  let fd = d.z - d.y * 1.2;
  let tf = select(9.0, -f / fd, fd < 0.0);
  let b = 1.42 - (p.y - 0.92) * 0.7 - p.z;
  let bd = d.z + d.y * 0.7;
  let tb = select(9.0, b / bd, bd > 0.0);
  let t = min(min(tr, ts), min(tf, tb));
  let q = p + d * t;
  if (t == tr) { return 0.0; }
  let a = smoothstep(0.925, 0.965, q.y) * smoothstep(1.33, 1.29, q.y);
  if (t == ts) {
    return a * smoothstep(0.05, 0.09, q.z + 0.67 - (q.y - 0.92) * 1.2) * (1.0
      - smoothstep(0.36, 0.38, q.z) * smoothstep(0.46, 0.44, q.z)) * smoothstep(1.04, 1.0, q.z);
  }
  return a * smoothstep(0.65, 0.61, abs(q.x) + (q.y - 0.92) * 0.24);
}

fn skyR(r: vec3f) -> vec3f {
  return mix(mix(uAmbB, uHr2, 0.4) * 0.55, sky(vec3f(r.x, abs(r.y), r.z)), smoothstep(-0.02, 0.3, r.y));
}

fn bld(g: vec2f) -> f32 {
  let u = (g - uCtO.xy) / uCtO.z;
  if (max(abs(u.x - 0.5), abs(u.y - 0.5)) > 0.49) { return 0.0; }
  let k = textureSampleLevel(uCt, uCtSampler, u, 0.0) * 64.0;
  return select(0.0, max(k.g * 1.5, k.r * 1.35), k.r > max(4.5, k.g * 0.62));
}

// что видно в зеркале: небо, линия домов с карты города, дорога и машины сзади
fn rear(p: vec3f, r: vec3f, am: f32) -> vec3f {
  let d = mat3x3f(uK[0][0].xyz, uK[0][1].xyz, uK[0][2].xyz) * r;
  let P = vR + uCam;
  var c: vec3f;
  let zt = uDl.w;
  if (am > 0.5) {
    let t = (1.3 - p.z) / max(r.z, 0.05);
    let q = p + r * t;
    let w = smoothstep(0.0, 0.012, 0.6 - (q.y - 0.93) * 0.3 - abs(q.x)) * smoothstep(0.95, 0.965, q.y) * smoothstep(
      1.3,
      1.285,
      q.y
    );
    if (w < 0.01) {
      var chosen: f32;
      if (q.y > 1.29) {
        chosen = 1.6;
      } else if (q.y < 0.95 && abs(q.x) < 0.55) {
        chosen = 0.9;
      } else {
        chosen = 0.5;
      }
      return (mix(uAmbB, uAmbT, 0.3) * 0.05 + uNight * vec3f(0.004, 0.006, 0.005)) * chosen;
    }
  }
  let up = d.y > -0.002;
  var T = select((P.y - zt) / -d.y, 1.0e4, up);
  let day = uAmbT * 0.5 + uSunC * max(uSun.y, 0.0) * 0.5;
  if (up) {
    c = sky(d);
  } else {
    c = vec3f(0.085, 0.085, 0.09) * mix(1.0, 0.55, uWet) * (day + uNight * vec3f(1.0, 0.6, 0.3) * 0.5);
    c = mix(c, vec3f(0.6) * (day + 0.02), uWinter * 0.5);
    if (uWet > 0.05) { c += skyR(vec3f(d.x, -d.y, d.z)) * uWet * 0.35; }
  }
  var s = 9.0;
  var s0 = 5.0;
  var H = 0.0;
  let sd = normalize(vec2f(d.z, -d.x));
  var hw = false;
  for (var i = 0; i < 17 && s < T; i++) {
    H = bld(P.xz + d.xz * s);
    if (H > 0.0) {
      hw = true;
      break;
    }
    s0 = s;
    s *= 1.27;
  }
  if (hw) {
    for (var i = 0; i < 4; i++) {
      let e = (s + s0) * 0.5;
      let h = bld(P.xz + d.xz * e);
      if (h > 0.0) {
        s = e;
        H = h;
      } else {
        s0 = e;
      }
    }
    if (H > P.y + d.y * s && s < T) {
      let g = P.xz + d.xz * s;
      let y = P.y + d.y * s;
      let al = g.x * 0.8 + g.y * 0.6;
      let b = floor(al / 34.0);
      let f = vec2f(al / 2.9, y / 3.4);
      let w = mix(vec3f(0.6, 0.45, 0.24), mix(vec3f(0.62, 0.58, 0.5), vec3f(0.42, 0.5, 0.42), h1(b * 3.7)), h1(b * 1.3));
      let k = smoothstep(230.0, 60.0, s);
      let wn = step(0.3, fract(f.x)) * step(0.72, 1.0 - abs(fract(f.x) - 0.65) * 0.8) * step(0.3, fract(f.y)) * step(
        fract(f.y),
        0.86
      ) * k
        + (1.0 - k) * 0.35;
      var chosen2: f32;
      if (y < 4.2) {
        chosen2 = 0.62;
      } else if (abs(y - 4.6) < 0.4) {
        chosen2 = 1.25;
      } else {
        chosen2 = 1.0;
      }
      c = w * mix(0.8, 1.12, h1(b * 5.1 + 2.0)) * day * (0.5 + 0.3 * smoothstep(-1.0, 1.0, dot(sd, uSun.xz))) * chosen2 * (1.0
        - 0.7 * wn);
      c += wn * uNight * vec3f(1.0, 0.65, 0.3) * mix(0.2, step(0.68, h2(floor(f))), k) * 0.7;
      if (y < 4.0) { c += uNight * vec3f(1.0, 0.7, 0.4) * 0.35; }
      c = mix(c, skyR(vec3f(d.x, 0.05, d.z)), 1.0 - exp(-s * 0.0016));
      T = s;
    }
  }
  for (var i = 0; i < 3; i++) {
    let v = uRv[i];
    if (v.w < 0.5) { continue; }
    let t = (v.y - p.z) / max(r.z, 0.05);
    if (t < 0.0 || t > T + 4.0) { continue; }
    let q = p + r * t;
    let x = (q.x - v.x) / v.w;
    let y = q.y / select(1.0, 2.2, v.w > 1.1);
    let b = smoothstep(0.98, 0.9, abs(x) + max(y - 0.95, 0.0) * 0.45) * step(0.16, y) * smoothstep(1.46, 1.42, y);
    if (b > 0.0) {
      let g_ = fract(v.z * 8.2);
      let k = mix(vec3f(g_ * g_), 0.5 + 0.5 * cos(v.z * 51.0 + vec3f(0, 2, 4)), step(0.6, fract(v.z * 131.0)) * 0.6);
      var chosen3: vec3f;
      if (y > 0.95 && abs(x) < 0.74 && y < 1.38) {
        chosen3 = vec3f(0.03) + skyR(vec3f(0, 0.4, 0)) * 0.18;
      } else {
        chosen3 = k * k * 0.5 * day;
      }
      c = mix(c, chosen3, b);
      let l = smoothstep(0.16, 0.05, length(vec2f(abs(x) - 0.68, (y - 0.66) * 1.1)));
      c += vec3f(1.0, 0.9, 0.7) * l * mix(0.35, 7.0, uNight);
      if (uNight > 0.1) {
        c += vec3f(1.0, 0.85, 0.6) * uNight * 0.5 * exp(-9.0 * length(vec2f(abs(x) - 0.68, y - 0.66)));
      }
    }
  }
  return c * 0.86;
}

fn main() {
  let m = i32(vK.w + 0.5);
  var N = normalize(vN);
  let V = -normalize(vR);
  let P = vR + uCam;
  var c = vK.rgb;
  if (dot(N, V) < 0.0) { N = -N; }
  let K = mat3x3f(uK[0][0].xyz, uK[0][1].xyz, uK[0][2].xyz);
  let n = N * K;
  var r = reflect(-V, N);
  var rl = r * K;
  let nv = max(dot(N, V), 0.0);
  let fr = pow(1.0 - nv, 5.0);
  // чуть выпуклые: плоское показало бы полоску в три градуса
  if (m == 8 || m == 9) {
    rl = vec3f(rl.xy + (vT - 0.5) * select(vec2f(0.3, 0.26), vec2f(0.3, 0.2), m == 8), rl.z);
    if (m == 9) { rl.y += 0.03; }
    O = vec4f(rear(vL, normalize(rl), select(0.0, 1.0, m == 8)), 1);
    return;
  }
  let ext = m == 4 || m == 5 || (m == 3 && vL.z < -0.66) || (m == 0 && abs(vL.x) > 0.74);
  let dn = max(dot(N, uSun), 0.0);
  var S = 0.0;
  if (dn > 0.0) {
    if (ext) {
      S = 1.0;
    } else {
      S = win(vL, vS);
    }
    if (S > 0.01) { S *= shadow(P, N); }
  }
  var am = mix(uAmbB, uAmbT, N.y * 0.5 + 0.5);
  var l = vec3f(0);
  var gl = vec3f(0);
  if (uNight > 0.01) {
    let w = (P.xz - uLampO.xy) / uLampO.z;
    if (max(abs(w.x - 0.5), abs(w.y - 0.5)) < 0.5) {
      l = textureSample(uLamp, uLampSampler, w).rgb;
      let x = max(l.r, max(l.g, l.b));
      l *= vec3f(3.2, 2.8, 2.3) * (x * x * 3.0 / ((x * x + 0.1) * (1.0 + x * 1.5))) * (N.y * 0.4 + 0.6);
    }
    l += vec3f(1.0, 0.62, 0.3) * 0.05;
    l *= uNight;
  }
  if (ext) {
    var k = 1.0;
    if (m == 4) {
      let w = uWet * 0.25;
      if (w > 0.02) {
        let u = vL.xz * 90.0;
        N = normalize(N + vec3f(n2(u) - 0.5, 0.0, n2(u + 7.0) - 0.5) * w);
        r = reflect(-V, N);
      }
      k = smoothstep(-0.3, 0.4, r.y);
    }
    var q = c * (am + uSunC * dn * S + l * 0.55);
    var F: f32;
    if (m == 4) {
      F = 0.045 + 0.6 * fr;
    } else if (m == 3) {
      F = 0.75;
    } else {
      F = 0.03 + 0.3 * fr;
    }
    var chosen: f32;
    if (m == 5) {
      chosen = 0.0;
    } else {
      chosen = pow(max(dot(r, uSun), 0.0), select(500.0, 90.0, m == 3)) * select(9.0, 1.5, m == 3);
    }
    q = mix(q, skyR(r) * select(vec3f(1), vec3f(0.85), m == 3), F) + l * F * 0.4 + uSunC * S * chosen;
    O = vec4f(q, 1);
    return;
  }
  // внутри: светлее у окон, темнее в ногах
  let hi = smoothstep(0.5, 1.02, vL.y);
  var oc = mix(0.16, 0.62, hi) * (n.y * 0.3 + 0.7);
  if (vL.z < -0.3 && n.y > 0.3) { oc *= 1.3; }
  if (m == 2) { oc = 0.5; }
  am = mix(am, vec3f(dot(am, vec3f(0.3, 0.5, 0.2))) * vec3f(1.05, 1.0, 0.92), 0.45);
  if (uDl.x > 0.01) {
    let a = vec3f(-0.36, 0.87, -0.33) - vL;
    let d = dot(a, a);
    gl = vec3f(0.32, 0.85, 0.62) * uDl.x * 0.0045 / (0.012 + d) * (0.4 + 0.6 * max(dot(normalize(a), n), 0.0));
  }
  var sp = 0.03;
  let ro = 0.0;
  if (m == 0) {
    let g = n2(vL.xz * 420.0 + vL.y * 380.0);
    c *= 0.82 + 0.36 * g;
    sp = 0.035;
  } else if (m == 1) {
    let g = n2(vT * vec2f(260.0, 260.0));
    c *= 0.85 + 0.3 * g;
    let a = abs(fract(vT.x * 7.0) - 0.5);
    if (vK.r + vK.g > 0.0 && vT.y < 2.0) { c *= mix(0.45, 1.0, smoothstep(0.0, 0.07, a)); }
    sp = 0.05;
  } else if (m == 2) {
    let g = n2(vL.xz * 260.0 + vL.y * 200.0);
    c *= 0.93 + 0.14 * g * smoothstep(1.2, 0.3, length(vR));
    sp = 0.0;
  }
  var e = vec3f(0);
  if (m == 6) {
    let t = textureSample(uAt, uAtSampler, vT);
    c = t.rgb * t.rgb;
    e = c * vec3f(0.5, 1.0, 0.74) * uDl.x * t.a * 1.7;
    sp = 0.02;
  } else if (m == 7) {
    e = c * (0.12 + uDl.x * 1.6);
  } else if (m == 10) {
    let b = i32(vK.r * 8.0 + 0.5);
    let f = i32(uDl.y + 0.5);
    let on = (f & b) != 0;
    c = select(vec3f(0.03, 0.4, 0.08), vec3f(0.5, 0.02, 0.01), b == 4 || b == 8);
    e = select(c * 0.03, c * 3.0, on);
    c *= 0.3;
  }
  var q = c * (am * oc + uSunC * dn * S + l * (0.12 + 0.3 * hi) + gl) + e;
  var F: f32;
  if (m == 3) {
    F = 0.6;
  } else {
    F = sp + select(0.0, 0.35, sp > 0.0) * fr;
  }
  if (F > select(0.012, 0.075, uFast > 0.5)) {
    let w = win(vL, rl);
    q = mix(q, skyR(r) * select(0.75, 0.9, m == 3) * w + am * 0.05 * (1.0 - w) + l * 0.15 * w + gl * 1.5, F);
    if (m != 6) {
      var chosen2: f32;
      if (m == 3) {
        chosen2 = 2.5;
      } else if (m == 1) {
        chosen2 = 0.12;
      } else {
        chosen2 = 0.06;
      }
      q += uSunC * S * pow(max(dot(r, uSun), 0.0), select(18.0, 120.0, m == 3)) * chosen2;
    }
  }
  O = vec4f(q, 1);
}
