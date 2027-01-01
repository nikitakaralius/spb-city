in c: vec4f;
in q: vec2f;
out o: vec4f;

fn main() {
  let r = length(q);
  let soft0 = fwidth(r);
  let mark = max(smoothstep(c.x + soft0, c.x - soft0, r), c.y * smoothstep(0.05 + soft0, 0.05 - soft0, abs(r - 0.85)));
  let halo = exp(-r * r * 7.0) * 0.3 * smoothstep(1.0, 0.6, r);
  o = vec4f(vec3f(1.0, 0.1, 0.05) * (mark + halo), mark) * c.a;
}
