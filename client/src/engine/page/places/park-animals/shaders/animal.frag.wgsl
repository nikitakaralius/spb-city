in vP: vec3f;
in vN: vec3f;
in vR: vec3f;
in vK: vec4f;
flat in vI: vec2f;
out O: vec4f;

fn main() {
#ifdef DEPTH
  O = vec4f(1);
#else
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  var c = vK.rgb;
  let w = vK.a;
  if (dot(N, V) < 0.0) { N = -N; }
  if (w > 0.8) {
    let s = pow(max(dot(reflect(-V, N), normalize(vec3f(0.3, 0.9, 0.2))), 0.0), 20.0);
    O = vec4f(lit(c, N, vP, 1.0, 1.0) + uAmbT * s * 2.0, 1);
    return;
  }
  if (w > 0.5) {
    if (fract(vI.x * 0.5) > 0.25) {
      c = mix(vec3f(0.17, 0.115, 0.07), vec3f(0.075, 0.05, 0.032), smoothstep(0.45, 0.6, n2(vR.xz * 70.0)));
    }
  } else if (w > 0.1) {
    let f = n2(vR.xz * 130.0 + vR.y * 90.0);
    c *= 0.72 + 0.56 * f;
    if (w < 0.3) {
      c = mix(c, vec3f(0.7, 0.71, 0.73) * (0.85 + 0.25 * f), uWinter * 0.93);
    } else if (w > 0.35) { c = mix(c, vec3f(0.23, 0.215, 0.205) * (0.7 + 0.6 * f), uWinter * 0.85); }
  }
  var q = lit(c, N, vP, 1.0, 1.0);
  q += c * pow(1.0 - max(dot(N, V), 0.0), 3.0) * (uAmbT * 0.6);
  O = vec4f(q, select(1.0, 2.0 + vI.y, vI.y > 0.5));
#endif
}
