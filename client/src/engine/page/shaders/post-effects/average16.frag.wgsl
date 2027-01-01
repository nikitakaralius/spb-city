in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  var c = vec3f(0);
  for (var i = 0; i < 16; i++) {
    c += textureSample(tA, tASampler, vU + (vec2f(f32(i & 3), f32(i >> 2)) * 2.0 - 3.0) * uD).rgb;
  }
  O = vec4f(c / 16.0, 1);
}
