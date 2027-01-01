uniform uN3: texture_3d<f32>;
uniform uK0: vec4f;
uniform uK1: vec4f;
uniform uO: vec3f;

fn dn(p: vec3f, fine: bool) -> f32 {
  let h = (p.y - uK0.x) / (uK0.y - uK0.x);
  if (h <= 0.0 || h >= 1.0) { return 0.0; }
  let w = textureSampleLevel(uN3, uN3Sampler, vec3f(p.xz / 21000.0, 0.37), 0.0);
  let st = uK1.x;
  let c = uK0.z + (w.b - 0.5) * mix(0.62, 0.35, st);
  let top = mix(0.35 + 0.65 * smoothstep(0.3, 0.75, w.r + w.b - 0.4), 0.8, st);
  let g = smoothstep(0.0, mix(0.07, 0.2, st), h) * smoothstep(top, top * mix(0.15, 0.6, st), h);
  var n = textureSampleLevel(uN3, uN3Sampler, p / vec3f(4700.0, 3900.0, 4700.0), 0.0).r;
  n = mix(
    n,
    n * 0.45 + 0.4 * textureSampleLevel(uN3, uN3Sampler, p / vec3f(11000.0, 9000.0, 11000.0) + 0.4, 0.0).r + 0.12,
    st * 0.7
  );
  var d = clamp((n * g - 1.0 + c) / max(c, 0.05), 0.0, 1.0) * c;
  if (d <= 0.0) { return 0.0; }
  if (fine) {
    var e = textureSampleLevel(uN3, uN3Sampler, p / vec3f(1150.0) + w.rgb * 0.15, 0.0).g;
    e = mix(1.0 - e, e, clamp(h * 4.0, 0.0, 1.0));
    d = clamp((d - e * uK1.y) / (1.0 - e * uK1.y), 0.0, 1.0);
  }
  return d * uK0.w;
}
