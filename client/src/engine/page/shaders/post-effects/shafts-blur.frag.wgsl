in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  let c = textureSample(tA, tASampler, vU);
  var s = c.rga;
  var w = 1.0;
  for (var i = -3; i <= 3; i++) {
    if (i == 0) { continue; }
    let q = textureSample(tA, tASampler, vU + uD * f32(i));
    let k = exp(-abs(q.b - c.b) / (c.b * 0.06 + 0.1) - f32(i * i) * 0.09);
    s += q.rga * k;
    w += k;
  }
  s /= w;
  O = vec4f(s.xy, c.b, s.z);
}
