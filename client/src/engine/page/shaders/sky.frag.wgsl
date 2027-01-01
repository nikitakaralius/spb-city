// небо: облака, звёзды, сияние, молнии
in vD: vec3f;
out O: vec4f;
uniform uWx: vec4f;
uniform uBolt: vec4f;

fn star(d: vec3f, N: f32, den: f32, px_in: f32) -> f32 {
  var px = px_in;
  px *= N;
  let s = d.xz / (1.0 + d.y) * N;
  let id = floor(s);
  let f = fract(s);
  let r = h2(id + N);
  if (r > den) { return 0.0; }
  let c = 0.2 + 0.6 * vec2f(h2(id + 7.7), h2(id + 3.1));
  // ярких единицы, остальные еле видны
  let m = 1.0 - r / den;
  let l = length(f - c) / (px * mix(0.72, 1.15, pow(m, 9.0)));
  return exp(-l * l) * (0.03 + 0.2 * m * m * m + 3.0 * pow(m, 26.0)) * (0.75 + 0.25 * sin(uTime * (7.0 - 5.0 * m) + r * 999.0)) * step(
    px,
    0.3
  );
}

fn bow(x: f32) -> vec3f {
  let k = (vec3f(x) - vec3f(0.12, 0.46, 0.82)) / vec3f(0.26, 0.22, 0.22);
  return exp(-k * k) + vec3f(0.0, 0.0, 0.0);
}

fn main() {
  let d = normalize(vD);
  var c = sky(d);
  var q = clD(d);
  let up = smoothstep(-0.004, 0.004, d.y);
  let px = max(length(fwidth(d.xz / (1.0 + max(d.y, 0.0)))) * 0.5, 1.0e-5);
  let s = dot(d, uSun);
  let cl = 1.0 - q.a;
  q *= up;
  if (uNight > 0.5 && d.y > 0.0) {
    let k = (uNight - 0.5) * 2.0 * smoothstep(0.02, 0.35, d.y);
    c += (star(d, 70.0, 0.1, px) * vec3f(1.0, 0.93, 0.85) + star(d, 170.0, 0.07, px) * vec3f(0.8, 0.88, 1.0) * 0.5) * k * 0.42;
  }
  let day = step(uNight, 0.5);
  // солнце или луна
  if (s > 0.99) {
    if (day > 0.5) {
      let a = acos(min(s, 1.0));
      c += uSunC * (smoothstep(0.0072, 0.0058, a) * 28.0 + exp(-a * 160.0) * 2.2);
    } else {
      let t = normalize(cross(uSun, vec3f(0, 1, 0)));
      let b = cross(t, uSun);
      let m = vec2f(dot(d, t), dot(d, b)) / 0.0125;
      let r = length(m);
      let e = px * 150.0;
      if (r < 1.3) {
        let z = sqrt(max(0.0, 1.0 - r * r));
        let sp = n2(m * 2.1 + 4.0) * 0.6 + n2(m * 5.0 + 1.0) * 0.3 + n2(m * 13.0) * 0.1;
        let n = vec3f(m, z);
        let ph = smoothstep(-0.12, 0.5, dot(n, normalize(vec3f(0.55, 0.2, 0.75))));
        c = mix(
          c,
          vec3f(1.0, 0.96, 0.88) * (0.035 + 1.75 * ph) * (0.62 + 0.5 * smoothstep(0.35, 0.62, sp)),
          smoothstep(1.0 + e, 1.0 - e, r)
        );
      }
    }
  }
  if (uNight > 0.5) {
    let a = acos(clamp(s, -1.0, 1.0));
    c += uSunC * (exp(-a * 26.0) * 0.55 + exp(-a * 7.0) * 0.12) * (1.0 + q.a);
  }
  c = c * (1.0 - q.a) + q.rgb;
  if (uWx.x > 0.001) {
    let a = normalize(d.xz + 1.0e-4);
    let w = n2(a * 3.1 + uTime * 0.006) * 0.6 + n2(a * 8.3 - uTime * 0.01) * 0.4;
    let t = n2(vec2f((a.x * a.y + a.x) * 46.0 + d.y * 9.0, d.y * 2.5 + uTime * 0.35));
    c = mix(
      c,
      uHor * (0.62 + 0.5 * t),
      uWx.x * smoothstep(0.42, 0.72, w) * smoothstep(0.42, 0.04, d.y) * smoothstep(0.0, 0.07, d.y) * 0.8
    );
  }
  // молния изнутри подсвечивает облака
  if (uWx.y > 0.001) {
    let a = acos(clamp(dot(normalize(vec3f(d.x, d.y * 0.7, d.z)), normalize(vec3f(uBolt.x, 0.18, uBolt.z))), -1.0, 1.0));
    c += vec3f(0.62, 0.72, 1.0) * uWx.y * (exp(-a * 5.5) * 1.9 + 0.12) * (0.08
      + q.a * 2.2 * min(1.6, dot(q.rgb, vec3f(0.33)) / (dot(uHor, vec3f(0.33)) * 0.7 + 0.004)) * 0.55);
  }
  // радуга напротив солнца
  if (uWx.z > 0.001) {
    let a = degrees(acos(clamp(-s, -1.0, 1.0)));
    let x = (42.6 - a) / 2.3;
    let y = (a - 50.2) / 3.2;
    let b = bow(x) * smoothstep(-0.12, 0.1, x) * smoothstep(1.25, 0.95, x)
      + bow(y) * smoothstep(-0.12, 0.1, y) * smoothstep(1.25, 0.95, y) * 0.32
      + 0.09 * smoothstep(43.0, 39.0, a);
    c += b * uWx.z * (uSunC * 0.06 + uHor * 0.2) * smoothstep(-0.01, 0.05, d.y);
  }
  O = vec4f(c, 1);
}
