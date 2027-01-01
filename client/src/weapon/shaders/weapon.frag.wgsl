in n: vec3f;
in c: vec3f;
in p: vec3f;
uniform sun: vec3f;
uniform sunColor: vec3f;
uniform sky: vec3f;
uniform earth: vec3f;
uniform flash: f32;
out o: vec4f;

fn main() {
  let m = normalize(n);
  let v = normalize(-p);
  let h = normalize(sun + v);
  let light = mix(earth, sky, m.y * 0.5 + 0.5)
    + sunColor * max(dot(m, sun), 0.0)
    + vec3f(1.0, 0.62, 0.25) * flash * (0.35 + max(-m.z, 0.0));
  let shine = sunColor * pow(max(dot(m, h), 0.0), 42.0) * 0.22 + sky * pow(1.0 - max(dot(m, v), 0.0), 4.0) * 0.25;
  var x = c * light + shine;
  x = x / (1.0 + x);
  o = vec4f(pow(x, vec3f(1.0 / 2.2)), 1.0);
}
