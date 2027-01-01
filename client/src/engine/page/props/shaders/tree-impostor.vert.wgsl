in position: vec3f;
in iA: vec4f;
in iB: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
uniform uLr: vec3f;
uniform uAn: vec4f;
uniform uAp: vec3f;

// смена уровня: круг стоит на месте, пока человек не отошёл на 2,5 м, и переезжает за треть секунды
fn lev(b: vec3f, R: f32) -> f32 {
  return mix(step(distance(b, uAp), R), step(distance(b, uAn.xyz), R), uAn.w);
}

uniform uSp: array<vec2f, 6>;
out vP: vec3f;
out vX: vec3f;
out vY: vec3f;
out vZ: vec3f;
out vT: vec4f;
flat out vS: vec4f;
flat out vR: vec2f;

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
  let s = iB.w;
  let ls = iB.x * 0.1;
  let wd = 0.86 + 0.3 * fract(s * 5.13);
  let sp = i32(iB.z);
  let b = iA.xyz + modelMatrix[3].xyz;
  let q = uSp[sp].xy;
  let c = b + vec3f(0, q.x * ls, 0);
  let d = distance(b, uCam);
  var k: f32;
  if (uClip > 0.5) {
    k = 0.0;
  } else {
    k = max(0.0, 2.0 * lev(b, uLr.y) - 1.0);
  }
#ifdef DEPTH
  let F = uSun;
#else
  let F = normalize(uCam - c);
#endif
  let X = normalize(cross(vec3f(0, 1, 0), F) + vec3f(1.0e-5, 0, 0));
  let Y = cross(F, X);
  let e = asin(clamp(F.y, -1.0, 1.0)) * 57.296;
  let v = floor(fract(s * 19.3) * 2.0);
  let fr = f32(sp) * 5.0;
  var f0: f32;
  var f1: f32;
  var m: f32;
  if (e < 40.0) {
    f0 = fr + v;
    f1 = fr + 2.0 + v;
    m = smoothstep(0.2, 0.8, clamp((e - 8.0) / 32.0, 0.0, 1.0));
  } else {
    f0 = fr + 2.0 + v;
    f1 = fr + 4.0;
    m = smoothstep(0.2, 0.8, clamp((e - 40.0) / 40.0, 0.0, 1.0));
  }
  let mx = select(1.0, -1.0, fract(s * 43.1) < 0.5);
  let l = position.xy;
  var p = X * l.x * wd + Y * l.y * mix(1.0, wd, abs(F.y));
  p *= q.y * ls;
  {
    let h = l.y * 0.5 + 0.5;
    let next = p.xz + vec2f(0.82, -0.48) * (gust(b.xz) * 0.16) * h * h * ls * abs(1.0 - F.y);
    p = vec3f(next.x, p.y, next.y);
  }
  let g = vec2f(l.x * mx, l.y) * 0.49 + 0.5;
  vT = vec4f(
    (vec2f(cycle(f0, 8.0), floor(f0 / 8.0)) + g) / vec2f(8, 4),
    (vec2f(cycle(f1, 8.0), floor(f1 / 8.0)) + g) / vec2f(8, 4)
  );
  vP = c + p;
  vX = X * mx;
  vY = Y;
  vZ = F;
  vS = vec4f(iB.z, s, m, k);
  vR = vec2f(q.y * ls, ls);
  clipPosition = uVP * vec4f(vP, 1);
  if (k >= 1.0 || d > uLr.z) { clipPosition = vec4f(2, 2, 2, 1); }
}
