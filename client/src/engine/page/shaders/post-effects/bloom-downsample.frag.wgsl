in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;
uniform uT: f32;

fn g(o: vec2f) -> vec3f {
  var q = min(textureSampleLevel(tA, tASampler, vU + o * uD, 0.0).rgb, vec3f(60));
#ifdef FIRST
  let l = max(q.r, max(q.g, q.b));
  var k = clamp(l - uT * 0.6, 0.0, uT * 0.8);
  k = max(k * k / (uT * 1.6), l - uT);
  q *= max(k, 0.0) / (l + 0.001);
  q /= 1.0 + l * 0.06;
#endif
  return q;
}

fn main() {
#ifdef CHEAP
  let c = (g(vec2f(f32(-1))) + g(vec2f(1, -1)) + g(vec2f(-1, 1)) + g(vec2f(1))) * 0.25;
#else
  let a = g(vec2f(f32(-1)));
  let b = g(vec2f(1, -1));
  let c_ = g(vec2f(-1, 1));
  let d = g(vec2f(1));
  let e = g(vec2f(0));
#ifdef FIRST
  let w = 1.0 / (1.0 + vec4f(max(a.r, a.g), max(b.r, b.g), max(c_.r, c_.g), max(d.r, d.g)));
  let we = 1.0 / (1.0 + max(e.r, e.g));
  let c = (a * w.x + b * w.y + c_ * w.z + d * w.w + e * we) / (w.x + w.y + w.z + w.w + we);
#else
  let c = (a + b + c_ + d) * 0.125
    + e * 0.125
    + (g(vec2f(-2, 0)) + g(vec2f(2, 0)) + g(vec2f(0, -2)) + g(vec2f(0, 2))) * 0.0625
    + (g(vec2f(f32(-2))) + g(vec2f(2, -2)) + g(vec2f(-2, 2)) + g(vec2f(2))) * 0.03125;
#endif
#endif
  O = vec4f(c, 1);
}
