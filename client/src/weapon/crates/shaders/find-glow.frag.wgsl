// Вблизи вещь видно и так, поэтому рядом свечение слабее. Издалека и с высоты его нет.
in vP: vec3f;
in vQ: vec2f;
flat in vS: vec4f;
in vSeen: vec2f;
out O: vec4f;

fn main() {
  let soft0 = max(0.0, 1.0 - length(vQ));
  let far = vSeen.x;
  var glow: f32;
  if (vS.w > 0.5) {
    glow = pow(soft0, 1.5) * 0.6;
  } else {
    glow = pow(soft0, 1.6) * 0.6 * smoothstep(0.0, 0.3, vSeen.y);
  }
  let a = glow * mix(0.28, 1.0, smoothstep(8.0, 40.0, far)) * smoothstep(1.2, 4.0, far) * smoothstep(75.0, 45.0, far);
  if (a < 0.004) { discard; return; }
  O = vec4f(vS.rgb * 1.3, a);
}
