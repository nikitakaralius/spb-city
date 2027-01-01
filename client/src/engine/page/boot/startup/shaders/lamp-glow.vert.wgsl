in position: vec3f;
in w: f32;
out v: f32;
flat out r: vec3f;

fn main() {
  v = position.z;
  let a = cycle(w, 8.0) - 3.14159;
  r = vec3f(cos(a), sin(a), floor(w / 8.0) * 0.125);
  clipPosition = vec4f(position.xy, 0, 1);
  var chosen: f32;
  if (v < -8.5) {
    chosen = 92.0;
  } else if (v < -0.5) {
    chosen = 30.0;
  } else if (v > 0.5 && v < 2.0) {
    chosen = 80.0;
  } else {
    chosen = 74.0;
  }
  pointSize = chosen * POINT_SCALE;
}
