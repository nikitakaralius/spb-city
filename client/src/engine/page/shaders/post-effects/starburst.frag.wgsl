in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uD: vec2f;

fn main() {
  var s = vec3f(0);
  for (var a = 0; a < 3; a++) {
    let f = f32(a) * 1.0471976 + 0.35;
    let w = vec2f(cos(f), sin(f)) * uD * 1.4;
    for (var i = 1; i < 14; i++) {
      let t = f32(i);
      let k = exp(-t * 0.3);
      let q = textureSampleLevel(tA, tASampler, vU + w * t, 0.0).rgb;
      let p = textureSampleLevel(tA, tASampler, vU - w * t, 0.0).rgb;
      s += (q * smoothstep(1.2, 4.0, max(q.r, q.g)) + p * smoothstep(1.2, 4.0, max(p.r, p.g))) * k;
    }
  }
  O = vec4f(s * 0.12, 1);
}
