in vU: vec2f;
out O: vec4f;
uniform tH: texture_2d<f32>;
uniform uS2: texture_depth_2d;
uniform uM2: mat4x4f;
uniform uCtO: vec4f;

fn t(p: vec2f, y: f32) -> f32 {
  let q = (uM2 * vec4f(p.x, y, p.y, 1)).xyz;
  if (max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.49) { return textureSampleCompare(uS2, uS2Sampler, q.xy, q.z); }
  return -1.0;
}

fn main() {
  var y = 419.0 - 429.0 * textureSample(tH, tHSampler, vec2f(vU.x, 1.0 - vU.y)).r;
  y = max(y, 0.0);
  let p = uCtO.xy + vU * uCtO.z;
  var l = t(p, 1.5);
  var h = t(p, 10.0);
  if (l < 0.0) {
    if (uCtO.w > 0.5) { discard; return; }
    l = 0.5;
    h = 0.6;
  }
  let o = select(0.0, 1.0, y < 3.5);
  O = vec4f(min(y / 64.0, 1.0), o, l * o, h * o);
}
