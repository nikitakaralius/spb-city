in position: vec3f;
in normal: vec3f;
in color: vec3f;
uniform offset: vec3f;
uniform turn: vec3f;
uniform shift: vec3f;
uniform twist: vec3f;
uniform pivot: vec3f;
uniform lens: vec2f;
out n: vec3f;
out c: vec3f;
out p: vec3f;

fn rotate(v_in: vec3f, by: vec3f) -> vec3f {
  var v = v_in;
  var s = sin(by.z);
  var k = cos(by.z);
  v = vec3f(v.x * k - v.y * s, v.x * s + v.y * k, v.z);
  s = sin(by.x);
  k = cos(by.x);
  v = vec3f(v.x, v.y * k - v.z * s, v.y * s + v.z * k);
  s = sin(by.y);
  k = cos(by.y);
  return vec3f(v.x * k + v.z * s, v.y, -v.x * s + v.z * k);
}

fn main() {
  p = rotate(rotate(position - pivot, twist) + pivot + shift, turn) + offset;
  n = rotate(rotate(normal, twist), turn);
  c = color;
  clipPosition = vec4f(p.xy * lens, -p.z * 0.002 - 0.02, -p.z);
}
