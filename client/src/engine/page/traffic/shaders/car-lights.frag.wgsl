in vU: vec2f;
flat in vC: vec4f;
flat in vM: f32;
in vP: vec3f;
out O: vec4f;

fn main() {
  var a: f32;
  let r = length(vU);
  if (vM < 1.5) {
    let q = max(abs(vU) - vec2f(0.45, 0.72), vec2f(0.0)) / vec2f(0.55, 0.28);
    a = max(0.0, 1.0 - length(q));
    a *= a * (1.6 - 0.6 * a);
  } else if (vM < 2.5) {
    let l = (vU.y + 1.0) * 0.5;
    let x = vU.x;
    let b = smoothstep(0.62, 0.0, abs(abs(x) - 0.3));
    a = b * smoothstep(0.0, 0.22, l) * pow(max(0.0, 1.0 - l), 1.6) * (1.0 - smoothstep(0.75, 1.0, abs(x)));
    a *= 0.75 + 0.25 * n2(vP.xz * 3.0);
  } else if (vM < 3.5) {
    let n = 0.55 + 0.9 * n2(vec2f(vP.x + vP.z, vP.x - vP.z) * vec2f(1.3, 5.0));
    a = max(0.0, 1.0 - vU.x * vU.x);
    a *= a * pow(max(0.0, 1.0 - abs(vU.y)), 1.3) * n;
    // искра: белая точка, рваные лучи и слабый ореол; каждый миг другая
  } else if (vM < 4.5) {
    let g = max(0.0, 1.0 - r);
    let k = floor(uTime * 38.0);
    a = g * g * g * g * 0.22 + pow(max(0.0, 1.0 - r * 7.0), 2.0) * 3.0;
    for (var i = 0; i < 5; i++) {
      let w = fract(sin(k * 3.1 + f32(i) * 17.3) * 437.0) * 6.283;
      let l = 0.35 + 0.65 * fract(sin(k * 5.7 + f32(i) * 9.1) * 291.0);
      let e = vec2f(cos(w), sin(w));
      let t = dot(vU, e);
      let h = abs(dot(vU, vec2f(-e.y, e.x)));
      a += step(0.0, t) * max(0.0, 1.0 - t / l) * smoothstep(0.035 * (1.0 - t / l) + 0.012, 0.0, h) * 1.3;
    }
  } else {
    a = smoothstep(1.0, 0.15, r) * (0.55 + 0.45 * n2(vU * 2.4 + vC.a * 9.0));
  }
  if (a <= 0.002) { discard; return; }
  O = vC * a;
}
