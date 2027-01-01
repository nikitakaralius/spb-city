in vL: vec3f;
in vP: vec3f;
in vN: vec3f;
out O: vec4f;

fn main() {
  let t = clamp((vL.z - 7.0) / 3.8, 0.0, 1.0);
  let flicker = sin(uTime * 46.0 - t * 22.0) * 0.08 + sin(uTime * 73.0 + t * 9.0) * 0.05;
  let core = pow(1.0 - t, 2.0);
  let rim = abs(dot(normalize(vN), normalize(uCam - vP)));
  var color = mix(vec3f(0.19, 0.41, 1.8), vec3f(1.4, 0.87, 0.33), core);
  color += vec3f(1.4, 1.6, 1.9) * pow(0.5 + 0.5 * sin(t * 25.0 - uTime * 12.0), 4.0) * (1.0 - t);
  O = vec4f(color * (1.2 + flicker), clamp((1.0 - t + flicker) * (0.6 + rim), 0.0, 1.0));
}
