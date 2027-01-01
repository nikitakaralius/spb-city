in aP: vec2f;
in aL: vec4f;
uniform uO3: vec3f;
out vk: f32;

fn main() {
  vk = floor(aL.y * 255.0 + 0.5);
  let q = (aP - uO3.xy) / uO3.z * 2.0;
  clipPosition = select(vec4f(q, 0, 1), vec4f(2, 2, 2, 1), vk > 2.5 || max(abs(q.x), abs(q.y)) > 1.02);
  pointSize = 14.0;
}
