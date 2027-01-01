in vP: vec3f;
in vN: vec3f;
in vK: vec4f;
in vT: vec2f;
flat in vS: f32;
out O: vec4f;

fn main() {
#include "../common/clip-discard.wgsl"
  var N = normalize(vN);
  if (dot(N, uCam - vP) < 0.0) { N = -N; }
  O = vec4f(
    vK.rgb * (mix(uAmbB, uAmbT, N.y * 0.5 + 0.5) + uSunC * max(dot(N, uSun), 0.0) * 0.8 + uNight * vec3f(0.34, 0.2, 0.1)),
    1
  );
}
