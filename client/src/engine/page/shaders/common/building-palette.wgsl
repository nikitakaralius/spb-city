fn bpal(h: f32) -> vec3f {
  if (h < 0.3) { return vec3f(0.5, 0.49, 0.46); }
  if (h < 0.45) { return vec3f(0.2, 0.3, 0.38); }
  if (h < 0.58) { return vec3f(0.24, 0.33, 0.24); }
  if (h < 0.7) { return vec3f(0.5, 0.42, 0.26); }
  if (h < 0.8) { return vec3f(0.38, 0.2, 0.14); }
  return select(vec3f(0.3, 0.31, 0.32), vec3f(0.6, 0.6, 0.58), h < 0.9);
}
