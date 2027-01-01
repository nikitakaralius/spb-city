// вершинный шейдер дерева с качанием и сменой уровня
in position: vec3f;
in normal: vec3f;
in color: vec4f;
in aX: vec4f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uLr: vec3f;
uniform uAn: vec4f;
uniform uAp: vec3f;

// смена уровня: круг стоит на месте, пока человек не отошёл на 2,5 м, и переезжает за треть секунды
fn lev(b: vec3f, R: f32) -> f32 {
  return mix(step(distance(b, uAp), R), step(distance(b, uAn.xyz), R), uAn.w);
}

#ifdef BAKE
uniform uBk: mat4x4f;
#endif
out vP: vec3f;
out vN: vec3f;
out vK: vec4f;
out vT: vec2f;
flat out vS: vec4f;

// та же фаза, что в wind.js: деревья, трава и флаги качаются вместе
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
  let sp = iB.z;
  let s = iB.w;
  let w = color.w;
  var cl = 0.0;
  var sc = 1.0;
  var f = aX.w;
  var p = position;
  var n = normal;
  var o = aX.xyz;
  let b = iA.xyz + modelMatrix[3].xyz;
  vK = color;
#ifdef BAKE
  let d = 0.0;
#else
  let d = distance(b, uCam);
#endif
  let ls = iB.x * 0.1;
  let wd = select(0.86 + 0.3 * fract(s * 5.13), 1.0, sp > 5.5);
#ifdef DEPTH
  // просветы: под кроной лежат пятна солнца
  if (w > 0.05 && w < 1.5 && fract(w * 7.3) < 0.3) { o *= 0.0; }
#endif
  // палые листья под кроной
  if (w > 2.4) {
    o *= smoothstep(0.2, 0.8, uAut) * step(d, uLr.y * 0.9);
    vT = (vec2f(1.0, 3.0) + vec2f(color.x, color.y)) * 0.25;
    cl = 13.0;
    f = 0.0;
    p.y = 0.165 / ls;
#ifdef DEPTH
    o *= 0.0;
#endif
    // листопад, зимой и летом спрятан; в дождь — капли с веток
  } else if (w > 1.5) {
    let ph = fract(s * 31.0 + w * 7.7);
    let on = max(step(0.35, uAut), step(0.25, uWet) * step(uWinter, 0.5));
    let dr = uAut < 0.35;
    let v = select(0.07 + 0.05 * ph, 1.6, dr);
    let t = fract(uTime * v + ph * 13.0);
    let y = mix(p.y, 0.35 / ls, select(t, t * t, dr));
    var chosen: vec2f;
    if (dr) {
      chosen = vec2f(0);
    } else {
      chosen = vec2f(sin(uTime * 1.3 + ph * 40.0), cos(uTime * 1.1 + ph * 70.0)) * 0.35 + vec2f(1.7, -1.0) * t;
    }
    let next = p.xz * (1.0 + 0.25 * t) + chosen;
    p = vec3f(next.x, p.y, next.y);
    p.y = y;
    let a = uTime * (2.0 + 3.0 * ph) + ph * 50.0;
    var q = o * on * select(0.0, 1.0, d < 26.0);
    if (dr) {
      q = vec3f(q.x * 0.09, q.y * 1.7, q.z * 0.09);
    } else {
      q = vec3f(q.x, vec2f(q.y * cos(a) - q.z * sin(a), q.y * sin(a) + q.z * cos(a)));
      let next2 = vec2f(q.x * cos(a * 0.7) - q.z * sin(a * 0.7), q.x * sin(a * 0.7) + q.z * cos(a * 0.7));
      q = vec3f(next2.x, q.y, next2.y);
    }
    o = q / ls;
    f = 0.0;
    cl = select(-1.0, -2.0, dr);
    vK.w = 2.0;
#ifdef DEPTH
    o *= 0.0;
#endif
  } else if (w > 0.05) {
    let t = smoothstep(uLr.x * 0.5, uLr.x, d);
    sc = select(1.0 + 0.5 * t, 1.0 - t, w > 0.38);
    if ((uAut > 0.5 && w > 0.9) || (uWinter > 0.5 && (sp == 8.0 || (sp == 7.0 && w > 0.16)))) { sc = 0.0; }
    if (sp == 6.0) { p.y *= iB.y; }
    let v = step(0.5, fract(w * 17.0));
    if (uWinter > 0.5) {
      if (sp == 4.0) {
        cl = 8.0;
      } else if (sp == 2.0) {
        cl = 11.0;
      } else {
        cl = 10.0;
      }
    } else if (sp == 0.0) {
      cl = v;
    } else if (sp == 1.0) {
      cl = 2.0 + v;
    } else if (sp == 2.0) {
      cl = 4.0 + v;
    } else if (sp == 3.0) {
      cl = 6.0;
    } else if (sp == 4.0) {
      cl = 8.0;
    } else if (sp == 6.0) {
      cl = v;
    } else if (sp == 7.0) {
      cl = 12.0;
    } else if (sp == 8.0) {
      cl = 15.0;
    } else if (v > 0.5 && fract(s * 97.0) > 0.35 && uAut < 0.5) {
      cl = 9.0;
    } else {
      cl = 7.0;
    }
    vT = (vec2f(cycle(cl, 4.0), floor(cl * 0.25)) + vec2f(color.x, 1.0 - color.y)) * 0.25;
  }
  p += o * sc;
