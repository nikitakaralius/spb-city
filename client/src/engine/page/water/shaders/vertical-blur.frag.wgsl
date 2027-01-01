in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uS: f32;

fn main() {
  var c = vec3f(0);
  var w = 0.0;
  for (var i = -12; i <= 12; i++) {
    let f = f32(i) / 12.0;
    var k = exp(-f * f * 2.6);
    let u = vU + vec2f(0, f * uS);
    if (u.y < 0.0 || u.y > 1.0) { k *= 0.25; }
    c += min(textureSample(tA, tASampler, clamp(u, vec2f(0.002), vec2f(0.998))).rgb, vec3f(18.0)) * k;
    w += k;
  }
  O = vec4f(c / w, 1);
}
