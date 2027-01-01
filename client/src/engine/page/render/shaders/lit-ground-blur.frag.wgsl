in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  var r = 0.0;
  var g = 0.0;
  var b = vec3f(0.0002);
  for (var i = 0; i < 8; i++) {
    let t = f32(i) * 2.4;
    let s = sqrt((f32(i) + 0.5) / 8.0);
    let o = vec2f(cos(t), sin(t)) * s;
    r += textureSampleLevel(tA, tASampler, vU + o * 10.0 * uD, uD.x * 2048.0 * 0.75).r;
    g += textureSampleLevel(tA, tASampler, vU + o * 42.0 * uD, uD.x * 2048.0 * 1.25 + 1.5).r;
    b += textureSampleLevel(tA, tASampler, vU + o * 16.0 * uD, uD.x * 2048.0 + 1.0).gba;
  }
  O = vec4f(r / 8.0, g / 8.0, b.yz / b.x);
}
