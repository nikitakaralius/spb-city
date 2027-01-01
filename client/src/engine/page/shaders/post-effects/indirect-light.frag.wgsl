in vU: vec2f;
out O: vec4f;
uniform tA: texture_2d<f32>;
uniform uPx: vec2f;
uniform uFr: f32;
#include "./depth-read.wgsl"
#include "./normal-from-depth.wgsl"

fn bc(v_in: u32) -> f32 {
  var v = v_in;
  v = v - ((v >> 1u) & 0x55555555u);
  v = (v & 0x33333333u) + ((v >> 2u) & 0x33333333u);
  return f32((((v + (v >> 4u)) & 0xF0F0F0Fu) * 0x1010101u) >> 24u);
}

fn ac(x: f32) -> f32 {
  let a = abs(x);
  let r = (1.5707963 - 0.156583 * a) * sqrt(1.0 - min(a, 1.0));
  return select(r, 3.14159265 - r, x < 0.0);
}

fn main() {
  let d = z(vU);
  if (d > 140.0) {
    O = vec4f(0, 0, 0, min(d, 3.0e4));
    return;
  }
  var P = ps(vU, d);
  let N = pnr(vU, P, uPx);
  let V = normalize(-P);
  var G = vec3f(0);
  P += N * d * 0.002;
  let R = mix(6.0, 30.0, smoothstep(3.0, 50.0, d));
  let th = mix(0.5, 2.5, smoothstep(5.0, 80.0, d));
  let r1 = pgn(fragCoord.xy + 5.588238 * cycle(uFr, 16.0));
  let r2 = fract(r1 * 7.13 + fragCoord.x * 0.5 + fragCoord.y * 0.25);
  let sc = min(vec2f(R / d) / uPr * 0.5, vec2f(0.4, 0.45));
  for (var i = 0; i < 2; i++) {
    let f = (f32(i) + r1) * 1.5707963;
    let w = vec2f(cos(f), sin(f));
    let D = vec3f(w, 0);
    let Q = D - dot(D, V) * V;
    let A = normalize(cross(D, V));
    let pn = N - A * dot(N, A);
    let L = length(pn) + 1.0e-4;
    let n = sign(dot(Q, pn)) * ac(clamp(dot(pn, V) / L, 0.0, 1.0));
    var mk = 0u;
    for (var k = 0; k < 2; k++) {
      let sg = select(1.0, -1.0, k == 0);
      for (var j = 0; j < 7; j++) {
        var t = (f32(j) + r2) / 7.0;
        t = t * t + 0.006;
        let u = vU + w * sc * t * sg;
        if (u.x < 0.0 || u.y < 0.0 || u.x > 1.0 || u.y > 1.0) { break; }
        let q = textureSampleLevel(tA, tASampler, u, 0.0);
        if (q.a > 2.9e4) { continue; }
        let v = ps(u, q.a) - P;
        let l = length(v) + 1.0e-4;
        let h = v / l;
        let a = ac(dot(h, V));
        let b = ac(dot(normalize(v - V * th), V));
        var x = clamp((vec2f(a, b) * sg - n) / 3.14159265 + 0.5, vec2f(0.0), vec2f(1.0));
        if (x.x > x.y) { x = x.yx; }
        let i0 = u32(x.x * 32.0);
        let c = u32(ceil((x.y - x.x) * 32.0));
        if (c == 0u || i0 > 31u) { continue; }
        let bt = select((1u << c) - 1u, 0xFFFFFFFFu, c > 31u) << i0;
        let nw = bt & ~mk;
        mk |= bt;
        if (nw == 0u) { continue; }
        let e = smoothstep(vec2f(0), vec2f(0.06), u) * smoothstep(vec2f(0), vec2f(0.06), 1.0 - u);
        G += q.rgb * bc(nw) * max(dot(N, h), 0.0) * sqrt(max(1.0 - dot(h, V) * dot(h, V), 0.0)) * e.x * e.y * clamp(
          2.0 - 2.0 * l / R,
          0.0,
          1.0
        );
      }
    }
  }
  O = vec4f(G * (3.14159265 / 64.0), min(d, 3.0e4));
  if (!(O.r + O.g + O.b < 1.0e4)) { O = vec4f(vec3f(0), O.a); }
}
