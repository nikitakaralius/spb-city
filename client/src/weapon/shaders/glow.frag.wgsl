in c: vec4f;
in q: vec2f;
out o: vec4f;

fn main() {
  var a = max(1.0 - length(q), 0.0);
  a *= a;
  o = vec4f(c.rgb * c.a * a, c.a * a * 0.35);
}
