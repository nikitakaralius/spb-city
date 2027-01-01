in vU: vec2f;
out O: vec4f;
uniform tD: texture_2d<f32>;
uniform uNF: vec2f;
uniform uPr: vec2f;
uniform uPx: vec2f;

fn z(u: vec2f) -> f32 {
  let d = textureSampleLevel(tD, tDSampler, u, 0.0).r;
  return uNF.x * uNF.y / (uNF.y - d * (uNF.y - uNF.x));
}

fn ps(u: vec2f, d: f32) -> vec3f {
  return vec3f((u * 2.0 - 1.0) * uPr * d, -d);
}

fn main() {
  let d = z(vU);
  if (d > 900.0) {
    O = vec4f(1, d, 0, 1);
    return;
  }
  let P = ps(vU, d);
  let e = uPx;
  let a = ps(vU + vec2f(e.x, 0), z(vU + vec2f(e.x, 0))) - P;
  let b = P - ps(vU - vec2f(e.x, 0), z(vU - vec2f(e.x, 0)));
  let c = ps(vU + vec2f(0, e.y), z(vU + vec2f(0, e.y))) - P;
  let f = P - ps(vU - vec2f(0, e.y), z(vU - vec2f(0, e.y)));
  let N = normalize(cross(select(b, a, abs(a.z) < abs(b.z)), select(f, c, abs(c.z) < abs(f.z))));
#ifdef G4
  let g4 = vec2i(fragCoord.xy) & vec2i(3);
  let r = f32((g4.x * 4 + g4.y) * 7 % 16) * 0.3927;
#else
  let r = fract(52.9829189 * fract(dot(fragCoord.xy, vec2f(0.06711056, 0.00583715)))) * 6.283;
#endif
  let R = mix(0.9, 3.0, smoothstep(5.0, 60.0, d));
  var s = 0.0;
  for (var i = 0; i < 14; i++) {
    let t = (f32(i) + 0.5) / 14.0;
    let an = r + f32(i) * 2.4;
    var o = vec2f(cos(an), sin(an)) * t * R / d / uPr * 0.5;
    o = clamp(o, vec2f(-0.18), vec2f(0.18));
    let q = z(vU + o);
    let v = ps(vU + o, q) - P;
    let l = length(v);
    s += max(dot(v, N) / l - 0.12, 0.0) * smoothstep(R * 1.6, R * 0.4, l);
  }
  O = vec4f(clamp(1.0 - s / 14.0 * 2.3, 0.0, 1.0), d, 0, 1);
}
