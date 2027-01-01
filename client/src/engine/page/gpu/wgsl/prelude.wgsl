// остаток с округлением вниз: у отрицательных он тоже положительный
fn cycle(x: f32, period: f32) -> f32 {
  return x - period * floor(x / period);
}

fn cycle2(x: vec2f, period: vec2f) -> vec2f {
  return x - period * floor(x / period);
}

fn cycle3(x: vec3f, period: vec3f) -> vec3f {
  return x - period * floor(x / period);
}

fn cycle4(x: vec4f, period: vec4f) -> vec4f {
  return x - period * floor(x / period);
}

// сколько из четырёх точек сглаживания закрыть при такой прозрачности
fn coverageOf(alpha: f32) -> u32 {
  let masks = array<u32, 5>(0u, 1u, 9u, 7u, 15u);
  return masks[u32(clamp(alpha, 0.0, 1.0) * 4.0 + 0.5)];
}
