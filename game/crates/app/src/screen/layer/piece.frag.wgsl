in vUv: vec2f;
uniform uPanel: texture_2d<f32>;
uniform uOpacity: f32;
out color: vec4f;

fn main() {
  color = textureSample(uPanel, uPanelSampler, vUv) * uOpacity;
}
