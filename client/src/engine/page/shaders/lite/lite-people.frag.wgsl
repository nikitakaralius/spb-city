in vP: vec3f;
in vN: vec3f;
in vR: vec3f;
in vK: vec4f;
flat in vS: vec3f;
flat in vG: f32;
out O: vec4f;
#include "./lite-light.wgsl"

fn SM(a: f32, b: f32, x: f32) -> f32 {
  return clamp((x - a) / (b - a), 0.0, 1.0);
}

fn main() {
#include "../common/clip-discard.wgsl"
  var N = normalize(vN);
  var c = vK.rgb;
  let R = vR;
  if (dot(N, uCam - vP) < 0.0) { N = -N; }
  let k = vS.z;
  let r = vS.x;
  let d = distance(uCam, vP);
  let w = clamp(d * 0.0007, 0.0004, 0.02);
  let X = abs(R.x);
  let y = R.y;
  if (k < 1.5 || abs(k - 22.5) < 1.0) {
    c *= vec3f(0.7, 0.68, 0.77);
    if (k > 0.5 && R.z > 0.02 && d < 30.0) {
      let fm = select(vS.y, 1.0, k > 22.5);
      let es = 1.0 + 0.12 * fm;
      let e = vec2f(X - 0.0315, y - 1.6985) / es;
      let q = e / vec2f(0.021, 0.012);
      c *= 1.0 - 0.38 * max(0.0, 1.0 - 0.6 * dot(q, q));
      let x = e.x / 0.015;
      let a = max(0.0, 1.0 - x * x);
      let ut = 0.0068 * sqrt(a);
      let ey = SM(w, -w, e.y - ut) * SM(w, -w, -e.y - 0.0048 * a) * step(abs(x), 1.0);
      let ir = length(vec2f(e.x, e.y - 0.0007));
      var ic: vec3f;
      if (r < 0.3) {
        ic = vec3f(0.09, 0.15, 0.2);
      } else if (r < 0.7) {
        ic = vec3f(0.11, 0.12, 0.1);
      } else {
        ic = vec3f(0.075, 0.036, 0.016);
      }
      c = mix(c, mix(vec3f(0.46, 0.43, 0.4), ic * SM(0.0022, 0.0036, ir), SM(0.0063 + w, 0.0063 - w, ir)), ey);
      c = mix(c, vec3f(0.035, 0.024, 0.02), SM(0.0021 + w, 0.0, abs(e.y - ut)) * step(abs(x), 1.05) * 0.8);
      let bx = X - 0.032;
      c = mix(
        c,
        vec3f(0.055, 0.036, 0.025),
        SM(w + 0.001, -w - 0.0004, abs(y - 1.7168 - fm * 0.0022 + bx * bx * 12.0) - 0.0024) * step(-0.02, bx) * step(bx, 0.024) * 0.7
      );
      let my = y - 1.6254 - 2.2 * X * X;
      let l = 1.0 - X * X / 0.0005;
      if (l > 0.0) {
        c = mix(c, c * vec3f(0.86, 0.55, 0.54), SM(w, -w, abs(my + 0.001) - 0.0062 * l) * 0.8) * (1.0
          - 0.6 * SM(0.001 + w, 0.0, abs(my)));
      }
      c *= 1.0 - 0.5 * SM(0.0034 + w, 0.001, length(vec2f(X - 0.0072, y - 1.6508)));
    }
  } else if (k < 2.5) {
    c = mix(vec3f(dot(c, vec3f(0.4, 0.4, 0.2))), c, 0.74) * (0.35 + 0.65 * vK.w) * (0.8 + 0.12 * sin(atan2(R.x, R.z) * 70.0));
  } else if (k > 13.5 && k < 14.5) {
    let f = abs(fract(vec2f(select(R.x, R.z, X > 0.19), y) * vec2f(17.0, 15.0)) - 0.5);
    c = mix(c, vec3f(0.03, 0.035, 0.05), 0.5 * step(0.28, f.x) + 0.4 * step(0.28, f.y));
    c = mix(c, vec3f(0.6, 0.58, 0.5), 0.3 * SM(0.05, 0.02, min(f.x, f.y)));
  } else if (k > 4.5 && k < 5.5) {
    c *= 0.6 + 0.4 * SM(0.0, 0.3, abs(sin(y * 36.96)));
  } else if (k > 5.5 && k < 6.5) {
    c *= 0.88 + 0.12 * sin(atan2(R.x, R.z) * 62.0);
  } else if (R.z > 0.0 && X < 0.2 && y > 0.9 && y < 1.53) {
    if (k > 16.5 && k < 17.5) {
      c = mix(c, vec3f(0.12), SM(0.0045 + w, 0.0045 - w, X) * 0.9);
    } else if (k < 3.5 || (k > 17.5 && k < 18.5)) {
      let su = k > 17.5;
      let v = select(min((y - 1.24) * 0.28, 0.052), min((y - 1.13) * 0.25, 0.052), su) - 0.02 * SM(0.004, 0.02, w);
      c = mix(
        c,
        select(vec3f(0.2), mix(vec3f(0.62), vec3f(0.05, 0.04, 0.07), step(X, 0.018)), su),
        SM(w, -w, X - v) * step(0.0, v)
      );
      if (v < 0.0) { c *= 1.0 - 0.6 * SM(0.0018 + w, 0.0, abs(R.x - 0.012)); }
    }
  }
  if (k > 10.5 && k < 11.5) {
    O = vec4f(c * vec3f(0.55, 0.75, 1.0) * mix(1.1, 2.6, uNight), select(1.0, 2.0 + vG, vG > 0.5));
    return;
  }
  O = vec4f(l1(c, N, 1.0) * (0.35 + 0.65 * vK.w), select(1.0, 2.0 + vG, vG > 0.5));
}
