// вершины общих сеток
in aP: vec4f;
in aN: vec4f;
in aK: vec4f;
in aT: vec2f;
uniform modelMatrix: mat4x4f;
uniform uMat: mat4x4f;
uniform uS: f32;
uniform uRes: vec2f;
out vP: vec3f;
out vN: vec3f;
out vK: vec4f;
out vT: vec2f;
flat out vM: i32;
#ifdef LM
in aO: vec4f;
out vO: f32;
#endif

fn main() {
  var w = uMat * vec4f(aP.xyz * uS, 1);
#ifdef LM
  let l_ = select(0, i32(aP.w + 0.5), uMat[0][0] > 2.0);
  // общий кусок грубых (lmfar.js): младшие биты места
  w = vec4f(w.xyz + vec3f(f32((l_ >> 6) & 7), f32((l_ >> 9) & 7), f32((l_ >> 12) & 7)) * uS, w.w);
#endif
  vP = w.xyz + modelMatrix[3].xyz;
  vN = normalize(mat3x3f(uMat[0].xyz, uMat[1].xyz, uMat[2].xyz) * aN.xyz);
  vK = aK / 255.0;
  vT = aT * uS;
  let m_ = i32(aP.w + 0.5);
  vM = m_ & 63;
  // верх бордюра на сантиметр выше тротуара, но высоты плиток хранятся с шагом в пять и этот сантиметр теряют
  if (vM == 2 && uS > 0.04 && vN.y > 0.9) { vP.y += 0.01; }
  if (vM == 25) {
    let w_ = vP - uCam;
    let ds = length(w_);
    var hw = max(0.016, ds * 0.0008);
    hw = max(0.016, ds * 1.04 / max(uRes.y, 300.0));
    // компьютер: полоса в две точки со скатом к краям, краску даёт доля провода в ней — без лесенки и без пунктира
    vT = vec2f(0.032 / hw * smoothstep(420.0, 200.0, ds), sign(aT.y));
    vP += normalize(cross(normalize(aN.xyz), w_)) * hw * sign(aT.y);
  }
  if (((vM == 29 || (vM == 34 && aK.b < 111.0)) && uWinter > 0.5)
    || ((vM == 30 || vM == 31) && uWinter < 0.5)
    || (vM == 32 && uNight < 0.5)) {
    vP = uCam;
  }
  clipPosition = project(vP);
  // стёкла моделей не спорят со стеной издалека
  if (vM == 18) { clipPosition.z -= 1.0e-6 * clipPosition.w; }
#ifdef DECAL
  clipPosition.z -= 0.00002 * clipPosition.w + 0.0004;
#endif
#ifdef LM
  // на телефоне затенение лежит в старших битах материала (lmcell.js)
  vO = 1.0 - aO.x - select(f32((m_ >> 6) & 255) / 255.0, 0.0, uMat[0][0] > 2.0);
  // от камеры, а не от нуля города: за километр от центра float терял сантиметры, и накладки спорили со стеной
  clipPosition = project(vP);
  if (vM == 18) { clipPosition.z -= 1.0e-6 * clipPosition.w + 1.0e-4; }
#endif
}
