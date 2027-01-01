in vP: vec3f;
flat in vO: vec3f;
out O: vec4f;

fn main() {
  let v = vP - uCam;
  let d = length(v);
  let out_ = normalize(vP.xz - vO.xy);
  let slant = 1.0 - abs(dot(v / d, vec3f(out_.x, 0, out_.y)));
  let near = smoothstep(140.0, 8.0, d);
  let h = max(vP.y, 0.0);
  let t = uTime * 0.16;
  let soft0 = 1.0 - smoothstep(120.0, 500.0, d);
  let veil = n3(vec3f(vP.xz * 0.085, h * 0.018 - t)) * 0.65
    + n3(vec3f(vP.xz * 0.31 + 7.0, h * 0.03 - t * 1.7)) * 0.35 * soft0
    + 0.17 * (1.0 - soft0);
  let thread = pow(1.0 - abs(fract(n2(vP.xz * 0.07 + t * 0.6) * 2.5 + h * 0.0015 + t * 0.35) * 2.0 - 1.0), 7.0) * (0.35
    + 0.65 * soft0);
  let rise = pow(max(0.0, 1.0 - h / FADE_HEIGHT), 1.15);
  let foot = exp(-h * 0.22);
  let body = mix(0.36, 0.3, near) * (0.45 + 0.9 * veil) + 0.16 * slant * slant * slant;
  var a = (body + thread * mix(0.16, 0.3, near)) * rise + foot * 0.16 * (0.6 + 0.8 * veil);
  a *= smoothstep(0.4, 5.0, d);
  if (a < 0.004) { discard; return; }
  let day = 1.0 - uNight;
  let c = mix(vec3f(0.05, 0.36, 0.95), vec3f(0.4, 0.7, 1.0), clamp(thread * 0.9 + foot * 0.4 + veil * 0.25, 0.0, 1.0)) * (mix(
    0.95,
    0.5,
    near
  )
    + day * mix(0.62, 1.05, near));
  O = vec4f(mix(c, c, 0.65), min(a, 0.62));
}
