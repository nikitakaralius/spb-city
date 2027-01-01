in position: vec3f;
in normal: vec3f;
in color: vec4f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vK: vec4f;
out vT: vec2f;
flat out vS: f32;

fn main() {
  var p = position;
  var n = normal;
  vK = color;
  vS = iB.w;
  vT = vec2f(0);
  p *= vec3f(iB.x, iB.y, iB.z);
  let c = cos(iA.w);
  let s = sin(iA.w);
  p = vec3f(p.x * c + p.z * s, p.y, -p.x * s + p.z * c);
  n = vec3f(n.x * c + n.z * s, n.y, -n.x * s + n.z * c);
  vP = p + iA.xyz + modelMatrix[3].xyz;
  vN = n;
  clipPosition = uVP * vec4f(vP, 1);
}
