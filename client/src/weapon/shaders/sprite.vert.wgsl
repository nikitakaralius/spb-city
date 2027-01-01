// Плоские пятна: след пули, вспышка, дым, метка прицела.
in position: vec4f;
in color: vec4f;
in corner: vec2f;
out c: vec4f;
out q: vec2f;

fn main() {
  c = color;
  q = corner;
  clipPosition = vec4f(position.xy, position.z - position.w, position.w);
}
