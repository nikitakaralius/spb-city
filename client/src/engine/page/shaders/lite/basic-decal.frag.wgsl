in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vM: i32;
out O: vec4f;

fn main() {
  let m = vM;
  if (m == 25) {
    O = vec4f(
      vec3f(0.012, 0.013, 0.016) + uAmbT * 0.02,
      min(1.0, vT.x * 1.5) * clamp((1.0 - abs(vT.y)) / max(fwidth(vT.y), 1.0e-4), 0.0, 1.0)
    );
    return;
  }
  var px = max(length(dpdx(vP)), length(dpdy(vP)));
  var W = 0.0;
  px = min(px, 1.6 * sqrt(length(dpdx(vP)) * length(dpdy(vP))));
  var c = vec3f(0.5, 0.5, 0.48);
  if (m == 5) {
    let w = 0.075 + px * 0.3;
    let ln = max(floor(vK.r * 25.5 + 0.5), 1.0);
    let bt = i32(vK.g * 255.0 + 0.5);
    let lw = select(3.4, vK.b * 255.0 / (8.0 * ln), (bt & 16) != 0);
    let p = vT.y / lw + ln * 0.5;
    let id = floor(p + 0.5);
    let e = abs(p - id) * lw;
    if (id < 0.5 || id > ln - 0.5) { discard; return; }
    let mid = vK.g <= 0.5 && abs(id - select(ln * 0.5, f32(bt & 15), (bt & 16) != 0)) < 0.3;
    let mode = i32(vK.r * 255.0 + 0.5) % 10;
    let customLine = mode == 2 || (mode == 1 && mid);
    if (customLine) { discard; return; }
    W = smoothstep(w + px * 0.4, w - px * 0.4, e) * step(fract(vT.x / select(12.0, 9.0, mid)), select(0.33, 0.66, mid)) * smoothstep(
      0.45,
      0.15,
      px
    );
  } else if (m == 60) {
    c = vec3f(0.86, 0.86, 0.82);
    W = 0.96 * (1.0 - smoothstep(125.0, 275.0, length(uCam - vP)));
  } else if (m == 61) {
    let f = abs(fract(vT.y) - 0.5);
    c = select(vec3f(0.85, 0.85, 0.82), vec3f(0.79, 0.55, 0.09), vT.x > 0.5 && cycle(floor(vT.y), 2.0) > 0.5);
    let band = 1.0 - smoothstep(0.2, 0.29, f);
    W = band * 0.96 * (1.0 - smoothstep(125.0, 275.0, length(uCam - vP)));
  } else if (m == 6) {
    W = smoothstep(0.02 + px, 0.0, abs(fract(vT.y) - 0.5) - 0.25) * (smoothstep(0.5, 0.2, px) * 0.8 + 0.2) * 0.8;
    c = select(vec3f(0.66), vec3f(0.65, 0.5, 0.12), cycle(floor(vT.y), 2.0) > 0.5);
  } else if (m == 7 || m == 13) {
    W = smoothstep(0.04 + px * 0.5, 0.03, abs(abs(vT.y) - 0.76)) * smoothstep(0.6, 0.2, px);
    c = select(vec3f(0.2), vec3f(0.12, 0.13, 0.14), m == 7);
  } else {
    discard;
    return;
  }
  W *= (0.62 + 0.45 * nz(vP.xz * 0.9).r) * (1.0 - uWinter * 0.45);
  if (W < 0.03) { discard; return; }
  O = vec4f(litS(c, vec3f(0, 1, 0), 1.0, 1.0, lamps(vP, vec3f(0, 1, 0))), W);
}
