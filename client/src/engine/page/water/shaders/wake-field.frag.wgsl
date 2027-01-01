in vD: vec4f;
in vE: vec4f;
out O: vec4f;
uniform uT: f32;
uniform uRip: texture_2d<f32>;

fn main() {
  if (vE.x < 0.0) {
    let r = length(vD.xy) * vD.z;
    let a = vE.w;
    let w = r - a * 2.4;
    let h = sin(w * 5.0) * exp(-w * w * 2.2) * exp(-a * 1.1) * vD.w * 0.16;
    O = vec4f(smoothstep(0.9 + a, 0.2, r) * exp(-a * 1.6) * vD.w, max(h, 0.0), max(-h, 0.0), 0);
    return;
  }
  let D = vD.y;
  let x = vD.x * vD.z;
  let v = abs(x);
  let hw = vE.x;
  let L = vE.y;
  let s = vE.z;
  let a = vE.w;
  let hb = hw * (1.0 - pow(1.0 - clamp(D / (L * 0.42), 0.0, 1.0), 2.0));
  let fd = exp(-a / 7.0);
  let st = clamp(s / 5.0, 0.0, 1.0);
  let bow = smoothstep(1.1, 0.1, abs(v - hb - 0.25 - D * 0.03)) * smoothstep(L * 1.1, 0.0, D) * step(0.0, D) * st;
  var tr = smoothstep(hw * (0.95 + D * 0.012), hw * 0.2, v) * smoothstep(L * 0.8, L * 1.05, D) * exp(-a / 11.0) * st;
  // винт на полном ходу
  if (L < 9.0) {
    tr = max(
      tr,
      1.6 * smoothstep(hw * (0.75 + (D - L) * 0.02), 0.0, v) * smoothstep(L * 0.85, L, D) * exp(-max(D - L, 0.0) / 16.0) * smoothstep(
        6.0,
        14.0,
        s
      )
    );
  }
  let n = textureSample(uRip, uRipSampler, vec2f(x, D) * 0.07).b;
  let edge = D * 0.33 + hw;
  let arm = exp(-pow((v - edge * 0.8) / (1.2 + edge * 0.24), 2.0)) * smoothstep(0.0, 2.0, D);
  let K = 9.81 / max(s * s, 3.0) * 1.25;
  let ph = K * (D * 0.62 + v * 0.78);
  var h = (sin(ph) * arm * 0.44
    + sin(D * 9.81 / max(s * s, 3.0)) * exp(-pow(v / (edge * 0.7), 2.0)) * 0.13 * smoothstep(L * 0.8, L * 1.4, D)) * vD.w * st * fd / (1.0
    + D * 0.012);
  h += bow * 0.16 * vD.w;
  var f = max(bow * 0.95, tr * (0.75 + 0.5 * n));
  f = max(f, arm * smoothstep(0.35, 0.95, sin(ph) * 0.5 + 0.5) * 0.85 * exp(-D / 45.0) * st * (0.55 + n));
  O = vec4f(f * min(vD.w, 1.0), max(h, 0.0), max(-h, 0.0), tr);
}
