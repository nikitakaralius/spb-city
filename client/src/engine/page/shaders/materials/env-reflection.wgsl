in vO: f32;
var<private> lT: vec3f;
var<private> lB: vec3f;

fn bp(N: vec3f, s: vec2f, k: f32) -> vec3f {
  return normalize(N + (lT * s.x + lB * s.y) * k);
}

// что видит блестящее: небо с облаками, кромка города, освещённая земля
fn envL(r: vec3f, ro: f32) -> vec3f {
  let y = r.y;
  var s = sky(vec3f(r.x, max(y, 0.0), r.z));
  if (uFast < 0.5 && y > 0.0) {
    let q = r.xz / (y + 0.16);
    let c = mt(13.0, q * 0.11 + uTime * 0.0004).r;
    s = mix(s, (uHor + uSunC * 0.1) * 1.1, smoothstep(0.45, 0.72, c) * smoothstep(0.0, 0.25, y) * 0.65 * (1.0 - ro));
  }
  var g = (uSunC * max(uSun.y, 0.05) * 0.55 + uAmbT * 0.8 + vec3f(1.0, 0.55, 0.25) * uNight * 0.16) * vec3f(0.2, 0.19, 0.18);
  let q_ = length(fwidth(r.xz));
  let h = 0.05 + mix(0.045, 0.09 * mt(13.0, vec2f(atan2(r.x, r.z) * 0.7, 0.3)).b, 1.0 / (1.0 + q_ * q_ * 3.0e4));
  let e = 0.012 + ro * 0.5 + q_ * 2.0;
  g *= mix(1.0, 0.42, smoothstep(-0.28, -0.02, y)) * (0.35 + 0.65 * sk_);
  return mix(g, s, smoothstep(h - e, h + e, y));
}
