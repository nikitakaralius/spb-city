in vA: vec3f;
uniform uWx: vec4f;
out O: vec4f;

fn main() {
  var q = pointCoord - 0.5;
  let c = cos(vA.z);
  let s = sin(vA.z);
  q = mat2x2f(c, s, -s, c) * q;
  q.y *= 1.35;
  let a = atan2(q.y, q.x);
  let d = length(q) * (1.0 + 0.07 * sin(a * 3.0) + 0.07 * sin(a * 7.0 + 1.0));
  O = vec4f(
    uAmbT * 1.25 + uHor * 0.55 + uSunC * 0.12 + vec3f(1.0, 0.7, 0.4) * uNight * 0.3 + vec3f(0.7, 0.8, 1.0) * uWx.y,
    smoothstep(0.5, mix(0.18, 0.02, vA.y), d) * vA.x * 0.92
  );
}
