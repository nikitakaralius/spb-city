// Сцена на экран: та же кривая яркости и те же оттенки, что у игры.
struct Grade {
    highlights: vec3<f32>,
    exposure: f32,
    shadows: vec3<f32>,
    saturation: f32,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<uniform> grade: Grade;

@vertex
fn cover(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2. - 1., 0., 1.);
}

@fragment
fn present(@builtin(position) place: vec4<f32>) -> @location(0) vec4<f32> {
    var color = max(textureLoad(scene, vec2<i32>(place.xy), 0).rgb * grade.exposure, vec3<f32>(0.));
    color = mat3x3<f32>(.88, .05, .03, .09, .9, .09, .03, .05, .88) * color;
    let brightest = max(color.r, max(color.g, color.b));
    let excess = max(brightest - .9, 0.);
    color *= (min(brightest, .9) + excess / (1. + excess * .35)) / max(brightest, 1e-4);
    color = pow(color, vec3<f32>(1.35)) / (pow(color, vec3<f32>(1.323)) * 1.0177 + .4757);
    color = pow(clamp(color, vec3<f32>(0.), vec3<f32>(1.)), vec3<f32>(1. / 2.2));
    let light = dot(color, vec3<f32>(.27, .62, .11));
    color = mix(vec3<f32>(light), color, grade.saturation * (1. - .16 * smoothstep(.75, 1., light)));
    color *= mix(grade.shadows, grade.highlights, smoothstep(.12, .72, light));
    return vec4<f32>(clamp(color, vec3<f32>(0.), vec3<f32>(1.)), 1.);
}
