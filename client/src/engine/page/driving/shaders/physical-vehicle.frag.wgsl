in vP: vec3f;
in vN: vec3f;
in vPaint: vec3f;
in vLight: vec3f;
in vGloss: f32;
out O: vec4f;

fn main() {
#ifdef DEPTH
  O = vec4f(1.0);
#else
  let n = normalize(vN);
  let eye = normalize(uCam - vP);
  var col = lit(vPaint, n, vP, 1.0, 1.0);
  if (vGloss > 0.0) {
    let edge = pow(1.0 - clamp(dot(n, eye), 0.0, 1.0), 4.0);
    col = mix(col, env(reflect(-eye, n)), vGloss * (0.48 + edge));
  }
  if (vGloss > 0.3) {
    let facing = abs(dot(n, eye));
    let edge = pow(1.0 - clamp(facing, 0.0, 1.0), 3.0);
    let pane = mix(vec3f(0.095, 0.19, 0.25), env(reflect(-eye, n)), 0.37 + 0.36 * edge);
    O = vec4f(pane, 0.215 + 0.33 * edge);
  } else {
    O = vec4f(col + vLight, 1.0);
  }
#endif
}
