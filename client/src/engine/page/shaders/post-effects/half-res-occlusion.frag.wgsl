in vU: vec2f;
out O: vec4f;
uniform uPx: vec2f;
uniform uFr: f32;
#include "./depth-read.wgsl"
#include "./normal-from-depth.wgsl"

fn main() {
  let d = z(vU);
  if (d > 700.0) {
    O = vec4f(1, d, 0, 1);
    return;
  }
  let P = ps(vU, d);
  let N = pnr(vU, P, uPx);
  let V = normalize(-P);
  let R = mix(1.5, 7.0, smoothstep(4.0, 120.0, d));
  var s = 0.0;
#ifdef G4
  let g4 = vec2i(fragCoord.xy) & vec2i(3);
  // узор 4×4: его снимают четыре выборки в comp()
  let r1 = f32((g4.x * 4 + g4.y) * 7 % 16) / 16.0;
  let r2 = (f32((g4.x + g4.y * 2) * 5 % 8) + 0.5) / 8.0;
#else
  let r1 = pgn(fragCoord.xy + 5.588238 * cycle(uFr, 16.0));
  let r2 = fract(r1 * 7.13 + fragCoord.x * 0.5 + fragCoord.y * 0.25);
#endif
  for (var i = 0; i < 2; i++) {
    let f = (f32(i) + r1) * 1.5707963;
    let w = vec2f(cos(f), sin(f));
    let D = vec3f(w, 0);
    let Q = D - dot(D, V) * V;
    let A = normalize(cross(D, V));
    let pn = N - A * dot(N, A);
    let L = length(pn) + 1.0e-4;
    let cn = clamp(dot(pn, V) / L, 0.0, 1.0);
    let n = sign(dot(Q, pn)) * acos(cn);
    var h = vec2f(cos(n - 1.5707963), cos(n + 1.5707963));
    let o = w * min(vec2f(R / d) / uPr * 0.5, vec2f(0.16));
    for (var k = 0; k < 2; k++) {
      let lo = h[k];
      var c = lo;
      for (var j = 0; j < 5; j++) {
        var t = (f32(j) + r2) / 5.0;
        t = t * t + 0.012;
        let u = vU + o * t * select(1.0, -1.0, k == 0);
        let v = ps(u, z(u)) - P;
        let l = length(v) + 1.0e-4;
        c = max(c, mix(lo, dot(v, V) / l, clamp(1.6 - 1.6 * l * l / (R * R), 0.0, 1.0)));
      }
      h[k] = c;
    }
    let a = n + max(-acos(h.x) - n, -1.5707963);
    let b = n + min(acos(h.y) - n, 1.5707963);
    let sn = sin(n);
    s += L * 0.25 * (cn + 2.0 * a * sn - cos(2.0 * a - n) + (cn + 2.0 * b * sn - cos(2.0 * b - n)));
  }
#ifdef G4
  // вплотную к стене угол занимает полэкрана — там не затеняем
  O = vec4f(mix(1.0, pow(clamp(s * 0.5, 0.0, 1.0), 2.0), smoothstep(0.5, 1.8, d)), d, 0, 1);
#else
  O = vec4f(pow(clamp(s * 0.5, 0.0, 1.0), 1.2), d, 0, 1);
#endif
}
