in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  let c = textureSampleLevel(tA, tASampler, vU, 0.0);
  var s = c.rgb;
  var w = 1.0;
  for (var i = -2; i <= 2; i++) {
    if (i == 0) { continue; }
    let q = textureSampleLevel(tA, tASampler, vU + uD * f32(i), 0.0);
    let k = exp(-abs(q.a - c.a) / (c.a * 0.03 + 0.05) - f32(i * i) * 0.15);
    s += q.rgb * k;
    w += k;
  }
  O = vec4f(s / w, c.a);
}
