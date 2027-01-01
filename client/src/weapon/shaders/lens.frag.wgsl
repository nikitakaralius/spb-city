// Окуляр: заменяет собой нарисованное оружие, прозрачность показывает город.
in c: vec4f;
in q: vec2f;
out o: vec4f;

fn line(at: f32, half_: f32, soft0: f32) -> f32 {
  return smoothstep(half_ + soft0, half_, abs(at));
}

fn main() {
  let r = length(q);
  if (r > 1.0) { discard; return; }
  let p = q - c.xy;
  let a = abs(p);
  let soft0 = fwidth(q.x);
  let far = max(a.x, a.y);
  let side = min(a.x, a.y);
  let thin = line(side, 0.002, soft0) * step(0.03, far);
  let thick = line(side, 0.012, soft0) * step(0.45, far);
  let step_ = 0.09;
  let near = abs(fract(far / step_ + 0.5) - 0.5) * step_;
  let ticks = line(near, 0.001, soft0) * step(side, 0.022) * step(0.05, far) * step(far, 0.42);
  let etched = max(max(thin, thick), ticks * 0.9) * c.w;
  let glow = smoothstep(0.022 + soft0, 0.022 - soft0, length(p)) + exp(-dot(p, p) * 900.0) * 0.35;
  let bars = (1.0 - c.w) * max(
    line(p.x, 0.004, soft0) * step(p.y, -0.07) * step(-0.4, p.y),
    line(p.y, 0.004, soft0) * step(0.16, a.x) * step(a.x, 0.5)
  );
  let shade = smoothstep(0.72, 0.98, length(q - c.xy * 0.6));
  let black = max(max(etched, bars), shade);
  let red = min(1.0, glow * mix(1.0, 0.8, c.w));
  let seen = vec4f(vec3f(1.0, 0.1, 0.05) * red, max(black, red));
  o = mix(vec4f(0.02, 0.035, 0.05, 1.0), seen, c.z);
}
