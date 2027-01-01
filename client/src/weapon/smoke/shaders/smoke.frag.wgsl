in c: vec4f;
in q: vec2f;
uniform soft: f32;
out o: vec4f;

fn hash(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(12.9898, 78.233))) * 43758.5453);
}

fn noise(p: vec2f) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2f(1, 0)), f.x), mix(hash(i + vec2f(0, 1)), hash(i + vec2f(1, 1)), f.x), f.y);
}

fn main() {
  var a: f32;
  if (soft > 0.5) {
    let d = max(1.0 - length(q), 0.0);
    a = d * d * (0.45 + 1.1 * noise(q * 2.5 + c.a * 9.0));
  } else {
    let e = max(1.0 - q.x * q.x, 0.0);
    let line = q.x - 0.45 * sin(q.y * 1.3);
    a = e * e * (0.35 + 0.85 * exp(-line * line * 9.0)) * (0.45 + 0.8 * noise(vec2f(q.x * 1.5, q.y)));
  }
  a *= c.a;
  o = vec4f(c.rgb * a, a);
}
