in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;
uniform uT: f32;

fn main() {
  let c = (textureSampleLevel(tA, tASampler, vU + uD * vec2f(-1, -1), 0.0)
    + textureSampleLevel(tA, tASampler, vU + uD * vec2f(1, -1), 0.0)
    + textureSampleLevel(tA, tASampler, vU + uD * vec2f(-1, 1), 0.0)
    + textureSampleLevel(tA, tASampler, vU + uD, 0.0)).rgb * 0.0625
    + (textureSampleLevel(tA, tASampler, vU + uD * vec2f(-1, 0), 0.0)
    + textureSampleLevel(tA, tASampler, vU + uD * vec2f(1, 0), 0.0)
    + textureSampleLevel(tA, tASampler, vU + uD * vec2f(0, -1), 0.0)
    + textureSampleLevel(tA, tASampler, vU + uD * vec2f(0, 1), 0.0)).rgb * 0.125
    + textureSampleLevel(tA, tASampler, vU, 0.0).rgb * 0.25;
  O = vec4f(c * uT, 1);
}
