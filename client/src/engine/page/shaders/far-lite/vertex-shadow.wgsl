flat in fS: vec3f;

fn shF(P: vec3f, N: vec3f) -> f32 {
  if (uShm < 0.5) { return 1.0; }
  var q = (uM0 * vec4f(P + N * fS.x, 1)).xyz;
  if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.48 && q.z < 1.0) {
    return (textureSampleCompareLevel(uS0, uS0Sampler, q.xy + vec2f(0.6, 0.25) * 0.0007, q.z)
      + textureSampleCompareLevel(uS0, uS0Sampler, q.xy - vec2f(0.6, 0.25) * 0.0007, q.z)) * 0.5;
  }
  q = (uM1 * vec4f(P + N * fS.y, 1)).xyz;
  if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.48 && q.z < 1.0) {
    return textureSampleCompareLevel(uS1, uS1Sampler, q.xy, q.z);
  }
  q = (uM2 * vec4f(P + N * fS.z, 1)).xyz;
  let m = max(abs(q.x - 0.5), abs(q.y - 0.5));
  if (m < 0.49 && q.z < 1.0) {
    return mix(textureSampleCompareLevel(uS2, uS2Sampler, q.xy, q.z), 1.0, smoothstep(0.4, 0.49, m));
  }
  return 1.0;
}
