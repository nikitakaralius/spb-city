uniform tD: texture_2d<f32>;
uniform uNF: vec2f;
uniform uPr: vec2f;

fn lz(d: f32) -> f32 {
  return uNF.x * uNF.y / (uNF.x + d * (uNF.y - uNF.x));
}

fn z(u: vec2f) -> f32 {
  return lz(textureSampleLevel(tD, tDSampler, u, 0.0).r);
}

fn ps(u: vec2f, d: f32) -> vec3f {
  return vec3f((u * 2.0 - 1.0) * uPr * d, -d);
}

fn pgn(p: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}
