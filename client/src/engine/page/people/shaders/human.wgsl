// подробный фрагментный код кожи, лица и ткани людей
#ifdef PHL
#include "../../shaders/human-color.wgsl"
#else

fn bmp(P: vec3f, N: vec3f, h: f32) -> vec3f {
  let a = dpdx(P);
  let b = dpdy(P);
  let r = cross(b, N);
  let q = cross(N, a);
  let d = dot(a, r);
  var g = sign(d) * (dpdx(h) * r + dpdy(h) * q);
  let l = length(g);
  let m = abs(d);
  g *= min(1.0, 0.7 * m / max(l, 1.0e-12));
  return normalize(m * N - g + N * 1.0e-12);
}

fn bx(p: vec2f, b: vec2f, w: f32) -> f32 {
  let d = abs(p) - b;
  return 1.0 - smoothstep(-w, w, max(d.x, d.y));
}

fn hum(c_in: vec3f, k: f32, R: vec3f, P: vec3f, N_in: vec3f, ao: f32, s: vec2f) -> vec3f {
  var c = c_in;
  var N = N_in;
  var V = uCam - P;
  let d = length(V);
  let r = s.x;
  V /= d;
  var w = clamp(d * 0.0007, 0.0004, 0.02);
  let nr = smoothstep(16.0, 7.0, d);
  var h = 0.0;
  var fz = 0.5;
  var gl = 0.0;
  var sk = 0.0;
  let fr = R.z > 0.0;
  // 1 — светлая вещь, 2 — просвечивает, 3 — стекло: свет и небо всем считаем в конце, один раз на весь шейдер
  var e_ = 0;
  if (k < 1.5 || abs(k - 22.5) < 1.0) {
    sk = 1.0;
    fz = 0.1;
    c *= vec3f(0.7, 0.68, 0.77);
    let q0 = n2(R.xy * 70.0 + R.z * 45.0);
    c *= 0.95 + 0.1 * q0;
    if (k > 0.5 && R.z > 0.02 && d < 30.0) {
      let X = abs(R.x);
      let fm = select(s.y, 1.0, k > 22.5);
      let old = step(21.5, k) * step(k, 22.5);
      let kid = step(22.5, k);
      let es = 1.0 + 0.12 * fm + 0.1 * kid;
      let e = vec2f(X - 0.0315, R.y - 1.6985) / es;
      w /= es;
      // румянец, нос, щетина
      let q1 = vec2f(X - 0.043, R.y - 1.664) / vec2f(0.017, 0.013);
      let q2 = vec2f(R.x, R.y - 1.661) / 0.012;
      let q3 = e / vec2f(0.021, 0.012);
      c *= mix(
        vec3f(1.0),
        vec3f(1.06, 0.74, 0.7),
        exp(-dot(q1, q1)) * (0.5 + 0.25 * kid + 0.35 * uWinter) + exp(-dot(q2, q2)) * (0.28 + 0.5 * uWinter)
      );
      // издали глазница темнее: глаз в пиксель иначе пропадает
      c *= mix(vec3f(1.0), vec3f(0.66, 0.56, 0.56) * (1.0 - min(0.35, w * 90.0)), exp(-dot(q3, q3)));
      if (fm < 0.5 && r > 0.2) {
        c *= mix(
          vec3f(1.0),
          vec3f(0.66, 0.68, 0.74),
          smoothstep(1.664, 1.64, R.y) * smoothstep(0.0, 0.007, abs(R.y - 1.6255) + max(0.0, X - 0.024)) * (0.2
          + 0.65 * fract(r * 7.7)) * (0.75 + 0.5 * q0)
        );
      }
      // рот
      let my = 1.6254 + (1.1 + 2.2 * fract(r * 5.3)) * X * X;
      let dy = R.y - my;
      let lw = 0.0235 - 0.0015 * fm - 0.004 * kid;
      let q = max(0.0, 1.0 - X * X / (lw * lw));
      let up = 0.0056 * sqrt(q) * (1.0 - 0.28 * exp(-X * X / 2.0e-5));
      let lo = 0.0072 * sqrt(q);
      let lp = smoothstep(w + 0.0008, -w - 0.0008, dy - up) * smoothstep(w + 0.0008, -w - 0.0008, -dy - lo) * step(X, lw);
      let lc = c * mix(
        vec3f(0.88, 0.62, 0.6),
        select(
          vec3f(0.84, 0.54, 0.52),
          mix(vec3f(0.8, 0.34, 0.36), vec3f(0.88, 0.52, 0.5), fract(r * 3.1)),
          fm > 0.5 && kid + old < 0.5
        ),
        fm
      );
      c = mix(c, lc, lp * 0.85);
      c *= 1.0 - 0.68 * smoothstep(0.001 + w, 0.0, abs(dy)) * smoothstep(lw + 0.003, lw - 0.003, X);
      c *= 1.0 - 0.62 * smoothstep(0.0034 + w, 0.001, length(vec2f(X - 0.0072, R.y - 1.6508) * vec2f(0.8, 1.2)));
      c *= 1.0
        - (0.12 + 0.3 * old) * smoothstep(0.0045, 0.0, abs(X - 0.0165 - (1.657 - R.y) * 0.42)) * smoothstep(1.628, 1.645, R.y) * smoothstep(
          1.668,
          1.655,
          R.y
        );
      if (old > 0.5) {
        var a = abs(fract((R.y - 1.7285 + X * X * 3.0) / 0.0085) - 0.5) * 0.0085;
        c *= 1.0 - 0.22 * smoothstep(0.0014 + w, 0.0, a) * step(1.7285, R.y) * step(R.y, 1.7535) * smoothstep(0.055, 0.03, X);
        a = abs(fract(atan2(e.y + 0.001, X - 0.044) * 2.6) - 0.5);
        c *= 1.0
          - 0.25 * smoothstep(0.12, 0.0, a) * smoothstep(0.049, 0.052, X) * smoothstep(0.066, 0.058, X) * smoothstep(
            0.016,
            0.008,
            abs(e.y)
          );
        c *= 1.0 - 0.2 * smoothstep(0.0016 + w, 0.0, abs(e.y + 0.0105 - e.x * e.x * 14.0)) * step(abs(e.x), 0.016);
      }
      // глаз: миндалина, белок, радужка, зрачок, блик; моргает
      let bk = smoothstep(0.0, 0.07, abs(fract(uTime * (0.17 + 0.1 * r) + r * 9.0) - 0.5) * 3.0);
      let x = e.x / 0.015;
      let al = max(0.0, 1.0 - x * x);
      let ut = 0.0068 * pow(al, 0.62) * bk + x * 0.0006;
      let lt = 0.0048 * pow(al, 0.75) - x * 0.0006;
      let ey = smoothstep(w, -w, e.y - ut) * smoothstep(w, -w, -e.y - lt) * step(abs(x), 1.0);
      let gz = sin(floor(uTime * 0.6 + r * 40.0) * 7.3) * 0.0026;
      let i = vec2f((R.x - sign(R.x) * 0.0315 - gz) / es, e.y - 0.0007);
      let ir = length(i);
      var ic: vec3f;
      if (r < 0.3) {
        ic = vec3f(0.09, 0.15, 0.2);
      } else if (r < 0.55) {
        ic = vec3f(0.1, 0.11, 0.07);
      } else if (r < 0.7) {
        ic = vec3f(0.12, 0.13, 0.14);
      } else {
        ic = vec3f(0.075, 0.036, 0.016);
      }
      var ec = mix(vec3f(0.6, 0.565, 0.53), ic * (0.6 + 0.9 * smoothstep(0.0, 0.0062, ir)), smoothstep(0.0063 + w, 0.0063 - w, ir));
      ec *= 1.0 - 0.55 * smoothstep(0.0011 + w, 0.0, abs(ir - 0.0062));
      ec *= 1.0 - 0.92 * smoothstep(0.0027 + w * 0.5, 0.0027 - w * 0.5, ir);
      ec *= 0.42 + 0.58 * smoothstep(ut, ut - 0.0045, e.y);
      c = mix(c, ec, ey);
      c += vec3f(0.6) * smoothstep(0.0013 + w * 0.4, 0.0007, length(i - vec2f(0.0019, 0.0024))) * ey * nr;
      let ln = smoothstep(select(0.0013, 0.0021, fm - kid * 0.6 > 0.5) + w, 0.0, abs(e.y - ut)) * step(abs(x), 1.03 + 0.14 * fm);
      c = mix(c, vec3f(0.035, 0.024, 0.02), ln * select(0.62, 0.9, fm > 0.5));
      c *= 1.0 - 0.22 * smoothstep(0.0011 + w, 0.0, abs(e.y + lt)) * step(abs(x), 1.0);
      c *= 1.0 - 0.3 * smoothstep(0.0011 + w, 0.0, abs(e.y - ut - 0.0036)) * step(abs(x), 0.95);
      // бровь
      let bx_ = X - 0.032;
      let by = 1.7168 + fm * 0.0022 + (fract(r * 23.0) - 0.5) * 0.003 - bx_ * bx_ * (9.0 + 6.0 * fract(r * 31.0)) - bx_ * 0.05;
      let bt = (mix(0.0031, 0.0019, fm) + 0.0012 * (fract(r * 13.0) - 0.5)) * smoothstep(-0.021, -0.01, bx_) * smoothstep(
        0.026,
        0.004,
        bx_
      );
      c = mix(
        c,
        mix(vec3f(0.055, 0.036, 0.025) * (0.6 + 1.6 * fract(r * 11.0) * step(0.6, r)), vec3f(0.32, 0.31, 0.29), old * 0.8),
        smoothstep(w + 0.001, -w - 0.0004, abs(R.y - by) - bt) * step(0.0001, bt) * (0.7
        + 0.25 * sin(R.x * 2600.0 + R.y * 1500.0) * nr) * (1.0 - 0.35 * kid)
      );
      w *= es;
    }
  } else if (k < 2.5) {
    c = mix(vec3f(dot(c, vec3f(0.4, 0.4, 0.2))), c, 0.74);
    let a = atan2(R.x, R.z);
    let f = n2(vec2f(a * 20.0, R.y * 7.0 + r * 9.0));
    let f2 = n2(vec2f(a * 85.0 + f * 3.0, R.y * 11.0));
    c *= (0.55 + 0.55 * f + 0.45 * (f2 - 0.5) * nr) * (0.35 + 0.65 * ao);
    h = (0.0014 * f + 0.0012 * f2) * nr;
    fz = 0.18;
    // блеск поперёк прядей
    let t = normalize(vec3f(0, -1, 0) + N * N.y + vec3f(0.25 * (f2 - 0.5), 0, 0));
    let H = normalize(V + uSun);
    let th = dot(t, H);
    gl = -0.38 * pow(max(0.0, 1.0 - th * th), 50.0) * max(0.0, dot(N, uSun) + 0.2);
  } else {
    // складки: у локтей, колен, пояса, в паху и у щиколоток. n — мягкие длинные, nf — острые заломы
    let y = R.y;
    let X = abs(R.x);
    let leg = smoothstep(0.92, 0.86, y) * step(X, 0.24);
    let el_ = exp(-pow((y - 1.15) / 0.07, 2.0)) * step(0.185, X);
    let kn = exp(-pow((y - 0.5) / 0.07, 2.0));
    let an = smoothstep(0.24, 0.06, y);
    let cr = exp(-pow((y - 0.84) / 0.055, 2.0));
    let wa = exp(-pow((y - 0.95) / 0.08, 2.0)) * step(X, 0.2);
    let n = n2(vec2f(y * 4.5 + r * 50.0 + X * 3.0, R.x * 15.0 + R.z * 11.0));
    let nf = n2(vec2f(
      (R.x + R.z * sign(R.x)) * 13.0 + r * 31.0,
      y * 23.0 + (X * 16.0 - abs(R.z) * 9.0) * (1.0 - 1.6 * step(y, 0.92)) + n * 2.5
    ));
    var z = 1.0 - abs(2.0 * nf - 1.0);
    let lm = max(max(el_, wa * 0.35), max(max(kn * 0.8, an), cr * 0.8) * leg);
    z *= z;
    // шляпы гладкие
    var fk: f32;
    if (k < 3.5) {
      fk = 0.45;
    } else if (k < 4.5) {
      fk = 1.0;
    } else if (k < 5.5) {
      fk = 0.3;
    } else if (k < 6.5) {
      fk = 0.3;
    } else if (k > 9.5 && k < 10.5) {
      fk = 1.0;
    } else if (k > 16.5 && k < 18.5) {
      fk = 0.8;
    } else if (k > 18.5 && k < 19.5) {
      if (y > 1.7) {
        fk = 0.1;
      } else {
        fk = 0.7;
      }
    } else if (k > 19.5 && k < 20.5) {
      fk = 0.6;
    } else if (k > 13.5 && k < 14.5) {
      fk = 0.8;
    } else {
      fk = 0.0;
    }
    h = fk * (0.0078 * z * (0.18 + lm) + 0.016 * (n - 0.5));
    c *= 1.0 - fk * (0.34 * (1.0 - z) * lm + 0.22 * (0.5 - n));
    c *= 0.94 + 0.1 * n;
    // перёд: молния или борт с пуговицами, вырез, карманы, шов
    if (k < 3.5 || (k > 15.5 && k < 18.5)) {
      if (fr && y > 0.4 && y < 1.53 && X < 0.2) {
        let su = k > 17.5;
        let zi = k > 16.5 && k < 17.5;
        let x = R.x;
        // вдали нет лацканов, что прикрывают вырез
        if (su || k < 3.5) {
          let v = min((y - select(1.24, 1.13, su)) * select(0.28, 0.25, su), 0.052 - 0.25 * max(0.0, y - 1.42))
            - 0.014 * smoothstep(18.0, 50.0, d);
          let in_ = smoothstep(w, -w, X - v) * step(0.0, v);
          var sh_ = select(mix(vec3f(0.05, 0.05, 0.06), vec3f(0.4, 0.37, 0.33), fract(r * 6.1)), vec3f(0.62, 0.63, 0.65), su);
          if (su) {
            let tw = 0.013 + 0.01 * smoothstep(1.42, 1.15, y);
            sh_ = mix(
              sh_,
              mix(vec3f(0.16, 0.02, 0.03), vec3f(0.03, 0.045, 0.11), step(0.5, fract(r * 9.0))) * (0.85
              + 0.3 * step(0.5, fract((y + R.x) * 70.0))),
              smoothstep(w, -w, X - tw) * step(y, 1.505)
            );
          }
          c = mix(c, sh_ * (0.55 + 0.45 * smoothstep(0.0, 0.03, v - X)), in_);
          if (v < 0.0) {
            c *= 1.0 - 0.6 * smoothstep(0.0018 + w, 0.0, abs(x - 0.012));
            let by = (y - 0.62) / 0.125;
            let b = length(vec2f(x + 0.012, (fract(by) - 0.5) * 0.125));
            if (y > 0.68 || k < 3.5) {
              c = mix(c, vec3f(0.02) + c * 0.25, smoothstep(0.0085 + w, 0.0085 - w, b) * 0.85);
            }
          }
        }
        if (zi) {
          let z_ = smoothstep(0.0045 + w, 0.0045 - w, X);
          c = mix(c, vec3f(0.12) * (1.0 + step(0.5, fract(y * 160.0)) * nr), z_ * 0.9);
          h -= 0.003 * z_;
          c *= 1.0 - 0.25 * smoothstep(0.0014 + w, 0.0, abs(X - 0.013));
          let pk = abs(X - 0.105 - (y - 1.02) * -0.28);
          c *= 1.0 - 0.55 * smoothstep(0.0022 + w, 0.0, pk) * step(0.95, y) * step(y, 1.09);
        }
      }
      c *= 1.0 - 0.3 * smoothstep(0.0015 + w, 0.0, abs(R.z)) * step(0.12, X) * step(y, 1.3) * step(X, 0.2);
      if (k < 3.5) { c *= 0.88 + 0.24 * n2(R.xy * 230.0 + R.z * 190.0) * nr; }
      fz = select(0.6, 0.9, k < 3.5);
    } else if (k < 4.5) {
      c *= mix(
        vec3f(1.0),
        vec3f(1.3, 1.29, 1.26),
        (exp(-pow((y - 0.53) / 0.09, 2.0)) + exp(-pow((y - 0.75) / 0.11, 2.0))) * smoothstep(0.02, 0.07, R.z) * 0.4 * step(
          0.16,
          fract(r * 8.0)
        )
      );
      c *= 1.0 - 0.35 * smoothstep(0.002 + w, 0.0, abs(R.z)) * step(0.1, X);
      c *= 0.9 + 0.2 * nr * n2(vec2f(R.x + R.z, y) * vec2f(420.0, 140.0));
      fz = 0.3;
      if (y > 0.74) {
        if (fr) {
          c *= 1.0
            - 0.5 * smoothstep(0.002 + w, 0.0, abs(y - 0.955 + (X - 0.07) * 0.75)) * step(0.06, X)
            - 0.4 * smoothstep(0.0014 + w, 0.0, abs(R.x - 0.02 + max(0.0, 0.9 - y) * 0.35)) * step(0.845, y);
        } else {
          let q = vec2f(X - 0.078, y - 0.862);
          let a = max(abs(q.x) - 0.04, max(q.y - 0.04, -q.y - 0.052 + abs(q.x) * 0.45));
          c *= 1.0 - 0.4 * smoothstep(0.0016 + w, 0.0, abs(a));
        }
      }
    } else if (k < 5.5) {
      let q = abs(sin(y * 3.14159 / 0.085 + 0.04 * sin(R.x * 30.0 + r * 9.0)));
      h += 0.007 * sqrt(q) * nr + 0.0035 * (nf - 0.5) * (1.4 - q);
      c *= 0.6 + 0.4 * smoothstep(0.0, 0.3, q);
      if (fr && X < 0.0055 + w) { c = mix(c, vec3f(0.03), smoothstep(0.0055 + w, 0.0055 - w, X)); }
      fz = 0.35;
      gl = 0.08;
    } else if (k < 6.5) {
      let q = sin(atan2(R.x, R.z) * 62.0);
      let kn_ = smoothstep(7.0, 3.0, d);
      h += (0.0011 * q + 0.0005 * sin(y * 420.0)) * kn_;
      c *= 0.88 + 0.12 * q * kn_;
      fz = 1.2;
    } else if (k < 7.5) {
      gl = 0.14;
      fz = 0.1;
      c *= 0.8 + 0.4 * nf;
    } else if (k < 8.5) {
      gl = 0.35;
      fz = 0.0;
    } else if (k < 9.5) {
      fz = 0.1;
      // кроссовок: язычок, мысок, полоски сбоку, задник
    } else if (k < 10.5) {
      fz = 0.6;
      if (y < 0.125) {
        let x = abs(X - 0.099);
        let z_ = R.z;
        let t = smoothstep(0.021 + w, 0.021 - w, x) * smoothstep(0.034 - w, 0.034 + w, z_) * step(z_, 0.105);
        let o_ = mix(c * 0.35, vec3f(0.62), step(dot(c, vec3f(0.33)), 0.16));
        c *= 1.0 - 0.45 * t;
        c *= 1.0 - 0.38 * smoothstep(0.0022 + w, 0.0, abs(z_ - 0.112 + x * x * 9.0));
        let q = fract((z_ - y * 0.55) / 0.017 + 0.2);
        c = mix(
          c,
          o_,
          step(0.026, x) * step(-0.03, z_ - y * 0.55) * step(z_ - y * 0.55, 0.021) * smoothstep(
            0.62 + w * 20.0,
            0.62 - w * 20.0,
            q
          ) * smoothstep(0.086, 0.08, y) * smoothstep(1.0, 0.3, w * 60.0)
        );
        c = mix(c, o_, smoothstep(-0.064 + w, -0.064 - w, z_) * 0.8);
      }
    } else if (k < 11.5) {
      return c * vec3f(0.55, 0.75, 1.0) * mix(1.1, 2.6, uNight);
    } else if (k < 12.5) {
      let a = atan2(R.y - 0.815, R.x + 0.206);
      c *= 0.82 + 0.18 * smoothstep(0.0, 0.12, abs(fract(a * 2.546 + 0.5) - 0.5));
      e_ = 2;
    } else if (k < 13.5) {
      e_ = 3;
    } else if (k < 14.5) {
      let q = vec2f(select(R.x, R.z, X > 0.19), y) * vec2f(17.0, 15.0);
      let f = abs(fract(q) - 0.5);
      let a_ = step(0.28, f.x);
      let b_ = step(0.28, f.y);
      c = mix(c, vec3f(0.03, 0.035, 0.05), 0.5 * a_ + 0.4 * b_);
      c = mix(c, vec3f(0.6, 0.58, 0.5), 0.3 * smoothstep(0.05, 0.02, min(f.x, f.y)));
      if (fr && X < 0.03 && y < 1.5) {
        c *= 1.0 - 0.45 * smoothstep(0.0016 + w, 0.0, abs(R.x - 0.017));
        c = mix(
          c,
          vec3f(0.55),
          smoothstep(0.0055 + w, 0.0055 - w, length(vec2f(R.x, (fract((y - 0.9) / 0.095) - 0.5) * 0.095))) * 0.8
        );
      }
    } else if (k < 15.5) {
      let q = n2(R.xy * vec2f(150.0, 60.0) + R.z * 110.0);
      c *= 0.6 + 0.8 * q;
      h = 0.004 * q * nr;
      fz = 1.6;
    } else if (k < 19.5) {
      // ткань с рисунком: горох, цветы, полоска или гладкая
    } else if (k < 20.5) {
      let t = fract(r * 17.3);
      var chosen: f32;
      if (X > 0.2) {
        chosen = R.z;
      } else {
        chosen = atan2(R.x, R.z) * 0.17;
      }
      let u = vec2f(chosen, y);
      if (t < 0.62) {
        var m: f32;
        if (t < 0.2) {
          m = 40.0;
        } else if (t < 0.42) {
          m = 22.0;
        } else {
          m = 15.0;
        }
        var g = u * m;
        g.x += 0.5 * cycle(floor(g.y), 2.0);
        let f = fract(g) - 0.5;
        let j = vec2f(h2(floor(g)), h2(floor(g) + 7.0)) - 0.5;
        let a = atan2(f.y, f.x);
        let q = length(select(f - j * 0.35, f, t < 0.2));
        var b: f32;
        if (t < 0.2) {
          b = 0.14;
        } else {
          b = 0.17 + 0.06 * sin(a * 5.0 + j.x * 9.0);
        }
        let ms = mix(smoothstep(b + w * m, b - w * m, q), b * b * 3.1, smoothstep(0.12, 0.42, w * m));
        c = mix(
          c,
          select(mix(vec3f(0.6, 0.55, 0.46), c.brg * 1.2 + 0.06, step(0.0, j.y)), vec3f(0.62, 0.6, 0.55), t < 0.2),
          ms * 0.75
        );
        if (t > 0.2) {
          c = mix(c, vec3f(0.5, 0.36, 0.08), smoothstep(0.06 + w * m, 0.06 - w * m, q) * smoothstep(0.42, 0.12, w * m));
        }
      } else if (t < 0.75) {
        c = mix(
          c,
          vec3f(0.55, 0.54, 0.49),
          0.7 * mix(smoothstep(-w * 30.0, w * 30.0, sin(y * 170.0) - 0.55), 0.31, smoothstep(0.15, 0.5, w * 30.0))
        );
      }
    } else if (k < 21.5) {
      var a: f32;
      if (X > 0.19) {
        a = atan2(X - 0.231, R.z) * 17.0;
      } else {
        a = atan2(R.x, R.z) * 70.0;
      }
      let q = sin(a);
      c *= 0.8 + 0.2 * smoothstep(-0.7, 0.3, q);
      h = 0.0012 * q * nr;
      fz = 0.8;
    } else {
      c = mix(c, vec3f(dot(c, vec3f(0.33))), 0.35) * 1.75 + 0.02;
      c *= 0.85 + 0.3 * n2(vec2f(R.x + R.z, y) * vec2f(420.0, 140.0)) * nr;
    }
    if (k > 15.5 && k < 16.5) {
      c = mix(c, vec3f(0.75), 0.5);
      e_ = 1;
    }
    if (e_ == 0 && uWinter > 0.5 && N.y > 0.55 && y > 1.4) {
      c = mix(c, vec3f(0.72, 0.77, 0.85), 0.42 * smoothstep(0.45, 0.75, nf) * smoothstep(0.55, 0.95, N.y));
    }
  }
  if (nr > 0.0 && h != 0.0) { N = normalize(mix(N, bmp(P, N, h), nr)); }
  let nv = max(dot(N, V), 0.0);
  let nl = dot(N, uSun);
  let rv = reflect(-V, N);
  let L = lamps(P, N);
  var ev: vec3f;
  if (gl > 0.0 || e_ > 1) {
    ev = env(rv);
  } else {
    ev = vec3f(0);
  }
  if (e_ == 3) { return mix(vec3f(0.012), ev, 0.12 + 0.8 * pow(1.0 - abs(dot(N, V)), 4.0)); }
  // ткань солнцем не блестит
  if (e_ == 0) {
    var chosen2: f32;
    if (gl > 0.0) {
      chosen2 = 1.0;
    } else if (sk > 0.0) {
      chosen2 = 0.6;
    } else {
      chosen2 = 0.1;
    }
    sp_ *= chosen2;
  }
  var chosen3: f32;
  if (nl > 0.0) {
    chosen3 = shadow(P, N);
  } else {
    chosen3 = 0.0;
  }
  var q = litS(c, N, ao, chosen3, L);
  if (e_ == 1) { return q + c * uNight * 0.35; }
  if (e_ == 2) { return q + c * uSunC * max(dot(-V, uSun), 0.0) * 0.1 + ev * 0.05; }
  // кожа просвечивает у границы света, ворс ткани ловит свет по краю
  q += sk * c * vec3f(1.0, 0.36, 0.22) * uSunC * 0.12 * exp(-nl * nl * 9.0)
    + c * (uAmbT * 1.3 + uSunC * 0.12 * max(nl * 0.5 + 0.5, 0.0)) * fz * pow(1.0 - nv, 3.0) * ao;
  if (gl > 0.0) {
    q += ev * (gl * 0.25 + gl * pow(1.0 - nv, 4.0));
  } else if (gl < 0.0) { q -= gl * (c * 1.6 + 0.012) * uSunC * ao; }
  if (sk > 0.0 && nr > 0.0) { q += uSunC * 0.018 * pow(max(dot(rv, uSun), 0.0), 14.0) * step(0.0, nl); }
  return q;
}

#endif
