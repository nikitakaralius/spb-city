in vU: vec2f;
out O: vec4f;

fn h(p: vec2f) -> f32 {
  var q = fract(p.xyx * vec3f(0.1031, 0.103, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn cell(u: vec2f, n: f32) -> f32 {
  let p = u * n;
  let i = floor(p);
  let f = fract(p);
  var a = 9.0;
  var b = 9.0;
  for (var y = -1; y < 2; y++) {
    for (var x = -1; x < 2; x++) {
      let g = vec2f(f32(x), f32(y));
      let c = cycle2(i + g, vec2f(n));
      let r = g + vec2f(h(c + n), h(c + n + 17.7)) - f;
      let d = length(r);
      if (d < a) {
        b = a;
        a = d;
      } else {
        b = min(b, d);
      }
    }
  }
  return b - a;
}

fn main() {
  var s = vec2f(0);
  var H = 0.0;
  for (var i = 0; i < 56; i++) {
    let f = f32(i);
    let r = 2.0 + 30.0 * pow(h(vec2f(f, 3.1)), 1.7);
    let a = (h(vec2f(f, 9.4)) - 0.5) * 5.2;
    let k = floor(vec2f(cos(a), sin(a)) * r + 0.5);
    let l = length(k);
    if (l < 1.0) { continue; }
    let q = 6.28318 * (dot(k, vU) + h(vec2f(f, 5.5)));
    let m = pow(l, -1.05);
    H += m * cos(q);
    s -= m * l * (k / l) * sin(q);
  }
  let w = vU + s * 0.0016;
  let c = 1.0 - smoothstep(0.02, 0.16, cell(w, 9.0));
  let e = 1.0 - smoothstep(0.02, 0.2, cell(w + 0.31, 21.0));
  let z = 0.5 + 0.5 * clamp(H * 0.9, -1.0, 1.0);
  O = vec4f(
    clamp(s * 0.105, vec2f(-1.0), vec2f(1.0)) * 0.5 + 0.5,
    clamp(0.5 + H * 0.42, 0.0, 1.0),
    clamp(z * 0.5 + c * 0.32 + e * 0.22, 0.0, 1.0)
  );
}
