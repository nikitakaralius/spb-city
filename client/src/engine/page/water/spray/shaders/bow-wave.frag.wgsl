uniform uRip: texture_2d<f32>;
in vA: vec4f;
in vW: vec3f;
out O: vec4f;

fn main() {
  let u = vA.x;
  let v = vA.y;
  let a = textureSample(uRip, uRipSampler, vec2f(vA.z * 0.15 + v * 0.13, v * 0.2 - uTime * 0.23)).b * 0.5
    + textureSample(uRip, uRipSampler, vec2f(vA.z * 0.43 + v * 0.35, v * 0.5 - uTime * 0.5)).b * 0.5;
  let b = textureSample(uRip, uRipSampler, vec2f(vA.z * 1.1 + v * 0.7, v * 1.3 - uTime * 0.9)).b;
  let e = smoothstep(0.0, 0.08, u) * smoothstep(1.0, 0.55, u);
  var al = smoothstep(0.34 + v * 0.24, 0.56 + v * 0.32, a + 0.5 * (b - 0.42)) * e * smoothstep(0.0, 0.35, vA.w) * (1.0
    - smoothstep(0.85, 1.0, v));
  al = max(al, e * (1.0 - smoothstep(0.0, 0.55, v)) * 0.3 * smoothstep(0.05, 0.4, vA.w) * (0.4 + 0.8 * a));
  let sh = 0.55 + 0.62 * smoothstep(0.3, 0.75, a * 0.55 + b * 0.5) - 0.18 * (1.0 - v);
  O = vec4f(
    mix(vec3f(0.5, 0.62, 0.61), vec3f(0.95, 0.97, 0.97), smoothstep(0.15, 0.6, al)) * sh * (uAmbT * 0.9
    + uSunC * 0.4 * max(uSun.y + 0.15, 0.0)
    + vec3f(1.0, 0.66, 0.36) * uNight * 0.3),
    al * 0.88
  );
}
