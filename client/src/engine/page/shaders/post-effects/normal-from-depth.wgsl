fn pnr(u: vec2f, P: vec3f, e: vec2f) -> vec3f {
  let a = ps(u + vec2f(e.x, 0), z(u + vec2f(e.x, 0))) - P;
  let b = P - ps(u - vec2f(e.x, 0), z(u - vec2f(e.x, 0)));
  let c = ps(u + vec2f(0, e.y), z(u + vec2f(0, e.y))) - P;
  let f = P - ps(u - vec2f(0, e.y), z(u - vec2f(0, e.y)));
  return normalize(cross(select(b, a, abs(a.z) < abs(b.z)), select(f, c, abs(c.z) < abs(f.z))));
}
