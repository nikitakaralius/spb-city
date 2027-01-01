#include "./vertex-shadow.wgsl"
in vA: vec4f;
in vG: vec4f;
in vS_: vec3f;
in vU: vec2f;
flat in fN: vec3f;
flat in fW: vec4f;
flat in fG: vec4f;
flat in fO: vec4f;
flat in fB: vec4f;
flat in fR: vec4f;
flat in fX: vec4f;
flat in fL: vec3f;
out O: vec4f;

fn bpal(h: f32) -> vec3f {
  if (h < 0.3) { return vec3f(0.5, 0.49, 0.46); }
  if (h < 0.45) { return vec3f(0.2, 0.3, 0.38); }
  if (h < 0.58) { return vec3f(0.24, 0.33, 0.24); }
  if (h < 0.7) { return vec3f(0.5, 0.42, 0.26); }
  if (h < 0.8) { return vec3f(0.38, 0.2, 0.14); }
  return select(vec3f(0.3, 0.31, 0.32), vec3f(0.6, 0.6, 0.58), h < 0.9);
}

fn main() {
  let v = vU.y - fG.z;
  let g = vec2f(vU.x / fG.x, v / fG.y);
  let id = floor(g);
  let c = vec2f((g.x - id.x - 0.5) * fG.x, (g.y - id.y) * fG.y);
  let e = fwidth(vU) + 0.01;
  var w = select(fW.rgb, fL, id.y < 1.0);
  let in_ = step(0.0, id.y) * step(id.y, fG.w - 1.0);
  if (fB.a > 0.0 && c.y > fR.x && c.y < fR.y && cycle(id.x + floor(fX.x * 5.0), fR.z) < fR.w) {
    w = mix(w, fB.rgb, fB.a * in_);
  }
  if (fX.w > 0.5 && id.y > 0.0 && c.y < 0.98 && abs(c.x) < 1.4) {
    let m = cycle(id.x, 6.0);
    if (m == 4.0 || m == 2.0 - fX.w) {
      w = mix(w, bpal(h2(vec2f(id.x * 3.0 + fX.x * 91.0, id.y))) * 0.95, in_);
    }
  }
  let a = clamp((fO.xz - abs(c - vec2f(0.0, fO.y))) / e + 0.5, vec2f(0.0), vec2f(1.0));
  let k = mix(a.x * a.y, fO.w, smoothstep(0.35, 1.1, max(e.x, e.y) / min(fG.x, fG.y) * 2.0)) * in_ * step(1.0e-4, fO.w);
  var fr_ = vec3f(0);
  var fk = 0.0;
  if (e.x < 0.14 && in_ > 0.5 && fO.w > 0.0) {
    let q = c - vec2f(0.0, fO.y);
    let h = fO.xz;
    let o = abs(q) - h;
    let d = max(o.x, o.y);
    let n = smoothstep(0.14, 0.05, e.x);
    let z = min(min(-d, abs(q.x)), abs(q.y - h.y * 0.36));
    fr_ = mix(vec3f(0.62, 0.6, 0.55), w * 0.55, 0.35);
    fk = smoothstep(0.055 + e.x, 0.055 - e.x * 0.5, z) * n * step(d, 0.0);
    w *= 1.0 + 0.16 * n * smoothstep(0.2 + e.x, 0.2 - e.x, d) * step(0.0, d);
    w *= 1.0 - 0.35 * n * smoothstep(0.09, 0.0, abs(q.y + h.y + 0.07));
  }
  if (e.x < 0.14 && id.y < 1.0 && fX.z > 0.8 && v > 0.0) {
    let m = abs(fract(v / 0.46) - 0.5) * 0.92;
    w *= 1.0 - 0.2 * smoothstep(0.41, 0.46, m) * smoothstep(0.12, 0.04, e.x);
  }
  let ao = mix(fX.z, 1.0, smoothstep(0.0, 8.0, vU.y));
  var S: f32;
  if (vA.w > 0.0) {
    S = shF(vS_, fN);
  } else {
    S = 0.0;
  }
  var l = vA.rgb * ao;
  if (uNight > 0.5 && fW.a != 0.0) {
    var cs: f32;
    if (fW.a > 0.0) {
      cs = cos(3.14159 * vU.x / fG.x);
      cs *= cs;
      cs = 1.5 * mix(cs * cs * cs * cs, cs, smoothstep(1.0, 15.0, vU.y));
      l += vec3f(1.0, 0.72, 0.4) * uNight * fW.a * (0.14 + cs) * (exp(-vU.y * 0.085) + 0.07) * vG.a;
    } else {
      cs = 0.5 + 0.5 * cos(vU.x * 0.63);
      l += vec3f(1.0, 0.7, 0.42) * uNight * 0.42 * (0.3 + cs * cs) * (exp(-vU.y * 0.17) + 0.12) * vG.a;
    }
  }
  let q = w * (uSunC * (vA.w * S) + l);
  var gl = vG.rgb;
  if (uNight > 0.05 && k > 0.0) {
    let r = h2(vec2f(id.x + fX.y * 71.0, id.y + fX.x * 131.0));
    let r2 = fract(r * 37.7);
    gl += mix(vec3f(1.0, 0.5, 0.17), mix(vec3f(1.0, 0.7, 0.38), vec3f(0.72, 0.85, 1.0), step(0.9, r2)), fract(r * 3.3)) * (uNight * 2.0 * (0.35
      + 0.8 * r2) * 0.95 * vG.a * step(liv(r), uLit * 0.95));
  }
  O = vec4f(mix(q, mix(gl, fr_ * (uSunC * (vA.w * S) + l), fk), k), 1);
}
