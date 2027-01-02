struct Corner { @builtin(position) place: vec4f, @location(0) uv: vec2f }

@vertex fn cover(@builtin(vertex_index) i: u32) -> Corner {
  let uv = vec2f(f32((i << 1) & 2), f32(i & 2));
  return Corner(vec4f(uv.x * 2. - 1., 1. - uv.y * 2., 0., 1.), uv);
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var smooth_: sampler;

@fragment fn shrink(in: Corner) -> @location(0) vec4f { return textureSampleLevel(image, smooth_, in.uv, 0.); }

// строки картинки в памяти идут снизу вверх
fn shown(place: vec4f) -> vec4f {
  let at = vec2i(place.xy);
  return textureLoad(image, vec2i(at.x, i32(textureDimensions(image).y) - 1 - at.y), 0);
}

@fragment fn present(in: Corner) -> @location(0) vec4f { return vec4f(shown(in.place).rgb, 1.); }

// окно другого размера
@fragment fn present_scaled(in: Corner) -> @location(0) vec4f {
  return vec4f(textureSampleLevel(image, smooth_, vec2f(in.uv.x, 1. - in.uv.y), 0.).rgb, 1.);
}

@fragment fn lay_over(in: Corner) -> @location(0) vec4f {
  return textureSampleLevel(image, smooth_, vec2f(in.uv.x, 1. - in.uv.y), 0.);
}

@vertex fn far(@builtin(vertex_index) i: u32, @builtin(instance_index) depth: u32) -> @builtin(position) vec4f {
  let uv = vec2f(f32((i << 1) & 2), f32(i & 2));
  return vec4f(uv * 2. - 1., f32(depth), 1.);
}

@fragment fn white() -> @location(0) vec4f { return vec4f(1.); }
