in position: vec2f;
uniform uPlace: mat4x4f;
out vUv: vec2f;

fn main() {
  vUv = position;
  clipPosition = uPlace * vec4f(position, 0, 1);
}
