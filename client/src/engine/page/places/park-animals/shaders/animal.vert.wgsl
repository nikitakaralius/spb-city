in position: vec3f;
in normal: vec3f;
in aV: vec3f;
in color: vec4f;
in aG: vec2f;
in iA: vec4f;
in iP: vec4f;
in iQ: vec4f;
uniform uHd: vec3f;
uniform uVP: mat4x4f;
uniform modelMatrix: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vR: vec3f;
out vK: vec4f;
flat out vI: vec2f;

fn r2(p: vec2f, a: f32) -> vec2f {
  let c = cos(a);
  let s = sin(a);
  return vec2f(p.x * c - p.y * s, p.x * s + p.y * c);
}

fn main() {
  var p = position;
  var n = normal;
  let g = aG.x;
  let w = aG.y;
  var a = 0.0;
  vI = vec2f(cycle(iQ.w, 16.0), floor(iQ.w / 16.0));
  if (g == 7.0) {
    p = vec3f(p.x, r2(p.yz - aV.yz, -iQ.z) + aV.yz);
    n = vec3f(n.x, r2(n.yz, -iQ.z));
  }
  if (g == 2.0) {
    let b = iQ.z * 0.12;
    let k = iQ.z * 0.35 + 1.0e-3;
    let t = k * w;
    let q = vec2f(1.0 - cos(t), -sin(t)) / k + r2(vec2f(p.y - aV.y, 0.0), t);
    p = aV + vec3f(p.x - aV.x, r2(q, b));
    n = vec3f(n.x, r2(n.yz, t + b));
  }
  if (g > 2.5 && g < 4.5) { a = -iP.w - sin(iP.y) * iP.z * (1.0 - 2.0 * w); }
  if (g > 4.5 && g < 6.5) { a = sin(iP.y) * iP.z * 1.15 + w * iP.x; }
  if (a != 0.0) {
    p = vec3f(p.x, r2(p.yz - aV.yz, a) + aV.yz);
    n = vec3f(n.x, r2(n.yz, a));
  }
  if (g == 8.0) { p = select(vec3f(0, 0.05, 0), p, fract(vI.x) > 0.5); }
  if (g == 1.0 || g == 7.0 || g == 8.0) {
    let o = uHd;
    p -= o;
    p = vec3f(p.x, r2(p.yz, -iQ.x));
    let next = r2(p.zx, iQ.y);
    p = vec3f(next.y, p.y, next.x);
    p += o;
    n = vec3f(n.x, r2(n.yz, -iQ.x));
    let next2 = r2(n.zx, iQ.y);
    n = vec3f(next2.y, n.y, next2.x);
  }
  p = vec3f(p.x, r2(p.yz, -iP.x));
  n = vec3f(n.x, r2(n.yz, -iP.x));
  let next3 = r2(p.zx, iA.w);
  p = vec3f(next3.y, p.y, next3.x);
  let next4 = r2(n.zx, iA.w);
  n = vec3f(next4.y, n.y, next4.x);
  vK = color;
  vR = position;
  let r = p + iA.xyz + (modelMatrix[3].xyz - uCam);
  vP = r + uCam;
  vN = n;
  clipPosition = uVP * vec4f(r, 0) + uVP * vec4f(uCam, 1);
}
