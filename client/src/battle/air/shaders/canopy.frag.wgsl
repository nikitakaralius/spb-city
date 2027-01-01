in vP: vec3f;
in vN: vec3f;
in vQ: vec2f;
in vK: vec2f;
flat in vA: vec3f;
flat in vB: vec3f;
flat in vC: vec3f;
out O: vec4f;

fn main() {
  let k = vK.x;
  var N = normalize(vN);
  let V = normalize(uCam - vP);
  if (dot(N, V) < 0.0) { N = -N; }
  var c = vec3f(0.025, 0.028, 0.034);
  var glow = vec3f(0);
  if (IS_CLOTH) {
    let cell = floor(vK.y);
    let part = fract(vK.y);
    let mid = abs(cell - MIDDLE_CELL);
    let along = abs(vQ.x);
    if (vQ.y < 0.5) {
      if (mid > 7.5) {
        c = vC;
      } else if (mid > 4.5) {
        c = vA;
      } else if (mid > 2.5) {
        c = vB;
      } else {
        c = vA;
      }
    } else if (vQ.y < 1.5) {
      if (cycle(cell, 2.0) < 0.5) {
        c = vA;
      } else if (mid > 5.5) {
        c = vC;
      } else {
        c = vB;
      }
    } else {
      let slope = along * 3.0 + mid * 0.33;
      if (slope < 2.2) {
        c = vA;
      } else if (slope < 3.1) {
        c = vC;
      } else {
        c = vB;
      }
    }
    c *= 1.0 - 0.3 * smoothstep(0.05 + fwidth(vK.y), 0.02, min(part, 1.0 - part));
    if (vQ.x <= 0.0 && along < 0.075) { c = vec3f(0.012); }
    glow = c * uSunC * max(dot(-N, uSun), 0.0) * 0.42 + c * (uAmbT * 0.35 + 0.012 * uNight);
  } else if (IS_LINE) {
    c = mix(vA, vec3f(0.5), 0.55) * 0.55;
  } else if (IS_PILOT) {
    if (vK.y < 0.5) {
      c = vA * 0.7;
    } else if (vK.y < 1.5) {
      c = vec3f(0.55, 0.33, 0.22);
    } else {
      c = vec3f(0.03, 0.035, 0.05);
    }
  }
  O = vec4f(lit(c, N, vP, 1.0, 1.0) + glow, 1.0);
}
