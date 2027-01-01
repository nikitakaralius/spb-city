fn main() {
  let v = L(fragCoord.xy / uZ.x);
  let h = clamp(v.x / uZ.y + 0.5, 0.0, 0.99998) * 255.0;
  O = vec4f(floor(h) / 255.0, fract(h), clamp(v.yz, vec2f(0.0), vec2f(1.0)));
}
