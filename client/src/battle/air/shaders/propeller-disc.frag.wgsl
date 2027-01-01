in vP: vec3f;
in vQ: vec2f;
out O: vec4f;

fn main() {
  let r = length(vQ);
  let a = atan2(vQ.y, vQ.x);
  let d = smoothstep(1.0, 0.97, r) * (0.13 + 0.1 * pow(0.5 + 0.5 * cos(a * 4.0 + uTime * 9.0), 3.0));
  if (d < 0.01) { discard; return; }
  let c = mix(vec3f(0.03), vec3f(0.6, 0.38, 0.05), smoothstep(0.85, 0.9, r));
  O = vec4f(c * (uSunC + uAmbT * 2.0) * 0.35, d);
}
