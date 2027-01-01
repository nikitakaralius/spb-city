uniform uSun: vec3f;
uniform uSunC: vec3f;
uniform uAmbT: vec3f;
uniform uAmbB: vec3f;
uniform uZen: vec3f;
uniform uHor: vec3f;
uniform uGlow: vec3f;
uniform uCam: vec3f;
uniform uNight: f32;
uniform uWinter: f32;
uniform uAut: f32;
uniform uTime: f32;
uniform uClip: f32;
uniform uLit: f32;
uniform uWet: f32;
uniform uWl: f32;
uniform uFast: f32;
uniform uFr: f32;
uniform uCab: vec4f;

fn cab(p: vec2f) -> f32 {
  let r = p - uCab.xy;
  return step(6.6, abs(dot(r, uCab.zw))) + step(1.3, abs(dot(r, vec2f(-uCab.w, uCab.z)))) + step(length(uCab.zw), 0.5);
}

uniform uS0: texture_depth_2d;
uniform uS1: texture_depth_2d;
uniform uS2: texture_depth_2d;
uniform uM0: mat4x4f;
uniform uM1: mat4x4f;
uniform uM2: mat4x4f;
uniform uTx: vec3f;
uniform uCar: vec4f;
uniform uSir: vec4f;
uniform uLamp: texture_2d<f32>;
uniform uLampF: texture_2d<f32>;
uniform uFwC: vec3f;
uniform uFwP: vec3f;
uniform uLampO: vec3f;
uniform uLampG: vec3f;
uniform uMt: texture_2d_array<f32>;

// запечённые материалы (src/mat.js) и gs.mat 0–2
uniform uMq: f32;
#include "../sky-uniforms.wgsl"
