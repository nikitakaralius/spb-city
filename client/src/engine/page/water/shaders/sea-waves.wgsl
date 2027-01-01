uniform uSea: texture_2d<f32>;

// uSt: волнение, наводнение, gs.water, отражение
uniform uSt: vec4f;

fn seaT(p: vec2f) -> vec4f {
  return textureSampleLevel(uSea, uSeaSampler, vec2f((p.x - CITY_LEFT) / CITY_WIDTH, (CITY_TOP - p.y) / CITY_HEIGHT), 0.0);
}

fn iceE(p: vec2f, o: f32, sh: f32) -> f32 {
  let k = 0.5
    + 0.3 * sin(p.x * 0.0061 + 1.7 * sin(p.y * 0.0043)) * sin(p.y * 0.0078 + 1.3 * sin(p.x * 0.0052 + 2.0))
    + 0.12 * sin(p.x * 0.031 + p.y * 0.017) * sin(p.y * 0.029 - p.x * 0.011);
  return smoothstep(0.36, 0.5, k + (1.0 - o) * 0.3 + sh * 0.4);
}

fn seaA(o: f32) -> f32 {
  return (0.22 + 0.78 * max(o, uSt.y * 0.45)) * uSt.x;
}

fn waveD(p: vec2f, t: f32, a: f32, c: f32) -> vec3f {
  var r = vec3f(0);
  var q: f32;
  var k: f32;
  var m: f32;
#include <waveSum>
  return r * a * (0.75 + 0.25 * sin(p.x * 0.021 + p.y * 0.034 + t * 0.11) * sin(p.y * 0.017 - p.x * 0.029 - t * 0.07));
}

fn waveH(p: vec2f, t: f32) -> f32 {
  return waveD(p, t, seaA(seaT(p).r), 0.0).x;
}
