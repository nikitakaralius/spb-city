in vP: vec3f;
in vQ: vec2f;
flat in vS: vec3f;
flat in vN: vec3f;
out O: vec4f;

fn main() {
  let q = select((vQ - vec2f(0, 0.45)) * 1.9, vQ, vS.z < 0.0);
  let a = atan2(q.y, q.x);
  let r = length(q);
  let edge = 0.74 + 0.11 * sin(a * 2.0 + vS.x) + 0.08 * sin(a * 3.0 + vS.x * 2.3) + 0.04 * sin(a * 7.0 + vS.x * 5.1);
  var cover = smoothstep(edge, edge - 0.05, r);
  if (vS.z >= 0.0) {
    let u = vQ.x * 8.0 + vS.x;
    let k = fract(sin(floor(u) * 12.99 + vS.x) * 437.58);
    let low = 0.45 - (0.25 + 1.15 * k * k) * vS.z;
    cover = max(
      cover,
      step(abs(vQ.x), 0.36) * smoothstep(0.2, 0.1, abs(fract(u) - 0.5)) * step(vQ.y, 0.45) * smoothstep(low, low + 0.05, vQ.y)
    );
  }
  cover *= vS.y;
  if (cover < 0.01) { discard; return; }
  let N = vN;
  let V = normalize(uCam - vP);
  var c = lit(mix(vec3f(0.13, 0.004, 0.004), vec3f(0.2, 0.008, 0.006), smoothstep(edge - 0.25, edge, r)), N, vP, 1.0, 1.0);
  c += env(reflect(-V, N)) * (0.02 + 0.12 * pow(1.0 - max(dot(N, V), 0.0), 5.0));
  O = vec4f(c, cover * 0.94);
}
