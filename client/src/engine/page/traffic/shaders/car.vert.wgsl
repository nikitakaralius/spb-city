// вершинный шейдер машин
in position: vec3f;
in normal: vec3f;
in color: vec4f;
in iA: vec4f;
in iB: vec4f;
in iC: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vP: vec3f;
out vN: vec3f;
out vL: vec3f;
out vK: vec4f;
out vT: vec2f;
flat out vS: f32;
flat out vA: vec4f;

fn main() {
  var p = position;
  var n = normal;
  vK = color;
  vS = fract(iB.w);
  vT = vec2f(floor(iB.w) * 0.0981748, 0.0);
  let w = color.w;
  // «Чижик»: ширина экземпляра чуть больше единицы — красное в салатовое, пояс окон в чёрное, верх в белое
  if (iB.x > 1.001 && iB.x < 1.003 && w > 0.445 && w < 0.457) {
    if (color.r > 0.2 && color.g < 0.03) {
      vK = vec4f(vec3f(0.29, 0.52, 0.02), vK.a);
    } else if (color.r > 0.59 && color.r < 0.61) {
      vK = vec4f(vec3f(0.02, 0.021, 0.023), vK.a);
    } else if (color.r > 0.57) { vK = vec4f(vec3f(0.6, 0.61, 0.6), vK.a); }
  }
  if ((w > 0.565 && w < 0.572 && uWinter < 0.5) || (w > 0.572 && w < 0.578 && uWinter > 0.5)) { p *= 0.0; }
  if (iC.w > 17.5 && uWinter > 0.5 && n.y > 0.55 && p.y > 0.6) {
    p.y += 0.05 * (0.6 + vS) * smoothstep(0.55, 0.95, n.y);
  }
  let wh = w > 0.515 && w < 0.54;
  if (wh) {
    let z0 = select(color.b, color.r, w < 0.525) * 8.0 - 4.0;
    if (z0 > 0.3 && abs(iC.x) > 0.004) {
      let c = cos(iC.x);
      let s = sin(iC.x);
      let o = vec3f(sign(p.x) * (abs(p.x) - 0.1), 0.0, p.z - z0);
      var q = vec2f(p.x - sign(p.x) * 0.8, p.z - z0);
      q = vec2f(q.x * c + q.y * s, q.y * c - q.x * s);
      let next = q + vec2f(sign(p.x) * 0.8, z0);
      p = vec3f(next.x, p.y, next.y);
      n = vec3f(n.x * c + n.z * s, n.y, n.z * c - n.x * s);
    }
  } else if (iC.w > 1.5) {
    let a = iC.y;
    let b = iC.z;
    let y = p.y - 0.35;
    p = vec3f(p.x - y * b, p.y + p.x * b - p.z * a, p.z + y * a);
    n = normalize(vec3f(n.x - n.y * b, n.y + n.x * b - n.z * a, n.z + n.y * a));
  }
  p *= iB.xyz;
  vL = p;
  let c = cos(iA.w);
  let s = sin(iA.w);
  p = vec3f(p.x * c + p.z * s, p.y, -p.x * s + p.z * c);
  n = vec3f(n.x * c + n.z * s, n.y, -n.x * s + n.z * c);
  vA = vec4f(c, s, iC.w, iB.y);
  // за километры от центра города мировые координаты грубее зазора между стеклом и бортом: положение берём от камеры, общая часть у
  // всех вершин одна
  let o = iA.xyz + (modelMatrix[3].xyz - uCam);
  vP = p + iA.xyz + modelMatrix[3].xyz;
  vN = n;
  clipPosition = uVP * vec4f(p + o, 0) + uVP * vec4f(uCam, 1);
}
