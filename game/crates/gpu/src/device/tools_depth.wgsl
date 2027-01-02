@vertex fn cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  let uv = vec2f(f32((i << 1) & 2), f32(i & 2));
  return vec4f(uv.x * 2. - 1., 1. - uv.y * 2., 0., 1.);
}

@group(0) @binding(0) var depth: texture_depth_multisampled_2d;

@fragment fn first(@builtin(position) at: vec4f) -> @builtin(frag_depth) f32 { return textureLoad(depth, vec2i(at.xy), 0); }
