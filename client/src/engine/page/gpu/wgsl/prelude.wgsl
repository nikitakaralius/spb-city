uniform uVP: mat4x4f;
uniform uCam: vec3f;
uniform eyeClip: vec4f;

// Место на экране по сдвигу от камеры. До центра города километры, и если умножать сами координаты,
// ошибка каждый кадр своя: лежащие вплотную поверхности мигают.
fn projectOffset(offset: vec3f) -> vec4f {
  return uVP * vec4f(offset, 0.0) + eyeClip;
}

fn project(place: vec3f) -> vec4f {
  return projectOffset(place - uCam);
}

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
