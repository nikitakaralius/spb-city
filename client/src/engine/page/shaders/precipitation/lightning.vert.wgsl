in position: vec4f;
in aB: vec4f;
uniform uVP: mat4x4f;
uniform uRes: vec2f;
uniform uBolt: vec4f;
out vA: vec2f;

fn main() {
  var a = uVP * vec4f(position.xyz, 1);
  let b = uVP * vec4f(aB.xyz, 1);
  var t = (b.xy / max(b.w, 0.1) - a.xy / max(a.w, 0.1)) * uRes;
  t = normalize(vec2f(-t.y, t.x) + 1.0e-5);
  let k = aB.w;
  let w = max(uRes.y * 2.4 * k / max(a.w, 1.0), 1.1);
  a = vec4f(a.xy + t * position.w * w / uRes * a.w * 2.2, a.zw);
  vA = vec2f(position.w, k);
  clipPosition = select(vec4f(2, 2, 2, 1), a, a.w > 1.0);
}
