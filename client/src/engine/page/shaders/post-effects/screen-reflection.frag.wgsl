#include "../common/common-uniforms.wgsl"
#include "../common/common-lib.wgsl"
in vU: vec2f;
out O: vec4f;
uniform tC: texture_2d<f32>;
uniform uVM: mat4x4f;
uniform uIM: mat4x4f;
uniform uPx: vec2f;
#include "./depth-read.wgsl"
#include "./normal-from-depth.wgsl"

fn pj(p: vec3f) -> vec2f {
  return p.xy / (-p.z * uPr) * 0.5 + 0.5;
}

fn main() {
  let q0 = vec2i(vU / uPx - 0.5);
  // меньше нуля — стекло дома: отражение не прибавляется к небу, а ложится поверх
  let al = min(
    min(textureLoad(tC, q0, 0).a, textureLoad(tC, q0 + vec2i(1, 0), 0).a),
    min(textureLoad(tC, q0 + vec2i(0, 1), 0).a, textureLoad(tC, q0 + 1, 0).a)
  );
  let k = select(1.0 - al, -al, al < 0.0);
  if (k < 0.03) {
    O = vec4f(0);
    return;
  }
  let d = z(vU);
  if (d > 900.0) {
    O = vec4f(0);
    return;
  }
  let P = ps(vU, d);
  let V = normalize(P);
  var N = mat3x3f(uIM[0].xyz, uIM[1].xyz, uIM[2].xyz) * pnr(vU, P, uPx);
  let W = (uIM * vec4f(P, 1)).xyz;
  if (N.y > 0.93) {
    N = vec3f(0, 1, 0);
    let q = W.xz;
    let a = 0.004 + 0.02 * uWet;
    let next = N.xz
    + ((vec2f(n2(q * 5.0 + uTime * uWet * 1.5), n2(q.yx * 5.3 - uTime * uWet * 1.7)) - 0.5) * a * 2.0 + (n2(q * 0.7) - 0.5) * a);
    N = vec3f(next.x, N.y, next.y);
    N = normalize(N);
  } else if (abs(N.y) < 0.12) {
    N = normalize(vec3f(N.x, 0.0, N.z));
    if (al < 0.0) {
      let q = W * vec3f(1.3, 0.9, 1.3);
      N = normalize(N + (vec3f(n2(q.xy + q.z), n2(q.zy + 7.0), n2(q.yx + q.z + 3.0)) - 0.5) * 0.011);
    }
  }
  let r = reflect(mat3x3f(uIM[0].xyz, uIM[1].xyz, uIM[2].xyz) * V, N);
  let R = mat3x3f(uVM[0].xyz, uVM[1].xyz, uVM[2].xyz) * r;
  let g = pgn(fragCoord.xy + 5.588238 * cycle(uFr, 16.0));
  var t = 0.06 + d * 0.004;
  var pt = 0.0;
  var hit = 0.0;
  var u = vU;
  for (var i = 0; i < SSN; i++) {
    let st = t * (1.0 + g * 0.34);
    var p = P + R * st;
    if (p.z > -0.1) { break; }
    u = pj(p);
    if (u.x < 0.0 || u.x > 1.0 || u.y < 0.0 || u.y > 1.0) { break; }
    let zz = z(u);
    let df = -p.z - zz;
    if (df > 0.0) {
      if (df < (st - pt) * 1.6 + 0.15 + d * 0.004) {
        var a = pt;
        var b = st;
        for (var j = 0; j < 5; j++) {
          let m = (a + b) * 0.5;
          p = P + R * m;
          u = pj(p);
          if (-p.z > z(u)) {
            b = m;
          } else {
            a = m;
          }
        }
        hit = 1.0;
        break;
      }
    }
    pt = st;
    t *= 1.34;
  }
  let e = env(r);
  let b = smoothstep(vec2f(0), vec2f(0.07), u) * smoothstep(vec2f(0), vec2f(0.07), 1.0 - u);
  if (hit > 0.5) {
    let f = b.x * b.y * smoothstep(-0.02, 0.06, dot(R, V) + 0.6);
    O = vec4f((min(textureSample(tC, tCSampler, u).rgb, vec3f(24)) - select(e, vec3f(0), al < 0.0)) * f, f);
  } else if (al < 0.0) {
    O = vec4f(0);
  } else {
    let L = uSun - r;
    let h = length(L.xz - r.xz * dot(L.xz, r.xz));
    let v = L.y;
    var chosen: vec3f;
    if (uNight < 0.5) {
      chosen = uSunC * exp(-h * h * 700.0 - v * v * 40.0) * (0.5 + uWet) * step(0.0, r.y);
    } else {
      chosen = vec3f(0);
    }
    O = vec4f(chosen, 1);
  }
}
