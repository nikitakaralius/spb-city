in position: vec3f;
in aA: vec4f;
in aB: vec4f;
out vP: vec2f;
flat out vA: vec4f;
flat out vB: vec4f;
uniform uO: vec4f;

fn main() {
  vP = position.xy;
  vA = aA;
  vB = aB;
  clipPosition = vec4f((position.xy - uO.xy) * uO.z * 2.0, 0, 1);
}
