in vP: vec3f;
in vN: vec3f;
flat in vK: vec2f;
out O: vec4f;

fn main() {
  let N = normalize(vN);
  let V = normalize(uCam - vP);
  let metal = max(vK.x, 1.0 - vK.y);
  let tint = mix(vec3f(0.42, 0.02, 0.015), vec3f(0.36, 0.2, 0.05), metal);
  let c = lit(tint, N, vP, 1.0, 1.0) + env(reflect(-V, N)) * mix(vec3f(0.05), vec3f(0.5, 0.31, 0.09), metal);
  O = vec4f(c, 1.0);
}
