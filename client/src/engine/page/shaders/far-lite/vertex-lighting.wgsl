#define PHL
var<private> sk_ = 1.0;
var<private> sp_ = 0.0;
var<private> gi_ = vec3f(0);
#include "../common/common-lib.wgsl"

fn pm_(m: mat4x4f) -> f32 {
  return length(vec3f(m[0].x, m[1].x, m[2].x));
}

fn ambL(N: vec3f) -> vec3f {
  return (mix(uAmbB, uAmbT, N.y * 0.5 + 0.5) + uHor * 0.2 * max(dot(N, normalize(vec3f(uSun.x, 0.15, uSun.z))), 0.0)) * sk_ + gi_;
}
