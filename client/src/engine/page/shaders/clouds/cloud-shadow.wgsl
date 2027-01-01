uniform uClS: texture_2d<f32>;
uniform uClP: vec4f;

fn cSh(P: vec3f) -> f32 {
  let g = (P.xz - uSun.xz / max(uSun.y, 0.04) * P.y - uClP.xy) * uClP.z;
  return 1.0 - uClP.w * textureSample(uClS, uClSSampler, g + 0.5).r * smoothstep(0.5, 0.4, max(abs(g.x), abs(g.y)));
}
