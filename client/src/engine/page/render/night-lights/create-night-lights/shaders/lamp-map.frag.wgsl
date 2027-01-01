in vk: f32;
out O: vec4f;

fn main() {
  let d = length(pointCoord - 0.5) * 2.0;
  let a = max(1.0 / (1.0 + d * d * 7.0) - 0.125, 0.0) * 0.5;
  O = select(vec4f(a, 0, 0, 1), vec4f(0, a, 0, 1), vk == 1.0);
}
