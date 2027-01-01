in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  let c = textureSample(tA, tASampler, vU);
  var s = c.r;
  var w = 1.0;
  for (var i = -3; i <= 3; i++) {
    if (i == 0) { continue; }
    let q = textureSample(tA, tASampler, vU + uD * f32(i));
    let k = exp(-abs(q.g - c.g) / (c.g * 0.03 + 0.05));
    s += q.r * k;
    w += k;
  }
  O = vec4f(s / w, c.g, 0, 1);
}
