in aD: vec4f;
in aI: vec2f;
uniform uVP: mat4x4f;
uniform uA: array<vec4f, 14>;
uniform uB: array<vec4f, 14>;
uniform uRes: vec2f;
uniform uBig: f32;
out vC: vec3f;

fn main() {
  let i = i32(aI.x);
  let a = uA[i];
  let b = uB[i];
  let T = 1.35;
  let t = a.w - aI.y * select(0.012 + 0.012 * min(a.w - 1.35, 1.0), 0.03, a.w < 1.35);
  let l = 1.0 - aI.y / 11.0;
  var p = a.xyz;
  vC = vec3f(0);
  var sz = 1.0;
  clipPosition = vec4f(2, 2, 2, 1);
  pointSize = 1.0;
  if (a.w < 0.0) { return; }
  if (t < T) {
    if (aD.w > 0.01 || t < 0.0) { return; }
    let k = 1.0 - t / T;
    p.y = uWl + (a.y - uWl) * (1.0 - k * k);
    let next = p.xz + vec2f(sin(t * 21.0 + a.x), cos(t * 17.0)) * 0.35;
    p = vec3f(next.x, p.y, next.y);
    vC = vec3f(1.0, 0.62, 0.28) * l * 2.2;
  } else {
    let e = t - T;
    var d = normalize(aD.xyz);
    var R: f32;
    if (b.w < 0.5) {
      R = 46.0;
    } else if (b.w < 1.5) {
      R = 52.0;
    } else if (b.w < 2.5) {
      R = 40.0;
    } else {
      R = 34.0;
    }
    if (b.w > 1.5 && b.w < 2.5) {
      d = normalize(vec3f(d.x, d.x * 0.35 + d.z * 0.25 + d.y * 0.06, d.z));
    } else {
      d *= 0.82 + 0.18 * fract(aD.w * 7.0);
    }
    let wl = b.w > 0.5 && b.w < 1.5;
    var D = select(2.1, 1.2, wl);
    if (b.w > 4.5) {
      let r2 = step(0.5, fract(aD.w * 7.7));
      R = mix(26.0, 50.0, r2);
      D = 1.9;
    }
    R *= 1.0 + uBig * 0.6;
    p += d * R * (1.0 - exp(-e * D));
    p.y -= select(2.6, 4.2, wl) * e * e;
    var f = exp(-e * select(1.25, 0.75, wl)) * smoothstep(select(2.9, 3.6, wl), 1.6, e);
    if (e > 1.0) { f *= 0.45 + 0.9 * step(0.45, fract(aD.w * 37.0 + e * 7.0)); }
    var c = b.rgb;
    if (b.w > 2.5 && b.w < 3.5 && fract(aD.w * 13.0) > 0.5) { c = vec3f(1.0, 0.82, 0.5); }
    if (b.w > 4.5 && fract(aD.w * 7.7) < 0.5) { c = c.gbr; }
    vC = mix(c, vec3f(1.0), exp(-e * 9.0) * 0.7) * f * l * l * 3.6 * (1.0 + uNight * 0.2 + uBig * 0.25);
    sz = 1.0 + uBig * 0.5 + exp(-e * 5.0);
  }
  clipPosition = uVP * vec4f(p, 1);
  pointSize = clamp(sz * uRes.y * 1.15 / clipPosition.w, 1.4 + uBig * 0.8, 7.0);
}
