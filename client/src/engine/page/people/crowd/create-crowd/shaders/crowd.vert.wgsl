// вершинный шейдер прохожих
in position: vec3f;
in normal: vec3f;
in aH: vec4f;
in aB: vec4f;
in iA: vec4f;
in iB: vec4f;
in iC: vec4f;
in iD: vec4f;
in iE: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
uniform uBn: texture_2d<f32>;
out vP: vec3f;
out vN: vec3f;
out vR: vec3f;
out vK: vec4f;
flat out vS: vec3f;
flat out vG: f32;

// ткани: молния, футболка, пальто, пиджак, пуховик, вязка, клетка, шёлк; штаны: деним, гладкие, костюм
const TK = array<f32, 9>(17.0, 17.0, 10.0, 3.0, 18.0, 5.0, 6.0, 14.0, 20.0);
const PK = array<f32, 4>(4.0, 10.0, 18.0, 4.0);

fn un(f: f32) -> vec3f {
  let c = vec3f(floor(f / 65536.0), floor(cycle(f, 65536.0) / 256.0), cycle(f, 256.0)) / 255.0;
  return c * c * (c * 0.3 + 0.7);
}

fn fr(f: f32, b: i32, w: f32, x: ptr<function, vec4f>, y: ptr<function, vec4f>, z: ptr<function, vec4f>) {
  let r = i32(f);
  let k = fract(f);
  (*x) += w * (1.0 - k) * textureLoad(uBn, vec2i(b, r), 0);
  (*y) += w * (1.0 - k) * textureLoad(uBn, vec2i(b + 1, r), 0);
  (*z) += w * (1.0 - k) * textureLoad(uBn, vec2i(b + 2, r), 0);
  if (k > 0.02) {
    (*x) += w * k * textureLoad(uBn, vec2i(b, r + 1), 0);
    (*y) += w * k * textureLoad(uBn, vec2i(b + 1, r + 1), 0);
    (*z) += w * k * textureLoad(uBn, vec2i(b + 2, r + 1), 0);
  }
}

fn bn(b: f32, w: f32, x: ptr<function, vec4f>, y: ptr<function, vec4f>, z: ptr<function, vec4f>) {
  let q = i32(b + 0.5) * 3;
  if (iC.z < 0.995) { fr(iC.x, q, w * (1.0 - iC.z), x, y, z); }
  if (iC.z > 0.005) { fr(iC.y, q, w * iC.z, x, y, z); }
}

