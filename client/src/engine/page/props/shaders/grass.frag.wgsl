in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
flat in vS: f32;
flat in vG: f32;
out O: vec4f;

fn main() {
  if (vP.y - uClip < 0.0) { discard; return; }
  let V = normalize(uCam - vP);
  let N = normalize(vec3f(0, 1, 0) + vN * 0.45);
  var c: vec3f;
  if (vK.w > 1.5) {
    if (fract(vS * 613.0) < 0.6) {
      c = vec3f(0.8, 0.58, 0.03);
    } else if (vK.r > 0.5) {
      c = vec3f(0.78, 0.77, 0.72);
    } else {
      c = vec3f(0.8, 0.58, 0.03);
    }
    O = vec4f(lit(c, N, vP, 1.0, 1.0), 1);
    return;
  }
  let a = fbm(vP.xz * 0.21);
  let d = smoothstep(0.55, 0.8, fbm(vP.xz * 0.083 + 3.0));
  let y = vK.w;
  c = mix(vec3f(0.05, 0.076, 0.021), vec3f(0.092, 0.112, 0.036), a);
  c = mix(c, vec3f(0.125, 0.115, 0.05), d * 0.45);
  c *= (0.62 + 0.8 * y) * (0.82 + 0.4 * fract(vS * 37.0));
  if (fract(vS * 91.0) > 0.93) { c = mix(c, vec3f(0.2, 0.17, 0.075), 0.6 * y); }
  c = mix(c, vec3f(0.13, 0.125, 0.035) * (0.5 + 0.8 * y), uAut * (0.12 + 0.2 * y));
  var q = lit(c, N, vP, 0.55 + 0.45 * y, 1.0);
  q *= 1.0 + 0.45 * max(vG, 0.0) * y;
  q += c * uSunC * pow(max(dot(-V, uSun), 0.0), 4.0) * 0.7 * y;
  O = vec4f(q, 1);
}
