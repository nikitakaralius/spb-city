in vK: vec4f;
out O: vec4f;

fn main() {
  let d = length(pointCoord - 0.5);
  let a = smoothstep(0.5, 0.22, d) * min(vK.a, 1.0);
  if (a < 0.01) { discard; return; }
  var c: vec3f;
  if (vK.r > 1.5) {
    c = vK.rgb;
  } else {
    c = vK.rgb * (uAmbT * 0.8 + uSunC * 0.34 * smoothstep(-0.02, 0.1, uSun.y) + vec3f(1.0, 0.7, 0.42) * uNight * 0.22);
  }
  O = vec4f(c, a);
}
