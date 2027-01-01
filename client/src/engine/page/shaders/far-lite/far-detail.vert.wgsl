#include "./vertex-lighting.wgsl"
#include "./shadow-offset.wgsl"
in aP: vec4f;
in aN: vec4f;
in aK: vec4f;
in aT: vec2f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
uniform uMat: mat4x4f;
uniform uS: f32;
out vA: vec4f;
out vE: vec4f;
out vK: vec4f;
out vP: vec3f;
out vN: vec3f;
flat out vM: i32;

fn main() {
  let w = uMat * vec4f(aP.xyz * uS, 1);
  var P = w.xyz + modelMatrix[3].xyz;
  let N = normalize(mat3x3f(uMat[0].xyz, uMat[1].xyz, uMat[2].xyz) * aN.xyz);
  let V = normalize(uCam - P);
  var m = i32(aP.w + 0.5);
  vM = m;
  m &= 63;
  vK = aK / 255.0;
  var k = lin(vK.rgb);
  if (((m == 29 || (m == 34 && aK.b < 111.0)) && uWinter > 0.5)
    || (m == 30 && uWinter < 0.5)
    || (m == 32 && uNight < 0.5)
    || m == 31
    || m == 25) {
    P = uCam;
  }
  clipPosition = uVP * vec4f(P, 1);
  amb_(P, N);
  var A = ambL(N) + lamps0(P, N);
  var E = vec3f(0);
  let nl = max(dot(N, uSun), 0.0) * cSh(P);
  var ro: f32;
  if (m == 3) {
    ro = 0.7 - 0.7 * uWinter;
  } else if (m == 9 || m == 15 || m == 29) {
    ro = 0.5;
  } else if (m == 2) {
    ro = 0.6;
  } else {
    ro = 0.0;
  }
  var sp = 0.0;
  if (ro > 0.02) {
    let e = exp2(-9.28 * max(dot(N, V), 0.0));
    let R = 0.045 + max(1.0 - ro - 0.045, 0.0) * e * (1.0 - ro);
    sp = spec1(N, V, ro, 0.045);
    sp /= 1.0 + sp * ro * 7.0;
    E = env(normalize(reflect(-V, N) + N * ro * ro)) * R;
  }
  if (uWet > 0.01 && (m == 3 || m == 2)) {
    E += env(reflect(-V, N)) * uWet * 0.35 * pow(1.0 - max(dot(N, V), 0.0), 3.0);
  }
  if (m == 11) {
    E = metalS(vec3f(1.0, 0.66, 0.22) * 0.97, N, V, 0.06, 1.0, A);
    k = vec3f(0);
    sp = 0.0;
  }
  if (m == 34) {
    E += k * uNight * 1.9;
    k *= 0.8;
  }
  if (m == 14) { A *= 0.55; }
  if (m == 9 || m == 14 || m == 15 || m == 29) { k *= 0.93; }
  if (m == 2) { k *= mix(0.51, 0.12, smoothstep(-0.9, -2.3, P.y)); }
  if (m != 11 && m != 34) { k *= 1.0 - 0.22 * uWet; }
  vK = vec4f(k, vK.a);
  vA = vec4f(A, nl);
  vE = vec4f(E, sp);
  vP = P;
  vN = N;
  fS = off_();
}
