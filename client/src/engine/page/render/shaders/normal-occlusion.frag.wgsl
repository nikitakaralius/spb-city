uniform tH: texture_2d<f32>;
uniform uK: vec4f;
uniform uZ: vec2f;
out O: vec4f;

fn H(p: vec2i) -> f32 {
  let n = i32(uZ.x);
  let t = textureLoad(tH, (p + n * 4) % vec2i(n), 0);
  return ((t.r * 255.0 + t.g) / 255.0 - 0.5) * uZ.y;
}

fn main() {
  let p = vec2i(fragCoord.xy);
  let n = i32(uZ.x);
  let w = uK.x / uZ.x;
  let h = H(p);
  var a = 0.0;
  let g = vec2f(
    2.0 * (H(p + vec2i(1, 0)) - H(p - vec2i(1, 0)))
    + H(p + vec2i(1, 1))
    - H(p + vec2i(-1, 1))
    + H(p + vec2i(1, -1))
    - H(p + vec2i(-1, -1)),
    2.0 * (H(p + vec2i(0, 1)) - H(p - vec2i(0, 1)))
    + H(p + vec2i(1, 1))
    - H(p + vec2i(1, -1))
    + H(p + vec2i(-1, 1))
    - H(p + vec2i(-1, -1))
  ) / (8.0 * w) * uK.z;
  for (var r = 0; r < 3; r++) {
    var chosen: i32;
    if (r == 0) {
      chosen = 1;
    } else if (r == 1) {
      chosen = 3;
    } else {
      chosen = 8;
    }
    let d = max(1, n * chosen / 512);
    var s = 0.0;
    for (var i = 0; i < 8; i++) {
      let b = f32(i) * 0.785398 + f32(r) * 0.4;
      s += max(0.0, H(p + vec2i(round(vec2f(cos(b), sin(b)) * f32(d)))) - h);
    }
    a += s / 8.0;
  }
  let m = normalize(vec3f(-g, 1.0));
  let t = textureLoad(tH, p, 0);
  O = vec4f(m.xy * 0.5 + 0.5, clamp(1.0 - a * uK.y, 0.0, 1.0) * t.a, t.b);
}
