in vC: vec3f;
out O: vec4f;

fn main() {
  var d = length(pointCoord - 0.5) * 2.0;
  d = max(0.0, 1.0 - d);
  O = vec4f(vC * d * d * (1.0 + 2.0 * d * d), 1);
}
