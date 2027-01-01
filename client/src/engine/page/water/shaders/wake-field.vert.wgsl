in position: vec3f;
in aD: vec4f;
in aE: vec4f;
out vD: vec4f;
out vE: vec4f;
uniform uO: vec4f;

fn main() {
  vD = aD;
  vE = aE;
  clipPosition = vec4f((position.xy - uO.xy) * uO.z * 2.0, 0, 1);
}
