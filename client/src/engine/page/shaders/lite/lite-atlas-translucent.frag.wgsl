in vP: vec3f;
in vN: vec3f;
in vR: vec3f;
in vK: vec4f;
in vT: vec2f;
out O: vec4f;
uniform uAt: texture_2d<f32>;
#include "./lite-light.wgsl"

fn main() {
#include "../common/clip-discard.wgsl"
  var c = vK.rgb;
  var w = vK.w;
  if (vT.x < -1.5) {
    w = 0.0;
  } else if (vT.x > -0.5) {
    let t = textureSample(uAt, uAtSampler, vT);
    if (t.a < 0.45) { discard; return; }
    c *= t.rgb * t.rgb;
  }
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  if (dot(N, V) < 0.0) { N = -N; }
  let f = c.r > 7.0;
  var k = 1.0;
  var chosen: vec2f;
  if (f) {
    chosen = vP.xz * 0.8 + uTime * 0.1;
  } else if (c.r > 3.0) {
    chosen = vR.xy * 2.3 + vR.z * 1.7;
  } else {
    chosen = vec2f(0);
  }
  let n = n2(chosen);
  if (f) {
    c.r -= 8.0;
    k = 0.12 + 1.15 * smoothstep(0.36, 0.66, n);
  } else if (c.r > 3.0) {
    c.r -= 4.0;
    let d = dot(N, V);
    k = smoothstep(0.05, 0.95, d) * smoothstep(0.3, 0.85, n * 0.7 + d * 0.42);
    N = normalize(N + vec3f(0, 1.1, 0));
  }
  let g = w > 1.0;
  var A: f32;
  if (g && !f) {
    A = (w - 1.0) * k;
  } else if (g) {
    A = w - 1.0;
  } else {
    A = w * k;
  }
  if (A < 0.004) { discard; return; }
  var chosen2: vec3f;
  if (g) {
    chosen2 = c * mix(1.2, 3.2, uNight);
  } else {
    chosen2 = l1(c, N, 1.0) + c * uNight * 0.12;
  }
  O = vec4f(chosen2, A);
}
