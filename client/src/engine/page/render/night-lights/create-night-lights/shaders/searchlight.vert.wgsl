in position: vec3f;
in iP: vec4f;
uniform uVP: mat4x4f;
uniform uBm: f32;
out vQ: vec2f;
out vC: vec3f;

fn main() {
  let t = uTime * 0.16 + iP.w * 2.4;
  let L = 820.0;
  let h = vec2f(sin(t * 1.3) + 0.5 * sin(t * 0.7 + iP.w), cos(t) + 0.4 * sin(t * 1.9)) * 0.42;
  // маяк парка 300-летия: луч ходит по кругу
  let M = iP.w > 6.5;
  var D: vec3f;
  if (M) {
    D = vec3f(cos(uTime * 0.55), 0.012, sin(uTime * 0.55));
  } else {
    D = normalize(vec3f(h.x, 1.0, h.y));
  }
  let A = iP.xyz;
  var p = A + D * L * position.y;
  var s = cross(D, uCam - p);
  s = normalize(s + 1.0e-5);
  p += s * position.x * select(1.6 + 30.0 * position.y, 0.5 + 11.0 * position.y, M);
  vQ = position.xy;
  let e = cycle(iP.w, 3.0);
  var chosen: vec3f;
  if (e < 1.0) {
    chosen = vec3f(0.62, 0.78, 1.0);
  } else if (e < 2.0) {
    chosen = vec3f(1.0, 0.9, 0.72);
  } else {
    chosen = vec3f(0.8, 0.72, 1.0);
  }
  vC = chosen * select(uBm, 0.7, M) * uNight * smoothstep(20.0, 160.0, distance(uCam, p));
  clipPosition = uVP * vec4f(p, 1);
}
