in vU: vec2f;
out O: vec4f;
uniform uAs: f32;
uniform uDk: f32;

fn dl(u: vec2f, n: f32, t: f32) -> vec2f {
  let q = u * vec2f(uAs, 1.0) * n;
  let id = floor(q);
  let f = fract(q) - 0.5;
  let r = h2(id + n);
  let k = t * (0.05 + 0.07 * r) + r * 9.0;
  let cy = floor(k);
  let a = fract(k);
  let c = vec2f(h2(id + cy * 1.7), h2(id + cy * 2.3 + 5.0)) - 0.5;
  let e = step(1.0 - uDk * 0.42, h2(id + cy * 3.1));
  var v = f - c * 0.55;
  v.x *= 1.0 + 0.25 * sin(v.y * 9.0 + r * 20.0);
  // к краю капля сходит на нет, без ободка
  let R = (0.07 + 0.17 * r * r) * (1.0 - a * a);
  let g = atan2(v.y, v.x);
  let l = length(v) * (1.0 + 0.13 * sin(g * 2.0 + r * 40.0) + 0.08 * sin(g * 3.0 + r * 90.0)) / R;
  return v / R * pow(max(1.0 - l * l, 0.0), 0.8) * (0.75 + 0.5 * r) * e;
}

fn main() {
  let t = uTime;
  var o = dl(vU, 9.0, t) + dl(vU + 0.37, 17.0, t * 1.4) * 0.8 + dl(vU + 0.71, 31.0, t * 2.0) * 0.6;
  let q = vU * vec2f(uAs * 5.0, 1.0);
  let c = floor(q.x);
  let r = h2(vec2f(c, 3.0));
  let k = t * (0.07 + 0.08 * r) + r * 7.0;
  let cy = floor(k);
  var a = fract(k);
  a += 0.035 * sin(a * 50.0) * (1.0 - a);
  if (h2(vec2f(c, cy)) < uDk * 0.4) {
    let x = (fract(q.x) - 0.5 - (h2(vec2f(cy, c)) - 0.5) * 0.5 - 0.06 * sin(vU.y * 21.0 + r * 30.0) - 0.03 * sin(vU.y * 53.0)) / 5.0;
    let y = vU.y - (1.15 - a * 1.4);
    var v = vec2f(x, y);
    v.y *= select(1.0, 0.55, y > 0.0);
    let R = 0.011 + 0.007 * r;
    let l = length(v) / R;
    o += v / R * pow(max(1.0 - l * l, 0.0), 0.7) * 1.2;
    if (y > 0.0 && y < 0.5) {
      let n = vU.y * 46.0;
      let m = fract(n) - 0.5;
      let w = vec2f(x, m / 46.0);
      let z = 0.0045 * (1.0 - y * 2.0) * (0.4 + 0.6 * h2(vec2f(floor(n), c)));
      o += w / max(z, 1.0e-4) * smoothstep(z, z * 0.6, length(w)) * 0.8;
    }
  }
  O = vec4f(clamp(o * 0.42 + 0.5, vec2f(0.0), vec2f(1.0)), 0, 1);
}
