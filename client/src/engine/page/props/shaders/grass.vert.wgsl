in position: vec3f;
in normal: vec3f;
in color: vec4f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
uniform uR: f32;
out vP: vec3f;
out vN: vec3f;
out vK: vec4f;
flat out vS: f32;
flat out vG: f32;

fn gust(b: vec2f) -> f32 {
  let u = dot(b, vec2f(0.86, -0.51));
  let v = dot(b, vec2f(-0.51, -0.86));
  let k = clamp(
    0.62 * sin(u * 0.052 - uTime * 0.46 + sin(v * 0.021 + uTime * 0.11) * 1.7)
    + 0.55 * sin(u * 0.021 - uTime * 0.173 + v * 0.013 + 1.3)
    + 0.05,
    0.0,
    1.0
  );
  return 0.3 + 0.75 * k;
}

fn main() {
  var p = position;
  let r = iB.w;
  let y = p.y;
  if (color.w > 0.5 && (r < 0.955 || iB.z < 0.5)) { p *= 0.0; }
  let next = p.xz * iB.x;
  p = vec3f(next.x, p.y, next.y);
  p.y *= iB.y * (0.75 + 0.75 * r * r);
  let c = cos(iA.w);
  let s = sin(iA.w);
  p = vec3f(p.x * c + p.z * s, p.y, -p.x * s + p.z * c);
  let n = vec3f(normal.x * c + normal.z * s, normal.y, -normal.x * s + normal.z * c);
  let b = iA.xyz + modelMatrix[3].xyz;
  let d = length(b.xz - uCam.xz);
  let k = smoothstep(uR, uR * 0.6, d);
  let w = sin(uTime * 1.7 + b.x * 0.35 + b.z * 0.22) * 0.5 + sin(uTime * 3.1 + b.x * 1.3 - b.z * 0.9) * 0.22;
  let g = dot(b.xz, vec2f(0.86, -0.51)) * 0.42 - uTime * 2.1 + 1.6 * sin(dot(b.xz, vec2f(-0.11, 0.19)) + uTime * 0.13);
  vG = smoothstep(0.25, 1.0, sin(g)) * (gust(b.xz) - 0.15) * (1.0 + 0.4 * uWet);
  let next2 = p.xz + vec2f(0.86, -0.51) * (w * 0.16 + 0.05 + 0.75 * max(vG, 0.0)) * y * y * max(iB.y, 0.12);
  p = vec3f(next2.x, p.y, next2.y);
  p.y *= 1.0 - 0.22 * max(vG, 0.0) * y;
  p.y *= k;
  // под ногами приминается
  let f = smoothstep(0.55, 0.1, d);
  p.y *= 1.0 - 0.75 * f;
  if (uWinter > 0.5 || k < 0.01) { p *= 0.0; }
  vP = p + b;
  vN = n;
  vK = vec4f(color.rgb, select(y, 2.0, color.w > 0.5));
  vS = r;
  clipPosition = uVP * vec4f(vP, 1);
}
