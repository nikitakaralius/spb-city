in vU: vec3f;
uniform uPour: f32;
out O: vec4f;

fn main() {
  let t = vU.z;
  let y = vU.y * 0.5 + 0.5;
  let x = vU.x;
  let R = 0.25 + 0.7 * t;
  let h = 0.75 * sin(min(1.0, t * 1.4) * 3.14) * (1.0 - 0.2 * t);
  let cr = smoothstep(0.16, 0.02, abs(abs(x) - R * (0.55 + 0.5 * y))) * step(y, h * 0.8);
  var dr = 0.0;
  for (var i = 0; i < 4; i++) {
    let f = f32(i);
    let a = (f - 1.5) * 0.55;
    let p = vec2f(a * (0.4 + t * 1.1), h * (0.9 + 0.25 * sin(f * 2.3)) * 1.1 - t * t * 0.35);
    dr = max(dr, smoothstep(0.13, 0.04, length(vec2f(x - p.x, y - p.y))));
  }
  O = vec4f(uAmbT * 1.3 + uHor * 0.8 + vec3f(1.0, 0.72, 0.45) * uNight * 0.25, max(cr * 0.55, dr) * (1.0 - t) * uPour * 0.75);
}