fn main() {
  var p = position;
  var n = normal;
  vR = p;
  // зонт сложен: купол прижат к древку, несут остриём вниз
  let o = aH.w;
  var s = aH.x;
  if (o == 4.0 && cycle(floor(iC.w), 2.0) > 0.5) {
    var q = p - vec3f(-0.206, 0.815, 0.02);
    let r = length(q.xy);
    // купол вытянут вдоль древка: тонкий кулёк
    let h = select(q.z, 1.05 - (1.05 - q.z) * 2.6, q.z > 0.7);
    q = vec3f(q.xy * min(1.0, (0.011 + 0.028 * smoothstep(1.03, 0.45, h) * step(0.7, q.z)) / max(r, 1.0e-4)), q.z);
    q.z = h;
    p = vec3f(-0.206 + q.x, 0.815 - q.z * 0.76, 0.02 + q.y);
    n = normalize(vec3f(n.x, -n.z * 0.3, n.y));
  }
  var vis = o < 0.5 || cycle(floor(iE.w / exp2(o)), 2.0) > 0.5;
  var hw: f32;
  if (aB.x == 2.0) {
    hw = 1.0;
  } else if (aB.y == 2.0) {
    hw = aB.z / 255.0;
  } else {
    hw = 0.0;
  }
  if (aB.w > 0.5) { p = (p - vec3f(0, 1.5, 0)) * 1.3 + vec3f(0, 1.5, 0); }
  if (hw > 0.0) {
    let a = iB.z * hw;
    let b = (iB.w - 2.0 * floor(iB.w * 0.5 + 0.5)) * hw;
    var c = cos(b);
    var q = sin(b);
    p -= vec3f(0, 1.54, 0);
    p = vec3f(p.x, vec2f(p.y * c - p.z * q, p.z * c + p.y * q));
    n = vec3f(n.x, vec2f(n.y * c - n.z * q, n.z * c + n.y * q));
    c = cos(a);
    q = sin(a);
    let next = vec2f(p.x * c + p.z * q, p.z * c - p.x * q);
    p = vec3f(next.x, p.y, next.y);
    let next2 = vec2f(n.x * c + n.z * q, n.z * c - n.x * q);
    n = vec3f(next2.x, n.y, next2.y);
    p += vec3f(0, 1.54, 0);
  }
  // одежда вдали та же, что вблизи: короткий рукав, шорты, голые ноги или чулки под юбкой, юбка другого цвета (cut в who)
  let cu = cycle(floor(iC.w * 0.25), 16.0);
  let sl = cycle(cu, 2.0);
  let lg = cycle(floor(cu * 0.5), 4.0);
  // рука, а не широкий подол
  let ab = aB.x > 2.5 && aB.x < 6.5;
  if (cu > 0.5) {
    if (s == 1.0 && ab && p.y < 1.2 && sl > 0.5) {
      s = 0.0;
    } else if (s == 1.0 && p.y < 1.02 && cu > 7.5) { s = 2.0; }
    if (s == 2.0 && p.y < select(0.9, 0.53, lg < 1.5) && lg > 0.5 && !(o == 15.0)) {
      s = select(0.0, 13.0, lg > 2.5);
    }
  }
  // и ткань та же: пуховик, клетка, деним (cl в who). Раньше вдали всё было гладким, и при подмене фигуры куртка меняла цвет
  var kd = aH.y;
  let cl = i32(iC.w) >> 6;
  let t = cl & 15;
  if (cl > 0) {
    if (aH.x == 1.0) {
      let ar = ab || (abs(p.x) > 0.185 && p.y > 1.2);
      if (o == 15.0 && lg > 0.5 && t != 3 && t != 5) {
        kd = 20.0;
      } else if (ar && (t == 1 || t == 3 || t == 4)) {
        kd = 19.0;
      } else if (ar && t == 8) {
        kd = 10.0;
      } else {
        kd = TK[t];
      }
      if ((cl & 128) > 0 && !ar && p.y > 0.96 && p.y < 1.44 && s == 1.0) {
        s = 10.0;
        kd = 10.0;
      }
    } else if (aH.x == 2.0) {
      kd = PK[(cl >> 4) & 3];
      if ((cl & 64) > 0 && p.y < 0.42) {
        s = 4.0;
        kd = 7.0;
      }
    }
    if (s != aH.x && s == 0.0) { kd = 0.0; }
    // длинный подол; портфель в руке, а не сумка через плечо
    if (s == 13.0) { kd = 10.0; }
    if (o == 15.0 && ((cl & 256) > 0 || lg > 0.5)) {
      p.y -= select(0.16, 0.26, (cl & 256) > 0) * smoothstep(0.98, 0.6, p.y);
    }
    if ((cl & 512) > 0 && o == 7.0) {
      if (p.y > 1.05) { vis = false; }
      p.y -= 0.28;
    }
  }
  var x = vec4f(0);
  var y = x;
  var z = x;
  let w = aB.z / 255.0;
  if (vis) {
    bn(aB.x, 1.0 - w, &x, &y, &z);
    if (w > 0.004) { bn(aB.y, w, &x, &y, &z); }
  }
  let h = vec4f(p, 1);
  vG = floor(iB.y * 0.5);
  let wd = iB.y - vG * 2.0;
  p = vec3f(dot(x, h), dot(y, h), dot(z, h)) * vec3f(wd, 1.0, wd) * iB.x;
  n = vec3f(dot(x.xyz, n), dot(y.xyz, n), dot(z.xyz, n));
  let fa = radians(floor(iB.w * 0.5 + 0.5));
  if (fa != 0.0 && (o < 9.5 || o > 12.5)) {
    let k = cos(fa);
    let u = sin(fa);
    p = vec3f(p.x, vec2f(p.y * k - p.z * u + 0.13 * abs(u), p.y * u + p.z * k));
    n = vec3f(n.x, vec2f(n.y * k - n.z * u, n.y * u + n.z * k));
  }
  let c = cos(iA.w);
  let q = sin(iA.w);
  p = vec3f(p.x * c + p.z * q, p.y, -p.x * q + p.z * c);
  n = vec3f(n.x * c + n.z * q, n.y, -n.x * q + n.z * c);
  var chosen: vec3f;
  if (s < 0.5) {
    chosen = un(iE.z);
  } else if (s < 1.5) {
    chosen = un(iD.x);
  } else if (s < 2.5) {
    chosen = un(iD.y);
  } else if (s < 3.5) {
    chosen = un(iD.z);
  } else if (s < 4.5) {
    chosen = un(iE.y);
  } else if (s < 5.5) {
    chosen = un(iE.x);
  } else if (s < 6.5) {
    chosen = un(iD.w);
  } else if (s < 7.5) {
    chosen = vec3f(0.5);
  } else if (s < 8.5) {
    chosen = vec3f(0.012);
  } else if (s < 9.5) {
    chosen = vec3f(0.68, 0.68, 0.65);
  } else if (s < 10.5) {
    chosen = un(iD.x) * 0.5;
  } else if (s < 11.5) {
    chosen = vec3f(0.6);
  } else if (s < 12.5) {
    chosen = un(iD.y);
  } else if (s < 13.5) {
    chosen = vec3f(0.02, 0.018, 0.02);
  } else {
    chosen = un(iD.w);
  }
  vK = vec4f(chosen, aH.z / 255.0);
  let sd = fract(iC.w);
  vS = vec3f(sd, cycle(floor(iC.w * 0.5), 2.0), kd);
  vP = p + iA.xyz + modelMatrix[3].xyz;
  vN = n;
  clipPosition = select(vec4f(2, 2, 2, 1), uVP * vec4f(vP, 1), vis);
}
