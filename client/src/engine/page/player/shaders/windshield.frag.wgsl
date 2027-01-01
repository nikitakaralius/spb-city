in vG: vec2f;
in vR: vec3f;
out O: vec4f;
uniform uW: vec4f;
uniform uWp: array<vec2f, 2>;
uniform uRt: f32;
uniform uRs: f32;

fn ag(p: vec2f) -> f32 {
  var b = 1.0e3;
  for (var i = 0; i < 2; i++) {
    let d = p - uWp[i].xy;
    let r = length(d);
    let a = atan2(d.y, d.x);
    // сколько секунд назад здесь прошла щётка
    if (r < 0.075 || r > 0.445 || a < 0.06 || a > 2.02) { continue; }
    let T = uW.y;
    let x = 0.5 - sin(asin(clamp(1.0 - 2.0 * (a - 0.02) / 1.95, -1.0, 1.0)) / 3.0);
    let t1 = x * T * 0.5;
    let t2 = T - x * T * 0.5;
    let t = cycle(uW.x, T);
    let q = min(cycle(t - t1 + T, T), cycle(t - t2 + T, T));
    b = min(b, q);
  }
  return b;
}

fn main() {
  let p = vG;
  var a: f32;
  if (uW.x < 0.0) {
    a = 9.0;
  } else {
    a = ag(p);
  }
  var al = 0.0;
  let V = normalize(vR);
  var c = vec3f(0);
  let sl = clamp(uRs * 0.03, 0.0, 1.0);
  for (var k = 0; k < 2; k++) {
    let z = select(62.0, 26.0, k == 0);
    var g = p * z;
    g.y -= f32(k) * 3.7 + uRt * select(0.0, 0.0, k == 0);
    let i = floor(g);
    var f = fract(g) - 0.5;
    let h = h2(i + f32(k) * 31.0);
    let h_ = h2(i + 9.7);
    let per = 2.5 + h * 6.0;
    let ph = fract(uRt / per + h_);
    let n = floor(uRt / per + h_);
    let o = vec2f(h2(i + n * 1.7), h2(i + n * 2.3 + 5.0)) - 0.5;
    f -= o * 0.6;
    f.y -= sl * 0.5 * ph;
    f *= vec2f(1.0, 1.0 - 0.35 * sl);
    let age = min(ph * per, a);
    let s = select(0.26, 0.2, k == 0) * (0.5 + 0.7 * h) * smoothstep(0.02, 0.7, age) * step(
      h2(i + n),
      uW.z * select(0.8, 0.42, k == 0)
    );
    let d = length(f);
    if (d < s) {
      let e = f / s;
      let r = dot(e, e);
      let R = normalize(vec3f(V.x - e.x * 0.7, V.y + e.y * 0.9, V.z));
      var q = mix(uAmbB * 0.35, sky(vec3f(R.x, abs(R.y), R.z)), smoothstep(-0.35, 0.45, e.y * -1.0 + 0.1));
      q += uNight * vec3f(1.0, 0.62, 0.32) * 0.35 * smoothstep(0.5, 0.0, length(e - vec2f(0.2, 0.35)));
      let w = smoothstep(1.0, 0.75, r) * (0.35 + 0.45 * r);
      c = mix(c, q, w);
      al = max(al, w);
    }
  }
  if (uW.x >= 0.0 && a < 0.5) {
    let w = 0.1 * (1.0 - a * 2.0) * uW.z;
    c = mix(c, uAmbT, w);
    al = max(al, w);
  }
  if (al < 0.01) { discard; return; }
  O = vec4f(c, al);
}
