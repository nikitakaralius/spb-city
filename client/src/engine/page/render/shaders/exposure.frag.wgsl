out O: vec4f;
uniform tC: texture_2d<f32>;
uniform tP: texture_2d<f32>;
uniform uK: vec4f;

fn main() {
  var s = 0.0;
  var w = 0.0;
  for (var y = 0; y < 6; y++) {
    for (var x = 0; x < 6; x++) {
      let u = (vec2f(f32(x), f32(y)) + 0.5) / 6.0;
      let c = min(textureSample(tC, tCSampler, u).rgb, vec3f(12.0));
      if (!(c.r + c.g + c.b < 99.0)) { continue; }
      var k = select(1.0, 0.45, u.y > 0.72);
      k *= 1.0 - 0.4 * abs(u.x * 2.0 - 1.0);
      s += log2(dot(c, vec3f(0.25, 0.6, 0.15)) * uK.x + 0.004) * k;
      w += k;
    }
  }
  let e = clamp(pow(uK.y / exp2(s / w), 0.45), 0.62, 2.3);
  let p = textureSample(tP, tPSampler, vec2f(0.5)).r;
  O = vec4f(select(e, mix(p, e, uK.z), p > 0.05 && p < 9.0), 0, 0, 1);
}
