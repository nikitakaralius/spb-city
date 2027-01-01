// рисует значки неоновых вывесок и лампы
in vQ: vec2f;
in vP: vec3f;
flat in vK: vec2f;
out O: vec4f;

fn sg(p_in: vec2f, a: vec2f, b_in: vec2f) -> f32 {
  var p = p_in;
  var b = b_in;
  p -= a;
  b -= a;
  return length(p - b * clamp(dot(p, b) / dot(b, b), 0.0, 1.0));
}

fn main() {
  var p = vQ;
  if (vK.x < 0.0) {
    let r = max(1.0 - length(p), 0.0);
    let c = select(vec3f(1.0, 0.68, 0.34), vec3f(0.8, 0.9, 1.0), vK.y < 0.35);
    O = vec4f(c * (r * r * 0.5 + 3.0 * smoothstep(0.72, 0.95, r)) * uNight, 0.0);
    return;
  }
  p.x *= select(-1.0, 1.0, isFront);
  let px = max(fwidth(vQ.y), 0.001);
  var a = 1.0;
  var d = 1.0;
  let t = uTime;
  var c: vec3f;
  if (vK.x < 1.5) {
    let q = abs(p);
    let x = min(max(q.x - 0.92, q.y - 0.32), max(q.y - 0.92, q.x - 0.32));
    a = smoothstep(px, -px, x);
    if (a < 0.01) { discard; return; }
    c = vec3f(0.06, 1.0, 0.28);
    let w = fract(t * 0.45);
    let r = max(q.x, q.y);
    var f = 0.12 + 0.9 * smoothstep(0.2, 0.0, abs(r - w * 1.25)) + 1.2 * smoothstep(0.05 + px, 0.02, abs(x + 0.09));
    let g = fract(p * 9.0) - 0.5;
    f *= mix(1.0, smoothstep(0.45, 0.2, length(g)) * 1.6, smoothstep(0.09, 0.03, px));
    O = vec4f(mix(vec3f(0.02, 0.05, 0.03) * (uAmbT + 0.1), c * f, 0.25 + 0.75 * uNight) * mix(0.35, 3.2, uNight), a);
  } else {
    let k = cycle(vK.x - 2.0, 5.0);
    let h = floor((vK.x - 1.99) / 5.0);
    if (k < 0.5) {
      d = min(
        min(sg(p, vec2f(-0.6, 0.65), vec2f(0.6, 0.65)), sg(p, vec2f(-0.6, 0.65), vec2f(0, -0.02))),
        min(
          sg(p, vec2f(0.6, 0.65), vec2f(0, -0.02)),
          min(sg(p, vec2f(0, -0.02), vec2f(0, -0.68)), sg(p, vec2f(-0.34, -0.68), vec2f(0.34, -0.68)))
        )
      );
      d = min(d, abs(length(p - vec2f(0.12, 0.38)) - 0.1));
    } else if (k < 1.5) {
      let q = abs(p - vec2f(-0.12, -0.1)) - vec2f(0.4, 0.52);
      d = abs(length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - 0.05);
      let e = length((p - vec2f(0.38, -0.1)) * vec2f(1.0, 0.8));
      d = min(d, select(9.0, abs(e - 0.26), p.x > 0.36));
      d = min(d, select(9.0, abs(length(vec2f(fract((p.x + 0.12) * 2.4) - 0.5, (p.y - 0.5) * 2.4)) - 0.46) / 2.4, p.y > 0.4));
      if (abs(p.x + 0.12) > 0.6 && p.y > 0.4) { d = 1.0; }
    } else if (k < 2.5) {
      d = min(
        min(
          abs(length((p - vec2f(-0.38, -0.5)) * vec2f(0.8, 1.0)) - 0.17),
          abs(length((p - vec2f(0.34, -0.36)) * vec2f(0.8, 1.0)) - 0.17)
        ),
        min(
          min(sg(p, vec2f(-0.17, -0.5), vec2f(-0.17, 0.52)), sg(p, vec2f(0.55, -0.36), vec2f(0.55, 0.7))),
          sg(p, vec2f(-0.17, 0.52), vec2f(0.55, 0.7))
        )
      );
    } else if (k < 3.5) {
      d = abs(length(p - vec2f(0, 0.25)) - 0.42);
      let e = abs(length(p - vec2f(0.2, 0.34)) - 0.36);
      d = select(d, 1.0, length(p - vec2f(0.2, 0.34)) < 0.36);
      d = min(d, select(1.0, e, length(p - vec2f(0, 0.25)) < 0.42));
      var chosen: f32;
      if (abs(p.x) < 0.8) {
        chosen = abs(p.y + 0.45 - 0.09 * sin(p.x * 9.0)) * 0.8;
      } else {
        chosen = 1.0;
      }
      d = min(d, chosen);
      var chosen2: f32;
      if (abs(p.x) < 0.55) {
        chosen2 = abs(p.y + 0.7 - 0.09 * sin(p.x * 9.0)) * 0.8;
      } else {
        chosen2 = 1.0;
      }
      d = min(d, chosen2);
    } else {
      d = min(
        sg(p, vec2f(-0.7, 0.5), vec2f(0.1, 0.5)),
        min(
          sg(p, vec2f(0.1, 0.5), vec2f(0.1, -0.55)),
          min(sg(p, vec2f(0.1, -0.55), vec2f(-0.18, -0.25)), sg(p, vec2f(0.1, -0.55), vec2f(0.38, -0.25)))
        )
      );
      d = min(d, length(fract((p - vec2f(0.62, 0.1)) * vec2f(1, 3.0)) - 0.5) / 3.0 + select(0.0, 1.0, abs(p.x - 0.62 - 0.0) > 0.5));
    }
    if (h < 0.5) {
      c = vec3f(1.0, 0.08, 0.35);
    } else if (h < 1.5) {
      c = vec3f(0.08, 0.5, 1.0);
    } else if (h < 2.5) {
      c = vec3f(1.0, 0.32, 0.04);
    } else if (h < 3.5) {
      c = vec3f(0.5, 0.14, 1.0);
    } else {
      c = vec3f(0.05, 0.9, 0.65);
    }
    var z = vK.y;
    z = 1.0 - 0.65 * step(0.93, fract(sin(floor(t * 9.0) + z * 50.0) * 43.7)) * step(0.8, z);
    let w = 0.035;
    let co = smoothstep(w + px, w - px * 0.5, d);
    let gw = exp(-max(d - w, 0.0) * 9.0);
    let q = abs(p) - vec2f(0.86);
    let bd = smoothstep(px, -px, length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - 0.08);
    a = max(bd * 0.82, co);
    let bk = vec3f(0.02, 0.022, 0.028) * (1.0 + uAmbT * 2.0);
    O = vec4f(bk * 0.8 + mix(vec3f(0.5), mix(c, vec3f(1.0), 0.35) * 7.0 * z, uNight) * co + c * gw * bd * 1.1 * uNight * z, a);
  }
  if (O.a < 0.02) { discard; return; }
  O = vec4f(O.rgb * O.a, O.a) * smoothstep(0.02, 0.2, uNight);
}
