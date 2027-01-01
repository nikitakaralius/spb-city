in vA: vec2f;
uniform uBolt: vec4f;
out O: vec4f;

fn main() {
  let k = 1.0 - abs(vA.x);
  O = vec4f(mix(vec3f(0.55, 0.6, 1.0), vec3f(1.0), k) * uBolt.w * (k * k * 60.0 * vA.y + 6.0 * k * vA.y), 1.0);
}
