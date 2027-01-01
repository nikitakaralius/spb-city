uniform uClA: texture_2d<f32>;
uniform uClB: texture_2d<f32>;
uniform uCa: vec3f;
uniform uCb: vec3f;
uniform uCx: vec2f;

fn clU(d: vec3f) -> vec2f {
  return d.xz / (1.0 + d.y) * 0.49 + 0.5;
}

// rgb — свет облаков (уже умножен на плотность), a — сколько неба закрыто
fn clD(d_in: vec3f) -> vec4f {
  var d = d_in;
  d.y = max(d.y, 0.0);
  var q = mix(
    textureSample(uClA, uClASampler, clU(normalize(d + uCa * d.y))),
    textureSample(uClB, uClBSampler, clU(normalize(d + uCb * d.y))),
    uCx.x
  ) * uCx.y;
  q = vec4f(q.rgb * (q.rgb * 8.0), q.a);
  return q;
}

fn skyC(d: vec3f) -> vec3f {
  let q = clD(d);
  return sky(d) * (1.0 - q.a) + q.rgb;
}
