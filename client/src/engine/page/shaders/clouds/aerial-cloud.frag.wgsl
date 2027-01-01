in vP: vec3f;
out O: vec4f;
uniform uNs: i32;
uniform uUn: f32;
uniform uJt: f32;
#include "./cloud-density.wgsl"

fn main() {
  let t0 = length(vP);
  let d = vP / t0;
  let ds = min((uK0.y - uK0.x) / max(-d.y, 0.01), 11000.0) / f32(uNs);
  var Tr = 1.0;
  let cs = dot(d, uSun);
  var j = fract(52.9829189 * fract(dot(fragCoord.xy + uJt * 5.588, vec2f(0.06711056, 0.00583715))));
  let F = uJt >= 0.0;
  // без сглаживания по кадрам крупинки и ступени видны: облака мягче, без рваных краёв
  if (!F) { j = 0.5 + (j - 0.5) * 0.3; }
  if (t0 > 27000.0) { discard; return; }
  let S = normalize(vec3f(uSun.x, max(uSun.y, 0.2), uSun.z));
  var L = vec3f(0);
  let sc = mix(uSunC, vec3f(0.96, 1.0, 1.06) * dot(uSunC, vec3f(0.34)), 0.85 * smoothstep(0.1, 0.4, uSun.y)) * mix(
    1.0,
    0.3,
    uNight
  );
  let am = (uAmbT * 0.9 + uZen * 0.4 + uHor * 0.2) * (1.0 - 0.6 * uNight);
  for (var i = 0; i < uNs; i++) {
    var p = uCam + d * (t0 + ds * (f32(i) + j));
    let next = p.xz + uO.xz;
    p = vec3f(next.x, p.y, next.y);
    let e = dn(p, true) * select(0.5, 1.0, F);
    if (e > 1.0e-5) {
      let h = (p.y - uK0.x) / (uK0.y - uK0.x);
      let od = dn(p + S * 45.0, F) * 80.0
        + dn(p + S * 150.0, F) * 170.0
        + dn(p + S * 420.0, false) * 380.0
        + dn(p + S * 1100.0, false) * 500.0;
      let c = sc * (0.8 * exp(-od * 0.8) + 0.5 * exp(-od * 0.17) + 0.12 * exp(-od * 0.04)) * (1.0
        - 0.55 * exp(-od * 2.5 - e * 140.0)) * (0.85 + 0.5 * max(cs, 0.0))
        + am * (0.2 + 1.1 * h);
      let x = exp(-e * ds);
      L += Tr * (1.0 - x) * c;
      Tr *= x;
      if (Tr < 0.02) { break; }
    }
  }
  let a = 1.0 - Tr;
  if (a < 0.004) { discard; return; }
  L = L * mix(0.74, 0.45, uNight) / a;
  O = vec4f(L, a * uUn * smoothstep(27000.0, 15000.0, t0));
}
