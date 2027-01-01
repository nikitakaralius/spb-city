uniform uRip: texture_2d<f32>;
in vP: vec3f;
in vL: vec3f;
out O: vec4f;
#include "../../shaders/caustics.wgsl"

fn main() {
  let l = vL.xy;
  let R = vL.z;
  let r = length(l);
  let d = distance(uCam, vP);
  let fd = 1.0 - smoothstep(25.0, 80.0, d);
  let V = normalize(uCam - vP);
  let e = l / max(r, 0.01);
  var g = (textureSample(uRip, uRipSampler, vP.xz * 0.37 + uTime * vec2f(0.03, 0.05)).rg - 0.5) * 0.5
    + (textureSample(uRip, uRipSampler, vP.xz * 0.9 - uTime * vec2f(0.11, 0.07)).rg - 0.5) * 0.45;
  let q = R * 0.24;
  let w = r - q;
  g += e * (sin(w * 17.0 - uTime * 8.0) * 0.2 * exp(-abs(w) * 0.8) + sin(w * 9.0 - uTime * 5.0) * 0.1) * step(0.0, 1.0);
  if (abs(w) < 1.3) {
    for (var i = 0; i < 10; i++) {
      let a = f32(i) * 0.6283;
      let o = l - vec2f(cos(a), -sin(a)) * q;
      let m = length(o) + 0.02;
      g += o / m * sin(m * 26.0 - uTime * 11.0 + f32(i) * 1.7) * 0.22 * exp(-m * 3.2);
    }
  }
  let N = normalize(vec3f(-g.x * fd, 1.0, -g.y * fd));
  let nv = max(dot(N, V), 0.02);
  let F = 0.03 + 0.97 * pow(1.0 - nv, 5.0);
  // выше глади: иначе тень рябит полосами
  let s = shadow(vP + vec3f(0, 0.16, 0), vec3f(0, 1, 0));
  let b = l - V.xz / max(V.y, 0.25) * 0.32 - N.xz * 0.35;
  // каменное дно с кольцевыми швами
  let bot = mix(vec3f(0.2, 0.26, 0.24), vec3f(0.33, 0.36, 0.32), n2(b * 3.0)) * (0.82
    + 0.18 * smoothstep(0.0, 0.06, abs(fract(length(b) * 1.6) - 0.5)));
  var c = bot * (uAmbT * 0.75
    + uSunC * max(uSun.y, 0.0) * s * (0.25 + caus(b * 3.2, uTime * 1.3) * 1.9)
    + lamps(vP, vec3f(0, 1, 0)) * 0.3);
  c *= mix(vec3f(1), vec3f(0.62, 0.82, 0.8), 0.7);
  var rf = reflect(-V, N);
  rf.y = abs(rf.y);
  c = mix(c, skyC(rf) * mix(0.62, 1.0, smoothstep(0.1, 0.5, rf.y)), F);
  let H = normalize(V + uSun);
  c += uSunC * s * pow(max(dot(N, H), 0.0), 420.0) * 5.0 * step(0.02, uSun.y);
  var fo = textureSample(uRip, uRipSampler, l * 0.55 + uTime * 0.05).b * 0.6
    + textureSample(uRip, uRipSampler, l * 1.3 - uTime * 0.09).b * 0.5;
  fo = smoothstep(0.42, 0.75, fo * (exp(-pow(w / (R * 0.13), 2.0)) * 1.25 + 0.35 * smoothstep(R * 0.93, R, r)));
  c = mix(
    c,
    vec3f(0.9, 0.93, 0.93) * (uAmbT * 0.9 + uSunC * 0.4 * s * max(uSun.y + 0.15, 0.0) + lamps(vP, vec3f(0, 1, 0)) * 0.6),
    fo * 0.85
  );
  O = vec4f(c, 1);
}
