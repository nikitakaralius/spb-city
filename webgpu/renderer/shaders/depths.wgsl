// Пирамида глубины: в каждой точке самое дальнее, что под ней видно.
@group(0) @binding(0) var scene: texture_depth_2d;
@group(0) @binding(1) var target_level: texture_storage_2d<r32float, write>;
@group(0) @binding(2) var finer: texture_2d<f32>;

@compute @workgroup_size(8, 8)
fn first(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = vec2<f32>(textureDimensions(target_level));
    let full = vec2<f32>(textureDimensions(scene));
    let near_edge = vec2<u32>(floor(vec2<f32>(id.xy) * full / size));
    let far_edge = min(vec2<u32>(ceil(vec2<f32>(id.xy + 1u) * full / size)), vec2<u32>(full));
    var farthest = 0.;
    for (var y = near_edge.y; y < far_edge.y; y++) {
        for (var x = near_edge.x; x < far_edge.x; x++) {
            farthest = max(farthest, textureLoad(scene, vec2<u32>(x, y), 0));
        }
    }
    textureStore(target_level, id.xy, vec4<f32>(farthest));
}

@compute @workgroup_size(8, 8)
fn next(@builtin(global_invocation_id) id: vec3<u32>) {
    let last = textureDimensions(finer) - 1u;
    let at = id.xy * 2u;
    let a = textureLoad(finer, min(at, last), 0).r;
    let b = textureLoad(finer, min(at + vec2<u32>(1u, 0u), last), 0).r;
    let c = textureLoad(finer, min(at + vec2<u32>(0u, 1u), last), 0).r;
    let d = textureLoad(finer, min(at + vec2<u32>(1u, 1u), last), 0).r;
    textureStore(target_level, id.xy, vec4<f32>(max(max(a, b), max(c, d))));
}
