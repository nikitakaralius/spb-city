uniform uVP: mat4x4f;
uniform uRes: vec2f;
out vC: vec3f;

fn dot_(p: vec3f, c: vec3f, R: f32, far: f32) {
  let q = uVP * vec4f(p, 1);
  let d = max(length(p - uCam), 1.0);
  let m = max(uRes.y / 900.0, 0.8) * 2.3;
  let s = uRes.y * R / d;
  clipPosition = q;
  clipPosition.z -= 0.00002 * q.w;
  pointSize = clamp(s, m, 48.0);
  // у горизонта огни ложатся в одну строку и сливались в белую полосу; с высоты они врозь
  vC = c * min(1.0, pow(far / d, 0.95)) / (1.0 + d * d * 3.6e-8) * min(1.0, 0.3 + s / m) * min(
    1.0,
    max(2.0e7 / (d * d), uCam.y * 14.0 / d)
  );
}
