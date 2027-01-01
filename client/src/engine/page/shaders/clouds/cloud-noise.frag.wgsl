in vU: vec2f;
out O: vec4f;
uniform uZ: f32;

fn pc(v_in: vec3u) -> vec3u {
  var v = v_in;
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return v;
}

fn h3(p_in: vec3i, f: i32, s: u32) -> vec3f {
  var p = p_in;
  p = (p % vec3i(f) + f) % vec3i(f);
  return vec3f(pc(vec3u(p) + s * 37u)) / 4294967295.0;
}

fn pn(p_in: vec3f, f: i32, s: u32) -> f32 {
  var p = p_in;
  p *= f32(f);
  let i = vec3i(floor(p));
  let t = fract(p);
  let w = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
  var r = 0.0;
  for (var k = 0; k < 8; k++) {
    let o = vec3i(k & 1, (k >> 1) & 1, k >> 2);
    let g = h3(i + o, f, s) * 2.0 - 1.0;
    let q = mix(1.0 - w, w, vec3f(o));
    r += dot(normalize(g + 1.0e-4), t - vec3f(o)) * q.x * q.y * q.z;
  }
  return r;
}

fn wo(p_in: vec3f, f: i32, s: u32) -> f32 {
  var p = p_in;
  p *= f32(f);
  let i = vec3i(floor(p));
  let t = fract(p);
  var r = 1.0;
  for (var x = -1; x < 2; x++) {
    for (var y = -1; y < 2; y++) {
      for (var z = -1; z < 2; z++) {
        let o = vec3f(f32(x), f32(y), f32(z));
        let q = o + h3(i + vec3i(x, y, z), f, s) - t;
        r = min(r, dot(q, q));
      }
    }
  }
  return 1.0 - sqrt(r);
}

fn main() {
  let p = vec3f(vU, uZ);
  var a = 0.0;
  var m = 0.5;
  for (var i = 0; i < 5; i++) {
    a += pn(p, 4 << u32(i), 3u) * m;
    m *= 0.5;
  }
  a = clamp(a * 1.25 + 0.5, 0.0, 1.0);
  let w1 = wo(p, 4, 1u);
  let w2 = wo(p, 8, 2u);
  let w3 = wo(p, 16, 5u);
  let w4 = wo(p, 28, 7u);
  let lo = w1 * 0.625 + w2 * 0.25 + w3 * 0.125;
  let hi = w2 * 0.5 + w3 * 0.32 + w4 * 0.18;
  let b = pn(p + 0.31, 3, 11u) * 0.5 + pn(p, 6, 12u) * 0.3 + pn(p, 12, 13u) * 0.2;
  O = vec4f(clamp((a - (lo - 1.0)) / (2.0 - lo), 0.0, 1.0), hi, clamp(b * 1.4 + 0.5, 0.0, 1.0), lo);
}
