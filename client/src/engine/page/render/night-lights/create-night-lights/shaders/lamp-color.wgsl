fn lc(k: f32, r: f32) -> vec3f {
  if (k < 0.5) { return vec3f(1.0, 0.6, 0.27); }
  if (k < 1.5) { return mix(vec3f(1.0, 0.84, 0.62), vec3f(0.86, 0.93, 1.0), r * r); }
  if (k < 2.5) { return vec3f(1.0, 0.5, 0.16); }
  return select(vec3f(1.0, 0.74, 0.42), vec3f(1.0, 0.06, 0.03), k < 3.5);
}
