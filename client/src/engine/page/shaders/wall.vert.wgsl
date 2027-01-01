in aE: vec4f;
in aY: vec4f;
in aC: vec4f;
in aF: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vU: vec2f;
flat out vD: vec4f;
flat out vC: vec4f;
flat out vF: vec4f;
flat out vN: vec3f;
flat out vA: f32;

fn main() {
  let e = aE * 0.05;
  let y0 = aY.x * 0.05;
  let y1 = aY.y * 0.05;
  let i = vertexIndex;
  var d = e.zw - e.xy;
  let L = length(d);
  d /= L;
  vN = vec3f(-d.y, 0.0, d.x);
#ifdef CORN
  let k = i / 2;
  let s = f32(i & 1);
  let st = aC.w;
  var o: f32;
  var h: f32;
  let top = k < 8;
  let H = y1 - y0;
  let b = select(0.0, 0.6, y0 < 1.0);
  var fh0: f32;
  if (st == 6.0) {
    fh0 = 4.6;
  } else if (st == 1.0) {
    fh0 = 3.5;
  } else {
    fh0 = 3.7;
  }
  let nf = max(1.0, floor((H - 1.0 - b) / fh0 + 0.5));
  let fh = (H - 1.0 - b) / nf;
  let P0 = array<f32, 8>(0.0, 0.12, 0.14, 0.42, 0.5, 0.5, 0.58, 0.0);
  let P1 = array<f32, 8>(-0.95, -0.85, -0.55, -0.38, -0.3, -0.1, 0.0, 0.05);
  let Q0 = array<f32, 4>(0.0, 0.13, 0.16, 0.0);
  let Q1 = array<f32, 4>(-0.12, -0.08, 0.1, 0.17);
  if (top) {
    o = P0[k];
    h = y1 + P1[k];
  } else {
    o = Q0[k - 8];
    h = y0 + b + fh + Q1[k - 8];
  }
  let fi = i32(aF.x);
  let ok = (st == 0.0 || st == 1.0 || st == 6.0) && fi < 128 && H > 4.0 && (top || (nf > 1.5 && y0 < 1.0 && fi % 8 >= 4));
  if (H < 6.0) { o *= 0.5; }
  if ((fi & 16) != 0) {
    o *= 0.6;
  } else if (st == 0.0) { o *= 0.78 + 0.34 * fract(aF.y * 0.137); }
  let ea = aF.z / 60.0 * o;
  let eb = aF.w / 60.0 * o;
  let p = mix(e.xy - d * ea, e.zw + d * eb, s) + vN.xz * o;
  vP = vec3f(p.x, h, p.y) + modelMatrix[3].xyz;
  vU = vec2f(s * L, h);
  if (!ok) {
    clipPosition = vec4f(2, 2, 2, 1);
    return;
  }
#else
  let s = select(0.0, 1.0, i == 1 || i == 2);
  let t = select(0.0, 1.0, i > 1);
  var p = mix(e.xy, e.zw, s);
  let y = mix(select(y0, -0.3, y0 < 0.5), y1, t);
  let sh = fract(aY.w * 0.618) * 0.05;
  p += vN.xz * sh + d * (s * 2.0 - 1.0) * sh;
  vP = vec3f(p.x, y, p.y) + modelMatrix[3].xyz;
  vU = vec2f(s * L, y);
#endif
  vD = vec4f(L, y0, y1, aY.w);
  vC = vec4f(aC.rgb / 255.0, aC.w);
  vF = vec4f(aF.x, aF.y / 255.0, aF.z, aF.w);
  vA = aY.z;
  clipPosition = uVP * vec4f(vP, 1);
}
