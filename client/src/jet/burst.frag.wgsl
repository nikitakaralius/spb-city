in vQ: vec2f;
in vP: vec3f;
flat in vAge: f32;
flat in vTrail: f32;
out O: vec4f;

fn hash(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn cloud(p: vec2f) -> f32 {
  let a = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(a), hash(a + vec2f(1, 0)), f.x), mix(hash(a + vec2f(0, 1)), hash(a + 1.0), f.x), f.y);
}

fn main() {
  if (vTrail > 0.5) {
    let a = (1.0 - abs(vQ.x)) * (1.0 - abs(vQ.y)) * (1.0 - smoothstep(0.07, 0.14, vAge));
    O = vec4f(8.0, 3.1, 0.48, a);
    return;
  }
  let p = vQ * 4.0 - vec2f(0.0, vAge * 3.0);
  let noise = cloud(p) * 0.6 + cloud(p * 2.2) * 0.3 + cloud(p * 5.1) * 0.1;
  let r = length(vQ) + 0.54 * (noise - 0.5);
  let a = (1.0 - smoothstep(0.5, 0.88, r)) * (1.0 - smoothstep(0.24, 1.05, vAge));
  if (a < 0.01) { discard; return; }
  let hot = 1.0 - smoothstep(0.22, 0.99, r + vAge * 2.4);
  let smoke = mix(vec3f(0.034, 0.029, 0.026), vec3f(0.38, 0.32, 0.27), noise);
  let flame = mix(vec3f(2.6, 0.22, 0.015), vec3f(9.0, 5.0, 1.2), hot * hot);
  O = vec4f(mix(smoke, flame, hot), a);
}
