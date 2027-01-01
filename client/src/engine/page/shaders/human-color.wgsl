// кусок шейдера с раскраской лица и тела человека
fn hum(c_in: vec3f, k: f32, R: vec3f, P: vec3f, N: vec3f, ao: f32, s: vec2f) -> vec3f {
  var c = c_in;
  var V = uCam - P;
  let d = length(V);
  let r = s.x;
  var fz = 0.45;
  var gl = 0.0;
  let X = abs(R.x);
  let y = R.y;
  V /= d;
  let w = clamp(d * 0.0011, 0.0006, 0.03);
  let sk = k < 1.5 || abs(k - 22.5) < 1.0;
  let fr = R.z > 0.0;
  if (k > 10.5 && k < 11.5) { return c * vec3f(0.55, 0.75, 1.0) * mix(1.1, 2.6, uNight); }
  if (sk) {
    fz = 0.1;
    c *= vec3f(0.7, 0.68, 0.77);
    if (k > 0.5 && R.z > 0.02 && d < 22.0) {
      let fm = select(s.y, 1.0, k > 22.5);
      let e = vec2f(X - 0.0315, y - 1.6985);
      let q1 = vec2f(X - 0.043, y - 1.664) / vec2f(0.017, 0.013);
      let q3 = e / vec2f(0.021, 0.012);
      c *= mix(vec3f(1), vec3f(1.06, 0.74, 0.7), exp(-dot(q1, q1)) * (0.5 + 0.35 * uWinter)) * mix(
        vec3f(1),
        vec3f(0.66, 0.56, 0.56),
        exp(-dot(q3, q3))
      );
      if (fm < 0.5 && r > 0.45) {
        c *= mix(vec3f(1), vec3f(0.7, 0.71, 0.76), smoothstep(1.664, 1.64, y) * 0.7);
      }
      let lp = smoothstep(0.0062 + w, 0.0062 - w, abs(y - 1.6248)) * smoothstep(0.023 + w, 0.023 - w, X);
      c = mix(c, c * mix(vec3f(0.82, 0.58, 0.56), vec3f(0.86, 0.42, 0.42), fm), lp * 0.8);
      c *= 1.0 - 0.6 * smoothstep(0.0012 + w, 0.0, abs(y - 1.6254 - 1.5 * X * X)) * step(X, 0.022);
      let q = e / vec2f(0.015, 0.0062);
      let l = dot(q, q);
      let ey = smoothstep(1.0 + w * 70.0, 1.0 - w * 70.0, l);
      let ir = length(e);
      c = mix(
        c,
        mix(
          vec3f(0.6, 0.565, 0.53),
          select(vec3f(0.06, 0.035, 0.02), vec3f(0.09, 0.14, 0.18), r < 0.35),
          smoothstep(0.0062 + w, 0.0062 - w, ir)
        ),
        ey
      );
      c = mix(
        c,
        vec3f(0.035, 0.024, 0.02),
        smoothstep(0.002 + w, 0.0, abs(e.y - 0.006 + e.x * e.x * 18.0)) * step(abs(e.x), 0.0158) * (0.55 + 0.35 * fm)
      );
      c = mix(
        c,
        vec3f(0.055, 0.036, 0.025),
        smoothstep(0.0028 + w, 0.0028 - w, abs(y - 1.7175 + (X - 0.032) * (X - 0.032) * 11.0)) * smoothstep(
          0.024,
          0.018,
          abs(X - 0.034)
        ) * 0.75
      );
    }
  } else if (k < 2.5) {
    c = mix(vec3f(dot(c, vec3f(0.4, 0.4, 0.2))), c, 0.74) * (0.72 + 0.4 * n2(vec2f(atan2(R.x, R.z) * 20.0, y * 7.0 + r * 9.0))) * (0.35
      + 0.65 * ao);
    fz = 0.18;
  } else {
    let n = n2(vec2f(y * 9.0 + r * 50.0 + X * 4.0, R.x * 13.0 + R.z * 11.0));
    c *= 0.86 + 0.26 * n;
    // чёрное сукно не бездна: иначе на снегу человек — дыра
    c = max(c, vec3f(0.026, 0.027, 0.031));
    if (k > 7.5 && k < 8.5) {
      gl = 0.3;
    } else if (k > 12.5 && k < 13.5) {
      return mix(vec3f(0.012), env(reflect(-V, N)), 0.12 + 0.8 * pow(1.0 - abs(dot(N, V)), 4.0));
    }
    if (fr && y > 0.4 && y < 1.53 && X < 0.2) {
      if (k < 3.5 || (k > 17.5 && k < 18.5)) {
        let su = k > 17.5;
        let v = min((y - select(1.24, 1.13, su)) * select(0.28, 0.25, su), 0.052 - 0.25 * max(0.0, y - 1.42))
          - 0.02 * smoothstep(0.004, 0.02, w);
        var h = select(mix(vec3f(0.05, 0.05, 0.06), vec3f(0.4, 0.37, 0.33), fract(r * 6.1)), vec3f(0.62, 0.63, 0.65), su);
        if (su) {
          h = mix(
            h,
            mix(vec3f(0.16, 0.02, 0.03), vec3f(0.03, 0.045, 0.11), step(0.5, fract(r * 9.0))),
            smoothstep(w, -w, X - 0.02)
          );
        }
        c = mix(c, h * 0.85, smoothstep(w, -w, X - v) * step(0.0, v));
        if (v < 0.0) { c *= 1.0 - 0.5 * smoothstep(0.002 + w, 0.0, abs(R.x - 0.012)); }
      } else if ((k > 16.5 && k < 17.5) || (k > 4.5 && k < 5.5)) {
        c = mix(c, vec3f(0.1), smoothstep(0.005 + w, 0.005 - w, X) * 0.85);
      }
    }
    if (k > 4.5 && k < 5.5) {
      c *= 0.66 + 0.36 * abs(sin(y * 36.96));
    } else if (k > 9.5 && k < 10.5 && y < 0.125) {
      c = mix(
        c,
        mix(c * 0.35, vec3f(0.62), step(dot(c, vec3f(0.33)), 0.16)),
        0.55 * smoothstep(0.024 + w, 0.024 - w, abs(R.z - 0.02)) * step(0.03, abs(X - 0.099))
      );
    } else if (k > 13.5 && k < 14.5) {
      let f = abs(fract(vec2f(select(R.x, R.z, X > 0.19), y) * vec2f(17.0, 15.0)) - 0.5);
      c = mix(c, vec3f(0.03, 0.035, 0.05), 0.5 * step(0.28, f.x) + 0.4 * step(0.28, f.y));
    } else if (k > 19.5 && k < 20.5 && fract(r * 17.3) < 0.62) {
      var chosen: f32;
      if (X > 0.2) {
        chosen = R.z;
      } else {
        chosen = atan2(R.x, R.z) * 0.17;
      }
      var g = vec2f(chosen, y) * 24.0;
      g.x += 0.5 * cycle(floor(g.y), 2.0);
      c = mix(
        c,
        vec3f(0.6, 0.57, 0.5),
        0.7 * mix(smoothstep(0.17 + w * 24.0, 0.17 - w * 24.0, length(fract(g) - 0.5)), 0.09, smoothstep(0.12, 0.42, w * 24.0))
      );
    } else if (k > 21.5) { c = mix(c, vec3f(dot(c, vec3f(0.33))), 0.35) * 1.75 + 0.02; }
    if (k > 15.5 && k < 16.5) { c = mix(c, vec3f(0.75), 0.5) * (1.0 + 0.35 * uNight); }
    if (uWinter > 0.5 && N.y > 0.55 && y > 1.4) {
      c = mix(c, vec3f(0.72, 0.77, 0.85), 0.3 * smoothstep(0.55, 0.95, N.y));
    }
  }
  let nl = dot(N, uSun);
  let z = 1.0 - max(dot(N, V), 0.0);
  let L = lamps(P, N);
  sp_ *= 0.1;
  var chosen2: f32;
  if (nl > 0.0) {
    chosen2 = shadow(P, N);
  } else {
    chosen2 = 0.0;
  }
  var q = litS(c, N, ao, chosen2, L) + c * (uAmbT * 1.3 + uSunC * 0.12 * max(nl * 0.5 + 0.5, 0.0)) * fz * z * z * z * ao;
  if (sk) { q += c * vec3f(1.0, 0.36, 0.22) * uSunC * 0.12 * exp(-nl * nl * 9.0); }
  if (gl > 0.0) { q += (uZen * 0.5 + uHor * 0.3) * gl * z; }
  return q;
}
