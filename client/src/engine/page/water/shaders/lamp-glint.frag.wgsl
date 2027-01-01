in vC: vec3f;
in vU: vec2f;
in vP: vec3f;
flat in vL: vec3f;
out O: vec4f;
uniform uRip: texture_2d<f32>;
uniform uPx: f32;
#include <waves>

fn main() {
  var V = uCam - vP;
  let L = normalize(vL - vP);
  let d = length(V);
  V /= d;
  let p = vec2f(vP.x, -vP.z);
  let t = uTime;
  let fp = d * uPx / max(V.y, 0.06);
  let am = seaA(seaT(p).r);
  let H = normalize(V + L);
  var e = -H.xz / H.y;
  e.y = -e.y;
  let g = ((textureSample(uRip, uRipSampler, p / 13.0 + vec2f(t * 0.05, 0)).rg * 2.0 - 1.0) * 0.24
    + (textureSample(uRip, uRipSampler, p.yx * vec2f(1, -1) / 4.3 + vec2f(t * 0.13, t * 0.05)).gr * 2.0 - 1.0) * vec2f(-1, 1) * 0.2) * (0.6
    + 0.4 * am)
    + waveD(p, t, am, fp).yz;
  let q = 0.0016 + 0.0045 * smoothstep(0.05, 2.0, fp);
  let k = e - g;
  let D = min(exp(-dot(k, k) / (2.0 * q)) / (6.283 * q), 60.0);
  let F = 0.004 + 0.045 * pow(1.0 - max(dot(normalize(vec3f(-g.x, 1.0, g.y)), V), 0.0), 4.0);
  // вдали столбы не сливаются: тоньше, тусклее, с тёмными разрывами зыби
  let fr = smoothstep(180.0, 900.0, d);
  let gl = exp2(floor(log2(max(fp, 0.25) * 9.0)));
  let gp = textureSampleLevel(uRip, uRipSampler, vec2f(p.x, p.y) / gl / 2.3 + vec2f(t * 0.13, -t * 0.09), 1.0).b;
  O = vec4f(
    vC * D * F * pow(max(1.0 - vU.x * vU.x, 0.0), 1.0 + 3.0 * fr) * mix(
      1.0,
      0.1 + 1.1 * smoothstep(0.42, 0.72, gp),
      smoothstep(60.0, 400.0, d)
    ) * mix(1.0, 0.42, fr) * smoothstep(1.0, 0.7, abs(vU.y)),
    1
  );
}
