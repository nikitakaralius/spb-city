in aX: vec4f;
in aK: vec4f;
uniform uVP: mat4x4f;
uniform uPH: f32;
out vK: vec4f;

fn main() {
  vK = aK;
  let p = uVP * vec4f(aX.xyz, 1);
  clipPosition = p;
  vK.a *= smoothstep(0.25, 1.1, p.w);
  pointSize = clamp(aX.w * uPH / max(p.w, 0.05), 1.0, 120.0);
}
