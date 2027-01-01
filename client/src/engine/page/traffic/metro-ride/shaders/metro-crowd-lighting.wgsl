uniform uSun: vec3f;
uniform uSunC: vec3f;
uniform uAmbT: vec3f;
uniform uAmbB: vec3f;
uniform uNight: f32;
uniform uWinter: f32;
uniform uOut: f32;
uniform uSh: f32;
uniform uOne: f32;

fn h2(p_in: vec2f) -> f32 {
  var p = p_in;
  p = fract(p * vec2f(0.1031, 0.103));
  p += dot(p, p.yx + 33.33);
  return fract((p.x + p.y) * p.x * 1.7);
}

fn n2(p: vec2f) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2f(1, 0)), f.x), mix(h2(i + vec2f(0, 1)), h2(i + vec2f(1, 1)), f.x), f.y);
}

const W = vec3f(1.0, 0.86, 0.66);
#define lit lit_

fn mlit(c_in: vec3f, N: vec3f, vP: vec3f) -> vec3f {
  var c = c_in;
  let m = select(12, 20, abs(vP.x) > 9.7 - uSh && uOut < 2.0);
  let vT = vec2f(0);
  var L = vec3f(0);
  var Sp = L;
  let V = normalize(uCam - vP);
  let RV = reflect(-V, N);
  var Q = vP;
  let vL = vP;
  Q.x += sign(Q.x) * uSh;
  let az = abs(vP.z);
  let d = length(uCam - vP);
#include "../../shaders/station-lamps.wgsl"
  return c * L;
}

#undef lit

fn lit(c: vec3f, N: vec3f, P: vec3f, ao: f32, s: f32) -> vec3f {
  return mlit(c, N, P) * (0.35 + 0.65 * ao);
}

var<private> sp_ = 0.0;

fn shadow(P: vec3f, N: vec3f) -> f32 {
  return 1.0;
}

fn lamps(P: vec3f, N: vec3f) -> vec3f {
  return mlit(vec3f(1), N, P);
}

fn litS(c: vec3f, N: vec3f, ao: f32, S: f32, L: vec3f) -> vec3f {
  return c * L * (0.35 + 0.65 * ao);
}

fn env(v: vec3f) -> vec3f {
  return vec3f(0.3, 0.26, 0.2) * (0.6 + 0.4 * v.y);
}

#define uSunC (uSunC * uOut)
#define uAmbT mix(vec3f(0.26, 0.22, 0.17), uAmbT, uOut)
#define uWinter 0.0
