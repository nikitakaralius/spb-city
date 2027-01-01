in vP: vec3f;
in vW: vec4f;
out O: vec4f;
uniform uRefl: texture_2d<f32>;
uniform uRip: texture_2d<f32>;
uniform uSt: vec4f;
uniform uMVP: mat4x4f;
uniform uPx: f32;
#include "./lite-light.wgsl"

fn main() {
  var V = uCam - vP;
  let d = length(V);
  V /= d;
  let p = vec2f(vP.x, -vP.z);
  let t = uTime;
  let fp = d * uPx / max(abs(V.y), 0.06);
  let g = ((textureSample(uRip, uRipSampler, p / 13.0 - vec2f(t * 0.05, t * 0.02)).rg - 0.5) * 0.4
    + (textureSample(uRip, uRipSampler, p.yx * vec2f(1, -1) / 4.3 + vec2f(t * 0.13, t * 0.05)).gr - 0.5) * 0.32
    + (textureSample(uRip, uRipSampler, p / 41.0 - vec2f(t * 0.021, t * 0.009)).rg - 0.5) * 0.2) * select(0.62, 0.3, uWinter > 0.5);
  let N = normalize(vec3f(-g.x, 1.0, g.y));
  var r = reflect(-V, normalize(mix(vec3f(0, 1, 0), N, 0.35 + 0.4 / (1.0 + d * 0.02))));
  r.y = abs(r.y) + 0.004;
  let F = 0.02 + 0.98 * pow(1.0 - max(dot(N, V), 0.02), 4.2) / (1.0 + 0.5 * smoothstep(1.0, 20.0, fp));
  var s = sky(r);
  if (uSt.w > 0.5) {
    let q = uMVP * vec4f(r, 0.0);
    let u = clamp(q.xy / max(q.w, 0.001) * 0.5 + 0.5, vec2f(0.003), vec2f(0.997));
    s = min(textureSample(uRefl, uReflSampler, u).rgb, vec3f(14.0));
  }
  var c = mix(
    mix(vec3f(0.018, 0.027, 0.025), vec3f(0.07, 0.058, 0.04), uSt.y) * (uAmbT * 1.1 + uSunC * (0.12 + max(uSun.y, 0.0)) * 0.8),
    s,
    F
  );
  if (uWinter > 0.5) {
    c = mix(
      c,
      l1(vec3f(0.6, 0.66, 0.72), vec3f(0, 1, 0), 1.0),
      smoothstep(
        0.36,
        0.5,
        textureSample(uRip, uRipSampler, p / 29.0).b * 0.5 + textureSample(uRip, uRipSampler, p / 57.0 + 0.6).b * 0.5
      ) * 0.8
    );
  }
  let H = normalize(V + uSun);
  let e = vec2f(-H.x, -H.z) / H.y + vec2f(-g.x, g.y);
  c += uSunC * min(exp(-dot(e, e) * 60.0) * 2.0, 6.0) * step(0.0, uSun.y) * (0.02 + 0.6 * pow(1.0 - max(dot(V, H), 0.0), 5.0));
  O = vec4f(c, 1);
}
