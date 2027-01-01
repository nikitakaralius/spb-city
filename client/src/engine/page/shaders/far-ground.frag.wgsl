in vP: vec3f;
out O: vec4f;
uniform uMask: texture_2d<f32>;
uniform uMB: vec4f;
uniform uHole: vec2f;

fn main() {
  let u = vec2f((vP.x - uMB.x) / uMB.z, (uMB.y - -vP.z) / uMB.w);
  var w = 0.0;
  if (u.x > 0.0 && u.x < 1.0 && u.y > 0.0 && u.y < 1.0) {
    if (distance(vP.xz, uCam.xz) < uHole.x) { discard; return; }
    w = textureSample(uMask, uMaskSampler, u).r;
  } else if (u.x <= 0.0 && u.y > 0.2524 && u.y < 0.7333) { w = 1.0; }
  if (w > 0.5) { discard; return; }
  let a = fbm(vP.xz * 0.004);
  let b = n2(vP.xz * 0.02);
  var c = mix(vec3f(0.035, 0.062, 0.02), vec3f(0.1, 0.135, 0.04), smoothstep(0.44, 0.56, a)) * (0.75 + 0.45 * b);
  c = mix(c, vec3f(0.7, 0.75, 0.84) * (0.7 + 0.4 * b), uWinter * 0.85);
  O = vec4f(lit(c, vec3f(0, 1, 0), vP, 1.0, 0.0) + c * uSunC * max(uSun.y, 0.0) * 0.8, 1);
}
