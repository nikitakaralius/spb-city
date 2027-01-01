#include "../facade/layout.wgsl"
var<private> ty: f32;
var<private> v7 = 0.0;
var<private> bay: bool;
var<private> tw: bool;
var<private> en: bool;
#include "../facade/stairs.wgsl"
#include "../facade/other-buildings.wgsl"

fn win1() -> vec3f {
  let b = bw * 0.5;
  if (ty > 0.5) {
    if (bay) { return vec3f(b - 0.07, 0.0, fh - 0.17); }
    if (ty == 7.0) {
      if (v7 == 1.0 || v7 == 3.0) { return vec3f(bw * 0.42, 0.3, fh - 0.7); }
      if (v7 == 2.0) { return vec3f(bw * 0.34, 0.4, 2.1); }
      return select(vec3f(0.88, 0.55, 1.75), vec3f(bw * 0.44, 0.9, 1.65), v7 == 4.0);
    }
    if (tw) { return vec3f(0.7, 0.85, select(0.0, 1.45, sd > 0.4 && ty != 5.0)); }
    if (ty == 3.0) { return vec3f(bw * 0.43, 0.8, 1.5); }
    var chosen: f32;
    if (ty == 5.0) {
      chosen = 0.92;
    } else if (ty < 4.0) {
      chosen = 0.76;
    } else {
      chosen = 0.85;
    }
    return vec3f(chosen, 0.85, 1.47);
  }
  if (k_ > 0.0) {
    if (st == 4.0) {
      if (k_ == 1.0) { return vec3f(bw * 0.47, 0.2, 2.35); }
      return select(vec3f(bw * 0.42, 0.9, fh - 1.7), vec3f(b - 0.02, 0.9, fh - 0.92), k_ == 2.0);
    }
    if (st == 5.0) {
      if (k_ == 7.0) { return vec3f(b - 0.03, 0.0, fh); }
      if (k_ == 2.0) { return vec3f(b, fh - 2.6, select(0.0, 1.3, ehs > 0.35)); }
      return vec3f(bw * 0.4, 1.4, fh * 0.55);
    }
    if (st == 7.0) {
      if (k_ == 1.0) { return vec3f(min(1.3, bw * 0.42), 0.02, 2.25); }
      if (k_ == 2.0) { return vec3f(0.55, 0.3, 1.4); }
      return select(vec3f(b - 0.03, 0.0, fh), vec3f(bw * 0.44, 0.85, H - 1.75), k_ == 3.0);
    }
    return vec3f(min(0.55, bw * 0.28), 0.75, 1.4);
  }
  if (old) {
    if (arc) { return vec3f(bw * 0.33, 0.35, fh * 0.74); }
    return vec3f(min(select(wk, 0.85, st == 6.0), bw * 0.3), 0.72, fh * select(hk - 0.03, 0.6, st == 6.0));
  }
  if (st == 2.0) { return vec3f(0.82, 0.85, 1.45); }
  if (st == 3.0) { return vec3f(bw * 0.4, 0.6, 1.85); }
  if (st == 4.0) { return vec3f(bw * 0.47, 0.55, fh - 0.8); }
  if (st == 5.0) { return vec3f(bw * 0.34, 1.4, fh * 0.55); }
  if (st == 8.0) {
    return select(vec3f(0.75, 0.85, 1.45), vec3f(min(1.05, bw * 0.35), 0.8, min(1.75, fh - 1.0)), nf < 4.0);
  }
  return select(vec3f(min(0.65, bw * 0.26), 0.9, 1.4), vec3f(0.5, 0.5, 0.0), st == 7.0);
}
