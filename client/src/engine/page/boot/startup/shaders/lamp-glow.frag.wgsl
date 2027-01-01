// витрина: светлый прямоугольник на тротуаре, края мягче с расстоянием
in v: f32;
flat in r: vec3f;
out O: vec4f;

fn main() {
  var c = pointCoord - 0.5;
  let d = length(c) * 2.0;
  var a = 0.25 / (1.0 + d * d * 24.0) - 0.01 + 1.0 * exp(-d * d * 36.0);
  if (v < -8.5) {
    a = max(1.0 - d * d, 0.0);
    O = vec4f(vec3f(1.0, 0.72, 0.43) * 0.15 * r.z * a * a, 1);
    return;
  }
  if (v < -0.5) {
    let k = floor(-v - 0.5);
    a = pow(max(1.0 - d, 0.0), select(2.3, 1.5, k > 6.5));
    if (r.z > 0.0) {
      c *= 30.0;
      let n = dot(c, r.xy) + 1.6;
      let t = abs(c.x * r.y - c.y * r.x);
      let e = 0.25 + max(n, 0.0) * 0.12;
      a = a * 0.4 + 2.4 * smoothstep(r.z + e, r.z - e, t) * smoothstep(-1.2, 0.0, n) * smoothstep(4.6, 1.4, n);
    }
    var chosen: vec3f;
    if (k < 0.5) {
      chosen = vec3f(1.0, 0.72, 0.42) * 0.34;
    } else if (k < 1.5) {
      chosen = vec3f(0.1, 0.9, 0.3) * 0.4;
    } else if (k < 2.5) {
      chosen = vec3f(1.0, 0.12, 0.4) * 0.3;
    } else if (k < 3.5) {
      chosen = vec3f(0.15, 0.6, 1.0) * 0.26;
    } else if (k < 4.5) {
      chosen = vec3f(1.0, 0.4, 0.08) * 0.3;
    } else if (k < 5.5) {
      chosen = vec3f(0.55, 0.2, 1.0) * 0.3;
    } else if (k < 6.5) {
      chosen = vec3f(0.1, 0.9, 0.7) * 0.25;
    } else {
      chosen = vec3f(1.0, 0.7, 0.4) * 0.55;
    }
    O = vec4f(chosen * a, 1);
    return;
  }
  O = vec4f(
    select(vec3f(1.0, 0.6, 0.29), vec3f(1.0, 0.83, 0.6), v > 0.5 && v < 2.0) * max(a, 0.0) * 0.9 * select(1.0, v - 2.0, v > 2.0),
    1
  );
}