#ifdef BAKE
  vP = p;
  vN = n;
  vS = vec4f(sp, s, cl, 1.0);
  clipPosition = uBk * vec4f(p, 1);
  clipPosition.z -= clipPosition.w;
#else
  // ветер: ствол, ветка, дрожь листьев, по саду идёт волна
  {
    let g = gust(b.xz) * (1.0 + 0.7 * uWet);
    let h = p.y * 0.1;
    let ph = dot(position, vec3f(0.7, 0.5, 0.9)) + s * 40.0;
    let next3 = p.xz + vec2f(0.82, -0.48) * (g * 0.16 + 0.07 * sin(uTime * 1.3 + s * 20.0)) * h * h;
    p = vec3f(next3.x, p.y, next3.y);
    p += vec3f(sin(uTime * 1.7 + ph), 0.7 * sin(uTime * 2.1 + ph * 1.3), cos(uTime * 1.5 + ph * 0.8)) * f * (0.035 + 0.085 * g);
    if (w > 0.05 && w < 1.5) {
      p += n * sin(uTime * (5.0 + 2.0 * w) + ph * 5.0 + color.x * 3.0) * (0.02 + 0.035 * g) * color.y;
    }
  }
  if (sp == 7.0 || (sp == 6.0 && w < 0.05)) { p.y *= iB.y; }
  p *= vec3f(ls * wd, ls, ls * select(wd * (0.92 + 0.16 * fract(s * 9.7)), 1.0, sp > 5.5));
  let a = iA.w;
  let c = cos(a);
  let z = sin(a);
  p = vec3f(p.x * c + p.z * z, p.y, -p.x * z + p.z * c);
  n = vec3f(n.x * c + n.z * z, n.y, -n.x * z + n.z * c);
  // лёгкий наклон
  {
    let q = (vec2f(fract(s * 71.3), fract(s * 37.9)) - 0.5) * select(0.09, 0.0, sp > 4.5);
    let next4 = p.xz + q * p.y;
    p = vec3f(next4.x, p.y, next4.y);
  }
  let R1 = select(uLr.y, uLr.y * 0.6, sp > 6.5);
  var chosen2: f32;
  if (s < 0.0) {
    chosen2 = 1.0 - lev(b, R1);
  } else {
    chosen2 = lev(b, R1);
  }
  let k = min(1.0, 2.0 * chosen2);
  vP = p + b;
  vN = n;
  vS = vec4f(sp, s, cl, k);
  clipPosition = project(vP);
  if (k <= 0.0) { clipPosition = vec4f(2, 2, 2, 1); }
#endif
}
