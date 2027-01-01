in position: vec3f;
out vD: vec3f;
uniform uIVP: mat4x4f;

fn main() {
  let a = uIVP * vec4f(position.xy, 1, 1);
  let b = uIVP * vec4f(position.xy, -1, 1);
  vD = a.xyz / a.w - b.xyz / b.w;
  clipPosition = vec4f(position.xy, 1, 1);
  clipPosition.z = 0.9999999;
}
