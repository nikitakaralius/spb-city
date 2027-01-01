flat out fS: vec3f;

fn off_() -> vec3f {
  return max(
    uTx.xyz,
    1.15 / vec3f(
      pm_(uM0) * f32(vec2i(textureDimensions(uS0)).x),
      pm_(uM1) * f32(vec2i(textureDimensions(uS1)).x),
      pm_(uM2) * f32(vec2i(textureDimensions(uS2)).x)
    )
  );
}
