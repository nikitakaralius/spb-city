in vP: vec3f;
in vN: vec3f;
in vL: vec3f;
in vS: vec3f;
flat in vC: vec3f;
flat in vK: f32;
out O: vec4f;

fn line(v: f32, at: f32, half_: f32) -> f32 {
  let w = fwidth(v);
  return smoothstep(half_ + w, half_ - w, abs(v - at));
}

fn pane(p: vec2f, half_: vec2f) -> f32 {
  let q = abs(p) - half_ + 0.09;
  let d = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - 0.09;
  let w = fwidth(d);
  return smoothstep(w, -w, d);
}

fn main() {
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  if (dot(N, V) < 0.0) { N = -N; }
  var c = vC;
  var glass = 0.0;
  let f = -vL.z;
  var gl = 0.07;
  if (vK > 3.5 && vK < 4.5) {
    let on = select(1.0, step(0.86, fract(uTime * 0.8)), vC.g > 0.5 && vC.r > 0.5);
    O = vec4f(vC * (0.6 + 7.0 * uNight) * on + 0.03, 1.0);
    return;
  }
  if (vK > 0.5 && vK < 1.5) {
    let side = smoothstep(0.35, 0.6, abs(vS.x));
    let low = -0.42 + max(0.0, -1.8 - f) * 0.17;
    c = mix(c, vec3f(0.56, 0.022, 0.012), line(vL.y, low, 0.15) * side);
    c = mix(c, vec3f(0.56, 0.022, 0.012), line(vL.y, low - 0.27, 0.035) * side);
    for (var i = 0; i < 4; i++) {
      glass = max(glass, pane(vec2f(f - 0.75 + f32(i) * 0.95, vL.y - 0.36), vec2f(0.24, 0.24)));
    }
    glass *= side;
    let door = side * step(0.0, -vL.x) * (line(f, -1.0, 0.012) + line(f, -2.35, 0.012)) * step(-0.85, vL.y) * step(vL.y, 0.8);
    c *= 1.0 - 0.45 * min(door, 1.0);
    c *= 1.0 - 0.12 * line(fract(f * 0.8), 0.5, 0.01);
  }
  if (vK > 1.5 && vK < 2.5) {
    let bars = vec2f(line(fract(vL.x * 2.1 + 0.5), 0.5, 0.05), line(fract(f * 1.45 + 0.12), 0.5, 0.04));
    glass = smoothstep(0.72, 0.78, vL.y) * (1.0 - max(bars.x * step(abs(vS.x), 0.8), bars.y * step(0.5, abs(vS.x)))) * smoothstep(
      1.34,
      1.28,
      vL.y
    );
  }
  if (vK > 4.5) {
    c *= 1.0 - 0.1 * line(fract(vL.x * 2.2), 0.5, 0.03);
    gl = 0.03;
  }
  if (glass > 0.0) { c = mix(c, vec3f(0.012, 0.018, 0.026), glass); }
  let o = lit(c, N, vP, 1.0, 1.0)
    + env(reflect(-V, N)) * mix(gl * (0.4 + pow(1.0 - max(dot(N, V), 0.0), 4.0)), 0.42, glass)
    + vec3f(1.0, 0.72, 0.38) * glass * uNight * 0.55 * step(vK, 1.5);
  O = vec4f(o, 1.0);
}
