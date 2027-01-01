in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  var c = vec3f(0);
  for (var i = 0; i < 9; i++) {
    let o = vec2f(f32(i % 3), f32(i / 3)) - 1.0;
    c += textureSample(tA, tASampler, vU + o * uD * 1.7).rgb * (2.0 - abs(o.x)) * (2.0 - abs(o.y));
  }
  O = vec4f(textureSample(tA, tASampler, vU).rgb * 1.9 + c * (1.045 / 16.0), 1);
}
