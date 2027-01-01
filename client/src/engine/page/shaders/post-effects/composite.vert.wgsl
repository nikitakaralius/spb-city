in position: vec3f;
out vU: vec2f;
#ifdef SUNF
uniform tD: texture_2d<f32>;
uniform uClA: texture_2d<f32>;
uniform uClB: texture_2d<f32>;
uniform uSp: vec3f;
uniform uSu: vec3f;
uniform uCa: vec3f;
uniform uCb: vec3f;
uniform uCx: vec2f;
flat out vS: f32;

fn cA(s: texture_2d<f32>, sSampler: sampler, d: vec3f) -> f32 {
  return textureSampleLevel(s, sSampler, d.xz / (1.0 + d.y) * 0.49 + 0.5, 0.0).a;
}

#endif

fn main() {
  vU = position.xy * 0.5 + 0.5;
  clipPosition = vec4f(position.xy, 0, 1);
#ifdef SUNF
  vS = 0.0;
  if (uSp.z > 0.0) {
    for (var i = 0; i < 16; i++) {
      let a = f32(i) * 2.4;
      let u = uSp.xy + vec2f(cos(a), sin(a)) * sqrt(f32(i) / 16.0) * 0.008;
      if (u.x > 0.0 && u.x < 1.0 && u.y > 0.0 && u.y < 1.0) {
        vS += step(0.9999, textureSampleLevel(tD, tDSampler, u, 0.0).r) / 16.0;
      }
    }
  }
  // облако закрыло солнце — лучей нет
  vS *= 1.0
    - 0.96 * smoothstep(
      0.15,
      0.9,
      mix(cA(uClA, uClASampler, normalize(uSu + uCa * uSu.y)), cA(uClB, uClBSampler, normalize(uSu + uCb * uSu.y)), uCx.x) * uCx.y
    );
#endif
}
