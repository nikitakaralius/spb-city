// смаз движения
in vU: vec2f;
out O: vec4f;
uniform tC: texture_2d<f32>;
uniform uOs: vec4f;
uniform uBx: vec4f;
uniform uPM: mat4x4f;
uniform uPB: mat4x4f;
uniform uIV: mat4x4f;
uniform uMb: f32;
#include "./depth-read.wgsl"

fn main() {
  var c = textureSampleLevel(tC, tCSampler, vU, 0.0).rgb;
  let r = pgn(fragCoord.xy);
  {
    let d = textureSampleLevel(tD, tDSampler, vU, 0.0).r;
    let e = vec4f(vU * 2.0 - 1.0, d * 2.0 - 1.0, 1);
    var p = uPM * e;
    if (uBx.w > 0.0) {
      let w = uIV * e;
      // свой транспорт едет вместе с камерой
      if (distance(w.xyz / w.w, uBx.xyz) < uBx.w) { p = uPB * e; }
    }
    var v = (p.xy / p.w * 0.5 + 0.5 - vU) * uMb;
    let l = length(v * uOs.xy);
    if (l > 0.8) {
      v *= min(1.0, uOs.y * 0.05 / l);
      var s = vec3f(0);
      for (var i = 0; i < 12; i++) {
        s += textureSampleLevel(tC, tCSampler, clamp(vU + v * ((f32(i) + r) / 12.0 - 0.5), vec2f(0.0), vec2f(1.0)), 0.0).rgb;
      }
      c = s / 12.0;
    }
  }
  O = vec4f(c, 1);
}
