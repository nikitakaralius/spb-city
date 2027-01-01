in vP: vec2f;
flat in vA: vec4f;
flat in vB: vec4f;
out O: vec4f;

fn main() {
  if (vB.x > 1.5) {
    let q = vP - vA.xy;
    let u = dot(q, vA.zw);
    let v = abs(dot(q, vec2f(-vA.w, vA.z)));
    let b = vB.y;
    let e = abs(v - b * (1.0 - exp(-(u + 1.0) * 0.3)) - u * 0.16);
    let k = smoothstep(-2.5, 0.0, u) * exp(-max(u, 0.0) / 26.0);
    O = vec4f(
      0,
      0,
      k * max(
        max(smoothstep(2.4 + u * 0.06, 0.2, e), smoothstep(b * 1.1, 0.0, v) * 0.75 * exp(-max(u, 0.0) / 16.0)),
        smoothstep(b + 1.6, b * 0.6, v) * smoothstep(-2.8, -1.2, u) * smoothstep(1.5, -0.5, u)
      ),
      0
    );
    return;
  }
  let d = vA.zw - vA.xy;
  let q = vP - vA.xy;
  let k = clamp(dot(q, d) / (dot(d, d) + 1.0e-6), 0.0, 1.0);
  let l = 1.0 - min(length(q - d * k) / 16.0, 1.0);
  O = select(vec4f(l, 0, 0, 0), vec4f(0, l, 0, 0), vB.x > 0.5);
}
