in position: vec3f;
out vU: vec2f;

fn main() {
  vU = position.xy * 0.5 + 0.5;
  clipPosition = vec4f(position.xy, 0, 1);
}
